use std::net::SocketAddr;
use std::num::NonZeroU8;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use correction_core::SubmissionRef;
use entity::enums::{CorrectionStatus, NotificationEventType};
use entity::{
    correction, correction_submission, event_link, notification_event,
};
use infra_db::search_key;
use infra_testing::MockUser;
use notification_core::CorrectionModerationAction;
use notification_service::{
    NotificationBody, NotificationListQuery, NotificationState,
};
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serde_json::json;
use tokio::sync::broadcast::error::TryRecvError;
use tokio::time::timeout;
use tower::ServiceExt;

use super::{ModerationError, approve_submission};
use crate::adapter::inbound::rest::CurrentUser;
use crate::adapter::inbound::rest::middleware::append_global_middlewares;
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::test_support;
use crate::features::user::User;
use crate::features::user_event::UserEvent;
use crate::features::{correction as correction_feature, event};
use crate::infra::integration_test::test_state;

struct PendingEventCorrection {
    app: Router,
    state: ArcAppState,
    event_id: i32,
    target: SubmissionRef,
    author: User,
}

impl PendingEventCorrection {
    async fn new() -> Result<Self> {
        let (state, _images) = test_state().await?;
        let state = ArcAppState::new(Arc::new(state));
        let conn = &state.sea_orm_repo.conn;
        let author: User = MockUser::with_label("event_author")
            .insert(conn)
            .await?
            .into();
        let app = event::router()
            .merge(correction_feature::router())
            .with_state(state.clone())
            .into();
        let event_id = test_support::create(
            &app,
            &author,
            "event",
            json!({
                "name": "Original event",
                "alternative_names": ["Retained alias", "青龍圖鑑", "Retained alias"],
                "links": ["HTTP://EXAMPLE.COM:80/original"],
            }),
        )
        .await?;
        let correction_id = test_support::submit_edit(
            &app,
            &author,
            "event",
            event_id,
            None,
            json!({
                "name": "Proposed event",
                "alternative_names": ["Retained alias", "白髮夜話"],
                "links": ["HTTPS://EXAMPLE.COM:443/proposed?b=2&a=1#Line"],
            }),
        )
        .await?;
        let target =
            test_support::latest_submission_ref(conn, correction_id).await?;
        Ok(Self {
            app,
            state,
            event_id,
            target,
            author,
        })
    }

    async fn correction(&self) -> Result<correction::Model> {
        correction_core::find_by_id(
            &self.state.sea_orm_repo.conn,
            self.target.correction_id,
        )
        .await?
        .context("the event correction should still exist")
    }

    async fn detail(&self) -> Result<serde_json::Value> {
        let app = append_global_middlewares(self.app.clone(), &self.state);
        test_support::request(
            &app,
            Request::get(format!("/correction/{}", self.target.correction_id))
                .extension(ConnectInfo(
                    "127.0.0.1:49321".parse::<SocketAddr>()?,
                ))
                .body(Body::empty())?,
        )
        .await
    }

    async fn moderate(
        &self,
        user: &User,
        decision: &str,
        submission_id: i64,
    ) -> Result<StatusCode> {
        let request = Request::post(format!(
            "/correction/{}?decision={decision}&submission_id={submission_id}",
            self.target.correction_id,
        ))
        .extension(CurrentUser(user.clone()))
        .body(Body::empty())?;
        Ok(self.app.clone().oneshot(request).await?.status())
    }
}

