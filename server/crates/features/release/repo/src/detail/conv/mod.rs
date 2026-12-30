use std::collections::HashMap;

use artist_repo::model::CreditedArtist;
use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::read::LocalizedTitle;
use domain::credit_role::CreditRoleRef;
use domain::date::DateWithPrecision;
use domain::language::Language;
use entity::{release, release_alternative_title};
use infra_db::error::{BrokenEntityReference, DatabaseFailure};

use super::{
    CatalogNumber, RelatedEntities, Release, ReleaseArtist, ReleaseCredit,
    ReleaseDisc, ReleaseTrack, SongRef,
};
use crate::detail::SimpleLabel;

#[cfg(test)]
mod tests;

impl Release {
    pub(super) fn from_storage(
        release_model: &release::Model,
        related: &RelatedEntities<'_>,
        index: usize,
    ) -> Result<Self, DatabaseFailure> {
        warn_invalid_ident(
            "release",
            release_model.id,
            "title",
            &release_model.title,
        );
        let links = related.links[index]
            .iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link(
                    "release",
                    release_model.id,
                    index,
                    &link.url,
                );
                link.url.clone()
            })
            .collect();

        Ok(Self {
            id: release_model.id,
            title: release_model.title.clone(),
            release_type: release_model.release_type,
            release_date: DateWithPrecision::from_option(
                release_model.release_date,
                release_model.release_date_precision,
            ),
            recording_date_start: DateWithPrecision::from_option(
                release_model.recording_date_start,
                release_model.recording_date_start_precision,
            ),
            recording_date_end: DateWithPrecision::from_option(
                release_model.recording_date_end,
                release_model.recording_date_end_precision,
            ),
            artists: related
                .artists
                .get(&release_model.id)
                .cloned()
                .unwrap_or_default(),
            catalog_nums: conv_catalog_numbers(
                &related.catalog_numbers[index],
                &related.labels,
            ),
            localized_titles: conv_localized_titles(
                &related.alternative_titles[index],
                related.languages,
            )?,
            search_terms: related.alternative_titles[index]
                .iter()
                .filter(|row| row.language_id.is_none())
                .map(|row| row.title.clone())
                .collect(),
            links,
            discs: conv_discs(&related.discs[index]),
            tracks: conv_tracks(
                &related.tracks[index],
                &related.track_songs,
                &related.track_artists,
            ),
            credits: conv_credits(
                &related.credits[index],
                &related.credit_artists,
                &related.credit_roles,
            ),
            events: related
                .events
                .get(&release_model.id)
                .cloned()
                .unwrap_or_default(),
            cover_art_url: related
                .cover_art_urls
                .get(&release_model.id)
                .cloned(),
        })
    }
}

fn conv_catalog_numbers(
    catalog_nums: &[entity::release_catalog_number::Model],
    labels: &HashMap<i32, entity::label::Model>,
) -> Vec<CatalogNumber> {
    catalog_nums
        .iter()
        .map(|cn| {
            let label = cn.label_id.map(|id| {
                let label = labels.get(&id).expect(
                    "each label referenced by a catalog number should be loaded",
                );
                SimpleLabel {
                    id,
                    name: label.name.clone(),
                }
            });
            CatalogNumber {
                catalog_number: cn.catalog_number.clone(),
                label,
            }
        })
        .collect()
}

fn conv_localized_titles(
    alternative_titles: &[release_alternative_title::Model],
    languages: &HashMap<i32, Language>,
) -> Result<Vec<LocalizedTitle>, BrokenEntityReference> {
    alternative_titles
        .iter()
        .filter_map(|row| row.language_id.map(|id| (id, row)))
        .map(|(language_id, lt)| {
            let language = languages
                .get(&language_id)
                .ok_or(BrokenEntityReference {
                    entity: "language",
                    id: language_id,
                })?
                .clone();

            warn_invalid_ident(
                "release",
                lt.release_id,
                "localized_title",
                &lt.title,
            );
            Ok(LocalizedTitle {
                language,
                title: lt.title.clone(),
            })
        })
        .collect()
}

fn conv_credits(
    credits: &[entity::release_credit::Model],
    credit_artists: &HashMap<i32, ReleaseArtist>,
    credit_roles: &HashMap<i32, entity::credit_role::Model>,
) -> Vec<ReleaseCredit> {
    credits
        .iter()
        .map(|credit| {
            let artist = credit_artists.get(&credit.artist_id).expect(
                "each artist referenced by a release credit should be loaded",
            );

            let role = credit_roles.get(&credit.role_id).expect(
                "each role referenced by a release credit should be loaded",
            );

            ReleaseCredit {
                artist: artist.clone(),
                role: CreditRoleRef {
                    id: role.id,
                    name: role.name.clone(),
                },
                on: credit.on.clone().into(),
            }
        })
        .collect()
}

fn conv_tracks(
    tracks: &[entity::release_track::Model],
    songs: &HashMap<i32, SongRef>,
    track_artists: &HashMap<i32, Vec<CreditedArtist>>,
) -> Vec<ReleaseTrack> {
    tracks
        .iter()
        .map(|track| {
            let song = songs.get(&track.song_id).expect(
                "each song referenced by a release track should be loaded",
            );

            ReleaseTrack {
                id: track.id,
                track_number: track.track_number.clone(),
                disc_id: track.disc_id,
                display_title: track.display_title.clone(),
                duration: track.duration,
                song: song.clone(),
                artists: track_artists
                    .get(&track.id)
                    .cloned()
                    .unwrap_or_default(),
            }
        })
        .collect()
}

fn conv_discs(discs: &[entity::release_disc::Model]) -> Vec<ReleaseDisc> {
    discs
        .iter()
        .map(|disc| ReleaseDisc {
            id: disc.id,
            name: disc.name.clone(),
        })
        .collect()
}
