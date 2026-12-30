use catalog_model::merge::{Merge, merge_search_terms};
use three_way::ThreeWay;

use crate::{ReleaseEditField as Field, Snapshot};

#[cfg(test)]
mod tests;
mod tracklist;

impl Snapshot {
    pub fn merge(&self, proposed: Self, current: Self) -> Merge<Self, Field> {
        Merge::run(|ctx| {
            let versions = ThreeWay::new(self, &proposed, &current);
            let tracklist = ctx.resolve(tracklist::merge(versions));
            let apply_title = ctx.should_use_proposed_value(
                [Field::Title],
                versions.map(|s| &s.title),
            );
            let apply_release_type = ctx.should_use_proposed_value(
                [Field::ReleaseType],
                versions.map(|s| &s.release_type),
            );
            let apply_release_date = ctx.should_use_proposed_value(
                [Field::ReleaseDate],
                versions.map(|s| &s.release_date),
            );
            let artists = ctx.group(
                [Field::Artists],
                versions
                    .map(Self::artists)
                    .merge_ordered_by_key(|artist| artist.artist_id),
            );
            let apply_catalog_numbers = ctx.should_use_proposed_value(
                [Field::CatalogNumbers],
                versions.map(|s| &s.catalog_numbers),
            );
            let release_events = ctx.group(
                [Field::ReleaseEvents],
                versions.map(Self::release_events).merge_ordered(),
            );
            let localized_titles = ctx.group(
                [Field::LocalizedTitles],
                versions
                    .map(|s| s.localized_titles.as_slice())
                    .merge_groups_by_key(|row| row.language_id)
                    .map(Into::into),
            );
            let search_terms = ctx.group(
                [Field::SearchTerms],
                merge_search_terms(versions.map(Self::search_terms)),
            );
            let links = ctx.group(
                [Field::Links],
                versions.map(Self::links).merge_ordered(),
            );
            let apply_recording_period = ctx.should_use_proposed_value(
                [Field::RecordingPeriod],
                versions.map(|s| &s.recording_period),
            );

            let mut applied = current;
            if let Some(list) = tracklist {
                list.apply(&mut applied);
            }
            if apply_title {
                applied.title = proposed.title;
            }
            if apply_release_type {
                applied.release_type = proposed.release_type;
            }
            if apply_release_date {
                applied.release_date = proposed.release_date;
            }
            applied.artists = artists.unwrap_or(applied.artists);
            if apply_catalog_numbers {
                applied.catalog_numbers = proposed.catalog_numbers;
            }
            applied.release_events =
                release_events.unwrap_or(applied.release_events);
            applied.localized_titles =
                localized_titles.unwrap_or(applied.localized_titles);
            applied.search_terms = search_terms.unwrap_or(applied.search_terms);
            applied.links = links.unwrap_or(applied.links);
            if apply_recording_period {
                applied.recording_period = proposed.recording_period;
            }
            applied
        })
    }
}
