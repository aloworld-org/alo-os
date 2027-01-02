//! One line from the person's shell, answered against the turn that is under
//! way.
//!
//! [`crate::doing`]'s twin, and it differs in one thing that shapes the whole
//! file: **there may be no turn.** A shell is signed in for as long as the
//! person is, and an agent's turn lasts a few seconds in the middle of that, so
//! every question here has to have an answer for a machine on which nothing is
//! happening.
//!
//! # A number off the wire is not a handle
//!
//! `alo_protocol::FromAPerson` carries a number, because a number is what a
//! shell drew beside a sentence. It is **found** among what is really waiting
//! rather than turned into a handle, and a number nothing is waiting under is
//! the capability model's own refusal. That is what stops a shell — or anything
//! that can reach the person's door — from answering a change by guessing at a
//! number.
//!
//! # Nothing is waiting is an answer, not a refusal
//!
//! *What is waiting* on a machine with no turn under way is an empty list, and
//! it is the same empty list a turn with nothing outstanding gives. A shell
//! drawing the person's changes must not have to tell those apart, because to
//! the person they are one fact: there is nothing to answer.
//!
//! **Answering** something when there is no turn is different, and is refused:
//! a number that is not waiting is a number that is not waiting, whether the
//! turn ended a moment ago or never began. What the person is told is
//! `alo_capability::AnswerError::NothingWaiting`'s sentence, which is the one
//! they would have been told inside a turn — so a change that lapsed while they
//! were reading it does not produce a different explanation depending on
//! whether the agent has hung up yet.
//!
//! # The fourth request is not about the turn at all
//!
//! `alo_protocol::FromAPerson::Granted` is the person saying that what they
//! granted has changed, and their grants outlive every turn — so it is answered
//! the same way whether one is under way or not, and what it reaches is
//! `crate::rereading` rather than anything here. This file does the dispatch and
//! the wording, as it does for the other three, and decides nothing about a
//! grant.
//!
//! It is why what arrives here is a [`Holding`] rather than an
//! `Option<&mut Turning>`: the refusal has to be written down whether or not an
//! agent happens to be connected, and between turns the turn is not there to
//! write it through.
//!
//! # And four requests are about a pairing, not about the turn
//!
//! Proposing, confirming, revoking and listing a pairing are the person's
//! (ADR 0003: two people, each on their own machine) and are neither the
//! turn's nor the grants file's, so they are answered the same way whether a
//! turn is under way or not — against the one lock over the pairings, by
//! [`crate::pairing`], which this file dispatches to before it asks which
//! turn is holding the machine. The [`Nearby`] handed in is that lock and the
//! network a machine is looked for on.
//!
//! # And one request chooses where the person's questions are answered
//!
//! To choose a machine this one is paired with to answer the person's questions
//! is neither the turn's nor the grants file's, and it is judged against the
//! same lock the pairings are — so it is answered the same way whether a turn
//! is under way or not, by [`crate::choosing_to_answer`], against the settings
//! file whatever holds the machine says the next question reads.
//!
//! # And two name a paired machine, or take its name away
//!
//! What the person calls a machine they are paired with is theirs, outlives
//! every turn and is held beside the pairings, so naming one and clearing the
//! name are answered the same way whether a turn is under way or not, by
//! [`crate::naming_machines`].
//!
//! # And one lists the workspaces on the network
//!
//! Which workspaces discovery finds is neither a turn's nor the grants file's,
//! writes nothing and reaches nothing, so it is answered the same way whether a
//! turn is under way or not, by [`crate::listing_workspaces`].
//!
//! # And one opens a found workspace
//!
//! Opening a workspace by its identity is the person's act and neither a turn's
//! nor the grants file's, so it is answered the same way whether a turn is under
//! way or not, by [`crate::opening_workspaces`] — with the record behind whatever
//! holds the machine, because the opening is written down before the address is
//! handed back.
//!
//! # And the turn may be a paired machine's
//!
//! Since the daemon bound the port, a change waiting for this person may have
//! been proposed by an agent on a paired machine, through
//! `alo_turn::Arriving` (ADR 0003: a change waits for the **receiving**
//! machine's person). The three requests about the turn are then answered
//! against that turn — [`crate::reaching`] is the file, so that this one
//! changes when a local turn's doors change and that one when a remote
//! turn's do — and this file only decides which turn is holding the machine.
//! A number nothing is waiting under is refused in the same words on either.

use std::time::SystemTime;

use alo_capability::{AnswerError, Grants, ProposalId};
use alo_keeping::NotKept;
use alo_protocol::{FromAPerson, ToAPerson};
use alo_strings::Strings;
use alo_turn::Turning;

use crate::a_change_asked_for::observation;
use crate::choosing_to_answer;
use crate::holding::Holding;
use crate::listing_workspaces;
use crate::naming_machines;
use crate::opening_workspaces;
use crate::pairing::{self, AboutAPairing, Nearby};
use crate::reaching;
use crate::rereading::{self, WhatIsGranted};
use crate::what_a_client_is_told_a_verb_did::as_a_client_sees_it;
use crate::what_is_advertised;
use alo_protocol::what_the_agent_says_back::InventoryObservation;

