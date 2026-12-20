//! Install observations require opt-in. Keep the format-1 writers and readers in step.
#![expect(clippy::unwrap_used, reason = "a rejected legacy frame fails the test")]
use alo_protocol::{ToAPerson, ToAnAgent, what_the_agent_says_back::ActionReport};

#[test]
fn existing_person_and_agent_readers_reject_extended_replies() {
    for (line, for_agent) in [
        (
            r#"{"format":1,"tells":{"refused":{"text":"same","came_from":"the-source"}}}"#,
            true,
        ),
        (
            r#"{"format":1,"tells":{"did":{"installed":{"application":"org.example.Editor","sandboxed":true}}}}"#,
            true,
        ),
        (
            r#"{"format":1,"tells":{"did-and-cannot-be-undone":{"installed":{"application":"org.example.Editor","sandboxed":true}}}}"#,
            false,
        ),
    ] {
        assert_eq!(ToAPerson::read(line).unwrap().written().unwrap(), line);
        if for_agent {
            assert_eq!(ToAnAgent::read(line).unwrap().written().unwrap(), line);
        } else {
            assert!(ToAnAgent::read(line).is_err());
        }
        for evidence in ["present", "missing", "unknown"] {
            let extended = line.replacen('}', &format!(",\"verification\":\"{evidence}\"}}"), 1);
            assert!(ToAPerson::read(&extended).is_err(), "{extended}");
            assert!(ToAnAgent::read(&extended).is_err(), "{extended}");
        }
    }
}

#[test]
fn v1_reports_reject_extra_evidence() {
    let legacy = "alo-action-v1:{\"step\":0,\"status\":\"completed\",\"sentence\":\"same\"}\n";
    let report = ActionReport::read(legacy).unwrap();
    assert_eq!(format!("{}\n", report.written().unwrap()), legacy);
    for evidence in ["present", "missing", "unknown"] {
        let extended = legacy.replace('}', &format!(",\"verification\":\"{evidence}\"}}"));
        assert!(ActionReport::read(&extended).is_none());
    }
}
