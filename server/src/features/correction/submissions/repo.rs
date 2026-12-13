use chrono::{DateTime, FixedOffset};
use entity::{correction_submission, user};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, JoinType, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait,
};
use user_core::UserSummary;

use super::model::CorrectionSubmissionSummary;

pub(super) async fn list_submissions(
    conn: &impl ConnectionTrait,
    correction_id: i32,
) -> Result<Vec<CorrectionSubmissionSummary>, DbErr> {
    infra_db::trace("correction.submissions.list", async {
        let submissions = correction_submission::Entity::find()
            .select_only()
            .column(correction_submission::Column::Id)
            .column(correction_submission::Column::SubmittedAt)
            .column(correction_submission::Column::Description)
            .column(correction_submission::Column::AuthorId)
            .column(user::Column::Name)
            .join(
                JoinType::InnerJoin,
                correction_submission::Relation::User.def(),
            )
            .filter(
                correction_submission::Column::CorrectionId.eq(correction_id),
            )
            .order_by_desc(correction_submission::Column::Id)
            .into_tuple::<(i64, DateTime<FixedOffset>, String, i32, String)>()
            .all(conn)
            .await?;
        Ok(submissions
            .into_iter()
            .map(|(id, submitted_at, description, author_id, author_name)| {
                CorrectionSubmissionSummary {
                    submission_id: id,
                    submitted_at,
                    author: UserSummary {
                        id: author_id,
                        name: author_name,
                    },
                    description,
                }
            })
            .collect())
    })
    .await
}
