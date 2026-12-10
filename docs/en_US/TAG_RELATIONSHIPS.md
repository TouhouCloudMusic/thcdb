# Discussing tag relationships

The editor offers `Inherit` and `Derive`, and the detail page presents them as a hierarchy. Their domain meaning needs to be explicit before renaming or migrating relationships. This discussion proposes **Subgenre of** and **Has subgenre** as two views of one genre-classification relationship, with influence treated separately. It does not change the model or UI.

## What the current model represents

A tag has one controlled `TagType`: `Genre`, `Movement`, `Scene`, or `Descriptor`. Specific tags are the relationship nodes; their types are metadata. Introducing a hierarchy would not by itself turn `Genre` into a tag node. See the [type definitions](../../server/crates/entity/src/entities/sea_orm_active_enums.rs).

The [`tag_relation` table](../../server/crates/migration/src/m20250403_165328_init_database/up.sql) stores directed `(tag_id, related_tag_id, type)` rows, with `Inherit` or `Derive` as the type. Foreign keys, a composite primary key, and a self-link check enforce references, uniqueness, and distinct endpoints. They do not establish conceptual inclusion, require matching tag types, or prevent cycles involving multiple tags. The current model therefore does not guarantee a directed acyclic graph (DAG).

The [detail query](../../server/crates/features/tag/repo/src/query.rs) reads outgoing rows for the requested tag. Saving `A Inherit B` does not automatically make `A` appear as `Derive` on B's page. The [tag list](../../server/crates/features/tag/repo/src/list.rs) treats outgoing `Inherit` rows as parents; the [detail view](../../web/src/view/tag/Info/Relations.tsx) places `Inherit` above the current tag and `Derive` below it. This visual hierarchy does not supply the missing inverse relationship.

[Votes](../../server/crates/features/tag_vote/core/src/repo.rs) and [tagged entity results](../../server/crates/features/tag/repo/src/entities.rs) use specific tag IDs without propagation through relationships. The repository's [41 seed tags](../../tools/thbwiki-import/seed.tag.static.json) contain no relationships. [Storybook examples](../../web/src/view/tag/Info/index.stories.tsx) include relationships across tag types, but demonstrate UI states rather than establish production data or agreed semantics.

## Genre classification and influence

For two genre tags, “A is a subgenre of B” and “B has subgenre A” state the same classification from opposite ends. These sentences explain more than generic parent/child labels: they say what the relationship means as well as its direction. The labels would be appropriate only where that genre meaning holds. Applying them to every existing relationship, particularly across `Genre`, `Scene`, and `Descriptor`, would require a separate semantic audit.

“Influenced by” describes a different claim. Influence alone does not make one genre a subgenre of another, and a subgenre relationship would not automatically create an influence record. [MusicBrainz's genre relationships](https://musicbrainz.org/relationships/genre-genre) distinguish these meanings. THCDB currently has no separate influence relationship type; whether one is needed remains a discussion question. Neither relationship would automatically change voting or entity filtering under this proposal.

If genre hierarchy is the chosen meaning, I suggest allowing multiple parents and storing each relationship once as `(parent_tag_id, child_tag_id)`. Both pages would query that same edge. For comparison, [SKOS](https://www.w3.org/TR/skos-primer/#sechierarchy) describes inverse broader/narrower views and multiple broader concepts, while [Drupal](https://api.drupal.org/api/drupal/core!modules!taxonomy!src!TermStorage.php/function/TermStorage::getVocabularyHierarchyType/11.x) distinguishes single-parent and multiple-parent vocabularies. These precedents help separate the choices; they do not determine THCDB's model. A DAG would require explicit cycle prevention beyond today's self-link check.

For example, suppose reviewers accept genre A as a subgenre of genre B. Today, editing A to add `Inherit B` saves A's outgoing row; B's page does not acquire the reverse view. With one shared edge, an editor would submit that relationship once from A, and approval would make A display “Subgenre of B” and B display “Has subgenre A.” Removing it would remove both views.

## Editing and migration decisions

A shared edge changes editing responsibilities. [Applying a tag correction](../../server/crates/features/tag/repo/src/lib.rs) currently replaces that tag's outgoing relationships from its history snapshot. A shared model must define which endpoints may add or remove an edge and how moderation handles concurrent corrections from both ends. Renaming columns alone would not resolve this.

Migration would first audit existing edges by meaning, then reconcile duplicate or conflicting representations. The word `Inherit` alone cannot decide classification versus influence. Any migration must preserve tag IDs, votes, history, and pending corrections.

[Issue #349](https://github.com/TouhouCloudMusic/thcdb/issues/349) separately discusses Descriptor dimensions, directory grouping, and combined filtering. Relationship semantics inform that work, but this discussion does not resolve or close it.

Questions for review:

- Which relationships should mean genre classification, and what should happen to relationships across other tag types?
- Do concrete editing needs justify a separate influence relationship?
- If hierarchy is adopted, should it allow multiple parents while rejecting cycles?
- Should either endpoint edit a shared edge, and how should approval resolve conflicting changes?
