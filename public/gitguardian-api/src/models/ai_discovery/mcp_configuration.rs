use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::models::ai_discovery::scope::McpScope;
use crate::models::ai_discovery::transport::McpTransport;

/// Configuration of an MCP server in the settings of one AI agent.
///
/// A server that the agent starts has a command, its arguments and its environment. A
/// remote server has a URL and the headers of its requests.
///
/// `Debug` shows the names of the environment variables and of the headers, not their
/// values, which often hold tokens.
#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpConfiguration {
    /// Name of the server in the settings.
    pub name: String,
    /// Name of the agent, for example `claude-code`.
    pub agent: String,
    pub scope: McpScope,
    pub transport: McpTransport,
    /// Path of the project, for a configuration of [`McpScope::Project`]. Sent as `null`
    /// when it is `None`.
    pub project: Option<String>,
    /// Command that starts the server. Sent as `null` when it is `None`.
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// URL of a remote server. Sent as `null` when it is `None`.
    pub url: Option<String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

impl McpConfiguration {
    pub fn new(
        name: impl Into<String>,
        agent: impl Into<String>,
        scope: McpScope,
        transport: McpTransport,
    ) -> Self {
        Self {
            name: name.into(),
            agent: agent.into(),
            scope,
            transport,
            project: None,
            command: None,
            args: Vec::new(),
            env: BTreeMap::new(),
            url: None,
            headers: BTreeMap::new(),
        }
    }
}

impl fmt::Debug for McpConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("McpConfiguration")
            .field("name", &self.name)
            .field("agent", &self.agent)
            .field("scope", &self.scope)
            .field("transport", &self.transport)
            .field("project", &self.project)
            .field("command", &self.command)
            .field("args", &self.args)
            .field("env", &self.env.keys().collect::<Vec<_>>())
            .field("url", &self.url)
            .field("headers", &self.headers.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GIVEN a configuration with a token in its environment and in its headers
    /// WHEN formatting it with `Debug`
    /// THEN the output names the variable and the header, and holds neither token
    #[test]
    fn debug_hides_env_and_header_values() {
        let mut configuration =
            McpConfiguration::new("github", "cursor", McpScope::User, McpTransport::Http);
        configuration.env.insert("GITHUB_TOKEN".into(), "env-secret".into());
        configuration.headers.insert("Authorization".into(), "Bearer header-secret".into());

        let debug = format!("{configuration:?}");

        assert!(debug.contains("GITHUB_TOKEN"), "{debug}");
        assert!(debug.contains("Authorization"), "{debug}");
        assert!(!debug.contains("env-secret"), "{debug}");
        assert!(!debug.contains("header-secret"), "{debug}");
    }
}
