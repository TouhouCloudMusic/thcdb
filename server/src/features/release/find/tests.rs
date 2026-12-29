use std::collections::HashMap;

use anyhow::{Context, Result};
use entity::credit_role;
use infra_db::SeaOrmRepository;
use release_repo::{FindReleaseFilter, find_one, mutation};
use sea_orm::ActiveValue::Set;
use sea_orm::EntityTrait;
use serde_json::json;

use crate::infra::integration_test::fixture::{MockArtist, MockSong};
use crate::infra::integration_test::test_connection;

#[tokio::test]
async fn loading_a_release_keeps_artists_on_their_tracks_and_credits()
-> Result<()> {
    let repo = SeaOrmRepository::new(test_connection().await?);
    let tx = repo.begin_tx().await?;
    let conn = tx.conn();
    let artist = MockArtist::named("Release artist").insert(conn).await?;
    let guest = MockArtist::named("Guest").insert(conn).await?;
    let producer = MockArtist::named("Producer").insert(conn).await?;
    let song = MockSong::titled("Repeated song").insert(conn).await?;
    let role_id = credit_role::Entity::insert(credit_role::ActiveModel {
        name: Set("Production".to_owned()),
        short_description: Set(String::new()),
        description: Set(String::new()),
        ..Default::default()
    })
    .exec(conn)
    .await?
    .last_insert_id;
    let release = serde_json::from_value(json!({
        "title": "Guest appearances",
        "release_type": "Album",
        "artists": [{"artist_id": artist.id}],
        "credits": [{"artist_id": producer.id, "role_id": role_id}],
        "discs": [{"name": "Disc A"}],
        "tracks": [
            {"song_id": song.id, "disc_index": 0, "artists": [{"artist_id": artist.id}]},
            {"song_id": song.id, "disc_index": 0, "artists": [{"artist_id": guest.id}]},
            {"song_id": song.id, "disc_index": 0, "artists": []},
        ],
        "catalog_numbers": [], "release_events": [], "localized_titles": [], "links": [],
    }))?;
    let id = mutation::create(conn, release).await?;

    let languages = HashMap::new();
    let detail =
        find_one(conn, FindReleaseFilter::Id(id), || async { Ok(&languages) })
            .await?
            .context("the release should be visible in its transaction")?;

    assert_eq!(detail.artists.len(), 1);
    assert_eq!(detail.artists[0].id, artist.id);
    assert_eq!(detail.credits.len(), 1);
    assert_eq!(detail.credits[0].artist.id, producer.id);
    let tracks = detail
        .tracks
        .iter()
        .map(|track| {
            let artists =
                track.artists.iter().map(|a| a.id).collect::<Vec<_>>();
            (track.song.id, artists)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        tracks,
        [
            (song.id, vec![artist.id]),
            (song.id, vec![guest.id]),
            (song.id, vec![]),
        ]
    );
    tx.rollback().await?;
    Ok(())
}
