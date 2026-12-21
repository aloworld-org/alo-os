//! Signed-in desktop only. One connection holds one immutable snapshot.
//! No path, program, model action or approval from the agent is accepted.
use serde::{Deserialize, Serialize};

/// Exact document and new basename offered by the desktop.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    /// Installed application grant subject.
    pub app: String,
    /// Accessibility connection unique name.
    pub owner: String,
    /// Object path in that connection.
    pub object: String,
    /// One child of Documents.
    pub name: String,
    /// Verified UTF-8 buffer.
    pub text: String,
}

/// A versioned, separate request on the person's authenticated socket.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    /// No mutation until the same stream confirms.
    ReviewEditorCopyV1(Snapshot),
    /// Answer the exact snapshot once.
    AnswerEditorCopyV1 {
        /// Daemon challenge.
        number: u64,
        /// Explicit choice from the person.
        allow: bool,
    },
}

/// The result of staging or publishing. A lost acknowledgement is unknown.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Reply {
    /// Ephemeral challenge for this stream.
    Review(u64),
    /// Independently reopened copy matched.
    Saved,
    /// Permission refused or expired.
    Denied,
    /// The caller must inspect the destination before retrying.
    Unverified,
}

impl Request {
    /// Encode a single bounded request.
    #[must_use]
    pub fn line(&self) -> Option<String> {
        serde_json::to_string(self)
            .ok()
            .filter(|s| s.len() <= 16384)
    }
    /// Only accept a single operation in object form.
    #[must_use]
    pub fn read(line: &str) -> Option<Self> {
        if line.len() > 16384
            || !line.contains("editor-copy-v1")
            || !line.split_once(':')?.1.trim_start().starts_with('{')
        {
            return None;
        }
        serde_json::from_str(line).ok()
    }
}
impl Reply {
    /// Encode one result without document data.
    #[must_use]
    pub fn line(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }
    /// Decode an acknowledgement.
    #[must_use]
    pub fn read(line: &str) -> Option<Self> {
        serde_json::from_str(line).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_person_can_address_the_review_protocol() {
        let answer = Request::AnswerEditorCopyV1 {
            number: 42,
            allow: true,
        };
        let line = answer.line().unwrap_or_default();
        assert!(Request::read(&line).is_some());
        assert!(crate::FromAnAgent::read(&line).is_err());
        for malformed in [
            r#"{"answer-editor-copy-v1":[42,true]}"#,
            r#"{"answer-editor-copy-v1":{"number":42,"allow":true,"other":true}}"#,
            r#"{"answer-editor-copy-v1":{"allow":true}}"#,
        ] {
            assert!(Request::read(malformed).is_none());
        }
    }
}
