//! One entry: a moment, and what happened at it.
//!
//! There is one constructor for each point in the journey ADR 0001 §5 and §7
//! describe, and between them they cover all of it: a call that never formed, a
//! change that was never put to anybody, a change a person declined, a call
//! refused at the moment it would have run, a call that ran, and a question
//! answered on this machine.
//!
//! **Egress is the other half, and it is [`crate::departed`]'s.** What an agent
//! caused to leave is decided by a different crate, guaranteed by a different
//! type and changed for different reasons, so it is a file of its own — law 4.
//! Between the two there is nothing an agent causes that goes unrecorded.
//!
//! **Nothing here reads the clock**, as in [`alo_capability`] and for the same
//! reason: the moment is passed in, so a record can be written about a moment
//! that has been decided once rather than about whenever the writing happened.
//! [`Entry::ran`] is the exception that proves it — it takes its moment from
//! the [`Authorised`] itself, because the moment that matters is the one the
//! grants were asked at, and that moment already exists.
//!
//! **Every constructor that writes down a call takes the strings** (item 9g).
//! A call carries what names the sentence a person approves and the values that
//! fill it, and the words are asked for here, once, with the vocabulary that
//! person reads — the rule [`Entry::refused`] has kept since 9e, now covering
//! what ran as well as what did not.
//!
//! # Where it came from, when it came from another machine
//!
//! ADR 0003: *B records it, with A named as the origin.* A verb that arrived
//! from a paired machine walks the same journey as one an agent on this machine
//! asked for — the same constructors above, the same four answers — and one
//! thing more is true of it, which is which machine it came from. That is
//! [`Entry::from_another_machine`], a stamp put on an entry already made rather
//! than a second set of constructors, so that a remote turn cannot write down a
//! kind of event a local one could not: what it adds is an origin and nothing
//! else. [`Entry::origin`] answers it, and answers it for the question a
//! paired machine put to this one's models as well, which carried its origin
//! inside [`Happened::AnsweredForAnotherMachine`] before there was a field for
//! it.
//!
//! **The name is the one this machine's person gave the other when they
//! paired**, for the reason that variant gives: it is the only name here anybody
//! on this machine has reason to trust. It is additive, and `format` stays `1`:
//! an entry with nowhere to have come from carries no field, and a reader that
//! has never heard of one ignores it.

use std::time::SystemTime;

use alo_capability::{Authorised, Call, Grantee, Proposal, Refused};
use alo_strings::{Said, Strings};
use serde::{Deserialize, Serialize};

use crate::happened::{Happened, Stopped};
use crate::let_go::{Forgone, WhyLetGo};
use crate::line::Line;
use crate::what::What;

/// Correlates daemon records across a restart. This is neither a grant nor
/// evidence that an operation ran. Never use it to authorize a retry.
///
/// The entire identity is optional on an entry. Within it all three fields
/// are required so a partial record cannot silently identify attempt zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ActionAttempt {
    /// Opaque daemon-generated identifier, independent of user content.
    pub task: [u8; 16],
    /// Zero-based logical action within this task, stable across retries.
    pub step: u32,
    /// Zero for the first execution attempt of this step.
    pub attempt: u32,
}

/// One thing that happened, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The moment it happened.
    at: SystemTime,
    /// What happened.
    happened: Happened,
    /// The machine it was caused from, when it was caused from another one
    /// (ADR 0003), by the name this machine's person gave it when they paired.
    ///
    /// Absent — not present and empty — for everything caused on this
    /// machine, so a record written before there was such a thing as a remote
    /// turn reads back exactly as it was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<Line>,
    /// What the person was told the execution came to, in the words they were
    /// told it in — what a converted copy could not carry, for one (ADR 0039).
    ///
    /// Absent, not present and empty, when nothing was told beyond the call
    /// itself, so a record written before there was such a thing reads back
    /// exactly as it was written.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    told: Vec<Line>,
    /// The place this machine kept before the change, by the name of its
    /// directory — the link from what ran to what can put it back
    /// (`docs/contracts/kept-undo-folder.md`).
    ///
    /// Written on what a changing turn ran once that turn's place was kept,
    /// and on nothing else. Absent — not present and empty — when none was:
    /// an entry written before 2026-11-01, a turn that kept nothing, a read.
    /// The name is **opaque**, as the contract says every place's name is:
    /// nothing parses it, and a reader that has never heard of the field
    /// ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kept_as: Option<Line>,
    /// Whether the person had chosen **full access** (ADR 0149) at the moment
    /// this was decided — on what ran and on what was refused alike, so a
    /// reader can tell a refusal at full access from one at another level.
    ///
    /// Absent when false, so an entry written before full access existed, or
    /// at any other level, reads back exactly as it was written. Additive;
    /// `format` stays `1`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    at_full_access: bool,
    /// For a command asked for as administrator (ADR 0150): that it was,
    /// and what the person did when their password was asked for.
    ///
    /// Absent for everything else, so an entry written before there were
    /// administrator actions reads back exactly as it was written. Additive;
    /// `format` stays `1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    as_an_administrator: Option<crate::AsAnAdministrator>,
    /// For a command alo ran where no verb fits: how many bytes it sent off
    /// this machine while it ran, as the kernel counted them (ADR 0148, as
    /// amended 2026-11-13) — `0` for a command counted and seen sending
    /// nothing.
    ///
    /// Bytes and nothing else: never where, never what. Absent where nothing
    /// counted it — every other entry, a machine whose counter could not be
    /// begun, and every entry written before 2026-11-13 — so *it sent nothing*
    /// and *nobody could tell* are never one value. Additive; `format` stays
    /// `1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sent_bytes: Option<u64>,
    /// Absent on legacy and unrelated entries. Keep format 1 unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    action_attempt: Option<ActionAttempt>,
}

impl Entry {
    /// A moment and what happened at it.
    ///
    /// Crate-private, and shared with [`crate::departed`] so the egress
    /// constructors can live in a file of their own. There is no public way to
    /// make an arbitrary entry: every public constructor is a named point in
    /// the journey, which is what stops a record being handed something that
    /// never happened.
    pub(crate) fn new(at: SystemTime, happened: Happened) -> Self {
        Self {
            at,
            happened,
            origin: None,
            told: Vec::new(),
            kept_as: None,
            at_full_access: false,
            as_an_administrator: None,
            sent_bytes: None,
            action_attempt: None,
        }
    }

    /// Associate this entry with a daemon attempt without changing its outcome.
    #[must_use]
    pub const fn for_attempt(mut self, identity: ActionAttempt) -> Self {
        self.action_attempt = Some(identity);
        self
    }

    /// The recorded attempt, if one was supplied. Never infer it from time or wording.
    #[must_use]
    pub const fn action_attempt(&self) -> Option<ActionAttempt> {
        self.action_attempt
    }

    /// This entry, with how many bytes the command it is about sent off this
    /// machine while it ran, as the kernel counted them (ADR 0148, as amended
    /// 2026-11-13) — or, for [`None`], with nothing said, because nothing
    /// counted it.
    ///
    /// A stamp, for [`Entry::from_another_machine`]'s reason: it adds what was
    /// counted and cannot change what happened.
    #[must_use]
    pub const fn having_sent(mut self, bytes: Option<u64>) -> Self {
        self.sent_bytes = bytes;
        self
    }

    /// How many bytes the command this entry is about sent off this machine,
    /// when the kernel counted them.
    #[must_use]
    pub const fn sent_bytes(&self) -> Option<u64> {
        self.sent_bytes
    }

    /// This entry, as decided while the person had chosen full access
    /// (ADR 0149).
    ///
    /// A stamp, for [`Entry::from_another_machine`]'s reason: it adds the
    /// level something was decided at and cannot change what happened. What
    /// was allowed by full access rather than by a grant is said separately,
    /// on the execution itself ([`Happened::by_full_access`]).
    #[must_use]
    pub const fn at_full_access(mut self) -> Self {
        self.at_full_access = true;
        self
    }

    /// This entry, as a command asked for as administrator, and what the
    /// person did when their password was asked for (ADR 0150).
    #[must_use]
    pub const fn as_an_administrator(mut self, how: crate::AsAnAdministrator) -> Self {
        self.as_an_administrator = Some(how);
        self
    }

    /// What this entry says about being asked for as administrator, if it
    /// was.
    #[must_use]
    pub const fn asked_as_an_administrator(&self) -> Option<crate::AsAnAdministrator> {
        self.as_an_administrator
    }

