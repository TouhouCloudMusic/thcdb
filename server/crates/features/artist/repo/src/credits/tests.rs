use anyhow::Context;
use chrono::NaiveDate;
use domain::credit_role::CreditRoleRef;
use entity::enums::ArtistType;
use entity::{
    artist, credit_role, release, release_artist, release_credit, song,
    song_credit,
};
use infra_db::{DatabaseConnection, SeaOrmRepository, search_key};
use infra_testing::release::{
    insert_disc, insert_release, insert_release_with_tracks, insert_tracks,
};
use infra_testing::test_connection;
use itertools::Itertools;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;
use serde_json::json;

use super::*;
use crate::model::{
    ArtistCreditScope, ArtistCreditSort, ArtistCredits, ArtistSongCredit,
    CreditQuery, Disc,
};

mod stable_cursor;

async fn insert_song(
    db: &DatabaseConnection,
    title: &str,
) -> anyhow::Result<song::Model> {
    Ok(song::Entity::insert(song::ActiveModel {
        id: NotSet,
        title: Set(title.to_owned()),
        search_key: Set(search_key(title)?),
    })
    .exec_with_returning(db)
    .await?)
}

async fn insert_artist(
    db: &DatabaseConnection,
    name: &str,
) -> anyhow::Result<artist::Model> {
    Ok(artist::Entity::insert(artist::ActiveModel {
        name: Set(name.to_owned()),
        search_key: Set(search_key(name)?),
        artist_type: Set(ArtistType::Solo),
        ..Default::default()
    })
    .exec_with_returning(db)
    .await?)
}

async fn insert_credit_roles(
    db: &DatabaseConnection,
    fixture_id: i32,
    count: u8,
) -> anyhow::Result<Vec<credit_role::Model>> {
    let mut roles = Vec::with_capacity(count.into());
    for index in 0..count {
        let name = format!("artist credit test {fixture_id} role {index}");
        roles.push(
            credit_role::Entity::insert(credit_role::ActiveModel {
                id: NotSet,
                name: Set(name.clone()),
                short_description: Set(format!("{name} short")),
                description: Set(format!("{name} description")),
            })
            .exec_with_returning(db)
            .await?,
        );
    }
    Ok(roles)
}

async fn insert_release_credits(
    db: &DatabaseConnection,
    artist_id: i32,
    credits: &[(i32, i32)],
) -> anyhow::Result<()> {
    release_credit::Entity::insert_many(credits.iter().map(
        |&(release_id, role_id)| release_credit::ActiveModel {
            id: NotSet,
            artist_id: Set(artist_id),
            release_id: Set(release_id),
            role_id: Set(role_id),
            on: Set(None),
        },
    ))
    .exec(db)
    .await?;
    Ok(())
}

async fn insert_song_credits(
    db: &DatabaseConnection,
    song_id: i32,
    credits: &[(i32, Option<i32>)],
) -> anyhow::Result<()> {
    let rows = (0..).zip(credits).map(|(position, &(artist_id, role_id))| {
        song_credit::ActiveModel {
            song_id: Set(song_id),
            artist_id: Set(artist_id),
            role_id: Set(role_id),
            position: Set(position),
            id: NotSet,
        }
    });
    song_credit::Entity::insert_many(rows).exec(db).await?;
    Ok(())
}

