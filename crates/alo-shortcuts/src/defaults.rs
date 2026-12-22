//! What the shortcuts are before anybody changes them.
//!
//! **Conventional wherever being conventional costs nothing.** The machines
//! this replaces are Windows machines, and fifteen years of muscle memory put
//! maximise on `Super+Up`, the halves of the screen on `Super+Left` and
//! `Super+Right`, closing a window on `Alt+F4` and the next window on `Alt+Tab`.
//! Inventing better ones would be paying for a preference with everybody else's
//! first afternoon. Where there is no convention to follow — the agent, the
//! launcher — the two easiest chords go to the two things a person reaches for
//! most.
//!
//! **The defaults live in the code, not in the file a person's settings are
//! written to.** That is what makes them improvable: a release that changes one
//! reaches every machine that never touched it, and touches nothing on a machine
//! that did. The cost is the thing [`crate::clash`] exists for — a new default
//! can land on a chord somebody already moved something else onto — and that is
//! a report rather than a surprise.

use crate::action::Action;
use crate::chord::Chord;
use crate::clash::Clash;
use crate::key::Key;
use crate::modifier::{Modifier, Modifiers};

/// Super held, and nothing else.
const SUPER: Modifiers = Modifiers::just(Modifier::Super);
/// Super and Shift held.
const SUPER_SHIFT: Modifiers = SUPER.and(Modifier::Shift);
/// Alt held, and nothing else.
const ALT: Modifiers = Modifiers::just(Modifier::Alt);
/// Alt and Shift held.
const ALT_SHIFT: Modifiers = ALT.and(Modifier::Shift);
/// Control and Alt held, which only the terminal uses.
const CTRL_ALT: Modifiers = Modifiers::just(Modifier::Ctrl).and(Modifier::Alt);
/// Shift alone, which only the landmark cycle's reverse uses.
const SHIFT: Modifiers = Modifiers::just(Modifier::Shift);
/// Nothing held at all. See the two F6 entries for why one chord has none.
const NOTHING: Modifiers = Modifiers::none();

