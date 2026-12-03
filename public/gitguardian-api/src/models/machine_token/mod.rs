pub mod error_code;

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::api_token::scope::ApiTokenScope;

/// An enrolled machine and its new machine access token.
#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct MachineEnrollment {
    /// The clear text key of the new machine access token. Use it in the `Authorization:
    /// Token <key>` header for subsequent calls to the GitGuardian API. It is returned by
    /// this endpoint only and cannot be retrieved afterwards, so store it before
    /// discarding the response.
    pub key: String,
    pub token_id: Uuid,
    pub endpoint_id: u64,
    pub scopes: Vec<ApiTokenScope>,
    #[serde(default)]
    pub expire_at: Option<DateTime<Utc>>,
}

impl fmt::Debug for MachineEnrollment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MachineEnrollment")
            .field("token_id", &self.token_id)
            .field("endpoint_id", &self.endpoint_id)
            .field("scopes", &self.scopes)
            .field("expire_at", &self.expire_at)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GIVEN an enrollment with a key
    /// WHEN formatting it for debugging
    /// THEN the text does not hold the key
    #[test]
    fn debug_hides_the_key() {
        let enrollment = MachineEnrollment {
            key: "clear-text-key".to_owned(),
            token_id: Uuid::nil(),
            endpoint_id: 42,
            scopes: vec![ApiTokenScope::Scan],
            expire_at: None,
        };

        assert!(!format!("{enrollment:?}").contains("clear-text-key"));
    }
}