type ReleaseSpec<'a> = (&'a str, Option<NaiveDate>, Vec<(i32, &'a str)>);

async fn insert_releases(
    db: &DatabaseConnection,
    specs: &[ReleaseSpec<'_>],
) -> anyhow::Result<Vec<release::Model>> {
    let mut releases = Vec::with_capacity(specs.len());
    for (title, date, tracks) in specs {
        let tracks = tracks.iter().map(|&(id, number)| (id, Some(number)));
        releases
            .push(insert_release_with_tracks(db, title, *date, tracks).await?);
    }
    Ok(releases)
}

fn role_ids(roles: &[CreditRoleRef]) -> Vec<i32> {
    roles.iter().map(|role| role.id).sorted_unstable().collect()
}

fn release_ids(page: &ArtistCredits) -> Vec<i32> {
    page.release
        .iter()
        .map(|credit| credit.release.release_id)
        .collect()
}

fn song_ids(page: &ArtistCredits) -> Vec<i32> {
    page.song.iter().map(|song| song.song_id).collect()
}

fn assert_credit_page(
    page: &ArtistCredits,
    release: Option<(i32, &[i32])>,
    songs: &[(i32, &[i32])],
) {
    if let Some((id, roles)) = release {
        assert_eq!(release_ids(page), [id]);
        assert_eq!(role_ids(&page.release[0].roles), roles);
    } else {
        assert!(page.release.is_empty());
    }

    assert_eq!(page.song.len(), songs.len());
    for (song, &(id, roles)) in page.song.iter().zip(songs) {
        assert_eq!(song.song_id, id);
        assert_eq!(role_ids(&song.roles), roles);
        assert_eq!(song.primary_release_id, release.map(|(id, _)| id));
        if release.is_none() {
            assert!(song.releases.is_empty());
        }
    }
}

fn release_track_keys(
    credit: &ArtistSongCredit,
) -> Vec<(i32, Option<&Disc>, Option<&str>)> {
    credit
        .releases
        .iter()
        .map(|release| {
            (
                release.release_id,
                release.disc.as_ref(),
                release.track_number.as_deref(),
            )
        })
        .collect()
}

async fn query_credit_pages(
    repo: &SeaOrmRepository,
    query: CreditQuery,
) -> anyhow::Result<Vec<ArtistCredits>> {
    let mut cursor = query.cursor;
    let mut pages = Vec::new();
    let mut seen_cursors = Vec::new();
    loop {
        if let Some(cursor) = &cursor {
            assert!(
                !seen_cursors.contains(cursor),
                "pagination cursor repeated: {cursor:?}"
            );
            seen_cursors.push(cursor.clone());
        }

        let page = credits(repo, CreditQuery { cursor, ..query }).await?;
        let next = page.next_cursor.clone();
        pages.push(page);
        if next.is_none() {
            return Ok(pages);
        }
        cursor = next;
    }
}

const fn song_credit_query(artist_id: i32) -> CreditQuery {
    CreditQuery {
        artist_id,
        cursor: None,
        limit: 1,
        scope: ArtistCreditScope::Song,
        sort: ArtistCreditSort::Newest,
        role_id: None,
    }
}

#[tokio::test]
async fn release_credit_pages_keep_groups_complete_in_requested_date_order()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());
    let artist =
        insert_artist(&conn, "complete release group pagination artist")
            .await?;
    let song_a = insert_song(&conn, "A").await?;
    let song_b = insert_song(&conn, "B").await?;
    let song_c = insert_song(&conn, "C").await?;
    let date_2025 = "2025-01-01".parse()?;
    let date_2024 = "2024-01-01".parse()?;
    let release_specs = [
        (
            "Z",
            Some(date_2025),
            vec![(song_a.id, "1"), (song_b.id, "2"), (song_c.id, "3")],
        ),
        ("A", Some(date_2024), Vec::new()),
        ("B", Some(date_2024), Vec::new()),
        ("B", Some(date_2024), Vec::new()),
        ("A", None, Vec::new()),
        ("A", None, Vec::new()),
    ];
    let releases = insert_releases(&conn, &release_specs).await?;
    let newest_id = releases[0].id;
    let roles = insert_credit_roles(&conn, artist.id, 2).await?;
    let mut release_credits = releases
        .iter()
        .map(|release| (release.id, roles[0].id))
        .collect_vec();
    release_credits.push((newest_id, roles[1].id));
    insert_release_credits(&conn, artist.id, &release_credits).await?;
    for song in [&song_a, &song_b, &song_c] {
        insert_song_credits(&conn, song.id, &[(artist.id, Some(roles[0].id))])
            .await?;
    }

    let first_role = [roles[0].id];
    let both_roles = [roles[0].id, roles[1].id];
    let expected_songs: &[(i32, &[i32])] = &[
        (song_a.id, &first_role),
        (song_b.id, &first_role),
        (song_c.id, &first_role),
    ];
    for (sort, expected_indices) in [
        (ArtistCreditSort::Newest, [0, 1, 2, 3, 4, 5]),
        (ArtistCreditSort::Oldest, [1, 2, 3, 0, 4, 5]),
    ] {
        let pages = query_credit_pages(
            &repo,
            CreditQuery {
                artist_id: artist.id,
                cursor: None,
                limit: 1,
                scope: ArtistCreditScope::All,
                sort,
                role_id: None,
            },
        )
        .await?;

        assert_eq!(pages.len(), expected_indices.len());
        for (page, index) in pages.iter().zip(expected_indices) {
            let id = releases[index].id;
            if id == newest_id {
                assert_credit_page(
                    page,
                    Some((id, &both_roles)),
                    expected_songs,
                );
            } else {
                assert_credit_page(page, Some((id, &first_role)), &[]);
            }
        }
    }
    Ok(())
}

