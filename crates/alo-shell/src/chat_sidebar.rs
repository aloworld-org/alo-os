//! Open conversations on the current Place. Window numbers stay stable, and
//! the drawer never persists or replays conversation content.
use crate::desktop_look::DesktopLook;
use crate::display_scale::DisplayScale;
use crate::painted::Inked;
use crate::task_text::{AStyle, OpenChats};
use crate::the_tasks_a_person_opened::WhichTask;
use smithay::utils::{Physical, Point, Rectangle};

#[path = "chat_actions.rs"]
mod actions;
use actions::{ITEM, MENU_TOP, Mode};
pub(crate) use actions::{Tools, short_title};

/// Preferred reserved width. In narrow windows the drawer replaces the chat.
const WIDTH: u32 = 216;
/// First chat starts under the heading.
const TOP: u32 = 72;
/// One title and its status.
const STEP: u32 = 64;

/// Current navigation, separate from the task list and its identifiers.
#[derive(Debug, Default)]
pub(crate) struct Navigation {
    /// Custom names and organisation last for the lifetime of the task.
    pub(crate) meta: std::collections::BTreeMap<usize, actions::Meta>,
    /// Current drawer interaction.
    mode: Mode,
    /// Show archived chats only.
    archive: bool,
    /// Last primary title press for double-click rename.
    last: Option<(WhichTask, u32)>,
    /// The window displaying the list.
    pub(crate) open: Option<WhichTask>,
    /// First row, in newest-first order.
    pub(crate) offset: usize,
    /// Selection brought forward without moving tasks in memory.
    pub(crate) raised: Option<WhichTask>,
}

impl Navigation {
    /// Release references when a window leaves the canvas.
    pub(crate) fn forget(&mut self, which: WhichTask) {
        if self.open == Some(which) || self.mode.target() == Some(which) {
            self.mode = Mode::List;
            self.last = None;
        }
        if self.open == Some(which) {
            self.open = None;
        }
        if self.raised == Some(which) {
            self.raised = None;
        }
    }
}

/// Keep the main window usable at its minimum width.
pub(crate) const fn reserved(width: u32) -> u32 {
    if width >= alo_tasks::layout::the_least_width() + WIDTH {
        WIDTH
    } else {
        0
    }
}

/// Fully visible rows only, shared by drawing, scrolling and selection.
fn capacity(height: u32) -> usize {
    usize::try_from(height.saturating_sub(TOP + 16) / STEP).unwrap_or_default()
}

/// The local point under the pointer, after canvas and display scaling.
struct Hit {
    /// Owner of the sidebar.
    owner: WhichTask,
    /// Position relative to the window in logical pixels.
    x: u32,
    /// Distance from the top of the window.
    y: u32,
    /// Right edge of the visible list.
    edge: u32,
    /// How many chats fit.
    count: usize,
    /// A compact list replaces the conversation until selection.
    compact: bool,
}

impl crate::Server {
    /// The compact list hides all conversation actions, including approvals.
    pub(crate) fn compact_list_visible(&self, which: WhichTask) -> bool {
        self.tasks().chats.open == Some(which)
            && self
                .the_task_windows_on_the_plane()
                .into_iter()
                .any(|(id, at)| {
                    id == which
                        && reserved(
                            DisplayScale::of_per_cent(self.the_scale_edges_are_measured_at)
                                .logical(at.size.w),
                        ) == 0
                })
    }

    /// Convert with the same camera as the rest of the window controls.
    fn chat_hit(&self, point: Point<i32, Physical>) -> Option<Hit> {
        let owner = self.the_task_window_under(point)?;
        let window = self
            .the_task_windows_on_the_plane()
            .into_iter()
            .find(|(id, _)| *id == owner)?
            .1;
        let local = self.the_plane_point_under(point) - window.loc;
        let scale = DisplayScale::of_per_cent(self.the_scale_edges_are_measured_at);
        Some(Hit {
            owner,
            x: scale.logical(local.x),
            y: scale.logical(local.y),
            edge: if reserved(scale.logical(window.size.w)) == 0 {
                scale.logical(window.size.w).saturating_sub(10)
            } else {
                WIDTH
            },
            count: capacity(scale.logical(window.size.h)),
            compact: reserved(scale.logical(window.size.w)) == 0,
        })
    }

