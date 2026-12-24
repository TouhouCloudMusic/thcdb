use std::collections::{BTreeMap, BTreeSet, HashSet};

use catalog_model::snapshot::{ArtistCredit, LocalizedName, LocalizedTitle};
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use entity::enums::SongRelationType;
use entity::{
    song, song_artist, song_credit, song_language, song_link,
    song_localized_title, song_relation,
};
use infra_db::error::{
    DatabaseError, DatabaseFailure, DatabaseResultExt, MutationError,
};
use infra_db::query::lock_rows;
use infra_db::{DatabaseTransaction, ListDiff};
use infra_error::BoxedError;
use itertools::Itertools;
use sea_orm::ActiveValue::Set;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr,
    EntityTrait, IntoActiveModel, PaginatorTrait, QueryFilter, QueryOrder,
    QueryTrait, Statement,
};
use sea_query::{Alias, CaseStatement, CommonTableExpression, OnConflict};
use serde::{Deserialize, Serialize};
use sorted_vec::{Changes, SortedSet, SortedVec};

use crate::mutation::{
    self, NewSong, NewSongCredit, NewSongRelation, RelationRow,
    SongRelationDirection, credit_row, insert_relations,
};
use crate::read::SongText;

#[derive(
    Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize,
)]
pub struct RelationKey {
    pub source_id: i32,
    pub derived_id: i32,
    pub relation_type: SongRelationType,
}

impl RelationKey {
    const fn new(id: i32, relation: &NewSongRelation) -> Self {
        let (source_id, derived_id) = match relation.direction {
            SongRelationDirection::Source => (id, relation.related_song_id),
            SongRelationDirection::Derived => (relation.related_song_id, id),
        };

        Self {
            source_id,
            derived_id,
            relation_type: relation.relation_type,
        }
    }

    const fn direction(self, id: i32) -> SongRelationDirection {
        if self.source_id == id {
            SongRelationDirection::Source
        } else {
            SongRelationDirection::Derived
        }
    }

    const fn relative_to(
        self,
        id: i32,
    ) -> Option<(SongRelationDirection, i32)> {
        match (self.source_id == id, self.derived_id == id) {
            (true, false) => {
                Some((SongRelationDirection::Source, self.derived_id))
            }
            (false, true) => {
                Some((SongRelationDirection::Derived, self.source_id))
            }
            _ => None,
        }
    }

    const fn endpoints(&self) -> [i32; 2] {
        [self.source_id, self.derived_id]
    }
}

impl From<&song_relation::Model> for RelationKey {
    fn from(row: &song_relation::Model) -> Self {
        Self {
            source_id: row.source_id,
            derived_id: row.derived_id,
            relation_type: row.relation_type,
        }
    }
}

#[derive(Debug)]
pub struct InvalidRelationEndpoint {
    song_id: i32,
    key: RelationKey,
}

impl std::fmt::Display for InvalidRelationEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Song #{} must be exactly one endpoint of relation #{} -> #{}",
            self.song_id, self.key.source_id, self.key.derived_id
        )
    }
}

impl std::error::Error for InvalidRelationEndpoint {}

#[derive(Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Relation {
    #[serde(flatten)]
    pub key: RelationKey,
    pub description: String,
}

impl Relation {
    pub(super) fn relative_to(
        self,
        id: i32,
    ) -> Result<NewSongRelation, InvalidRelationEndpoint> {
        let (direction, related_song_id) =
            self.key.relative_to(id).ok_or(InvalidRelationEndpoint {
                song_id: id,
                key: self.key,
            })?;

        Ok(NewSongRelation {
            related_song_id,
            direction,
            relation_type: self.key.relation_type,
            description: self.description,
        })
    }
}

impl From<song_relation::Model> for Relation {
    fn from(row: song_relation::Model) -> Self {
        Self {
            key: RelationKey::from(&row),
            description: row.description,
        }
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
        let direction = RelationKey::from(row).direction(id);
        let position = match direction {
            SongRelationDirection::Derived => row.source_position,
            SongRelationDirection::Source => row.derived_position,
        };

        (direction.group_order(), position)
    });

    Ok(rows.into_iter().map(Relation::from).collect())
}

