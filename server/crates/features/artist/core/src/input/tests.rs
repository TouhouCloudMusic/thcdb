use catalog_model::input::Edit;
use entity::enums::ArtistType;
use hegel::{TestCase, generators as gs};
use serde_json::json;

use crate::membership::{MembershipSide, Tenure};
use crate::{ArtistDraft, ArtistForm, NewArtist, NewMembership, Snapshot};

fn artist_with_tenures(periods: &[[Option<i16>; 2]]) -> ArtistForm {
    let mut artist: ArtistForm = serde_json::from_value(json!({
        "name": "Artist",
        "artist_type": "Multiple"
    }))
    .expect("a group with a name and no memberships should be valid");
    artist.memberships = vec![NewMembership {
        artist_id: 7,
        roles: vec![],
        tenure: periods
            .iter()
            .map(|&[join_year, leave_year]| Tenure {
                join_year,
                leave_year,
            })
            .collect(),
    }];
    artist
}

fn ordered_tenures(tc: &TestCase) -> Vec<[Option<i16>; 2]> {
    let mut years =
        tc.draw(gs::vecs(gs::integers::<i16>()).min_size(4).unique(true));
    years.sort_unstable();
    years
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| pair.map(Some))
        .collect()
}

#[hegel::test]
fn ordered_tenures_allow_either_outer_year_to_be_omitted(tc: TestCase) {
    let mut periods = ordered_tenures(&tc);
    let last = periods.len() - 1;
    let (join, leave) = (periods[0][0], periods[last][1]);
    for outer in [(join, leave), (None, leave), (join, None), (None, None)] {
        (periods[0][0], periods[last][1]) = outer;
        assert!(
            NewArtist::try_from(artist_with_tenures(&periods)).is_ok(),
            "{periods:?}"
        );
    }
}

#[test]
fn open_tenures_can_be_separated_by_one_year() {
    for leave in [i16::MIN, 0, i16::MAX - 1] {
        let periods = [[None, Some(leave)], [Some(leave + 1), None]];
        assert!(
            NewArtist::try_from(artist_with_tenures(&periods)).is_ok(),
            "{periods:?}"
        );
    }
}

#[hegel::test]
fn each_tenure_in_a_sequence_must_end_after_it_starts(tc: TestCase) {
    let mut periods = ordered_tenures(&tc);
    let index = tc.draw(gs::integers::<usize>().max_value(periods.len() - 1));
    let [join, leave] = periods[index];
    for invalid in [[join, join], [leave, join]] {
        periods[index] = invalid;
        assert!(
            NewArtist::try_from(artist_with_tenures(&periods)).is_err(),
            "{periods:?}"
        );
    }
}

#[hegel::test]
fn consecutive_tenures_require_a_known_departure_and_a_later_join_year(
    tc: TestCase,
) {
    let mut periods = ordered_tenures(&tc);
    let next = tc.draw(
        gs::integers::<usize>()
            .min_value(1)
            .max_value(periods.len() - 1),
    );
    let leave = periods[next - 1][1];
    let join = periods[next][0];
    for boundary in [(leave, leave), (join, leave), (None, join), (leave, None)]
    {
        (periods[next - 1][1], periods[next][0]) = boundary;
        assert!(
            NewArtist::try_from(artist_with_tenures(&periods)).is_err(),
            "{periods:?}"
        );
    }
}

#[test]
fn known_years_in_a_single_tenure_must_increase() {
    let (early, late) = (Some(2000), Some(2001));
    for (period, valid) in [
        ([None, None], true),
        ([None, early], true),
        ([late, None], true),
        ([early, late], true),
        ([early, early], false),
        ([late, early], false),
    ] {
        assert_eq!(
            NewArtist::try_from(artist_with_tenures(&[period])).is_ok(),
            valid,
            "{period:?}"
        );
    }
}

#[test]
fn validation_requires_a_known_artist_type_to_assign_a_membership_side()
-> anyhow::Result<()> {
    let group = NewArtist::try_from(artist_with_tenures(&[]))?;
    assert!(matches!(
        group.membership_side(),
        Some(MembershipSide::Group)
    ));

    let mut solo = artist_with_tenures(&[]);
    solo.artist_type = ArtistType::Solo;
    let solo = NewArtist::try_from(solo)?;
    assert!(matches!(
        solo.membership_side(),
        Some(MembershipSide::Member)
    ));

    let mut unknown = artist_with_tenures(&[]);
    unknown.artist_type = ArtistType::Unknown;
    assert!(NewArtist::try_from(unknown).is_err());
    Ok(())
}

#[test]
fn an_edited_artist_cannot_be_its_own_member_or_alias() -> anyhow::Result<()> {
    let group = artist_with_tenures(&[]);
    assert!(
        ArtistDraft::try_from(Edit {
            id: 7,
            input: group
        })
        .is_err()
    );

    let input: ArtistForm = serde_json::from_value(json!({
        "name": "Artist", "artist_type": "Solo", "aliases": [7]
    }))?;
    assert!(ArtistDraft::try_from(Edit { id: 7, input }).is_err());
    Ok(())
}

#[test]
fn empty_memberships_preserve_the_artist_type() -> anyhow::Result<()> {
    for artist_type in
        [ArtistType::Unknown, ArtistType::Solo, ArtistType::Multiple]
    {
        for memberships in [json!(null), json!([])] {
            let input: ArtistForm = serde_json::from_value(json!({
                "name": "Artist",
                "artist_type": artist_type,
                "memberships": memberships,
            }))?;
            let draft: ArtistDraft = Edit { id: 1, input }.try_into()?;
            assert!(draft.artist().membership_side().is_none());
            let snapshot = Snapshot::from(draft);
            assert_eq!(snapshot.artist_type(), artist_type);
            assert_eq!(snapshot.memberships(), []);
        }
    }
    Ok(())
}
