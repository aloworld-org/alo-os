//! One change waiting for a person to answer it.
//!
//! The number, the sentence they are being asked, and how long is left. It is
//! what comes back when an agent proposes something, and what a shell draws
//! when it asks what is waiting — one shape rather than two, because it is one
//! question read from two sides.
//!
//! # The sentence is not optional and there is no shape without it
//!
//! ADR 0001 §5: what a person approves is a sentence. A wire that carried the
//! number alone would be a wire where a shell could offer *approve change 7*,
//! and an approval of a number nobody read out is the thing the whole
//! capability model exists to prevent. So [`Standing::of`] takes the vocabulary
//! and renders the proposal's own sentence, and there is no constructor that
//! takes a number by itself.
//!
//! # How long is left is a duration, and never a moment
//!
//! `docs/contracts/daemon-protocol.md` says nothing on the wire names a moment,
//! and that rule is about requests: a request naming one could revive a grant
//! that expired an hour ago. It is kept here anyway, for a second reason that
//! is the client's rather than the machine's — two ends of a socket have two
//! clocks, and a shell told *this lapses at 14:05* would be a shell drawing a
//! countdown against a clock that is not the one the daemon will answer by.
//! A duration is the same fact with nothing to disagree about.
//!
//! # Where it came from, when it came from another machine
//!
//! ADR 0003: a change a paired machine's agent proposed waits for **this**
//! machine's person, and what they approve is the sentence — so the sentence
//! has to say whose change it is. [`Standing::from_a_machine`] stamps a change
//! with the name this machine's person gave the machine it came from, the way
//! `alo_record::Entry::from_another_machine` stamps an entry: additive, absent
//! for every change an agent on this machine proposed, and a reader that has
//! never heard of it reads a message without it exactly as before.

use std::time::SystemTime;

use alo_capability::Waiting;
use alo_strings::Strings;
use serde::{Deserialize, Serialize};

use crate::wording::Wording;

/// A change put to a person, as a client is told about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Standing {
    /// Exact operation and target for bounded desktop tasks. File paths,
    /// application identities and inserted text stay in touches and texts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    operation: Option<(String, String)>,
    /// The number to answer it by.
    number: u64,
    /// What the person is being asked, in the language they read.
    sentence: Wording,
    /// How many seconds are left to answer, and nothing once the question has
    /// stopped standing.
    lapses_in: Option<u64>,
    /// The machine this change was proposed from, when it was proposed from
    /// another one, by the name this machine's person gave it.
    ///
    /// Absent — not present and empty — for every change proposed on this
    /// machine, so a message written before there was such a thing as a
    /// remote turn reads back exactly as it was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    /// Every file, folder and application the change touches, in the order
    /// its call names them (`crate::touching`). Added 2026-11-01, additively:
    /// absent, not empty, for a change that touches none, and a message
    /// written before it reads back exactly as it was written.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    touches: Vec<crate::Touched>,
    /// What the change changes, in one short sentence the verb declares
    /// (`alo_capability::Verb::changing`), in the language the person reads.
    /// Added 2026-11-01, additively: absent for a verb that says none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    changes: Option<Wording>,
    /// What the change leaves alone, likewise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    leaves: Option<Wording>,
    /// **Every text the change would put somewhere, whole** — the text
    /// `accessible.type_text` types, beneath *type the text below …*. Added
    /// 2026-11-14, additively: absent, not empty, for a change that carries
    /// none, and a message written before it reads back exactly as it was
    /// written (`crate::a_text_to_approve`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    texts: Vec<crate::ATextToApprove>,
}

impl Standing {
    /// The checked verb and control name. Missing for commands, older peers
    /// and any other argument shape, which require individual review.
    #[must_use]
    pub fn operation(&self) -> Option<(&str, &str)> {
        self.operation
            .as_ref()
            .map(|(verb, name)| (verb.as_str(), name.as_str()))
    }

    /// Keep control identity independent of display names and translations.
    fn operation_of(call: &alo_capability::Call) -> Option<(String, String)> {
        let name = match (call.verb(), call.values().len()) {
            ("accessible.activate_control", 3) if call.value("kind")?.describe() == "button" => {
                call.value("name")?.describe()
            }
            ("open_file_in_application", 2) => String::new(),
            ("accessible.type_text", 3) => call.value("name")?.describe(),
            _ => return None,
        };
        Some((call.verb().to_owned(), name))
    }

