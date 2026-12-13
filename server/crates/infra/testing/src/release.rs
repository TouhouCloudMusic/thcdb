use chrono::NaiveDate;
use entity::enums::{DatePrecision, ReleaseType};
use entity::{release, release_disc, release_track};
use sea_orm::ActiveValue::Set;
use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr, EntityTrait};

pub fn release_row(
    title: String,
    release_date: Option<NaiveDate>,
) -> release::ActiveModel {
    release::ActiveModel {
        title: Set(title),
        release_type: Set(ReleaseType::Album),
        release_date: Set(release_date),
        release_date_precision: Set(DatePrecision::Day),
        recording_date_start: Set(None),
        recording_date_start_precision: Set(DatePrecision::Day),
        recording_date_end: Set(None),
        recording_date_end_precision: Set(DatePrecision::Day),
        ..Default::default()
    }
}

pub async fn insert_release(
    db: &impl ConnectionTrait,
    title: &str,
    release_date: Option<NaiveDate>,
) -> Result<release::Model, DbErr> {
    release_row(title.to_owned(), release_date).insert(db).await
}

pub async fn insert_disc(
    db: &impl ConnectionTrait,
    release_id: i32,
    position: i32,
    name: Option<&str>,
) -> Result<release_disc::Model, DbErr> {
    release_disc::ActiveModel {
        release_id: Set(release_id),
        position: Set(position),
        name: Set(name.map(str::to_owned)),
        ..Default::default()
    }
    .insert(db)
    .await
}

/// Input order determines playback order across all discs of a release.
pub async fn insert_tracks<'a>(
    db: &impl ConnectionTrait,
    tracks: impl IntoIterator<
        Item = (&'a release_disc::Model, i32, Option<&'a str>),
    >,
) -> Result<(), DbErr> {
    let rows = (0..)
        .zip(tracks)
        .map(|(position, (disc, song_id, number))| {
            release_track::ActiveModel {
                release_id: Set(disc.release_id),
                disc_id: Set(disc.id),
                position: Set(position),
                song_id: Set(song_id),
                track_number: Set(number.map(str::to_owned)),
                ..Default::default()
            }
        });
    release_track::Entity::insert_many(rows)
        .on_empty_do_nothing()
        .exec(db)
        .await?;
    Ok(())
}

/// Inserts a single-disc release.
pub async fn insert_release_with_tracks<'a>(
    db: &impl ConnectionTrait,
    title: &str,
    release_date: Option<NaiveDate>,
    tracks: impl IntoIterator<Item = (i32, Option<&'a str>)>,
) -> Result<release::Model, DbErr> {
    let release = insert_release(db, title, release_date).await?;
    let disc = insert_disc(db, release.id, 0, None).await?;
    let tracks = tracks.into_iter().map(|(id, number)| (&disc, id, number));
    insert_tracks(db, tracks).await?;
    Ok(release)
}
