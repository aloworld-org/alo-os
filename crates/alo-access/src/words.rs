//! Every sentence this crate can say, and the notes a translator writes from.
//!
//! These are the sentences a person reads **while looking for the setting they
//! need**, sometimes without being able to see the screen, so they say what the
//! setting does rather than name a feature: *read the screen aloud*, not
//! *screen reader*, because somebody who has never used one is looking for the
//! first and not the second.

use alo_strings::Vocabulary;

pub use alo_strings::Word;

/// Read the screen aloud.
pub const SCREEN_READER: Word = Word::saying("access.screen-reader", "read the screen aloud")
    .noting(
        "A setting a person turns on. It starts the screen reader this machine ships with, which \
     reads what is on the screen and what the keyboard is on. Say it as what it does, because \
     somebody who has not used one before is looking for that rather than for its name.",
    );

/// Magnify what is under the pointer.
pub const MAGNIFIER: Word = Word::saying(
    "access.magnifier",
    "magnify what is under the pointer",
)
.noting(
    "A setting a person turns on. How much larger is a number shown beside this line rather than \
     inside it.",
);

/// Draw in high contrast.
pub const HIGH_CONTRAST: Word = Word::saying(
    "access.high-contrast",
    "use strong colours that are easier to read",
)
.noting(
    "A setting a person turns on. It replaces the machine's quiet colours with a palette of black \
     and white and one strong accent. Do not translate it as \"high contrast mode\" — nothing is \
     switched off, only the colours change.",
);

/// Draw text larger.
pub const LARGER_TEXT: Word = Word::saying("access.larger-text", "make all text larger").noting(
    "A setting a person turns on, which makes text half again as large everywhere. A person who \
     wants to choose a size themselves does that in the appearance settings; this is one switch \
     for somebody who cannot read the ordinary size.",
);

/// Move nothing that need not move.
pub const REDUCED_MOTION: Word =
    Word::saying("access.reduced-motion", "stop things sliding and fading").noting(
        "A setting a person turns on, for somebody who is made unwell by movement on a screen. \
     Nothing is removed — what would have slid appears instead.",
    );

/// A modifier held by pressing it.
pub const STICKY_KEYS: Word = Word::saying(
    "access.sticky-keys",
    "press keys one at a time instead of holding them together",
)
.noting(
    "A setting a person turns on, for somebody who cannot hold two keys at once. After it, a \
     modifier such as shift stays held until the next key is pressed.",
);

/// A key counts once it has been held.
pub const SLOW_KEYS: Word = Word::saying(
    "access.slow-keys",
    "ignore a key unless it is held for a moment",
)
.noting(
    "A setting a person turns on, so that a key brushed by accident does nothing. How long is a \
     number shown beside this line.",
);

/// The same key twice in a moment is one press.
pub const BOUNCE_KEYS: Word = Word::saying(
    "access.bounce-keys",
    "ignore the same key pressed twice quickly",
)
.noting(
    "A setting a person turns on, for a hand that repeats a key without meaning to. How long is a \
     number shown beside this line.",
);

/// Focus, always drawn.
pub const FOCUS_ALWAYS_VISIBLE: Word = Word::saying(
    "access.focus-always-visible",
    "always show where the keyboard is",
)
.noting(
    "A setting a person turns on. \"Where the keyboard is\" is the outline around whatever a key \
     would act on. Ordinarily it appears once somebody uses the keyboard; this draws it always.",
);

/// The screen where somebody signs in.
pub const SIGN_IN: Word = Word::saying("access.sign-in", "signing in")
    .noting("The screen where somebody signs in. Read aloud as the name of the whole screen.");

/// A list of the people who have an account on this machine.
pub const WHO_IS_SIGNING_IN: Word = Word::saying("access.who-is-signing-in", "who is signing in")
    .noting("A list of the people who have an account on this machine.");

/// Where a password is typed.
pub const THE_PASSWORD: Word = Word::saying(
    "access.the-password",
    "password",
)
.noting(
    "Where a password is typed. Never read back, and a reader says only that it is a password field.",
);

/// The button that signs the chosen person in.
pub const SIGN_IN_NOW: Word = Word::saying("access.sign-in-now", "sign in")
    .noting("The button that signs the chosen person in.");

