//! How one turn of the loop ended.
//!
//! Five ends, and every one of them is a thing that happened rather than an
//! error: a change waiting for a person is the **success** this loop is for,
//! and running out of rounds is a fact about the model rather than a fault in
//! the machine.
//!
//! # A change waiting is the end, not a step
//!
//! `CLAUDE.md`: *reads answer, changes wait*. So a turn reads as far as it needs
//! to and then proposes once, and the proposal is where the loop stops —
//! because what happens next is a person reading a sentence, which is not
//! something an agent does. The approval arrives on the **other** door, which
//! this crate cannot reach.
//!
//! **The loop stops; the turn does not.** This said until 2026-10-26 that the
//! proposal was not something this crate may wait for, and the process exited
//! on it — which ended the turn with the question inside it, so nothing was
//! ever waiting by the time the person's shell asked. The loop still ends at
//! the proposal; [`crate::holding_the_turn`] keeps the turn open after it until
//! the person has answered, for as long as [`WhatHappened::AChangeIsWaiting`]'s
//! `stands_for` and no longer.
//!
//! A turn that proposed twice would be a turn asking a person two questions
//! about one request, and the second would arrive with the first unanswered. So
//! the first proposal ends it.

use alo_instructing::AStep;
use alo_protocol::ToAnAgent;

/// How a turn ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhatHappened {
    /// A change is waiting for the person, under this number, on that sentence.
    ///
    /// **The end this loop exists to reach.** Everything before it was reading.
    AChangeIsWaiting {
        /// The number the person approves or declines by.
        number: u64,
        /// The sentence they will read, already in their own language.
        sentence: String,
        /// Every read this turn made on the way, oldest first.
        after: Vec<AStep>,
        /// How long the daemon said the question stands, and [`None`] when it
        /// did not say.
        ///
        /// **The daemon's figure, not one chosen here** — `proposal-seconds` in
        /// the machine's description. It bounds how long the turn is held open
        /// for a person who never answers; a person who answers ends the hold
        /// at once.
        stands_for: Option<std::time::Duration>,
        /// The line the model wrote to propose it, as it wrote it — what a turn
        /// that goes on after the person's answer shows the model beside that
        /// answer (`crate::driving::driving_on`).
        proposed: String,
    },
    /// **A call for an application was refused, and the turn pauses for the
    /// person** — only where the drive was asked to
    /// (`crate::HowFar::pausing_for_an_application`). Their shell asks its
    /// daemon which application was wanted and may ask them to let alo use it
    /// (the owner's decision of 2026-11-16). If they do, `again` is sent once more and waits
    /// for its own approval; if not, `refusal` is shown to the model as a step,
    /// as any refusal is ([`Self::going_on_without_it`]).
    AnApplicationWasRefused {
        /// The line the model wrote, as it wrote it.
        proposed: String,
        /// The request, exactly as it was sent, to send again.
        again: alo_protocol::FromAnAgent,
        /// The refusal, as the model is shown one.
        refusal: String,
        /// Every step this turn took before it, oldest first.
        after: Vec<AStep>,
    },
    /// The request needed no change, and this is the answer to it.
    ///
    /// A model that read what it needed and then answered in words rather than
    /// proposing: *"where is that file?"* is finished by the answer and has
    /// nothing to approve.
    ItWasAnsweredInWords {
        /// What the model said, in its own words and never inside one of ours.
        said: String,
        /// Every read this turn made on the way, oldest first.
        after: Vec<AStep>,
    },
    /// The machine refused something, and this is what it said.
    ///
    /// The sentence is the refusing crate's own, rendered in the person's
    /// language by the daemon. Nothing here rewords it.
    ItWasRefused {
        /// What to tell the person.
        said: String,
        /// How far it had got, oldest first.
        after: Vec<AStep>,
    },
    /// **The person stopped it** (ADR 0139): the shell shut its side of the
    /// request, and the loop asked for nothing more. Not a refusal and not a
    /// fault; what was done before it is in `after`.
    ItWasStopped {
        /// What was asked and answered before the Stop arrived.
        after: Vec<AStep>,
    },
    /// The turn used every round it had without finishing.
    ///
    /// Not a refusal and not a fault: the model kept asking for reads and never
    /// proposed or answered. What a person is told about it is a surface's to
    /// decide, which is why there is no sentence here.
    ItRanOutOfRounds {
        /// Everything it did ask for, oldest first.
        after: Vec<AStep>,
    },
    /// The machine could not be asked at all.
    ///
    /// The door, not the turn: no daemon, or something on the socket that is
    /// not this protocol. English, because its reader is fixing the machine.
    TheMachineCouldNotBeAsked {
        /// What went wrong, in English.
        why: String,
        /// How far it had got, oldest first.
        after: Vec<AStep>,
    },
}

impl WhatHappened {
    /// Every read this turn made, however it ended.
    ///
    /// One accessor rather than five matches at every call site, and the reason
    /// it exists at all: **a turn that got three steps in and then failed did
    /// those three things**, and a surface that showed nothing because the end
    /// was a failure would be hiding work the record already has.
    #[must_use]
    pub fn after(&self) -> &[AStep] {
        match self {
            Self::AChangeIsWaiting { after, .. }
            | Self::AnApplicationWasRefused { after, .. }
            | Self::ItWasAnsweredInWords { after, .. }
            | Self::ItWasRefused { after, .. }
            | Self::ItRanOutOfRounds { after }
            | Self::ItWasStopped { after }
            | Self::TheMachineCouldNotBeAsked { after, .. } => after,
        }
    }

