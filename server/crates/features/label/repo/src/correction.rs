use std::collections::HashSet;

use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::snapshot::LocalizedName;
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::date::{DatePrecision, DateWithPrecision};
use entity::{label, label_founder, label_link, label_localized_name};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt, MutationError};
use infra_error::BoxedError;
use sea_orm::ActiveValue::{Set, Unchanged};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Statement,
};
use sea_query::LockType;
use serde::{Deserialize, Serialize};
use sorted_vec::{Changes, SortedVec};

use crate::mutation::{self, NewLabel, apply_founders, apply_links};

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    name: String,
    founded_date: Option<DateWithPrecision>,
    dissolved_date: Option<DateWithPrecision>,
    founders: Vec<i32>,
    localized_names: SortedVec<LocalizedName>,
    links: Vec<String>,
}

impl Snapshot {
    pub fn founder_ids(&self) -> HashSet<i32> {
        self.founders.iter().copied().collect()
    }

    pub fn language_ids(&self) -> HashSet<i32> {
        self.localized_names
            .iter()
            .map(|name| name.language_id)
            .collect()
    }

    #[infra_db::observe("label.correction.snapshot")]
    pub async fn load(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        let Some(label) = label::Entity::find_by_id(id).one(db).await? else {
            return Ok(None);
        };

        let founders = label_founder::Entity::find()
            .filter(label_founder::Column::LabelId.eq(id))
            .order_by_asc(label_founder::Column::Position)
            .all(db)
            .await?;

        let localized_names = label_localized_name::Entity::find()
            .filter(label_localized_name::Column::LabelId.eq(id))
            .all(db)
            .await?;

        let links = label_link::Entity::find()
            .filter(label_link::Column::LabelId.eq(id))
            .order_by_asc(label_link::Column::Position)
            .all(db)
            .await?;

        Ok(Some(Self::from_storage(
            label,
            founders,
            localized_names,
            links,
        )))
    }

    fn from_storage(
        label: label::Model,
        founders: Vec<label_founder::Model>,
        localized_names: Vec<label_localized_name::Model>,
        links: Vec<label_link::Model>,
    ) -> Self {
        let id = label.id;
        let founders = founders.into_iter().map(|row| row.artist_id).collect();

        let localized_names = localized_names
            .into_iter()
            .map(|row| {
                warn_invalid_ident("label", id, "localized_names", &row.name);
                LocalizedName {
                    language_id: row.language_id,
                    name: row.name,
                }
            })
            .collect();

        warn_invalid_ident("label", id, "name", &label.name);
        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("label", id, index, &link.url);
                link.url
            })
            .collect();

        Self {
            name: label.name,
            founded_date: DateWithPrecision::from_option(
                label.founded_date,
                label.founded_date_precision,
            ),
            dissolved_date: DateWithPrecision::from_option(
                label.dissolved_date,
                label.dissolved_date_precision,
            ),
            founders,
            localized_names,
            links,
        }
    }
}

impl From<NewLabel> for Snapshot {
    fn from(
        NewLabel {
            name,
            founded_date,
            dissolved_date,
            founders,
            localized_names,
            links,
        }: NewLabel,
    ) -> Self {
        Self {
            name: name.into(),
            founded_date,
            dissolved_date,
            founders: founders.unwrap_or_default(),
            localized_names: localized_names
                .unwrap_or_default()
                .into_iter()
                .map(LocalizedName::from)
                .collect(),
            links: links.unwrap_or_default().into(),
        }
    }
}

pub async fn proposal(
    db: &impl ConnectionTrait,
    id: i32,
    input: NewLabel,
) -> Result<Option<Snapshot>, MutationError> {
    if !label::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check label correction target")?
    {
        return Ok(None);
    }

    input.validate()?;
    mutation::validate_references(db, &input).await?;
    Ok(Some(input.into()))
}

#[infra_db::observe("label.correction.lock")]
async fn lock(
    tx: &DatabaseTransaction,
    id: i32,
) -> Result<bool, DatabaseError> {
    let locked = label::Entity::find_by_id(id)
        .lock(LockType::NoKeyUpdate)
        .one(tx)
        .await?;
    Ok(locked.is_some())
}

async fn apply_localized_names(
    tx: &DatabaseTransaction,
    id: i32,
    Changes { removed, added }: Changes<'_, LocalizedName>,
) -> Result<(), DbErr> {
    if removed.is_empty() && added.is_empty() {
        return Ok(());
    }

    let (removed_languages, removed_names): (Vec<_>, Vec<_>) = removed
        .into_iter()
        .map(|row| (row.language_id, row.name.clone()))
        .unzip();
    let (languages, names): (Vec<_>, Vec<_>) = added
        .into_iter()
        .map(|row| (row.language_id, row.name.clone()))
        .unzip();
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM label_localized_name AS n
            USING unnest($2::int[], $3::text[]) AS old(language_id, name)
            WHERE n.label_id = $1 AND n.language_id = old.language_id AND n.name = old.name
        )
        INSERT INTO label_localized_name (label_id, language_id, name)
        SELECT $1, language_id, name FROM unnest($4::int[], $5::text[]) AS added(language_id, name)",
        [id.into(), removed_languages.into(), removed_names.into(), languages.into(), names.into()],
    ))
    .await?;
    Ok(())
}

#[infra_db::observe("label.correction.write")]
async fn write_changes(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: Snapshot,
    proposed: Snapshot,
) -> Result<(), DatabaseError> {
    let mut label = label::ActiveModel {
        id: Unchanged(id),
        ..Default::default()
    };
    if baseline.name != proposed.name {
        label.name = Set(proposed.name);
    }
    if baseline.founded_date != proposed.founded_date {
        label.founded_date = Set(proposed.founded_date.map(|date| date.value));
        label.founded_date_precision = Set(proposed
            .founded_date
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if baseline.dissolved_date != proposed.dissolved_date {
        label.dissolved_date =
            Set(proposed.dissolved_date.map(|date| date.value));
        label.dissolved_date_precision = Set(proposed
            .dissolved_date
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if label.is_changed() {
        label.update(tx).await?;
    }

    apply_founders(tx, id, &baseline.founders, &proposed.founders).await?;
    apply_localized_names(
        tx,
        id,
        baseline
            .localized_names
            .diff(&proposed.localized_names)
            .collect(),
    )
    .await?;
    apply_links(tx, id, &baseline.links, &proposed.links).await?;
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
    infra_db::trace("label.correction.apply", async {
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
