use axum::extract::{Path, Query, State};
use domain::pagination::PageResponse;
use entity::enums::EntityType;
use entity::event;
use event_repo::{Event, EventListItem};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::filter::EventFilter;
use crate::adapter::inbound::rest::state::{self, ArcAppState};
use crate::adapter::inbound::rest::{AppRouter, data};
use crate::infra::database::error::DatabaseError;
use crate::infra::database::utils;
use crate::shared::http::api_response::{Data, Error as ApiError};
use crate::shared::http::{DEFAULT_CORRECTION_SORT, PageQuery};

#[cfg(all(test, feature = "integration-test"))]
mod integration_tests;

const TAG: &str = "Event";

pub fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_public(|r| {
            r.routes(routes!(find_event_by_id))
                .routes(routes!(find_event_by_keyword))
                .routes(routes!(explore_event))
        })
        .finish()
}

data! {
    DataOptionEvent, Option<Event>
    DataVecEvent, Vec<Event>
    DataPageEvent, PageResponse<EventListItem>
}

#[utoipa::path(
    get,
    tag = TAG,
    path = "/event/{id}",
    responses(
        (status = 200, body = DataOptionEvent),
    ),
)]
async fn find_event_by_id(
    State(repo): State<state::SeaOrmRepository>,
    Path(id): Path<i32>,
) -> Result<Data<Option<Event>>, DatabaseError> {
    let event = event_repo::find_by_id(&repo.conn, id).await?;
    Ok(Data::from(event))
}

#[derive(Deserialize, IntoParams)]
struct KeywordQuery {
    keyword: String,
}

#[utoipa::path(
    get,
    tag = TAG,
    path = "/event",
    params(
        KeywordQuery
    ),
    responses(
        (status = 200, body = DataVecEvent),
    ),
)]
async fn find_event_by_keyword(
    State(repo): State<state::SeaOrmRepository>,
    Query(query): Query<KeywordQuery>,
) -> Result<Data<Vec<Event>>, DatabaseError> {
    let events =
        event_repo::find_by_keyword(&repo.conn, &query.keyword).await?;
    Ok(Data::from(events))
}

#[utoipa::path(
    get,
    tag = TAG,
    path = "/event/explore",
    params(EventFilter, PageQuery),
    responses(
        (status = 200, body = DataPageEvent),
        ApiError,
    ),
)]
async fn explore_event(
    State(repo): State<state::SeaOrmRepository>,
    Query(filter): Query<EventFilter>,
    Query(pagination): Query<PageQuery>,
) -> Result<Data<PageResponse<EventListItem>>, DatabaseError> {
    let (default_field, default_direction) = DEFAULT_CORRECTION_SORT;
    let sort_field = filter.sort_field.unwrap_or(default_field);
    let sort_direction = filter.sort_direction.unwrap_or(default_direction);
    log::info!(
        target: "features.event.find.http",
        sort_field:? = sort_field,
        sort_direction:? = sort_direction,
        start_date_from:? = filter.start_date_from,
        start_date_to:? = filter.start_date_to;
        "incoming explore query"
    );

    let page = repo
        .conn
        .with_read_transaction(async |tx| {
            let mut select = event::Entity::find();
            if let Some(from) = filter.start_date_from {
                select = select.filter(event::Column::StartDate.gte(from));
            }
            if let Some(to) = filter.start_date_to {
                select = select.filter(event::Column::StartDate.lte(to));
            }
            let select =
                crate::features::correction::order_by_latest_correction(
                    select,
                    event::Column::Id,
                    EntityType::Event,
                    sort_field,
                    sort_direction.into(),
                );

            utils::find_many_page(
                tx,
                select,
                pagination,
                event::Column::Id,
                |select| async {
                    event_repo::load_list(select, tx).await.map_err(Into::into)
                },
            )
            .await
        })
        .await?;
    Ok(Data::from(page))
}
