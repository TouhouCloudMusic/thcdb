use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::value::LocalizedName;
use domain::date::DateRange;
use domain::location::Location;
use entity::{artist, artist_link, artist_localized_name};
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
    let localized_names = artist_localized_name::Entity::find()
        .filter(artist_localized_name::Column::ArtistId.eq(id))
        .all(db)
        .await?;
    let memberships = memberships::load_snapshot(db, &row).await?;

    let id = row.id;
    warn_invalid_ident("artist", id, "name", &row.name);
    for alias in row.text_alias.iter().flatten() {
        warn_invalid_ident("artist", id, "text_alias", alias);
    }

    let links = links
        .into_iter()
        .enumerate()
        .map(|(index, link)| {
            warn_invalid_link("artist", id, index, &link.url);
            link.url
        })
        .collect();

    let localized_names = localized_names
        .into_iter()
        .map(|row| {
            warn_invalid_ident("artist", id, "localized_names", &row.name);
            LocalizedName {
                language_id: row.language_id,
                name: row.name,
            }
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
            .text_alias(row.text_alias.unwrap_or_default())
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
            .localized_names(localized_names)
            .memberships(memberships)
            .build(),
    ))
}
