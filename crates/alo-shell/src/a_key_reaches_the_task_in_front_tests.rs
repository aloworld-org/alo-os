//! **The road a real key takes into a task window**, pressed by evdev code
//! through the seat, with a stand-in daemon.
//!
//! Nothing here calls `Server::a_key_reached_a_task_window` or
//! `AChangeWaiting::pressed` directly: both were finished and tested while a
//! task window could not receive one key, and a test that calls a link in the
//! road is the fault this file exists to have fixed.

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]

use std::io::Read as _;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use alo_changing::{Answered, Answering, Done, Standing};
use alo_models::InferenceSource;
use alo_tasks::ATask;
use smithay::backend::input::KeyState;
use smithay::input::keyboard::XkbConfig;

use super::the_key_the_task_took;
use crate::Server;
use crate::a_change_waiting_reaches_the_person::WhichAnswer;

/// evdev's codes for the keys these tests press.
const ESCAPE: u32 = 1;
const BACKSPACE: u32 = 14;
const TAB: u32 = 15;
const ENTER: u32 = 28;
const A: u32 = 30;

/// Something a stand-in daemon notes, shared with every copy of it — the copy a
/// thread carries an answer on, and the one the test reads afterwards.
#[derive(Debug, Default, Clone)]
struct Noted<T>(Arc<Mutex<T>>);

impl<T> Noted<T> {
    fn borrow(&self) -> MutexGuard<'_, T> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn borrow_mut(&self) -> MutexGuard<'_, T> {
        self.borrow()
    }
}

/// A daemon holding what a test tells it to, and remembering what it was told.
#[derive(Debug, Default, Clone)]
pub(crate) struct ADaemon {
    holding: Vec<Standing>,
    approved: Noted<Vec<u64>>,
    declined: Noted<Vec<u64>>,
    /// The agent's end of the turn's socket, when a test hands one over.
    agents_end: Option<Arc<UnixStream>>,
    /// Whether the turn was still open each time an answer arrived here.
    open_when_answered: Noted<Vec<bool>>,
    /// Whether it answers nothing at all, as a daemon that never replied.
    says_nothing: bool,
}

impl ADaemon {
    /// Note whether the agent still holds its turn, as the answer arrives.
    fn notes_the_turn(&self) {
        if let Some(agents_end) = &self.agents_end {
            self.open_when_answered
                .borrow_mut()
                .push(still_open(agents_end));
        }
    }
}

/// Whether the shell still holds its end: a read that would wait is open, and
/// one that reads nothing at all is closed.
fn still_open(agents_end: &UnixStream) -> bool {
    agents_end
        .set_nonblocking(true)
        .expect("the agent's end can be asked without waiting");
    let open = matches!(
        (&*agents_end).read(&mut [0_u8; 1]),
        Err(why) if why.kind() == std::io::ErrorKind::WouldBlock
    );
    agents_end
        .set_nonblocking(false)
        .expect("the agent's end waits again");
    open
}

impl Answering for ADaemon {
    fn waiting(&self) -> Option<Vec<Standing>> {
        Some(self.holding.clone())
    }

    fn approve(&self, number: u64) -> Option<Answered> {
        self.notes_the_turn();
        self.approved.borrow_mut().push(number);
        (!self.says_nothing).then(|| Answered::It(Box::new(Done::Renamed { now_at: None })))
    }

    /// `Declined`, which is what the real daemon answers a kept decline with.
    fn decline(&self, number: u64) -> Option<Answered> {
        self.notes_the_turn();
        self.declined.borrow_mut().push(number);
        (!self.says_nothing).then_some(Answered::Declined)
    }
}

/// The card's words, untranslated — what a person reads after answering.
pub(crate) fn in_english() -> alo_strings::Strings {
    let mut vocabulary = alo_strings::Vocabulary::empty();
    crate::the_cards_words::declare_the_cards_words(&mut vocabulary)
        .expect("the card's words declare");
    crate::the_reply_boxs_words::declare_the_reply_boxs_words(&mut vocabulary)
        .expect("the reply box's words declare");
    alo_strings::Strings::of(vocabulary)
}

/// What alo said last in this task.
fn the_last_thing_said(
    server: &Server,
    which: crate::the_tasks_a_person_opened::WhichTask,
) -> String {
    server
        .tasks()
        .the(which)
        .expect("the task is open")
        .conversation()
        .each()
        .last()
        .expect("something was said")
        .said()
        .to_owned()
}

/// A daemon holding one change, read from the wire form a daemon sends.
pub(crate) fn holding(number: u64, sentence: &str) -> ADaemon {
    let wire = format!(
        r#"{{"number":{number},"sentence":{{"text":{sentence:?},"came_from":"the-source"}}}}"#
    );
    ADaemon {
        holding: vec![serde_json::from_str(&wire).expect("a waiting change reads from the wire")],
        ..ADaemon::default()
    }
}

/// A session with a keyboard on a US layout.
pub(crate) fn a_session() -> (tempfile::TempDir, Server) {
    let runtime = tempfile::tempdir().expect("a runtime directory of this test's own");
    std::fs::set_permissions(runtime.path(), std::fs::Permissions::from_mode(0o700))
        .expect("a private runtime directory");
    let server = Server::bind_keyboard(
        runtime.path(),
        // A socket name, so hyphens and no spaces — the Bar's tests name theirs
        // the same way.
        "a-task-window-takes-keys",
        XkbConfig {
            layout: "us",
            ..XkbConfig::default()
        },
    )
    .expect("a display with a keyboard");
    (runtime, server)
}

/// A task window a person just asked for, holding the keyboard.
fn a_task_holding_the_keyboard(server: &mut Server) -> crate::the_tasks_a_person_opened::WhichTask {
    let which = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "tidy my invoices",
        InferenceSource::ThisMachine,
    ));
    server.this_task_took_the_keyboard(which);
    which
}

