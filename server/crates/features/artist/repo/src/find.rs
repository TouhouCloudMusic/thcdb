use std::collections::HashMap;

use entity::sea_orm_active_enums::ArtistType;
use entity::{artist, artist_alternative_name, artist_link, language};
use enumset::EnumSet;
use infra_db::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};
use infra_db::name_search::{NameSearch, NameSearchMode};
use infra_db::{DatabaseConnection, DatabaseTransaction};
use itertools::{Itertools, izip};
use sea_orm::{
    ColumnTrait, EntityTrait, LoaderTrait, QueryFilter, QueryOrder, Select,
};
use sea_query::{Cond, SimpleExpr};

use crate::model::{Artist, SimpleArtist};
use crate::{ArtistReferenceRow, aliases, memberships};

async fn load_aliases(
    db: &DatabaseTransaction,
    ids: &[i32],
) -> Result<HashMap<i32, Vec<SimpleArtist>>, DatabaseFailure> {
    let by_artist = aliases::load_ids_by_artist(db, ids)
        .await
        .db_context("load artist aliases")?;
    if by_artist.values().all(Vec::is_empty) {
        return Ok(HashMap::new());
    }

    let alias_ids = by_artist.values().flatten().copied().unique();
    let alias_artists_by_id = artist::Entity::find()
        .filter(artist::Column::Id.is_in(alias_ids))
        .into_partial_model::<ArtistReferenceRow>()
        .all(db)
        .await
        .db_context("load artist alias names")?
        .into_iter()
        .map(|artist| (artist.id, SimpleArtist::from(artist)))
        .collect::<HashMap<_, _>>();

    Ok(by_artist
        .into_iter()
        .map(|(owner, ids)| {
            let mut aliases = Vec::with_capacity(ids.len());
            for id in ids {
                let artist = alias_artists_by_id.get(&id).expect(
                    "each artist referenced by an alias should be loaded",
                );
                aliases.push(artist.clone());
            }
            (owner, aliases)
        })
        .collect())
}

#[infra_db::observe("artist.load_with_relations")]
async fn find_many_impl(
    select: Select<artist::Entity>,
    db: &DatabaseTransaction,
) -> Result<Vec<Artist>, DatabaseError> {
    let artists = select.all(db).await.db_context("load artists")?;

    if artists.is_empty() {
        return Ok(Vec::new());
    }
    let ids = artists.iter().map(|artist| artist.id).collect_vec();

    let mut aliases = load_aliases(db, &ids).await?;
    let mut profile_images =
        crate::list::load_profile_images(db, ids.iter().copied()).await?;
    let links = artists
        .load_many(
            artist_link::Entity::find()
                .order_by_asc(artist_link::Column::Position),
            db,
        )
        .await
        .db_context("load artist links")?;
    let alternative_names = artists
        .load_many(
            artist_alternative_name::Entity::find()
                .order_by_asc(artist_alternative_name::Column::Position)
                .order_by_asc(artist_alternative_name::Column::Id),
            db,
        )
        .await
        .db_context("load artist alternative names")?;

    let mut memberships = memberships::load_by_artist(db, &artists).await?;

    let languages = language::Entity::find()
        .filter(
            language::Column::Id.is_in(
                alternative_names
                    .iter()
                    .flatten()
                    .filter_map(|name| name.language_id),
            ),
        )
        .all(db)
        .await
        .db_context("load artist localized name languages")?
        .into_iter()
        .map(|language| (language.id, language))
        .collect::<HashMap<_, _>>();

    Ok(izip!(artists, links, alternative_names)
        .map(|(artist, links, names)| {
            let id = artist.id;
            Artist::from_storage(
                artist,
                aliases.remove(&id).unwrap_or_default(),
                links,
                names,
                &languages,
                memberships.remove(&id).unwrap_or_default(),
                profile_images.remove(&id),
            )
        })
        .collect())
}

fn common_filter(
    artist_types: Option<EnumSet<ArtistType>>,
    exclusion: Option<Vec<i32>>,
) -> SimpleExpr {
    Cond::all()
        .add_option(artist_types.map(|x| artist::Column::ArtistType.is_in(x)))
        .add_option(exclusion.and_then(|x| {
            if x.is_empty() {
                None
            } else {
                Some(artist::Column::Id.is_not_in(x))
            }
        }))
        .into()
}

#[infra_db::observe("artist.find_by_id")]
pub async fn find_one(
    db: &DatabaseConnection,
    id: i32,
    artist_types: Option<EnumSet<ArtistType>>,
    exclusion: Option<Vec<i32>>,
) -> Result<Option<Artist>, DatabaseError> {
    let select = artist::Entity::find()
        .filter(artist::Column::Id.eq(id))
        .filter(common_filter(artist_types, exclusion));

    let artists = db
        .with_read_transaction(async |tx| find_many_impl(select, tx).await)
        .await?;
    Ok(artists.into_iter().next())
}

pub fn select_by_name(
    search: &NameSearch,
) -> (Select<artist::Entity>, SimpleExpr) {
    search.ranked_select(
        (
            artist::Column::Id,
            artist::Column::Name,
            artist::Column::SearchKey,
        ),
        (
            artist_alternative_name::Column::ArtistId,
            artist_alternative_name::Column::Name,
            artist_alternative_name::Column::SearchKey,
        ),
    )
}

#[infra_db::observe("artist.find_by_keyword")]
pub async fn find_many(
    db: &DatabaseConnection,
    keyword: &str,
    artist_types: Option<EnumSet<ArtistType>>,
    exclusion: Option<Vec<i32>>,
) -> Result<Vec<Artist>, DatabaseError> {
    let search = NameSearch::new(keyword, NameSearchMode::Trigram)?;
    let (select, _) = select_by_name(&search);
    let select = select.filter(common_filter(artist_types, exclusion));

    Ok(db
        .with_read_transaction(async |tx| find_many_impl(select, tx).await)
        .await?)
}