/// The shortcuts alo OS ships with, in the order a settings panel lists them.
///
/// Built by the compiler rather than checked at runtime, which is why a test
/// puts every one of them back through [`Chord::checked`]: the shipped list is
/// held to the rules a person's own bindings are held to, or the rules are
/// advice.
const SHIPPED: [(Action, Chord); 30] = [
    (Action::TheAgent, Chord::shipped(SUPER, Key::A)),
    (Action::Launcher, Chord::shipped(SUPER, Key::Space)),
    (Action::Settings, Chord::shipped(SUPER, Key::I)),
    // **Super+R, for the record**, chosen by the owner on 2026-10-27. No other
    // desktop ships it for anything a person relies on, and the letter is the
    // record's own.
    (Action::SeeWhatAloDid, Chord::shipped(SUPER, Key::R)),
    // **Ctrl+Alt+T, which is the habit people arrive with.** It is the chord
    // GNOME, Ubuntu, Cinnamon and Xfce all ship for a terminal, and
    // `docs/features.md` promises *the habits people arrive with still work*.
    //
    // **Not Super+T**, which would have been shorter and is the wrong trade: a
    // person who has opened a terminal this way for ten years should not have
    // to learn ours, and nothing else wants Ctrl+Alt.
    //
    // `Chord::checked` admits it — `the_clipboard` refuses C, X and V only when
    // Ctrl is held **alone**, so a second modifier is not shadowing a copy — and
    // `alo_keyboards::switching::the_chord` is Alt+Space, which this does not
    // touch.
    (Action::Terminal, Chord::shipped(CTRL_ALT, Key::T)),
    // **Ctrl+Alt+W, beside Ctrl+Alt+T which opens the terminal this asks about.**
    // `W` for *waiting*, and it is the pair a person learns together: the chord
    // that gives you a terminal and the chord that explains what it is doing.
    //
    // `Ctrl+Alt` for the terminal's own reason — nothing else wants it, and
    // `Chord::checked` admits it because `the_clipboard` refuses C, X and V only
    // when Ctrl is held alone. `W` is deliberately not `Ctrl+W`, which closes a
    // tab in every browser a person has ever used.
    (Action::WhyIsItWaiting, Chord::shipped(CTRL_ALT, Key::W)),
    // **Alt+F3, beside Alt+F4 which closes.** `docs/features.md` promises the
    // habits people arrive with still work, and KDE spells *the window's own
    // operations menu* exactly this way.
    //
    // **It was Alt+Space, and that was wrong on this machine.** That is the
    // chord most desktops use and the rescued work of 2026-10-10 chose it —
    // but `alo_keyboards::switching::the_chord` is Alt+Space here, and
    // `nothing_the_release_binds_is_on_the_switchs_chord` holds that nothing
    // the release ships may shadow it. Four tests in another crate said so,
    // which is a collision invisible from inside this one.
    (Action::WindowOptions, Chord::shipped(ALT, Key::F3)),
    (Action::CloseWindow, Chord::shipped(ALT, Key::F4)),
    // **`⊞`+M, the design's *minimize to the fixed panel*.** The owner's choice
    // of 2026-11-01, of three put to them: it was `⊞`+Down, the Windows habit,
    // and the design's table gives `⊞`+M. One action holds one shipped chord, so
    // keeping both would have needed a second action or a change to the
    // settings file's format; the owner chose the design, and `⊞`+Down is left
    // unbound for anyone who wants it back to set in Settings.
    (Action::MinimiseWindow, Chord::shipped(SUPER, Key::M)),
    (Action::MaximiseWindow, Chord::shipped(SUPER, Key::Up)),
    // **`⊞`+Enter, the design's *enter or leave full screen*.**
    (Action::FillTheScreen, Chord::shipped(SUPER, Key::Enter)),
    (Action::SnapLeft, Chord::shipped(SUPER, Key::Left)),
    (Action::SnapRight, Chord::shipped(SUPER, Key::Right)),
    (Action::NextWindow, Chord::shipped(ALT, Key::Tab)),
    (Action::PreviousWindow, Chord::shipped(ALT_SHIFT, Key::Tab)),
    (Action::NextApplication, Chord::shipped(SUPER, Key::Tab)),
    (
        Action::PreviousApplication,
        Chord::shipped(SUPER_SHIFT, Key::Tab),
    ),
    // The canvas, from `docs/design/the-shortcuts-and-the-edges.md`. Plus and
    // Minus are the keys that *print* those characters on the person's own
    // keyboard, which `crate::key`'s own header is about: a German keyboard has
    // a `+` of its own and an American one reaches it with Shift, and neither
    // person should have to know that to read their own shortcut.
    (Action::ZoomTheCanvasIn, Chord::shipped(SUPER, Key::Plus)),
    (Action::ZoomTheCanvasOut, Chord::shipped(SUPER, Key::Minus)),
    (
        Action::ShowAllOnTheCanvas,
        Chord::shipped(SUPER, Key::Digit0),
    ),
    // **`⊞`+1, beside Show all's `⊞`+0**, as the design's table puts the two.
    // `alo_desktops::DesktopChords` also offers `Super`+1 to switch desktops,
    // and gives way to any chord a system shortcut holds, so nothing there is
    // taken from a person: the shell does not use that list.
    (
        Action::ReturnTheCanvasToLifeSize,
        Chord::shipped(SUPER, Key::Digit1),
    ),
    // **`⊞`+2, the design's *fit the selected window in view*.** The desktop
    // chords give way here as they do on `⊞`+1.
    (
        Action::FitTheWindowInFront,
        Chord::shipped(SUPER, Key::Digit2),
    ),
    (
        Action::CanvasOverview,
        Chord::shipped(SUPER_SHIFT, Key::Digit1),
    ),
    (
        Action::CanvasWorkspace,
        Chord::shipped(SUPER_SHIFT, Key::Digit2),
    ),
    (
        Action::CanvasFocus,
        Chord::shipped(SUPER_SHIFT, Key::Digit3),
    ),
    // **Shift beside the key that moves between Places**, so the window goes
    // where the person would have gone. `docs/features.md` promises that the
    // habits people arrive with still work — *the keys that cycle windows, close
    // one and switch desktops become cycle frames, remove from canvas, and move
    // between Places* — and every desktop a person arrives from spells *take the
    // window with me* as Shift on the key that moves them.
    (
        Action::MoveTheWindowToTheNextPlace,
        Chord::shipped(SUPER_SHIFT, Key::Period),
    ),
    // **`⊞`+Z and `⊞`+Shift+Z: undo and redo on the canvas, as the design's
    // table gives them** — *undo a canvas action, such as moving or arranging*
    // and *redo it*. Going back on a Place is exactly that undo: it puts the
    // windows back where they were a moment ago.
    //
    // **Going back was on `⊞`+Shift+Z until 2026-11-01**, chosen to sit
    // *beside undo's family without joining it*, before the design was read
    // for it. The design's table is the authority on keys and gives
    // `⊞`+Shift+Z to *redo*, so going back moved to `⊞`+Z and stepping
    // forward took its old key. A person who had set their own key for going
    // back keeps it: only the shipped default moved, and both rows can be
    // changed in Settings.
    (Action::GoBackOnThisPlace, Chord::shipped(SUPER, Key::Z)),
    (
        Action::GoForwardOnThisPlace,
        Chord::shipped(SUPER_SHIFT, Key::Z),
    ),
    // **F6 with nothing held, which is the one chord here that has no
    // modifier.** `docs/design/the-shortcuts-and-the-edges.md` settles it, and
    // the reason it is bare is that it is the same key on every system a
    // person may be arriving from: somebody who already knows how to reach a
    // landmark should not have to learn ours.
    //
    // It is safe bare in a way a letter would not be: a function key is not
    // something an application expects to receive as typing, and this one is
    // taken only when it reaches the shell rather than a client.
    (Action::TheNextArea, Chord::shipped(NOTHING, Key::F6)),
    (Action::ThePreviousArea, Chord::shipped(SHIFT, Key::F6)),
];