    /// The drawing takes these same placed tasks, newest first.
    fn chat_ids(&self) -> Vec<WhichTask> {
        let nav = &self.tasks().chats;
        let mut ids: Vec<_> = self
            .tasks()
            .each_open_window_on(self.the_place_now())
            .into_iter()
            .rev()
            .map(|(id, _)| id)
            .filter(|id| {
                self.tasks().the(*id).is_some_and(|t| {
                    nav.visible(
                        id.at(),
                        t.conversation().the_request().map_or("", |r| r.said()),
                    )
                })
            })
            .collect();
        ids.sort_by_key(|id| !nav.pinned(id.at()));
        ids
    }

    /// The row at the current scroll offset.
    fn chat_at(&self, hit: &Hit) -> Option<WhichTask> {
        let row = usize::try_from(hit.y.checked_sub(TOP)? / STEP).ok()?;
        if row >= hit.count {
            return None;
        }
        let ids = self.chat_ids();
        let start = self
            .tasks()
            .chats
            .offset
            .min(ids.len().saturating_sub(hit.count));
        ids.get(start + row).copied()
    }

    /// Hover exposes the row's action button without a permanent column.
    pub(crate) fn hovered_chat(&self) -> Option<usize> {
        let owner = self.tasks().chats.open?;
        let p = self.where_the_pointer_is_in_logical_pixels()?;
        let hit = self.chat_hit((p.x, p.y).into())?;
        if hit.owner != owner || hit.x >= hit.edge {
            return None;
        }
        Some(self.chat_at(&hit)?.at())
    }

    /// Primary press without multi-click timing in layout tests.
    #[cfg(test)]
    pub(crate) fn chat_panel_press(&mut self, point: Point<i32, Physical>) -> bool {
        self.chat_click(point, 0x110, 0)
    }

    /// Sidebar controls consume their own press, including compact overlays.
    pub(crate) fn chat_click(
        &mut self,
        point: Point<i32, Physical>,
        button: u32,
        time: u32,
    ) -> bool {
        let Some(hit) = self.chat_hit(point) else {
            return false;
        };
        let nav = &self.tasks().chats;
        let expanded = nav.open == Some(hit.owner);
        let header = (14..62).contains(&hit.y) && (12..WIDTH).contains(&hit.x);
        let inside = expanded && (hit.x < WIDTH || (hit.compact && hit.y >= TOP));
        if !inside && !header {
            if expanded && nav.mode != Mode::List {
                self.tasks_mut().chats.mode = Mode::List;
                return true;
            }
            return false;
        }
        let primary = button == 0x110;
        let mut target = hit.owner;
        if header && primary {
            let nav = &mut self.tasks_mut().chats;
            let searching = matches!(nav.mode, Mode::Search(_));
            nav.mode = Mode::List;
            nav.last = None;
            nav.offset = 0;
            if !expanded || hit.x < 62 {
                nav.open = (!expanded).then_some(hit.owner);
                nav.archive = false;
            } else if hit.x >= 130 && !searching {
                nav.archive = !nav.archive;
            } else if !searching {
                nav.mode = Mode::Search(String::new());
            }
        } else if inside {
            if matches!(nav.mode, Mode::Menu(_) | Mode::Confirm(_) | Mode::Busy(_)) {
                if primary && hit.x >= 18 && hit.x < hit.edge.saturating_sub(8) {
                    self.chat_option(hit.y);
                }
                return true;
            }
            if matches!(nav.mode, Mode::Rename(..)) {
                self.tasks_mut().chats.mode = Mode::List;
                return true;
            }
            if let Some(id) = self.chat_at(&hit) {
                let double = primary
                    && time != 0
                    && nav
                        .last
                        .is_some_and(|(prev, then)| prev == id && time.wrapping_sub(then) < 400);
                if button == 0x111 || (primary && hit.x >= hit.edge.saturating_sub(46)) || double {
                    let nav = &mut self.tasks_mut().chats;
                    nav.mode = Mode::Menu(id);
                    nav.last = None;
                    if double {
                        self.chat_option(MENU_TOP);
                    }
                } else if primary {
                    target = id;
                    let nav = &mut self.tasks_mut().chats;
                    nav.last = Some((id, time));
                    nav.mode = Mode::List;
                    nav.open = (!hit.compact).then_some(target);
                }
            }
        }
        self.tasks_mut().chats.raised = Some(target);
        self.the_composer.it_gave_the_keyboard_up();
        self.this_task_took_the_keyboard(target);
        self.the_view_goes_to_this_task(target);
        true
    }

