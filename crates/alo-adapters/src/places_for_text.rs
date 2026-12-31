//! **Every place an application shows that text could go into**, with the
//! window it is in — and which of them a name the person approved means.
//!
//! One walk, read by three callers: typing, which goes into the one place a
//! name means ([`crate::typing_text::Typing::the_field`]); a refusal for a name
//! that means none, which says what is there; and the answer after alo opens a
//! file, which says the name typing into that file takes
//! ([`where_a_file_is_typed_into`]). **The rule for what a name means is
//! written once, in [`is_meant_by`]**, so the name the opening answer offers is
//! by construction one the typing verb accepts.

use crate::accessibility_tree::{AccessibilityTree, NodeAt, TreeFault};
use crate::role::Role;
use crate::walking::{DEEPEST, MOST_ASKED};

/// `ATSPI_STATE_EDITABLE`.
pub(crate) const EDITABLE: u32 = 7;

/// `ATSPI_STATE_FOCUSED`.
pub(crate) const FOCUSED: u32 = 12;

/// `ATSPI_STATE_SHOWING`.
pub(crate) const SHOWING: u32 = 25;

/// `ATSPI_STATE_MULTI_LINE`.
pub const MULTI_LINE: u32 = 17;

/// `ATSPI_STATE_SINGLE_LINE` — 26, between `SHOWING` and `STALE` in
/// `atspi-constants.h`'s `AtspiStateType`, read 2026-11-20.
pub const SINGLE_LINE: u32 = 26;

/// `ATSPI_ROLE_TERMINAL`.
pub(crate) const TERMINAL: u32 = 60;

/// `ATSPI_ROLE_TEXT`: a text of no stated shape, which GTK gives a whole
/// document (GNOME Text Editor's) as well as a one-line field.
const PLAIN_TEXT: u32 = 61;

/// **Whether a place for text is a one-line field** — a search box, an
/// address bar, a number box — and not a document: so typing that saves
/// afterwards (`accessible.type_text`) is not aimed at one, where saving would
/// save the web page around it (the owner, 2026-11-20).
///
/// Read from the accessibility tree alone, never from an application's name,
/// and **the state the application gives wins over the role**: Chromium makes
/// both a search box and VSCodium's editor an `ENTRY`, and tells them apart
/// only by `SINGLE_LINE` and `MULTI_LINE`
/// (`docs/autonomy/updates/how-alo-can-type-into-an-application.md`). So:
/// a document role is never one; `MULTI_LINE` is never one; `SINGLE_LINE` on a
/// text field always is; and with neither state, an `ENTRY` or a spin button
/// is (the roles AT-SPI describes as a field), while a plain `TEXT` is not
/// said to be — it may be a whole document.
#[must_use]
pub fn is_one_line(role: u32, states: &[u32]) -> bool {
    if Role::of_the_tree(role) != Role::TextField || holds(states, MULTI_LINE) {
        return false;
    }
    holds(states, SINGLE_LINE) || role != PLAIN_TEXT
}

/// The class Chromium gives the field a web terminal (xterm.js) types
/// through — VSCodium's built-in terminal, measured 2026-11-13.
pub(crate) const A_WEB_TERMINAL: &str = "xterm-helper-textarea";

/// **Why typing would refuse a place it found**, in the order
/// `Typing::the_field` asks: a password field, a terminal by its role or its
/// class, or one that takes no text. [`None`] where typing would go into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypingRefuses {
    /// A password field: alo never types into one.
    APasswordField,
    /// A terminal, by its role or by the class a web terminal has.
    ATerminal,
    /// It cannot be edited.
    NotEditable,
}

/// [`TypingRefuses`] for the place at `at`, with this role and these states.
#[must_use]
pub fn why_typing_refuses(
    tree: &dyn AccessibilityTree,
    at: &NodeAt,
    role: u32,
    states: &[u32],
) -> Option<TypingRefuses> {
    if Role::of_the_tree(role) == Role::PasswordField {
        return Some(TypingRefuses::APasswordField);
    }
    let a_web_terminal = tree.attributes(at).is_ok_and(|said| {
        said.iter()
            .any(|(name, value)| name == "class" && value.contains(A_WEB_TERMINAL))
    });
    if role == TERMINAL || a_web_terminal {
        return Some(TypingRefuses::ATerminal);
    }
    if !holds(states, EDITABLE) {
        return Some(TypingRefuses::NotEditable);
    }
    None
}

/// The most names a refusal lists, so a window with hundreds of fields is
/// said in a sentence.
pub const THE_MOST_NAMES_SAID: usize = 8;

/// Whether the tree's two words of states hold this one.
pub(crate) fn holds(states: &[u32], state: u32) -> bool {
    let word = usize::try_from(state / 32).unwrap_or(usize::MAX);
    states
        .get(word)
        .is_some_and(|bits| bits & (1_u32 << (state % 32)) != 0)
}

/// One place text could go into, showing now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct APlaceForText {
    /// Where it is.
    pub at: NodeAt,
    /// Its role, as `AtspiRole` numbers it.
    pub role: u32,
    /// Its own name — empty for one with none.
    pub name: String,
    /// Its states, in the tree's two words.
    pub states: Vec<u32>,
    /// The title of the window it is in — empty where none was seen above it.
    pub window: String,
}