    /// A change waiting, as it goes on the wire.
    ///
    /// `now` is the machine's moment, as everywhere else in this workspace:
    /// nothing here reads a clock, so what a shell is told about the time left
    /// is measured against the same moment the daemon will answer by.
    #[must_use]
    pub fn of(waiting: &Waiting, strings: &Strings, now: SystemTime) -> Self {
        Self {
            operation: Self::operation_of(waiting.proposal.call()),
            number: waiting.id.as_u64(),
            sentence: Wording::of(&waiting.proposal.sentence(strings)),
            lapses_in: waiting
                .proposal
                .lapses_in(now)
                .map(|left| left.as_secs().max(1)),
            from: None,
            touches: waiting
                .proposal
                .call()
                .asks()
                .iter()
                .filter_map(crate::Touched::of)
                .collect(),
            changes: waiting
                .proposal
                .call()
                .what_it_changes(strings)
                .map(|said| Wording::of(&said)),
            leaves: waiting
                .proposal
                .call()
                .what_it_leaves(strings)
                .map(|said| Wording::of(&said)),
            texts: waiting
                .proposal
                .texts()
                .into_iter()
                .map(|(argument, text)| crate::ATextToApprove::of(argument, text.as_given()))
                .collect(),
        }
    }

    /// A command waiting for the person's OK (ADR 0149), as it goes on the
    /// wire: its number, its sentence — the command, whole — and how long is
    /// left. It touches nothing a call names and its verb says nothing, because
    /// it has no verb, so those three fields are absent.
    #[must_use]
    pub fn of_a_command(
        waiting: &alo_capability::WaitingCommand,
        strings: &Strings,
        now: SystemTime,
    ) -> Self {
        Self {
            number: waiting.id.as_u64(),
            operation: None,
            sentence: Wording::of(&waiting.sentence(strings)),
            lapses_in: waiting.lapses_in(now).map(|left| left.as_secs().max(1)),
            from: None,
            touches: Vec::new(),
            changes: None,
            leaves: None,
            texts: Vec::new(),
        }
    }

    /// What the change changes, where its verb says.
    #[must_use]
    pub const fn changes(&self) -> Option<&Wording> {
        self.changes.as_ref()
    }

    /// What the change leaves alone, where its verb says.
    #[must_use]
    pub const fn leaves(&self) -> Option<&Wording> {
        self.leaves.as_ref()
    }

    /// Every text the change would put somewhere, whole, in the order its
    /// call names them — empty for one that carries none, and for a message
    /// written before 2026-11-14.
    #[must_use]
    pub fn texts(&self) -> &[crate::ATextToApprove] {
        &self.texts
    }

    /// Every file, folder and application this change touches — empty for one
    /// that touches none, and for a message written before 2026-11-01.
    #[must_use]
    pub fn touches(&self) -> &[crate::Touched] {
        &self.touches
    }

    /// This change, as one a paired machine proposed (ADR 0003).
    ///
    /// `machine` is the name this machine's person gave the other when they
    /// paired with it — their own word for it. A stamp rather than a
    /// constructor, on purpose: the number and the sentence were decided by
    /// [`Standing::of`] from the same values a local change would have handed
    /// over, and what a remote turn can add is where it came from and nothing
    /// beside it. The name is not an authority: the number is still found
    /// among what is really waiting, by the turn, when it is answered.
    #[must_use]
    pub fn from_a_machine(mut self, machine: &str) -> Self {
        self.from = Some(machine.to_owned());
        self
    }

