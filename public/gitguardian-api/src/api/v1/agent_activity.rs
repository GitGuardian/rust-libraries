use bytes::Bytes;
use http::{Method, Request, Response, StatusCode};
use serde::Serialize;

use crate::error::{ApiError, BuildError};
use crate::models::agent_activity::{AgentActivityRecord, AgentActivityResult};
use crate::models::ai_discovery::{AiDiscovery, UserInfo};
use crate::models::mcp_activity::{McpActivity, McpActivityBulkResult, McpActivityVerdict};
use crate::util::json::{expect_json, json_body};
use crate::{ApiCall, ApiConfig};

/// Send the AI agents and MCP servers found on a machine.
///
/// `POST /v1/agent-activity/discovery`, answering `200` with the discovery, where the
/// API has set the display name of the servers it knows.
#[derive(Clone, Debug, PartialEq)]
pub struct SendAiDiscovery {
    pub discovery: AiDiscovery,
}

impl SendAiDiscovery {
    pub fn new(discovery: AiDiscovery) -> Self {
        Self { discovery }
    }
}

impl ApiCall for SendAiDiscovery {
    type Output = AiDiscovery;

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("agent-activity/discovery")?;
        json_body(config.request(Method::POST, &url), &self.discovery)
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_json(response, StatusCode::OK)
    }
}

/// Log one call of an MCP tool by an AI agent, and get the verdict of the MCP
/// policies of the workspace on it.
///
/// `POST /v1/agent-activity/mcp-activity`, answering `200` with the verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogMcpActivity {
    pub activity: McpActivity,
}

impl LogMcpActivity {
    pub fn new(activity: McpActivity) -> Self {
        Self { activity }
    }
}

impl ApiCall for LogMcpActivity {
    type Output = McpActivityVerdict;

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("agent-activity/mcp-activity")?;
        json_body(config.request(Method::POST, &url), &self.activity)
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_json(response, StatusCode::OK)
    }
}

/// Body of a request that logs MCP activities.
#[derive(Clone, Debug, Serialize)]
struct LogMcpActivitiesBody<'a> {
    activities: &'a [McpActivity],
}

/// Log calls of MCP tools by AI agents, in one batch.
///
/// `POST /v1/agent-activity/mcp-activity/bulk`, answering `200` with the number of
/// activities the API stored, had stored before, and skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogMcpActivities {
    pub activities: Vec<McpActivity>,
}

impl LogMcpActivities {
    pub fn new(activities: Vec<McpActivity>) -> Self {
        Self { activities }
    }
}

impl ApiCall for LogMcpActivities {
    type Output = McpActivityBulkResult;

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("agent-activity/mcp-activity/bulk")?;
        json_body(
            config.request(Method::POST, &url),
            &LogMcpActivitiesBody { activities: &self.activities },
        )
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_json(response, StatusCode::OK)
    }
}

/// Body of an agent activity request.
#[derive(Clone, Debug, Serialize)]
struct SendAgentActivityBody<'a> {
    events: &'a [AgentActivityRecord],
    user: &'a UserInfo,
}

/// Send activity records of AI agents.
///
/// The API scans the content of the records for secrets and removes them before
/// storing the records. It attributes the records to the machine of `user`. It refuses
/// the whole batch when one record lacks a field.
///
/// `POST /v1/agent-activity/activity`, answering `200` with the number of records the
/// API stored and dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendAgentActivity {
    pub events: Vec<AgentActivityRecord>,
    pub user: UserInfo,
}

impl SendAgentActivity {
    pub fn new(events: Vec<AgentActivityRecord>, user: UserInfo) -> Self {
        Self { events, user }
    }
}

impl ApiCall for SendAgentActivity {
    type Output = AgentActivityResult;

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("agent-activity/activity")?;
        json_body(
            config.request(Method::POST, &url),
            &SendAgentActivityBody { events: &self.events, user: &self.user },
        )
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_json(response, StatusCode::OK)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::models::ai_discovery::AgentInfo;
    use crate::models::ai_discovery::mcp_configuration::McpConfiguration;
    use crate::models::ai_discovery::mcp_server::McpServer;
    use crate::models::ai_discovery::scope::McpScope;
    use crate::models::ai_discovery::transport::McpTransport;

    fn user() -> UserInfo {
        UserInfo::new("alice-laptop", "alice", "machine-id")
    }

