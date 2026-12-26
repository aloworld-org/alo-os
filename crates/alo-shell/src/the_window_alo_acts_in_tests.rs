//! The window alo acts in wears alo for the turn it acts in, on no other
//! window, and is bare again when that turn ends — and the refusals: no task
//! at work, two at once, a task whose window was closed.
//!
//! **What is substituted.** The windows are protocol identities that were
//! never mapped, so which window an act really reached is not here; that is
//! `tests/typing_into_the_window_in_front`'s, on real clients, and the walk's
//! on a real VSCodium. What these hold is the rule: which task a window wears,
//! when, and when it stops.

#![expect(
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]

use std::os::unix::fs::PermissionsExt as _;

use alo_models::InferenceSource;
use alo_tasks::ATask;
use alo_tasks::conversation::Turn;
use smithay::input::keyboard::XkbConfig;
use smithay::reexports::wayland_server::{
    Client, DataInit, Dispatch, Display, DisplayHandle, Resource,
    protocol::wl_surface::{self, WlSurface},
};

use crate::Server;
use crate::alo_in_a_window::HowAloIsHere;
use crate::the_tasks_a_person_opened::WhichTask;

/// Surfaces with identities and nothing else: never dispatched.
struct Identities;
impl Dispatch<WlSurface, ()> for Identities {
    fn request(
        _: &mut Self,
        _: &Client,
        surface: &WlSurface,
        _: wl_surface::Request,
        _: &(),
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        surface.post_error(0u32, "an identity fixture takes no requests");
    }
}

/// Two windows, and what keeps them alive.
fn two_windows() -> (
    Display<Identities>,
    std::os::unix::net::UnixStream,
    WlSurface,
    WlSurface,
) {
    let display = Display::<Identities>::new().expect("a display");
    let mut handle = display.handle();
    let (socket, peer) = std::os::unix::net::UnixStream::pair().expect("a socket pair");
    let client = handle
        .insert_client(socket, std::sync::Arc::new(()))
        .expect("a client");
    let one = client
        .create_resource::<WlSurface, (), Identities>(&handle, 1, ())
        .expect("a surface");
    let two = client
        .create_resource::<WlSurface, (), Identities>(&handle, 1, ())
        .expect("a surface");
    (display, peer, one, two)
}

/// A session with no task in it.
fn a_session(named: &str) -> (tempfile::TempDir, Server) {
    let runtime = tempfile::tempdir().expect("a runtime directory of this test's own");
    std::fs::set_permissions(runtime.path(), std::fs::Permissions::from_mode(0o700))
        .expect("a private runtime directory");
    let server = Server::bind_keyboard(
        runtime.path(),
        named,
        XkbConfig {
            layout: "us",
            ..XkbConfig::default()
        },
    )
    .expect("a display with a keyboard");
    (runtime, server)
}

/// A task the person asked for in the Bar, which alo is working on.
fn a_task_asked(server: &mut Server, request: &str) -> WhichTask {
    server
        .tasks_mut()
        .and_now_this_one(ATask::asked_for(request, InferenceSource::ThisMachine))
}

/// VSCodium, as alo names the application it acts in.
const CODIUM: &str = "com.vscodium.codium";

const ASKED: &str = "Open hello.txt in VSCodium and type a line into it";

/// **The window alo acts in wears the task at work, in the person's own words,
/// and no other window does.**
///
/// What would have to be true for this to pass while broken: the shell not
/// calling `alo_acts_in` where alo acts — which this cannot see, and
/// `tests/typing_into_the_window_in_front` and the walk do.
#[test]
fn the_window_alo_acts_in_wears_the_task_at_work_and_no_other_does() {
    let (_display, _peer, codium, other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-in-one-window");
    let which = a_task_asked(&mut server, ASKED);
    assert!(
        server.alo_in_this_window(&codium).is_none(),
        "a window wore alo before alo acted in it"
    );

    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));

    let here = server
        .alo_in_this_window(&codium)
        .expect("the window alo acts in wears alo");
    assert_eq!(here.which, which);
    assert_eq!(here.how, HowAloIsHere::Working);
    assert_eq!(here.status, alo_tasks::words::ALO_IS_WORKING);
    assert_eq!(here.what, ASKED);
    assert_eq!(
        here.wears,
        crate::alo_in_a_window::Wears::TheBorder,
        "a window alo chose wore the band: the owner ruled a border alone"
    );
    assert!(
        server.alo_in_this_window(&other).is_none(),
        "a window alo did not act in was marked"
    );
}

