use std::sync::Arc;

use anyhow::{Context, Result};
use axum::Router;
use domain::language::Language;
use entity::enums::SongRelationType;
use entity::{
    artist, credit_role, language, song as song_entity, song_artist,
    song_credit, song_link, song_lyrics, song_relation,
};
use infra_db::SeaOrmRepository;
use infra_testing::release::{
    insert_disc, insert_release, insert_release_with_tracks, insert_tracks,
};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde_json::json;
use song_core::SongRelationDirection;

use super::{find_detail, find_pending_correction};
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{service, test_support};
use crate::features::user::User;
use crate::features::{artist as artist_feature, correction, song};
use crate::infra::integration_test::fixture::{MockArtist, MockSong, MockUser};
use crate::infra::integration_test::{test_connection, test_state};

fn song_correction_router(state: &ArcAppState) -> Router {
    song::router()
        .merge(artist_feature::router())
        .merge(correction::router())
        .with_state(state.clone())
        .into()
}

#[tokio::test]
async fn song_detail_resolves_a_language_used_only_by_lyrics() -> Result<()> {
    let conn = test_connection().await?;
    let song = MockSong::titled("song with lyrics").insert(&conn).await?;
    let language = language::Entity::find()
        .order_by_asc(language::Column::Id)
        .one(&conn)
        .await?
        .context("startup language exists")?;
    song_lyrics::Entity::insert(song_lyrics::ActiveModel {
        id: NotSet,
        song_id: Set(song.id),
        language_id: Set(language.id),
        content: Set("lyrics".to_owned()),
        is_main: Set(true),
    })
    .exec(&conn)
    .await?;

    let repo = SeaOrmRepository::new(conn);
    let detail = find_detail(&repo, song.id, None)
        .await?
        .context("song with lyrics exists")?;
    assert_eq!(detail.song.lyrics.len(), 1);
    assert_eq!(detail.song.lyrics[0].language, Language::from(language));

    Ok(())
}

