use std::collections::HashMap;

use entity::{correction_submission, user};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, JoinType, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait,
};
use user_core::UserSummary;

#[derive(Clone)]
pub(super) struct CorrectionSubmissionAuthor {
    pub(super) author: UserSummary,
    pub(super) description: String,
}

pub(super) async fn load_latest_submission_authors(
    conn: &impl ConnectionTrait,
    correction_ids: Vec<i32>,
) -> Result<HashMap<i32, CorrectionSubmissionAuthor>, DbErr> {
    infra_db::trace(
        "correction.history.load_latest_submission_authors",
        async {
            let submissions = correction_submission::Entity::find()
                .select_only()
                .column(correction_submission::Column::CorrectionId)
                .column(correction_submission::Column::Description)
                .column(correction_submission::Column::AuthorId)
                .column(user::Column::Name)
                .join(
                    JoinType::InnerJoin,
                    correction_submission::Relation::User.def(),
                )
                .filter(
                    correction_submission::Column::CorrectionId
                        .is_in(correction_ids),
                )
                .distinct_on([(
                    correction_submission::Entity,
                    correction_submission::Column::CorrectionId,
                )])
                .order_by_asc(correction_submission::Column::CorrectionId)
                .order_by_desc(correction_submission::Column::Id)
                .into_tuple::<(i32, String, i32, String)>()
                .all(conn)
                .await?;

            let mut submission_map = HashMap::new();
            for (correction_id, description, author_id, author_name) in
                submissions
            {
                submission_map.insert(
                    correction_id,
                    CorrectionSubmissionAuthor {
                        author: UserSummary {
                            id: author_id,
                            name: author_name,
                        },
                        description,
                    },
                );
            }

            Ok(submission_map)
        },
    )
    .await
}
