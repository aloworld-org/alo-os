//! An attached application conversation. Only the client configures its content.
//! The shell owns the adjacent column and uses one geometry for paint and input.
use crate::window_menu::{MenuRow, WhatARowDoes, WindowMenu};
use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Rectangle, Size},
};

/// All measurements are in the same units as the decoration.
type Rect = Rectangle<i32, Logical>;
/// Below this width the compact field remains available.
const MIN: i32 = 268;
/// Preserve a usable client even at the widest divider position.
const CLIENT: i32 = 320;

/// The sole attached conversation. The task itself lives in TheTasks.
#[derive(Debug)]
pub(crate) struct Attachment {
    /// Never infer ownership from a title or app id.
    pub surface: WlSurface,
    /// Requested width including the divider.
    width: i32,
    /// Combined width when the divider was last grabbed.
    total: i32,
    /// Before and after our own configure, for conditional restoration.
    resize: Option<(i32, i32)>,
    /// Pointer button and fixed right edge during a drag.
    drag: Option<(u32, i32)>,
    /// Number of recent turns skipped when reading older messages.
    pub(crate) skip: usize,
}

/// Split a large window internally. Grow small windows into spare space first.
fn split(client: i32, available: i32) -> Option<(i32, i32)> {
    let floor = client.min(CLIENT);
    let total = if client >= 900 {
        client.min(available)
    } else {
        available.min(client.saturating_add(352))
    };
    let width = 352.min(total.saturating_sub(floor));
    (client > 0 && width >= MIN).then_some((total, width))
}

/// A bounded snapshot of the conversation for one frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Thread {
    /// Newest visible turn first. True marks the person's words.
    pub turns: Vec<(bool, String)>,
    /// Only expand an existing conversation.
    pub expandable: bool,
    /// The task's actual status.
    pub status: String,
    /// A decision is waiting on this window.
    pub review: bool,
}

impl WindowMenu {
    /// The two icon targets stay separate from the divider and composer.
    pub(crate) fn side_icon(&self, expand: bool) -> Rect {
        let p = self.panel;
        Rect::new(
            (
                p.loc.x + p.size.w - if expand { 88 } else { 46 },
                p.loc.y + 4,
            )
                .into(),
            (40, 40).into(),
        )
    }
    /// Build the panel against the committed right edge, never over the client.
    fn attached(
        client: Rect,
        width: i32,
        room: Size<i32, Logical>,
        thread: Thread,
    ) -> Option<Self> {
        let panel = Rect::new(
            (client.loc.x + client.size.w - width, client.loc.y).into(),
            (width, client.size.h).into(),
        )
        .intersection(Rect::from_size(room))?;
        let (x, y, w, h) = (panel.loc.x, panel.loc.y, panel.size.w, panel.size.h);
        if w < MIN || h < 180 {
            return None;
        }
        Some(Self {
            panel,
            thread: Some(thread),
            context: None,
            review: None,
            heading: panel.loc,
            divider: Rect::new((x, y).into(), (1, h).into()),
            before_alo: None,
            rows: vec![MenuRow {
                does: WhatARowDoes::HelpWithThisWindow,
                row: Rect::new((x + 14, y + h - 62).into(), (w - 28, 46).into()),
            }],
        })
    }
}

