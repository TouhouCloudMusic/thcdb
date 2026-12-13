use infra_error::{ContextError, ResultExt};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub struct SubmittedChanges {
    pub entity_id: i32,
    pub baseline_snapshot: Value,
    pub proposed_snapshot: Value,
}

#[track_caller]
pub fn decode_snapshots<S: DeserializeOwned>(
    baseline: &Value,
    proposed: Value,
) -> Result<(S, S), ContextError> {
    let baseline =
        S::deserialize(baseline).context("decode correction baseline")?;
    let proposed = serde_json::from_value(proposed)
        .context("decode correction proposal")?;
    Ok((baseline, proposed))
}

/// Returns whether the current snapshot equals the stored baseline as a JSON value.
#[track_caller]
pub fn matches_baseline(
    current: impl Serialize,
    baseline: &Value,
) -> Result<bool, ContextError> {
    let current = serde_json::to_value(current)
        .context("encode current correction snapshot")?;
    Ok(current == *baseline)
}

#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub enum ApplyOutcome {
    Applied,
    NotFound,
    Outdated,
}