/// Press and release one key, exactly as the lane hands it after libinput.
fn press(server: &mut Server, code: u32, daemon: &ADaemon) {
    for state in [KeyState::Pressed, KeyState::Released] {
        the_key_the_task_took(
            server,
            crate::DirectKeyEvent {
                code,
                state,
                time: 1,
            },
            Some(carried(daemon)),
            &in_english(),
        )
        .expect("the seat took the key");
    }
    // **The frames in between**: the answer was carried off the loop, and is
    // told to the person when the daemon has answered.
    server.every_answer_came_back(&in_english());
}

/// The daemon as the key path holds it: a copy sharing what it notes.
fn carried(daemon: &ADaemon) -> crate::an_answer_goes_off_the_frame::TheirDaemon {
    Arc::new(daemon.clone())
}

/// The reply box's contents.
fn draft(server: &Server, which: crate::the_tasks_a_person_opened::WhichTask) -> String {
    server
        .tasks()
        .the(which)
        .expect("the task is open")
        .the_draft()
        .to_owned()
}

/// **What is typed into a task window reaches its reply box** — the thing that
/// had never happened on a running machine.
#[test]
fn what_is_typed_reaches_the_reply_box() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();

    press(&mut server, A, &daemon);

    assert_eq!(draft(&server, which), "a");
}

/// **Tab moves to the answers, and Enter gives the one selected** — by the
/// number the daemon gave.
#[test]
fn tab_reaches_the_answers_and_enter_gives_the_one_selected() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = holding(7, "Rename march.pdf");
    server.an_answer_came_back(
        which,
        "I can do that.".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );

    press(&mut server, TAB, &daemon);
    assert_eq!(
        server.the_change_waiting.selected(),
        Some(WhichAnswer::AllowOnce)
    );

    press(&mut server, ENTER, &daemon);
    assert_eq!(*daemon.approved.borrow(), [7]);
    assert!(!server.the_change_waiting.is_asking());
}

/// **Enter with no answer selected sends the reply, and approves nothing.**
///
/// The one key where *nothing proceeds on silence* could go wrong: a person who
/// typed a reply and pressed Enter to send it has not answered the card.
#[test]
fn enter_with_no_answer_selected_sends_the_reply_and_approves_nothing() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = holding(7, "Delete everything");
    server.an_answer_came_back(
        which,
        "Shall I?".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );

    press(&mut server, A, &daemon);
    press(&mut server, ENTER, &daemon);

    assert!(
        daemon.approved.borrow().is_empty(),
        "Enter approved the change"
    );
    assert!(
        daemon.declined.borrow().is_empty(),
        "Enter declined the change"
    );
    assert!(
        server.the_change_waiting.is_asking(),
        "the question was taken down"
    );
    assert_eq!(draft(&server, which), "", "the reply was not sent");
}

/// **Escape on a selected answer says no.**
#[test]
fn escape_on_a_selected_answer_says_no() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = holding(4, "Delete everything");
    server.an_answer_came_back(
        which,
        "Shall I?".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );

    press(&mut server, TAB, &daemon);
    press(&mut server, ESCAPE, &daemon);

    assert_eq!(*daemon.declined.borrow(), [4]);
    assert!(daemon.approved.borrow().is_empty());
}

/// **Escape empties the box, and on an empty box keeps the keyboard** — the
/// window in front keeps it (the owner, 2026-10-30). Until then the second
/// Escape let go, and on a booted machine every key after it went to the
/// terminal hidden behind the window.
///
/// The letter typed after both Escapes is the proof: it reaches this box.
#[test]
fn escape_on_an_empty_box_keeps_the_keyboard() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();

    press(&mut server, A, &daemon);
    press(&mut server, ESCAPE, &daemon);
    assert_eq!(
        draft(&server, which),
        "",
        "the first Escape empties the box"
    );

    press(&mut server, ESCAPE, &daemon);
    press(&mut server, ESCAPE, &daemon);
    assert!(
        server.a_task_is_taking_the_keys(),
        "Escape on an empty box gave the keyboard up"
    );
    press(&mut server, A, &daemon);
    assert_eq!(draft(&server, which), "a", "the next letter went elsewhere");
}

/// **With alo's terminal open behind a task window, keys reach the task and
/// never the terminal** — the fault the 2026-10-30 walk found, where a bash
/// completion prompt nobody saw appeared in the hidden terminal.
///
/// The terminal is a real shell on a real pseudoterminal. What is asserted is
/// the one thing the input lane reads: `crate::direct_desktop` sends a key to
/// the task while `a_task_is_taking_the_keys` holds, and only otherwise down the
/// seat's road, where the terminal takes it. **This does not drive that branch
/// itself**, which needs a libinput event; it holds the answer the branch reads.
#[test]
fn keys_reach_the_task_in_front_and_never_the_terminal_behind() {
    let (_runtime, mut server) = a_session();
    assert!(
        server.open_alos_own_terminal(crate::the_terminal_a_person_opened::A_SENSIBLE_FIRST_GRID),
        "the control: a terminal opened"
    );
    assert!(
        server.the_terminal_is_taking_the_keys(),
        "the control: with nothing in front, the terminal takes the keys"
    );
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();

    for code in [ESCAPE, ESCAPE, TAB, TAB, A] {
        press(&mut server, code, &daemon);
        assert!(
            server.a_task_is_taking_the_keys(),
            "key {code} let the keyboard fall to the terminal behind"
        );
    }

    assert_eq!(draft(&server, which), "a");
}

/// **A question arriving never takes the keyboard.**
///
/// The safety half of ordinary focus: a proposal that could take the keyboard
/// could be approved by somebody typing *Tab* and *Enter* into a document.
#[test]
fn a_question_arriving_never_takes_the_keyboard() {
    let (_runtime, mut server) = a_session();
    let which = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "tidy my invoices",
        InferenceSource::ThisMachine,
    ));
    let daemon = holding(7, "Rename march.pdf");

    server.an_answer_came_back(
        which,
        "Shall I?".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );

    assert!(
        server.the_change_waiting.is_asking(),
        "the control: a question arrived"
    );
    assert!(
        !server.a_task_is_taking_the_keys(),
        "a question arriving took the keyboard"
    );
}

