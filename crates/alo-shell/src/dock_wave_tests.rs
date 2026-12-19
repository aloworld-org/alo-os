//! Real Wayland window, pointer and keyboard. Only the displayed slot layout
//! is supplied by hand, using the same placement as a desktop frame.
#![expect(clippy::unwrap_used, reason = "an unexpected error fails the fixture")]
#[path = "../tests/support/application.rs"]
#[allow(
    dead_code,
    reason = "the client fixture also exercises other Wayland interfaces"
)]
mod application;
#[path = "../tests/support/fixture.rs"]
#[allow(dead_code, reason = "other tests use the remaining fixture operations")]
mod fixture;
use crate::the_window_panels_field::AFieldKey;
use application::Application;
use fixture::Fixture;
use smithay::backend::input::ButtonState::{Pressed, Released};
use std::time::{Duration, Instant};

fn setup() -> (Fixture, Application, (i32, i32)) {
    let f = Fixture::keyboard();
    f.backend(|s| s.enable_pointer()).unwrap();
    f.backend(|s| s.the_window_controls_are(alo_appearance::WindowControls::WhenApproached));
    f.render((1152, 864), false, 1).unwrap();
    let mut app = Application::new(&f);
    app.toplevel.set_title("Draft".to_owned());
    app.toplevel.set_app_id("org.gnome.TextEditor".to_owned());
    app.configure();
    app.attach();
    app.sync();
    let point = f.backend(|s| {
        let root = s.mapped_surfaces().next().unwrap().clone();
        s.place_window(&root, (200, 100)).unwrap();
        let dock = crate::where_the_dock_is::where_the_dock_is(
            &alo_dock::Dock::shipped(),
            (1152, 864),
            &[],
            crate::display_scale::DisplayScale::ONE,
        )
        .unwrap();
        let at = crate::dock_wave::target(&dock).unwrap();
        s.the_docks_slots_were_drawn("screen", dock);
        (at.loc.x + at.size.w / 2, at.loc.y + at.size.h / 2)
    });
    (f, app, point)
}

fn drag(f: &Fixture, point: (i32, i32), enabled: bool) {
    f.backend(move |s| {
        s.alo_may_be_asked(enabled);
        s.pointer_motion(202., 84., 1).unwrap();
        s.pointer_button(0x110, Pressed, 2).unwrap();
        assert!(s.the_frame_a_drag_holds().is_some());
        s.pointer_motion(f64::from(point.0), f64::from(point.1), 3)
            .unwrap();
        s.pointer_button(0x110, Released, 4).unwrap();
        assert!(s.the_frame_a_drag_holds().is_none());
        assert!(s.take_what_was_asked_about_a_window().is_empty());
        assert!(s.take_what_was_asked_of_alo().is_empty());
    });
}

#[test]
fn a_drop_only_offers_the_window_until_enter() {
    let (f, mut app, point) = setup();
    drag(&f, point, true);
    let root = f.backend(|s| s.whose_window_field_has_the_keyboard().unwrap());
    f.backend(|s| {
        let surface = s.whose_window_field_has_the_keyboard().unwrap();
        assert_eq!(crate::window_buffer_origin(&surface), (200., 100.).into());
    });
    app.toplevel.set_title("Revised".to_owned());
    app.sync();
    f.backend(move |s| {
        drop(s.a_key_reached_the_window_field(AFieldKey::Letter('x')));
        drop(s.a_key_reached_the_window_field(AFieldKey::Send));
        let sent = s.take_what_was_asked_about_a_window();
        assert_eq!(sent.len(), 1);
        let one = sent.first().unwrap();
        assert_eq!(one.request, "x");
        assert_eq!(one.window.title(), "Revised");
        assert_eq!(one.surface, root);
    });
}

#[test]
fn a_miss_or_ai_off_is_only_a_move() {
    for enabled in [false, true] {
        let (f, _app, (x, y)) = setup();
        drag(&f, (if enabled { x - 60 } else { x }, y), enabled);
        assert!(f.backend(|s| s.whose_window_field_has_the_keyboard().is_none()));
    }
}

#[test]
fn the_wave_finishes_and_respects_reduced_motion() {
    let (f, _app, (x, y)) = setup();
    f.backend(move |s| {
        s.pointer_motion(f64::from(x), f64::from(y), 1).unwrap();
        let now = Instant::now();
        for (ms, pose) in [(0, 0), (110, 1), (220, 2), (1000, 0)] {
            assert_eq!(s.wave_at(now + Duration::from_millis(ms)), pose);
        }
        s.the_motion_is_reduced(true);
        assert_eq!(s.wave_at(now), 0);
        assert_eq!(s.wave_at(now + Duration::from_millis(220)), 0);
    });
}
