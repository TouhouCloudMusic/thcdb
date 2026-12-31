use anyhow::{Context, Result};
use artist_core::{ArtistDraft, ArtistForm, NewArtist, Snapshot};
use catalog_model::input::Edit;
use domain::correction::{ApplyOutcome, SubmittedChanges};
use infra_testing::test_connection;
use serde_json::json;

use crate::{correction, find, mutation};

#[tokio::test]
async fn edited_text_aliases_are_searchable_and_clearing_them_keeps_localized_names()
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

    edit(&["Zulu", "りんご", "Zulu"]).await?;
    let artist = find::find_many(&db, "リンゴ", None, None)
        .await?
        .into_iter()
        .find(|artist| artist.id == artist_id)
        .context("the edited alias should match a katakana search")?;
    assert_eq!(artist.text_aliases, ["Zulu", "りんご", "Zulu"]);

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
