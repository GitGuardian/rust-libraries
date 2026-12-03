use serde::{Deserialize, Serialize};

/// Short lived JWT for authentication to other GitGuardian services.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Jwt {
    pub token: String,
}
