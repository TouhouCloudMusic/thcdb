use entity::enums::DatePrecision;
use entity::{release, release_catalog_number, release_credit};
use sea_orm::ActiveValue::{NotSet, Set};

use super::{CatalogNumberInput, CreditInput, Snapshot};

impl From<release_catalog_number::Model> for CatalogNumberInput {
    fn from(row: release_catalog_number::Model) -> Self {
        Self {
            catalog_number: row.catalog_number,
            label_id: row.label_id,
        }
    }
}

impl From<release_credit::Model> for CreditInput {
    fn from(row: release_credit::Model) -> Self {
        Self {
            artist_id: row.artist_id,
            role_id: row.role_id,
            on: row.on.into(),
        }
    }
}

impl From<&Snapshot> for release::ActiveModel {
    fn from(
        Snapshot {
            title,
            release_type,
            release_date,
            recording_date_start,
            recording_date_end,
            ..
        }: &Snapshot,
    ) -> Self {
        Self {
            id: NotSet,
            title: Set(title.clone()),
            release_type: Set(*release_type),
            release_date: Set(release_date.as_ref().map(|dp| dp.value)),
            release_date_precision: Set(release_date
                .as_ref()
                .map_or(DatePrecision::Day, |dp| dp.precision)),
            recording_date_start: Set(recording_date_start
                .as_ref()
                .map(|dp| dp.value)),
            recording_date_start_precision: Set(recording_date_start
                .as_ref()
                .map_or(DatePrecision::Day, |dp| dp.precision)),
            recording_date_end: Set(recording_date_end
                .as_ref()
                .map(|dp| dp.value)),
            recording_date_end_precision: Set(recording_date_end
                .as_ref()
                .map_or(DatePrecision::Day, |dp| dp.precision)),
        }
    }
}
