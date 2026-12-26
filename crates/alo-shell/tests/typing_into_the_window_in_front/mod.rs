//! **Typing into the window in front, as key presses, to that one client**
//! (ADR 0153), against real clients on a real display.
//!
//! What is asserted is what each client was **sent**, read off its own
//! connection: the layouts, the keys and the modifiers. So *nothing reaches
//! a window that is not in front* and *the other client is told nothing* are
//! about the wire, not about this crate's own bookkeeping.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "in a test, a panic on an unexpected None or a short list is the failure being reported"
)]

use super::support::{Application, Fixture};
use alo_acting::{ToType, Typed};
use alo_applications::Application as Named;
use alo_shell::typing_into_the_window_in_front::MayTypeInto;
use wayland_client::protocol::wl_keyboard::KeyState;

/// The application the window in front belongs to.
const EDITOR: &str = "org.example.Editor";

/// Answers the same for every process.
struct Answers(bool);

impl MayTypeInto for Answers {
    fn may_type_into(&mut self, _: &str, _: u32) -> bool {
        self.0
    }
}

fn mapped(f: &Fixture, app_id: &str) -> Application {
    let mut app = Application::new(f);
    app.toplevel.set_app_id(app_id.to_owned());
    app.configure();
    app.attach();
    app.sync();
    app
}

fn text(into: &str, bytes: usize) -> ToType {
    ToType::Text {
        application: Named::identified(into).expect("an identifier"),
        bytes,
    }
}

fn typed(f: &Fixture, asked: ToType, what: &str, may: bool) -> Typed {
    let what = what.to_owned();
    f.backend(move |s| s.typed_into_the_window_in_front(&asked, &what, &mut Answers(may)))
}

/// The keys a client was sent, pressed and let go, after what it had before.
fn presses_after(app: &Application, before: usize) -> Vec<(u32, KeyState)> {
    app.events
        .keyboard
        .keys
        .get(before..)
        .unwrap_or_default()
        .to_vec()
}

#[test]
fn a_text_is_typed_into_the_window_in_front_and_its_layout_is_put_back() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    let (keys, layouts) = (
        app.events.keyboard.keys.len(),
        app.events.keyboard.keymaps.len(),
    );
    let theirs = app
        .events
        .keyboard
        .keymaps
        .last()
        .cloned()
        .expect("a layout");

    let said = "fn é\n\t日";
    assert_eq!(
        typed(&f, text(EDITOR, said.len()), said, true),
        Typed::Typed
    );
    app.sync();

    let sent = presses_after(&app, keys);
    // Every character pressed and let go, in order, nothing else.
    assert_eq!(sent.len(), said.chars().count() * 2);
    assert!(sent.chunks(2).all(|pair| pair[0].1 == KeyState::Pressed
        && pair[1].1 == KeyState::Released
        && pair[0].0 == pair[1].0));
    // One layout of alo's own, then the person's again — the same text.
    let received = app
        .events
        .keyboard
        .keymaps
        .get(layouts..)
        .unwrap_or_default();
    assert_eq!(received.len(), 2);
    assert!(received[0].contains("U65E5") || received[0].contains("kanji"));
    assert_eq!(received[1], theirs);
}

#[test]
fn nothing_is_sent_when_no_window_has_the_keyboard() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    let (keys, layouts) = (
        app.events.keyboard.keys.len(),
        app.events.keyboard.keymaps.len(),
    );
    assert_eq!(typed(&f, text(EDITOR, 3), "abc", true), Typed::NotInFront);
    app.sync();
    assert_eq!(app.events.keyboard.keys.len(), keys);
    assert_eq!(app.events.keyboard.keymaps.len(), layouts);
}

