//! **`open_file_in_application`**: from *the person approved "open hello.txt in
//! VSCodium"* to *hello.txt is open in VSCodium*.
//!
//! *The owner, 2026-11-14: "Yes, add it."* The order, and why each step is
//! where it is:
//!
//! 1. **The application: granted, and here** — `alo_applications::Reaching`, in
//!    that order, so an ungranted application is refused exactly as one that is
//!    not installed would be.
//! 2. **The file: granted, there, and where it really leads granted too** —
//!    `alo_files::Touching`, the file verbs' own three questions. At full access
//!    the grants permit any file the person's account can open (ADR 0149), and
//!    that is decided where every grant is, not here.
//! 3. **The line**: the application's identifier and the file's **real** path,
//!    the one the grants were asked about — never the path the call arrived
//!    with. A path the line cannot carry is refused by name.
//! 4. **Ask the door**, which answers where it opened — alo's own copy at the
//!    default, the person's own window where they chose that — or why nothing
//!    did, and turn that into the person's own words.
//! 5. **Wait for its window to come in front** with the keyboard, for at most
//!    [`IN_FRONT_WITHIN`], asking only `may-type-into` — so a typing that
//!    follows finds the editor rather than a window not yet drawn.
//!
//! **Every refusal is written down, and every one means nothing was opened.**
//! An opening that happened is a change that **ran**, and the record says
//! where it opened.
//!
//! # Where it opens is not decided here
//!
//! The desktop reads the person's own setting at the moment it opens
//! (`alo_acting::opening_a_file`), as it does for working in an application;
//! nothing this crate sends can choose the person's window over alo's copy.
//!
//! **No indicator line and no boundary**, for `crate::acting_on_an_application`'s
//! reasons: nothing here leaves the machine, and what the desktop starts is the
//! person's installed application under their own session. What an
//! application sends once it is open is the indicator's to show on the
//! desktop's side (ADR 0143 Q6), not this executor's.
//!
//! **What the answer carries does leave, with an online model.** Since
//! 2026-11-15 the answer says where typing into the file goes: the name and
//! the window's title, read from alo's copy or, at full access, from
//! a focused Text Editor document with the requested title
//! (`where_it_types`). That answer is part of the next question the model is
//! asked, so with an online provider it leaves the machine inside that
//! question, under the indicator like the rest of it; with a local model it
//! stays here. It is on the record (`words::IT_TYPES_INTO`).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use alo_acting::{Opened, ToOpenAFile};
use alo_applications::{NotInstalled, Reaching, words};
use alo_capability::{Authorised, Grants, Refused};
use alo_files::Touching;
use alo_record::Entry;
use alo_strings::{Filling, Said, Strings, Word};

use crate::machine::Machine;
use crate::refusing::NotDone;
use crate::the_door_the_compositor_serves::NotAtTheDoor;

/// A file opened in an application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AFileOpened {
    /// The application, by its identifier.
    application: String,
    /// The file, as it really is on this machine.
    file: PathBuf,
    /// Where it opened: alo's own copy, or the person's own window.
    in_alos_copy: bool,
    /// An independent application response matched the requested file.
    confirmed: bool,
    /// Where text typed into it goes — the name the typing verb takes and the
    /// window's title — where the window could be read once it was in front.
    types_into: Option<(String, String)>,
}

impl AFileOpened {
    /// Whether a read-only application query confirmed this exact path.
    #[must_use]
    pub const fn confirmed(&self) -> bool {
        self.confirmed
    }

    /// **Where text typed into it goes**: the name `accessible.type_text`
    /// takes for it and its window's title, read once its window was in
    /// front. [`None`] where it could not be read in time; nothing is guessed.
    #[must_use]
    pub fn types_into(&self) -> Option<(&str, &str)> {
        self.types_into
            .as_ref()
            .map(|(name, window)| (name.as_str(), window.as_str()))
    }

    /// The application it opened in, by its identifier.
    #[must_use]
    pub fn application(&self) -> &str {
        &self.application
    }

    /// The file, as it really is on this machine.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Whether it opened in alo's own copy rather than the person's window.
    #[must_use]
    pub const fn in_alos_copy(&self) -> bool {
        self.in_alos_copy
    }
}

