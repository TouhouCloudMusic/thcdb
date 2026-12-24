mod compare;
mod detail;
mod diff;
mod edit;
mod error;
mod history;
mod http;
pub(crate) mod input;
mod model;
mod moderation;
mod pending;
mod repo;
pub mod service;
mod shared;
mod submission;
mod submissions;
pub(crate) mod subscription;
#[cfg(all(test, feature = "integration-test"))]
pub(crate) mod test_support;

pub(crate) use correction_core::ModerationError;
pub(crate) use error::{
    ReadError, SubmissionConflict, SubmissionError, SubmissionValidationError,
};
pub use http::router;
pub(crate) use input::json::SubmissionJson;
pub use model::{
    CorrectionDecision, CorrectionDiff, CorrectionDiffEntry, CorrectionEntity,
    CorrectionSubmitResult, CreateCorrectionRequest, NewCorrection,
    NewCorrectionRequest, UpdateCorrectionRequest,
};
pub(crate) use repo::{
    correction_sorted_entity_ids, order_by_latest_correction,
};
pub(crate) use submission::{
    Submission, pending_candidate, record_auto_approved_creation,
};