impl crate::Server {
    /// Does this exact surface own the panel?
    pub(crate) fn attached_to(&self, s: &WlSurface) -> bool {
        self.alo_in_a_window
            .side
            .as_ref()
            .is_some_and(|p| p.surface == *s)
    }
    /// Follow the actual client. An ignored configure never covers its contents.
    pub(crate) fn side_width(&self, s: &WlSurface, client: Rect, room: Size<i32, Logical>) -> i32 {
        let Some(p) = self
            .alo_in_a_window
            .side
            .as_ref()
            .filter(|p| p.surface == *s)
        else {
            return 0;
        };
        if client.size.w <= 0 || self.how_this_window_is(s).full_screen || client.size.h < 180 {
            return 0;
        }
        let width = p.width.min(
            room.w
                .saturating_sub(client.loc.x)
                .saturating_sub(client.size.w),
        );
        if width < MIN { 0 } else { width }
    }
    /// Request a new client width in Wayland units without changing its mode.
    fn configure_side(&self, s: &WlSurface, width: i32) {
        if let Some(role) = self.surfaces.mapped_toplevel(s) {
            let mut size = crate::where_a_window_is(s).size;
            size.w = width;
            role.with_pending_state(|state| state.size = Some(size));
            role.send_configure();
        }
    }
    /// Retire the column, leaving external resizes alone.
    pub(crate) fn collapse_side(&mut self) {
        if let Some(p) = self.alo_in_a_window.side.take() {
            self.the_panel_closes_and_the_band_lets_go(&p.surface);
            self.alo_in_a_window.review = None;
            if let Some((before, after)) = p.resize
                && self.surfaces.mapped_toplevel(&p.surface).is_some()
                && [before, after].contains(&crate::where_a_window_is(&p.surface).size.w)
                && !self.how_this_window_is(&p.surface).full_screen
            {
                self.configure_side(&p.surface, before);
            }
        }
    }
    /// Reserve a column, keeping a narrow application at its own width.
    pub(crate) fn attach_side(&mut self, s: &WlSurface) {
        if self.attached_to(s) {
            return;
        }
        self.collapse_side();
        let scale = self.the_scale_an_edge_is_measured_at();
        let client = self.the_window_a_band_hangs_from(s, scale);
        let room = self.the_room_an_edge_is_clamped_in();
        if client.size.w <= 0 || self.how_this_window_is(s).full_screen || client.size.h < 180 {
            return;
        }
        let Some((total, width)) = split(client.size.w, room.w.saturating_sub(client.loc.x)) else {
            return;
        };
        self.alo_in_a_window.side = Some(Attachment {
            surface: s.clone(),
            width,
            total,
            resize: None,
            drag: None,
            skip: 0,
        });
        self.reflow_side(width);
    }
    /// The divider holds the outer right edge fixed.
    fn reflow_side(&mut self, width: i32) {
        let scale = self.the_display_scale_edges_are_measured_at();
        let Some(p) = &mut self.alo_in_a_window.side else {
            return;
        };
        p.width = width.clamp(MIN, (p.total - CLIENT).clamp(MIN, 520));
        let s = p.surface.clone();
        let before = crate::where_a_window_is(&s).size.w;
        let after = (p.total - p.width) * i32::try_from(scale).unwrap_or(100) / 100;
        if after > 0 && after != before {
            p.resize = Some((p.resize.map_or(before, |r| r.0), after));
            self.configure_side(&s, after);
        }
    }
    /// Show the same task after Send and while typing in the application.
    pub(crate) fn side_menu(
        &self,
        s: &WlSurface,
        edge: &crate::window_edge::WindowEdge,
        room: Size<i32, Logical>,
    ) -> Option<WindowMenu> {
        let p = self
            .alo_in_a_window
            .side
            .as_ref()
            .filter(|p| p.surface == *s)?;
        let task = self.application_task(s).and_then(|id| self.tasks().the(id));
        let mut thread = Thread {
            turns: Vec::new(),
            expandable: task.is_some(),
            status: String::new(),
            review: false,
        };
        if let Some(task) = task {
            thread.status = task.its_status().word().says().to_owned();
            thread.review = task.permissions().asking().is_some()
                || self
                    .alo_in_a_window
                    .copy
                    .as_ref()
                    .is_some_and(|c| Some(c.which) == self.application_task(s));
            thread.turns = task
                .conversation()
                .each()
                .iter()
                .rev()
                .skip(p.skip)
                .take(16)
                .map(|t| {
                    (
                        *t.who() == alo_tasks::conversation::WhoSaidIt::ThePerson,
                        t.said().chars().take(2048).collect(),
                    )
                })
                .collect();
        }
        let client = crate::an_edge_in_its_displays_units::a_window_in_the_edges_units(
            self.where_a_window_is_drawn(s),
            self.the_scale_an_edge_is_measured_at(),
        );
        let visible = edge.client.size.w - client.size.w;
        if visible < MIN || visible > p.width {
            return None;
        }
        WindowMenu::attached(edge.client, visible, room, thread)
    }
}
impl crate::Server {
    /// Toggle from either mascot. Clicking the input itself only focuses it.
    pub(crate) fn toggle_side(&mut self, s: &WlSurface) -> bool {
        if self.attached_to(s) {
            self.collapse_side();
            true
        } else if self.help_with_this_window(s) {
            // A compact composer has no Review button of its own.
            if self
                .the_open_panel(s)
                .is_none_or(|(_, m)| m.thread.is_none())
                && let Some(here) = self.alo_in_this_window(s)
                && here.how == crate::alo_in_a_window::HowAloIsHere::WaitingForThePerson
            {
                self.review_or_inspect(s, here.which);
            }
            true
        } else {
            false
        }
    }

