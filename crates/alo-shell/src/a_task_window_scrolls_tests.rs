//! That the wheel over a task window scrolls its conversation and reaches
//! nothing underneath, that it stops at the oldest words, and that a page key
//! moves a page.

#![expect(
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]

use std::os::unix::fs::PermissionsExt;

use alo_models::InferenceSource;
use alo_tasks::ATask;
use smithay::backend::input::{Axis, AxisSource};
use smithay::input::keyboard::XkbConfig;
use smithay::input::pointer::AxisFrame;

use super::{APage, how_far_back};
use crate::Server;
use crate::the_tasks_a_person_opened::WhichTask;

/// A wheel turned this far, positive downwards.
fn a_scroll_of(down: f64) -> AxisFrame {
    AxisFrame::new(0)
        .source(AxisSource::Wheel)
        .value(Axis::Vertical, down)
}

/// A session with a keyboard and a pointer, and one placed task window whose
/// conversation a frame measured as able to go 600 back in a view 300 tall.
fn a_long_conversation() -> (tempfile::TempDir, Server, WhichTask) {
    let runtime = tempfile::tempdir().expect("a runtime directory of this test's own");
    std::fs::set_permissions(runtime.path(), std::fs::Permissions::from_mode(0o700))
        .expect("a private runtime directory");
    let mut server = Server::bind_keyboard(
        runtime.path(),
        "a-task-window-scrolls",
        XkbConfig {
            layout: "us",
            ..XkbConfig::default()
        },
    )
    .expect("a display with a keyboard");
    server.enable_pointer().expect("a pointer on this seat");
    let which = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "explain what an invoice is",
        InferenceSource::ThisMachine,
    ));
    let view = smithay::utils::Rectangle::new((0, 0).into(), (1280, 800).into());
    server.tasks_mut().put_whatever_has_nowhere_to_be(
        view,
        alo_strings::Direction::LeftToRight,
        &[],
        100,
    );
    server
        .tasks_mut()
        .the_mut(which)
        .expect("the task is open")
        .scroll_mut()
        .the_frame_measured(600, 300);
    (runtime, server, which)
}

/// Where this task's view starts, for a conversation whose newest is at 600.
fn the_view_starts(server: &Server, which: WhichTask) -> u32 {
    let task = server.tasks().the(which).expect("the task is open");
    task.scroll()
        .the_view_starts(600, task.conversation().each().len())
}

/// Move the pointer to this point inside the task window, or outside it.
fn point_at(server: &mut Server, which: WhichTask, inside: bool) {
    let window = server
        .tasks()
        .where_each_went()
        .get(which.at())
        .copied()
        .flatten()
        .expect("the task window was placed");
    let (x, y) = if inside {
        (window.loc.x + 40, window.loc.y + 200)
    } else if window.loc.x >= 20 {
        (window.loc.x - 10, window.loc.y + 200)
    } else {
        (window.loc.x + window.size.w + 10, window.loc.y + 200)
    };
    server
        .pointer_motion(f64::from(x), f64::from(y), 1)
        .expect("the pointer moved");
}

/// **A wheel pushed away scrolls back by a notch, and the scroll is the task
/// window's.**
#[test]
fn the_wheel_over_a_task_window_scrolls_its_conversation() {
    let (_runtime, mut server, which) = a_long_conversation();
    assert_eq!(
        the_view_starts(&server, which),
        600,
        "the control: at the newest"
    );
    point_at(&mut server, which, true);

    let moved = server
        .pointer_axis(a_scroll_of(-15.0))
        .expect("the scroll was handled");

    assert!(
        moved,
        "a scroll that moved the conversation said it did not"
    );
    assert_eq!(
        the_view_starts(&server, which),
        600 - alo_tasks::measures::A_NOTCH_SCROLLS
    );
}

/// **A wheel away from every task window leaves their conversations alone.**
#[test]
fn the_wheel_elsewhere_scrolls_no_task_window() {
    let (_runtime, mut server, which) = a_long_conversation();
    point_at(&mut server, which, false);

    let _ = server
        .pointer_axis(a_scroll_of(-15.0))
        .expect("the scroll was handled");

    assert_eq!(
        the_view_starts(&server, which),
        600,
        "a task window scrolled from outside it"
    );
}