/// Read one line as something the person said, and answer it.
///
/// Answers with what to say back, always. A message that was not a request is
/// refused in `alo-protocol`'s own words, and nothing reaches the turn.
///
/// The grants are borrowed mutably for the one request that replaces them —
/// the person saying what they granted has changed — and that is the only road
/// in this service by which the list a turn is answered against moves while the
/// service is running. Nothing an agent sends reaches it.
///
/// # Errors
///
/// [`NotKept`] when something happened and could not be written down. The
/// service stops on it, for `docs/contracts/daemon-protocol.md`'s reason: a
/// service that went on acting once it could not write a record would be doing
/// exactly what *every execution and every refusal leaves a record* exists to
/// prevent.
pub fn what_a_person_said(
    line: &str,
    holding: &mut Holding<'_, '_, '_>,
    granted: &mut WhatIsGranted<'_>,
    nearby: &Nearby<'_>,
    strings: &Strings,
    now: SystemTime,
) -> Result<ToAPerson, NotKept> {
    person_with_inventory(line, holding, granted, nearby, strings, now).map(|(reply, _)| reply)
}

/// Answer once, retaining inventory evidence only for a local install redeemed
/// by this request. Remote replies and other requests carry no local evidence.
///
/// # Errors
/// Propagates the same record failure as [`what_a_person_said`].
pub fn person_with_inventory(
    line: &str,
    holding: &mut Holding<'_, '_, '_>,
    granted: &mut WhatIsGranted<'_>,
    nearby: &Nearby<'_>,
    strings: &Strings,
    now: SystemTime,
) -> Result<(ToAPerson, Option<InventoryObservation>), NotKept> {
    person_on_connection(line, holding, granted, nearby, strings, now, || true)
}

/// While serving a local agent, check its socket after reading the entire
/// desktop message. A Stop can arrive while that line is still incomplete.
pub(crate) fn person_on_connection(
    line: &str,
    holding: &mut Holding<'_, '_, '_>,
    granted: &mut WhatIsGranted<'_>,
    nearby: &Nearby<'_>,
    strings: &Strings,
    now: SystemTime,
    still_listening: impl FnOnce() -> bool,
) -> Result<(ToAPerson, Option<InventoryObservation>), NotKept> {
    match FromAPerson::read(line) {
        Ok(FromAPerson::Granted) => what_is_granted_changed(holding, granted, strings, now),
        Ok(FromAPerson::ChooseMachineToAnswer { machine }) => {
            let settings = holding
                .questions()
                .and_then(crate::questions::Questions::where_the_settings_are);
            Ok(choosing_to_answer::chosen_to_answer(
                &machine,
                settings.as_deref(),
                nearby.network,
                strings,
                now,
            ))
        }
        Ok(FromAPerson::NameMachine { machine, called }) => Ok(naming_machines::named(
            &machine,
            Some(&called),
            nearby.network,
            strings,
            now,
        )),
        Ok(FromAPerson::ClearMachineName { machine }) => Ok(naming_machines::named(
            &machine,
            None,
            nearby.network,
            strings,
            now,
        )),
        Ok(FromAPerson::Workspaces) => Ok(listing_workspaces::listed(nearby, now)),
        Ok(FromAPerson::OpenWorkspace { machine }) => {
            opening_workspaces::opened(&machine, nearby, holding, strings, now)
        }
        Ok(FromAPerson::Advertised) => Ok(what_is_advertised::told(nearby.advertising, strings)),
        // **The person's own question**, answered whether or not a turn holds
        // the machine — like the knock and the pairings, and for the same
        // reason: a person asks their machine something at any hour, and
        // nothing about it belongs to an agent's turn (ADR 0126).
        //
        // `None` only where nobody holds the machine at all, which is a test's
        // state: a running service always holds it one way or the other, and
        // the sentence for it is the one that is true of a question this
        // machine did not put anywhere.
        Ok(FromAPerson::TheirOwnQuestion { question }) => {
            Ok(match holding.what_a_question_goes_to() {
                Some(questions) => {
                    crate::a_persons_own_question::answered(&question, questions, strings)
                }
                None => ToAPerson::refused(&rereading::what_to_say(strings)),
            })
        }
        // **A place to return to, kept before a command the person typed.**
        //
        // Answered whether or not a turn holds the machine, for the same reason
        // their own question is: a person runs a command at their own prompt at
        // any hour, and nothing about it belongs to an agent's turn.
        //
        // **The session's own brackets folder**, read here rather than carried,
        // because `WhereBracketsGo::for_this_session` is where this crate reads
        // the environment for that and a second reader would be a second answer
        // about one machine.
        Ok(FromAPerson::APlaceToReturnTo) => Ok(crate::a_place_to_return_to::kept(
            crate::the_bracket_this_turn_takes::WhereBracketsGo::for_this_session().as_ref(),
            &crate::a_place_to_return_to::a_name_for(now, std::process::id()),
            now,
            strings,
        )),
        // **Folders put back, at the person's request** — from the record
        // window or `alo-back` — answered whether or not a turn holds the
        // machine, and written down through whatever holds it
        // (`crate::putting_back`).
        Ok(FromAPerson::PutBack { place, folders }) => {
            crate::putting_back::put_back(&place, &folders, holding, strings, now)
        }
        // **What the person's desktop says happened at GitHub**, kept whether
        // or not a turn holds the machine, through whatever holds it
        // (`crate::keeping_github_sign_ins`).
        Ok(FromAPerson::GitHubSignIn(what)) => {
            crate::keeping_github_sign_ins::kept(what, holding, now)
        }
        Ok(answered) => {
            // A pairing is neither the turn's nor the grants file's, and it
            // is answered whether or not a turn holds the machine: the
            // person pairs their machine from their own shell at any hour.
            if let Some(about) = AboutAPairing::of(&answered) {
                pairing::answered_to(about, nearby, holding, strings, now)
            } else if let Some((arriving, network)) = holding.remote() {
                Ok(reaching::answered_to(
                    answered,
                    arriving,
                    network,
                    granted.holding(),
                    strings,
                    now,
                ))
            } else {
                return Ok(answered_to(
                    answered,
                    holding.approving().filter(|_| still_listening()),
                    granted.holding(),
                    strings,
                    now,
                ));
            }
        }
        Err(why) => Ok(ToAPerson::refused(&why.said(strings))),
    }
    .map(|reply| (reply, None))
}

