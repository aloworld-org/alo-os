//! Open conversations on the current Place. Window numbers stay stable, and
//! the drawer never persists or replays conversation content.
use crate::desktop_look::DesktopLook;
use crate::display_scale::DisplayScale;
use crate::painted::Inked;
use crate::task_text::{AStyle, OpenChats};
use crate::the_tasks_a_person_opened::WhichTask;
use smithay::utils::{Physical, Point, Rectangle};

/// Preferred reserved width. In narrow windows the drawer replaces the chat.
const WIDTH: u32 = 216;
/// First chat starts under the heading.
const TOP: u32 = 72;
/// One title and its status.
const STEP: u32 = 64;

/// Current navigation, separate from the task list and its identifiers.
#[derive(Debug, Default)]
pub(crate) struct Navigation {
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
            count: capacity(scale.logical(window.size.h)),
            compact: reserved(scale.logical(window.size.w)) == 0,
        })
    }

    /// The drawing takes these same placed tasks, newest first.
    fn chat_ids(&self) -> Vec<WhichTask> {
        self.tasks()
            .each_open_window_on(self.the_place_now())
            .into_iter()
            .rev()
            .map(|(id, _)| id)
            .collect()
    }

    /// A press in the sidebar cannot activate a control underneath.
    pub(crate) fn chat_panel_press(&mut self, point: Point<i32, Physical>) -> bool {
        let Some(hit) = self.chat_hit(point) else {
            return false;
        };
        let expanded = self.tasks().chats.open == Some(hit.owner);
        let mut target = hit.owner;
        if (14..62).contains(&hit.y) && (12..WIDTH).contains(&hit.x) {
            let nav = &mut self.tasks_mut().chats;
            nav.open = (!expanded).then_some(hit.owner);
            nav.offset = 0;
        } else if expanded && (hit.x < WIDTH || (hit.compact && hit.y >= TOP)) {
            let ids = self.chat_ids();
            let start = self
                .tasks()
                .chats
                .offset
                .min(ids.len().saturating_sub(hit.count));
            if let Some(relative) = hit.y.checked_sub(TOP) {
                let row = usize::try_from(relative / STEP).unwrap_or(usize::MAX);
                if row < hit.count
                    && let Some(id) = ids.get(start + row)
                {
                    target = *id;
                    self.tasks_mut().chats.open = (!hit.compact).then_some(target);
                }
            }
        } else {
            return false;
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
    if !compact {
        ink.extend(label(&list.heading, AStyle::Label, 64, 28, 144, bg, p.ink));
    }
    let count = capacity(height);
    let start = list.offset.min(rows.len().saturating_sub(count));
    for (i, (id, title, status)) in rows.iter().skip(start).take(count).enumerate() {
        let y = TOP + u32::try_from(i).unwrap_or_default() * STEP + 2;
        let selected = *id == list.current;
        let ground = if selected { p.surface } else { p.cool };
        if selected {
            ink.push(panel(18, y, edge - 26, STEP - 4, ground, p.cool, 10));
            ink.push(panel(22, y + 16, 3, STEP - 36, p.ink, ground, 0));
        }
        ink.extend(label(
            title,
            AStyle::Label,
            32,
            y + 8,
            edge - 52,
            ground,
            p.ink,
        ));
        ink.extend(label(
            status,
            AStyle::SmallLabel,
            32,
            y + 35,
            edge - 52,
            ground,
            p.ink_quiet,
        ));
    }
}
