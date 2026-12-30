use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::value::LocalizedName;
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::date::{DatePrecision, DateRange, DateWithPrecision};
use domain::text::SearchTerms;
use entity::{label, label_alternative_name, label_founder, label_link};
use infra_db::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};
use infra_db::{DatabaseTransaction, search_key};
use infra_error::BoxedError;
pub use label_core::Snapshot;
use sea_orm::ActiveValue::{Set, Unchanged};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
};
use sea_query::LockType;

use crate::mutation::{
    SEARCH_TERMS, apply_founders, apply_links, apply_localized_names,
};

#[infra_db::observe("label.correction.snapshot")]
pub async fn load(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Option<Snapshot>, DatabaseError> {
    let Some(label) = label::Entity::find_by_id(id).one(db).await? else {
        return Ok(None);
    };

    let founders = label_founder::Entity::find()
        .filter(label_founder::Column::LabelId.eq(id))
        .order_by_asc(label_founder::Column::Position)
        .all(db)
        .await?;

    let alternative_names = label_alternative_name::Entity::find()
        .filter(label_alternative_name::Column::LabelId.eq(id))
        .order_by_asc(label_alternative_name::Column::Position)
        .order_by_asc(label_alternative_name::Column::Id)
        .all(db)
        .await?;

    let links = label_link::Entity::find()
        .filter(label_link::Column::LabelId.eq(id))
        .order_by_asc(label_link::Column::Position)
        .all(db)
        .await?;

    let founders = founders.into_iter().map(|row| row.artist_id).collect();

    let mut localized_names = Vec::new();
    let mut search_terms = Vec::new();
    for row in alternative_names {
        if let Some(language_id) = row.language_id {
            warn_invalid_ident("label", id, "localized_names", &row.name);
            localized_names.push(LocalizedName {
                language_id,
                name: row.name,
            });
        } else {
            search_terms.push(row.name);
        }
    }

    warn_invalid_ident("label", id, "name", &label.name);
    let links = links
        .into_iter()
        .enumerate()
        .map(|(index, link)| {
            warn_invalid_link("label", id, index, &link.url);
            link.url
        })
        .collect();

    let dates = DateRange {
        start: DateWithPrecision::from_option(
            label.founded_date,
            label.founded_date_precision,
        ),
        end: DateWithPrecision::from_option(
            label.dissolved_date,
            label.dissolved_date_precision,
        ),
    };

    Ok(Some(
        Snapshot::builder()
            .name(label.name)
            .dates(dates)
            .founders(founders)
            .localized_names(localized_names.into())
            .search_terms(
                SearchTerms::try_from(search_terms)
                    .map_err(DatabaseFailure::internal)?,
            )
            .links(links)
            .build(),
    ))
}

pub async fn target_exists(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<bool, DatabaseError> {
    label::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check label correction target")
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
    if baseline.name() != proposed.name() {
        label.name = Set(proposed.name().to_owned());
        label.search_key = Set(search_key(proposed.name())?);
    }
    if baseline.dates() != proposed.dates() {
        let DateRange { start, end } = proposed.dates();
        label.founded_date = Set(start.map(|date| date.value));
        label.founded_date_precision =
            Set(start.map_or(DatePrecision::Day, |date| date.precision));
        label.dissolved_date = Set(end.map(|date| date.value));
        label.dissolved_date_precision =
            Set(end.map_or(DatePrecision::Day, |date| date.precision));
    }
    if label.is_changed() {
        label.update(tx).await?;
    }

    apply_founders(tx, id, baseline.founders(), proposed.founders()).await?;
    apply_localized_names(
        tx,
        id,
        baseline
            .localized_names()
            .diff(proposed.localized_names())
            .collect(),
    )
    .await?;
    SEARCH_TERMS
        .apply(tx, id, baseline.search_terms(), proposed.search_terms())
        .await?;
    apply_links(tx, id, baseline.links(), proposed.links()).await?;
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

        let Some(current) = load(tx, id).await? else {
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