async fn load_with_relations(
    db: &impl ConnectionTrait,
    song: song::Model,
) -> Result<Snapshot, DatabaseFailure> {
    let id = song.id;
    let (artists, credits, languages, localized_titles, links, relations) =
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
            song_localized_title::Entity::find()
                .filter(song_localized_title::Column::SongId.eq(id))
                .all(db),
            song_link::Entity::find()
                .filter(song_link::Column::SongId.eq(id))
                .order_by_asc(song_link::Column::Position)
                .all(db),
            load_relations(db, id),
        )
        .db_context("load formal song associations")?;

    Ok(Snapshot::from_storage(
        song,
        artists,
        credits,
        languages,
        localized_titles,
        links,
        relations,
    ))
}

#[derive(Serialize)]
pub struct EditData {
    title: String,
    artists: Vec<ArtistCredit>,
    credits: Vec<NewSongCredit>,
    languages: SortedVec<i32>,
    localized_titles: Vec<LocalizedName>,
    links: Vec<String>,
    relations: Vec<NewSongRelation>,
}

impl EditData {
    pub fn artist_ids(&self) -> HashSet<i32> {
        self.artists
            .iter()
            .map(|artist| artist.artist_id)
            .chain(self.credits.iter().map(|credit| credit.artist_id))
            .collect()
    }

    pub fn role_ids(&self) -> HashSet<i32> {
        self.credits
            .iter()
            .filter_map(|credit| credit.role_id)
            .collect()
    }

    pub fn related_song_ids(&self) -> HashSet<i32> {
        self.relations
            .iter()
            .map(|relation| relation.related_song_id)
            .collect()
    }

    pub fn language_ids(&self) -> HashSet<i32> {
        self.languages
            .iter()
            .copied()
            .chain(self.localized_titles.iter().map(|title| title.language_id))
            .collect()
    }
}

#[derive(Deserialize, Serialize)]
pub struct Snapshot {
    pub title: String,
    pub artists: Vec<ArtistCredit>,
    pub credits: Vec<NewSongCredit>,
    pub languages: SortedVec<i32>,
    pub localized_titles: SortedSet<LocalizedTitle>,
    pub links: Vec<String>,
    pub relations: Vec<Relation>,
}

impl Snapshot {
    #[infra_db::observe("song.correction_snapshot")]
    pub async fn load(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        let Some(song) = song::Entity::find_by_id(id)
            .one(db)
            .await
            .db_context("load formal song")?
        else {
            return Ok(None);
        };

        load_with_relations(db, song).await.map(Some)
    }

    fn from_storage(
        song: song::Model,
        artists: Vec<song_artist::Model>,
        credits: Vec<song_credit::Model>,
        languages: Vec<song_language::Model>,
        localized_titles: Vec<song_localized_title::Model>,
        links: Vec<song_link::Model>,
        relations: Vec<Relation>,
    ) -> Self {
        let SongText {
            song,
            localized_titles,
            links,
        } = SongText::from_storage(song, localized_titles, links);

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

        let languages =
            languages.into_iter().map(|row| row.language_id).collect();

        let localized_titles = localized_titles
            .into_iter()
            .map(|row| LocalizedTitle {
                language_id: row.language_id,
                title: row.title,
            })
            .collect();

        Self {
            title: song.title,
            artists,
            credits,
            languages,
            localized_titles,
            links,
            relations,
        }
    }

    pub fn relations_match_song(&self, id: i32) -> bool {
        self.relations
            .iter()
            .all(|relation| relation.key.relative_to(id).is_some())
    }

    pub fn into_edit_data(
        self,
        id: i32,
    ) -> Result<EditData, InvalidRelationEndpoint> {
        let relations = self
            .relations
            .into_iter()
            .map(|relation| relation.relative_to(id))
            .collect::<Result<_, _>>()?;

        let localized_titles = self
            .localized_titles
            .into_iter()
            .map(|title| LocalizedName {
                language_id: title.language_id,
                name: title.title,
            })
            .collect();

        Ok(EditData {
            title: self.title,
            artists: self.artists,
            credits: self.credits,
            languages: self.languages,
            localized_titles,
            links: self.links,
            relations,
        })
    }