/// **A question in one window cannot be answered from another.** A person may
/// only answer what is in front of them.
#[test]
fn a_question_in_another_window_cannot_be_answered_from_this_one() {
    let (_runtime, mut server) = a_session();
    let asking = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "tidy my invoices",
        InferenceSource::ThisMachine,
    ));
    let daemon = holding(7, "Rename march.pdf");
    server.an_answer_came_back(
        asking,
        "Shall I?".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );
    let _typing_here = a_task_holding_the_keyboard(&mut server);

    press(&mut server, TAB, &daemon);
    press(&mut server, ENTER, &daemon);

    assert_eq!(
        server.the_change_waiting.selected(),
        None,
        "Tab reached another window's card"
    );
    assert!(
        daemon.approved.borrow().is_empty(),
        "another window's change was approved"
    );
}

/// **A click on a task window gives it the keyboard, and the Bar lets go.**
///
/// Before 2026-10-26 nothing hit-tested a task window, so a press on one fell
/// through to whatever application was underneath. The control is that no task
/// held the keyboard before the click.
#[test]
fn a_click_on_a_task_window_gives_it_the_keyboard() {
    let (_runtime, mut server) = a_session();
    server.enable_pointer().expect("a pointer on this seat");
    let which = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "tidy my invoices",
        InferenceSource::ThisMachine,
    ));
    let view = smithay::utils::Rectangle::new((0, 0).into(), (1280, 800).into());
    server.tasks_mut().put_whatever_has_nowhere_to_be(
        view,
        alo_strings::Direction::LeftToRight,
        &[],
        100,
    );
    let window = server
        .tasks()
        .where_each_went()
        .get(which.at())
        .copied()
        .flatten()
        .expect("the task window was placed");
    server.the_composer.it_took_the_keyboard();
    assert!(
        !server.a_task_is_taking_the_keys(),
        "the control: a task held it already"
    );

    let (x, y) = (f64::from(window.loc.x + 20), f64::from(window.loc.y + 20));
    server.pointer_motion(x, y, 1).expect("the pointer moved");
    let delivered = server
        .pointer_button(0x110, smithay::backend::input::ButtonState::Pressed, 2)
        .expect("the press was handled");

    assert!(
        !delivered,
        "a press on a task window reached an application behind it"
    );
    assert!(
        server.a_task_is_taking_the_keys(),
        "the task window did not take the keyboard"
    );
    assert!(
        !server.the_bar_is_taking_the_keys(),
        "the Bar kept the keyboard"
    );
}

/// **The agent keeps its turn while the question is on screen, and loses it
/// only after the answer was carried out.**
///
/// The change lives in the agent's turn, so a turn that ended first would take
/// the change with it — which is what the walk of 2026-10-26 saw: alo proposed
/// the right change and the card never came. The daemon here notes whether the
/// turn was still open at the moment each answer reached it.
#[test]
fn the_agents_turn_is_held_until_the_person_answers() {
    for (answer, the_answer_is) in [(ENTER, "allowed"), (ESCAPE, "denied")] {
        let (_runtime, mut server) = a_session();
        let which = a_task_holding_the_keyboard(&mut server);
        let (ours, agents_end) = UnixStream::pair().expect("a socket pair");
        let daemon = ADaemon {
            agents_end: Some(Arc::new(agents_end)),
            ..holding(7, "Rename march.pdf")
        };

        server.an_answer_came_back(
            which,
            "Shall I?".to_owned(),
            false,
            Some(ours),
            Some(&daemon),
            &in_english(),
        );
        let held = daemon.agents_end.as_ref().is_some_and(|it| still_open(it));
        assert!(held, "the turn ended before the person was asked");

        press(&mut server, TAB, &daemon);
        press(&mut server, answer, &daemon);

        assert_eq!(
            *daemon.open_when_answered.borrow(),
            [true],
            "the turn was not open when the {the_answer_is} change reached the daemon"
        );
        let after = daemon.agents_end.as_ref().is_some_and(|it| still_open(it));
        assert!(
            !after,
            "the turn was still held after it was {the_answer_is}"
        );
    }
}

/// **An answer with nothing waiting lets the agent go at once.** A held turn
/// would only keep the next request out.
#[test]
fn an_answer_with_nothing_waiting_lets_the_agent_go() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let (ours, agents_end) = UnixStream::pair().expect("a socket pair");
    let daemon = ADaemon::default();

    server.an_answer_came_back(
        which,
        "It is in Invoices.".to_owned(),
        false,
        Some(ours),
        Some(&daemon),
        &in_english(),
    );

    assert!(
        !server.the_change_waiting.is_asking(),
        "the control: nothing was waiting"
    );
    assert!(
        !still_open(&agents_end),
        "the agent was kept with nothing to wait for"
    );
}

/// evdev's codes for the modifiers and letters the shortcut tests hold.
const LEFT_CTRL: u32 = 29;
const LEFT_ALT: u32 = 56;
const LEFT_SUPER: u32 = 125;
const T: u32 = 20;

/// Hold these keys down, press and release one more, then let go of them in
/// reverse — the way a person presses a shortcut.
fn press_holding(server: &mut Server, held: &[u32], code: u32, daemon: &ADaemon) {
    let mut one = |code, state| {
        the_key_the_task_took(
            server,
            crate::DirectKeyEvent {
                code,
                state,
                time: 1,
            },
            Some(carried(daemon)),
            &in_english(),
        )
        .expect("the seat took the key");
    };
    for &down in held {
        one(down, KeyState::Pressed);
    }
    one(code, KeyState::Pressed);
    one(code, KeyState::Released);
    for &up in held.iter().rev() {
        one(up, KeyState::Released);
    }
    server.every_answer_came_back(&in_english());
}

