use bytes::Bytes;
use http::{Method, Request, Response, StatusCode};

use crate::error::{ApiError, BuildError};
use crate::models::token_details::TokenDetails;
use crate::util::json::{expect_json, expect_no_content};
use crate::{ApiCall, ApiConfig};

/// Retrieve details of the API key the call is authenticated with.
///
/// `GET /v1/token`, answering `200` Token details or `401` Invalid API key. The public
/// OpenAPI specification does not document this endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RetrieveTokenDetails;

impl ApiCall for RetrieveTokenDetails {
    type Output = TokenDetails;

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("token")?;
        Ok(config.request(Method::GET, &url).body(Bytes::new())?)
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_json(response, StatusCode::OK)
    }
}

/// Revoke the API key the call is authenticated with.
///
/// A service account token or a machine access token cannot revoke itself, so the call
/// fails for them.
///
/// `POST /v1/token/revoke`, answering `204` Token revoked, `401` Invalid API key or `403`
/// The token cannot revoke itself. The public OpenAPI specification does not document
/// this endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RevokeToken;

impl ApiCall for RevokeToken {
    type Output = ();

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("token/revoke")?;
        Ok(config.request(Method::POST, &url).body(Bytes::new())?)
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_no_content(response, StatusCode::NO_CONTENT)
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use http::header::AUTHORIZATION;

    use super::*;

    fn response(status: u16, body: &str) -> Response<Bytes> {
        Response::builder().status(status).body(Bytes::from(body.to_owned())).expect("response")
    }

    /// GIVEN an API key
    /// WHEN building the token details request
    /// THEN it is a `GET /v1/token` authenticated with the key
    #[test]
    fn builds_the_request() {
        let config = ApiConfig::new("key").expect("config");

        let request = RetrieveTokenDetails.build(&config).expect("request");

        assert_eq!(request.method(), Method::GET);
        assert_eq!(request.uri(), "https://api.gitguardian.com/v1/token");
        assert_eq!(request.headers()[AUTHORIZATION], "Token key");
    }

    /// GIVEN the answer of `GET /v1/token`, with fields the type does not read
    /// WHEN parsing it
    /// THEN the details keep the offset of the expiry date
    #[test]
    fn parses_the_details() {
        let body = r#"{"account_id": 1, "name": "n", "type": "personal_access_token",
            "expire_at": "2099-06-15T23:30:00-05:00", "scope": ["scan"], "extra": 1}"#;

        let details = RetrieveTokenDetails.parse(response(200, body)).expect("details");

        assert_eq!(
            details,
            TokenDetails {
                account_id: 1,
                name: "n".into(),
                token_type: "personal_access_token".into(),
                expire_at: Some(
                    DateTime::parse_from_rfc3339("2099-06-15T23:30:00-05:00").expect("date")
                ),
                scope: vec!["scan".into()],
            }
        );
    }

    /// GIVEN the answer of `GET /v1/token` for a token that never expires
    /// WHEN parsing it
    /// THEN the expiry date and the scopes are empty
    #[test]
    fn parses_a_token_without_expiry() {
        let body = r#"{"account_id": 1, "name": "n", "type": "personal_access_token",
            "expire_at": null}"#;

        let details = RetrieveTokenDetails.parse(response(200, body)).expect("details");

        assert_eq!(details.expire_at, None);
        assert!(details.scope.is_empty());
    }

    /// GIVEN a rejected API key
    /// WHEN parsing the answer
    /// THEN the call fails with the status
    #[test]
    fn rejects_an_invalid_key() {
        let error = RetrieveTokenDetails
            .parse(response(401, r#"{"detail": "Invalid API key."}"#))
            .expect_err("rejected key");

        assert!(
            matches!(error, ApiError::Status { status, .. } if status == StatusCode::UNAUTHORIZED)
        );
    }

    /// GIVEN an API key
    /// WHEN building the revocation request
    /// THEN it is an empty `POST /v1/token/revoke` authenticated with the key
    #[test]
    fn builds_the_revocation_request() {
        let config = ApiConfig::new("key").expect("config");

        let request = RevokeToken.build(&config).expect("request");

        assert_eq!(request.method(), Method::POST);
        assert_eq!(request.uri(), "https://api.gitguardian.com/v1/token/revoke");
        assert_eq!(request.headers()[AUTHORIZATION], "Token key");
        assert!(request.body().is_empty());
    }

    /// GIVEN the `204` answer of `POST /v1/token/revoke`
    /// WHEN parsing it
    /// THEN the revocation succeeds
    #[test]
    fn accepts_the_revocation() {
        RevokeToken.parse(response(204, "")).expect("revocation");
    }

    /// GIVEN a service account token
    /// WHEN parsing the answer to its revocation
    /// THEN the call fails with the status
    #[test]
    fn rejects_a_token_that_cannot_revoke_itself() {
        let body = r#"{"detail": "A service account token cannot revoke itself."}"#;

        let error = RevokeToken.parse(response(403, body)).expect_err("forbidden revocation");

        assert!(
            matches!(error, ApiError::Status { status, .. } if status == StatusCode::FORBIDDEN)
        );
    }

    /// GIVEN a `200` answer to the revocation
    /// WHEN parsing it
    /// THEN the call fails, since only `204` confirms the revocation
    #[test]
    fn rejects_an_unexpected_success_status() {
        let error = RevokeToken.parse(response(200, "{}")).expect_err("unexpected status");

        assert!(matches!(error, ApiError::Status { status, .. } if status == StatusCode::OK));
    }
}
