//! **The acting half of the application verbs**: the door the compositor
//! serves and `alo-agentd` asks.
//!
//! `alo-applications` decides all four — `open`, `focus`, `arrange`, `close` —
//! and stops one step short, in its own words: *it opens nothing, focuses
//! nothing and closes nothing: that is the acting half, it is Wayland and
//! D-Bus, and it is not this crate's.* This is that half's door.
//!
//! [ADR 0108](../../../docs/decisions/0108-the-compositor-carries-an-application-verb-out-and-needs-no-token-to.md)
//! is the shape and the argument, and
//! [`application-door.md`](../../../docs/contracts/application-door.md) is the
//! published surface — the path, the modes and the wire. **That document is
//! what a compositor somebody else writes is held to**, so a change here that
//! is not in it is a change nobody outside can see.
//!
//! # Why there is a door at all
//!
//! The capability model is in `alo-agentd` and the windows are in the
//! compositor. Nothing else is in the way: the compositor already starts an
//! application over the bus and already activates, switches and closes windows.
//!
//! # And why no token crosses it
//!
//! `alo-broker` demands five words and an HMAC because it runs as **root**: a
//! root service must not act because a person's process said so. **The
//! compositor runs as the person**, and asking it to close a window is
//! something any of the person's processes can already do, so a door admitting
//! the person's own uid hands out nothing they did not have.
//!
//! **And the agent cannot reach it.** The person and the agent are two Unix
//! logins (`docs/contracts/daemon-protocol.md`), and the daemon refuses to
//! start where they are one. A door admitting only the person therefore admits
//! the daemon and refuses the agent — decided by the kernel, with nothing on
//! the wire taking part.
//!
//! So the authority an application verb runs under is the **turn's**, checked
//! where every other verb's is. This door is a hand, never a second judge.
//!
//! # What is here and what is not
//!
//! | | |
//! |---|---|
//! | [`Acting`] | The closed list: what may be asked of a window |
//! | [`Request`], [`Answer`] | One line in, one line out |
//! | [`NotRead`], [`NotActed`] | Why a line is not a request, and why a request did nothing |
//! | [`ToOpenALink`] | The portal asking for an application to be started with a link a person followed |
//! | [`ToAnswerAFileChooser`], [`AnsweredTheChooser`] | alo answering the file chooser that is up with a file the person approved, and what the desktop did |
//! | [`ToChooseAFile`], [`ChoseAFile`] | The portal asking the person to choose a file to open, or a place to save one, and what they chose |
//! | [`ToOpenAFile`], [`Opened`] | alo asking for a file to be opened in an application the person named, and where it opened |
//! | [`said_on_the_log`] | The sentences the desktop writes on its log for those acts, which a walk reads |
//!
//! Not here: the socket, the compositor's windows, and the authority. The
//! socket is `alo-shell`'s to listen on and `alo-agentd`'s to connect to —
//! this crate is portable and names no path. The windows are the compositor's.
//! The authority is the turn's.
//!
//! # `arrange` is not here, and that is deliberate
//!
//! `open`, `focus` and `close` are a window named and a thing done. `arrange`
//! takes a **where** — a half, a side, a whole screen — and where a window goes
//! is `alo-arranging`'s and the design's rather than this door's. Putting it in
//! the first pass would tangle proving the road with deciding a layout.
#![forbid(unsafe_code)]

mod a_key;
pub mod acting;
pub mod alos_tree;
pub mod answer;
pub mod answering_a_file_chooser;
pub mod choosing_a_file;
pub mod choosing_a_link;
pub mod clicking;
pub mod counting;
pub mod front;
pub mod opening_a_file;
pub mod opening_a_link;
pub mod picturing;
pub mod request;
pub mod said_in_settings;
pub mod said_in_the_market;
pub mod said_of_a_band;
pub mod said_of_publishing;
pub mod said_on_the_log;
pub mod typing_into;
pub mod where_alo_may_work;
pub mod working_in;

pub use acting::Acting;
pub use alos_tree::{WhereAlosTreeIs, is_alo_tree};
pub use answer::{Answer, NotActed};
pub use answering_a_file_chooser::{
    ALO_CHOOSES_FILE, AnsweredTheChooser, NotAnAnswer, ToAnswerAFileChooser,
};
pub use choosing_a_file::{
    CHOOSE_FILE, ChoseAFile, NotAFileToChoose, THE_LONGEST_NAME, ToChoose, ToChooseAFile,
    is_a_name, is_a_whole_path,
};
pub use choosing_a_link::{CHOOSE_LINK, Chose, NotALinkToChoose, ToChooseALink};
pub use clicking::{CLICK_AT, Clicked, NotToClick, ToClick};
pub use counting::{Begun, Counted, NotACount, ToCount};
pub use front::{InFront, is_front};
pub use opening_a_file::{NotAFileToOpen, OPEN_FILE, Opened, ToOpenAFile};
pub use opening_a_link::{NotALinkToOpen, OPEN_LINK, ToOpenALink};
pub use picturing::{NotToPicture, PICTURE_OF, Pictured, ToPicture};
pub use request::{NotRead, Request};
pub use typing_into::{
    AKey, MAY_TYPE_INTO, NotToType, PRESS_IN, SAVE_IN, TYPE_INTO, ToType, Typed,
    the_first_untypable,
};
pub use where_alo_may_work::{alo_may_work_in_their_window, has_a_copy_of_its_own};
pub use working_in::{NotToWorkIn, ToWorkIn, Where, Worked, Working};
