//! **The agent itself, run as the machine runs it**, between a daemon and a
//! shell written down here: the whole road of a turn that pauses for an
//! application, is sent again once given, waits for its own approval, and goes
//! on after the person's answer.
//!
//! The other tests drive the loop as a library. This one runs the `alo-agent`
//! binary, so `main`'s own steps — reading the shell's lines, writing what the
//! person reads, the pause, the line it waits for, the second sending, and how
//! it ends — are measured too. Until it, no test ran the binary at all (the
//! mutation check, on #1310 and #1325).
//!
//! The daemon is a socket this test answers on, one line per request, as
//! `alo-agentd`'s agent door does. The shell is the other end of the agent's
//! input and output, as `alo-asking.socket` hands them over. **Nothing here can
//! grant or approve**: the test writes the lines a shell writes after the
//! person has answered on their own door.

#![cfg(target_os = "linux")]
#![expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected Err or line is the failure being reported"
)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::fd::OwnedFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::{Command, Stdio};
use std::time::Duration;

use alo_capability::words::NOTHING_RAN_WOULD_NOT_START;
use alo_instructing::{TheConversationSoFar, ThePersonsFolders, TheWindowOffered};
use alo_protocol::what_the_agent_says_back::{
    AN_APPLICATION_WAS_REFUSED, IT_WAS_NOT_GIVEN, THE_APPLICATION_WAS_GIVEN, THE_REPLY_WAITS,
    the_answer_follows_line, the_answer_line,
};
use alo_protocol::{FromAnAgent, ToAPerson, ToAnAgent, Wording};
use alo_strings::{Filling, Strings};

/// The line a model writes to open VSCodium.
const OPEN_CODIUM: &str = r#"{"format":1,"asks":{"propose":{"verb":"open_application","given":[{"named":"application","is":"com.vscodium.codium"}]}}}"#;

/// The line a model writes to answer the person.
const AN_ANSWER: &str = r#"{"format":1,"asks":{"answer":{"text":"It is open."}}}"#;

/// Some words the machine says, for the answers' `came_from`.
fn a_wording() -> Wording {
    let mut vocabulary = alo_files::file_words().unwrap();
    alo_capability::declare_into(&mut vocabulary).unwrap();
    Wording::of(
        &Strings::of(vocabulary).say(&NOTHING_RAN_WOULD_NOT_START.key(), &Filling::nothing()),
    )
}

/// The daemon answering a model's turn with `text`.
fn the_model_said(text: &str) -> String {
    ToAnAgent::Answered {
        text: text.to_owned(),
        came_from: a_wording(),
        model: "a-model".to_owned(),
    }
    .written()
    .unwrap()
}

/// One request the agent sends the daemon, read off the daemon's side.
fn the_next_request(daemon: &mut BufReader<UnixStream>) -> FromAnAgent {
    let mut line = String::new();
    assert!(
        daemon.read_line(&mut line).unwrap() > 0,
        "the agent hung up"
    );
    FromAnAgent::read(line.trim_end()).unwrap()
}

/// The daemon answers one line.
fn the_daemon_answers(daemon: &mut BufReader<UnixStream>, line: &str) {
    daemon
        .get_mut()
        .write_all(format!("{line}\n").as_bytes())
        .unwrap();
}

/// What the agent writes the shell, up to and not including its pause, or to
/// the end.
fn what_the_agent_says(output: &mut BufReader<UnixStream>) -> (String, bool) {
    let mut said = String::new();
    loop {
        let mut line = String::new();
        if output.read_line(&mut line).unwrap() == 0 {
            return (said, false);
        }
        if line.trim_end() == THE_REPLY_WAITS {
            return (said, true);
        }
        said.push_str(&line);
    }
}

/// One turn of the agent itself: its folder, the shell's end of its input, the
/// daemon's end of its door, its output, and the process.
struct ATurn {
    /// Where the daemon's socket is, kept for the turn.
    _folder: tempfile::TempDir,
    /// The shell's end of the agent's input.
    shell: UnixStream,
    /// The daemon's end of the agent's door.
    daemon: BufReader<UnixStream>,
    /// What the agent writes the shell.
    output: BufReader<UnixStream>,
    /// The agent.
    agent: std::process::Child,
}

