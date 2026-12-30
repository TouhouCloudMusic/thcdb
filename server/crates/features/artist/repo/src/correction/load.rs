use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use domain::date::DateRange;
use domain::location::Location;
use entity::{artist, artist_alternative_name, artist_link};
use infra_db::error::DatabaseError;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder,
};

use super::Snapshot;
use crate::{aliases, memberships};

#[infra_db::observe("artist.load_correction_snapshot")]
pub async fn load(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Option<Snapshot>, DatabaseError> {
    let Some(row) = artist::Entity::find_by_id(id).one(db).await? else {
        return Ok(None);
    };

    let aliases = aliases::load_ids_by_artist(db, &[id])
        .await?
        .remove(&id)
        .unwrap_or_default();
    let links = artist_link::Entity::find()
        .filter(artist_link::Column::ArtistId.eq(id))
        .order_by_asc(artist_link::Column::Position)
        .all(db)
        .await?;
    let alternative_names = artist_alternative_name::Entity::find()
        .filter(artist_alternative_name::Column::ArtistId.eq(id))
        .order_by_asc(artist_alternative_name::Column::Position)
        .all(db)
        .await?;
    let memberships = memberships::load_snapshot(db, &row).await?;

    let id = row.id;
    warn_invalid_ident("artist", id, "name", &row.name);
    let (text_alias, localized_names) =
        crate::read_model::split_alternative_names(alternative_names);

    let links = links
        .into_iter()
        .enumerate()
        .map(|(index, link)| {
            warn_invalid_link("artist", id, index, &link.url);
            link.url
        })
        .collect();

    let dates = DateRange {
        start: row.start_date.zip(row.start_date_precision).map(Into::into),
        end: row.end_date.zip(row.end_date_precision).map(Into::into),
    };

    Ok(Some(
        Snapshot::builder()
            .name(row.name)
            .artist_type(row.artist_type)
            .text_alias(text_alias)
            .dates(dates)
            .start_location(Location::new_unchecked(
                row.start_location_country,
                row.start_location_province,
                row.start_location_city,
            ))
            .current_location(Location::new_unchecked(
                row.current_location_country,
                row.current_location_province,
                row.current_location_city,
            ))
            .aliases(aliases)
            .links(links)
            .localized_names(localized_names.into())
            .memberships(memberships)
            .build(),
    ))
}
