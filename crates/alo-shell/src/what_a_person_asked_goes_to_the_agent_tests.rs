//! The road a person's words take, against a stand-in agent on a real socket.
//!
//! **What is substituted and what is not.** The socket is real, the thread is
//! real, the lines are real, and the stand-in is a listener in this process
//! answering the way `alo-agent` answers. What it does not prove is that
//! systemd starts the real agent on the other end — that is
//! `alo-asking.socket`'s and is held by `alo-image`'s tests against the units
//! themselves.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::WhoAsked;
use super::{TheAgentsDoor, WHERE_WORDS_GO, WhatCameBack};
use crate::the_tasks_a_person_opened::WhichTask;
use crate::what_the_agent_may_reach::WhatTheAgentMayReach;

/// A socket of this test's own.
///
/// Named from `what` and not from a count, because two tests that happened to
/// want the same number of anything would otherwise share a path — which is a
/// mistake this repository has now made in three crates.
fn a_socket(what: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("alo-asking-{}-{what}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    at.join("socket")
}

/// A stand-in agent that answers `said` to one request and stops.
///
/// Reports the line it was handed, so a test can say what really crossed rather
/// than describe it.
fn an_agent_answering(at: &PathBuf, said: &'static str) -> std::sync::mpsc::Receiver<String> {
    let listening = UnixListener::bind(at).unwrap();
    let (telling, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Ok((talking, _)) = listening.accept() else {
            return;
        };
        let mut line = String::new();
        if BufReader::new(&talking).read_line(&mut line).is_err() {
            return;
        }
        drop(telling.send(line));
        let mut writing = &talking;
        let _ = writing.write_all(said.as_bytes());
        let _ = writing.flush();
        drop(talking);
    });
    heard
}

/// Wait for one answer without blocking a test for ever.
fn one_answer(door: &TheAgentsDoor) -> WhatCameBack {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Some(came) = door.whatever_came_back().into_iter().next() {
            return came;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("nothing came back within ten seconds");
}

/// **The whole road: one line out, and what the agent said comes back.**
#[test]
fn what_a_person_typed_goes_out_and_the_answer_comes_back() {
    let at = a_socket("round-trip");
    let heard = an_agent_answering(&at, "Three are unpaid.\n");
    let door = TheAgentsDoor::at(&at);

    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(0)),
        "how many invoices are unpaid?",
        &WhatTheAgentMayReach::default(),
        None,
    );

    assert_eq!(heard.recv().unwrap(), "how many invoices are unpaid?\n");
    let came = one_answer(&door);
    assert_eq!(came.said, "Three are unpaid.");
    assert!(!came.the_machines_fault);
    assert_eq!(came.who, WhoAsked::ATaskWindow(WhichTask::numbered(0)));

    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **Every line the agent wrote, not the first one.**
///
/// `alo-agent` prints a waiting change as two lines and **the sentence is on
/// the second**. Reading one line would hand a person *a change is waiting for
/// you to answer, as number 7* and silently drop the sentence they are being
/// asked to approve — which is the one thing on this wire that must never be
/// lost, because what a person approves is that sentence.
#[test]
fn a_waiting_change_keeps_the_sentence_a_person_approves() {
    let at = a_socket("two-lines");
    let heard = an_agent_answering(
        &at,
        "a change is waiting for you to answer, as number 7:\n  rename march.pdf to \
         march-final.pdf\n",
    );
    let door = TheAgentsDoor::at(&at);

    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(3)),
        "rename the march invoice",
        &WhatTheAgentMayReach::default(),
        None,
    );
    assert_eq!(heard.recv().unwrap(), "rename the march invoice\n");

    let came = one_answer(&door);
    assert!(
        came.said.contains("rename march.pdf to march-final.pdf"),
        "the sentence a person approves was dropped: {:?}",
        came.said
    );
    assert!(came.said.contains("number 7"), "{:?}", came.said);
    assert!(!came.the_machines_fault);

    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **Nothing listening is an answer, not a fault to stop for.**