#[tokio::test]
async fn orphan_song_credits_are_paginated_after_release_groups()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());
    let artist =
        insert_artist(&conn, "orphan credit pagination artist").await?;
    let song_z = insert_song(&conn, "Z").await?;
    let song_a = insert_song(&conn, "A").await?;
    let song_b1 = insert_song(&conn, "B").await?;
    let song_b2 = insert_song(&conn, "B").await?;
    let release = insert_release_with_tracks(
        &conn,
        "orphan pagination release",
        Some("2025-01-01".parse()?),
        [(song_z.id, Some("1"))],
    )
    .await?;
    let roles = insert_credit_roles(&conn, artist.id, 2).await?;
    insert_release_credits(&conn, artist.id, &[(release.id, roles[0].id)])
        .await?;
    let first = (artist.id, Some(roles[0].id));
    let second = (artist.id, Some(roles[1].id));
    insert_song_credits(&conn, song_z.id, &[first]).await?;
    insert_song_credits(&conn, song_a.id, &[first, second]).await?;
    insert_song_credits(&conn, song_b1.id, &[first]).await?;
    insert_song_credits(&conn, song_b2.id, &[(artist.id, None)]).await?;

    let pages = query_credit_pages(
        &repo,
        CreditQuery {
            artist_id: artist.id,
            cursor: None,
            limit: 2,
            scope: ArtistCreditScope::All,
            sort: ArtistCreditSort::Newest,
            role_id: None,
        },
    )
    .await?;

    let [group, first_orphans, last_orphans] = pages.as_slice() else {
        anyhow::bail!("expected one release page and two orphan song pages");
    };
    let first_role = [roles[0].id];
    assert_credit_page(
        group,
        Some((release.id, &first_role)),
        &[(song_z.id, &first_role)],
    );
    assert_credit_page(
        first_orphans,
        None,
        &[
            (song_a.id, &[roles[0].id, roles[1].id]),
            (song_b1.id, &first_role),
        ],
    );
    assert_credit_page(last_orphans, None, &[(song_b2.id, &[])]);
    Ok(())
}

#[tokio::test]
async fn song_credits_keep_artist_roles_and_release_tracks_with_their_song()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());
    let artist = insert_artist(&conn, "song credit relation artist").await?;
    let other_artist =
        insert_artist(&conn, "other song credit relation artist").await?;
    let song_a = insert_song(&conn, "A").await?;
    let song_b = insert_song(&conn, "B").await?;
    let song_c = insert_song(&conn, "C").await?;
    let release_x = insert_release_with_tracks(
        &conn,
        "song credit release X",
        Some("2025-05-05".parse()?),
        [(song_a.id, Some("2")), (song_b.id, Some("5"))],
    )
    .await?;
    let release_y = insert_release_with_tracks(
        &conn,
        "song credit release Y",
        None,
        [
            (song_a.id, Some("8")),
            (song_a.id, Some("10")),
            (song_c.id, Some("9")),
        ],
    )
    .await?;
    let roles = insert_credit_roles(&conn, artist.id, 3).await?;
    let first = (artist.id, Some(roles[0].id));
    let second = (artist.id, Some(roles[1].id));
    let other = (other_artist.id, Some(roles[2].id));
    insert_song_credits(&conn, song_a.id, &[first, second, other]).await?;
    insert_song_credits(&conn, song_b.id, &[first]).await?;
    insert_song_credits(&conn, song_c.id, &[other]).await?;

    let result = credits(&repo, song_credit_query(artist.id)).await?;
    assert_credit_page(
        &result,
        Some((release_x.id, &[])),
        &[
            (song_a.id, &[roles[0].id, roles[1].id]),
            (song_b.id, &[roles[0].id]),
        ],
    );
    assert!(result.next_cursor.is_none());
    let credit_a = &result.song[0];
    assert_eq!(
        release_track_keys(credit_a),
        [
            (release_x.id, None, Some("2")),
            (release_y.id, None, Some("8")),
            (release_y.id, None, Some("10")),
        ]
    );
    let credit_b = &result.song[1];
    assert_eq!(
        release_track_keys(credit_b),
        [(release_x.id, None, Some("5"))]
    );
    Ok(())
}

#[tokio::test]
async fn song_credit_reports_disc_position_when_only_a_later_disc_matches()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());
    let artist = insert_artist(&conn, "multi-disc credit artist").await?;
    let main_song = insert_song(&conn, "disc one song").await?;
    let bonus_song = insert_song(&conn, "bonus disc song").await?;
    let release =
        insert_release(&conn, "multi-disc credit release", None).await?;
    let bonus = insert_disc(&conn, release.id, 255, Some("Bonus")).await?;
    let main = insert_disc(&conn, release.id, 0, None).await?;
    insert_tracks(
        &conn,
        [
            (&main, main_song.id, Some("1")),
            (&bonus, bonus_song.id, Some("4")),
        ],
    )
    .await?;
    insert_song_credits(&conn, bonus_song.id, &[(artist.id, None)]).await?;

    let result = credits(&repo, song_credit_query(artist.id)).await?;

    assert_eq!(result.song.len(), 1);
    assert_eq!(
        release_track_keys(&result.song[0]),
        [(
            release.id,
            Some(&Disc {
                index: 256,
                name: Some("Bonus".to_owned()),
            }),
            Some("4"),
        )]
    );
    Ok(())
}

