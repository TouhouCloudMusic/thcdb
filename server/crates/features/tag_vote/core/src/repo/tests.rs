use entity::{song, tag};
use infra_db::{DatabaseConnection, SeaOrmRepository, search_key};
use infra_testing::{MockUser, test_connection};
use sea_orm::ActiveValue::Set;
use sea_orm::EntityTrait;

use super::{EntityType, Score, get_tags, upsert};

async fn insert_song(
    conn: &DatabaseConnection,
    title: &str,
) -> anyhow::Result<song::Model> {
    Ok(song::Entity::insert(song::ActiveModel {
        title: Set(title.to_string()),
        search_key: Set(search_key(title)?),
        ..Default::default()
    })
    .exec_with_returning(conn)
    .await?)
}

async fn insert_tag(
    conn: &DatabaseConnection,
    name: &str,
) -> anyhow::Result<tag::Model> {
    Ok(tag::Entity::insert(tag::ActiveModel {
        name: Set(name.to_string()),
        r#type: Set(entity::enums::TagType::Genre),
        short_description: Set(format!("{name} short")),
        description: Set(format!("{name} description")),
        search_key: Set(search_key(name)?),
        ..Default::default()
    })
    .exec_with_returning(conn)
    .await?)
}

#[tokio::test]
async fn aggregates_votes_and_hides_tags_without_positive_votes()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());
    let song = insert_song(&conn, "tag vote aggregation song").await?;
    let tag_one = insert_tag(&conn, "tag-vote-positive").await?;
    let tag_veto = insert_tag(&conn, "tag-vote-veto").await?;
    let user = MockUser::with_label("tag_vote_user").insert(&conn).await?;
    let other_user =
        MockUser::with_label("tag_vote_other").insert(&conn).await?;

    upsert(
        &repo,
        EntityType::Song,
        song.id,
        tag_one.id,
        user.id,
        Score::Medium,
    )
    .await?;
    upsert(
        &repo,
        EntityType::Song,
        song.id,
        tag_one.id,
        other_user.id,
        Score::Low,
    )
    .await?;
    upsert(
        &repo,
        EntityType::Song,
        song.id,
        tag_veto.id,
        user.id,
        Score::Veto,
    )
    .await?;

    let tags =
        get_tags(&repo, EntityType::Song, song.id, None, None, 20).await?;

    assert_eq!(tags.items.len(), 1);
    assert_eq!(tags.items[0].id, tag_one.id);
    assert_eq!(tags.items[0].count, 2);
    assert!((tags.items[0].relevance - 1.5).abs() < f64::EPSILON);
    Ok(())
}

#[tokio::test]
async fn voting_again_replaces_the_previous_score() -> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());
    let song = insert_song(&conn, "tag vote overwrite song").await?;
    let tag = insert_tag(&conn, "tag-vote-overwrite").await?;
    let user = MockUser::with_label("tag_vote_overwrite_user")
        .insert(&conn)
        .await?;

    upsert(
        &repo,
        EntityType::Song,
        song.id,
        tag.id,
        user.id,
        Score::Low,
    )
    .await?;
    upsert(
        &repo,
        EntityType::Song,
        song.id,
        tag.id,
        user.id,
        Score::High,
    )
    .await?;
    let tags =
        get_tags(&repo, EntityType::Song, song.id, None, None, 20).await?;

    assert_eq!(tags.items.len(), 1);
    assert_eq!(tags.items[0].id, tag.id);
    assert_eq!(tags.items[0].count, 1);
    assert!((tags.items[0].relevance - 3.0).abs() < f64::EPSILON);

    Ok(())
}
