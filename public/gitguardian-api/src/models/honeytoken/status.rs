use serde::{Deserialize, Serialize};

/// Status of a honeytoken.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum HoneytokenStatus {
    Active,
    Revoked,
    Triggered,
    #[serde(untagged)]
    Other(String),
}