/// **No task at work, no presence**: with no task, or with the only task
/// finished, an act marks nothing — the window is never told it is alo's when
/// no request of the person's is being worked on.
#[test]
fn nothing_is_marked_when_no_task_is_at_work() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-with-no-task");
    assert_eq!(server.alo_acts_in(&codium, CODIUM), None);
    assert!(server.alo_in_this_window(&codium).is_none());

    let which = a_task_asked(&mut server, ASKED);
    server
        .tasks_mut()
        .the_mut(which)
        .expect("open")
        .alo_says(Turn::from_alo("Done."));
    assert_eq!(server.alo_acts_in(&codium, CODIUM), None);
    assert!(
        server.alo_in_this_window(&codium).is_none(),
        "a finished task's presence was put on a window"
    );
}

/// **Two tasks at work and the window still wears the border** — the owner,
/// 2026-11-15: *a window alo types into is never left unmarked*. Which task
/// acted cannot be told, so it is the one asked most recently; the border says
/// alo, which is true whichever it was.
#[test]
fn two_tasks_at_work_still_mark_the_window() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-for-two");
    let _first = a_task_asked(&mut server, ASKED);
    let second = a_task_asked(&mut server, "Summarise my notes");
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(second));
    assert_eq!(
        server.alo_in_this_window(&codium).map(|here| here.wears),
        Some(crate::alo_in_a_window::Wears::TheBorder),
        "a window alo acted in was left unmarked"
    );
}

/// **A task whose window the person closed is not the one at work**, so a
/// second task's act is still told apart.
#[test]
fn a_closed_task_is_not_the_one_at_work() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-after-a-close");
    let first = a_task_asked(&mut server, "Summarise my notes");
    assert!(server.tasks_mut().closed(first));
    let second = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(second));
}

/// **Waiting on the person keeps the window, in navy**: a change waiting for
/// their OK is part of the same turn, so the window stays alo's — not acting,
/// so not teal — and the frame does not let it go.
#[test]
fn waiting_for_the_person_keeps_the_window_and_is_not_acting() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-then-asks");
    let which = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    {
        let task = server.tasks_mut().the_mut(which).expect("open");
        task.is_asking("Save hello.txt");
        task.alo_says(Turn::alo_proposing("Save hello.txt"));
    }
    let over = server
        .the_windows_alo_acts_in
        .looked_at(std::slice::from_ref(&codium), &server.the_tasks);
    assert!(over.is_empty(), "the window was let go mid-turn: {over:?}");
    assert_eq!(
        server.alo_in_this_window(&codium).map(|here| here.how),
        Some(HowAloIsHere::WaitingForThePerson)
    );
}

/// **The presence goes when the turn ends, and a follow-up does not bring it
/// back**: the window was alo's for the turn that acted in it. A follow-up is a
/// new turn, which wears the window again only if alo acts in it again — unlike
/// a window the person offered, which every turn of its task is about.
#[test]
fn the_presence_goes_when_the_turn_ends_and_a_follow_up_does_not_bring_it_back() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-and-answers");
    let which = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    server
        .tasks_mut()
        .the_mut(which)
        .expect("open")
        .alo_says(Turn::from_alo("It is written and saved."));
    assert!(
        server.alo_in_this_window(&codium).is_none(),
        "the window still wore alo after its turn ended"
    );
    let over = server
        .the_windows_alo_acts_in
        .looked_at(std::slice::from_ref(&codium), &server.the_tasks);
    assert_eq!(over.len(), 1, "the end of the turn was not said once");

    server
        .tasks_mut()
        .the_mut(which)
        .expect("open")
        .the_person_says("thank you");
    assert!(
        server.alo_in_this_window(&codium).is_none(),
        "a follow-up put alo back on a window it has not acted in this turn"
    );
    // Acting again in the new turn wears it again.
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    assert!(server.alo_in_this_window(&codium).is_some());
}