/// **At the newest, scrolling further forward moves nothing and says so** —
/// and still does not reach anything under the window.
#[test]
fn at_the_newest_a_forward_scroll_moves_nothing() {
    let (_runtime, mut server, which) = a_long_conversation();
    point_at(&mut server, which, true);

    let moved = server
        .pointer_axis(a_scroll_of(15.0))
        .expect("the scroll was handled");

    assert!(!moved, "a scroll at the newest said it moved");
    assert_eq!(the_view_starts(&server, which), 600);
}

/// **A page back moves the view less one line, and a page forward returns.**
#[test]
fn a_page_moves_the_view_less_one_line() {
    let (_runtime, mut server, which) = a_long_conversation();

    assert!(server.a_page_in_the_task(which, APage::Back));
    assert_eq!(
        the_view_starts(&server, which),
        600 - (300 - alo_tasks::measures::A_LINE_OF_WHAT_WAS_SAID)
    );
    assert!(server.a_page_in_the_task(which, APage::Forward));
    assert_eq!(the_view_starts(&server, which), 600);
}

/// **A notch is a notch's worth**, and a scroll that is not a number moves
/// nothing.
#[test]
fn a_notch_is_three_lines_and_nonsense_is_nothing() {
    let notch = i32::try_from(alo_tasks::measures::A_NOTCH_SCROLLS).expect("a small figure");
    assert_eq!(how_far_back(&a_scroll_of(-15.0)), notch);
    assert_eq!(how_far_back(&a_scroll_of(15.0)), -notch);
    let mut nonsense = a_scroll_of(0.0);
    nonsense.axis.1 = f64::NAN;
    assert_eq!(how_far_back(&nonsense), 0);
}

#[test]
fn a_long_draft_scrolls_independently_and_typing_returns_to_the_end() {
    let (_runtime, mut server, which) = a_long_conversation();
    let window = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("task window")
        .1;
    let button = crate::a_press_on_the_one_button::the_one_buttons_place(
        window,
        crate::display_scale::DisplayScale::ONE,
    )
    .expect("toolbar");
    let task = server.tasks_mut().the_mut(which).expect("task");
    task.the_person_is_typing("long line\n".repeat(12));
    task.draft_scroll_mut().the_frame_measured(216, 108);
    let at = (button.loc.x - 100, button.loc.y - 50).into();
    assert_eq!(
        server.a_scroll_over_a_task_window(at, &a_scroll_of(-15.0)),
        Some(true)
    );
    assert_eq!(the_view_starts(&server, which), 600);
    let before = server
        .tasks()
        .the(which)
        .expect("task")
        .draft_scroll()
        .the_view_starts(216, 0);
    assert!(before < 216);
    server.a_key_reached_a_task_window(which, crate::composer_keys::ComposerKey::Letter('!'));
    let task = server.tasks().the(which).expect("task");
    assert_eq!(task.draft_scroll().the_view_starts(216, 0), 216);
    assert_eq!(task.conversation().each().len(), 1);
}

#[test]
fn the_chat_panel_switches_overlapping_windows_without_moving_drafts() {
    let (_runtime, mut server, first) = a_long_conversation();
    let at = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("window")
        .1;
    server
        .tasks_mut()
        .the_mut(first)
        .expect("first")
        .the_person_is_typing("unsent");
    let second = server
        .tasks_mut()
        .and_now_this_one(ATask::asked_for("second", InferenceSource::ThisMachine));
    server.tasks_mut().put_whatever_has_nowhere_to_be(
        smithay::utils::Rectangle::new((0, 0).into(), (1280, 800).into()),
        alo_strings::Direction::LeftToRight,
        &[],
        100,
    );
    assert!(server.tasks_mut().the_window_is_now(second, at));
    let point = |y| (at.loc.x + 46, at.loc.y + y).into();
    assert!(server.chat_panel_press(point(38)));
    assert_eq!(server.tasks().chats.open, Some(second));
    assert!(server.chat_panel_press(point(150)));
    assert_eq!(server.the_task_window_under(point(38)), Some(first));
    assert_eq!(server.the_task_with_the_keyboard, Some(first));
    assert_eq!(
        server.tasks().the(first).expect("first").the_draft(),
        "unsent"
    );
    assert_eq!(server.tasks().the(second).expect("second").the_draft(), "");
    assert!(server.chat_panel_press(point(38)));
    assert_eq!(server.tasks().chats.open, None);
    assert!(server.tasks_mut().closed(first));
    assert_eq!(server.the_task_window_under(point(38)), Some(second));
}