#[test]
fn nothing_is_sent_when_the_window_in_front_is_another_applications() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, "org.example.Payroll");
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    let (keys, layouts) = (
        app.events.keyboard.keys.len(),
        app.events.keyboard.keymaps.len(),
    );
    assert_eq!(typed(&f, text(EDITOR, 3), "abc", true), Typed::NotInFront);
    app.sync();
    assert_eq!(app.events.keyboard.keys.len(), keys);
    assert_eq!(app.events.keyboard.keymaps.len(), layouts);
}

#[test]
fn nothing_is_sent_to_a_window_that_may_not_be_typed_into() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    let (keys, layouts) = (
        app.events.keyboard.keys.len(),
        app.events.keyboard.keymaps.len(),
    );
    assert_eq!(typed(&f, text(EDITOR, 3), "abc", false), Typed::NotAlosCopy);
    app.sync();
    assert_eq!(app.events.keyboard.keys.len(), keys);
    assert_eq!(app.events.keyboard.keymaps.len(), layouts);
}

#[test]
fn a_control_character_stops_the_typing_before_its_first_key() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    let keys = app.events.keyboard.keys.len();
    assert_eq!(
        typed(&f, text(EDITOR, 4), "ab\u{7}c", true),
        Typed::CannotType('\u{7}')
    );
    app.sync();
    assert_eq!(app.events.keyboard.keys.len(), keys);
}

#[test]
fn a_display_with_no_keyboard_says_so() {
    let f = Fixture::new();
    let _app = mapped(&f, EDITOR);
    assert_eq!(typed(&f, text(EDITOR, 3), "abc", true), Typed::NoKeyboard);
}

#[test]
fn the_other_client_is_told_nothing() {
    let f = Fixture::keyboard();
    let mut other = mapped(&f, "org.example.Payroll");
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(1)).expect("the editor takes the keyboard");
    app.sync();
    other.sync();
    let (keys, layouts) = (
        other.events.keyboard.keys.len(),
        other.events.keyboard.keymaps.len(),
    );
    assert_eq!(typed(&f, text(EDITOR, 2), "hi", true), Typed::Typed);
    app.sync();
    other.sync();
    assert_eq!(other.events.keyboard.keys.len(), keys);
    assert_eq!(other.events.keyboard.keymaps.len(), layouts);
    assert_eq!(app.events.keyboard.keys.len() % 2, 0);
}

#[test]
fn saving_holds_control_around_one_key() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    let (keys, mods) = (
        app.events.keyboard.keys.len(),
        app.events.keyboard.modifiers.len(),
    );
    let save = ToType::Save {
        application: Named::identified(EDITOR).expect("an identifier"),
    };
    assert_eq!(typed(&f, save, "", true), Typed::AskedToSave);
    app.sync();
    // Control down, the key down and up, Control up.
    assert_eq!(presses_after(&app, keys).len(), 4);
    let sent = app
        .events
        .keyboard
        .modifiers
        .get(mods..)
        .unwrap_or_default();
    assert!(sent.iter().any(|mask| *mask != 0), "{sent:?}");
    assert_eq!(sent.last(), Some(&0));
}

/// **One key of the closed list is one press and one release, with no
/// modifier held**, sent to the window in front only — and refused, with
/// nothing sent, where that window may not be typed into (2026-11-17).
#[test]
fn a_key_is_one_press_with_no_modifier_and_only_where_it_may_go() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    let (keys, mods) = (
        app.events.keyboard.keys.len(),
        app.events.keyboard.modifiers.len(),
    );
    let enter = || ToType::Key {
        application: Named::identified(EDITOR).expect("an identifier"),
        key: alo_acting::AKey::Enter,
    };
    assert_eq!(typed(&f, enter(), "", false), Typed::NotAlosCopy);
    app.sync();
    assert!(
        presses_after(&app, keys).is_empty(),
        "a refused key was sent"
    );
    assert_eq!(typed(&f, enter(), "", true), Typed::PressedTheKey);
    app.sync();
    let pressed = presses_after(&app, keys);
    assert_eq!(pressed.len(), 2, "{pressed:?}");
    assert_eq!(pressed[0].1, KeyState::Pressed);
    assert_eq!(pressed[1].1, KeyState::Released);
    let sent = app
        .events
        .keyboard
        .modifiers
        .get(mods..)
        .unwrap_or_default();
    assert!(sent.iter().all(|mask| *mask == 0), "{sent:?}");
}

