use anyhow::Context;
use domain::correction::{ApplyOutcome, SubmittedChanges};
use entity::enums::{DatePrecision, ReleaseType};
use entity::{credit_role, label};
use googletest::assert_that;
use infra_db::search_key;
use json_matcher::matches_json;
use release_repo::mutation::{
    self, CatalogNumberInput, CreditInput, DiscInput, NewRelease, TrackInput,
};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;
use serde_json::json;

use super::diff_snapshots;
use crate::infra::integration_test::fixture::{MockArtist, MockSong};
use crate::infra::integration_test::test_connection;

fn release() -> NewRelease {
    NewRelease {
        title: catalog_model::input::EntityIdent::try_new(
            "Snapshot test release",
        )
        .expect("a short nonblank release title is valid"),
        release_type: ReleaseType::Album,
        release_date: None,
        recording_period: None,
        artists: Vec::new(),
        catalog_numbers: Vec::new(),
        credits: Vec::new(),
        discs: vec![DiscInput {
            id: None,
            name: None,
        }],
        release_events: Vec::new(),
        localized_titles: Vec::new(),
        search_terms: None,
        links: Vec::new().into(),
        tracks: Vec::new(),
    }
}

async fn edit_release(
    tx: &infra_db::DatabaseTransaction,
    release: NewRelease,
    edit: impl FnOnce(&mut NewRelease),
) -> anyhow::Result<(serde_json::Value, serde_json::Value)> {
    let id = mutation::create(tx, release).await?;
    let baseline = release_repo::correction::load(tx, id)
        .await?
        .context("created release should have a snapshot")?;
    let before = serde_json::to_value(&baseline)?;
    let mut draft = serde_json::from_value(before.clone())?;
    edit(&mut draft);
    let proposed = baseline.from_draft(draft)?;
    let changes = SubmittedChanges {
        entity_id: id,
        baseline_snapshot: before.clone(),
        proposed_snapshot: serde_json::to_value(proposed)?,
    };
    assert_eq!(
        release_repo::correction::apply(tx, changes)
            .await
            .map_err(anyhow::Error::from_boxed)?,
        ApplyOutcome::Applied
    );
    let after = release_repo::correction::load(tx, id)
        .await?
        .context("updated release should have a snapshot")?;
    Ok((before, serde_json::to_value(after)?))
}

#[tokio::test]
async fn reordering_release_tracks_preserves_disc_references_and_appears_in_the_diff()
-> anyhow::Result<()> {
    let conn = test_connection().await?;
    let tx = conn.begin().await?;
    let artist = MockArtist::named("Snapshot credit artist")
        .insert(&tx)
        .await?;
    let role = credit_role::Entity::insert(credit_role::ActiveModel {
        id: NotSet,
        name: Set("Snapshot credit role".to_owned()),
        short_description: Set("Role summary".to_owned()),
        description: Set("Role description".to_owned()),
    })
    .exec_with_returning(&tx)
    .await?;
    let song_a = MockSong::titled("Track A").insert(&tx).await?;
    let song_b = MockSong::titled("Track B").insert(&tx).await?;
    let mut release = release();
    release.discs.resize(
        257,
        DiscInput {
            id: None,
            name: None,
        },
    );
    release.tracks = [(song_a.id, 0), (song_b.id, 256)]
        .map(|(song_id, disc_index)| TrackInput {
            id: None,
            song_id,
            disc_index,
            track_number: None,
            display_title: None,
            duration: None,
            artists: Vec::new(),
        })
        .into();
    release.credits.push(CreditInput {
        artist_id: artist.id,
        role_id: role.id,
        on: Some(vec![0]).into(),
    });

    let (before, after) = edit_release(&tx, release, |proposed| {
        proposed.tracks.reverse();
    })
    .await?;
    let diff = diff_snapshots(&before, &after);

    assert_that!(
        &before,
        matches_json!({
            "credits": [{"on": [0]}],
            "tracks": [
                {"song_id": song_a.id, "disc_index": 0},
                {"song_id": song_b.id, "disc_index": 256},
            ],
        }),
    );

    let mut expected_after = before.clone();
    expected_after["tracks"] =
        json!([before["tracks"][1], before["tracks"][0]]);
    assert_eq!(after, expected_after);

    assert_eq!(
        serde_json::to_value(diff)?,
        json!([{"path": "tracks", "before": before["tracks"], "after": after["tracks"]}]),
    );

    tx.rollback().await?;
    Ok(())
}

#[tokio::test]
async fn changing_only_a_catalog_number_label_appears_in_the_release_diff()
-> anyhow::Result<()> {
    let conn = test_connection().await?;
    let tx = conn.begin().await?;
    let name = "Snapshot test label";
    let label = label::Entity::insert(label::ActiveModel {
        id: NotSet,
        name: Set(name.to_owned()),
        search_key: Set(search_key(name)?),
        founded_date: Set(None),
        founded_date_precision: Set(DatePrecision::Day),
        dissolved_date: Set(None),
        dissolved_date_precision: Set(DatePrecision::Day),
    })
    .exec_with_returning(&tx)
    .await?;
    let mut release = release();
    release.catalog_numbers.push(CatalogNumberInput {
        catalog_number: "CAT-001".to_owned(),
        label_id: None,
    });

    let (before, after) = edit_release(&tx, release, |proposed| {
        proposed.catalog_numbers[0].label_id = Some(label.id);
    })
    .await?;
    let diff = diff_snapshots(&before, &after);

    assert_eq!(
        serde_json::to_value(diff)?,
        json!([{
            "path": "catalog_numbers",
            "before": [{"catalog_number": "CAT-001", "label_id": null}],
            "after": [{"catalog_number": "CAT-001", "label_id": label.id}],
        }]),
    );

    tx.rollback().await?;
    Ok(())
}
