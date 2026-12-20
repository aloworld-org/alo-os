//! The chords that move the camera, which is the canvas's keyboard route.
//!
//! `docs/autonomy/the-smallest-canvas-worth-showing.md` task 6 asks for one:
//! *zoom has a keyboard route*. The chords are
//! `docs/design/the-shortcuts-and-the-edges.md`'s — `⊞`+Plus, `⊞`+Minus,
//! `⊞`+0, and since 2026-11-01 `⊞`+1 to return to 100 % — and they are `alo_shortcuts::Action`s like any other, so a person can
//! move them in Settings and nothing here knows which keys they ended up on.
//!
//! # This layers the way `crate::window_command` does
//!
//! It intercepts the three actions that are the canvas's and delegates every
//! other chord onwards, which is exactly the shape `dispatch_window_command`
//! already has over `dispatch_window_shortcut`. A second entry point that callers
//! had to choose between would be a way of pressing a key that reached only half
//! the actions.
//!
//! # A keyboard has no pointer, so a keyboard zoom holds the middle
//!
//! `Camera::zoomed_to` is pointer-centred, and that is task 6's acceptance for
//! the wheel and the pinch. A chord has no pointer position to be centred on, and
//! using wherever the pointer happens to be resting would make a keyboard zoom
//! depend on something the person is not touching. So a chord holds the
//! **viewport's middle**, which is the point somebody looking at the screen is
//! looking at.
//!
//! # Nothing here is accelerated
//!
//! One press is one rung of `Zoom::STOPS`, however fast the presses arrive. The
//! plan says the same of panning, and the reason is the same: an acceleration
//! curve is a thing nobody can predict and everybody has to fight.

use std::time::SystemTime;

use alo_canvas::Zoom;
use alo_shortcuts::{Action, Chord, Shortcuts};

use crate::Server;

