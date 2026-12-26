//! A window filling the screen: a client asking, a person asking, and the
//! furniture giving way.
//!
//! **Entered by the road that was answered with silence until 2026-09-30.**
//! Smithay's default `fullscreen_request` is empty, so a client that asked
//! received neither a configure nor a refusal — and from the client's side a
//! compositor that advertises nothing and answers nothing is indistinguishable
//! from one that is broken. These drive a real client through the protocol
//! rather than calling the shell's own entry, because the request is the thing
//! that was missing.

use super::{Application, Fixture};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

/// A mapped application, the way the other client tests make one.
fn mapped(f: &Fixture) -> Application {
    let mut app = Application::new(f);
    app.configure();
    app.attach();
    app.sync();
    app
}

/// Whether the most recent configure said the window fills the screen.
fn filling(app: &Application) -> bool {
    app.events.fullscreen.last().copied().unwrap_or(false)
}

/// Whether the most recent configure said the window is maximised.
fn maximised(app: &Application) -> bool {
    app.events.maximized.last().copied().unwrap_or(false)
}

/// **A client that asks to fill the screen is told it is filling the screen.**
///
/// The whole of what was missing: before this, the request reached an empty
/// default and nothing came back.
#[test]
fn a_client_asking_to_fill_the_screen_is_answered() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::keyboard();
    let mut app = mapped(&f);

    app.toplevel.set_fullscreen(None);
    app.sync();
    f.backend(|_| ());
    app.sync();

    assert!(
        filling(&app),
        "a client asked to fill the screen and was not told it had"
    );
    Ok(())
}

/// **Fullscreen alone, never fullscreen and maximised together.**
///
/// A client told both has to decide which it is, and XDG's own answer is that
/// fullscreen supersedes — so saying both says nothing extra and invites two
/// readings of one window.
#[test]
fn a_window_filling_the_screen_is_not_also_told_it_is_maximised()
-> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::keyboard();
    let mut app = mapped(&f);

    app.toplevel.set_maximized();
    app.sync();
    f.backend(|_| ());
    app.sync();
    app.toplevel.set_fullscreen(None);
    app.sync();
    f.backend(|_| ());
    app.sync();

    assert!(filling(&app), "not told it fills the screen");
    assert!(
        !maximised(&app),
        "told both fullscreen and maximised, which are two readings of one window"
    );
    Ok(())
}

/// **Leaving full screen returns to normal, not to maximised.**
///
/// However the window arrived. A window a person put into full screen from a
/// normal size and got back maximised has been changed by a journey it did not
/// ask for.
#[test]
fn leaving_full_screen_returns_to_normal() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::keyboard();
    let mut app = mapped(&f);

    app.toplevel.set_fullscreen(None);
    app.sync();
    f.backend(|_| ());
    app.sync();
    app.toplevel.unset_fullscreen();
    app.sync();
    f.backend(|_| ());
    app.sync();

    assert!(!filling(&app), "still filling the screen after leaving it");
    assert!(
        !maximised(&app),
        "came back maximised from a journey it did not ask for"
    );
    Ok(())
}

/// **The shell knows, which is what the Dock asks before drawing itself.**
///
/// This is the half that makes full screen different from maximised for a
/// person rather than only for a client. Asserted through the trusted entry so
/// that both roads are covered: a client asking above, a person asking here.
#[test]
fn the_shell_knows_a_window_is_filling_the_screen() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::keyboard();
    let _app = mapped(&f);
    let root = f.root();

    let (before, during, after) = {
        let root: WlSurface = root.clone();
        f.backend(move |s| {
            let before = s.a_window_is_filling_the_screen();
            let _ = s.set_window_full_screen(&root, true);
            let during = s.a_window_is_filling_the_screen();
            let _ = s.set_window_full_screen(&root, false);
            let after = s.a_window_is_filling_the_screen();
            (before, during, after)
        })
    };

    assert!(
        !before,
        "a fresh desk already had a window filling the screen"
    );
    assert!(
        during,
        "the shell does not know a window is filling the screen"
    );
    assert!(!after, "the shell still thinks one is, after it stopped");
    Ok(())
}

/// **Leaving full screen gives back the state before it**: a window a person
/// maximised, then made full screen, comes back maximised — the window
/// panel's *Exit full screen* (`docs/design/the-window-controls.md`).
#[test]
fn leaving_full_screen_gives_a_maximised_window_back_maximised()
-> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::keyboard();
    let mut app = mapped(&f);
    let root = f.root();
    // **An output to fill**: neither maximise nor full screen has a size
    // without one.
    f.render((33, 86), false, 1)?;
    app.sync();

    for filling_now in [None, Some(true), Some(false)] {
        let root: WlSurface = root.clone();
        f.backend(move |s| match filling_now {
            None => {
                let _ = s.set_window_maximized(&root, true);
            }
            Some(filling) => {
                let _ = s.set_window_full_screen(&root, filling);
            }
        });
        app.sync();
    }

    assert!(!filling(&app), "still filling the screen after leaving it");
    assert!(
        maximised(&app),
        "a maximised window came back from full screen as something else"
    );
    Ok(())
}

/// A real fullscreen request moves the controller over the client. The
/// pointer can then reach the last row without the controller vanishing.
/// An ordinary client at the same origin has no such overlay.
#[test]
fn only_fullscreen_keeps_the_revealed_band_over_client_content()
-> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::keyboard();
    assert!(f.backend(|s| s.enable_pointer()).is_ok());
    let mut app = mapped(&f);
    f.render((800, 600), false, 1)?;
    let root = f.root();
    f.backend(|s| s.the_window_controls_are(alo_appearance::WindowControls::WhenApproached));
    let shown = |y: f64| {
        let target = root.clone();
        f.backend(move |s| {
            assert!(s.pointer_motion(5.0, y, 7).is_ok());
            s.the_edges_were_told_where_the_pointer_is();
            s.is_this_windows_edge_revealed(&target)
        })
    };
    let bottom = f64::from(alo_shell::THE_REGION_IS_TALL - 1);
    assert!(shown(1.0));
    assert!(!shown(bottom));
    app.toplevel.set_fullscreen(None);
    app.sync();
    assert!(filling(&app));
    app.xdg
        .ack_configure(app.events.serial.ok_or("missing configure")?);
    app.surface.commit();
    app.sync();
    assert!(shown(1.0));
    assert!(shown(bottom));
    assert!(!shown(bottom + 1.0));
    Ok(())
}