/// The button at the sign-in screen that opens the settings in this crate, before anybody has an account.
pub const ACCESS_SETTINGS: Word = Word::saying(
    "access.settings-here",
    "settings for seeing, hearing and typing",
)
.noting(
    "The button at the sign-in screen that opens the settings in this crate, before anybody has an account. Somebody who needs one of those settings to use the machine must be able to reach it from here.",
);

/// The whole working area, read as the name of a window.
pub const THE_DESKTOP: Word = Word::saying("access.the-desktop", "the desktop")
    .noting("The whole working area, read as the name of a window.");

/// A list of what is open, which a person moves through with the keyboard.
pub const THE_WINDOWS_OPEN: Word =
    Word::saying("access.the-windows-open", "the windows that are open")
        .noting("A list of what is open, which a person moves through with the keyboard.");

/// The agent, reached without knowing a chord.
pub const ASK_THE_AGENT: Word = Word::saying("access.ask-the-agent", "ask the agent").noting(
    "A control on the desktop that opens the agent. It is here because a chord is not a road \
         for somebody who has never been told the chord: the agent answers to a key, and it must \
         also be somewhere the keyboard arrives at by pressing Tab.",
);

/// The launcher, reached the same way.
pub const THE_LAUNCHER: Word = Word::saying("access.the-launcher", "open something").noting(
    "A control in the dock that opens the launcher. Named for what a person wants rather than \
         for the thing — somebody looking for a program is looking to open something.",
);

/// The strip of applications a person starts things from.
pub const THE_DOCK: Word = Word::saying("access.the-dock", "the dock")
    .noting("The strip of applications a person starts things from.");

/// One entry in the dock.
pub const AN_APPLICATION: Word = Word::saying("access.an-application", "an application")
    .noting("One entry in the dock. The application's own name is read after this.");

/// The strip that shows what is running, what the agent is doing and what is leaving the machine.
pub const THE_STATUS_AREA: Word = Word::saying(
    "access.the-status-area",
    "what this machine is doing",
)
.noting(
    "The strip that shows what is running, what the agent is doing and what is leaving the machine.",
);

/// Announced the moment it changes, not found by looking.
pub const SOMETHING_IS_LEAVING: Word = Word::saying(
    "access.something-is-leaving",
    "something is leaving this machine",
)
.noting(
    "Announced the moment it changes, not found by looking. This is the indicator that makes the first law visible, so a person who cannot see the screen is told in words.",
);

/// Announced when it changes.
pub const THE_AGENT_IS_WORKING: Word =
    Word::saying("access.the-agent-is-working", "the agent is working")
        .noting("Announced when it changes. The agent is the assistant that acts on this machine.");

/// The name of the surface where a change waits for one approval.
pub const SOMETHING_IS_ASKED: Word = Word::saying(
    "access.something-is-asked",
    "the machine is asking you something",
)
.noting(
    "The name of the surface where a change waits for one approval. Read before the sentence itself.",
);

/// The sentence describing the change, written by the turn that asked.
pub const WHAT_THE_TURN_WROTE: Word = Word::saying(
    "access.what-the-turn-wrote",
    "what will happen if you approve",
)
.noting(
    "The sentence describing the change, written by the turn that asked. It is what the person approves, so it is read whole and never summarised.",
);

// **`access.say-no` and `access.approve-it` were retired on 2026-10-05**,
// deleted rather than left with a marker, under ADR 0068's fourth rule and for
// the reason `access.a-setting` was: keeping a key alive keeps its stale
// meaning reachable. The approval surface's two answers are now named by the
// words they are drawn with — `alo_approving::words::{NO, APPROVE}` — so there
// is one string per button instead of two that had to agree and never did.

/// The window listing what has happened on this machine.
pub const THE_RECORD: Word = Word::saying("access.the-record", "the record")
    .noting("The window listing what has happened on this machine.");

/// The list itself.
pub const WHAT_HAPPENED: Word =
    Word::saying("access.what-happened", "what has happened").noting("The list itself.");

/// One entry in the record.
pub const ONE_THING_THAT_HAPPENED: Word =
    Word::saying("access.one-thing-that-happened", "one thing that happened")
        .noting("One entry in the record. What it says is read after this.");

/// The settings window.
pub const SETTINGS: Word =
    Word::saying("access.settings", "settings").noting("The settings window.");