/// Why a set of defaults cannot be used.
///
/// Only reachable through [`Defaults::of`]. The shipped list is a constant and
/// is checked by a test instead, because a program that could fail to start over
/// its own defaults would be a program with a worse problem than a clash.
///
/// **This is the one thing in the crate that still says something in English,
/// and it is not read by a person using the machine.** It says that a release's
/// own list of defaults contradicts itself, which is a mistake in this
/// repository — so it keeps its `Display` and its `std::error::Error`, and what
/// it names things by is the stable names a settings file holds rather than the
/// rows a settings panel draws. `SnapLeft` is what somebody debugging this needs
/// to see; *Put the window on the left half*, in whichever language happened to
/// be loaded, is not.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DefaultsError {
    /// One action was given two defaults, so neither could be said to be it.
    #[error("{0:?} is in the defaults twice")]
    Twice(Action),
    /// Two actions were given the same chord, which is the thing a person is
    /// refused for doing.
    #[error("more than one default is on {:?}: {:?}", .0.chord(), .0.actions())]
    Clash(Clash),
}

/// **Second shortcuts this release ships**, beside an action's own.
///
/// One, chosen by the owner on 2026-11-07: **⊞+= zooms in**, as ⊞++ does.
/// *Plus* means the key that prints `+`, and on a US layout without a numpad
/// that key prints `+` only with Shift, so ⊞++ could not be pressed at all
/// (`docs/quirks/a-shortcut-naming-a-character-is-unreachable-where-the-layout-shifts-it.md`).
/// `=` is the key `+` shares there. A second shortcut follows the action's
/// own: it works while the person has not changed that action, and gives way to
/// any shortcut a person gives that chord.
const ALSO_SHIPPED: [(Action, Chord); 1] =
    [(Action::ZoomTheCanvasIn, Chord::shipped(SUPER, Key::Equals))];

/// A set of default bindings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defaults {
    /// One entry per action at most, in the order they are shown.
    bound: Vec<(Action, Chord)>,
    /// Second shortcuts, one per action at most: [`ALSO_SHIPPED`] for the
    /// shipped defaults and none for any other set.
    also: Vec<(Action, Chord)>,
}

impl Defaults {
    /// What alo OS ships with.
    #[must_use]
    pub fn shipped() -> Self {
        Self {
            bound: SHIPPED.to_vec(),
            also: ALSO_SHIPPED.to_vec(),
        }
    }

    /// A set of defaults that is not the shipped one — a release being tried
    /// out against a person's changes, or a test of what a new default would
    /// do to them.
    ///
    /// # Errors
    /// [`DefaultsError`] when the list contradicts itself: one action bound
    /// twice, or two actions on one chord.
    pub fn of(bound: Vec<(Action, Chord)>) -> Result<Self, DefaultsError> {
        for (at, (action, chord)) in bound.iter().enumerate() {
            for (other_action, other_chord) in bound.iter().skip(at.saturating_add(1)) {
                if action == other_action {
                    return Err(DefaultsError::Twice(*action));
                }
                if chord == other_chord {
                    return Err(DefaultsError::Clash(Clash::over(
                        *chord,
                        vec![*action, *other_action],
                    )));
                }
            }
        }
        Ok(Self {
            bound,
            also: Vec::new(),
        })
    }

    /// This action's second shortcut before anybody changes anything, where it
    /// has one.
    #[must_use]
    pub fn second_chord_for(&self, action: Action) -> Option<Chord> {
        self.also
            .iter()
            .find(|(bound, _)| *bound == action)
            .map(|(_, chord)| *chord)
    }

    /// What this action does before anybody changes it, if it has a default at
    /// all.
    #[must_use]
    pub fn chord_for(&self, action: Action) -> Option<Chord> {
        self.bound
            .iter()
            .find(|(bound, _)| *bound == action)
            .map(|(_, chord)| *chord)
    }

    /// Every default, in the order they are shown.
    pub fn iter(&self) -> impl Iterator<Item = (Action, Chord)> {
        self.bound.iter().copied()
    }
}

