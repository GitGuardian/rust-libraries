use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

const MAXIMUM_PAYLOAD_SIZE: u64 = 2_621_440;
const MAXIMUM_DOCUMENTS_PER_SCAN: u32 = 20;
const MAXIMUM_DOCUMENT_SIZE: u32 = 1_048_576;

/// Public metadata of a GitGuardian instance.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ServerMetadata {
    pub version: String,
    #[serde(default)]
    pub preferences: HashMap<String, Value>,
    #[serde(default)]
    pub secret_scan_preferences: SecretScanPreferences,
    #[serde(default)]
    pub remediation_messages: HashMap<String, String>,
}

impl ServerMetadata {
    /// Returns the largest request body the instance accepts, in bytes.
    ///
    /// It is 2 621 440 when the instance does not state it.
    pub fn maximum_payload_size(&self) -> u64 {
        self.preferences
            .get("general__maximum_payload_size")
            .and_then(Value::as_u64)
            .unwrap_or(MAXIMUM_PAYLOAD_SIZE)
    }
}

/// Limits applied to secret scanning requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct SecretScanPreferences {
    /// Largest number of documents in one scan request. It is 20 when the instance does
    /// not state it.
    pub maximum_documents_per_scan: u32,
    /// Largest size of one document, in bytes. It is 1 048 576 when the instance does
    /// not state it.
    pub maximum_document_size: u32,
}

impl Default for SecretScanPreferences {
    fn default() -> Self {
        Self {
            maximum_documents_per_scan: MAXIMUM_DOCUMENTS_PER_SCAN,
            maximum_document_size: MAXIMUM_DOCUMENT_SIZE,
        }
    }
}

#[cfg(test)]
mod tests {
    use yare::parameterized;

    use super::*;

    /// GIVEN the preferences of an instance
    /// WHEN asking for the maximum payload size
    /// THEN it is the stated integer, and 2 621 440 otherwise
    #[parameterized(
        stated = { r#"{"general__maximum_payload_size": 26214400}"#, 26_214_400 },
        missing = { r#"{"other": 1}"#, 2_621_440 },
        text = { r#"{"general__maximum_payload_size": "26214400"}"#, 2_621_440 },
        negative = { r#"{"general__maximum_payload_size": -1}"#, 2_621_440 },
        fraction = { r#"{"general__maximum_payload_size": 1.5}"#, 2_621_440 },
    )]
    fn maximum_payload_size(preferences: &str, expected: u64) {
        let json = format!(r#"{{"version": "v2.300.0", "preferences": {preferences}}}"#);
        let metadata: ServerMetadata = serde_json::from_str(&json).unwrap();

        assert_eq!(metadata.maximum_payload_size(), expected);
    }

    /// GIVEN metadata that omits some or all secret scan preferences
    /// WHEN reading the metadata
    /// THEN each omitted limit takes its default
    #[parameterized(
        no_preferences = { r#"{"version": "v2.300.0"}"#, 20, 1_048_576 },
        empty_preferences = {
            r#"{"version": "v2.300.0", "secret_scan_preferences": {}}"#, 20, 1_048_576
        },
        only_documents_per_scan = {
            r#"{"version": "v2.300.0", "secret_scan_preferences": {"maximum_documents_per_scan": 5}}"#,
            5, 1_048_576
        },
        only_document_size = {
            r#"{"version": "v2.300.0", "secret_scan_preferences": {"maximum_document_size": 4096}}"#,
            20, 4096
        },
    )]
    fn secret_scan_preferences_defaults(
        json: &str,
        maximum_documents_per_scan: u32,
        maximum_document_size: u32,
    ) {
        let metadata: ServerMetadata = serde_json::from_str(json).unwrap();

        assert_eq!(
            metadata.secret_scan_preferences,
            SecretScanPreferences { maximum_documents_per_scan, maximum_document_size }
        );
    }
}