///
/// A desktop with no daemon running is in exactly this state, and a compositor
/// that treated it as an error would refuse to draw because nobody had signed
/// in yet.
#[test]
fn a_machine_with_nothing_listening_says_so_and_keeps_going() {
    let at = a_socket("nobody-there");
    let _ = std::fs::remove_file(&at);
    let door = TheAgentsDoor::at(&at);

    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(1)),
        "anything",
        &WhatTheAgentMayReach::default(),
        None,
    );

    let came = one_answer(&door);
    assert!(came.the_machines_fault, "{:?}", came.said);
    assert!(
        came.said.contains("nothing is listening"),
        "{:?}",
        came.said
    );

    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **An agent that closes with nothing written is the machine's fault**, not an
/// empty answer put in front of a person.
#[test]
fn an_agent_that_says_nothing_is_the_machines_fault() {
    let at = a_socket("silent");
    let _heard = an_agent_answering(&at, "");
    let door = TheAgentsDoor::at(&at);

    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(2)),
        "anything",
        &WhatTheAgentMayReach::default(),
        None,
    );

    let came = one_answer(&door);
    assert!(came.the_machines_fault, "{:?}", came.said);
    assert!(came.said.contains("without answering"), "{:?}", came.said);

    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **Asking does not block**, which is what lets this be read from a frame
/// loop.
///
/// The stand-in accepts and then says nothing for a second. `ask` must come
/// back immediately regardless — a compositor that waited here would stop every
/// window on the machine from drawing until a provider answered.
#[test]
fn asking_comes_back_at_once_however_slow_the_agent_is() {
    let at = a_socket("slow");
    let listening = UnixListener::bind(&at).unwrap();
    std::thread::spawn(move || {
        let Ok((talking, _)) = listening.accept() else {
            return;
        };
        std::thread::sleep(Duration::from_secs(1));
        let mut writing = &talking;
        let _ = writing.write_all(b"late\n");
    });
    let door = TheAgentsDoor::at(&at);

    let began = Instant::now();
    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(0)),
        "anything",
        &WhatTheAgentMayReach::default(),
        None,
    );
    let took = began.elapsed();
    assert!(
        took < Duration::from_millis(200),
        "asking took {took:?}, so it waited for the agent"
    );
    // And nothing has come back yet, which is the other half of not waiting.
    assert!(door.whatever_came_back().is_empty());

    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **One answer reaches one window once.** Drained rather than read, the same
/// rule the other end of this road keeps.
#[test]
fn an_answer_is_handed_over_once() {
    let at = a_socket("once");
    let _heard = an_agent_answering(&at, "done\n");
    let door = TheAgentsDoor::at(&at);

    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(0)),
        "anything",
        &WhatTheAgentMayReach::default(),
        None,
    );
    let came = one_answer(&door);
    assert_eq!(came.said, "done");
    assert!(
        door.whatever_came_back().is_empty(),
        "the same answer came back twice"
    );

    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// The default door is the one ADR 0109 published.
#[test]
fn the_default_door_is_the_one_the_decision_published() {
    assert_eq!(
        TheAgentsDoor::default().socket(),
        std::path::Path::new(WHERE_WORDS_GO)
    );
    assert_eq!(WHERE_WORDS_GO, "/run/alo-asking/socket");
}

/// A stand-in agent that reads `lines` lines, answers `said`, and stops —
/// reporting everything it read, so a test can hold what crossed whole.
fn an_agent_reading(
    at: &PathBuf,
    lines: usize,
    said: &'static str,
) -> std::sync::mpsc::Receiver<String> {
    let listening = UnixListener::bind(at).unwrap();
    let (telling, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Ok((talking, _)) = listening.accept() else {
            return;
        };
        let mut reading = BufReader::new(&talking);
        let mut all = String::new();
        for _ in 0..lines {
            if reading.read_line(&mut all).is_err() {
                return;
            }
        }
        drop(telling.send(all));
        let mut writing = &talking;
        let _ = writing.write_all(said.as_bytes());
        let _ = writing.flush();
        drop(talking);
    });
    heard
}

