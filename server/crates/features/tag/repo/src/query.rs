use std::collections::{HashMap, HashSet};

use entity::sea_orm_active_enums::TagType;
use entity::{tag, tag_alternative_name, tag_relation};
use infra_db::error::{DatabaseError, DatabaseResultExt};
use infra_db::name_search::{NameSearch, NameSearchMode};
use infra_db::{DatabaseConnection, DatabaseTransaction};
use itertools::Itertools;
use sea_orm::{ColumnTrait, EntityTrait, LoaderTrait, QueryFilter, Select};
use sea_query::SimpleExpr;

use crate::model::{Tag, TagRef, TagRelation};

pub fn list_select(
    entity_ids: Option<&[i32]>,
    tag_types: Option<Vec<TagType>>,
) -> Select<tag::Entity> {
    let mut select = tag::Entity::find();
    if let Some(entity_ids) = entity_ids {
        select =
            select.filter(tag::Column::Id.is_in(entity_ids.iter().copied()));
    }
    if let Some(tag_types) = tag_types {
        select = select.filter(tag::Column::Type.is_in(tag_types));
    }
    select
}

#[infra_db::observe("tag.load_tag_relations")]
async fn load_tag_relations(
    tags: &[tag::Model],
    db: &DatabaseTransaction,
) -> Result<Vec<Vec<TagRelation>>, DatabaseError> {
    let relations = tag_relation::Entity::find()
        .filter(
            tag_relation::Column::TagId.is_in(tags.iter().map(|tag| tag.id)),
        )
        .all(db)
        .await
        .db_context("load tag relations")?;

    let mut grouped_relations: HashMap<i32, Vec<tag_relation::Model>> =
        HashMap::new();

    for relation in relations {
        grouped_relations
            .entry(relation.tag_id)
            .or_default()
            .push(relation);
    }

    let relation_models = tags
        .iter()
        .map(|tag| grouped_relations.remove(&tag.id).unwrap_or_default())
        .collect::<Vec<_>>();

    let tag_ids = tags.iter().map(|tag| tag.id).collect::<HashSet<_>>();

    let missing_related_tag_ids = relation_models
        .iter()
        .flat_map(|relations| {
            relations.iter().map(|relation| relation.related_tag_id)
        })
        .filter(|id| !tag_ids.contains(id))
        .collect::<HashSet<_>>();

    let related_tags = if missing_related_tag_ids.is_empty() {
        Vec::new()
    } else {
        tag::Entity::find()
            .filter(tag::Column::Id.is_in(missing_related_tag_ids))
            .all(db)
            .await
            .db_context("load related tags")?
    };

    let mut tag_lookup: HashMap<i32, TagRef> =
        HashMap::with_capacity(tags.len() + related_tags.len());

    for tag in tags {
        tag_lookup.insert(
            tag.id,
            TagRef {
                id: tag.id,
                name: tag.name.clone(),
                r#type: tag.r#type,
            },
        );
    }

    for tag in related_tags {
        tag_lookup.entry(tag.id).or_insert(TagRef {
            id: tag.id,
            name: tag.name,
            r#type: tag.r#type,
        });
    }

    Ok(relation_models
        .into_iter()
        .map(|relations| {
            relations
                .into_iter()
                .sorted_unstable_by_key(|row| row.position)
                .map(|relation| {
                    let tag = tag_lookup.get(&relation.related_tag_id).expect(
                        "each tag referenced by a relation should be loaded",
                    );
                    TagRelation {
                        tag: tag.clone(),
                        r#type: relation.r#type,
                    }
                })
                .collect()
        })
        .collect())
}

#[infra_db::observe("tag.load_with_relations")]
async fn find_many_impl(
    select: Select<tag::Entity>,
    db: &DatabaseTransaction,
) -> Result<Vec<Tag>, DatabaseError> {
    let tags = select.all(db).await.db_context("load tags")?;
    let alt_names = tags
        .load_many(tag_alternative_name::Entity, db)
        .await
        .db_context("load tag alternative names")?;
    let tag_relations = load_tag_relations(&tags, db).await?;

    Ok(itertools::izip!(tags, alt_names, tag_relations)
        .map(|(tag, alt_names, relations)| {
            Tag::from_storage(tag, alt_names, relations)
        })
        .collect())
}

#[infra_db::observe("tag.find_by_id")]
pub async fn find_by_id(
    db: &DatabaseConnection,
    id: i32,
) -> Result<Option<Tag>, DatabaseError> {
    let select = tag::Entity::find().filter(tag::Column::Id.eq(id));
    let mut tags = db
        .with_read_transaction(async |tx| find_many_impl(select, tx).await)
        .await?;
    Ok(tags.pop())
}

pub fn select_by_name(
    search: &NameSearch,
) -> (Select<tag::Entity>, SimpleExpr) {
    search.ranked_select(
        (tag::Column::Id, tag::Column::Name, tag::Column::SearchKey),
        (
            tag_alternative_name::Column::TagId,
            tag_alternative_name::Column::Name,
            tag_alternative_name::Column::SearchKey,
        ),
    )
}

#[infra_db::observe("tag.find_by_keyword")]
pub async fn find_by_keyword(
    db: &DatabaseConnection,
    keyword: &str,
) -> Result<Vec<Tag>, DatabaseError> {
    let search = NameSearch::new(keyword, NameSearchMode::Trigram)?;
    let (select, _) = select_by_name(&search);

    Ok(db
        .with_read_transaction(async |tx| find_many_impl(select, tx).await)
        .await?)
}