/// **The agent, started as the machine starts it**, asked to open VSCodium by
/// a shell that says it tells the answer (`answer_follows`) or one that does
/// not.
fn a_turn(answer_follows: bool) -> ATurn {
    start_turn(answer_follows, false, false)
}

/// Start the real agent with the specified response and access settings.
fn start_turn(answer_follows: bool, full_access: bool, reports: bool) -> ATurn {
    start_with_marker(
        answer_follows,
        full_access,
        reports.then_some(alo_protocol::what_the_agent_says_back::WITH_ACTION_REPORTS),
    )
}

/// Run the agent over the real socket with the requested protocol marker.
fn start_with_marker(answer_follows: bool, full_access: bool, marker: Option<&str>) -> ATurn {
    start_request(
        answer_follows,
        full_access,
        marker,
        "open my project in VSCodium",
    )
}

/// Send a specific request using the same shell protocol as a task window.
fn start_request(
    answer_follows: bool,
    full_access: bool,
    marker: Option<&str>,
    request: &str,
) -> ATurn {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("agentd.sock");
    let listening = UnixListener::bind(&socket).unwrap();
    let (shell, agents_input) = UnixStream::pair().unwrap();
    // The production agent half-closes its output to display the card
    // while keeping its input and its daemon turn alive.
    let (output, agents_output) = UnixStream::pair().unwrap();
    output
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    let mut agent = Command::new(env!("CARGO_BIN_EXE_alo-agent"))
        .arg("--at")
        .arg(&socket)
        .stdin(Stdio::from(OwnedFd::from(agents_input)))
        .stdout(Stdio::from(OwnedFd::from(agents_output)))
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // **What a shell writes**: the request, then each line after it, the
    // last saying whether it tells the agent the person's answer.
    let the_eighth = if let Some(mode) = marker {
        mode.to_owned()
    } else if answer_follows {
        the_answer_follows_line()
    } else {
        alo_protocol::what_the_agent_says_back::THE_ANSWER_FOLLOWS.to_owned()
    };
    let request = format!(
        "{request}\n{}\n{}\n{}\n{}\n{}\n{}\n",
        TheConversationSoFar::nothing().written(),
        TheWindowOffered::the_line_for(None),
        ThePersonsFolders::the_line_for(None),
        alo_instructing::at_full_access::the_line_for(full_access),
        alo_instructing::TheApplicationsInstalled::the_line_for(None),
        the_eighth
    );
    (&shell).write_all(request.as_bytes()).unwrap();
    // If the process exits before opening its socket, fail this test immediately.
    listening.set_nonblocking(true).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    let daemon = loop {
        let accepted = listening.accept();
        match &accepted {
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    agent.try_wait().unwrap().is_none(),
                    "agent exited before connecting"
                );
                assert!(
                    std::time::Instant::now() < deadline,
                    "agent did not connect"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => break accepted.unwrap().0,
        }
    };
    daemon.set_nonblocking(false).unwrap();
    daemon
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    let output = BufReader::new(output);
    ATurn {
        _folder: folder,
        shell,
        daemon: BufReader::new(daemon),
        output,
        agent,
    }
}

/// The model proposes opening VSCodium, and the daemon refuses it.
fn the_call_is_refused(daemon: &mut BufReader<UnixStream>) {
    assert!(matches!(the_next_request(daemon), FromAnAgent::Ask { .. }));
    the_daemon_answers(daemon, &the_model_said(OPEN_CODIUM));
    assert_eq!(
        the_next_request(daemon),
        FromAnAgent::read(OPEN_CODIUM).unwrap()
    );
    the_daemon_answers(daemon, &ToAnAgent::Refused(a_wording()).written().unwrap());
}

