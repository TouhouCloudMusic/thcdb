use catalog_model::input::NewLocalizedName;
use domain::validation::ValidationError;
use entity::{artist, label, label_localized_name, language};
use infra_db::error::{DatabaseError, DatabaseFailure, MutationError};
use infra_db::query::references_exist;
use infra_db::{DatabaseTransaction, ListDiff};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, DbErr, EntityTrait, IntoActiveValue,
    Statement,
};

mod model;

pub use model::NewLabel;

pub(crate) async fn apply_founders(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[i32],
    after: &[i32],
) -> Result<(), DatabaseFailure> {
    let diff = ListDiff::by_key(before, after, |&artist| artist);
    if diff.removed.is_empty() && diff.changed.is_empty() {
        return Ok(());
    }

    let removed: Vec<_> = diff.removed.into_iter().copied().collect();
    let (artists, positions) = diff
        .changed
        .into_iter()
        .map(|edit| Ok((after[edit.new_index], i32::try_from(edit.new_index)?)))
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM label_founder
            WHERE label_id = $1 AND artist_id = ANY($2::int[])
        )
        INSERT INTO label_founder (label_id, artist_id, position)
        SELECT $1, artist_id, pos FROM unnest($3::int[], $4::int[]) AS changed(artist_id, pos)
        ON CONFLICT (label_id, artist_id) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), removed.into(), artists.into(), positions.into()],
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
    let diff = ListDiff::by_key(before, after, String::as_str);
    if diff.removed.is_empty() && diff.changed.is_empty() {
        return Ok(());
    }

    let removed: Vec<_> = diff.removed.into_iter().cloned().collect();
    let (urls, positions) = diff
        .changed
        .into_iter()
        .map(|edit| {
            Ok((
                after[edit.new_index].clone(),
                i32::try_from(edit.new_index)?,
            ))
        })
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM label_link
            WHERE label_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO label_link (label_id, url, position)
        SELECT $1, url, pos FROM unnest($3::text[], $4::int[]) AS changed(url, pos)
        ON CONFLICT (label_id, url) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), removed.into(), urls.into(), positions.into()],
    ))
    .await?;
    Ok(())
}

pub(crate) async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewLabel,
) -> Result<(), MutationError> {
    infra_db::trace("label.correction.validate_references", async {
        let founders = input.founders.iter().flatten().copied();
        if !references_exist(db, artist::Column::Id, founders).await? {
            return Err(ValidationError::new(
                "founders references an artist that does not exist",
            )
            .into());
        }

        let languages = input
            .localized_names
            .iter()
            .flatten()
            .map(|row| row.language_id);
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
    data: &NewLabel,
) -> Result<i32, MutationError> {
    infra_db::trace("label.create", async {
        data.validate()?;
        validate_references(tx, data).await?;
        Ok(save_label_and_link_relations(data, tx).await?.id)
    })
    .await
}

#[infra_db::observe("label.insert_with_relations")]
async fn save_label_and_link_relations(
    data: &NewLabel,
    conn: &DatabaseTransaction,
) -> Result<label::Model, DatabaseError> {
    let label = label::ActiveModel::from(data).insert(conn).await?;

    apply_founders(
        conn,
        label.id,
        &[],
        data.founders.as_deref().unwrap_or_default(),
    )
    .await?;

    if let Some(names) = &data.localized_names {
        create_localized_names(label.id, names, conn).await?;
    }
    apply_links(
        conn,
        label.id,
        &[],
        data.links.as_deref().unwrap_or_default(),
    )
    .await?;

    Ok(label)
}

impl From<&NewLabel> for label::ActiveModel {
    fn from(data: &NewLabel) -> Self {
        Self {
            id: NotSet,
            name: data.name.to_string().into_active_value(),
            founded_date: data
                .founded_date
                .map(|d| d.value)
                .into_active_value(),
            founded_date_precision: data
                .founded_date
                .map(|d| d.precision)
                .into_active_value(),
            dissolved_date: data
                .dissolved_date
                .map(|d| d.value)
                .into_active_value(),
            dissolved_date_precision: data
                .dissolved_date
                .map(|d| d.precision)
                .into_active_value(),
        }
    }
}

async fn create_localized_names(
    label_id: i32,
    names: &[NewLocalizedName],
    conn: &impl ConnectionTrait,
) -> Result<(), DbErr> {
    if names.is_empty() {
        return Ok(());
    }

    let models = names.iter().map(|name| label_localized_name::ActiveModel {
        label_id: Set(label_id),
        language_id: Set(name.language_id),
        name: Set(name.name.to_string()),
    });

    label_localized_name::Entity::insert_many(models)
        .exec(conn)
        .await?;

    Ok(())
}