/// The list of settings.
pub const WHAT_CAN_BE_CHANGED: Word =
    Word::saying("access.what-can-be-changed", "what can be changed")
        .noting("The list of settings.");

/// The screen a person reaches when the machine they were running will not do.
pub const THE_RECOVERY_SCREEN: Word = Word::saying(
    "access.the-recovery-screen",
    "getting this machine started again",
)
.noting(
    "The name of the whole screen a person reaches when the desktop will not start. Say it as \
     what a person came here to do rather than as a name for the screen — somebody hearing it \
     has just watched their machine fail and is looking for a way on.",
);

/// The version of its own system this machine is running now.
pub const WHAT_IS_RUNNING: Word = Word::saying(
    "access.what-is-running",
    "the version of this machine you are running",
)
.noting(
    "Names the line that shows which version of its own system this machine started. Only the \
     name of the line: which version that is, is decided elsewhere and read after this.",
);

/// The version the one running took the place of.
pub const WHAT_IT_REPLACED: Word =
    Word::saying("access.what-it-replaced", "the version it replaced").noting(
        "Names the line that shows which version the one running took the place of. Only the \
         name of the line: which version that is, is decided elsewhere and read after this.",
    );

/// The list of what a person can choose when the machine will not start.
pub const THE_CHOICES: Word = Word::saying("access.the-choices", "what you can choose").noting(
    "The list of choices on the screen a person reaches when the desktop will not start. Nothing \
     in it is chosen for them.",
);

/// Going back at the next restart.
pub const GO_BACK_AT_THE_NEXT_RESTART: Word = Word::saying(
    "access.go-back-at-the-next-restart",
    "go back the next time this machine starts",
)
.noting(
    "One of the two moments going back can happen at, named as a control a person moves to. It \
     leaves the machine running as it is until somebody restarts it.",
);

/// Going back now, which restarts the machine.
pub const GO_BACK_NOW: Word = Word::saying(
    "access.go-back-now",
    "go back now, restarting this machine",
)
.noting(
    "The other of the two moments, named as a control a person moves to. Say the restarting part \
     — it is what tells somebody who cannot see the screen that choosing this takes the machine \
     away from under them.",
);

/// The first of a window's three controls, which opens its window panel.
///
/// **The owner's specification of 2026-11-09**
/// (`docs/design/the-window-controls.md`): an icon with no word on it, whose
/// tooltip and accessible name are *Window actions*. The panel it opens holds
/// placement, full screen and what follows them.
///
/// In this crate and not `alo-shell`'s because `alo-saying` collects this
/// crate and not that one, so a word declared there would be a string a person
/// sees that no translator can reach — `tree`'s
/// `EVERY_WORD_ANOTHER_CRATES_SURFACE_SAYS` says the same of every word here.
pub const WINDOW_ACTIONS: Word = Word::saying("access.window-actions", "Window actions").noting(
    "The name and tooltip of a button on every window's title band, drawn as an icon with no \
     word. Pressing it opens a small panel of things to do with that window: put it on the left \
     or right half, maximise it, make it full screen. A short noun phrase, not an instruction.",
);

/// The second, which puts the window aside.
pub const MINIMISE: Word = Word::saying("access.minimise", "Minimise").noting(
    "The name and tooltip of a button on every window's title band, drawn as a short line. It puts \
     the window away into the panel at the side of the screen without closing it. One word, the \
     same word the person sees everywhere for this.",
);

/// The third, which asks the window to close.
pub const CLOSE: Word = Word::saying("access.close", "Close").noting(
    "The name and tooltip of a button on every window's title band, drawn as a cross. It asks this \
     one window to close; the application may ask about unsaved work first. One word.",
);

/// The heading of the panel Window actions opens, and what a reader is told
/// on arriving in it.
pub const THE_WINDOW_PANEL: Word = Word::saying("access.the-window-panel", "Window").noting(
    "The heading at the top of the small panel a window's Window actions button opens, and what a \
     screen reader says on entering it. It means this window, the one the panel belongs to. One \
     word.",
);

/// The placement choice that makes the window fill the screen.
pub const MAXIMISE: Word = Word::saying("access.maximise", "Maximise").noting(
    "A choice in the window panel, under a small picture of a window filling a screen. The window \
     grows to fill the screen, and its title band and the Dock stay. While the window is maximised \
     the same choice reads Restore instead. One word.",
);