#[test]
fn asking_whether_it_may_makes_every_check_and_sends_nothing() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    let (keys, layouts) = (
        app.events.keyboard.keys.len(),
        app.events.keyboard.keymaps.len(),
    );
    let check = || ToType::Check {
        application: Named::identified(EDITOR).expect("an identifier"),
    };
    assert_eq!(typed(&f, check(), "", true), Typed::MayType);
    assert_eq!(typed(&f, check(), "", false), Typed::NotAlosCopy);
    let elsewhere = ToType::Check {
        application: Named::identified("org.example.Payroll").expect("an identifier"),
    };
    assert_eq!(typed(&f, elsewhere, "", true), Typed::NotInFront);
    app.sync();
    assert_eq!(app.events.keyboard.keys.len(), keys);
    assert_eq!(app.events.keyboard.keymaps.len(), layouts);
}

/// A task the person asked for in the Bar, at work: the request alo acts for.
fn a_task_at_work(f: &Fixture) {
    f.backend(|s| {
        let _ = s.tasks_mut().and_now_this_one(alo_tasks::ATask::asked_for(
            "Open hello.txt in the editor and type a line",
            alo_models::InferenceSource::ThisMachine,
        ));
    });
}

/// How each window on the screen wears alo, in the order they were mapped.
fn how_each_wears_alo(f: &Fixture) -> Vec<Option<alo_shell::alo_in_a_window::HowAloIsHere>> {
    f.backend(|s| {
        let windows: Vec<_> = s.mapped_surfaces().cloned().collect();
        windows
            .iter()
            .map(|window| s.alo_in_this_window(window).map(|here| here.how))
            .collect()
    })
}

/// **The window alo types into wears alo's presence while the task works, and
/// the other window on the screen does not** — on real clients' windows,
/// through the road the door takes — whether alo types a text, saves, or only
/// asks whether it may (the road typing through the accessibility tree takes).
///
/// What would have to be true for this to pass while broken: the frame never
/// drawing what `alo_in_this_window` answers — which the walk checks, by the
/// teal edge's pixels on a real VSCodium.
#[test]
fn the_window_alo_types_into_wears_alo_while_the_task_works() {
    use alo_shell::alo_in_a_window::HowAloIsHere::Working;
    let check = || ToType::Check {
        application: Named::identified(EDITOR).expect("an identifier"),
    };
    let save = || ToType::Save {
        application: Named::identified(EDITOR).expect("an identifier"),
    };
    for (asked, what, answered) in [
        (text(EDITOR, 2), "hi", Typed::Typed),
        (save(), "", Typed::AskedToSave),
        (check(), "", Typed::MayType),
    ] {
        let f = Fixture::keyboard();
        let mut other = mapped(&f, "org.example.Payroll");
        let mut app = mapped(&f, EDITOR);
        f.focus(Some(1)).expect("the editor takes the keyboard");
        app.sync();
        other.sync();
        a_task_at_work(&f);
        assert_eq!(
            how_each_wears_alo(&f),
            vec![None, None],
            "a window wore alo before alo acted"
        );
        assert_eq!(typed(&f, asked, what, true), answered);
        assert_eq!(
            how_each_wears_alo(&f),
            vec![None, Some(Working)],
            "after {answered:?}, the editor does not wear alo, or the other window does"
        );
    }
}

