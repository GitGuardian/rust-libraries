//! Tests of caller-supplied headers

use crate::common::assert_api_status;
use crate::common::fixture::retrieve_quotas;
use gitguardian_api::ApiConfig;
use gitguardian_api::http::{HeaderMap, HeaderValue};
use gitguardian_mock::{MockServer, prefer};
use http::StatusCode;

fn preferring(status: u16) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(prefer::HEADER, HeaderValue::from_str(&prefer::code(status)).unwrap());
    headers
}

fn config_preferring(server: &MockServer, status: u16) -> ApiConfig {
    let mut config = crate::common::config(server);
    *config.headers_mut() = preferring(status);
    config
}

fn request_id() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x-request-id", HeaderValue::from_static("3f2a"));
    headers
}

#[cfg(feature = "ureq")]
mod ureq {
    use super::*;
    use gitguardian_client::ureq::Client;

    #[test]
    fn sends_headers_of_the_config() {
        let server = MockServer::shared();

        let error = Client::new(config_preferring(server, 401))
            .send(&retrieve_quotas())
            .expect_err("the preferred status should be returned");

        assert_api_status(&error, StatusCode::UNAUTHORIZED, "Invalid API key");
    }

    #[test]
    fn sends_no_headers_of_an_untouched_config() {
        let server = MockServer::shared();

        Client::new(crate::common::config(server))
            .send(&retrieve_quotas())
            .expect("quota retrieval should succeed");
    }

    #[test]
    fn sends_headers_of_the_call() {
        let server = MockServer::shared();

        let error = Client::new(crate::common::config(server))
            .send_with_headers(&retrieve_quotas(), &preferring(401))
            .expect_err("the preferred status should be returned");

        assert_api_status(&error, StatusCode::UNAUTHORIZED, "Invalid API key");
    }

    #[test]
    fn headers_of_the_call_replace_those_of_the_config() {
        let server = MockServer::shared();

        Client::new(config_preferring(server, 401))
            .send_with_headers(&retrieve_quotas(), &preferring(200))
            .expect("the status preferred by the call should be returned");
    }

    #[test]
    fn headers_of_the_call_keep_other_headers_of_the_config() {
        let server = MockServer::shared();

        let error = Client::new(config_preferring(server, 401))
            .send_with_headers(&retrieve_quotas(), &request_id())
            .expect_err("the status preferred by the config should be returned");

        assert_api_status(&error, StatusCode::UNAUTHORIZED, "Invalid API key");
    }
}

#[cfg(feature = "reqwest")]
mod reqwest {
    use super::*;
    use gitguardian_client::reqwest::Client;

    #[tokio::test]
    async fn sends_headers_of_the_config() {
        let server = MockServer::shared();

        let error = Client::new(config_preferring(server, 401))
            .send(&retrieve_quotas())
            .await
            .expect_err("the preferred status should be returned");

        assert_api_status(&error, StatusCode::UNAUTHORIZED, "Invalid API key");
    }

    #[tokio::test]
    async fn sends_no_headers_of_an_untouched_config() {
        let server = MockServer::shared();

        Client::new(crate::common::config(server))
            .send(&retrieve_quotas())
            .await
            .expect("quota retrieval should succeed");
    }

    #[tokio::test]
    async fn sends_headers_of_the_call() {
        let server = MockServer::shared();

        let error = Client::new(crate::common::config(server))
            .send_with_headers(&retrieve_quotas(), &preferring(401))
            .await
            .expect_err("the preferred status should be returned");

        assert_api_status(&error, StatusCode::UNAUTHORIZED, "Invalid API key");
    }

    #[tokio::test]
    async fn headers_of_the_call_replace_those_of_the_config() {
        let server = MockServer::shared();

        Client::new(config_preferring(server, 401))
            .send_with_headers(&retrieve_quotas(), &preferring(200))
            .await
            .expect("the status preferred by the call should be returned");
    }

    #[tokio::test]
    async fn headers_of_the_call_keep_other_headers_of_the_config() {
        let server = MockServer::shared();

        let error = Client::new(config_preferring(server, 401))
            .send_with_headers(&retrieve_quotas(), &request_id())
            .await
            .expect_err("the status preferred by the config should be returned");

        assert_api_status(&error, StatusCode::UNAUTHORIZED, "Invalid API key");
    }
}