/// What is granted has changed: read it again, or say why it was not.
///
/// The grant this turn's own invocation made is handed to
/// [`rereading::read_again`] so that it survives the replacement under the
/// handle the turn will end it by. Everything else about the list is the file's.
fn what_is_granted_changed(
    holding: &mut Holding<'_, '_, '_>,
    granted: &mut WhatIsGranted<'_>,
    strings: &Strings,
    now: SystemTime,
) -> Result<ToAPerson, NotKept> {
    let lent = holding.turning().and_then(|turning| turning.granted());
    match granted.read_again(lent, now) {
        Ok(how_many) => Ok(ToAPerson::granted(how_many)),
        Err(why) => {
            // The English goes to whoever is standing the machine up; the
            // person is told one sentence, and it is the same value that is
            // written down, so the screen and the record cannot become two
            // accounts of one moment.
            eprintln!("alo-agentd: {why}");
            let said = rereading::what_to_say(strings);
            holding.the_grants_were_not_read_again(&said, now)?;
            Ok(ToAPerson::refused(&said))
        }
    }
}

/// The three things a person can send about a turn, each against it if there is
/// one.
fn answered_to(
    answered: FromAPerson,
    underway: Option<(
        &mut Turning<'_, '_>,
        &mut crate::the_bracket_this_turn_takes::TheTurnsBracket,
        &crate::running_a_command::CommandsHere,
    )>,
    grants: &Grants,
    strings: &Strings,
    now: SystemTime,
) -> (ToAPerson, Option<InventoryObservation>) {
    let Some((turning, bracket, commands)) = underway else {
        let reply = match answered.number() {
            Some(number) => nothing_is_waiting(number, strings),
            None if matches!(answered, FromAPerson::Wanted) => ToAPerson::wanted(Vec::new()),
            None => ToAPerson::waiting(std::iter::empty(), strings, now),
        };
        return (reply, None);
    };

    let reply = match answered {
        // The changes and the commands alike (ADR 0149): one list, in the
        // order of the numbers they share.
        FromAPerson::Waiting => ToAPerson::waiting_with_commands(
            turning.waiting_at(now),
            turning.commands_waiting_at(now),
            strings,
            now,
        ),
        // **What the turn wanted and was not given**, for the sheet that asks
        // the person (the owner's decision of 2026-11-16).
        FromAPerson::Wanted => ToAPerson::wanted(turning.applications_wanted().to_vec()),
        // The knock is not about the turn, and the one caller answers it before
        // it reaches here. Unreachable while that is so, and answered rather
        // than assumed away — with the sentence that is true of a machine that
        // did not read its list again, because that is what has happened if
        // this arm is ever taken. The four about a pairing are the same:
        // `crate::pairing` answers them before this is reached, and a request
        // that got here was not answered by it — so it is refused rather
        // than assumed away, in the one sentence that is true of a request
        // this machine did not carry out. A machine chosen to answer is the
        // same again: `crate::choosing_to_answer` answers it first.
        FromAPerson::Granted
        | FromAPerson::Pair { .. }
        | FromAPerson::ConfirmPairing { .. }
        | FromAPerson::RevokePairing { .. }
        | FromAPerson::Pairings
        | FromAPerson::ChooseMachineToAnswer { .. }
        | FromAPerson::NameMachine { .. }
        | FromAPerson::ClearMachineName { .. }
        | FromAPerson::Workspaces
        | FromAPerson::OpenWorkspace { .. }
        | FromAPerson::Advertised
        | FromAPerson::TheirOwnQuestion { .. }
        // A place to return to is answered before this, for the same reason
        // the knock is: it is the person's own and not the turn's.
        | FromAPerson::APlaceToReturnTo
        // Putting back too, for the same reason, and a GitHub sign-in.
        | FromAPerson::PutBack { .. }
        | FromAPerson::GitHubSignIn(_)
        // Watching what leaves is answered by the serving loop, which gives
        // the connection over to it (`crate::watchers`), and so is watching
        // for a command that needs a GitHub sign-in
        // (`crate::the_desktops_told_github_needs_a_sign_in`).
        | FromAPerson::WatchWhatLeaves
        | FromAPerson::WatchWhatNeedsAGitHubSignIn => {
            ToAPerson::refused(&rereading::what_to_say(strings))
        }
        FromAPerson::Approve { number } => match under(turning, number, now) {
            Some(waiting) => {
                // **The bracket, before the change runs.** ADR 0045 takes the
                // first snapshot before a changing turn, and an approval is the
                // moment a turn is known to be one — it is redeemed here and
                // only then run. The sentence read now is the one the person
                // approved, which is what `kept.json` keeps for them to read
                // months later.
                //
                // Nothing is answered and nothing can fail the approval: ADR
                // 0045's third term is that a machine too full to snapshot still
                // runs the turn, and `crate::the_bracket_this_turn_takes` makes
                // that structural rather than remembered. What the bracket kept
                // decides only which of two answers the person reads:
                // `the_change_did`.
                let verb = turning
                    .proposed(waiting)
                    .map(|change| change.proposal.verb().to_owned());
                // **A publication approved after the person moved to the sealed
                // box runs nothing** — the level is read again at the OK, as a
                // command's is — and is written down as stopped at the moment.
                if let Some(said) = verb.as_deref().and_then(|verb| {
                    crate::publishing_at_this_level::not_at_this_level(verb, commands, strings)
                }) {
                    let why = turning.a_waiting_change_this_level_cannot_make(waiting, &said, now);
                    return (ToAPerson::refused(&why.said(strings)), None);
                }
                // **And a change that changes nothing on this computer — a
                // publication — takes no bracket**, so nothing offers *Put
                // back* beside a folder already on the internet (ADR 0110 §2).
                let changes_here = !verb
                    .as_deref()
                    .is_some_and(alo_publishing::changes_nothing_on_this_computer);
                let said = turning
                    .proposed(waiting)
                    .filter(|_| changes_here)
                    .map(|change| change.proposal.sentence(strings).into_text());
                if let Some(said) = said {
                    bracket.before_a_change(&said);
                }
                // **And the turn is told the place's name**, so what runs is
                // written down with it: the link *Put back* is asked from
                // (`alo_record::Entry::kept_as`), not a guess by moment.
                if changes_here
                    && let Some(named) = bracket
                        .taken_at()
                        .and_then(std::path::Path::file_name)
                        .and_then(std::ffi::OsStr::to_str)
                {
                    turning.a_place_was_kept(named);
                }
                // **The grants as the person's level is now** (ADR 0149), read
                // again at the OK: a person who switched full access off while
                // the question stood is answered against a list without it.
                let grants = crate::the_grants_as_the_level_is_now::the_grants_as_the_level_is_now(
                    grants,
                    commands,
                    turning.grantee(),
                );
                let result = turning.approving(waiting, &grants, now);
                if let Err(why) = &result {
                    commands.refused(why);
                }
                return approved_result(
                    result.as_ref().map(|answer| as_a_client_sees_it(answer, now)),
                    bracket.taken_at().is_some(),
                    strings,
                );
            }
            // **A command waiting under the number** (ADR 0149): run once, if
            // the person's level still lets one run, after the bracket.
            None => match under_a_command(turning, number, now) {
                Some(waiting) => crate::running_a_command::a_command_approved(
                    turning,
                    waiting,
                    crate::running_a_command::Commands::here(commands, Some(bracket)),
                    strings,
                    now,
                ),
                None => nothing_is_waiting(number, strings),
            },
        },
        // A command is declined the same way a change is: `Turning::declining`
        // answers a *no* whichever list the number is on.
        FromAPerson::Decline { number } => match under(turning, number, now)
            .or_else(|| under_a_command(turning, number, now))
        {
            Some(waiting) => match turning.declining(waiting, now) {
                Ok(()) => ToAPerson::Declined,
                Err(why) => ToAPerson::refused(&why.said(strings)),
            },
            None => nothing_is_waiting(number, strings),
        },
    };
    (reply, None)
}

