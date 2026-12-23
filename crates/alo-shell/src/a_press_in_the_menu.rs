//! Act on a press while a window panel is open.
//!
//! The panel is laid out (`crate::window_menu`) and drawn
//! (`crate::window_menu_paint`); a press on a choice has to do what it says.
//!
//! # Asked before the band, because it is in front of it
//!
//! The panel opens below the band and overlaps the application, so a press
//! inside it was never a press on the band or on the window: **presses never
//! pass through to the application** (`docs/design/the-window-controls.md`
//! §9). A press inside the panel and on no choice is the panel's, and does
//! nothing.
//!
//! # A press outside it closes it, and applies nothing
//!
//! The press that closes it is **consumed** rather than passed on: a person
//! dismissing a panel did not also mean to click what was behind it. **The one
//! exception is Window actions itself**, which is left to
//! `crate::a_press_on_an_edge` so that pressing it again closes the panel
//! rather than closing and reopening it.
//!
//! # The choices come from the same layout the draw used
//!
//! [`crate::Server::the_open_panel`] is the one place the panel is laid out
//! for a frame and for a press alike.

use smithay::backend::input::ButtonState;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Point};

use crate::the_edge_takes_the_keyboard::ByWhat;
use crate::window_edge::OnTheEdge;
use crate::window_menu::{HowTheWindowIs, WhatARowDoes, WindowMenu, the_menu_of};

/// What a press did while a panel was open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThePress {
    /// It was on a choice, which was carried out.
    Chose(WhatARowDoes),
    /// It was inside the panel and on no choice: the panel's, and nothing.
    InsideOnNothing,
    /// It was outside: the panel closed and nothing was applied.
    Dismissed,
    /// It was on Window actions, which answers it itself.
    OnWindowActions,
}

/// Where a press at `at` landed, against this open panel and its band's
/// Window actions.
#[must_use]
pub(crate) fn where_it_landed(
    menu: &WindowMenu,
    window_actions: Option<smithay::utils::Rectangle<i32, Logical>>,
    at: Point<i32, Logical>,
) -> ThePress {
    if let Some(row) = menu.what_is_under(at) {
        return ThePress::Chose(row.does);
    }
    if menu.panel.contains(at) {
        return ThePress::InsideOnNothing;
    }
    if window_actions.is_some_and(|it| it.contains(at)) {
        return ThePress::OnWindowActions;
    }
    ThePress::Dismissed
}

/// The hit row is already known. The field begins immediately after the icon.
fn on_help_mascot(x: i32, left: i32) -> bool {
    x < left + 48
}

