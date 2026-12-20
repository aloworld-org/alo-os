//! From *the person approved this installation* to *this application is here*.
//!
//! The second executor on this machine, and the shape of the first one
//! (`crate::carrying`) one verb family along. `alo-software` had every step of
//! an installation built — the places, the bound an organisation set, the two
//! halves either side of the indicator, the refusals in a person's own words —
//! and `alo_software::approved` had been waiting since it was written for the
//! one thing nothing did: hand it an authority an agent's call became.
//!
//! # The order, and why the indicator is in the middle of it
//!
//! 1. **Is this authority an installation at all?** `alo_software::approved`
//!    asks it, and refuses an authority from another verb, one that came from
//!    no approval, and one missing an argument. It is the only reader of the
//!    call here; nothing else in this file looks at an argument.
//! 2. **Which places may this machine install from?** `Enabled::read` asks the
//!    tool, under the bound an organisation set, which the machine holds.
//! 3. **May this one be used, and is the application already here?**
//!    `alo_software::installing`, which answers with the errand to show and has
//!    reached no network.
//! 4. **The line goes up on the indicator**, and only then
//! 5. **`alo_software::install`**, which asks step 3's questions again — a rule
//!    can change between one step and the next — and reaches the rented tool.
//! 6. **The line comes down, on every road out of here.**
//!
//! Law 1 is why 4 is where it is rather than anywhere later: an installation
//! fetches from somewhere else, and *nothing leaves silently* means the line is
//! up before the first byte and not after it. Steps 1 to 3 refuse without
//! anything leaving, which is `alo-software`'s own promise and is why a refusal
//! there leaves the indicator quiet.
//!
//! # There is no boundary around this, and that is not an omission
//!
//! A file verb runs inside a cgroup the kernel imposes, because what is bounded
//! is **our** work reaching the person's disk. An installation reaches the
//! rented tool, which `alo-software`'s own header holds at arm's length: what
//! is installed arrives **granted nothing** — not a folder, not the camera, not
//! a verb. The boundary ADR 0013 asks for is around a verb's work on the
//! person's files and is made out of resolved paths; there are no paths here to
//! make one out of.
//!
//! What this file does **not** do is widen anything. The install reaches one
//! program at one path, chosen by `alo-software` and not nameable from a call,
//! so law 2 holds exactly as it did: no argument of this verb reaches a command
//! line as a command.

use alo_capability::Authorised;
use alo_record::Entry;
use alo_software::installing::{InstallEvidence, install_with_evidence};
use alo_software::{Enabled, Installed, Stopped};

use crate::machine::Machine;
use crate::refusing::NotDone;

/// Carry out an approved installation, and say what happened.
///
/// Answers with the entry on every road, including every refusal — the same
/// promise `crate::carrying` makes, and for the same reason: a turn that
/// answered without one would be a thing that happened with no evidence of it.
///
/// `now` is passed rather than read because this crate reads no clock, and the
/// indicator wants the moment the line went up.
pub(crate) fn installing_an_application(
    machine: &mut Machine<'_>,
    authorised: Authorised,
    now: std::time::SystemTime,
) -> (Entry, Result<Installed, NotDone>) {
    // Answers for as long as the words live rather than for as long as this
    // borrow does, which is what lets the machine be borrowed mutably below
    // and still be asked for a sentence afterwards.
    let strings = machine.strings();

    // Step 1. The only reader of the call in this file.
    let wanted = match alo_software::approved(&authorised) {
        Ok(wanted) => wanted,
        Err(not_an_installation) => {
            return (
                Entry::ran(&authorised, strings),
                Err(NotDone::CouldNotInstallHere(not_an_installation.into())),
            );
        }
    };

    // Step 1½. **Not something this machine already has, by any name it goes
    // by** — before anything is asked of the tool or reaches a network. The
    // tool's own question (step 3) matches the identifier exactly, so until
    // 2026-11-14 *install VSCodium* on a machine that has
    // `com.vscodium.codium` went past it to Flathub (the walk of that day).
    // Asked here, after the approval or at full access, where step 3 already
    // answers the same question for an exact identifier: no refusal here says
    // anything an approval would not have.
    if let Some(here) = already_here_by_name(
        &machine.the_applications_installed_now(),
        wanted.application().identifier(),
    ) {
        return (
            Entry::ran(&authorised, strings),
            Err(NotDone::CouldNotInstall(
                alo_software::NotDone::AlreadyInstalled { application: here },
            )),
        );
    }

    // The tool, the organisation's rule and the indicator, handed over at once
    // for `Machine::bounding_and_indicator`'s reason: an installation needs all
    // three and asking one at a time would be three borrows of one machine.
    let Some((tool, bound, indicator)) = machine.installing_and_showing() else {
        // Unreachable from outside: the constructor that offers this verb is
        // the one that takes the tool. Said rather than unwrapped, because the
        // whole point of a `Result` here is that a library inside the daemon
        // does not take the daemon down to report its own mistake.
        return (
            Entry::ran(&authorised, strings),
            Err(NotDone::CouldNotInstallHere(
                crate::went_wrong_installing::WentWrongInstalling::NothingToInstallWith,
            )),
        );
    };

    // Steps 2 and 3. Both refuse with nothing having left the machine.
    let enabled = match Enabled::read(tool, bound) {
        Ok(enabled) => enabled,
        Err(refused) => return (Entry::ran(&authorised, strings), refused_here(refused)),
    };
    let errand = match alo_software::installing(&enabled, &wanted, tool) {
        Ok(errand) => errand,
        Err(refused) => return (Entry::ran(&authorised, strings), refused_here(refused)),
    };

    // Steps 4, 5 and 6. From here the machine is reaching somewhere else and
    // the person can see that it is.
    let underway = indicator.beginning_on_its_own(errand, now);
    let done = install_with_evidence(&underway, &enabled, wanted, tool);
    // **The line comes down whatever happened.** A refused install that left it
    // lit would be law 1's surface saying something is leaving when nothing is,
    // for the rest of the session.
    indicator.ended_on_its_own(underway);

    let entry = Entry::ran(&authorised, strings);
    // Only a verified identifier can feed a dependent step. The existing
    // record line carries a bounded observation, never tool diagnostics.
    let outcome = match done {
        Ok(evidence) => {
            let result = match evidence {
                InstallEvidence::Present(app) => Ok(app),
                InstallEvidence::Missing { .. } => Err(NotDone::InstallMissing),
                InstallEvidence::Unknown(_) => Err(NotDone::InstallUnknown),
            };
            let observation = match &result {
                Ok(_) => strings.say(
                    &crate::words::INSTALL_PRESENT.key(),
                    &alo_strings::Filling::nothing(),
                ),
                Err(why) => why.said(strings),
            };
            return (entry.telling(&[observation]), result);
        }
        Err(Stopped::Refused(refused)) => refused_here(refused),
        Err(Stopped::NotShown(not_shown)) => Err(NotDone::CouldNotInstallHere(not_shown.into())),
    };
    (entry, outcome)
}