/// Carry out one approved `open_file_in_application`.
///
/// Answers the record's entry and what happened, as every executor here does:
/// **a refusal is written down exactly as an execution is**.
pub(crate) fn opening_a_file_in_an_application(
    machine: &mut Machine<'_>,
    authorised: Authorised,
    grants: &Grants,
) -> (Entry, Result<AFileOpened, NotDone>) {
    let strings = machine.strings();
    let at = authorised.at();
    let agent = authorised.under().clone();
    let call = authorised.call().clone();
    let refused = |said: Said| {
        let refused = Refused::worded_elsewhere(call.clone(), said);
        let entry = Entry::refused(&refused, &agent, strings, at);
        (entry, Err(NotDone::Refused(refused)))
    };

    // Step 1. The application: granted, and here.
    let reaching = match Reaching::of(
        authorised,
        grants,
        &machine.the_applications_installed_now(),
        strings,
    ) {
        Ok(reaching) => reaching,
        Err(why) => {
            let entry = Entry::refused(&why, &agent, strings, at);
            return (entry, Err(NotDone::Refused(why)));
        }
    };
    let Some(application) = reaching.application("application").cloned() else {
        // The verb declares the argument and `Reaching` found every application
        // the call named, so this is a declaration and an executor having
        // drifted apart. Said rather than unwrapped.
        return refused(said_about(
            strings,
            words::COULD_NOT_ASK,
            "this application",
            "",
        ));
    };
    let identifier = application.identifier().to_owned();
    // **Named as a person calls it** in every sentence below; the identifier
    // stays what is asked of the door and what the answer carries.
    let named = machine.what_a_person_calls(&identifier);

    // Step 2. The file: granted, there, and really where the grant is.
    let touching = match Touching::of_looking_in(
        reaching.into_authorised(),
        grants,
        machine.resolving(),
        strings,
        machine.the_persons_home(),
    ) {
        Ok(touching) => touching,
        Err(why) => {
            let entry = Entry::refused(&why, &agent, strings, at);
            return (entry, Err(NotDone::Refused(why)));
        }
    };
    let Some(file) = touching
        .real("path")
        .map(|real| real.as_path().to_path_buf())
    else {
        return refused(said_about(strings, words::COULD_NOT_ASK, &named, ""));
    };
    let shown = file.display().to_string();
    let authorised = touching.into_authorised();

    // Step 3. The line, with the real path in it.
    // Only the daemon chooses the narrower launch after both grants passed.
    let asked = if identifier == alo_adapters::text_editor::APPLICATION
        && !grants.has_full_access(&agent)
    {
        ToOpenAFile::scoped_note(application, &file)
    } else {
        ToOpenAFile::with(application, &file)
    };
    let Some(asked) = asked else {
        return refused(said_about(
            strings,
            words::NOT_A_FILE_TO_HAND_OVER,
            &named,
            &shown,
        ));
    };

    // Step 4. Ask the door, and say what happened in the person's own words.
    let answered = match machine.at_the_compositors_door() {
        Some(door) => door.open_with_evidence(&asked),
        None => Err(NotAtTheDoor::NoCompositor),
    };
    let confirmed = matches!(answered, Ok((_, true)));
    let why = match answered.map(|(opened, _)| opened) {
        Ok(opened @ (Opened::InAlosCopy | Opened::InTheirWindow | Opened::Standalone(_))) => {
            // Standalone launches already waited while the daemon held the
            // original descriptor. Never start a second focus deadline.
            let ready = !matches!(opened, Opened::Standalone(_))
                && machine
                    .at_the_compositors_door()
                    .is_some_and(|door| in_front_or_not_yet_there(door, asked.application()));
            let types_into = match opened {
                Opened::InAlosCopy => where_it_types(machine, &identifier, &file),
                Opened::InTheirWindow
                    if editor_lookup_allowed(
                        &identifier,
                        grants.has_full_access(&agent),
                        ready,
                    ) =>
                {
                    focused_editor_target(machine, &file)
                }
                _ => None,
            };
            let where_it_opened = if matches!(opened, Opened::InAlosCopy) {
                words::OPENED_IN_ALOS_COPY
            } else {
                words::OPENED_IN_THEIR_WINDOW
            };
            let mut told = vec![said_about(strings, where_it_opened, &named, &shown)];
            // **And what was read of the window is on the record**, as every
            // read is: its title and the name typing goes into.
            if let Some((name, window)) = &types_into {
                told.push(strings.say(
                    &words::IT_TYPES_INTO.key(),
                    &Filling::of("name", name.clone()).and("window", window.clone()),
                ));
            }
            let entry = Entry::ran(&authorised, strings).telling(&told);
            return (
                entry,
                Ok(AFileOpened {
                    application: identifier,
                    file,
                    in_alos_copy: matches!(opened, Opened::InAlosCopy),
                    confirmed,
                    types_into,
                }),
            );
        }
        Ok(Opened::NotInstalled) => {
            return refused(NotInstalled::wanting(&identifier).said(strings));
        }
        Ok(Opened::NoCopyOfItsOwn) => {
            return refused(strings.say(
                &alo_capability::words::NO_COPY_OF_ITS_OWN.key(),
                &Filling::of("application", named.clone()),
            ));
        }
        Ok(Opened::TakesNoFile) => words::TAKES_NO_FILE,
        Ok(Opened::CouldNotStart) => words::COULD_NOT_START_WITH_IT,
        // **A door that is not there and one that would not answer read the
        // same to a person**: nothing was opened. Which it was is a log's.
        Err(_) => words::COULD_NOT_ASK,
    };
    refused(said_about(strings, why, &named, &shown))
}

