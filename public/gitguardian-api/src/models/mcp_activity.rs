use std::fmt;

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::models::ai_discovery::UserInfo;

/// Call of an MCP tool by an AI agent.
#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpActivity {
    pub user: UserInfo,
    /// Name of the tool.
    pub tool: String,
    /// Name of the MCP server that offers the tool.
    pub server: String,
    /// Name of the agent, for example `claude-code`.
    pub agent: String,
    /// Model that called the tool.
    pub model: String,
    /// Working directory of the agent.
    pub cwd: String,
    /// Arguments of the call.
    pub input: Map<String, Value>,
    /// Time of the call, or `None` when it is unknown. Sent in ISO 8601, with
    /// microseconds when the time has a fraction of a second, or as `null`.
    #[serde(serialize_with = "serialize_timestamp")]
    pub timestamp: Option<DateTime<FixedOffset>>,
}

/// Leaves out `input`, which may hold secrets the agent passed to the tool.
impl fmt::Debug for McpActivity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("McpActivity")
            .field("user", &self.user)
            .field("tool", &self.tool)
            .field("server", &self.server)
            .field("agent", &self.agent)
            .field("model", &self.model)
            .field("cwd", &self.cwd)
            .field("timestamp", &self.timestamp)
            .finish_non_exhaustive()
    }
}

impl McpActivity {
    pub fn new(
        user: UserInfo,
        tool: impl Into<String>,
        server: impl Into<String>,
        agent: impl Into<String>,
        model: impl Into<String>,
        cwd: impl Into<String>,
        input: Map<String, Value>,
    ) -> Self {
        Self {
            user,
            tool: tool.into(),
            server: server.into(),
            agent: agent.into(),
            model: model.into(),
            cwd: cwd.into(),
            input,
            timestamp: None,
        }
    }
}

/// What the API did with a batch of [`McpActivity`].
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpActivityBulkResult {
    /// Activities the API stored.
    pub ingested: u64,
    /// Activities the API had stored before.
    pub duplicates: u64,
    /// Activities the API did not store.
    pub skipped: u64,
}

/// What the MCP policies of the workspace decide about one [`McpActivity`].
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpActivityVerdict {
    /// Whether the agent may call the tool.
    pub allowed: bool,
    /// Why the call is refused, empty when it is allowed.
    pub reason: String,
}

fn serialize_timestamp<S: Serializer>(
    timestamp: &Option<DateTime<FixedOffset>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let Some(timestamp) = timestamp else {
        return serializer.serialize_none();
    };
    let format = if timestamp.timestamp_subsec_micros() == 0 {
        "%Y-%m-%dT%H:%M:%S%:z"
    } else {
        "%Y-%m-%dT%H:%M:%S%.6f%:z"
    };
    serializer.serialize_str(&timestamp.format(format).to_string())
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use yare::parameterized;

    use super::*;

    fn activity(timestamp: Option<&str>) -> McpActivity {
        let mut activity = McpActivity::new(
            UserInfo::new("alice-laptop", "alice", "machine-id"),
            "get_repo",
            "github",
            "claude-code",
            "claude-sonnet-4-5",
            "/srv/app",
            Map::from_iter([("repo".to_owned(), json!("app"))]),
        );
        activity.timestamp = timestamp.map(|text| DateTime::parse_from_rfc3339(text).unwrap());
        activity
    }

    /// GIVEN an activity whose input holds a token
    /// WHEN formatting it with `Debug`
    /// THEN the output names the tool and leaves out the input
    #[test]
    fn debug_leaves_out_the_input() {
        let mut activity = activity(None);
        activity.input.insert("token".to_owned(), json!("secret-value"));

        let debug = format!("{activity:?}");

        assert!(debug.contains("get_repo"), "{debug}");
        assert!(!debug.contains("secret-value"), "{debug}");
    }

    /// GIVEN an activity with a time
    /// WHEN serializing it
    /// THEN the time is in ISO 8601 with its offset, and with microseconds only when it
    /// has a fraction of a second
    #[parameterized(
        utc = { "2026-01-02T10:00:01Z", "2026-01-02T10:00:01+00:00" },
        offset = { "2026-01-02T10:00:01-05:00", "2026-01-02T10:00:01-05:00" },
        milliseconds = { "2026-01-02T10:00:01.123Z", "2026-01-02T10:00:01.123000+00:00" },
        nanoseconds = { "2026-01-02T10:00:01.123456789Z", "2026-01-02T10:00:01.123456+00:00" },
    )]
    fn serializes_timestamp(timestamp: &str, expected: &str) {
        let value = serde_json::to_value(activity(Some(timestamp))).unwrap();

        assert_eq!(value.get("timestamp").unwrap(), expected);
    }

    /// GIVEN an activity without a time
    /// WHEN serializing it
    /// THEN every field is sent and the time is `null`
    #[test]
    fn serializes_activity_without_timestamp() {
        let value = serde_json::to_value(activity(None)).unwrap();

        assert_eq!(
            value,
            json!({
                "user": {
                    "hostname": "alice-laptop",
                    "username": "alice",
                    "machine_id": "machine-id",
                    "user_email": null,
                },
                "tool": "get_repo",
                "server": "github",
                "agent": "claude-code",
                "model": "claude-sonnet-4-5",
                "cwd": "/srv/app",
                "input": {"repo": "app"},
                "timestamp": null,
            })
        );
    }
}
