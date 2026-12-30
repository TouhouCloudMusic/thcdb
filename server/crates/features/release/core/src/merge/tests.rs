use domain::date::{DatePrecision, DateRange, DateWithPrecision};
use entity::sea_orm_active_enums::ReleaseType;
use hegel::{TestCase, generators as gs};
use serde_ext::EmptyAsNull;

use super::{Field, Snapshot};
use crate::{CreditInput, DiscInput, Track};

fn release(count: i32) -> Snapshot {
    Snapshot::builder()
        .title("Album".into())
        .release_type(ReleaseType::Album)
        .release_date(None)
        .recording_period(DateRange::default())
        .artists(vec![])
        .catalog_numbers(vec![])
        .credits(vec![])
        .discs(
            (11..11 + count)
                .map(|id| DiscInput {
                    id: Some(id),
                    name: None,
                })
                .collect(),
        )
        .release_events(vec![])
        .localized_titles(vec![].into())
        .search_terms(Default::default())
        .links(vec![])
        .tracks(
            (21..21 + count)
                .enumerate()
                .map(|(disc_index, id)| Track {
                    id: Some(id),
                    song_id: 5,
                    track_number: None,
                    display_title: None,
                    duration: None,
                    disc_index,
                    artists: vec![],
                })
                .collect(),
        )
        .build()
}

fn credit(index: i16) -> CreditInput {
    CreditInput {
        artist_id: 9,
        role_id: 1,
        on: Some(vec![index]).into(),
    }
}

#[test]
fn conflicting_recording_period_edits_still_merge_the_release_date()
-> anyhow::Result<()> {
    let mut proposed = release(1);
    let start =
        DateWithPrecision::from(("2020-01-01".parse()?, DatePrecision::Year));
    let end =
        DateWithPrecision::from(("2021-05-01".parse()?, DatePrecision::Month));
    proposed.recording_period = EmptyAsNull(DateRange {
        start: Some(start),
        end: None,
    });
    proposed.release_date =
        Some(("2022-03-04".parse()?, DatePrecision::Day).into());
    let mut current = release(1);
    current.recording_period = EmptyAsNull(DateRange {
        start: None,
        end: Some(end),
    });

    let mut expected = release(1);
    expected.recording_period = current.recording_period;
    expected.release_date = proposed.release_date;
    let merged = release(1).merge(proposed, current);
    assert_eq!(merged.conflicts.len(), 1);
    assert_eq!(merged.conflicts[0].fields, [Field::RecordingPeriod]);
    assert_eq!(merged.applied, expected);
    Ok(())
}

#[hegel::test]
fn reordering_preserves_edits_and_credit_targets_by_id(tc: TestCase) {
    let count = tc.draw(gs::integers::<i32>().min_value(2).max_value(8));
    let mut proposed = release(count);
    proposed.discs[0].name = Some("Live".into());
    proposed.tracks[0].display_title = Some("Encore".into());
    proposed.credits.push(credit(0));

    let mut current = release(count);
    current.discs = tc.draw(gs::permutations(current.discs));
    current.tracks = tc.draw(gs::permutations(current.tracks));
    for track in &mut current.tracks {
        track.disc_index = current
            .discs
            .iter()
            .position(|disc| disc.id.map(|id| id + 10) == track.id)
            .expect("each track has a corresponding disc");
    }

    let mut expected = release(count);
    expected.discs.clone_from(&current.discs);
    expected.tracks.clone_from(&current.tracks);
    let disc = expected
        .discs
        .iter_mut()
        .find(|disc| disc.id == Some(11))
        .expect("reordering retains disc 11");
    disc.name = Some("Live".into());
    let index = expected
        .tracks
        .iter()
        .position(|track| track.id == Some(21))
        .expect("reordering retains track 21");
    expected.tracks[index].display_title = Some("Encore".into());
    expected.credits.push(credit(
        i16::try_from(index).expect("there are at most eight tracks"),
    ));

    let merged = release(count).merge(proposed, current);
    assert_eq!(merged.conflicts, []);
    assert_eq!(merged.applied, expected);
}

#[test]
fn editing_a_deleted_disc_and_track_leaves_the_whole_group_unresolved() {
    let mut proposed = release(2);
    proposed.discs[0].name = Some("Live".into());
    proposed.tracks[0].display_title = Some("Encore".into());
    proposed.credits.push(credit(0));
    proposed.tracks[1].duration = Some(100);

    let without_first_disc = || {
        let mut snapshot = release(2);
        snapshot.discs.remove(0);
        snapshot.tracks.remove(0);
        snapshot.tracks[0].disc_index = 0;
        snapshot
    };
    let merged = release(2).merge(proposed, without_first_disc());
    assert_eq!(merged.conflicts.len(), 1);
    assert_eq!(
        merged.conflicts[0].fields,
        [Field::Discs, Field::Tracks, Field::Credits]
    );
    assert_eq!(merged.applied, without_first_disc());
}

#[test]
fn a_new_credit_cannot_shift_to_the_track_after_a_deleted_track() {
    let mut proposed = release(2);
    proposed.discs[0].name = Some("Live".into());
    proposed.credits.push(credit(0));
    let mut current = release(2);
    current.tracks.remove(0);

    let mut expected = release(2);
    expected.tracks.remove(0);

    let merged = release(2).merge(proposed, current);
    assert_eq!(merged.conflicts.len(), 1);
    assert_eq!(
        merged.conflicts[0].fields,
        [Field::Discs, Field::Tracks, Field::Credits]
    );
    assert_eq!(merged.applied, expected);
}

#[test]
fn concurrent_track_additions_at_different_positions_require_a_choice() {
    let mut proposed = release(1);
    proposed.tracks.insert(
        0,
        Track {
            id: None,
            song_id: 6,
            ..proposed.tracks[0].clone()
        },
    );
    proposed.title = "Edited".into();

    let published = || {
        let mut snapshot = release(1);
        snapshot.tracks.push(Track {
            id: Some(22),
            song_id: 6,
            ..snapshot.tracks[0].clone()
        });
        snapshot
    };
    let merged = release(1).merge(proposed, published());

    let mut expected = published();
    expected.title = "Edited".into();
    assert_eq!(merged.conflicts.len(), 1);
    assert_eq!(
        merged.conflicts[0].fields,
        [Field::Discs, Field::Tracks, Field::Credits]
    );
    assert_eq!(merged.applied, expected);
}
