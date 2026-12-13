use catalog_model::input::EntityIdent;
use domain::validation::ValidationError;
use entity::{tag, tag_alternative_name, tag_relation};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseFailure, MutationError};
use infra_db::query::references_exist;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, EntityTrait, IntoActiveValue,
};

mod model;

pub use model::{NewTag, NewTagRelation, NewTagRelations};

pub(crate) async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewTag,
) -> Result<(), MutationError> {
    infra_db::trace("tag.correction.validate_references", async {
        let tag_ids = input
            .relations
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|row| row.related_tag_id);
        if !references_exist(db, tag::Column::Id, tag_ids).await? {
            return Err(ValidationError::new(
                "relations references a tag that does not exist",
            )
            .into());
        }
        Ok(())
    })
    .await
}

pub async fn create(
    tx: &DatabaseTransaction,
    data: &NewTag,
) -> Result<i32, MutationError> {
    infra_db::trace("tag.create", async {
        validate_references(tx, data).await?;
        Ok(create_impl(data, tx).await?.id)
    })
    .await
}

#[infra_db::observe("tag.insert_with_relations")]
async fn create_impl(
    data: &NewTag,
    tx: &DatabaseTransaction,
) -> Result<tag::Model, DatabaseError> {
    let tag_model = tag::ActiveModel {
        id: NotSet,
        name: data.name.to_string().into_active_value(),
        r#type: Set(data.r#type),
        short_description: data
            .short_description
            .clone()
            .unwrap_or_default()
            .into_active_value(),
        description: data
            .description
            .clone()
            .unwrap_or_default()
            .into_active_value(),
    };

    let tag = tag_model.insert(tx).await?;

    if let Some(alt_names) = &data.alt_names {
        create_alt_name(tag.id, alt_names, tx).await?;
    }

    if let Some(relations) = &data.relations {
        create_relation(tag.id, relations, tx).await?;
    }

    Ok(tag)
}

async fn create_alt_name(
    tag_id: i32,
    alt_names: &[EntityIdent],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    if alt_names.is_empty() {
        return Ok(());
    }

    let active_models = alt_names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            Ok(tag_alternative_name::ActiveModel {
                id: NotSet,
                tag_id: Set(tag_id),
                position: Set(i32::try_from(index)?),
                name: Set(name.to_string()),
                is_origin_language: Set(false),
                language_id: Set(None),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    tag_alternative_name::Entity::insert_many(active_models)
        .exec(tx)
        .await?;

    Ok(())
}

async fn create_relation(
    tag_id: i32,
    relations: &[NewTagRelation],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    if relations.is_empty() {
        return Ok(());
    }

    let active_models = relations
        .iter()
        .enumerate()
        .map(
            |(
                index,
                &NewTagRelation {
                    related_tag_id,
                    r#type,
                },
            )| {
                Ok(tag_relation::ActiveModel {
                    tag_id: Set(tag_id),
                    related_tag_id: Set(related_tag_id),
                    position: Set(i32::try_from(index)?),
                    r#type: Set(r#type),
                })
            },
        )
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    tag_relation::Entity::insert_many(active_models)
        .exec(tx)
        .await?;

    Ok(())
}
