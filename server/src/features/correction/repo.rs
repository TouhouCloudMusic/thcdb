use entity::correction as correction_entity;
use entity::correction::{Column, Entity};
use entity::enums::{CorrectionStatus, EntityType};
use fastrace::prelude::LocalSpan;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, QueryTrait, Select,
};
use sea_query::Expr;

use crate::infra::database::error::DatabaseError;
use crate::shared::http::CorrectionSortField;

#[cfg(all(test, feature = "integration-test"))]
mod tests;

pub(crate) fn order_by_latest_correction<E: EntityTrait>(
    mut select: Select<E>,
    id: E::Column,
    entity_type: EntityType,
    sort_field: CorrectionSortField,
    sort_direction: sea_orm::Order,
) -> Select<E> {
    QueryTrait::query(&mut select).inner_join(
        Entity,
        id.into_expr().equals(Column::EntityId.as_column_ref()),
    );
    let latest = match sort_field {
        CorrectionSortField::CreatedAt => Column::CreatedAt.max(),
        // PostgreSQL treats NULL as greater than any timestamp, but MAX ignores it.
        // Keep the sort key NULL if any correction is still unhandled.
        CorrectionSortField::UpdatedAt => Expr::case(
            Column::HandledAt.count().eq(Column::Id.count()),
            Column::HandledAt.max(),
        )
        .into(),
    };
    select
        .filter(Column::EntityType.eq(entity_type))
        .group_by(id)
        .order_by(latest, sort_direction)
}

#[infra_db::observe("correction.find_sorted_entity_ids")]
pub(crate) async fn correction_sorted_entity_ids(
    db: &impl ConnectionTrait,
    entity_type: EntityType,
    sort_field: CorrectionSortField,
    sort_direction: sea_orm::Order,
) -> Result<Vec<i32>, DatabaseError> {
    let sort_field = match sort_field {
        CorrectionSortField::CreatedAt => {
            correction_core::CorrectionSortField::CreatedAt
        }
        CorrectionSortField::UpdatedAt => {
            correction_core::CorrectionSortField::HandledAt
        }
    };

    correction_core::correction_sorted_entity_ids(
        db,
        entity_type,
        sort_field,
        sort_direction,
    )
    .await
}

#[infra_db::observe("correction.find_pending")]
pub(super) async fn find_pending(
    db: &impl ConnectionTrait,
    entity_type: EntityType,
    entity_id: i32,
    correction_id: i32,
) -> Result<Option<correction_entity::Model>, DatabaseError> {
    LocalSpan::add_property(|| ("correction_id", correction_id.to_string()));

    Ok(Entity::find_by_id(correction_id)
        .filter(Column::EntityType.eq(entity_type))
        .filter(Column::EntityId.eq(entity_id))
        .filter(Column::Status.eq(CorrectionStatus::Pending))
        .one(db)
        .await?)
}