/// **Ctrl+Alt+T in a task window opens the terminal, types nothing, and the
/// keyboard goes with it.**
///
/// Found walking a booted machine on 2026-10-26: with a task window holding
/// the keyboard, every shortcut was swallowed. The control is a plain `t`,
/// which is typed — so the shortcut was told apart by its modifiers, not by
/// the task refusing the letter.
#[test]
fn a_shortcut_in_a_task_window_is_carried_out_and_not_typed() {
    let (_runtime, mut server) = a_session();
    server.the_shortcuts_are(alo_shortcuts::Shortcuts::shipped());
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();

    press(&mut server, T, &daemon);
    assert_eq!(
        draft(&server, which),
        "t",
        "the control: a plain t is typed"
    );

    press_holding(&mut server, &[LEFT_CTRL, LEFT_ALT], T, &daemon);

    assert_eq!(
        draft(&server, which),
        "t",
        "the shortcut was typed into the reply box"
    );
    assert!(
        server.alos_own_terminal().is_some(),
        "Ctrl+Alt+T in a task window opened no terminal"
    );
    assert!(
        !server.a_task_is_taking_the_keys(),
        "the terminal opened and the task kept the keyboard, so typing would not reach it"
    );
}

/// **Super+Tab and Alt+Tab with no application to go to keep the keyboard in
/// the task window**, which is still in front. Until 2026-10-30 Super+Tab let
/// go anyway, and typing fell to whatever was behind.
#[test]
fn a_move_between_windows_with_nowhere_to_go_keeps_the_keyboard() {
    let (_runtime, mut server) = a_session();
    server.the_shortcuts_are(alo_shortcuts::Shortcuts::shipped());
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();

    press_holding(&mut server, &[LEFT_SUPER], TAB, &daemon);
    assert!(
        server.a_task_is_taking_the_keys(),
        "Super+Tab with no application open let go"
    );
    press_holding(&mut server, &[LEFT_ALT], TAB, &daemon);
    assert!(
        server.a_task_is_taking_the_keys(),
        "Alt+Tab with no window open let go"
    );
    press(&mut server, A, &daemon);
    assert_eq!(draft(&server, which), "a", "the shortcuts were typed");
}

/// **The agent's shortcut leaves the task holding the keyboard**, because the
/// Bar is in front of it: when the Bar lets go, typing comes back to the task.
#[test]
fn a_shortcut_to_a_surface_in_front_leaves_the_task_its_keyboard() {
    let (_runtime, mut server) = a_session();
    server.the_shortcuts_are(alo_shortcuts::Shortcuts::shipped());
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();

    press_holding(&mut server, &[LEFT_SUPER], A, &daemon);

    assert!(
        server.the_bar_is_taking_the_keys(),
        "Super+A in a task window did not open the Bar"
    );
    assert!(
        server.a_task_is_taking_the_keys(),
        "the task let go for a surface drawn in front of it"
    );
    assert_eq!(draft(&server, which), "", "the shortcut was typed");
}

/// Whether this task still says it is waiting for the person.
fn still_waiting(server: &Server, which: crate::the_tasks_a_person_opened::WhichTask) -> bool {
    server
        .tasks()
        .the(which)
        .expect("the task is open")
        .what_is_happening()
        .key()
        == alo_tasks::words::WAITING_FOR_YOUR_PERMISSION.key()
}

/// **After an answer, the person is told what it did, and the task stops
/// waiting.** Found walking a booted machine on 2026-10-26: Allow once was
/// pressed, the daemon refused, and the screen said nothing — the task still
/// read *Waiting for your permission*.
///
/// Each of the three answers a daemon can give, pressed the way a person
/// presses them; the control is that every one was waiting before.
#[test]
fn the_person_is_told_what_their_answer_did() {
    for (keys, says_nothing, told) in [
        (&[TAB, ENTER][..], false, "Done."),
        (
            &[TAB, ESCAPE][..],
            false,
            "You said no, so nothing was changed.",
        ),
        (
            &[TAB, ENTER][..],
            true,
            "This computer did not say what happened to that change.",
        ),
    ] {
        let (_runtime, mut server) = a_session();
        let which = a_task_holding_the_keyboard(&mut server);
        let daemon = ADaemon {
            says_nothing,
            ..holding(7, "Rename march.pdf")
        };
        server.an_answer_came_back(
            which,
            "Shall I?".to_owned(),
            false,
            None,
            Some(&daemon),
            &in_english(),
        );
        assert!(
            still_waiting(&server, which),
            "the control: a question was waiting"
        );

        for &key in keys {
            press(&mut server, key, &daemon);
        }

        assert_eq!(the_last_thing_said(&server, which), told);
        if keys == [TAB, ESCAPE] {
            assert_eq!(the_status(&server, which), alo_tasks::words::DENIED);
            let task = server.tasks().the(which).expect("open");
            assert!(task.may_close_without_asking());
            assert_eq!(
                task.action_history().collect::<Vec<_>>(),
                [alo_tasks::TaskAction::Declined("Rename march.pdf")]
            );
            assert!(server.take_the_follow_ups().is_empty());
        }
        assert!(
            !still_waiting(&server, which),
            "the task still waits after it was answered with {keys:?}"
        );
    }
}

