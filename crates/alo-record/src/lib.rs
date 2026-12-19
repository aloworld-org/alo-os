//! What an agent did, and what it was stopped from doing.
//!
//! This crate is
//! [ADR 0001](../../../docs/decisions/0001-the-capability-model.md) §7 as
//! working code. Every execution **and every refusal** is kept with what ran,
//! under whose authority, from which approval and against which grant — and
//! "explain what it did" is a query put to [`Record`], not a log somebody
//! greps.
//!
//! **The refusals are the point.** A record keeping only successes cannot
//! answer what a security review actually asks, which is not *what did it do*
//! but *what did it try*. So all ten things that can happen are kept, and
//! five of them are ways of being stopped:
//!
//! | | |
//! |---|---|
//! | [`Happened::Ran`] | It ran, with ADR 0001 §7's four answers |
//! | [`Happened::Stopped`] | A properly formed call that was refused — and [`Stopped`] says where in the journey |
//! | [`Happened::TurnedAway`] | Something that never became a call at all |
//! | [`Happened::AnsweredHere`] | A question answered on this machine ([ADR 0008](../../../docs/decisions/0008-where-inference-happens.md)) |
//! | [`Happened::NeverPutAnywhere`] | A question a rule refused before it was put anywhere |
//! | [`Happened::GrantsNotReadAgain`] | The person's grants were not read again, so the service went on under the list it had |
//! | [`Happened::Paired`] | A pairing with another machine was kept on this one ([ADR 0003](../../../docs/decisions/0003-the-network-is-not-authority.md)) |
//! | [`Happened::WorkspaceOpened`] | The person opened a workspace discovery found, at the address measured at that moment ([ADR 0003](../../../docs/decisions/0003-the-network-is-not-authority.md)) |
//! | [`Happened::NotBounded`] | There was no boundary to run a turn's work inside, so nothing ran ([ADR 0015](../../../docs/decisions/0015-the-kernel-learns-what-a-turn-is.md)) |
//! | [`Happened::Left`] | Something left this machine (law 1) |
//! | [`Happened::HeldBack`] | Something the egress policy refused to let leave |
//! | [`Happened::LeftOnItsOwn`] | alo OS reached the network with nobody having asked (★ *no telemetry*) |
//! | [`Happened::Updated`] | This machine started on a different build of its system than the one it ran before |
//! | [`Happened::RolledBack`] | This machine went back to the build it ran before, because the person asked it to |
//! | [`Happened::Brokered`] | The privileged broker handed a system verb on under an approval, or refused the request ([`brokered`]) |
//! | [`Happened::SleptThrough`] | A turn was under way when the machine slept, and carried on or was stopped when it woke |
//! | [`Happened::Undone`] | The person put back what an agent had changed, or asked to and it did not happen ([ADR 0045](../../../docs/decisions/0045-what-undoing-rewinds-to.md)) |
//! | [`Happened::PutBack`] | The person put folders back as they were from a place this machine kept, through the record window or `alo-back` — or asked to, and none went back |
//! | [`Happened::AtGitHub`] | The person signed in to GitHub or out of it from their own desktop, or tried and it did not finish ([`at_github`]) |
//!
//! # The two with nobody in them
//!
//! Eight of the ten are an agent's, and answer *whose authority was this
//! under*. Two are nobody's and have **no agent field** — [`Entry::agent`]
//! answers `None` for both, because nobody granted alo OS permission to sign
//! somebody in, and nobody granted it permission to hold the person's own list
//! of grants; a name in either position would be an authority the record
//! invented. [`happened`] has the reasoning, and it is the answer `alo-egress`
//! already gave one crate earlier.
//!
//! They are not the same absence twice. The machine's own errand reached the
//! network and says which of its reasons it was ([`Happened::errand`]); the
//! grants not being read again reached nothing at all, and answers neither
//! question. It is the person's act failing rather than the machine's
//! succeeding.
//!
//! The errand is still a departure: [`Only::Egress`] finds it, so *what left
//! this machine today* answers with everything that left. [`Only::OnItsOwn`] is
//! the half of that nobody caused.
//!
//! It has the other half too, over the whole record rather than over the
//! departures. [`Only::ByAnAgent`] finds everything **with** a name in that
//! column, which is what somebody who declined the agent entirely
//! ([`alo_capability::Agent`], ADR 0009) puts to their own record: *is there
//! anything in here that an agent did?* Naming every agent that might have run
//! and trusting the list is no way to establish that none did.
//!
//! # And what another machine caused, told apart from what this one did
//!
//! ADR 0003: a verb that arrives from a paired machine is evaluated against
//! this machine's grants, approved by this machine's person, and *recorded
//! here, with the origin machine named*. It walks the same journey and makes
//! the same entries as a local verb, and every entry can then carry one thing
//! more — [`Entry::origin`], the name this machine's person gave the machine it
//! came from. [`Only::FromAnotherMachine`] asks for everything with one, the
//! question a paired machine put to this one's models included, so *what has
//! the machine down the corridor done on mine* is one question rather than one
//! per door. [`entry`] has the reasoning, and it is additive: an entry caused
//! here carries no field, and `format` stays `1`.
//!
//! # What left, kept once
//!
//! Law 1 asks *what left this machine today* and law 1's answer has to be one
//! entry per departure. An answer from a provider is both a departure and where
//! an answer came from, so it is **one** entry — the departure — and the
//! destination says everything an inference source said. A question answered
//! here never left and is [`Happened::AnsweredHere`], which has nowhere to
//! name. [`happened`] has the reasoning.
//!
//! The guarantee that goes with it is [`departed`]'s: an egress entry can only
//! be made from an [`alo_egress::Departing`], and the indicator is the only
//! maker of one of those. **An egress the indicator never showed is not an
//! entry that can be written**, and neither is one it showed and the record
//! then contradicted. The same holds of an errand and an
//! [`alo_egress::Underway`], which is the whole of what makes the record of
//! ★ *no telemetry* worth more than the sentence.
//!
//! # Why this is not part of `alo-capability`
//!
//! Because the record must be able to read itself back, and the capability
//! model must not. [`alo_capability::Call`], [`alo_capability::Value`] and
//! [`alo_capability::Proposal`] serialise and deliberately do not deserialise:
//! one read back off a disk would be a call nothing had validated, and a type
//! whose whole meaning is *this was checked* would become a promise instead of
//! a fact. A record has the opposite job — it exists to be read back — so it
//! keeps its own types, [`What`] and [`Written`], and there is no way from
//! either of them to anything that runs. **A record is evidence, not an
//! instruction.**
//!
//! The second reason is what a reader has to hold in their head. `alo-capability`
//! decides; this crate remembers. Keeping them apart means the crate that
//! decides depends on nothing but `serde` and `thiserror`, which is what keeps
//! it small enough to be audited by somebody who did not write it — and it
//! means nothing on the deciding path can reach the record, so a future grant
//! list cannot quietly start writing entries about itself.
//!
//! # Telling the time
//!
//! Nothing here reads the clock, as in `alo-capability` and for the same
//! reason. [`Entry::ran`], [`Entry::left`] and [`Entry::left_on_its_own`] are
//! the exceptions that prove it: each takes its moment from the thing it is
//! recording — the moment the grants were asked, and the moment the egress went
//! on the indicator — because that is the moment it was allowed to happen, and
//! not the one the writing happened at.
//!
//! # What is not kept
//!
//! **Not what was asked.** [`Happened::AnsweredHere`] records that a question
//! was answered and never the question, and [`Happened::Left`] records where
//! something went and never what went — a record that kept those would be a
//! transcript of everything a person ever said to their machine, which is the
//! thing this product exists not to be.
//!
//! **Not the arguments of a call that never validated.** They are whatever a
//! model was persuaded to send, and an entry that carried them would look like
//! every other entry while saying something nobody did.

