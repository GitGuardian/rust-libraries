use serde::{Deserialize, Serialize};

/// Reason a secret incident was ignored.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum IgnoreReason {
    TestCredential,
    FalsePositive,
    LowRisk,
    Invalid,
    #[serde(untagged)]
    Other(String),
}