impl Default for Defaults {
    fn default() -> Self {
        Self::shipped()
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use crate::testing::in_english;

    /// **The list we ship is held to the rules a person is held to.** These
    /// chords are built by the compiler and never go through [`Chord::checked`]
    /// in production, so this is the only thing standing between a shipped
    /// default and a chord nobody would have been allowed to set.
    #[test]
    fn every_shipped_default_is_a_chord_a_person_could_have_set() {
        for (action, chord) in Defaults::shipped().iter() {
            let checked = Chord::checked(chord.modifiers(), chord.key());
            assert!(checked.is_ok(), "{action:?}: {chord:?} would be refused");
            assert_eq!(checked.unwrap_or(chord), chord);
        }
    }

    /// **Everything a person can rebind arrives bound.** An action with no
    /// default is a feature nobody discovers, since the way you find out a
    /// system does something is that a key does it.
    #[test]
    fn every_action_ships_with_a_shortcut() {
        let shipped = Defaults::shipped();
        for action in Action::ALL {
            assert!(
                shipped.chord_for(*action).is_some(),
                "{action:?} ships unbound"
            );
        }
        assert_eq!(shipped.iter().count(), Action::ALL.len());
    }

    /// The shipped list does not contradict itself. It is a constant, so
    /// nothing at runtime would catch it if it did.
    #[test]
    fn the_shipped_list_has_no_clash_in_it() {
        let checked = Defaults::of(SHIPPED.to_vec()).unwrap();
        assert!(checked.iter().eq(Defaults::shipped().iter()));
        // **And no second shortcut is any action's first**, or pressing it
        // would do two things.
        for (action, chord) in ALSO_SHIPPED {
            assert!(
                SHIPPED.iter().all(|(_, first)| *first != chord),
                "{action:?}'s second shortcut {chord:?} is somebody's first"
            );
        }
    }

    /// The conventions this list is here to keep. Somebody moving from Windows
    /// should not have to look any of these up.
    #[test]
    fn the_conventional_ones_are_the_conventional_ones() {
        let shipped = Defaults::shipped();
        let strings = in_english();
        let said = |action| {
            shipped
                .chord_for(action)
                .map_or_else(|| "unbound".to_owned(), |chord| chord.shown(&strings))
        };
        assert_eq!(said(Action::CloseWindow), "Alt+F4");
        assert_eq!(said(Action::MaximiseWindow), "Super+Up");
        assert_eq!(said(Action::MinimiseWindow), "Super+M");
        assert_eq!(said(Action::SnapLeft), "Super+Left");
        assert_eq!(said(Action::SnapRight), "Super+Right");
        assert_eq!(said(Action::NextWindow), "Alt+Tab");
        assert_eq!(said(Action::PreviousWindow), "Alt+Shift+Tab");
        assert_eq!(said(Action::NextApplication), "Super+Tab");
        assert_eq!(said(Action::PreviousApplication), "Super+Shift+Tab");
        assert_eq!(said(Action::TheAgent), "Super+A");
        assert_eq!(said(Action::Launcher), "Super+Space");
        assert_eq!(said(Action::Settings), "Super+I");
        assert_eq!(said(Action::SeeWhatAloDid), "Super+R");
        // **Alt+F3, beside Alt+F4 which closes.** KDE spells the window's own
        // operations menu this way. It is not Alt+Space, which most desktops
        // use: `alo_keyboards::switching` reserves that chord on this machine
        // and its own test holds that nothing the release ships may shadow it.
        assert_eq!(said(Action::WindowOptions), "Alt+F3");
    }

    /// A set of defaults that binds one action twice is refused: neither entry
    /// could be called the default.
    #[test]
    fn defaults_that_bind_one_action_twice_are_refused() {
        let refused = Defaults::of(vec![
            (Action::TheAgent, Chord::shipped(SUPER, Key::A)),
            (Action::TheAgent, Chord::shipped(SUPER, Key::B)),
        ])
        .unwrap_err();
        assert_eq!(refused, DefaultsError::Twice(Action::TheAgent));
    }

    /// A set of defaults with two actions on one chord is refused as the clash
    /// it is, in the same words a person's own clash is reported in.
    #[test]
    fn defaults_with_two_actions_on_one_chord_are_refused() {
        let chord = Chord::shipped(SUPER, Key::A);
        let refused =
            Defaults::of(vec![(Action::TheAgent, chord), (Action::Launcher, chord)]).unwrap_err();
        assert_eq!(
            refused,
            DefaultsError::Clash(Clash::over(chord, vec![Action::TheAgent, Action::Launcher]))
        );
        // Said with the names a settings file holds, because whoever reads this
        // is fixing a list of defaults rather than using the machine.
        assert_eq!(
            refused.to_string(),
            "more than one default is on Super+A: [TheAgent, Launcher]"
        );
    }
}
