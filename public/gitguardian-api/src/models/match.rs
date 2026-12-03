use serde::{Deserialize, Serialize};

/// Secret match within a [`PolicyBreak`](crate::models::policy_break::PolicyBreak).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Match {
    /// Matched string of failure.
    pub r#match: String,
    /// Type of match.
    #[serde(rename = "type")]
    pub match_type: String,
    /// Line the match starts on, 1-indexed.
    #[serde(default)]
    pub line_start: Option<u32>,
    /// Line the match ends on, 1-indexed.
    #[serde(default)]
    pub line_end: Option<u32>,
    /// Index of the first character of the match in the document, 0-indexed. The index
    /// counts `char`s, not bytes.
    #[serde(default)]
    pub index_start: Option<u32>,
    /// Index of the last character of the match in the document, 0-indexed. The index
    /// counts `char`s, not bytes. This character is part of the match.
    #[serde(default)]
    pub index_end: Option<u32>,
}
