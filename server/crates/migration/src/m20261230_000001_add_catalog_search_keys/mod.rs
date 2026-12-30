use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::Statement;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &'static str {
        "m20261230_000001_add_catalog_search_keys"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(include_str!("up.sql")).await?;
        for (table, column) in [
            ("artist", "name"),
            ("event", "name"),
            ("label", "name"),
            ("release", "title"),
            ("song", "title"),
            ("tag", "name"),
            ("artist_alternative_name", "name"),
            ("event_alternative_name", "name"),
            ("label_alternative_name", "name"),
            ("release_alternative_title", "title"),
            ("song_alternative_title", "title"),
            ("tag_alternative_name", "name"),
        ] {
            backfill(db, table, column).await?;
        }

        db.execute_unprepared(include_str!("constraints_and_indexes.sql")).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("down.sql"))
            .await?;
        Ok(())
    }
}

async fn backfill(
    db: &impl ConnectionTrait,
    table: &str,
    column: &str,
) -> Result<(), DbErr> {
    let backend = db.get_database_backend();
    let update = format!(
        r#"UPDATE "{table}" AS names SET search_key = keys.search_key
           FROM unnest($1::int[], $2::text[]) AS keys(id, search_key)
           WHERE names.id = keys.id"#,
    );

    let id = Alias::new("id");
    let mut cursor = None::<i32>;
    loop {
        let mut query = Query::select();
        query
            .columns([id.clone(), Alias::new(column)])
            .from(Alias::new(table))
            .order_by(id.clone(), Order::Asc)
            .limit(1000);
        if let Some(last_id) = cursor {
            query.and_where(Expr::col(id.clone()).gt(last_id));
        }

        let rows = db.query_all(backend.build(&query)).await?;
        if rows.is_empty() {
            return Ok(());
        }

        let mut ids = Vec::with_capacity(rows.len());
        let mut keys = Vec::with_capacity(rows.len());
        for row in rows {
            ids.push(row.try_get::<i32>("", "id")?);
            let text = row.try_get::<String>("", column)?;
            keys.push(search_key::normalize(&text).map_err(|error| {
                DbErr::Custom(format!("normalize {table}.{column}: {error}"))
            })?);
        }
        cursor = ids.last().copied();

        db.execute(Statement::from_sql_and_values(
            backend,
            &update,
            [ids.into(), keys.into()],
        ))
        .await?;
    }
}
