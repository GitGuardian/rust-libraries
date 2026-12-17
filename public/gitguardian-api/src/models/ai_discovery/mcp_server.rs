use serde::{Deserialize, Serialize};

use crate::models::ai_discovery::mcp_configuration::McpConfiguration;

/// MCP server, with its configurations in the settings of the AI agents.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpServer {
    pub name: String,
    /// Name that GitGuardian shows for the server. The API sets it in its answer to a
    /// discovery. Sent as `null` when it is `None`.
    pub display_name: Option<String>,
    #[serde(default)]
    pub tools: Vec<McpTool>,
    #[serde(default)]
    pub resources: Vec<McpResource>,
    #[serde(default)]
    pub prompts: Vec<McpPrompt>,
    #[serde(default)]
    pub configurations: Vec<McpConfiguration>,
}

impl McpServer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            display_name: None,
            tools: Vec::new(),
            resources: Vec::new(),
            prompts: Vec::new(),
            configurations: Vec::new(),
        }
    }
}

/// Tool that an MCP server offers.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpTool {
    pub name: String,
    pub description: Option<String>,
    /// Arguments of the tool, or `None` when they are unknown. Sent as `null`.
    pub arguments: Option<Vec<McpArgument>>,
}

/// Argument of an MCP tool.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpArgument {
    pub name: String,
    /// Type of the argument, for example `string`.
    #[serde(rename = "type")]
    pub argument_type: String,
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
}

/// Resource that an MCP server offers.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpResource {
    pub uri: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub mime_type: Option<String>,
}

/// Prompt that an MCP server offers.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpPrompt {
    pub name: String,
    pub description: Option<String>,
}
