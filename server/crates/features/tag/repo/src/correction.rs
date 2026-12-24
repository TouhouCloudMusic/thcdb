use std::collections::HashSet;

use catalog_model::diagnostics::warn_invalid_ident;
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use entity::sea_orm_active_enums::TagType;
use entity::{tag, tag_alternative_name, tag_relation};
use infra_db::error::{
    DatabaseError, DatabaseFailure, DatabaseResultExt, MutationError,
};
use infra_db::{
    AlternativeNameRow, DatabaseTransaction, ListDiff, OrderedRowChanges,
};
use infra_error::BoxedError;
use sea_orm::ActiveValue::{NotSet, Set, Unchanged};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait,
    Statement,
};
use sea_query::{Alias, CommonTableExpression, LockType};
use serde::{Deserialize, Serialize};

use crate::mutation::{self, NewTag, NewTagRelation, NewTagRelations};

#[derive(Serialize)]
pub struct EditData {
    name: String,
    r#type: TagType,
    short_description: String,
    description: String,
    alt_names: Vec<String>,
    relations: NewTagRelations,
}

impl EditData {
    pub fn related_tag_ids(&self) -> HashSet<i32> {
        self.relations
            .iter()
            .map(|relation| relation.related_tag_id)
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    name: String,
    r#type: TagType,
    short_description: String,
    description: String,
    alternative_names: Vec<String>,
    relations: NewTagRelations,
}

impl Snapshot {
    #[infra_db::observe("tag.correction.snapshot")]
    pub async fn load(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        let Some(tag) = tag::Entity::find_by_id(id).one(db).await? else {
            return Ok(None);
        };

        let alternative_names = load_alternative_names(db, id).await?;
        let relations = tag_relation::Entity::find()
            .filter(tag_relation::Column::TagId.eq(id))
            .order_by_asc(tag_relation::Column::Position)
            .all(db)
            .await?
            .into_iter()
            .map(|row| NewTagRelation {
                related_tag_id: row.related_tag_id,
                r#type: row.r#type,
            })
            .collect::<Vec<_>>();
        let relations = NewTagRelations::try_from(relations).expect(
            "the tag_relation primary key should make related tags unique per tag",
        );

        Ok(Some(Self::from_storage(tag, alternative_names, relations)))
    }

    fn from_storage(
        tag: tag::Model,
        alternative_names: Vec<AlternativeNameRow>,
        relations: NewTagRelations,
    ) -> Self {
        warn_invalid_ident("tag", tag.id, "name", &tag.name);
        let alternative_names = alternative_names
            .into_iter()
            .map(|AlternativeNameRow { name, .. }| {
                warn_invalid_ident("tag", tag.id, "alternative_names", &name);
                name
            })
            .collect();

        Self {
            name: tag.name,
            r#type: tag.r#type,
            short_description: tag.short_description,
            description: tag.description,
            alternative_names,
            relations,
        }
    }

    pub fn into_edit_data(self) -> EditData {
        EditData {
            name: self.name,
            r#type: self.r#type,
            short_description: self.short_description,
            description: self.description,
            alt_names: self.alternative_names,
            relations: self.relations,
        }
    }
}

impl From<NewTag> for Snapshot {
    fn from(
        NewTag {
            name,
            r#type,
            short_description,
            description,
            alt_names,
            relations,
        }: NewTag,
    ) -> Self {
        Self {
            name: name.into(),
            r#type,
            short_description: short_description.unwrap_or_default(),
            description: description.unwrap_or_default(),
            alternative_names: alt_names
                .unwrap_or_default()
                .into_iter()
                .map(String::from)
                .collect(),
            relations: relations.unwrap_or_default(),
        }
    }
}

async fn load_alternative_names(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Vec<AlternativeNameRow>, DbErr> {
    tag_alternative_name::Entity::find()
        .filter(tag_alternative_name::Column::TagId.eq(id))
        .order_by_asc(tag_alternative_name::Column::Position)
        .select_only()
        .column(tag_alternative_name::Column::Id)
        .column(tag_alternative_name::Column::Name)
        .into_model::<AlternativeNameRow>()
        .all(db)
        .await
}

pub async fn proposal(
    db: &impl ConnectionTrait,
    id: i32,
    input: NewTag,
) -> Result<Option<Snapshot>, MutationError> {
    if !tag::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check tag correction target")?
    {
        return Ok(None);
    }

    input.validate(id)?;
    mutation::validate_references(db, &input).await?;
    Ok(Some(input.into()))
}

#[infra_db::observe("tag.correction.lock")]
async fn lock(
    tx: &DatabaseTransaction,
    id: i32,
) -> Result<bool, DatabaseError> {
    let locked = tag::Entity::find_by_id(id)
        .lock(LockType::NoKeyUpdate)
        .one(tx)
        .await?;
    Ok(locked.is_some())
}

async fn apply_alternative_names(
    tx: &DatabaseTransaction,
    id: i32,
    proposed: &[String],
) -> Result<(), DatabaseFailure> {
    let OrderedRowChanges {
        removed,
        moved,
        added,
    } = OrderedRowChanges::between(
        load_alternative_names(tx, id).await?,
        proposed,
    )?;
    let (moved_ids, positions): (Vec<_>, Vec<_>) =
        moved.into_iter().map(|row| (row.id, row.position)).unzip();
    let (new_positions, names): (Vec<_>, Vec<_>) = added
        .into_iter()
        .map(|row| (row.position, row.name.to_owned()))
        .unzip();
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM tag_alternative_name
            WHERE tag_id = $1 AND id = ANY($2::int[])
        ), moved AS (
            UPDATE tag_alternative_name AS n SET position = target.pos
            FROM unnest($3::int[], $4::int[]) AS target(id, pos)
            WHERE n.tag_id = $1 AND n.id = target.id
        )
        INSERT INTO tag_alternative_name (tag_id, position, name, is_origin_language)
        SELECT $1, pos, name, false
        FROM unnest($5::int[], $6::text[]) AS added(pos, name)",
        [id.into(), removed.into(), moved_ids.into(), positions.into(), new_positions.into(), names.into()],
    ))
    .await?;
    Ok(())
}

