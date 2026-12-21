//! The task windows this person has open, and the request that opens one.
//!
//! *Each new task gets its own window; follow-ups stay in that window* — the
//! owner, 2026-10-12. So there are two roads and they are different: a request
//! from the composer **opens** a task, and a reply **continues** one.
//!
//! # Why the shell holds them and does not run them
//!
//! A task is work the agent is doing. This crate shows and never measures —
//! `crates/alo-shell/tests/settings_source.rs` refuses a shipped file here that
//! even names where settings are kept, and the same rule puts inference
//! somewhere else entirely. So what is here is **which tasks exist and which
//! window is which**, and what answers them is `alo-asking`, reached by the
//! binary.
//!
//! # A request opens a window even before anything answers
//!
//! The window appears with the person's own words in it and an empty activity,
//! and that is deliberate: a request that produced nothing until a model
//! replied would leave somebody looking at a Dock, wondering whether their
//! keypress registered. **The first thing a task window shows is proof that the
//! machine heard them.**

use alo_strings::Direction;
use alo_tasks::ATask;
use smithay::utils::{Logical, Physical, Point, Rectangle};

/// Which task a person is looking at or talking to.
///
/// **An index into the list rather than a borrow**, because the `Server` hands
/// out `&mut` to its own fields all over this crate and a task identified by a
/// reference could not be held across one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WhichTask(usize);

impl WhichTask {
    /// Its place in the list, for a caller that has to index.
    #[must_use]
    pub const fn at(self) -> usize {
        self.0
    }

    /// A task by its place, for a test that needs one without a list.
    #[cfg(test)]
    pub(crate) const fn numbered_for_a_test(at: usize) -> Self {
        Self(at)
    }

    /// The task at this place.
    ///
    /// **Only a test makes one of these**, which is why it is `cfg(test)`:
    /// every real one comes back from [`TheTasks::and_now_this_one`], so a task
    /// that is named has been opened. A caller that could mint one could name a
    /// task that does not exist — and `TheTasks::the_mut` would answer `None`,
    /// which is safe but is a question nothing should be able to ask.
    #[cfg(test)]
    #[must_use]
    pub(crate) const fn numbered(at: usize) -> Self {
        Self(at)
    }
}

/// Every task window this person has open, oldest first.
#[derive(Debug, Default)]
pub struct TheTasks {
    /// The tasks, in the order they were opened.
    ///
    /// **Never reordered.** A list that moved the busy one to the top would
    /// move the window a person was reaching for, which is the instability the
    /// Dock's own ordering rule exists to prevent and is worse here: these are
    /// windows, and a window that moves under a hand is one somebody closes by
    /// accident.
    open: Vec<ATask>,
    /// Where each task's window is, in the same order.
    ///
    /// **Placed once and then kept**, which is the design's own requirement:
    /// *apply default placement once; later redraws or remapping must not
    /// unexpectedly reposition it.* A position recomputed each frame is a
    /// window that jumps when somebody else's opens.
    ///
    /// [`ItsWindow::NowhereYet`] until something places it. A task exists the
    /// moment somebody asks, and the frame that places it is the next one — so
    /// *asked for and not yet anywhere* is a real state rather than a gap.
    ///
    /// **A parallel list, and held to it by `debug_assert` at every door that
    /// changes either.** Two vectors that must stay the same length is a shape
    /// worth distrusting; it is this way because `ATask` is `alo-tasks`' and a
    /// window's position is the shell's, and putting a screen rectangle inside
    /// the model would be the shell's state kept in the wrong crate.
    placed: Vec<ItsWindow>,
    /// The Place a window placed now goes on: the one the person is looking
    /// at, told by the frame before it places anything. [`None`] is the first
    /// Place, which is the one every session starts on.
    opening_on: Option<alo_canvas::Place>,
}