#[test]
fn compact_chat_list_scrolls_and_closes_on_selection() {
    let (_runtime, mut server, first) = a_long_conversation();
    let mut at = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("window")
        .1;
    at.size.w = 720;
    at.size.h = 620;
    assert!(server.tasks_mut().the_window_is_now(first, at));
    for _ in 0..8 {
        let id = server
            .tasks_mut()
            .and_now_this_one(ATask::asked_for("another", InferenceSource::ThisMachine));
        server.tasks_mut().put_whatever_has_nowhere_to_be(
            smithay::utils::Rectangle::new((0, 0).into(), (1280, 800).into()),
            alo_strings::Direction::LeftToRight,
            &[],
            100,
        );
        assert!(server.tasks_mut().the_window_is_now(id, at));
    }
    let point = |x, y| (at.loc.x + x, at.loc.y + y).into();
    assert!(server.chat_panel_press(point(46, 38)));
    let owner = server.tasks().chats.open.expect("open panel");
    server
        .tasks_mut()
        .the_mut(owner)
        .expect("chat")
        .the_person_is_typing("keep this");
    server.a_key_reached_the_task(
        owner,
        crate::composer_keys::ComposerKey::Ask,
        crate::approval_keys::ApprovalKey::Choose,
        None,
        &crate::a_key_reaches_the_task_in_front::tests::in_english(),
    );
    assert_eq!(server.tasks().chats.open, None);
    assert_eq!(
        server.tasks().the(owner).expect("chat").the_draft(),
        "keep this"
    );
    assert!(server.chat_panel_press(point(46, 38)));
    let last = point(430, 550);
    assert_eq!(server.chat_panel_scroll(last, -1), Some(true));
    assert_eq!(server.chat_panel_scroll(last, -1), Some(false));
    assert!(server.chat_panel_press(last));
    assert_eq!(server.tasks().chats.open, None);
    assert_eq!(server.the_task_with_the_keyboard, Some(first));
}

#[test]
fn renaming_a_chat_keeps_the_request_and_draft_and_escape_cancels() {
    use crate::composer_keys::ComposerKey::{Ask, Clear, Letter};
    let (_runtime, mut server, id) = a_long_conversation();
    let at = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("window")
        .1
        .loc;
    let point = |x, y| (at.x + x, at.y + y).into();
    server
        .tasks_mut()
        .the_mut(id)
        .expect("task")
        .the_person_is_typing("keep");
    let before = server.tasks().the(id).expect("task").clone();
    assert!(server.chat_panel_press(point(38, 38)));
    assert!(server.chat_click(point(80, 100), 0x111, 1));
    assert!(server.chat_panel_press(point(80, 145)));
    assert!(server.chat_key(id, Letter('Z')));
    assert!(server.chat_key(id, Clear));
    assert!(server.tasks().chats.title(id.at()).is_none());
    assert!(server.chat_click(point(80, 100), 0x110, 100));
    assert!(server.chat_click(point(80, 100), 0x110, 240));
    for c in "Brief".chars() {
        assert!(server.chat_key(id, Letter(c)));
    }
    server.a_key_reached_the_task(
        id,
        Ask,
        crate::approval_keys::ApprovalKey::Choose,
        None,
        &crate::a_key_reaches_the_task_in_front::tests::in_english(),
    );
    assert_eq!(server.tasks().chats.title(id.at()), Some("Brief"));
    assert_eq!(server.tasks().the(id), Some(&before));
}

#[test]
fn pinned_order_archive_search_and_restore_follow_ids() {
    let (_runtime, mut server, first) = a_long_conversation();
    let at = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("window")
        .1;
    let point = |x, y| (at.loc.x + x, at.loc.y + y).into();
    assert!(server.chat_panel_press(point(38, 38)));
    assert!(server.chat_panel_press(point(185, 100)));
    assert!(server.chat_panel_press(point(70, 188)));
    assert!(server.tasks().chats.pinned(first.at()));
    let second = server
        .tasks_mut()
        .and_now_this_one(ATask::asked_for("second", InferenceSource::ThisMachine));
    server.tasks_mut().put_whatever_has_nowhere_to_be(
        smithay::utils::Rectangle::new((0, 0).into(), (1280, 800).into()),
        alo_strings::Direction::LeftToRight,
        &[],
        100,
    );
    assert!(server.tasks_mut().the_window_is_now(second, at));
    assert!(server.chat_panel_press(point(38, 38)));
    assert!(server.chat_panel_press(point(185, 100)));
    assert!(server.chat_panel_press(point(70, 230)));
    assert!(!server.tasks().chats.visible(first.at(), "invoice"));
    assert!(server.tasks().chats.visible(second.at(), "second"));
    assert!(server.chat_panel_press(point(175, 38)));
    assert!(server.chat_panel_press(point(80, 38)));
    for c in "INVOICE".chars() {
        assert!(server.chat_key(second, crate::composer_keys::ComposerKey::Letter(c)));
    }
    assert!(server.tasks().chats.visible(first.at(), "an invoice"));
    assert!(!server.tasks().chats.visible(first.at(), "unrelated"));
    assert!(server.chat_panel_press(point(185, 100)));
    assert!(server.chat_panel_press(point(70, 230)));
    assert!(server.chat_panel_press(point(175, 38)));
    assert!(server.tasks().chats.visible(first.at(), "invoice"));
    assert!(server.tasks().is_open(first));
}

