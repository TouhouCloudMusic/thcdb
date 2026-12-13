use anyhow::{Context, Result};
use artist_repo::model::CreditedArtist;
use entity::{release_artist, song, song_artist};
use infra_testing::release::insert_release_with_tracks;
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter};
use song_repo::list::load;

use crate::infra::integration_test::fixture::{MockArtist, MockSong};

async fn insert_releases(
    tx: &impl ConnectionTrait,
    track_song_ids: [i32; 3],
    own_artist_id: i32,
    release_artist_id: i32,
) -> Result<Vec<i32>> {
    let solo = [(own_artist_id, Some("Release alias"), Some(" feat. "))];
    let duet = [
        (release_artist_id, Some("Release alias"), Some(" feat. ")),
        (own_artist_id, None, None),
    ];
    let date = Some("2020-01-01".parse()?);
    let mut release_ids = Vec::new();
    for (title, date, artists) in [
        ("Undated release", None, solo.as_slice()),
        ("First dated release", date, duet.as_slice()),
        ("Same date later ID", date, solo.as_slice()),
    ] {
        let release = insert_release_with_tracks(
            tx,
            title,
            date,
            track_song_ids.into_iter().map(|song_id| (song_id, None)),
        )
        .await?;
        release_ids.push(release.id);
        release_artist::Entity::insert_many((0..).zip(artists).map(
            |(position, &(artist_id, credit_name, join_phrase))| {
                release_artist::ActiveModel {
                    release_id: Set(release.id),
                    artist_id: Set(artist_id),
                    position: Set(position),
                    credit_name: Set(credit_name.map(str::to_owned)),
                    join_phrase: Set(join_phrase.map(str::to_owned)),
                }
            },
        ))
        .exec(tx)
        .await?;
    }
    Ok(release_ids)
}

#[tokio::test]
async fn song_artists_take_precedence_over_the_first_release_artists()
-> Result<()> {
    let conn = infra_testing::test_connection().await;
    let tx = conn.begin().await?;
    let own_artist = MockArtist::named("Song artist").insert(&tx).await?;
    let release_artist =
        MockArtist::named("Release artist").insert(&tx).await?;
    let own = MockSong::titled("Song with its own artist")
        .insert(&tx)
        .await?;
    let fallback = MockSong::titled("Song using release artists")
        .insert(&tx)
        .await?;
    let standalone = MockSong::titled("Song without a release")
        .insert(&tx)
        .await?;
    song_artist::Entity::insert(song_artist::ActiveModel {
        song_id: Set(own.id),
        artist_id: Set(own_artist.id),
        position: Set(0),
        credit_name: Set(Some("Song alias".to_owned())),
        join_phrase: Set(None),
    })
    .exec(&tx)
    .await?;

    let release_ids = insert_releases(
        &tx,
        [own.id, fallback.id, fallback.id],
        own_artist.id,
        release_artist.id,
    )
    .await?;

    let loaded = load(
        song::Entity::find().filter(song::Column::Id.is_in([
            own.id,
            fallback.id,
            standalone.id,
        ])),
        &tx,
    )
    .await?;
    let standalone_listing = loaded
        .iter()
        .find(|song| song.id == standalone.id)
        .context("standalone song is listed")?;
    let fallback_listing = loaded
        .iter()
        .find(|song| song.id == fallback.id)
        .context("song using release artists is listed")?;
    let own_listing = loaded
        .iter()
        .find(|song| song.id == own.id)
        .context("song with its own artist is listed")?;
    assert_eq!(standalone_listing.artists.as_slice(), &[]);
    assert!(standalone_listing.releases.is_empty());
    assert_eq!(
        fallback_listing.artists,
        [
            CreditedArtist {
                id: release_artist.id,
                name: release_artist.name,
                credit_name: Some("Release alias".to_owned()),
                join_phrase: Some(" feat. ".to_owned()),
            },
            CreditedArtist {
                id: own_artist.id,
                name: own_artist.name.clone(),
                credit_name: None,
                join_phrase: None,
            }
        ]
    );
    assert_eq!(
        own_listing.artists,
        [CreditedArtist {
            id: own_artist.id,
            name: own_artist.name,
            credit_name: Some("Song alias".to_owned()),
            join_phrase: None,
        }]
    );
    assert_eq!(
        fallback_listing
            .releases
            .iter()
            .map(|release| release.id)
            .collect::<Vec<_>>(),
        [release_ids[1], release_ids[2], release_ids[0]]
    );
    assert_eq!(own_listing.releases.len(), release_ids.len());
    tx.rollback().await?;
    Ok(())
}
