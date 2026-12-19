//! A window offered to the waving hand enters the ordinary window field.
//! This shares its AI-off, cancellation, and explicit send checks.
use crate::{Server, where_the_dock_is::TheDocksPlaces};
use smithay::utils::{Physical, Rectangle};
use std::time::Instant;

/// Both drawing and hit testing use the final icon square of the composer.
pub(crate) fn target(dock: &TheDocksPlaces) -> Option<Rectangle<i32, Physical>> {
    let mut at =
        crate::dock_raster::where_this_slot_is(dock, &alo_dock::places::WhatIsHere::TheComposer)?;
    if dock.layout.edge().runs_across() {
        at.loc.x += at.size.w - at.size.h - dock.scale.px(6);
        at.size.w = at.size.h;
    }
    Some(at)
}

impl Server {
    /// The drag ends on the icon, never on a stale guessed screen coordinate.
    fn on_the_wave(&self) -> bool {
        self.where_the_pointer_is_in_pixels().is_some_and(|point| {
            self.dock_as_drawn
                .values()
                .filter_map(target)
                .any(|at| at.contains(point))
        })
    }

    /// A finite greeting. Leaving and re-entering starts a new one.
    pub(crate) fn wave_at(&mut self, now: Instant) -> u8 {
        if self.motion_is_reduced || !self.on_the_wave() {
            self.wave_started = None;
            return 0;
        }
        let elapsed = now.saturating_duration_since(*self.wave_started.get_or_insert(now));
        match elapsed.as_millis() / 110 {
            1 | 3 | 5 | 7 => 1,
            2 | 6 => 2,
            _ => 0,
        }
    }

    /// No client-provided strings enter the composer. Only Enter in the
    /// window's field can offer its title and application to the agent.
    pub(crate) fn offer_drag_to_alo(&mut self, button: u32) -> bool {
        let Some(moving) = self.surfaces.window_move.as_ref() else {
            return false;
        };
        let Some(origin) = moving.offered_origin(button) else {
            return false;
        };
        let root = moving.root().clone();
        if self.a_drag_is_choosing_a_place()
            || !self.on_the_wave()
            || !self.help_with_this_window(&root)
        {
            return false;
        }
        crate::window_placement::set(&root, Some(origin));
        self.the_composer.it_gave_the_keyboard_up();
        true
    }
}

/// Convert the composed dock (including application artwork) to luminance.
/// Work on premultiplied components and leave coverage and geometry intact.
impl crate::dock_raster::DockPicture {
    /// Desaturate each visible layer without changing its opacity.
    pub(crate) fn monochrome(&mut self) {
        let grey = |[r, g, b]: [u8; 3]| {
            let value = (54 * u32::from(r) + 183 * u32::from(g) + 19 * u32::from(b) + 128) / 256;
            [u8::try_from(value).unwrap_or(u8::MAX); 3]
        };
        for layer in self.surface.iter_mut().chain(&mut self.panels) {
            for [r, g, b, _] in layer.pixels.as_chunks_mut::<4>().0 {
                [*r, *g, *b] = grey([*r, *g, *b]);
            }
        }
        for item in &mut self.inked {
            for pixel in &mut item.pixels {
                *pixel = grey(*pixel);
            }
        }
        for item in &mut self.solids {
            item.colour = grey(item.colour);
        }
    }
}