/// Only the redeemed install's result can supply evidence. Keep this separate
/// from the legacy reply, which represents failed verification as a refusal.
fn approved_result(
    result: Result<alo_protocol::Done, &alo_turn::NotDone>,
    kept: bool,
    strings: &Strings,
) -> (ToAPerson, Option<InventoryObservation>) {
    let evidence = observation(result.as_ref().map_err(|why| *why));
    let reply = match result {
        Ok(done) => the_change_did(done, kept),
        Err(why) => ToAPerson::refused(&why.said(strings)),
    };
    (reply, evidence)
}

/// What a person is told a change they approved did, given whether a place to
/// return to was kept before it.
///
/// ADR 0045's third term: a machine that could not keep one still runs the
/// change, *and says it is not undoable*. Until 2026-10-28 it said only *done*,
/// which reads exactly like a change `alo-back` can take back.
///
/// **Whether one was kept, not whether something went wrong.** A session with no
/// home has no reason to give (`TheTurnsBracket::why_not` is [`None`]) and kept
/// nothing all the same — the contract answers it the way it answers a snapshot
/// that failed, because what the person needs to know is identical. A bracket
/// taken by an earlier approval in the same turn covers this change too, which
/// is why the question is asked of the turn and not of this one call.
///
/// **And never *Put back* beside what it cannot recall**: a publication is
/// answered as one that cannot be undone whatever was kept
/// (`alo_protocol::Done::put_back_can_recall_it`, ADR 0110 §2), and each
/// surface words it as on the internet in `alo_publishing`'s line.
pub(crate) fn the_change_did(done: alo_protocol::Done, kept: bool) -> ToAPerson {
    if kept && done.put_back_can_recall_it() {
        ToAPerson::did(done)
    } else {
        ToAPerson::did_and_cannot_be_undone(done)
    }
}

