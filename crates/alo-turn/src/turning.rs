//! One turn, and the five doors into it.
//!
//! [`alo_context::Turn`] is what an invocation offered and the grant it made.
//! This is what happens next: a turn an agent can ask things of, and a person
//! can answer, from the moment the key was pressed until the grant goes away
//! again.
//!
//! # The doors, and what each one is for
//!
//! | Door | ADR 0001 | What it answers with |
//! |---|---|---|
//! | [`Turning::reading`] | §5, a read runs inside the turn | what the machine found |
//! | [`Turning::proposing`] | §5, a change waits | the number of a question a person is being asked |
//! | [`Turning::approving`] | §5, one approval is one execution | what the machine did |
//! | [`Turning::declining`] | §5, and *no* is a whole answer | nothing, and an entry saying the person said no |
//! | [`Turning::ending`] | §3, a grant that expires *and* is revoked | whether a grant was taken back |
//!
//! There is a sixth, [`Turning::asking`], and it is in [`crate::asking`] rather
//! than in this file because it is the one that may reach off this machine: it
//! puts a question to a model, shows what leaves while it leaves, and asks the
//! grants nothing at all. `alo-agentd`'s protocol reaches it beside the five
//! here, and law 1 rather than ADR 0001 §5 is what shapes it.
//!
//! **There is no door that takes a call.** Both of the two that start something
//! take a verb's name and what was given for each argument, and put them
//! through [`alo_capability::Verbs::call`] against the closed list this machine
//! offers. Law 2 is carried by there being nowhere else to come in: a caller
//! cannot hand over something it validated itself, because the type that means
//! *validated* is made here or not at all.
//!
//! # A read and a change cannot be swapped
//!
//! [`Turning::reading`] refuses a change and [`Turning::proposing`] refuses a
//! read, and neither refusal is written in this file: the first is
//! `alo_capability::Authorised::read` and the second is
//! `alo_capability::Proposal::checked`. A turn that decided this itself would
//! be a second answer to a question ADR 0001 §5 already answers, and the two
//! could disagree.
//!
//! # The grants are passed in, not held
//!
//! Every door takes the machine's grants at the moment it is called, so a grant
//! revoked between an approval and the execution it authorises stops that
//! execution. A turn that borrowed the list once at its beginning would be a
//! turn nobody could revoke anything during — which is item 3's rule, and the
//! whole of what makes *a revoked grant takes effect immediately* true rather
//! than eventual.
//!
//! **Full access arrives the same way** (ADR 0149): the service hands each door
//! a list made at that moment with `alo_capability::Grants::at_full_access_for`
//! when the person's level is full access, and the list as it is otherwise. So
//! a change proposed at full access and approved after the person switched it
//! off is asked against a list without it, and every entry a door writes says
//! whether it was decided at full access (`alo_record::Entry::at_full_access`).
//!
//! # And a turn that could not write something down does nothing else
//!
//! Every door writes its entry before it answers, and a door that could not
//! closes the turn: [`Turning::is_closed`] is true from then on and every door
//! answers [`NotDone::TurnClosed`]. See [`crate`] for what that does and does
//! not close.
//!
//! # Two doors run something, and both run it inside a boundary
//!
//! [`Turning::reading`] and [`Turning::approving`] are the two, and neither
//! knows anything about how a boundary is imposed: `carrying.rs` has the order
//! and [`crate::Bounding`] is what the machine was made with. What is here is
//! the two things a turn is left holding when there was none —
//! [`NotDone::NotBounded`], written down as the machine's own refusal before
//! it is answered, and [`Turning::a_thread_is_lost`], which is the one a
//! service stops over.
//!
//! # And a turn may belong to a machine on the network
//!
//! [`crate::Arriving`] is a turn whose verbs come from a paired machine (ADR
//! 0003), and it is this type underneath with an origin set: the grants asked
//! are this machine's for that machine's principal, every entry written is
//! stamped with where it came from, and two refusals are worded for the
//! machine that was asked rather than the one that asked. The doors that do
//! that work are `pub(crate)` halves of the public ones here, so that a remote
//! turn walks exactly the road a local one does and skips no step of it.

use std::time::{Duration, SystemTime};

use alo_capability::{
    AnswerError, Approvals, Authorised, Call, Given, GrantError, GrantId, Grantee, Grants,
    Proposal, ProposalId, Waiting,
};
use alo_context::{Context, Turn};
use alo_nearby::Origin;
use alo_record::Entry;
use alo_strings::{Said, Strings};

use crate::arriving::{proposal_worded_here, worded_here};
use crate::became::Became;
use crate::carrying::carrying_out;
use crate::machine::Machine;
use crate::refusing::NotDone;
use crate::the_control_to_set_is_there::the_control_to_set_is_there;
use crate::the_sentence_is_about_something::the_sentence_is_about_something;
use crate::the_typing_that_saves_is_for_a_document::the_typing_that_saves_is_for_a_document;
use crate::what_a_verb_did::WhatAVerbDid;

/// A turn that is under way.
///
/// Deliberately not `Clone`, like the [`Turn`] inside it: a turn that can be
/// copied is a turn that can be ended twice, and the second ending would revoke
/// a grant the first had already given back.
#[derive(Debug)]
pub struct Turning<'a, 'm> {
    /// A daemon invocation's next tracked step. Absent for legacy callers.
    next_attempt: Option<alo_record::ActionAttempt>,
    /// What was offered at the invocation, and the grant it made.
    turn: Turn,
    /// The verbs, the words, the resolver and the record.
    machine: &'a mut Machine<'m>,
    /// The changes this turn has put to a person and that nobody has answered.
    ///
    /// The turn's own, not the machine's: a change is asked about during the
    /// turn that proposed it, and one nobody answered goes away with that turn
    /// rather than standing over into the next one.
    approvals: Approvals,
    /// Whether something that happened could not be written down.
    closed: bool,
    /// Whether a thread of this service went into a boundary and stayed there.
    ///
    /// Separate from `closed`, because they are two different things wrong with
    /// two different parts of the machine and a caller does two different
    /// things about them: a closed turn is a machine that has stopped keeping
    /// evidence, and this is a service that has lost a thread to a grant that
    /// is over. Neither can be told from the other by reading a sentence.
    lost_a_thread: bool,
    /// The machine this turn's verbs come from, when they come from another
    /// one (ADR 0003) — `None` for a turn an agent on this machine is in.
    ///
    /// Set only by [`Turning::arriving_from`], and read in three places: where
    /// an entry is written, so it says where it came from; and where the two
    /// refusals a remote verb reads differently are worded.
    origin: Option<Origin>,
    /// What became of each change this turn put to the person, by the
    /// number it waits under: put, approved, or declined. Lapsing is read
    /// off the change at the moment it is asked about.
    became: Vec<(u64, Became)>,
    /// The place the service kept before this turn's first change, by name,
    /// once it has kept one — stamped on everything this turn runs after it
    /// (`alo_record::Entry::kept_as`), which is the link *Put back* is asked
    /// from.
    kept_as: Option<String>,
    /// The installed applications this turn asked for and nothing granted, by
    /// identifier, once each — what the person's desktop offers on the sheet
    /// that asks (the owner's decision of 2026-11-16). Told to the person's
    /// door only (`alo_protocol::FromAPerson::Wanted`), never to the agent.
    wanted: Vec<String>,
}

impl<'a, 'm> Turning<'a, 'm> {
    /// Begin a daemon invocation with an opaque identity. A new proposal is a
    /// new step, even if its wording repeats. No step is retried automatically.
    ///
    /// # Errors
    /// Returns the same invocation grant errors as [`Self::beginning`].
    pub fn beginning_task(
        task: [u8; 16],
        context: Context,
        agent: &str,
        lasting: Duration,
        grants: &mut Grants,
        machine: &'a mut Machine<'m>,
    ) -> Result<Self, GrantError> {
        let mut turning = Self::beginning(context, agent, lasting, grants, machine)?;
        turning.next_attempt = Some(alo_record::ActionAttempt {
            task,
            step: 0,
            attempt: 0,
        });
        Ok(turning)
    }

    /// Reserve an identity after authorization and before crossing the boundary.
    /// Refuse to wrap the step counter or silently revert to legacy records.
    fn take_attempt(
        &mut self,
        verb: &str,
    ) -> Result<Option<(alo_record::ActionAttempt, alo_keeping::ActionKind)>, NotDone> {
        let kind = match verb {
            alo_software::INSTALL_APPLICATION => alo_keeping::ActionKind::Install,
            alo_applications::OPEN_FILE_IN_APPLICATION => alo_keeping::ActionKind::OpenFile,
            _ => return Ok(None),
        };
        let Some(next) = &mut self.next_attempt else {
            return Ok(None);
        };
        let current = *next;
        let Some(step) = next.step.checked_add(1) else {
            self.closed = true;
            return Err(NotDone::TurnClosed);
        };
        next.step = step;
        Ok(Some((current, kind)))
    }

    /// Begin a turn from what an invocation offered.
    ///
    /// The document the person had open becomes a grant in the machine's own
    /// list, for the length of the turn; the window in front of them and the
    /// text they had selected grant nothing. `alo_context::turn` is where that
    /// is decided and why.
    ///
    /// **A turn cannot begin on a machine with no agent** (ADR 0009), and no
    /// check here says so: this needs the machine's grants, and a machine where
    /// the person declined has none to lend — `alo_capability::Agent::grants_mut`
    /// answers `None`.
    ///
    /// # Errors
    /// [`GrantError`], carried whole from `alo-capability` rather than reworded,
    /// so the words a person reads about a grant that could not be made are the
    /// grants' own wherever it happened.
    pub fn beginning(
        context: Context,
        agent: &str,
        lasting: Duration,
        grants: &mut Grants,
        machine: &'a mut Machine<'m>,
    ) -> Result<Self, GrantError> {
        Ok(Self {
            turn: Turn::beginning(context, agent, lasting, grants)?,
            machine,
            approvals: Approvals::default(),
            next_attempt: None,
            closed: false,
            lost_a_thread: false,
            origin: None,
            became: Vec::new(),
            kept_as: None,
            wanted: Vec::new(),
        })
    }

