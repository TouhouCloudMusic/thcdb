use anyhow::{Context, Result};
use artist_repo::model::CreditedArtist;
use entity::{language, release, release_alternative_title, release_artist};
use infra_db::search_key;
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

use super::{name_search, search_releases};
use crate::infra::integration_test::fixture::{MockArtist, MockRelease};
use crate::infra::integration_test::test_connection;

#[tokio::test]
async fn release_search_paginates_ranked_matches_with_their_listings()
-> Result<()> {
    let conn = &test_connection().await?;
    let language = language::Entity::find()
        .order_by_asc(language::Column::Id)
        .one(conn)
        .await?
        .context("startup language exists")?;

    // Each page reads committed fixtures in a separate transaction.
    let keyword = format!("{:032x}", rand::random::<u128>());
    let translated = MockRelease::titled(format!("{keyword} Archive Edition"))
        .insert(conn)
        .await?;
    let weaker =
        MockRelease::titled(format!("{keyword} Remastered Live Bonus Tracks"))
            .insert(conn)
            .await?;
    let primary = MockRelease::titled(keyword.clone()).insert(conn).await?;

    // The translation beats the longer primary title on the first release.
    // On the exact match, the primary title wins the case-insensitive tie.
    let uppercase = keyword.to_ascii_uppercase();
    let translation = format!("{keyword} EP");
    release_alternative_title::Entity::insert_many([
        release_alternative_title::ActiveModel {
            release_id: Set(translated.id),
            language_id: Set(Some(language.id)),
            title: Set(translation.clone()),
            search_key: Set(search_key(&translation)?),
            ..Default::default()
        },
        release_alternative_title::ActiveModel {
            release_id: Set(primary.id),
            language_id: Set(Some(language.id)),
            title: Set(uppercase.clone()),
            search_key: Set(search_key(&uppercase)?),
            ..Default::default()
        },
    ])
    .exec(conn)
    .await?;
    let artist = MockArtist::named("Release search listing artist")
        .insert(conn)
        .await?;
    release_artist::Entity::insert(release_artist::ActiveModel {
        release_id: Set(translated.id),
        artist_id: Set(artist.id),
        position: Set(0),
        credit_name: Set(Some("Search credit".to_owned())),
        join_phrase: Set(Some(String::new())),
    })
    .exec(conn)
    .await?;

    let search = name_search(&keyword)?;
    let page = async |cursor| {
        conn.with_read_transaction(async |tx| {
            search_releases(tx, &search, 2, cursor).await
        })
        .await
    };
    let first_page = page(0).await?;
    let [exact, localized] = first_page.items.as_slice() else {
        anyhow::bail!("expected two matches on the first page");
    };
    assert_eq!(exact.item.id, primary.id);
    assert_eq!(exact.item.title, keyword);
    assert_eq!(exact.matched_name, None);
    assert_eq!(localized.item.id, translated.id);
    assert_eq!(localized.item.title, translated.title);
    assert_eq!(localized.matched_name, Some(translation));
    assert_eq!(exact.item.artists.as_slice(), &[]);
    assert!(exact.item.cover_art_url.is_none());
    assert_eq!(exact.item.catalog_numbers, Vec::<String>::new());
    assert_eq!(
        localized.item.artists,
        [CreditedArtist {
            id: artist.id,
            name: artist.name,
            credit_name: Some("Search credit".to_owned()),
            join_phrase: Some(String::new()),
        }],
    );
    let next_cursor = first_page.next_cursor.context("second page exists")?;
    assert_eq!(next_cursor, 2);

    let last_page = page(next_cursor).await?;
    let last_matches = last_page
        .items
        .iter()
        .map(|hit| (hit.item.id, hit.matched_name.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(last_matches, [(weaker.id, None)]);
    assert_eq!(last_page.next_cursor, None);

    let empty_page = page(i32::MAX).await?;
    assert!(empty_page.items.is_empty());
    assert_eq!(empty_page.next_cursor, None);

    Ok(())
}

#[tokio::test]
async fn release_search_prefers_original_matches_when_scores_tie() -> Result<()>
{
    let conn = &test_connection().await?;
    let suffix = rand::random::<u128>();
    let keyword = format!("A{suffix}");
    let fullwidth = format!("Ａ{suffix}");
    let folded_only = MockRelease::titled("Release with a fullwidth alias")
        .insert(conn)
        .await?;
    let original = MockRelease::titled(fullwidth.clone()).insert(conn).await?;
    release_alternative_title::Entity::insert_many([
        release_alternative_title::ActiveModel {
            release_id: Set(folded_only.id),
            title: Set(fullwidth.clone()),
            position: Set(Some(0)),
            search_key: Set(search_key(&fullwidth)?),
            ..Default::default()
        },
        release_alternative_title::ActiveModel {
            release_id: Set(original.id),
            title: Set(keyword.clone()),
            position: Set(Some(0)),
            search_key: Set(search_key(&keyword)?),
            ..Default::default()
        },
    ])
    .exec(conn)
    .await?;

    let search = name_search(&keyword)?;
    let page = conn
        .with_read_transaction(async |tx| {
            search_releases(tx, &search, 2, 0).await
        })
        .await?;
    let [first, second] = page.items.as_slice() else {
        anyhow::bail!("expected both releases");
    };
    assert_eq!(first.item.id, original.id);
    assert_eq!(first.item.title, fullwidth);
    assert_eq!(first.matched_name, Some(keyword));
    assert_eq!(second.item.id, folded_only.id);
    assert_eq!(second.matched_name, Some(fullwidth));
    Ok(())
}

#[tokio::test]
async fn release_search_matches_long_titles_by_halfwidth_and_fullwidth_kana_prefixes()
-> Result<()> {
    let conn = &test_connection().await?;
    let release = MockRelease::titled("ガラスの向こう側").insert(conn).await?;

    for keyword in ["ガラ", "ｶﾞﾗ"] {
        let (select, _) = release_repo::select_by_name(&name_search(keyword)?);
        let hit = select
            .filter(release::Column::Id.eq(release.id))
            .one(conn)
            .await?;
        assert!(hit.is_some(), "{keyword} should match {}", release.title);
    }
    Ok(())
}

#[tokio::test]
async fn release_search_matches_normalized_prefix_wildcards_literally()
-> Result<()> {
    let conn = &test_connection().await?;
    let decoy = MockRelease::titled("%X_Release title").insert(conn).await?;
    let prefixed = MockRelease::titled("%_Release title").insert(conn).await?;

    let (select, _) = release_repo::select_by_name(&name_search("％＿")?);
    let hits = select
        .filter(release::Column::Id.is_in([prefixed.id, decoy.id]))
        .all(conn)
        .await?;
    assert_eq!(hits, [prefixed]);
    Ok(())
}
