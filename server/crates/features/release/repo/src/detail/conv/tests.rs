use std::collections::HashMap;

use catalog_model::read::LocalizedTitle;
use domain::language::Language;
use entity::sea_orm_active_enums::DatePrecision;
use entity::{
    credit_role, label as label_entity, release_alternative_title,
    release_catalog_number, release_credit,
};

use super::{conv_catalog_numbers, conv_credits, conv_localized_titles};
use crate::detail::SimpleLabel;
use crate::{CatalogNumber, ReleaseArtist, ReleaseCredit};

#[test]
fn catalog_numbers_use_label_ids_instead_of_input_order() {
    let catalog_numbers = vec![
        release_catalog_number::Model {
            id: 101,
            release_id: 1,
            catalog_number: "CAT-1".to_string(),
            label_id: Some(1),
        },
        release_catalog_number::Model {
            id: 102,
            release_id: 1,
            catalog_number: "CAT-2".to_string(),
            label_id: Some(2),
        },
        release_catalog_number::Model {
            id: 103,
            release_id: 1,
            catalog_number: "CAT-3".to_string(),
            label_id: None,
        },
    ];
    let labels = HashMap::from([
        (
            2,
            label_entity::Model {
                id: 2,
                name: "Label 2".to_string(),
                search_key: "Label 2".to_owned(),
                founded_date: None,
                founded_date_precision: DatePrecision::Year,
                dissolved_date: None,
                dissolved_date_precision: DatePrecision::Year,
            },
        ),
        (
            1,
            label_entity::Model {
                id: 1,
                name: "Label 1".to_string(),
                search_key: "Label 1".to_owned(),
                founded_date: None,
                founded_date_precision: DatePrecision::Year,
                dissolved_date: None,
                dissolved_date_precision: DatePrecision::Year,
            },
        ),
    ]);

    assert_eq!(
        conv_catalog_numbers(&catalog_numbers, &labels),
        vec![
            CatalogNumber {
                catalog_number: "CAT-1".to_string(),
                label: Some(SimpleLabel {
                    id: 1,
                    name: "Label 1".into(),
                }),
            },
            CatalogNumber {
                catalog_number: "CAT-2".to_string(),
                label: Some(SimpleLabel {
                    id: 2,
                    name: "Label 2".into(),
                }),
            },
            CatalogNumber {
                catalog_number: "CAT-3".to_string(),
                label: None,
            },
        ]
    );
}

#[test]
fn localized_titles_use_language_ids() -> anyhow::Result<()> {
    let localized_titles = vec![
        release_alternative_title::Model {
            id: 1,
            release_id: 1,
            language_id: Some(1),
            title: "Title EN".to_string(),
            position: None,
            search_key: "Title EN".to_owned(),
        },
        release_alternative_title::Model {
            id: 2,
            release_id: 1,
            language_id: Some(2),
            title: "Title JP".to_string(),
            position: None,
            search_key: "Title JP".to_owned(),
        },
    ];
    let languages = HashMap::from([
        (
            1,
            Language {
                id: 1,
                code: "en".to_string(),
                name: "English".to_string(),
            },
        ),
        (
            2,
            Language {
                id: 2,
                code: "jp".to_string(),
                name: "Japanese".to_string(),
            },
        ),
    ]);

    assert_eq!(
        conv_localized_titles(&localized_titles, &languages)?,
        vec![
            LocalizedTitle {
                language: languages[&1].clone(),
                title: "Title EN".to_string(),
            },
            LocalizedTitle {
                language: languages[&2].clone(),
                title: "Title JP".to_string(),
            },
        ]
    );
    Ok(())
}

#[test]
fn credits_match_artists_and_roles_by_id_and_preserve_track_scope() {
    let credits = vec![
        release_credit::Model {
            id: 1,
            release_id: 1,
            artist_id: 1,
            role_id: 10,
            on: Some(vec![2, 0, 2]),
        },
        release_credit::Model {
            id: 2,
            release_id: 1,
            artist_id: 2,
            role_id: 20,
            on: Some(vec![]),
        },
    ];
    let credit_artists = HashMap::from([
        (
            2,
            ReleaseArtist {
                id: 2,
                name: "Artist 2".to_string(),
            },
        ),
        (
            1,
            ReleaseArtist {
                id: 1,
                name: "Artist 1".to_string(),
            },
        ),
    ]);
    let credit_roles = HashMap::from([
        (
            20,
            credit_role::Model {
                id: 20,
                name: "Role 2".to_string(),
                short_description: String::new(),
                description: String::new(),
            },
        ),
        (
            10,
            credit_role::Model {
                id: 10,
                name: "Role 1".to_string(),
                short_description: String::new(),
                description: String::new(),
            },
        ),
    ]);

    assert_eq!(
        conv_credits(&credits, &credit_artists, &credit_roles),
        vec![
            ReleaseCredit {
                artist: ReleaseArtist {
                    id: 1,
                    name: "Artist 1".to_string(),
                },
                role: domain::credit_role::CreditRoleRef {
                    id: 10,
                    name: "Role 1".to_string(),
                },
                on: Some(vec![0, 2]).into(),
            },
            ReleaseCredit {
                artist: ReleaseArtist {
                    id: 2,
                    name: "Artist 2".to_string(),
                },
                role: domain::credit_role::CreditRoleRef {
                    id: 20,
                    name: "Role 2".to_string(),
                },
                on: None.into(),
            },
        ]
    );
}