    fn user_json() -> Value {
        json!({
            "hostname": "alice-laptop",
            "username": "alice",
            "machine_id": "machine-id",
            "user_email": null,
        })
    }

    fn response(status: StatusCode, body: Value) -> Response<Bytes> {
        Response::builder().status(status).body(Bytes::from(body.to_string())).unwrap()
    }

    fn discovery() -> AiDiscovery {
        let mut configuration =
            McpConfiguration::new("github", "cursor", McpScope::User, McpTransport::Stdio);
        configuration.command = Some("gh-mcp".into());
        let mut server = McpServer::new("github");
        server.configurations.push(configuration);
        let mut discovery = AiDiscovery::new(user(), 0.25);
        discovery.servers.push(server);
        discovery.agents.push(AgentInfo::new("cursor", false));
        discovery
    }

    /// GIVEN a discovery with one server and one agent
    /// WHEN building the discovery request
    /// THEN it posts the discovery as JSON to `/v1/agent-activity/discovery`, with
    /// `null` for each unknown value and empty lists and maps
    #[test]
    fn builds_discovery_request() {
        let config = ApiConfig::new("api-key").unwrap();

        let request = SendAiDiscovery::new(discovery()).build(&config).unwrap();

        assert_eq!(request.method(), Method::POST);
        assert_eq!(
            request.uri().to_string(),
            "https://api.gitguardian.com/v1/agent-activity/discovery"
        );
        let body: Value = serde_json::from_slice(request.body()).unwrap();
        assert_eq!(
            body,
            json!({
                "user": user_json(),
                "discovery_duration": 0.25,
                "servers": [{
                    "name": "github",
                    "display_name": null,
                    "tools": [],
                    "resources": [],
                    "prompts": [],
                    "configurations": [{
                        "name": "github",
                        "agent": "cursor",
                        "scope": "user",
                        "transport": "stdio",
                        "project": null,
                        "command": "gh-mcp",
                        "args": [],
                        "env": {},
                        "url": null,
                        "headers": {},
                    }],
                }],
                "agents": [{
                    "name": "cursor",
                    "hooks_installed": false,
                    "hooks_command": null,
                    "subscription_email": null,
                }],
            })
        );
    }

    /// GIVEN a discovery answer that names the server and has fields the model does not
    /// know
    /// WHEN parsing it
    /// THEN the server has its display name and the unknown fields are ignored
    #[test]
    fn parses_discovery_answer() {
        let mut expected = discovery();
        for server in &mut expected.servers {
            server.display_name = Some("GitHub".into());
        }
        let mut body = serde_json::to_value(&expected).unwrap();
        let server = body.pointer_mut("/servers/0").and_then(Value::as_object_mut).unwrap();
        server.insert("id".into(), json!(42));

        let answer = SendAiDiscovery::new(discovery()).parse(response(StatusCode::OK, body));

        assert_eq!(answer.unwrap(), expected);
    }

    /// GIVEN a discovery answer with an error status
    /// WHEN parsing it
    /// THEN it is a status error that holds the detail
    #[test]
    fn parses_discovery_error() {
        let answer = SendAiDiscovery::new(discovery())
            .parse(response(StatusCode::FORBIDDEN, json!({"detail": "Missing scope"})));

        let ApiError::Status { status, detail } = answer.unwrap_err() else {
            panic!("expected a status error");
        };
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(detail.contains("Missing scope"), "{detail}");
    }

    fn mcp_activity() -> McpActivity {
        McpActivity::new(
            user(),
            "get_repo",
            "github",
            "claude-code",
            "claude-sonnet-4-5",
            "/srv/app",
            Map::new(),
        )
    }

    /// GIVEN one MCP activity
    /// WHEN building the request that logs it
    /// THEN it posts the activity itself as JSON to `/v1/agent-activity/mcp-activity`
    #[test]
    fn builds_mcp_activity_request() {
        let config = ApiConfig::new("api-key").unwrap();

        let request = LogMcpActivity::new(mcp_activity()).build(&config).unwrap();

        assert_eq!(request.method(), Method::POST);
        assert_eq!(
            request.uri().to_string(),
            "https://api.gitguardian.com/v1/agent-activity/mcp-activity"
        );
        let body: Value = serde_json::from_slice(request.body()).unwrap();
        assert_eq!(body, serde_json::to_value(mcp_activity()).unwrap());
    }