/// How long an opened file's window is waited for, in front with the keyboard,
/// before the opening is answered: a cold start of an Electron editor from a
/// Flatpak takes seconds.
pub const IN_FRONT_WITHIN: Duration = Duration::from_secs(60);

/// The first wait between two asks whether it is in front yet.
const THE_FIRST_WAIT: Duration = Duration::from_millis(250);

/// The longest wait between two asks.
const THE_LONGEST_WAIT: Duration = Duration::from_secs(2);

/// **How long to wait after the `asks`-th ask, from one**: a quarter of a
/// second, doubling, never more than two. A window that comes at once is
/// noticed as quickly as before; one that takes ten seconds is asked about
/// eight times rather than forty, each ask a line on the desktop's journal
/// (run 44069105568: 59 lines in ten seconds while Loupe's window came).
pub(crate) fn the_wait_after(asks: u32) -> Duration {
    let doublings = asks.saturating_sub(1).min(8);
    THE_FIRST_WAIT
        .saturating_mul(1_u32 << doublings)
        .min(THE_LONGEST_WAIT)
}

/// **Wait until the window the file opened in is the one alo may type into**,
/// in front with the keyboard, for at most [`IN_FRONT_WITHIN`].
///
/// The desktop answers `open-file` when it has started the copy, which is
/// before its window exists, and brings that window in front only when it
/// comes (`alo_shell`'s `a_file_alo_opened_comes_in_front`). A turn that went
/// on at once would look for the editor in a window not yet drawn and be told
/// *no field of that name*. So this asks the compositor `may-type-into` — which
/// sends nothing — while it answers *not in front*, the one answer that means
/// *not there yet*. Any other answer ends the wait at once: yes, or a reason
/// the typing that follows will say in its own words.
pub fn in_front_or_not_yet_there(
    door: &mut dyn crate::TheDoorTheCompositorServes,
    application: &alo_applications::Application,
) -> bool {
    let until = Instant::now() + IN_FRONT_WITHIN;
    let asked = alo_acting::ToType::Check {
        application: application.clone(),
    };
    let mut asks: u32 = 0;
    let mut answer = door.typing(&asked, "");
    while should_poll_again(&answer, Instant::now(), until) {
        asks = asks.saturating_add(1);
        std::thread::sleep(the_wait_after(asks));
        answer = door.typing(&asked, "");
    }
    matches!(answer, Ok(alo_acting::Typed::MayType))
}

/// Only a transient focus miss strictly before the deadline warrants another probe.
fn should_poll_again(
    answer: &Result<alo_acting::Typed, NotAtTheDoor>,
    now: Instant,
    until: Instant,
) -> bool {
    matches!(answer, Ok(alo_acting::Typed::NotInFront)) && now < until
}

/// Text Editor has no private copy. The compositor checks the person's
/// window preference. A hint never grants the separate typing or save call.
fn editor_lookup_allowed(application: &str, full_access: bool, ready: bool) -> bool {
    matches!(
        (application, full_access, ready),
        (alo_adapters::text_editor::APPLICATION, true, true)
    )
}