/// A canvas chord that could not do what it names.
#[derive(Debug, thiserror::Error)]
pub enum CanvasCommandError {
    /// No output, so there is no viewport to zoom about or fit into.
    #[error("there is no output to show a canvas on")]
    NoOutput,
    /// *Show all* with nothing open, or with frames spread further than this
    /// canvas can zoom out to hold.
    #[error("there is nothing this canvas can show all of")]
    NothingToShow,
    /// Any chord that is not the canvas's, answered by the layer below.
    #[error(transparent)]
    Window(#[from] crate::WindowCommandError),
}

impl CanvasCommandError {
    /// Forwarded from [`crate::WindowCommandError::the_action_with_no_road`].
    #[must_use]
    pub(crate) const fn the_action_with_no_road(&self) -> Option<Action> {
        match self {
            Self::Window(why) => why.the_action_with_no_road(),
            _ => None,
        }
    }
}

impl Server {
    /// Resolve one chord against the person's bindings, including the canvas's.
    ///
    /// The three canvas actions are answered here and every other chord is passed
    /// to [`Server::dispatch_window_command`], so this is the one entry point a
    /// caller needs. No binding returns `Ok(None)` without touching anything.
    ///
    /// **Zooming at either end of [`alo_canvas::Zoom::STOPS`] is not an error.**
    /// It leaves the camera where it is and answers with the action, because
    /// pressing *zoom in* while already as far in as the canvas goes is an
    /// ordinary thing to do and the screen already shows that there is nowhere
    /// further. A refusal there would make key repeat produce a stream of faults.
    ///
    /// # The moment is handed in rather than read here
    ///
    /// One action needs one — putting a Place back holds the state being left,
    /// and a held state is indexed by when it was held. Reading a clock here
    /// would make that action the one thing in this chain no test could choose
    /// the conditions of, and `crate::settings_command`'s dispatcher already
    /// takes a `now` for the same kind of reason. Production reads it once, in
    /// `crate::a_chord_reaches_its_action`, which is where *a chord happened*
    /// is the fact being recorded.
    ///
    /// # Errors
    /// [`CanvasCommandError`] where a canvas action cannot be carried out, and
    /// whatever the layer below refuses for every other chord.
    pub fn dispatch_canvas_command(
        &mut self,
        shortcuts: &Shortcuts,
        chord: Chord,
        now: SystemTime,
    ) -> Result<Option<Action>, CanvasCommandError> {
        let Some(action) = shortcuts.action_for(chord) else {
            return Ok(None);
        };
        match action {
            Action::ZoomTheCanvasIn | Action::ZoomTheCanvasOut => {
                let middle = self
                    .the_middle_of_the_viewport()
                    .ok_or(CanvasCommandError::NoOutput)?;
                let zoom = self.the_camera().zoom();
                let stepped = if action == Action::ZoomTheCanvasIn {
                    zoom.one_step_in()
                } else {
                    zoom.one_step_out()
                };
                if let Some(stepped) = stepped {
                    self.zoom_the_canvas(stepped, middle)
                        .ok_or(CanvasCommandError::NothingToShow)?;
                } else if action == Action::ZoomTheCanvasOut {
                    // **The step that had nowhere to go.** At the furthest out a
                    // Place goes, one more step out leaves the Place and shows
                    // every Place — `the-canvas-and-its-places.md` task 2, with
                    // no new binding, which is its constraint. A person who has
                    // nothing to step out to still presses a key that does
                    // nothing, which is what it did before and is not a fault.
                    self.step_out_into_the_world();
                }
                // Zooming *in* at the end of the ladder stays nothing happening:
                // there is no level below a Place, and `Show all` is the key for
                // fitting its frames.
            }
            Action::ShowAllOnTheCanvas => {
                self.show_all_on_the_canvas()
                    .ok_or(CanvasCommandError::NothingToShow)?;
            }
            Action::CanvasOverview | Action::CanvasWorkspace | Action::CanvasFocus => {
                let center = self
                    .the_middle_of_the_viewport()
                    .ok_or(CanvasCommandError::NoOutput)?;
                let level = match action {
                    Action::CanvasOverview => 350,
                    Action::CanvasFocus => 1750,
                    _ => 1000,
                };
                self.select_canvas_view(level, center, std::time::Instant::now());
            }
            Action::FitTheWindowInFront => {
                // **Nothing in front on the canvas is not a fault**, for the
                // reason zooming at the end of the ladder is not: pressing it
                // with nothing open, or with a task window in front, is an
                // ordinary thing to do, and the screen shows nothing moved.
                // No output is the one refusal, as for every zoom by key.
                if self.surfaces.popups.output_size.is_none() {
                    return Err(CanvasCommandError::NoOutput);
                }
                let _ = self.fit_the_window_in_front_in_view();
            }
            Action::ReturnTheCanvasToLifeSize => {
                // **Holding the middle of the screen**, as a zoom by key does
                // and for the same reason: a chord has no pointer, and the
                // middle is what somebody looking at the screen is looking at.
                //
                // Already at 100 % is not a fault, for the reason zooming in at
                // the end of the ladder is not: the screen already shows there
                // is nothing to do, and a refusal would make key repeat a stream
                // of faults.
                let middle = self
                    .the_middle_of_the_viewport()
                    .ok_or(CanvasCommandError::NoOutput)?;
                if self.the_camera().zoom() != Zoom::LIFE_SIZE {
                    self.zoom_the_canvas(Zoom::LIFE_SIZE, middle)
                        .ok_or(CanvasCommandError::NothingToShow)?;
                }
            }
            Action::MoveTheWindowToTheNextPlace => {
                // **The keyboard road of `the-canvas-and-its-places.md` task 3.**
                // No pointer, no World and no aim: a person who cannot drag a
                // frame out through the World sends it with a chord instead, and
                // the plan's own sentence is that *neither road is the only
                // road*.
                //
                // Nothing to move is not a fault. Pressing it with no window in
                // front is an ordinary thing to do, exactly as pressing *zoom in*
                // at the end of the ladder is — the screen already shows there is
                // nothing there.
                self.move_the_window_in_front_to_the_next_place();
            }
            Action::GoBackOnThisPlace => {
                // **The keyboard road of `the-canvas-and-its-places.md` task
                // 8**, and the only road it has until the `[v1.1]` time ribbon
                // exists to be dragged. See
                // `crate::canvas_a_place_remembers_time` for why a chord is
                // inside the scope gate and a strip is not.
                //
                // A Place with nothing held is not a fault, for the same reason
                // zooming in at the end of the ladder is not: pressing it on a
                // canvas nobody has rearranged twice is an ordinary thing to do
                // and the screen already shows that nothing moved.
                self.go_back_on_this_place(now);
            }
            Action::GoForwardOnThisPlace => {
                // **Redo, beside undo.** Nothing to step forward to is not a
                // fault either, for the same reason.
                self.go_forward_on_this_place();
            }
            _ => {
                return self
                    .dispatch_window_command(shortcuts, chord)
                    .map_err(Into::into);
            }
        }
        Ok(Some(action))
    }

    /// The middle of the viewport, in screen pixels.
    ///
    /// [`None`] with no output: there is no middle of nothing, and inventing one
    /// would zoom about a point that is not on any screen.
    pub(crate) fn the_middle_of_the_viewport(&self) -> Option<(i32, i32)> {
        let room = self.surfaces.popups.output_size?;
        Some((room.w / 2, room.h / 2))
    }
}
