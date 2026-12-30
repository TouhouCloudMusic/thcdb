use artist_repo::list::{ArtistListItem, ArtistRow};
use domain::pagination::CursorResponse;
use event_repo::{EventListItem, EventRow};
use infra_db::DatabaseTransaction;
use infra_db::name_search::{NameSearch, NameSearchMode};
use label_repo::{LabelListItem, LabelRow};
use release_repo::ReleaseListItem;
use sea_orm::{
    ConnectionTrait, EntityTrait, PartialModelTrait, QuerySelect, QueryTrait,
    Select,
};
use sea_query::{Alias, SimpleExpr};
use song_repo::list::{SongListing, SongRow};
use tag_repo::{TagListItem, TagRow};

use super::SearchResult;
use crate::infra::database::error::{DatabaseError, DatabaseResultExt};

#[cfg(all(test, feature = "integration-test"))]
mod integration_tests;

pub(super) fn name_search(keyword: &str) -> Result<NameSearch, DatabaseError> {
    Ok(NameSearch::new(
        keyword,
        NameSearchMode::PrefixForShortTerms,
    )?)
}

#[infra_db::observe("search.find_matches")]
async fn search_matches<E: EntityTrait, R: PartialModelTrait>(
    db: &impl ConnectionTrait,
    (select, matched_name): (Select<E>, SimpleExpr),
    limit: u32,
    cursor: i32,
) -> Result<CursorResponse<SearchResult<R>>, DatabaseError> {
    let mut query = R::select_cols(select.select_only()).into_query();
    query
        .expr_as(matched_name, Alias::new("matched_name"))
        .offset(u64::try_from(cursor).unwrap_or(0))
        .limit(u64::from(limit) + 1);

    let statement = db.get_database_backend().build(&query);
    let mut rows = db
        .query_all(statement)
        .await
        .db_context("search list items")?;

    let next_cursor = if rows.len() > limit as usize {
        rows.truncate(limit as usize);
        Some(cursor + i32::try_from(limit).unwrap_or(i32::MAX))
    } else {
        None
    };

    let items = rows
        .into_iter()
        .map(|row| {
            Ok(SearchResult {
                item: R::from_query_result(&row, "")?,
                matched_name: row.try_get("", "matched_name")?,
            })
        })
        .collect::<Result<_, sea_orm::DbErr>>()
        .db_context("read search list items")?;

    Ok(CursorResponse { items, next_cursor })
}

macro_rules! define_search {
    (
        $function:ident,
        $select_by_name:path,
        $row:ty =>
        $item:ty,
        $load_items:path,
    ) => {
        pub async fn $function(
            tx: &DatabaseTransaction,
            search: &NameSearch,
            limit: u32,
            cursor: i32,
        ) -> Result<CursorResponse<SearchResult<$item>>, DatabaseError> {
            let matches = search_matches::<_, $row>(
                tx,
                $select_by_name(search),
                limit,
                cursor,
            )
            .await?;
            let (rows, matched_names): (Vec<_>, Vec<_>) = matches
                .items
                .into_iter()
                .map(|SearchResult { item, matched_name }| (item, matched_name))
                .unzip();
            let items = $load_items(rows, tx).await?;

            Ok(CursorResponse {
                items: std::iter::zip(items, matched_names)
                    .map(|(item, matched_name)| SearchResult {
                        item,
                        matched_name,
                    })
                    .collect(),
                next_cursor: matches.next_cursor,
            })
        }
    };
}

define_search!(
    search_artists, artist_repo::find::select_by_name,
    ArtistRow => ArtistListItem, artist_repo::list::load_items,
);

pub async fn search_releases(
    tx: &DatabaseTransaction,
    search: &NameSearch,
    limit: u32,
    cursor: i32,
) -> Result<CursorResponse<SearchResult<ReleaseListItem>>, DatabaseError> {
    let (select, matched_name) = release_repo::select_by_name(search);
    let page = release_repo::load_list_with_match(
        select,
        matched_name,
        limit,
        cursor,
        tx,
    )
    .await?;
    Ok(page.map(|(item, matched_name)| SearchResult { item, matched_name }))
}

define_search!(
    search_songs, song_repo::read::select_by_name,
    SongRow => SongListing, song_repo::list::load_items,
);

#[infra_db::observe("search.find_events")]
pub async fn search_events(
    db: &impl ConnectionTrait,
    search: &NameSearch,
    limit: u32,
    cursor: i32,
) -> Result<CursorResponse<SearchResult<EventListItem>>, DatabaseError> {
    let matches = search_matches::<_, EventRow>(
        db,
        event_repo::select_by_name(search),
        limit,
        cursor,
    )
    .await?;

    Ok(
        matches.map(|SearchResult { item, matched_name }| SearchResult {
            item: EventListItem::from(item),
            matched_name,
        }),
    )
}

define_search!(
    search_labels, label_repo::select_by_name,
    LabelRow => LabelListItem, label_repo::load_list_items,
);

define_search!(
    search_tags, tag_repo::select_by_name,
    TagRow => TagListItem, tag_repo::load_list_items,
);