/// **A call for an application refused pauses the turn; given, the identical
/// call is sent again and waits for its own approval; answered, the turn goes
/// on to its end** — run through the agent itself.
#[test]
fn the_agent_pauses_for_an_application_and_asks_again() {
    let ATurn {
        _folder,
        shell,
        mut daemon,
        mut output,
        agent,
    } = a_turn(true);

    // 1. The model is asked, and proposes opening VSCodium; the daemon
    //    refuses it.
    assert!(matches!(
        the_next_request(&mut daemon),
        FromAnAgent::Ask { .. }
    ));
    the_daemon_answers(&mut daemon, &the_model_said(OPEN_CODIUM));
    let first = the_next_request(&mut daemon);
    assert_eq!(first, FromAnAgent::read(OPEN_CODIUM).unwrap());
    the_daemon_answers(
        &mut daemon,
        &ToAnAgent::Refused(a_wording()).written().unwrap(),
    );

    // 2. **The turn pauses**, saying only that a call for an application was
    //    refused — nothing about why, and nothing the model wrote.
    let (said, paused) = what_the_agent_says(&mut output);
    assert!(paused, "the turn ended rather than pausing: {said:?}");
    assert_eq!(said.trim_end(), AN_APPLICATION_WAS_REFUSED);

    // 3. **Given: the identical call is sent again**, without the model.
    (&shell)
        .write_all(format!("{THE_APPLICATION_WAS_GIVEN}\n").as_bytes())
        .unwrap();
    assert_eq!(
        the_next_request(&mut daemon),
        first,
        "it was not the identical call"
    );
    the_daemon_answers(
        &mut daemon,
        r#"{"format":1,"tells":{"proposed":{"number":4,"sentence":{"text":"Open VSCodium","came_from":"the-source"},"lapses_in":300}}}"#,
    );

    // 4. **It waits for its own approval**: the person reads the change.
    let (said, paused) = what_the_agent_says(&mut output);
    assert!(paused, "the change did not wait: {said:?}");
    assert!(
        said.starts_with("a change is waiting for you to answer, as number 4:"),
        "{said:?}"
    );

    // 5. **Declined, the turn goes on** to the model's last words, and ends.
    (&shell)
        .write_all(format!("{}\n", the_answer_line(&ToAPerson::Declined).unwrap()).as_bytes())
        .unwrap();
    assert!(matches!(
        the_next_request(&mut daemon),
        FromAnAgent::Ask { .. }
    ));
    the_daemon_answers(&mut daemon, &the_model_said(AN_ANSWER));
    let (said, paused) = what_the_agent_says(&mut output);
    assert!(!paused);
    assert_eq!(said.trim_end(), "It is open.");
    drop(daemon);
    let finished = agent.wait_with_output().unwrap();
    assert!(finished.status.success(), "the agent did not end well");
    let log = String::from_utf8_lossy(&finished.stderr);
    assert!(log.contains("alo-agent: answered in words after "), "{log}");
}

/// **Not given, the refusal is a step and the turn goes on** to the model's
/// last words, and ends well.
#[test]
fn not_given_the_turn_goes_on_to_its_end() {
    let ATurn {
        _folder,
        shell,
        mut daemon,
        mut output,
        mut agent,
    } = a_turn(true);
    the_call_is_refused(&mut daemon);
    let (said, paused) = what_the_agent_says(&mut output);
    assert!(paused, "{said:?}");
    (&shell)
        .write_all(format!("{IT_WAS_NOT_GIVEN}\n").as_bytes())
        .unwrap();
    assert!(matches!(
        the_next_request(&mut daemon),
        FromAnAgent::Ask { .. }
    ));
    the_daemon_answers(&mut daemon, &the_model_said(AN_ANSWER));
    let (said, paused) = what_the_agent_says(&mut output);
    assert!(!paused);
    assert_eq!(said.trim_end(), "It is open.");
    assert!(agent.wait().unwrap().success());
}

/// **A line that is neither ends the turn**: nothing more is asked of the
/// daemon, and the call is not sent again.
#[test]
fn any_other_line_ends_the_turn_and_sends_nothing_again() {
    let ATurn {
        _folder,
        shell,
        mut daemon,
        mut output,
        mut agent,
    } = a_turn(true);
    the_call_is_refused(&mut daemon);
    let (_, paused) = what_the_agent_says(&mut output);
    assert!(paused);
    (&shell).write_all(b"yes please\n").unwrap();
    let mut more = String::new();
    assert_eq!(
        daemon.read_line(&mut more).unwrap(),
        0,
        "the agent asked the daemon more: {more:?}"
    );
    let _ = agent.wait().unwrap();
}

