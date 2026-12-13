use std::collections::HashMap;

use artist_repo::list::{self as artist_list, ArtistListItem};
use axum::extract::State;
use entity::{artist, release, song, tag};
use popularity_core::Ranking;
use release_repo::ReleaseListItem;
use sea_orm::{
    ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use sea_query::{Expr, Func};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::adapter::inbound::rest::{AppRouter, data};
use crate::infra::database::error::DatabaseError;
use crate::shared::http::api_response::{AppError, Data};

const HOME_ITEMS_LIMIT: usize = 6;

#[derive(Serialize, ToSchema)]
pub struct HomeStatistics {
    pub artists: u64,
    pub releases: u64,
    pub songs: u64,
    pub tags: u64,
}

#[derive(Serialize, ToSchema)]
pub struct PopularItems {
    pub releases: Vec<ReleaseListItem>,
    pub artists: Vec<ArtistListItem>,
}

#[derive(Serialize, ToSchema)]
pub struct Home {
    pub statistics: HomeStatistics,
    pub popular: PopularItems,
}

data! {
    DataHome, Home
}

pub fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_public(|r| r.routes(routes!(get_home)))
        .finish()
}

#[utoipa::path(
    get,
    path = "/home",
    tag = "Home",
    responses(
        (status = 200, body = DataHome),
    ),
)]
async fn get_home(
    State(state): State<ArcAppState>,
) -> Result<Data<Home>, AppError> {
    state
        .database
        .with_read_transaction(async |tx| {
            let ranking = popularity_core::load_ranking(tx)
                .await
                .map_err(AppError::internal)?;
            let popular = load_popular_items(tx, &ranking).await?;
            let statistics = load_statistics(tx).await?;

            Ok(Data::from(Home {
                statistics,
                popular,
            }))
        })
        .await
}

#[infra_db::observe("home.count_entities")]
async fn load_statistics(
    tx: &infra_db::DatabaseTransaction,
) -> Result<HomeStatistics, DatabaseError> {
    Ok(HomeStatistics {
        artists: artist::Entity::find().count(tx).await?,
        releases: release::Entity::find().count(tx).await?,
        songs: song::Entity::find().count(tx).await?,
        tags: tag::Entity::find().count(tx).await?,
    })
}

#[infra_db::observe("home.load_popular_items")]
async fn load_popular_items(
    conn: &infra_db::DatabaseTransaction,
    ranking: &Ranking,
) -> Result<PopularItems, DatabaseError> {
    let releases = if ranking.release_ids.is_empty() {
        Vec::new()
    } else {
        release_repo::load_list(
            release::Entity::find().filter(
                release::Column::Id.is_in(ranking.release_ids.iter().copied()),
            ),
            conn,
        )
        .await?
    };

    let artists = if ranking.artist_ids.is_empty() {
        Vec::new()
    } else {
        artist_list::load(
            artist::Entity::find().filter(
                artist::Column::Id.is_in(ranking.artist_ids.iter().copied()),
            ),
            conn,
        )
        .await?
    };

    let releases = {
        let mut releases_by_id = releases
            .into_iter()
            .map(|release| (release.id, release))
            .collect::<HashMap<_, _>>();

        ranking
            .release_ids
            .iter()
            .filter_map(|id| releases_by_id.remove(id))
            .collect::<Vec<_>>()
    };
    let releases = if releases.len() < HOME_ITEMS_LIMIT {
        let excluded_release_ids = releases
            .iter()
            .map(|release| release.id)
            .collect::<Vec<_>>();
        let random_releases = load_random_releases(
            conn,
            &excluded_release_ids,
            HOME_ITEMS_LIMIT - releases.len(),
        )
        .await?;

        releases.into_iter().chain(random_releases).collect()
    } else {
        releases
    };
    let artists = {
        let mut artists_by_id = artists
            .into_iter()
            .map(|artist| (artist.id, artist))
            .collect::<HashMap<_, _>>();

        ranking
            .artist_ids
            .iter()
            .filter_map(|id| artists_by_id.remove(id))
            .collect::<Vec<_>>()
    };
    let artists = if artists.len() < HOME_ITEMS_LIMIT {
        let excluded_artist_ids =
            artists.iter().map(|artist| artist.id).collect::<Vec<_>>();
        let random_artists = load_random_artists(
            conn,
            &excluded_artist_ids,
            HOME_ITEMS_LIMIT - artists.len(),
        )
        .await?;

        artists.into_iter().chain(random_artists).collect()
    } else {
        artists
    };

    Ok(PopularItems { releases, artists })
}

#[infra_db::observe("home.load_random_releases")]
async fn load_random_releases(
    conn: &infra_db::DatabaseTransaction,
    excluded_release_ids: &[i32],
    count: usize,
) -> Result<Vec<ReleaseListItem>, DatabaseError> {
    let select = release::Entity::find();
    let select = if excluded_release_ids.is_empty() {
        select
    } else {
        select.filter(
            release::Column::Id.is_not_in(excluded_release_ids.iter().copied()),
        )
    };

    let releases = release_repo::load_list(
        select
            .order_by_asc(Expr::expr(Func::random()))
            .limit(count as u64),
        conn,
    )
    .await?;
    Ok(releases)
}

#[infra_db::observe("home.load_random_artists")]
async fn load_random_artists(
    conn: &infra_db::DatabaseTransaction,
    excluded_artist_ids: &[i32],
    count: usize,
) -> Result<Vec<ArtistListItem>, DatabaseError> {
    let select = artist::Entity::find();
    let select = if excluded_artist_ids.is_empty() {
        select
    } else {
        select.filter(
            artist::Column::Id.is_not_in(excluded_artist_ids.iter().copied()),
        )
    };

    let artists = artist_list::load(
        select
            .order_by_asc(Expr::expr(Func::random()))
            .limit(count as u64),
        conn,
    )
    .await?;
    Ok(artists)
}