impl crate::Server {
    /// A press while a window panel may be open. Answers whether the panel
    /// took it, so nothing else does.
    pub(crate) fn a_press_in_the_menu(&mut self, state: ButtonState) -> bool {
        if state != ButtonState::Pressed {
            return false;
        }
        let Some(band) = self.whose_bands_panel_is_open() else {
            return false;
        };
        let Some(at) = self.where_the_pointer_is_in_logical_pixels() else {
            return false;
        };
        let scale = self.the_scale_an_edge_is_measured_at();
        let at = crate::an_edge_in_its_displays_units::a_point_in_the_edges_units(at, scale);
        let Some((edge, menu)) = self.the_open_panel_of(&band) else {
            // **A panel whose window has gone has nothing to answer**; the
            // keyboard's state is pruned with the window.
            return false;
        };
        if let crate::which_band::ABand::App(surface) = &band
            && self.alo_in_a_window.review.is_some()
        {
            self.press_review(surface, &menu, at);
            return true;
        }
        let window_actions = edge
            .the_control(OnTheEdge::WindowActions)
            .map(|it| it.target);
        let transient = self.layout_hover.pin(&band);
        match where_it_landed(&menu, window_actions, at) {
            ThePress::Chose(does) => {
                if let Some(row) = menu.rows.iter().copied().find(|it| it.does == does) {
                    // The mascot is also reachable when a narrow header cannot fit a band.
                    if does == WhatARowDoes::HelpWithThisWindow
                        && let crate::which_band::ABand::App(surface) = &band
                        && menu.rows.len() > 1
                        && on_help_mascot(at.x, row.row.loc.x)
                    {
                        self.the_panel_closes_and_the_band_lets_go(surface);
                        self.toggle_side(surface);
                        return true;
                    }
                    // A click in the composer only focuses it. Send uses the
                    // same checked, single-consumption path as Enter.
                    if does == WhatARowDoes::HelpWithThisWindow
                        && let crate::which_band::ABand::App(surface) = &band
                        && crate::window_field_paint::send_target(row.row).contains(at)
                        && self.whose_window_field_has_the_keyboard().as_ref() == Some(surface)
                    {
                        let _ = self.a_key_reached_the_window_field(
                            crate::the_window_panels_field::AFieldKey::Send,
                        );
                        return true;
                    }
                    let does = self.a_row_of_the_menu_was_pressed(&band, row);
                    self.carry_out_the_row_on(&band, does);
                }
                true
            }
            ThePress::InsideOnNothing => {
                if menu.context.is_some()
                    && let crate::which_band::ABand::App(surface) = &band
                    && let Some(which) = self.application_task(surface)
                {
                    self.the_panel_closes_and_the_band_lets_go(surface);
                    self.inspect_application_task(which);
                }
                true
            }
            ThePress::Dismissed => {
                if menu.thread.is_some()
                    && let crate::which_band::ABand::App(s) = &band
                {
                    self.the_panel_closes_and_the_band_lets_go(s);
                    return false;
                }
                self.the_menu_was_dismissed_on_the_band(&band, ByWhat::ThePointer);
                true
            }
            ThePress::OnWindowActions => transient,
        }
    }

    /// The open panel of this band, an application's or alo's, laid out
    /// exactly as the frame draws it, with the band it hangs from.
    #[must_use]
    pub(crate) fn the_open_panel_of(
        &self,
        band: &crate::which_band::ABand,
    ) -> Option<(crate::window_edge::WindowEdge, WindowMenu)> {
        match band {
            crate::which_band::ABand::App(surface) => self.the_open_panel(surface),
            crate::which_band::ABand::Alos(which) => {
                let (edge, menu) = self.alos_band_and_its_panel(*which)?;
                Some((edge, menu?))
            }
        }
    }

    /// The open panel of this window, laid out exactly as the frame draws it,
    /// with the band it hangs from.
    #[must_use]
    pub fn the_open_panel(
        &self,
        surface: &WlSurface,
    ) -> Option<(crate::window_edge::WindowEdge, WindowMenu)> {
        let scale = self.the_scale_an_edge_is_measured_at();
        let room = self.the_room_an_edge_is_clamped_in();
        let edge = crate::window_edge::edge_of(
            self.the_window_a_band_hangs_from(surface, scale),
            self.who_draws_the_header_of(surface),
            true,
            room,
        );
        let menu = self.menu_for_application(surface, &edge, room)?;
        Some((edge, menu))
    }

