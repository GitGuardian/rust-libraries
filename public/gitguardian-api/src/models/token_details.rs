use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

/// Details of the API key a call is authenticated with, as `GET /v1/token` returns them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct TokenDetails {
    /// ID of the GitGuardian workspace the token belongs to.
    pub account_id: u32,
    /// Token name.
    pub name: String,
    /// GitGuardian token type, such as `personal_access_token`.
    #[serde(rename = "type")]
    pub token_type: String,
    /// Expiration date of the token (`null` if it never expires). The offset is the one
    /// the server sent.
    #[serde(default)]
    pub expire_at: Option<DateTime<FixedOffset>>,
    /// Scopes granted to the token.
    #[serde(default)]
    pub scope: Vec<String>,
}
