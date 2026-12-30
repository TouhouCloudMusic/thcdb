pub(crate) mod relations;

use artist_core::NewArtist;
use domain::date::DateRange;
use domain::location::Location;
use domain::validation::ValidationError;
use entity::{artist, artist_alternative_name, language};
use futures_util::{TryFutureExt, try_join};
use infra_db::error::{DatabaseError, DatabaseResultExt, MutationError};
use infra_db::query::{lock_rows, references_exist};
use infra_db::{AliasTable, DatabaseTransaction, search_key};
use list_diff::OrderedSetChanges;
use sea_orm::ActiveValue::Set;
use sea_orm::{ActiveModelTrait, ConnectionTrait};

use crate::{aliases, memberships};

pub(crate) const TEXT_ALIASES: AliasTable<artist_alternative_name::Column> =
    AliasTable {
        owner: artist_alternative_name::Column::ArtistId,
        position: artist_alternative_name::Column::Position,
        text: artist_alternative_name::Column::Name,
        search_key: artist_alternative_name::Column::SearchKey,
    };

pub(crate) trait ArtistActiveModelExt {
    fn set_dates(&mut self, dates: DateRange);
    fn set_start_location(&mut self, location: Location);
    fn set_current_location(&mut self, location: Location);
}

impl ArtistActiveModelExt for artist::ActiveModel {
    fn set_dates(&mut self, DateRange { start, end }: DateRange) {
        self.start_date = Set(start.map(|date| date.value));
        self.start_date_precision = Set(start.map(|date| date.precision));
        self.end_date = Set(end.map(|date| date.value));
        self.end_date_precision = Set(end.map(|date| date.precision));
    }

    fn set_start_location(&mut self, location: Location) {
        self.start_location_country = Set(location.country.map(Into::into));
        self.start_location_province = Set(location.province.map(Into::into));
        self.start_location_city = Set(location.city.map(Into::into));
    }

    fn set_current_location(&mut self, location: Location) {
        self.current_location_country = Set(location.country.map(Into::into));
        self.current_location_province = Set(location.province.map(Into::into));
        self.current_location_city = Set(location.city.map(Into::into));
    }
}

#[fastrace::trace(name = "artist.validate_correction_references")]
pub async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewArtist,
) -> Result<(), MutationError> {
    let aliases = input.alias_ids().iter().copied();
    if !references_exist(db, artist::Column::Id, aliases).await? {
        return Err(ValidationError::new(
            "An artist alias references a missing artist",
        )
        .into());
    }

    if let Some(side) = input.membership_side() {
        memberships::validate_artists(db, side, input.membership_artist_ids())
            .await?;
    }

    if !references_exist(db, language::Column::Id, input.language_ids()).await?
    {
        return Err(ValidationError::new(
            "An artist localized name references a missing language",
        )
        .into());
    }

    memberships::validate_roles(db, input.role_ids()).await
}

#[infra_db::observe("artist.insert_with_relations")]
async fn create_artist(
    data: &NewArtist,
    conn: &DatabaseTransaction,
) -> Result<artist::Model, DatabaseError> {
    let mut row = artist::ActiveModel {
        name: Set(data.name().to_owned()),
        search_key: Set(search_key(data.name())?),
        artist_type: Set(data.artist_type()),
        ..Default::default()
    };
    row.set_dates(data.dates());
    row.set_start_location(data.start_location().clone());
    row.set_current_location(data.current_location().clone());
    let artist = row.insert(conn).await?;

    try_join!(
        async {
            if let Some(changes) =
                OrderedSetChanges::between(&[], data.alias_ids())
            {
                aliases::apply(conn, artist.id, changes).await?;
            }
            Ok(())
        },
        relations::apply_link_changes(conn, artist.id, &[], data.links()),
        TEXT_ALIASES.apply(conn, artist.id, &[], data.text_aliases()),
        relations::apply_localized_name_changes(
            conn,
            artist.id,
            Vec::new(),
            data.localized_names()
                .iter()
                .map(|row| (row.language_id, row.name.as_str()))
        )
        .err_into(),
        async {
            if let Some(side) = data.membership_side() {
                memberships::create(
                    conn,
                    side.endpoint(artist.id),
                    data.memberships(),
                )
                .await?;
            }
            Ok(())
        },
    )?;
    Ok(artist)
}

/// Creates an artist and its relationships in the caller's transaction.
pub async fn create(
    tx: &DatabaseTransaction,
    data: &NewArtist,
) -> Result<i32, MutationError> {
    infra_db::trace("artist.create", async {
        lock_rows(tx, artist::Column::Id, data.related_artist_ids())
            .await
            .db_context("lock related artists for creation")?;
        validate_references(tx, data).await?;
        Ok(create_artist(data, tx).await?.id)
    })
    .await
}
