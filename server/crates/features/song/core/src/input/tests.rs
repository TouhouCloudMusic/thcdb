use catalog_model::input::{Edit, Links};
use hegel::{TestCase, generators as gs};

use super::SongRelationDirection::{Derived, Source};
use super::{
    ArtistCredit, EntityIdent, NewSong, NewSongRelation, SongDraft, SongForm,
    SongRelationType,
};

fn song() -> SongForm {
    SongForm {
        title: EntityIdent::try_new("Song")
            .expect("a short nonempty title is valid"),
        artists: vec![],
        credits: vec![],
        languages: vec![],
        localized_titles: vec![],
        search_terms: None,
        relations: vec![],
        links: Links::default(),
    }
}

#[test]
fn artist_ids_must_be_unique_even_without_relations() {
    let artist = |artist_id| ArtistCredit {
        artist_id,
        credit_name: None,
        join_phrase: None,
    };
    let valid = || SongForm {
        artists: vec![artist(1), artist(2)],
        ..song()
    };
    assert!(NewSong::try_from(valid()).is_ok());
    assert!(
        SongDraft::try_from(Edit {
            id: 1,
            input: valid()
        })
        .is_ok()
    );

    let alias = ArtistCredit {
        credit_name: Some(
            "Alias".to_owned().try_into().expect("Alias is nonblank"),
        ),
        ..artist(1)
    };
    let duplicate = || SongForm {
        artists: vec![artist(1), artist(2), alias.clone()],
        ..song()
    };
    assert!(NewSong::try_from(duplicate()).is_err());
    assert!(
        SongDraft::try_from(Edit {
            id: 1,
            input: duplicate()
        })
        .is_err()
    );
}

#[hegel::test]
fn relations_must_have_distinct_directed_keys_and_cannot_target_the_edited_song(
    tc: TestCase,
) {
    let keys = tc.draw(gs::vecs(gs::tuples3(
        gs::integers::<i32>().min_value(1).max_value(4),
        gs::sampled_from(&[Source, Derived]),
        gs::sampled_from(&[
            SongRelationType::Cover,
            SongRelationType::Arrangement,
        ]),
    )));
    let form = || SongForm {
        relations: keys
            .iter()
            .enumerate()
            .map(|(index, &(related_song_id, direction, relation_type))| {
                NewSongRelation {
                    related_song_id,
                    direction,
                    relation_type,
                    description: index.to_string(),
                }
            })
            .collect(),
        ..song()
    };

    let unique = keys
        .iter()
        .enumerate()
        .all(|(index, key)| !keys[..index].contains(key));
    assert_eq!(NewSong::try_from(form()).is_ok(), unique);
    let targets_self = keys.iter().any(|&(id, _, _)| id == 1);
    assert_eq!(
        SongDraft::try_from(Edit {
            id: 1,
            input: form()
        })
        .is_ok(),
        unique && !targets_self
    );
}

#[test]
fn duplicate_languages_are_rejected_before_snapshot_conversion() {
    let form = || SongForm {
        languages: vec![2, 1, 2],
        ..song()
    };

    assert!(NewSong::try_from(form()).is_err());
    assert!(
        SongDraft::try_from(Edit {
            id: 1,
            input: form()
        })
        .is_err()
    );
}

#[test]
fn draft_preserves_relation_order_within_each_direction() {
    let relation = |direction, related_song_id| NewSongRelation {
        related_song_id,
        direction,
        relation_type: SongRelationType::Cover,
        description: String::new(),
    };
    let input = SongForm {
        relations: vec![
            relation(Source, 4),
            relation(Derived, 3),
            relation(Source, 2),
            relation(Derived, 2),
        ],
        ..song()
    };
    let draft: SongDraft = Edit { id: 9, input }
        .try_into()
        .expect("all directed relations are distinct and exclude song 9");
    let snapshot = crate::Snapshot::from(draft);
    assert_eq!(
        snapshot
            .relations()
            .iter()
            .map(|relation| relation.key.endpoints())
            .collect::<Vec<_>>(),
        [[3, 9], [2, 9], [9, 4], [9, 2]]
    );
}