/// **A window that has gone takes its presence with it, said once**, and the
/// task goes on working in its own window.
#[test]
fn a_window_that_has_gone_is_let_go_once_and_the_work_goes_on() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-in-a-window-that-goes");
    let which = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    let over = server
        .the_windows_alo_acts_in
        .looked_at(&[], &server.the_tasks);
    assert_eq!(over.len(), 1);
    let again = server
        .the_windows_alo_acts_in
        .looked_at(&[], &server.the_tasks);
    assert!(again.is_empty(), "a window let go was said twice");
    assert!(server.alo_in_this_window(&codium).is_none());
    assert_eq!(
        server.tasks().the(which).map(ATask::what_is_happening),
        Some(alo_tasks::words::ALO_IS_WORKING),
        "the window going stopped the work"
    );
}

/// **Acting twice in one window in one turn is one presence**, said on the
/// log once — typing and then saving is one piece of work in one window.
#[test]
fn acting_twice_in_one_turn_is_one_presence() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-twice");
    let which = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    assert_eq!(server.the_windows_alo_acts_in.how_many(), 1);
}

/// **A task the person has asked to stop is not at work**, so an act that
/// arrives after Stop marks nothing; and once the window wears a task, Stop
/// keeps it teal, *stopping*, until alo has gone.
#[test]
fn stop_is_shown_and_an_act_after_stop_marks_nothing() {
    let (_display, _peer, codium, other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-and-is-stopped");
    let which = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    assert!(server.the_person_stops_a_task(which));
    assert_eq!(
        server.alo_in_this_window(&codium).map(|here| here.how),
        Some(HowAloIsHere::Stopping)
    );
    assert_eq!(
        server.alo_acts_in(&other, CODIUM),
        None,
        "an act after Stop marked a window"
    );
    assert!(server.alo_in_this_window(&other).is_none());
    server.it_really_stopped(which);
    assert!(server.alo_in_this_window(&codium).is_none());
}

/// **Closing the task's window while alo acts takes the presence off the
/// window it acted in**, which the frame then lets go.
#[test]
fn closing_the_task_while_alo_acts_takes_the_presence_off() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-and-its-task-closes");
    let which = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&codium, CODIUM), Some(which));
    assert!(server.tasks_mut().closed(which));
    assert!(server.alo_in_this_window(&codium).is_none());
    let over = server
        .the_windows_alo_acts_in
        .looked_at(std::slice::from_ref(&codium), &server.the_tasks);
    assert_eq!(over.len(), 1);
}

/// **The border says what the indicator says about this window's
/// application**: sending once alo's copy is seen sending, *may be sending*
/// where it cannot be counted, and nothing when nothing is up — and only on
/// the window alo acts in, never another window of another application.
#[test]
fn the_border_says_what_the_indicator_says_is_sending() {
    use alo_egress::HowItIsShown;
    let (_display, _peer, codium, other) = two_windows();
    let (_runtime, mut server) = a_session("alo-acts-and-sends");
    let _which = a_task_asked(&mut server, ASKED);
    assert!(server.alo_acts_in(&codium, CODIUM).is_some());
    let sending = |server: &Server, window: &WlSurface| {
        server
            .alo_in_this_window(window)
            .and_then(|here| here.sending)
    };
    assert_eq!(
        sending(&server, &codium),
        None,
        "sending before anything was"
    );

    server.what_alos_work_is_sending(vec![(CODIUM.to_owned(), HowItIsShown::Counted)]);
    assert_eq!(sending(&server, &codium), Some(HowItIsShown::Counted));
    assert!(server.alo_in_this_window(&other).is_none());

    server.what_alos_work_is_sending(vec![(CODIUM.to_owned(), HowItIsShown::Uncounted)]);
    assert_eq!(sending(&server, &codium), Some(HowItIsShown::Uncounted));

    server.what_alos_work_is_sending(vec![(
        "org.mozilla.firefox".to_owned(),
        HowItIsShown::Counted,
    )]);
    assert_eq!(
        sending(&server, &codium),
        None,
        "another application's sending was put on this window"
    );

    server.what_alos_work_is_sending(Vec::new());
    assert_eq!(sending(&server, &codium), None);
}

/// **The corner leaves alo's copy only for a window whose border was really
/// drawn** — the owner, 2026-11-15: *the border is enough*. Drawn round a
/// window alo is acting in, its application wears the border; and the drawing
/// is asked again every frame, so a border not drawn since is not counted.
#[test]
fn an_application_wears_the_border_only_where_it_was_drawn() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-border-drawn");
    let _which = a_task_asked(&mut server, ASKED);
    assert!(server.alo_acts_in(&codium, CODIUM).is_some());

    server.alos_border_was_drawn_round(&codium);
    assert_eq!(
        server.the_applications_wearing_alos_border(),
        vec![CODIUM.to_owned()]
    );
    // Not drawn again since: not counted again.
    assert!(
        server.the_applications_wearing_alos_border().is_empty(),
        "a border drawn once was counted for ever"
    );
}