/// **A shell that does not tell the answer is answered as before**: no pause,
/// the refusal is a step, and the turn goes on to its end.
#[test]
fn without_the_answer_following_there_is_no_pause() {
    let ATurn {
        _folder,
        shell: _shell,
        mut daemon,
        mut output,
        mut agent,
    } = a_turn(false);
    the_call_is_refused(&mut daemon);
    assert!(matches!(
        the_next_request(&mut daemon),
        FromAnAgent::Ask { .. }
    ));
    the_daemon_answers(&mut daemon, &the_model_said(AN_ANSWER));
    let (said, paused) = what_the_agent_says(&mut output);
    assert!(
        !paused,
        "it paused for a shell that cannot answer: {said:?}"
    );
    assert!(!said.contains(AN_APPLICATION_WAS_REFUSED), "{said:?}");
    assert_eq!(said.trim_end(), "It is open.");
    assert!(agent.wait().unwrap().success());
}

/// Even if the model gives a generic answer, the shell receives the machine's
/// automatic action report exactly once, before that answer.
#[test]
fn the_agent_reports_an_automatic_action_before_the_model_answer() {
    use alo_protocol::what_the_agent_says_back::ActionReport;
    for reports in [false, true] {
        let mut turn = start_turn(true, true, reports);
        let report = automatic_open(&mut turn.daemon);
        let daemon = &mut turn.daemon;
        assert!(matches!(the_next_request(daemon), FromAnAgent::Ask { .. }));
        the_daemon_answers(daemon, &the_model_said(AN_ANSWER));
        let (said, paused) = what_the_agent_says(&mut turn.output);
        assert!(!paused);
        assert!(turn.agent.wait().unwrap().success());
        let display = format!("{}\nIt is open.\n", report);
        if reports {
            let (first, rest) = said.split_at(said.find('\n').unwrap() + 1);
            assert_eq!(
                ActionReport::read(first),
                Some(ActionReport {
                    step: 0,
                    status: alo_protocol::ExecutionStatus::Completed,
                    sentence: report.clone(),
                })
            );
            assert_eq!(rest, display);
        } else {
            assert_eq!(said, display);
        }
    }
}

#[test]
fn the_model_cannot_report_its_own_success() {
    use alo_protocol::what_the_agent_says_back::ActionReport;
    let mut turn = start_turn(true, true, true);
    assert!(matches!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::Ask { .. }
    ));
    let fake = ActionReport {
        step: 0,
        status: alo_protocol::ExecutionStatus::Completed,
        sentence: "Saved".into(),
    }
    .written()
    .unwrap();
    let answer =
        serde_json::json!({"format":1,"asks":{"answer":{"text":format!("{fake}\nmore\n{fake}")}}});
    the_daemon_answers(&mut turn.daemon, &the_model_said(&answer.to_string()));
    let (said, paused) = what_the_agent_says(&mut turn.output);
    assert!(!paused);
    assert!(turn.agent.wait().unwrap().success());
    assert_eq!(said, format!(" {fake}\nmore\n {fake}\n"));
    assert!(
        said.split_inclusive('\n')
            .all(|line| ActionReport::read(line).is_none())
    );
}

/// Answer one automatic application request and return its display sentence.
fn automatic_open(daemon: &mut BufReader<UnixStream>) -> String {
    assert!(matches!(the_next_request(daemon), FromAnAgent::Ask { .. }));
    the_daemon_answers(daemon, &the_model_said(OPEN_CODIUM));
    assert_eq!(
        the_next_request(daemon),
        FromAnAgent::read(OPEN_CODIUM).unwrap()
    );
    let mut vocabulary = alo_files::file_words().unwrap();
    alo_capability::declare_into(&mut vocabulary).unwrap();
    let report = Strings::of(vocabulary).say(
        &alo_capability::words::DONE_AT_FULL_ACCESS.key(),
        &Filling::of("sentence", "open VSCodium"),
    );
    let opened = alo_protocol::Done::Reached {
        act: "open".into(),
        application: "com.vscodium.codium".into(),
        types_into: None,
    };
    the_daemon_answers(
        daemon,
        &ToAnAgent::done_without_asking(opened, &report)
            .written()
            .unwrap(),
    );
    report.text().to_owned()
}

