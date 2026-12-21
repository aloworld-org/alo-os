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

#[test]
fn inventory_opt_in_can_only_propose_an_install() {
    use alo_protocol::{FromAPerson, FromAnAgent, install_inventory::*};
    let legacy = r#"{"format":1,"asks":{"propose":{"verb":"install_application","given":[{"named":"application","is":"org.example.Editor"}]}}}"#;
    let proposal = FromAnAgent::read(legacy).unwrap();
    let line = request(&proposal).unwrap();
    assert_eq!(read_request(&line), Some(proposal.clone()));
    let at_limit = format!("{line}{}", " ".repeat(alo_protocol::LONGEST - line.len()));
    assert_eq!(read_request(&at_limit), Some(proposal));
    assert!(read_request(&format!("{at_limit} ")).is_none());
    let mut huge = FromAnAgent::read(legacy).unwrap();
    if let FromAnAgent::Propose { given, .. } = &mut huge {
        given.resize(30_000, given.first().unwrap().clone());
    }
    assert!(request(&huge).is_none());
    assert!(FromAnAgent::read(&line).is_err());
    assert!(FromAPerson::read(&line).is_err());
    for other in [
        legacy.replace("install_application", "open_application"),
        legacy.replace("propose", "read"),
    ] {
        assert!(request(&FromAnAgent::read(&other).unwrap()).is_none());
    }
    for bad in [
        legacy.to_owned(),
        line.replace(":2,", ":1,"),
        line.replace(":2,", ":2,\"inventory\":\"present\","),
        line.replace(":2,", ":2,\"format\":2,"),
        line.replace(":2,", ":2,\n"),
        format!("{line}{line}"),
        "[2,[]]".to_owned(),
        format!("{line}{}", " ".repeat(alo_protocol::LONGEST)),
    ] {
        assert!(read_request(&bad).is_none());
    }
}

#[test]
fn inventory_evidence_must_agree_with_the_automatic_reply() {
    use alo_protocol::{install_inventory::*, what_the_agent_says_back::InventoryObservation::*};
    let installed = r#"{"format":1,"tells":{"done-without-asking":{"did":{"installed":{"application":"org.example.Editor","sandboxed":true}},"said":{"text":"same","came_from":"the-source"}}}}"#;
    let refused = r#"{"format":1,"tells":{"refused":{"text":"same","came_from":"the-source"}}}"#;
    let waiting = r#"{"format":1,"tells":{"proposed":{"number":7,"sentence":{"text":"same","came_from":"the-source"},"lapses_in":300}}}"#;
    let read = r#"{"format":1,"tells":{"did":{"installed":{"application":"org.example.Editor","sandboxed":true}}}}"#;
    for (legacy, allowed) in [
        (installed, vec![Some(Present)]),
        (refused, vec![None, Some(Missing), Some(Unknown)]),
        (waiting, vec![None]),
        (read, vec![]),
    ] {
        let answer = ToAnAgent::read(legacy).unwrap();
        assert!(read_reply(legacy).is_none());
        assert!(read_reply(&legacy.replace(":1,", ":2,")).is_none());
        for evidence in [None, Some(Present), Some(Missing), Some(Unknown)] {
            let encoded = reply(answer.clone(), evidence);
            let wire = format!(
                "{},\"inventory\":{}}}",
                legacy.strip_suffix('}').unwrap().replace(":1,", ":2,"),
                serde_json::to_string(&evidence).unwrap()
            );
            assert!(ToAnAgent::read(&wire).is_err());
            if allowed.contains(&evidence) {
                let line = encoded.unwrap();
                assert_eq!(read_reply(&line), Some((answer.clone(), evidence)));
                assert_eq!(read_reply(&wire), read_reply(&line));
                assert!(read_reply(&line.replace(":2,", ":1,")).is_none());
                assert!(read_reply(&line.replace(":2,", ":2,\"inventory\":null,")).is_none());
            } else {
                assert!(encoded.is_none());
                assert!(read_reply(&wire).is_none());
            }
        }
    }
}

