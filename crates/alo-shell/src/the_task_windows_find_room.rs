//! **A task window opened into a full view finds room** as every other window
//! the person opens does: the nearest empty space on the Place, covering
//! nothing, with the view gliding there — or jumping, with less motion asked
//! for.
//!
//! The owner's *"Yes, the same"* of 2026-11-07, asked whether alo's own windows
//! glide too (`crate::room_in_a_full_view`). A task window is placed by
//! `crate::the_tasks_a_person_opened::TheTasks`, which holds no view of the
//! other windows; this hands it them, and the person's choice, and moves the
//! view where it says. A task window opens only for something the person asked
//! for, so this asks every time.
//!
//! **In the room the Dock and the put-aside panel leave**, as every other window
//! alo places is (`crate::alos_own_windows_open_above_the_dock`, the amendments
//! of 2026-11-12 and 2026-11-13). Until 2026-11-20 a task window was the one
//! window still placed against the whole view: on the owner's screenshot of
//! that day its reply field lay under the Dock.

use smithay::utils::{Logical, Rectangle, Size};

/// Reserve the same space on opening and on return to a task.
pub(crate) fn room_for_task(
    height: i32,
    minimum: i32,
    scale: crate::display_scale::DisplayScale,
) -> i32 {
    let suggestion = scale.px(crate::where_the_bars_matches_rise::THE_ASK_ROW_IS_TALL
        + 2 * alo_dock::measures::GAP
        + 2 * alo_dock::measures::BESIDE_THE_DOCK);
    if height - suggestion >= minimum {
        height - suggestion
    } else {
        height
    }
}

impl crate::Server {
    /// Place every task window that has nowhere to be, finding room where the
    /// view is full. Answers how many were placed.
    pub(crate) fn the_task_windows_find_room(
        &mut self,
        view: Rectangle<i32, Logical>,
        reading: alo_strings::Direction,
        display_scale: u16,
    ) -> usize {
        // **The room, not the view**: down to the Dock's top and clear of the
        // panel's column, where they were last drawn — the one room every
        // window alo places is sized and placed in.
        let mut view = self.the_room_an_alo_window_opens_in(view);
        // Keep the dock's single Ask suggestion clear of the reply and Stop.
        // On small displays the task's minimum usable size takes precedence.
        let scale = crate::display_scale::DisplayScale::of_per_cent(display_scale);
        let strip = crate::a_window_and_its_strip::ItsStrip::at(u32::from(display_scale));
        let minimum = strip
            .round_a_size((0, scale.px(alo_tasks::layout::the_least_height())).into())
            .h;
        view.size.h = room_for_task(view.size.h, minimum, scale);
        // **Each with the title strip above it**, at this display's scale
        // (`crate::a_window_and_its_strip`), so a task window opened beneath
        // another does not cover the other's strip.
        let others = strip.round_each(&self.the_windows_on_this_place());
        let reach = self.as_far_as_show_all_reaches().and_then(|reach| {
            Some(Size::<i32, Logical>::from((
                i32::try_from(reach.width()).ok()?,
                i32::try_from(reach.height()).ok()?,
            )))
        });
        let full = crate::where_a_task_window_opens::WhenTheViewIsFull {
            others: &others,
            glides: self.when_there_is_no_room.glides(),
            reach,
        };
        let (placed, goes_to) = self
            .tasks_mut()
            .put_whatever_has_nowhere_to_be_finding_room(view, reading, &[], display_scale, &full);
        if let Some(to) = goes_to.and_then(|to| alo_canvas::At::checked(to.x, to.y)) {
            let _moving = self.the_view_glides_to(to, std::time::Instant::now());
        }
        placed
    }
}

#[cfg(test)]
#[path = "the_task_windows_find_room_tests.rs"]
mod tests;
