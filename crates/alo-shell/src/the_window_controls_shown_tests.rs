//! Controls shown always, or as the pointer comes near, as the person said.
#![expect(
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]

use crate::Server;
use alo_appearance::WindowControls;
use smithay::input::keyboard::XkbConfig;
use smithay::reexports::wayland_server::{
    Client, DataInit, Dispatch, Display, DisplayHandle, Resource,
    protocol::wl_surface::{self, WlSurface},
};
use std::os::unix::fs::PermissionsExt;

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

/// A window no pointer has ever been near, and what keeps it alive.
fn a_window() -> (
    Display<Identities>,
    std::os::unix::net::UnixStream,
    WlSurface,
) {
    let display = Display::<Identities>::new().expect("a display");
    let mut handle = display.handle();
    let (socket, peer) = std::os::unix::net::UnixStream::pair().expect("a socket pair");
    let client = handle
        .insert_client(socket, std::sync::Arc::new(()))
        .expect("a client");
    let surface = client
        .create_resource::<WlSurface, (), Identities>(&handle, 1, ())
        .expect("a surface");
    (display, peer, surface)
}

/// A seat with a keyboard.
fn a_session(what: &str) -> (tempfile::TempDir, Server) {
    let runtime = tempfile::tempdir().expect("a runtime directory of this test's own");
    std::fs::set_permissions(runtime.path(), std::fs::Permissions::from_mode(0o700))
        .expect("a private runtime directory");
    let server = Server::bind_keyboard(
        runtime.path(),
        what,
        XkbConfig {
            layout: "us",
            ..XkbConfig::default()
        },
    )
    .expect("a display with a keyboard");
    (runtime, server)
}

/// **Visible controls, until somebody says otherwise** — and then
/// exactly what they said.
#[test]
fn a_seat_shows_controls_until_approach_only_is_selected() {
    let (_runtime, mut server) = a_session("controls-told");
    assert_eq!(server.the_window_controls(), WindowControls::Always);
    server.the_window_controls_are(WindowControls::WhenApproached);
    assert_eq!(server.the_window_controls(), WindowControls::WhenApproached);
}

/// **A window nobody has pointed at shows no controls — until the person
/// chose to always show them**, and then shows them fully, with no fade.
#[test]
fn an_untouched_windows_controls_are_shown_only_when_always_shown() {
    let (_runtime, mut server) = a_session("controls-revealed");
    server.the_window_controls_are(WindowControls::WhenApproached);
    let (_display, _peer, window) = a_window();
    assert!(window.is_alive());
    assert!(
        !server.is_this_windows_edge_revealed(&window),
        "controls showed with nothing pointing at them"
    );
    assert_eq!(
        server.how_shown_its_controls_are(&window, std::time::Instant::now()),
        0
    );
    server.the_window_controls_are(WindowControls::Always);
    assert!(server.is_this_windows_edge_revealed(&window));
    assert_eq!(
        server.how_shown_its_controls_are(&window, std::time::Instant::now()),
        crate::the_controls_fade::ALL_THE_WAY
    );
}

/// **A window the keyboard is not on does not wear the focused look**, which
/// is the refusal: a seat with no keyboard focus focuses nothing.
#[test]
fn a_window_the_keyboard_is_not_on_is_not_focused() {
    let (_runtime, server) = a_session("controls-focus");
    let (_display, _peer, window) = a_window();
    assert!(!server.is_the_window_typing_goes_to(&window));
}

/// **A choice from the window panel that the window refuses is counted, and
/// changes nothing** — here a window that was never mapped, so there is
/// nothing to maximise or fill the screen with. Never swallowed: a refusal
/// nobody can see is how a broken road reads as working.
#[test]
fn a_refused_panel_choice_is_counted_and_changes_nothing() {
    let (_runtime, mut server) = a_session("controls-refused");
    let (_display, _peer, window) = a_window();
    assert_eq!(server.how_many_window_panel_choices_were_refused(), 0);
    for does in [
        crate::window_menu::WhatARowDoes::Maximise,
        crate::window_menu::WhatARowDoes::FullScreen,
        crate::window_menu::WhatARowDoes::Left,
        crate::window_menu::WhatARowDoes::Right,
    ] {
        server.carry_out_the_row(&window, does);
    }
    assert_eq!(server.how_many_window_panel_choices_were_refused(), 4);
    assert!(!server.a_window_is_filling_the_screen());
}
