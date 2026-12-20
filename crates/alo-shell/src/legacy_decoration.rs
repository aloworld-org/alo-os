//! GTK 3 and other clients using the KDE server-decoration protocol.
//! Keep the decision on the surface, never on a process or application ID.
use crate::surfaces::Surfaces;
use smithay::reexports::wayland_protocols_misc::server_decoration::server::{
    org_kde_kwin_server_decoration::{Mode, OrgKdeKwinServerDecoration as Decoration},
    org_kde_kwin_server_decoration_manager::Mode as DefaultMode,
};
use smithay::reexports::wayland_server::{DisplayHandle, WEnum, protocol::wl_surface::WlSurface};
use smithay::wayland::{
    compositor::with_states,
    shell::kde::decoration::{KdeDecorationHandler, KdeDecorationState},
};
use std::sync::atomic::{AtomicBool, Ordering};

/// Only surfaces that create a decoration object inherit the advertised default.
#[derive(Default)]
struct ServerFrame(AtomicBool);

/// Advertise compositor decorations to toolkits that choose at startup.
pub(crate) fn advertise(display: &DisplayHandle) -> KdeDecorationState {
    KdeDecorationState::new::<Surfaces>(display, DefaultMode::Server)
}

/// A client requesting its own header must retain its embedded application controls.
fn set_frame(surface: &WlSurface, server: bool) {
    with_states(surface, |states| {
        states.data_map.insert_if_missing(ServerFrame::default);
        if let Some(frame) = states.data_map.get::<ServerFrame>() {
            frame.0.store(server, Ordering::Relaxed);
        }
    });
}

/// Whether this surface currently delegates its frame to the compositor.
pub(crate) fn server_draws(surface: &WlSurface) -> bool {
    with_states(surface, |states| {
        states
            .data_map
            .get::<ServerFrame>()
            .is_some_and(|frame| frame.0.load(Ordering::Relaxed))
    })
}
impl KdeDecorationHandler for Surfaces {
    fn kde_decoration_state(&self) -> &KdeDecorationState {
        &self.legacy_decoration
    }
    fn new_decoration(&mut self, surface: &WlSurface, decoration: &Decoration) {
        set_frame(surface, true);
        decoration.mode(Mode::Server);
    }
    fn request_mode(&mut self, surface: &WlSurface, decoration: &Decoration, mode: WEnum<Mode>) {
        if let WEnum::Value(mode) = mode {
            set_frame(surface, mode == Mode::Server);
            decoration.mode(mode);
        }
    }
    fn release(&mut self, _: &Decoration, surface: &WlSurface) {
        set_frame(surface, false);
    }
}
smithay::delegate_kde_decoration!(Surfaces);
