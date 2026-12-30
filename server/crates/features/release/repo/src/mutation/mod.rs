use domain::validation::ValidationError;
use entity::{credit_role, label, language, release_alternative_title, song};
use infra_db::error::{DatabaseError, MutationError};
use infra_db::query::references_exist;
use infra_db::{AliasTable, DatabaseTransaction};
use sea_orm::{ActiveModelTrait, ConnectionTrait};

mod alternative_title;
mod artist;
mod catalog_number;
mod credit;
mod disc;
mod event;
mod link;
pub(super) mod mapper;
mod track;

use alternative_title::create_localized_titles;
pub(super) use alternative_title::localized_title_rows;
use artist::create_release_artist;
pub(super) use catalog_number::create_release_catalog_number;
pub(super) use credit::create_release_credit;
pub(super) use disc::insert_missing_discs;
pub(super) use event::update_release_events;
use link::create_release_link;
pub use release_core::{
    CatalogNumberInput, CreditInput, CreditScope, DiscInput, NewLocalizedTitle,
    NewRelease, Snapshot, Track, TrackInput,
};
pub(super) use track::create_release_track;

pub(crate) const SEARCH_TERMS: AliasTable<release_alternative_title::Column> =
    AliasTable {
        owner: release_alternative_title::Column::ReleaseId,
        position: release_alternative_title::Column::Position,
        text: release_alternative_title::Column::Title,
        search_key: release_alternative_title::Column::SearchKey,
    };

#[infra_db::observe("release.insert_with_relations")]
async fn create_release_with_relations(
    snapshot: &Snapshot,
    tx: &DatabaseTransaction,
) -> Result<i32, DatabaseError> {
    let release = mapper::release(snapshot)?.insert(tx).await?;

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
        create_localized_titles(
            release.id,
            snapshot.localized_titles().iter(),
            tx
        ),
        SEARCH_TERMS.apply(tx, release.id, &[], snapshot.search_terms())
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
