use domain::url::HttpUrl;
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, Statement};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &'static str {
        "m20261215_000000_normalize_links"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "LOCK TABLE public.artist_link, public.event_link, public.label_link,
                        public.release_link, public.song_link
             IN SHARE ROW EXCLUSIVE MODE",
        )
        .await?;

        for entity in ["artist", "event", "label", "release", "song"] {
            normalize_links(db, entity).await?;
        }

        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Err(DbErr::Migration(
            "URL normalization cannot restore the original spelling of merged links".into(),
        ))
    }
}

async fn normalize_links(
    db: &impl ConnectionTrait,
    entity: &str,
) -> Result<(), DbErr> {
    let backend = db.get_database_backend();
    let table = Alias::new(format!("{entity}_link"));
    let owner = format!("{entity}_id");
    let id = Alias::new("id");
    let mut cursor = None::<i32>;

    // Prefer an existing canonical row. Otherwise the first spelling keeps its ID.
    let merge = format!(
        "MERGE INTO public.{entity}_link AS target
         USING (
             SELECT EXISTS (
                 SELECT FROM public.{entity}_link WHERE {owner} = $2 AND url = $3
             ) AS duplicate
         ) AS source
         ON target.id = $1
         WHEN MATCHED AND source.duplicate THEN DELETE
         WHEN MATCHED THEN UPDATE SET url = $3"
    );

    loop {
        let mut query = Query::select();
        query
            .columns([id.clone(), Alias::new(&owner), Alias::new("url")])
            .from((Alias::new("public"), table.clone()))
            .and_where_option(cursor.map(|last| Expr::col(id.clone()).gt(last)))
            .order_by(id.clone(), Order::Asc)
            .limit(1024);

        let rows = db.query_all(backend.build(&query)).await?;
        if rows.is_empty() {
            return Ok(());
        }

        for row in rows {
            let row_id = row.try_get::<i32>("", "id")?;
            cursor = Some(row_id);

            let raw: String = row.try_get("", "url")?;
            let Ok(link) = raw.parse::<HttpUrl>() else {
                continue;
            };
            if link.as_ref() == raw {
                continue;
            }

            let owner_id: i32 = row.try_get("", &owner)?;
            db.execute(Statement::from_sql_and_values(
                backend,
                &merge,
                [row_id.into(), owner_id.into(), String::from(link).into()],
            ))
            .await?;
        }
    }
}