/// The identifier of the installed application this name means, when this
/// machine has one by it — or the name itself, when several installed
/// applications answer to it, since every one of them is *already here*.
fn already_here_by_name(installed: &alo_applications::Installed, said: &str) -> Option<String> {
    match installed.answering_to(said) {
        alo_applications::AnsweringTo::One(application) => {
            Some(application.identifier().to_owned())
        }
        alo_applications::AnsweringTo::Several(_) => Some(said.to_owned()),
        alo_applications::AnsweringTo::Nothing => None,
    }
}

/// `alo-software` said no, in its own words.
///
/// Its own function because three roads reach it and they are the same value.
/// The refusal is **not reworded here**: a place an organisation does not
/// permit is a sentence that crate wrote and that names the organisation, and
/// a second rendering of it is a second thing to keep true.
fn refused_here(refused: alo_software::NotDone) -> Result<Installed, NotDone> {
    Err(NotDone::CouldNotInstall(refused))
}

#[cfg(test)]
// Counted rather than guessed: thirteen `unwrap` and five `expect`, and no
// `panic!` — so `clippy::panic` is not listed. An unfulfilled expectation is
// an error in this workspace, which is what catches a list copied from
// somewhere else.
#[expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
pub(crate) mod tests {
    use std::cell::RefCell;

    use alo_applications::Application;
    use alo_capability::{Given, Grants};
    use alo_egress::Indicator;
    use alo_files::OnThisMachine;
    use alo_record::Record;
    use alo_software::{
        Bound, Configured, Failed, INSTALL_APPLICATION, SetBy, SourceName, TheRentedTool, Tool,
    };

    use crate::Turning;
    use crate::machine::Machine;
    use crate::refusing::NotDone;
    use crate::testing::{hour, in_english, noon, offering};
    use crate::what_a_verb_did::WhatAVerbDid;

    /// A machine with two places set up, which remembers what it installed.
    ///
    /// A list in memory rather than the rented tool, because what these tests
    /// ask is **whether anything reached it** and under what conditions — the
    /// tool itself is `alo-software`'s to test and is tested there.
    #[derive(Default)]
    pub(crate) struct TwoPlaces {
        /// Every application it was asked to install, in order.
        installed: RefCell<Vec<String>>,
        /// Replace only the inventory read following the mutation.
        after: RefCell<Option<Result<Vec<String>, Failed>>>,
    }

    impl Tool for TwoPlaces {
        fn sources(&self) -> Result<Vec<Configured>, Failed> {
            Ok(vec![
                Configured {
                    name: "flathub".to_owned(),
                    address: "https://dl.flathub.org/repo/".to_owned(),
                    checks_signatures: true,
                    switched_off: false,
                },
                Configured {
                    name: "acme-apps".to_owned(),
                    address: "https://apps.acme.example/repo".to_owned(),
                    checks_signatures: true,
                    switched_off: false,
                },
            ])
        }

        fn installed(&self) -> Result<Vec<String>, Failed> {
            if !self.installed.borrow().is_empty()
                && let Some(result) = self.after.borrow().as_ref()
            {
                return result.clone();
            }
            Ok(self.installed.borrow().clone())
        }

        fn open(&self) -> Result<Vec<String>, Failed> {
            Ok(Vec::new())
        }

        fn install(&self, _: &SourceName, application: &Application) -> Result<(), Failed> {
            self.installed
                .borrow_mut()
                .push(application.identifier().to_owned());
            Ok(())
        }

