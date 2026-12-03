use serde::{Deserialize, Serialize};

use crate::models::diff_kind::DiffKind;
use crate::models::r#match::Match;
use crate::models::validity::Validity;

/// Issue found in a scanned [`Document`](crate::models::document::Document).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct PolicyBreak {
    /// Type of detected policy.
    #[serde(rename = "type")]
    pub break_type: String,
    /// Name of the detector that found the secret.
    #[serde(default)]
    pub detector_name: Option<String>,
    /// Name of the group the detector belongs to.
    #[serde(default)]
    pub detector_group_name: Option<String>,
    /// URL of the documentation of the detector.
    #[serde(default)]
    pub documentation_url: Option<String>,
    /// Name of failing policy.
    pub policy: String,
    /// Validity of the found secret.
    #[serde(default)]
    pub validity: Option<Validity>,
    /// Indicates whether the secret is known by the GitGuardian dashboard.
    #[serde(default)]
    pub known_secret: bool,
    /// URL of the incident on the GitGuardian dashboard if the secret is known, or an
    /// empty string otherwise.
    #[serde(default)]
    pub incident_url: Option<String>,
    /// List of secret matches.
    pub matches: Vec<Match>,
    /// Indicates whether the GitGuardian instance excludes the policy break.
    #[serde(default)]
    pub is_excluded: bool,
    /// Reason the policy break is excluded.
    #[serde(default)]
    pub exclude_reason: Option<String>,
    /// Kind of the diff line the secret was found on.
    #[serde(default)]
    pub diff_kind: Option<DiffKind>,
    /// Indicates whether the secret is stored in a vault known to GitGuardian.
    #[serde(default)]
    pub is_vaulted: bool,
    /// Type of the vault that stores the secret.
    #[serde(default)]
    pub vault_type: Option<String>,
    /// Name of the vault that stores the secret.
    #[serde(default)]
    pub vault_name: Option<String>,
    /// Path of the secret in the vault.
    #[serde(default)]
    pub vault_path: Option<String>,
    /// Number of vault paths that store the secret.
    #[serde(default)]
    pub vault_path_count: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GIVEN a policy break of a multiscan response with every field set
    /// WHEN reading the policy break
    /// THEN each field holds the value of the response
    #[test]
    fn reads_a_full_policy_break() {
        let json = r#"{
            "type": "hello",
            "detector_name": "hello",
            "detector_group_name": "hello",
            "documentation_url": null,
            "policy": "hello",
            "validity": "hey",
            "known_secret": true,
            "incident_url": "https://api.gitguardian.com/workspace/2/incidents/3",
            "matches": [
                {
                    "type": "username",
                    "match": "jen_barber",
                    "index_start": 45,
                    "index_end": 54,
                    "line_start": 3,
                    "line_end": 3
                }
            ],
            "is_excluded": false,
            "exclude_reason": null,
            "diff_kind": "addition",
            "is_vaulted": true,
            "vault_type": "hashicorpvault",
            "vault_name": "my-vault",
            "vault_path": "my-secret",
            "vault_path_count": 3
        }"#;

        let policy_break: PolicyBreak = serde_json::from_str(json).unwrap();

        assert_eq!(
            policy_break,
            PolicyBreak {
                break_type: "hello".to_owned(),
                detector_name: Some("hello".to_owned()),
                detector_group_name: Some("hello".to_owned()),
                documentation_url: None,
                policy: "hello".to_owned(),
                validity: Some(Validity::Other("hey".to_owned())),
                known_secret: true,
                incident_url: Some(
                    "https://api.gitguardian.com/workspace/2/incidents/3".to_owned()
                ),
                matches: vec![Match {
                    r#match: "jen_barber".to_owned(),
                    match_type: "username".to_owned(),
                    line_start: Some(3),
                    line_end: Some(3),
                    index_start: Some(45),
                    index_end: Some(54),
                }],
                is_excluded: false,
                exclude_reason: None,
                diff_kind: Some(DiffKind::Addition),
                is_vaulted: true,
                vault_type: Some("hashicorpvault".to_owned()),
                vault_name: Some("my-vault".to_owned()),
                vault_path: Some("my-secret".to_owned()),
                vault_path_count: Some(3),
            }
        );
    }
}