    /// Begin a turn for verbs arriving from a paired machine.
    ///
    /// `pub(crate)`, and [`crate::Arriving::beginning`] is the only caller:
    /// a turn with an origin is handed out only inside an [`crate::Arriving`],
    /// which has four of this type's six doors and lends the turn itself for
    /// reading alone. The context is [`Context::at_invocation`] with nothing
    /// on it, because nobody on this machine invoked anything and nothing of
    /// this machine's screen is offered to a machine on the network; the
    /// agent is the paired machine's principal on this machine's grants.
    pub(crate) fn arriving_from(
        origin: &Origin,
        lasting: Duration,
        at: SystemTime,
        grants: &mut Grants,
        machine: &'a mut Machine<'m>,
    ) -> Result<Self, GrantError> {
        Ok(Self {
            turn: Turn::beginning(
                Context::at_invocation(at),
                &origin.principal(),
                lasting,
                grants,
            )?,
            machine,
            approvals: Approvals::default(),
            next_attempt: None,
            closed: false,
            lost_a_thread: false,
            origin: Some(origin.clone()),
            became: Vec::new(),
            kept_as: None,
            wanted: Vec::new(),
        })
    }

    /// The service kept a place to return to before this turn's first change,
    /// under `named`.
    ///
    /// **Told, not found out**: the place is taken by the service that holds
    /// this turn (`alo-agentd`'s bracket), at the approval, and this crate
    /// opens no folder to see. Everything this turn runs from now on is
    /// written down with the name, so the record says which place each change
    /// can be put back from — a link, not a guess by moment or by sentence.
    pub fn a_place_was_kept(&mut self, named: &str) {
        self.kept_as = Some(named.to_owned());
    }

    /// A read, which answers inside the turn.
    ///
    /// The verb is looked up on the list this machine offers, the arguments are
    /// validated, the grants are asked, every path is resolved and asked about
    /// again where it really leads, and then the machine does it. A read needs
    /// no approval and still needs its grant: running inside the turn is about
    /// *approval*, never about *reach*.
    ///
    /// # Errors
    /// [`NotDone`], and the entry that says so is written before this answers —
    /// [`NotDone::TurnedAway`] if nothing formed, [`NotDone::Refused`] if the
    /// capability model said no, [`NotDone::MachineCouldNot`] if it said yes and
    /// the disk did not.
    pub fn reading(
        &mut self,
        verb: &str,
        given: &[(&str, Given)],
        grants: &Grants,
        now: SystemTime,
    ) -> Result<WhatAVerbDid, NotDone> {
        self.still_open()?;
        let call = self.calling_by_name(verb, given, grants, now)?;
        self.reading_call(call, grants, now)
    }

    /// The read, from the call onwards: the grants, the boundary, the record.
    ///
    /// `pub(crate)`, for [`crate::Arriving::reading`], which asks the pairing
    /// between forming the call and this.
    pub(crate) fn reading_call(
        &mut self,
        call: Call,
        grants: &Grants,
        now: SystemTime,
    ) -> Result<WhatAVerbDid, NotDone> {
        let authorised = match Authorised::read(&call, self.turn.grantee(), grants, now) {
            Ok(authorised) => authorised,
            Err(refused) => return self.stopped_under(refused, grants, now),
        };
        self.running(authorised, grants, now)
    }

    /// A change, put to a person in one sentence.
    ///
    /// Nothing happens here and nothing is written down: a proposal is a
    /// question, and what the record keeps is its answer. The grants are asked
    /// now as well as at the moment of execution, so a change nobody could have
    /// run never interrupts anybody — and *that* is written down, because being
    /// refused before anybody was asked is a thing that happened.
    ///
    /// # Errors
    /// [`NotDone::TurnedAway`] if nothing formed, and [`NotDone::NeverAsked`] if
    /// the grants refused it or a read was offered where only a change waits.
    pub fn proposing(
        &mut self,
        verb: &str,
        given: &[(&str, Given)],
        grants: &Grants,
        standing: Duration,
        now: SystemTime,
    ) -> Result<ProposalId, NotDone> {
        self.still_open()?;
        let call = self.calling_a_change(verb, given, grants, now)?;
        self.proposing_call(call, grants, standing, now)
    }

    /// The proposal, from the call onwards.
    ///
    /// `pub(crate)`, for [`crate::Arriving::proposing`], which asks the
    /// pairing between forming the call and this. A refusal by the grants is
    /// worded for the machine that was asked when there is one — the value is
    /// the grants' own either way.
    pub(crate) fn proposing_call(
        &mut self,
        call: Call,
        grants: &Grants,
        standing: Duration,
        now: SystemTime,
    ) -> Result<ProposalId, NotDone> {
        // **The card says what installing this application reaches**, where
        // the verb's own line would not be true of it (the owner, 2026-11-17).
        let call = match alo_software::what_installing_leaves(&call) {
            Some(instead) => call.leaving_instead(instead.key()),
            None => call,
        };
        let proposal = match Proposal::checked(&call, self.turn.grantee(), grants, now, standing) {
            Ok(proposal) => proposal,
            Err(why) => {
                let why = proposal_worded_here(why, self.origin.as_ref(), self.machine.strings());
                let said = why.said(self.machine.strings()).into_text();
                let entry = Entry::never_asked(
                    &call,
                    self.turn.grantee(),
                    &said,
                    self.machine.strings(),
                    now,
                );
                let entry = self.as_the_level_was(entry, grants);
                self.writing_down(entry)?;
                return Err(NotDone::NeverAsked(why));
            }
        };
        // **And that the sentence is about something that is there.**
        // `the_sentence_is_about_something` says at length why this is asked
        // here as well as at execution: *what a person approves is that
        // sentence*, and a sentence naming a file that does not exist is one
        // they cannot judge. It is also the only refusal an agent can learn
        // from, because a turn ends when a change is waiting.
        //
        // Refused as the grants' own refusal is, so it is one entry of one kind
        // in the record and `NotDone::Refused` to the caller — this is the
        // capability model saying no about a path, which is what
        // `NotDone::Refused` already means.
        if let Err(refused) =
            the_sentence_is_about_something(&call, self.machine.resolving(), self.machine.strings())
        {
            return self.stopped_under(refused, grants, now);
        }
        // **And that the slider it moves is there** — read once, after the
        // grants above allowed the application, so no card asks a person to
        // approve a move that cannot happen (`the_control_to_set_is_there`).
        if let Err(refused) = the_control_to_set_is_there(&call, self.machine) {
            return self.stopped_under(refused, grants, now);
        }
        // **And that typing which saves is aimed at a document**, not a
        // one-line field whose save would save the page around it — read the
        // same way, after the same grants
        // (`the_typing_that_saves_is_for_a_document`).
        if let Err(refused) = the_typing_that_saves_is_for_a_document(&call, self.machine) {
            return self.stopped_under(refused, grants, now);
        }
        let id = self.approvals.propose(proposal);
        self.became.push((id.as_u64(), Became::Waiting));
        if let Some(line) = pending_application_line(&call) {
            eprintln!("alo-agentd: {line}");
        }
        Ok(id)
    }

    /// The person approved it, so it runs — once.
    ///
    /// The approval is spent by being answered, so approving the same number
    /// twice answers [`NotDone::NotAnswered`] the second time; the grants are
    /// asked again here, which is where one revoked since the question was
    /// asked takes effect.
    ///
    /// # Errors
    /// [`NotDone::NotAnswered`] if that number is not waiting or the question
    /// stood too long, [`NotDone::Refused`] if the grants said no at this
    /// moment, [`NotDone::MachineCouldNot`] if the disk did.
    pub fn approving(
        &mut self,
        id: ProposalId,
        grants: &Grants,
        now: SystemTime,
    ) -> Result<WhatAVerbDid, NotDone> {
        let authorised = self.redeeming(id, grants, now)?;
        self.running(authorised, grants, now)
    }

    /// Spend the approval and ask the grants at the moment of execution, or
    /// write down why not.
    ///
    /// `pub(crate)`, for [`crate::Arriving::approving`], which asks the
    /// pairing between this and running what was authorised.
    pub(crate) fn redeeming(
        &mut self,
        id: ProposalId,
        grants: &Grants,
        now: SystemTime,
    ) -> Result<Authorised, NotDone> {
        self.still_open()?;
        let approved = self.approvals.approve(id, now)?;
        self.remembering(id, Became::Approved);
        match approved.redeem(grants, now) {
            Ok(authorised) => Ok(authorised),
            Err(refused) => self.stopped_under(refused, grants, now),
        }
    }

    /// Run what was authorised inside the boundary, write down what happened,
    /// and answer.
    ///
    /// `pub(crate)`, and the second half of both doors that run something.
    pub(crate) fn running(
        &mut self,
        authorised: Authorised,
        grants: &Grants,
        now: SystemTime,
    ) -> Result<WhatAVerbDid, NotDone> {
        // **A change that changes nothing here carries no place either** — a
        // publication — so the record never offers *Put back* beside a folder
        // already on the internet (ADR 0110 §2), whatever a caller kept.
        let attempt = self.take_attempt(authorised.verb())?;
        let pending = if let Some((identity, kind)) = attempt {
            self.machine
                .kept()
                .begin_action(identity, kind)
                .inspect_err(|_| self.closed = true)?
        } else {
            None
        };
        let changes_here = !alo_publishing::changes_nothing_on_this_computer(authorised.verb());
        let (entry, outcome) = self.inside_a_boundary(authorised, grants, now);
        let entry = match attempt {
            Some((identity, _)) => entry.for_attempt(identity),
            None => entry,
        };
        // **What ran carries the place kept before it**; a refusal at the
        // boundary changed nothing and carries none.
        let entry = match &self.kept_as {
            Some(named) if entry.happened().ran() && changes_here => entry.kept_as(named),
            _ => entry,
        };
        let entry = self.as_the_level_was(entry, grants);
        self.writing_down(entry)?;
        // A failed result write or unwinding leaves the marker for recovery.
        if let Some(marker) = pending {
            marker.recorded().inspect_err(|_| self.closed = true)?;
        }
        outcome
    }

    /// The person said no.
    ///
    /// Nothing is kept about why: *no* is the whole answer, and a system that
    /// recorded a reason would be a system that asked for one.
    ///
    /// # Errors
    /// [`NotDone::NotAnswered`] if that number is not waiting for an answer, and
    /// [`NotDone::NotRecorded`] if the refusal could not be written down.
    pub fn declining(&mut self, id: ProposalId, now: SystemTime) -> Result<(), NotDone> {
        self.still_open()?;
        let Some(proposal) = self.approvals.decline(id) else {
            // **A command waiting under the number is declined the same way**
            // (ADR 0149): one *no*, written down, and nothing runs.
            if let Some(declined) = self.declining_a_command(id, now) {
                return declined;
            }
            return Err(NotDone::NotAnswered(AnswerError::NothingWaiting {
                number: id.as_u64(),
            }));
        };
        self.remembering(id, Became::Declined);
        let entry = Entry::declined(&proposal, self.machine.strings(), now);
        self.writing_down(entry)
    }

