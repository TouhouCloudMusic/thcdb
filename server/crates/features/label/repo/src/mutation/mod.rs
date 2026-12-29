use catalog_model::value::LocalizedName;
use domain::date::DateRange;
use domain::validation::ValidationError;
use entity::{artist, label, label_localized_name, language};
use infra_db::error::{DatabaseError, DatabaseFailure, MutationError};
use infra_db::query::references_exist;
use infra_db::{DatabaseTransaction, PositionColumns};
pub use label_core::NewLabel;
use label_core::Snapshot;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, DbErr, EntityTrait, IntoActiveValue,
    Statement,
};

pub(crate) async fn apply_founders(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[i32],
    after: &[i32],
) -> Result<(), DatabaseFailure> {
    let Some(columns) = PositionColumns::between(before, after)? else {
        return Ok(());
    };
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM label_founder
            WHERE label_id = $1 AND artist_id = ANY($2::int[])
        )
        INSERT INTO label_founder (label_id, artist_id, position)
        SELECT $1, artist_id, pos FROM unnest($3::int[], $4::int[]) AS changed(artist_id, pos)
        ON CONFLICT (label_id, artist_id) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), columns.removed.into(), columns.values.into(), columns.positions.into()],
    ))
    .await?;
    Ok(())
}

pub(crate) async fn apply_links(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[String],
    after: &[String],
) -> Result<(), DatabaseFailure> {
    let Some(columns) = PositionColumns::between(before, after)? else {
        return Ok(());
    };
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM label_link
            WHERE label_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO label_link (label_id, url, position)
        SELECT $1, url, pos FROM unnest($3::text[], $4::int[]) AS changed(url, pos)
        ON CONFLICT (label_id, url) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), columns.removed.into(), columns.values.into(), columns.positions.into()],
    ))
    .await?;
    Ok(())
}

pub async fn validate_references(
    db: &impl ConnectionTrait,
    snapshot: &Snapshot,
) -> Result<(), MutationError> {
    infra_db::trace("label.correction.validate_references", async {
        let founders = snapshot.founders().iter().copied();
        if !references_exist(db, artist::Column::Id, founders).await? {
            return Err(ValidationError::new(
                "founders references an artist that does not exist",
            )
            .into());
        }

        let languages = snapshot
            .localized_names()
            .iter()
            .map(|name| name.language_id);
        if !references_exist(db, language::Column::Id, languages).await? {
            return Err(ValidationError::new(
                "localized_names references a language that does not exist",
            )
            .into());
        }
        Ok(())
    })
    .await
}

pub async fn create(
    tx: &DatabaseTransaction,
    data: NewLabel,
) -> Result<i32, MutationError> {
    infra_db::trace("label.create", async {
        let snapshot = data.try_into()?;
        validate_references(tx, &snapshot).await?;
        Ok(save_label_and_link_relations(&snapshot, tx).await?.id)
    })
    .await
}

#[infra_db::observe("label.insert_with_relations")]
async fn save_label_and_link_relations(
    data: &Snapshot,
    conn: &DatabaseTransaction,
) -> Result<label::Model, DatabaseError> {
    let DateRange { start, end } = data.dates();
    let label = label::ActiveModel {
        id: NotSet,
        name: Set(data.name().to_owned()),
        founded_date: Set(start.map(|date| date.value)),
        founded_date_precision: start
            .map(|date| date.precision)
            .into_active_value(),
        dissolved_date: Set(end.map(|date| date.value)),
        dissolved_date_precision: end
            .map(|date| date.precision)
            .into_active_value(),
    }
    .insert(conn)
    .await?;

    apply_founders(conn, label.id, &[], data.founders()).await?;
    create_localized_names(label.id, data.localized_names(), conn).await?;
    apply_links(conn, label.id, &[], data.links()).await?;

    Ok(label)
}

async fn create_localized_names(
    label_id: i32,
    names: &[LocalizedName],
    conn: &impl ConnectionTrait,
) -> Result<(), DbErr> {
    if names.is_empty() {
        return Ok(());
    }

    let models = names.iter().map(|name| label_localized_name::ActiveModel {
        label_id: Set(label_id),
        language_id: Set(name.language_id),
        name: Set(name.name.clone()),
    });

    label_localized_name::Entity::insert_many(models)
        .exec(conn)
        .await?;

    Ok(())
}