        fn updates(&self, _: &SourceName) -> Result<Vec<String>, Failed> {
            Ok(Vec::new())
        }

        fn update(&self, _: &Application) -> Result<(), Failed> {
            Ok(())
        }

        fn remove(&self, _: &Application) -> Result<(), Failed> {
            Ok(())
        }
    }

    /// **An application this machine has is already here by every name it
    /// goes by** — the walk of 2026-11-14, where *open VSCodium* became an
    /// installation from Flathub on a machine that had `com.vscodium.codium`.
    /// Every name refuses before the tool is asked anything, so nothing
    /// leaves; and what is not here is not refused.
    #[test]
    fn an_installed_application_is_already_here_by_every_name_it_goes_by() {
        let installed = alo_applications::Installed::holding([Application::called(
            "com.vscodium.codium",
            "VSCodium",
        )
        .unwrap()]);
        for said in [
            "com.vscodium.codium",
            "com.vscodium.Codium",
            "codium",
            "VSCodium",
            "vscodium",
        ] {
            assert_eq!(
                super::already_here_by_name(&installed, said).as_deref(),
                Some("com.vscodium.codium"),
                "{said}"
            );
        }
        for said in ["org.gnome.TextEditor", "texteditor", "vscode"] {
            assert_eq!(
                super::already_here_by_name(&installed, said),
                None,
                "{said}"
            );
        }
    }

    /// What installing the text editor from Flathub is asked for with.
    fn installing_the_text_editor() -> Vec<(&'static str, Given)> {
        vec![
            ("application", Given::text("org.gnome.TextEditor")),
            ("source", Given::text("flathub")),
        ]
    }

    /// A machine that can install, and the turn on it.
    ///
    /// Written as a closure for the reason `turning.rs`'s own arrangement is:
    /// a [`Turning`] borrows the machine, the machine borrows the tool, the
    /// record and the indicator, so every one of them has to live in the
    /// caller's frame.
    fn on_a_machine_that_can_install<T>(
        bound: Bound,
        doing: impl FnOnce(&mut Turning<'_, '_>, &mut Grants, &TwoPlaces) -> T,
    ) -> T {
        with_record(bound, &mut Record::default(), doing)
    }

    /// Inject a disk-backed record for failures around the installer call.
    fn with_record<T>(
        bound: Bound,
        record: &mut dyn crate::Shortening,
        doing: impl FnOnce(&mut Turning<'_, '_>, &mut Grants, &TwoPlaces) -> T,
    ) -> T {
        let strings = in_english();
        let tool = TwoPlaces::default();
        let mut indicator = Indicator::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let folder = crate::testing::a_folder_of_our_own("installing");
        let there = folder.join("a-note.txt");
        std::fs::write(&there, "anything").unwrap();
        let mut machine = Machine::carrying_out_file_and_software_verbs(
            &strings,
            &OnThisMachine,
            &tool,
            bound,
            &mut bounding,
            &mut indicator,
            record,
        )
        .unwrap();
        // No grant for anything. `install_application` declares
        // `Requires::nothing_because` — the application is not on the machine
        // yet and arrives granted nothing — so an empty `Grants` is the
        // arrangement this verb is really used in, and a test that granted
        // something would be testing a machine nobody has.
        let mut grants = Grants::default();
        let mut turning = Turning::beginning_task(
            [7; 16],
            offering(&there),
            "@software",
            hour(),
            &mut grants,
            &mut machine,
        )
        .unwrap();
        doing(&mut turning, &mut grants, &tool)
    }