/// **A typing that was refused puts alo on no window**: not alo's copy, not
/// the application in front, a character with no key, no keyboard — alo's
/// hands never reached it, for a text, a save or a check alike.
#[test]
fn a_refused_typing_marks_no_window() {
    let f = Fixture::keyboard();
    let mut app = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the window takes the keyboard");
    app.sync();
    a_task_at_work(&f);
    let to = |application: &str| Named::identified(application).expect("an identifier");
    for (asked, what, may, answered) in [
        (text(EDITOR, 3), "abc", false, Typed::NotAlosCopy),
        (
            ToType::Save {
                application: to(EDITOR),
            },
            "",
            false,
            Typed::NotAlosCopy,
        ),
        (
            ToType::Check {
                application: to(EDITOR),
            },
            "",
            false,
            Typed::NotAlosCopy,
        ),
        (
            text("org.example.Payroll", 3),
            "abc",
            true,
            Typed::NotInFront,
        ),
        (
            ToType::Save {
                application: to("org.example.Payroll"),
            },
            "",
            true,
            Typed::NotInFront,
        ),
        (
            ToType::Check {
                application: to("org.example.Payroll"),
            },
            "",
            true,
            Typed::NotInFront,
        ),
        (
            text(EDITOR, 4),
            "ab\u{7}c",
            true,
            Typed::CannotType('\u{7}'),
        ),
    ] {
        assert_eq!(typed(&f, asked, what, may), answered);
        assert_eq!(
            how_each_wears_alo(&f),
            vec![None],
            "a refusal ({answered:?}) put alo on the window"
        );
    }
}

/// **With no keyboard, nothing is typed and no window wears alo.**
#[test]
fn with_no_keyboard_no_window_wears_alo() {
    let f = Fixture::new();
    let _app = mapped(&f, EDITOR);
    a_task_at_work(&f);
    assert_eq!(typed(&f, text(EDITOR, 3), "abc", true), Typed::NoKeyboard);
    assert_eq!(how_each_wears_alo(&f), vec![None]);
}

/// A real Wayland client with a simulated approval. No frame is presented.
/// Only the editor receives a draw callback, with no replay or focus transfer.
#[test]
fn the_approved_editor_can_draw_behind_the_task_without_more_keys() {
    const CODIUM: &str = "com.vscodium.codium";
    let f = Fixture::keyboard();
    let mut app = mapped(&f, CODIUM);
    let mut other = mapped(&f, EDITOR);
    f.focus(Some(0)).expect("the editor takes the keyboard");
    app.sync();
    let which = f.backend(|s| {
        let which = s.tasks_mut().and_now_this_one(alo_tasks::ATask::asked_for(
            "Type in asked.txt",
            alo_models::InferenceSource::ThisMachine,
        ));
        s.this_task_took_the_keyboard(which);
        s.tasks_mut()
            .the_mut(which)
            .expect("task")
            .answering_change(true);
        which
    });
    assert_eq!(typed(&f, text(CODIUM, 2), "hi", true), Typed::Typed);
    app.sync();
    let keys = app.events.keyboard.keys.len();
    let leaves = app.events.keyboard.leaves;
    for client in [&mut app, &mut other] {
        client.surface.frame(&client.queue.handle(), ());
        client.surface.commit();
        client.sync();
    }
    let now = std::time::Instant::now();
    f.backend(move |s| s.the_put_aside_windows_draw_again(None, now));
    app.sync();
    other.sync();
    assert_eq!(app.events.frames.len(), 1);
    assert!(other.events.frames.is_empty());
    app.surface.frame(&app.queue.handle(), ());
    app.surface.commit();
    app.sync();
    f.backend(move |s| {
        s.the_put_aside_windows_draw_again(None, now);
        s.tasks_mut().the_mut(which).expect("task").stop();
        s.the_put_aside_windows_draw_again(None, now + std::time::Duration::from_secs(1))
    });
    app.sync();
    assert_eq!(app.events.frames.len(), 1);
    assert_eq!(app.events.keyboard.keys.len(), keys);
    assert_eq!(app.events.keyboard.leaves, leaves);
}
