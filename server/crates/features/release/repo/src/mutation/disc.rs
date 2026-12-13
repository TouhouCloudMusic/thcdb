use entity::release_disc;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;

use super::DiscInput;

/// Inserts new discs and returns all disc IDs in the order used by track disc indices.
pub(crate) async fn insert_missing_discs(
    release_id: i32,
    discs: &[DiscInput],
    db: &DatabaseTransaction,
) -> Result<Vec<i32>, DatabaseFailure> {
    let models = discs
        .iter()
        .enumerate()
        .filter(|(_, disc)| disc.id.is_none())
        .map(|(index, disc)| {
            Ok(release_disc::ActiveModel {
                id: NotSet,
                release_id: Set(release_id),
                position: Set(i32::try_from(index)?),
                name: Set(disc.name.clone()),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    let mut ids: Vec<_> = discs.iter().map(|disc| disc.id).collect();
    if !models.is_empty() {
        let inserted = release_disc::Entity::insert_many(models)
            .exec_with_returning_many(db)
            .await?;
        for row in inserted {
            let index = usize::try_from(row.position)
                .expect("inserted disc positions come from the input indices");
            ids[index] = Some(row.id);
        }
    }

    Ok(ids
        .into_iter()
        .map(|id| {
            id.expect(
                "each new disc should have a generated ID after insertion",
            )
        })
        .collect())
}
