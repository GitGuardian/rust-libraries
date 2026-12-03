use serde::{Deserialize, Serialize};

/// Validity of the found secret.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Validity {
    Valid,
    Invalid,
    Unknown,
    FailedToCheck,
    NoChecker,
    #[serde(untagged)]
    Other(String),
}