#[tokio::test]
async fn editing_an_event_with_a_broken_link_requires_repairing_it_before_submission()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.sea_orm_repo.conn;
    let author: User = MockUser::with_label("link_author")
        .insert(conn)
        .await?
        .into();
    let app: Router = event::router()
        .merge(correction_feature::router())
        .with_state(state.clone())
        .into();
    let id = test_support::create(
        &app,
        &author,
        "event",
        json!({"name":"Original"}),
    )
    .await?;
    event_link::Entity::insert(event_link::ActiveModel {
        event_id: Set(id),
        url: Set("not a URL".to_owned()),
        position: Set(0),
        ..Default::default()
    })
    .exec(conn)
    .await?;

    let path = format!("/event/{id}");
    let detail =
        test_support::request(&app, Request::get(&path).body(Body::empty())?)
            .await?;
    assert_eq!(detail["links"], json!(["not a URL"]));
    let editor =
        test_support::open_editor(&app, &author, "event", id, None).await?;
    assert!(editor.get("initial").is_none());
    let mut data = editor["baseline_snapshot"].clone();
    assert_eq!(data["links"], detail["links"]);
    data["name"] = json!("Renamed");
    test_support::assert_bad_request(
        &app,
        &author,
        &path,
        json!({
            "description": "", "data": data,
            "baseline_snapshot": editor["baseline_snapshot"]
        }),
    )
    .await?;

    data["links"] = json!(["https://example.com/"]);
    let correction =
        test_support::submit_edit(&app, &author, "event", id, None, data)
            .await?;
    let moderator = test_support::moderator(conn, "link_moderator").await?;
    test_support::approve_latest(&state, correction, moderator).await?;
    let detail =
        test_support::request(&app, Request::get(path).body(Body::empty())?)
            .await?;
    assert_eq!(detail["name"], "Renamed");
    assert_eq!(detail["links"], json!(["https://example.com/"]));
    Ok(())
}

#[tokio::test]
async fn reordering_event_aliases_records_a_new_submission() -> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let first =
        correction_core::latest_submission(conn, pending.target.correction_id)
            .await?;
    assert_eq!(
        first.baseline_snapshot["alternative_names"],
        json!(["Retained alias", "青龍圖鑑", "Retained alias"])
    );
    let mut data = first.baseline_snapshot;
    data["alternative_names"] =
        json!(["Retained alias", "Retained alias", "青龍圖鑑"]);
    test_support::submit_edit(
        &pending.app,
        &pending.author,
        "event",
        pending.event_id,
        Some(pending.target.correction_id),
        data.clone(),
    )
    .await?;
    let latest =
        correction_core::latest_submission(conn, pending.target.correction_id)
            .await?;
    assert_eq!(latest.proposed_snapshot, data);

    let submissions = test_support::request(
        &pending.app,
        Request::get(format!(
            "/correction/{}/submissions",
            pending.target.correction_id,
        ))
        .body(Body::empty())?,
    )
    .await?;
    let submissions = submissions
        .as_array()
        .context("expected a list of submissions")?;
    assert_eq!(submissions.len(), 2);
    assert_eq!(submissions[0]["submission_id"], latest.id);
    assert_eq!(submissions[1]["submission_id"], first.id);
    Ok(())
}

#[tokio::test]
async fn rebasing_the_same_proposal_records_the_new_baseline() -> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let first =
        correction_core::latest_submission(conn, pending.target.correction_id)
            .await?;
    let name = "Updated event";
    entity::event::Entity::update(entity::event::ActiveModel {
        id: Set(pending.event_id),
        name: Set(name.to_owned()),
        search_key: Set(search_key(name)?),
        ..Default::default()
    })
    .exec(conn)
    .await?;

    test_support::submit_edit(
        &pending.app,
        &pending.author,
        "event",
        pending.event_id,
        Some(pending.target.correction_id),
        first.proposed_snapshot.clone(),
    )
    .await?;

    let latest =
        correction_core::latest_submission(conn, pending.target.correction_id)
            .await?;
    assert_ne!(latest.id, first.id);
    assert_eq!(latest.baseline_snapshot["name"], "Updated event");
    assert_eq!(latest.proposed_snapshot, first.proposed_snapshot);
    assert_eq!(latest.description, first.description);
    Ok(())
}

#[tokio::test]
async fn closing_an_older_submission_leaves_the_correction_pending()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    test_support::submit_edit(
        &pending.app,
        &pending.author,
        "event",
        pending.event_id,
        Some(pending.target.correction_id),
        json!({"name": "Revised event"}),
    )
    .await?;

    assert_eq!(
        pending
            .moderate(&pending.author, "Close", pending.target.submission_id)
            .await?,
        StatusCode::CONFLICT,
    );
    assert_eq!(
        pending.correction().await?.status,
        CorrectionStatus::Pending
    );
    Ok(())
}

#[tokio::test]
async fn authors_without_moderation_permission_cannot_approve_their_corrections()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    assert_eq!(
        pending
            .moderate(&pending.author, "Approve", pending.target.submission_id)
            .await?,
        StatusCode::FORBIDDEN,
    );
    Ok(())
}

