#![expect(
    clippy::missing_errors_doc,
    clippy::result_unit_err,
    reason = "crate split keeps the existing domain API shape"
)]

pub mod correction;
pub mod credit_role;
pub mod date;
pub mod email;
pub mod error;
pub mod image;
pub mod language;
pub mod location;
pub mod markdown;
pub mod pagination;
pub mod text;
pub mod url;
pub mod validation;
