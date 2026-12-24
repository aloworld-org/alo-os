//! **A press on the band alo draws across a window it is working in**
//! (`crate::alos_band_in_a_window`): Stop stops that work; anywhere else on
//! the band opens an attached conversation without answering a permission request.
//!
//! # Stop stops; it does not undo
//!
//! Pressing Stop is the task window's own Stop (`crate::the_person_stops_a_task`,
//! ADR 0139): the window's band says *Stopping…* at once, alo asks the machine
//! for nothing more, a change waiting for the person's OK lapses unanswered, and
//! the task window says what was changed before it — which stays changed. That
//! report is where the person reads the resulting state; the band goes when the
//! work has ended, because the turn it marked is over.
//!
//! # Only the window in front of the pointer
//!
//! The status and Stop share the header's geometry. A press on the client
//! surface must never be treated as a request to stop.

use smithay::backend::input::ButtonState;

use smithay::utils::{Logical, Point};

use crate::alo_in_a_window::{AloHere, HowAloIsHere, Wears};

/// What a press on alo's band did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnAlosBand {
    /// It was on Stop, and the work was asked to stop.
    Stopped,
    /// It was on Stop while stopping already, which does nothing twice.
    AlreadyStopping,
    /// It was on the band and not on Stop: the band's, and nothing.
    OnTheBand,
}

/// Where on alo's band a press lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lands {
    /// On Stop.
    OnStop,
    /// On the band, and not on Stop.
    OnTheBand,
}

/// **Where a press at `at` lands on the band alo draws across `window`**, or
/// [`None`] where it is not on one — including anywhere on a window alo
/// operates, which wears the border alone and has no band to press: its Stop is
/// the task window's (the owner, 2026-11-15).
pub(crate) fn where_a_press_lands(
    here: &AloHere,
    edge: &crate::window_edge::WindowEdge,
    at: Point<i32, Logical>,
) -> Option<Lands> {
    if here.wears != Wears::TheBand {
        return None;
    }
    let band = crate::alos_band_in_a_window::for_state(edge, here.how)?;
    if !band.band.contains(at) {
        return None;
    }
    Some(
        if band.stop.contains(at) && here.how != HowAloIsHere::Result {
            Lands::OnStop
        } else {
            Lands::OnTheBand
        },
    )
}

impl crate::Server {
    /// A press that may be on alo's band across a window. Answers whether the
    /// band took it, so nothing else does.
    pub(crate) fn a_press_on_alos_band(&mut self, state: ButtonState) -> bool {
        if state != ButtonState::Pressed {
            return false;
        }
        self.what_a_press_on_alos_band_did().is_some()
    }

    /// Where a press now lands on alo's band, and what it did there.
    pub(crate) fn what_a_press_on_alos_band_did(&mut self) -> Option<OnAlosBand> {
        let location = self.surfaces.pointer.as_ref().map(|it| it.location)?;
        let in_front = self.the_name_under(location)?;
        if self.is_its_band_out_over_full_screen(&in_front) {
            return None;
        }
        let current = self.alo_in_this_window(&in_front);
        let at = self.where_the_pointer_is_in_logical_pixels()?;
        let scale = self.the_scale_an_edge_is_measured_at();
        let at = crate::an_edge_in_its_displays_units::a_point_in_the_edges_units(at, scale);
        let window = self.the_window_a_band_hangs_from(&in_front, scale);
        let room = self.the_room_an_edge_is_clamped_in();
        let (edge, _) = self.the_band_as_drawn(
            &crate::which_band::ABand::App(in_front.clone()),
            window,
            room,
            std::time::Instant::now(),
        );
        if !smithay::utils::Rectangle::from_size(room).contains_rect(edge.region) {
            return None;
        }
        if current.as_ref().is_none_or(|here| {
            here.how == HowAloIsHere::Idle
                || here.wears == Wears::TheBorder
                || crate::alos_band_in_a_window::the_band_of(&edge).is_none()
        }) && crate::alos_band_in_a_window::mascot(&edge)
            .is_some_and(|target| target.contains(at))
        {
            // With no provider the mark is still the general Dock shortcut.
            // No window is offered or read until application mode is enabled.
            if !self.alo_in_a_window.may_be_asked() {
                self.the_composer.it_took_the_keyboard();
                return Some(OnAlosBand::OnTheBand);
            }
            return self.toggle_side(&in_front).then_some(OnAlosBand::OnTheBand);
        }
        let here = current?;
        match where_a_press_lands(&here, &edge, at)? {
            Lands::OnTheBand => {
                if crate::alos_band_in_a_window::the_band_of(&edge)
                    .is_some_and(|b| at.x < b.band.loc.x + 44)
                {
                    self.toggle_side(&in_front);
                } else if here.how == HowAloIsHere::WaitingForThePerson {
                    self.review_or_inspect(&in_front, here.which);
                } else {
                    self.help_with_this_window(&in_front);
                }
                return Some(OnAlosBand::OnTheBand);
            }
            Lands::OnStop => {}
        }
        if here.how == HowAloIsHere::Stopping {
            return Some(OnAlosBand::AlreadyStopping);
        }
        Some(if self.the_person_stops_a_task(here.which) {
            OnAlosBand::Stopped
        } else {
            OnAlosBand::AlreadyStopping
        })
    }
}

#[cfg(test)]
#[path = "a_press_on_alos_band_tests.rs"]
mod tests;
