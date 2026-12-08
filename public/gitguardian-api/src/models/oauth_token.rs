use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Personal access token issued by the OAuth token endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct OAuthToken {
    /// The issued personal access token. Use it in the `Authorization: Token
    /// <access_token>` header for subsequent calls to the GitGuardian API. Older
    /// self-hosted instances leave it out: use `key` then.
    #[serde(default)]
    pub access_token: Option<String>,
    /// Older self-hosted instances leave it out.
    #[serde(default)]
    pub token_type: Option<TokenType>,
    /// Seconds until the access token expires. `null` if the token never expires.
    #[serde(default)]
    pub expires_in: Option<u64>,
    /// GitGuardian token type.
    #[serde(rename = "type")]
    pub token_kind: String,
    /// Token name.
    pub name: String,
    /// ID of the GitGuardian workspace the token belongs to.
    pub account_id: u32,
    /// Expiration date of the token (`null` if it never expires).
    #[serde(default)]
    pub expire_at: Option<DateTime<Utc>>,
    /// Scopes granted to the token.
    #[serde(default)]
    pub scope: Vec<String>,
    /// Raw token value (legacy alias of `access_token`, kept for backwards
    /// compatibility).
    pub key: String,
    /// `true` if the requested lifetime was capped by a workspace policy and the token
    /// expires earlier than requested. Older self-hosted instances leave it out.
    #[serde(default)]
    pub expire_at_downsized: bool,
}

/// Type of the issued token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[non_exhaustive]
pub enum TokenType {
    Bearer,
}
