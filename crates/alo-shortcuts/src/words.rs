//! Every string this crate can say, and the English beside each one.
//!
//! A person opens the shortcuts panel and reads almost nothing but this file:
//! what each shortcut does, what the keys are called, and the three sentences
//! that come back when a combination cannot be a shortcut. `CLAUDE.md` calls
//! hardcoded English a bug, and this is where the file half's answer to that
//! (item 9b) reaches the keyboard.
//!
//! The shape is `alo-files`' and is copied rather than re-decided: constants
//! under one area, `alo_strings::Word` because these are literals in this file,
//! and a test at the bottom putting every one of them back through
//! `Key::named`.
//!
//! # What is not here, and why that is the interesting half
//!
//! **A key that prints a character is not a string.** [`crate::Key::Q`] is
//! shown as `Q`, [`crate::Key::Digit7`] as `7`, [`crate::Key::Comma`] as `,`,
//! and none of the forty-one keys like them is in the list below. That is this
//! crate's own doctrine held to: a key is *the one printed on the person's own
//! keyboard*, so on a French keyboard `Super+Q` is the key marked Q — and a
//! translator who rendered `Q` as `Й` would be naming a **position** on a
//! keyboard, which is the model [`crate::key`] exists to reject. `F1` is the
//! same: it is marked F1 on every keyboard in the union.
//!
//! What *is* here is the sixteen keys that print a word — Space, Enter, Page
//! Up, the four arrows — because those are exactly the ones whose printing
//! changes with the keyboard: a German keyboard says *Entf* where an English one
//! says Delete, and *Bild ↑* where it says Page Up. So the split is not
//! tidiness. It is the difference between what a keyboard prints everywhere and
//! what it prints in one country, and only the second is a translator's.
//!
//! The cost of the other choice is what settles it: declaring all sixty-nine
//! would put forty-one rows reading `A`, `B`, `C` in front of a translator, and
//! would make `alo_strings::Strings::unanswered` — *what a release note has to
//! count* — report forty-one strings nobody should ever translate.
//!
//! # A note is part of the string
//!
//! A translator works alone, in a language nobody here reads, with no keyboard
//! panel in front of them. *Left* is an arrow key and not a direction, *the
//! agent* is the one built into alo OS and not a person, and *next window* and
//! *next application* are two different shortcuts that one word in some
//! languages would collapse into one. Where the sentence cannot be translated
//! from its own words, the note says so.

use alo_strings::Vocabulary;

/// One string a crate can say.
///
/// Lifted into `alo-strings` by item 9d, when `alo-appearance` would have been
/// the third crate to write the same four fields. Re-exported here because this
/// crate's own files, and the tests that read its list, name it as
/// `crate::words::Word`.
pub use alo_strings::Word;

// ---------------------------------------------------------------------------
// What a shortcut does — [`crate::Action`]. These are rows in a list, read by
// somebody looking for the one they want to change.
// ---------------------------------------------------------------------------

/// What [`crate::Action::TheAgent`] does.
pub const THE_AGENT: Word = Word::saying("shortcuts.action.the-agent", "Ask the agent").noting(
    "The agent is the assistant built into alo OS, not a person. Every string here is a row \
         in a list of shortcuts and names what the key does.",
);

/// What [`crate::Action::Launcher`] does.
pub const LAUNCHER: Word = Word::saying("shortcuts.action.launcher", "Open the launcher")
    .noting("The launcher is where a person finds and starts an application.");

/// What [`crate::Action::Terminal`] does.
pub const TERMINAL: Word = Word::saying("shortcuts.action.terminal", "Open a terminal").noting(
    "A terminal is the window where a person types commands to their own computer. \
     \"A terminal\" and not \"the terminal\": pressing this again opens another one, the way \
     every other system spells it, so a translator should not make it definite.",
);

/// What [`crate::Action::WhyIsItWaiting`] does.
pub const WHY_IS_IT_WAITING: Word = Word::saying(
    "shortcuts.action.why-is-it-waiting",
    "Ask why a command is waiting",
)
.noting(
    "A person has run something in a terminal and it seems to have stopped. This asks alo to \
         look at it and say why it is waiting - for them to type, for a network, for another \
         program, or because it is still working. \"A command\" and not \"the command\": it is \
         whichever one that terminal is running, so a translator should not make it definite.",
);

/// What [`crate::Action::Settings`] does.
pub const SETTINGS: Word = Word::saying("shortcuts.action.settings", "Open Settings").noting(
    "Settings is where a person changes what their own machine does — the one place, not a \
     panel inside each application. Capitalised as a name here because it is the name of that \
     place, the way an application has a name.",
);