/// **A turn that stopped without answering says so, and stops working.**
/// Found walking a booted machine on 2026-10-27: a request went round eight
/// times and the agent gave up, which reaches the shell as *the machine could
/// not be asked*. The reason went beside the conversation and nothing went in
/// it, so the window read *alo is working* for as long as it stayed open.
#[test]
fn a_turn_that_stopped_without_answering_says_so_and_is_no_longer_working() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let is_working = |server: &Server| {
        server
            .tasks()
            .the(which)
            .expect("the task is open")
            .what_is_happening()
            .key()
            == alo_tasks::words::ALO_IS_WORKING.key()
    };
    assert!(
        is_working(&server),
        "a request just sent is alo's to answer"
    );

    // No daemon to ask: a turn that gave up left nothing waiting, which is
    // the case this is about.
    server.an_answer_came_back(
        which,
        "your agent closed without answering".to_owned(),
        true,
        None,
        None,
        &in_english(),
    );

    assert!(!is_working(&server), "the window still says alo is working");
    assert_eq!(
        the_last_thing_said(&server, which),
        "alo stopped before finishing. Check the work so far before trying again."
    );
    assert!(
        !server.the_change_waiting.is_asking(),
        "a turn that stopped left a question standing"
    );
}

/// What this task's status line says, by key.
fn the_status(
    server: &Server,
    which: crate::the_tasks_a_person_opened::WhichTask,
) -> alo_strings::Word {
    server
        .tasks()
        .the(which)
        .expect("the task is open")
        .what_is_happening()
}

/// The turns of what alo is sent as earlier, as the words in them.
fn earlier_words(follow_up: &crate::what_becomes_of_a_reply::AFollowUp) -> Vec<String> {
    follow_up
        .earlier
        .turns()
        .iter()
        .map(|turn| turn.said().to_owned())
        .collect()
}

/// alo answers this task in words, as the frame loop hands an answer over.
fn alo_answers(
    server: &mut Server,
    which: crate::the_tasks_a_person_opened::WhichTask,
    said: &str,
) {
    let daemon = ADaemon::default();
    server.an_answer_came_back(
        which,
        said.to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );
}

/// **A reply in a finished task goes to alo with the conversation so far**
/// (ADR 0138), and the window says alo is working because a request really
/// starts. Until 2026-10-28 it read *alo is working* with nothing asked; #982
/// made it say the reply went nowhere; now it goes.
#[test]
fn a_reply_in_a_finished_task_is_sent_with_the_conversation_so_far() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();
    alo_answers(&mut server, which, "It is in Invoices.");
    assert_eq!(
        the_status(&server, which),
        alo_tasks::words::COMPLETE,
        "the control: the task had finished"
    );

    press(&mut server, A, &daemon);
    assert!(
        server.take_the_follow_ups().is_empty(),
        "typing alone sent something"
    );
    press(&mut server, ENTER, &daemon);

    let sent = server.take_the_follow_ups();
    let [one] = sent.as_slice() else {
        panic!("one Enter did not send exactly one follow-up: {sent:?}");
    };
    assert_eq!((one.which, one.said.as_str()), (which, "a"));
    assert_eq!(
        earlier_words(one),
        ["tidy my invoices", "It is in Invoices."]
    );
    assert!(
        server.take_the_follow_ups().is_empty(),
        "one Enter was sent twice"
    );
    assert_eq!(
        the_status(&server, which),
        alo_tasks::words::ALO_IS_WORKING,
        "a reply that was sent did not say alo is working"
    );
    assert_eq!(the_last_thing_said(&server, which), "a");
    assert_eq!(draft(&server, which), "", "the reply stayed in the box");
}

/// **A reply typed while alo is still working is held, not refused**: it waits
/// under the conversation, and goes by itself — with alo's answer in what it
/// is sent with — once that answer arrives.
#[test]
fn a_reply_while_alo_is_working_is_held_and_sent_when_alo_answers() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();

    press(&mut server, A, &daemon);
    press(&mut server, ENTER, &daemon);

    assert!(
        server.take_the_follow_ups().is_empty(),
        "a reply was sent while alo was still answering"
    );
    let task = server.tasks().the(which).expect("the task is open");
    assert_eq!(task.held(), Some("a"), "the reply was not held");
    assert_eq!(
        task.conversation().each().len(),
        1,
        "a held reply joined the conversation before it was sent"
    );
    assert_eq!(
        the_status(&server, which),
        alo_tasks::words::ALO_IS_WORKING,
        "the control: alo is still answering the request"
    );

    alo_answers(&mut server, which, "There are two.");

    let sent = server.take_the_follow_ups();
    let [one] = sent.as_slice() else {
        panic!("alo's answer did not send the held reply once: {sent:?}");
    };
    assert_eq!(one.said, "a");
    assert_eq!(earlier_words(one), ["tidy my invoices", "There are two."]);
    assert_eq!(server.tasks().the(which).expect("open").held(), None);
    assert_eq!(the_last_thing_said(&server, which), "a");
}

/// **A held reply can be taken back before it goes**: Backspace in the empty
/// box gives it back, and alo's answer then sends nothing.
#[test]
fn a_held_reply_taken_back_is_never_sent() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();
    press(&mut server, A, &daemon);
    press(&mut server, ENTER, &daemon);

    press(&mut server, BACKSPACE, &daemon);
    assert_eq!(
        draft(&server, which),
        "a",
        "the held reply was not given back"
    );
    press(&mut server, BACKSPACE, &daemon);
    assert_eq!(draft(&server, which), "", "the reply could not be deleted");

    alo_answers(&mut server, which, "There are two.");
    assert!(
        server.take_the_follow_ups().is_empty(),
        "a reply the person took back was sent"
    );
}

