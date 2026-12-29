use chrono::Utc;
use entity::enums::CorrectionStatus::{Approved, Pending};
use entity::enums::CorrectionType::{Create, Delete, Update};
use entity::enums::EntityType;
use entity::{artist_tag_vote, correction, release_tag_vote, song_tag_vote};
use infra_db::SeaOrmRepository;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;

use crate::infra::integration_test::fixture::{
    MockArtist, MockRelease, MockSong, MockTag, MockUser,
};
use crate::infra::integration_test::test_connection;

#[tokio::test]
async fn find_by_name_includes_profile_stats_from_approved_edits_and_votes()
-> anyhow::Result<()> {
    let conn = test_connection().await?;
    let repo = SeaOrmRepository::new(conn.clone());

    let user = MockUser::with_label("profile_stats_user")
        .insert(&conn)
        .await
        .unwrap();
    let other_user = MockUser::with_label("profile_stats_other")
        .insert(&conn)
        .await
        .unwrap();

    let tagged_artist = MockArtist::named("stats artist")
        .insert(&conn)
        .await
        .unwrap();
    let tagged_release = MockRelease::titled("stats release")
        .insert(&conn)
        .await
        .unwrap();
    let tagged_song =
        MockSong::titled("stats song").insert(&conn).await.unwrap();
    let tagged_tag = MockTag::named("stats-tag").insert(&conn).await.unwrap();

    for (author_id, moderator_id, status, correction_type) in [
        (user.id, None, Approved, Create),
        (user.id, Some(other_user.id), Approved, Update),
        (user.id, Some(other_user.id), Approved, Delete),
        (user.id, None, Pending, Update),
        (other_user.id, Some(user.id), Approved, Update),
        (other_user.id, None, Approved, Create),
    ] {
        correction::Entity::insert(correction::ActiveModel {
            id: NotSet,
            author_id: Set(author_id),
            moderator_id: Set(moderator_id),
            status: Set(status),
            r#type: Set(correction_type),
            entity_type: Set(EntityType::Song),
            entity_id: Set(tagged_song.id),
            created_at: Set(Utc::now().into()),
            handled_at: Set((status == Approved).then(|| Utc::now().into())),
        })
        .exec(&conn)
        .await?;
    }

    artist_tag_vote::Entity::insert(artist_tag_vote::ActiveModel {
        artist_id: Set(tagged_artist.id),
        tag_id: Set(tagged_tag.id),
        user_id: Set(user.id),
        score: Set(1),
        voted_at: Set(Utc::now().into()),
    })
    .exec(&conn)
    .await
    .unwrap();
    release_tag_vote::Entity::insert(release_tag_vote::ActiveModel {
        release_id: Set(tagged_release.id),
        tag_id: Set(tagged_tag.id),
        user_id: Set(user.id),
        score: Set(1),
        voted_at: Set(Utc::now().into()),
    })
    .exec(&conn)
    .await
    .unwrap();
    song_tag_vote::Entity::insert(song_tag_vote::ActiveModel {
        song_id: Set(tagged_song.id),
        tag_id: Set(tagged_tag.id),
        user_id: Set(user.id),
        score: Set(1),
        voted_at: Set(Utc::now().into()),
    })
    .exec(&conn)
    .await
    .unwrap();
    song_tag_vote::Entity::insert(song_tag_vote::ActiveModel {
        song_id: Set(tagged_song.id),
        tag_id: Set(tagged_tag.id),
        user_id: Set(other_user.id),
        score: Set(1),
        voted_at: Set(Utc::now().into()),
    })
    .exec(&conn)
    .await
    .unwrap();

    let profile = super::find_by_name(&repo, &user.name)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(profile.stats.edit_count, 2);
    assert_eq!(profile.stats.vote_count, 3);

    Ok(())
}
