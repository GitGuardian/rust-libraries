//! Tests of /v1/machine-tokens

use crate::common::assert_api_code;
use crate::common::fixture::enroll_machine;
use gitguardian_api::models::machine_token::error_code::MachineAccessTokenErrorCode;
use gitguardian_mock::MockServer;

#[cfg(feature = "ureq")]
mod ureq {
    use super::*;
    use crate::common::ureq::{client, client_preferring};

    #[test]
    /// GIVEN a machine
    /// WHEN enrolling it
    /// THEN the new machine access token and its clear text key are returned
    fn enrolls_machine() {
        let enrollment = client(MockServer::shared())
            .send(&enroll_machine())
            .expect("enrollment should succeed");

        assert!(!enrollment.key.is_empty());
        assert!(!enrollment.scopes.is_empty());
    }

    #[test]
    /// GIVEN a machine that is already enrolled
    /// WHEN enrolling it
    /// THEN the error holds the code of the refusal
    fn reports_code_of_refused_enrollment() {
        let error = client_preferring(MockServer::shared(), 409)
            .send(&enroll_machine())
            .expect_err("enrollment should be refused");

        assert_api_code(&error, &MachineAccessTokenErrorCode::MachineAlreadyEnrolled);
    }
}

#[cfg(feature = "reqwest")]
mod reqwest {
    use super::*;
    use crate::common::reqwest::{client, client_preferring};

    #[tokio::test]
    /// GIVEN a machine
    /// WHEN enrolling it
    /// THEN the new machine access token and its clear text key are returned
    async fn enrolls_machine() {
        let enrollment = client(MockServer::shared())
            .send(&enroll_machine())
            .await
            .expect("enrollment should succeed");

        assert!(!enrollment.key.is_empty());
    }

    #[tokio::test]
    /// GIVEN a machine that is already enrolled
    /// WHEN enrolling it
    /// THEN the error holds the code of the refusal
    async fn reports_code_of_refused_enrollment() {
        let error = client_preferring(MockServer::shared(), 409)
            .send(&enroll_machine())
            .await
            .expect_err("enrollment should be refused");

        assert_api_code(&error, &MachineAccessTokenErrorCode::MachineAlreadyEnrolled);
    }
}