    /// Whether this was decided while the person had chosen full access.
    #[must_use]
    pub const fn was_at_full_access(&self) -> bool {
        self.at_full_access
    }

    /// This entry, with the place kept before it, by that place's name.
    ///
    /// A stamp, for [`Entry::from_another_machine`]'s reason: it adds where the
    /// change can be put back from and cannot change what happened.
    #[must_use]
    pub fn kept_as(mut self, place: &str) -> Self {
        self.kept_as = Some(Line::of(place));
        self
    }

    /// The name of the place kept before this, when one was.
    #[must_use]
    pub fn kept_before_it(&self) -> Option<&Line> {
        self.kept_as.as_ref()
    }

    /// The person put `folders` back as they were from the place kept at
    /// `taken` for `did` — or asked to, and `failed` is the sentence they were
    /// shown when none of them went back.
    ///
    /// [`None`] when `folders` is empty: putting back nothing is not an act.
    /// Additive; `format` stays `1`.
    #[must_use]
    pub fn put_back(
        (taken, did): (SystemTime, &str),
        folders: &[String],
        failed: Option<&str>,
        at: SystemTime,
    ) -> Option<Self> {
        (!folders.is_empty()).then(|| {
            Self::new(
                at,
                Happened::PutBack {
                    taken,
                    did: Line::of(did),
                    folders: folders.iter().map(|folder| Line::of(folder)).collect(),
                    failed: failed.map(Line::of),
                },
            )
        })
    }

    /// This entry, as something a paired machine caused (ADR 0003).
    ///
    /// `machine` is the name this machine's person gave the other when they
    /// paired with it — their own word for it, and the only name here anybody
    /// on this machine has reason to trust. It goes through [`Line`] like every
    /// other sentence the record keeps.
    ///
    /// A stamp rather than a constructor, on purpose: everything else about the
    /// entry was decided by the constructor that made it, from the same values
    /// a local turn would have handed over, and what a remote turn can add is
    /// where it came from and nothing beside it. The name a person gave a
    /// machine is not an authority and does not become one here — the entry's
    /// `agent` is still whose grants on **this** machine permitted or refused
    /// the call.
    #[must_use]
    pub fn from_another_machine(mut self, machine: &str) -> Self {
        self.origin = Some(Line::of(machine));
        self
    }

    /// This entry, with what the person was told it came to.
    ///
    /// ADR 0039 §6: a conversion is recorded *with what the copy could not
    /// carry*, which is not the call and not the grant, and is exactly what the
    /// person was told. So it is kept as they were told it — the same sentences,
    /// each through [`Line`] — and it is a stamp rather than a field of
    /// [`Happened::Ran`], for [`Entry::from_another_machine`]'s reason: it adds
    /// what was said and cannot change what happened.
    #[must_use]
    pub fn telling(mut self, said: &[Said]) -> Self {
        self.told
            .extend(said.iter().map(|said| Line::of(said.text())));
        self
    }

    /// A verb ran.
    ///
    /// The moment comes from the authorisation rather than from the caller: it
    /// is the moment the grants were asked, which is the moment the thing was
    /// allowed to happen. A record that stamped its own time would be recording
    /// when it got round to writing.
    #[must_use]
    pub fn ran(authorised: &Authorised, strings: &Strings) -> Self {
        Self::new(
            authorised.at(),
            Happened::Ran {
                agent: Line::of(authorised.under().as_str()),
                what: What::of(authorised.call(), strings),
                from_approval: authorised.from_approval().map(|from| from.as_u64()),
                against: authorised
                    .against()
                    .iter()
                    .map(|grant| grant.as_u64())
                    .collect(),
                by_full_access: authorised.by_full_access(),
            },
        )
    }

    /// A call was refused at the moment it would have run.
    ///
    /// This is [`alo_capability::Authorised::read`] and
    /// [`alo_capability::Approved::redeem`] saying no — the grants asked last,
    /// or a change offered where only a read may go. The agent is passed in
    /// because a refusal is not an authority and does not carry one.
    ///
    /// **The strings are passed in rather than the words.** A refusal is a
    /// value until somebody asks it for a sentence, so the record asks it here
    /// with the vocabulary the person in front of the machine reads: what is
    /// written down is what they were told, and it cannot be a sentence about
    /// something else, because a caller has no way to hand one over.
    #[must_use]
    pub fn refused(refused: &Refused, agent: &Grantee, strings: &Strings, at: SystemTime) -> Self {
        Self::stopped(
            refused.call(),
            agent,
            Stopped::AtTheMoment(Line::of(refused.said(strings).text())),
            strings,
            at,
        )
    }

    /// A change was never put to a person.
    ///
    /// A read offered for approval, or a change the grants already refused —
    /// [`alo_capability::ProposalError`]. Nobody was interrupted, which is the
    /// intended behaviour and still a thing that happened.
    #[must_use]
    pub fn never_asked(
        call: &Call,
        agent: &Grantee,
        why: &str,
        strings: &Strings,
        at: SystemTime,
    ) -> Self {
        Self::stopped(
            call,
            agent,
            Stopped::BeforeAnybodyWasAsked(Line::of(why)),
            strings,
            at,
        )
    }

    /// A person declined a change.
    #[must_use]
    pub fn declined(proposal: &Proposal, strings: &Strings, at: SystemTime) -> Self {
        Self::stopped(
            proposal.call(),
            proposal.grantee(),
            Stopped::ByThePerson,
            strings,
            at,
        )
    }