/// What [`crate::Action::SeeWhatAloDid`] does.
pub const SEE_WHAT_ALO_DID: Word =
    Word::saying("shortcuts.action.see-what-alo-did", "See what alo did").noting(
        "Opens the record: a plain list of everything the assistant built into alo OS did on this \
     computer, what it was allowed to reach, and who approved it. \"alo\" is the assistant's \
     name and is never translated or capitalised. Also the label of a row in Settings, so it \
     reads as an action a person takes, not as a title.",
    );

/// What [`crate::Action::CloseWindow`] does.
/// Show what can be done to the window in front.
pub const WINDOW_OPTIONS: Word = Word::saying(
    "shortcuts.action.window-options",
    "Show the window's options",
)
.noting(
    "What the window's own menu is called, which is where the whole title can be read and \
         copied when it is too long for the window's edge. Named for what it does rather than \
         for the box it opens: a person meeting this control learns nothing from the word menu. \
         This string has two homes: a row in the list of shortcuts, and the name a screen reader \
         speaks for the control at the right of a window's edge.",
);

/// Close the window in front.
pub const CLOSE_WINDOW: Word = Word::saying("shortcuts.action.close-window", "Close the window")
    .noting(
        "The window that has the keyboard is closed — one window, not the application, which may \
         have others open. See the note on shortcuts.action.next-window. This string has two homes: a row in \
         the list of shortcuts, and the name a screen reader speaks for the close button \
         drawn on every window (ADR 0089), so it has to read naturally spoken on its own.",
    );

/// What [`crate::Action::MinimiseWindow`] does.
pub const MINIMISE_WINDOW: Word =
    Word::saying("shortcuts.action.minimise-window", "Minimise the window").noting(
        "The window is put out of the way without being closed. This string has two \
             homes: a row in the list of shortcuts, and the name a screen reader speaks \
             for the minimise button drawn on every window (ADR 0089), so it has to read \
             naturally spoken on its own.",
    );

/// What [`crate::Action::FillTheScreen`] does.
pub const FILL_THE_SCREEN: Word = Word::saying(
    "shortcuts.action.fill-the-screen",
    "Enter or leave full screen",
)
.noting(
    "One shortcut does both: the window fills the whole screen and the Dock gives way to it, \
     and pressing it again puts the window back. Not the same as maximising, which keeps the \
     Dock and the window's own title bar.",
);

/// What [`crate::Action::MaximiseWindow`] does.
pub const MAXIMISE_WINDOW: Word = Word::saying(
    "shortcuts.action.maximise-window",
    "Maximise the window, or put it back",
)
.noting(
    "One shortcut does both: it makes the window fill the screen, and pressing it again puts the \
     window back to the size it was. This string has two homes: a row in the list of \
     shortcuts, and the name a screen reader speaks for the maximise button drawn on \
     every window (ADR 0089). Spoken there only the first half applies, because a \
     button does not announce what pressing it a second time would do.",
);

/// What [`crate::Action::SnapLeft`] does.
pub const SNAP_LEFT: Word = Word::saying(
    "shortcuts.action.snap-left",
    "Put the window on the left half",
)
.noting("The window is made to fill exactly the left half of the screen.");

/// What [`crate::Action::SnapRight`] does.
pub const SNAP_RIGHT: Word = Word::saying(
    "shortcuts.action.snap-right",
    "Put the window on the right half",
)
.noting("The window is made to fill exactly the right half of the screen.");

/// What [`crate::Action::NextWindow`] does.
pub const NEXT_WINDOW: Word = Word::saying("shortcuts.action.next-window", "Next window").noting(
    "A window is one window; an application may have several open at once. These two shortcuts \
     and the two about applications are four different things, and a language with one word for \
     both needs four rows a person can still tell apart.",
);

/// What [`crate::Action::PreviousWindow`] does.
pub const PREVIOUS_WINDOW: Word =
    Word::saying("shortcuts.action.previous-window", "Previous window")
        .noting("The window before this one, in the order they were last used.");

/// What [`crate::Action::NextApplication`] does.
pub const NEXT_APPLICATION: Word =
    Word::saying("shortcuts.action.next-application", "Next application").noting(
        "An application, not one of its windows — see the note on \
         shortcuts.action.next-window.",
    );

/// What [`crate::Action::PreviousApplication`] does.
pub const PREVIOUS_APPLICATION: Word = Word::saying(
    "shortcuts.action.previous-application",
    "Previous application",
)
.noting("An application, not one of its windows.");

