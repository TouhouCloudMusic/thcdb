use utoipa_axum::router::OpenApiRouter;

use super::{
    compare, detail, diff, edit, history, moderation, preview, submissions,
    subscription,
};
use crate::adapter::inbound::rest::state::ArcAppState;

pub fn router() -> OpenApiRouter<ArcAppState> {
    OpenApiRouter::new()
        .merge(compare::router())
        .merge(detail::router())
        .merge(edit::router())
        .merge(preview::router())
        .merge(diff::router())
        .merge(moderation::router())
        .merge(history::router())
        .merge(submissions::router())
        .merge(subscription::router())
}
