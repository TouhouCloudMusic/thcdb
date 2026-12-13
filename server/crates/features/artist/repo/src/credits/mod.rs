mod cursor;
mod load;
mod query;

#[cfg(all(test, feature = "integration-test"))]
mod tests;

pub use cursor::{CreditsCursor, SongPosition};
use infra_db::error::DatabaseError;
use infra_db::{DatabaseTransaction, SeaOrmRepository};
use itertools::Itertools;
pub use load::load_artist_credits;
use sea_orm::FromQueryResult;

use crate::model::{
    ArtistCreditScope, ArtistCreditSort, ArtistCredits, ArtistSongCredit,
    Credit, CreditQuery,
};

#[derive(FromQueryResult)]
struct SelectedSong {
    id: i32,
    primary_release_id: Option<i32>,
}

#[infra_db::observe("artist.credits.list")]
pub async fn credits(
    repo: &SeaOrmRepository,
    query: CreditQuery,
) -> Result<ArtistCredits, DatabaseError> {
    repo.conn
        .with_read_transaction(async |tx| {
            let CreditQuery {
                artist_id,
                cursor,
                limit,
                scope,
                sort,
                role_id,
            } = query;

            if !matches!(cursor.as_ref(), Some(CreditsCursor::Song { .. })) {
                let page = credit_page(
                    tx,
                    artist_id,
                    cursor.as_ref(),
                    limit,
                    scope,
                    sort,
                    role_id,
                )
                .await?;
                let CreditPage {
                    releases,
                    songs,
                    has_more_releases,
                    last_release_cursor,
                } = page;
                if !releases.is_empty() {
                    let next_cursor = if has_more_releases {
                        last_release_cursor
                    } else if !matches!(scope, ArtistCreditScope::Release)
                        && query::has_orphan_songs(tx, artist_id, role_id)
                            .await?
                    {
                        Some(CreditsCursor::Song { after: None })
                    } else {
                        None
                    };
                    return Ok(ArtistCredits {
                        release: releases,
                        song: songs,
                        next_cursor,
                    });
                }
            }

            if matches!(scope, ArtistCreditScope::Release) {
                return Ok(ArtistCredits {
                    release: Vec::new(),
                    song: Vec::new(),
                    next_cursor: None,
                });
            }

            let after = match cursor {
                Some(CreditsCursor::Song { after }) => after,
                _ => None,
            };
            let songs =
                orphan_song_page(tx, artist_id, after.as_ref(), limit, role_id)
                    .await?;
            Ok(ArtistCredits {
                release: Vec::new(),
                song: songs.items,
                next_cursor: songs.next_cursor,
            })
        })
        .await
}

struct CreditPage {
    releases: Vec<Credit>,
    songs: Vec<ArtistSongCredit>,
    has_more_releases: bool,
    last_release_cursor: Option<CreditsCursor>,
}

#[infra_db::observe("artist.credits.load_release_page")]
async fn credit_page(
    tx: &DatabaseTransaction,
    artist_id: i32,
    cursor: Option<&CreditsCursor>,
    limit: u8,
    scope: ArtistCreditScope,
    sort: ArtistCreditSort,
    role_id: Option<i32>,
) -> Result<CreditPage, DatabaseError> {
    let releases = query::find_credit_releases(
        query::credit_release_select(artist_id, scope, role_id),
        cursor,
        limit,
        sort,
        tx,
    )
    .await?;
    let last_release_cursor =
        releases.items.last().map(|item| CreditsCursor::Release {
            release_date: item.release_date.map(|date| date.value),
            title: item.title.clone(),
            id: item.release_id,
        });
    let has_more_releases = releases.has_more;
    let release_ids = releases
        .items
        .iter()
        .map(|item| item.release_id)
        .collect_vec();

    if release_ids.is_empty() {
        return Ok(CreditPage {
            releases: Vec::new(),
            songs: Vec::new(),
            has_more_releases,
            last_release_cursor,
        });
    }

    let release_credits =
        load::load_release_credits(tx, artist_id, scope, &release_ids).await?;
    let song_data = if matches!(scope, ArtistCreditScope::Release) {
        None
    } else {
        let songs =
            query::matching_group_songs(tx, artist_id, role_id, &release_ids)
                .await?;
        Some(load::load_song_credit_data(tx, artist_id, songs).await?)
    };
    let release_credits_by_release = load::release_credits_by_release(
        &releases.items,
        &release_credits,
        artist_id,
        scope,
        role_id,
    );
    let role_ids = release_credits_by_release
        .iter()
        .flatten()
        .map(|credit| credit.role_id)
        .chain(
            song_data
                .as_ref()
                .into_iter()
                .flat_map(|data| data.items.iter())
                .flat_map(|item| item.song_credits.iter())
                .filter_map(|credit| credit.role_id),
        )
        .collect_vec();
    let credit_roles = query::load_credit_roles(tx, role_ids).await?;
    let release_items = releases
        .items
        .into_iter()
        .zip(release_credits_by_release)
        .map(|(release, credits)| Credit {
            release,
            roles: load::into_credit_roles(credits, &credit_roles),
        })
        .collect();
    let songs = song_data.map_or_else(Vec::new, |data| {
        load::into_group_songs(data, &release_ids, &credit_roles)
    });
    Ok(CreditPage {
        releases: release_items,
        songs,
        has_more_releases,
        last_release_cursor,
    })
}

struct SongPage {
    items: Vec<ArtistSongCredit>,
    next_cursor: Option<CreditsCursor>,
}

#[infra_db::observe("artist.credits.load_orphan_song_page")]
async fn orphan_song_page(
    tx: &DatabaseTransaction,
    artist_id: i32,
    after: Option<&SongPosition>,
    limit: u8,
    role_id: Option<i32>,
) -> Result<SongPage, DatabaseError> {
    let songs = query::find_artist_credit_songs(
        query::orphan_song_select(artist_id, role_id),
        after,
        limit,
        tx,
    )
    .await?;
    let has_more = songs.has_more;
    let selected_songs = songs
        .items
        .into_iter()
        .map(|song| SelectedSong {
            id: song.id,
            primary_release_id: None,
        })
        .collect_vec();
    let data =
        load::load_song_credit_data(tx, artist_id, selected_songs).await?;
    let role_ids = data
        .items
        .iter()
        .flat_map(|item| item.song_credits.iter())
        .filter_map(|credit| credit.role_id)
        .collect_vec();
    let credit_roles = query::load_credit_roles(tx, role_ids).await?;
    let items = data
        .items
        .into_iter()
        .map(|item| {
            load::into_artist_song_credit(
                item,
                &credit_roles,
                &data.releases,
                &data.discs,
            )
        })
        .collect_vec();
    let next_cursor = has_more.then(|| CreditsCursor::Song {
        after: items.last().map(|song| SongPosition {
            title: song.title.clone(),
            id: song.song_id,
        }),
    });
    Ok(SongPage { items, next_cursor })
}