#[tokio::test]
async fn users_without_moderation_permission_cannot_close_another_users_correction()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let other = MockUser::with_label("other_user")
        .insert(&pending.state.sea_orm_repo.conn)
        .await?
        .into();
    for id in [pending.target.submission_id, -1] {
        assert_eq!(
            pending.moderate(&other, "Close", id).await?,
            StatusCode::FORBIDDEN,
        );
    }
    assert_eq!(
        pending.correction().await?.status,
        CorrectionStatus::Pending
    );
    Ok(())
}

#[tokio::test]
async fn authors_close_their_own_corrections_without_a_moderator_or_notification()
-> Result<()> {
    for is_moderator in [false, true] {
        let pending = PendingEventCorrection::new().await?;
        let conn = &pending.state.sea_orm_repo.conn;
        if is_moderator {
            test_support::grant_moderation(conn, &pending.author).await?;
        }
        let mut inbox = pending.state.user_events.subscribe();
        assert_eq!(
            pending
                .moderate(
                    &pending.author,
                    "Close",
                    pending.target.submission_id
                )
                .await?,
            StatusCode::OK,
        );
        let correction = pending.correction().await?;
        assert_eq!(correction.status, CorrectionStatus::Closed);
        assert_eq!(correction.moderator_id, None);
        assert!(correction.handled_at.is_some());
        assert!(
            !notification_event::Entity::find()
                .filter(
                    notification_event::Column::CorrectionId
                        .eq(pending.target.correction_id)
                )
                .filter(
                    notification_event::Column::EventType
                        .eq(NotificationEventType::CorrectionClosed)
                )
                .exists(conn)
                .await?
        );
        assert!(matches!(inbox.try_recv(), Err(TryRecvError::Empty)));
        assert_eq!(
            pending
                .moderate(
                    &pending.author,
                    "Close",
                    pending.target.submission_id
                )
                .await?,
            StatusCode::CONFLICT,
        );
    }
    Ok(())
}

#[tokio::test]
async fn moderators_can_close_an_outdated_correction_but_cannot_approve_it()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let approver = test_support::moderator(conn, "event_approver").await?;
    let name = "Updated event";
    entity::event::Entity::update(entity::event::ActiveModel {
        id: Set(pending.event_id),
        name: Set(name.to_owned()),
        search_key: Set(search_key(name)?),
        ..Default::default()
    })
    .exec(conn)
    .await?;
    assert_eq!(
        pending
            .moderate(&approver, "Approve", pending.target.submission_id)
            .await?,
        StatusCode::CONFLICT,
    );
    assert_eq!(
        pending
            .moderate(&approver, "Close", pending.target.submission_id)
            .await?,
        StatusCode::OK,
    );
    let event = event_repo::find_by_id(conn, pending.event_id)
        .await?
        .context("the event should still exist")?;
    assert_eq!(event.name, "Updated event");
    Ok(())
}

#[tokio::test]
async fn closing_a_revised_correction_notifies_the_original_author()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let editor = test_support::moderator(conn, "event_editor").await?;
    let approver = test_support::moderator(conn, "event_approver").await?;
    test_support::submit_edit(
        &pending.app,
        &editor,
        "event",
        pending.event_id,
        Some(pending.target.correction_id),
        json!({"name": "Revised event"}),
    )
    .await?;
    let latest_id =
        test_support::latest_submission_ref(conn, pending.target.correction_id)
            .await?
            .submission_id;
    let mut events = pending.state.user_events.subscribe();
    assert_eq!(
        pending.moderate(&approver, "Close", latest_id).await?,
        StatusCode::OK,
    );
    let correction = pending.correction().await?;
    assert!(correction.handled_at.is_some());
    assert_eq!(correction.moderator_id, Some(approver.id));
    let inbox =
        notification_service::Service::new(pending.state.sea_orm_repo.clone())
            .list_notifications(
                pending.author.id,
                NotificationListQuery {
                    state: NotificationState::Inbox,
                    category: None,
                },
                None,
                NonZeroU8::MIN,
            )
            .await?;
    assert!(matches!(
        inbox.items.first().map(|item| &item.body),
        Some(NotificationBody::CorrectionModerated {
            actor,
            correction,
            action: CorrectionModerationAction::Closed,
        }) if actor.id == approver.id && correction.id == pending.target.correction_id
    ));
    let message = events.try_recv()?;
    assert_eq!(message.event, UserEvent::NotificationInboxUpdated);
    assert!(message.is_for(pending.author.id));
    assert!(!message.is_for(editor.id));

    let detail = pending.detail().await?;
    assert_eq!(detail.get("review"), Some(&serde_json::Value::Null));
    assert_eq!(detail["status"], "Closed");
    assert_eq!(
        detail["users"],
        json!([
            {"id": pending.author.id, "name": pending.author.name, "role": "Author"},
            {"id": approver.id, "name": approver.name, "role": "Moderator"},
        ])
    );
    assert_eq!(detail["latest_submission_id"], latest_id);
    Ok(())
}