/// What [`crate::Action::ZoomTheCanvasIn`] does.
pub const ZOOM_THE_CANVAS_IN: Word =
    Word::saying("shortcuts.action.zoom-the-canvas-in", "Zoom the canvas in").noting(
        "The canvas is the surface the windows sit on, and zooming it makes everything on it \
         larger without changing any window's own size. Name the surface rather than the view, \
         because a person moves the surface and the view follows.",
    );

/// What [`crate::Action::ZoomTheCanvasOut`] does.
pub const ZOOM_THE_CANVAS_OUT: Word = Word::saying(
    "shortcuts.action.zoom-the-canvas-out",
    "Zoom the canvas out",
)
.noting(
    "The opposite of shortcuts.action.zoom-the-canvas-in: everything on the surface becomes \
         smaller and more of it fits on the screen.",
);

/// What [`crate::Action::ShowAllOnTheCanvas`] does.
pub const SHOW_ALL_ON_THE_CANVAS: Word = Word::saying(
    "shortcuts.action.show-all-on-the-canvas",
    "Show all windows on the canvas",
)
.noting(
    "Zooms out far enough that every open window is on the screen at once, however far apart \
     they have been put. *All* means all of them and not all of the surface, which is much \
     larger than whatever is on it.",
);

/// What [`crate::Action::ReturnTheCanvasToLifeSize`] does.
pub const RETURN_THE_CANVAS_TO_LIFE_SIZE: Word = Word::saying(
    "shortcuts.action.return-the-canvas-to-life-size",
    "Return the canvas to 100%",
)
.noting(
    "Puts the canvas back to its standard scale, where a window is drawn at its own size, after \
     zooming in or out. Write the percentage the way your language writes one.",
);

/// Label for the Overview preset.
pub const CANVAS_OVERVIEW: Word =
    Word::saying("shortcuts.action.canvas-overview", "Canvas overview (35%)")
        .noting("Keyboard shortcut for the canvas zoom preset.");

/// Label for the Workspace preset.
pub const CANVAS_WORKSPACE: Word = Word::saying(
    "shortcuts.action.canvas-workspace",
    "Canvas workspace (100%)",
)
.noting("Keyboard shortcut for the canvas zoom preset.");

/// Label for the Focus preset.
pub const CANVAS_FOCUS: Word = Word::saying("shortcuts.action.canvas-focus", "Canvas focus (175%)")
    .noting("Keyboard shortcut for the canvas zoom preset.");

/// What [`crate::Action::FitTheWindowInFront`] does.
pub const FIT_THE_WINDOW_IN_FRONT: Word = Word::saying(
    "shortcuts.action.fit-the-window-in-front",
    "Fit the selected window in view",
)
.noting(
    "Zooms and moves the canvas so that the window being worked in fills the screen, with a \
     margin round it. The window itself keeps its size; only the view changes.",
);

// ---------------------------------------------------------------------------
// What is held down — [`crate::Modifier`]. Four words, and three of them are
// printed differently on the keyboards this will run on.
// ---------------------------------------------------------------------------

/// What [`crate::Modifier::Super`] is called.
pub const SUPER: Word = Word::saying("shortcuts.modifier.super", "Super").noting(
    "The key between Ctrl and Alt. Software calls it Super; the keyboards most of your readers \
     have print a Windows logo and no word at all. Name it whatever a person in your language \
     would call that key.",
);

/// What [`crate::Modifier::Ctrl`] is called.
pub const CTRL: Word = Word::saying("shortcuts.modifier.ctrl", "Ctrl").noting(
    "The control key, printed Ctrl on English keyboards and Strg on German ones. Write what is \
     printed on the keyboards your readers have.",
);

/// What [`crate::Modifier::Alt`] is called.
pub const ALT: Word = Word::saying("shortcuts.modifier.alt", "Alt")
    .noting("Printed Alt on almost every keyboard; leave it alone unless yours says otherwise.");

/// What [`crate::Modifier::Shift`] is called.
pub const SHIFT: Word = Word::saying("shortcuts.modifier.shift", "Shift").noting(
    "The key that makes a letter a capital, printed as an upward arrow on many keyboards and as \
     Maj on French ones. Write the word your readers use for it.",
);

// ---------------------------------------------------------------------------
// The sixteen keys that print a word rather than a character — [`crate::Key`].
// The other forty-one print what they are called and are not here; the module
// documentation says why.
// ---------------------------------------------------------------------------

/// What [`crate::Key::Space`] is called.
pub const SPACE: Word = Word::saying("shortcuts.key.space", "Space")
    .noting("The long key at the bottom, which types a space. It is usually printed with nothing.");