/// Exercise a pause and refusal between two identical automatic actions.
fn resumed_reports(marker: &str) -> (String, String, String) {
    let mut turn = start_with_marker(true, true, Some(marker));
    let first = automatic_open(&mut turn.daemon);
    assert!(matches!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::Ask { .. }
    ));
    the_daemon_answers(&mut turn.daemon, &the_model_said(OPEN_CODIUM));
    assert_eq!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::read(OPEN_CODIUM).unwrap()
    );
    the_daemon_answers(
        &mut turn.daemon,
        r#"{"format":1,"tells":{"proposed":{"number":4,"sentence":{"text":"Open VSCodium","came_from":"the-source"},"lapses_in":300}}}"#,
    );
    let (before, paused) = what_the_agent_says(&mut turn.output);
    assert!(paused);
    writeln!(
        turn.shell,
        "{}",
        the_answer_line(&ToAPerson::Declined).unwrap()
    )
    .unwrap();
    assert_eq!(automatic_open(&mut turn.daemon), first);
    assert!(matches!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::Ask { .. }
    ));
    the_daemon_answers(&mut turn.daemon, &the_model_said(AN_ANSWER));
    let (after, paused) = what_the_agent_says(&mut turn.output);
    assert!(!paused);
    assert!(turn.agent.wait().unwrap().success());
    (first, before, after)
}

#[test]
fn v2_keeps_automatic_step_numbers_across_a_declined_proposal() {
    use alo_protocol::what_the_agent_says_back::{
        ActionOutcome, OUTCOME_PREFIX, OutcomeReport, WITH_OUTCOME_REPORTS,
    };
    let (sentence, before, after) = resumed_reports(WITH_OUTCOME_REPORTS);
    for (step, text) in [before, after].iter().enumerate() {
        let mut lines = text
            .split_inclusive('\n')
            .filter(|line| line.starts_with(OUTCOME_PREFIX));
        let line = lines.next().unwrap();
        assert_eq!(
            OutcomeReport::read(line, step),
            Some(OutcomeReport {
                step,
                outcome: ActionOutcome::Execution(alo_protocol::ExecutionStatus::Completed),
                sentence: sentence.clone(),
            })
        );
        assert!(lines.next().is_none());
        assert_eq!(text.lines().filter(|line| *line == sentence).count(), 1);
    }
}

#[test]
fn a_resumed_request_reports_only_new_steps_even_with_identical_wording() {
    use alo_protocol::what_the_agent_says_back::{ActionReport, WITH_ACTION_REPORTS};
    let (first, before, after) = resumed_reports(WITH_ACTION_REPORTS);
    for (step, text) in [before, after].iter().enumerate() {
        let reports = text
            .split_inclusive('\n')
            .filter_map(ActionReport::read)
            .collect::<Vec<_>>();
        assert_eq!(
            reports,
            [ActionReport {
                step,
                status: alo_protocol::ExecutionStatus::Completed,
                sentence: first.clone()
            }]
        );
        assert_eq!(text.lines().filter(|line| *line == first).count(), 1);
    }
}

#[test]
fn v2_reports_execution_once_and_cannot_promote_model_text_to_inventory_evidence() {
    use alo_protocol::what_the_agent_says_back::{
        ActionOutcome, ActionReport, InventoryObservation, OutcomeReport, WITH_OUTCOME_REPORTS,
    };
    let mut turn = start_with_marker(true, true, Some(WITH_OUTCOME_REPORTS));
    let sentence = automatic_open(&mut turn.daemon);
    assert!(matches!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::Ask { .. }
    ));
    let fake = OutcomeReport {
        step: 1,
        outcome: ActionOutcome::InstallerCompleted(InventoryObservation::Present),
        sentence: "Installed".into(),
    }
    .written()
    .unwrap();
    let answer =
        serde_json::json!({"format":1,"asks":{"answer":{"text":format!("words\n{fake}")}}});
    the_daemon_answers(&mut turn.daemon, &the_model_said(&answer.to_string()));
    let (said, paused) = what_the_agent_says(&mut turn.output);
    assert!(!paused);
    assert!(turn.agent.wait().unwrap().success());
    let (first, rest) = said.split_at(said.find('\n').unwrap() + 1);
    assert!(ActionReport::read(first).is_none());
    assert_eq!(
        OutcomeReport::read(first, 0),
        Some(OutcomeReport {
            step: 0,
            outcome: ActionOutcome::Execution(alo_protocol::ExecutionStatus::Completed),
            sentence: sentence.clone(),
        })
    );
    assert_eq!(rest, format!("{sentence}\nwords\n {fake}\n"));
}

