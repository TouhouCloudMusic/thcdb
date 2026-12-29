use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use entity::{
    artist_alias, artist_link, artist_membership, artist_membership_tenure,
};
use infra_testing::MockUser;
use sea_orm::{ColumnTrait, EntityTrait, ModelTrait, QueryFilter, QuerySelect};
use serde_json::json;
use tokio::time::timeout;

use super::Service;
use crate::adapter::inbound::rest::middleware::append_global_middlewares;
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::artist;
use crate::features::correction::{
    self, NewCorrection, SubmissionError, service as correction_service,
    test_support,
};
use crate::features::user::User;
use crate::infra::integration_test::fixture::MockArtist;
use crate::infra::integration_test::test_state;

fn artist_correction_router(state: &ArcAppState) -> Router {
    artist::router()
        .merge(crate::features::credit_role::router())
        .merge(correction::router())
        .with_state(state.clone())
        .into()
}

async fn create_credit_role(
    app: &Router,
    author: &User,
    name: &str,
) -> Result<i32> {
    test_support::create(
        app,
        author,
        "credit-role",
        json!({"name": name, "super_roles": []}),
    )
    .await
}

async fn retained_membership_and_tenure_ids(
    conn: &infra_db::DatabaseConnection,
    group_id: i32,
    continuing_id: i32,
    vocalist_id: i32,
) -> Result<(i32, i32, i32)> {
    let membership = async |member_id: i32| {
        artist_membership::Entity::find()
            .filter(artist_membership::Column::GroupId.eq(group_id))
            .filter(artist_membership::Column::MemberId.eq(member_id))
            .one(conn)
            .await?
            .context("the artist belongs to the group")
    };
    let continuing = membership(continuing_id).await?;
    let vocalist_membership = membership(vocalist_id).await?;
    let retained = continuing
        .find_related(artist_membership_tenure::Entity)
        .filter(artist_membership_tenure::Column::JoinYear.eq(2018))
        .one(conn)
        .await?
        .context("the continuing member keeps the first tenure")?;
    Ok((continuing.id, vocalist_membership.id, retained.id))
}

#[tokio::test]
async fn approving_a_group_edit_replaces_memberships_with_their_roles_and_tenures()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author: User = MockUser::with_label("artist_revision_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "artist_revision_approver").await?;
    let departed = MockArtist::named("Departed member").insert(conn).await?;
    let vocalist = MockArtist::named("Vocalist").insert(conn).await?;
    let bassist = MockArtist::named("Bassist").insert(conn).await?;
    let member = MockArtist::named("New member").insert(conn).await?;
    let vocals =
        create_credit_role(&app, &author, "Vocals in group edit").await?;
    let bass = create_credit_role(&app, &author, "Bass in group edit").await?;
    let data = |memberships| {
        json!({
            "name": "Group with a revised lineup",
            "artist_type": "Multiple",
            "memberships": memberships,
        })
    };

    let original = json!([
        {"artist_id": departed.id, "roles": [vocals], "tenure": [{"join_year": 2012}]},
        {"artist_id": vocalist.id, "roles": [bass], "tenure": [{"join_year": 2018, "leave_year": 2021}]},
    ]);
    let group_id =
        test_support::create(&app, &author, "artist", data(original.clone()))
            .await?;
    let editor =
        test_support::open_editor(&app, &author, "artist", group_id, None)
            .await?;
    assert_eq!(editor["initial"]["memberships"], original);

    let continuing_id = test_support::create(
        &app,
        &author,
        "artist",
        json!({
            "name": "Continuing member",
            "artist_type": "Solo",
            "memberships": [
                {"artist_id": group_id, "roles": [vocals, bass], "tenure": [
                    {"join_year": 2018, "leave_year": 2021},
                    {"join_year": 2023}
                ]},
            ],
        }),
    )
    .await?;
    let retained_ids = || {
        retained_membership_and_tenure_ids(
            conn,
            group_id,
            continuing_id,
            vocalist.id,
        )
    };
    let before = retained_ids().await?;

    let revised = json!([
        {"artist_id": member.id, "roles": [vocals], "tenure": [{"join_year": 2024}]},
        {"artist_id": continuing_id, "roles": [bass], "tenure": [
            {"join_year": 2018, "leave_year": 2021},
            {"join_year": 2022}
        ]},
        {"artist_id": bassist.id, "roles": [bass], "tenure": [{"join_year": 2025}]},
        {"artist_id": vocalist.id, "roles": [vocals, bass], "tenure": [{"join_year": 2020}]},
    ]);
    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "artist",
        group_id,
        None,
        data(revised.clone()),
    )
    .await?;
    test_support::approve_latest(&state, correction_id, approver).await?;

    let editor =
        test_support::open_editor(&app, &author, "artist", group_id, None)
            .await?;
    assert_eq!(editor["initial"]["memberships"], revised);
    assert_eq!(retained_ids().await?, before);
    Ok(())
}

