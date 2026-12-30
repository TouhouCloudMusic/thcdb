use catalog_model::value::{ArtistCredit, LocalizedTitle};
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::text::SearchTerms;
use entity::{
    song, song_alternative_title, song_artist, song_credit, song_language,
    song_link, song_relation,
};
use infra_db::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};
use infra_db::query::lock_rows;
use infra_db::{DatabaseTransaction, PositionColumns, search_key};
use infra_error::BoxedError;
use itertools::Itertools;
use list_diff::ListDiff;
use sea_orm::ActiveValue::Set;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr,
    EntityTrait, IntoActiveModel, QueryFilter, QueryOrder, QueryTrait,
    Statement,
};
use sea_query::{Alias, CaseStatement, CommonTableExpression, OnConflict};
pub use song_core::{EditData, Snapshot};
use song_core::{
    NewSongCredit, Relation, RelationChanges, RelationKey,
    SongRelationDirection,
};
use sorted_vec::Changes;

use crate::mutation::{SEARCH_TERMS, credit_row, insert_relations};
use crate::read::SongText;

const fn relation_key(row: &song_relation::Model) -> RelationKey {
    RelationKey {
        source_id: row.source_id,
        derived_id: row.derived_id,
        relation_type: row.relation_type,
    }
}

async fn load_relation_rows(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Vec<song_relation::Model>, DbErr> {
    use song_relation::{Column, Entity};

    Entity::find()
        .filter(Column::SourceId.eq(id).or(Column::DerivedId.eq(id)))
        .all(db)
        .await
}

pub(super) async fn load_relations(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Vec<Relation>, DbErr> {
    let mut rows = load_relation_rows(db, id).await?;
    rows.sort_unstable_by_key(|row| {
        let direction = relation_key(row).direction(id);
        let position = match direction {
            SongRelationDirection::Derived => row.source_position,
            SongRelationDirection::Source => row.derived_position,
        };

        (direction.group_order(), position)
    });

    Ok(rows
        .into_iter()
        .map(|row| Relation {
            key: relation_key(&row),
            description: row.description,
        })
        .collect())
}

async fn load_with_relations(
    db: &impl ConnectionTrait,
    song: song::Model,
) -> Result<Snapshot, DatabaseFailure> {
    let id = song.id;
    let (artists, credits, languages, alternative_titles, links, relations) =
        tokio::try_join!(
            song_artist::Entity::find()
                .filter(song_artist::Column::SongId.eq(id))
                .order_by_asc(song_artist::Column::Position)
                .all(db),
            song_credit::Entity::find()
                .filter(song_credit::Column::SongId.eq(id))
                .order_by_asc(song_credit::Column::Position)
                .all(db),
            song_language::Entity::find()
                .filter(song_language::Column::SongId.eq(id))
                .all(db),
            song_alternative_title::Entity::find()
                .filter(song_alternative_title::Column::SongId.eq(id))
                .order_by_asc(song_alternative_title::Column::Position)
                .order_by_asc(song_alternative_title::Column::Id)
                .all(db),
            song_link::Entity::find()
                .filter(song_link::Column::SongId.eq(id))
                .order_by_asc(song_link::Column::Position)
                .all(db),
            load_relations(db, id),
        )
        .db_context("load formal song associations")?;

    let SongText {
        song,
        localized_titles,
        search_terms,
        links,
    } = SongText::from_storage(song, alternative_titles, links);

    let artists = artists
        .into_iter()
        .map(|row| {
            ArtistCredit::from_storage(
                row.artist_id,
                row.credit_name,
                row.join_phrase,
            )
        })
        .collect();

    let credits = credits
        .into_iter()
        .map(|row| NewSongCredit {
            artist_id: row.artist_id,
            role_id: row.role_id,
        })
        .collect();

    let languages = languages.into_iter().map(|row| row.language_id).collect();

    Ok(Snapshot::builder()
        .title(song.title)
        .artists(artists)
        .credits(credits)
        .languages(languages)
        .localized_titles(localized_titles.into_iter().collect())
        .search_terms(
            SearchTerms::try_from(search_terms)
                .map_err(DatabaseFailure::internal)?,
        )
        .links(links)
        .relations(relations)
        .build())
}

#[infra_db::observe("song.correction_snapshot")]
pub async fn load(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Option<Snapshot>, DatabaseError> {
    let Some(song) = song::Entity::find_by_id(id)
        .one(db)
        .await
        .db_context("load formal song")?
    else {
        return Ok(None);
    };

    load_with_relations(db, song).await.map(Some)
}

async fn apply_artists(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: &[ArtistCredit],
    proposed: &[ArtistCredit],
) -> Result<(), DatabaseFailure> {
    use song_artist::{Column, Entity};

    let diff = ListDiff::by_key(baseline, proposed, |credit| credit.artist_id);
    let rows = diff
        .changed()
        .map(|edit| {
            let credit = edit.value;
            Ok(song_artist::ActiveModel {
                song_id: Set(id),
                artist_id: Set(credit.artist_id),
                position: Set(i32::try_from(edit.position)?),
                credit_name: Set(credit.credit_name.clone()),
                join_phrase: Set(credit.join_phrase.clone()),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    let no_upserts = rows.is_empty();
    let mut insert = Entity::insert_many(rows).on_conflict(
        OnConflict::columns([Column::SongId, Column::ArtistId])
            .update_columns([
                Column::Position,
                Column::CreditName,
                Column::JoinPhrase,
            ])
            .to_owned(),
    );

    let removed = diff.removed();
    if removed.len() > 0 {
        let ids = removed.map(|credit| credit.artist_id);
        let delete = Entity::delete_many()
            .filter(Column::SongId.eq(id))
            .filter(Column::ArtistId.is_in(ids));

        if no_upserts {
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

async fn apply_credits(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: &[NewSongCredit],
    proposed: &[NewSongCredit],
) -> Result<(), DatabaseFailure> {
    use song_credit::{Column, Entity};

    let credit_filter = |credit: &NewSongCredit| {
        let role = credit.role_id.map_or_else(
            || Column::RoleId.is_null(),
            |role_id| Column::RoleId.eq(role_id),
        );

        Condition::all()
            .add(Column::ArtistId.eq(credit.artist_id))
            .add(role)
    };

    let diff = ListDiff::by_key(baseline, proposed, |credit| {
        (credit.artist_id, credit.role_id)
    });

    let mut added = Vec::new();
    let mut moved = Condition::any();
    let mut positions = CaseStatement::new();
    for edit in diff.changed() {
        let credit = edit.value;
        if edit.previous.is_some() {
            let filter = credit_filter(credit);
            moved = moved.add(filter.clone());
            positions = positions.case(filter, i32::try_from(edit.position)?);
        } else {
            added.push(credit_row(id, edit.position, credit)?);
        }
    }

    if !moved.is_empty() {
        Entity::update_many()
            .filter(Column::SongId.eq(id))
            .filter(moved)
            .col_expr(Column::Position, positions.into())
            .exec(tx)
            .await?;
    }

    let no_additions = added.is_empty();
    let mut insert = Entity::insert_many(added);

    let removed = diff.removed();
    if removed.len() > 0 {
        let credits = removed
            .map(credit_filter)
            .fold(Condition::any(), Condition::add);

        let delete = Entity::delete_many()
            .filter(Column::SongId.eq(id))
            .filter(credits);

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

async fn apply_languages(
    tx: &DatabaseTransaction,
    id: i32,
    Changes { removed, added }: Changes<'_, i32>,
) -> Result<(), DbErr> {
    if removed.is_empty() && added.is_empty() {
        return Ok(());
    }

    let removed = removed.into_iter().copied().collect_vec();
    let added = added.into_iter().copied().collect_vec();

    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM song_language
            WHERE song_id = $1 AND language_id = ANY($2::int[])
        )
        INSERT INTO song_language (song_id, language_id)
        SELECT $1, language_id FROM unnest($3::int[]) AS added(language_id)",
        [id.into(), removed.into(), added.into()],
    ))
    .await?;

    Ok(())
}

async fn apply_localized_titles(
    tx: &DatabaseTransaction,
    id: i32,
    Changes { removed, added }: Changes<'_, LocalizedTitle>,
) -> Result<(), DbErr> {
    if removed.is_empty() && added.is_empty() {
        return Ok(());
    }

    let (removed_languages, removed_titles): (Vec<_>, Vec<_>) = removed
        .into_iter()
        .map(|row| (row.language_id, row.title.clone()))
        .unzip();
    let search_keys = added
        .iter()
        .map(|row| search_key(&row.title))
        .collect::<Result<Vec<_>, _>>()?;
    let (languages, titles): (Vec<_>, Vec<_>) = added
        .into_iter()
        .map(|row| (row.language_id, row.title.clone()))
        .unzip();

    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM song_alternative_title AS t
            USING unnest($2::int[], $3::text[]) AS old(language_id, title)
            WHERE t.song_id = $1 AND t.language_id = old.language_id AND t.title = old.title
        )
        INSERT INTO song_alternative_title (song_id, language_id, title, search_key)
        SELECT $1, language_id, title, search_key
        FROM unnest($4::int[], $5::text[], $6::text[]) AS added(language_id, title, search_key)",
        [
            id.into(),
            removed_languages.into(),
            removed_titles.into(),
            languages.into(),
            titles.into(),
            search_keys.into(),
        ],
    ))
    .await?;

    Ok(())
}

async fn apply_links(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: &[String],
    proposed: &[String],
) -> Result<(), DatabaseFailure> {
    let Some(columns) = PositionColumns::between(baseline, proposed)? else {
        return Ok(());
    };
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM song_link
            WHERE song_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO song_link (song_id, url, position)
        SELECT $1, url, pos FROM unnest($3::text[], $4::int[]) AS changed(url, pos)
        ON CONFLICT (song_id, url) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), columns.removed.into(), columns.values.into(), columns.positions.into()],
    ))
    .await?;

    Ok(())
}

async fn apply_relations(
    tx: &DatabaseTransaction,
    id: i32,
    relations: RelationChanges<'_>,
) -> Result<(), DatabaseFailure> {
    use song_relation::{Column, Entity};

    let mut removed = Vec::new();
    let mut updates = Vec::new();
    for row in load_relation_rows(tx, id).await? {
        let key = relation_key(&row);
        if relations.removed.contains(&key) {
            removed.push(row.id);
            continue;
        }

        let Some(update) = relations.updated.get(&key) else {
            continue;
        };

        let row_id = row.id;
        let mut changes = row.into_active_model();
        if let Some(index) = update.index {
            let current_position = match key.direction(id) {
                SongRelationDirection::Derived => &mut changes.source_position,
                SongRelationDirection::Source => &mut changes.derived_position,
            };
            // Removals from the opposite end can leave gaps in the stored positions.
            current_position.set_if_not_equals(i32::try_from(index)?);
        }

        if let Some(description) = update.description {
            changes.description = Set(description.to_owned());
        }

        if changes.is_changed() {
            updates.push((row_id, changes));
        }
    }

    if !removed.is_empty() {
        Entity::delete_many()
            .filter(Column::Id.is_in(removed))
            .exec(tx)
            .await?;
    }

    // Edits from either endpoint must lock shared rows in the same order.
    updates.sort_unstable_by_key(|(id, _)| *id);
    for (_, changes) in updates {
        changes.update(tx).await?;
    }

    for (direction, rows) in relations.additions {
        insert_relations(tx, id, direction, rows).await?;
    }

    Ok(())
}

struct LockedChanges<'a> {
    tx: &'a DatabaseTransaction,
    id: i32,
    baseline: &'a Snapshot,
    proposed: &'a Snapshot,
    relations: Option<RelationChanges<'a>>,
}

async fn prepare<'a>(
    tx: &'a DatabaseTransaction,
    id: i32,
    baseline: &'a Snapshot,
    proposed: &'a Snapshot,
) -> Result<Option<LockedChanges<'a>>, DatabaseError> {
    let relations = RelationChanges::between(
        id,
        baseline.relations(),
        proposed.relations(),
    );
    let endpoints = relations.iter().flat_map(RelationChanges::affected_songs);

    let locked =
        lock_rows(tx, song::Column::Id, std::iter::once(id).chain(endpoints))
            .await
            .db_context("lock songs affected by correction")?;

    if !locked.contains(&id) {
        return Ok(None);
    }

    Ok(Some(LockedChanges {
        tx,
        id,
        baseline,
        proposed,
        relations,
    }))
}

