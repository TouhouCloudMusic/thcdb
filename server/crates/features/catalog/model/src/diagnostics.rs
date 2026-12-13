use domain::url::HttpUrl;
use domain::validation::LenCheck;

use crate::input::EntityIdent;

/// Warns when a stored link needs correction before resubmission.
pub fn warn_invalid_link(entity: &str, id: i32, index: usize, url: &str) {
    if let Err(error) = url.parse::<HttpUrl>() {
        log::warn!(
            "Invalid stored {entity} #{id} link at index {index}: {error}"
        );
    }
}

/// Warns about a stored name or title that an editor must correct before submitting.
pub fn warn_invalid_ident(entity: &str, id: i32, field: &str, value: &str) {
    if value.trim().is_empty()
        || value.encode_utf16().count() > EntityIdent::MAX
    {
        log::warn!("Invalid stored {entity} #{id} {field}");
    }
}

/// Warns about a blank credit name. An absent name uses the artist's own name.
pub fn warn_invalid_credit(artist_id: i32, credit_name: Option<&str>) {
    if credit_name.is_some_and(|name| name.trim().is_empty()) {
        log::warn!("Blank stored credit name for artist #{artist_id}");
    }
}
