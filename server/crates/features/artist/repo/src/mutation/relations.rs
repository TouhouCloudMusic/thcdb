use catalog_model::value::LocalizedName;
use infra_db::error::DatabaseFailure;
use infra_db::{PositionColumns, search_key};
use sea_orm::{ConnectionTrait, DbErr, Statement};

pub(crate) async fn apply_link_changes(
    db: &impl ConnectionTrait,
    artist_id: i32,
    before: &[String],
    after: &[String],
) -> Result<(), DatabaseFailure> {
    let Some(columns) = PositionColumns::between(before, after)? else {
        return Ok(());
    };
    db.execute(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH removed AS (
            DELETE FROM artist_link WHERE artist_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO artist_link (artist_id, url, position)
        SELECT $1, url, position FROM unnest($3::text[], $4::int[]) AS links(url, position)
        ON CONFLICT (artist_id, url) DO UPDATE SET position = EXCLUDED.position",
        [artist_id.into(), columns.removed.into(), columns.values.into(), columns.positions.into()],
    )).await?;
    Ok(())
}

pub(crate) async fn apply_localized_name_changes<'a>(
    db: &impl ConnectionTrait,
    artist_id: i32,
    removed: Vec<&LocalizedName>,
    added: impl IntoIterator<Item = (i32, &'a str)> + Send,
) -> Result<(), DbErr> {
    let (removed_languages, removed_names): (Vec<_>, Vec<_>) = removed
        .into_iter()
        .map(|row| (row.language_id, row.name.clone()))
        .unzip();
    let (languages, names): (Vec<_>, Vec<_>) = added
        .into_iter()
        .map(|(language_id, name)| (language_id, name.to_owned()))
        .unzip();

    if removed_names.is_empty() && names.is_empty() {
        return Ok(());
    }

    let keys = names
        .iter()
        .map(|name| search_key(name))
        .collect::<Result<Vec<_>, _>>()?;
    db.execute(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH removed AS (
            DELETE FROM artist_alternative_name AS n
            USING unnest($2::int[], $3::text[]) AS old(language_id, name)
            WHERE n.artist_id = $1 AND n.language_id = old.language_id AND n.name = old.name
        )
        INSERT INTO artist_alternative_name (artist_id, language_id, name, search_key)
        SELECT $1, language_id, name, search_key
        FROM unnest($4::int[], $5::text[], $6::text[]) AS names(language_id, name, search_key)",
        [artist_id.into(), removed_languages.into(), removed_names.into(), languages.into(), names.into(), keys.into()],
    )).await?;
    Ok(())
}