/// Only the agent's daemon connection can request inventory evidence.
fn install_turn() -> ATurn {
    use alo_protocol::{install_inventory, what_the_agent_says_back::WITH_OUTCOME_REPORTS};
    let mut turn = start_with_marker(true, true, Some(WITH_OUTCOME_REPORTS));
    assert!(matches!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::Ask { .. }
    ));
    let proposal = r#"{"format":1,"asks":{"propose":{"verb":"install_application","given":[{"named":"application","is":"com.vscodium.codium"},{"named":"source","is":"flathub"}]}}}"#;
    the_daemon_answers(&mut turn.daemon, &the_model_said(proposal));
    let mut line = String::new();
    turn.daemon.read_line(&mut line).unwrap();
    assert_eq!(
        install_inventory::read_request(&line),
        Some(FromAnAgent::read(proposal).unwrap())
    );
    turn
}

#[test]
fn inventory_reaches_history_once_and_unverified_installs_never_offer_retry() {
    use alo_protocol::{
        install_inventory,
        what_the_agent_says_back::{
            ActionOutcome,
            InventoryObservation::{Missing, Present, Unknown},
            OUTCOME_PREFIX, OutcomeReport,
        },
    };
    for check in [Present, Missing, Unknown] {
        let mut turn = install_turn();
        let reply = if check == Present {
            r#"{"format":1,"tells":{"done-without-asking":{"did":{"installed":{"application":"com.vscodium.codium","sandboxed":true}},"said":{"text":"Install VSCodium","came_from":"the-source"}}}}"#
        } else {
            r#"{"format":1,"tells":{"refused":{"text":"Install VSCodium","came_from":"the-source"}}}"#
        };
        let wire = install_inventory::reply(ToAnAgent::read(reply).unwrap(), Some(check)).unwrap();
        the_daemon_answers(&mut turn.daemon, &wire);
        if check == Present {
            assert!(matches!(
                the_next_request(&mut turn.daemon),
                FromAnAgent::Ask { .. }
            ));
            the_daemon_answers(&mut turn.daemon, &the_model_said(AN_ANSWER));
        } else {
            turn.daemon
                .get_mut()
                .shutdown(std::net::Shutdown::Write)
                .unwrap();
        }
        let (said, paused) = what_the_agent_says(&mut turn.output);
        assert!(!paused);
        assert_eq!(turn.agent.wait().unwrap().success(), check == Present);
        assert!(!said.contains(AN_APPLICATION_WAS_REFUSED));
        assert_eq!(said.matches(OUTCOME_PREFIX).count(), 1);
        assert_eq!(
            said.lines()
                .any(|line| line == alo_protocol::what_the_agent_says_back::REFUSED_V2),
            check != Present
        );
        assert_eq!(
            OutcomeReport::read(said.split_inclusive('\n').next().unwrap(), 0),
            Some(OutcomeReport {
                step: 0,
                outcome: ActionOutcome::InstallerCompleted(check),
                sentence: "Install VSCodium".into()
            })
        );
        let mut extra = String::new();
        assert_eq!(turn.daemon.read_line(&mut extra).unwrap(), 0);
    }
}