/// **A follow-up carries exactly the conversation so far, after the request**
/// — and a reply typed over two lines still crosses as one request (ADR 0138).
#[test]
fn a_follow_up_carries_the_conversation_after_the_request() {
    use alo_instructing::{AnEarlierTurn, TheConversationSoFar};

    let at = a_socket("follow-up");
    let heard = an_agent_reading(&at, 4, "april.pdf, at 40 KB.\n");
    let door = TheAgentsDoor::at(&at);
    let earlier = TheConversationSoFar::of(vec![
        AnEarlierTurn::ThePersonSaid("list the files in /home/anna".to_owned()),
        AnEarlierTurn::AloAnswered("march.pdf and april.pdf".to_owned()),
    ]);

    door.ask_following(
        WhoAsked::ATaskWindow(WhichTask::numbered(0)),
        "and how big is\nthe biggest one?",
        &earlier,
        &WhatTheAgentMayReach::these(vec![PathBuf::from("/home/anna")]),
        None,
    );

    let crossed = heard.recv().unwrap();
    let lines: Vec<&str> = crossed.lines().collect();
    assert_eq!(
        lines.as_slice(),
        [
            "alo-may-reach:/home/anna",
            "and how big is the biggest one?",
            earlier.written().as_str(),
            "alo-this-window:",
        ],
        "{crossed}"
    );
    assert_eq!(
        TheConversationSoFar::read(lines.get(2).copied().unwrap_or_default()),
        Ok(earlier)
    );
    assert_eq!(one_answer(&door).said, "april.pdf, at 40 KB.");

    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **A first request carries no conversation**: the marker alone, so a current
/// agent is not left waiting for a line that will not come.
#[test]
fn a_first_request_carries_the_marker_and_no_conversation() {
    let at = a_socket("first-request");
    let heard = an_agent_reading(&at, 3, "Three are unpaid.\n");
    let door = TheAgentsDoor::at(&at);

    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(0)),
        "how many invoices are unpaid?",
        &WhatTheAgentMayReach::default(),
        None,
    );

    assert_eq!(
        heard.recv().unwrap(),
        "how many invoices are unpaid?\nalo-earlier:\nalo-this-window:\n"
    );
    let _ = one_answer(&door);
    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **A request says where the person's folders are**, on the fifth line — and
/// the marker alone where the shell knows no home, so a current agent is never
/// left waiting for it.
#[test]
fn a_request_carries_where_the_persons_folders_are() {
    let at = a_socket("their-folders");
    let heard = an_agent_reading(&at, 4, "Made it.\n");
    let door = TheAgentsDoor::at(&at);
    let home = alo_instructing::ThePersonsFolders::of(
        std::path::Path::new("/var/home/alo"),
        [("Documents", std::path::Path::new("/var/home/alo/Documents"))],
    )
    .unwrap();

    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(0)),
        "make a folder called demo in my Documents",
        &WhatTheAgentMayReach::default(),
        Some(&home),
    );

    let crossed = heard.recv().unwrap();
    let lines: Vec<&str> = crossed.lines().collect();
    assert_eq!(lines.len(), 4, "{crossed}");
    assert_eq!(
        alo_instructing::ThePersonsFolders::read_the_line(
            lines.get(3).copied().unwrap_or_default()
        ),
        Ok(Some(home)),
        "{crossed}"
    );
    let _ = one_answer(&door);
    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **At full access the request says so, on the line after the person's
/// folders** — the walk of 2026-11-11, where nothing granted was told to the
/// model as nothing reachable. Below full access it is the marker alone.
#[test]
fn a_request_says_whether_the_person_chose_full_access() {
    for (at_full_access, last) in [(true, "alo-full-access:yes"), (false, "alo-full-access:")] {
        let at = a_socket(if at_full_access {
            "full-access"
        } else {
            "below-full-access"
        });
        let heard = an_agent_reading(&at, 5, "Desktop, Documents and Downloads.\n");
        let door = TheAgentsDoor::at(&at);

        door.ask(
            WhoAsked::ATaskWindow(WhichTask::numbered(0)),
            "what folders are in this window",
            &WhatTheAgentMayReach {
                folders: Vec::new(),
                at_full_access,
                applications: None,
            },
            None,
        );

        let crossed = heard.recv().unwrap();
        assert_eq!(
            crossed,
            format!(
                "what folders are in this window\nalo-earlier:\nalo-this-window:\n\
                 alo-their-folders:\n{last}\n"
            ),
            "no folders line is sent at full access, and the level is the last line"
        );
        let _ = one_answer(&door);
        let _ = std::fs::remove_dir_all(at.parent().unwrap());
    }
}

