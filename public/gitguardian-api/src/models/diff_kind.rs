use serde::{Deserialize, Serialize};

/// Kind of the diff line a secret was found on.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum DiffKind {
    Addition,
    Deletion,
    Context,
    #[serde(untagged)]
    Other(String),
}
