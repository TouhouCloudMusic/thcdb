use domain::date::DateRange;
use serde::Deserialize;
use serde_json::json;

use super::{CreditInput, NewRelease};
use crate::Snapshot;

fn release() -> serde_json::Result<NewRelease> {
    serde_json::from_value(json!({
        "title": "Release",
        "release_type": "Album",
        "artists": [],
        "catalog_numbers": [],
        "credits": [],
        "discs": [{}],
        "release_events": [],
        "localized_titles": [],
        "links": [],
        "tracks": [{"song_id": 3, "disc_index": 0, "artists": []}],
    }))
}

#[test]
fn a_release_with_an_empty_range_has_no_recording_period() -> anyhow::Result<()>
{
    let mut input = release()?;
    input.recording_period = Some(DateRange::default());
    let snapshot = Snapshot::try_from(input)?;
    assert_eq!(snapshot.recording_period(), DateRange::default());
    assert_eq!(json!(snapshot).get("recording_period"), Some(&json!(null)));
    Ok(())
}

#[test]
fn a_new_release_cannot_reuse_disc_or_track_ids() -> anyhow::Result<()> {
    for (disc, track) in [(Some(1), None), (None, Some(2))] {
        let mut input = release()?;
        input.discs[0].id = disc;
        input.tracks[0].id = track;

        assert!(
            Snapshot::try_from(input).is_err(),
            "disc {disc:?}, track {track:?}"
        );
    }
    Ok(())
}

#[test]
fn a_new_release_rejects_duplicate_localized_titles() -> anyhow::Result<()> {
    let mut input = release()?;
    let title = json!({"language_id": 1, "title": "Album"});
    input.localized_titles = serde_json::from_value(json!([title, title]))?;

    assert!(Snapshot::try_from(input).is_err());
    Ok(())
}

#[test]
fn artists_must_be_unique_within_the_release_and_each_track()
-> anyhow::Result<()> {
    let artists = json!([{"artist_id": 2}, {"artist_id": 1}]);
    let duplicate = json!([
        {"artist_id": 2, "join_phrase": " & "},
        {"artist_id": 1},
        {"artist_id": 2, "credit_name": "Alias"}
    ]);
    for (artists, track_artists, valid) in [
        (&artists, &artists, true),
        (&duplicate, &artists, false),
        (&artists, &duplicate, false),
    ] {
        let mut input = release()?;
        input.artists = Vec::deserialize(artists)?;
        input.tracks[0].artists = Vec::deserialize(track_artists)?;

        assert_eq!(
            Snapshot::try_from(input).is_ok(),
            valid,
            "release artists {artists:?}, track artists {track_artists:?}"
        );
    }

    Ok(())
}

#[test]
fn credits_without_selected_tracks_apply_to_the_release() -> anyhow::Result<()>
{
    for input in [
        json!({ "artist_id": 1, "role_id": 2 }),
        json!({ "artist_id": 1, "role_id": 2, "on": null }),
        json!({ "artist_id": 1, "role_id": 2, "on": [] }),
    ] {
        let credit: CreditInput = serde_json::from_value(input)?;
        assert_eq!(serde_json::to_value(credit.on)?, json!(null));
    }

    Ok(())
}

#[test]
fn credit_track_indices_start_at_zero_and_stay_within_the_release()
-> anyhow::Result<()> {
    for (index, valid) in [(0, true), (-1, false), (1, false)] {
        let mut input = release()?;
        input.credits = serde_json::from_value(json!([
            { "artist_id": 1, "role_id": 2, "on": [index] }
        ]))?;

        assert_eq!(
            Snapshot::try_from(input).is_ok(),
            valid,
            "track index {index}"
        );
    }

    Ok(())
}