    /// End the turn, taking the grant the invocation made back out of the list.
    ///
    /// Answers whether a grant was taken away — `false` when no document was
    /// offered, and when the person has already revoked it themselves. Changes
    /// this turn put to somebody and nobody answered go away with it.
    ///
    /// # Examples
    ///
    /// A turn cannot be ended twice, because ending it consumes it — and the
    /// second ending would revoke a grant the first had already given back, on
    /// a list where the handle may since have been given to something else:
    ///
    /// ```compile_fail
    /// use alo_capability::Grants;
    /// use alo_context::Context;
    /// use alo_egress::Indicator;
    /// use alo_files::OnThisMachine;
    /// use alo_record::Record;
    /// use alo_strings::{Strings, Vocabulary};
    /// use alo_turn::{Bounding, Doing, Done, Machine, NoBoundary, Turning};
    /// use std::time::{Duration, SystemTime};
    ///
    /// // A machine with nothing in front of a turn, which is not a machine alo
    /// // OS ships: `alo_turn::bounding` says why there is no such thing in any
    /// // library here, and why what a test needs is these four lines.
    /// struct NothingIsBounded;
    /// impl Bounding for NothingIsBounded {
    ///     fn carrying_out(
    ///         &mut self,
    ///         _reaching: &alo_files::Reaching,
    ///         doing: Doing<'_>,
    ///     ) -> Result<Done, NoBoundary> {
    ///         Ok(doing.done())
    ///     }
    /// }
    ///
    /// let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_760_000_000);
    /// let strings = Strings::of(Vocabulary::empty());
    /// let mut indicator = Indicator::default();
    /// let mut record = Record::default();
    /// let mut bounding = NothingIsBounded;
    /// let mut machine = Machine::carrying_out_file_verbs(
    ///     &strings,
    ///     &OnThisMachine,
    ///     &mut bounding,
    ///     &mut indicator,
    ///     &mut record,
    /// )
    /// .unwrap();
    /// let mut grants = Grants::default();
    /// let turning = Turning::beginning(
    ///     Context::at_invocation(now),
    ///     "@files",
    ///     Duration::from_secs(300),
    ///     &mut grants,
    ///     &mut machine,
    /// )
    /// .unwrap();
    ///
    /// turning.ending(&mut grants);
    /// turning.ending(&mut grants);
    /// ```
    ///
    /// Checked by unmarking it: it fails with **E0382, use of moved value**,
    /// and not on a typo. The twin that passes is the same code with the second
    /// line removed, which is
    /// `what_the_invocation_offered_is_the_only_thing_it_granted` below.
    #[must_use]
    pub fn ending(self, grants: &mut Grants) -> bool {
        self.ended(grants).0
    }

    /// End the turn, and hand the machine back.
    ///
    /// [`Turning::ending`] with the machine this turn was holding returned to
    /// the caller, for whatever holds one turn after another on the same
    /// machine without owning it — the verb wire's door on the receiving
    /// machine is one — so that the next turn can begin on the same borrow.
    /// The turn is consumed exactly as by `ending`, and for the same reason.
    #[must_use]
    pub fn ended(self, grants: &mut Grants) -> (bool, &'a mut Machine<'m>) {
        let Self { turn, machine, .. } = self;
        (turn.ending(grants), machine)
    }

    /// The agent this turn is for.
    #[must_use]
    pub fn grantee(&self) -> &Grantee {
        self.turn.grantee()
    }

    /// What was offered at the invocation this turn began at.
    #[must_use]
    pub fn context(&self) -> &Context {
        self.turn.context()
    }

    /// When the turn is over.
    #[must_use]
    pub fn ends(&self) -> SystemTime {
        self.turn.ends()
    }

    /// The handle the grant this invocation made went into the machine's list
    /// under, and nothing when no document was offered.
    #[must_use]
    pub fn granted(&self) -> Option<GrantId> {
        self.turn.granted()
    }

    /// The changes this turn is waiting for a person to answer.
    ///
    /// What a shell draws, and what it draws them from: each carries the number
    /// to answer with and the sentence the person is being asked about.
    pub fn waiting_at(&self, now: SystemTime) -> impl Iterator<Item = &Waiting> {
        self.approvals.waiting_at(now)
    }

    /// One change this turn put to somebody, by the number it is answered by —
    /// whether or not the question still stands.
    ///
    /// [`Turning::waiting_at`] is the list a shell draws; this is the one
    /// question a surface has in front of it, and it deliberately answers for a
    /// question that has lapsed as well as one that has not. A surface that
    /// could only see the live ones would have one sentence for *that was
    /// answered already* and *that stood too long* — two facts a person does
    /// two different things about, and only one of which means asking the agent
    /// for it again.
    ///
    /// [`None`] once it has been answered: answering takes a proposal off the
    /// list in the same act, which is *one approval, one execution* at the
    /// list's end.
    #[must_use]
    pub fn proposed(&self, id: ProposalId) -> Option<&Waiting> {
        self.approvals.of(id)
    }

    /// What became of the change waiting under `number`, at `now`.
    ///
    /// A read of this turn's own memory, asking the grants nothing and
    /// running nothing: [`Became::Waiting`] while the person has not
    /// answered and the change still stands, [`Became::Lapsed`] once it no
    /// longer does, [`Became::Approved`] or [`Became::Declined`] once they
    /// have, and [`Became::NothingWaiting`] for a number this turn never
    /// put to anybody. A number is its turn's and means nothing outside it,
    /// so a change another turn put is answered as nothing waiting.
    #[must_use]
    pub fn became(&self, number: u64, now: SystemTime) -> Became {
        let remembered = self
            .became
            .iter()
            .rev()
            .find(|(of, _)| *of == number)
            .map(|(_, became)| *became);
        match remembered {
            Some(Became::Waiting) => {
                if self
                    .waiting_at(now)
                    .any(|waiting| waiting.id.as_u64() == number)
                    || self
                        .approvals
                        .commands_waiting_at(now)
                        .any(|waiting| waiting.id.as_u64() == number)
                {
                    Became::Waiting
                } else {
                    Became::Lapsed
                }
            }
            Some(became) => became,
            None => Became::NothingWaiting,
        }
    }

    /// Remember what the person did about a change.
    ///
    /// `pub(crate)`, for `crate::a_command_where_no_verb_exists`, whose
    /// commands wait under the same numbers.
    pub(crate) fn remembering(&mut self, id: ProposalId, became: Became) {
        self.became.push((id.as_u64(), became));
    }

    /// The installed applications this turn asked for and nothing granted, in
    /// the order it asked, once each.
    #[must_use]
    pub fn applications_wanted(&self) -> &[String] {
        &self.wanted
    }

    /// Note that this turn asked for these applications and nothing granted
    /// them.
    pub(crate) fn wanting(&mut self, applications: Vec<String>) {
        for application in applications {
            if !self.wanted.contains(&application) {
                self.wanted.push(application);
            }
        }
    }

    /// The changes and commands waiting, for the doors in
    /// `crate::a_command_where_no_verb_exists`.
    pub(crate) fn approvals(&self) -> &Approvals {
        &self.approvals
    }

    /// The same, to put a command on or answer one.
    pub(crate) fn approvals_mut(&mut self) -> &mut Approvals {
        &mut self.approvals
    }

    /// The place the service kept before this turn's first change, by name,
    /// once it has kept one.
    pub(crate) fn kept_as(&self) -> Option<&str> {
        self.kept_as.as_deref()
    }