#[test]
fn approval_inventory_requests_cannot_supply_evidence_or_cross_doors() {
    use alo_protocol::{
        FromAPerson, FromAnAgent,
        install_inventory::{self, approval::*},
    };
    let wire = request(23).unwrap();
    assert_eq!(read_request(&wire), Some(23));
    assert!(FromAPerson::read(&wire).is_err());
    assert!(FromAnAgent::read(&wire).is_err());
    assert!(install_inventory::read_request(&wire).is_none());
    for invalid in [
        r#"[2,23]"#,
        r#"{"format":1,"approve_with_inventory":23}"#,
        r#"{"format":2,"approve_with_inventory":23,"inventory":"present"}"#,
        r#"{"format":2,"approve_with_inventory":23,"approve_with_inventory":19}"#,
        r#"{"format":2,"approve_with_inventory":-1}"#,
        r#"{"format":2,"install_with_inventory":[]}"#,
    ] {
        assert!(read_request(invalid).is_none());
    }
}

#[test]
fn evidence_belongs_to_a_single_approval_and_preserves_undo_status() {
    use alo_protocol::{
        install_inventory::{self, approval::*},
        what_the_agent_says_back::InventoryObservation::*,
    };
    let installed =
        r#"{"did":{"installed":{"application":"org.example.Editor","sandboxed":true}}}"#;
    let irreversible = installed.replace("did", "did-and-cannot-be-undone");
    let refused = r#"{"refused":{"text":"same","came_from":"the-source"}}"#;
    for (result, allowed) in [
        (installed, vec![None, Some(Present)]),
        (irreversible.as_str(), vec![None, Some(Present)]),
        (refused, vec![None, Some(Missing), Some(Unknown)]),
        (r#"{"waiting":{"changes":[]}}"#, vec![]),
    ] {
        let answer = ToAPerson::read(&format!(r#"{{"format":1,"tells":{result}}}"#)).unwrap();
        for evidence in [None, Some(Present), Some(Missing), Some(Unknown)] {
            let wire = format!(
                r#"{{"format":2,"approval":7,"tells":{result},"inventory":{}}}"#,
                serde_json::to_string(&evidence).unwrap()
            );
            let encoded = reply(7, answer.clone(), evidence);
            if allowed.contains(&evidence) {
                assert_eq!(encoded.as_ref(), Some(&wire));
                assert_eq!(read_reply(7, &wire), Some((answer.clone(), evidence)));
                assert!(read_reply(8, &wire).is_none());
                assert!(read_reply(7, &wire.replace("\"format\":2", "\"format\":1")).is_none());
                assert!(
                    read_reply(
                        7,
                        &wire
                            .replace(",\"inventory\":null", "")
                            .replace("\"inventory\":", "\"extra\":")
                    )
                    .is_none()
                );
                assert!(install_inventory::read_reply(&wire).is_none());
                assert!(ToAPerson::read(&wire).is_err());
            } else {
                assert!(encoded.is_none());
                assert!(read_reply(7, &wire).is_none());
            }
        }
    }
}

#[test]
fn approval_reply_writer_bounds_the_whole_envelope() {
    use alo_protocol::install_inventory::approval::reply;
    let encoded = |count| {
        let text = "a".repeat(count);
        let answer = ToAPerson::read(&format!(
            r#"{{"format":1,"tells":{{"refused":{{"text":"{text}","came_from":"the-source"}}}}}}"#
        ))
        .unwrap();
        reply(5, answer, None)
    };
    let limit = alo_protocol::LONGEST_ANSWER - encoded(1).unwrap().len() + 1;
    assert_eq!(encoded(limit).unwrap().len(), alo_protocol::LONGEST_ANSWER);
    assert!(encoded(limit + 1).is_none());
}
