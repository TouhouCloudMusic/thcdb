use std::collections::{BTreeMap, BTreeSet};

use catalog_model::merge::ConflictGroup;
use three_way::ThreeWay;

use super::Field;
use crate::{CreditInput, DiscInput, Snapshot, Track};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum RowId {
    Database(i32),
    // Only a proposal can contain rows without database IDs.
    ProposedIndex(usize),
}

impl RowId {
    fn new(id: Option<i32>, index: usize) -> Self {
        id.map_or(Self::ProposedIndex(index), Self::Database)
    }
}

fn merge_rows<T: Clone + PartialEq>(
    rows: ThreeWay<&[T]>,
    id: impl Fn(&T) -> RowId,
) -> Option<Vec<T>> {
    // The proposal identifies new discs and tracks by position in the list.
    // The published release identifies them by database ID. Without a shared
    // key, merging the lists could duplicate the same addition. Matching by
    // song ID could also collapse two distinct tracks that use the same song.
    // Report a conflict whenever both sides add rows to this list.
    //
    // For the proposal to create and link songs during track entry, see
    // https://github.com/TouhouCloudMusic/thcdb/issues/375
    let proposal_adds_rows = rows
        .proposed
        .iter()
        .any(|row| matches!(id(row), RowId::ProposedIndex(_)));
    if proposal_adds_rows {
        let base_ids = rows.base.iter().map(&id).collect::<BTreeSet<_>>();
        if rows.current.iter().any(|row| !base_ids.contains(&id(row))) {
            return None;
        }
    }

    rows.merge_ordered_by_key(id)
}

fn row_positions(ids: impl Iterator<Item = RowId>) -> BTreeMap<RowId, usize> {
    ids.zip(0..).collect()
}

#[derive(Clone, PartialEq)]
struct Credit {
    artist_id: i32,
    role_id: i32,
    tracks: BTreeSet<RowId>,
}

#[derive(Clone, PartialEq)]
struct DiscRow {
    id: RowId,
    disc: DiscInput,
}

#[derive(Clone, PartialEq)]
struct TrackRow {
    id: RowId,
    disc_id: RowId,
    track: Track,
}

struct TrackList {
    discs: Vec<DiscRow>,
    tracks: Vec<TrackRow>,
    credits: Vec<Credit>,
}

impl TrackList {
    fn from_snapshot(snapshot: &Snapshot) -> Option<Self> {
        let discs = snapshot
            .discs
            .iter()
            .enumerate()
            .map(|(i, disc)| DiscRow {
                id: RowId::new(disc.id, i),
                disc: disc.clone(),
            })
            .collect::<Vec<_>>();

        let tracks = snapshot
            .tracks
            .iter()
            .enumerate()
            .map(|(i, track)| {
                Some(TrackRow {
                    id: RowId::new(track.id, i),
                    disc_id: discs.get(track.disc_index)?.id,
                    // Reordering discs alone must not count as editing a track.
                    track: Track {
                        disc_index: 0,
                        ..track.clone()
                    },
                })
            })
            .collect::<Option<Vec<_>>>()?;

        let credits = snapshot
            .credits
            .iter()
            .map(|credit| {
                let tracks = credit
                    .on
                    .track_indices()
                    .unwrap_or_default()
                    .iter()
                    .map(|&index| {
                        let index = usize::try_from(index).ok()?;
                        tracks.get(index).map(|row| row.id)
                    })
                    .collect::<Option<_>>()?;

                Some(Credit {
                    artist_id: credit.artist_id,
                    role_id: credit.role_id,
                    tracks,
                })
            })
            .collect::<Option<_>>()?;

        Some(Self {
            discs,
            tracks,
            credits,
        })
    }

    fn merge(snapshots: ThreeWay<&Snapshot>) -> Option<Self> {
        let lists = snapshots.try_map(Self::from_snapshot)?;
        let lists = lists.as_ref();

        let discs = lists.map(|list| list.discs.as_slice());
        let tracks = lists.map(|list| list.tracks.as_slice());
        let credits = lists.map(|list| list.credits.as_slice());

        Some(Self {
            discs: merge_rows(discs, |row| row.id)?,
            tracks: merge_rows(tracks, |row| row.id)?,
            credits: credits
                .merge_ordered_by_key(|c| (c.artist_id, c.role_id))?,
        })
    }

    fn resolve(self) -> Option<ResolvedTrackList> {
        if self.discs.is_empty() {
            return None;
        }

        let disc_positions = row_positions(self.discs.iter().map(|row| row.id));
        let track_positions =
            row_positions(self.tracks.iter().map(|row| row.id));

        let tracks = self
            .tracks
            .into_iter()
            .map(|mut row| {
                row.track.disc_index = *disc_positions.get(&row.disc_id)?;
                Some(row.track)
            })
            .collect::<Option<_>>()?;

        let credits = self
            .credits
            .into_iter()
            .map(|credit| {
                let indices = credit
                    .tracks
                    .iter()
                    .map(|id| {
                        let index = *track_positions.get(id)?;
                        i16::try_from(index).ok()
                    })
                    .collect::<Option<Vec<_>>>()?;

                Some(CreditInput {
                    artist_id: credit.artist_id,
                    role_id: credit.role_id,
                    on: Some(indices).into(),
                })
            })
            .collect::<Option<_>>()?;

        Some(ResolvedTrackList {
            discs: self.discs.into_iter().map(|row| row.disc).collect(),
            tracks,
            credits,
        })
    }
}

pub(super) struct ResolvedTrackList {
    discs: Vec<DiscInput>,
    tracks: Vec<Track>,
    credits: Vec<CreditInput>,
}

impl ResolvedTrackList {
    pub(super) fn apply(self, snapshot: &mut Snapshot) {
        snapshot.discs = self.discs;
        snapshot.tracks = self.tracks;
        snapshot.credits = self.credits;
    }
}

pub(super) fn merge(
    snapshots: ThreeWay<&Snapshot>,
) -> Result<ResolvedTrackList, ConflictGroup<Field>> {
    TrackList::merge(snapshots)
        .and_then(TrackList::resolve)
        .ok_or_else(|| {
            ConflictGroup::from([Field::Discs, Field::Tracks, Field::Credits])
        })
}
