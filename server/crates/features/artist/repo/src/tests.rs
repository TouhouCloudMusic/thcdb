use anyhow::{Context, Result};
use artist_core::{ArtistDraft, ArtistForm, NewArtist, Snapshot};
use catalog_model::input::Edit;
use domain::correction::{ApplyOutcome, SubmittedChanges};
use entity::artist_alternative_name::{Column, Entity};
use infra_testing::test_connection;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde_json::json;

use crate::{correction, find, mutation};

#[tokio::test]
async fn editing_text_aliases_preserves_unchanged_rows_and_localized_names()
-> Result<()> {
    let db = test_connection().await;
    let tx = db.begin().await?;
    let data = |text_aliases: &[&str]| {
        serde_json::from_value::<ArtistForm>(json!({
            "name": "Artist with alternative names",
            "artist_type": "Solo",
            "text_aliases": text_aliases,
            "localized_names": [{"language_id": 8, "name": "初名"}],
        }))
    };

    let artist =
        NewArtist::try_from(data(&["Zulu", "Alpha", "Zulu", "Tail"])?)?;
    let artist_id = mutation::create(&tx, &artist).await?;
    tx.commit().await?;

    let rows = || {
        Entity::find()
            .filter(Column::ArtistId.eq(artist_id))
            .filter(Column::LanguageId.is_null())
            .order_by_asc(Column::Position)
            .all(&db)
    };
    let edit = async |aliases: &[&str]| -> Result<()> {
        let tx = db.begin().await?;
        let baseline = correction::load(&tx, artist_id)
            .await?
            .context("artist baseline")?;
        let draft = ArtistDraft::try_from(Edit {
            id: artist_id,
            input: data(aliases)?,
        })?;
        let proposed = Snapshot::from(draft);
        let outcome = correction::apply(
            &tx,
            SubmittedChanges {
                entity_id: artist_id,
                baseline_snapshot: serde_json::to_value(baseline)?,
                proposed_snapshot: serde_json::to_value(proposed)?,
            },
        )
        .await?;
        assert_eq!(outcome, ApplyOutcome::Applied);
        tx.commit().await?;
        Ok(())
    };

    let before = rows().await?;
    edit(&["Zulu", "りんご", "Zulu"]).await?;
    let after = rows().await?;
    assert_eq!(after.len(), 3);
    assert_eq!(after[0], before[0]);
    assert_eq!(after[1].name, "りんご");
    assert_eq!(after[1].search_key, "リンゴ");
    assert_eq!(after[2], before[2]);

    edit(&[]).await?;
    let artist = find::find_one(&db, artist_id, None, None)
        .await?
        .context("artist after clearing text aliases")?;
    assert_eq!(artist.localized_names.len(), 1);
    assert_eq!(artist.localized_names[0].name, "初名");
    assert_eq!(artist.localized_names[0].language.code, "jpn");
    assert!(serde_json::to_value(artist)?.get("text_aliases").is_none());
    Ok(())
}