    pub fn new(
        id: i32,
        NewSong {
            title,
            artists,
            credits,
            languages,
            localized_titles,
            links,
            relations,
        }: NewSong,
    ) -> Self {
        let artists = artists
            .unwrap_or_default()
            .into_iter()
            .map(ArtistCredit::from)
            .collect();

        let languages = SortedVec::from_unsorted(languages.unwrap_or_default());

        let localized_titles = localized_titles
            .unwrap_or_default()
            .into_iter()
            .map(|row| LocalizedTitle {
                language_id: row.language_id,
                title: row.name.into(),
            })
            .collect();

        let relations = relations
            .unwrap_or_default()
            .into_iter()
            .sorted_by_key(|relation| relation.direction.group_order())
            .map(|relation| Relation {
                key: RelationKey::new(id, &relation),
                description: relation.description,
            })
            .collect();

        Self {
            title: title.into(),
            artists,
            credits: credits.unwrap_or_default(),
            languages,
            localized_titles,
            links: links.unwrap_or_default().into(),
            relations,
        }
    }
}

pub async fn proposal(
    db: &impl ConnectionTrait,
    id: i32,
    input: NewSong,
) -> Result<Option<Snapshot>, MutationError> {
    if !song::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check song correction target")?
    {
        return Ok(None);
    }

    input.validate(Some(id))?;
    mutation::validate_references(db, &input).await?;

    Ok(Some(Snapshot::new(id, input)))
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
        .changed
        .into_iter()
        .map(|edit| {
            let credit = &proposed[edit.new_index];
            Ok(song_artist::ActiveModel {
                song_id: Set(id),
                artist_id: Set(credit.artist_id),
                position: Set(i32::try_from(edit.new_index)?),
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

    if !diff.removed.is_empty() {
        let ids = diff.removed.into_iter().map(|credit| credit.artist_id);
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
    for edit in diff.changed {
        let credit = &proposed[edit.new_index];
        if edit.old_index.is_some() {
            let filter = credit_filter(credit);
            moved = moved.add(filter.clone());
            positions = positions.case(filter, i32::try_from(edit.new_index)?);
        } else {
            added.push(credit_row(id, edit.new_index, credit)?);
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

    if !diff.removed.is_empty() {
        let credits = diff
            .removed
            .into_iter()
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
    let (languages, titles): (Vec<_>, Vec<_>) = added
        .into_iter()
        .map(|row| (row.language_id, row.title.clone()))
        .unzip();

    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM song_localized_title AS t
            USING unnest($2::int[], $3::text[]) AS old(language_id, title)
            WHERE t.song_id = $1 AND t.language_id = old.language_id AND t.title = old.title
        )
        INSERT INTO song_localized_title (song_id, language_id, title)
        SELECT $1, language_id, title
        FROM unnest($4::int[], $5::text[]) AS added(language_id, title)",
        [
            id.into(),
            removed_languages.into(),
            removed_titles.into(),
            languages.into(),
            titles.into(),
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
    let diff = ListDiff::by_key(baseline, proposed, String::as_str);
    if diff.removed.is_empty() && diff.changed.is_empty() {
        return Ok(());
    }

    let removed = diff.removed.into_iter().cloned().collect_vec();
    let (urls, positions) = diff
        .changed
        .into_iter()
        .map(|edit| {
            Ok((
                proposed[edit.new_index].clone(),
                i32::try_from(edit.new_index)?,
            ))
        })
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;

    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM song_link
            WHERE song_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO song_link (song_id, url, position)
        SELECT $1, url, pos FROM unnest($3::text[], $4::int[]) AS changed(url, pos)
        ON CONFLICT (song_id, url) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), removed.into(), urls.into(), positions.into()],
    ))
    .await?;

    Ok(())
}

struct RelationUpdate<'a> {
    description: Option<&'a str>,
    index: Option<usize>,
}

struct RelationChanges<'a> {
    removed: BTreeSet<RelationKey>,
    updated: BTreeMap<RelationKey, RelationUpdate<'a>>,
    additions: [(SongRelationDirection, Vec<RelationRow<'a>>); 2],
}

impl<'a> RelationChanges<'a> {
    fn between(
        id: i32,
        baseline: &'a [Relation],
        proposed: &'a [Relation],
    ) -> Option<Self> {
        if baseline == proposed {
            return None;
        }

        let mut unmatched = baseline
            .iter()
            .map(|row| (row.key, row))
            .collect::<BTreeMap<_, _>>();

        let mut updated = BTreeMap::new();
        let additions = SongRelationDirection::ALL.map(|direction| {
            let in_group = |row: &&Relation| row.key.direction(id) == direction;
            let current = proposed.iter().filter(in_group);
            let reorder = {
                let previous =
                    baseline.iter().filter(in_group).map(|row| row.key);
                previous.ne(current.clone().map(|row| row.key))
            };

            let mut added = Vec::new();
            for (index, relation) in current.enumerate() {
                let key = relation.key;
                let Some(old) = unmatched.remove(&key) else {
                    let related_song_id = match direction {
                        SongRelationDirection::Derived => key.source_id,
                        SongRelationDirection::Source => key.derived_id,
                    };

                    added.push(RelationRow {
                        index,
                        related_song_id,
                        relation_type: key.relation_type,
                        description: &relation.description,
                    });
                    continue;
                };

                let description_changed =
                    old.description != relation.description;
                if description_changed || reorder {
                    updated.insert(
                        key,
                        RelationUpdate {
                            description: description_changed
                                .then_some(relation.description.as_str()),
                            index: reorder.then_some(index),
                        },
                    );
                }
            }

            (direction, added)
        });

        Some(Self {
            removed: unmatched.into_keys().collect(),
            updated,
            additions,
        })
    }

    fn affected_songs(&self) -> impl Iterator<Item = i32> {
        let changed = self
            .updated
            .iter()
            .filter(|(_, update)| update.description.is_some())
            .map(|(key, _)| key);

        let endpoints = self
            .removed
            .iter()
            .chain(changed)
            .flat_map(RelationKey::endpoints);

        let added = self
            .additions
            .iter()
            .flat_map(|(_, added)| added)
            .map(|row| row.related_song_id);

        endpoints.chain(added)
    }

    async fn apply(
        self,
        tx: &DatabaseTransaction,
        id: i32,
    ) -> Result<(), DatabaseFailure> {
        use song_relation::{Column, Entity};

        let mut removed = Vec::new();
        let mut updates = Vec::new();
        for row in load_relation_rows(tx, id).await? {
            let key = RelationKey::from(&row);
            if self.removed.contains(&key) {
                removed.push(row.id);
                continue;
            }

            let Some(update) = self.updated.get(&key) else {
                continue;
            };

            let row_id = row.id;
            let mut changes = row.into_active_model();
            if let Some(index) = update.index {
                let current_position = match key.direction(id) {
                    SongRelationDirection::Derived => {
                        &mut changes.source_position
                    }
                    SongRelationDirection::Source => {
                        &mut changes.derived_position
                    }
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

        for (direction, rows) in self.additions {
            insert_relations(tx, id, direction, rows).await?;
        }

        Ok(())
    }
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
    let relations =
        RelationChanges::between(id, &baseline.relations, &proposed.relations);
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

        if baseline.title != proposed.title {
            song::ActiveModel {
                id: Set(id),
                title: Set(proposed.title.clone()),
            }
            .update(tx)
            .await
            .db_context("update song title")?;
        }

        apply_artists(tx, id, &baseline.artists, &proposed.artists)
            .await
            .db_context("update song artists")?;

        apply_credits(tx, id, &baseline.credits, &proposed.credits)
            .await
            .db_context("update song credits")?;

        apply_languages(
            tx,
            id,
            baseline.languages.diff(&proposed.languages).collect(),
        )
        .await
        .db_context("update song languages")?;

        apply_localized_titles(
            tx,
            id,
            baseline
                .localized_titles
                .diff(&proposed.localized_titles)
                .collect(),
        )
        .await
        .db_context("update song localized titles")?;

        apply_links(tx, id, &baseline.links, &proposed.links)
            .await
            .db_context("update song links")?;

        if let Some(relations) = relations {
            relations
                .apply(tx, id)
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

    let Some(current) = Snapshot::load(tx, id).await? else {
        return Ok(ApplyOutcome::NotFound);
    };

    if !matches_baseline(current, &baseline_snapshot)? {
        return Ok(ApplyOutcome::Outdated);
    }

    locked.apply().await?;

    Ok(ApplyOutcome::Applied)
}