/// **A reply beneath a waiting card is held until the person answers it**, the
/// task keeps waiting and the card stays answerable — and once they answer,
/// the reply goes, carrying the change and what they said to it.
#[test]
fn a_reply_beneath_a_waiting_card_is_held_until_the_card_is_answered() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = holding(7, "Rename march.pdf");
    server.an_answer_came_back(
        which,
        "Shall I?".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );

    press(&mut server, A, &daemon);
    press(&mut server, ENTER, &daemon);

    assert_eq!(
        the_status(&server, which),
        alo_tasks::words::WAITING_FOR_YOUR_PERMISSION,
        "a reply beneath the card stopped the task waiting"
    );
    assert!(
        server.the_change_waiting.is_asking(),
        "the card was taken down"
    );
    assert!(
        server.take_the_follow_ups().is_empty(),
        "a reply was sent while a change was still waiting"
    );
    assert_eq!(
        server.tasks().the(which).expect("open").held(),
        Some("a"),
        "the reply was not held"
    );

    press(&mut server, TAB, &daemon);
    press(&mut server, ENTER, &daemon);
    assert_eq!(
        *daemon.approved.borrow(),
        [7],
        "the card could not be answered"
    );

    let sent = server.take_the_follow_ups();
    let [one] = sent.as_slice() else {
        panic!("answering the card did not send the held reply once: {sent:?}");
    };
    assert_eq!(one.said, "a");
    assert!(
        one.earlier
            .turns()
            .contains(&alo_instructing::AnEarlierTurn::AloProposed {
                sentence: "Rename march.pdf".to_owned(),
                answer: alo_instructing::TheAnswer::Allowed,
            }),
        "{:?}",
        one.earlier
    );
}

/// **Page Up in a task window scrolls its conversation and types nothing.**
///
/// The keyboard's road to the start of a long answer, for somebody with no
/// wheel to turn.
#[test]
fn page_up_scrolls_the_conversation_and_types_nothing() {
    /// evdev's code for Page Up.
    const PAGE_UP: u32 = 104;
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();
    server
        .tasks_mut()
        .the_mut(which)
        .expect("the task is open")
        .scroll_mut()
        .the_frame_measured(600, 300);
    let the_view_starts = |server: &Server| {
        let task = server.tasks().the(which).expect("the task is open");
        task.scroll()
            .the_view_starts(600, task.conversation().each().len())
    };
    assert_eq!(the_view_starts(&server), 600, "the control: at the newest");

    press(&mut server, PAGE_UP, &daemon);

    assert!(the_view_starts(&server) < 600, "Page Up did not scroll");
    assert_eq!(draft(&server, which), "", "Page Up was typed");
}

/// A daemon whose answer to an approval waits on something only the screen
/// can do — as `alo-agentd` waits on the shell's own door to open a file in an
/// application — and so answers only once the test lets it, after the press
/// has returned.
#[derive(Debug, Clone)]
struct ADaemonThatNeedsTheScreen {
    holding: Vec<Standing>,
    /// Signalled by the test once the press has returned, which is the screen
    /// serving its door again.
    released: Arc<Mutex<std::sync::mpsc::Receiver<()>>>,
}

impl Answering for ADaemonThatNeedsTheScreen {
    fn waiting(&self) -> Option<Vec<Standing>> {
        Some(self.holding.clone())
    }

    /// Done, once the screen has served its door; nothing, as a daemon that
    /// gave up, if it never did.
    fn approve(&self, _number: u64) -> Option<Answered> {
        let released = self
            .released
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recv_timeout(std::time::Duration::from_secs(10));
        released
            .is_ok()
            .then(|| Answered::It(Box::new(Done::Renamed { now_at: None })))
    }

    fn decline(&self, _number: u64) -> Option<Answered> {
        Some(Answered::Declined)
    }
}

/// **An approved change that needs the screen is carried out, and the person
/// is told what it did.** Opening a file in an application is carried out by
/// the daemon asking this shell's own door — served on the same frame loop that
/// took the person's Enter. A shell that waited for the daemon's answer on that
/// loop could never serve the door, so the change could never finish; the
/// person was told the machine did not say what happened (walk of 2026-11-15,
/// read off the code). The press must return before the daemon answers.
#[test]
fn an_approved_change_that_needs_the_screen_is_answered_with_what_it_did() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let (release, released) = std::sync::mpsc::channel();
    let daemon = ADaemonThatNeedsTheScreen {
        holding: holding(7, "Open hello.txt in VSCodium").holding,
        released: Arc::new(Mutex::new(released)),
    };
    server.an_answer_came_back(
        which,
        "Shall I?".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );

    let pressed_at = std::time::Instant::now();
    for code in [TAB, ENTER] {
        for state in [KeyState::Pressed, KeyState::Released] {
            the_key_the_task_took(
                &mut server,
                crate::DirectKeyEvent {
                    code,
                    state,
                    time: 1,
                },
                Some(Arc::new(daemon.clone()) as crate::an_answer_goes_off_the_frame::TheirDaemon),
                &in_english(),
            )
            .expect("the seat took the key");
        }
    }
    let the_press_took = pressed_at.elapsed();
    // The screen is free again, so the daemon can finish.
    let _ = release.send(());
    server.every_answer_came_back(&in_english());

    assert!(
        the_press_took < std::time::Duration::from_secs(2),
        "the press held the screen for {the_press_took:?} while the daemon worked"
    );
    assert_eq!(the_last_thing_said(&server, which), "Done.");
}

/// **While alo's turn goes on after an answer, the window says alo is
/// working**. A decline ending the turn leaves it declined.
#[test]
fn an_answer_alo_goes_on_from_leaves_the_task_working() {
    for (goes_on, status) in [
        (true, alo_tasks::words::ALO_IS_WORKING),
        (false, alo_tasks::words::DENIED),
    ] {
        let (_runtime, mut server) = a_session();
        let which = a_task_holding_the_keyboard(&mut server);
        let daemon = holding(7, "Open hello.txt in VSCodium");
        server.an_answer_came_back(
            which,
            "Shall I?".to_owned(),
            false,
            None,
            Some(&daemon),
            &in_english(),
        );
        press(&mut server, TAB, &daemon);
        press(&mut server, ESCAPE, &daemon);
        let did = crate::an_answer_goes_off_the_frame::WhatAnAnswerDid {
            decision: 0,
            which,
            answered: Some(Answered::Declined),
            inventory: None,
            goes_on: None,
        };
        server.an_answer_came_back_from_the_daemon(&did, goes_on, &in_english());
        assert_eq!(the_status(&server, which), status, "goes on: {goes_on}");
    }
}

