use entity::{release_track, release_track_artist};
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;

use super::Track;

pub(crate) async fn create_release_track(
    release_id: i32,
    tracks: &[Track],
    disc_ids: &[i32],
    db: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    infra_db::trace("release.create_track", async {
        let mut models = Vec::new();
        for (index, track) in tracks.iter().enumerate() {
            if track.id.is_some() {
                continue;
            }

            models.push(release_track::ActiveModel {
                id: NotSet,
                release_id: Set(release_id),
                position: Set(i32::try_from(index)?),
                song_id: Set(track.song_id),
                track_number: Set(track.track_number.clone()),
                display_title: Set(track.display_title.clone()),
                duration: Set(track.duration),
                disc_id: Set(disc_ids[track.disc_index]),
            });
        }

        if models.is_empty() {
            return Ok(());
        }

        let inserted_tracks = release_track::Entity::insert_many(models)
            .exec_with_returning_many(db)
            .await?;

        let mut artist_models = Vec::new();
        for row in inserted_tracks {
            let index = usize::try_from(row.position)
                .expect("inserted track positions come from the input indices");
            let track = &tracks[index];

            for (position, artist) in track.artists.iter().enumerate() {
                artist_models.push(release_track_artist::ActiveModel {
                    track_id: Set(row.id),
                    artist_id: Set(artist.artist_id),
                    position: Set(i32::try_from(position)?),
                    credit_name: Set(artist.credit_name.clone()),
                    join_phrase: Set(artist.join_phrase.clone()),
                });
            }
        }

        if !artist_models.is_empty() {
            release_track_artist::Entity::insert_many(artist_models)
                .exec(db)
                .await?;
        }

        Ok(())
    })
    .await
}
