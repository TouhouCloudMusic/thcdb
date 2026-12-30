use domain::date::{DatePrecision, DateRange};
use entity::{release, release_catalog_number, release_credit};
use infra_db::search_key;
use release_core::Snapshot;
use sea_orm::ActiveValue::Set;
use sea_orm::DbErr;

use super::{CatalogNumberInput, CreditInput};

pub(crate) fn catalog_number(
    row: release_catalog_number::Model,
) -> CatalogNumberInput {
    CatalogNumberInput {
        catalog_number: row.catalog_number,
        label_id: row.label_id,
    }
}

pub(crate) fn credit(row: release_credit::Model) -> CreditInput {
    CreditInput {
        artist_id: row.artist_id,
        role_id: row.role_id,
        on: row.on.into(),
    }
}

pub(super) fn release(
    snapshot: &Snapshot,
) -> Result<release::ActiveModel, DbErr> {
    let mut model = release::ActiveModel {
        title: Set(snapshot.title().to_owned()),
        search_key: Set(search_key(snapshot.title())?),
        release_type: Set(snapshot.release_type()),
        release_date: Set(snapshot.release_date().map(|dp| dp.value)),
        release_date_precision: Set(snapshot
            .release_date()
            .map_or(DatePrecision::Day, |dp| dp.precision)),
        ..Default::default()
    };
    set_recording_period(&mut model, snapshot.recording_period());
    Ok(model)
}

pub(crate) fn set_recording_period(
    model: &mut release::ActiveModel,
    DateRange { start, end }: DateRange,
) {
    model.recording_date_start = Set(start.map(|date| date.value));
    model.recording_date_start_precision =
        Set(start.map_or(DatePrecision::Day, |date| date.precision));
    model.recording_date_end = Set(end.map(|date| date.value));
    model.recording_date_end_precision =
        Set(end.map_or(DatePrecision::Day, |date| date.precision));
}
