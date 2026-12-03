use serde::{Deserialize, Serialize};

/// Health check response.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct HealthStatus {
    /// API key status.
    pub detail: String,
}