/// Inspect one complete editor tree under a single accessibility bus owner.
fn focused_editor_target(machine: &mut Machine<'_>, file: &Path) -> Option<(String, String)> {
    use alo_adapters::places_for_text::{document_places, why_typing_refuses};
    let name = file.file_name()?.to_str()?;
    let home = machine.the_persons_home().map(Path::to_owned);
    let tree = machine.the_windows_on_the_screen()?.opening().ok()?;
    let editor = alo_adapters::text_editor::APPLICATION;
    let mut running = tree
        .applications()
        .ok()?
        .into_iter()
        .filter(|app| app.is.as_deref() == Some(editor));
    let owner = running.next()?.at.holder;
    if running.next().is_some() {
        return None;
    }
    let places = document_places(tree.as_ref(), editor, &owner).ok()?;
    let place = focused_document(&places, file, home.as_deref())?;
    why_typing_refuses(tree.as_ref(), &place.at, place.role, &place.states)
        .is_none()
        .then(|| (name.to_owned(), place.window.clone()))
}

/// Never send an unrelated window title to the model. A title is a field
/// hint only. It cannot confirm a path or prove that a save succeeded.
fn focused_document<'a>(
    places: &'a [alo_adapters::places_for_text::APlaceForText],
    file: &Path,
    home: Option<&Path>,
) -> Option<&'a alo_adapters::places_for_text::APlaceForText> {
    use alo_adapters::places_for_text::{is_meant_by, is_one_line};
    let name = file.file_name()?.to_str()?;
    let mut candidates = places.iter().filter(|place| is_meant_by(place, name));
    let place = candidates.next()?;
    if candidates.next().is_some()
        || !place.has_the_keyboard()
        || is_one_line(place.role, &place.states)
    {
        return None;
    }
    if place.window == name || place.window.strip_suffix(" — Text Editor") == Some(name) {
        return Some(place);
    }
    // GNOME Text Editor 50.1 transform_window_title includes the folder.
    // Compare the entire generated title. Never accept another directory
    // because its document happens to have the requested basename.
    let parent = file.parent()?;
    let title = |folder: &str| format!("{name} ({folder}) - Text Editor");
    if place.window == title(parent.to_str()?) {
        return Some(place);
    }
    let relative = parent.strip_prefix(home?).ok()?.to_str()?;
    (place.window == title(&format!("~/{relative}"))).then_some(place)
}

/// **Where text typed into `file`, just opened in `application`, goes**
/// (the owner, 2026-11-15, relayed: option A). The window is read
/// through the same tree a read opens and for this question only, and the
/// name offered is the file's, only where typing with it would reach exactly
/// one place (`alo_adapters::places_for_text::where_a_file_is_typed_into`).
/// Nothing where there is no tree, the window could not be read, or no one
/// place is meant: the answer then says what it said before.
fn where_it_types(
    machine: &mut Machine<'_>,
    application: &str,
    file: &std::path::Path,
) -> Option<(String, String)> {
    let file_name = file.file_name()?.to_str()?.to_owned();
    let windows = machine.the_windows_on_the_screen()?;
    await_document(
        application,
        || {
            let tree = windows.opening().ok()?;
            Some(alo_adapters::places_for_text::where_a_file_is_typed_into(
                tree.as_ref(),
                application,
                &file_name,
            ))
        },
        std::thread::sleep,
    )
}

/// A running VSCodium can focus its previous tab before loading the file.
/// Only refresh the read-only lookup in alo's copy. An unavailable tree
/// ends the wait immediately. No open, approval or typing is repeated.
fn await_document(
    application: &str,
    mut inspect: impl FnMut() -> Option<Option<(String, String)>>,
    mut pause: impl FnMut(Duration),
) -> Option<(String, String)> {
    let mut target = inspect()?;
    if application == "com.vscodium.codium" {
        for attempt in 1..=5 {
            if target.is_some() {
                break;
            }
            pause(the_wait_after(attempt));
            target = inspect()?;
        }
    }
    target
}

/// One of this verb's words, about this application and this file.
fn said_about(strings: &Strings, why: Word, application: &str, file: &str) -> Said {
    strings.say(
        &why.key(),
        &Filling::of("application", application.to_owned()).and("path", file.to_owned()),
    )
}

