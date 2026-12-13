use std::collections::HashMap;

use domain::credit_role::CreditRoleRef;
use domain::date::DateWithPrecision;
use entity::{
    artist, credit_role, release, release_credit, release_disc, release_track,
    song, song_credit,
};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseFailure};
use itertools::Itertools;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Related,
};

use crate::model::{
    ArtistCreditScope, ArtistSongCredit, ArtistSongCreditRelease,
    CreditedArtist, Disc, ReleaseSummary,
};

pub(crate) struct SongWithCredits {
    pub(crate) song: song::Model,
    pub(crate) song_credits: Vec<song_credit::Model>,
    pub(crate) release_tracks: Vec<release_track::Model>,
    pub(crate) primary_release_id: Option<i32>,
}

pub(crate) struct SongCreditData {
    pub(crate) items: Vec<SongWithCredits>,
    pub(crate) releases: Vec<release::Model>,
    pub(crate) discs: HashMap<i32, Option<Disc>>,
}

#[infra_db::observe("artist.credits.load_release_credits")]
pub(crate) async fn load_release_credits(
    tx: &DatabaseTransaction,
    artist_id: i32,
    scope: ArtistCreditScope,
    release_ids: &[i32],
) -> Result<Vec<release_credit::Model>, DatabaseError> {
    if matches!(scope, ArtistCreditScope::Song) {
        return Ok(Vec::new());
    }

    Ok(release_credit::Entity::find()
        .filter(release_credit::Column::ArtistId.eq(artist_id))
        .filter(
            release_credit::Column::ReleaseId
                .is_in(release_ids.iter().copied()),
        )
        .all(tx)
        .await?)
}

pub(crate) fn release_credits_by_release(
    releases: &[ReleaseSummary],
    release_credits: &[release_credit::Model],
    artist_id: i32,
    scope: ArtistCreditScope,
    role_id: Option<i32>,
) -> Vec<Vec<release_credit::Model>> {
    releases
        .iter()
        .map(|release| {
            let release_is_excluded =
                release.artist.iter().any(|artist| artist.id == artist_id);
            let release_matches = release_credits.iter().any(|credit| {
                credit.release_id == release.release_id
                    && role_id.is_none_or(|role_id| credit.role_id == role_id)
            });
            if matches!(scope, ArtistCreditScope::Song)
                || release_is_excluded
                || !release_matches
            {
                Vec::new()
            } else {
                release_credits
                    .iter()
                    .filter(|credit| credit.release_id == release.release_id)
                    .cloned()
                    .collect_vec()
            }
        })
        .collect_vec()
}

pub(crate) fn into_group_songs(
    data: SongCreditData,
    release_ids: &[i32],
    credit_roles: &[credit_role::Model],
) -> Vec<ArtistSongCredit> {
    let group_positions = release_ids
        .iter()
        .enumerate()
        .map(|(position, release_id)| (*release_id, position))
        .collect_vec();
    let mut items = data.items;
    items.sort_by(|left, right| {
        let left_position = left
            .primary_release_id
            .and_then(|id| group_positions.iter().find(|x| x.0 == id))
            .map_or(usize::MAX, |x| x.1);
        let right_position = right
            .primary_release_id
            .and_then(|id| group_positions.iter().find(|x| x.0 == id))
            .map_or(usize::MAX, |x| x.1);
        left_position
            .cmp(&right_position)
            .then_with(|| left.song.title.cmp(&right.song.title))
            .then_with(|| left.song.id.cmp(&right.song.id))
    });
    items
        .into_iter()
        .map(|item| {
            into_artist_song_credit(
                item,
                credit_roles,
                &data.releases,
                &data.discs,
            )
        })
        .collect()
}