/// The same choice, while the window is maximised.
pub const RESTORE: Word = Word::saying("access.restore", "Restore").noting(
    "The choice that reads Maximise, while the window already is maximised: it puts the window back \
     to the size and place it had before. One word.",
);

/// The choice that makes the window cover the whole display.
pub const FULL_SCREEN: Word = Word::saying("access.full-screen", "Full screen").noting(
    "A row in the window panel. The window covers the whole display, and its title band, the Dock \
     and the side panel give way to it. Different from Maximise, which keeps them. While the window \
     is full screen the row reads Exit full screen.",
);

/// The same choice, while the window is full screen.
pub const EXIT_FULL_SCREEN: Word = Word::saying("access.exit-full-screen", "Exit full screen")
    .noting(
        "The row that reads Full screen, while the window already is: it puts the window back the \
         way it was before, maximised if it was maximised.",
    );

/// The placement choice that puts the window on the left half.
pub const LEFT: Word = Word::saying("access.left", "Left").noting(
    "A choice in the window panel, under a small picture of a window filling the left half of a      screen. The window moves to the left half; no other window moves. One word.",
);

/// The placement choice that puts the window on the right half.
pub const RIGHT: Word = Word::saying("access.right", "Right").noting(
    "A choice in the window panel, under a small picture of a window filling the right half of a      screen. The window moves to the right half; no other window moves. One word.",
);

/// Left third in the window layout menu.
pub const TILE_LEFT_THIRD: Word = Word::saying("access.tile-left-third", "Left third")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Left third · preview in the window layout menu.
pub const TILE_LEFT_THIRD_PREVIEW: Word =
    Word::saying("access.tile-left-third-preview", "Left third · preview")
        .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Middle third in the window layout menu.
pub const TILE_MIDDLE_THIRD: Word = Word::saying("access.tile-middle-third", "Middle third")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Middle third · preview in the window layout menu.
pub const TILE_MIDDLE_THIRD_PREVIEW: Word =
    Word::saying("access.tile-middle-third-preview", "Middle third · preview")
        .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Right third in the window layout menu.
pub const TILE_RIGHT_THIRD: Word = Word::saying("access.tile-right-third", "Right third")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Right third · preview in the window layout menu.
pub const TILE_RIGHT_THIRD_PREVIEW: Word =
    Word::saying("access.tile-right-third-preview", "Right third · preview")
        .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Top left in the window layout menu.
pub const TILE_TOP_LEFT: Word = Word::saying("access.tile-top-left", "Top left")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Top left · preview in the window layout menu.
pub const TILE_TOP_LEFT_PREVIEW: Word =
    Word::saying("access.tile-top-left-preview", "Top left · preview")
        .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Top right in the window layout menu.
pub const TILE_TOP_RIGHT: Word = Word::saying("access.tile-top-right", "Top right")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Top right · preview in the window layout menu.
pub const TILE_TOP_RIGHT_PREVIEW: Word =
    Word::saying("access.tile-top-right-preview", "Top right · preview")
        .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Bottom left in the window layout menu.
pub const TILE_BOTTOM_LEFT: Word = Word::saying("access.tile-bottom-left", "Bottom left")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Bottom left · preview in the window layout menu.
pub const TILE_BOTTOM_LEFT_PREVIEW: Word =
    Word::saying("access.tile-bottom-left-preview", "Bottom left · preview")
        .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Bottom right in the window layout menu.
pub const TILE_BOTTOM_RIGHT: Word = Word::saying("access.tile-bottom-right", "Bottom right")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Bottom right · preview in the window layout menu.
pub const TILE_BOTTOM_RIGHT_PREVIEW: Word =
    Word::saying("access.tile-bottom-right-preview", "Bottom right · preview")
        .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// Fit all in the window layout menu.
pub const TILE_FIT_ALL: Word = Word::saying("access.tile-fit-all", "Fit all")
    .noting("Window menu placement or canvas command, also spoken by the screen reader.");
/// A tile cannot accommodate this window.
pub const TILE_TOO_SMALL: Word =
    Word::saying("access.tile-too-small", "This window needs more room")
        .noting("The requested tile cannot fit the window at its minimum size.");