/// Where one task's window is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItsWindow {
    /// Asked for, and not yet placed.
    NowhereYet,
    /// The app header owns this live task until the person opens details.
    InApplication,
    /// **On the canvas, here, on this Place** — since ADR 0145. The rectangle
    /// is in the plane's units, which are the display's pixels at 100 % with
    /// the canvas unmoved; `crate::task_windows_on_the_plane` puts it on a
    /// screen through the camera.
    At(Rectangle<i32, Physical>, alo_canvas::Place),
    /// **Put aside in the right-hand panel, still running** — where it was,
    /// and the Place it was asked on, kept so it comes back to exactly there.
    /// Not on the screen and not pressable; the panel holds its card
    /// (`crate::a_task_in_the_panel`).
    PutAside(Rectangle<i32, Physical>, alo_canvas::Place),
    /// The person closed it.
    ///
    /// **Its place in the list is kept**, and that is the point of this state
    /// rather than removing the task. A [`WhichTask`] is a place in the list,
    /// and an answer still on its way from the agent carries one — so a list
    /// that closed up the gap would hand the next task's answer to the task
    /// after it. A closed window is never placed, drawn or pressed again.
    Closed,
}

impl ItsWindow {
    /// Where it is on the plane, if anywhere.
    const fn on_the_screen(self) -> Option<Rectangle<i32, Physical>> {
        match self {
            Self::At(at, _) => Some(at),
            Self::InApplication | Self::NowhereYet | Self::PutAside(..) | Self::Closed => None,
        }
    }

    /// Where it is on the plane, if it is on this Place.
    fn on(self, place: alo_canvas::Place) -> Option<Rectangle<i32, Physical>> {
        match self {
            Self::At(at, its) if its == place => Some(at),
            _ => None,
        }
    }
}

impl TheTasks {
    /// Nobody has asked for anything.
    #[must_use]
    pub fn none_yet() -> Self {
        Self::default()
    }

    /// Take a task somebody built for a request.
    ///
    /// **Built elsewhere and handed over**, because making one needs an
    /// `alo_models::InferenceSource` — which model answers here — and that is a
    /// reading of this person's settings. `crates/alo-shell` shows and never
    /// measures, and its own manifest says `alo-models` is *never a dependency
    /// of the shipped surface, which only draws*. So the binary that read the
    /// setting makes the task and this holds it.
    pub fn and_now_this_one(&mut self, task: ATask) -> WhichTask {
        self.open.push(task);
        self.placed.push(ItsWindow::NowhereYet);
        debug_assert_eq!(self.open.len(), self.placed.len());
        WhichTask(self.open.len() - 1)
    }

    /// Register the task without scheduling a workspace window.
    pub(crate) fn in_application(&mut self, task: ATask) -> WhichTask {
        let which = self.and_now_this_one(task);
        if let Some(slot) = self.placed.last_mut() {
            *slot = ItsWindow::InApplication;
        }
        which
    }

    /// The conversation is live, with no keyboard or canvas slot of its own.
    pub(crate) fn is_in_application(&self, which: WhichTask) -> bool {
        matches!(self.placed.get(which.at()), Some(ItsWindow::InApplication))
    }

    /// Reuse normal placement for the existing conversation, exactly once.
    pub(crate) fn reveal_application_task(&mut self, which: WhichTask) -> bool {
        let Some(slot @ ItsWindow::InApplication) = self.placed.get_mut(which.at()) else {
            return false;
        };
        *slot = ItsWindow::NowhereYet;
        true
    }

    /// Where each task's window is, in the order the tasks opened, and
    /// [`None`] for one not yet placed or closed.
    #[must_use]
    pub fn where_each_went(&self) -> Vec<Option<Rectangle<i32, Physical>>> {
        self.placed
            .iter()
            .map(|window| window.on_the_screen())
            .collect()
    }

    /// The person closed this task's window. Answers whether one was open to
    /// close.
    ///
    /// **Bookkeeping only**: whether a window *may* close is
    /// `crate::closing_a_task_window`'s question, and this is the step after
    /// it has been answered.
    pub(crate) fn closed(&mut self, which: WhichTask) -> bool {
        match self.placed.get_mut(which.at()) {
            Some(window) if *window != ItsWindow::Closed => {
                *window = ItsWindow::Closed;
                true
            }
            _ => false,
        }
    }