    /// A wheel inside the list moves only the list.
    pub(crate) fn chat_panel_scroll(
        &mut self,
        point: Point<i32, Physical>,
        back: i32,
    ) -> Option<bool> {
        self.tasks().chats.open?;
        let hit = self.chat_hit(point)?;
        if self.tasks().chats.open != Some(hit.owner)
            || (hit.x >= WIDTH && !(hit.compact && hit.y >= TOP))
        {
            return None;
        }
        if self.tasks().chats.mode.target().is_some() {
            return Some(false);
        }
        let last = self.chat_ids().len().saturating_sub(hit.count);
        let nav = &mut self.tasks_mut().chats;
        let old = nav.offset.min(last);
        nav.offset = match back.cmp(&0) {
            std::cmp::Ordering::Less => old.saturating_add(1).min(last),
            std::cmp::Ordering::Greater => old.saturating_sub(1),
            std::cmp::Ordering::Equal => old,
        };
        Some(old != nav.offset)
    }
}

/// Draw the title control and optional list above the window contents.
pub(crate) fn draw(
    list: &OpenChats,
    at: Rectangle<i32, Physical>,
    look: DesktopLook,
    scale: DisplayScale,
    fonts: &mut cosmic_text::FontSystem,
    ink: &mut Vec<Inked>,
) {
    let Ok(p) = crate::task_look::TaskPalette::of(look) else {
        return;
    };
    let px = |n| scale.px(n);
    let origin = |x, y| (at.loc.x + px(x), at.loc.y + px(y));
    let height = scale.logical(at.size.h);
    let width = scale.logical(at.size.w);
    let compact = reserved(width) == 0;
    let edge = if compact { width - 10 } else { WIDTH };
    let bg = if list.rows.is_some() && !compact {
        p.cool
    } else {
        p.surface
    };
    let panel = |x, y, w, h, colour, outside, radius| {
        let (w, h) = (px(w), px(h));
        let mut pixels = vec![colour; usize::try_from(w * h).unwrap_or_default()];
        let r = px(radius).min(w / 2).min(h / 2);
        if r > 0 {
            for (i, row) in pixels
                .chunks_exact_mut(usize::try_from(w).unwrap_or(1))
                .enumerate()
            {
                let v = i32::try_from(i).unwrap_or_default();
                let dy = r - v.min(h - 1 - v);
                if dy <= 0 {
                    continue;
                }
                for (j, pixel) in row.iter_mut().enumerate() {
                    let u = i32::try_from(j).unwrap_or_default();
                    let dx = (r - u.min(w - 1 - u)).max(0);
                    if dx * dx + dy * dy > r * r {
                        *pixel = outside;
                    }
                }
            }
        }
        Inked {
            area: alo_drawing::area::Area::new(origin(x, y).into(), (w, h).into()),
            pixels,
        }
    };
    if list.rows.is_some() {
        if compact {
            ink.retain(|line| line.area.loc.y < at.loc.y + px(TOP));
            ink.push(panel(
                10,
                TOP,
                edge - 10,
                height.saturating_sub(TOP + 10),
                p.cool,
                p.surface,
                14,
            ));
        } else {
            ink.push(panel(
                10,
                10,
                WIDTH - 10,
                height.saturating_sub(20),
                bg,
                p.surface,
                14,
            ));
        }
    }
    let size = px(22);
    ink.push(Inked {
        area: alo_drawing::area::Area::new(origin(30, 28).into(), (size, size).into()),
        pixels: crate::dock_history_mark::the_history_mark(size, bg, p.ink),
    });
    let Some(rows) = &list.rows else {
        return;
    };
    let measure = look.measure().on(scale);
    let mut label = |text: &str, style: AStyle, x, y, room, ground, colour| {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let fitted = crate::window_edge_title::fitted_as(
            fonts,
            &text,
            px(room) - 2,
            style.metrics(measure),
            &style.attrs(),
        );
        let shaped = crate::task_text::shaped(
            fonts,
            crate::task_text::ToWrite {
                words: &fitted.shown,
                style,
                ground,
                ink: colour,
                marks: &[],
            },
            px(room),
            measure,
        );
        let (x, y) = origin(x, y);
        shaped.placed(x, y, y + px(30))
    };
    let tools = &list.tools;
    if compact {
        ink.push(panel(59, 15, WIDTH - 59, 48, bg, bg, 0));
    }
    if let Mode::Search(query) = &tools.mode {
        let text = if query.is_empty() {
            format!("{}… │", tools.search)
        } else {
            format!("{query}│")
        };
        ink.extend(label(&text, AStyle::SmallLabel, 63, 29, 143, bg, p.ink));
    } else {
        ink.extend(label(
            &tools.search,
            AStyle::SmallLabel,
            64,
            29,
            63,
            bg,
            p.ink,
        ));
        ink.extend(label(
            &tools.toggle,
            AStyle::SmallLabel,
            133,
            29,
            78,
            bg,
            p.ink_quiet,
        ));
    }
    if !tools.options.is_empty() {
        if let Some(id) = tools.mode.target()
            && let Some((_, title, _)) = rows.iter().find(|row| row.0 == id.at())
        {
            ink.extend(label(
                title,
                AStyle::Label,
                30,
                TOP + 12,
                edge - 52,
                p.cool,
                p.ink,
            ));
        }
        let size = u32::try_from(tools.options.len()).unwrap_or_default() * ITEM;
        ink.push(panel(18, MENU_TOP, edge - 26, size, p.surface, p.cool, 12));
        for (i, text) in tools.options.iter().enumerate() {
            let y = MENU_TOP + ITEM * u32::try_from(i).unwrap_or_default();
            if i > 0 {
                ink.push(panel(30, y, edge - 52, 1, p.cool, p.surface, 0));
            }
            ink.extend(label(
                text,
                AStyle::SmallLabel,
                30,
                y + 12,
                edge - 48,
                p.surface,
                p.ink,
            ));
        }
        return;
    }
    if rows.is_empty() {
        ink.extend(label(
            &tools.empty,
            AStyle::SmallLabel,
            30,
            TOP + 16,
            edge - 52,
            p.cool,
            p.ink_quiet,
        ));
    }
    let count = capacity(height);
    // Leaving filtered search can move the edited row out of view.
    let mut start = list.offset.min(rows.len().saturating_sub(count));
    if let Mode::Rename(id, ..) = &tools.mode
        && let Some(index) = rows.iter().position(|row| row.0 == id.at())
    {
        start = start.min(index).max((index + 1).saturating_sub(count));
    }
    for (i, (id, title, status)) in rows.iter().skip(start).take(count).enumerate() {
        let y = TOP + u32::try_from(i).unwrap_or_default() * STEP + 2;
        let selected = *id == list.current;
        let ground = if selected { p.surface } else { p.cool };
        if selected {
            ink.push(panel(18, y, edge - 26, STEP - 4, ground, p.cool, 10));
            ink.push(panel(22, y + 16, 3, STEP - 36, p.ink, ground, 0));
        }
        let hover = tools.hover == Some(*id);
        let room = if hover { edge - 84 } else { edge - 52 };
        if let Mode::Rename(target, value, selected_all) = &tools.mode
            && target.at() == *id
        {
            let text = format!("{value}│");
            let (fill, fg) = if *selected_all {
                (p.ink, p.surface)
            } else {
                (p.surface, p.ink)
            };
            ink.push(panel(29, y + 4, edge - 45, 29, fill, ground, 6));
            ink.extend(label(&text, AStyle::Label, 34, y + 7, edge - 56, fill, fg));
            ink.extend(label(
                &tools.edit,
                AStyle::SmallLabel,
                32,
                y + 35,
                edge - 52,
                ground,
                p.ink_quiet,
            ));
            continue;
        }
        ink.extend(label(title, AStyle::Label, 32, y + 8, room, ground, p.ink));
        let state = if tools.pins.contains(id) {
            format!("{} · {status}", tools.pinned)
        } else {
            status.clone()
        };
        ink.extend(label(
            &state,
            AStyle::SmallLabel,
            32,
            y + 35,
            room,
            ground,
            p.ink_quiet,
        ));
        if hover {
            for dx in [38, 32, 26] {
                ink.push(panel(edge - dx, y + 28, 4, 4, p.ink, ground, 2));
            }
        }
    }
}
