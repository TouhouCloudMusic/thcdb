use std::collections::HashMap;

use artist_repo::model::SimpleArtist;
use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::read::LocalizedName;
use domain::date::DateWithPrecision;
use entity::{
    label, label_founder, label_link, label_localized_name, language,
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct Label {
    pub id: i32,
    pub name: String,
    pub founded_date: Option<DateWithPrecision>,
    pub dissolved_date: Option<DateWithPrecision>,
    pub founders: Vec<SimpleArtist>,
    pub localized_names: Vec<LocalizedName>,
    pub links: Vec<String>,
}

impl Label {
    pub(super) fn from_storage(
        label: label::Model,
        founders: Vec<label_founder::Model>,
        names: Vec<label_localized_name::Model>,
        links: Vec<label_link::Model>,
        founders_by_id: &HashMap<i32, SimpleArtist>,
        langs: &[language::Model],
    ) -> Self {
        let founded_date =
            match (label.founded_date, label.founded_date_precision) {
                (Some(date), precision) => Some(DateWithPrecision {
                    value: date,
                    precision,
                }),
                _ => None,
            };

        let dissolved_date =
            match (label.dissolved_date, label.dissolved_date_precision) {
                (Some(date), precision) => Some(DateWithPrecision {
                    value: date,
                    precision,
                }),
                _ => None,
            };

        let founders = founders
            .into_iter()
            .map(|founder| {
                founders_by_id.get(&founder.artist_id)
                    .expect("each artist referenced by a label founder should be loaded")
                    .clone()
            })
            .collect();

        let localized_names = names
            .into_iter()
            .map(|model| {
                warn_invalid_ident(
                    "label",
                    label.id,
                    "localized_names",
                    &model.name,
                );
                let language = langs
                    .iter()
                    .find(|language| language.id == model.language_id)
                    .expect("each language referenced by a localized label name should be loaded")
                    .clone()
                    .into();
                LocalizedName {
                    name: model.name,
                    language,
                }
            })
            .collect();

        warn_invalid_ident("label", label.id, "name", &label.name);
        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("label", label.id, index, &link.url);
                link.url
            })
            .collect();

        Self {
            id: label.id,
            name: label.name,
            founded_date,
            dissolved_date,
            founders,
            localized_names,
            links,
        }
    }
}
