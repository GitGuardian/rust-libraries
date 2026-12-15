use bytes::Bytes;
use http::{Method, Request, Response, StatusCode};
use serde::Serialize;

use crate::error::{ApiError, BuildError};
use crate::util::json::{expect_no_content, json_body};
use crate::{ApiCall, ApiConfig};

/// Most users the API accepts in one [`RegisterEndpoint`] request.
pub const MAX_USERS: usize = 200;

/// AI agent of an OS user, and the state of its ggshield hooks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EndpointAgent {
    /// Name of the agent, for example `claude-code`.
    pub name: String,
    /// Whether the ggshield hooks are installed for the agent.
    pub hooks_installed: bool,
    /// Command that the hooks run, or `None` when it is unknown. Sent as `null`.
    pub hooks_command: Option<String>,
}

impl EndpointAgent {
    pub fn new(
        name: impl Into<String>,
        hooks_installed: bool,
        hooks_command: Option<String>,
    ) -> Self {
        Self { name: name.into(), hooks_installed, hooks_command }
    }
}

/// OS user of a registered machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EndpointUser {
    /// OS-level username on the machine.
    pub username: String,
    /// AI agents of the user, or `None` when they were not inspected. The request leaves
    /// the field out for `None`, which the API reads as "not inspected". An empty list is
    /// sent as `[]`, which means "inspected, no agent".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents: Option<Vec<EndpointAgent>>,
}

impl EndpointUser {
    pub fn new(username: impl Into<String>) -> Self {
        Self { username: username.into(), agents: None }
    }

    /// Returns the user with `agents`, marked as inspected even when `agents` is empty.
    #[must_use]
    pub fn with_agents(mut self, agents: Vec<EndpointAgent>) -> Self {
        self.agents = Some(agents);
        self
    }
}

/// Body of an endpoint registration request.
#[derive(Clone, Debug, Serialize)]
struct RegisterEndpointBody<'a> {
    machine_id: &'a str,
    hostname: &'a str,
    users: &'a [EndpointUser],
}

/// Register a machine and its OS users as an endpoint.
///
/// The API accepts at most [`MAX_USERS`] users in one request. [`RegisterEndpoint::batches`]
/// splits a longer list into several requests.
///
/// `POST /v1/endpoints/registrations`. The API answers `204` when it registers the endpoint
/// and `404` when the workspace has no access to endpoint registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterEndpoint {
    /// Identifier that the operating system provides for the machine.
    pub machine_id: String,
    pub hostname: String,
    pub users: Vec<EndpointUser>,
}

impl RegisterEndpoint {
    pub fn new(
        machine_id: impl Into<String>,
        hostname: impl Into<String>,
        users: Vec<EndpointUser>,
    ) -> Self {
        Self { machine_id: machine_id.into(), hostname: hostname.into(), users }
    }

    /// Returns the requests that register `users`, at most [`MAX_USERS`] users each, in
    /// order. When `users` is empty, there is one request without users, so the machine is
    /// still registered.
    pub fn batches(
        machine_id: impl Into<String>,
        hostname: impl Into<String>,
        users: &[EndpointUser],
    ) -> Vec<Self> {
        let machine_id = machine_id.into();
        let hostname = hostname.into();
        if users.is_empty() {
            return vec![Self::new(machine_id, hostname, Vec::new())];
        }
        users
            .chunks(MAX_USERS)
            .map(|chunk| Self::new(machine_id.clone(), hostname.clone(), chunk.to_vec()))
            .collect()
    }
}

impl ApiCall for RegisterEndpoint {
    type Output = ();

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("endpoints/registrations")?;
        json_body(
            config.request(Method::POST, &url),
            &RegisterEndpointBody {
                machine_id: &self.machine_id,
                hostname: &self.hostname,
                users: &self.users,
            },
        )
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_no_content(response, StatusCode::NO_CONTENT)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn users(count: usize) -> Vec<EndpointUser> {
        (0..count).map(|index| EndpointUser::new(format!("user{index}"))).collect()
    }