#[tokio::test]
async fn release_credits_show_primary_artists_in_order_with_their_credit_names()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let contributor = insert_artist(&conn, "Contributor").await?;
    let artist = insert_artist(&conn, "Artist").await?;
    let collaborator = insert_artist(&conn, "Collaborator").await?;
    let release = insert_release(&conn, "Album", None).await?;
    let roles = insert_credit_roles(&conn, contributor.id, 1).await?;
    insert_release_credits(&conn, contributor.id, &[(release.id, roles[0].id)])
        .await?;
    release_artist::Entity::insert_many([
        release_artist::ActiveModel {
            release_id: Set(release.id),
            artist_id: Set(artist.id),
            position: Set(1),
            credit_name: Set(None),
            join_phrase: Set(None),
        },
        release_artist::ActiveModel {
            release_id: Set(release.id),
            artist_id: Set(collaborator.id),
            position: Set(0),
            credit_name: Set(Some("Guest".to_owned())),
            join_phrase: Set(Some(" & ".to_owned())),
        },
    ])
    .exec(&conn)
    .await?;

    let page = credits(
        &SeaOrmRepository::new(conn),
        CreditQuery {
            artist_id: contributor.id,
            cursor: None,
            limit: 1,
            scope: ArtistCreditScope::Release,
            sort: ArtistCreditSort::Newest,
            role_id: None,
        },
    )
    .await?;
    let credit = page
        .release
        .first()
        .context("album credited to contributor")?;
    assert_eq!(
        serde_json::to_value(credit)?["artist"],
        json!([
            {
                "id": collaborator.id,
                "name": collaborator.name,
                "credit_name": "Guest",
                "join_phrase": " & ",
            },
            { "id": artist.id, "name": artist.name },
        ])
    );
    Ok(())
}

#[tokio::test]
async fn credit_filters_keep_complete_roles_and_release_context_for_matching_entities()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());
    let artist = insert_artist(&conn, "credit filter target artist").await?;
    let shared = insert_song(&conn, "shared").await?;
    let extra = insert_song(&conn, "extra").await?;
    let orphan = insert_song(&conn, "orphan").await?;
    let old_date = "2023-01-01".parse()?;
    let new_date = "2025-01-01".parse()?;
    let release_specs = [
        ("old", Some(old_date), vec![(shared.id, "old")]),
        (
            "new",
            Some(new_date),
            vec![(shared.id, "new"), (extra.id, "extra")],
        ),
    ];
    let releases = insert_releases(&conn, &release_specs).await?;
    let (old, new) = (&releases[0], &releases[1]);
    let roles = insert_credit_roles(&conn, artist.id, 2).await?;
    let release_credits = [
        (old.id, roles[0].id),
        (old.id, roles[1].id),
        (new.id, roles[0].id),
        (new.id, roles[1].id),
    ];
    insert_release_credits(&conn, artist.id, &release_credits).await?;
    release_artist::Entity::insert(release_artist::ActiveModel {
        release_id: Set(new.id),
        artist_id: Set(artist.id),
        position: Set(0),
        ..Default::default()
    })
    .exec(&conn)
    .await?;
    let first = (artist.id, Some(roles[0].id));
    let second = (artist.id, Some(roles[1].id));
    insert_song_credits(&conn, shared.id, &[first, second]).await?;
    insert_song_credits(&conn, extra.id, &[second]).await?;
    insert_song_credits(&conn, orphan.id, &[second]).await?;

    let both_roles = [roles[0].id, roles[1].id];
    for (scope, sort, expected_ids) in [
        (
            ArtistCreditScope::All,
            ArtistCreditSort::Oldest,
            &[old.id, new.id][..],
        ),
        (ArtistCreditScope::Song, ArtistCreditSort::Newest, &[new.id]),
        (
            ArtistCreditScope::Release,
            ArtistCreditSort::Oldest,
            &[old.id],
        ),
    ] {
        let pages = query_credit_pages(
            &repo,
            CreditQuery {
                artist_id: artist.id,
                cursor: None,
                limit: 1,
                scope,
                sort,
                role_id: Some(roles[0].id),
            },
        )
        .await?;

        assert_eq!(pages.len(), expected_ids.len());
        for (page, &id) in pages.iter().zip(expected_ids) {
            if id == old.id {
                assert_credit_page(page, Some((old.id, &both_roles)), &[]);
                continue;
            }

            assert_credit_page(
                page,
                Some((new.id, &[])),
                &[(shared.id, &both_roles)],
            );
            assert_eq!(
                release_track_keys(&page.song[0]),
                [(old.id, None, Some("old")), (new.id, None, Some("new")),]
            );
        }
    }
    Ok(())
}