#[infra_db::observe("artist.credits.load_song_credit_data")]
pub(crate) async fn load_song_credit_data(
    tx: &DatabaseTransaction,
    artist_id: i32,
    selected_songs: Vec<crate::credits::SelectedSong>,
) -> Result<SongCreditData, DatabaseError> {
    if selected_songs.is_empty() {
        return Ok(SongCreditData {
            items: Vec::new(),
            releases: Vec::new(),
            discs: HashMap::new(),
        });
    }
    let song_ids = || selected_songs.iter().map(|song| song.id);
    let songs = song::Entity::find()
        .filter(song::Column::Id.is_in(song_ids()))
        .all(tx)
        .await?;
    let song_credits = song_credit::Entity::find()
        .filter(song_credit::Column::SongId.is_in(song_ids()))
        .filter(song_credit::Column::ArtistId.eq(artist_id))
        .order_by_asc(song_credit::Column::Position)
        .all(tx)
        .await?;
    let release_tracks = release_track::Entity::find()
        .inner_join(release_disc::Entity)
        .filter(release_track::Column::SongId.is_in(song_ids()))
        .order_by_asc(release_track::Column::ReleaseId)
        .order_by_asc(release_disc::Column::Position)
        .order_by_asc(release_track::Column::Position)
        .all(tx)
        .await?;
    let release_ids = release_tracks
        .iter()
        .map(|track| track.release_id)
        .unique()
        .collect_vec();
    let (releases, disc_rows) = if release_ids.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let releases = release::Entity::find()
            .filter(release::Column::Id.is_in(release_ids.iter().copied()))
            .all(tx)
            .await?;
        let discs = release_disc::Entity::find()
            .filter(release_disc::Column::ReleaseId.is_in(release_ids))
            .all(tx)
            .await?;
        (releases, discs)
    };

    let mut discs = HashMap::with_capacity(disc_rows.len());
    let disc_counts = disc_rows.iter().counts_by(|disc| disc.release_id);
    for disc in disc_rows {
        let display = if disc_counts[&disc.release_id] > 1 {
            Some(Disc {
                index: i32::try_from(i64::from(disc.position) + 1)?,
                name: disc.name,
            })
        } else {
            None
        };
        discs.insert(disc.id, display);
    }

    let items = selected_songs
        .into_iter()
        .map(|selected_song| {
            let song = songs
                .iter()
                .find(|song| song.id == selected_song.id)
                .expect("each selected song should be loaded in the same transaction")
                .clone();
            let song_credits = song_credits
                .iter()
                .filter(|credit| credit.song_id == song.id)
                .cloned()
                .collect_vec();
            let release_tracks = release_tracks
                .iter()
                .filter(|track| track.song_id == song.id)
                .cloned()
                .collect_vec();
            SongWithCredits {
                song,
                song_credits,
                release_tracks,
                primary_release_id: selected_song.primary_release_id,
            }
        })
        .collect_vec();
    Ok(SongCreditData {
        items,
        releases,
        discs,
    })
}

pub(crate) fn into_credit_roles(
    models: Vec<release_credit::Model>,
    roles: &[credit_role::Model],
) -> Vec<CreditRoleRef> {
    models
        .into_iter()
        .map(|model| {
            let role = roles
                .iter()
                .find(|role| role.id == model.role_id)
                .expect("each release credit should have its role loaded");
            CreditRoleRef {
                id: model.role_id,
                name: role.name.clone(),
            }
        })
        .collect()
}

pub(crate) fn into_artist_song_credit(
    SongWithCredits {
        song,
        song_credits,
        release_tracks,
        primary_release_id,
    }: SongWithCredits,
    credit_roles: &[credit_role::Model],
    releases: &[release::Model],
    discs: &HashMap<i32, Option<Disc>>,
) -> ArtistSongCredit {
    let roles = song_credits
        .into_iter()
        .filter_map(|credit| credit.role_id)
        .map(|role_id| {
            let role = credit_roles
                .iter()
                .find(|role| role.id == role_id)
                .expect("each song credit with a role should have it loaded");
            CreditRoleRef {
                id: role.id,
                name: role.name.clone(),
            }
        })
        .collect();
    let releases = release_tracks
        .into_iter()
        .map(|track| {
            let release = releases
                .iter()
                .find(|release| release.id == track.release_id)
                .expect("each track should have its release loaded");

            let disc = discs
                .get(&track.disc_id)
                .expect(
                    "each track should reference a disc loaded for its release",
                )
                .clone();

            ArtistSongCreditRelease {
                release_id: release.id,
                title: release.title.clone(),
                release_date: DateWithPrecision::from_option(
                    release.release_date,
                    release.release_date_precision,
                ),
                track_number: track.track_number,
                disc,
            }
        })
        .collect();

    ArtistSongCredit {
        song_id: song.id,
        title: song.title,
        roles,
        primary_release_id,
        releases,
    }
}

/// Loads credits in display order, omitting owners with no credits.
pub async fn load_artist_credits<C: ColumnTrait>(
    db: &impl ConnectionTrait,
    (owner, ids): (C, &[i32]),
    [artist_id, position, credit_name, join_phrase]: [C; 4],
) -> Result<HashMap<i32, Vec<CreditedArtist>>, DatabaseFailure>
where
    C::EntityName: EntityTrait<Column = C> + Related<artist::Entity>,
{
    let mut credits = HashMap::<i32, Vec<CreditedArtist>>::new();
    if ids.is_empty() {
        return Ok(credits);
    }

    let rows = C::EntityName::find()
        .select_only()
        .column(owner)
        .column(artist_id)
        .column(artist::Column::Name)
        .column(credit_name)
        .column(join_phrase)
        .inner_join(artist::Entity)
        .filter(owner.is_in(ids.iter().copied()))
        .order_by_asc(position)
        .into_tuple::<(i32, i32, String, Option<String>, Option<String>)>()
        .all(db)
        .await?;
    for (owner_id, id, name, credit_name, join_phrase) in rows {
        let artist =
            CreditedArtist::from_storage(id, name, credit_name, join_phrase);
        credits.entry(owner_id).or_default().push(artist);
    }
    Ok(credits)
}
