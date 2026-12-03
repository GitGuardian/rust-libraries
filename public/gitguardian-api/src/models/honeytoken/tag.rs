use serde::{Deserialize, Serialize};

/// Tag set on a honeytoken by GitGuardian.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum HoneytokenTag {
    PubliclyExposed,
    #[serde(untagged)]
    Other(String),
}
