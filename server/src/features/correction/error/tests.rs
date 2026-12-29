use std::sync::Arc;

use anyhow::Result;
use axum::Router;
use infra_testing::MockUser;
use serde_json::{Value, json};

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::test_support;
use crate::features::user::User;
use crate::features::{
    artist, correction, credit_role, label, release, song, tag,
};
use crate::infra::integration_test::fixture::{MockArtist, MockSong};
use crate::infra::integration_test::test_state;

#[tokio::test]
async fn blank_fields_invalid_tenures_and_duplicate_artists_return_400()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let conn = &state.sea_orm_repo.conn;
    let author: User = MockUser::with_label("validation_author")
        .insert(conn)
        .await?
        .into();
    let member = MockArtist::named("Existing member").insert(conn).await?;
    let app: Router = artist::router()
        .merge(song::router())
        .with_state(ArcAppState::new(Arc::new(state)))
        .into();

    for (path, data) in [
        ("/song", json!({"title": " \u{3000}"})),
        (
            "/song",
            json!({"title": "Song", "artists": [
                {"artist_id": member.id, "credit_name": "\u{0085}"}
            ]}),
        ),
        (
            "/artist",
            json!({
                "name": "Group",
                "artist_type": "Multiple",
                "memberships": [{
                    "artist_id": member.id,
                    "roles": [],
                    "tenure": [{"join_year": 2001, "leave_year": 2000}]
                }]
            }),
        ),
        (
            "/song",
            json!({"title": "Song", "artists": [
                {"artist_id": member.id},
                {"artist_id": member.id, "credit_name": "Another name"}
            ]}),
        ),
    ] {
        test_support::assert_bad_request(
            &app,
            &author,
            path,
            json!({"data": data, "description": ""}),
        )
        .await?;
    }
    Ok(())
}

const UNRESOLVED_ID: i32 = i32::MAX;

async fn assert_invalid_references(
    app: &Router,
    author: &User,
    entity: &str,
    valid: Value,
    invalid: Vec<(Value, Option<Value>)>,
) -> Result<()> {
    let id = test_support::create(app, author, entity, valid).await?;
    let editor =
        test_support::open_editor(app, author, entity, id, None).await?;
    for (data, unresolved) in invalid {
        let creation = test_support::assert_bad_request(
            app,
            author,
            &format!("/{entity}"),
            json!({"data": data, "description": ""}),
        )
        .await?;
        assert_eq!(creation["kind"], "InvalidInput", "{entity} {data}");

        let edit = test_support::assert_bad_request(
            app,
            author,
            &format!("/{entity}/{id}"),
            json!({
                "data": data, "description": "",
                "baseline_snapshot": editor["baseline_snapshot"]
            }),
        )
        .await?;
        if let Some(references) = unresolved {
            assert_eq!(edit["kind"], "InvalidReferences", "{entity} {data}");
            assert_eq!(edit["references"], references, "{entity} {data}");
        } else {
            assert_eq!(edit["kind"], "InvalidInput", "{entity} {data}");
        }
    }
    Ok(())
}

fn release(song_id: i32, artists: &[i32]) -> Value {
    let artists = artists
        .iter()
        .map(|id| json!({"artist_id": id}))
        .collect::<Vec<_>>();
    json!({
        "release_type": "Album", "title": "Album", "artists": [],
        "catalog_numbers": [], "credits": [], "discs": [{}],
        "release_events": [], "localized_titles": [], "links": [],
        "tracks": [{"song_id": song_id, "disc_index": 0, "artists": artists}]
    })
}

fn tag(target: i32, second_type: &str) -> Value {
    json!({
        "name": "Duplicate target", "type": "Genre",
        "relations": [
            {"related_tag_id": target, "type": "Inherit"},
            {"related_tag_id": target, "type": second_type}
        ]
    })
}

