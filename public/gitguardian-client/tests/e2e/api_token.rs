//! Tests of /v1/api_tokens

use crate::common::assert_api_code;
use crate::common::fixture::{
    MACHINE_ID, create_api_token, list_api_tokens, renew_machine_access_token, retrieve_api_token,
    retrieve_current_api_token, revoke_api_token, revoke_current_api_token,
};
use gitguardian_api::http::{HeaderMap, HeaderValue};
use gitguardian_api::models::machine_token::error_code::MachineAccessTokenErrorCode;
use gitguardian_mock::{MockServer, prefer};

fn machine_id() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("ggshield-machine-id", HeaderValue::from_static(MACHINE_ID));
    headers
}

fn machine_id_preferring_blocked() -> HeaderMap {
    let preference = format!("{}, {}", prefer::code(403), prefer::example("machine_blocked"));
    let mut headers = machine_id();
    headers.insert(prefer::HEADER, HeaderValue::from_str(&preference).unwrap());
    headers
}

#[cfg(feature = "ureq")]
mod ureq {
    use super::*;
    use crate::common::ureq::client;

    #[test]
    /// GIVEN a valid api key
    /// WHEN retrieving the details of the current token
    /// THEN the token is returned
    fn retrieves_current_api_token() {
        let token = client(MockServer::shared())
            .send(&retrieve_current_api_token())
            .expect("current token retrieval should succeed");

        assert!(!token.name.is_empty());
    }

    #[test]
    /// GIVEN a token id
    /// WHEN retrieving the details of that token
    /// THEN the token is returned
    fn retrieves_api_token() {
        let token = client(MockServer::shared())
            .send(&retrieve_api_token())
            .expect("token retrieval should succeed");

        assert!(!token.name.is_empty());
    }

    #[test]
    /// GIVEN pagination and filter parameters
    /// WHEN listing the workspace tokens
    /// THEN a page of tokens is returned
    fn lists_api_tokens() {
        let page = client(MockServer::shared())
            .send(&list_api_tokens())
            .expect("token listing should succeed");

        assert!(!page.items.is_empty());
        assert!(page.items.iter().all(|token| !token.name.is_empty()));
    }

    #[test]
    /// GIVEN a name, a type, scopes and a lifetime
    /// WHEN creating a token
    /// THEN the created token and its clear text key are returned
    fn creates_api_token() {
        let created = client(MockServer::shared())
            .send(&create_api_token())
            .expect("token creation should succeed");

        assert!(!created.key.is_empty());
        assert!(!created.token.name.is_empty());
        assert!(!created.token.scopes.is_empty());
    }

    #[test]
    /// GIVEN a machine access token and the identifier of its machine
    /// WHEN renewing the token
    /// THEN the new machine access token and its clear text key are returned
    fn renews_machine_access_token() {
        let created = client(MockServer::shared())
            .send_with_headers(&renew_machine_access_token(), &machine_id())
            .expect("renewal should succeed");

        assert!(!created.key.is_empty());
    }

    #[test]
    /// GIVEN a machine that a workspace admin blocked
    /// WHEN renewing its machine access token
    /// THEN the error holds the `machine_blocked` code
    fn reports_blocked_machine() {
        let error = client(MockServer::shared())
            .send_with_headers(&renew_machine_access_token(), &machine_id_preferring_blocked())
            .expect_err("renewal should be refused");

        assert_api_code(&error, &MachineAccessTokenErrorCode::MachineBlocked);
    }

    #[test]
    /// GIVEN a valid api key
    /// WHEN revoking the current token
    /// THEN the empty response is accepted
    fn revokes_current_api_token() {
        client(MockServer::shared())
            .send(&revoke_current_api_token())
            .expect("revocation should succeed");
    }

    #[test]
    /// GIVEN a token id
    /// WHEN revoking that token
    /// THEN the empty response is accepted
    fn revokes_api_token() {
        client(MockServer::shared()).send(&revoke_api_token()).expect("revocation should succeed");
    }
}

#[cfg(feature = "reqwest")]
mod reqwest {
    use super::*;
    use crate::common::reqwest::client;

    #[tokio::test]
    /// GIVEN a valid api key
    /// WHEN retrieving the details of the current token
    /// THEN the token is returned
    async fn retrieves_current_api_token() {
        let token = client(MockServer::shared())
            .send(&retrieve_current_api_token())
            .await
            .expect("current token retrieval should succeed");

        assert!(!token.name.is_empty());
    }

    #[tokio::test]
    /// GIVEN a token id
    /// WHEN retrieving the details of that token
    /// THEN the token is returned
    async fn retrieves_api_token() {
        let token = client(MockServer::shared())
            .send(&retrieve_api_token())
            .await
            .expect("token retrieval should succeed");

        assert!(!token.name.is_empty());
    }

    #[tokio::test]
    /// GIVEN pagination and filter parameters
    /// WHEN listing the workspace tokens
    /// THEN a page of tokens is returned
    async fn lists_api_tokens() {
        let page = client(MockServer::shared())
            .send(&list_api_tokens())
            .await
            .expect("token listing should succeed");

        assert!(!page.items.is_empty());
    }

    #[tokio::test]
    /// GIVEN a name, a type, scopes and a lifetime
    /// WHEN creating a token
    /// THEN the created token and its clear text key are returned
    async fn creates_api_token() {
        let created = client(MockServer::shared())
            .send(&create_api_token())
            .await
            .expect("token creation should succeed");

        assert!(!created.key.is_empty());
    }

    #[tokio::test]
    /// GIVEN a machine access token and the identifier of its machine
    /// WHEN renewing the token
    /// THEN the new machine access token and its clear text key are returned
    async fn renews_machine_access_token() {
        let created = client(MockServer::shared())
            .send_with_headers(&renew_machine_access_token(), &machine_id())
            .await
            .expect("renewal should succeed");

        assert!(!created.key.is_empty());
    }

    #[tokio::test]
    /// GIVEN a machine that a workspace admin blocked
    /// WHEN renewing its machine access token
    /// THEN the error holds the `machine_blocked` code
    async fn reports_blocked_machine() {
        let error = client(MockServer::shared())
            .send_with_headers(&renew_machine_access_token(), &machine_id_preferring_blocked())
            .await
            .expect_err("renewal should be refused");

        assert_api_code(&error, &MachineAccessTokenErrorCode::MachineBlocked);
    }

    #[tokio::test]
    /// GIVEN a token id
    /// WHEN revoking that token
    /// THEN the empty response is accepted
    async fn revokes_api_token() {
        client(MockServer::shared())
            .send(&revoke_api_token())
            .await
            .expect("revocation should succeed");
    }
}