/// What the outline of where Left would put a window says, before anything
/// moves.
pub const LEFT_HALF_PREVIEW: Word = Word::saying("access.left-half-preview", "Left half · preview")
    .noting(
        "Written in the corner of an outline drawn on the screen while the person points at Left          in the window panel, and said by a screen reader: the outline is where the window would          go, and nothing has moved yet. The dot separates two short parts.",
    );

/// The same, for Right.
pub const RIGHT_HALF_PREVIEW: Word =
    Word::saying("access.right-half-preview", "Right half · preview").noting(
        "Written in the corner of an outline drawn on the screen while the person points at Right          in the window panel, and said by a screen reader: the outline is where the window would          go, and nothing has moved yet. The dot separates two short parts.",
    );

/// What the outline says, and a reader is told, where the window cannot fit
/// in that half.
pub const NO_ROOM_IN_HALF: Word = Word::saying(
    "access.no-room-in-half",
    "This window needs more room than half the screen",
)
.noting(
    "Written in the outline of where Left or Right would put a window, and said by a screen      reader, when the application says it cannot be made that small. Choosing it then changes      nothing.",
);

/// The field in the window panel where a person asks alo about this window
/// (`docs/design/the-window-controls.md`, `11:76`, and the owner's ruling of
/// 2026-11-11 that it is typed in rather than opening another window).
///
/// **A new key, not a rewording** (ADR 0068): it replaced
/// `access.help-with-this-window`, a choice that opened a box elsewhere, and a
/// correct translation of that would name the wrong thing here.
pub const ASK_ABOUT_THIS_WINDOW: Word =
    Word::saying("access.ask-about-this-window", "Ask about this window…").noting(
        "The prompt in a one-line box in the small panel a window's Window actions button opens, \
         after the word alo. The person types a request to alo, the assistant, about this \
         window, and Enter sends it. It is also the name a screen reader gives the box. Typing \
         asks nothing until Enter. Not shown while the person has switched AI off. Keep the \
         ellipsis, which says something is to be typed.",
    );

/// The button on the band alo draws across a window it is working in, which
/// stops that work (`11:175`).
pub const STOP: Word = Word::saying("access.stop", "Stop").noting(
    "A button on the band shown across the foot of a window while alo, the assistant, is working \
     in it. Pressing it stops alo's work; what alo already did stays done and is not undone. One \
     word, an instruction.",
);

/// Every string this crate can say, in the order this file declares them.
pub const EVERY_WORD: [Word; 67] = [
    SCREEN_READER,
    MAGNIFIER,
    HIGH_CONTRAST,
    LARGER_TEXT,
    REDUCED_MOTION,
    STICKY_KEYS,
    SLOW_KEYS,
    BOUNCE_KEYS,
    FOCUS_ALWAYS_VISIBLE,
    SIGN_IN,
    WHO_IS_SIGNING_IN,
    THE_PASSWORD,
    SIGN_IN_NOW,
    ACCESS_SETTINGS,
    THE_DESKTOP,
    THE_WINDOWS_OPEN,
    ASK_THE_AGENT,
    THE_LAUNCHER,
    THE_DOCK,
    AN_APPLICATION,
    THE_STATUS_AREA,
    SOMETHING_IS_LEAVING,
    THE_AGENT_IS_WORKING,
    SOMETHING_IS_ASKED,
    WHAT_THE_TURN_WROTE,
    THE_RECORD,
    WHAT_HAPPENED,
    ONE_THING_THAT_HAPPENED,
    SETTINGS,
    WHAT_CAN_BE_CHANGED,
    THE_RECOVERY_SCREEN,
    WHAT_IS_RUNNING,
    WHAT_IT_REPLACED,
    THE_CHOICES,
    GO_BACK_AT_THE_NEXT_RESTART,
    GO_BACK_NOW,
    WINDOW_ACTIONS,
    MINIMISE,
    CLOSE,
    THE_WINDOW_PANEL,
    MAXIMISE,
    RESTORE,
    FULL_SCREEN,
    EXIT_FULL_SCREEN,
    LEFT,
    RIGHT,
    TILE_LEFT_THIRD,
    TILE_LEFT_THIRD_PREVIEW,
    TILE_MIDDLE_THIRD,
    TILE_MIDDLE_THIRD_PREVIEW,
    TILE_RIGHT_THIRD,
    TILE_RIGHT_THIRD_PREVIEW,
    TILE_TOP_LEFT,
    TILE_TOP_LEFT_PREVIEW,
    TILE_TOP_RIGHT,
    TILE_TOP_RIGHT_PREVIEW,
    TILE_BOTTOM_LEFT,
    TILE_BOTTOM_LEFT_PREVIEW,
    TILE_BOTTOM_RIGHT,
    TILE_BOTTOM_RIGHT_PREVIEW,
    TILE_FIT_ALL,
    TILE_TOO_SMALL,
    LEFT_HALF_PREVIEW,
    RIGHT_HALF_PREVIEW,
    NO_ROOM_IN_HALF,
    ASK_ABOUT_THIS_WINDOW,
    STOP,
];