/// A paused card cannot approve, and resuming it is not itself an approval.
#[test]
fn task_controls_keep_the_card_until_a_fresh_press() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = holding(7, "Rename march.pdf");
    server.an_answer_came_back(
        which,
        "Shall I?".to_owned(),
        false,
        None,
        Some(&daemon),
        &in_english(),
    );
    press(&mut server, 64, &daemon); // F6
    assert_eq!(the_status(&server, which), alo_tasks::words::ON_HOLD);
    press(&mut server, TAB, &daemon);
    press(&mut server, ENTER, &daemon);
    assert!(server.the_change_waiting.is_asking());
    press(&mut server, 64, &daemon);
    assert!(daemon.approved.borrow().is_empty());
    assert_eq!(
        the_status(&server, which),
        alo_tasks::words::WAITING_FOR_YOUR_PERMISSION
    );
    press(&mut server, ENTER, &daemon);
    assert_eq!(*daemon.approved.borrow(), [7]);
}

/// Pause holds a reply even after the agent answers. Resume sends it once.
#[test]
fn task_controls_hold_replies_and_keep_inspection_local() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();
    press(&mut server, 64, &daemon);
    press(&mut server, A, &daemon);
    press(&mut server, ENTER, &daemon);
    server.an_answer_came_back(which, "Ready".to_owned(), false, None, None, &in_english());
    press(&mut server, 65, &daemon); // F7
    let task = server.tasks().the(which).expect("open");
    assert!(task.inspecting());
    assert_eq!(task.held(), Some("a"));
    assert_eq!(task.conversation().each().len(), 2);
    assert!(server.take_the_follow_ups().is_empty());
    press(&mut server, 64, &daemon);
    let sent = server.take_the_follow_ups();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent.first().expect("sent").said, "a");
    press(&mut server, 66, &daemon); // F8
    assert_eq!(server.take_the_stops().len(), 1);
    assert_eq!(the_status(&server, which), alo_tasks::words::STOPPING);
    press(&mut server, 63, &daemon);
    assert!(draft(&server, which).is_empty());
    server.it_really_stopped(which);
    press(&mut server, 63, &daemon); // F5
    assert_eq!(draft(&server, which), "a");
    assert!(server.take_the_follow_ups().is_empty());
    press(&mut server, ENTER, &daemon);
    assert_eq!(server.take_the_follow_ups().len(), 1);
    assert_eq!(the_status(&server, which), alo_tasks::words::ALO_IS_WORKING);
}

#[test]
fn only_the_known_missing_target_refusal_explains_the_interruption() {
    use alo_protocol::what_the_agent_says_back::NO_EDIT_TARGET;
    for (reason, expected) in [
        (NO_EDIT_TARGET.to_owned(), NO_EDIT_TARGET),
        (
            format!("{NO_EDIT_TARGET} private"),
            "alo stopped before finishing. Check the work so far before trying again.",
        ),
    ] {
        let (_runtime, mut server) = a_session();
        let which = a_task_holding_the_keyboard(&mut server);
        server.an_answer_came_back(which, reason, true, None, None, &in_english());
        assert_eq!(the_status(&server, which), alo_tasks::words::INTERRUPTED);
        assert_eq!(the_last_thing_said(&server, which), expected);
        assert!(server.take_the_follow_ups().is_empty());
    }
}

/// A machine failure offers an editable draft, without resubmitting the request.
#[test]
fn task_controls_retry_only_when_a_person_sends() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();
    server.an_answer_came_back(
        which,
        "Lost connection".to_owned(),
        true,
        None,
        None,
        &in_english(),
    );
    assert_eq!(the_status(&server, which), alo_tasks::words::INTERRUPTED);
    press(&mut server, 63, &daemon);
    assert_eq!(draft(&server, which), "tidy my invoices");
    press(&mut server, A, &daemon);
    press(&mut server, 63, &daemon);
    assert_eq!(draft(&server, which), "tidy my invoicesa");
    assert!(server.take_the_follow_ups().is_empty());
    press(&mut server, ENTER, &daemon);
    assert_eq!(server.take_the_follow_ups().len(), 1);
}

/// Neither the answered card nor the agent's continuation frees the turn.
#[test]
fn task_controls_wait_for_the_end_of_the_continuation() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();
    let task = server.tasks_mut().the_mut(which).expect("open");
    task.alo_says(alo_tasks::Turn::from_alo("Done."));
    task.and_alo_goes_on();
    press(&mut server, A, &daemon);
    press(&mut server, ENTER, &daemon);
    assert!(server.take_the_follow_ups().is_empty());
    server.an_answer_came_back(
        which,
        "Checked".to_owned(),
        false,
        None,
        None,
        &in_english(),
    );
    assert_eq!(server.take_the_follow_ups().len(), 1);
}

/// Stop can withdraw a local queue even after the agent has gone away.
#[test]
fn task_controls_stop_keeps_the_queued_reply_and_the_current_draft() {
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    let daemon = ADaemon::default();
    press(&mut server, 64, &daemon);
    server.an_answer_came_back(which, "Ready".to_owned(), false, None, None, &in_english());
    for key in [A, ENTER, A, A, 66] {
        press(&mut server, key, &daemon);
    }
    assert_eq!(draft(&server, which), "a\naa");
    assert!(server.take_the_stops().is_empty());
    assert!(server.take_the_follow_ups().is_empty());
    assert!(!server.tasks().the(which).expect("open").paused());
}