    /// GIVEN a machine with two users
    /// WHEN building the registration request
    /// THEN it posts the machine and the users as JSON to `/v1/endpoints/registrations`
    #[test]
    fn builds_request() {
        let config = ApiConfig::new("api-key").unwrap();
        let call = RegisterEndpoint::new("machine-id", "alice-laptop", users(2));

        let request = call.build(&config).unwrap();

        assert_eq!(request.method(), Method::POST);
        assert_eq!(
            request.uri().to_string(),
            "https://api.gitguardian.com/v1/endpoints/registrations"
        );
        let body: Value = serde_json::from_slice(request.body()).unwrap();
        assert_eq!(
            body,
            json!({
                "machine_id": "machine-id",
                "hostname": "alice-laptop",
                "users": [{"username": "user0"}, {"username": "user1"}],
            })
        );
    }

    /// GIVEN a user with agents, an inspected user without agents and an uninspected user
    /// WHEN building the registration request
    /// THEN each agent is sent with its hooks state, an unknown command as `null`, the
    /// inspected user without agents has `"agents": []`, and the uninspected user has no
    /// `agents` field
    #[test]
    fn builds_request_with_agents() {
        let config = ApiConfig::new("api-key").unwrap();
        let alice = EndpointUser::new("alice").with_agents(vec![
            EndpointAgent::new("claude-code", true, Some("ggshield secret scan ai-hook".into())),
            EndpointAgent::new("cursor", false, None),
        ]);
        let call = RegisterEndpoint::new(
            "machine-id",
            "alice-laptop",
            vec![
                alice,
                EndpointUser::new("bob").with_agents(Vec::new()),
                EndpointUser::new("carol"),
            ],
        );

        let request = call.build(&config).unwrap();

        let body: Value = serde_json::from_slice(request.body()).unwrap();
        assert_eq!(
            body.get("users").unwrap(),
            &json!([
                {
                    "username": "alice",
                    "agents": [
                        {
                            "name": "claude-code",
                            "hooks_installed": true,
                            "hooks_command": "ggshield secret scan ai-hook",
                        },
                        {"name": "cursor", "hooks_installed": false, "hooks_command": null},
                    ],
                },
                {"username": "bob", "agents": []},
                {"username": "carol"},
            ])
        );
    }

    /// GIVEN a number of users
    /// WHEN splitting them into registration requests
    /// THEN each request holds at most 200 users, in order, and no user gives one empty request
    #[yare::parameterized(
        none = { 0, &[0] },
        one = { 1, &[1] },
        full = { 200, &[200] },
        one_more = { 201, &[200, 1] },
        three = { 450, &[200, 200, 50] },
    )]
    fn splits_users(count: usize, expected: &[usize]) {
        let batches = RegisterEndpoint::batches("machine-id", "alice-laptop", &users(count));

        let sizes: Vec<usize> = batches.iter().map(|batch| batch.users.len()).collect();
        assert_eq!(sizes, expected);
        let usernames: Vec<EndpointUser> =
            batches.into_iter().flat_map(|batch| batch.users).collect();
        assert_eq!(usernames, users(count));
    }

    /// GIVEN a registration response
    /// WHEN parsing it
    /// THEN `204` succeeds and `404` is a status error
    #[test]
    fn parses_response() {
        let call = RegisterEndpoint::new("machine-id", "alice-laptop", users(1));
        let response = |status| Response::builder().status(status).body(Bytes::new()).unwrap();

        assert!(call.parse(response(StatusCode::NO_CONTENT)).is_ok());
        let error = call.parse(response(StatusCode::NOT_FOUND)).unwrap_err();
        assert!(matches!(error, ApiError::Status { status: StatusCode::NOT_FOUND, .. }));
    }
}