/// **The applications installed travel on the line after full access**, by
/// identifier and name and nothing else (the owner, 2026-11-14: *"Yes, send
/// app names"*) — and a shell that knows none sends the marker alone.
#[test]
fn a_request_carries_the_applications_installed_by_name() {
    let vscodium =
        alo_instructing::TheApplicationsInstalled::of([("com.vscodium.codium", Some("VSCodium"))]);
    for (applications, last) in [
        (
            Some(vscodium),
            r#"alo-their-applications:{"com.vscodium.codium":"VSCodium"}"#,
        ),
        (None, "alo-their-applications:"),
    ] {
        let at = a_socket(if applications.is_some() {
            "with-applications"
        } else {
            "with-no-applications"
        });
        let heard = an_agent_reading(&at, 6, "Opened.\n");
        let door = TheAgentsDoor::at(&at);

        door.ask(
            WhoAsked::ATaskWindow(WhichTask::numbered(0)),
            "open hello.txt in vscodium",
            &WhatTheAgentMayReach::these(Vec::new()).with_these_applications(applications),
            None,
        );

        let crossed = heard.recv().unwrap();
        assert_eq!(
            crossed,
            format!(
                "open hello.txt in vscodium\nalo-earlier:\nalo-this-window:\n\
                 alo-their-folders:\nalo-full-access:\n{last}\n"
            ),
            "the applications are the seventh line"
        );
        let _ = one_answer(&door);
        let _ = std::fs::remove_dir_all(at.parent().unwrap());
    }
}

/// **A request about a window carries it on the fourth line**, after the
/// conversation's marker and before the folders' — and nothing else about the
/// window crosses.
#[test]
fn a_request_about_a_window_carries_it_after_the_conversation() {
    use alo_instructing::{TheConversationSoFar, TheWindowOffered};

    let at = a_socket("about-a-window");
    let heard = an_agent_reading(&at, 4, "It is a note about the next chapter.\n");
    let door = TheAgentsDoor::at(&at);
    let window = TheWindowOffered::of("The next chapter", "org.gnome.TextEditor").unwrap();

    door.ask_about(
        WhoAsked::ATaskWindow(WhichTask::numbered(0)),
        "summarise this",
        &TheConversationSoFar::nothing(),
        Some(&window),
        &WhatTheAgentMayReach::default(),
        None,
    );

    let crossed = heard.recv().unwrap();
    assert_eq!(
        crossed,
        format!(
            "summarise this\nalo-earlier:\n{}\nalo-their-folders:\n",
            window.written()
        )
    );
    assert_eq!(
        TheWindowOffered::read_the_line(crossed.lines().nth(2).unwrap_or_default()),
        Ok(Some(window))
    );
    let _ = one_answer(&door);
    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **A shell tells its agent the answer follows**, on the eighth line, and
/// **a reply that pauses for the person's answer is read to the pause** with
/// the turn kept open — not to a close that never comes.
#[test]
fn a_reply_that_pauses_for_the_answer_is_read_to_the_pause() {
    let at = a_socket("pauses");
    let listening = UnixListener::bind(&at).unwrap();
    let (telling, heard) = std::sync::mpsc::channel();
    let agent = std::thread::spawn(move || {
        let (talking, _) = listening.accept().unwrap();
        let mut reading = BufReader::new(&talking);
        let mut lines = Vec::new();
        for _ in 0..7 {
            let mut line = String::new();
            reading.read_line(&mut line).unwrap();
            lines.push(line);
        }
        drop(telling.send(lines));
        let mut writing = &talking;
        writing
            .write_all(
                b"a change is waiting for you to answer, as number 7:\n  Open hello.txt\n \
                  alo-waiting-for-the-answer\nalo-waiting-for-the-answer\n",
            )
            .unwrap();
        // Kept open, as an agent waiting for the answer keeps it.
        talking
    });
    let door = TheAgentsDoor::at(&at);
    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(1)),
        "open hello.txt in vscodium",
        &WhatTheAgentMayReach::default(),
        None,
    );

    let lines = heard.recv().unwrap();
    assert_eq!(
        lines.last().map(String::as_str),
        Some("alo-answer-follows:v2\n"),
        "{lines:?}"
    );
    let came = one_answer(&door);
    assert!(came.the_turn_goes_on, "the pause was not read as one");
    assert!(came.the_turn.is_some(), "the turn was not kept");
    assert_eq!(
        came.said,
        "a change is waiting for you to answer, as number 7:\n  Open hello.txt\n \
         alo-waiting-for-the-answer",
        "a line with a space in front was read as the pause, or the sentence was lost"
    );
    drop(agent.join().unwrap());
    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **A reply that ends by closing is an agent that does not go on**, whatever
