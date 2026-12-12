use std::collections::HashMap;

use entity::{correction_revision, user};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, JoinType, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait,
};
use user_core::UserSummary;

#[derive(Clone)]
pub(super) struct CorrectionRevisionAuthor {
    pub(super) author: UserSummary,
    pub(super) description: String,
}

pub(super) async fn load_latest_revision_authors(
    conn: &impl ConnectionTrait,
    correction_ids: Vec<i32>,
) -> Result<HashMap<i32, CorrectionRevisionAuthor>, DbErr> {
    infra_db::trace("correction.history.load_latest_revision_authors", async {
        let revisions = correction_revision::Entity::find()
            .select_only()
            .column(correction_revision::Column::CorrectionId)
            .column(correction_revision::Column::Description)
            .column(correction_revision::Column::AuthorId)
            .column(user::Column::Name)
            .join(
                JoinType::InnerJoin,
                correction_revision::Relation::User.def(),
            )
            .filter(
                correction_revision::Column::CorrectionId.is_in(correction_ids),
            )
            .distinct_on([(
                correction_revision::Entity,
                correction_revision::Column::CorrectionId,
            )])
            .order_by_asc(correction_revision::Column::CorrectionId)
            .order_by_desc(correction_revision::Column::EntityHistoryId)
            .into_tuple::<(i32, String, i32, String)>()
            .all(conn)
            .await?;

        let mut revision_map = HashMap::new();
        for (correction_id, description, author_id, author_name) in revisions {
            revision_map.insert(
                correction_id,
                CorrectionRevisionAuthor {
                    author: UserSummary {
                        id: author_id,
                        name: author_name,
                    },
                    description,
                },
            );
        }

        Ok(revision_map)
    })
    .await
}
