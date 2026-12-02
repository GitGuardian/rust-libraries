use bytes::Bytes;
use http::{Method, Request, Response, StatusCode};
use serde::Serialize;

use crate::error::{ApiError, BuildError};
use crate::models::machine_token::MachineEnrollment;
use crate::util::json::{expect_json, json_body};
use crate::{ApiCall, ApiConfig};

#[derive(Clone, Debug, Serialize)]
struct EnrollMachineBody<'a> {
    machine_id: &'a str,
    hostname: &'a str,
    #[serde(rename = "os")]
    operating_system: &'a str,
    ggshield_version: &'a str,
    user_email: Option<&'a str>,
}

/// Enroll a machine and create a machine access token bound to it.
///
/// The call is authenticated with a service account token that has the `endpoints:enroll`
/// scope. When the enrollment is refused, [`ApiError::code`] returns the text of a
/// [`MachineAccessTokenErrorCode`](crate::models::machine_token::error_code::MachineAccessTokenErrorCode).
///
/// `POST /v1/machine-tokens/enroll`, answering `201` Machine enrolled, `400` Invalid data,
/// `401` Invalid API key, `403` Permission denied, machine blocked or machine access token
/// limit reached, `404` A workspace without access to machine access tokens or `409`
/// Machine already enrolled or another enrollment in progress.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnrollMachine {
    /// Identifier that the operating system provides for the machine.
    pub machine_id: String,
    pub hostname: String,
    pub operating_system: String,
    pub ggshield_version: String,
    /// Email of the main user of the machine.
    pub user_email: Option<String>,
}

impl EnrollMachine {
    pub fn new(
        machine_id: impl Into<String>,
        hostname: impl Into<String>,
        operating_system: impl Into<String>,
        ggshield_version: impl Into<String>,
    ) -> Self {
        Self {
            machine_id: machine_id.into(),
            hostname: hostname.into(),
            operating_system: operating_system.into(),
            ggshield_version: ggshield_version.into(),
            user_email: None,
        }
    }
}

impl ApiCall for EnrollMachine {
    type Output = MachineEnrollment;

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("machine-tokens/enroll")?;
        json_body(
            config.request(Method::POST, &url),
            &EnrollMachineBody {
                machine_id: &self.machine_id,
                hostname: &self.hostname,
                operating_system: &self.operating_system,
                ggshield_version: &self.ggshield_version,
                user_email: self.user_email.as_deref(),
            },
        )
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_json(response, StatusCode::CREATED)
    }
}
