use sea_orm::{ActiveModelTrait, ColumnTrait, IntoActiveModel, QueryFilter};

use super::*;

const fn credit_query(
    artist_id: i32,
    scope: ArtistCreditScope,
    limit: u8,
    cursor: Option<CreditsCursor>,
) -> CreditQuery {
    CreditQuery {
        artist_id,
        cursor,
        limit,
        scope,
        sort: ArtistCreditSort::Newest,
        role_id: None,
    }
}

#[tokio::test]
async fn release_pagination_keeps_its_boundary_after_the_anchor_is_edited()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());

    let artist = insert_artist(&conn, "stable release boundary").await?;
    let anchor =
        insert_release(&conn, "B", Some("2025-01-01".parse()?)).await?;
    let remaining =
        insert_release(&conn, "C", Some("2024-01-01".parse()?)).await?;
    let role_id = insert_credit_roles(&conn, artist.id, 1).await?[0].id;
    insert_release_credits(
        &conn,
        artist.id,
        &[(anchor.id, role_id), (remaining.id, role_id)],
    )
    .await?;

    let query =
        |cursor| credit_query(artist.id, ArtistCreditScope::Release, 1, cursor);
    let first = credits(&repo, query(None)).await?;
    assert_eq!(release_ids(&first), [anchor.id]);
    let cursor = first.next_cursor.context("second release page")?;

    let mut anchor = anchor.into_active_model();
    anchor.title = Set("Z".to_owned());
    anchor.search_key = Set(search_key("Z")?);
    anchor.release_date = Set(Some("2027-01-01".parse()?));
    anchor.update(&conn).await?;
    let newer = insert_release(&conn, "A", Some("2026-01-01".parse()?)).await?;
    insert_release_credits(&conn, artist.id, &[(newer.id, role_id)]).await?;

    let next = credits(&repo, query(Some(cursor))).await?;
    assert_eq!(release_ids(&next), [remaining.id]);
    Ok(())
}

#[tokio::test]
async fn song_pagination_keeps_its_boundary_after_the_anchor_is_deleted()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());

    let artist = insert_artist(&conn, "stable song boundary").await?;
    let earlier = insert_song(&conn, "A").await?;
    let anchor = insert_song(&conn, "B").await?;
    let remaining = insert_song(&conn, "C").await?;
    for song_id in [earlier.id, anchor.id, remaining.id] {
        insert_song_credits(&conn, song_id, &[(artist.id, None)]).await?;
    }

    let query =
        |cursor| credit_query(artist.id, ArtistCreditScope::Song, 2, cursor);
    let first = credits(&repo, query(None)).await?;
    assert_eq!(song_ids(&first), [earlier.id, anchor.id]);
    let cursor = first.next_cursor.context("second song page")?;

    song_credit::Entity::delete_many()
        .filter(song_credit::Column::SongId.eq(anchor.id))
        .exec(&conn)
        .await?;
    song::Entity::delete_by_id(anchor.id).exec(&conn).await?;

    let next = credits(&repo, query(Some(cursor))).await?;
    assert_eq!(song_ids(&next), [remaining.id]);
    Ok(())
}

#[tokio::test]
async fn song_pagination_does_not_reopen_completed_release_groups()
-> anyhow::Result<()> {
    let conn = test_connection().await;
    let repo = SeaOrmRepository::new(conn.clone());

    let artist = insert_artist(&conn, "completed release groups").await?;
    let role_id = insert_credit_roles(&conn, artist.id, 1).await?[0].id;
    let release = insert_release(&conn, "A", None).await?;
    insert_release_credits(&conn, artist.id, &[(release.id, role_id)]).await?;
    let orphan = insert_song(&conn, "Orphan").await?;
    insert_song_credits(&conn, orphan.id, &[(artist.id, None)]).await?;

    let query =
        |cursor| credit_query(artist.id, ArtistCreditScope::All, 1, cursor);
    let first = credits(&repo, query(None)).await?;
    assert_eq!(release_ids(&first), [release.id]);
    assert!(first.song.is_empty());
    let cursor = first.next_cursor.context("orphan song page")?;

    let later_release = insert_release(&conn, "B", None).await?;
    insert_release_credits(&conn, artist.id, &[(later_release.id, role_id)])
        .await?;

    let next = credits(&repo, query(Some(cursor))).await?;
    assert!(next.release.is_empty());
    assert_eq!(song_ids(&next), [orphan.id]);
    assert!(next.next_cursor.is_none());
    Ok(())
}
