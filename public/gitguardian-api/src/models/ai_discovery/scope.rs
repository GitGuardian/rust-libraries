use serde::{Deserialize, Serialize};

/// Where an MCP server configuration applies.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum McpScope {
    /// Every project of the user.
    User,
    /// One project.
    Project,
    #[serde(untagged)]
    Other(String),
}
