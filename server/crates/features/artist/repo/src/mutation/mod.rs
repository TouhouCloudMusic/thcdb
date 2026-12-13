mod model;
pub(crate) mod relations;

use domain::date::DateWithPrecision;
use domain::location::Location;
use domain::validation::ValidationError;
use entity::enums::ArtistType;
use entity::{artist, credit_role, language};
use futures_util::{TryFutureExt, try_join};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt, MutationError};
use infra_db::query::{lock_rows, references_exist};
pub use model::{NewArtist, NewMembership};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait,
    PaginatorTrait, QueryFilter,
};

use crate::aliases::AliasChanges;
use crate::model::membership::memberships_require_known_artist_type;

pub(crate) trait ArtistActiveModelExt {
    fn set_start_date(&mut self, date: Option<DateWithPrecision>);
    fn set_end_date(&mut self, date: Option<DateWithPrecision>);
    fn set_start_location(&mut self, location: Option<Location>);
    fn set_current_location(&mut self, location: Option<Location>);
}

impl ArtistActiveModelExt for artist::ActiveModel {
    fn set_start_date(&mut self, date: Option<DateWithPrecision>) {
        self.start_date = Set(date.map(|date| date.value));
        self.start_date_precision = Set(date.map(|date| date.precision));
    }

    fn set_end_date(&mut self, date: Option<DateWithPrecision>) {
        self.end_date = Set(date.map(|date| date.value));
        self.end_date_precision = Set(date.map(|date| date.precision));
    }

    fn set_start_location(&mut self, location: Option<Location>) {
        let location = location.unwrap_or_default();
        self.start_location_country = Set(location.country.map(Into::into));
        self.start_location_province = Set(location.province.map(Into::into));
        self.start_location_city = Set(location.city.map(Into::into));
    }

    fn set_current_location(&mut self, location: Option<Location>) {
        let location = location.unwrap_or_default();
        self.current_location_country = Set(location.country.map(Into::into));
        self.current_location_province = Set(location.province.map(Into::into));
        self.current_location_city = Set(location.city.map(Into::into));
    }
}

async fn validate_memberships(
    db: &impl ConnectionTrait,
    artist_type: ArtistType,
    memberships: &[NewMembership],
) -> Result<(), MutationError> {
    if memberships.is_empty() {
        return Ok(());
    }
    let (expected, message) = match artist_type {
        ArtistType::Solo => (
            ArtistType::Multiple,
            "Each group must reference an existing group artist",
        ),
        ArtistType::Multiple => (
            ArtistType::Solo,
            "Each member must reference an existing individual artist",
        ),
        ArtistType::Unknown => {
            return Err(memberships_require_known_artist_type().into());
        }
    };
    let ids = memberships.iter().map(|row| row.artist_id);
    let count = artist::Entity::find()
        .filter(artist::Column::Id.is_in(ids))
        .filter(artist::Column::ArtistType.eq(expected))
        .count(db)
        .await
        .db_context("check artist membership types")?;
    if usize::try_from(count) == Ok(memberships.len()) {
        return Ok(());
    }
    Err(ValidationError::new(message).into())
}

#[fastrace::trace(name = "artist.validate_correction_references")]
pub(crate) async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewArtist,
) -> Result<(), MutationError> {
    let aliases = input.aliases.iter().flatten().copied();
    if !references_exist(db, artist::Column::Id, aliases).await? {
        return Err(ValidationError::new(
            "An artist alias references a missing artist",
        )
        .into());
    }

    let memberships = input.memberships.as_deref().unwrap_or_default();
    validate_memberships(db, input.artist_type, memberships).await?;

    let languages = input
        .localized_names
        .as_deref()
        .unwrap_or_default()
        .iter()
        .map(|name| name.language_id);

    if !references_exist(db, language::Column::Id, languages).await? {
        return Err(ValidationError::new(
            "An artist localized name references a missing language",
        )
        .into());
    }

    let roles = memberships
        .iter()
        .flat_map(|membership| membership.roles.iter().copied());

    if !references_exist(db, credit_role::Column::Id, roles).await? {
        return Err(ValidationError::new(
            "An artist membership references a missing role",
        )
        .into());
    }

    Ok(())
}

#[infra_db::observe("artist.insert_with_relations")]
async fn create_artist(
    data: &NewArtist,
    conn: &DatabaseTransaction,
) -> Result<artist::Model, DatabaseError> {
    let mut row = artist::ActiveModel {
        name: Set(data.name.to_string()),
        artist_type: Set(data.artist_type),
        text_alias: data.text_aliases.as_ref().map_or(NotSet, |aliases| {
            Set(Some(aliases.iter().map(ToString::to_string).collect()))
        }),
        ..Default::default()
    };
    row.set_start_date(data.start_date);
    row.set_end_date(data.end_date);
    row.set_start_location(data.start_location.clone());
    row.set_current_location(data.current_location.clone());
    let artist = row.insert(conn).await?;

    let aliases = data.aliases.as_deref().unwrap_or_default();
    try_join!(
        async {
            if let Some(changes) = AliasChanges::between(&[], aliases) {
                changes.apply(conn, artist.id).await?;
            }
            Ok(())
        },
        relations::apply_link_changes(
            conn,
            artist.id,
            &[],
            data.links.as_deref().unwrap_or_default()
        ),
        relations::apply_localized_name_changes(
            conn,
            artist.id,
            Vec::new(),
            data.localized_names
                .iter()
                .flatten()
                .map(|row| (row.language_id, row.name.as_str()))
        )
        .err_into(),
        relations::create_memberships(
            conn,
            artist.id,
            data.artist_type,
            data.memberships.as_deref().unwrap_or_default()
        ),
    )?;
    Ok(artist)
}

/// Creates an artist and its relationships in the caller's transaction.
pub async fn create(
    tx: &DatabaseTransaction,
    data: &NewArtist,
) -> Result<i32, MutationError> {
    infra_db::trace("artist.create", async {
        data.validate(None)?;
        lock_rows(tx, artist::Column::Id, data.related_artist_ids())
            .await
            .db_context("lock related artists for creation")?;
        validate_references(tx, data).await?;
        Ok(create_artist(data, tx).await?.id)
    })
    .await
}
