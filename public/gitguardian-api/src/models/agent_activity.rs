use std::fmt;

use serde::{Deserialize, Serialize};

/// One activity record of an AI agent, such as a line of a session transcript or a
/// database row.
#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct AgentActivityRecord {
    /// Name of the agent, for example `claude-code`.
    pub agent_name: String,
    /// Kind of source the record comes from, for example `5_session_transcript`.
    pub source_kind: String,
    /// Path of the file the record comes from, relative to the folder of the agent.
    pub source_path: String,
    /// Position of the record in its file, such as a line number or a row key.
    pub record_offset: String,
    /// The record as the agent stored it, as text. The API scans it for secrets and
    /// removes them before storing the record.
    pub content: String,
}

impl AgentActivityRecord {
    pub fn new(
        agent_name: impl Into<String>,
        source_kind: impl Into<String>,
        source_path: impl Into<String>,
        record_offset: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            agent_name: agent_name.into(),
            source_kind: source_kind.into(),
            source_path: source_path.into(),
            record_offset: record_offset.into(),
            content: content.into(),
        }
    }
}

/// Leaves out the content, which can hold secrets.
impl fmt::Debug for AgentActivityRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AgentActivityRecord")
            .field("agent_name", &self.agent_name)
            .field("source_kind", &self.source_kind)
            .field("source_path", &self.source_path)
            .field("record_offset", &self.record_offset)
            .finish_non_exhaustive()
    }
}

/// What the API did with a batch of [`AgentActivityRecord`].
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct AgentActivityResult {
    /// Records the API stored.
    pub ingested: u64,
    /// Records the API could not scan for secrets, and did not store. `0` when the API
    /// leaves it out.
    #[serde(default)]
    pub dropped: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GIVEN a record whose content holds a token
    /// WHEN formatting it with `Debug`
    /// THEN the output shows where the record comes from and leaves out the content
    #[test]
    fn debug_leaves_out_the_content() {
        let record = AgentActivityRecord::new(
            "claude-code",
            "5_session_transcript",
            "projects/app/session.jsonl",
            "0000000",
            "export TOKEN=secret-value",
        );

        let debug = format!("{record:?}");

        assert!(debug.contains("projects/app/session.jsonl"), "{debug}");
        assert!(!debug.contains("secret-value"), "{debug}");
    }
}