#[tokio::test]
async fn approval_applies_the_event_submission_and_notifies_the_author()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let approver = test_support::moderator(conn, "event_approver").await?;
    let search = async |keyword: &str| -> Result<Option<event_repo::Event>> {
        Ok(event_repo::find_by_keyword(conn, keyword)
            .await?
            .into_iter()
            .find(|event| event.id == pending.event_id))
    };
    let before = search("青龙图鉴").await?.context("original event alias")?;
    let retained_id = before.alternative_names[0].id;
    assert!(search("白发夜话").await?.is_none());

    let editor = test_support::open_editor(
        &pending.app,
        &pending.author,
        "event",
        pending.event_id,
        Some(pending.target.correction_id),
    )
    .await?;
    assert_eq!(
        editor["baseline_snapshot"]["links"],
        json!(["http://example.com/original"])
    );
    assert_eq!(
        editor["initial"]["links"],
        json!(["https://example.com/proposed?b=2&a=1#Line"])
    );
    let mut inbox = pending.state.user_events.subscribe();
    approve_submission(
        &pending.state.sea_orm_repo,
        pending.state.user_events.clone(),
        pending.target,
        approver.clone(),
    )
    .await?;

    assert!(search("青龙图鉴").await?.is_none());
    let event = search("白发夜话").await?.context("approved event alias")?;
    assert_eq!(event.name, "Proposed event");
    assert_eq!(event.alternative_names.len(), 2);
    assert_eq!(event.alternative_names[0].name, "Retained alias");
    assert_eq!(event.alternative_names[0].id, retained_id);
    assert_eq!(event.alternative_names[1].name, "白髮夜話");
    assert_eq!(
        serde_json::to_value(event.links)?,
        editor["initial"]["links"]
    );
    let latest =
        correction_core::latest_submission(conn, pending.target.correction_id)
            .await?;
    assert_eq!(
        latest.baseline_snapshot["links"],
        editor["baseline_snapshot"]["links"]
    );
    assert_eq!(
        latest.proposed_snapshot["links"],
        editor["initial"]["links"]
    );
    let correction = pending.correction().await?;
    assert_eq!(correction.status, CorrectionStatus::Approved);
    let detail = pending.detail().await?;
    assert_eq!(detail.get("review"), Some(&serde_json::Value::Null));
    assert_eq!(correction.author_id, pending.author.id);
    assert_eq!(correction.moderator_id, Some(approver.id));
    assert!(correction.handled_at.is_some());
    let notice = notification_event::Entity::find()
        .filter(
            notification_event::Column::CorrectionId
                .eq(pending.target.correction_id),
        )
        .filter(
            notification_event::Column::EventType
                .eq(NotificationEventType::CorrectionApproved),
        )
        .one(conn)
        .await?
        .context("the approval notification should be committed")?;
    assert_eq!(notice.actor_id, approver.id);
    let message = inbox.try_recv()?;
    assert_eq!(message.event, UserEvent::NotificationInboxUpdated);
    assert!(message.is_for(pending.author.id));
    Ok(())
}