    /// **An application asked for by its name is installed by the identifier
    /// the catalogue gives it**, matched the way a name of an installed
    /// application is (`alo_applications::Installed::answering_to`), and the
    /// person approves the identifier. Every-try, set 5, 2026-11-15: asked to
    /// *install GIMP*, the model named `gimp` or a wrong identifier in 9 of
    /// 10 tries, with the source right in all ten.
    #[test]
    fn an_application_named_by_its_name_is_installed_by_the_catalogues_identifier() {
        for said in ["GIMP", "gimp"] {
            on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, tool| {
                let id = turning
                    .proposing(
                        INSTALL_APPLICATION,
                        &[
                            ("application", Given::text(said)),
                            ("source", Given::text("flathub")),
                        ],
                        grants,
                        hour(),
                        noon(),
                    )
                    .expect("a name the catalogue answers to is proposed");
                turning.approving(id, grants, noon()).expect("approved");
                assert_eq!(*tool.installed.borrow(), ["org.gimp.GIMP"], "{said}");
            });
        }
    }

    /// **The refusal case**: a name the catalogue does not answer to is not
    /// guessed, nothing is proposed for the person to approve, and the refusal
    /// is written down, as every refusal is.
    #[test]
    fn a_name_the_catalogue_does_not_answer_to_is_refused_and_recorded() {
        let strings = in_english();
        let tool = TwoPlaces::default();
        let mut indicator = Indicator::default();
        let mut record = Record::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let folder = crate::testing::a_folder_of_our_own("installing-a-name");
        let there = folder.join("a-note.txt");
        std::fs::write(&there, "anything").unwrap();
        {
            let mut machine = Machine::carrying_out_file_and_software_verbs(
                &strings,
                &OnThisMachine,
                &tool,
                Bound::Nobodys,
                &mut bounding,
                &mut indicator,
                &mut record,
            )
            .unwrap();
            let mut grants = Grants::default();
            let mut turning = Turning::beginning(
                offering(&there),
                "@software",
                hour(),
                &mut grants,
                &mut machine,
            )
            .unwrap();
            let refused = turning.proposing(
                INSTALL_APPLICATION,
                &[
                    ("application", Given::text("Paintbox")),
                    ("source", Given::text("flathub")),
                ],
                &grants,
                hour(),
                noon(),
            );
            assert!(
                matches!(
                    refused,
                    Err(NotDone::CouldNotInstall(
                        alo_software::NotDone::NotOffered { .. }
                    ))
                ),
                "a name nothing answers to was proposed: {refused:?}"
            );
        }
        assert!(tool.installed.borrow().is_empty());
        assert_eq!(
            record.answering(&alo_record::Asking::anything()).count(),
            1,
            "the refusal was not written down"
        );
    }

    /// **And a name two applications answer to is refused in its own words,
    /// not guessed**; a dotted identifier one holds is that one, and one it
    /// does not hold is left as it was given.
    #[test]
    fn a_name_several_applications_answer_to_is_refused_as_meaning_more_than_one() {
        use crate::naming_an_application::as_these_name_it;
        let installable = alo_applications::Installed::holding([
            Application::identified("org.example.Paint").unwrap(),
            Application::identified("com.other.Paint").unwrap(),
        ]);
        let naming = |said: &str| {
            as_these_name_it(
                Some(&installable),
                INSTALL_APPLICATION,
                vec![
                    ("application", Given::text(said)),
                    ("source", Given::text("flathub")),
                ],
            )
        };
        assert!(
            matches!(
                naming("paint"),
                Err(NotDone::CouldNotInstall(
                    alo_software::NotDone::NamesMoreThanOne { .. }
                ))
            ),
            "{:?}",
            naming("paint")
        );
        let first = |said: &str| {
            naming(said)
                .unwrap()
                .first()
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            first("org.example.paint"),
            Some(Given::text("org.example.Paint"))
        );
        assert_eq!(
            first("org.gnome.Paint"),
            Some(Given::text("org.gnome.Paint")),
            "an identifier was rewritten"
        );
    }

    /// **An identifier the catalogue does not hold, whose last part is one
    /// application it does, is refused naming that one** — before anything is
    /// proposed, so the person is never asked to approve a guess, and the
    /// model is told which identifier the catalogue has. Nothing is rewritten:
    /// the model has to ask again with it.
    #[test]
    fn an_identifier_the_catalogue_does_not_hold_is_refused_naming_the_one_it_does() {
        use crate::naming_an_application::as_these_name_it;
        let installable = alo_applications::Installed::holding([
            Application::called("org.gimp.GIMP", "GIMP").unwrap(),
            Application::called("org.gnome.TextEditor", "Text Editor").unwrap(),
        ]);
        let naming = |said: &str| {
            as_these_name_it(
                Some(&installable),
                INSTALL_APPLICATION,
                vec![
                    ("application", Given::text(said)),
                    ("source", Given::text("flathub")),
                ],
            )
        };
        for guessed in ["org.gnome.GIMP", "org.gnome.gimp", "io.github.Gimp"] {
            let refused = naming(guessed);
            assert!(
                matches!(
                    &refused,
                    Err(NotDone::CouldNotInstall(
                        alo_software::NotDone::NotHeldButThisIs {
                            source,
                            application,
                            instead,
                        }
                    )) if source == "flathub" && application == guessed && instead == "org.gimp.GIMP"
                ),
                "{guessed}: {refused:?}"
            );
            let said = refused.unwrap_err().said(&in_english()).into_text();
            assert!(
                said.contains(guessed) && said.contains("org.gimp.GIMP"),
                "the refusal does not name both identifiers: {said}"
            );
        }
        // **The refusal cases**: an identifier whose last part no one
        // application answers to is left exactly as it was given.
        assert_eq!(
            naming("org.example.Unheard")
                .unwrap()
                .first()
                .map(|(_, value)| value.clone()),
            Some(Given::text("org.example.Unheard")),
            "an identifier with no match was refused or rewritten"
        );
    }

    /// **On a machine, at the turn**: proposing `org.gnome.GIMP` is refused
    /// before the person is asked, names the decided catalogue's GIMP, reaches
    /// no tool, and is written down.
    #[test]
    fn a_guessed_identifier_is_refused_before_anybody_is_asked_and_recorded() {
        let strings = in_english();
        let tool = TwoPlaces::default();
        let mut indicator = Indicator::default();
        let mut record = Record::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let folder = crate::testing::a_folder_of_our_own("installing-a-guess");
        let there = folder.join("a-note.txt");
        std::fs::write(&there, "anything").unwrap();
        {
            let mut machine = Machine::carrying_out_file_and_software_verbs(
                &strings,
                &OnThisMachine,
                &tool,
                Bound::Nobodys,
                &mut bounding,
                &mut indicator,
                &mut record,
            )
            .unwrap();
            let mut grants = Grants::default();
            let mut turning = Turning::beginning(
                offering(&there),
                "@software",
                hour(),
                &mut grants,
                &mut machine,
            )
            .unwrap();
            let refused = turning.proposing(
                INSTALL_APPLICATION,
                &[
                    ("application", Given::text("org.gnome.GIMP")),
                    ("source", Given::text("flathub")),
                ],
                &grants,
                hour(),
                noon(),
            );
            assert!(
                matches!(
                    &refused,
                    Err(NotDone::CouldNotInstall(
                        alo_software::NotDone::NotHeldButThisIs { instead, .. }
                    )) if instead == "org.gimp.GIMP"
                ),
                "a guessed identifier was proposed: {refused:?}"
            );
        }
        assert!(tool.installed.borrow().is_empty());
        assert_eq!(
            record.answering(&alo_record::Asking::anything()).count(),
            1,
            "the refusal was not written down"
        );
    }

    /// A real marker store that can fail specifically on the result write.
    struct ResultDisk {
        /// The single writer for this fixture.
        writer: alo_keeping::Writing,
        /// Simulate running out of space after the installer returned.
        fail: bool,
    }

    impl crate::Kept for ResultDisk {
        fn begin_action(
            &mut self,
            id: alo_record::ActionAttempt,
            kind: alo_keeping::ActionKind,
        ) -> Result<Option<alo_keeping::PendingAction>, alo_keeping::NotKept> {
            self.writer.begin_action(id, kind).map(Some)
        }

        fn keep(&mut self, entry: alo_record::Entry) -> Result<(), alo_keeping::NotKept> {
            if self.fail {
                return Err(alo_keeping::NotKept::NotAddedTo {
                    path: "record".to_owned(),
                    why: "full".to_owned(),
                });
            }
            self.writer.keep(&entry)
        }

        fn written_down(&self) -> Result<Record, alo_keeping::NotKept> {
            self.writer.written_down()
        }
    }

    impl crate::Shortening for ResultDisk {
        fn shorten(
            &mut self,
            rule: alo_keeping::Keeping,
            now: std::time::SystemTime,
        ) -> Result<crate::Shortened, alo_keeping::NotKept> {
            self.writer.shorten(rule, now)
        }
    }

    #[test]
    fn only_a_saved_result_retires_the_install_marker() {
        for fail in [false, true] {
            let folder = crate::testing::a_folder_of_our_own("install-result");
            let path = folder.join("record");
            let mut disk = ResultDisk {
                writer: alo_keeping::Writing::opening(&path).unwrap(),
                fail,
            };
            with_record(Bound::Nobodys, &mut disk, |turn, grants, tool| {
                let proposal = turn
                    .proposing(
                        INSTALL_APPLICATION,
                        &installing_the_text_editor(),
                        grants,
                        hour(),
                        noon(),
                    )
                    .unwrap();
                let result = turn.approving(proposal, grants, noon());
                if fail {
                    assert!(matches!(result, Err(NotDone::NotRecorded(_))));
                    assert!(matches!(
                        turn.approving(proposal, grants, noon()),
                        Err(NotDone::TurnClosed)
                    ));
                } else {
                    result.unwrap();
                }
                assert_eq!(tool.installed.borrow().len(), 1);
            });
            drop(disk);
            assert_eq!(
                std::fs::read_dir(&folder).unwrap().count(),
                1 + usize::from(fail)
            );
            assert_eq!(
                alo_keeping::Reading::at(&path).unwrap().into_record().len(),
                usize::from(!fail)
            );
            std::fs::remove_dir_all(folder).unwrap();
        }
    }

    #[test]
    fn interrupted_intent_prevents_installation_and_closes_the_turn() {
        let folder = crate::testing::a_folder_of_our_own("blocked-install");
        let mut disk = alo_keeping::Writing::opening(&folder.join("record")).unwrap();
        let id = alo_record::ActionAttempt {
            task: [7; 16],
            step: 0,
            attempt: 0,
        };
        drop(
            disk.begin_action(id, alo_keeping::ActionKind::Install)
                .unwrap(),
        );
        with_record(Bound::Nobodys, &mut disk, |turn, grants, tool| {
            let proposal = turn
                .proposing(
                    INSTALL_APPLICATION,
                    &installing_the_text_editor(),
                    grants,
                    hour(),
                    noon(),
                )
                .unwrap();
            assert!(matches!(
                turn.approving(proposal, grants, noon()),
                Err(NotDone::NotRecorded(_))
            ));
            assert!(matches!(
                turn.approving(proposal, grants, noon()),
                Err(NotDone::TurnClosed)
            ));
            assert!(tool.installed.borrow().is_empty());
        });
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Identical successful tool exits can yield three different observations.
    /// The record must not expose an inventory error or a different app's ID.
    #[test]
    fn install_evidence_survives_recording_and_duplicate_approval() {
        use crate::words::{INSTALL_MISSING, INSTALL_PRESENT, INSTALL_UNKNOWN};
        for (after, expected, word) in [
            (None, None, INSTALL_PRESENT),
            (
                Some(Ok(vec!["org.gnome.TextEditor.Preview".to_owned()])),
                Some(NotDone::InstallMissing),
                INSTALL_MISSING,
            ),
            (
                Some(Err(Failed::DidNotAnswer {
                    said: "private diagnostic".to_owned(),
                })),
                Some(NotDone::InstallUnknown),
                INSTALL_UNKNOWN,
            ),
        ] {
            on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, tool| {
                *tool.after.borrow_mut() = after;
                let id = turning
                    .proposing(
                        INSTALL_APPLICATION,
                        &installing_the_text_editor(),
                        grants,
                        hour(),
                        noon(),
                    )
                    .unwrap();
                let result = turning.approving(id, grants, noon());
                match expected {
                    None => assert!(result.unwrap().installed().is_some()),
                    Some(reason) => {
                        assert!(!reason.was_refused());
                        assert_eq!(reason.said(&in_english()).text(), word.says());
                        assert_eq!(result.unwrap_err(), reason);
                    }
                }
                let record = turning.machine().kept().written_down().unwrap();
                let entry = record.everything().last().unwrap();
                assert!(entry.happened().ran());
                assert_eq!(
                    entry.action_attempt(),
                    Some(alo_record::ActionAttempt {
                        task: [7; 16],
                        step: 0,
                        attempt: 0
                    })
                );
                assert_eq!(entry.told().len(), 1);
                assert_eq!(entry.told().first().unwrap().as_str(), word.says());
                assert!(matches!(
                    turning.approving(id, grants, noon()),
                    Err(NotDone::NotAnswered(_))
                ));
                assert_eq!(*tool.installed.borrow(), ["org.gnome.TextEditor"]);
            });
        }
    }

    #[test]
    fn only_redeemed_installations_take_steps_and_a_duplicate_does_not_retry() {
        on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, tool| {
            let propose = |t: &mut Turning<'_, '_>| {
                t.proposing(
                    INSTALL_APPLICATION,
                    &installing_the_text_editor(),
                    grants,
                    hour(),
                    noon(),
                )
                .unwrap()
            };
            let denied = propose(turning);
            turning.declining(denied, noon()).unwrap();
            let id = propose(turning);
            turning.approving(id, grants, noon()).unwrap();
            assert!(matches!(
                turning.approving(id, grants, noon()),
                Err(NotDone::NotAnswered(_))
            ));
            // A newly approved request has its own identity even when the
            // installer finds the application already present.
            let second = propose(turning);
            assert!(matches!(
                turning.approving(second, grants, noon()),
                Err(NotDone::CouldNotInstall(
                    alo_software::NotDone::AlreadyInstalled { .. }
                ))
            ));
            let record = turning.machine().kept().written_down().unwrap();
            let ids = record
                .everything()
                .map(alo_record::Entry::action_attempt)
                .collect::<Vec<_>>();
            let first = alo_record::ActionAttempt {
                task: [7; 16],
                step: 0,
                attempt: 0,
            };
            assert_eq!(
                ids,
                [
                    None,
                    Some(first),
                    Some(alo_record::ActionAttempt { step: 1, ..first })
                ]
            );
            assert_eq!(tool.installed.borrow().len(), 1);
        });
    }

    /// **The whole road, in one test**: a machine that can install offers the
    /// verb, a person approves the sentence, the tool is reached once, and what
    /// comes back says what was installed and that it is sandboxed.
    #[test]
    fn an_approved_installation_reaches_the_tool_and_answers_what_arrived() {
        on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, tool| {
            let id = turning
                .proposing(
                    INSTALL_APPLICATION,
                    &installing_the_text_editor(),
                    grants,
                    hour(),
                    noon(),
                )
                .expect("an installation is a change, and a change waits for a person");
            assert!(
                tool.installed.borrow().is_empty(),
                "it was installed before anybody approved it"
            );

            let did = turning
                .approving(id, grants, noon())
                .expect("the person approved it");
            let installed = did
                .installed()
                .expect("an installation answers as an installation");
            assert_eq!(installed.application().identifier(), "org.gnome.TextEditor");
            assert_eq!(
                *tool.installed.borrow(),
                ["org.gnome.TextEditor"],
                "the tool was reached once, with what was approved"
            );
            assert!(
                did.to_files().is_none(),
                "an installation answered as a file verb"
            );
            // **That the line was up while it happened is enforced by the
            // types, not by this test, and that is the stronger of the two.**
            // `alo_software::install` demands an `alo_egress::Underway`, and
            // the only maker of one is `Indicator::beginning_on_its_own`;
            // `ended_on_its_own` consumes it, so it cannot be lowered and then
            // reused. There is no arrangement of this code that installs
            // anything without the indicator having shown it. A test asserting
            // *not quiet* mid-install would need the tool to see the indicator,
            // which it deliberately cannot — `installing_under_the_description`
            // in `alo-agentd` asserts it on the raw road, where both are in one
            // frame.
        });
    }

    /// **And the indicator is quiet again afterwards.** The other half of law
    /// 1's surface: a line left up says something is leaving when nothing is,
    /// for the rest of the session, and a refused installation is the road
    /// where that is easiest to get wrong.
    #[test]
    fn the_indicator_is_quiet_after_an_installation_and_after_a_refused_one() {
        on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, _| {
            let id = turning
                .proposing(
                    INSTALL_APPLICATION,
                    &installing_the_text_editor(),
                    grants,
                    hour(),
                    noon(),
                )
                .unwrap();
            turning.approving(id, grants, noon()).unwrap();
            assert!(
                turning.showing().is_quiet(),
                "an installation that worked left the indicator lit"
            );
        });
        // The same application again, on a machine that already has it:
        // `alo-software` refuses it as already here, before anything leaves.
        on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, tool| {
            tool.installed
                .borrow_mut()
                .push("org.gnome.TextEditor".to_owned());
            let id = turning
                .proposing(
                    INSTALL_APPLICATION,
                    &installing_the_text_editor(),
                    grants,
                    hour(),
                    noon(),
                )
                .unwrap();
            let refused = turning.approving(id, grants, noon()).unwrap_err();
            assert!(
                matches!(refused, NotDone::CouldNotInstall(_)),
                "installing what is already here was not refused: {refused:?}"
            );
            assert!(
                turning.showing().is_quiet(),
                "a refused installation left the indicator lit"
            );
        });
    }

    /// **One approval is one execution.** The second answer under the same
    /// number is refused, and nothing reaches the tool a second time — which is
    /// one of the capability guarantees `CLAUDE.md` asks to be a test rather
    /// than prose, now that there is a second thing an approval can run.
    #[test]
    fn one_approval_installs_once_and_the_same_number_again_installs_nothing() {
        on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, tool| {
            let id = turning
                .proposing(
                    INSTALL_APPLICATION,
                    &installing_the_text_editor(),
                    grants,
                    hour(),
                    noon(),
                )
                .unwrap();
            turning.approving(id, grants, noon()).unwrap();
            let again = turning.approving(id, grants, noon()).unwrap_err();
            assert!(
                matches!(again, NotDone::NotAnswered(_)),
                "the same approval answered twice: {again:?}"
            );
            assert_eq!(
                tool.installed.borrow().len(),
                1,
                "one approval installed it twice"
            );
        });
    }

    /// **A place the organisation does not permit is refused, in its words, and
    /// nothing leaves.** The refusal is `alo-software`'s own — this crate does
    /// not reword it — and the indicator is quiet, because the three questions
    /// that can refuse are all asked before the line goes up.
    #[test]
    fn a_place_the_organisation_does_not_permit_is_refused_and_nothing_is_installed() {
        on_a_machine_that_can_install(
            Bound::only(
                [SourceName::checked("acme-apps").expect("a place name of one word")],
                SetBy::AnAdministrator,
            ),
            |turning, grants, tool| {
                let id = turning
                    .proposing(
                        INSTALL_APPLICATION,
                        &installing_the_text_editor(),
                        grants,
                        hour(),
                        noon(),
                    )
                    .expect("the bound is asked at execution, not when it is proposed");
                let refused = turning.approving(id, grants, noon()).unwrap_err();
                assert!(
                    matches!(
                        &refused,
                        NotDone::CouldNotInstall(alo_software::NotDone::OutsideTheBound { .. })
                    ),
                    "a place outside the bound was not refused as one: {refused:?}"
                );
                let said = refused.said(turning.strings());
                assert!(!said.is_a_bug(), "{said}");
                assert!(
                    said.text().contains("flathub"),
                    "the refusal does not name the place: {said}"
                );
                assert!(
                    tool.installed.borrow().is_empty(),
                    "a refused installation reached the tool"
                );
                assert!(
                    refused.was_refused(),
                    "a place an organisation forbids is the capability model saying no"
                );
            },
        );
    }

    /// **A machine with no tool does not offer the verb at all.** The two lists
    /// are one list, which is `crate::machine`'s rule: asking for an
    /// installation on a machine built for the six is turned away where every
    /// other unknown verb is, and never reaches an executor.
    #[test]
    fn a_machine_built_for_the_six_offers_no_installation_and_runs_none() {
        let strings = in_english();
        let mut indicator = Indicator::default();
        let mut record = Record::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let folder = crate::testing::a_folder_of_our_own("no-installing");
        let there = folder.join("a-note.txt");
        std::fs::write(&there, "anything").unwrap();
        let mut machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        assert!(
            machine.verbs().of(INSTALL_APPLICATION).is_none(),
            "a machine with nothing to install with offered an installation"
        );
        let mut grants = Grants::default();
        let mut turning = Turning::beginning(
            offering(&there),
            "@software",
            hour(),
            &mut grants,
            &mut machine,
        )
        .unwrap();
        let turned_away = turning
            .proposing(
                INSTALL_APPLICATION,
                &installing_the_text_editor(),
                &grants,
                hour(),
                noon(),
            )
            .unwrap_err();
        assert!(
            matches!(turned_away, NotDone::TurnedAway(_)),
            "an unoffered verb was not turned away: {turned_away:?}"
        );
    }

    /// **The places a turn's question names are the machine's own, read at
    /// that moment**: both places the tool is set up with, and under a rule
    /// that permits one, only that one.
    #[test]
    fn a_turns_question_names_the_places_this_machine_may_install_from() {
        let strings = in_english();
        let tool = TwoPlaces::default();
        let named = |bound: Bound| {
            let mut indicator = Indicator::default();
            let mut record = Record::default();
            let mut bounding = crate::testing::NothingIsBounded;
            Machine::carrying_out_file_and_software_verbs(
                &strings,
                &OnThisMachine,
                &tool,
                bound,
                &mut bounding,
                &mut indicator,
                &mut record,
            )
            .unwrap()
            .the_places_a_model_may_name()
        };
        assert_eq!(named(Bound::Nobodys), ["acme-apps", "flathub"]);
        let only_flathub = Bound::Only {
            permitted: [SourceName::checked("flathub").unwrap()]
                .into_iter()
                .collect(),
            set_by: alo_software::SetBy::AnAdministrator,
        };
        assert_eq!(named(only_flathub), ["flathub"]);
    }

    /// **And the envelope a turn's question is sent with holds them**: the one
    /// `asking.rs` takes, built from this machine.
    #[test]
    fn the_envelope_a_turns_question_is_sent_with_holds_the_places() {
        let strings = in_english();
        let tool = TwoPlaces::default();
        let mut indicator = Indicator::default();
        let mut record = Record::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let machine = Machine::carrying_out_file_and_software_verbs(
            &strings,
            &OnThisMachine,
            &tool,
            Bound::Nobodys,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        let envelope = crate::the_shape_a_provider_is_held_to::the_envelope_a_turn_on(&machine);
        let written = envelope.to_string();
        assert!(
            written.contains(r#""enum":["acme-apps","flathub"]"#),
            "the places are held to: {written}"
        );
    }

    /// **The refusal case**: a machine with nothing to install with names no
    /// place, so its question is held exactly as before.
    #[test]
    fn a_machine_with_nothing_to_install_with_names_no_place() {
        let strings = in_english();
        let mut indicator = Indicator::default();
        let mut record = Record::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        assert!(machine.the_places_a_model_may_name().is_empty());
    }

    /// **A machine that can install offers seven verbs, and the seventh is the
    /// installation.** The count is asserted rather than the name alone,
    /// because a family declared twice is the one thing a second executor made
    /// possible and it would otherwise show up as a passing test.
    #[test]
    fn a_machine_that_can_install_offers_the_six_and_one_more() {
        let strings = in_english();
        let tool = TwoPlaces::default();
        let mut indicator = Indicator::default();
        let mut record = Record::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let machine = Machine::carrying_out_file_and_software_verbs(
            &strings,
            &OnThisMachine,
            &tool,
            Bound::Nobodys,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        assert_eq!(machine.verbs().all().count(), 8);
        assert!(machine.verbs().of(INSTALL_APPLICATION).is_some());
        // **And the read beside it**, which arrived on 2026-10-17. It needs no
        // tool at all — `alo_turn::looking_at_the_catalogue` reads a string
        // compiled into this binary — and is declared with the installation
        // only because `alo_software::verbs::declare_into` is one function. A
        // surface that wants the read without a tool is the change that splits
        // it, and until something does, a machine with no tool offers neither.
        assert!(
            machine
                .verbs()
                .of(alo_software::WHAT_CAN_BE_INSTALLED)
                .is_some()
        );
        // Named rather than counted, because a count of seven would also pass
        // if the installation had replaced one of the six.
        for file_verb in [
            "list_folder",
            "read_file",
            "find_in_folder",
            "rename_file",
            "move_file",
            "archive_folder",
        ] {
            assert!(
                machine.verbs().of(file_verb).is_some(),
                "{file_verb} went missing when the seventh arrived"
            );
        }
    }

    /// The rented tool is what the daemon really hands over, and this asserts
    /// the type it is built from satisfies the trait the machine wants — so a
    /// change to `Tool` cannot leave `alo-agentd` as the only place that finds
    /// out.
    #[test]
    fn the_rented_tool_is_what_a_real_machine_installs_with() {
        let strings = in_english();
        let tool = TheRentedTool::on_this_machine();
        let mut indicator = Indicator::default();
        let mut record = Record::default();
        let mut bounding = crate::testing::NothingIsBounded;
        let machine = Machine::carrying_out_file_and_software_verbs(
            &strings,
            &OnThisMachine,
            &tool,
            Bound::Nobodys,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        assert!(machine.verbs().of(INSTALL_APPLICATION).is_some());
    }

    /// Nothing in this module is reached by a file verb, and this is the test
    /// that says so: the dispatch is on the verb's name, so a rename on a
    /// machine that can also install still answers as a file verb.
    #[test]
    fn a_file_verb_on_a_machine_that_can_install_still_answers_as_a_file_verb() {
        on_a_machine_that_can_install(Bound::Nobodys, |turning, grants, tool| {
            let read = turning.reading("read", &[], grants, noon());
            assert!(
                read.is_err(),
                "a read with no file named should not have formed"
            );
            assert!(
                tool.installed.borrow().is_empty(),
                "a file verb reached the installing tool"
            );
            // And the union answers which kind it is, so a caller that only
            // ever asks file verbs is not made to match an arm it cannot take.
            let as_a_file_verb = WhatAVerbDid::from(alo_files::Answer::Read(String::new()));
            assert!(as_a_file_verb.to_files().is_some());
            assert!(as_a_file_verb.installed().is_none());
        });
    }
}
