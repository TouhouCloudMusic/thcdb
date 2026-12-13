use catalog_model::input::{EntityIdent, Links, NewLocalizedName};
use domain::date::DateWithPrecision;
use domain::location::Location;
use domain::validation::ValidationError;
use entity::enums::ArtistType;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::model::Tenure;
use crate::model::membership::memberships_require_known_artist_type;

#[derive(Deserialize, Serialize, ToSchema)]
pub struct NewMembership {
    pub artist_id: i32,
    pub roles: Vec<i32>,
    pub tenure: Vec<Tenure>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct NewArtist {
    pub name: EntityIdent,
    pub artist_type: ArtistType,

    /// List of id of artist aliases
    pub aliases: Option<Vec<i32>>,
    /// Aliases without own page
    pub text_aliases: Option<Vec<EntityIdent>>,

    /// Birthday for individuals, founding date for groups
    pub start_date: Option<DateWithPrecision>,
    /// Death date for individuals, disbandment date for groups
    pub end_date: Option<DateWithPrecision>,

    pub links: Option<Links>,
    pub localized_names: Option<Vec<NewLocalizedName>>,

    pub start_location: Option<Location>,
    pub current_location: Option<Location>,

    /// The groups an individual belongs to or the members of a group.
    pub memberships: Option<Vec<NewMembership>>,
}

impl NewArtist {
    pub(super) fn related_artist_ids(&self) -> impl Iterator<Item = i32> {
        self.aliases.iter().flatten().copied().chain(
            self.memberships
                .iter()
                .flatten()
                .map(|membership| membership.artist_id),
        )
    }

    pub(crate) fn validate(
        &self,
        artist_id: Option<i32>,
    ) -> Result<(), ValidationError> {
        fn validate_tenures(
            membership_index: usize,
            tenures: &[Tenure],
        ) -> Result<(), ValidationError> {
            let invalid = |index: usize, reason| {
                ValidationError::new(format!(
                    "Membership {}, tenure {} {reason}",
                    membership_index + 1,
                    index + 1
                ))
            };

            for (index, tenure) in tenures.iter().enumerate() {
                if let (Some(join), Some(leave)) =
                    (tenure.join_year, tenure.leave_year)
                    && join >= leave
                {
                    return Err(invalid(
                        index,
                        "must end after its start year",
                    ));
                }
            }

            for (index, [first, second]) in tenures.array_windows().enumerate()
            {
                let leave = first.leave_year.ok_or_else(|| {
                    invalid(
                        index,
                        "needs an end year before another tenure can start",
                    )
                })?;
                let join = second.join_year.ok_or_else(|| {
                    invalid(
                        index + 1,
                        "needs a start year after the first tenure",
                    )
                })?;
                if join <= leave {
                    return Err(invalid(
                        index + 1,
                        "must start after the previous tenure's end year",
                    ));
                }
            }

            Ok(())
        }

        if !self.localized_names.iter().flatten().all_unique() {
            return Err(ValidationError::new(
                "localized_names contains duplicate names for the same language",
            ));
        }

        let memberships = self.memberships.as_deref().unwrap_or_default();
        if self.artist_type.is_unknown() && !memberships.is_empty() {
            return Err(memberships_require_known_artist_type());
        }

        if !memberships
            .iter()
            .map(|membership| membership.artist_id)
            .all_unique()
        {
            return Err(ValidationError::new(
                "An artist can appear only once in the membership list",
            ));
        }

        for (index, membership) in memberships.iter().enumerate() {
            if artist_id == Some(membership.artist_id) {
                return Err(ValidationError::new(
                    "An artist cannot be its own member",
                ));
            }
            validate_tenures(index, &membership.tenure)?;
        }

        let aliases = self.aliases.as_deref().unwrap_or_default();
        if artist_id.is_some_and(|id| aliases.contains(&id)) {
            return Err(ValidationError::new(
                "An artist cannot be its own alias",
            ));
        }
        if !aliases.iter().all_unique() {
            return Err(ValidationError::new(
                "Artist aliases cannot be duplicated",
            ));
        }

        if memberships
            .iter()
            .any(|membership| !membership.roles.iter().all_unique())
        {
            return Err(ValidationError::new(
                "Roles cannot be duplicated within an artist membership",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use entity::enums::ArtistType;
    use hegel::{TestCase, generators as gs};
    use serde_json::json;

    use super::{NewArtist, NewMembership, Tenure};

    fn artist_with_tenures(periods: &[[Option<i16>; 2]]) -> NewArtist {
        let mut artist: NewArtist = serde_json::from_value(json!({
            "name": "Artist",
            "artist_type": "Multiple"
        }))
        .expect("a group with a name and no memberships should be valid");
        artist.memberships = Some(vec![NewMembership {
            artist_id: 7,
            roles: vec![],
            tenure: periods
                .iter()
                .map(|&[join_year, leave_year]| Tenure {
                    join_year,
                    leave_year,
                })
                .collect(),
        }]);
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
        for outer in [(join, leave), (None, leave), (join, None), (None, None)]
        {
            (periods[0][0], periods[last][1]) = outer;
            assert!(
                artist_with_tenures(&periods).validate(None).is_ok(),
                "{periods:?}"
            );
        }
    }

    #[test]
    fn open_tenures_can_be_separated_by_one_year() {
        for leave in [i16::MIN, 0, i16::MAX - 1] {
            let periods = [[None, Some(leave)], [Some(leave + 1), None]];
            assert!(
                artist_with_tenures(&periods).validate(None).is_ok(),
                "{periods:?}"
            );
        }
    }

    #[hegel::test]
    fn each_tenure_in_a_sequence_must_end_after_it_starts(tc: TestCase) {
        let mut periods = ordered_tenures(&tc);
        let index =
            tc.draw(gs::integers::<usize>().max_value(periods.len() - 1));
        let [join, leave] = periods[index];
        for invalid in [[join, join], [leave, join]] {
            periods[index] = invalid;
            assert!(
                artist_with_tenures(&periods).validate(None).is_err(),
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
        for boundary in
            [(leave, leave), (join, leave), (None, join), (leave, None)]
        {
            (periods[next - 1][1], periods[next][0]) = boundary;
            assert!(
                artist_with_tenures(&periods).validate(None).is_err(),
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
                artist_with_tenures(&[period]).validate(None).is_ok(),
                valid,
                "{period:?}"
            );
        }
    }

    #[test]
    fn artists_of_unknown_type_must_have_no_memberships() {
        let mut artist = artist_with_tenures(&[]);
        assert!(artist.validate(None).is_ok());
        artist.artist_type = ArtistType::Solo;
        assert!(artist.validate(None).is_ok());
        artist.artist_type = ArtistType::Unknown;
        assert!(artist.validate(None).is_err());

        artist.memberships = Some(vec![]);
        assert!(artist.validate(None).is_ok());
        artist.memberships = None;
        assert!(artist.validate(None).is_ok());
    }
}