/// Why this crate's own list could not be declared.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum WordsError {
    /// A word that is not a phrase.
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
pub fn access_words() -> Result<Vocabulary, WordsError> {
    let mut vocabulary = Vocabulary::empty();
    declare_into(&mut vocabulary)?;
    Ok(vocabulary)
}

/// Put every sentence this crate says into a vocabulary somebody else holds.
///
/// # Errors
/// [`WordsError`] where the vocabulary already has one of these keys.
pub fn declare_into(vocabulary: &mut Vocabulary) -> Result<(), WordsError> {
    for word in EVERY_WORD {
        vocabulary.says(word.phrase()?)?;
    }
    Ok(())
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use crate::setting::Setting;

    /// **Every setting has a sentence, and no two share one.**
    #[test]
    fn every_setting_says_what_it_does_in_words_of_its_own() {
        let vocabulary = access_words().unwrap();
        // **Every word this crate declares is a name the tree says**, since
        // the tree began naming each setting by its own word. It was a sum of
        // two disjoint lists until 2026-09-30, when the settings' words stopped
        // being outside the tree — so this is an identity now, which is the
        // stronger claim: a word declared and never said would fail it.
        //
        // It is still an identity after ADR 0089, and it is now one side of
        // the tree rather than all of it: three controls are named by
        // `alo_shortcuts::Action::word` and counted by
        // `EVERY_NAME_A_READER_SAYS_IN_ANOTHER_CRATES_WORDS`. A word of ours
        // that nothing says still fails here.
        // **A sum of two now.** Every word here is said somewhere - most by
        // this crate's own tree, and two by another crate's surface, which is
        // what `EVERY_WORD_ANOTHER_CRATES_SURFACE_SAYS` counts. A word
        // declared and said by nothing still fails, which is the claim worth
        // keeping; what no longer fails is a word of ours that another crate
        // says, and that case had to be told apart from the first or the
        // obvious repair would be to move the word somewhere `alo-saying`
        // cannot collect it.
        assert_eq!(
            EVERY_WORD.len(),
            crate::tree::EVERY_NAME_A_READER_SAYS
                + crate::tree::EVERY_WORD_ANOTHER_CRATES_SURFACE_SAYS,
            "a word was added to this crate and nothing says it"
        );
        for setting in Setting::ALL {
            let word = setting.word();
            assert!(
                EVERY_WORD.iter().any(|every| every.key() == word.key()),
                "{setting:?} says something this crate does not declare"
            );
            assert!(vocabulary.phrase(&word.key()).is_some(), "{setting:?}");
        }
        let mut keys: Vec<String> = EVERY_WORD
            .iter()
            .map(|word| word.key().to_string())
            .collect();
        keys.sort();
        keys.dedup();
        assert_eq!(
            keys.len(),
            EVERY_WORD.len(),
            "two settings share a sentence"
        );
    }

    /// **No sentence names a disability**, and none says *mode*: a person is
    /// reading a list of what the machine can do, not a diagnosis.
    #[test]
    fn no_sentence_names_a_person_or_calls_itself_a_mode() {
        for word in EVERY_WORD {
            let said = format!("{} {}", word.says(), word.note().unwrap_or_default());
            for never in [
                "disabled", "impair", "handicap", "blind", "deaf", "sufferer",
            ] {
                assert!(
                    !said.to_lowercase().contains(never),
                    "{}: {never}",
                    word.key()
                );
            }
            assert!(
                !word.says().to_lowercase().contains("mode"),
                "{}",
                word.key()
            );
        }
    }
}