impl LockedChanges<'_> {
    #[infra_db::observe("song.apply_correction")]
    async fn apply(self) -> Result<(), DatabaseError> {
        let Self {
            tx,
            id,
            baseline,
            proposed,
            relations,
        } = self;

        if baseline.title() != proposed.title() {
            song::ActiveModel {
                id: Set(id),
                title: Set(proposed.title().to_owned()),
                search_key: Set(search_key(proposed.title())?),
            }
            .update(tx)
            .await
            .db_context("update song title")?;
        }

        apply_artists(tx, id, baseline.artists(), proposed.artists())
            .await
            .db_context("update song artists")?;

        apply_credits(tx, id, baseline.credits(), proposed.credits())
            .await
            .db_context("update song credits")?;

        apply_languages(
            tx,
            id,
            baseline.languages().diff(proposed.languages()).collect(),
        )
        .await
        .db_context("update song languages")?;

        apply_localized_titles(
            tx,
            id,
            baseline
                .localized_titles()
                .diff(proposed.localized_titles())
                .collect(),
        )
        .await
        .db_context("update song localized titles")?;

        SEARCH_TERMS
            .apply(tx, id, baseline.search_terms(), proposed.search_terms())
            .await?;

        apply_links(tx, id, baseline.links(), proposed.links())
            .await
            .db_context("update song links")?;

        if let Some(relations) = relations {
            apply_relations(tx, id, relations)
                .await
                .db_context("update song relations")?;
        }

        Ok(())
    }
}

pub async fn apply(
    tx: &DatabaseTransaction,
    SubmittedChanges {
        entity_id: id,
        baseline_snapshot,
        proposed_snapshot,
    }: SubmittedChanges,
) -> Result<ApplyOutcome, BoxedError> {
    let (baseline, proposed) =
        decode_snapshots::<Snapshot>(&baseline_snapshot, proposed_snapshot)?;

    let Some(locked) = prepare(tx, id, &baseline, &proposed).await? else {
        return Ok(ApplyOutcome::NotFound);
    };

    let Some(current) = load(tx, id).await? else {
        return Ok(ApplyOutcome::NotFound);
    };

    if !matches_baseline(current, &baseline_snapshot)? {
        return Ok(ApplyOutcome::Outdated);
    }

    locked.apply().await?;

    Ok(ApplyOutcome::Applied)
}