#[test]
fn deleting_needs_a_finished_task_and_a_separate_confirmation() {
    let (_runtime, mut server, id) = a_long_conversation();
    let at = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("window")
        .1
        .loc;
    let point = |x, y| (at.x + x, at.y + y).into();
    assert!(server.chat_panel_press(point(38, 38)));
    let delete = |server: &mut Server| {
        assert!(server.chat_panel_press(point(188, 100)));
        assert!(server.chat_panel_press(point(70, 278)));
    };
    delete(&mut server);
    assert!(server.chat_panel_press(point(70, 235)));
    assert!(server.tasks().is_open(id));
    let task = server.tasks_mut().the_mut(id).expect("task");
    task.automatic_action(
        1,
        1,
        "installed".into(),
        alo_tasks::ActionOutcome::Completed,
    );
    task.alo_says(alo_tasks::conversation::Turn::from_alo("Done"));
    task.the_person_is_typing("unsent");
    delete(&mut server);
    assert!(server.chat_panel_press(point(70, 278)));
    assert!(server.tasks().is_open(id));
    delete(&mut server);
    assert!(server.tasks().is_open(id));
    assert!(server.chat_panel_press(point(70, 235)));
    assert!(!server.tasks().is_open(id));
    let task = server.tasks().the(id).expect("stable slot");
    assert_eq!(task.action_history().count(), 1);
    assert!(task.conversation().each().is_empty());
    assert_eq!(task.the_draft(), "");
}

#[test]
fn confirmation_rechecks_for_a_reply_held_after_the_prompt() {
    let (_runtime, mut server, id) = a_long_conversation();
    let at = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("window")
        .1
        .loc;
    let point = |x, y| (at.x + x, at.y + y).into();
    server
        .tasks_mut()
        .the_mut(id)
        .expect("chat")
        .alo_says(alo_tasks::conversation::Turn::from_alo("Done"));
    for (x, y) in [(38, 38), (185, 100), (70, 278)] {
        assert!(server.chat_panel_press(point(x, y)));
    }
    server
        .tasks_mut()
        .the_mut(id)
        .expect("chat")
        .hold("still waiting");
    assert!(server.chat_panel_press(point(70, 235)));
    assert!(server.tasks().is_open(id));
    let task = server.tasks().the(id).expect("chat");
    assert_eq!(task.held(), Some("still waiting"));
    assert_eq!(task.conversation().each().len(), 2);
}

#[test]
fn the_last_line_beside_send_scrolls_a_long_local_draft() {
    let (_runtime, mut server, which) = a_long_conversation();
    let at = server
        .the_task_windows_on_the_plane()
        .first()
        .expect("task window")
        .1;
    let button = crate::a_press_on_the_one_button::the_one_buttons_place(
        at,
        crate::display_scale::DisplayScale::ONE,
    )
    .expect("send target");
    let task = server.tasks_mut().the_mut(which).expect("task");
    task.alo_says(alo_tasks::conversation::Turn::from_alo("Ready."));
    task.the_person_is_typing("long line\n".repeat(12));
    task.draft_scroll_mut().the_frame_measured(216, 108);
    assert!(crate::task_raster::compact_reply(task));
    let point = (button.loc.x - 100, button.loc.y + 20).into();
    assert_eq!(
        server.a_scroll_over_a_task_window(point, &a_scroll_of(-15.0)),
        Some(true)
    );
    assert!(
        server
            .tasks()
            .the(which)
            .expect("task")
            .draft_scroll()
            .the_view_starts(216, 0)
            < 216
    );
}
