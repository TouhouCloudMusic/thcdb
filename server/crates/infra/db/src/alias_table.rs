use sea_orm::{ColumnTrait, ConnectionTrait, DbBackend, EntityName, Statement};
use sea_query::{CommonTableExpression, Expr, OnConflict, Query};

use crate::error::DatabaseFailure;
use crate::search_key;

pub struct AliasTable<C: ColumnTrait> {
    pub owner: C,
    pub position: C,
    pub text: C,
    pub search_key: C,
}

impl<C: ColumnTrait> AliasTable<C> {
    pub async fn apply(
        self,
        db: &impl ConnectionTrait,
        owner_id: i32,
        before: &[String],
        after: &[String],
    ) -> Result<(), DatabaseFailure> {
        if let Some(statement) =
            self.changes(db.get_database_backend(), owner_id, before, after)?
        {
            db.execute(statement).await?;
        }
        Ok(())
    }

    fn changes(
        self,
        backend: DbBackend,
        owner_id: i32,
        before: &[String],
        after: &[String],
    ) -> Result<Option<Statement>, DatabaseFailure> {
        let mut changed = after
            .iter()
            .enumerate()
            .filter(|(index, value)| before.get(*index) != Some(*value))
            .peekable();
        let delete = if before.len() > after.len() {
            Some(
                Query::delete()
                    .from_table(C::EntityName::default().table_ref())
                    .and_where(Expr::col(self.owner).eq(owner_id))
                    .and_where(
                        Expr::col(self.position)
                            .gte(i32::try_from(after.len())?),
                    )
                    .to_owned(),
            )
        } else {
            None
        };

        let statement = if changed.peek().is_none() {
            let Some(delete) = delete else {
                return Ok(None);
            };
            backend.build(&delete)
        } else {
            let mut insert = Query::insert();
            insert
                .into_table(C::EntityName::default().table_ref())
                .columns([
                    self.owner,
                    self.position,
                    self.text,
                    self.search_key,
                ])
                .on_conflict(
                    OnConflict::columns([self.owner, self.position])
                        .update_columns([self.text, self.search_key])
                        .to_owned(),
                );
            for (index, value) in changed {
                insert.values_panic([
                    owner_id.into(),
                    i32::try_from(index)?.into(),
                    value.as_str().into(),
                    search_key(value)?.into(),
                ]);
            }
            if let Some(delete) = delete {
                let mut removed = CommonTableExpression::new();
                removed.table_name("removed").query(delete);
                insert.with_cte(removed);
            }
            backend.build(&insert)
        };
        Ok(Some(statement))
    }
}