#[tokio::test]
async fn editing_a_group_proposal_loads_its_members_and_shared_role_once()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("group_editor")
        .insert(conn)
        .await?
        .into();
    let first = MockArtist::named("Aya").insert(conn).await?;
    let second = MockArtist::named("Marisa").insert(conn).await?;
    let role = create_credit_role(&app, &author, "Backing vocals").await?;
    let mut data = json!({"name": "Duo", "artist_type": "Multiple"});
    let id =
        test_support::create(&app, &author, "artist", data.clone()).await?;
    data["memberships"] = json!([
        {"artist_id": first.id, "roles": [role], "tenure": []},
        {"artist_id": second.id, "roles": [role], "tenure": []},
    ]);
    let proposal =
        test_support::submit_edit(&app, &author, "artist", id, None, data)
            .await?;

    let editor =
        test_support::open_editor(&app, &author, "artist", id, Some(proposal))
            .await?;
    assert_eq!(
        editor["references"]["artists"],
        json!([{"kind": "Resolved", "id": first.id, "name": "Aya"}, {"kind": "Resolved", "id": second.id, "name": "Marisa"}])
    );
    assert_eq!(
        editor["references"]["roles"],
        json!([{"kind": "Resolved", "id": role, "name": "Backing vocals"}])
    );
    Ok(())
}

#[tokio::test]
async fn a_deleted_member_stays_in_the_proposal_until_the_author_repairs_it()
-> Result<()> {
    use axum::body::to_bytes;
    use serde_json::Value;
    use tower::ServiceExt;

    use crate::adapter::inbound::rest::CurrentUser;

    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("membership_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "membership_approver").await?;
    let removed = MockArtist::named("Removed").insert(conn).await?.id;
    let retained = MockArtist::named("Retained").insert(conn).await?.id;
    let group = test_support::create(
        &app,
        &author,
        "artist",
        json!({"name": "Duo", "artist_type": "Multiple"}),
    )
    .await?;
    let memberships = json!([
        {"artist_id": removed, "roles": [], "tenure": []},
        {"artist_id": retained, "roles": [], "tenure": []},
    ]);
    let correction = test_support::submit_edit(&app, &author, "artist", group, None,
        json!({"name": "Duo", "artist_type": "Multiple", "memberships": memberships})).await?;
    let open = async || {
        test_support::open_editor(
            &app,
            &author,
            "artist",
            group,
            Some(correction),
        )
        .await
    };
    let editor = open().await?;
    entity::artist::Entity::delete_by_id(removed)
        .exec(conn)
        .await?;

    let invalid = json!({"kind": "Unresolved", "id": removed});
    let artists = json!([invalid, {"kind": "Resolved", "id": retained, "name": "Retained"}]);
    let reopened = open().await?;
    assert_eq!(reopened["kind"], "Edit");
    assert_eq!(reopened["initial"]["memberships"], memberships);
    assert_eq!(reopened["references"]["artists"], artists);

    let preview = format!("/correction/edit/artist/{group}/preview");
    let submit = format!("/artist/{group}/correction/{correction}");
    let mut draft = json!({
        "data": editor["initial"], "description": "Updated group",
        "baseline_snapshot": editor["baseline_snapshot"],
        "submission_id": editor["submission"]["submission_id"],
    });
    let reject = async |path: &str,
                        status: StatusCode,
                        mut body: Value|
           -> Result<Value> {
        if path == preview {
            body["correction_id"] = json!(correction);
        }
        let request = Request::post(path)
            .extension(CurrentUser(author.clone()))
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))?;
        let response = app.clone().oneshot(request).await?;
        assert_eq!(response.status(), status);
        let body = to_bytes(response.into_body(), 64 * 1024).await?;
        Ok(serde_json::from_slice(&body)?)
    };
    for path in [&preview, &submit] {
        let error =
            reject(path, StatusCode::BAD_REQUEST, draft.clone()).await?;
        assert_eq!(
            error,
            json!({
                "kind": "InvalidReferences",
                "references": {
                    "artists": [invalid], "roles": [], "labels": [], "events": [],
                    "songs": [], "tags": [], "languages": [],
                }
            })
        );
    }

    let rename = test_support::submit_edit(
        &app,
        &author,
        "artist",
        group,
        None,
        json!({"name": "Renamed", "artist_type": "Multiple"}),
    )
    .await?;
    test_support::approve_latest(&state, rename, approver).await?;
    let outdated = open().await?;
    assert_eq!(outdated["kind"], "Outdated");
    assert_eq!(outdated["references"]["artists"], artists);
    assert_eq!(outdated["merge"]["merged"]["memberships"], memberships);
    assert_eq!(outdated["merge"]["conflicts"], json!([]));
    for path in [&preview, &submit] {
        let error = reject(path, StatusCode::CONFLICT, draft.clone()).await?;
        assert_eq!(error["kind"], "PublishedChanged");
        assert_eq!(error["edit"]["references"]["artists"], artists);
        assert_eq!(error["edit"]["merge"], outdated["merge"]);
    }

    draft["baseline_snapshot"] = outdated["baseline_snapshot"].clone();
    draft["data"] = outdated["merge"]["merged"].clone();
    draft["data"]["memberships"] = json!([memberships[1]]);
    let mut repaired_preview = draft.clone();
    repaired_preview["correction_id"] = json!(correction);
    let diff =
        test_support::post(&app, &author, &preview, repaired_preview).await?;
    assert!(
        !diff
            .as_array()
            .context("a preview returns a list of changes")?
            .is_empty()
    );
    test_support::post(&app, &author, &submit, draft).await?;
    let repaired = open().await?;
    assert_eq!(repaired["kind"], "Edit");
    assert_eq!(repaired["initial"]["memberships"], json!([memberships[1]]));
    Ok(())
}