/// it said, which is every agent from before the eighth line.
#[test]
fn a_reply_that_ends_by_closing_does_not_go_on() {
    let at = a_socket("closes");
    let _heard = an_agent_answering(&at, "It is in Invoices.\n");
    let door = TheAgentsDoor::at(&at);
    door.ask(
        WhoAsked::ATaskWindow(WhichTask::numbered(2)),
        "where is march.pdf?",
        &WhatTheAgentMayReach::default(),
        None,
    );
    let came = one_answer(&door);
    assert_eq!(came.said, "It is in Invoices.");
    assert!(!came.the_turn_goes_on);
    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// **What the agent says after the answer arrives like any answer**, for the
/// window that asked.
#[test]
fn what_the_agent_says_next_is_heard_on_its_turn() {
    let (ours, agents_end) = std::os::unix::net::UnixStream::pair().unwrap();
    let door = TheAgentsDoor::at(&a_socket("hears-the-rest"));
    door.hear_the_rest(WhoAsked::ATaskWindow(WhichTask::numbered(4)), ours);
    (&agents_end).write_all(b"Saved.\n").unwrap();
    drop(agents_end);

    let came = one_answer(&door);
    assert_eq!(came.who, WhoAsked::ATaskWindow(WhichTask::numbered(4)));
    assert_eq!(came.said, "Saved.");
    assert!(!came.the_turn_goes_on);
    assert!(!came.the_machines_fault);
}

/// **The next change after an answer is a pause too**: heard on the rest, it
/// keeps the turn for its own card.
#[test]
fn a_second_change_heard_on_the_rest_keeps_the_turn() {
    let (ours, agents_end) = std::os::unix::net::UnixStream::pair().unwrap();
    let door = TheAgentsDoor::at(&a_socket("second-pause"));
    door.hear_the_rest(WhoAsked::ATaskWindow(WhichTask::numbered(5)), ours);
    (&agents_end)
        .write_all(
            b"a change is waiting for you to answer, as number 8:\n  Save hello.txt\n\
              alo-waiting-for-the-answer\n",
        )
        .unwrap();

    let came = one_answer(&door);
    assert!(
        came.the_turn_goes_on,
        "the second pause was not read as one"
    );
    assert!(
        came.the_turn.is_some(),
        "the turn was not kept for the card"
    );
    assert_eq!(
        came.said,
        "a change is waiting for you to answer, as number 8:\n  Save hello.txt"
    );
    // **The shell has not shut its side**, which the agent would read as Stop.
    agents_end.set_nonblocking(true).unwrap();
    let read = (&agents_end).read(&mut [0_u8; 1]);
    assert!(
        matches!(&read, Err(why) if why.kind() == std::io::ErrorKind::WouldBlock),
        "the shell closed or wrote on the turn: {read:?}"
    );
}

/// Drive the actual reader on both sides of a pause, then start a fresh request.
#[test]
fn automatic_reports_are_local_to_the_request_even_when_stopped() {
    use alo_protocol::ExecutionStatus::{Completed, Failed, Unknown};
    use alo_protocol::what_the_agent_says_back::{OutcomeReport, THE_REPLY_WAITS};
    use alo_tasks::{ATask, ActionOutcome, TaskAction};
    use std::os::unix::net::UnixStream;
    let task = || ATask::asked_for("Open", alo_models::InferenceSource::ThisMachine);
    let mut tasks = crate::the_tasks_a_person_opened::TheTasks::none_yet();
    let which = tasks.and_now_this_one(task());
    let other = tasks.and_now_this_one(task());
    let who = WhoAsked::ATaskWindow(which);
    let report = |step, status| {
        OutcomeReport {
            step,
            outcome: alo_protocol::what_the_agent_says_back::ActionOutcome::Execution(status),
            sentence: "Open".into(),
        }
        .written()
        .unwrap()
    };
    let (socket, mut agent) = UnixStream::pair().unwrap();
    let first = report(0, Completed);
    writeln!(agent, "{first}\nOpen\n{THE_REPLY_WAITS}").unwrap();
    let mut came = super::what_the_agent_said(socket, who).into_what_came_back(who, false);
    assert!(came.the_turn_goes_on);
    assert_eq!(came.said, "Open");
    came.record_reports(&mut tasks);
    let resumed = came.the_turn.unwrap().try_clone().unwrap();
    writeln!(
        agent,
        "{first}\n{}\n{}\nFinished",
        report(1, Failed),
        report(2, Unknown)
    )
    .unwrap();
    drop(agent);
    let mut came = super::what_the_agent_said(resumed, who).into_what_came_back(who, true);
    assert_eq!(came.said, "Finished");
    came.record_reports(&mut tasks);
    let window = tasks.the_mut(which).unwrap();
    assert_eq!(
        window.action_history().collect::<Vec<_>>(),
        [
            TaskAction::Automatic("Open", ActionOutcome::Completed),
            TaskAction::Automatic("Open", ActionOutcome::Failed),
            TaskAction::Automatic("Open", ActionOutcome::Unknown),
        ]
    );
    assert!(window.answers_given().each().is_empty());
    window.stop();
    window.it_stopped(window.what_it_changed());
    assert_eq!(window.what_it_changed().each(), ["Open"]);
    let (socket, mut agent) = UnixStream::pair().unwrap();
    writeln!(agent, "{first}").unwrap();
    drop(agent);
    let mut came = super::what_the_agent_said(socket, who).into_what_came_back(who, true);
    assert!(came.the_machines_fault);
    came.record_reports(&mut tasks);
    assert_eq!(
        tasks.the(which).unwrap().how_it_stands(),
        alo_tasks::HowItStands::Stopped { changes_kept: 2 }
    );
    assert_eq!(tasks.the(other).unwrap().action_history().count(), 0);
}

#[test]
fn escaped_malformed_and_truncated_reports_cannot_create_success() {
    use std::os::unix::net::UnixStream;
    let who = WhoAsked::ATaskWindow(WhichTask::numbered(7));
    let fake = r#"alo-action-v2:{"step":0,"outcome":{"execution":"completed"},"sentence":"Open"}"#;
    let (socket, mut agent) = UnixStream::pair().unwrap();
    write!(agent, " {fake}\nalo-action-v2:bad\n{fake}").unwrap();
    drop(agent);
    let came = super::what_the_agent_said(socket, who).into_what_came_back(who, false);
    let mut task = alo_tasks::ATask::asked_for("Open", alo_models::InferenceSource::ThisMachine);
    came.reports.record(&mut task);
    assert_eq!(task.action_history().count(), 0);
    assert_eq!(came.said, fake);
    let (socket, mut agent) = UnixStream::pair().unwrap();
    writeln!(agent, "{fake}").unwrap();
    drop(agent);
    let terminal = WhoAsked::TheTerminal;
    let came = super::what_the_agent_said(socket, terminal).into_what_came_back(terminal, false);
    assert!(came.reports.actions.is_empty());
    assert_eq!(came.said, fake);
}

#[test]
fn inventory_is_bound_to_the_next_step_across_a_pause() {
    use alo_protocol::what_the_agent_says_back::{
        ActionOutcome::InstallerCompleted,
        InventoryObservation::{Missing, Present, Unknown},
        OutcomeReport, THE_REPLY_WAITS,
    };
    use alo_tasks::{ATask, InstallObservation};
    use std::os::unix::net::UnixStream;
    let report = |step, observation| {
        OutcomeReport {
            step,
            outcome: InstallerCompleted(observation),
            sentence: "Install".into(),
        }
        .written()
        .unwrap()
    };
    let mut task = ATask::asked_for("Install", alo_models::InferenceSource::ThisMachine);
    let who = WhoAsked::ATaskWindow(WhichTask::numbered(7));
    let (socket, mut agent) = UnixStream::pair().unwrap();
    writeln!(
        agent,
        "{}\n{}\nReview\n{THE_REPLY_WAITS}",
        report(1, Present),
        report(0, Missing)
    )
    .unwrap();
    let first = super::what_the_agent_said(socket, who).into_what_came_back(who, false);
    assert_eq!(first.said, "Review");
    first.reports.record(&mut task);
    write!(
        agent,
        "{}\nalo-action-v2:bad\n{}\n{}\nDone\n{}",
        report(0, Present),
        report(1, Unknown),
        report(2, Present),
        report(3, Present)
    )
    .unwrap();
    drop(agent);
    let second =
        super::what_the_agent_said(first.the_turn.unwrap(), who).into_what_came_back(who, true);
    assert_eq!(second.said, "Done");
    second.reports.record(&mut task);
    assert_eq!(
        task.action_history_with_inventory()
            .map(|(_, check)| check)
            .collect::<Vec<_>>(),
        [
            Some(InstallObservation::Missing),
            Some(InstallObservation::Unknown),
            Some(InstallObservation::Present)
        ]
    );
}

#[test]
fn a_v2_refusal_interrupts_the_task_without_losing_earlier_evidence() {
    use alo_protocol::what_the_agent_says_back::{
        ActionOutcome, InventoryObservation, OutcomeReport, REFUSED_V2, never_read_as_the_end,
    };
    use std::os::unix::net::UnixStream;
    let who = WhoAsked::ATaskWindow(WhichTask::numbered(7));
    let report = OutcomeReport {
        step: 0,
        outcome: ActionOutcome::InstallerCompleted(InventoryObservation::Missing),
        sentence: "Install".into(),
    }
    .written()
    .unwrap();
    let hear = |who, body: &str| {
        let (socket, mut agent) = UnixStream::pair().unwrap();
        agent.write_all(body.as_bytes()).unwrap();
        drop(agent);
        super::what_the_agent_said(socket, who).into_what_came_back(who, false)
    };
    let came = hear(who, &format!("{report}\n{REFUSED_V2}\nCould not install\n"));
    assert!(came.the_machines_fault);
    assert_eq!(came.said, "Could not install");
    assert_eq!(came.reports.actions, [format!("{report}\n")]);
    assert!(came.the_turn.is_none());
    let text = format!("message\n{REFUSED_V2}\n");
    assert!(!hear(who, &never_read_as_the_end(&text)).the_machines_fault);
    assert!(!hear(WhoAsked::TheTerminal, &text).the_machines_fault);
}

/// The agent keeps a paused request until Stop closes the sending side.
/// The queued request can take its place only after the peer goes away.
#[test]
fn desktop_queue_waits_for_the_stopped_approval_socket() {
    use crate::desktop_queue::DesktopQueue;
    use alo_instructing::TheConversationSoFar;
    let at = a_socket("queue-stop");
    let listener = UnixListener::bind(&at).unwrap();
    let door = TheAgentsDoor::at(&at);
    let mut queue = DesktopQueue::default();
    let first = WhoAsked::ATaskWindow(WhichTask::numbered(5));
    let second = WhoAsked::ATaskWindow(WhichTask::numbered(6));
    for owner in [first, second] {
        queue.submit(
            owner,
            "Open hello.txt".to_owned(),
            TheConversationSoFar::nothing(),
            None,
        );
    }
    let next = queue.next().unwrap();
    door.ask_about(
        next.who,
        &next.words,
        &next.earlier,
        next.window.as_ref(),
        &WhatTheAgentMayReach::default(),
        None,
    );
    let (mut peer, _) = listener.accept().unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let mut reader = BufReader::new(&peer);
    for _ in 0..7 {
        assert!(reader.read_line(&mut String::new()).unwrap() > 0);
    }
    peer.write_all(b"Open hello.txt\nalo-waiting-for-the-answer\n")
        .unwrap();
    let paused = one_answer(&door);
    assert!(paused.the_turn_goes_on);
    assert!(queue.next().is_none());
    assert_eq!(
        queue.stop(first),
        alo_tasks::queue::Cancellation::SignalWorker
    );
    door.stop_a_held_turn(first, paused.the_turn.unwrap());
    assert_eq!(peer.read(&mut [0_u8; 1]).unwrap(), 0);
    assert!(door.whatever_came_back().is_empty());
    assert!(queue.next().is_none());
    drop(peer);
    let stopped = one_answer(&door);
    assert!(stopped.stopped);
    queue.finish(stopped.who);
    assert_eq!(queue.next().unwrap().who, second);
    let _ = std::fs::remove_dir_all(at.parent().unwrap());
}

/// Either the worker or the window may see Stop first.
#[test]
fn a_stop_beats_a_reply_already_in_transit() {
    use alo_tasks::Stopping;
    let mut reply = WhatCameBack::stopped(WhoAsked::ATaskWindow(WhichTask::numbered(1)));
    assert!(reply.stop_requested(None));
    reply.stopped = false;
    assert!(!reply.stop_requested(None));
    assert!(!reply.stop_requested(Some(&Stopping::NobodyAsked)));
    assert!(reply.stop_requested(Some(&Stopping::Asked)));
}