    /// The number to answer it by.
    ///
    /// A number and not a handle, on the way back as on the way in: what it
    /// names is found among the changes actually waiting, by the turn, at the
    /// moment it is answered.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.number
    }

    /// What the person is being asked.
    #[must_use]
    pub fn sentence(&self) -> &Wording {
        &self.sentence
    }

    /// How many seconds are left to answer, and nothing once it has lapsed.
    #[must_use]
    pub fn lapses_in(&self) -> Option<u64> {
        self.lapses_in
    }

    /// Which machine this change was proposed from, when it was proposed from
    /// another one — `None` for a change an agent on this machine proposed.
    #[must_use]
    pub fn from(&self) -> Option<&str> {
        self.from.as_deref()
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use crate::testing::{a_change_waiting, an_hour_in, the_change, the_moment};
    use crate::wording::CameFrom;

    /// **A change waiting carries the sentence it is waiting on.** A number on
    /// its own would be a shell asking somebody to approve *change 7*.
    #[test]
    fn a_change_waiting_carries_the_sentence_the_person_is_being_asked() {
        let (approvals, strings) = a_change_waiting();
        let waiting = the_change(&approvals);
        let standing = Standing::of(waiting, &strings, the_moment());
        assert_eq!(standing.number(), waiting.id.as_u64());
        assert!(
            standing.sentence().text().contains("march-final.pdf"),
            "{standing:?}"
        );
        assert_eq!(standing.sentence().came_from(), CameFrom::TheSource);
    }

    /// The seconds left are counted from the machine's moment, and a question
    /// that has stopped standing carries nothing rather than a zero somebody
    /// would draw as *no time at all*.
    #[test]
    fn how_long_is_left_is_a_duration_and_nothing_once_it_has_lapsed() {
        let (approvals, strings) = a_change_waiting();
        let waiting = the_change(&approvals);
        let standing = Standing::of(waiting, &strings, the_moment());
        assert_eq!(standing.lapses_in(), Some(300));

        let lapsed = Standing::of(waiting, &strings, an_hour_in());
        assert_eq!(lapsed.lapses_in(), None);
    }

    /// Nothing here reads a clock, so the same change at the same moment is the
    /// same answer however many times it is asked for.
    #[test]
    fn nothing_here_reads_a_clock() {
        let (approvals, strings) = a_change_waiting();
        let waiting = the_change(&approvals);
        assert_eq!(
            Standing::of(waiting, &strings, the_moment()),
            Standing::of(waiting, &strings, the_moment())
        );
    }

    /// **A change names the file it touches**, from what its call asks the
    /// grants about; a message written before the field reads back as one
    /// touching nothing, and one that touches nothing writes no field at all.
    #[test]
    fn a_change_names_what_it_touches_and_an_older_message_reads_as_before() {
        let (approvals, strings) = a_change_waiting();
        let standing = Standing::of(the_change(&approvals), &strings, the_moment());
        assert_eq!(
            standing.touches(),
            [crate::Touched::Path(
                "/home/anna/Invoices/march.pdf".to_owned()
            )]
        );
        let written = serde_json::to_string(&standing).unwrap();
        assert!(
            written.contains(r#""touches":[{"path":"/home/anna/Invoices/march.pdf"}]"#),
            "{written}"
        );

        let older =
            r#"{"number":7,"sentence":{"text":"…","came_from":"the-source"},"lapses_in":300}"#;
        let back: Standing = serde_json::from_str(older).unwrap();
        assert!(back.touches().is_empty());
        assert!(
            !serde_json::to_string(&back).unwrap().contains("touches"),
            "a change touching nothing wrote the field"
        );
    }

    /// **A change says what its verb says it changes and leaves alone**, and
    /// a message written before the two reads back as one saying neither.
    #[test]
    fn a_change_says_what_its_verb_does_and_an_older_message_says_nothing() {
        let (approvals, strings) = a_change_waiting();
        let standing = Standing::of(the_change(&approvals), &strings, the_moment());
        assert_eq!(
            standing.changes().map(Wording::text),
            Some("Gives one file a new name, in the folder it is in.")
        );
        assert_eq!(
            standing.leaves().map(Wording::text),
            Some("What is in it stays the same, and no other file is changed or replaced.")
        );
        let older =
            r#"{"number":7,"sentence":{"text":"…","came_from":"the-source"},"lapses_in":300}"#;
        let back: Standing = serde_json::from_str(older).unwrap();
        assert!(back.changes().is_none() && back.leaves().is_none());
    }

    /// What is written is what is read back.
    #[test]
    fn a_change_waiting_reads_back_as_what_was_written() {
        let (approvals, strings) = a_change_waiting();
        let standing = Standing::of(the_change(&approvals), &strings, the_moment());
        let written = serde_json::to_string(&standing).unwrap();
        let back: Standing = serde_json::from_str(&written).unwrap();
        assert_eq!(back, standing);
    }

    /// **A change from a paired machine says which machine**, by the name the
    /// person gave it; a change from this machine says nothing, and a message
    /// written without the field reads back as one from this machine.
    #[test]
    fn a_change_from_a_paired_machine_says_which_and_a_local_one_says_nothing() {
        let (approvals, strings) = a_change_waiting();
        let local = Standing::of(the_change(&approvals), &strings, the_moment());
        assert_eq!(local.from(), None);
        let written = serde_json::to_string(&local).unwrap();
        assert!(!written.contains(r#""from""#), "{written}");

        let remote = local.clone().from_a_machine("the reception machine");
        assert_eq!(remote.from(), Some("the reception machine"));
        assert_eq!(remote.number(), local.number());
        assert_eq!(remote.sentence(), local.sentence());
        let written = serde_json::to_string(&remote).unwrap();
        let back: Standing = serde_json::from_str(&written).unwrap();
        assert_eq!(back, remote);

        let older =
            r#"{"number":7,"sentence":{"text":"…","came_from":"the-source"},"lapses_in":300}"#;
        let back: Standing = serde_json::from_str(older).unwrap();
        assert_eq!(back.from(), None);
    }

    /// The sentence is one this machine really declares, so what crosses is a
    /// sentence rather than a key — which is the thing a client cannot check
    /// for the daemon.
    #[test]
    fn the_sentence_that_crosses_is_one_the_machine_declares() {
        let (approvals, strings) = a_change_waiting();
        let standing = Standing::of(the_change(&approvals), &strings, the_moment());
        assert!(!standing.sentence().is_a_bug(), "{standing:?}");
    }

    /// **A waiting typing carries its whole text, exactly, to whoever draws
    /// the card** — newline, tab, an accented letter, an emoji and a character
    /// nobody can see among it — and an older message reads as carrying none.
    ///
    /// What would have to be true for this to pass while broken: the card not
    /// drawing `Standing::texts`. It does not yet: the block's look is the
    /// owner's or the design file's to settle
    /// (`docs/design/the-ask-alo-task-window.md`, *A change that carries text*).
    #[test]
    fn a_waiting_typing_carries_its_whole_text_on_the_wire() {
        use alo_capability::{Approvals, Given, Grant, Grantee, Grants, Proposal, Reach};
        let text = "Hello\n\tcaf\u{e9} \u{1f30d} \u{200b}end";
        let mut grants = Grants::default();
        grants.grant(
            Grant::checked(
                "@typing",
                Reach::Application("com.vscodium.codium".to_owned()),
                the_moment(),
                std::time::Duration::from_secs(3600),
            )
            .unwrap(),
        );
        let verbs = alo_adapters::fallback_verbs::fallback_verbs().unwrap();
        let call = verbs
            .call(
                alo_adapters::fallback_verbs::TYPE_TEXT,
                &[
                    ("application", Given::text("com.vscodium.codium")),
                    ("name", Given::text("hello.txt")),
                    ("text", Given::text(text)),
                ],
            )
            .unwrap();
        let proposal = Proposal::checked(
            &call,
            &Grantee::named("@typing"),
            &grants,
            the_moment(),
            std::time::Duration::from_secs(300),
        )
        .unwrap();
        let mut approvals = Approvals::default();
        approvals.propose(proposal);
        let waiting = approvals.waiting_at(the_moment()).next().unwrap();
        let (_, strings) = a_change_waiting();
        let standing = Standing::of(waiting, &strings, the_moment());
        assert_eq!(
            standing.operation(),
            Some(("accessible.type_text", "hello.txt"))
        );
        assert_eq!(standing.texts(), [crate::ATextToApprove::of("text", text)]);

        let back: Standing =
            serde_json::from_str(&serde_json::to_string(&standing).unwrap()).unwrap();
        let carried = back.texts().first().unwrap();
        assert_eq!(carried.text(), text, "the text changed on the wire");
        let shown = carried.shown();
        assert_eq!(shown.as_given(), text);
        assert_eq!(shown.unseen(), 1, "the invisible character is not marked");

        let older =
            r#"{"number":7,"sentence":{"text":"…","came_from":"the-source"},"lapses_in":300}"#;
        let older: Standing = serde_json::from_str(older).unwrap();
        assert!(older.texts().is_empty());
        let rename = Standing::of(the_change(&a_change_waiting().0), &strings, the_moment());
        assert!(!serde_json::to_string(&rename).unwrap().contains("texts"));
    }

    #[test]
    fn only_a_button_and_an_exact_file_open_are_eligible() {
        use alo_capability::Given;
        let mut verbs = alo_adapters::fallback_verbs::fallback_verbs().unwrap();
        alo_applications::declare_opening_a_file_into(&mut verbs).unwrap();
        let app = ("application", Given::text("org.aloworld.Galculator"));
        let press = |kind: &str| {
            verbs
                .call(
                    "accessible.activate_control",
                    &[
                        app.clone(),
                        ("kind", Given::text(kind)),
                        ("name", Given::text("3")),
                    ],
                )
                .unwrap()
        };
        assert_eq!(
            Standing::operation_of(&press("button")),
            Some(("accessible.activate_control".into(), "3".into()))
        );
        assert_eq!(Standing::operation_of(&press("check_box")), None);
        let open = verbs
            .call(
                "open_file_in_application",
                &[app, ("path", Given::text("/tmp/summary.txt"))],
            )
            .unwrap();
        assert_eq!(
            Standing::operation_of(&open),
            Some(("open_file_in_application".into(), String::new()))
        );
        let (approvals, strings) = a_change_waiting();
        assert!(
            Standing::of(the_change(&approvals), &strings, the_moment())
                .operation()
                .is_none()
        );
    }
}