    /// **What was carried out without the OK on the way**, because the person
    /// chose full access (ADR 0149): one sentence for each, in the person's
    /// language as the machine worded it, oldest first — whichever way the
    /// turn ended.
    ///
    /// Read back from the steps, which keep what the machine answered whole.
    /// It is what the person is told, because nobody asked them: a model's
    /// last words are its own and may not mention it, and a turn that ended in
    /// a refusal still did what it did before it.
    #[must_use]
    pub fn done_without_asking(&self) -> Vec<String> {
        done_without_asking_in(self.after())
    }

    /// Whether this is the end a request that changes something reaches.
    #[must_use]
    pub const fn is_waiting_for_the_person(&self) -> bool {
        matches!(
            self,
            Self::AChangeIsWaiting { .. } | Self::AnApplicationWasRefused { .. }
        )
    }

    /// **The steps a turn goes on from when nobody let alo use the application**:
    /// every step so far, then the model's call beside its refusal, as any
    /// refused call is shown. [`None`] for every other end.
    #[must_use]
    pub fn going_on_without_it(&self) -> Option<Vec<AStep>> {
        let Self::AnApplicationWasRefused {
            proposed,
            refusal,
            after,
            ..
        } = self
        else {
            return None;
        };
        let mut steps = after.clone();
        steps.push(AStep::of(proposed, refusal));
        Some(steps)
    }

    /// **The steps a turn goes on from after the person answered the change it
    /// left waiting**: every step so far, then the model's proposal beside what
    /// the answer did, exactly as full access shows the same change
    /// (`crate::shown_after_an_answer`;
    /// `docs/contracts/asking-socket.md`, *The turn goes on after an answer*).
    /// [`None`] when nothing was waiting.
    #[must_use]
    pub fn going_on_after(&self, told: &alo_protocol::ToAPerson) -> Option<Vec<AStep>> {
        let Self::AChangeIsWaiting {
            proposed,
            after,
            sentence,
            ..
        } = self
        else {
            return None;
        };
        let mut steps = after.clone();
        steps.push(AStep::of(
            proposed,
            &crate::shown_after_an_answer::the_step_after_an_answer(told, sentence)?,
        ));
        Some(steps)
    }
}

/// One daemon-reported automatic action. Keep only the display sentence and
/// execution status. Neither verifies that the person's goal was achieved.
#[derive(Debug, PartialEq, Eq)]
pub struct AutomaticAction {
    /// Localized wording supplied by the machine.
    pub sentence: String,
    /// Distinguish an unsuccessful process from missing application confirmation.
    pub status: alo_protocol::ExecutionStatus,
    /// True only for confirmed execution. See status for other outcomes.
    pub succeeded: bool,
}

/// Read automatic results in step order. Approved steps use a separate kind.
/// Only the typed reply determines success, regardless of the display text.
pub fn automatic_actions_in(steps: &[AStep]) -> impl Iterator<Item = AutomaticAction> + '_ {
    steps.iter().filter_map(|step| {
        let ToAnAgent::DoneWithoutAsking { did, said } =
            ToAnAgent::read(step.what_came_back()).ok()?
        else {
            return None;
        };
        let status = did.execution_status();
        Some(AutomaticAction {
            sentence: said.text().to_owned(),
            succeeded: status == alo_protocol::ExecutionStatus::Completed,
            status,
        })
    })
}

/// Display sentences for automatic actions, including unsuccessful commands.
#[must_use]
pub fn done_without_asking_in(steps: &[AStep]) -> Vec<String> {
    automatic_actions_in(steps)
        .map(|action| action.sentence)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alo_protocol::Done;
    use alo_strings::Filling;

    #[test]
    fn automatic_results_keep_order_and_use_status_even_with_identical_words()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut vocabulary = alo_strings::Vocabulary::empty();
        alo_capability::declare_into(&mut vocabulary).map_err(|_| "missing vocabulary")?;
        let words = alo_strings::Strings::of(vocabulary);
        let said = words.say(
            &alo_capability::words::DONE_AFTER_AN_APPROVAL.key(),
            &Filling::of("sentence", "same".to_owned()),
        );
        let mut steps = vec![AStep::of("{}", "untrusted text")];
        for (returned, took_too_long) in [
            (Some(0), false),
            (Some(1), false),
            (None, false),
            (Some(0), true),
        ] {
            let did = Done::RanACommand {
                returned,
                took_too_long,
                said: "private output".into(),
                cut_short: false,
                sent_bytes: None,
            };
            steps.push(AStep::of(
                "{}",
                &ToAnAgent::done_without_asking(did, &said).written()?,
            ));
        }
        steps.push(AStep::of(
            "{}",
            &ToAnAgent::done_without_asking(Done::Renamed { now_at: None }, &said).written()?,
        ));
        assert_eq!(
            automatic_actions_in(&steps)
                .map(|a| a.succeeded)
                .collect::<Vec<_>>(),
            [true, false, false, false, true]
        );
        assert_eq!(done_without_asking_in(&steps), vec![said.text(); 5]);
        for action in [
            Done::of_a_press("app", "button", "Save", true),
            Done::of_a_file_opened(
                "open-file",
                "app",
                Some(("private.txt".into(), "private window".into())),
            ),
        ] {
            let step = AStep::of(
                "{}",
                &ToAnAgent::done_without_asking(action, &said).written()?,
            );
            assert_eq!(
                automatic_actions_in(&[step]).collect::<Vec<_>>(),
                [AutomaticAction {
                    sentence: said.text().to_owned(),
                    status: alo_protocol::ExecutionStatus::Unknown,
                    succeeded: false,
                }]
            );
        }
        Ok(())
    }
}
