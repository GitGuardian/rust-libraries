use bytes::Bytes;
use http::header::{HeaderMap, HeaderName};
use http::{Request, Response};

use crate::error::{ApiError, BuildError};
use crate::{ApiCall, ApiConfig};

const APP_VERSION: HeaderName = HeaderName::from_static("x-app-version");
const SECRETS_ENGINE_VERSION: HeaderName = HeaderName::from_static("x-secrets-engine-version");

/// Versions the GitGuardian API reports in the headers of its responses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Versions {
    /// Value of the `X-App-Version` header.
    pub app_version: Option<String>,
    /// Value of the `X-Secrets-Engine-Version` header.
    pub secrets_engine_version: Option<String>,
}

impl Versions {
    /// A header that is missing or is not valid text gives `None`.
    pub fn from_headers(headers: &HeaderMap) -> Self {
        let read = |name: &HeaderName| {
            headers.get(name).and_then(|value| value.to_str().ok()).map(str::to_owned)
        };
        Self {
            app_version: read(&APP_VERSION),
            secrets_engine_version: read(&SECRETS_ENGINE_VERSION),
        }
    }
}

/// Adapter that returns the [`Versions`] of the response next to the result of the inner call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WithVersions<C>(pub C);

impl<C: ApiCall> ApiCall for WithVersions<C> {
    type Output = (Result<C::Output, ApiError>, Versions);

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        self.0.build(config)
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        let versions = Versions::from_headers(response.headers());
        Ok((self.0.parse(response), versions))
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;
    use http::header::HeaderValue;
    use yare::parameterized;

    use super::*;
    use crate::api::v1::health::CheckHealth;
    use crate::models::health_status::HealthStatus;

    fn health_response(headers: &[(&str, &[u8])], status: StatusCode) -> Response<Bytes> {
        let mut builder = Response::builder().status(status);
        for (name, value) in headers {
            builder = builder.header(*name, HeaderValue::from_bytes(value).unwrap());
        }
        builder.body(Bytes::from_static(br#"{"detail":"Valid API key."}"#)).unwrap()
    }

    /// GIVEN a response with some of the version headers
    /// WHEN parsing it through `WithVersions`
    /// THEN the result is the inner output next to the versions that were present
    #[parameterized(
        both = {
            &[("x-app-version", b"v2.1.0"), ("x-secrets-engine-version", b"2.140.0")],
            Some("v2.1.0"),
            Some("2.140.0"),
        },
        engine_only = { &[("x-secrets-engine-version", b"2.140.0")], None, Some("2.140.0") },
        none = { &[], None, None },
        not_text = { &[("x-app-version", b"\xff\xfe")], None, None },
    )]
    fn parses_versions(
        headers: &[(&str, &[u8])],
        app_version: Option<&str>,
        secrets_engine_version: Option<&str>,
    ) {
        let response = health_response(headers, StatusCode::OK);
        let (health, versions) = WithVersions(CheckHealth).parse(response).unwrap();
        assert_eq!(health.unwrap(), HealthStatus { detail: "Valid API key.".to_owned() });
        assert_eq!(
            versions,
            Versions {
                app_version: app_version.map(str::to_owned),
                secrets_engine_version: secrets_engine_version.map(str::to_owned),
            }
        );
    }

    /// GIVEN a response with the version headers that the inner call rejects
    /// WHEN parsing it through `WithVersions`
    /// THEN the result is the error of the inner call next to the versions
    #[test]
    fn returns_the_versions_next_to_the_inner_error() {
        let response = health_response(
            &[("x-app-version", b"v2.1.0"), ("x-secrets-engine-version", b"2.140.0")],
            StatusCode::UNAUTHORIZED,
        );
        let (health, versions) = WithVersions(CheckHealth).parse(response).unwrap();
        assert!(matches!(health, Err(ApiError::Status { status: StatusCode::UNAUTHORIZED, .. })));
        assert_eq!(
            versions,
            Versions {
                app_version: Some("v2.1.0".to_owned()),
                secrets_engine_version: Some("2.140.0".to_owned()),
            }
        );
    }
}