#[tokio::test]
async fn rejoining_appends_to_both_lists_after_removals_from_opposite_sides()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("returning_member_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "returning_member_approver").await?;
    let returning = MockArtist::named("Returning").insert(conn).await?.id;
    let staying = MockArtist::named("Staying").insert(conn).await?.id;
    let membership = |id| json!({"artist_id": id, "roles": [], "tenure": []});
    let lineup = |memberships| {
        json!({
            "name": "Original group", "artist_type": "Multiple",
            "memberships": memberships,
        })
    };
    let original = lineup(json!([membership(returning), membership(staying)]));
    let group = test_support::create(&app, &author, "artist", original).await?;

    let create_group = async |name: &str| {
        let data = json!({"name": name, "artist_type": "Multiple"});
        test_support::create(&app, &author, "artist", data).await
    };
    let first = create_group("First group").await?;
    let second = create_group("Second group").await?;
    let temporary = create_group("Temporary group").await?;
    let leave = test_support::submit_edit(
        &app,
        &author,
        "artist",
        returning,
        None,
        json!({
            "name": "Returning", "artist_type": "Solo",
            "memberships": [
                membership(temporary), membership(second), membership(first),
            ],
        }),
    )
    .await?;
    test_support::approve_latest(&state, leave, approver.clone()).await?;

    let remove = test_support::submit_edit(
        &app,
        &author,
        "artist",
        temporary,
        None,
        json!({"name": "Temporary group", "artist_type": "Multiple", "memberships": []}),
    )
    .await?;
    test_support::approve_latest(&state, remove, approver.clone()).await?;

    let memberships = async |id| {
        let editor =
            test_support::open_editor(&app, &author, "artist", id, None)
                .await?;
        anyhow::Ok(editor["initial"]["memberships"].clone())
    };
    assert_eq!(memberships(group).await?, json!([membership(staying)]));
    assert_eq!(
        memberships(returning).await?,
        json!([membership(second), membership(first)])
    );

    let revised = json!([membership(staying), membership(returning)]);
    let rejoin = test_support::submit_edit(
        &app,
        &author,
        "artist",
        group,
        None,
        lineup(revised.clone()),
    )
    .await?;
    test_support::approve_latest(&state, rejoin, approver).await?;

    assert_eq!(memberships(group).await?, revised);
    assert_eq!(
        memberships(returning).await?,
        json!([membership(second), membership(first), membership(group)])
    );
    Ok(())
}

