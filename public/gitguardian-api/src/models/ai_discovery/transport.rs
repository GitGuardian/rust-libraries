use serde::{Deserialize, Serialize};

/// How an AI agent talks to an MCP server.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum McpTransport {
    /// The agent starts the server and talks to it over its standard input and output.
    Stdio,
    /// Streamable HTTP.
    Http,
    /// Server-sent events.
    Sse,
    #[serde(untagged)]
    Other(String),
}
