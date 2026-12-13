use std::str::FromStr;

use derive_more::Display;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::error::MessageError;

#[derive(
    Clone,
    Debug,
    Display,
    Deserialize,
    Serialize,
    Eq,
    Hash,
    PartialEq,
    Ord,
    PartialOrd,
    ToSchema,
)]
#[serde(try_from = "Url")]
#[schema(
    value_type = String,
    format = Uri,
    description = "An HTTP or HTTPS URL."
)]
pub struct HttpUrl(Url);

impl AsRef<str> for HttpUrl {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl From<HttpUrl> for String {
    fn from(url: HttpUrl) -> Self {
        url.0.into()
    }
}

impl FromStr for HttpUrl {
    type Err = MessageError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(value)
            .map_err(|error| MessageError::new(error.to_string()))?;
        Self::try_from(url).map_err(MessageError::new)
    }
}

impl TryFrom<Url> for HttpUrl {
    type Error = &'static str;

    fn try_from(value: Url) -> Result<Self, Self::Error> {
        match value.scheme() {
            "http" | "https" => Ok(Self(value)),
            _ => Err("URL scheme must be http or https"),
        }
    }
}