#[tokio::test]
async fn pending_member_and_group_reorders_can_be_approved_independently()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("membership_order_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "membership_order_approver").await?;
    let other_member = MockArtist::named("Other member").insert(conn).await?.id;
    let group = test_support::create(&app, &author, "artist", json!({
        "name": "Membership order group", "artist_type": "Multiple",
        "memberships": [{"artist_id": other_member, "roles": [], "tenure": [{"leave_year": 2002}]}],
    })).await?;
    let other_group = test_support::create(
        &app,
        &author,
        "artist",
        json!({
            "name": "Other group", "artist_type": "Multiple",
        }),
    )
    .await?;
    let member = test_support::create(
        &app,
        &author,
        "artist",
        json!({
            "name": "Membership order member", "artist_type": "Solo",
            "memberships": [
                {"artist_id": group, "roles": [], "tenure": [{"join_year": 2001}]},
                {"artist_id": other_group, "roles": [], "tenure": []},
            ],
        }),
    )
    .await?;

    let reorder = async |id, expected_tenure| {
        let mut data =
            test_support::open_editor(&app, &author, "artist", id, None)
                .await?["initial"]
                .take();
        assert_eq!(data["memberships"][0]["tenure"], expected_tenure);
        data["memberships"]
            .as_array_mut()
            .context("the artist has memberships")?
            .reverse();
        let edit = test_support::submit_edit(
            &app,
            &author,
            "artist",
            id,
            None,
            data.clone(),
        )
        .await?;
        anyhow::Ok((edit, data))
    };
    let (members_edit, members) =
        reorder(group, json!([{"leave_year": 2002}])).await?;
    let (groups_edit, groups) =
        reorder(member, json!([{"join_year": 2001}])).await?;
    test_support::approve_latest(&state, members_edit, approver.clone())
        .await?;
    test_support::approve_latest(&state, groups_edit, approver).await?;

    let details =
        artist_repo::find::find_many(conn, "Membership order", None, None)
            .await?;
    for (id, expected, input) in [
        (group, [member, other_member], members),
        (member, [other_group, group], groups),
    ] {
        let detail = details
            .iter()
            .find(|artist| artist.id == id)
            .context("artist after membership reordering")?;
        assert_eq!(
            detail
                .memberships
                .iter()
                .map(|row| row.artist.id)
                .collect::<Vec<_>>(),
            expected
        );
        let editor =
            test_support::open_editor(&app, &author, "artist", id, None)
                .await?;
        assert_eq!(editor["initial"]["memberships"], input["memberships"]);
    }
    Ok(())
}

#[tokio::test]
async fn reordering_roles_in_a_group_makes_the_members_pending_rename_outdated()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("role_order_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "role_order_approver").await?;
    let vocalist = create_credit_role(&app, &author, "Vocalist").await?;
    let bassist = create_credit_role(&app, &author, "Bassist").await?;
    let member = MockArtist::named("Member").insert(conn).await?.id;
    let group = test_support::create(&app, &author, "artist", json!({
        "name": "Group", "artist_type": "Multiple",
        "memberships": [{"artist_id": member, "roles": [vocalist, bassist], "tenure": []}],
    })).await?;
    let mut artist_data =
        test_support::open_editor(&app, &author, "artist", member, None)
            .await?["initial"]
            .take();
    artist_data["name"] = json!("Renamed");
    let rename = test_support::submit_edit(
        &app,
        &author,
        "artist",
        member,
        None,
        artist_data,
    )
    .await?;
    let mut group_data =
        test_support::open_editor(&app, &author, "artist", group, None).await?
            ["initial"]
            .take();
    group_data["memberships"][0]["roles"] = json!([bassist, vocalist]);
    let reorder = test_support::submit_edit(
        &app, &author, "artist", group, None, group_data,
    )
    .await?;
    test_support::approve_latest(&state, reorder, approver.clone()).await?;

    let result = correction_service::approve_submission(
        &state.sea_orm_repo,
        state.user_events.clone(),
        test_support::latest_submission_ref(conn, rename).await?,
        approver,
    )
    .await;
    assert!(matches!(
        result,
        Err(correction::ModerationError::Conflict(_))
    ));
    for (id, other, correction_id) in
        [(member, group, Some(rename)), (group, member, None)]
    {
        let editor = test_support::open_editor(
            &app,
            &author,
            "artist",
            id,
            correction_id,
        )
        .await?;
        let data = if correction_id.is_some() {
            assert_eq!(editor["kind"], "Outdated");
            &editor["merge"]["merged"]
        } else {
            assert_eq!(editor["kind"], "New");
            &editor["initial"]
        };
        assert_eq!(
            editor["baseline_snapshot"]["memberships"],
            json!([{
                "member_id": member, "group_id": group,
                "roles": [bassist, vocalist], "tenures": []
            }])
        );
        assert_eq!(
            data["memberships"],
            json!([{"artist_id": other, "roles": [bassist, vocalist], "tenure": []}])
        );
        let detail = artist_repo::find::find_one(conn, id, None, None)
            .await?
            .context("artist after a membership role change")?;
        assert_eq!(
            detail.memberships[0]
                .roles
                .iter()
                .map(|role| role.id)
                .collect::<Vec<_>>(),
            [bassist, vocalist]
        );
    }
    Ok(())
}