    /// The words the person in front of this machine reads.
    ///
    /// The machine's own vocabulary, lent out while a turn holds the machine, so
    /// that whatever puts a proposal on a screen words it with the same strings
    /// the record and the refusals are worded with. A surface that carried a
    /// vocabulary of its own would be a machine able to describe one change two
    /// ways, and the description a person read would be the one nothing checked.
    ///
    /// Answers for as long as the words themselves live rather than for as long
    /// as this borrow does, exactly as `Machine::strings` does.
    #[must_use]
    pub fn strings(&self) -> &'m Strings {
        self.machine.strings()
    }

    /// A question that was refused before it was put anywhere, written down.
    ///
    /// The refusal is decided and worded by whoever refused it — an
    /// organisation's rule, in the one case that reaches this today — and
    /// arrives here **already rendered**. This crate does not word it, does not
    /// re-decide it, and has no `Strings` for it: what a person read and what
    /// the record keeps are then one value, and cannot become two accounts of
    /// one moment.
    ///
    /// **The agent comes from the turn**, not from the caller, so a door cannot
    /// write somebody else's name against a question. The moment is the
    /// caller's, as it is for every other entry.
    ///
    /// It goes through the same private road to the record as everything else,
    /// so *every execution and every refusal leaves a record* stays true of this
    /// door as well.
    ///
    /// # Errors
    /// [`NotDone::NotRecorded`] when the record could not be written — and the
    /// turn is closed by it, exactly as an unwritable verb closes one. **A
    /// caller must answer with this rather than with the refusal it was
    /// carrying**: somebody told only that a rule refused their question would
    /// believe the machine had behaved correctly, when it had also failed to
    /// write down that it had.
    pub fn a_question_that_went_nowhere(
        &mut self,
        why: &Said,
        now: SystemTime,
    ) -> Result<(), NotDone> {
        let entry = Entry::never_put_anywhere(self.turn.grantee(), why.text(), now);
        self.writing_down(entry)
    }

    /// The person's grants were not read again, written down.
    ///
    /// [`crate::Machine::the_grants_were_not_read_again`] for the rounds where a
    /// turn holds the machine. A grant is made and revoked on the person's side
    /// and the message saying so arrives whether or not an agent is in a turn,
    /// so the same fact has to be writable from both — and while a turn is under
    /// way there is nothing else that can reach the record.
    ///
    /// **It carries no agent, and takes none**, exactly as the machine's door
    /// does: this entry is about the person's own list rather than about
    /// anything an agent did, and the turn's grantee would be the wrong name
    /// even though it is to hand.
    ///
    /// # Errors
    ///
    /// [`alo_keeping::NotKept`], and the turn is closed by it exactly as an
    /// unwritable verb closes one — so a service that goes on to
    /// [`Turning::is_closed`] finds it. It answers with what the record said
    /// rather than with a [`NotDone`], for the same reason `keeping` does: the
    /// caller is a service outside a turn's answer path, and
    /// [`crate::Machine::the_grants_were_not_read_again`] is the same door with
    /// no turn in front of it. A caller must answer with this rather than with
    /// the refusal it was carrying: somebody told only that their grants could
    /// not be read would believe the machine had behaved correctly, when it had
    /// also failed to write down that it had not.
    pub fn the_grants_were_not_read_again(
        &mut self,
        why: &Said,
        now: SystemTime,
    ) -> Result<(), alo_keeping::NotKept> {
        let entry = Entry::the_grants_were_not_read_again(why.text(), now);
        self.keeping(entry)
    }

    /// Write down that a pairing with another machine was kept, while this
    /// turn holds the machine.
    ///
    /// [`crate::Machine::a_pairing_was_kept`] for the rounds where a local
    /// turn holds the machine, and [`crate::Arriving::a_pairing_was_kept`]'s
    /// twin: the person's own door confirms a pairing whether or not their
    /// agent is in a turn, and while one is under way there is nothing else
    /// that can reach the record. The entry is the machine's own — no agent,
    /// because two people made it and the turn's grantee would be the wrong
    /// name even though it is to hand.
    ///
    /// # Errors
    ///
    /// [`alo_keeping::NotKept`] when the record could not be written, and
    /// the turn is closed by it exactly as
    /// [`Turning::the_grants_were_not_read_again`] closes one.
    pub fn a_pairing_was_kept(
        &mut self,
        with: &str,
        now: SystemTime,
    ) -> Result<(), alo_keeping::NotKept> {
        self.keeping(Entry::paired(with, now))
    }

    /// Write down that the person opened a workspace discovery found, while
    /// this turn holds the machine.
    ///
    /// [`crate::Machine::a_workspace_was_opened`] for the rounds where a local
    /// turn holds the machine: the person's own door opens a workspace whether
    /// or not their agent is in a turn. The entry is the machine's own — no
    /// agent, because the person opened it and the turn's grantee would be
    /// the wrong name even though it is to hand.
    ///
    /// # Errors
    ///
    /// [`alo_keeping::NotKept`] when the record could not be written, and
    /// the turn is closed by it exactly as
    /// [`Turning::a_pairing_was_kept`] closes one.
    pub fn a_workspace_was_opened(
        &mut self,
        workspace: &str,
        answers_at: &str,
        now: SystemTime,
    ) -> Result<(), alo_keeping::NotKept> {
        self.keeping(Entry::a_workspace_was_opened(workspace, answers_at, now))
    }

    /// Write down that the person put folders back, while this turn holds the
    /// machine.
    ///
    /// [`crate::Machine::folders_were_put_back`] for the rounds where a local
    /// turn holds the machine: a person puts back whether or not their agent is
    /// in a turn. The entry is the person's own — no agent.
    ///
    /// # Errors
    ///
    /// [`alo_keeping::NotKept`] when the record could not be written, and the
    /// turn is closed by it.
    pub fn folders_were_put_back(
        &mut self,
        kept: (SystemTime, &str),
        folders: &[String],
        failed: Option<&str>,
        now: SystemTime,
    ) -> Result<(), alo_keeping::NotKept> {
        match Entry::put_back(kept, folders, failed, now) {
            Some(entry) => self.keeping(entry),
            None => Ok(()),
        }
    }

    /// Write down what the person's desktop said happened at GitHub, while
    /// this turn holds the machine.
    ///
    /// [`crate::Machine::a_github_sign_in_was_kept`] for the rounds where a
    /// local turn holds the machine: a person signs in whether or not their
    /// agent is in a turn. The entry is the person's own — no agent.
    ///
    /// # Errors
    ///
    /// [`alo_keeping::NotKept`] when the record could not be written, and the
    /// turn is closed by it.
    pub fn a_github_sign_in_was_kept(
        &mut self,
        what: alo_record::AtGitHub,
        now: SystemTime,
    ) -> Result<(), alo_keeping::NotKept> {
        self.keeping(Entry::at_github(what, now))
    }

    /// Write down what became of this turn when the machine woke from a sleep
    /// that came in the middle of it: it carried on, or — when `stopped` is
    /// given — it was stopped, with the sentence the person was shown.
    ///
    /// `alo-sleeping` decides which, and calls this before the turn does
    /// anything more, so work a person asked for is never silently lost to a
    /// closed lid. The sentence arrives already rendered, for the reason
    /// [`Turning::a_question_that_went_nowhere`] gives. **The agent comes from
    /// the turn**, so the entry cannot name anybody else's.
    ///
    /// # Errors
    ///
    /// [`alo_keeping::NotKept`] when the record could not be written, and the
    /// turn is closed by it exactly as [`Turning::a_pairing_was_kept`] closes
    /// one.
    pub fn slept_through(
        &mut self,
        stopped: Option<&Said>,
        now: SystemTime,
    ) -> Result<(), alo_keeping::NotKept> {
        let entry = Entry::slept_through(self.turn.grantee(), stopped.map(Said::text), now);
        self.keeping_stamped(entry)
    }

    /// What is leaving this machine right now.
    ///
    /// The machine's indicator, lent out while a turn holds the machine — a
    /// shell that could not draw law 1's surface during a turn would be a shell
    /// that cannot draw it at the one moment it matters. Only
    /// [`Turning::asking`] and alo OS's own errands put anything on it.
    #[must_use]
    pub fn showing(&self) -> &alo_egress::Indicator {
        self.machine.showing()
    }

    /// Whether this turn has stopped because something could not be written
    /// down.
    ///
    /// A daemon reads this to know it has a machine to stop rather than a turn
    /// to retry: what is missing is evidence, and nothing further will be done
    /// under this turn.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Whether a thread of this service went into a boundary and stayed there.
    ///
    /// A daemon reads this for the reason it reads [`Turning::is_closed`], and
    /// it does the same thing about it: there is a thread in this process that
    /// is refused everything outside a grant that has ended, so the service is
    /// over. It is asked first of the two, because a service that has lost a
    /// thread has not stopped keeping evidence and must not report that it has.
    #[must_use]
    pub fn a_thread_is_lost(&self) -> bool {
        self.lost_a_thread
    }

    /// A name and some values, made into a call against the closed list — or
    /// turned away, and written down as having been.
    ///
    /// The one door in, so that everything this crate can run has been through
    /// `alo_capability::Verbs::call`. What is written down carries the verb as
    /// it was asked for and the refusal, and **no arguments at all**: they are
    /// whatever a model was persuaded to send, and `alo_record` keeps none of
    /// them. `pub(crate)` for [`crate::Arriving`], which is the other thing
    /// that takes a name and some values, and takes them through here.
    ///
    /// **A publication's `account` is set aside first**: it is the machine's
    /// to name, from `gh`, and is compared with what a model gave on the roads
    /// that ask or act (`crate::whose_site_it_is`).
    pub(crate) fn calling(
        &mut self,
        verb: &str,
        given: &[(&str, Given)],
        now: SystemTime,
    ) -> Result<Call, NotDone> {
        match self
            .machine
            .verbs()
            .call(verb, &alo_publishing::what_the_model_must_give(verb, given))
        {
            Ok(call) => Ok(call),
            Err(why) => {
                let said = why.said(self.machine.strings()).into_text();
                let entry = Entry::turned_away(verb, &said, self.turn.grantee(), now);
                self.writing_down(entry)?;
                Err(NotDone::TurnedAway(why))
            }
        }
    }

    /// Turn a verb away by name, before it is ever built into a call.
    ///
    /// **To the machine that asked, the verb does not exist** — which is the
    /// true thing to say, because on this road it does not. The refusal is
    /// `alo_capability::CallError::NoSuchVerb`, the same one a name nobody
    /// declared gets, so one sentence covers both and a translator renders no
    /// new case.
    ///
    /// It is written down, like every refusal: `CLAUDE.md`'s gate asks for
    /// *every execution and every refusal leaves a record*, and a question
    /// another machine put and did not get answered is exactly the kind a
    /// person should be able to see.
    ///
    /// `pub(crate)` for [`crate::Arriving`], which is the only road where a
    /// verb can be this machine's and not be another machine's.
    pub(crate) fn not_for_another_machine(&mut self, verb: &str, now: SystemTime) -> NotDone {
        let why = alo_capability::CallError::NoSuchVerb {
            name: verb.to_owned(),
        };
        let said = why.said(self.machine.strings()).into_text();
        let entry = Entry::turned_away(verb, &said, self.turn.grantee(), now);
        if let Err(not_recorded) = self.writing_down(entry) {
            return not_recorded;
        }
        NotDone::TurnedAway(why)
    }

    /// Carry the call out inside the boundary this machine imposes, or say
    /// there was none.
    ///
    /// Both doors that run something come through here, and it is the whole of
    /// what a boundary changes about them: everything else on either side of it
    /// is what it always was. The refusing road carries an entry like every
    /// other — `carrying.rs` makes it, and says why it used not to — and a
    /// thread left inside is remembered on the turn, because the service that
    /// holds it has to be able to ask.
    fn inside_a_boundary(
        &mut self,
        authorised: Authorised,
        grants: &Grants,
        now: SystemTime,
    ) -> (Entry, Result<WhatAVerbDid, NotDone>) {
        let (entry, outcome) =
            carrying_out(self.machine, authorised, grants, self.origin.as_ref(), now);
        if matches!(&outcome, Err(NotDone::NotBounded(why)) if why.a_thread_is_still_inside()) {
            self.lost_a_thread = true;
        }
        (entry, outcome)
    }

    /// The record would not take an entry, so this turn has stopped keeping
    /// evidence and is over.
    ///
    /// `pub(crate)` for [`crate::a_question_that_leaves_this_machine`], which
    /// holds law 1's sequence for a question and is not a turn: it reports that
    /// the record broke and this is the turn doing something about it. Written
    /// as a method rather than the field so that the one thing that closes a
    /// turn from outside this file is a named act.
    pub(crate) const fn the_record_broke(&mut self) {
        self.closed = true;
    }

    /// A thread of the service is inside a boundary that is over.
    ///
    /// `pub(crate)`, for [`crate::asking`]: a question is put from inside a
    /// boundary too, and the thread that put it can be lost the same way.
    pub(crate) const fn a_thread_was_lost(&mut self) {
        self.lost_a_thread = true;
    }

    /// The capability model said no where it is asked last, written down and
    /// handed back.
    ///
    /// Both doors that run something end here when the grants refuse, and they
    /// share it because it is one fact: a properly formed call, stopped at the
    /// moment it would have run. On a turn from another machine the refusal is
    /// worded for the machine that was asked first, so the record and the
    /// caller carry one sentence; `pub(crate)` for [`crate::Arriving`], whose
    /// own refusal — a pairing that ended — arrives here already worded.
    pub(crate) fn stopped_at_the_moment<T>(
        &mut self,
        refused: alo_capability::Refused,
        now: SystemTime,
    ) -> Result<T, NotDone> {
        let refused = worded_here(refused, self.origin.as_ref(), self.machine.strings());
        // **Why, on the journal, in kind** (`crate::said_of_a_refusal`).
        eprintln!("alo-agentd: {}", crate::said_of_a_refusal::said(&refused));
        let entry = Entry::refused(&refused, self.turn.grantee(), self.machine.strings(), now);
        self.writing_down(entry)?;
        Err(NotDone::Refused(refused))
    }

    /// [`Turning::stopped_at_the_moment`], for a refusal decided against
    /// `grants` — so the entry says whether the person had chosen full access
    /// when it was refused (ADR 0149).
    pub(crate) fn stopped_under<T>(
        &mut self,
        refused: alo_capability::Refused,
        grants: &Grants,
        now: SystemTime,
    ) -> Result<T, NotDone> {
        let refused = worded_here(refused, self.origin.as_ref(), self.machine.strings());
        // **Why, on the journal, in kind** (`crate::said_of_a_refusal`).
        eprintln!("alo-agentd: {}", crate::said_of_a_refusal::said(&refused));
        let entry = Entry::refused(&refused, self.turn.grantee(), self.machine.strings(), now);
        let entry = self.as_the_level_was(entry, grants);
        self.writing_down(entry)?;
        Err(NotDone::Refused(refused))
    }

    /// This entry, stamped *at full access* when `grants` — the list this
    /// moment was decided against — gave this turn's agent full access
    /// (ADR 0149), and unchanged otherwise.
    fn as_the_level_was(&self, entry: Entry, grants: &Grants) -> Entry {
        if grants.has_full_access(self.turn.grantee()) {
            entry.at_full_access()
        } else {
            entry
        }
    }

    /// Write one thing that happened down, and close the turn if it could not
    /// be written.
    ///
    /// The only road to the record in this crate. A door that answered without
    /// coming through here would be a door the gate's *every execution and every
    /// refusal leaves a record* is not true of.
    ///
    /// On a turn from another machine the entry is stamped with where it came
    /// from here, once, so that no door can write down something a paired
    /// machine caused as though an agent on this machine had (ADR 0003: *B
    /// records it, with A named as the origin*). `pub(crate)` for
    /// [`crate::Arriving`], which has one entry of its own to write.
    pub(crate) fn writing_down(&mut self, entry: Entry) -> Result<(), NotDone> {
        self.keeping_stamped(entry).map_err(NotDone::NotRecorded)
    }

    /// The same, answering with what the record said, and stamped with where
    /// the turn's verbs came from when they came from another machine.
    ///
    /// `pub(crate)`, for [`crate::Arriving`]'s two departure entries, which
    /// need the failure itself for the reason [`Turning::keeping`] gives and
    /// the stamp for the reason [`Turning::writing_down`] gives. The one
    /// place the stamp is put on, so that no door can write down something a
    /// paired machine caused as though an agent on this machine had.
    pub(crate) fn keeping_stamped(&mut self, entry: Entry) -> Result<(), alo_keeping::NotKept> {
        let entry = match &self.origin {
            Some(origin) => entry.from_another_machine(origin.called()),
            None => entry,
        };
        self.keeping(entry)
    }

    /// The same, answering with what the record said rather than with a turn's
    /// refusal.
    ///
    /// `pub(crate)` and the only thing in this crate that touches the record.
    /// [`crate::asking`] needs the failure itself, because a question has one
    /// more thing to say about it than a verb does — whether it had already
    /// left the machine when the record broke — and that is not a distinction
    /// [`NotDone`] has anywhere to put.
    pub(crate) fn keeping(&mut self, entry: Entry) -> Result<(), alo_keeping::NotKept> {
        match self.machine.kept().keep(entry) {
            Ok(()) => Ok(()),
            Err(why) => {
                self.closed = true;
                Err(why)
            }
        }
    }

    /// The verbs, the words, the resolver, the indicator and the record.
    ///
    /// `pub(crate)`, for [`crate::asking`]: a question reaches the indicator
    /// and the record, and both of those are the machine's rather than the
    /// turn's.
    pub(crate) fn machine(&mut self) -> &mut Machine<'m> {
        self.machine
    }

    /// Whether anything more may happen under this turn.
    ///
    /// `pub(crate)` for [`crate::Arriving`], whose doors ask it first exactly
    /// as the doors here do.
    pub(crate) fn still_open(&self) -> Result<(), NotDone> {
        if self.closed {
            return Err(NotDone::TurnClosed);
        }
        Ok(())
    }
}