impl APlaceForText {
    /// Whether it has the keyboard.
    #[must_use]
    pub fn has_the_keyboard(&self) -> bool {
        holds(&self.states, FOCUSED)
    }
}

/// **Whether `name` means this place**: named exactly so, or — where an
/// application names its document nothing, as GNOME Text Editor does, or
/// something other than the file, as a code editor may — an unnamed one, or
/// the one with the keyboard, in a window whose title holds the name. A model
/// asked to write in hello.txt names it hello.txt, which is what the window
/// says (the walk of 2026-11-14 saw one guess "Document" instead).
#[must_use]
pub fn is_meant_by(place: &APlaceForText, name: &str) -> bool {
    let in_its_window = !place.window.is_empty() && place.window.contains(name);
    place.name == name || (in_its_window && (place.name.is_empty() || place.has_the_keyboard()))
}

/// Every place for text `application` shows now, in the order the walk met
/// them, at most [`MOST_ASKED`] things looked at, on the screen or not, and [`DEEPEST`] deep.
///
/// # Errors
/// [`TreeFault`], other than a thing that vanished while it was read, which is
/// skipped.
pub fn the_places_for_text(
    tree: &dyn AccessibilityTree,
    application: &str,
) -> Result<Vec<APlaceForText>, TreeFault> {
    walk_text(tree, application, None)
}

/// Require a complete walk under the original accessibility bus owner.
/// # Errors
/// A partial tree or a change of owner cannot establish uniqueness.
pub fn document_places(
    tree: &dyn AccessibilityTree,
    application: &str,
    owner: &str,
) -> Result<Vec<APlaceForText>, TreeFault> {
    walk_text(tree, application, Some(owner))
}

/// Ordinary discovery tolerates disappearing controls. Replacing an entire
/// draft requires a complete walk before any contents can be used.
fn walk_text(
    tree: &dyn AccessibilityTree,
    application: &str,
    owner: Option<&str>,
) -> Result<Vec<APlaceForText>, TreeFault> {
    let roots: Vec<NodeAt> = tree
        .applications()?
        .into_iter()
        .filter(|running| running.is.as_deref() == Some(application))
        .map(|running| running.at)
        .collect();
    walk_roots(tree, roots, owner, || true)
}

/// Locate the only showing text control in a separately launched editor.
/// Check the live grant, Stop and deadline in `current` before each lookup.
/// An in-flight lookup cannot be interrupted.
/// The instance ID must come from the desktop's launcher. Return no titles,
/// names or contents. This snapshot proves neither the file nor permission
/// to write. A caller must still establish both at the point of use.
///
/// # Errors
/// A missing, ambiguous or changed root, an incomplete walk or an unsuitable
/// field cannot establish a stable target. Propagate transport faults.
pub fn editor_field_in_instance(
    tree: &dyn AccessibilityTree,
    instance: &str,
    mut current: impl FnMut() -> bool,
) -> Result<NodeAt, TreeFault> {
    let root = || {
        tree.application_in_instance(crate::text_editor::APPLICATION, instance)?
            .map(|app| app.at)
            .ok_or(TreeFault::Vanished)
    };
    if !current() {
        return Err(TreeFault::Vanished);
    }
    let start = root()?;
    let fields = walk_roots(tree, vec![start.clone()], Some(&start.holder), &mut current)?;
    let [field] = fields.as_slice() else {
        return Err(TreeFault::Vanished);
    };
    if !field.has_the_keyboard()
        || is_one_line(field.role, &field.states)
        || !current()
        || why_typing_refuses(tree, &field.at, field.role, &field.states).is_some()
        || !current()
        || root()? != start
        || !current()
    {
        return Err(TreeFault::Vanished);
    }
    Ok(field.at.clone())
}

/// Traverse only the supplied roots. A strict walk rejects every foreign child.
fn walk_roots(
    tree: &dyn AccessibilityTree,
    roots: Vec<NodeAt>,
    owner: Option<&str>,
    mut current: impl FnMut() -> bool,
) -> Result<Vec<APlaceForText>, TreeFault> {
    let mut found = Vec::new();
    let mut waiting: Vec<(NodeAt, usize, String)> =
        roots.into_iter().map(|at| (at, 0, String::new())).collect();
    let mut seen = 0_usize;
    while let Some((at, depth, window)) = waiting.pop() {
        seen += 1;
        if seen > MOST_ASKED {
            if owner.is_some() {
                return Err(TreeFault::Vanished);
            }
            break;
        }
        if owner.is_some_and(|id| id != at.holder) || !current() {
            return Err(TreeFault::Vanished);
        }
        let facts = match tree.facts(&at) {
            Ok(facts) => facts,
            Err(TreeFault::Vanished) if owner.is_none() => continue,
            Err(fault) => return Err(fault),
        };
        if owner.is_some()
            && (facts.unlisted_children || (depth >= DEEPEST && !facts.children.is_empty()))
        {
            return Err(TreeFault::Vanished);
        }
        let role = Role::of_the_tree(facts.role);
        let a_place_for_text =
            matches!(role, Role::TextField | Role::Document | Role::PasswordField)
                || facts.role == TERMINAL;
        if a_place_for_text && holds(&facts.states, SHOWING) {
            found.push(APlaceForText {
                at: at.clone(),
                role: facts.role,
                name: facts.name.clone(),
                states: facts.states.clone(),
                window: window.clone(),
            });
        }
        let window = if role == Role::Window {
            facts.name.clone()
        } else {
            window
        };
        if depth < DEEPEST {
            waiting.extend(
                facts
                    .children
                    .into_iter()
                    .map(|child| (child, depth + 1, window.clone())),
            );
        }
    }
    Ok(found)
}