    /// **This task's window went into the right-hand panel**, still running.
    /// Answers the Place it was on, which is where it comes back to, or
    /// [`None`] when it was not on the screen to put aside — not yet placed,
    /// already aside, or closed.
    ///
    /// **Bookkeeping only**: nothing here touches the task's work, which is
    /// what makes *minimising keeps it running* true rather than hoped.
    pub(crate) fn put_aside(&mut self, which: WhichTask) -> Option<alo_canvas::Place> {
        let window = self.placed.get_mut(which.at())?;
        let ItsWindow::At(at, place) = *window else {
            return None;
        };
        *window = ItsWindow::PutAside(at, place);
        Some(place)
    }

    /// **This task's window comes back from the panel**, exactly where it was
    /// on the Place it was asked on. Answers whether it was aside to bring
    /// back.
    pub(crate) fn brought_back(&mut self, which: WhichTask) -> bool {
        let Some(window) = self.placed.get_mut(which.at()) else {
            return false;
        };
        let ItsWindow::PutAside(at, place) = *window else {
            return false;
        };
        *window = ItsWindow::At(at, place);
        true
    }

    /// **This task's window is put here on the plane**, on the Place it is
    /// on — what the window panel's Left, Maximise, Right and Restore do to it
    /// (`crate::alos_window_placed`). Answers whether it was on the screen to
    /// move; a window aside, closed or not yet placed is left as it is.
    pub(crate) fn the_window_is_now(
        &mut self,
        which: WhichTask,
        window: Rectangle<i32, Physical>,
    ) -> bool {
        let Some(its) = self.placed.get_mut(which.at()) else {
            return false;
        };
        let ItsWindow::At(_, place) = *its else {
            return false;
        };
        *its = ItsWindow::At(window, place);
        true
    }

    /// Whether this task's window is in the right-hand panel.
    #[must_use]
    pub fn is_put_aside(&self, which: WhichTask) -> bool {
        matches!(self.placed.get(which.at()), Some(ItsWindow::PutAside(..)))
    }

    /// Every window on the screen and the task it is, oldest first — the
    /// order they are drawn in, so the last is in front.
    #[must_use]
    pub fn each_open_window(&self) -> Vec<(WhichTask, Rectangle<i32, Physical>)> {
        self.placed
            .iter()
            .enumerate()
            .filter_map(|(at, window)| window.on_the_screen().map(|on| (WhichTask(at), on)))
            .collect()
    }

    /// The open window drawn in front of every other task window, if any is
    /// open: **the last opened**, because windows are drawn in the order they
    /// were opened and never reordered. One asked for and not yet placed counts,
    /// since the next frame places it and draws it last.
    #[must_use]
    pub fn the_one_in_front(&self) -> Option<WhichTask> {
        self.placed
            .iter()
            .rposition(|window| matches!(window, ItsWindow::NowhereYet | ItsWindow::At(..)))
            .map(WhichTask)
    }

    /// **The task the panel numbered `at`**, if there is one — the way back from
    /// `alo_put_aside::TaskNumber`, which is a [`WhichTask`]'s own number.
    ///
    /// Answers only for a task that was opened, so a number that names nothing
    /// names no task rather than minting one.
    #[must_use]
    pub fn the_task_numbered(&self, at: usize) -> Option<WhichTask> {
        (at < self.open.len()).then_some(WhichTask(at))
    }

    /// Whether this task's window is still open — placed or about to be.
    #[must_use]
    pub fn is_open(&self, which: WhichTask) -> bool {
        self.placed
            .get(which.at())
            .is_some_and(|window| *window != ItsWindow::Closed)
    }

    /// The task window under this point on the screen, if one is.
    ///
    /// **The last opened answers first**, because it is drawn last and so is
    /// in front: a press where two windows overlap belongs to the one a person
    /// can see. A window nothing has placed is not under anything.
    #[must_use]
    pub fn the_one_under(&self, point: Point<i32, Physical>) -> Option<WhichTask> {
        self.placed
            .iter()
            .enumerate()
            .rev()
            .find_map(|(at, placed)| {
                placed
                    .on_the_screen()
                    .filter(|window| window.contains(point))
                    .map(|_| WhichTask(at))
            })
    }

