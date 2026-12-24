use std::time::Duration;

use anyhow::{Context, Result};
use correction_core::NewSubmission;
use entity::enums::EntityType;
use infra_testing::MockUser;
use serde_json::json;
use tokio::time::timeout;

use super::find_pending;
use crate::infra::integration_test::fixture::MockSong;
use crate::infra::integration_test::test_connection;

#[tokio::test]
async fn a_second_proposal_for_the_same_song_can_commit_before_the_first()
-> Result<()> {
    let conn = test_connection().await?;
    let author = MockUser::with_label("author").insert(&conn).await?;
    let song = MockSong::titled("Original").insert(&conn).await?;
    let proposal = |title: &str| NewSubmission {
        author_id: author.id,
        description: String::new(),
        baseline_snapshot: json!({"title": "Original"}),
        proposed_snapshot: json!({"title": title}),
    };

    let first = conn.begin().await?;
    let first_id = proposal("First")
        .create_pending(&first, EntityType::Song, song.id)
        .await?;
    let second = conn.begin().await?;
    let second_id = timeout(
        Duration::from_secs(5),
        proposal("Second").create_pending(&second, EntityType::Song, song.id),
    )
    .await
    .context(
        "a new proposal should not wait for another proposal to commit",
    )??;
    second.commit().await?;
    first.commit().await?;

    assert_ne!(first_id, second_id);
    for id in [first_id, second_id] {
        let pending =
            find_pending(&conn, EntityType::Song, song.id, id).await?;
        assert_eq!(pending.map(|row| row.id), Some(id));
    }
    Ok(())
}