#[tokio::test]
async fn creating_and_editing_distinguish_invalid_input_from_unresolved_references()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("reference_author")
        .insert(conn)
        .await?
        .into();
    let artist = MockArtist::named("Contributor").insert(conn).await?;
    let track = MockSong::titled("Track").insert(conn).await?;
    let app = label::router()
        .merge(credit_role::router())
        .merge(artist::router())
        .merge(song::router())
        .merge(release::router())
        .merge(tag::router())
        .merge(correction::router())
        .with_state(ArcAppState::new(Arc::new(state)))
        .into();

    let create =
        |entity, data| test_support::create(&app, &author, entity, data);
    let target =
        create("tag", json!({"name": "Target", "type": "Genre"})).await?;
    let parent = create("credit-role", json!({"name": "Parent"})).await?;
    let label =
        |founders: &[i32]| json!({"name": "Label", "founders": founders});
    let role = |ids: &[i32]| json!({"name": "Role", "super_roles": ids});
    let name = json!({"language_id": 1, "name": "Translation"});
    let names = json!([name, name]);
    let credit = json!({"artist_id": artist.id});
    let credit_with_unresolved_role =
        json!({"artist_id": artist.id, "role_id": UNRESOLVED_ID});
    let song = |credits: Value| json!({"title": "Song", "credits": credits});

    let unresolved = |ids: &[i32]| {
        ids.iter()
            .map(|id| json!({"kind": "Unresolved", "id": id}))
            .collect::<Vec<_>>()
    };
    let references = |artists: &[i32], roles: &[i32]| {
        json!({
            "artists": unresolved(artists), "roles": unresolved(roles),
            "labels": [], "events": [], "songs": [], "tags": [], "languages": []
        })
    };

    let solo = json!({"name": "Artist", "artist_type": "Solo"});
    let mut duplicate_names = solo.clone();
    duplicate_names["localized_names"] = names.clone();
    let mut wrong_group_type = solo.clone();
    wrong_group_type["memberships"] = json!([
        {"artist_id": artist.id, "roles": [], "tenure": []}
    ]);

    for (entity, valid, invalid) in [
        (
            "artist",
            solo,
            vec![(duplicate_names, None), (wrong_group_type, None)],
        ),
        (
            "label",
            label(&[]),
            vec![
                (
                    label(&[artist.id, UNRESOLVED_ID]),
                    Some(references(&[UNRESOLVED_ID], &[])),
                ),
                (label(&[artist.id, artist.id]), None),
                (json!({"name": "Label", "localized_names": names}), None),
            ],
        ),
        (
            "credit-role",
            role(&[]),
            vec![
                (
                    role(&[parent, UNRESOLVED_ID]),
                    Some(references(&[], &[UNRESOLVED_ID])),
                ),
                (role(&[parent, parent]), None),
            ],
        ),
        (
            "song",
            json!({"title": "Song"}),
            vec![
                (json!({"title": "Song", "localized_titles": names}), None),
                (
                    song(json!([credit_with_unresolved_role])),
                    Some(references(&[], &[UNRESOLVED_ID])),
                ),
                (
                    song(json!([
                        {"artist_id": UNRESOLVED_ID},
                        credit_with_unresolved_role,
                        {"artist_id": UNRESOLVED_ID - 1}
                    ])),
                    Some(references(
                        &[UNRESOLVED_ID - 1, UNRESOLVED_ID],
                        &[UNRESOLVED_ID],
                    )),
                ),
                (song(json!([credit, credit])), None),
            ],
        ),
        (
            "tag",
            json!({"name": "Source", "type": "Genre"}),
            vec![
                (
                    json!({"name": "Source", "type": "Genre", "alt_names": ["Alias"]}),
                    None,
                ),
                (tag(target, "Derive"), None),
                (tag(target, "Inherit"), None),
            ],
        ),
        (
            "release",
            release(track.id, &[]),
            vec![
                (
                    release(track.id, &[artist.id, UNRESOLVED_ID]),
                    Some(references(&[UNRESOLVED_ID], &[])),
                ),
                (release(track.id, &[artist.id, artist.id]), None),
            ],
        ),
    ] {
        assert_invalid_references(&app, &author, entity, valid, invalid)
            .await?;
    }
    Ok(())
}