/// The change really waiting under this number, if one is.
///
/// The borrow ends with the search, so what comes back is a handle the turn
/// made rather than one this file invented from a number somebody sent.
fn under(turning: &Turning<'_, '_>, number: u64, now: SystemTime) -> Option<ProposalId> {
    turning
        .waiting_at(now)
        .find(|waiting| waiting.id.as_u64() == number)
        .map(|waiting| waiting.id)
}

/// The command really waiting under this number, if one is (ADR 0149) — found
/// among what is waiting, as [`under`] finds a change.
fn under_a_command(turning: &Turning<'_, '_>, number: u64, now: SystemTime) -> Option<ProposalId> {
    turning
        .commands_waiting_at(now)
        .find(|waiting| waiting.id.as_u64() == number)
        .map(|waiting| waiting.id)
}

/// The capability model's own sentence for a number nothing is waiting under.
///
/// Borrowed rather than written here for item 9e's reason: the screen and the
/// record render the same value, so neither can be a language the other is not
/// — and a person who answers a change twice reads the same sentence whichever
/// road the second answer took. `pub(crate)` for `crate::reaching`, which
/// refuses a number on a remote turn in the same words.
pub(crate) fn nothing_is_waiting(number: u64, strings: &Strings) -> ToAPerson {
    ToAPerson::refused(&AnswerError::NothingWaiting { number }.said(strings))
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;
    use crate::doing::what_an_agent_said;
    use crate::network::TheNetwork;
    use crate::testing::{
        NobodyIsNearby, NothingIsRemembered, a_file_holding, a_message, granting, hour, noon,
        nothing_has_been_chosen, on_a_machine, on_a_machine_with_no_turn, the_studio,
    };
    use alo_capability::{Ask, Grantee};
    use alo_record::Record;
    use alo_turn::Machine;
    use std::path::Path;

    /// One line from the person's shell, answered against the turn under way.
    ///
    /// Nothing in these is about the grants file, so the file they are given is
    /// the one a machine has on its first morning.
    /// A bracket that holds nothing, for the tests here that are not about one.
    ///
    /// Every test in this module answers a person; none of them approves a
    /// change against a real home, so a bracket with nowhere to go is the
    /// honest fixture — and `TheTurnsBracket::none_yet(None, …)` is exactly
    /// what a session with no home has.
    fn no_bracket() -> crate::the_bracket_this_turn_takes::TheTurnsBracket {
        crate::the_bracket_this_turn_takes::TheTurnsBracket::none_yet(
            None,
            SystemTime::UNIX_EPOCH,
            0,
            0,
        )
    }

    fn said_in_a_turn(
        line: &str,
        turning: &mut Turning<'_, '_>,
        grants: &mut Grants,
        strings: &Strings,
    ) -> ToAPerson {
        said_in_a_turn_bracketed(line, turning, grants, strings, &mut no_bracket())
    }

    /// The same, in a turn holding this bracket.
    fn said_in_a_turn_bracketed(
        line: &str,
        turning: &mut Turning<'_, '_>,
        grants: &mut Grants,
        strings: &Strings,
        bracket: &mut crate::the_bracket_this_turn_takes::TheTurnsBracket,
    ) -> ToAPerson {
        in_turn_with_inventory(line, turning, grants, strings, bracket).0
    }

    fn in_turn_with_inventory(
        line: &str,
        turning: &mut Turning<'_, '_>,
        grants: &mut Grants,
        strings: &Strings,
        bracket: &mut crate::the_bracket_this_turn_takes::TheTurnsBracket,
    ) -> (ToAPerson, Option<InventoryObservation>) {
        with_agent(line, turning, grants, strings, bracket, || true)
    }

    fn with_agent(
        line: &str,
        turning: &mut Turning<'_, '_>,
        grants: &mut Grants,
        strings: &Strings,
        bracket: &mut crate::the_bracket_this_turn_takes::TheTurnsBracket,
        still_listening: impl FnOnce() -> bool,
    ) -> (ToAPerson, Option<InventoryObservation>) {
        let network = TheNetwork::on(the_studio());
        person_on_connection(
            line,
            &mut Holding::ATurn {
                turning,
                questions: &mut nothing_has_been_chosen(),
                bracket,
                commands: crate::running_a_command::CommandsHere::where_nothing_was_chosen(),
            },
            &mut WhatIsGranted::of(grants, &NothingIsRemembered),
            &Nearby {
                network: &network,
                looking: &NobodyIsNearby,
                advertising: &crate::testing::nothing_is_advertised(),
            },
            strings,
            noon(),
            still_listening,
        )
        .unwrap()
    }

    /// The same, on a machine with no turn under way, and against whichever
    /// grants file the test is about.
    fn said_with_no_turn(
        line: &str,
        machine: &mut Machine<'_>,
        grants: &mut Grants,
        remembering: &dyn crate::rereading::Remembering,
        strings: &Strings,
    ) -> ToAPerson {
        let network = TheNetwork::on(the_studio());
        what_a_person_said(
            line,
            &mut Holding::Nobody(machine),
            &mut WhatIsGranted::of(grants, remembering),
            &Nearby {
                network: &network,
                looking: &NobodyIsNearby,
                advertising: &crate::testing::nothing_is_advertised(),
            },
            strings,
            noon(),
        )
        .unwrap()
    }

    /// Whether `@files` may reach this path at the moment these tests are at.
    fn may_reach(grants: &Grants, at: &Path) -> bool {
        grants.permits(&Grantee::named("@files"), &Ask::path(at), noon())
    }

    /// Propose a rename, and answer with the number it is waiting under.
    fn a_change_waiting(
        turning: &mut Turning<'_, '_>,
        grants: &Grants,
        strings: &Strings,
        invoice: &Path,
    ) -> u64 {
        let said = what_an_agent_said(
            &a_message(&format!(
                r#"{{"propose":{{"verb":"rename_file","given":[{{"named":"file","is":"{}"}},{{"named":"name","is":"march-final.pdf"}}]}}}}"#,
                invoice.display()
            )),
            turning,
            &mut nothing_has_been_chosen(),
            None,
            grants,
            strings,
            hour(),
            noon(),
            crate::running_a_command::Commands::where_nothing_was_chosen(),
        );
        assert!(said.waits_for_a_person());
        turning.waiting_at(noon()).next().unwrap().id.as_u64()
    }

    #[test]
    fn approved_install_keeps_the_check_separate_from_the_reply() {
        use alo_turn::NotDone;
        let strings = crate::testing::in_english();
        let installed = alo_protocol::Done::Installed {
            application: "org.example.Editor".into(),
            sandboxed: true,
        };
        let (reply, evidence) = approved_result(Ok(installed), false, &strings);
        assert!(reply.done().is_some());
        assert_eq!(evidence, Some(InventoryObservation::Present));
        for (why, expected) in [
            (NotDone::InstallMissing, Some(InventoryObservation::Missing)),
            (NotDone::InstallUnknown, Some(InventoryObservation::Unknown)),
            (NotDone::TurnClosed, None),
        ] {
            let (reply, evidence) = approved_result(Err(&why), true, &strings);
            assert!(reply.refusal().is_some());
            assert_eq!(evidence, expected);
        }
    }

    #[test]
    fn an_approval_after_stop_cannot_run_a_pending_change() {
        on_a_machine(
            "stopped-approval",
            |turning, grants, strings, _, invoice| {
                let number = a_change_waiting(turning, grants, strings, invoice);
                let (ours, peer) = std::os::unix::net::UnixStream::pair().unwrap();
                let agent = crate::Line::over(ours).unwrap();
                let mut ask = |request: &str| {
                    with_agent(
                        &a_message(request),
                        turning,
                        grants,
                        strings,
                        &mut no_bracket(),
                        || agent.still_listening(),
                    )
                };
                let waiting = r#"{"waiting":{}}"#;
                assert_eq!(ask(waiting).0.changes().unwrap().len(), 1);
                drop(peer);
                assert!(ask(waiting).0.changes().unwrap().is_empty());
                let (reply, evidence) = ask(&format!(r#"{{"approve":{{"number":{number}}}}}"#));
                assert!(reply.refusal().is_some());
                assert_eq!(evidence, None);
                assert!(invoice.is_file());
                assert!(!invoice.with_file_name("march-final.pdf").exists());
            },
        );
    }

    #[test]
    fn a_rename_and_a_duplicate_approval_supply_no_inventory() {
        on_a_machine(
            "approved-inventory",
            |turning, grants, strings, _, invoice| {
                let number = a_change_waiting(turning, grants, strings, invoice);
                let mut bracket = no_bracket();
                let line = a_message(&format!(r#"{{"approve":{{"number":{number}}}}}"#));
                for first in [true, false] {
                    let (reply, evidence) =
                        in_turn_with_inventory(&line, turning, grants, strings, &mut bracket);
                    assert_eq!(evidence, None);
                    assert_eq!(reply.done().is_some(), first);
                    assert_eq!(reply.refusal().is_some(), !first);
                    assert!(!invoice.is_file());
                }
            },
        );
    }

    /// **A change proposed on one door is approved on the other**, and the file
    /// only moves when the second message arrives.
    #[test]
    fn a_change_is_approved_and_then_it_runs() {
        on_a_machine("approved", |turning, grants, strings, _, invoice| {
            let number = a_change_waiting(turning, grants, strings, invoice);
            assert!(invoice.is_file(), "a proposal moved a file");

            let said = said_in_a_turn(
                &a_message(&format!(r#"{{"approve":{{"number":{number}}}}}"#)),
                turning,
                grants,
                strings,
            );

            assert!(said.done().is_some(), "{said:?}");
            assert!(!invoice.is_file(), "the file did not move on the disk");
        });
    }

    /// **A change whose bracket could not be taken still runs, and says it
    /// cannot be undone** (ADR 0045's third term). A temporary folder is not a
    /// subvolume, so the snapshot is attempted and refused, exactly as on the
    /// booted machine of 2026-10-28 whose home was not one.
    #[test]
    fn a_change_nothing_was_kept_for_runs_and_says_it_cannot_be_undone() {
        on_a_machine("not-kept", |turning, grants, strings, _, invoice| {
            let under = tempfile::tempdir().unwrap();
            let home = tempfile::tempdir().unwrap();
            let goes = crate::the_bracket_this_turn_takes::WhereBracketsGo::of_a_session(
                under.path(),
                1000,
                Some(home.path().as_os_str()),
            )
            .unwrap();
            let mut bracket = crate::the_bracket_this_turn_takes::TheTurnsBracket::none_yet(
                Some(goes),
                SystemTime::UNIX_EPOCH,
                0,
                0,
            );
            let number = a_change_waiting(turning, grants, strings, invoice);

            let said = said_in_a_turn_bracketed(
                &a_message(&format!(r#"{{"approve":{{"number":{number}}}}}"#)),
                turning,
                grants,
                strings,
                &mut bracket,
            );

            assert!(bracket.why_not().is_some(), "the bracket was taken here");
            assert!(said.cannot_be_undone(), "{said:?}");
            assert!(said.done().is_some(), "{said:?}");
            assert!(!invoice.is_file(), "the change did not run");
        });
    }

    /// **A session with no home kept nothing either, and says so** — though it
    /// has no reason to give, which is why the answer is asked of what was
    /// kept and not of what went wrong.
    #[test]
    fn a_change_in_a_session_with_no_home_says_it_cannot_be_undone() {
        on_a_machine("no-home", |turning, grants, strings, _, invoice| {
            let mut bracket = no_bracket();
            let number = a_change_waiting(turning, grants, strings, invoice);

            let said = said_in_a_turn_bracketed(
                &a_message(&format!(r#"{{"approve":{{"number":{number}}}}}"#)),
                turning,
                grants,
                strings,
                &mut bracket,
            );

            assert!(bracket.why_not().is_none());
            assert!(said.cannot_be_undone(), "{said:?}");
            assert!(!invoice.is_file(), "the change did not run");
        });
    }

    /// **Where a place was kept, the person is told plain *done*.** A real
    /// snapshot needs a `btrfs` filesystem and root, which this suite does not
    /// have, so the choice between the two answers is held here by itself.
    #[test]
    fn a_change_a_place_was_kept_for_is_told_plain_done() {
        let done = || alo_protocol::Done::Renamed { now_at: None };
        let kept = the_change_did(done(), true);
        assert_eq!(kept, ToAPerson::did(done()));
        assert!(!kept.cannot_be_undone());

        let not_kept = the_change_did(done(), false);
        assert_eq!(not_kept, ToAPerson::did_and_cannot_be_undone(done()));
    }

    /// **One approval is one execution.** The second answer finds nothing
    /// waiting under that number, which is the same sentence a number nobody
    /// ever proposed gets.
    #[test]
    fn the_same_number_cannot_be_approved_twice() {
        on_a_machine("twice", |turning, grants, strings, _, invoice| {
            let number = a_change_waiting(turning, grants, strings, invoice);
            let approve = a_message(&format!(r#"{{"approve":{{"number":{number}}}}}"#));

            assert!(
                said_in_a_turn(&approve, turning, grants, strings)
                    .done()
                    .is_some()
            );
            let again = said_in_a_turn(&approve, turning, grants, strings);
            assert!(again.refusal().is_some(), "{again:?}");
        });
    }

    /// **No is a whole answer**, and it is written down: nothing runs, and the
    /// number stops waiting.
    #[test]
    fn a_change_the_person_declined_runs_nothing() {
        on_a_machine("declined", |turning, grants, strings, _, invoice| {
            let number = a_change_waiting(turning, grants, strings, invoice);

            let said = said_in_a_turn(
                &a_message(&format!(r#"{{"decline":{{"number":{number}}}}}"#)),
                turning,
                grants,
                strings,
            );

            assert_eq!(said, ToAPerson::Declined);
            assert!(invoice.is_file(), "a declined change ran anyway");
            assert_eq!(turning.waiting_at(noon()).count(), 0);
        });
    }

    /// **What is waiting is the turn's own list**, each change carrying the
    /// sentence the person is being asked about rather than a number alone.
    #[test]
    fn what_is_waiting_comes_back_with_its_sentences() {
        on_a_machine("waiting", |turning, grants, strings, _, invoice| {
            a_change_waiting(turning, grants, strings, invoice);

            let said = said_in_a_turn(&a_message(r#"{"waiting":{}}"#), turning, grants, strings);

            let changes = said.changes().unwrap();
            assert_eq!(changes.len(), 1);
            assert!(
                changes
                    .first()
                    .unwrap()
                    .sentence()
                    .text()
                    .contains("march-final.pdf")
            );
        });
    }

    /// **Nothing is waiting on a machine with no turn**, and it is an answer
    /// rather than a refusal: a shell drawing the person's changes must not
    /// have to tell *no turn* from *nothing outstanding*, because to them they
    /// are one fact.
    #[test]
    fn a_machine_with_no_turn_says_nothing_is_waiting() {
        let mut record = Record::default();
        on_a_machine_with_no_turn("no-turn", &mut record, |machine, grants, strings, _, _| {
            let said = said_with_no_turn(
                &a_message(r#"{"waiting":{}}"#),
                machine,
                grants,
                &NothingIsRemembered,
                strings,
            );
            assert_eq!(said.changes(), Some([].as_slice()));
        });
    }

    /// **Answering when there is no turn is refused**, in the same words a
    /// number nothing is waiting under gets inside one — so a person whose
    /// agent has hung up while they were reading is told what happened rather
    /// than told something about a daemon.
    #[test]
    fn answering_with_no_turn_under_way_is_refused_in_the_ordinary_words() {
        let mut record = Record::default();
        on_a_machine_with_no_turn(
            "no-turn-answer",
            &mut record,
            |machine, grants, strings, _, _| {
                for line in [
                    a_message(r#"{"approve":{"number":7}}"#),
                    a_message(r#"{"decline":{"number":7}}"#),
                ] {
                    let said =
                        said_with_no_turn(&line, machine, grants, &NothingIsRemembered, strings);
                    let refusal = said.refusal().unwrap();
                    assert!(refusal.text().contains('7'), "{refusal:?}");
                    assert!(!refusal.is_a_bug());
                }
            },
        );
    }

    /// **A grant made while the service is running is honoured in the same
    /// session**, without a restart: the person's side says what is granted has
    /// changed, the machine reads its own file, and the folder it was refusing a
    /// moment ago is one it permits.
    #[test]
    fn a_grant_made_now_reaches_a_running_service() {
        let mut record = Record::default();
        on_a_machine_with_no_turn(
            "granted-knock",
            &mut record,
            |machine, grants, strings, folder, invoice| {
                let file = a_file_holding("granted-knock-file", &granting(folder, noon()), noon());
                // The service is serving under an empty list, as one that signed
                // in before the folder was picked would be.
                *grants = Grants::default();
                assert!(!may_reach(grants, invoice));

                let said = said_with_no_turn(
                    &a_message(r#"{"granted":{}}"#),
                    machine,
                    grants,
                    &file,
                    strings,
                );

                assert_eq!(said.holding(), Some(1), "{said:?}");
                assert!(
                    may_reach(grants, invoice),
                    "the grant the person made did not reach the running service"
                );
            },
        );
        assert_eq!(
            record.len(),
            0,
            "reading the grants again is not something that happened to an agent"
        );
    }

    /// **A revocation takes effect on the next question asked.** The file is
    /// what is granted, so a grant that is no longer in it is one that was
    /// revoked — and the answer is the grants saying no rather than the older
    /// list saying yes.
    #[test]
    fn a_revocation_takes_effect_on_the_next_question() {
        let mut record = Record::default();
        on_a_machine_with_no_turn(
            "revoked-knock",
            &mut record,
            |machine, grants, strings, _, invoice| {
                let file = a_file_holding("revoked-knock-file", &Grants::default(), noon());
                assert!(may_reach(grants, invoice), "nothing was granted to revoke");

                let said = said_with_no_turn(
                    &a_message(r#"{"granted":{}}"#),
                    machine,
                    grants,
                    &file,
                    strings,
                );

                assert_eq!(said.holding(), Some(0), "{said:?}");
                assert!(!may_reach(grants, invoice), "a revoked grant came back");
            },
        );
    }

    /// **A grants file that has stopped being believable leaves the grants the
    /// service already had**, says so in the person's own language, and the
    /// refusal is written down. A machine that forgot what was granted because
    /// somebody chmodded a file is a machine that went silent.
    #[test]
    fn an_unbelievable_grants_file_leaves_the_grants_alone_and_is_written_down() {
        use std::os::unix::fs::PermissionsExt as _;

        let mut record = Record::default();
        on_a_machine_with_no_turn(
            "unbelievable-knock",
            &mut record,
            |machine, grants, strings, folder, invoice| {
                let file =
                    a_file_holding("unbelievable-knock-file", &granting(folder, noon()), noon());
                std::fs::set_permissions(file.path(), std::fs::Permissions::from_mode(0o666))
                    .unwrap();

                let said = said_with_no_turn(
                    &a_message(r#"{"granted":{}}"#),
                    machine,
                    grants,
                    &file,
                    strings,
                );

                let refusal = said.refusal().unwrap();
                assert!(!refusal.is_a_bug(), "{refusal:?}");
                assert!(
                    refusal.text().contains("nothing was widened"),
                    "{refusal:?}"
                );
                assert!(
                    may_reach(grants, invoice),
                    "the grants were emptied by a file nobody could believe"
                );
            },
        );
        assert_eq!(record.len(), 1, "the refusal was not written down");
        let only = record.everything().next().unwrap();
        assert!(
            matches!(
                only.happened(),
                alo_record::Happened::GrantsNotReadAgain { .. }
            ),
            "{only:?}"
        );
        assert!(
            only.agent().is_none(),
            "an agent was named for something the person's own side did"
        );
    }

    /// **A person cannot ask for a read**, and the refusal is `alo-protocol`'s:
    /// the two doors are two before anything reaches a turn.
    #[test]
    fn a_person_asking_for_a_read_is_refused_before_the_turn() {
        on_a_machine("wrong-door", |turning, grants, strings, folder, _| {
            let said = said_in_a_turn(
                &a_message(&format!(
                    r#"{{"read":{{"verb":"list_folder","given":[{{"named":"folder","is":"{}"}}]}}}}"#,
                    folder.display()
                )),
                turning,
                grants,
                strings,
            );

            assert!(said.refusal().is_some(), "{said:?}");
        });
    }

    /// **A number nobody proposed is refused**, and it is refused by looking at
    /// what is really waiting rather than by trusting the number.
    #[test]
    fn a_number_nobody_proposed_answers_nothing() {
        on_a_machine("invented", |turning, grants, strings, _, invoice| {
            a_change_waiting(turning, grants, strings, invoice);

            let said = said_in_a_turn(
                &a_message(r#"{"approve":{"number":424242}}"#),
                turning,
                grants,
                strings,
            );

            assert!(said.refusal().is_some(), "{said:?}");
            assert!(invoice.is_file(), "an invented number ran a change");
            assert_eq!(
                turning.waiting_at(noon()).count(),
                1,
                "the real change stopped waiting"
            );
        });
    }
}
