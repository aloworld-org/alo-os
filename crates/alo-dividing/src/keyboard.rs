//! Dividing the screen from the keyboard: the focused share, with the next
//! window.
//!
//! **The chord is `alo-shortcuts`' value, never this crate's.** A person already
//! has two shortcuts that say what a keyboard split is for —
//! `alo_shortcuts::Action::SnapLeft`, *Put the window on the left half*, and
//! `SnapRight` — and whatever chords they bound those to are the ones that
//! divide. [`side_bound_to`] asks their shortcuts what a pressed chord does and
//! answers with a side only when it is one of those two, so a person who moved
//! *left half* to another chord moved the split with it, and one who cleared it
//! has no keyboard split at all.
//!
//! **Why those two and not a new action.** This crate's plan reads
//! `alo-shortcuts` and never edits it, and those two actions already mean what a
//! keyboard split does: the focused window goes to that half. What v0.5 adds is
//! what happens to the other half — it is given to the next window rather than
//! left showing whatever was behind — and that is this crate's decision, not a
//! second binding.
//!
//! # What *the focused share, with the next window* means
//!
//! - **Nothing divided yet:** the focused window and the next one take the two
//!   halves of the display.
//! - **The focused window has a share:** that share is halved, the focused
//!   window on the side pressed and the next window on the other — which is how
//!   a half becomes two quarters from the keyboard.
//! - **The next window already has a share elsewhere:** it leaves that share to
//!   its neighbour first, so pressing the chord twice evens a pair out rather
//!   than putting one window in two places.
//! - **The focused window is floating over a divided display:** refused with
//!   [`Refused::NotDivided`], which says to drag it to an edge — dividing
//!   somebody's existing arrangement because a floating window had focus would
//!   rearrange windows they were not looking at.

use alo_shortcuts::{Action, Chord, Shortcuts};

use crate::division::Division;
use crate::node::Node;
use crate::refusing::Refused;
use crate::side::{Axis, Side};
use crate::window::Window;

/// The side of its share a keyboard split puts the focused window on, when
/// `action` is a keyboard split.
#[must_use]
pub const fn side_for(action: Action) -> Option<Side> {
    match action {
        Action::SnapLeft => Some(Side::Left),
        Action::SnapRight => Some(Side::Right),
        Action::TheAgent
        | Action::Launcher
        | Action::Settings
        | Action::SeeWhatAloDid
        | Action::CloseWindow
        // Showing a window's options divides nothing: it opens a list beside
        // that window, and what the person then chooses from it may divide.
        | Action::WindowOptions
        | Action::MinimiseWindow
        | Action::MaximiseWindow
        | Action::FillTheScreen
        | Action::NextWindow
        | Action::PreviousWindow
        | Action::NextApplication
        | Action::PreviousApplication
        // The canvas's own three. A division is a split of one display's room
        // between windows; zooming the surface they sit on and fitting all of
        // them on the screen change what is seen rather than how the room is
        // shared, so none of them is a keyboard split. Written out rather than
        // caught by a wildcard, because the next action added should make this
        // file refuse to compile until somebody has decided which it is.
        | Action::ZoomTheCanvasIn
        | Action::ZoomTheCanvasOut
        | Action::ShowAllOnTheCanvas
        // Returning the canvas to 100 % is the same kind of thing as zooming
        // it: what is seen changes, and no display's room is shared out.
        | Action::ReturnTheCanvasToLifeSize
        | Action::FitTheWindowInFront
        | Action::CanvasOverview
        | Action::CanvasWorkspace
        | Action::CanvasFocus
        // Moving a window to another Place is not a division of this screen: it
        // changes which surface the window is on, not which part of a screen it
        // occupies. `alo-dividing`'s four Places are halves and quarters of one
        // display, and the canvas's Place is the fifth meaning of that word.
        | Action::MoveTheWindowToTheNextPlace
        // And putting a Place back as it was is not a division either, for the
        // reason the canvas's own three give: it changes where the windows on
        // one surface are, not how a display's room is shared between them. It
        // can move several windows at once, which is the closest any of these
        // comes to a split and is still not one — a division decides shares,
        // this restores positions.
        //
        // This arm is what the comment above asked for: the file refused to
        // compile when the action was added, and somebody decided.
        | Action::GoBackOnThisPlace
        | Action::GoForwardOnThisPlace
        // And moving the keyboard between the parts of the screen is not a
        // division for the plainest reason of all: **it moves nothing.** A
        // division decides how a display's room is shared between windows;
        // these two decide where a person's keyboard is, and a window that
        // loses focus keeps every pixel it had.
        //
        // The file refused to compile again when they were added, which is the
        // second time that comment has earned itself.
        | Action::TheNextArea
        | Action::ThePreviousArea
        // And opening a terminal is not a division: it asks for an application
        // to start, and a window that does not exist yet has no share of
        // anything. Where it lands once it has a surface is `alo-dividing`'s
        // ordinary business for a new window, reached the way every other new
        // window reaches it rather than from here.
        //
        // The file refused to compile a third time, which is the third time
        // that comment has earned itself.
        | Action::Terminal
        // Asking why a command is waiting divides nothing: it puts one line of
        // alo's into a terminal's own transcript, inside a window that is
        // already wherever the person left it.
        | Action::WhyIsItWaiting => None,
    }
}

