#![allow(dead_code)]

pub mod fixture;
#[cfg(feature = "reqwest")]
pub mod reqwest;
#[cfg(feature = "ureq")]
pub mod ureq;

use gitguardian_api::ApiConfig;
use gitguardian_api::error::ApiError;
use gitguardian_api::models::machine_token::error_code::MachineAccessTokenErrorCode;
use gitguardian_client::Error;
use gitguardian_mock::MockServer;
use http::StatusCode;

pub const API_KEY: &str = "api-key";

pub fn config(server: &MockServer) -> ApiConfig {
    ApiConfig::with_api_url(API_KEY, &server.uri().parse().unwrap()).unwrap()
}

pub fn assert_api_status(error: &Error, expected: StatusCode, detail: &str) {
    match error {
        Error::Api(ApiError::Status { status, detail: actual }) => {
            assert_eq!(*status, expected);
            assert!(actual.contains(detail), "{actual}");
        }
        other => panic!("expected the api error to survive the transport, got {other:?}"),
    }
}

pub fn assert_api_code(error: &Error, expected: &MachineAccessTokenErrorCode) {
    let Error::Api(error) = error else {
        panic!("expected the api error to survive the transport, got {error:?}");
    };
    let Ok(code) = error.code().unwrap_or_default().parse::<MachineAccessTokenErrorCode>();
    assert_eq!(&code, expected);
}
