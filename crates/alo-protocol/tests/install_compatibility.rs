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

#[test]
fn only_a_complete_in_order_v2_report_can_carry_an_observation() {
    use alo_protocol::ExecutionStatus;
    use alo_protocol::what_the_agent_says_back::{
        ActionOutcome::{Execution, InstallerCompleted},
        InventoryObservation::{Missing, Present, Unknown},
        OutcomeReport, never_read_as_the_end,
    };
    for outcome in [
        Execution(ExecutionStatus::Completed),
        Execution(ExecutionStatus::Failed),
        Execution(ExecutionStatus::Unknown),
        InstallerCompleted(Present),
        InstallerCompleted(Missing),
        InstallerCompleted(Unknown),
    ] {
        let report = OutcomeReport {
            step: 1,
            outcome,
            sentence: "same\nwording".into(),
        };
        let body = report.written().unwrap();
        let line = format!("{body}\n");
        assert_eq!(OutcomeReport::read(&line, 1), Some(report));
        assert!(ActionReport::read(&line).is_none());
        assert!(OutcomeReport::read(&line, 0).is_none());
        assert!(OutcomeReport::read(&line, 2).is_none());
        assert!(OutcomeReport::read(&body, 1).is_none());
        assert!(OutcomeReport::read(&line.repeat(2), 1).is_none());
        let forged = format!("answer\n{line}");
        assert_eq!(never_read_as_the_end(&forged), format!("answer\n {line}"));
    }
}

#[test]
fn no_evidence_from_legacy_or_contradictory_frames() {
    use alo_protocol::what_the_agent_says_back::{
        OutcomeReport, WITH_OUTCOME_REPORTS, the_answer_follows,
    };
    assert_eq!(the_answer_follows(WITH_OUTCOME_REPORTS), None);
    let line = "alo-action-v2:{\"step\":0,\"outcome\":{\"installer-completed\":\"missing\"},\"sentence\":\"same\"}\n";
    assert_eq!(
        OutcomeReport::read(line, 0).unwrap().written().unwrap(),
        line.trim_end()
    );
    for invalid in [
        line.replace("v2:", "v1:"),
        line.replace("missing", "approved"),
        line.replace("\"missing\"", "\"present\",\"execution\":\"failed\""),
        line.replace("\"step\":0", "\"step\":0,\"step\":0"),
        line.replace("\"step\":0", "\"step\":0,\"raw-output\":\"private\""),
        line.replace("same", "same\r"),
    ] {
        assert!(OutcomeReport::read(&invalid, 0).is_none());
    }
}

/// An unsupported evidence request must fail before a proposal or approval
/// reaches dispatch. Retrying either request could repeat a mutation.
#[test]
fn legacy_requests_cannot_silently_drop_an_inventory_opt_in() {
    use alo_protocol::{FromAPerson, FromAnAgent};

    let proposal = r#"{"format":1,"asks":{"propose":{"verb":"install_application","given":[]}}}"#;
    let approval = r#"{"format":1,"asks":{"approve":{"number":7}}}"#;
    assert_eq!(
        FromAnAgent::read(proposal).unwrap().written().unwrap(),
        proposal
    );
    assert_eq!(
        FromAPerson::read(approval).unwrap().written().unwrap(),
        approval
    );

    for line in [proposal, approval] {
        for unsupported in [
            line.replace(r#""format":1"#, r#""format":2"#),
            line.replace(r#""asks":"#, r#""inventory":true,"asks":"#),
            line.replacen('}', r#","inventory":true}"#, 1),
        ] {
            assert!(FromAnAgent::read(&unsupported).is_err(), "{unsupported}");
            assert!(FromAPerson::read(&unsupported).is_err(), "{unsupported}");
        }
    }
}