/// What [`crate::Key::Tab`] is called.
pub const TAB: Word = Word::saying("shortcuts.key.tab", "Tab").noting(
    "The key that moves to the next field or column, printed with two arrows on many \
             keyboards.",
);

/// What [`crate::Key::Enter`] is called.
pub const ENTER: Word = Word::saying("shortcuts.key.enter", "Enter").noting(
    "The large key that confirms something or starts a new line. Called Return, Intro or Invio \
     depending on the keyboard.",
);

/// What [`crate::Key::Escape`] is called.
pub const ESCAPE: Word = Word::saying("shortcuts.key.escape", "Escape")
    .noting("The key at the top left that cancels or backs out. Usually printed Esc.");

/// What [`crate::Key::Backspace`] is called.
pub const BACKSPACE: Word = Word::saying("shortcuts.key.backspace", "Backspace")
    .noting("The key that removes the character *before* the cursor. Not the same key as Delete.");

/// What [`crate::Key::Delete`] is called.
pub const DELETE: Word = Word::saying("shortcuts.key.delete", "Delete").noting(
    "The key that removes the character *after* the cursor, printed Entf on German keyboards and \
     Supr on Spanish ones. Not the same key as Backspace.",
);

/// What [`crate::Key::Insert`] is called.
pub const INSERT: Word = Word::saying("shortcuts.key.insert", "Insert")
    .noting("The key beside Delete, printed Einfg on German keyboards.");

/// What [`crate::Key::Home`] is called.
pub const HOME: Word = Word::saying("shortcuts.key.home", "Home").noting(
    "The key that goes to the beginning of a line or a document — not the person's home folder, \
     and not a house. Printed Pos1 on German keyboards.",
);

/// What [`crate::Key::End`] is called.
pub const END: Word = Word::saying("shortcuts.key.end", "End")
    .noting("The key that goes to the end of a line or a document, opposite the Home key.");

/// What [`crate::Key::PageUp`] is called.
pub const PAGE_UP: Word = Word::saying("shortcuts.key.page-up", "Page Up")
    .noting("The key that moves a whole screen upwards, printed Bild ↑ on German keyboards.");

/// What [`crate::Key::PageDown`] is called.
pub const PAGE_DOWN: Word = Word::saying("shortcuts.key.page-down", "Page Down")
    .noting("The key that moves a whole screen downwards, printed Bild ↓ on German keyboards.");

/// What [`crate::Key::Left`] is called.
pub const LEFT: Word = Word::saying("shortcuts.key.left", "Left").noting(
    "The arrow key pointing left, not the word for the direction on its own. If your language \
     would be unclear, say arrow: this is a row in a list of keys.",
);

/// What [`crate::Key::Right`] is called.
pub const RIGHT: Word = Word::saying("shortcuts.key.right", "Right")
    .noting("The arrow key pointing right — see the note on shortcuts.key.left.");

/// What [`crate::Key::Up`] is called.
pub const UP: Word = Word::saying("shortcuts.key.up", "Up")
    .noting("The arrow key pointing up — see the note on shortcuts.key.left.");

/// What [`crate::Key::Down`] is called.
pub const DOWN: Word = Word::saying("shortcuts.key.down", "Down")
    .noting("The arrow key pointing down — see the note on shortcuts.key.left.");

/// What [`crate::Key::Print`] is called.
pub const PRINT: Word = Word::saying("shortcuts.key.print", "Print").noting(
    "The key that takes a picture of the screen, printed PrtScn on English keyboards and Druck on \
     German ones. It does not print anything on paper.",
);

// ---------------------------------------------------------------------------
// Why a combination cannot be a shortcut — [`crate::ChordError`]. Read by
// somebody in the middle of setting one, so each says what to press instead.
// ---------------------------------------------------------------------------

/// Nothing was held down.
pub const NOTHING_HELD: Word = Word::saying(
    "shortcuts.chord.nothing-held",
    "hold Super, Ctrl or Alt as well — a shortcut on {key} by itself would take that key away \
     from everything you type",
)
.noting(
    "{key} is the key that was pressed, already in your language. Super, Ctrl and Alt are the \
     three keys held down to make a shortcut: call them what you called them in \
     shortcuts.modifier.super, shortcuts.modifier.ctrl and shortcuts.modifier.alt.",
);

/// Only Shift was held down, which leaves the key printing a character.
pub const SHIFT_IS_NOT_ENOUGH: Word = Word::saying(
    "shortcuts.chord.shift-is-not-enough",
    "Shift only changes which character {key} prints — hold Super, Ctrl or Alt as well",
)
.noting(
    "{key} is the key that was pressed. Shift is shortcuts.modifier.shift and the other three are \
     the modifier strings; use the same names here. The point is that Shift and 2 is @, which a \
     person types on purpose.",
);

