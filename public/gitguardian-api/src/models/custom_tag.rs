use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Custom tag set on a resource.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CustomTag {
    pub id: Uuid,
    pub key: String,
    #[serde(default)]
    pub value: Option<String>,
}