#[tokio::test]
async fn creating_and_editing_artists_reject_invalid_memberships() -> Result<()>
{
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("invalid_membership_author")
        .insert(conn)
        .await?
        .into();
    let solo = MockArtist::named("Solo").insert(conn).await?.id;
    let membership = |id| json!({"artist_id": id, "roles": [], "tenure": []});
    let group = test_support::create(
        &app,
        &author,
        "artist",
        json!({"name": "Group", "artist_type": "Multiple", "memberships": [membership(solo)]}),
    )
    .await?;
    let unknown = test_support::create(
        &app,
        &author,
        "artist",
        json!({"name": "Unknown", "artist_type": "Unknown"}),
    )
    .await?;
    let duplicates = vec![
        membership(solo),
        json!({"artist_id": solo, "roles": [], "tenure": [{"join_year": 2020}]}),
    ];
    let edit = async |id| {
        let editor =
            test_support::open_editor(&app, &author, "artist", id, None)
                .await?;
        anyhow::Ok((
            format!("/artist/{id}"),
            editor["baseline_snapshot"].clone(),
        ))
    };
    let solo_edit = edit(solo).await?;
    let group_edit = edit(group).await?;
    for (target, artist_type, memberships) in [
        (None, "Solo", vec![membership(solo)]),
        (None, "Multiple", vec![membership(group)]),
        (None, "Unknown", vec![membership(group)]),
        (Some(&solo_edit), "Solo", vec![membership(unknown)]),
        (Some(&solo_edit), "Multiple", vec![membership(unknown)]),
        (Some(&solo_edit), "Multiple", vec![membership(solo)]),
        (Some(&solo_edit), "Multiple", vec![membership(group)]),
        (Some(&group_edit), "Multiple", duplicates),
    ] {
        let mut body = json!({
            "description": "",
            "data": {
                "name": "Artist",
                "artist_type": artist_type,
                "memberships": memberships,
            },
        });
        let path = if let Some((path, baseline)) = target {
            body["baseline_snapshot"] = baseline.clone();
            path.as_str()
        } else {
            "/artist"
        };
        test_support::assert_bad_request(&app, &author, path, body).await?;
    }
    Ok(())
}

#[tokio::test]
async fn stale_group_edits_drop_a_departed_member_before_checking_their_new_type()
-> Result<()> {
    use axum::body::to_bytes;
    use serde_json::Value;
    use tower::ServiceExt;

    use crate::adapter::inbound::rest::CurrentUser;

    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("stale_group_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "stale_group_approver").await?;
    let member = MockArtist::named("Member").insert(conn).await?.id;
    let mut group_data = json!({
        "name": "Group", "artist_type": "Multiple",
        "memberships": [{"artist_id": member, "roles": [], "tenure": []}],
    });
    let group =
        test_support::create(&app, &author, "artist", group_data.clone())
            .await?;
    group_data["name"] = json!("First proposal");
    let correction = test_support::submit_edit(
        &app, &author, "artist", group, None, group_data,
    )
    .await?;
    let editor = test_support::open_editor(
        &app,
        &author,
        "artist",
        group,
        Some(correction),
    )
    .await?;

    let change = test_support::submit_edit(
        &app,
        &author,
        "artist",
        member,
        None,
        json!({"name": "Member", "artist_type": "Multiple"}),
    )
    .await?;
    test_support::approve_latest(&state, change, approver).await?;

    let mut draft = json!({
        "data": editor["initial"],
        "description": "",
        "baseline_snapshot": editor["baseline_snapshot"],
        "submission_id": editor["submission"]["submission_id"],
    });
    draft["data"]["name"] = json!("Local rename");
    let mut preview = draft.clone();
    preview["correction_id"] = json!(correction);
    for (path, body) in [
        (format!("/correction/edit/artist/{group}/preview"), preview),
        (format!("/artist/{group}/correction/{correction}"), draft),
    ] {
        let request = Request::post(path)
            .extension(CurrentUser(author.clone()))
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))?;
        let response = app.clone().oneshot(request).await?;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = to_bytes(response.into_body(), 64 * 1024).await?;
        let conflict: Value = serde_json::from_slice(&body)?;
        assert_eq!(conflict["kind"], "PublishedChanged");
        let merge = &conflict["edit"]["merge"];
        assert_eq!(merge["entity_type"], "Artist");
        assert_eq!(merge["merged"]["name"], "Local rename");
        assert_eq!(merge["merged"]["memberships"], json!([]));
        assert_eq!(merge["conflicts"], json!([]));
    }
    Ok(())
}