    /// Put the window of every task that has nowhere to be, on a display drawn
    /// at `display_scale` per cent — the same number
    /// [`crate::nested_desktop::DesktopFrame::display_scale`] carries — so a
    /// window opened on a dense screen asks for that screen's pixels.
    ///
    /// Answers how many were placed, so a caller can tell *nothing to do* from
    /// *a view too small to put one in* — both leave the list unchanged and
    /// only one of them is a machine working as intended.
    ///
    /// **Already-placed windows are not moved**, and are handed to the placer
    /// as the ones already open so a new window lands beside them rather than
    /// on them.
    pub fn put_whatever_has_nowhere_to_be(
        &mut self,
        view: Rectangle<i32, Logical>,
        reading: Direction,
        fixed: &[Rectangle<i32, Logical>],
        display_scale: u16,
    ) -> usize {
        let full = crate::where_a_task_window_opens::WhenTheViewIsFull {
            others: &[],
            glides: false,
            reach: None,
        };
        self.put_whatever_has_nowhere_to_be_finding_room(view, reading, fixed, display_scale, &full)
            .0
    }

    /// The same, and with no room in view and *Glide to empty space* kept,
    /// each window goes to the nearest empty space beside every window in
    /// `full.others` as well (`crate::the_task_windows_find_room`). Answers how
    /// many were placed and, where one went out of view, where the view must go
    /// to show the last of them.
    pub(crate) fn put_whatever_has_nowhere_to_be_finding_room(
        &mut self,
        view: Rectangle<i32, Logical>,
        reading: Direction,
        fixed: &[Rectangle<i32, Logical>],
        display_scale: u16,
        full: &crate::where_a_task_window_opens::WhenTheViewIsFull<'_>,
    ) -> (usize, Option<smithay::utils::Point<i32, Logical>>) {
        let mut the_view_goes_to = None;
        let scale = crate::display_scale::DisplayScale::of_per_cent(display_scale);
        debug_assert_eq!(self.open.len(), self.placed.len());
        let mut placed = 0;
        // **Beside the windows on the Place it opens on**, and no other.
        let on = self.opening_on.unwrap_or(alo_canvas::Place::FIRST);
        for which in 0..self.placed.len() {
            // **Only a window nothing has placed**: one on the screen stays
            // where it is, and a closed one is never put back.
            if self.placed.get(which) != Some(&ItsWindow::NowhereYet) {
                continue;
            }
            // **Front-to-back: the newest first.** That makes the most recently
            // placed window the active one for the next placement, which is
            // what *beside the active window* means when alo is the one
            // opening them.
            let already: Vec<Rectangle<i32, Logical>> = self
                .placed
                .iter()
                .rev()
                .filter_map(|window| window.on(on))
                .map(|at| {
                    Rectangle::new((at.loc.x, at.loc.y).into(), (at.size.w, at.size.h).into())
                })
                .collect();
            let Some(mut at) = crate::where_a_task_window_opens::where_one_more_goes(
                view, &already, reading, fixed, scale,
            ) else {
                // A view too small for the window at all. Nothing is placed and
                // nothing is invented: the next frame on a larger display will
                // place it.
                continue;
            };
            if let Some(found) = crate::where_a_task_window_opens::room_for_one_more(
                at, view, &already, full, reading, scale,
            ) {
                at.loc = found.window;
                the_view_goes_to = found.the_view_moves(view.loc).then_some(found.view);
            }
            if let Some(slot) = self.placed.get_mut(which) {
                *slot = ItsWindow::At(
                    crate::where_a_task_window_opens::as_a_frame_draws_it(at),
                    on,
                );
                placed += 1;
            }
        }
        (placed, the_view_goes_to)
    }

    /// The Place a window placed from now on goes on — the one the person is
    /// looking at (ADR 0145).
    pub(crate) fn new_windows_open_on(&mut self, place: alo_canvas::Place) {
        self.opening_on = Some(place);
    }

    /// Every window on this Place and the task it is, oldest first, on the
    /// plane.
    #[must_use]
    pub(crate) fn each_open_window_on(
        &self,
        place: alo_canvas::Place,
    ) -> Vec<(WhichTask, Rectangle<i32, Physical>)> {
        self.placed
            .iter()
            .enumerate()
            .filter_map(|(at, window)| window.on(place).map(|on| (WhichTask(at), on)))
            .collect()
    }

