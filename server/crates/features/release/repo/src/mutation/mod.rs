use domain::validation::ValidationError;
use entity::{credit_role, label, language, song};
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
pub(super) mod mapper;
mod track;

use artist::create_release_artist;
pub(super) use catalog_number::create_release_catalog_number;
pub(super) use credit::create_release_credit;
pub(super) use disc::insert_missing_discs;
pub(super) use event::update_release_events;
use link::create_release_link;
use localized_title::create_release_localized_title;
pub(super) use localized_title::localized_title_rows;
pub use release_core::{
    CatalogNumberInput, CreditInput, CreditScope, DiscInput, NewLocalizedTitle,
    NewRelease, Snapshot, Track, TrackInput,
};
pub(super) use track::create_release_track;

#[infra_db::observe("release.insert_with_relations")]
async fn create_release_with_relations(
    snapshot: &Snapshot,
    tx: &DatabaseTransaction,
) -> Result<i32, DatabaseError> {
    let release = mapper::release(snapshot).insert(tx).await?;

    tokio::try_join!(
        create_release_artist(release.id, snapshot.artists(), tx),
        create_release_catalog_number(
            release.id,
            snapshot.catalog_numbers(),
            tx
        ),
        create_release_credit(release.id, snapshot.credits(), tx),
        update_release_events(tx, release.id, &[], snapshot.release_events()),
        create_release_link(release.id, snapshot.links(), tx),
        create_release_localized_title(
            release.id,
            snapshot.localized_titles(),
            tx
        )
    )?;

    let disc_ids =
        insert_missing_discs(release.id, snapshot.discs(), tx).await?;
    create_release_track(release.id, snapshot.tracks(), &disc_ids, tx).await?;

    Ok(release.id)
}

#[fastrace::trace(name = "release.correction_validate_references")]
pub async fn validate_references(
    db: &impl ConnectionTrait,
    snapshot: &Snapshot,
) -> Result<(), MutationError> {
    if !references_exist(db, entity::artist::Column::Id, snapshot.artist_ids())
        .await?
    {
        return Err(ValidationError::new(
            "Release refers to an unknown artist",
        )
        .into());
    }
    if !references_exist(db, credit_role::Column::Id, snapshot.role_ids())
        .await?
    {
        return Err(ValidationError::new(
            "Release refers to an unknown credit role",
        )
        .into());
    }
    if !references_exist(db, label::Column::Id, snapshot.label_ids()).await? {
        return Err(
            ValidationError::new("Release refers to an unknown label").into()
        );
    }
    if !references_exist(db, entity::event::Column::Id, snapshot.event_ids())
        .await?
    {
        return Err(
            ValidationError::new("Release refers to an unknown event").into()
        );
    }
    if !references_exist(db, language::Column::Id, snapshot.language_ids())
        .await?
    {
        return Err(ValidationError::new(
            "Release refers to an unknown language",
        )
        .into());
    }
    if !references_exist(db, song::Column::Id, snapshot.song_ids()).await? {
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
        let snapshot = Snapshot::try_from(data)?;
        validate_references(tx, &snapshot).await?;
        Ok(create_release_with_relations(&snapshot, tx).await?)
    })
    .await
}
