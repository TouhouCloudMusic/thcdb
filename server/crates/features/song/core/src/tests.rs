use std::collections::BTreeSet;

use entity::enums::SongRelationType::{Arrangement, Cover, Remix};

use super::{
    ArtistCredit, LocalizedTitle, Relation, RelationChanges, RelationKey,
    Snapshot, SongEditField,
};

fn song(
    title: &str,
    artists: &[(i32, &str)],
    links: &[&str],
    titles: &[(i32, &str)],
) -> Snapshot {
    Snapshot::builder()
        .title(title.to_owned())
        .artists(
            artists
                .iter()
                .map(|&(artist_id, name)| ArtistCredit {
                    artist_id,
                    credit_name: Some(name.to_owned()),
                    join_phrase: None,
                })
                .collect(),
        )
        .credits(vec![])
        .languages(vec![].into())
        .localized_titles(
            titles
                .iter()
                .map(|&(language_id, title)| LocalizedTitle {
                    language_id,
                    title: title.to_owned(),
                })
                .collect(),
        )
        .search_terms(Default::default())
        .links(links.iter().map(|&link| link.to_owned()).collect())
        .relations(vec![])
        .build()
}

#[test]
fn relation_changes_affect_added_removed_and_edited_peers_but_not_reordered_peers()
 {
    let relation = |source_id, derived_id, description: &str| Relation {
        key: RelationKey {
            source_id,
            derived_id,
            relation_type: Cover,
        },
        description: description.to_owned(),
    };
    let baseline = [relation(2, 1, ""), relation(3, 1, ""), relation(1, 4, "")];
    let proposed = [
        relation(3, 1, ""),
        relation(1, 4, "Edited"),
        relation(1, 5, ""),
    ];
    let changes = RelationChanges::between(1, &baseline, &proposed)
        .expect("the proposed relations differ from the baseline");

    assert_eq!(
        changes.affected_songs().collect::<BTreeSet<_>>(),
        BTreeSet::from([1, 2, 4, 5])
    );
}

#[test]
fn song_reorder_keeps_credit_edits_and_independent_translations() {
    let links = ["https://example.com/"];
    let merged = song("Old", &[(1, "A"), (2, "B")], &[], &[(1, "One")]).merge(
        song(
            "Old",
            &[(2, "B"), (1, "A")],
            &links,
            &[(1, "One"), (2, "Two")],
        ),
        song("New", &[(1, "Edited"), (2, "B")], &[], &[(1, "First")]),
    );

    assert_eq!(merged.conflicts, []);
    assert_eq!(
        merged.applied,
        song(
            "New",
            &[(2, "B"), (1, "Edited")],
            &links,
            &[(1, "First"), (2, "Two")],
        )
    );
}

#[test]
fn conflicts_leave_entire_fields_unchanged_and_apply_independent_edits() {
    let merged = song("Old", &[(1, "A"), (2, "B"), (3, "C")], &[], &[]).merge(
        song(
            "Proposed",
            &[(2, "B"), (1, "A"), (3, "Edited")],
            &[],
            &[(1, "One")],
        ),
        song("Current", &[(1, "A"), (3, "C"), (2, "Updated")], &[], &[]),
    );

    assert_eq!(merged.conflicts.len(), 2);
    assert_eq!(merged.conflicts[0].fields, [SongEditField::Title]);
    assert_eq!(merged.conflicts[1].fields, [SongEditField::Artists]);
    assert_eq!(
        merged.applied,
        song(
            "Current",
            &[(1, "A"), (3, "C"), (2, "Updated")],
            &[],
            &[(1, "One")],
        )
    );
}

#[test]
fn replacing_a_relation_does_not_duplicate_it_when_the_original_was_edited() {
    let related = |relation_type, description: &str| {
        let mut value = song("Song", &[], &[], &[]);
        value.relations.push(Relation {
            key: RelationKey {
                source_id: 1,
                derived_id: 2,
                relation_type,
            },
            description: description.to_owned(),
        });
        value
    };

    for current in [Cover, Remix] {
        let merged = related(Cover, "")
            .merge(related(Arrangement, ""), related(current, "Edited"));
        assert_eq!(merged.conflicts.len(), 1);
        assert_eq!(merged.conflicts[0].fields, [SongEditField::Relations]);
        assert_eq!(merged.applied, related(current, "Edited"));
    }
}