#[cfg(test)]
mod evidence_tests {
    use super::*;
    #[test]
    fn focus_wait_stops_at_the_deadline_and_on_every_definitive_answer() {
        use alo_acting::Typed::{MayType, NotAlosCopy, NotInFront};
        let now = Instant::now();
        let until = now + IN_FRONT_WITHIN;
        assert!(should_poll_again(&Ok(NotInFront), now, until));
        assert!(!should_poll_again(&Ok(NotInFront), until, until));
        assert!(!should_poll_again(&Ok(NotInFront), until, now));
        for answer in [
            Ok(MayType),
            Ok(NotAlosCopy),
            Err(NotAtTheDoor::NoCompositor),
        ] {
            assert!(!should_poll_again(&answer, now, until));
        }
    }

    #[test]
    fn only_a_ready_editor_at_full_access_can_be_inspected_in_their_window() {
        let editor = alo_adapters::text_editor::APPLICATION;
        assert!(editor_lookup_allowed(editor, true, true));
        assert!(!editor_lookup_allowed(editor, false, true));
        assert!(!editor_lookup_allowed(editor, true, false));
        assert!(!editor_lookup_allowed("org.kde.kate", true, true));
    }

    #[test]
    fn require_a_unique_focused_document_and_an_exact_title() {
        use alo_adapters::places_for_text::APlaceForText;
        let find = |places: &[APlaceForText]| {
            focused_document(
                places,
                Path::new("/var/home/alo/note.txt"),
                Some(Path::new("/var/home/alo")),
            )
            .is_some()
        };
        let field = |title, focus| APlaceForText::as_shown("", title, focus);
        assert!(find(&[field(
            "note.txt (/var/home/alo) - Text Editor",
            true
        )]));
        assert!(find(&[field("note.txt (~/) - Text Editor", true)]));
        assert!(!find(&[field(
            "note.txt (/var/home/other) - Text Editor",
            true
        )]));
        assert!(!find(&[field(
            "old-note.txt (/var/home/alo) - Text Editor",
            true
        )]));
        assert!(!find(&[field("note.txt (~/Other) - Text Editor", true)]));
        let nested = [field("note.txt (~/Work) - Text Editor", true)];
        let file = Path::new("/home/me/Work/note.txt");
        assert!(focused_document(&nested, file, Some(Path::new("/home/me"))).is_some());
        assert!(focused_document(&nested, file, None).is_none());
        assert!(focused_document(&nested, file, Some(Path::new("/home/somebody"))).is_none());
        assert!(find(&[field("note.txt", true)]));
        assert!(find(&[field("note.txt — Text Editor", true)]));
        assert!(!find(&[field("note.txt", false)]));
        assert!(!find(&[field("old-note.txt", true)]));
        assert!(!find(&[field("note.txt.bak", true)]));
        assert!(!find(&[field("note.txt", true), field("note.txt", false)]));
        assert!(!find(&[field("other.txt", true)]));
        let mut entry = field("note.txt", true);
        entry.role = 79; // AT-SPI ENTRY
        assert!(!find(&[entry]));
    }

    #[test]
    fn wait_for_a_new_tab_only_while_the_private_tree_is_available() {
        let editor = "com.vscodium.codium";
        let ready = Some(("asked.txt".to_owned(), "asked.txt - VSCodium".to_owned()));
        let mut polls = [Some(None), Some(None), Some(ready.clone())].into_iter();
        let mut waits = Vec::new();
        assert_eq!(
            await_document(editor, || polls.next().flatten(), |d| waits.push(d)),
            ready
        );
        assert_eq!(waits, [the_wait_after(1), the_wait_after(2)]);

        for (app, reading, expected) in [
            (editor, Some(None), 5),
            (editor, None, 0),
            ("other.editor", Some(None), 0),
            (editor, Some(ready), 0),
        ] {
            let mut pauses = 0;
            let mut reads = 0;
            let got = await_document(
                app,
                || {
                    reads += 1;
                    reading.clone()
                },
                |_| pauses += 1,
            );
            assert_eq!(got, reading.flatten());
            assert_eq!(pauses, expected);
            assert_eq!(reads, expected + 1);
        }
    }

    #[test]
    fn opening_in_a_window_does_not_itself_prove_a_document() {
        for confirmed in [false, true] {
            let opened = AFileOpened {
                application: "geany".into(),
                file: PathBuf::from("/work/notes"),
                in_alos_copy: false,
                confirmed,
                types_into: None,
            };
            assert_eq!(opened.confirmed(), confirmed);
        }
    }
}