#![doc(html_root_url = "https://github.com/aloworld-org/alo-os")]

pub mod as_an_administrator;
pub mod asked_an_application;
pub mod at_github;
pub mod brokered;
pub mod departed;
pub mod entry;
pub mod explain;
pub mod happened;
pub mod let_go;
pub mod line;
pub mod record;
pub mod verbs;
pub mod what;
pub mod what_touched_a_file;
pub mod words;
pub mod written;

#[cfg(test)]
mod test_calls;
#[cfg(test)]
mod testing;

pub use as_an_administrator::AsAnAdministrator;
pub use asked_an_application::{Answered, Given, Road, SentDuring};
pub use at_github::{AtGitHub, WhyNotSignedIn};
pub use brokered::AtTheBroker;
pub use entry::{ActionAttempt, Entry};
pub use explain::{Asking, Only};
pub use happened::{Happened, Stopped};
pub use let_go::{Forgone, WhyLetGo};
pub use line::Line;
pub use record::Record;
pub use verbs::{Declaring, declare_into as declare_verbs_into, record_verbs};
pub use what::What;
pub use what_touched_a_file::{NotAsked, OneThingDone, WhatTouchedIt, asked_about, what_touched};
pub use words::{EVERY_WORD, Word, WordsError, declare_into, record_words};
pub use written::Written;