    /// Something that never became a call at all.
    ///
    /// A verb that is not on the list, or an argument that did not survive
    /// validation — [`alo_capability::CallError`]. The verb name and the
    /// refusal came from outside, so both go through [`Line`], and nothing else
    /// about the attempt is kept.
    #[must_use]
    pub fn turned_away(verb: &str, why: &str, agent: &Grantee, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::TurnedAway {
                agent: Line::of(agent.as_str()),
                verb: Line::of(verb),
                why: Line::of(why),
            },
        )
    }

    /// A question was answered on this machine (ADR 0008).
    ///
    /// Who asked, and when. What was asked is not passed in and there is no
    /// field for it.
    ///
    /// **There is no source to give**, because the only source this constructor
    /// describes is this machine. A question answered anywhere else left the
    /// machine, and what left is [`Entry::left`] — which can only be made from
    /// a departure the indicator showed. That is what stops the record being
    /// able to say an answer came from a provider while saying nothing left.
    #[must_use]
    pub fn answered_here(agent: &Grantee, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::AnsweredHere {
                agent: Line::of(agent.as_str()),
            },
        )
    }

    /// A question from a paired machine, answered on this one.
    ///
    /// What the machine down the corridor writes down when it is the one with
    /// the GPU in it. `machine` is the name this machine paired the other
    /// under — its own person's word for it, which is the only name here
    /// anybody on this machine has reason to trust.
    ///
    /// **No agent, and no question.**
    /// [`Happened::AnsweredForAnotherMachine`] has both reasons, which are
    /// different reasons for the same kind of absence.
    #[must_use]
    pub fn answered_for(machine: &str, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::AnsweredForAnotherMachine {
                origin: Line::of(machine),
            },
        )
    }

    /// A question that was refused before it was put anywhere.
    ///
    /// The other ending of [`Entry::answered_here`]'s event. `why` is the
    /// sentence the person was shown, handed in already rendered so that the
    /// record and the screen cannot become two accounts of one moment — this
    /// does not word anything and has no `Strings` to word it with.
    ///
    /// **What was asked is not passed in and there is no field for it**, as
    /// above. Neither is an endpoint: `why` names the source somebody
    /// configured, which is what they read, and nothing here adds an address
    /// beside it.
    ///
    /// It goes through [`Line`] like every other sentence the record keeps, so
    /// a record stays one line per entry however it was worded.
    ///
    /// Additive; `format` stays `1`. `docs/contracts/record-file.md`'s *a new
    /// kind of `happened` is additive* is the decision, and states what an older
    /// reader does with a tag it has never heard of.
    #[must_use]
    pub fn never_put_anywhere(agent: &Grantee, why: &str, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::NeverPutAnywhere {
                agent: Line::of(agent.as_str()),
                why: Line::of(why),
            },
        )
    }

    /// This machine was asked to read the person's grants again, and did not.
    ///
    /// `why` is the sentence the person was shown, handed in already rendered
    /// so that the record and the screen cannot become two accounts of one
    /// moment — this does not word anything and has no `Strings` to word it
    /// with, exactly as [`Entry::never_put_anywhere`] does not.
    ///
    /// **No agent is passed in and there is no field for one.** Making,
    /// revoking and re-reading a grant are the person's acts; the one way an
    /// agent reaches this is by sending the message on its own door, and that is
    /// refused before anything is read. See [`Happened::GrantsNotReadAgain`].
    ///
    /// **Nothing of a grant is passed in either** — no path, no reach, no
    /// duration, no handle. Nothing was read, so there is nothing read to keep.
    ///
    /// Additive; `format` stays `1`. `docs/contracts/record-file.md`'s *a new
    /// kind of `happened` is additive* is the decision.
    #[must_use]
    pub fn the_grants_were_not_read_again(why: &str, at: SystemTime) -> Self {
        Self::new(at, Happened::GrantsNotReadAgain { why: Line::of(why) })
    }

    /// A pairing with `with` was kept on this machine.
    ///
    /// Written by whatever holds this machine's pairings — the service that
    /// owns the port — at the one moment there is one value to write it
    /// from: the second confirmation arrived and the pairing became a row.
    /// `with` is the other machine's identity as the pairing spells it; no
    /// person's name for it exists yet, and none is invented here. See
    /// [`Happened::Paired`] for why it names no agent.
    ///
    /// Additive; `format` stays `1`. `docs/contracts/record-file.md`'s *a new
    /// kind of `happened` is additive* is the decision.
    #[must_use]
    pub fn paired(with: &str, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::Paired {
                with: Line::of(with),
            },
        )
    }

    /// This machine started on build `to`, having been running build `from`.
    ///
    /// Both are content digests as the base reports them. They go through
    /// [`Line`] like every other string the record keeps; which text is a
    /// digest is decided by `alo-keeping-up`, which this crate does not
    /// depend on. See [`Happened::Updated`] for why it names no agent and when
    /// it is written.
    ///
    /// Additive; `format` stays `1`. `docs/contracts/record-file.md`'s *a new
    /// kind of `happened` is additive* is the decision.
    #[must_use]
    pub fn updated(from: &str, to: &str, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::Updated {
                from: Line::of(from),
                to: Line::of(to),
            },
        )
    }

    /// This machine started on build `to`, the one it ran before, having been
    /// running build `from` — because the person asked it to go back.
    ///
    /// Both are content digests as the base reports them, through [`Line`].
    /// See [`Happened::RolledBack`] for how it is told apart from an update and
    /// why it names no agent.
    ///
    /// Additive; `format` stays `1`.
    #[must_use]
    pub fn rolled_back(from: &str, to: &str, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::RolledBack {
                from: Line::of(from),
                to: Line::of(to),
            },
        )
    }

    /// The person put back what the entry `undid` says an agent changed.
    ///
    /// [`None`] for an entry that did not **run**: a change that was refused,
    /// one that never became a call, a departure, a pairing, an errand, another
    /// undo. Nothing in any of them changed anything of the person's, so there
    /// is nothing to put back and nothing to copy, and the honest shape is no
    /// entry rather than one with an empty account of what it reversed.
    ///
    /// **Made only from an entry that exists**, like every constructor here: an
    /// undo is written from the record the person was reading, so the moment
    /// and the sentence it names are the ones that were shown to them. See
    /// [`Happened::Undone`] for why it names no agent and why it copies rather
    /// than points.
    ///
    /// **Whether that execution could be put back is not decided here.** This
    /// crate keeps what happened and decides nothing about undoing;
    /// `alo_keeping_up::WhatWasDone` holds ADR 0045's table and
    /// `alo_updating::putting_back` is the one place the two are put beside
    /// each other.
    ///
    /// Additive; `format` stays `1`.
    #[must_use]
    pub fn undone(undid: &Self, at: SystemTime) -> Option<Self> {
        Some(Self::new(
            at,
            Happened::Undone {
                undid: undid.at,
                what: undid.what_ran()?.clone(),
                failed: None,
            },
        ))
    }

    /// The person asked to put back what the entry `undid` says an agent
    /// changed, and it did not happen.
    ///
    /// `why` is the sentence they were shown, handed in already rendered for
    /// the reason [`Entry::never_put_anywhere`] gives. [`None`] for the same
    /// entries [`Entry::undone`] answers [`None`] for, and for the same reason.
    ///
    /// An undo that failed is kept because a record that held only the undos
    /// that worked would answer *what became of my afternoon* with the half
    /// that went well. [`Happened::was_stopped`] counts it.
    ///
    /// Additive; `format` stays `1`.
    #[must_use]
    pub fn undo_failed(undid: &Self, why: &str, at: SystemTime) -> Option<Self> {
        Some(Self::new(
            at,
            Happened::Undone {
                undid: undid.at,
                what: undid.what_ran()?.clone(),
                failed: Some(Line::of(why)),
            },
        ))
    }

    /// The machine let go of what it had kept for `turns`, so none of them can
    /// be put back any more.
    ///
    /// [`None`] when `turns` is empty: an entry saying nothing was let go is a
    /// line about nothing, and a unit that ran and removed nothing has nothing
    /// to tell anybody. Written **after** the removal and for exactly what was
    /// removed, so a person reading it is reading what is true of the disk.
    ///
    /// Each turn carries the moment it ran and the sentence the person approved
    /// at the time, copied in — see [`crate::let_go`] for why it is a copy and
    /// why it is words rather than a count.
    ///
    /// Additive; `format` stays `1`.
    #[must_use]
    pub fn let_go(why: WhyLetGo, turns: &[Forgone], at: SystemTime) -> Option<Self> {
        (!turns.is_empty()).then(|| {
            Self::new(
                at,
                Happened::LetGo {
                    why,
                    turns: turns.to_vec(),
                },
            )
        })
    }

    /// The person opened `workspace`, which answered at `answers_at` when the
    /// link was looked at.
    ///
    /// Written by the service holding this machine at the moment it hands the
    /// address to the person's session, and before it does, so an address is
    /// never handed anywhere the record does not say. `workspace` is the
    /// identity it was found by and `answers_at` the address measured, as
    /// `address:port`. See [`Happened::WorkspaceOpened`] for why it names no
    /// agent and is not egress.
    ///
    /// Additive; `format` stays `1`. `docs/contracts/record-file.md`'s *a new
    /// kind of `happened` is additive* is the decision.
    #[must_use]
    pub fn a_workspace_was_opened(workspace: &str, answers_at: &str, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::WorkspaceOpened {
                workspace: Line::of(workspace),
                answers_at: Line::of(answers_at),
            },
        )
    }

    /// A turn of `agent`'s was under way when this machine slept, and when it
    /// woke the turn carried on — or, when `stopped` is given, was stopped with
    /// that sentence.
    ///
    /// `stopped` is handed in already rendered, for the reason
    /// [`Entry::never_put_anywhere`] gives. See [`Happened::SleptThrough`] for
    /// who writes it and when.
    ///
    /// Additive; `format` stays `1`.
    #[must_use]
    pub fn slept_through(agent: &Grantee, stopped: Option<&str>, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::SleptThrough {
                agent: Line::of(agent.as_str()),
                stopped: stopped.map(Line::of),
            },
        )
    }

    /// There was no boundary to run this turn's work inside, so nothing ran.
    ///
    /// `why` is the sentence the person was shown, handed in already rendered
    /// for the reason [`Entry::never_put_anywhere`] gives: the record and the
    /// screen cannot become two accounts of one moment. `machine` is what the
    /// machine said about its own boundary — which pin was gone, which map
    /// was not the one — in the words whoever administers it reads, and it is
    /// kept because that is the fact a review wants and the person's sentence
    /// deliberately does not carry.
    ///
    /// **No call is passed in and there is no field for one.** A file verb
    /// had one and a question had none; [`Happened::NotBounded`] says why the
    /// shape holds neither.
    ///
    /// Additive; `format` stays `1`. `docs/contracts/record-file.md`'s *a new
    /// kind of `happened` is additive* is the decision.
    #[must_use]
    pub fn not_bounded(agent: &Grantee, why: &str, machine: &str, at: SystemTime) -> Self {
        Self::new(
            at,
            Happened::NotBounded {
                agent: Line::of(agent.as_str()),
                why: Line::of(why),
                machine: Line::of(machine),
            },
        )
    }

    /// A command the person allowed the agent to run: inside a sealed box, or
    /// — at full access, or once they said yes to it — with none (ADR 0149).
    ///
    /// ADR 0064 keeps the record on at every one of its three levels, and this
    /// is the entry that keeps it. `alo-running` is the box and ADR 0117 is why
    /// it is a crate of its own.
    ///
    /// `returned` is [`None`] when a signal ended the command rather than the
    /// command ending itself, because a program killed by a signal has no exit
    /// status and any number put there — `0` as much as `-1` — is a sentence a
    /// person could act on that nothing said.
    ///
    /// `the_kernel_was_holding_it` is false for a run nothing boxed. Since
    /// 2026-11-08 that is every command alo runs where no verb fits — at full
    /// access, or approved at *ask me each time* — because ADR 0149 decides that
    /// then nothing alo runs is boxed (`alo_turn`'s
    /// `a_command_where_no_verb_exists`). The record says so rather than leave
    /// a reader to assume a box that was not there.
    ///
    /// **Not [`Entry::ran`], and not reachable from it.** That one takes an
    /// [`Authorised`] — a verb redeemed from an approval and checked against
    /// grants. A command is none of those things, so it has its own entry and
    /// [`Happened::ran`] deliberately answers false about it.
    ///
    /// Additive; `format` stays `1`. `docs/contracts/record-file.md`'s *a new
    /// kind of `happened` is additive* is the decision.
    #[must_use]
    pub fn ran_a_command(
        agent: &Grantee,
        program: &str,
        arguments: &[String],
        allowed: &[String],
        returned: Option<i32>,
        the_kernel_was_holding_it: bool,
        at: SystemTime,
    ) -> Self {
        Self::new(
            at,
            Happened::RanACommand {
                agent: Line::of(agent.as_str()),
                program: Line::of(program),
                arguments: arguments.iter().map(|one| Line::of(one)).collect(),
                allowed: allowed.iter().map(|one| Line::of(one)).collect(),
                returned,
                the_kernel_was_holding_it,
            },
        )
    }

    /// A command the agent asked to run, that did not run.
    ///
    /// `CLAUDE.md`'s gate is *every execution and every refusal leaves a
    /// record*, and this is the refusal half for a run. Written whether what
    /// stopped it was the level the person chose, a request that did not
    /// validate, or a box that would not close.
    ///
    /// `why` is the sentence the person was shown, handed in already rendered
    /// for the reason [`Entry::not_bounded`] gives: the record and the screen
    /// cannot become two accounts of one moment.
    ///
    /// **No arguments are taken and there is no field for them.** A request
    /// that never ran carries whatever the model was persuaded to send, and
    /// [`Happened::ACommandWasNotRun`] says why that is not kept.
    ///
    /// Additive; `format` stays `1`, as above.
    #[must_use]
    pub fn a_command_was_not_run(
        agent: &Grantee,
        program: &str,
        why: &str,
        at: SystemTime,
    ) -> Self {
        Self::new(
            at,
            Happened::ACommandWasNotRun {
                agent: Line::of(agent.as_str()),
                program: Line::of(program),
                why: Line::of(why),
            },
        )
    }

    /// A properly formed call that was stopped somewhere.
    ///
    /// Private because *where* it was stopped is not a caller's choice to make
    /// freely: each of the three has a constructor above that can only be
    /// reached from the point in the journey it describes.
    fn stopped(
        call: &Call,
        agent: &Grantee,
        how: Stopped,
        strings: &Strings,
        at: SystemTime,
    ) -> Self {
        Self::new(
            at,
            Happened::Stopped {
                agent: Line::of(agent.as_str()),
                what: What::of(call, strings),
                how,
            },
        )
    }

    /// When it happened.
    #[must_use]
    pub fn at(&self) -> SystemTime {
        self.at
    }

    /// What happened.
    #[must_use]
    pub fn happened(&self) -> &Happened {
        &self.happened
    }

    /// Whose authority it was — `None` when nobody's was.
    ///
    /// Every entry an agent caused answers this. The one that does not is the
    /// machine's own errand, and `None` is the answer rather than a gap in it:
    /// see [`crate::happened`].
    #[must_use]
    pub fn agent(&self) -> Option<&Line> {
        self.happened.agent()
    }

    /// What ran or would have run — absent when nothing ever became a call.
    #[must_use]
    pub fn what(&self) -> Option<&What> {
        self.happened.what()
    }

    /// What this undid, and when that happened — absent for everything that is
    /// not an undo.
    #[must_use]
    pub fn undid(&self) -> Option<(SystemTime, &What)> {
        self.happened.undid()
    }

    /// What this entry says **ran** — absent for everything else, a call that
    /// was refused included.
    ///
    /// Narrower than [`Entry::what`], which answers for a refusal too, and
    /// that difference is the whole of why it exists: an undo is written from
    /// a change that really happened, and one written from a change a person
    /// declined would be a record of putting back something nobody did.
    fn what_ran(&self) -> Option<&What> {
        match &self.happened {
            Happened::Ran { what, .. } => Some(what),
            _ => None,
        }
    }

    /// What the person was told the execution came to, in order — empty when
    /// nothing was told beyond the call.
    #[must_use]
    pub fn told(&self) -> &[Line] {
        &self.told
    }

    /// Which machine this was caused from, when it was caused from another one
    /// — `None` for everything caused on this machine.
    ///
    /// One question for both ways a paired machine reaches this one: a verb it
    /// asked for, stamped with [`Entry::from_another_machine`], and a question
    /// it put to this machine's models, which
    /// [`Happened::AnsweredForAnotherMachine`] carries the origin of itself. A
    /// reader asking *what did other machines cause here* should not have to
    /// know that the two arrived through different doors.
    #[must_use]
    pub fn origin(&self) -> Option<&Line> {
        self.origin.as_ref().or(match &self.happened {
            Happened::AnsweredForAnotherMachine { origin } => Some(origin),
            _ => None,
        })
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use crate::test_calls::{
        archiving_march, asking_alo, departing, fetching_a_model, files, granting, granting_both,
        hour, listing_invoices, mail, noon, proposing,
    };
    use crate::testing::in_english;
    use alo_capability::{Approvals, Grants};

    /// What ran, under whose authority, from which approval, against which
    /// grant — ADR 0001 §7's four answers, written down without the record
    /// working any of them out for itself.
    #[test]
    fn an_execution_is_recorded_with_everything_the_adr_asks_for() {
        let grants = granting_both();
        let held: Vec<_> = grants
            .active_at(noon())
            .map(|held| held.id.as_u64())
            .collect();
        let mut approvals = Approvals::default();
        let id = approvals.propose(proposing(&archiving_march(), &grants));
        let approved = approvals.approve(id, noon()).unwrap();
        let authorised = approved.redeem(&grants, noon()).unwrap();

        let entry = Entry::ran(&authorised, &in_english());
        assert_eq!(entry.at(), noon());
        assert!(entry.agent().is_some_and(|agent| agent.is("@files")));
        assert_eq!(entry.happened().from_approval(), Some(id.as_u64()));
        assert_eq!(entry.happened().against(), held);
        assert!(
            entry
                .what()
                .is_some_and(|what| what.touched("/home/anna/Archive"))
        );
    }

    /// A read ran under nobody's approval, and the record says so rather than
    /// leaving the question open.
    #[test]
    fn a_read_is_recorded_with_no_approval_because_it_needed_none() {
        let grants = granting(&["/home/anna/Invoices"]);
        let authorised = Authorised::read(&listing_invoices(), &files(), &grants, noon()).unwrap();
        let entry = Entry::ran(&authorised, &in_english());
        assert!(entry.happened().ran());
        assert_eq!(entry.happened().from_approval(), None);
        assert_eq!(entry.happened().against().len(), 1);
    }

    /// **The refusal that matters most.** The agent asked for something outside
    /// its grant and was stopped, and the record says what it tried — a record
    /// that only counted refusals could not answer a security review at all.
    #[test]
    fn a_refusal_is_recorded_with_what_was_refused() {
        let refused = Authorised::read(
            &listing_invoices(),
            &files(),
            &granting(&["/home/anna/Taxes"]),
            noon(),
        )
        .unwrap_err();
        let entry = Entry::refused(&refused, &files(), &in_english(), noon());
        assert!(entry.happened().was_stopped());
        assert!(!entry.happened().ran());
        assert!(
            entry
                .what()
                .is_some_and(|what| what.touched("/home/anna/Invoices"))
        );
        let how = entry.happened().stopped();
        assert!(
            how.and_then(Stopped::why)
                .is_some_and(|why| why.as_str().contains("has not been granted")),
            "{how:?}"
        );
    }

    /// A grant revoked between the approval and the execution stops it, and the
    /// record keeps that as the last moment rather than as an argument nobody
    /// had.
    #[test]
    fn a_grant_that_went_away_is_recorded_as_the_last_moment() {
        let mut grants = granting_both();
        let mut approvals = Approvals::default();
        let id = approvals.propose(proposing(&archiving_march(), &grants));
        let approved = approvals.approve(id, noon()).unwrap();
        assert_eq!(grants.revoke_everything_for(&files()), 2);

        let refused = approved.redeem(&grants, noon()).unwrap_err();
        let entry = Entry::refused(&refused, &files(), &in_english(), noon());
        assert!(matches!(
            entry.happened().stopped(),
            Some(Stopped::AtTheMoment(_))
        ));
    }

    /// A change the grants already refuse is never put to a person, and that is
    /// still something that happened to the machine.
    #[test]
    fn a_change_nobody_was_asked_about_is_recorded_as_such() {
        let half = granting(&["/home/anna/Invoices"]);
        let why = Proposal::checked(&archiving_march(), &files(), &half, noon(), hour())
            .unwrap_err()
            .said(&in_english())
            .into_text();
        let entry = Entry::never_asked(&archiving_march(), &files(), &why, &in_english(), noon());
        assert!(matches!(
            entry.happened().stopped(),
            Some(Stopped::BeforeAnybodyWasAsked(_))
        ));
        assert!(entry.happened().was_stopped());
    }

    /// A person saying no is recorded, and nothing is kept about why. "No" is
    /// the whole answer.
    #[test]
    fn a_person_saying_no_is_recorded_without_a_reason() {
        let grants = granting_both();
        let mut approvals = Approvals::default();
        let id = approvals.propose(proposing(&archiving_march(), &grants));
        let declined = approvals.decline(id).unwrap();
        let entry = Entry::declined(&declined, &in_english(), noon());
        assert_eq!(entry.happened().stopped(), Some(&Stopped::ByThePerson));
        assert_eq!(
            entry.happened().stopped().and_then(Stopped::why),
            None,
            "a person is not asked to justify saying no"
        );
        assert!(entry.agent().is_some_and(|agent| agent.is("@files")));
    }

    /// A verb that is not on the list never became a call, so nothing about its
    /// arguments is kept — and the name it asked under cannot rewrite the
    /// record it appears in.
    #[test]
    fn something_that_never_became_a_call_keeps_no_arguments() {
        let entry = Entry::turned_away(
            "delete_everything\u{1b}[2K",
            "there is no verb called delete_everything",
            &files(),
            noon(),
        );
        assert!(entry.what().is_none());
        assert!(entry.happened().was_stopped());
        assert_eq!(entry.happened().stopped(), None);
        let written = serde_json::to_string(&entry).unwrap();
        assert!(!written.contains('\u{1b}'), "{written}");
    }

    /// ADR 0008: that a question was answered here is recorded. **What was
    /// asked is not**, and there is no field it could go in — a record that
    /// kept the questions would be a transcript of everything a person said to
    /// their machine.
    #[test]
    fn a_question_answered_here_is_recorded_and_the_question_is_not() {
        let entry = Entry::answered_here(&mail(), noon());
        assert!(entry.agent().is_some_and(|agent| agent.is("@mail")));
        assert!(entry.what().is_none());

        // An answer given here never left, so there is nothing for law 1's
        // question to find — the zero-egress claim as an absence rather than as
        // a counter that reads zero.
        assert!(!entry.happened().caused_egress());
        assert_eq!(entry.happened().destination(), None);

        // There is nowhere in an entry for a question to be, so an entry about
        // an answer is the moment and the agent, and nothing else.
        let written = serde_json::to_string(&entry).unwrap();
        for question in ["What is in", "the contract", "Northstar"] {
            assert!(!written.contains(question), "{written}");
        }
    }

    /// An entry outlives the session that wrote it, so it has to survive being
    /// written down and read back.
    #[test]
    fn an_entry_survives_being_written_down_and_read_back() {
        let entry = Entry::declined(
            &proposing(&archiving_march(), &granting_both()),
            &in_english(),
            noon() + hour(),
        );
        let written = serde_json::to_string(&entry).unwrap();
        let read = serde_json::from_str::<Entry>(&written).ok();
        assert_eq!(read.as_ref(), Some(&entry), "{written}");
        assert_eq!(read.map(|read| read.at()), Some(noon() + hour()));
    }

    /// A record is evidence, not an instruction: nothing an entry holds is a
    /// grant, an approval or anything that could run.
    #[test]
    fn nothing_read_back_out_of_a_record_can_be_acted_on() {
        let grants = Grants::default();
        let entry = Entry::never_asked(&archiving_march(), &files(), "no", &in_english(), noon());
        let written = serde_json::to_string(&entry).unwrap();
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        // What comes back is words and numbers. There is no method on it that
        // returns a Call, an Approved or an Authorised, so the only way to run
        // the same thing again is to go round the whole journey — which, with
        // no grants, refuses.
        assert!(read.what().is_some_and(|what| what.verb().is("move_file")));
        assert!(!archiving_march().permitted_by(&grants, &files(), noon()));
    }

    /// **A turn the machine would not run without a boundary is written
    /// down**, as a refusal that is nobody's saying no: it counts as stopped,
    /// it was stopped at no point in a call's journey, it names the agent, and
    /// it carries both sentences — the person's, and the machine's own about
    /// which pin was gone.
    #[test]
    fn a_turn_with_no_boundary_is_recorded_as_the_machine_refusing() {
        let entry = Entry::not_bounded(
            &files(),
            "nothing was done: this machine cannot hold an agent inside what you granted it",
            "the boundary is not held on file_open: there is no pin at /sys/fs/bpf/alo/file_open",
            noon(),
        );

        assert!(entry.happened().was_stopped());
        assert!(!entry.happened().ran());
        assert_eq!(entry.happened().stopped(), None);
        assert!(entry.agent().is_some_and(|agent| agent.is("@files")));
        assert_eq!(entry.what(), None);
        assert!(
            entry
                .happened()
                .why_stopped()
                .is_some_and(|why| why.as_str().starts_with("nothing was done"))
        );
        assert!(matches!(
            entry.happened(),
            Happened::NotBounded { machine, .. } if machine.as_str().contains("file_open")
        ));
        assert_eq!(entry.happened().destination(), None);
        assert!(!entry.happened().caused_egress());

        let written = serde_json::to_string(&entry).unwrap();
        assert!(written.contains("\"not-bounded\""), "{written}");
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        assert_eq!(read, entry);
    }

    /// **A command the person allowed the agent to run is recorded**, with what
    /// ran, what it was allowed to reach, and how it ended.
    ///
    /// And it is **not** a verb execution: `ran()` answers false, there is no
    /// approval and no grant, because ADR 0064 is explicit that running code is
    /// not a verb. A reader counting verb executions must not find this among
    /// them.
    #[test]
    fn a_command_run_in_a_box_is_recorded_and_is_not_a_verb() {
        let entry = Entry::ran_a_command(
            &Grantee::named("@terminal"),
            "/usr/bin/cargo",
            &["build".to_owned(), "--release".to_owned()],
            &["/home/anna/project".to_owned(), "/usr/lib".to_owned()],
            Some(0),
            true,
            noon(),
        );

        assert!(entry.agent().is_some_and(|agent| agent.is("@terminal")));
        assert!(
            !entry.happened().ran(),
            "a command was counted as a verb execution"
        );
        assert!(
            !entry.happened().was_stopped(),
            "a command that ran was counted as a refusal"
        );
        assert_eq!(entry.what(), None, "a command is not a call");
        assert_eq!(entry.happened().from_approval(), None);
        assert!(entry.happened().against().is_empty());
        assert_eq!(entry.happened().why_stopped(), None);
        assert_eq!(entry.happened().stopped(), None);
        assert_eq!(entry.happened().destination(), None);
        assert!(!entry.happened().caused_egress());
        assert!(!entry.happened().on_its_own(), "somebody caused this");

        assert!(matches!(
            entry.happened(),
            Happened::RanACommand {
                program,
                arguments,
                allowed,
                returned: Some(0),
                the_kernel_was_holding_it: true,
                ..
            } if program.is("/usr/bin/cargo")
                && arguments.len() == 2
                && allowed.len() == 2
        ));

        let written = serde_json::to_string(&entry).unwrap();
        assert!(written.contains("\"ran-a-command\""), "{written}");
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        assert_eq!(read, entry);
    }

    /// **What a command alo ran sent is kept as a number of bytes, and nothing
    /// else** (ADR 0148, as amended 2026-11-13): `0` for a command counted
    /// sending nothing, and **absent** — never `0` — where nothing counted it,
    /// so an entry written before there was a count reads back as it was.
    #[test]
    fn what_a_command_sent_is_kept_as_bytes_and_absent_where_nothing_counted_it() {
        let ran = || {
            Entry::ran_a_command(
                &Grantee::named("@files"),
                "/bin/sh",
                &["-c".to_owned(), "curl https://alo.example".to_owned()],
                &[],
                Some(0),
                false,
                noon(),
            )
        };
        let uncounted = serde_json::to_string(&ran().having_sent(None)).unwrap();
        assert!(!uncounted.contains("sent_bytes"), "{uncounted}");
        assert_eq!(
            serde_json::from_str::<Entry>(&uncounted)
                .unwrap()
                .sent_bytes(),
            None
        );

        for bytes in [0, 4180] {
            let entry = ran().having_sent(Some(bytes));
            let written = serde_json::to_string(&entry).unwrap();
            assert!(
                written.contains(&format!("\"sent_bytes\":{bytes}")),
                "{written}"
            );
            let read = serde_json::from_str::<Entry>(&written).unwrap();
            assert_eq!(read.sent_bytes(), Some(bytes));
            assert_eq!(read, entry);
        }
    }

    /// **A command killed by a signal is recorded with no exit status**, because
    /// it has none and any number there would say something nothing said.
    #[test]
    fn a_command_a_signal_ended_is_recorded_without_a_status() {
        let entry = Entry::ran_a_command(
            &Grantee::named("@terminal"),
            "/usr/bin/cargo",
            &[],
            &["/home/anna/project".to_owned()],
            None,
            true,
            noon(),
        );
        assert!(matches!(
            entry.happened(),
            Happened::RanACommand { returned: None, .. }
        ));

        // And it survives the disk as an absence rather than becoming a zero.
        let written = serde_json::to_string(&entry).unwrap();
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        assert_eq!(read, entry);
        assert!(matches!(
            read.happened(),
            Happened::RanACommand { returned: None, .. }
        ));
    }

    /// **A run whose boundary the kernel was not holding says so in the
    /// record**, which is what makes `docs/features.md`'s promise about full
    /// trust keepable.
    ///
    /// Nothing passes false yet. The test is here because the field's whole
    /// purpose is the case nothing produces, and a field only ever written one
    /// way is a field nobody would notice had stopped working.
    #[test]
    fn a_run_the_kernel_was_not_watching_is_recorded_as_such() {
        let entry = Entry::ran_a_command(
            &Grantee::named("@terminal"),
            "/usr/bin/cargo",
            &[],
            &["/home/anna/project".to_owned()],
            Some(0),
            false,
            noon(),
        );
        assert!(matches!(
            entry.happened(),
            Happened::RanACommand {
                the_kernel_was_holding_it: false,
                ..
            }
        ));
        let written = serde_json::to_string(&entry).unwrap();
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        assert_eq!(read, entry);
    }

    /// **A command that did not run leaves a record too**, which is
    /// `CLAUDE.md`'s *every execution and every refusal* reaching the newest
    /// thing on this machine that can be refused.
    ///
    /// And it reads as a refusal: `was_stopped` counts it and `why_stopped`
    /// carries the sentence, so a review asking what was refused finds it.
    #[test]
    fn a_command_that_did_not_run_is_recorded_as_a_refusal() {
        let entry = Entry::a_command_was_not_run(
            &Grantee::named("@terminal"),
            "/usr/bin/cargo",
            "nothing ran, because this machine runs commands in a sealed box and the box \
             could not be closed",
            noon(),
        );

        assert!(entry.agent().is_some_and(|agent| agent.is("@terminal")));
        assert!(
            entry.happened().was_stopped(),
            "a refused command was not counted among what was refused"
        );
        assert!(!entry.happened().ran());
        assert!(
            entry
                .happened()
                .why_stopped()
                .is_some_and(|why| why.as_str().starts_with("nothing ran"))
        );
        assert_eq!(
            entry.happened().stopped(),
            None,
            "a command was stopped at no point in a call's journey"
        );
        assert_eq!(entry.what(), None);
        assert_eq!(entry.happened().from_approval(), None);
        assert!(entry.happened().against().is_empty());
        assert!(!entry.happened().caused_egress());

        let written = serde_json::to_string(&entry).unwrap();
        assert!(written.contains("\"a-command-was-not-run\""), "{written}");
        // No arguments are kept, and the shape has nowhere to put them.
        assert!(!written.contains("arguments"), "{written}");
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        assert_eq!(read, entry);
    }

    /// **A verb from a paired machine is recorded with the origin machine
    /// named** (ADR 0003), and with everything a local entry carries: the same
    /// constructor made it, and the stamp added where it came from and nothing
    /// else.
    #[test]
    fn what_a_paired_machine_caused_is_recorded_with_the_machine_named() {
        let grants = granting(&["/home/anna/Invoices"]);
        let authorised = Authorised::read(&listing_invoices(), &files(), &grants, noon()).unwrap();
        let here = Entry::ran(&authorised, &in_english());
        assert_eq!(here.origin(), None, "a local entry came from somewhere");

        let from_elsewhere =
            Entry::ran(&authorised, &in_english()).from_another_machine("the reception machine");
        assert!(
            from_elsewhere
                .origin()
                .is_some_and(|origin| origin.is("the reception machine"))
        );
        // Everything else is exactly what the local entry says: the stamp
        // changes where it came from and not what happened.
        assert_eq!(from_elsewhere.at(), here.at());
        assert_eq!(from_elsewhere.happened(), here.happened());
        assert_eq!(from_elsewhere.agent(), here.agent());
        assert_eq!(
            from_elsewhere.happened().against(),
            here.happened().against()
        );
    }

    /// **The origin is kept in the file and comes back**, and an entry with
    /// nowhere to have come from carries no field at all — so a record written
    /// before there was such a thing reads back byte for byte as it was.
    #[test]
    fn where_an_entry_came_from_survives_being_written_down_and_is_absent_otherwise() {
        let here = Entry::answered_here(&mail(), noon());
        let written = serde_json::to_string(&here).unwrap();
        assert!(!written.contains("origin"), "{written}");
        assert_eq!(serde_json::from_str::<Entry>(&written).ok(), Some(here));

        let from_elsewhere =
            Entry::answered_here(&mail(), noon()).from_another_machine("the reception machine");
        let written = serde_json::to_string(&from_elsewhere).unwrap();
        assert!(
            written.contains("\"origin\":\"the reception machine\""),
            "{written}"
        );
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        assert_eq!(read, from_elsewhere);
        assert!(
            read.origin()
                .is_some_and(|origin| origin.is("the reception machine"))
        );
    }

    /// **A question a paired machine put to this one's models has an origin
    /// too**, answered by the same question: a reader should not have to know
    /// that a verb and a question arrived through different doors.
    #[test]
    fn a_question_answered_for_another_machine_answers_where_it_came_from() {
        let entry = Entry::answered_for("the reception machine", noon());
        assert!(
            entry
                .origin()
                .is_some_and(|origin| origin.is("the reception machine"))
        );
    }

    /// **What a person was told is kept as they were told it, survives being
    /// written down, and is absent when nothing was told** — and it changes
    /// nothing about what happened.
    #[test]
    fn what_the_person_was_told_is_kept_and_absent_otherwise() {
        let grants = granting(&["/home/anna/Invoices"]);
        let authorised = Authorised::read(&listing_invoices(), &files(), &grants, noon()).unwrap();
        let strings = in_english();
        let plain = Entry::ran(&authorised, &strings);
        assert!(plain.told().is_empty());
        let written = serde_json::to_string(&plain).unwrap();
        assert!(!written.contains("told"), "{written}");

        let key = alo_strings::Key::named("capability.grant.anonymous").unwrap();
        let said = strings.say(&key, &alo_strings::Filling::nothing());
        let told = Entry::ran(&authorised, &strings).telling(&[said.clone(), said]);
        assert_eq!(told.told().len(), 2);
        assert_eq!(told.happened(), plain.happened());
        let written = serde_json::to_string(&told).unwrap();
        assert!(written.contains("\"told\""), "{written}");
        assert_eq!(serde_json::from_str::<Entry>(&written).ok(), Some(told));
    }

    /// The name a person gave a machine is data and goes through [`Line`]: one
    /// carrying a control character cannot rewrite the record it appears in.
    #[test]
    fn the_origin_cannot_carry_a_control_character_into_the_record() {
        let entry = Entry::answered_here(&mail(), noon())
            .from_another_machine("the reception machine\u{1b}[2K");
        let written = serde_json::to_string(&entry).unwrap();
        assert!(!written.contains('\u{1b}'), "{written}");
    }

    /// **A workspace opened by the person is recorded with the identity and
    /// the address measured, under nobody's authority, and is not egress**:
    /// the person opened it, and this machine's service dialled nothing.
    #[test]
    fn a_workspace_opened_by_the_person_names_the_identity_and_the_address_and_no_agent() {
        let entry = Entry::a_workspace_was_opened(
            "0f1e2d3c4b5a69788796a5b4c3d2e1f0",
            "192.168.1.20:8443",
            noon(),
        );

        assert_eq!(entry.at(), noon());
        assert_eq!(entry.agent(), None);
        assert_eq!(entry.origin(), None);
        assert_eq!(entry.what(), None);
        assert!(!entry.happened().ran());
        assert!(!entry.happened().was_stopped());
        assert!(!entry.happened().caused_egress());
        assert_eq!(entry.happened().destination(), None);
        assert!(matches!(
            entry.happened(),
            Happened::WorkspaceOpened { workspace, answers_at }
                if workspace.is("0f1e2d3c4b5a69788796a5b4c3d2e1f0")
                    && answers_at.is("192.168.1.20:8443")
        ));

        let written = serde_json::to_string(&entry).unwrap();
        assert!(
            written.contains(
                r#""workspace-opened":{"workspace":"0f1e2d3c4b5a69788796a5b4c3d2e1f0","answers_at":"192.168.1.20:8443"}"#
            ),
            "{written}"
        );
        assert!(!written.contains("agent"), "{written}");
        assert_eq!(serde_json::from_str::<Entry>(&written).unwrap(), entry);
    }

    /// **The machine updating is written with both builds and no agent**, is
    /// not a departure, and reads back as it was written.
    #[test]
    fn an_update_is_recorded_from_one_build_to_another_with_nobody_behind_it() {
        let from = format!("sha256:{}", "aa".repeat(32));
        let to = format!("sha256:{}", "bb".repeat(32));
        let entry = Entry::updated(&from, &to, noon());
        assert_eq!(entry.at(), noon());
        assert_eq!(entry.agent(), None);
        assert_eq!(entry.origin(), None);
        assert_eq!(entry.what(), None);
        assert!(!entry.happened().ran());
        assert!(!entry.happened().was_stopped());
        assert!(!entry.happened().caused_egress());
        assert_eq!(entry.happened().errand(), None);
        assert_eq!(entry.happened().destination(), None);
        assert!(matches!(
            entry.happened(),
            Happened::Updated { from: was, to: now } if was.is(&from) && now.is(&to)
        ));

        let written = serde_json::to_string(&entry).unwrap();
        assert!(
            written.contains(&format!(r#""updated":{{"from":"{from}","to":"{to}"}}"#)),
            "{written}"
        );
        assert!(!written.contains("agent"), "{written}");
        assert_eq!(serde_json::from_str::<Entry>(&written).unwrap(), entry);
    }

    /// **A turn the machine slept through names its agent either way**, is a
    /// refusal only when it was stopped and then carries the sentence the
    /// person was shown, is never a departure, and reads back as it was
    /// written.
    #[test]
    fn a_turn_the_machine_slept_through_is_recorded_carried_on_or_stopped() {
        let agent = Grantee::named("@files");

        let carried_on = Entry::slept_through(&agent, None, noon());
        assert!(carried_on.agent().is_some_and(|line| line.is("@files")));
        assert!(!carried_on.happened().was_stopped());
        assert_eq!(carried_on.happened().why_stopped(), None);
        assert!(!carried_on.happened().ran());
        assert!(!carried_on.happened().caused_egress());
        assert_eq!(carried_on.happened().what(), None);

        let stopped = Entry::slept_through(&agent, Some("ran out of time"), noon());
        assert!(stopped.happened().was_stopped());
        assert!(
            stopped
                .happened()
                .why_stopped()
                .is_some_and(|why| why.is("ran out of time"))
        );
        assert!(!stopped.happened().caused_egress());
        assert_eq!(stopped.happened().destination(), None);

        for entry in [carried_on, stopped] {
            let written = serde_json::to_string(&entry).unwrap();
            assert!(
                written.contains(r#""slept-through":{"agent":"@files""#),
                "{written}"
            );
            assert_eq!(serde_json::from_str::<Entry>(&written).unwrap(), entry);
        }
    }

    /// **The machine going back is written with both builds and no agent**, is
    /// not an update and not a departure, and reads back as it was written.
    #[test]
    fn going_back_is_recorded_from_one_build_to_the_one_before_with_nobody_behind_it() {
        let from = format!("sha256:{}", "bb".repeat(32));
        let to = format!("sha256:{}", "aa".repeat(32));
        let entry = Entry::rolled_back(&from, &to, noon());
        assert_eq!(entry.at(), noon());
        assert_eq!(entry.agent(), None);
        assert_eq!(entry.origin(), None);
        assert_eq!(entry.what(), None);
        assert!(!entry.happened().ran());
        assert!(!entry.happened().was_stopped());
        assert!(!entry.happened().caused_egress());
        assert_eq!(entry.happened().errand(), None);
        assert_eq!(entry.happened().destination(), None);
        assert!(matches!(
            entry.happened(),
            Happened::RolledBack { from: was, to: now } if was.is(&from) && now.is(&to)
        ));
        assert_ne!(entry, Entry::updated(&from, &to, noon()));

        let written = serde_json::to_string(&entry).unwrap();
        assert!(
            written.contains(&format!(r#""rolled-back":{{"from":"{from}","to":"{to}"}}"#)),
            "{written}"
        );
        assert!(!written.contains("agent"), "{written}");
        assert_eq!(serde_json::from_str::<Entry>(&written).unwrap(), entry);
    }

    /// **A change carries the place kept before it, and a record without one
    /// reads back exactly as it was.** The field is absent, not empty, on an
    /// entry nothing was kept for — so every entry written before 2026-11-01
    /// is still byte for byte what it was.
    #[test]
    fn a_change_names_the_place_kept_before_it_and_only_then() {
        let plain = a_file_an_agent_moved();
        let written = serde_json::to_string(&plain).unwrap();
        assert!(!written.contains("kept_as"), "{written}");
        assert_eq!(plain.kept_before_it(), None);

        let linked = a_file_an_agent_moved().kept_as("1793502334-812-1");
        let written = serde_json::to_string(&linked).unwrap();
        assert!(
            written.contains(r#""kept_as":"1793502334-812-1""#),
            "{written}"
        );
        let read: Entry = serde_json::from_str(&written).unwrap();
        assert_eq!(
            read.kept_before_it().map(Line::as_str),
            Some("1793502334-812-1")
        );
        assert_eq!(read.happened(), plain.happened());
    }

    /// **Putting back names every folder and nobody**, is refused when it
    /// names none, and a failed one is a refusal a review finds.
    #[test]
    fn putting_back_names_its_folders_and_nobody() {
        let folders = [
            "/home/alo/Documents".to_owned(),
            "/home/alo/Archive".to_owned(),
        ];
        let done = Entry::put_back(
            (noon(), "move march.pdf into Archive"),
            &folders,
            None,
            noon(),
        )
        .unwrap();
        assert_eq!(done.agent(), None);
        assert!(!done.happened().was_stopped());
        assert!(!done.happened().ran());
        let written = serde_json::to_string(&done).unwrap();
        assert!(written.contains(r#""put-back":{"#), "{written}");
        assert!(!written.contains("agent"), "{written}");
        assert_eq!(serde_json::from_str::<Entry>(&written).unwrap(), done);

        let refused = Entry::put_back(
            (noon(), "move march.pdf into Archive"),
            &folders,
            Some("nothing was changed"),
            noon(),
        )
        .unwrap();
        assert!(refused.happened().was_stopped());
        assert_eq!(
            refused.happened().why_stopped().map(Line::as_str),
            Some("nothing was changed")
        );
        assert_eq!(Entry::put_back((noon(), "x"), &[], None, noon()), None);
    }

    #[test]
    fn attempt_identity_is_optional_but_never_partially_inferred() {
        let original = a_file_an_agent_moved().at_full_access();
        let mut old = serde_json::to_value(&original).unwrap();
        assert!(old.get("action_attempt").is_none());
        assert_eq!(
            serde_json::from_value::<Entry>(old.clone())
                .unwrap()
                .action_attempt(),
            None
        );
        let id = ActionAttempt {
            task: [9; 16],
            step: 1,
            attempt: 0,
        };
        let tagged = original.clone().for_attempt(id);
        let written = serde_json::to_value(&tagged).unwrap();
        old.as_object_mut().unwrap().insert(
            "action_attempt".into(),
            serde_json::json!({"task": id.task, "step": 1, "attempt": 0}),
        );
        assert_eq!(written, old);
        let read = serde_json::from_value::<Entry>(written.clone()).unwrap();
        assert_eq!(read.action_attempt(), Some(id));
        assert_eq!(read, tagged);
        for field in ["task", "step", "attempt"] {
            let mut partial = written.clone();
            partial
                .get_mut("action_attempt")
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert!(serde_json::from_value::<Entry>(partial).is_err());
        }
        for invalid in [serde_json::json!([1, 2]), serde_json::json!("some prompt")] {
            let mut malformed = written.clone();
            *malformed.pointer_mut("/action_attempt/task").unwrap() = invalid;
            assert!(serde_json::from_value::<Entry>(malformed).is_err());
        }
    }

    /// One change an agent really made: proposed, approved once, redeemed and
    /// run, which is the only entry an undo can be made from.
    fn a_file_an_agent_moved() -> Entry {
        let grants = granting_both();
        let mut approvals = Approvals::default();
        let id = approvals.propose(proposing(&archiving_march(), &grants));
        let approved = approvals.approve(id, noon()).unwrap();
        Entry::ran(&approved.redeem(&grants, noon()).unwrap(), &in_english())
    }

    /// **An undo is written with a copy of what it undid, and with nobody
    /// behind it** — ADR 0045 point 4.
    ///
    /// The copy is the whole point: the record is appended to and shortened, so
    /// a position in the file is not a name that lasts, and an undo that
    /// pointed at one would become a line about nothing the day the change it
    /// reversed was pruned.
    #[test]
    fn an_undo_is_recorded_with_a_copy_of_what_it_undid_and_nobody_behind_it() {
        let moved = a_file_an_agent_moved();
        let entry = Entry::undone(&moved, noon() + hour()).unwrap();

        assert_eq!(entry.at(), noon() + hour());
        assert_eq!(entry.agent(), None);
        assert_eq!(entry.origin(), None);
        assert!(!entry.happened().ran());
        assert!(!entry.happened().was_stopped());
        assert!(!entry.happened().caused_egress());
        assert_eq!(entry.happened().errand(), None);
        assert_eq!(entry.happened().from_approval(), None);
        assert_eq!(entry.happened().against(), [] as [u64; 0]);

        // What it undid is answered as the pair it is, and never as what ran:
        // an undo of a move that read back as a move would be one change
        // counted twice.
        assert_eq!(entry.what(), None);
        let (undid, what) = entry.undid().unwrap();
        assert_eq!(undid, moved.at());
        assert!(what.verb().is("move_file"));
        assert_eq!(Some(what), moved.what());

        let written = serde_json::to_string(&entry).unwrap();
        assert!(written.contains(r#""undone":{"undid":"#), "{written}");
        assert!(!written.contains("agent"), "{written}");
        assert_eq!(serde_json::from_str::<Entry>(&written).unwrap(), entry);
    }

    /// **An undo that did not happen is kept, and is a refusal.**
    ///
    /// A record holding only the undos that worked would answer *what became of
    /// my afternoon* with the half that went well. The sentence kept is the one
    /// the person was shown, handed in already worded for the reason
    /// [`Entry::never_put_anywhere`] gives.
    #[test]
    fn an_undo_that_did_not_happen_is_kept_as_a_refusal_with_the_sentence_shown() {
        let moved = a_file_an_agent_moved();
        let why = "something this would put back has changed since";
        let entry = Entry::undo_failed(&moved, why, noon() + hour()).unwrap();

        assert!(entry.happened().was_stopped());
        assert!(
            entry
                .happened()
                .why_stopped()
                .is_some_and(|shown| shown.is(why))
        );
        assert_eq!(entry.undid().map(|(at, _)| at), Some(moved.at()));
        assert_eq!(entry.agent(), None);
        assert_ne!(entry, Entry::undone(&moved, noon() + hour()).unwrap());

        // And the one that happened is not a refusal, so a review looking for
        // what did not happen finds exactly those.
        assert!(
            !Entry::undone(&moved, noon())
                .unwrap()
                .happened()
                .was_stopped()
        );

        let written = serde_json::to_string(&entry).unwrap();
        assert!(
            written.contains(&format!(r#""failed":"{why}""#)),
            "{written}"
        );
        assert_eq!(serde_json::from_str::<Entry>(&written).unwrap(), entry);
    }

    /// **An entry that did not run cannot be undone**, and the honest shape is
    /// no entry rather than one with an empty account of what it reversed.
    ///
    /// The refusal path of both constructors, and the one worth reading twice
    /// is the first: a change the **person declined** has a `what` on it, so a
    /// constructor that took anything carrying one would write down an undo of
    /// something nobody did. A pairing, a departure, an errand and the machine
    /// updating have nothing of an agent's in them at all — and neither has
    /// an undo, because an undo of an undo is a machine that has lost count of
    /// what it is putting back.
    #[test]
    fn an_entry_that_did_not_run_cannot_be_undone() {
        let moved = a_file_an_agent_moved();
        for nothing_to_put_back in [
            Entry::declined(
                &proposing(&archiving_march(), &granting_both()),
                &in_english(),
                noon(),
            ),
            Entry::turned_away("tidy_everything", "there is no such verb", &files(), noon()),
            Entry::paired("the studio", noon()),
            Entry::updated("sha256:a", "sha256:b", noon()),
            Entry::rolled_back("sha256:b", "sha256:a", noon()),
            Entry::answered_here(&mail(), noon()),
            Entry::left(&departing(asking_alo(), noon())),
            Entry::left_on_its_own(&fetching_a_model(noon())),
            Entry::the_grants_were_not_read_again("the grants could not be read", noon()),
            Entry::undone(&moved, noon()).unwrap(),
        ] {
            assert!(
                Entry::undone(&nothing_to_put_back, noon()).is_none(),
                "{nothing_to_put_back:?}"
            );
            assert!(
                Entry::undo_failed(&nothing_to_put_back, "it could not be", noon()).is_none(),
                "{nothing_to_put_back:?}"
            );
        }
    }

    /// **What ran at full access says so, and what ran under a grant does
    /// not** (ADR 0149) — and both survive being written down and read back,
    /// while an entry written before full access existed reads back as one
    /// that was not.
    #[test]
    fn what_ran_at_full_access_is_written_down_as_full_access() {
        let at = Grants::default().at_full_access_for(&files());
        let authorised = Authorised::read(&listing_invoices(), &files(), &at, noon()).unwrap();
        let entry = Entry::ran(&authorised, &in_english()).at_full_access();
        assert!(entry.happened().by_full_access());
        assert!(entry.happened().against().is_empty());
        assert!(entry.was_at_full_access());

        let written = serde_json::to_string(&entry).unwrap();
        assert!(written.contains("\"by_full_access\":true"), "{written}");
        assert!(written.contains("\"at_full_access\":true"), "{written}");
        let read = serde_json::from_str::<Entry>(&written).unwrap();
        assert_eq!(read, entry);

        // Under a grant: neither field is written, so the entry is exactly
        // what it was before there was such a thing as full access.
        let grants = granting(&["/home/anna/Invoices"]);
        let authorised = Authorised::read(&listing_invoices(), &files(), &grants, noon()).unwrap();
        let entry = Entry::ran(&authorised, &in_english());
        assert!(!entry.happened().by_full_access());
        assert!(!entry.was_at_full_access());
        let written = serde_json::to_string(&entry).unwrap();
        assert!(!written.contains("full_access"), "{written}");
        assert!(
            !serde_json::from_str::<Entry>(&written)
                .unwrap()
                .was_at_full_access()
        );
    }
}