/// Identify a waiting application card without logging paths or document text.
fn pending_application_line(call: &Call) -> Option<String> {
    if matches!(
        call.verb(),
        alo_software::INSTALL_APPLICATION
            | alo_applications::OPEN_FILE_IN_APPLICATION
            | alo_applications::verbs::OPEN_APPLICATION
            | alo_applications::verbs::CLOSE_APPLICATION
    ) && let Some(alo_capability::Value::Application(identifier)) = call.value("application")
    {
        return Some(alo_acting::said_on_the_log::application_proposal(
            call.verb(),
            identifier,
        ));
    }
    None
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use crate::kept::Kept;
    use crate::testing::{
        NoBoundaryAtAll, NothingIsBounded, a_folder_of_our_own, as_given, files, granting, hour,
        in_english, noon, offering,
    };
    use alo_capability::{Agent, Ask, CallError, ProposalError};
    use alo_egress::Indicator;
    use alo_files::OnThisMachine;
    use alo_keeping::NotKept;
    use alo_record::{Asking, Only, Record};
    use alo_strings::{Strings, Vocabulary};
    use std::fs;
    use std::path::{Path, PathBuf};

    #[test]
    fn pending_application_line_names_the_close_target_without_reporting_success() {
        let verbs = alo_applications::application_verbs().unwrap();
        let args = [(
            "application",
            alo_capability::Given::text("org.kde.dolphin"),
        )];
        for verb in ["open_application", "close_application"] {
            let call = verbs.call(verb, &args).unwrap();
            assert_eq!(
                pending_application_line(&call),
                Some(format!(
                    "alo application proposal: {verb} for org.kde.dolphin, waiting"
                ))
            );
        }
        let focus = verbs.call("focus_application", &args).unwrap();
        assert_eq!(pending_application_line(&focus), None);
    }

    /// A record that cannot be written to, which is what a full disk looks like
    /// from inside a turn.
    ///
    /// It keeps what it was handed anyway, so a test can assert that the entry
    /// the turn tried to write is the entry it should have written: the failure
    /// is in the keeping, not in the making.
    #[derive(Default)]
    struct ANoSpaceLeftDisk {
        /// What the turn tried to write down.
        tried: Vec<Entry>,
    }

    impl Kept for ANoSpaceLeftDisk {
        fn keep(&mut self, entry: Entry) -> Result<(), NotKept> {
            self.tried.push(entry);
            Err(NotKept::NotAddedTo {
                path: "/var/lib/alo/record.jsonl".to_owned(),
                why: "no space left on device".to_owned(),
            })
        }
        /// Nothing was written down, because every write failed — so the
        /// honest answer is an empty record rather than a refusal.
        fn written_down(&self) -> Result<alo_record::Record, NotKept> {
            Ok(alo_record::Record::default())
        }
    }

    /// A disk with no space on it is still a disk, and nothing here is asked to
    /// shorten anything: these tests are about what a turn does when it cannot
    /// write.
    impl crate::Shortening for ANoSpaceLeftDisk {
        fn shorten(
            &mut self,
            _keeping: alo_keeping::Keeping,
            _now: std::time::SystemTime,
        ) -> Result<crate::Shortened, NotKept> {
            Ok(crate::Shortened::NotOnADisk)
        }
    }

    /// A folder with one file in it, and the file's path.
    fn a_folder_with_an_invoice(what: &str) -> (PathBuf, PathBuf) {
        let folder = a_folder_of_our_own(what);
        let invoice = folder.join("march.pdf");
        fs::write(&invoice, "March, 4180.00").unwrap();
        (folder, invoice)
    }

    /// The arrangement most of these tests need: a machine that offers the six,
    /// grants over one folder, and an invocation that offered the file in it.
    ///
    /// Written as a closure taking the turn rather than a function returning
    /// one, because a [`Turning`] borrows the [`Machine`] and the machine
    /// borrows the record — so all three have to live in the caller's frame.
    fn on_a_machine<T>(
        what: &str,
        kept: &mut dyn crate::Shortening,
        doing: impl FnOnce(&mut Turning<'_, '_>, &mut Grants, &Path, &Path) -> T,
    ) -> T {
        on_a_machine_bounded_by(what, kept, &mut NothingIsBounded, doing)
    }

    /// The same, on a machine whose boundary is the one this test is about.
    ///
    /// Separate from [`on_a_machine`] rather than a parameter on it, because
    /// what a boundary does is what three tests here are for and what every
    /// other test in this file takes for granted.
    fn on_a_machine_bounded_by<T>(
        what: &str,
        kept: &mut dyn crate::Shortening,
        bounding: &mut dyn crate::Bounding,
        doing: impl FnOnce(&mut Turning<'_, '_>, &mut Grants, &Path, &Path) -> T,
    ) -> T {
        let strings = in_english();
        let (folder, invoice) = a_folder_with_an_invoice(what);
        let mut indicator = Indicator::default();
        let mut machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            bounding,
            &mut indicator,
            kept,
        )
        .unwrap();
        let mut grants = granting(&[&folder]);
        let mut turning = Turning::beginning(
            offering(&invoice),
            "@files",
            hour(),
            &mut grants,
            &mut machine,
        )
        .unwrap();
        doing(&mut turning, &mut grants, &folder, &invoice)
    }

    /// What the one change these tests make is asked for with.
    fn renaming(invoice: &Path) -> Vec<(&'static str, Given)> {
        vec![
            ("file", as_given(invoice)),
            ("name", Given::text("march-final.pdf")),
        ]
    }

    #[test]
    fn storage_without_intent_support_refuses_before_a_result_write() {
        let mut disk = ANoSpaceLeftDisk::default();
        let id = alo_record::ActionAttempt {
            task: [5; 16],
            step: 1,
            attempt: 0,
        };
        for kind in [
            alo_keeping::ActionKind::Install,
            alo_keeping::ActionKind::OpenFile,
        ] {
            assert!(matches!(
                disk.begin_action(id, kind),
                Err(NotKept::NotAddedTo { .. })
            ));
        }
        assert!(disk.tried.is_empty());
    }

    #[test]
    fn legacy_turns_stay_untagged_and_exhausted_steps_cannot_wrap() {
        let mut record = Record::default();
        on_a_machine("attempt-limit", &mut record, |turn, _, _, _| {
            assert_eq!(
                turn.take_attempt(alo_software::INSTALL_APPLICATION)
                    .unwrap(),
                None
            );
            turn.next_attempt = Some(alo_record::ActionAttempt {
                task: [2; 16],
                step: u32::MAX,
                attempt: 0,
            });
            assert_eq!(turn.take_attempt("read_file").unwrap(), None);
            assert!(!turn.is_closed());
            assert_eq!(
                turn.take_attempt(alo_applications::OPEN_FILE_IN_APPLICATION),
                Err(NotDone::TurnClosed)
            );
            assert!(turn.is_closed());
        });
    }

    /// **A read answers inside the turn, and the record says it ran.** The
    /// ordinary path in one test: a name and a value, validated against the
    /// closed list, permitted by a grant, resolved, done, written down.
    #[test]
    fn a_read_answers_inside_the_turn_and_is_written_down() {
        let mut record = Record::default();
        on_a_machine("a-read", &mut record, |turning, grants, folder, _| {
            let answer = turning
                .reading(
                    "list_folder",
                    &[("folder", as_given(folder))],
                    grants,
                    noon(),
                )
                .unwrap();
            assert_eq!(
                answer.to_files().unwrap().listed().unwrap().things().len(),
                1
            );
        });

        assert_eq!(record.len(), 1);
        let entry = record.everything().next().unwrap();
        assert!(entry.happened().ran());
        assert_eq!(
            entry.happened().from_approval(),
            None,
            "a read ran from an approval nobody gave"
        );
    }

    /// **A change waits for one person, and one approval is one execution.**
    /// The question is not an entry; what the person answered is.
    #[test]
    fn a_change_waits_for_an_approval_and_then_runs_once() {
        let mut record = Record::default();
        let renamed = on_a_machine("a-change", &mut record, |turning, grants, _, invoice| {
            let id = turning
                .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                .unwrap();
            assert_eq!(turning.waiting_at(noon()).count(), 1);

            let answer = turning.approving(id, grants, noon()).unwrap();
            let now_at = answer.to_files().unwrap().now_at().unwrap().to_path_buf();

            // The approval is spent. A second one is not a second execution.
            let again = turning.approving(id, grants, noon()).unwrap_err();
            assert!(matches!(
                again,
                NotDone::NotAnswered(AnswerError::NothingWaiting { .. })
            ));
            now_at
        });

        assert!(renamed.ends_with("march-final.pdf"));
        assert!(renamed.is_file(), "the file did not move on the disk");
        assert_eq!(
            record.len(),
            1,
            "either a question was recorded, or an approval ran twice"
        );
        let entry = record.everything().next().unwrap();
        assert!(entry.happened().ran());
        assert!(entry.happened().from_approval().is_some());
    }

    /// **A change run after the service kept a place names it; before, it
    /// names none.** The name is the link *Put back* is asked from.
    #[test]
    fn a_change_names_the_place_kept_before_it() {
        let mut record = Record::default();
        on_a_machine(
            "kept-as",
            &mut record,
            |turning, grants, folder, invoice| {
                let first = turning
                    .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                    .unwrap();
                turning.approving(first, grants, noon()).unwrap();
                turning.a_place_was_kept("1793502334-812-1");
                let april = folder.join("april.pdf");
                fs::write(&april, "April, 3920.00").unwrap();
                let second = turning
                    .proposing(
                        "rename_file",
                        &[
                            ("file", as_given(&april)),
                            ("name", Given::text("april-final.pdf")),
                        ],
                        grants,
                        hour(),
                        noon(),
                    )
                    .unwrap();
                turning.approving(second, grants, noon()).unwrap();
            },
        );
        let entries: Vec<&Entry> = record.everything().collect();
        assert_eq!(
            entries.first().and_then(|entry| entry.kept_before_it()),
            None
        );
        let later: Vec<_> = entries
            .iter()
            .skip(1)
            .filter(|entry| entry.happened().ran())
            .map(|entry| entry.kept_before_it().map(alo_record::Line::as_str))
            .collect();
        assert_eq!(later, [Some("1793502334-812-1")]);
    }

    /// **What became of a change is answered by the turn that put it**:
    /// waiting while it stands, lapsed once it does not, approved or
    /// declined once the person has answered, and nothing waiting for a
    /// number this turn never gave out.
    #[test]
    fn what_became_of_a_change_is_answered_by_the_turn_that_put_it() {
        let mut record = Record::default();
        on_a_machine("became", &mut record, |turning, grants, _, invoice| {
            assert_eq!(turning.became(1, noon()), Became::NothingWaiting);
            let id = turning
                .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                .unwrap();
            let number = id.as_u64();
            assert_eq!(turning.became(number, noon()), Became::Waiting);
            assert_eq!(
                turning.became(number, noon() + hour() + hour()),
                Became::Lapsed
            );
            turning.approving(id, grants, noon()).unwrap();
            assert_eq!(turning.became(number, noon()), Became::Approved);
            assert_eq!(turning.became(number + 1, noon()), Became::NothingWaiting);
        });

        let mut record = Record::default();
        on_a_machine(
            "declined-became",
            &mut record,
            |turning, grants, _, invoice| {
                let id = turning
                    .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                    .unwrap();
                turning.declining(id, noon()).unwrap();
                assert_eq!(turning.became(id.as_u64(), noon()), Became::Declined);
            },
        );
    }

    /// **A change offered as a read is refused, and a read offered for approval
    /// is too** — and neither refusal is written in this crate. ADR 0001 §5 is
    /// two refusals rather than a convention, and both are recorded.
    #[test]
    fn a_read_and_a_change_cannot_be_swapped() {
        let mut record = Record::default();
        let still_there = on_a_machine(
            "swapped",
            &mut record,
            |turning, grants, folder, invoice| {
                let as_a_read = turning
                    .reading("rename_file", &renaming(invoice), grants, noon())
                    .unwrap_err();
                assert!(as_a_read.was_refused(), "{as_a_read:?}");

                let as_a_change = turning
                    .proposing(
                        "list_folder",
                        &[("folder", as_given(folder))],
                        grants,
                        hour(),
                        noon(),
                    )
                    .unwrap_err();
                assert!(matches!(
                    as_a_change,
                    NotDone::NeverAsked(ProposalError::ReadDoesNotWait { .. })
                ));
                invoice.is_file()
            },
        );

        assert!(still_there, "a change ran without anybody approving it");
        assert_eq!(
            record
                .answering(&Asking::anything().only(Only::Refusals))
                .count(),
            2
        );
    }

    /// **A verb that is not on the list never becomes a call**, and what is
    /// written down carries no arguments — they are whatever a model was
    /// persuaded to send.
    #[test]
    fn a_verb_nobody_declared_is_turned_away_with_nothing_kept_about_it() {
        let mut record = Record::default();
        on_a_machine("no-such-verb", &mut record, |turning, grants, _, _| {
            let turned_away = turning
                .reading(
                    "delete_everything",
                    &[("path", Given::text("/home/anna/.ssh/id_ed25519"))],
                    grants,
                    noon(),
                )
                .unwrap_err();
            assert!(matches!(
                turned_away,
                NotDone::TurnedAway(CallError::NoSuchVerb { .. })
            ));
        });

        assert_eq!(record.len(), 1);
        let entry = record.everything().next().unwrap();
        assert!(entry.happened().was_stopped());
        assert!(
            entry.what().is_none(),
            "a call that never formed has arguments kept against it"
        );
        assert!(
            !format!("{record:?}").contains("id_ed25519"),
            "an unvalidated argument reached the record"
        );
    }

    /// **A path nobody granted is refused before the disk is touched**, and the
    /// refusal is recorded as carefully as an execution.
    #[test]
    fn a_folder_nobody_granted_is_refused_and_recorded() {
        let mut record = Record::default();
        let somewhere_else = a_folder_of_our_own("not-granted");
        on_a_machine("not-granted-turn", &mut record, |turning, grants, _, _| {
            let refused = turning
                .reading(
                    "list_folder",
                    &[("folder", as_given(&somewhere_else))],
                    grants,
                    noon(),
                )
                .unwrap_err();
            assert!(refused.was_refused());
            let said = refused.said(&in_english()).into_text();
            assert!(said.contains("has not been granted"), "{said}");
        });

        assert_eq!(
            record
                .answering(&Asking::anything().only(Only::Refusals))
                .count(),
            1
        );
    }

    /// **Every path a call names is asked about**, not only the first one. A
    /// move out of a granted folder into one nobody granted never becomes a
    /// question, so nobody is interrupted about a change that could not run.
    #[test]
    fn a_change_into_a_folder_nobody_granted_moves_nothing() {
        let mut record = Record::default();
        let somewhere_else = a_folder_of_our_own("into-not-granted");
        on_a_machine(
            "out-of-the-grant",
            &mut record,
            |turning, grants, _, invoice| {
                let never_asked = turning
                    .proposing(
                        "move_file",
                        &[
                            ("file", as_given(invoice)),
                            ("into", as_given(&somewhere_else)),
                        ],
                        grants,
                        hour(),
                        noon(),
                    )
                    .unwrap_err();
                assert!(matches!(never_asked, NotDone::NeverAsked(_)));
                assert_eq!(
                    turning.waiting_at(noon()).count(),
                    0,
                    "somebody was interrupted about a change that could never have run"
                );
                assert!(invoice.is_file());
            },
        );

        assert!(
            !somewhere_else.join("march.pdf").exists(),
            "a file moved into a folder nobody granted"
        );
        let entry = record.everything().next().unwrap();
        assert!(entry.happened().was_stopped());
    }

    /// **A grant taken away between the question and the answer stops it.**
    /// Item 3's rule walked end to end: the grants are asked last, and last is
    /// the moment the approval is spent.
    #[test]
    fn a_grant_taken_away_after_the_question_stops_the_change() {
        let mut record = Record::default();
        on_a_machine("revoked", &mut record, |turning, grants, _, invoice| {
            let id = turning
                .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                .unwrap();

            // The person changes their mind between the question and the answer.
            let held: Vec<_> = grants.active_at(noon()).map(|held| held.id).collect();
            for grant in held {
                assert!(grants.revoke(grant));
            }

            let stopped = turning.approving(id, grants, noon()).unwrap_err();
            assert!(matches!(stopped, NotDone::Refused(_)), "{stopped:?}");
            assert!(invoice.is_file(), "the file moved after the grant was gone");
        });

        let entry = record.everything().next().unwrap();
        assert!(entry.happened().was_stopped());
    }

    /// **One turn carries two changes, each on its own answer** — the turn
    /// that goes on after the person's answer (`docs/contracts/asking-socket.md`).
    /// The first is approved and runs once; a second approval of it is refused.
    /// The second is proposed in the same turn and declined: it does not run,
    /// and the decline is written down beside the first change's execution.
    #[test]
    fn a_turn_that_goes_on_runs_each_approved_change_once_and_records_a_decline() {
        let mut record = Record::default();
        on_a_machine(
            "two-changes",
            &mut record,
            |turning, grants, folder, invoice| {
                let april = folder.join("april.pdf");
                std::fs::write(&april, "April").unwrap();
                let first = turning
                    .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                    .unwrap();
                turning.approving(first, grants, noon()).unwrap();
                assert!(
                    folder.join("march-final.pdf").is_file(),
                    "the first did not run"
                );
                let again = turning.approving(first, grants, noon()).unwrap_err();
                assert!(matches!(again, NotDone::NotAnswered(_)), "{again:?}");

                let second = turning
                    .proposing(
                        "rename_file",
                        &[
                            ("file", as_given(&april)),
                            ("name", Given::text("april-final.pdf")),
                        ],
                        grants,
                        hour(),
                        noon(),
                    )
                    .unwrap();
                turning.declining(second, noon()).unwrap();
                assert!(april.is_file(), "a declined change ran anyway");
                assert!(!folder.join("april-final.pdf").exists());
            },
        );

        let happened: Vec<bool> = record
            .everything()
            .map(|entry| entry.happened().was_stopped())
            .collect();
        assert_eq!(
            happened,
            [false, true],
            "not one execution and one decline, in order"
        );
    }

    /// **A person who says no is answered, and it is written down.** Nothing is
    /// kept about why, because nothing was asked.
    #[test]
    fn a_change_the_person_declined_is_recorded_and_nothing_runs() {
        let mut record = Record::default();
        on_a_machine("declined", &mut record, |turning, grants, _, invoice| {
            let id = turning
                .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                .unwrap();
            turning.declining(id, noon()).unwrap();
            assert_eq!(turning.waiting_at(noon()).count(), 0);
            assert!(invoice.is_file(), "a declined change ran anyway");

            // And it cannot be approved afterwards.
            let gone = turning.approving(id, grants, noon()).unwrap_err();
            assert!(matches!(gone, NotDone::NotAnswered(_)));
        });

        assert_eq!(record.len(), 1);
        let entry = record.everything().next().unwrap();
        assert!(entry.happened().was_stopped());
        assert_eq!(
            entry.happened().why_stopped(),
            None,
            "the record kept a reason nobody was asked for"
        );
    }

    /// **A question nobody answered leaves no entry**, which is the one refusal
    /// here with nothing written behind it: what the record keeps is what the
    /// agent did, and a person who did not answer did not act.
    #[test]
    fn a_question_that_stood_too_long_is_not_written_down() {
        let mut record = Record::default();
        on_a_machine("lapsed", &mut record, |turning, grants, _, invoice| {
            let id = turning
                .proposing(
                    "rename_file",
                    &renaming(invoice),
                    grants,
                    Duration::from_secs(60),
                    noon(),
                )
                .unwrap();
            let too_late = turning
                .approving(id, grants, noon() + Duration::from_secs(120))
                .unwrap_err();
            assert!(matches!(
                too_late,
                NotDone::NotAnswered(AnswerError::Lapsed { .. })
            ));
        });

        assert!(
            record.is_empty(),
            "a question nobody answered became an entry"
        );
    }

    /// **A question that went nowhere is written down as its own kind of thing,
    /// with the words the person was shown.**
    ///
    /// The sentence arrives already rendered and is kept exactly: what a person
    /// read and what the record holds are one value, which is the whole reason
    /// this door takes a `Said` rather than something to word.
    ///
    /// The agent is the turn's, not the caller's — asserted, because a door that
    /// took one would be a door that could write somebody else's name against a
    /// question.
    #[test]
    fn a_question_that_went_nowhere_is_written_down_in_the_words_it_was_refused_in() {
        let mut record = Record::default();
        let refused = in_english().say(
            &alo_capability::words::NOTHING_NAMED.key(),
            &alo_strings::Filling::nothing(),
        );

        on_a_machine("went-nowhere", &mut record, |turning, _grants, _, _| {
            turning
                .a_question_that_went_nowhere(&refused, noon())
                .unwrap();
        });

        assert_eq!(record.len(), 1, "the refusal was not written down");
        let entry = record.everything().next().unwrap();
        assert_eq!(entry.at(), noon());
        assert_eq!(
            entry.agent().map(alo_record::Line::as_str),
            Some("@files"),
            "the entry did not name the agent whose turn it was"
        );
        assert_eq!(
            entry.happened().why_stopped().map(alo_record::Line::as_str),
            Some(refused.text()),
            "the record does not hold the sentence the person was shown"
        );
        assert!(
            entry.what().is_none(),
            "a refused question was written down as though it were a call"
        );
    }

    /// **A question that could not be written down closes the turn**, and the
    /// caller is told the record failed rather than told the refusal.
    ///
    /// This is the half that matters for what a person is eventually told: a
    /// caller answering with the policy refusal it was carrying would leave
    /// somebody believing the machine had behaved correctly, when it had also
    /// failed to write down that it had. The door hands back
    /// [`NotDone::NotRecorded`] so there is nothing else it *can* honestly say.
    #[test]
    fn a_question_that_could_not_be_written_down_closes_the_turn() {
        let mut disk = ANoSpaceLeftDisk::default();
        let refused = in_english().say(
            &alo_capability::words::NOTHING_NAMED.key(),
            &alo_strings::Filling::nothing(),
        );

        on_a_machine("went-nowhere-unwritable", &mut disk, |turning, _, _, _| {
            let not_recorded = turning
                .a_question_that_went_nowhere(&refused, noon())
                .unwrap_err();

            assert!(
                matches!(not_recorded, NotDone::NotRecorded(_)),
                "a record that could not be written answered with something else: \
                 {not_recorded:?}"
            );
            assert!(
                not_recorded.is_the_end_of_the_turn(),
                "a question that could not be written down left the turn open"
            );
            assert!(turning.is_closed(), "the turn did not close");
        });
    }

    /// **Nothing is handed back that has not been written down, and a turn that
    /// could not write does nothing else.** The read really happened on the
    /// disk; the caller is told the record failed rather than told what it
    /// found.
    #[test]
    fn a_turn_that_could_not_write_something_down_does_nothing_else() {
        let mut disk = ANoSpaceLeftDisk::default();
        on_a_machine("no-space", &mut disk, |turning, grants, folder, invoice| {
            // A question is not an entry, so this one gets through — and gives
            // the closed doors below a number to be refused with.
            let id = turning
                .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                .unwrap();

            let not_recorded = turning
                .reading(
                    "list_folder",
                    &[("folder", as_given(folder))],
                    grants,
                    noon(),
                )
                .unwrap_err();
            assert!(matches!(not_recorded, NotDone::NotRecorded(_)));
            assert!(not_recorded.is_the_end_of_the_turn());
            assert!(turning.is_closed());

            // Every door afterwards, including the ones that would only refuse.
            let closed = [
                turning
                    .reading(
                        "list_folder",
                        &[("folder", as_given(folder))],
                        grants,
                        noon(),
                    )
                    .unwrap_err(),
                turning
                    .proposing("delete_everything", &[], grants, hour(), noon())
                    .unwrap_err(),
                turning.approving(id, grants, noon()).unwrap_err(),
                turning.declining(id, noon()).unwrap_err(),
            ];
            for door in closed {
                assert_eq!(door, NotDone::TurnClosed);
            }
            assert!(invoice.is_file(), "a change ran under a closed turn");
        });

        assert_eq!(
            disk.tried.len(),
            1,
            "the turn went on making entries after it stopped being able to keep them"
        );
        assert!(
            disk.tried
                .first()
                .is_some_and(|entry| entry.happened().ran())
        );
    }

    /// **A turn that could not be bounded does nothing at all, and that is
    /// written down.** ADR 0015's rule met at the door: the file is still where
    /// it was, the person is told in their own language, and it is not the
    /// grants refusing — nothing was asked of them — but it is the machine
    /// refusing, and the record says so with both sentences: the person's, and
    /// the machine's own about its boundary.
    #[test]
    fn a_turn_that_could_not_be_bounded_does_nothing_and_says_so() {
        let mut record = Record::default();
        let still_there = on_a_machine_bounded_by(
            "no-boundary",
            &mut record,
            &mut NoBoundaryAtAll::kernel_would_not_take_it(),
            |turning, grants, _, invoice| {
                let id = turning
                    .proposing("rename_file", &renaming(invoice), grants, hour(), noon())
                    .unwrap();
                let not_bounded = turning.approving(id, grants, noon()).unwrap_err();

                assert!(
                    matches!(not_bounded, NotDone::NotBounded(_)),
                    "{not_bounded:?}"
                );
                assert!(
                    !not_bounded.was_refused(),
                    "a machine that could not bound a turn was reported as the grants refusing it"
                );
                assert!(!not_bounded.is_the_end_of_the_turn());
                assert!(!turning.a_thread_is_lost());

                let said = not_bounded.said(&in_english()).into_text();
                assert!(said.contains("nothing was done"), "{said}");
                invoice.is_file()
            },
        );

        assert!(still_there, "a change ran with no boundary around it");
        assert_eq!(
            record.len(),
            1,
            "a turn the machine refused left no record of the refusal"
        );
        let entry = record.everything().next().unwrap();
        assert!(
            !entry.happened().ran(),
            "a turn that never ran was written down as having run"
        );
        assert!(entry.happened().was_stopped());
        assert!(
            matches!(
                entry.happened(),
                alo_record::Happened::NotBounded { agent, why, machine }
                    if agent.is("@files")
                        && why.as_str().starts_with("nothing was done")
                        && machine.as_str().contains("would not take an entry")
            ),
            "{:?}",
            entry.happened()
        );
    }

    /// **A read is bounded too**, which is the half somebody would be tempted to
    /// leave out: a read touches a disk, so a verb with a bug in it reads
    /// whatever it names, and ADR 0013 is about exactly that. And a read the
    /// machine would not run is written down exactly as a change is.
    #[test]
    fn a_read_that_could_not_be_bounded_answers_nothing() {
        let mut record = Record::default();
        on_a_machine_bounded_by(
            "no-boundary-read",
            &mut record,
            &mut NoBoundaryAtAll::kernel_would_not_take_it(),
            |turning, grants, folder, _| {
                let not_bounded = turning
                    .reading(
                        "list_folder",
                        &[("folder", as_given(folder))],
                        grants,
                        noon(),
                    )
                    .unwrap_err();
                assert!(
                    matches!(not_bounded, NotDone::NotBounded(_)),
                    "{not_bounded:?}"
                );
            },
        );

        assert_eq!(
            record.len(),
            1,
            "a read the machine refused left no record of the refusal"
        );
        assert!(
            record
                .everything()
                .all(|entry| matches!(entry.happened(), alo_record::Happened::NotBounded { .. }))
        );
    }

    /// **A thread that could not be brought back is a service that stops**, and
    /// the turn is what a daemon asks: a thread of this process is inside a
    /// boundary belonging to a turn that is over, refused everything outside a
    /// grant that no longer exists.
    ///
    /// It is deliberately *not* a closed turn. Nothing has gone wrong with the
    /// record, and a service that reported this as *nothing is written down*
    /// would send whoever reads it to look at a disk that is fine.
    #[test]
    fn a_thread_left_inside_a_boundary_is_a_service_that_stops() {
        let mut record = Record::default();
        on_a_machine_bounded_by(
            "thread-lost",
            &mut record,
            &mut NoBoundaryAtAll::a_thread_is_still_inside(),
            |turning, grants, folder, _| {
                let not_bounded = turning
                    .reading(
                        "list_folder",
                        &[("folder", as_given(folder))],
                        grants,
                        noon(),
                    )
                    .unwrap_err();

                assert!(
                    matches!(not_bounded, NotDone::NotBounded(_)),
                    "{not_bounded:?}"
                );
                assert!(turning.a_thread_is_lost());
                assert!(
                    !turning.is_closed(),
                    "a lost thread was reported as a machine that has stopped keeping evidence"
                );
            },
        );

        // Written down like every other refusal: the service that stops over
        // this leaves a record saying why its last turn did nothing.
        assert_eq!(record.len(), 1);
    }

    /// **The document the invocation offered is reachable and the folder around
    /// it is not**, and when the turn ends the grant goes with it.
    #[test]
    fn what_the_invocation_offered_is_the_only_thing_it_granted() {
        let strings = in_english();
        let mut record = Record::default();
        let (folder, invoice) = a_folder_with_an_invoice("offered");
        let mut indicator = Indicator::default();
        let mut bounding = NothingIsBounded;
        let mut machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        let mut grants = Grants::default();
        let turning = {
            let mut turning = Turning::beginning(
                offering(&invoice),
                "@files",
                hour(),
                &mut grants,
                &mut machine,
            )
            .unwrap();
            assert!(
                turning
                    .reading(
                        "read_file",
                        &[("file", as_given(&invoice))],
                        &grants,
                        noon()
                    )
                    .is_ok()
            );
            let refused = turning
                .reading(
                    "list_folder",
                    &[("folder", as_given(&folder))],
                    &grants,
                    noon(),
                )
                .unwrap_err();
            assert!(refused.was_refused());
            turning
        };

        assert!(turning.ending(&mut grants));
        assert!(grants.is_empty());
        assert!(!grants.permits(&files(), &Ask::path(&invoice), noon()));
        assert_eq!(record.len(), 2);
    }

    /// **A turn cannot begin on a machine with no agent** (ADR 0009), and no
    /// check in this crate says so: beginning one needs the machine's grants,
    /// and a machine where the person declined has none to lend.
    #[test]
    fn a_turn_cannot_begin_where_somebody_declined_an_agent() {
        let mut declined = Agent::declined();
        assert!(
            declined.grants_mut().is_none(),
            "a declined machine lent a grant list to begin a turn with"
        );

        let strings = in_english();
        let mut record = Record::default();
        let (_folder, invoice) = a_folder_with_an_invoice("declined-agent");
        let mut indicator = Indicator::default();
        let mut bounding = NothingIsBounded;
        let mut machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        let mut present = Agent::present();
        let turning = Turning::beginning(
            offering(&invoice),
            "@files",
            hour(),
            present.grants_mut().unwrap(),
            &mut machine,
        )
        .unwrap();
        assert_eq!(turning.grantee(), &files());
        assert_eq!(turning.ends(), noon() + hour());
        assert!(turning.granted().is_some());
        assert!(!turning.is_closed());
        assert!(turning.context().document().is_some());
    }

    /// A turn belonging to nobody is not a turn, and the refusal is the grants'
    /// own rather than a sentence this crate wrote.
    #[test]
    fn a_turn_has_an_agent() {
        let strings = in_english();
        let mut record = Record::default();
        let (_folder, invoice) = a_folder_with_an_invoice("anonymous");
        let mut indicator = Indicator::default();
        let mut bounding = NothingIsBounded;
        let mut machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        let mut grants = Grants::default();
        let refused =
            Turning::beginning(offering(&invoice), "  ", hour(), &mut grants, &mut machine)
                .unwrap_err();
        assert_eq!(refused, GrantError::Anonymous);
        assert!(grants.is_empty());
        assert!(record.is_empty(), "a turn that never began wrote an entry");
    }

    /// **A machine that could not is not a refusal.** Asking to read a folder
    /// is granted, resolved and attempted, and the machine says no — so the
    /// entry says it ran, and a security review reading for what was *stopped*
    /// does not find it among the things the grants turned down.
    #[test]
    fn a_machine_that_could_not_is_not_a_refusal() {
        let mut record = Record::default();
        on_a_machine("could-not", &mut record, |turning, grants, folder, _| {
            let could_not = turning
                .reading("read_file", &[("file", as_given(folder))], grants, noon())
                .unwrap_err();
            assert!(!could_not.was_refused(), "{could_not:?}");
            assert!(matches!(
                could_not,
                NotDone::MachineCouldNot(alo_files::Failed::NotAFile { .. })
            ));
        });

        assert_eq!(
            record
                .answering(&Asking::anything().only(Only::Refusals))
                .count(),
            0,
            "the record called a machine that could not a refusal"
        );
        assert_eq!(record.len(), 1);
        assert!(
            record
                .everything()
                .next()
                .is_some_and(|entry| entry.happened().ran())
        );
    }

    /// **A path that is not there is refused by the crate that went looking**,
    /// in that crate's words, and it never reaches the disk-acting half at all.
    ///
    /// Worth its own test because it reads like the one above and is a
    /// different fact: `alo-files` asks the grants about a path *as written*
    /// before it resolves it (item 6), so a refusal cannot tell an agent
    /// whether a file it may not reach exists — and once the grants have said
    /// yes, *there is nothing there* is answered by the resolver rather than by
    /// the machine doing the work.
    #[test]
    fn a_path_that_is_not_there_is_refused_before_anything_is_opened() {
        let mut record = Record::default();
        let said = on_a_machine("gone", &mut record, |turning, grants, folder, _| {
            let missing = folder.join("nothing-here.pdf");
            turning
                .reading("read_file", &[("file", as_given(&missing))], grants, noon())
                .unwrap_err()
                .said(&in_english())
                .into_text()
        });

        assert!(said.contains("there is nothing at"), "{said}");
        assert!(said.contains("nothing-here.pdf"), "{said}");
        assert_eq!(record.len(), 1);
        assert!(
            record
                .everything()
                .next()
                .is_some_and(|entry| entry.happened().was_stopped())
        );
    }

    /// **What a person was told is what the record kept**, one rendering rather
    /// than two: the turn hands the refusal the machine's own strings.
    #[test]
    fn what_a_person_was_told_is_what_the_record_kept() {
        let mut record = Record::default();
        let somewhere_else = a_folder_of_our_own("one-rendering-elsewhere");
        let said = on_a_machine("one-rendering", &mut record, |turning, grants, _, _| {
            turning
                .reading(
                    "list_folder",
                    &[("folder", as_given(&somewhere_else))],
                    grants,
                    noon(),
                )
                .unwrap_err()
                .said(&in_english())
                .into_text()
        });

        let entry = record.everything().next().unwrap();
        assert_eq!(
            entry.happened().why_stopped().map(|why| why.as_str()),
            Some(said.as_str())
        );
    }

    /// **Deciding never depends on a vocabulary having been read.** A machine
    /// whose shell loaded no words at all permits and refuses exactly the same
    /// things, and says so with a marked key rather than with a sentence.
    #[test]
    fn a_machine_that_loaded_no_words_refuses_the_same_things() {
        let mut record = Record::default();
        let strings = Strings::of(Vocabulary::empty());
        let folder = a_folder_of_our_own("no-words");
        let somewhere_else = a_folder_of_our_own("no-words-elsewhere");
        let mut indicator = Indicator::default();
        let mut bounding = NothingIsBounded;
        let mut machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            &mut bounding,
            &mut indicator,
            &mut record,
        )
        .unwrap();
        let mut grants = granting(&[&folder]);
        {
            let mut turning = Turning::beginning(
                Context::at_invocation(noon()),
                "@files",
                hour(),
                &mut grants,
                &mut machine,
            )
            .unwrap();
            assert!(
                turning
                    .reading(
                        "list_folder",
                        &[("folder", as_given(&folder))],
                        &grants,
                        noon()
                    )
                    .is_ok()
            );
            let refused = turning
                .reading(
                    "list_folder",
                    &[("folder", as_given(&somewhere_else))],
                    &grants,
                    noon(),
                )
                .unwrap_err();
            assert!(refused.was_refused());
            assert!(
                refused.said(&strings).is_a_bug(),
                "a vocabulary nobody loaded answered with a sentence"
            );
        }
        assert_eq!(record.len(), 2);
    }
}