/// `Ctrl+C`, which every application copies with.
pub const THE_CLIPBOARD_COPIES: Word = Word::saying(
    "shortcuts.chord.the-clipboard-copies",
    "Ctrl+C is how copying works in every application — pick another key",
)
.noting(
    "Ctrl is shortcuts.modifier.ctrl and C is the letter key, which is not translated. This is \
     about copying text and files, which alo OS promises works in every application.",
);

/// `Ctrl+X`, which every application cuts with.
pub const THE_CLIPBOARD_CUTS: Word = Word::saying(
    "shortcuts.chord.the-clipboard-cuts",
    "Ctrl+X is how cutting works in every application — pick another key",
)
.noting(
    "Ctrl is shortcuts.modifier.ctrl and X is the letter key, which is not translated. Cutting is \
     moving something to the clipboard and removing it from where it was.",
);

/// `Ctrl+V`, which every application pastes with.
pub const THE_CLIPBOARD_PASTES: Word = Word::saying(
    "shortcuts.chord.the-clipboard-pastes",
    "Ctrl+V is how pasting works in every application — pick another key",
)
.noting(
    "Ctrl is shortcuts.modifier.ctrl and V is the letter key, which is not translated. Pasting is \
     putting what is on the clipboard where the cursor is.",
);

// ---------------------------------------------------------------------------
// Two actions wanting the same keys — [`crate::Taken`] and [`crate::Clash`].
// ---------------------------------------------------------------------------

/// The chord somebody just pressed is already doing something else.
pub const TAKEN: Word = Word::saying(
    "shortcuts.clash.taken",
    "{chord} is already {action} — change that one first, or use another key",
)
.noting(
    "{chord} is a key combination such as Super+Left, already written in your language. {action} \
     is one of the shortcuts.action strings — a phrase like \"Close the window\" — so word the \
     sentence so that it reads naturally around one of them.",
);

/// One chord is set to do more than one thing.
pub const CLASH: Word = Word::saying(
    "shortcuts.clash.more-than-one-thing",
    "{chord} is set to do more than one thing — change one of them",
)
.noting(
    "{chord} is a key combination. What it is set to do is shown beside this sentence, one thing \
     to a row, so this sentence deliberately does not list them.",
);

// ---------------------------------------------------------------------------
// The person's own file, `shortcuts.toml` — [`crate::FileNotRead`] and
// [`crate::FileNotWritten`]. Each names the file, because a sentence that does
// not is one a person cannot act on, and each says what the keys do instead.
// ---------------------------------------------------------------------------

/// The disk would not give the file up.
pub const KEPT_NOT_READ: Word = Word::saying(
    "shortcuts.kept.not-read",
    "your shortcut settings at {path} could not be read, so every shortcut is the one alo OS \
     ships",
)
.noting(
    "{path} is a file on this machine and is never translated. A disk or a permission rather than \
     anything a person typed. \"alo OS\" is the product's name and is never translated.",
);

/// The file is there and is not shortcut settings.
pub const KEPT_NOT_UNDERSTOOD: Word = Word::saying(
    "shortcuts.kept.not-understood",
    "your shortcut settings at {path} are not settings alo OS can read, so nothing in the file has \
     been used and every shortcut is the one alo OS ships",
)
.noting(
    "{path} is a file on this machine and is never translated. The important clause is that \
     nothing in the file was used: alo OS did not take the half it understood. Said of a key or \
     an action that does not exist, a combination that cannot be a shortcut, or a file with no \
     format number at the top.",
);

/// The file stopped being settings at a line.
pub const KEPT_NOT_UNDERSTOOD_AT: Word = Word::saying(
    "shortcuts.kept.not-understood-at",
    "your shortcut settings at {path} stop making sense at line {line}, so nothing in the file has \
     been used and every shortcut is the one alo OS ships",
)
.noting(
    "{path} is a file on this machine and is never translated. {line} is a plain whole number, \
     counted from one the way a text editor counts lines.",
);

/// The file says it is a shape this alo OS does not read.
pub const KEPT_ANOTHER_FORMAT: Word = Word::saying(
    "shortcuts.kept.another-format",
    "your shortcut settings at {path} were written for a different alo OS than this one, so \
     nothing in the file has been used and every shortcut is the one alo OS ships",
)
.noting(
    "{path} is a file on this machine and is never translated. Most often a newer alo OS wrote \
     the file; reading it part-way would make keys do things the person did not choose.",
);

