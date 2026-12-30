use std::sync::Arc;

use anyhow::{Context, Result};
use axum::Router;
use entity::{
    credit_role, release_alternative_title, release_catalog_number,
    release_credit, release_disc, release_link, release_track,
};
use infra_testing::MockUser;
use release_repo::mutation::NewRelease;
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde_json::{Value, json};

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{
    self, Submission, SubmissionError, test_support,
};
use crate::features::user::User;
use crate::features::{event, release as release_feature};
use crate::infra::database::cache::LANGUAGE_CACHE;
use crate::infra::integration_test::fixture::{MockArtist, MockSong};
use crate::infra::integration_test::test_state;

fn release_correction_router(state: &ArcAppState) -> Router {
    release_feature::router()
        .merge(event::router())
        .merge(correction::router())
        .with_state(state.clone())
        .into()
}

async fn release_detail(
    conn: &infra_db::DatabaseConnection,
    id: i32,
) -> Result<release_repo::Release> {
    conn.with_read_transaction(async |tx| {
        release_repo::find_one(
            tx,
            release_repo::FindReleaseFilter::Id(id),
            || LANGUAGE_CACHE.get_or_init(tx),
        )
        .await
    })
    .await?
    .context("the release should exist")
}

struct ReleaseRows {
    tracks: Vec<(release_track::Model, Option<release_disc::Model>)>,
    credits: Vec<release_credit::Model>,
    catalog_numbers: Vec<release_catalog_number::Model>,
    links: Vec<release_link::Model>,
}

async fn release_rows(
    conn: &infra_db::DatabaseConnection,
    release_id: i32,
) -> Result<ReleaseRows> {
    let tracks = release_track::Entity::find()
        .find_also_related(release_disc::Entity)
        .filter(release_track::Column::ReleaseId.eq(release_id))
        .order_by_asc(release_track::Column::Position)
        .all(conn)
        .await?;
    let credits = release_credit::Entity::find()
        .filter(release_credit::Column::ReleaseId.eq(release_id))
        .order_by_asc(release_credit::Column::Id)
        .all(conn)
        .await?;
    let catalog_numbers = release_catalog_number::Entity::find()
        .filter(release_catalog_number::Column::ReleaseId.eq(release_id))
        .order_by_asc(release_catalog_number::Column::Id)
        .all(conn)
        .await?;
    let links = release_link::Entity::find()
        .filter(release_link::Column::ReleaseId.eq(release_id))
        .order_by_asc(release_link::Column::Position)
        .all(conn)
        .await?;
    Ok(ReleaseRows {
        tracks,
        credits,
        catalog_numbers,
        links,
    })
}