    /// Where each task's window is on this Place, in the order the tasks
    /// opened, and [`None`] for one not placed, closed, or on another Place —
    /// which is a window this frame does not draw.
    #[must_use]
    pub(crate) fn where_each_went_on(
        &self,
        place: alo_canvas::Place,
    ) -> Vec<Option<Rectangle<i32, Physical>>> {
        self.placed.iter().map(|window| window.on(place)).collect()
    }

    /// Which Place this task's window is on, once it is placed.
    #[must_use]
    pub(crate) fn the_place_of(&self, which: WhichTask) -> Option<alo_canvas::Place> {
        match self.placed.get(which.at()) {
            Some(ItsWindow::At(_, place) | ItsWindow::PutAside(_, place)) => Some(*place),
            _ => None,
        }
    }

    /// One task, to read.
    #[must_use]
    pub fn the(&self, which: WhichTask) -> Option<&ATask> {
        self.open.get(which.at())
    }

    /// One task, to change.
    pub fn the_mut(&mut self, which: WhichTask) -> Option<&mut ATask> {
        self.open.get_mut(which.at())
    }

    /// The task at this place in the list, to change, for a frame handing back
    /// what it measured about the window it drew there.
    ///
    /// **A place, not a [`WhichTask`]**, because the frame read it off the list
    /// it was given; a place nothing is at answers `None`.
    pub(crate) fn at_its_place(&mut self, place: usize) -> Option<&mut ATask> {
        self.open.get_mut(place)
    }

    /// Every task, oldest first — **closed ones included**, because a task's
    /// place in this list is how it is named; [`Self::is_open`] says which.
    #[must_use]
    pub fn each(&self) -> &[ATask] {
        &self.open
    }

    /// How many windows are open: every task the person has not closed.
    #[must_use]
    pub fn how_many(&self) -> usize {
        self.placed
            .iter()
            .filter(|window| **window != ItsWindow::Closed)
            .count()
    }

    /// Which tasks are waiting for the person to answer something.
    ///
    /// **The question a person asks of a screenful of windows.** Answered here
    /// rather than by each surface, so the panel, the Dock and the window list
    /// cannot come to disagree about which task needs somebody.
    pub fn waiting_for_the_person(&self) -> impl Iterator<Item = WhichTask> {
        self.open
            .iter()
            .enumerate()
            .filter(|(_, task)| task.is_waiting_for_the_person())
            .map(|(at, _)| WhichTask(at))
            .filter(|which| self.is_open(*which))
    }
}

impl crate::Server {
    /// A person asked alo for something in the composer.
    ///
    /// **Records the asking and opens nothing**, which is the same shape as
    /// `Server::asked_to_start` and for the same reason: making a task needs to
    /// know which model answers here, and that is a reading of this person's
    /// settings rather than anything this crate may do. The binary drains this,
    /// builds the task, and hands it back through
    /// [`TheTasks::and_now_this_one`].
    ///
    /// Answers whether anything was asked. **An empty composer asks nothing**:
    /// a person who presses Enter on a blank field has not asked for anything,
    /// and a window with no request in it is one they have to close.
    pub fn a_person_asked_alo(&mut self, request: &str) -> bool {
        let request = request.trim();
        if request.is_empty() {
            return false;
        }
        self.asked_alo.push(request.to_owned());
        true
    }

    /// Take the requests waiting to become tasks.
    ///
    /// **Taken rather than read**, so one Enter opens one window however many
    /// frames pass before the binary asks — the capability model's *one
    /// approval causes exactly one execution*, applied to the one keypress that
    /// starts everything.
    pub fn take_what_was_asked_of_alo(&mut self) -> Vec<String> {
        std::mem::take(&mut self.asked_alo)
    }

    /// The tasks this person has open.
    #[must_use]
    pub const fn tasks(&self) -> &TheTasks {
        &self.the_tasks
    }

    /// The tasks, to be changed.
    pub const fn tasks_mut(&mut self) -> &mut TheTasks {
        &mut self.the_tasks
    }
}

#[cfg(test)]
#[path = "the_tasks_a_person_opened_tests.rs"]
mod tests;