/// **A window that is not wearing a drawn border leaves its copy in the
/// corner**, so nothing alo's copy sends is ever shown nowhere: never marked,
/// marked and not drawn this frame (off the screen, behind the panel), or
/// waiting for the person — navy, with no edge.
#[test]
fn without_a_drawn_border_the_copy_stays_in_the_corner() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-border-not-drawn");
    // Drawn round a window alo is not acting in: nothing.
    server.alos_border_was_drawn_round(&codium);
    assert!(server.the_applications_wearing_alos_border().is_empty());

    let which = a_task_asked(&mut server, ASKED);
    assert!(server.alo_acts_in(&codium, CODIUM).is_some());
    // Marked, but no border drawn this frame.
    assert!(server.the_applications_wearing_alos_border().is_empty());

    // Waiting for the person: no edge, so the corner keeps it.
    {
        let task = server.tasks_mut().the_mut(which).expect("open");
        task.is_asking("Save hello.txt");
        task.alo_says(Turn::alo_proposing("Save hello.txt"));
    }
    server.alos_border_was_drawn_round(&codium);
    assert!(
        server.the_applications_wearing_alos_border().is_empty(),
        "a navy window with no edge took the copy out of the corner"
    );
}

/// **The turn ending gives the copy back to the corner at once**, before any
/// frame lets the window go: a border drawn last frame is not counted once
/// the work it marked is over.
#[test]
fn the_turn_ending_gives_the_copy_back_to_the_corner_at_once() {
    let (_display, _peer, codium, _other) = two_windows();
    let (_runtime, mut server) = a_session("alo-border-and-the-turn-ends");
    let which = a_task_asked(&mut server, ASKED);
    assert!(server.alo_acts_in(&codium, CODIUM).is_some());
    server.alos_border_was_drawn_round(&codium);
    server
        .tasks_mut()
        .the_mut(which)
        .expect("open")
        .alo_says(Turn::from_alo("Done."));
    assert!(server.the_applications_wearing_alos_border().is_empty());
}

#[test]
fn only_the_working_tasks_own_editor_draws_behind_it() {
    let (_display, _peer, editor, other) = two_windows();
    let (_runtime, mut server) = a_session("alo-editor-behind-card");
    let which = a_task_asked(&mut server, ASKED);
    server.this_task_took_the_keyboard(which);
    assert!(!server.the_task_covers_its_editor(&editor));
    assert_eq!(server.alo_acts_in(&editor, CODIUM), Some(which));
    assert!(!server.the_task_covers_its_editor(&editor));
    {
        let task = server.tasks_mut().the_mut(which).expect("open");
        task.is_asking("Type in the editor");
        task.alo_says(Turn::alo_proposing("Type in the editor"));
    }
    assert!(!server.the_task_covers_its_editor(&editor));
    let task = server.tasks_mut().the_mut(which).expect("open");
    task.allow_once();
    task.answering_change(true);
    assert!(server.the_task_covers_its_editor(&editor));
    assert!(!server.the_task_covers_its_editor(&other));
    assert_eq!(server.alo_acts_in(&other, "org.other.Editor"), Some(which));
    assert!(!server.the_task_covers_its_editor(&other));
    server.the_task_gave_the_keyboard_up();
    assert!(!server.the_task_covers_its_editor(&editor));
    server.this_task_took_the_keyboard(which);
    assert!(server.the_person_stops_a_task(which));
    assert!(!server.the_task_covers_its_editor(&editor));
}

#[test]
fn another_task_cannot_keep_the_first_tasks_editor_drawing() {
    let (_display, _peer, editor, _) = two_windows();
    let (_runtime, mut server) = a_session("alo-other-task-editor");
    let first = a_task_asked(&mut server, ASKED);
    assert_eq!(server.alo_acts_in(&editor, CODIUM), Some(first));
    let second = a_task_asked(&mut server, "Another task");
    server
        .tasks_mut()
        .the_mut(second)
        .expect("open")
        .answering_change(true);
    server.this_task_took_the_keyboard(second);
    assert!(!server.the_task_covers_its_editor(&editor));
}