#[tokio::test]
async fn reading_either_song_returns_its_relation_direction_and_the_other_songs_summary()
-> Result<()> {
    let conn = test_connection().await?;
    let source = MockSong::titled("relation source").insert(&conn).await?;
    let derived = MockSong::titled("relation derived").insert(&conn).await?;
    let (first_artist, second_artist) = tokio::try_join!(
        MockArtist::named("related artist one").insert(&conn),
        MockArtist::named("related artist two").insert(&conn),
    )?;
    let mut artist_ids = [first_artist.id, second_artist.id];
    artist_ids.sort_unstable();
    song_artist::Entity::insert_many(
        [(artist_ids[0], 1), (artist_ids[1], 0)].map(
            |(artist_id, position)| song_artist::ActiveModel {
                song_id: Set(derived.id),
                artist_id: Set(artist_id),
                position: Set(position),
                credit_name: Set(None),
                join_phrase: Set((position == 0).then(|| " & ".to_owned())),
            },
        ),
    )
    .exec(&conn)
    .await?;
    song_relation::Entity::insert(song_relation::ActiveModel {
        id: NotSet,
        description: Set("arrangement".to_owned()),
        relation_type: Set(SongRelationType::Arrangement),
        source_position: Set(0),
        derived_position: Set(0),
        source_id: Set(source.id),
        derived_id: Set(derived.id),
    })
    .exec(&conn)
    .await?;
    let unrelated_song = MockSong::titled("unrelated release track")
        .insert(&conn)
        .await?;
    let earliest_date = Some("2002-08-11".parse()?);
    for (title, date) in [
        ("unknown date release", None),
        ("later dated release", Some("2020-01-01".parse()?)),
    ] {
        insert_release_with_tracks(
            &conn,
            title,
            date,
            [(derived.id, Some("01"))],
        )
        .await?;
    }
    let first_release =
        insert_release(&conn, "earliest release", earliest_date).await?;
    let first_disc = insert_disc(&conn, first_release.id, 0, None).await?;
    let second_disc = insert_disc(&conn, first_release.id, 1, None).await?;
    let third_disc = insert_disc(&conn, first_release.id, 2, None).await?;
    insert_tracks(
        &conn,
        [
            (&first_disc, unrelated_song.id, Some("A1")),
            (&second_disc, derived.id, Some("B1")),
            (&second_disc, derived.id, Some("B2")),
            (&third_disc, derived.id, Some("C1")),
        ],
    )
    .await?;
    let second_release = insert_release_with_tracks(
        &conn,
        "same date later release ID",
        earliest_date,
        [(derived.id, Some("A1"))],
    )
    .await?;
    let repo = SeaOrmRepository::new(conn);

    let loaded_source = find_detail(&repo, source.id, None)
        .await?
        .context("source song exists")?
        .song;
    assert_eq!(loaded_source.relations.len(), 1);
    let source_relation = &loaded_source.relations[0];
    assert_eq!(source_relation.song.id, derived.id);
    assert_eq!(source_relation.direction, SongRelationDirection::Source);
    assert_eq!(source_relation.r#type, SongRelationType::Arrangement);
    assert_eq!(source_relation.description, "arrangement");
    assert_eq!(
        source_relation
            .song
            .artists
            .iter()
            .map(|artist| (artist.id, artist.join_phrase.as_deref()))
            .collect::<Vec<_>>(),
        [(artist_ids[1], Some(" & ")), (artist_ids[0], None)],
    );

    let related_release = source_relation
        .song
        .release
        .as_ref()
        .context("related song has a release")?;
    assert_eq!(related_release.id, first_release.id);
    let track_positions = related_release
        .track_positions
        .iter()
        .map(|position| {
            (position.disc_number, position.track_number.as_deref())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        track_positions,
        [(2, Some("B1")), (2, Some("B2")), (3, Some("C1"))],
    );

    let loaded_derived = find_detail(&repo, derived.id, None)
        .await?
        .context("derived song exists")?
        .song;
    assert_eq!(loaded_derived.releases.len(), 4);
    let detailed_first_release = loaded_derived
        .releases
        .iter()
        .find(|release| release.id == first_release.id)
        .context("earliest release is present in song detail")?;
    assert_eq!(
        detailed_first_release
            .track_positions
            .iter()
            .map(|position| {
                (position.disc_number, position.track_number.as_deref())
            })
            .collect::<Vec<_>>(),
        [(2, Some("B1")), (2, Some("B2")), (3, Some("C1"))],
    );
    let detailed_second_release = loaded_derived
        .releases
        .iter()
        .find(|release| release.id == second_release.id)
        .context("same-date release is present in song detail")?;
    assert_eq!(detailed_second_release.track_positions.len(), 1);
    assert_eq!(detailed_second_release.track_positions[0].disc_number, 1);
    assert_eq!(
        detailed_second_release.track_positions[0]
            .track_number
            .as_deref(),
        Some("A1"),
    );
    assert_eq!(loaded_derived.relations.len(), 1);
    let derived_relation = &loaded_derived.relations[0];
    assert_eq!(derived_relation.song.id, source.id);
    assert_eq!(derived_relation.direction, SongRelationDirection::Derived);
    assert!(derived_relation.song.release.is_none());

    Ok(())
}

#[tokio::test]
async fn approving_a_song_edit_preserves_artist_credit_and_link_order()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let repo = &state.sea_orm_repo;
    let conn = &repo.conn;
    let app = song_correction_router(&state);
    let author = MockUser::with_label("song_order_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "song_order_approver").await?;
    let first = MockArtist::named("First artist").insert(conn).await?;
    let second = MockArtist::named("Second artist").insert(conn).await?;
    let credit_only =
        MockArtist::named("Credit-only artist").insert(conn).await?;
    let role_id = credit_role::Entity::insert(credit_role::ActiveModel {
        name: Set("Duet arranger".to_owned()),
        short_description: Set(String::new()),
        description: Set(String::new()),
        ..Default::default()
    })
    .exec(conn)
    .await?
    .last_insert_id;
    let duet = json!({
        "title": "Duet",
        "artists": [
            {"artist_id": second.id, "credit_name": "Guest", "join_phrase": " & "},
            {"artist_id": first.id}
        ],
        "credits": [
            {"artist_id": first.id, "role_id": role_id},
            {"artist_id": second.id},
            {"artist_id": credit_only.id, "role_id": role_id},
            {"artist_id": first.id, "role_id": null}
        ],
        "links": ["https://Z.example:443", "https://b.example/", "https://z.example/"]
    });
    let song_id = test_support::create(&app, &author, "song", duet).await?;
    let original = find_detail(repo, song_id, None)
        .await?
        .context("created song exists")?
        .song;
    assert_eq!(
        serde_json::to_value(original.artists)?,
        json!([
            {"id": second.id, "name": second.name, "credit_name": "Guest", "join_phrase": " & "},
            {"id": first.id, "name": first.name}
        ])
    );
    assert_eq!(original.links, ["https://z.example/", "https://b.example/"]);
    assert_eq!(
        original
            .credits
            .iter()
            .map(|credit| (
                credit.artist.id,
                credit.role.as_ref().map(|role| role.id)
            ))
            .collect::<Vec<_>>(),
        [
            (first.id, Some(role_id)),
            (second.id, None),
            (credit_only.id, Some(role_id)),
            (first.id, None)
        ]
    );
    let credits = song_credit::Entity::find()
        .filter(song_credit::Column::SongId.eq(song_id))
        .order_by_asc(song_credit::Column::Position);
    let original_credits = credits.clone().all(conn).await?;
    assert_eq!(
        original_credits
            .iter()
            .map(|row| (row.artist_id, row.role_id))
            .collect::<Vec<_>>(),
        [
            (first.id, Some(role_id)),
            (second.id, None),
            (credit_only.id, Some(role_id)),
            (first.id, None)
        ]
    );
    let retained = song_link::Entity::find()
        .filter(song_link::Column::SongId.eq(song_id))
        .filter(song_link::Column::Position.eq(1))
        .one(conn)
        .await?
        .context("second link exists")?;

    let correction_id = test_support::submit_edit(
        &app, &author, "song", song_id, None,
        json!({
            "title": "Duet",
            "artists": [
                {"artist_id": first.id, "credit_name": "Lead", "join_phrase": ""},
                {"artist_id": second.id}
            ],
            "credits": [
                {"artist_id": second.id},
                {"artist_id": credit_only.id, "role_id": role_id},
                {"artist_id": first.id},
                {"artist_id": first.id, "role_id": role_id}
            ],
            "links": ["https://b.example/", "https://a.example/", "https://B.example:443"]
        }),
    ).await?;
    let pending = find_pending_correction(repo, song_id, correction_id)
        .await
        .map_err(anyhow::Error::from_boxed)?
        .context("pending edit exists")?;
    test_support::approve_latest(&state, correction_id, approver).await?;
    let formal = find_detail(repo, song_id, None)
        .await?
        .context("approved song exists")?
        .song;
    for song in [pending, formal] {
        assert_eq!(
            serde_json::to_value(song.artists)?,
            json!([
                {"id": first.id, "name": first.name, "credit_name": "Lead", "join_phrase": ""},
                {"id": second.id, "name": second.name}
            ])
        );
        assert_eq!(
            song.credits
                .iter()
                .map(|credit| (
                    credit.artist.id,
                    credit.role.as_ref().map(|role| role.id)
                ))
                .collect::<Vec<_>>(),
            [
                (second.id, None),
                (credit_only.id, Some(role_id)),
                (first.id, None),
                (first.id, Some(role_id))
            ]
        );
        assert_eq!(song.links, ["https://b.example/", "https://a.example/"]);
    }
    assert_eq!(
        credits
            .all(conn)
            .await?
            .iter()
            .map(|row| (row.id, row.position))
            .collect::<Vec<_>>(),
        [
            (original_credits[1].id, 0),
            (original_credits[2].id, 1),
            (original_credits[3].id, 2),
            (original_credits[0].id, 3)
        ],
    );
    let moved = song_link::Entity::find_by_id(retained.id)
        .one(conn)
        .await?
        .context("retained link keeps its row")?;
    assert_eq!(moved.url, "https://b.example/");
    assert_eq!(moved.position, 0);
    Ok(())
}

#[tokio::test]
async fn reading_a_pending_correction_returns_the_latest_song_submission()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let repo = &state.sea_orm_repo;
    let conn = &repo.conn;
    let app = song_correction_router(&state);
    let author = MockUser::with_label("pending snapshot author")
        .insert(conn)
        .await?
        .into();
    let related = MockSong::titled("formal related song").insert(conn).await?;
    let artist = MockArtist::named("formal artist").insert(conn).await?;
    let song_id = test_support::create(&app, &author, "song", json!({
        "title": "formal song title",
        "search_terms": ["Published spelling"],
        "artists": [{"artist_id": artist.id}],
        "credits": [{"artist_id": artist.id}],
        "languages": [1],
        "localized_titles": [{"language_id": 1, "name": "formal localized title"}],
        "links": ["https://example.com/formal"],
        "relations": [{
            "related_song_id": related.id,
            "direction": "Source",
            "relation_type": "Arrangement",
            "description": "formal relation",
        }],
    })).await?;

    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "song",
        song_id,
        None,
        json!({
            "title": "cleared song",
            "search_terms": ["Proposed spelling"],
            "artists": [], "credits": [], "languages": [],
            "localized_titles": [], "links": [], "relations": [],
        }),
    )
    .await?;
    let cleared = find_pending_correction(repo, song_id, correction_id)
        .await
        .map_err(anyhow::Error::from_boxed)?
        .context("pending song exists")?;
    assert_eq!(cleared.title, "cleared song");
    assert!(cleared.artists.is_empty());
    assert!(cleared.credits.is_empty());
    assert!(cleared.languages.is_empty());
    assert!(cleared.localized_titles.is_empty());
    assert!(cleared.links.is_empty());
    assert!(cleared.relations.is_empty());

    test_support::submit_edit(
        &app,
        &author,
        "song",
        song_id,
        Some(correction_id),
        json!({
            "title": "latest pending title",
            "search_terms": null,
            "relations": [{
                "related_song_id": related.id,
                "direction": "Derived",
                "relation_type": "Remix",
                "description": "pending relation",
            }],
        }),
    )
    .await?;
    let loaded = find_pending_correction(repo, song_id, correction_id)
        .await
        .map_err(anyhow::Error::from_boxed)?
        .context("revised pending song exists")?;
    assert_eq!(loaded.title, "latest pending title");
    assert_eq!(loaded.search_terms, ["Proposed spelling"]);
    assert_eq!(loaded.relations.len(), 1);
    let relation = &loaded.relations[0];
    assert_eq!(relation.song.id, related.id);
    assert_eq!(relation.song.title, related.title);
    assert_eq!(relation.direction, SongRelationDirection::Derived);
    assert_eq!(relation.r#type, SongRelationType::Remix);
    assert_eq!(relation.description, "pending relation");

    let formal = find_detail(repo, song_id, None)
        .await?
        .context("formal song still exists")?
        .song;
    assert_eq!(formal.title, "formal song title");
    assert_eq!(formal.relations[0].description, "formal relation");
    assert_eq!(formal.search_terms, ["Published spelling"]);

    Ok(())
}

#[tokio::test]
async fn only_a_pending_correction_for_the_requested_song_returns_a_snapshot()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let repo = &state.sea_orm_repo;
    let conn = &repo.conn;
    let app = song_correction_router(&state);
    let other_song = MockSong::titled("other correction target")
        .insert(conn)
        .await?;
    let shared_id = -other_song.id;
    let song = song_entity::Entity::insert(song_entity::ActiveModel {
        id: Set(shared_id),
        title: Set("correction target".to_owned()),
        search_key: Set(infra_db::search_key("correction target")?),
    })
    .exec_with_returning(conn)
    .await?;
    artist::Entity::insert(artist::ActiveModel {
        id: Set(shared_id),
        ..MockArtist::named("artist with the same ID")
            .try_into_active_model()?
    })
    .exec(conn)
    .await?;
    let author: User = MockUser::with_label("correction validation author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "correction validation moderator")
            .await?;
    let submit_song_edit = |song_id, title: &str| {
        test_support::submit_edit(
            &app,
            &author,
            "song",
            song_id,
            None,
            json!({"title": title}),
        )
    };
    let approved_id = submit_song_edit(song.id, "approved title").await?;
    test_support::approve_latest(&state, approved_id, approver).await?;
    let closed_id = submit_song_edit(song.id, "closed title").await?;
    service::close_submission(
        repo,
        state.user_events.clone(),
        test_support::latest_submission_ref(conn, closed_id).await?,
        author.clone(),
    )
    .await?;
    let valid_id = submit_song_edit(song.id, "valid candidate").await?;
    let other_song_id =
        submit_song_edit(other_song.id, "other song candidate").await?;
    let other_type_id = test_support::submit_edit(
        &app, &author, "artist", shared_id, None,
        json!({"name": "revised artist with the same ID", "artist_type": "Solo"}),
    )
    .await?;

    for (correction_id, expected) in [
        (valid_id, true),
        (other_song_id, false),
        (other_type_id, false),
        (approved_id, false),
        (closed_id, false),
        (-1, false),
    ] {
        assert_eq!(
            find_pending_correction(repo, song.id, correction_id)
                .await
                .map_err(anyhow::Error::from_boxed)?
                .is_some(),
            expected,
            "correction id {correction_id}",
        );
    }

    Ok(())
}
