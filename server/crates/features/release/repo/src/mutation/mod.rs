use domain::validation::ValidationError;
use entity::{credit_role, label, language, release, song};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, MutationError};
use infra_db::query::references_exist;
use sea_orm::{ActiveModelTrait, ConnectionTrait};

mod artist;
mod catalog_number;
mod credit;
mod disc;
mod event;
mod link;
mod localized_title;
mod mapper;
mod model;
mod snapshot;
mod track;

use artist::create_release_artist;
pub(super) use catalog_number::create_release_catalog_number;
pub(super) use credit::create_release_credit;
pub(super) use disc::insert_missing_discs;
pub(super) use event::update_release_events;
use link::create_release_link;
use localized_title::create_release_localized_title;
pub(super) use localized_title::localized_title_rows;
pub use model::{
    CatalogNumberInput, CreditInput, CreditScope, DiscInput, NewLocalizedTitle,
    NewRelease, Track, TrackInput,
};
pub use snapshot::{EditData, Snapshot};
pub(super) use track::create_release_track;

#[infra_db::observe("release.insert_with_relations")]
async fn create_release_with_relations(
    data: &Snapshot,
    tx: &DatabaseTransaction,
) -> Result<i32, DatabaseError> {
    let release = release::ActiveModel::from(data).insert(tx).await?;

    tokio::try_join!(
        create_release_artist(release.id, &data.artists, tx),
        create_release_catalog_number(release.id, &data.catalog_numbers, tx),
        create_release_credit(release.id, &data.credits, tx),
        update_release_events(tx, release.id, &[], &data.release_events),
        create_release_link(release.id, &data.links, tx),
        create_release_localized_title(release.id, &data.localized_titles, tx)
    )?;

    let disc_ids = insert_missing_discs(release.id, &data.discs, tx).await?;
    create_release_track(release.id, &data.tracks, &disc_ids, tx).await?;

    Ok(release.id)
}

#[fastrace::trace(name = "release.correction_validate_references")]
pub(crate) async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewRelease,
) -> Result<(), MutationError> {
    let artist_ids = input
        .artists
        .iter()
        .map(|artist| artist.artist_id)
        .chain(input.credits.iter().map(|credit| credit.artist_id))
        .chain(
            input
                .tracks
                .iter()
                .flat_map(|track| &track.artists)
                .map(|artist| artist.artist_id),
        );
    if !references_exist(db, entity::artist::Column::Id, artist_ids).await? {
        return Err(ValidationError::new(
            "Release refers to an unknown artist",
        )
        .into());
    }
    let role_ids = input.credits.iter().map(|credit| credit.role_id);
    if !references_exist(db, credit_role::Column::Id, role_ids).await? {
        return Err(ValidationError::new(
            "Release refers to an unknown credit role",
        )
        .into());
    }
    let label_ids = input
        .catalog_nums
        .iter()
        .filter_map(|number| number.label_id);
    if !references_exist(db, label::Column::Id, label_ids).await? {
        return Err(
            ValidationError::new("Release refers to an unknown label").into()
        );
    }
    let event_ids = input.events.iter().copied();
    if !references_exist(db, entity::event::Column::Id, event_ids).await? {
        return Err(
            ValidationError::new("Release refers to an unknown event").into()
        );
    }
    let language_ids =
        input.localized_titles.iter().map(|title| title.language_id);
    if !references_exist(db, language::Column::Id, language_ids).await? {
        return Err(ValidationError::new(
            "Release refers to an unknown language",
        )
        .into());
    }
    let song_ids = input.tracks.iter().map(|track| track.song_id);
    if !references_exist(db, song::Column::Id, song_ids).await? {
        return Err(
            ValidationError::new("Release refers to an unknown song").into()
        );
    }
    Ok(())
}

/// Creates a release and its relationships in the caller's transaction.
pub async fn create(
    tx: &DatabaseTransaction,
    data: NewRelease,
) -> Result<i32, MutationError> {
    infra_db::trace("release.create", async {
        data.validate(None)?;
        validate_references(tx, &data).await?;
        Ok(create_release_with_relations(&data.into(), tx).await?)
    })
    .await
}