/// The second reply cannot supply the missing evidence for the first.
#[test]
fn approval_outcomes_follow_their_own_card() {
    use alo_tasks::ActionOutcome::{Completed, Unknown};
    let (_runtime, mut server) = a_session();
    let which = a_task_holding_the_keyboard(&mut server);
    for (number, silent, sentence) in [(17, true, "Rename March"), (23, false, "Rename April")] {
        let daemon = ADaemon {
            says_nothing: silent,
            ..holding(number, sentence)
        };
        server.an_answer_came_back(
            which,
            "Shall I?".to_owned(),
            false,
            None,
            Some(&daemon),
            &in_english(),
        );
        press(&mut server, TAB, &daemon);
        press(&mut server, ENTER, &daemon);
        assert_eq!(*daemon.approved.borrow(), [number]);
    }
    let task = server.tasks().the(which).expect("open");
    assert_eq!(task.answers_given().outcome(0), Some(Unknown));
    assert_eq!(task.answers_given().outcome(1), Some(Completed));
    assert_eq!(task.what_it_changed().each(), ["Rename April"]);
}

/// Exercise the production approval client on a real socket, including a
/// refusal after a successful installer exit. Only the matching task changes.
#[test]
fn approved_install_history_uses_the_numbered_socket_reply() {
    use crate::a_change_waiting_reaches_the_person::TheAnswerGiven;
    use alo_changing::{InventoryObservation as Check, TheDaemonsDoor};
    use alo_protocol::{ToAPerson, install_inventory::approval};
    use alo_tasks::{ActionOutcome, InstallObservation as Evidence, TaskAction};
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::os::unix::net::UnixListener;

    for (check, expected) in [
        (Check::Present, Evidence::Present),
        (Check::Missing, Evidence::Missing),
        (Check::Unknown, Evidence::Unknown),
    ] {
        let (runtime, mut server) = a_session();
        let which = a_task_holding_the_keyboard(&mut server);
        let task = server.tasks_mut().the_mut(which).expect("open task");
        task.is_asking("First");
        task.allow_once();
        task.is_asking("Install Editor");
        task.allow_once();
        let other = a_task_holding_the_keyboard(&mut server);
        let socket = runtime.path().join("approval.sock");
        let listener = UnixListener::bind(&socket).expect("approval socket");
        let response = if check == Check::Present {
            r#"{"format":1,"tells":{"did":{"installed":{"application":"org.example.Editor","sandboxed":true}}}}"#
        } else {
            r#"{"format":1,"tells":{"refused":{"text":"Could not verify","came_from":"the-source"}}}"#
        };
        let reply = approval::reply(
            17,
            ToAPerson::read(response).expect("daemon result"),
            Some(check),
        )
        .expect("valid inventory");
        let responder = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("client");
            let mut request = String::new();
            BufReader::new(&stream)
                .read_line(&mut request)
                .expect("one request");
            assert_eq!(approval::read_request(&request), Some(17));
            writeln!(stream, "{reply}").expect("send result");
        });
        server.the_answers.carry(
            which,
            1,
            TheAnswerGiven {
                number: 17,
                allowed: true,
            },
            None,
            false,
            Arc::new(TheDaemonsDoor::at(&socket)),
        );
        server.every_answer_came_back(&in_english());
        let task = server.tasks().the(which).expect("original task");
        assert_eq!(
            task.action_history_with_inventory().collect::<Vec<_>>(),
            [
                (TaskAction::Approved("First", None), None),
                (
                    TaskAction::Approved("Install Editor", Some(ActionOutcome::Completed)),
                    Some(expected)
                )
            ]
        );
        assert_eq!(
            server
                .tasks()
                .the(other)
                .expect("other task")
                .action_history()
                .count(),
            0
        );
        responder.join().expect("daemon answered");
        if check == Check::Present {
            assert_eq!(the_status(&server, which), alo_tasks::words::COMPLETE);
        } else {
            assert_eq!(the_status(&server, which), alo_tasks::words::INTERRUPTED);
            assert_eq!(the_last_thing_said(&server, which), "Could not verify");
        }
    }
}

/// A returned application action can still lack confirmation. The header,
/// reply and recorded outcome must agree when this ends the turn.
#[test]
fn terminal_approval_needs_a_confirmed_result() {
    use alo_tasks::{ActionOutcome, words};
    let unconfirmed = || Box::new(Done::of_a_press("app", "button", "Save", true));
    for (answer, expected, message) in [
        (
            Answered::It(unconfirmed()),
            ActionOutcome::Unknown,
            "The app did not confirm the change.",
        ),
        (
            Answered::ItCannotBeUndone(unconfirmed()),
            ActionOutcome::Unknown,
            "The app did not confirm the change. If it took effect, alo cannot undo it.",
        ),
        (
            Answered::Refused {
                told: "Permission expired".into(),
            },
            ActionOutcome::Failed,
            "Permission expired",
        ),
    ] {
        let (_runtime, mut server) = a_session();
        let which = a_task_holding_the_keyboard(&mut server);
        let task = server.tasks_mut().the_mut(which).expect("open");
        task.is_asking("Save");
        task.allow_once();
        task.answering_change(true);
        let did = crate::an_answer_goes_off_the_frame::WhatAnAnswerDid {
            decision: 0,
            which,
            answered: Some(answer),
            inventory: None,
            goes_on: None,
        };
        server.an_answer_came_back_from_the_daemon(&did, false, &in_english());
        let task = server.tasks().the(which).expect("open");
        assert_eq!(task.answers_given().outcome(0), Some(expected));
        assert_eq!(the_status(&server, which), words::INTERRUPTED);
        assert_eq!(the_last_thing_said(&server, which), message);
        assert!(task.what_it_changed().each().is_empty());
    }
}

/// Exercise the approval keys only when the desktop would route them to the task.
pub(crate) fn approve_by_keyboard(server: &mut Server, daemon: &ADaemon, number: u64) {
    assert!(daemon.approved.borrow().is_empty());
    press(server, TAB, daemon);
    assert_eq!(
        server.the_change_waiting.selected(),
        Some(WhichAnswer::AllowOnce)
    );
    assert!(!server.an_alo_windows_band_is_taking_the_keys());
    press(server, ENTER, daemon);
    assert_eq!(*daemon.approved.borrow(), [number]);
}
