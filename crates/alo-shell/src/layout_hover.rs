//! A pause over Window actions reveals choices without choosing one.
use crate::{
    Server,
    the_edge_takes_the_keyboard::ByWhat,
    which_band::ABand,
    which_window_is_in_front::AKindOfWindow,
    window_edge::{OnTheEdge, edge_of},
    window_edge_pointing::{UnderThePointer, what_is_under},
};
use std::time::{Duration, Instant};

/// Only the panel opened by dwell follows the pointer away.
#[derive(Debug, Default)]
pub(crate) struct LayoutHover {
    /// Button under the pointer, time of entry and whether it already fired.
    dwell: Option<(ABand, Instant, bool)>,
    /// Transient panel and the last time the pointer was over it or its button.
    transient: Option<(ABand, Instant)>,
    /// Held pointer buttons suppress dwell during a drag.
    pub(crate) buttons: u32,
}

impl LayoutHover {
    /// Track the eight pointer buttons accepted by the seat.
    pub(crate) fn button(&mut self, button: u32, down: bool) {
        let bit = 1 << (button - 0x110);
        if down {
            self.buttons |= bit;
        } else {
            self.buttons &= !bit;
        }
    }

    /// Explicit interaction takes ownership from hover.
    pub(crate) fn pin(&mut self, band: &ABand) -> bool {
        self.transient.take_if(|(owner, _)| owner == band).is_some()
    }
}

impl Server {
    /// Hit test the same scaled controls used by a press.
    fn hovered_actions(&self) -> Option<ABand> {
        let at = self.where_the_pointer_is_in_logical_pixels()?;
        let kind = self.the_kind_under(at.to_f64())?;
        let actions = UnderThePointer::Control(OnTheEdge::WindowActions);
        if kind != AKindOfWindow::Applications {
            let (which, hit) = self.alos_band_under(kind, at)?;
            return (hit == actions).then_some(ABand::Alos(which));
        }
        let scale = self.the_scale_an_edge_is_measured_at();
        let point = crate::an_edge_in_its_displays_units::a_point_in_the_edges_units(at, scale);
        let (surface, hit) = self.mapped_surfaces().find_map(|s| {
            let edge = edge_of(
                self.the_window_a_band_hangs_from(s, scale),
                self.who_draws_the_header_of(s),
                self.is_this_windows_edge_revealed(s),
                self.the_room_an_edge_is_clamped_in(),
            );
            what_is_under(&edge, point).map(|hit| (s, hit))
        })?;
        (hit == actions).then(|| ABand::App(surface.clone()))
    }

    /// Advance dwell on the frame clock, including while the pointer is still.
    pub(crate) fn layout_hover_tick(&mut self, now: Instant) {
        let target = self.hovered_actions();
        if self.layout_hover.dwell.as_ref().map(|d| &d.0) != target.as_ref() {
            self.layout_hover.dwell = target.clone().map(|band| (band, now, false));
        }
        if let Some((band, last)) = self.layout_hover.transient.take() {
            if self.whose_bands_panel_is_open().as_ref() != Some(&band) {
                return;
            }
            let inside = target.as_ref() == Some(&band)
                || self
                    .where_the_pointer_is_in_logical_pixels()
                    .is_some_and(|at| {
                        let point =
                            crate::an_edge_in_its_displays_units::a_point_in_the_edges_units(
                                at,
                                self.the_scale_an_edge_is_measured_at(),
                            );
                        self.the_open_panel_of(&band)
                            .is_some_and(|(_, menu)| menu.panel.contains(point))
                    });
            if !inside && now.saturating_duration_since(last) >= Duration::from_millis(240) {
                self.the_menu_was_dismissed_on_the_band(&band, ByWhat::ThePointer);
            } else {
                self.layout_hover.transient = Some((band, if inside { now } else { last }));
            }
            return;
        }
        let Some((band, since, fired)) = &mut self.layout_hover.dwell else {
            return;
        };
        if self.layout_hover.buttons != 0 || !self.keyboard_on_edges.is_empty() {
            *fired = true;
        }
        if !*fired && now.saturating_duration_since(*since) >= Duration::from_millis(450) {
            *fired = true;
            let band = band.clone();
            self.the_menu_was_opened_on_the_band(&band, ByWhat::ThePointer);
            // A clamped panel must never put an action under a stationary
            // pointer. Leave such panels to an explicit press.
            if self
                .the_open_panel_of(&band)
                .is_some_and(|(edge, menu)| !menu.panel.overlaps(edge.region))
            {
                self.layout_hover.transient = Some((band, now));
            } else {
                self.the_menu_was_dismissed_on_the_band(&band, ByWhat::ThePointer);
            }
        }
    }
}
