use entity::{event, event_alternative_name, event_link};
use infra_db::error::{DatabaseError, DatabaseResultExt};
use infra_db::name_search::{NameSearch, NameSearchMode};
use infra_db::{DatabaseConnection, DatabaseTransaction};
use itertools::izip;
use sea_orm::{
    ColumnTrait, EntityTrait, LoaderTrait, QueryFilter, QueryOrder, Select,
};
use sea_query::SimpleExpr;

use crate::Event;

#[infra_db::observe("event.load_with_relations")]
async fn find_many_impl(
    selector: Select<event::Entity>,
    db: &DatabaseTransaction,
) -> Result<Vec<Event>, DatabaseError> {
    let events = selector.all(db).await.db_context("load events")?;

    let alt_names = events
        .load_many(
            event_alternative_name::Entity::find()
                .order_by_asc(event_alternative_name::Column::Position),
            db,
        )
        .await
        .db_context("load event alternative names")?;

    let links = events
        .load_many(
            event_link::Entity::find()
                .order_by_asc(event_link::Column::Position),
            db,
        )
        .await
        .db_context("load event links")?;

    Ok(izip!(events, alt_names, links)
        .map(|(event, alt_names, links)| {
            Event::from_storage(event, alt_names, links)
        })
        .collect())
}

#[infra_db::observe("event.find_by_id")]
pub async fn find_by_id(
    db: &DatabaseConnection,
    id: i32,
) -> Result<Option<Event>, DatabaseError> {
    let select = event::Entity::find().filter(event::Column::Id.eq(id));

    let mut events = db
        .with_read_transaction(async |tx| find_many_impl(select, tx).await)
        .await?;
    Ok(events.pop())
}

pub fn select_by_name(
    search: &NameSearch,
) -> (Select<event::Entity>, SimpleExpr) {
    search.ranked_select(
        (
            event::Column::Id,
            event::Column::Name,
            event::Column::SearchKey,
        ),
        (
            event_alternative_name::Column::EventId,
            event_alternative_name::Column::Name,
            event_alternative_name::Column::SearchKey,
        ),
    )
}

#[infra_db::observe("event.find_by_keyword")]
pub async fn find_by_keyword(
    db: &DatabaseConnection,
    keyword: &str,
) -> Result<Vec<Event>, DatabaseError> {
    let search = NameSearch::new(keyword, NameSearchMode::Trigram)?;
    let (selector, _) = select_by_name(&search);

    let items = db
        .with_read_transaction(async |tx| find_many_impl(selector, tx).await)
        .await?;
    Ok(items)
}
