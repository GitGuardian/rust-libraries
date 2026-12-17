pub mod mcp_configuration;
pub mod mcp_server;
pub mod scope;
pub mod transport;

use serde::{Deserialize, Serialize};

use crate::models::ai_discovery::mcp_server::McpServer;

/// AI agents and MCP servers found on the machine of a user.
///
/// The API answers a discovery with the same model, where it has set the display name
/// of the servers it knows.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct AiDiscovery {
    pub user: UserInfo,
    /// Time the discovery took, in seconds.
    pub discovery_duration: f64,
    #[serde(default)]
    pub servers: Vec<McpServer>,
    #[serde(default)]
    pub agents: Vec<AgentInfo>,
}

impl AiDiscovery {
    pub fn new(user: UserInfo, discovery_duration: f64) -> Self {
        Self { user, discovery_duration, servers: Vec::new(), agents: Vec::new() }
    }
}

/// Machine and user that report AI agent activity.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct UserInfo {
    pub hostname: String,
    /// OS-level username on the machine.
    pub username: String,
    /// Identifier that the operating system provides for the machine.
    pub machine_id: String,
    /// Email of the user, or `None` when it is unknown. Sent as `null`.
    pub user_email: Option<String>,
}

impl UserInfo {
    pub fn new(
        hostname: impl Into<String>,
        username: impl Into<String>,
        machine_id: impl Into<String>,
    ) -> Self {
        Self {
            hostname: hostname.into(),
            username: username.into(),
            machine_id: machine_id.into(),
            user_email: None,
        }
    }
}

/// AI agent installed on the machine, and the state of its ggshield hooks.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct AgentInfo {
    /// Name of the agent, for example `claude-code`.
    pub name: String,
    /// Whether the ggshield hooks are installed for the agent.
    pub hooks_installed: bool,
    /// Command that the hooks run, or `None` when it is unknown. Sent as `null`.
    pub hooks_command: Option<String>,
    /// Email of the subscription the agent is signed in with, or `None` when it is
    /// unknown. Sent as `null`.
    pub subscription_email: Option<String>,
}

impl AgentInfo {
    pub fn new(name: impl Into<String>, hooks_installed: bool) -> Self {
        Self { name: name.into(), hooks_installed, hooks_command: None, subscription_email: None }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// GIVEN a discovery answer that leaves out the servers and the agents
    /// WHEN parsing it
    /// THEN both lists are empty
    #[test]
    fn parses_answer_without_lists() {
        let discovery: AiDiscovery = serde_json::from_value(json!({
            "user": {
                "hostname": "alice-laptop",
                "username": "alice",
                "machine_id": "machine-id",
                "user_email": null,
            },
            "discovery_duration": 0.5,
        }))
        .unwrap();

        assert_eq!(
            discovery,
            AiDiscovery::new(UserInfo::new("alice-laptop", "alice", "machine-id"), 0.5)
        );
    }
}
