use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum CustomHostStatus {
    Valid,
    Unreachable,
    Invalid,
    #[serde(untagged)]
    Other(String),
}
