use bytes::Bytes;
use http::{Method, Request, Response, StatusCode};
use serde::Serialize;

use crate::error::{ApiError, BuildError};
use crate::models::oauth_token::OAuthToken;
use crate::util::json::{expect_json, form_body};
use crate::{ApiCall, ApiConfig};

/// Body of an OAuth token exchange request
#[derive(Clone, Debug, Serialize)]
struct CreateOAuthTokenBody<'a> {
    grant_type: &'a str,
    code: &'a str,
    redirect_uri: &'a str,
    client_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_secret: Option<&'a str>,
    code_verifier: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lifetime: Option<u32>,
}

/// Exchange an authorization code for an access token.
///
/// The request sends the headers of the [`ApiConfig`] but not its `Authorization`
/// header: the code and the PKCE verifier authenticate the exchange.
///
/// `POST /v1/oauth/token`, answering `200` Token successfully issued., `400` OAuth 2.0
/// error response or `401` OAuth 2.0 error response when client authentication fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateOAuthToken {
    /// The authorization code received from the authorization endpoint.
    pub code: String,
    /// Must match the `redirect_uri` used when requesting the authorization code.
    pub redirect_uri: String,
    /// The OAuth client identifier.
    pub client_id: String,
    /// The OAuth client secret. Required only for confidential clients.
    pub client_secret: Option<String>,
    /// PKCE code verifier ([RFC 7636](https://www.rfc-editor.org/rfc/rfc7636)) whose hash
    /// matches the `code_challenge` sent to the authorization endpoint.
    pub code_verifier: String,
    /// Optional name for the resulting personal access token.
    pub name: Option<String>,
    /// Optional lifetime of the resulting personal access token, in days. `0` means it
    /// never expires.
    pub lifetime: Option<u32>,
}

impl CreateOAuthToken {
    pub fn new(
        code: impl Into<String>,
        redirect_uri: impl Into<String>,
        client_id: impl Into<String>,
        code_verifier: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            redirect_uri: redirect_uri.into(),
            client_id: client_id.into(),
            client_secret: None,
            code_verifier: code_verifier.into(),
            name: None,
            lifetime: None,
        }
    }
}

impl ApiCall for CreateOAuthToken {
    type Output = OAuthToken;

    fn build(&self, config: &ApiConfig) -> Result<Request<Bytes>, BuildError> {
        let url = config.v1_endpoint("oauth/token")?;
        let mut builder = Request::builder().method(Method::POST).uri(url.as_str());
        if let Some(headers) = builder.headers_mut() {
            for (name, value) in config.headers() {
                headers.append(name, value.clone());
            }
        }
        form_body(
            builder,
            &CreateOAuthTokenBody {
                grant_type: "authorization_code",
                code: &self.code,
                redirect_uri: &self.redirect_uri,
                client_id: &self.client_id,
                client_secret: self.client_secret.as_deref(),
                code_verifier: &self.code_verifier,
                name: self.name.as_deref(),
                lifetime: self.lifetime,
            },
        )
    }

    fn parse(&self, response: Response<Bytes>) -> Result<Self::Output, ApiError> {
        expect_json(response, StatusCode::OK)
    }
}

#[cfg(test)]
mod tests {
    use http::HeaderValue;
    use http::header::{AUTHORIZATION, CONTENT_TYPE, USER_AGENT};

    use super::*;

    fn response(body: &str) -> Response<Bytes> {
        Response::builder().status(200).body(Bytes::from(body.to_owned())).expect("response")
    }

    /// GIVEN a configuration with an API key and a custom header
    /// WHEN building the token exchange request
    /// THEN it keeps the custom header and leaves out the `Authorization` header
    #[test]
    fn does_not_send_the_api_key() {
        let mut config = ApiConfig::new("key").expect("config");
        config.headers_mut().insert(USER_AGENT, HeaderValue::from_static("ggshield"));

        let request = CreateOAuthToken::new("code", "uri", "client", "verifier")
            .build(&config)
            .expect("request");

        assert_eq!(request.method(), Method::POST);
        assert_eq!(request.uri(), "https://api.gitguardian.com/v1/oauth/token");
        assert_eq!(request.headers()[USER_AGENT], "ggshield");
        assert!(request.headers().get(AUTHORIZATION).is_none());
    }

    /// GIVEN an exchange with a lifetime of 0 days and values to escape
    /// WHEN building the request
    /// THEN the body is form-encoded and sends the lifetime
    #[test]
    fn form_encodes_the_body() {
        let config = ApiConfig::new("key").expect("config");
        let mut call =
            CreateOAuthToken::new("c/d", "urn:ietf:wg:oauth:2.0:oob", "ggshield_oauth", "v~");
        call.name = Some("my token".to_owned());
        call.lifetime = Some(0);

        let request = call.build(&config).expect("request");

        assert_eq!(request.headers()[CONTENT_TYPE], "application/x-www-form-urlencoded");
        assert_eq!(
            request.body().as_ref(),
            b"grant_type=authorization_code&code=c%2Fd\
              &redirect_uri=urn%3Aietf%3Awg%3Aoauth%3A2.0%3Aoob&client_id=ggshield_oauth\
              &code_verifier=v%7E&name=my+token&lifetime=0"
        );
    }

    /// GIVEN the answer of an older self-hosted instance, without the OAuth fields
    /// WHEN parsing it
    /// THEN the token is read from `key`
    #[test]
    fn parses_an_answer_without_oauth_fields() {
        let body = r#"{"type": "personal_access_token", "name": "n", "account_id": 1,
            "expire_at": null, "scope": ["scan"], "key": "secret"}"#;

        let token = CreateOAuthToken::new("c", "u", "i", "v").parse(response(body)).expect("token");

        assert_eq!(token.access_token, None);
        assert_eq!(token.token_type, None);
        assert_eq!(token.key, "secret");
        assert!(!token.expire_at_downsized);
    }
}