/// **The places `name` means**, and of several the one with the keyboard
/// where exactly one has it: with the person's own VSCodium open beside alo's
/// copy, both show an editor of the same name, and the one alo may type into
/// is the one the keyboard is in. Two that both have it, or none of several,
/// is left as several: nothing is guessed.
#[must_use]
pub fn the_ones_meant<'p>(places: &'p [APlaceForText], name: &str) -> Vec<&'p APlaceForText> {
    let meant: Vec<&APlaceForText> = places
        .iter()
        .filter(|place| is_meant_by(place, name))
        .collect();
    if meant.len() > 1 {
        let focused: Vec<&APlaceForText> = meant
            .iter()
            .copied()
            .filter(|place| place.has_the_keyboard())
            .collect();
        if focused.len() == 1 {
            return focused;
        }
    }
    meant
}

/// **What a refusal says is there**: the names typing would take, each
/// meaning exactly one place it would go into — a place's own name, or its
/// window's title where it has none — once each, at most
/// [`THE_MOST_NAMES_SAID`].
///
/// **Only in the window that has the keyboard**, which is alo's copy once it
/// is in front: the titles of an application's other windows are the names
/// of the person's other files, and are not said. Nothing where no place
/// has the keyboard.
///
/// **For typing that `saves`, no one-line field** ([`is_one_line`]): that
/// typing refuses one, so naming it would send a model to a refusal.
#[must_use]
pub fn what_is_there(
    tree: &dyn AccessibilityTree,
    places: &[APlaceForText],
    saves: bool,
) -> Vec<String> {
    let Some(in_front) = places.iter().find(|place| place.has_the_keyboard()) else {
        return Vec::new();
    };
    let mut said: Vec<String> = Vec::new();
    for place in places
        .iter()
        .filter(|place| place.window == in_front.window)
    {
        let named = if place.name.trim().is_empty() {
            place.window.trim()
        } else {
            place.name.trim()
        };
        if named.is_empty() || said.iter().any(|already| already == named) {
            continue;
        }
        let meant = the_ones_meant(places, named);
        let [one] = meant.as_slice() else {
            continue;
        };
        if one.at != place.at
            || why_typing_refuses(tree, &one.at, one.role, &one.states).is_some()
            || (saves && is_one_line(one.role, &one.states))
        {
            continue;
        }
        said.push(named.to_owned());
        if said.len() == THE_MOST_NAMES_SAID {
            break;
        }
    }
    said
}

/// **Where text typed into the file `file_name` just opened in `application`
/// goes**: the name to give the typing verb, and the title of the window —
/// for the answer after opening, so a model is told the name rather than
/// guessing one.
///
/// The name is the file's own, and only where it means exactly one place
/// ([`the_ones_meant`]): so typing with it reaches this place, by the same
/// rule typing uses. [`None`] where no one place is meant, or the tree could
/// not be read: the answer then says no more than it did before.
#[must_use]
pub fn where_a_file_is_typed_into(
    tree: &dyn AccessibilityTree,
    application: &str,
    file_name: &str,
) -> Option<(String, String)> {
    let places = the_places_for_text(tree, application).ok()?;
    let meant = the_ones_meant(&places, file_name);
    let [place] = meant.as_slice() else {
        return None;
    };
    // **And only one typing would go into**: the checks `Typing::the_field`
    // makes after it finds the place, from the same function.
    if why_typing_refuses(tree, &place.at, place.role, &place.states).is_some() {
        return None;
    }
    Some((file_name.to_owned(), place.window.clone()))
}

impl APlaceForText {
    /// **A place as a window shows it**, at no address: named `name`, in a
    /// window titled `window`, with the keyboard or not — so a check that has
    /// no tree to read can ask [`is_meant_by`], the rule typing uses, about the
    /// place it describes.
    #[must_use]
    pub fn as_shown(name: &str, window: &str, with_the_keyboard: bool) -> Self {
        let mut states = Vec::new();
        if with_the_keyboard {
            let word = usize::try_from(FOCUSED / 32).unwrap_or(0);
            states.resize(word + 1, 0);
            if let Some(bits) = states.get_mut(word) {
                *bits |= 1_u32 << (FOCUSED % 32);
            }
        }
        Self {
            at: NodeAt {
                holder: String::new(),
                object: String::new(),
            },
            role: 0,
            name: name.to_owned(),
            states,
            window: window.to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "places_for_text_tests.rs"]
mod tests;
