use catalog_model::snapshot::ArtistCredit;
use entity::release_artist;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use libfp::EmptyExt;
use sea_orm::ActiveValue::Set;
use sea_orm::EntityTrait;

pub(crate) async fn create_release_artist(
    release_id: i32,
    artists: &[ArtistCredit],
    db: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let Some(artists) = artists.into_option() else {
        return Ok(());
    };
    let mut models = Vec::with_capacity(artists.len());
    for (index, artist) in artists.iter().enumerate() {
        models.push(release_artist::ActiveModel {
            release_id: Set(release_id),
            artist_id: Set(artist.artist_id),
            position: Set(i32::try_from(index)?),
            credit_name: Set(artist.credit_name.clone()),
            join_phrase: Set(artist.join_phrase.clone()),
        });
    }

    release_artist::Entity::insert_many(models).exec(db).await?;

    Ok(())
}