#[tokio::test]
async fn approval_rejects_a_pending_membership_when_the_group_becomes_a_solo_artist()
-> Result<()> {
    use artist_membership::Column::{GroupId, MemberId};

    use crate::shared::http::api_response::AppError;

    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("pending_membership_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "pending_membership_approver").await?;
    let member = MockArtist::named("Member").insert(conn).await?.id;
    let create_group = async |name: &str| {
        let data = json!({"name": name, "artist_type": "Multiple"});
        test_support::create(&app, &author, "artist", data).await
    };
    let deleted = create_group("Deleted").await?;
    let group = create_group("Group").await?;
    let retained = create_group("Retained").await?;
    let join = test_support::submit_edit(
        &app,
        &author,
        "artist",
        member,
        None,
        json!({
            "name": "Member", "artist_type": "Solo",
            "memberships": [
                {"artist_id": retained, "roles": [], "tenure": []},
                {"artist_id": group, "roles": [], "tenure": []},
                {"artist_id": deleted, "roles": [], "tenure": []},
            ],
        }),
    )
    .await?;
    let change_type = test_support::submit_edit(
        &app,
        &author,
        "artist",
        group,
        None,
        json!({"name": "Group", "artist_type": "Solo"}),
    )
    .await?;
    entity::artist::Entity::delete_by_id(deleted)
        .exec(conn)
        .await?;
    let error = test_support::approval_conflict_after_waiting(
        &state,
        approver,
        change_type,
        join,
    )
    .await?;
    assert_eq!(AppError::from(error).status_code(), StatusCode::CONFLICT);
    let app = append_global_middlewares(app, &state);
    let detail = test_support::request(
        &app,
        Request::get(format!("/correction/{join}"))
            .extension(ConnectInfo("127.0.0.1:49321".parse::<SocketAddr>()?))
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(detail["review"]["upstream_changes"], json!([]));
    assert_eq!(
        detail["review"]["issues"],
        json!([
            {
                "kind": "InvalidMembershipReference",
                "reference": {
                    "reason": "TypeMismatch",
                    "artist_id": group,
                    "expected": "Multiple",
                    "actual": "Solo",
                },
            },
            {
                "kind": "InvalidMembershipReference",
                "reference": {"reason": "Missing", "artist_id": deleted},
            },
        ])
    );
    let membership = artist_membership::Entity::find()
        .filter(MemberId.eq(member).or(GroupId.eq(member)))
        .one(conn)
        .await?;
    assert!(membership.is_none());
    Ok(())
}

#[tokio::test]
async fn approving_a_change_from_solo_to_group_replaces_former_groups_with_members()
-> Result<()> {
    use artist_membership::Column::{GroupId, MemberId};

    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("artist_type_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "artist_type_approver").await?;
    let group_id = test_support::create(
        &app,
        &author,
        "artist",
        json!({"name": "Former group", "artist_type": "Multiple"}),
    )
    .await?;
    let member = MockArtist::named("New member").insert(conn).await?;
    let data = |artist_type: &str, related_id: i32| {
        json!({
            "name": "Kobayashi",
            "artist_type": artist_type,
            "memberships": [{"artist_id": related_id, "roles": [], "tenure": []}],
        })
    };
    let id =
        test_support::create(&app, &author, "artist", data("Solo", group_id))
            .await?;
    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "artist",
        id,
        None,
        data("Multiple", member.id),
    )
    .await?;

    let memberships = || {
        artist_membership::Entity::find()
            .select_only()
            .columns([MemberId, GroupId])
            .filter(MemberId.eq(id).or(GroupId.eq(id)))
            .into_tuple::<(i32, i32)>()
    };
    assert_eq!(memberships().all(conn).await?, [(id, group_id)]);

    test_support::approve_latest(&state, correction_id, approver).await?;

    let artist = entity::artist::Entity::find_by_id(id)
        .one(conn)
        .await?
        .context("the artist should still exist after approval")?;
    assert_eq!(artist.artist_type, entity::enums::ArtistType::Multiple);
    assert_eq!(memberships().all(conn).await?, [(member.id, id)]);
    Ok(())
}

#[tokio::test]
async fn changing_an_artist_to_unknown_removes_memberships_on_approval()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("unknown_artist_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "unknown_artist_approver").await?;
    let group = test_support::create(
        &app,
        &author,
        "artist",
        json!({"name": "Group", "artist_type": "Multiple"}),
    )
    .await?;
    let solo = test_support::create(
        &app,
        &author,
        "artist",
        json!({
            "name": "Solo", "artist_type": "Solo",
            "memberships": [{"artist_id": group, "roles": [], "tenure": []}],
        }),
    )
    .await?;
    let change = test_support::submit_edit(
        &app,
        &author,
        "artist",
        solo,
        None,
        json!({"name": "Solo", "artist_type": "Unknown"}),
    )
    .await?;
    let membership = || {
        artist_membership::Entity::find()
            .filter(artist_membership::Column::MemberId.eq(solo))
            .filter(artist_membership::Column::GroupId.eq(group))
    };
    assert!(membership().one(conn).await?.is_some());
    test_support::approve_latest(&state, change, approver).await?;
    assert!(membership().one(conn).await?.is_none());
    let artist = artist_repo::find::find_one(conn, solo, None, None)
        .await?
        .context("the artist should still exist after approval")?;
    assert_eq!(artist.artist_type, entity::enums::ArtistType::Unknown);
    assert!(artist.memberships.is_empty());
    let editor =
        test_support::open_editor(&app, &author, "artist", solo, None).await?;
    assert_eq!(editor["initial"]["memberships"], json!([]));
    Ok(())
}

async fn lock_retained_alias_and_link(
    tx: &infra_db::DatabaseTransaction,
    id: i32,
    retained: i32,
) -> Result<()> {
    infra_db::query::lock_rows(tx, entity::artist::Column::Id, [retained])
        .await?;
    artist_alias::Entity::find_by_id((retained, id))
        .lock_exclusive()
        .one(tx)
        .await?
        .context("the artist and retained alias are linked")?;
    artist_link::Entity::find()
        .filter(artist_link::Column::ArtistId.eq(id))
        .filter(artist_link::Column::Url.eq("https://example.com/"))
        .lock_exclusive()
        .one(tx)
        .await?
        .context("the retained link should use the canonical URL")?;
    Ok(())
}

#[tokio::test]
async fn approving_an_artist_edit_clears_the_location_and_replaces_aliases_and_links()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("artist_profile_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "artist_profile_approver").await?;
    let old_alias = MockArtist::named("Old alias").insert(conn).await?;
    let retained = MockArtist::named("Retained alias").insert(conn).await?;
    let id = test_support::create(&app, &author, "artist", json!({
        "name": "Solo artist",
        "artist_type": "Solo",
        "start_location": {"country": "JP", "province": "Kyoto", "city": "Uji"},
        "current_location": {"country": "JP"},
        "aliases": [old_alias.id, retained.id],
        "localized_names": [
            {"language_id": 1, "name": "Kept name"},
            {"language_id": 1, "name": "Old name"}
        ],
        "text_aliases": ["Beta", "Alpha", "Beta"],
        "links": ["https://example.com/old", "HTTPS://EXAMPLE.COM:443", "https://EXAMPLE.COM"],
    })).await?;
    let before =
        serde_json::to_value(artist_repo::correction::load(conn, id).await?)?;
    assert_eq!(
        before["start_location"],
        json!({"country": "JP", "province": "Kyoto", "city": "Uji"})
    );
    assert_eq!(before["current_location"], json!({"country": "JP"}));
    assert_eq!(before["aliases"], json!([old_alias.id, retained.id]));
    assert_eq!(before["text_alias"], json!(["Beta", "Alpha", "Beta"]));
    assert_eq!(
        before["links"],
        json!(["https://example.com/old", "https://example.com/"])
    );

    let new_alias = MockArtist::named("New alias").insert(conn).await?;
    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "artist",
        id,
        None,
        json!({
            "name": "Solo artist",
            "artist_type": "Solo",
            "start_location": {},
            "current_location": {"country": "JP"},
            "aliases": [new_alias.id, retained.id],
            "localized_names": [
                {"language_id": 1, "name": "Kept name"},
                {"language_id": 2, "name": "New name"}
            ],
            "text_aliases": ["Beta", "Beta", "Alpha"],
            "links": ["https://example.com/new", "https://example.com/", "https://EXAMPLE.COM:443/new"],
        }),
    )
    .await?;
    let other = state.sea_orm_repo.begin_tx().await?;
    lock_retained_alias_and_link(other.conn(), id, retained.id).await?;
    timeout(
        Duration::from_secs(10),
        test_support::approve_latest(&state, correction_id, approver),
    )
    .await
    .context("approval must not touch the retained alias or link")??;
    other.rollback().await?;

    let after =
        serde_json::to_value(artist_repo::correction::load(conn, id).await?)?;
    assert!(after["start_location"].is_null());
    assert_eq!(after["current_location"], json!({"country": "JP"}));
    assert_eq!(after["aliases"], json!([new_alias.id, retained.id]));
    assert_eq!(
        after["localized_names"],
        json!([
            {"language_id": 1, "name": "Kept name"},
            {"language_id": 2, "name": "New name"}
        ])
    );
    assert_eq!(after["text_alias"], json!(["Beta", "Beta", "Alpha"]));
    assert_eq!(
        after["links"],
        json!(["https://example.com/new", "https://example.com/"])
    );
    let detail = artist_repo::find::find_one(conn, id, None, None)
        .await?
        .context("artist after approval")?;
    assert_eq!(
        serde_json::to_value(detail.text_aliases)?,
        after["text_alias"]
    );
    assert_eq!(serde_json::to_value(detail.links)?, after["links"]);
    Ok(())
}

#[tokio::test]
async fn concurrent_alias_reorders_and_reinsertions_preserve_both_orders()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("alias_order_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "alias_order_approver").await?;
    let first = MockArtist::named("Alias order first")
        .insert(conn)
        .await?
        .id;
    let artist = |name, aliases: &[i32]| json!({"name": name, "artist_type": "Solo", "aliases": aliases});
    let middle_name = "Alias order middle";
    let last_name = "Alias order last";
    let middle = test_support::create(
        &app,
        &author,
        "artist",
        artist(middle_name, &[first]),
    )
    .await?;
    let last = test_support::create(
        &app,
        &author,
        "artist",
        artist(last_name, &[first, middle]),
    )
    .await?;

    let edit = |id, name, aliases: &[i32]| {
        test_support::submit_edit(
            &app,
            &author,
            "artist",
            id,
            None,
            artist(name, aliases),
        )
    };
    let middle_edit = edit(middle, middle_name, &[last, first]).await?;
    let last_edit = edit(last, last_name, &[middle, first]).await?;
    test_support::approve_after_waiting(
        &state,
        approver.clone(),
        middle_edit,
        last_edit,
    )
    .await??;

    let details =
        artist_repo::find::find_many(conn, "Alias order", None, None).await?;
    for (id, expected) in [
        (middle, [last, first]),
        (first, [middle, last]),
        (last, [middle, first]),
    ] {
        let detail = details
            .iter()
            .find(|artist| artist.id == id)
            .context("artist after alias reordering")?;
        assert_eq!(
            detail
                .aliases
                .iter()
                .map(|alias| alias.id)
                .collect::<Vec<_>>(),
            expected
        );
        let snapshot = artist_repo::correction::load(conn, id).await?;
        assert_eq!(serde_json::to_value(snapshot)?["aliases"], json!(expected));
    }

    for aliases in [vec![], vec![first, last]] {
        let edit = edit(middle, middle_name, &aliases).await?;
        test_support::approve_latest(&state, edit, approver.clone()).await?;
        let snapshot = artist_repo::correction::load(conn, middle).await?;
        assert_eq!(serde_json::to_value(snapshot)?["aliases"], json!(aliases));
    }

    for (id, expected) in [(first, [last, middle]), (last, [first, middle])] {
        let snapshot = artist_repo::correction::load(conn, id).await?;
        assert_eq!(serde_json::to_value(snapshot)?["aliases"], json!(expected));
    }
    Ok(())
}

#[tokio::test]
async fn renaming_an_artist_waits_for_alias_or_membership_removal_then_fails_as_outdated()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("artist_relation_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "artist_relation_approver").await?;
    for relation in ["aliases", "memberships"] {
        let artist = MockArtist::named("Original name").insert(conn).await?;
        let link = |id: i32| match relation {
            "aliases" => json!([id]),
            _ => json!([{"artist_id": id, "roles": [], "tenure": []}]),
        };
        let group = json!({"name": "Group", "artist_type": "Multiple"});
        let mut original = group.clone();
        original[relation] = link(artist.id);
        let group_id =
            test_support::create(&app, &author, "artist", original).await?;
        let removal = test_support::submit_edit(
            &app, &author, "artist", group_id, None, group,
        )
        .await?;
        let mut renamed = json!({"name": "New name", "artist_type": "Solo"});
        renamed[relation] = link(group_id);
        let rename = test_support::submit_edit(
            &app, &author, "artist", artist.id, None, renamed,
        )
        .await?;
        let error = test_support::approval_conflict_after_waiting(
            &state,
            approver.clone(),
            removal,
            rename,
        )
        .await?;
        assert!(matches!(error, correction::ModerationError::Conflict(_)));
    }
    Ok(())
}

#[tokio::test]
async fn creating_an_artist_rejects_missing_references_as_validation_errors()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let service = Service {
        repo: state.sea_orm_repo,
    };
    let conn = &service.repo.conn;
    let author: User = MockUser::with_label("artist_reference_author")
        .insert(conn)
        .await?
        .into();
    let member = MockArtist::named("Existing member").insert(conn).await?;
    for mut input in [
        json!({"aliases": [member.id, -1]}),
        json!({"memberships": [{"artist_id": -1, "roles": [], "tenure": []}]}),
        json!({"memberships": [{"artist_id": member.id, "roles": [-1], "tenure": []}]}),
        json!({"localized_names": [{"language_id": -1, "name": "Group"}]}),
    ] {
        input["name"] = json!("Group with a missing reference");
        input["artist_type"] = json!("Multiple");
        let result = service
            .create(NewCorrection {
                data: serde_json::from_value(input)?,
                author: author.clone(),
                description: String::new(),
            })
            .await;
        assert!(matches!(result, Err(SubmissionError::Validation(_))));
    }
    Ok(())
}
