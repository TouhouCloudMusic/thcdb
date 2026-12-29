use std::sync::Arc;

use anyhow::Result;
use infra_testing::MockUser;
use serde_json::json;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{self, test_support};
use crate::features::credit_role as credit_role_feature;
use crate::infra::integration_test::test_state;

#[tokio::test]
async fn approval_uses_the_latest_credit_role_submission_and_replaces_inheritance()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = credit_role_feature::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("credit_role_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "credit_role_approver").await?;
    let role = |name, super_roles: &[i32]| json!({"name": name, "super_roles": super_roles});
    let create = |name, parents: &[i32]| {
        test_support::create(&app, &author, "credit-role", role(name, parents))
    };
    let original_parent = create("Original parent", &[]).await?;
    let retained_parent = create("Retained parent", &[]).await?;
    let new_parent = create("New parent", &[original_parent]).await?;
    let role_id =
        create("Original role", &[original_parent, retained_parent]).await?;

    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "credit-role",
        role_id,
        None,
        role("First proposal", &[new_parent, retained_parent]),
    )
    .await?;
    let editor = test_support::open_editor(
        &app,
        &author,
        "credit-role",
        role_id,
        Some(correction_id),
    )
    .await?;
    assert_eq!(editor["initial"]["name"], "First proposal");
    assert_eq!(
        editor["initial"]["inherits"],
        json!([retained_parent, new_parent])
    );
    let revised = test_support::post(
        &app,
        &author,
        &format!("/credit-role/{role_id}/correction/{correction_id}"),
        json!({
            "data": role("Latest proposal", &[retained_parent, new_parent]),
            "baseline_snapshot": editor["baseline_snapshot"],
            "submission_id": editor["submission"]["submission_id"],
            "description": "",
        }),
    )
    .await?;
    assert_eq!(revised["correction_id"], correction_id);

    test_support::approve_latest(&state, correction_id, approver).await?;

    let approved =
        test_support::open_editor(&app, &author, "credit-role", role_id, None)
            .await?;
    assert!(approved.get("initial").is_none());
    assert_eq!(approved["baseline_snapshot"]["name"], "Latest proposal");
    assert_eq!(
        approved["baseline_snapshot"]["inherits"],
        json!([retained_parent, new_parent])
    );

    let parent = test_support::open_editor(
        &app,
        &author,
        "credit-role",
        new_parent,
        None,
    )
    .await?;
    assert_eq!(
        parent["baseline_snapshot"]["inherits"],
        json!([original_parent])
    );
    Ok(())
}