    /// The side column also receives input when the client has keyboard focus.
    fn side_under_pointer(
        &self,
    ) -> Option<(WlSurface, WindowMenu, smithay::utils::Point<i32, Logical>)> {
        let surface = &self.alo_in_a_window.side.as_ref()?.surface;
        if self.alo_in_a_window.review.is_some()
            || self.whose_bands_panel_is_open().is_some()
                && self.whose_window_field_has_the_keyboard().as_ref() != Some(surface)
        {
            return None;
        }
        let at = crate::an_edge_in_its_displays_units::a_point_in_the_edges_units(
            self.where_the_pointer_is_in_logical_pixels()?,
            self.the_scale_an_edge_is_measured_at(),
        );
        let (_, menu) = self.the_open_panel(surface)?;
        menu.thread.as_ref()?;
        menu.panel.contains(at).then(|| (surface.clone(), menu, at))
    }

    /// Act only on the visible thread, never the task in another window.
    pub(crate) fn press_side(&mut self, button: u32) -> bool {
        let Some((s, menu, at)) = self.side_under_pointer() else {
            return false;
        };
        let Some(thread) = menu.thread.as_ref() else {
            return false;
        };
        if button != 0x110 {
            return true;
        }
        if at.x < menu.panel.loc.x + 7 {
            let client = crate::an_edge_in_its_displays_units::a_window_in_the_edges_units(
                self.where_a_window_is_drawn(&s),
                self.the_scale_an_edge_is_measured_at(),
            );
            if let Some(p) = &mut self.alo_in_a_window.side {
                p.total = client.size.w + menu.panel.size.w;
                p.drag = Some((button, menu.panel.loc.x + menu.panel.size.w));
            }
        } else if menu.side_icon(false).contains(at) {
            self.collapse_side();
        } else if menu.side_icon(true).contains(at) && thread.expandable {
            if let Some(id) = self.application_task(&s) {
                self.collapse_side();
                self.inspect_application_task(id);
            }
        } else if thread.review
            && at.y >= menu.panel.loc.y + menu.panel.size.h - 106
            && at.y < menu.panel.loc.y + menu.panel.size.h - 64
        {
            if let Some(id) = self.application_task(&s) {
                self.review_or_inspect(&s, id);
            }
        } else if let Some(row) = menu.what_is_under(at) {
            self.help_with_this_window(&s);
            if crate::window_field_paint::send_target(row.row).contains(at) {
                let _ = self.a_key_reached_the_window_field(
                    crate::the_window_panels_field::AFieldKey::Send,
                );
            }
        }
        true
    }