/// The file names something that is not a shortcut setting.
pub const KEPT_UNKNOWN_KEY: Word = Word::saying(
    "shortcuts.kept.unknown-key",
    "your shortcut settings at {path} say {key}, which is not something alo OS can change about \
     shortcuts, so nothing in the file has been used",
)
.noting(
    "{path} is a file on this machine and {key} is a word as it was typed into it; neither is \
     translated. {key} is a name in the file, not a key on the keyboard — it is named because it \
     is what a person has to find in the file to fix it.",
);

/// The disk would not take the changed file.
pub const KEPT_NOT_WRITTEN: Word = Word::saying(
    "shortcuts.kept.not-written",
    "your shortcut settings at {path} could not be written, so no shortcut has been changed",
)
.noting(
    "{path} is a file on this machine and is never translated. A full disk or a folder the person \
     cannot write. The second clause is what they act on: the file is exactly as it was.",
);

/// The change could not be written as a file this alo OS reads back.
pub const KEPT_NOT_EXPRESSIBLE: Word = Word::saying(
    "shortcuts.kept.not-expressible",
    "this alo OS could not write that change into shortcut settings at {path} it can read back \
     again, so no shortcut has been changed",
)
.noting(
    "{path} is a file on this machine and is never translated. A fault in alo OS rather than \
     anything the person did, said plainly: the change was refused before the file was touched.",
);

/// The file a change would replace is there and did not read, so it was kept.
pub const KEPT_NOT_REPLACED: Word = Word::saying(
    "shortcuts.kept.not-replaced",
    "your shortcut settings at {path} could not be read, so that change has not been written over them and \
     no shortcut has been changed — correct the file, or put shortcuts back as alo OS ships them",
)
.noting(
    "{path} is a file on this machine and is never translated. Said when a person changes \
     something in Settings while the file, most often one they edited by hand, does not read: alo \
     OS keeps their file rather than replacing it, so a typing mistake in it is not lost. The last \
     clause gives the two ways on — mend the file in an editor, or deliberately put this section \
     back as it ships, which does replace the file. \"alo OS\" is the product's name and is never \
     translated.",
);

/// Every string this crate can say, in the order a translator meets them: what
/// the shortcuts do, what is held down, the keys that print a word, why a
/// combination was refused, what one chord wanted twice says, and then what is
/// said about the person's own file.
pub const EVERY_WORD: [Word; 65] = [
    THE_AGENT,
    LAUNCHER,
    SETTINGS,
    SEE_WHAT_ALO_DID,
    TERMINAL,
    WHY_IS_IT_WAITING,
    WINDOW_OPTIONS,
    CLOSE_WINDOW,
    MINIMISE_WINDOW,
    MAXIMISE_WINDOW,
    FILL_THE_SCREEN,
    SNAP_LEFT,
    SNAP_RIGHT,
    NEXT_WINDOW,
    PREVIOUS_WINDOW,
    NEXT_APPLICATION,
    PREVIOUS_APPLICATION,
    ZOOM_THE_CANVAS_IN,
    ZOOM_THE_CANVAS_OUT,
    SHOW_ALL_ON_THE_CANVAS,
    RETURN_THE_CANVAS_TO_LIFE_SIZE,
    FIT_THE_WINDOW_IN_FRONT,
    CANVAS_OVERVIEW,
    CANVAS_WORKSPACE,
    CANVAS_FOCUS,
    MOVE_THE_WINDOW_TO_THE_NEXT_PLACE,
    GO_BACK_ON_THIS_PLACE,
    GO_FORWARD_ON_THIS_PLACE,
    THE_NEXT_AREA,
    THE_PREVIOUS_AREA,
    SUPER,
    CTRL,
    ALT,
    SHIFT,
    SPACE,
    TAB,
    ENTER,
    ESCAPE,
    BACKSPACE,
    DELETE,
    INSERT,
    HOME,
    END,
    PAGE_UP,
    PAGE_DOWN,
    LEFT,
    RIGHT,
    UP,
    DOWN,
    PRINT,
    NOTHING_HELD,
    SHIFT_IS_NOT_ENOUGH,
    THE_CLIPBOARD_COPIES,
    THE_CLIPBOARD_CUTS,
    THE_CLIPBOARD_PASTES,
    TAKEN,
    CLASH,
    KEPT_NOT_READ,
    KEPT_NOT_UNDERSTOOD,
    KEPT_NOT_UNDERSTOOD_AT,
    KEPT_ANOTHER_FORMAT,
    KEPT_UNKNOWN_KEY,
    KEPT_NOT_WRITTEN,
    KEPT_NOT_EXPRESSIBLE,
    KEPT_NOT_REPLACED,
];