async fn apply_relations(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: &[NewTagRelation],
    proposed: &[NewTagRelation],
) -> Result<(), DatabaseFailure> {
    let diff = ListDiff::by_key(baseline, proposed, |relation| {
        relation.related_tag_id
    });
    let mut added = Vec::new();
    for edit in diff.changed {
        let NewTagRelation {
            related_tag_id,
            r#type,
        } = proposed[edit.new_index];
        let Some(old_index) = edit.old_index else {
            added.push(tag_relation::ActiveModel {
                tag_id: Set(id),
                related_tag_id: Set(related_tag_id),
                position: Set(i32::try_from(edit.new_index)?),
                r#type: Set(r#type),
            });
            continue;
        };

        let mut relation = tag_relation::ActiveModel {
            tag_id: Unchanged(id),
            related_tag_id: Unchanged(related_tag_id),
            position: NotSet,
            r#type: NotSet,
        };
        if old_index != edit.new_index {
            relation.position = Set(i32::try_from(edit.new_index)?);
        }
        if baseline[old_index].r#type != r#type {
            relation.r#type = Set(r#type);
        }
        relation.update(tx).await?;
    }

    let no_additions = added.is_empty();
    let mut insert = tag_relation::Entity::insert_many(added);
    if !diff.removed.is_empty() {
        let ids = diff
            .removed
            .into_iter()
            .map(|relation| relation.related_tag_id);
        let delete = tag_relation::Entity::delete_many()
            .filter(tag_relation::Column::TagId.eq(id))
            .filter(tag_relation::Column::RelatedTagId.is_in(ids));
        if no_additions {
            delete.exec(tx).await?;
            return Ok(());
        }
        let mut removed = CommonTableExpression::new();
        removed
            .table_name(Alias::new("removed"))
            .query(delete.into_query());
        insert.query().with_cte(removed);
    }
    insert
        .on_empty_do_nothing()
        .exec_without_returning(tx)
        .await?;
    Ok(())
}

#[infra_db::observe("tag.correction.write")]
async fn write_changes(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: Snapshot,
    proposed: Snapshot,
) -> Result<(), DatabaseError> {
    let mut tag = tag::ActiveModel {
        id: Unchanged(id),
        ..Default::default()
    };
    if baseline.name != proposed.name {
        tag.name = Set(proposed.name);
    }
    if baseline.r#type != proposed.r#type {
        tag.r#type = Set(proposed.r#type);
    }
    if baseline.short_description != proposed.short_description {
        tag.short_description = Set(proposed.short_description);
    }
    if baseline.description != proposed.description {
        tag.description = Set(proposed.description);
    }
    if tag.is_changed() {
        tag.update(tx).await?;
    }

    if baseline.alternative_names != proposed.alternative_names {
        apply_alternative_names(tx, id, &proposed.alternative_names).await?;
    }

    apply_relations(tx, id, &baseline.relations, &proposed.relations).await?;

    Ok(())
}

pub async fn apply(
    tx: &DatabaseTransaction,
    SubmittedChanges {
        entity_id: id,
        baseline_snapshot,
        proposed_snapshot,
    }: SubmittedChanges,
) -> Result<ApplyOutcome, BoxedError> {
    infra_db::trace("tag.correction.apply", async {
        let (baseline, proposed) = decode_snapshots::<Snapshot>(
            &baseline_snapshot,
            proposed_snapshot,
        )?;

        if !lock(tx, id).await? {
            return Ok(ApplyOutcome::NotFound);
        }

        let Some(current) = Snapshot::load(tx, id).await? else {
            return Ok(ApplyOutcome::NotFound);
        };
        if !matches_baseline(current, &baseline_snapshot)? {
            return Ok(ApplyOutcome::Outdated);
        }

        write_changes(tx, id, baseline, proposed).await?;
        Ok(ApplyOutcome::Applied)
    })
    .await
}
