//! Tests of /v1/endpoints/registrations

use crate::common::assert_api_status;
use crate::common::fixture::register_endpoint;
use gitguardian_mock::MockServer;
use http::StatusCode;

#[cfg(feature = "ureq")]
mod ureq {
    use super::*;
    use crate::common::ureq::{client, client_preferring};

    #[test]
    /// GIVEN a machine and its OS users
    /// WHEN registering them
    /// THEN the registration succeeds
    fn registers_endpoint() {
        client(MockServer::shared())
            .send(&register_endpoint())
            .expect("registration should succeed");
    }

    #[test]
    /// GIVEN a workspace without endpoint registration
    /// WHEN registering a machine
    /// THEN the error holds the 404 status
    fn reports_unavailable_registration() {
        let error = client_preferring(MockServer::shared(), 404)
            .send(&register_endpoint())
            .expect_err("registration should be refused");

        assert_api_status(&error, StatusCode::NOT_FOUND, "Not found.");
    }
}

#[cfg(feature = "reqwest")]
mod reqwest {
    use super::*;
    use crate::common::reqwest::{client, client_preferring};

    #[tokio::test]
    /// GIVEN a machine and its OS users
    /// WHEN registering them
    /// THEN the registration succeeds
    async fn registers_endpoint() {
        client(MockServer::shared())
            .send(&register_endpoint())
            .await
            .expect("registration should succeed");
    }

    #[tokio::test]
    /// GIVEN a workspace without endpoint registration
    /// WHEN registering a machine
    /// THEN the error holds the 404 status
    async fn reports_unavailable_registration() {
        let error = client_preferring(MockServer::shared(), 404)
            .send(&register_endpoint())
            .await
            .expect_err("registration should be refused");

        assert_api_status(&error, StatusCode::NOT_FOUND, "Not found.");
    }
}