#[tokio::test]
async fn an_undecodable_proposal_keeps_the_correction_pending_and_preserves_the_json_error()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let approver = test_support::moderator(conn, "event_approver").await?;
    correction_submission::Entity::update(correction_submission::ActiveModel {
        id: Set(pending.target.submission_id),
        proposed_snapshot: Set(json!({})),
        ..Default::default()
    })
    .exec(conn)
    .await?;

    let result = approve_submission(
        &pending.state.sea_orm_repo,
        pending.state.user_events.clone(),
        pending.target,
        approver,
    )
    .await;
    let Err(ModerationError::Internal(source)) = result else {
        anyhow::bail!(
            "an invalid stored proposal should fail approval internally"
        );
    };
    let error = anyhow::Error::from_boxed(source);
    assert!(error.root_cause().is::<serde_json::Error>());

    assert_eq!(
        pending.correction().await?.status,
        CorrectionStatus::Pending
    );
    Ok(())
}

#[tokio::test]
async fn approval_with_a_missing_submission_leaves_the_correction_pending()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let approver = test_support::moderator(conn, "event_approver").await?;
    correction_submission::Entity::delete_by_id(pending.target.submission_id)
        .exec(conn)
        .await?;

    let mut inbox = pending.state.user_events.subscribe();
    let result = approve_submission(
        &pending.state.sea_orm_repo,
        pending.state.user_events.clone(),
        pending.target,
        approver,
    )
    .await;
    assert!(matches!(result, Err(ModerationError::Internal(_))));

    let correction = pending.correction().await?;
    assert_eq!(correction.status, CorrectionStatus::Pending);
    assert!(correction.handled_at.is_none());
    assert_eq!(correction.moderator_id, None);
    let event = event_repo::find_by_id(conn, pending.event_id)
        .await?
        .context("the published event should still exist")?;
    assert_eq!(event.name, "Original event");
    let notified = notification_event::Entity::find()
        .filter(
            notification_event::Column::CorrectionId
                .eq(pending.target.correction_id),
        )
        .filter(
            notification_event::Column::EventType
                .eq(NotificationEventType::CorrectionApproved),
        )
        .exists(conn)
        .await?;
    assert!(!notified);
    assert!(matches!(inbox.try_recv(), Err(TryRecvError::Empty)));
    Ok(())
}

#[tokio::test]
async fn approval_rejects_a_reviewed_submission_when_another_submission_commits()
-> Result<()> {
    let pending = PendingEventCorrection::new().await?;
    let conn = &pending.state.sea_orm_repo.conn;
    let approver = test_support::moderator(conn, "event_approver").await?;
    let submission = pending.state.sea_orm_repo.begin_tx().await?;
    let locked =
        correction_core::lock_correction(submission.conn(), pending.target)
            .await?
            .context("the correction should still exist")?;
    let correction = locked.verify_pending_submission().await?;
    let baseline_snapshot =
        correction.latest_submission().baseline_snapshot.clone();
    let mut proposed_snapshot = baseline_snapshot.clone();
    proposed_snapshot["name"] = json!("Concurrent submission");
    let latest = correction
        .update(correction_core::NewSubmission {
            author_id: pending.author.id,
            description: String::new(),
            baseline_snapshot,
            proposed_snapshot,
        })
        .await?
        .context("the concurrent submission should change the event")?;
    let commit = async {
        test_support::wait_for_waiter(conn, submission.conn()).await?;
        submission.commit().await?;
        Ok::<_, anyhow::Error>(())
    };

    let (result, committed) = timeout(Duration::from_secs(10), async {
        tokio::join!(
            approve_submission(
                &pending.state.sea_orm_repo,
                pending.state.user_events.clone(),
                pending.target,
                approver.clone()
            ),
            commit,
        )
    })
    .await
    .context("approval should wait for the resubmission transaction")?;
    committed?;
    assert!(matches!(result, Err(ModerationError::Conflict(_))));
    assert_eq!(
        pending.correction().await?.status,
        CorrectionStatus::Pending
    );
    let event = event_repo::find_by_id(conn, pending.event_id)
        .await?
        .context("the formal event still exists")?;
    assert_eq!(event.name, "Original event");

    approve_submission(
        &pending.state.sea_orm_repo,
        pending.state.user_events.clone(),
        latest,
        approver,
    )
    .await?;
    let event = event_repo::find_by_id(conn, pending.event_id)
        .await?
        .context("the approved event should exist")?;
    assert_eq!(event.name, "Concurrent submission");
    Ok(())
}
