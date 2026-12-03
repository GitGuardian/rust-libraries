use serde::{Deserialize, Serialize};

/// Matching honeytoken hints.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct HoneytokenPrefixMatches {
    #[serde(default)]
    pub matches: Vec<HoneytokenHint>,
}

/// Hint of a honeytoken matching a queried prefix.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct HoneytokenHint {
    /// SHA-256 hex digest of the full HMSL hash.
    pub hint: String,
}