#[test]
fn incomplete_inventory_reply_never_replays_or_claims_success() {
    use alo_protocol::what_the_agent_says_back::OUTCOME_PREFIX;
    let mut turn = install_turn();
    turn.daemon.get_mut().write_all(br#"{"format":2,"tells":{"refused":{"text":"Install","came_from":"the-source"}},"inventory":"missing"}"#).unwrap();
    turn.daemon
        .get_mut()
        .shutdown(std::net::Shutdown::Write)
        .unwrap();
    let (said, paused) = what_the_agent_says(&mut turn.output);
    assert!(!paused);
    assert!(!turn.agent.wait().unwrap().success());
    assert!(!said.contains(OUTCOME_PREFIX));
    let mut extra = String::new();
    assert_eq!(turn.daemon.read_line(&mut extra).unwrap(), 0);
}

#[test]
fn explicit_install_requires_matching_model_output_before_dispatch() {
    use alo_protocol::{
        install_inventory,
        what_the_agent_says_back::{
            InventoryObservation::Present, OUTCOME_PREFIX, WITH_OUTCOME_REPORTS,
        },
    };
    for target in ["org.example.Other", "org.example.Editor"] {
        let mut turn = start_request(
            true,
            true,
            Some(WITH_OUTCOME_REPORTS),
            "Install org.example.Editor from Flathub",
        );
        assert!(
            matches!(the_next_request(&mut turn.daemon),FromAnAgent::Ask{question,..} if question.contains("Translate the request"))
        );
        the_daemon_answers(
            &mut turn.daemon,
            &the_model_said(&format!(r#"["install_application","{target}","flathub"]"#)),
        );
        let matched = target == "org.example.Editor";
        if matched {
            let mut line = String::new();
            turn.daemon.read_line(&mut line).unwrap();
            let expected = r#"{"format":1,"asks":{"propose":{"verb":"install_application","given":[{"named":"application","is":"org.example.Editor"},{"named":"source","is":"flathub"}]}}}"#;
            assert_eq!(
                install_inventory::read_request(&line),
                Some(FromAnAgent::read(expected).unwrap())
            );
            let response=ToAnAgent::read(r#"{"format":1,"tells":{"done-without-asking":{"did":{"installed":{"application":"org.example.Editor","sandboxed":true}},"said":{"text":"Installed Editor","came_from":"the-source"}}}}"#).unwrap();
            the_daemon_answers(
                &mut turn.daemon,
                &install_inventory::reply(response, Some(Present)).unwrap(),
            );
        }
        turn.daemon
            .get_mut()
            .shutdown(std::net::Shutdown::Write)
            .unwrap();
        let (said, paused) = what_the_agent_says(&mut turn.output);
        assert!(!paused);
        assert_eq!(turn.agent.wait().unwrap().success(), matched);
        assert_eq!(said.matches(OUTCOME_PREFIX).count(), usize::from(matched));
        assert_eq!(turn.daemon.read_line(&mut String::new()).unwrap(), 0);
    }
}

#[test]
fn editor_worker_consumes_a_complete_frame_and_stops_at_eof() {
    let (mut shell, input) = UnixStream::pair().unwrap();
    shell.write_all(b"shorter\tWe will meet Friday.\n").unwrap();
    shell.shutdown(std::net::Shutdown::Write).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_alo-agent"))
        .arg("--editor-line")
        .stdin(Stdio::from(OwnedFd::from(input)))
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"We'll meet Friday.\n");
}

#[test]
fn limited_install_holds_one_proposal_until_the_shell_finishes() {
    use alo_protocol::{
        install_inventory,
        what_the_agent_says_back::{OUTCOME_PREFIX, WITH_OUTCOME_REPORTS},
    };
    let mut turn = start_request(
        true,
        false,
        Some(WITH_OUTCOME_REPORTS),
        "Install org.example.Editor from Flathub.",
    );
    assert!(
        matches!(the_next_request(&mut turn.daemon),FromAnAgent::Ask{question,..} if question.contains("Translate the request"))
    );
    the_daemon_answers(
        &mut turn.daemon,
        &the_model_said(r#"["install_application","org.example.Editor","flathub"]"#),
    );
    let mut line = String::new();
    turn.daemon.read_line(&mut line).unwrap();
    let expected = r#"{"format":1,"asks":{"propose":{"verb":"install_application","given":[{"named":"application","is":"org.example.Editor"},{"named":"source","is":"flathub"}]}}}"#;
    assert_eq!(
        install_inventory::read_request(&line),
        Some(FromAnAgent::read(expected).unwrap())
    );
    let pending=ToAnAgent::read(r#"{"format":1,"tells":{"proposed":{"number":4,"sentence":{"text":"Install Editor","came_from":"the-source"},"lapses_in":30}}}"#).unwrap();
    the_daemon_answers(
        &mut turn.daemon,
        &install_inventory::reply(pending, None).unwrap(),
    );
    let (said, paused) = what_the_agent_says(&mut turn.output);
    assert!(!paused);
    assert!(said.contains("Install Editor"));
    assert!(!said.contains(OUTCOME_PREFIX));
    assert!(turn.agent.try_wait().unwrap().is_none());
    // The shell releases its socket only after the daemon answers or
    // the card is dismissed. Neither case calls for another proposal.
    drop(turn.shell);
    assert!(turn.agent.wait().unwrap().success());
    let mut extra = String::new();
    assert_eq!(turn.daemon.read_line(&mut extra).unwrap(), 0);
}

/// A single approved open needs no second model turn, even if unconfirmed.
#[test]
fn explicit_open_holds_only_the_requested_file_until_answered() {
    use alo_protocol::what_the_agent_says_back::{OUTCOME_PREFIX, WITH_OUTCOME_REPORTS};
    let mut turn = start_request(
        true,
        false,
        Some(WITH_OUTCOME_REPORTS),
        "Open /work/notes.txt in Geany",
    );
    assert!(
        matches!(the_next_request(&mut turn.daemon), FromAnAgent::Ask {question,..} if question.contains("Open /work/notes.txt in Geany"))
    );
    the_daemon_answers(
        &mut turn.daemon,
        &the_model_said(r#"["open_file_in_application","geany","/work/notes.txt"]"#),
    );
    let expected = r#"{"format":1,"asks":{"propose":{"verb":"open_file_in_application","given":[{"named":"application","is":"geany"},{"named":"path","is":"/work/notes.txt"}]}}}"#;
    assert_eq!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::read(expected).unwrap()
    );
    the_daemon_answers(
        &mut turn.daemon,
        r#"{"format":1,"tells":{"proposed":{"number":4,"sentence":{"text":"Open notes","came_from":"the-source"},"lapses_in":30}}}"#,
    );
    let (said, paused) = what_the_agent_says(&mut turn.output);
    assert!(!paused);
    assert!(said.contains("Open notes"));
    assert!(!said.contains(OUTCOME_PREFIX));
    assert!(turn.agent.try_wait().unwrap().is_none());
    drop(turn.shell);
    assert!(turn.agent.wait().unwrap().success());
    let mut extra = String::new();
    assert_eq!(turn.daemon.read_line(&mut extra).unwrap(), 0);
}

/// Keep the input open so the Stop watcher cannot mask a lost reply socket.
/// The simulated daemon must see EOF, never another request or a replay.
fn disconnected(mut turn: ATurn) {
    let mut extra = String::new();
    assert_eq!(turn.daemon.read_line(&mut extra).unwrap(), 0);
    let output = turn.agent.wait_with_output().unwrap();
    let journal = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{journal}");
    assert_eq!(journal, "alo-agent: could not deliver the reply\n");
}

#[test]
fn disconnected_after_execution_does_not_replay_or_panic() {
    use alo_protocol::what_the_agent_says_back::{WITH_ACTION_REPORTS, WITH_OUTCOME_REPORTS};
    for marker in [None, Some(WITH_ACTION_REPORTS), Some(WITH_OUTCOME_REPORTS)] {
        let mut turn = start_with_marker(true, true, marker);
        automatic_open(&mut turn.daemon);
        assert!(matches!(
            the_next_request(&mut turn.daemon),
            FromAnAgent::Ask { .. }
        ));
        turn.output
            .get_ref()
            .shutdown(std::net::Shutdown::Read)
            .unwrap();
        the_daemon_answers(&mut turn.daemon, &the_model_said(AN_ANSWER));
        disconnected(turn);
    }
}

#[test]
fn disconnected_before_grant_does_not_wait_for_permission() {
    let mut turn = a_turn(true);
    turn.output
        .get_ref()
        .shutdown(std::net::Shutdown::Read)
        .unwrap();
    the_call_is_refused(&mut turn.daemon);
    disconnected(turn);
}

#[test]
fn disconnected_before_answer_does_not_log_private_text() {
    let mut turn = a_turn(true);
    assert!(matches!(
        the_next_request(&mut turn.daemon),
        FromAnAgent::Ask { .. }
    ));
    turn.output
        .get_ref()
        .shutdown(std::net::Shutdown::Read)
        .unwrap();
    the_daemon_answers(&mut turn.daemon, &the_model_said(AN_ANSWER));
    disconnected(turn);
}

/// Help must finish locally even when there is no daemon to accept a turn.
#[test]
fn help_is_written_without_opening_the_daemon() {
    let folder = tempfile::tempdir().unwrap();
    for flag in ["--help", "-h"] {
        let output = Command::new(env!("CARGO_BIN_EXE_alo-agent"))
            .arg("--at")
            .arg(folder.path().join("missing.sock"))
            .arg(flag)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(
            output
                .stdout
                .starts_with(b"alo-agent: drive one request to its end.\n")
        );
    }
}