/// Why this crate's own words could not be declared.
///
/// None of these can happen to the list above — the tests at the bottom of this
/// file are what say so. It is a `Result` rather than an unwrap because a
/// library that panics on its own string table takes the shell with it, and
/// because [`declare_into`] can genuinely fail against a vocabulary that
/// already holds one of these keys.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum WordsError {
    /// A word that is not a phrase: a sentence that is not one, or a note that
    /// could not be attached.
    #[error(transparent)]
    Word(#[from] alo_strings::WordError),
    /// A key the vocabulary already has.
    #[error(transparent)]
    List(#[from] alo_strings::VocabularyError),
}

/// Everything this crate can say, as a vocabulary of its own.
///
/// # Errors
/// [`WordsError`], which the list above cannot cause.
pub fn shortcut_words() -> Result<Vocabulary, WordsError> {
    let mut vocabulary = Vocabulary::empty();
    declare_into(&mut vocabulary)?;
    Ok(vocabulary)
}

/// Put everything this crate can say into an existing vocabulary.
///
/// The shell has one vocabulary and every crate adds its own to it, which is
/// what the area at the front of a key is for.
///
/// # Errors
/// [`WordsError::List`] if the vocabulary already holds one of these keys —
/// nothing is replaced, because a key means one string and whoever declared it
/// first said what that string is.
pub fn declare_into(vocabulary: &mut Vocabulary) -> Result<(), WordsError> {
    for word in EVERY_WORD {
        vocabulary.says(word.phrase()?)?;
    }
    Ok(())
}

/// What [`crate::Action::MoveTheWindowToTheNextPlace`] does.
pub const MOVE_THE_WINDOW_TO_THE_NEXT_PLACE: Word = Word::saying(
    "shortcuts.action.move-the-window-to-the-next-place",
    "Move this window to the next Place",
)
.noting(
    "Sends the window in front to the next surface the person has, taking its size and its \
     work with it. It is a move and never a copy: the window is on the new Place and is not \
     on the old one. This is the keyboard road for somebody who cannot drag a window out \
     through the World, so it must not require a pointer or an aim.",
);

/// What [`crate::Action::GoBackOnThisPlace`] does.
pub const GO_BACK_ON_THIS_PLACE: Word = Word::saying(
    "shortcuts.action.go-back-on-this-place",
    "Put this Place back as it was",
)
.noting(
    "Puts the windows on the surface the person is looking at back where they were a moment \
     ago, and leaves every other surface alone. One step back each time it is pressed, so \
     pressing it twice goes back twice. *Place* is the person's own named surface on the \
     canvas, the same word the other Place shortcuts use, and not a location in the world.",
);

/// What [`crate::Action::GoForwardOnThisPlace`] does.
pub const GO_FORWARD_ON_THIS_PLACE: Word = Word::saying(
    "shortcuts.action.go-forward-on-this-place",
    "Put this Place forward again",
)
.noting(
    "The opposite of shortcuts.action.go-back-on-this-place, as redo is the opposite of undo: it \
     takes back the last step back, and pressing it again takes back the one before. It stops \
     where the person started going back.",
);

/// What [`crate::Action::TheNextArea`] does.
pub const THE_NEXT_AREA: Word = Word::saying(
    "shortcuts.action.the-next-area",
    "Move the keyboard to the next part of the screen",
)
.noting(
    "Moves the keyboard on among the canvas, the dock, the panel of put-aside windows, \
     notifications and the status area, and back to the canvas. **Part of the screen** rather \
     than *region* or *landmark*: it is what a person sees, and the word a screen reader's own \
     documentation uses in a given language is the right one here. A part with nothing to act \
     on is passed over rather than stopped at.",
);

/// What [`crate::Action::ThePreviousArea`] does.
pub const THE_PREVIOUS_AREA: Word = Word::saying(
    "shortcuts.action.the-previous-area",
    "Move the keyboard to the previous part of the screen",
)
.noting(
    "The other direction of the one above, and worded as its mirror so the two read as a pair \
     in a list of shortcuts. A person who overshoots by one presses this, which is the \
     commonest thing anybody does with a cycle.",
);

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// **What we ship is held to the rule everybody else is held to.**
    /// [`Word::key`] does not check, because a key written in this file cannot
    /// arrive from anywhere; this is the test that makes that true, and it is
    /// the same shape as this crate putting every shipped binding back through
    /// `Chord::checked`.
    #[test]
    fn every_key_is_a_key() {
        for word in EVERY_WORD {
            assert_eq!(
                alo_strings::Key::named(word.named()),
                Ok(word.key()),
                "{}: {}",
                word.named(),
                alo_strings::Key::named(word.named()).unwrap_err()
            );
        }
    }

    /// A key names one string. Two words sharing one would mean whichever was
    /// declared second is a string nobody can reach.
    #[test]
    fn no_two_words_are_named_the_same() {
        let named: BTreeSet<&str> = EVERY_WORD.iter().map(|word| word.named()).collect();
        assert_eq!(named.len(), EVERY_WORD.len());
    }

    /// Every one of them is in the area a reader can sort by, which is what
    /// lets one vocabulary hold every crate's strings.
    #[test]
    fn everything_this_crate_says_says_it_is_this_crate() {
        for word in EVERY_WORD {
            assert_eq!(word.key().area(), "shortcuts", "{}", word.named());
        }
    }

    /// The list declares, and nothing about it is refused by the crate that
    /// receives it — which is the whole of what this file has to get right.
    /// Nothing here counts anything, so the vocabulary holds no plurals.
    #[test]
    fn the_whole_list_declares() {
        let vocabulary = shortcut_words().unwrap();
        assert_eq!(vocabulary.how_many(), EVERY_WORD.len());
        assert_eq!(vocabulary.counted().count(), 0);
    }

    /// A vocabulary that already holds one of these keeps its own, and nothing
    /// is quietly replaced.
    #[test]
    fn a_key_already_taken_is_not_replaced() {
        let mut vocabulary = shortcut_words().unwrap();
        let again = declare_into(&mut vocabulary).unwrap_err();
        assert!(matches!(again, WordsError::List(_)), "{again}");
    }

    /// **The three sentences a person is refused with name what was pressed**,
    /// and the two about a clash name the chord. A refusal with nothing in it
    /// would leave somebody pressing keys to find out which one was wrong.
    #[test]
    fn the_sentences_that_name_something_have_a_gap_for_it() {
        for (word, gap) in [
            (NOTHING_HELD, "key"),
            (SHIFT_IS_NOT_ENOUGH, "key"),
            (TAKEN, "chord"),
            (CLASH, "chord"),
            (KEPT_NOT_READ, "path"),
            (KEPT_NOT_UNDERSTOOD, "path"),
            (KEPT_NOT_UNDERSTOOD_AT, "line"),
            (KEPT_ANOTHER_FORMAT, "path"),
            (KEPT_UNKNOWN_KEY, "key"),
            (KEPT_NOT_WRITTEN, "path"),
            (KEPT_NOT_EXPRESSIBLE, "path"),
            (KEPT_NOT_REPLACED, "path"),
        ] {
            let phrase = word.phrase().unwrap();
            assert!(phrase.source().has(gap), "{}", word.named());
        }
        assert!(TAKEN.says().contains("{action}"));
    }

    /// A label has nothing to fill in, and a label with a gap in it would be a
    /// row in a picker with `{}` printed in it.
    #[test]
    fn a_label_names_nothing() {
        for word in [THE_AGENT, SUPER, PAGE_UP, THE_CLIPBOARD_COPIES] {
            let phrase = word.phrase().unwrap();
            assert!(phrase.source().gaps().is_empty(), "{}", word.named());
        }
    }

    /// **The words that cannot be translated from their own words carry a
    /// note.** All four modifiers do, because three of them are printed
    /// differently on the keyboards this will run on and the fourth says so;
    /// every key that prints a word does, because that is the whole reason it
    /// is a string at all.
    #[test]
    fn the_ones_a_translator_cannot_guess_carry_a_note() {
        for word in [
            SUPER,
            CTRL,
            ALT,
            SHIFT,
            SPACE,
            TAB,
            ENTER,
            ESCAPE,
            BACKSPACE,
            DELETE,
            INSERT,
            HOME,
            END,
            PAGE_UP,
            PAGE_DOWN,
            LEFT,
            RIGHT,
            UP,
            DOWN,
            PRINT,
            THE_AGENT,
            NEXT_WINDOW,
            NOTHING_HELD,
            TAKEN,
            CLASH,
        ] {
            assert!(word.note().is_some(), "{}", word.named());
        }
        assert!(
            HOME.note()
                .is_some_and(|note| note.contains("not the person's home folder")),
        );
    }

    /// **And so does every other word.** *Close the window* went without one
    /// until the settings plan's fourth task counted: a row in a list is short
    /// enough that a translator has nothing but the note to tell a window from
    /// an application.
    #[test]
    fn every_word_carries_a_note() {
        for word in EVERY_WORD {
            assert!(
                word.note().is_some_and(|note| !note.trim().is_empty()),
                "{}",
                word.named()
            );
        }
    }
}
