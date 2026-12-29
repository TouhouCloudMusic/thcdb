use entity::sea_orm_active_enums::TagRelationType::{Derive, Inherit};

use super::{NewTagRelation, Snapshot, TagType};

#[test]
fn reordering_relations_preserves_a_concurrent_type_change_by_tag_id() {
    let relation = |related_tag_id, r#type| NewTagRelation {
        related_tag_id,
        r#type,
    };
    let tag = |relations: Vec<NewTagRelation>| Snapshot {
        name: "Rock".to_owned(),
        r#type: TagType::Genre,
        short_description: String::new(),
        description: String::new(),
        alternative_names: vec![],
        relations: relations
            .try_into()
            .expect("the related tag IDs are unique"),
    };

    let merged = tag(vec![relation(1, Inherit), relation(2, Inherit)]).merge(
        tag(vec![relation(2, Inherit), relation(1, Inherit)]),
        tag(vec![relation(1, Derive), relation(2, Inherit)]),
    );

    assert_eq!(merged.conflicts, []);
    assert_eq!(
        merged.applied,
        tag(vec![relation(2, Inherit), relation(1, Derive)])
    );
}
