//! **A task window opens in the room the Dock and the put-aside panel leave**,
//! as every other window alo places does — with the edge above it, which
//! carries its Close, below the top of the view.
#![expect(
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]

use std::os::unix::fs::PermissionsExt as _;

use alo_appearance::TextScale;
use alo_models::InferenceSource;
use alo_strings::Direction;
use alo_tasks::ATask;
use smithay::utils::Rectangle;

use crate::Server;

/// The display, at life size: the owner's screenshot of 2026-11-20 was about
/// this shape.
const DISPLAY: (i32, i32) = (1280, 800);

/// Where the Dock's band begins, from the top.
const DOCK_TOP: i32 = 700;

/// Where the put-aside panel's column begins, from the left.
const PANEL_AT: i32 = 1100;

/// A seat with the Dock and the panel drawn on its one display.
fn a_seat_with_the_dock_and_the_panel(named: &str) -> (tempfile::TempDir, Server) {
    let directory = tempfile::tempdir().expect("a private directory");
    std::fs::set_permissions(directory.path(), std::fs::Permissions::from_mode(0o700))
        .expect("a private runtime directory");
    let mut server = Server::bind(directory.path(), named).expect("a bound socket");
    server.the_fixed_controls_were_drawn(
        "the-one-display",
        crate::FixedControlsDrawn {
            dock_band: Some(Rectangle::new(
                (400, DOCK_TOP).into(),
                (480, DISPLAY.1 - DOCK_TOP).into(),
            )),
            panel_reserved: Rectangle::new(
                (PANEL_AT, 0).into(),
                (DISPLAY.0 - PANEL_AT, DISPLAY.1).into(),
            ),
            what_is_leaving: None,
            top_controls: None,
        },
        TextScale::ordinary(),
    );
    (directory, server)
}

/// **The task window and its edge lie wholly in the room**: its Close on the
/// screen, its foot above the Dock's top, and its side clear of the panel's
/// column. Before 2026-11-20 it was sized for the whole view, and its reply
/// field reached under the Dock.
#[test]
fn a_task_window_opens_above_the_dock_and_clear_of_the_panel() {
    let (_directory, mut server) = a_seat_with_the_dock_and_the_panel("task-above-the-dock");
    let _which = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "Open the file hello.txt in my home folder in VSCodium",
        InferenceSource::ThisMachine,
    ));
    let here = server.the_place_now();
    server.tasks_mut().new_windows_open_on(here);
    let camera = server.the_camera().at();
    let view = Rectangle::new((camera.x, camera.y).into(), DISPLAY.into());

    assert_eq!(
        server.the_task_windows_find_room(view, Direction::LeftToRight, 100),
        1,
        "the premise: one task window was placed"
    );
    let (_, window) = server
        .the_task_windows_on_the_plane()
        .first()
        .copied()
        .expect("placed on this Place");
    let edge = crate::window_edge::THE_REGION_IS_TALL;
    assert!(
        window.loc.y - edge >= camera.y,
        "its Close is off the top: {window:?}"
    );
    assert!(
        window.loc.y + window.size.h <= camera.y + DOCK_TOP - 104,
        "the task window reaches behind the Dock: {window:?}"
    );
    assert!(
        window.loc.x + window.size.w <= camera.x + PANEL_AT,
        "the task window opened under the panel: {window:?}"
    );
}

#[test]
fn the_editor_copy_at_thirty_pixels_needs_its_controller_in_view() {
    let (_directory, mut server) = a_seat_with_the_dock_and_the_panel("editor-copy");
    server.surfaces.popups.output_size = Some(DISPLAY.into());
    let origin = server.the_camera().at();
    let mut editor = Rectangle::new((origin.x + 40, origin.y + 30).into(), (1136, 630).into());
    let to = server
        .camera_for_window(editor, true, false)
        .expect("expose the strip");
    assert_eq!(to.y, origin.y + 30 - 54 - (DOCK_TOP - 630 - 54) / 2);
    editor.loc.y = origin.y + 54;
    assert_eq!(server.camera_for_window(editor, true, false), None);
    editor.loc.y = origin.y + DOCK_TOP - 630;
    assert_eq!(server.camera_for_window(editor, true, false), None);
    editor.loc.y += 1;
    assert_eq!(
        server.camera_for_window(editor, true, false),
        Some(alo_canvas::At::checked(to.x, origin.y + 9).expect("on plane"))
    );
}

#[test]
fn the_suggestion_yields_to_the_minimum_task_at_every_scale() {
    for per_cent in [100, 150, 200] {
        let scale = crate::display_scale::DisplayScale::of_per_cent(per_cent);
        let boundary = 400 + scale.px(104);
        assert_eq!(super::room_for_task(boundary, 400, scale), 400);
        assert_eq!(super::room_for_task(boundary - 1, 400, scale), boundary - 1);
        assert_eq!(super::room_for_task(boundary + 1, 400, scale), 401);
    }
}

#[test]
fn returning_to_a_task_keeps_the_reply_above_the_ask_suggestion() {
    let (_directory, mut server) = a_seat_with_the_dock_and_the_panel("task-return");
    server.surfaces.popups.output_size = Some(DISPLAY.into());
    let origin = server.the_camera().at();
    let task = Rectangle::new((origin.x + 40, origin.y + 120).into(), (704, 512).into());
    assert_eq!(server.camera_for_window(task, true, false), None);
    let at = server
        .camera_for_window(task, true, true)
        .expect("reserve reply space");
    assert_eq!(task.loc.y - at.y, 54 + (DOCK_TOP - 104 - 54 - 512) / 2);
    assert_eq!(
        server
            .camera_for_window(task, false, false)
            .expect("other place")
            .y,
        origin.y + 120 - 54 - (DOCK_TOP - 54 - 512) / 2
    );
}