async fn assert_approved_release(
    conn: &infra_db::DatabaseConnection,
    release_id: i32,
    before: &ReleaseRows,
    first_song_id: i32,
    second_song_id: i32,
    artist_id: i32,
    contributor_id: i32,
) -> Result<()> {
    let release = release_detail(conn, release_id).await?;
    assert_eq!(release.title, "After approval");
    assert_eq!(release.search_terms, ["Old", "Alias"]);

    let after = release_rows(conn, release_id).await?;
    let tracks = &after.tracks;
    let assignments = tracks
        .iter()
        .map(|(track, disc)| {
            (
                track.song_id,
                disc.as_ref().and_then(|disc| disc.name.as_deref()),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        assignments,
        [
            (first_song_id, Some("Disc B")),
            (second_song_id, Some("Disc A"))
        ]
    );
    assert_eq!(tracks[0], before.tracks[0]);
    assert_eq!(tracks[1].0.id, before.tracks[1].0.id);
    let track_artists = release
        .tracks
        .iter()
        .flat_map(|track| {
            track.artists.iter().map(|artist| (track.id, artist.id))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        track_artists,
        [
            (tracks[0].0.id, contributor_id),
            (tracks[1].0.id, contributor_id),
            (tracks[1].0.id, artist_id),
        ]
    );

    let mut titles = release
        .localized_titles
        .iter()
        .map(|row| (row.language.id, row.title.as_str()))
        .collect::<Vec<_>>();
    titles.sort_unstable();
    assert_eq!(titles, [(1, "Keep"), (1, "New"), (2, "Old")]);

    assert_eq!(after.credits.len(), 2);
    assert_eq!(after.credits[0], before.credits[0]);
    assert_eq!(after.credits[1].artist_id, artist_id);
    assert_eq!(after.credits[1].on.as_deref(), Some([1].as_slice()));
    assert_eq!(after.catalog_numbers, before.catalog_numbers[1..]);
    assert_eq!(
        after
            .links
            .iter()
            .map(|link| (link.id, link.position, link.url.as_str()))
            .collect::<Vec<_>>(),
        [
            (before.links[1].id, 0, "https://a.example/"),
            (before.links[0].id, 1, "https://z.example/"),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn approving_a_release_edit_preserves_ids_of_unchanged_rows() -> Result<()>
{
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = release_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("release_revision_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "release_revision_approver").await?;
    let artist = MockArtist::named("Release revision artist")
        .insert(conn)
        .await?;
    let contributor =
        MockArtist::named("Album contributor").insert(conn).await?;
    let old_song = MockSong::titled("Old release track").insert(conn).await?;
    let first = MockSong::titled("First revised track").insert(conn).await?;
    let second = MockSong::titled("Second revised track")
        .insert(conn)
        .await?;
    let role_id = credit_role::Entity::insert(credit_role::ActiveModel {
        name: Set("Release revision credit".to_owned()),
        short_description: Set(String::new()),
        description: Set(String::new()),
        ..Default::default()
    })
    .exec(conn)
    .await?
    .last_insert_id;
    let release_id = test_support::create(&app, &author, "release", json!({
        "title": "Before approval",
        "search_terms": ["Old", "Alias"],
        "release_type": "Album",
        "artists": [],
        "catalog_numbers": [{"catalog_number": "OLD"}, {"catalog_number": "KEEP"}],
        "credits": [
            {"artist_id": contributor.id, "role_id": role_id, "on": null},
            {"artist_id": artist.id, "role_id": role_id, "on": [1, 0, 1]}
        ],
        "discs": [{"name": "Original disc"}, {"name": "Disc B"}],
        "release_events": [],
        "localized_titles": [
            {"language_id": 1, "title": "Old"},
            {"language_id": 1, "title": "Keep"},
            {"language_id": 2, "title": "Old"},
            {"language_id": 2, "title": "Keep"}
        ],
        "links": ["https://Z.example", "https://a.example", "https://z.example/"],
        "tracks": [
            {"song_id": first.id, "disc_index": 1, "artists": [{"artist_id": artist.id}]},
            {"song_id": old_song.id, "disc_index": 0, "artists": [{"artist_id": artist.id}]}
        ],
    }))
    .await?;
    let before = release_rows(conn, release_id).await?;
    assert_eq!(
        before
            .links
            .iter()
            .map(|link| (link.position, link.url.as_str()))
            .collect::<Vec<_>>(),
        [(0, "https://z.example/"), (1, "https://a.example/")]
    );
    let [first_disc, second_disc] =
        [before.tracks[1].0.disc_id, before.tracks[0].0.disc_id];
    assert_eq!(before.credits[1].on.as_deref(), Some([0, 1].as_slice()));
    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "release",
        release_id,
        None,
        json!({
            "title": "After approval",
            "release_type": "Album",
            "artists": [],
            "catalog_numbers": [{"catalog_number": "KEEP"}],
            "credits": [
                {"artist_id": contributor.id, "role_id": role_id, "on": null},
                {"artist_id": artist.id, "role_id": role_id, "on": [1, 1]}
            ],
            "discs": [{"id": first_disc, "name": "Disc A"}, {"id": second_disc, "name": "Disc B"}],
            "release_events": [],
            "localized_titles": [
                {"language_id": 1, "title": "Keep"},
                {"language_id": 1, "title": "New"},
                {"language_id": 2, "title": "Old"}
            ],
            "links": ["https://a.example", "https://z.example"],
            "tracks": [
                {"id": before.tracks[0].0.id, "song_id": first.id, "disc_index": 1, "artists": [{"artist_id": contributor.id}]},
                {"id": before.tracks[1].0.id, "song_id": second.id, "disc_index": 0, "artists": [{"artist_id": contributor.id}, {"artist_id": artist.id}]},
            ],
        }),
    )
    .await?;
    test_support::approve_latest(&state, correction_id, approver).await?;

    assert_approved_release(
        conn,
        release_id,
        &before,
        first.id,
        second.id,
        artist.id,
        contributor.id,
    )
    .await
}

fn assert_reordered_discs_and_tracks(
    before: &release_repo::Release,
    after: &release_repo::Release,
    song_id: i32,
) {
    let intro = after.discs[0].id;
    let new_track = after.tracks[0].id;
    assert!(!before.discs.iter().any(|disc| disc.id == intro));
    assert!(!before.tracks.iter().any(|track| track.id == new_track));
    assert_eq!(
        after
            .discs
            .iter()
            .map(|disc| (disc.id, disc.name.as_deref()))
            .collect::<Vec<_>>(),
        [
            (intro, Some("Intro")),
            (before.discs[1].id, Some("B")),
            (before.discs[0].id, Some("A"))
        ]
    );
    assert_eq!(
        after
            .tracks
            .iter()
            .map(|track| (track.id, track.disc_id, track.song.id))
            .collect::<Vec<_>>(),
        [
            (new_track, before.discs[0].id, song_id),
            (before.tracks[1].id, intro, song_id),
            (before.tracks[0].id, before.discs[1].id, song_id),
        ]
    );
}

#[tokio::test]
async fn approval_keeps_the_submitted_release_order_and_existing_disc_and_track_ids()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = release_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("track_order_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "track_order_approver").await?;
    let song = MockSong::titled("Repeated song").insert(conn).await?;
    let first =
        test_support::create(&app, &author, "event", json!({"name": "First"}))
            .await?;
    let second =
        test_support::create(&app, &author, "event", json!({"name": "Second"}))
            .await?;
    let id = test_support::create(&app, &author, "release", json!({
        "title": "Repeated song", "release_type": "Album",
        "artists": [], "catalog_numbers": [], "credits": [], "release_events": [first, second],
        "localized_titles": [{"language_id": 1, "title": "Keep"}], "links": [],
        "discs": [{"name": "A"}, {"name": "B"}],
        "tracks": [
            {"song_id": song.id, "disc_index": 0, "artists": []},
            {"song_id": song.id, "disc_index": 1, "artists": []}
        ]
    })).await?;
    // Insert in reverse position order so ordering by ID would be observable.
    let aliases = [(1, "Alpha"), (0, "Zulu")].map(|(position, title)| {
        release_alternative_title::ActiveModel {
            release_id: Set(id),
            title: Set(title.to_owned()),
            search_key: Set(title.to_owned()),
            position: Set(Some(position)),
            ..Default::default()
        }
    });
    release_alternative_title::Entity::insert_many(aliases)
        .exec(conn)
        .await?;

    let before = release_detail(conn, id).await?;
    assert_eq!(before.search_terms, ["Zulu", "Alpha"]);
    let editor =
        test_support::open_editor(&app, &author, "release", id, None).await?;
    let baseline = &editor["baseline_snapshot"];
    assert_eq!(baseline["search_terms"], json!(["Zulu", "Alpha"]));
    let mut input: NewRelease = serde_json::from_value(baseline.clone())?;
    input.search_terms = Some(Default::default());
    input.release_events.reverse();
    input.discs.reverse();
    input
        .discs
        .insert(0, serde_json::from_value(json!({"name": "Intro"}))?);
    input.tracks.reverse();
    input.tracks[0].disc_index = 0;
    input.tracks[1].disc_index = 1;
    input.tracks.insert(
        0,
        serde_json::from_value(json!({
            "song_id": song.id, "disc_index": 2, "artists": []
        }))?,
    );
    let edit = test_support::submit_edit(
        &app,
        &author,
        "release",
        id,
        None,
        json!(input),
    )
    .await?;
    test_support::approve_latest(&state, edit, approver).await?;

    let after = release_detail(conn, id).await?;
    assert_eq!(
        after
            .events
            .iter()
            .map(|event| event.id)
            .collect::<Vec<_>>(),
        [second, first]
    );
    assert_reordered_discs_and_tracks(&before, &after, song.id);
    input.discs[0].id = Some(after.discs[0].id);
    input.tracks[0].id = Some(after.tracks[0].id);
    let updated =
        test_support::open_editor(&app, &author, "release", id, None).await?;
    assert!(updated.get("initial").is_none());
    assert_eq!(updated["baseline_snapshot"], json!(input));
    Ok(())
}

async fn create_release_for_edit(
    app: &Router,
    author: &User,
    title: &str,
    song_id: i32,
) -> Result<(i32, Value)> {
    let id = test_support::create(app, author, "release", json!({
            "title": title, "release_type": "Album", "artists": [], "catalog_numbers": [],
            "credits": [], "release_events": [], "localized_titles": [], "links": [],
            "discs": [{}, {}],
            "tracks": [
                {"song_id": song_id, "disc_index": 0, "artists": []},
                {"song_id": song_id, "disc_index": 1, "artists": []}
            ]
        })).await?;
    let editor =
        test_support::open_editor(app, author, "release", id, None).await?;
    Ok((id, editor))
}

#[tokio::test]
async fn editing_a_release_proposal_only_returns_songs_on_its_tracklist()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = release_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("release_editor")
        .insert(conn)
        .await?
        .into();
    let old = MockSong::titled("Original").insert(conn).await?;
    let first = MockSong::titled("Intro").insert(conn).await?;
    let second = MockSong::titled("Finale").insert(conn).await?;
    let (id, editor) =
        create_release_for_edit(&app, &author, "Album", old.id).await?;
    let mut data = editor["baseline_snapshot"].clone();
    data["tracks"][0]["song_id"] = json!(first.id);
    data["tracks"][1]["song_id"] = json!(second.id);
    let proposal =
        test_support::submit_edit(&app, &author, "release", id, None, data)
            .await?;

    let pending =
        test_support::open_editor(&app, &author, "release", id, Some(proposal))
            .await?;
    assert_eq!(
        pending["references"]["songs"],
        json!([{"kind": "Resolved", "id": first.id, "title": "Intro"}, {"kind": "Resolved", "id": second.id, "title": "Finale"}])
    );
    Ok(())
}

#[tokio::test]
async fn release_edits_reject_duplicate_or_unknown_disc_and_track_ids()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = release_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("track_id_author")
        .insert(conn)
        .await?
        .into();
    let song = MockSong::titled("Track").insert(conn).await?;
    let (id, editor) =
        create_release_for_edit(&app, &author, "Target", song.id).await?;
    let (_, foreign) =
        create_release_for_edit(&app, &author, "Other", song.id).await?;
    for field in ["discs", "tracks"] {
        for invalid in [
            &editor["baseline_snapshot"][field][1]["id"],
            &foreign["baseline_snapshot"][field][0]["id"],
            &json!(-1),
        ] {
            let mut input = editor["baseline_snapshot"].clone();
            input["title"] = json!("Updated");
            input[field][0]["id"] = invalid.clone();
            let submission = Submission {
                entity_id: id,
                target: None,
                data: serde_json::from_value::<NewRelease>(input)?,
                description: String::new(),
                baseline_snapshot: editor["baseline_snapshot"].clone(),
            };
            let result = submission.submit(&state, author.clone()).await;
            assert!(
                matches!(result, Err(SubmissionError::Validation(_))),
                "{field} id {invalid}"
            );
        }
    }
    Ok(())
}

#[tokio::test]
async fn approval_rejects_foreign_ids_in_the_baseline_without_changing_either_release()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = release_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("release_basis_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "release_basis_approver").await?;
    let song = MockSong::titled("Track").insert(conn).await?;
    let (id, editor) =
        create_release_for_edit(&app, &author, "Target", song.id).await?;
    let (other_id, other) =
        create_release_for_edit(&app, &author, "Other", song.id).await?;
    let mut data = editor["baseline_snapshot"].clone();
    let mut baseline = editor["baseline_snapshot"].clone();
    for field in ["discs", "tracks"] {
        let foreign_id = &other["baseline_snapshot"][field][0]["id"];
        data[field][0]["id"] = foreign_id.clone();
        baseline[field][0]["id"] = foreign_id.clone();
    }
    data["discs"][0]["name"] = json!("Updated disc");
    data["tracks"][0]["display_title"] = json!("Updated track");
    let submitted = test_support::post(
        &app,
        &author,
        &format!("/release/{id}"),
        json!({
            "description": "", "data": data, "baseline_snapshot": baseline,
        }),
    )
    .await?;
    assert_eq!(submitted["entity_id"], id);
    let correction_id =
        serde_json::from_value(submitted["correction_id"].clone())?;
    let result = correction::service::approve_submission(
        &state.sea_orm_repo,
        state.user_events.clone(),
        test_support::latest_submission_ref(conn, correction_id).await?,
        approver,
    )
    .await;
    assert!(matches!(
        result,
        Err(correction::ModerationError::Conflict(_))
    ));
    for (release_id, before, correction_id) in
        [(id, editor, Some(correction_id)), (other_id, other, None)]
    {
        let after = test_support::open_editor(
            &app,
            &author,
            "release",
            release_id,
            correction_id,
        )
        .await?;
        assert_eq!(
            after["kind"],
            if correction_id.is_some() {
                "Outdated"
            } else {
                "New"
            }
        );
        assert_eq!(after["baseline_snapshot"], before["baseline_snapshot"]);
    }
    Ok(())
}

#[tokio::test]
async fn approving_edits_updates_artist_order_and_credit_names_on_releases_and_tracks()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = release_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("release_credit_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "release_credit_approver").await?;
    let first = MockArtist::named("First artist").insert(conn).await?;
    let second = MockArtist::named("Second artist").insert(conn).await?;
    let song = MockSong::titled("Duet").insert(conn).await?;
    let input = json!({
        "title": "Duet", "release_type": "Album",
        "artists": [{"artist_id": first.id}, {"artist_id": second.id}],
        "catalog_numbers": [], "credits": [], "discs": [{}],
        "release_events": [], "localized_titles": [], "links": [],
        "tracks": [{
            "song_id": song.id, "disc_index": 0,
            "artists": [{"artist_id": first.id}, {"artist_id": second.id}]
        }]
    });
    let id = test_support::create(&app, &author, "release", input).await?;
    let editor =
        test_support::open_editor(&app, &author, "release", id, None).await?;
    let mut input = editor["baseline_snapshot"].clone();
    input["artists"] =
        json!([{"artist_id": second.id}, {"artist_id": first.id}]);
    input["tracks"][0]["artists"] = input["artists"].clone();
    let reorder = test_support::submit_edit(
        &app,
        &author,
        "release",
        id,
        None,
        input.clone(),
    )
    .await?;
    test_support::approve_latest(&state, reorder, approver.clone()).await?;

    let reordered = serde_json::to_value(release_detail(conn, id).await?)?;
    let artists = json!([
        {"id": second.id, "name": second.name},
        {"id": first.id, "name": first.name}
    ]);
    assert_eq!(reordered["artists"], artists);
    assert_eq!(reordered["tracks"][0]["artists"], artists);

    input["artists"][0]["credit_name"] = json!("Guest");
    input["artists"][0]["join_phrase"] = json!(" feat. ");
    input["tracks"][0]["artists"][0]["credit_name"] = json!("Soloist");
    input["tracks"][0]["artists"][0]["join_phrase"] = json!("");
    let credit =
        test_support::submit_edit(&app, &author, "release", id, None, input)
            .await?;
    test_support::approve_latest(&state, credit, approver).await?;

    let updated = serde_json::to_value(release_detail(conn, id).await?)?;
    let artists = json!([
        {"id": second.id, "name": second.name, "credit_name": "Guest", "join_phrase": " feat. "},
        {"id": first.id, "name": first.name}
    ]);
    assert_eq!(updated["artists"], artists);
    assert_eq!(
        updated["tracks"][0]["artists"],
        json!([
            {"id": second.id, "name": second.name, "credit_name": "Soloist", "join_phrase": ""},
            {"id": first.id, "name": first.name}
        ]),
    );
    let list = conn
        .with_read_transaction(async |tx| {
            release_repo::find_list_by_ids(tx, None, &[id]).await
        })
        .await?;
    assert_eq!(serde_json::to_value(&list[0].artists)?, artists);
    Ok(())
}