    /// Use the same geometry for pointer dispatch and painting.
    pub(crate) fn menu_for_application(
        &self,
        surface: &WlSurface,
        edge: &crate::window_edge::WindowEdge,
        room: smithay::utils::Size<i32, Logical>,
    ) -> Option<WindowMenu> {
        let how = self.how_this_window_is(surface);
        if how.alo_may_help
            && !how.full_screen
            && (self.whose_bands_panel_is_open().is_none()
                || self.whose_window_field_has_the_keyboard().as_ref() == Some(surface))
            && let Some(mut menu) = self.side_menu(surface, edge, room)
        {
            if let Some(opened) = &self.alo_in_a_window.review
                && let Some(review) = self.review_here(surface, &menu)
                && &review == opened
            {
                menu.review = Some(review);
                menu.rows.clear();
            }
            return Some(menu);
        }
        if how.alo_may_help
            && !how.full_screen
            && let Some(mut field) = WindowMenu::composer(edge, room)
            && self.whose_window_field_has_the_keyboard().as_ref() == Some(surface)
        {
            if let Some(opened) = &self.alo_in_a_window.review
                && let Some(review) = self.review_here(surface, &field)
                && &review == opened
            {
                field.panel = review.panel;
                field.review = Some(review);
                field.rows.clear();
                return Some(field);
            }
            if let Some(task) = self
                .application_task(surface)
                .and_then(|which| self.tasks().the(which))
                && let Some(last) = task.conversation().each().last()
                && matches!(
                    last.who(),
                    alo_tasks::conversation::WhoSaidIt::Alo
                        | alo_tasks::conversation::WhoSaidIt::AloAsking
                )
                && let Some(row) = field.rows.first_mut()
                && let Some(visible) = edge
                    .client
                    .intersection(smithay::utils::Rectangle::from_size(room))
                && field.panel.loc.y + 90 <= visible.loc.y + visible.size.h
            {
                field.context = Some(
                    last.said()
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .chars()
                        .take(256)
                        .collect(),
                );
                field.panel.size.h += 36;
                row.row.loc.y += 36;
            }
            return Some(field);
        }
        the_menu_of(edge, how, room)
    }

    /// Whether this window is maximised or full screen now, which decides the
    /// words its panel reads.
    #[must_use]
    pub(crate) fn how_this_window_is(&self, surface: &WlSurface) -> HowTheWindowIs {
        let mode = self.surfaces.requested_window_mode(surface);
        HowTheWindowIs {
            on_canvas: true,
            // **A window on a half reads Restore too**: a share cannot be
            // dragged, so Restore is how it goes back to the size and place
            // it had.
            maximised: matches!(
                mode,
                crate::window_mode::Mode::Maximized | crate::window_mode::Mode::InAShare(_)
            ),
            full_screen: mode == crate::window_mode::Mode::FillingTheScreen,
            // **Help with this window is there only while alo may be asked**,
            // and never while AI is set to *Not at all*.
            alo_may_help: self.alo_in_a_window.may_be_asked(),
            full_screen_is_not_offered: false,
        }
    }

    /// Do what a choice in the panel says, to this window.
    ///
    /// **A refusal changes nothing and is counted, never swallowed**: the
    /// window-mode refusals are the same the chords meet, and a window that
    /// is busy being dragged is left as it is.
    pub(crate) fn carry_out_the_row(&mut self, surface: &WlSurface, does: WhatARowDoes) {
        let done = match does {
            WhatARowDoes::Maximise => self.set_window_maximized(surface, true).is_ok(),
            WhatARowDoes::Restore => self.set_window_maximized(surface, false).is_ok(),
            WhatARowDoes::FitAll => self.show_all_on_the_canvas().is_some(),
            WhatARowDoes::Left | WhatARowDoes::Right | WhatARowDoes::Tile(_) => does
                .the_side()
                .is_some_and(|side| self.put_this_window_on(surface, side).is_ok()),
            WhatARowDoes::FullScreen => self.set_window_full_screen(surface, true).is_ok(),
            WhatARowDoes::ExitFullScreen => self.set_window_full_screen(surface, false).is_ok(),
            WhatARowDoes::HelpWithThisWindow => self.help_with_this_window(surface),
        };
        if !done {
            self.a_window_panel_choice_was_refused();
        }
    }
}

impl crate::Server {
    /// A choice from a window panel, or a double-click on a band, that the
    /// window refused: counted.
    pub(crate) fn a_window_panel_choice_was_refused(&mut self) {
        self.window_panel_refusals = self.window_panel_refusals.saturating_add(1);
    }

    /// How many such choices were refused, since this seat stood up.
    #[must_use]
    pub fn how_many_window_panel_choices_were_refused(&self) -> usize {
        self.window_panel_refusals
    }
}

#[cfg(test)]
#[path = "a_press_in_the_menu_tests.rs"]
mod tests;