    /// Drag only the attached divider.
    pub(crate) fn side_motion(&mut self, at: smithay::utils::Point<f64, Logical>) -> bool {
        let Some((_, right)) = self.alo_in_a_window.side.as_ref().and_then(|p| p.drag) else {
            return false;
        };
        let at = crate::an_edge_in_its_displays_units::a_point_in_the_edges_units(
            at.to_i32_round(),
            self.the_scale_an_edge_is_measured_at(),
        );
        self.reflow_side(right.saturating_sub(at.x));
        true
    }
    /// Release the pointer grab even outside the window.
    pub(crate) fn release_side(&mut self, button: u32) -> bool {
        if let Some(p) = &mut self.alo_in_a_window.side
            && p.drag.is_some_and(|(b, _)| b == button)
        {
            p.drag = None;
            return true;
        }
        false
    }
    /// Browse older turns without scrolling the document.
    pub(crate) fn scroll_side(&mut self, lines: i32) -> bool {
        let Some((s, _, _)) = self.side_under_pointer() else {
            return false;
        };
        let count = self
            .application_task(&s)
            .and_then(|id| self.tasks().the(id))
            .map_or(0, |t| t.conversation().each().len());
        if let Some(p) = &mut self.alo_in_a_window.side {
            if lines > 0 {
                p.skip = (p.skip + 1).min(count.saturating_sub(1));
            } else if lines < 0 {
                p.skip = p.skip.saturating_sub(1);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A calculator keeps its client. A large editor shares its original footprint.
    #[test]
    fn small_clients_grow_and_wide_clients_reflow() {
        assert_eq!(split(360, 1100), Some((712, 352)));
        assert_eq!(split(1080, 1100), Some((1080, 352)));
        assert_eq!(split(380, 600), Some((600, 280)));
        assert_eq!(split(380, 540), None);
        assert_eq!(split(0, 1200), None);
    }

    /// Short approvals stay in the side column, including on small clients.
    #[test]
    fn approval_replaces_the_composer_without_touching_the_document() -> Result<(), &'static str> {
        let client = Rect::new((30, 60).into(), (360, 185).into());
        let outer = Rect::new(client.loc, (360 + MIN, 185).into());
        let menu = WindowMenu::attached(
            outer,
            MIN,
            (800, 600).into(),
            Thread {
                turns: vec![],
                expandable: true,
                status: String::new(),
                review: true,
            },
        )
        .ok_or("missing column")?;
        let card = menu.review_area();
        assert!(menu.panel.contains_rect(card));
        assert!(card.contains_rect(menu.rows.first().ok_or("missing composer")?.row));
        assert!(card.intersection(client).is_none());
        assert!(card.intersection(menu.side_icon(false)).is_none());
        Ok(())
    }

    /// Keep buttons and composer within the attached area even after clipping.
    #[test]
    fn side_targets_and_ink_stay_inside_at_every_scale() -> Result<(), &'static str> {
        let mut fonts = cosmic_text::FontSystem::new();
        fonts
            .db_mut()
            .load_font_data(alo_drawing::fonts::MANROPE.to_vec());
        let thread = Thread {
            status: "Complete".to_owned(),
            expandable: true,
            review: false,
            turns: vec![
                (
                    false,
                    "I shortened the invitation and kept the time and agenda.".into(),
                ),
                (true, "Make it shorter.".into()),
                (false, "I added the invitation to your document.".into()),
                (
                    true,
                    "Draft an invitation for Friday’s launch meeting at 10 AM.".into(),
                ),
            ],
        };
        for scale in [100, 125, 200] {
            let menu = WindowMenu::attached(
                Rect::new((0, 0).into(), (352, 620).into()),
                352,
                (352, 620).into(),
                thread.clone(),
            )
            .ok_or("missing column")?;
            for target in [
                menu.side_icon(false),
                menu.side_icon(true),
                menu.rows.first().ok_or("missing field")?.row,
            ] {
                assert!(menu.panel.contains_rect(target));
            }
            let area = crate::window_menu_paint::in_pixels(menu.panel, scale);
            let bounds = crate::painted::drawn_at(area);
            let (layers, letters) = crate::window_menu_paint::the_panel_drawn(
                &menu,
                Default::default(),
                None,
                &mut fonts,
                scale,
                (area.size.w, area.size.h),
            );
            assert!(letters.len() >= 8);
            assert!(letters.iter().all(|l| bounds.contains_rect(l.area)));
            assert!(layers.iter().all(|l| bounds.contains_rect(l.area)));
        }
        Ok(())
    }
}