/// Whether this chord, pressed on this person's shortcuts, is a keyboard split
/// — and the side it puts the focused window on.
#[must_use]
pub fn side_bound_to(shortcuts: &Shortcuts, chord: Chord) -> Option<Side> {
    shortcuts.action_for(chord).and_then(side_for)
}

impl Division {
    /// Divide the focused window's share with the next window, the focused one
    /// on `side`.
    ///
    /// `next` is the window the shell would move to next, or `None` when no
    /// other window is open.
    ///
    /// # Errors
    /// - [`Refused::NothingToShareWith`] when there is no next window, or it is
    ///   the focused one;
    /// - [`Refused::NotDivided`] when the display is divided and the focused
    ///   window is not part of it;
    /// - [`Refused::TooNarrow`] or [`Refused::TooShort`] when either window
    ///   would be squeezed below its minimum.
    pub fn divide_with_next(
        &mut self,
        focused: Window,
        next: Option<Window>,
        side: Side,
    ) -> Result<(), Refused> {
        let next = next
            .filter(|next| next.id() != focused.id())
            .ok_or(Refused::NothingToShareWith)?;
        let tree = match self.tree() {
            None => {
                let whole = Node::Share(focused);
                for axis in [Axis::SideBySide, Axis::OneAboveTheOther] {
                    whole.fits(axis, self.display().size().along(axis))?;
                }
                whole
            }
            Some(tree) if tree.holds(focused.id()) => self
                .without(next.id())
                .ok_or(Refused::NotDivided(focused.id()))?,
            Some(_) => return Err(Refused::NotDivided(focused.id())),
        };
        let divided = Self::halved(tree, self.display(), focused.id(), next, side.opposite())?;
        self.replace(divided);
        Ok(())
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use crate::testing::{any, area, at_least, display, divided_in_halves};
    use crate::window::WindowId;

    /// Only the two halves are keyboard splits; nothing else a shortcut does
    /// divides the screen.
    #[test]
    fn only_the_two_halves_are_keyboard_splits() {
        for action in Action::ALL {
            let expected = match action {
                Action::SnapLeft => Some(Side::Left),
                Action::SnapRight => Some(Side::Right),
                _ => None,
            };
            assert_eq!(side_for(*action), expected, "{action:?}");
        }
    }

    /// With nothing divided, the focused window and the next take the halves;
    /// pressed again on a half, the half becomes two.
    #[test]
    fn a_keyboard_split_divides_the_focused_share_with_the_next_window() {
        let mut division = Division::of(display());
        division
            .divide_with_next(any(1), Some(any(2)), Side::Right)
            .unwrap();
        assert_eq!(
            division.share_of(WindowId::from_compositor(1)),
            Some(area(960, 0, 960, 1080))
        );
        assert_eq!(
            division.share_of(WindowId::from_compositor(2)),
            Some(area(0, 0, 960, 1080))
        );

        division
            .divide_with_next(any(1), Some(any(3)), Side::Left)
            .unwrap();
        assert_eq!(
            division.share_of(WindowId::from_compositor(1)),
            Some(area(960, 0, 480, 1080))
        );
        assert_eq!(
            division.share_of(WindowId::from_compositor(3)),
            Some(area(1440, 0, 480, 1080))
        );

        // The next window already divided elsewhere leaves that share first.
        division
            .divide_with_next(any(1), Some(any(2)), Side::Left)
            .unwrap();
        assert_eq!(division.shares().len(), 3);
        assert_eq!(
            division.share_of(WindowId::from_compositor(1)),
            Some(area(0, 0, 480, 1080))
        );
        assert_eq!(
            division.share_of(WindowId::from_compositor(2)),
            Some(area(480, 0, 480, 1080))
        );
        assert_eq!(
            division.share_of(WindowId::from_compositor(3)),
            Some(area(960, 0, 960, 1080))
        );
    }

    /// Every keyboard split that cannot divide says why, and nothing moves.
    #[test]
    fn a_keyboard_split_that_cannot_divide_says_why() {
        let mut division = divided_in_halves(1, 2);
        let before = division.shares();
        assert_eq!(
            division.divide_with_next(any(1), None, Side::Left),
            Err(Refused::NothingToShareWith)
        );
        assert_eq!(
            division.divide_with_next(any(1), Some(any(1)), Side::Left),
            Err(Refused::NothingToShareWith)
        );
        assert_eq!(
            division.divide_with_next(any(7), Some(any(2)), Side::Left),
            Err(Refused::NotDivided(WindowId::from_compositor(7)))
        );
        assert_eq!(
            division.divide_with_next(any(1), Some(at_least(3, 481, 1)), Side::Left),
            Err(Refused::TooNarrow(WindowId::from_compositor(3)))
        );
        assert_eq!(division.shares(), before);

        let mut empty = Division::of(display());
        assert_eq!(
            empty.divide_with_next(at_least(1, 2000, 1), Some(any(2)), Side::Left),
            Err(Refused::TooNarrow(WindowId::from_compositor(1)))
        );
        assert!(empty.is_empty());
    }
}