    /// GIVEN verdicts that allow and refuse the call
    /// WHEN parsing them
    /// THEN each holds the decision and its reason
    #[yare::parameterized(
        allowed = { json!({"allowed": true, "reason": ""}), true, "" },
        refused = {
            json!({"allowed": false, "reason": "Blocked by policy"}),
            false,
            "Blocked by policy",
        },
    )]
    fn parses_mcp_activity_answer(body: Value, allowed: bool, reason: &str) {
        let answer = LogMcpActivity::new(mcp_activity()).parse(response(StatusCode::OK, body));

        assert_eq!(answer.unwrap(), McpActivityVerdict { allowed, reason: reason.into() });
    }

    /// GIVEN a verdict answer with an error status
    /// WHEN parsing it
    /// THEN it is a status error that holds the detail
    #[test]
    fn parses_mcp_activity_error() {
        let answer = LogMcpActivity::new(mcp_activity())
            .parse(response(StatusCode::UNAUTHORIZED, json!({"detail": "Invalid API key."})));

        let ApiError::Status { status, detail } = answer.unwrap_err() else {
            panic!("expected a status error");
        };
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(detail.contains("Invalid API key."), "{detail}");
    }

    /// GIVEN one MCP activity
    /// WHEN building the bulk request
    /// THEN it posts the activities as JSON to `/v1/agent-activity/mcp-activity/bulk`
    #[test]
    fn builds_mcp_activities_request() {
        let config = ApiConfig::new("api-key").unwrap();
        let activity = mcp_activity();

        let request = LogMcpActivities::new(vec![activity.clone()]).build(&config).unwrap();

        assert_eq!(request.method(), Method::POST);
        assert_eq!(
            request.uri().to_string(),
            "https://api.gitguardian.com/v1/agent-activity/mcp-activity/bulk"
        );
        let body: Value = serde_json::from_slice(request.body()).unwrap();
        assert_eq!(body, json!({"activities": [serde_json::to_value(activity).unwrap()]}));
    }

    /// GIVEN a bulk answer
    /// WHEN parsing it
    /// THEN it holds the counts of the API
    #[test]
    fn parses_mcp_activities_answer() {
        let answer = LogMcpActivities::new(Vec::new())
            .parse(response(StatusCode::OK, json!({"ingested": 2, "duplicates": 1, "skipped": 3})));

        assert_eq!(
            answer.unwrap(),
            McpActivityBulkResult { ingested: 2, duplicates: 1, skipped: 3 }
        );
    }

    /// GIVEN one activity record
    /// WHEN building the agent activity request
    /// THEN it posts the record with its five fields and the user as JSON to
    /// `/v1/agent-activity/activity`
    #[test]
    fn builds_agent_activity_request() {
        let config = ApiConfig::new("api-key").unwrap();
        let record = AgentActivityRecord::new(
            "claude-code",
            "5_session_transcript",
            "projects/-srv-app/session-1.jsonl",
            "0000000",
            "{\"type\":\"assistant\"}",
        );

        let request = SendAgentActivity::new(vec![record], user()).build(&config).unwrap();

        assert_eq!(request.method(), Method::POST);
        assert_eq!(
            request.uri().to_string(),
            "https://api.gitguardian.com/v1/agent-activity/activity"
        );
        let body: Value = serde_json::from_slice(request.body()).unwrap();
        assert_eq!(
            body,
            json!({
                "events": [{
                    "agent_name": "claude-code",
                    "source_kind": "5_session_transcript",
                    "source_path": "projects/-srv-app/session-1.jsonl",
                    "record_offset": "0000000",
                    "content": "{\"type\":\"assistant\"}",
                }],
                "user": user_json(),
            })
        );
    }

    /// GIVEN agent activity answers with and without the dropped count
    /// WHEN parsing them
    /// THEN a missing count is `0`
    #[yare::parameterized(
        with_dropped = { json!({"ingested": 2, "duplicates": 0, "dropped": 1}), 1 },
        without_dropped = { json!({"ingested": 2}), 0 },
    )]
    fn parses_agent_activity_answer(body: Value, dropped: u64) {
        let answer =
            SendAgentActivity::new(Vec::new(), user()).parse(response(StatusCode::OK, body));

        assert_eq!(answer.unwrap(), AgentActivityResult { ingested: 2, dropped });
    }
}
