//! **The loop**: a person's words, a model asked what to do, and the machine
//! doing it — until a change waits for the person, or the words are the answer.
//!
//! Everything this calls was already built and tested. What was missing was
//! this: `alo-agentd` answers an agent, `alo_turn::Turning` decides every step
//! correctly, `alo-instructing` writes what a model is shown, `alo-protocol`
//! carries both halves, and **nothing was the agent**. A person could type a
//! request and a window opened with nothing behind it.
//!
//! # One round
//!
//! 1. Show the model the turn so far — the instructions a turn shows, the verbs
//!    this machine really has, the request, and every step already taken.
//! 2. Ask for its next request, held to the envelope (ADR 0032).
//! 3. Read the answer as a line of the protocol.
//! 4. A **read** goes to the machine, and what came back becomes a step. Round
//!    again.
//! 5. A **propose** goes to the machine and the loop **ends**: a change waits
//!    for a person. The turn itself is held open until they answer, by
//!    `crate::holding_the_turn`, because the change lives in it. **Unless the
//!    person chose full access** (ADR 0149): then the machine carries it out at
//!    once and answers `done-without-asking`, which is a step like a read, and
//!    the loop goes round again.
//! 6. A **run** — one command, where no verb fits (ADR 0149) — goes to the
//!    machine, which decides it by the person's level for running code. One
//!    that ran, or was refused, becomes a step: round again. One waiting for the
//!    person's OK **ends** the loop exactly as a proposal does, because it is a
//!    change waiting under the same numbers.
//! 7. A model that answered in words rather than asking for anything has
//!    finished the request — **unless the words talk about the verbs**, which
//!    the person never sees: that is told back to the model as a step
//!    (`alo_instructing::speaks_of_the_verbs`, ADR 0149).
//!
//! # Why a refusal is a step and not an end, whichever door it came from
//!
//! A refusal — a folder nobody granted, a file that is not there — is told back
//! to the model, and it may ask for something else. That is how a person works,
//! and the alternative is a turn that gives up on its first wrong guess.
//!
//! **This now holds for a refused proposal as well as a refused read**, and it
//! used not to. While a refused proposal could only mean *the grants said no*,
//! ending the turn was right. Since
//! `alo_turn::the_sentence_is_about_something` it can also mean *there is
//! nothing at that path*, which is precisely what a model that guessed a
//! filename has to be told — and measured on 2026-10-13, ending there meant the
//! one refusal that could teach it was the one it never saw.
//!
//! It is bounded by [`HowFar`] and by nothing else, which is deliberate: a
//! model that asks for the same forbidden folder eight times is eight correct
//! refusals in the record and a turn that ends saying it got nowhere. Counting
//! *kinds* of refusal here would be this crate second-guessing the capability
//! model, which has one opinion about each request and does not need another.
//!
//! # What this crate cannot do, by construction
//!
//! It cannot approve anything. [`TheDoor`] is typed to the agent's half of the
//! protocol, and the approval lives on the person's door, in another process
//! (`docs/contracts/daemon-protocol.md`). It also cannot ask a model anything
//! except through the machine: there is no provider client here, so **which
//! model answers and whether anything leaves is the daemon's to decide from the
//! person's settings**, and law 1's indicator is lit by it rather than by us.

use alo_capability::Verbs;
use alo_instructing::{
    AStep, ATurnInProgress, Instructions, NOT_FOR_THE_PERSON, TheConversationSoFar,
    TheWindowOffered, WhatItMayReach, shown_in_progress, speaks_of_the_verbs,
};
use alo_protocol::{Answered, FromAnAgent, ToAnAgent};

use crate::how_far::HowFar;
use crate::the_door::{NotAnswered, TheDoor};
use crate::what_happened::WhatHappened;

/// Drive one request to its end.
///
/// `verbs` is the list the machine really has, so the model is told about what
/// exists; this crate reads it and decides nothing from it.
///
/// `instructions` is **taken and not assumed**, because a grade is a statement
/// about a set of them: a caller with no opinion passes
/// `Instructions::SHOWN_TO_A_TURN`, which is the measured one, and a harness
/// comparing two passes each in turn. A loop that chose for itself would be a
/// second place deciding the one thing every grade is about.
pub fn driving(
    request: &str,
    verbs: &Verbs,
    may_reach: &WhatItMayReach,
    door: &mut dyn TheDoor,
    how_far: HowFar,
    instructions: Instructions,
) -> WhatHappened {
    driving_after(
        &TheConversationSoFar::nothing(),
        request,
        verbs,
        may_reach,
        door,
        how_far,
        instructions,
    )
}

/// **Drive a request until it ends or the person stops it**: [`driving_after`],
/// asking `stopped` before every request it makes
/// ([ADR 0139](../../../docs/decisions/0139-stop-reaches-alo-and-cancels-what-it-sent.md)).
///
/// Once the person has stopped, nothing more is asked of the machine, and the
/// turn ends as [`WhatHappened::ItWasStopped`] with what it had done — **even
/// after a proposal**: a change waiting when Stop arrives is not held for an
/// answer, so it lapses with the turn and is never answered by the Stop.
#[expect(
    clippy::too_many_arguments,
    reason = "driving_about's eight, and the one way to stop them; a struct would be a second \
              name for the same call"
)]
pub fn driving_until_stopped(
    earlier: &TheConversationSoFar,
    window: Option<&TheWindowOffered>,
    request: &str,
    verbs: &Verbs,
    may_reach: &WhatItMayReach,
    door: &mut dyn TheDoor,
    how_far: HowFar,
    instructions: Instructions,
    stopped: &dyn Fn() -> bool,
) -> WhatHappened {
    driving_on(
        earlier,
        window,
        request,
        verbs,
        may_reach,
        door,
        how_far,
        instructions,
        stopped,
        Vec::new(),
    )
}

/// **Drive a turn on after the person answered a change in it**:
/// [`driving_until_stopped`], beginning from the steps already taken — the
/// last of them the change and what the person's answer did
/// (`docs/contracts/asking-socket.md`, *The turn goes on after an answer*).
///
/// **The bound begins again**, because each answer is the person's own act:
/// a turn that goes round again after one has been told something only they
/// could tell it. **Nothing here can approve**: the answer arrives as a step
/// the model is shown, and the door is still the agent's half.
#[expect(
    clippy::too_many_arguments,
    reason = "driving_until_stopped's nine, and the steps it begins from; a struct would be a \
              second name for the same call"
)]
pub fn driving_on(
    earlier: &TheConversationSoFar,
    window: Option<&TheWindowOffered>,
    request: &str,
    verbs: &Verbs,
    may_reach: &WhatItMayReach,
    door: &mut dyn TheDoor,
    how_far: HowFar,
    instructions: Instructions,
    stopped: &dyn Fn() -> bool,
    after: Vec<AStep>,
) -> WhatHappened {
    let mut watched = Watched { door, stopped };
    let happened = driving_from(
        earlier,
        window,
        request,
        verbs,
        may_reach,
        &mut watched,
        how_far,
        instructions,
        after,
    );
    if stopped() {
        return WhatHappened::ItWasStopped {
            after: happened.after().to_vec(),
        };
    }
    happened
}

/// A door that asks whether the person stopped before every request it
/// carries.
struct Watched<'a> {
    /// The door the requests go through.
    door: &'a mut dyn TheDoor,
    /// Whether the person has stopped the turn.
    stopped: &'a dyn Fn() -> bool,
}

impl TheDoor for Watched<'_> {
    fn asking(&mut self, request: &FromAnAgent) -> Result<ToAnAgent, NotAnswered> {
        if (self.stopped)() {
            return Err(NotAnswered::NotReached {
                why: "the person stopped this turn, so nothing more was asked".to_owned(),
            });
        }
        self.door.asking(request)
    }
}

/// **Drive a follow-up to its end**: [`driving`], with the conversation the
/// person had in that task window shown to the model before the request
/// ([ADR 0138](../../../docs/decisions/0138-a-follow-up-is-sent-with-the-conversation-so-far.md)).
///
/// The earlier conversation reaches the model **inside the question this turn
/// asks**, and by no other road — so it leaves the machine only where a
/// question does, through the daemon, under the indicator and into the record.
/// This loop has no second way out.
pub fn driving_after(
    earlier: &TheConversationSoFar,
    request: &str,
    verbs: &Verbs,
    may_reach: &WhatItMayReach,
    door: &mut dyn TheDoor,
    how_far: HowFar,
    instructions: Instructions,
) -> WhatHappened {
    driving_about(
        earlier,
        None,
        request,
        verbs,
        may_reach,
        door,
        how_far,
        instructions,
    )
}

/// **Drive a request about a window the person offered**: [`driving_after`],
/// with that window told to the model on every round
/// (`alo_instructing::TheWindowOffered`).
///
/// **Offering a window allows nothing.** It reaches the model inside the
/// question, as the earlier conversation does; every verb the model then asks
/// for is decided by the machine exactly as it would be without it.
#[expect(
    clippy::too_many_arguments,
    reason = "driving_after's seven and the window; a struct would be a second name for the same \
              call"
)]
pub fn driving_about(
    earlier: &TheConversationSoFar,
    window: Option<&TheWindowOffered>,
    request: &str,
    verbs: &Verbs,
    may_reach: &WhatItMayReach,
    door: &mut dyn TheDoor,
    how_far: HowFar,
    instructions: Instructions,
) -> WhatHappened {
    driving_from(
        earlier,
        window,
        request,
        verbs,
        may_reach,
        door,
        how_far,
        instructions,
        Vec::new(),
    )
}

/// [`driving_about`], beginning from steps already taken.
#[expect(
    clippy::too_many_arguments,
    reason = "driving_about's eight and the steps it begins from"
)]
fn driving_from(
    earlier: &TheConversationSoFar,
    window: Option<&TheWindowOffered>,
    request: &str,
    verbs: &Verbs,
    may_reach: &WhatItMayReach,
    door: &mut dyn TheDoor,
    how_far: HowFar,
    instructions: Instructions,
    mut steps: Vec<AStep>,
) -> WhatHappened {
    if steps.is_empty()
        && let Some(id) = single_install_target(earlier, window, request, verbs)
    {
        return install_once(request, id, door);
    }
    if steps.is_empty()
        && let Some(path) = single_file_target(earlier, window, request, verbs)
    {
        return one_action(
            crate::explicit_file::question(request),
            |text| crate::explicit_file::proposal(path, text),
            "I could not confirm the requested file and editor. No file was requested.",
            door,
        );
    }
    let expenses = match crate::expenses::Expenses::requested(request, window, verbs) {
        Ok(task) => task,
        Err(why) => {
            return WhatHappened::ItWasRefused {
                said: why.into(),
                after: steps,
            };
        }
    };
    let toggle = window.and_then(|w| crate::toggle::Toggle::requested(w, request, verbs));
    let draft = window.and_then(|w| crate::draft::Draft::requested(w, request, verbs));
    let calculation = match crate::calculator::Calculation::contextual(earlier, request) {
        Ok(Some(plan)) => {
            if !window.is_some_and(|w| w.application() == "galculator" && w.title() == "galculator")
            {
                return WhatHappened::ItWasAnsweredInWords {
                    said: plan.equation(),
                    after: steps,
                };
            }
            if verbs
                .of(alo_instructing::working_in_an_application::READ_WINDOW)
                .is_none()
                || verbs
                    .of(alo_instructing::working_in_an_application::ACTIVATE_CONTROL)
                    .is_none()
            {
                return WhatHappened::ItWasRefused {
                    said: "The calculator controls are unavailable.".into(),
                    after: steps,
                };
            }
            Some(plan)
        }
        Ok(None) => {
            window.and_then(|w| crate::calculator::Calculation::requested(w, request, verbs))
        }
        Err(why) => {
            return WhatHappened::ItWasRefused {
                said: why.into(),
                after: steps,
            };
        }
    };
    let description = crate::explicit_launch::description_subject(request);
    let launch = if earlier.is_empty() && window.is_none() && verbs.of("open_application").is_some()
    {
        match crate::explicit_launch::target(description.as_deref().unwrap_or(request), may_reach) {
            Ok(id) => id,
            Err(()) => {
                return WhatHappened::ItWasRefused {
                    said: "More than one installed application matches. Which one should I open?"
                        .into(),
                    after: steps,
                };
            }
        }
    } else {
        None
    };
    let literal = if earlier.is_empty() && window.is_none() {
        crate::explicit_file::LiteralEdit::requested(request, may_reach)
    } else {
        None
    };
    let inspection = if earlier.is_empty() && window.is_none() {
        crate::explicit_file::Inspection::requested(request, may_reach)
    } else {
        None
    };
    // An explicit open names the application to send to the daemon. Only
    // the daemon may resolve a file manager to the person's chosen viewer.
    let plain_open = match (earlier.is_empty(), window, &literal, &inspection) {
        (true, None, None, None) => crate::explicit_file::home_document(request, may_reach),
        _ => None,
    };
    // A bare launch already resolved to exactly one installed ID. No file
    // access is requested, so omit folder instructions and unrelated apps
    // from both the proposal and the follow-up. Do not change actual grants.
    let launch_only = launch.filter(|_| description.is_none());
    let no_inventory = WhatItMayReach::not_said();
    let prompt_reach = if launch_only.is_some() {
        &no_inventory
    } else {
        may_reach
    };
    let mut premature_read = false;
    for _ in 0..how_far.rounds() {
        if plain_open.is_some()
            && let Some(said) = crate::explicit_file::dolphin_handoff(request, may_reach, &steps)
        {
            return WhatHappened::ItWasAnsweredInWords { said, after: steps };
        }
        if let Some(plan) = &inspection {
            use crate::explicit_file::Finish;
            match plan.progress(&steps) {
                Ok(None) => {}
                Ok(Some(finish)) => {
                    let question = match finish {
                        Finish::Local(question) => question,
                        Finish::Html { path, title } => {
                            let file = FromAnAgent::Read {
                                verb: "read_file".into(),
                                given: vec![alo_protocol::Argument::of(
                                    "file",
                                    alo_capability::Given::text(path),
                                )],
                            };
                            let answer = match door.asking(&file) {
                                Ok(answer) => answer,
                                Err(why) => return could_not_be_asked(why, steps),
                            };
                            steps.push(AStep::of(
                                &file.written().unwrap_or_default(),
                                &as_a_step(&answer),
                            ));
                            let question = match answer {
                                ToAnAgent::Did(alo_protocol::Done::Read { text }) => {
                                    crate::explicit_file::html_question(&title, &text)
                                }
                                _ => None,
                            };
                            let Some(question) = question else {
                                return WhatHappened::ItWasRefused {
                                    said: "I couldn't verify the heading from the requested HTML file.".into(),
                                    after: steps,
                                };
                            };
                            question
                        }
                        Finish::Words(said) => {
                            return WhatHappened::ItWasAnsweredInWords { said, after: steps };
                        }
                    };
                    // This is a terminal response. Never route its text back to the action loop.
                    let ask = FromAnAgent::Ask {
                        question,
                        answered: Answered::LocalWords,
                    };
                    return match door.asking(&ask) {
                        Ok(ToAnAgent::Answered { text, .. })
                            if !text.trim().is_empty()
                                && !text.trim_start().starts_with(['{', '[', '`'])
                                && !speaks_of_the_verbs(&text, request, verbs) =>
                        {
                            WhatHappened::ItWasAnsweredInWords {
                                said: text,
                                after: steps,
                            }
                        }
                        Err(why) => could_not_be_asked(why, steps),
                        _ => WhatHappened::ItWasRefused {
                            said: "I couldn't confirm an answer from the window.".into(),
                            after: steps,
                        },
                    };
                }
                Err(()) => {
                    return WhatHappened::ItWasRefused {
                        said: "I couldn't confirm the file opening and window read.".into(),
                        after: steps,
                    };
                }
            }
        }
        if let Some(id) = launch
            && !steps.is_empty()
            && !crate::explicit_launch::confirmed(id, &steps)
        {
            return WhatHappened::ItWasRefused {
                said: "I couldn't confirm the launch request.".into(),
                after: steps,
            };
        }
        if let (Some(target), Some(last)) = (window, steps.last())
            && let Some(read) = crate::window_controls::refresh(target, last)
        {
            match door.asking(&read) {
                Ok(reply) if crate::window_controls::for_target(target, &reply) => {
                    steps.push(AStep::of(
                        &read.written().unwrap_or_default(),
                        &as_a_step(&reply),
                    ));
                }
                Ok(ToAnAgent::Refused(why)) => {
                    return WhatHappened::ItWasRefused {
                        said: why.text().to_owned(),
                        after: steps,
                    };
                }
                Ok(_) => return WhatHappened::TheMachineCouldNotBeAsked {
                    why: "the result of a control press could not be checked in the offered window"
                        .into(),
                    after: steps,
                },
                Err(why) => return could_not_be_asked(why, steps),
            }
        }
        let continued = literal.as_ref().filter(|_| !steps.is_empty());
        let said = if let Some(task) = &expenses {
            match task.next(&steps) {
                Ok(Some(call)) => call.written().unwrap_or_default(),
                Ok(None) => {
                    return WhatHappened::ItWasAnsweredInWords {
                        said: "Expense summary saved and verified on disk.".into(),
                        after: steps,
                    };
                }
                Err(why) => {
                    return WhatHappened::ItWasRefused {
                        said: why.into(),
                        after: steps,
                    };
                }
            }
        } else if let Some(toggle) = &toggle {
            match toggle.next(&steps) {
                Ok(Some(call)) => call.written().unwrap_or_default(),
                Ok(None) => {
                    return WhatHappened::ItWasAnsweredInWords {
                        said: toggle.confirmed(),
                        after: steps,
                    };
                }
                Err(why) => {
                    return WhatHappened::ItWasRefused {
                        said: why.into(),
                        after: steps,
                    };
                }
            }
        } else if let Some(draft) = &draft {
            match draft.next(&steps, door) {
                Ok(Some(call)) => call.written().unwrap_or_default(),
                Ok(None) => {
                    return WhatHappened::ItWasAnsweredInWords {
                        said:
                            "I wrote the draft and verified it in the editor. It is still unsaved."
                                .into(),
                        after: steps,
                    };
                }
                Err(said) => return WhatHappened::ItWasRefused { said, after: steps },
            }
        } else if let Some(plan) = &calculation {
            match plan.next(&steps) {
                Ok(Some(call)) => call.written().unwrap_or_default(),
                Ok(None) => {
                    return WhatHappened::ItWasAnsweredInWords {
                        said: plan.equation(),
                        after: steps,
                    };
                }
                Err(why) => {
                    return WhatHappened::TheMachineCouldNotBeAsked {
                        why: why.into(),
                        after: steps,
                    };
                }
            }
        } else if let Some(edit) = continued {
            match edit.next(&steps) {
                Ok(Some(line)) => line,
                Ok(None) => {
                    return WhatHappened::ItWasAnsweredInWords {
                        said: "I asked the editor to save. I haven't verified the file on disk."
                            .into(),
                        after: steps,
                    };
                }
                Err(reason) => {
                    return WhatHappened::ItWasRefused {
                        said: reason.into(),
                        after: steps,
                    };
                }
            }
        } else {
            // The validated edit retains the exact text for the separately
            // authorized write. The model need only propose opening the file.
            // For a validated open-then-inspect request, ask for the opening
            // alone first. Restore the whole question after its receipt.
            let model_request = match (&literal, &inspection, steps.as_slice()) {
                (Some(edit), _, _) => edit.opening_request,
                (_, Some(_), []) => request
                    .split_once(", then ")
                    .map_or(request, |(open, _)| open),
                _ => request,
            };
            let mut shown = shown_in_progress(
                instructions,
                verbs,
                ATurnInProgress::of(model_request, &steps, prompt_reach)
                    .after(earlier)
                    .about(window),
            );
            if steps.is_empty() && earlier.is_empty() && window.is_none() {
                crate::explicit_file::hint(&mut shown, request, may_reach, verbs);
                if premature_read {
                    shown.push_str("\nNo window was read. Propose the exact file opening above first. Do not read until the opening is confirmed.\n");
                }
            }
            if let Some(plan) = &inspection {
                match steps.as_slice() {
                    [] => shown.push_str("\nReturn only the exact opening proposal above. Do not inspect the contents yet.\n"),
                    [_] => {
                        shown.push_str("\nThe requested opening was accepted. Read only this application window next. Return exactly this request.\n");
                        shown.push_str(&crate::explicit_launch::observe(plan.app).written().unwrap_or_default());
                    }
                    _ => {}
                }
            }
            if let Some(id) = launch_only {
                if steps.is_empty() {
                    shown.push_str("\nOnly launch the named application. The installed application is identified in the proposal below. No file or folder is needed. Return this exact proposal for the desktop to authorize.\n");
                    shown.push_str(
                        &crate::explicit_launch::proposal(id)
                            .written()
                            .unwrap_or_default(),
                    );
                } else {
                    shown.push_str("\nThe desktop accepted the launch request. Answer in words now. Do not repeat the launch or open a document.\n");
                }
            }
            let asked = FromAnAgent::Ask {
                question: shown,
                answered: Answered::AsTheNextRequest,
            };
            match door.asking(&asked) {
                Ok(ToAnAgent::Answered { text, .. }) => text,
                Ok(ToAnAgent::Refused(why)) => {
                    return WhatHappened::ItWasRefused {
                        said: why.text().to_owned(),
                        after: steps,
                    };
                }
                // We asked a question; an answer about a verb means this machine
                // answered something we did not ask. Its own fault, in English.
                Ok(
                    ToAnAgent::Did(_)
                    | ToAnAgent::DoneWithoutAsking { .. }
                    | ToAnAgent::Proposed(_),
                ) => {
                    return WhatHappened::TheMachineCouldNotBeAsked {
                        why: "a question was answered with what a verb did".to_owned(),
                        after: steps,
                    };
                }
                Err(not_answered) => return could_not_be_asked(not_answered, steps),
            }
        };

        let said = if let Some(id) = launch {
            let expected = if steps.is_empty() {
                crate::explicit_launch::proposal(id)
            } else if description.is_none() && alo_instructing::the_answer_in(&said).is_some() {
                return WhatHappened::ItWasAnsweredInWords {
                    said: "I asked the desktop to open the application.".into(),
                    after: steps,
                };
            } else if steps.len() == 1 {
                crate::explicit_launch::observe(id)
            } else {
                return WhatHappened::ItWasRefused {
                    said: "I requested the launch but couldn't confirm the window.".into(),
                    after: steps,
                };
            };
            if FromAnAgent::read(&said).ok().as_ref() != Some(&expected) {
                return WhatHappened::ItWasRefused {
                    said: "The proposed action did not match the application you asked to open."
                        .into(),
                    after: steps,
                };
            }
            expected.written().unwrap_or_default()
        } else if let Some(plan) = &inspection {
            let call = FromAnAgent::read(&said).ok();
            let read = crate::explicit_launch::observe(plan.app);
            if steps.is_empty() && !premature_read && call.as_ref() == Some(&read) {
                // Spend one ordinary round correcting the order locally.
                // No daemon action, invented receipt or replacement proposal.
                premature_read = true;
                continue;
            }
            match steps.as_slice() {
                [] if call.as_ref() == Some(&plan.open) => plan.open.written().unwrap_or_default(),
                [_] if call.as_ref() == Some(&read) => read.written().unwrap_or_default(),
                [_, _] if call.is_none() => said,
                _ => {
                    return WhatHappened::ItWasRefused {
                        said: "I couldn't match the requested file and window.".into(),
                        after: steps,
                    };
                }
            }
        } else if let Some(edit) = literal.as_ref().filter(|_| steps.is_empty()) {
            let Ok(call) = FromAnAgent::read(&said) else {
                return WhatHappened::ItWasRefused {
                    said: "I couldn't read the editor proposal.".into(),
                    after: steps,
                };
            };
            if !edit.openings().any(|open| *open == call) {
                return WhatHappened::ItWasRefused {
                    said: "I couldn't match the requested editor file.".into(),
                    after: steps,
                };
            }
            call.written().unwrap_or_default()
        } else {
            said
        };

        // **An answer to the person ends the turn**, in the shape a held reply
        // can take (ADR 0133). Read before the protocol, because it is not a
        // line of it: it is said to the person, never sent to the machine.
        //
        // **Unless it talks about the verbs**, which the person never sees
        // (ADR 0149): then it is told back to the model as a step, like a
        // line that tried to be a request, and the turn goes on.
        if let Some(answer) = alo_instructing::the_answer_in(&said) {
            if speaks_of_the_verbs(&answer, request, verbs) {
                steps.push(AStep::of(&said, NOT_FOR_THE_PERSON));
                continue;
            }
            return WhatHappened::ItWasAnsweredInWords {
                said: answer,
                after: steps,
            };
        }

        // What the model wrote, as it wrote it. The model is shown this back
        // rather than a re-rendering of it — `alo_instructing::AStep` says why.
        let next = match FromAnAgent::read(&said) {
            Ok(next) => next,
            // Not a line of the protocol, and there are two of those.
            //
            // **Words** — *it is in /home/anna/Invoices* — are the whole answer
            // to a request that needed no change, and the turn is finished.
            //
            // **A request that tried and failed** is a different thing, and
            // ending the turn on it throws away a correctable mistake.
            // Measured on 2026-10-13: `gpt-4o-mini` wrote
            // `{"asks":{"find_in_folder":{"verb":"find_in_folder",…}}}` — the
            // verb's name where the door belongs — and the turn ended as though
            // the model had answered in prose. It had not; it had made a shape
            // error it could have been told about.
            //
            // Told apart by whether it looks like JSON at all, which is the
            // only distinction available here and is not a judgement about
            // content. What the model is shown is the protocol's own `Debug` of
            // its own complaint, because `alo_protocol::NotUnderstood` has no
            // `Display` on purpose and this loop may not reword it.
            Err(why) if said.trim_start().starts_with('{') => {
                steps.push(AStep::of(&said, &format!("not a request: {why:?}")));
                continue;
            }
            Err(_) if speaks_of_the_verbs(&said, request, verbs) => {
                steps.push(AStep::of(&said, NOT_FOR_THE_PERSON));
                continue;
            }
            Err(_) => {
                return WhatHappened::ItWasAnsweredInWords { said, after: steps };
            }
        };

        // Words may still finish the turn. No other action or second opening
        // belongs to this request, including after an approval or refusal.
        if let Some(expected) = &plain_open
            && (!steps.is_empty() || &next != expected)
        {
            return WhatHappened::ItWasRefused {
                said: "I couldn't confirm a single opening for that file and application.".into(),
                after: steps,
            };
        }
        // The typed proposal above has already matched the exact path and
        // application. Record the same wire spelling that the daemon sees,
        // so model whitespace cannot defeat the receipt check on resume.
        let said = if plain_open.is_some() {
            next.written().unwrap_or(said)
        } else {
            said
        };
        if let Some(target) = window
            && let Err(reason) = crate::window_controls::check(target, &next, &steps)
        {
            if expenses.is_some() || calculation.is_some() || toggle.is_some() {
                return WhatHappened::TheMachineCouldNotBeAsked {
                    why: reason.into(),
                    after: steps,
                };
            }
            steps.push(AStep::of(&said, reason));
            continue;
        }
        match next {
            FromAnAgent::Read { .. } => match door.asking(&next) {
                Ok(answer) => {
                    // A refusal is a step and the turn goes on, whichever door
                    // it came from — this module's header is the argument, and
                    // the bound is what ends it.
                    steps.push(AStep::of(&said, &as_a_step(&answer)));
                    if let Some(id) = launch.filter(|_| description.is_some()) {
                        return match crate::explicit_launch::describe(id, &answer) {
                            Some(said) => WhatHappened::ItWasAnsweredInWords { said, after: steps },
                            None => WhatHappened::ItWasRefused {
                                said: "I couldn't confirm what the application's window shows."
                                    .into(),
                                after: steps,
                            },
                        };
                    }
                }
                Err(not_answered) => return could_not_be_asked(not_answered, steps),
            },
            FromAnAgent::Propose { .. } => {
                let answer = door.asking(&next);
                // **A call for an application refused pauses the drive**, where
                // the person's shell can ask them to let alo use it (the
                // owner's decision of 2026-11-16). Any refusal of a verb that
                // takes an application: why it was refused is the daemon's to
                // say, and the agent is never told.
                if how_far.pauses_for_an_application()
                    && let Ok(ToAnAgent::Refused(why)) = &answer
                    && it_takes_an_application(&next, verbs)
                {
                    return WhatHappened::AnApplicationWasRefused {
                        proposed: said,
                        again: next,
                        refusal: ToAnAgent::Refused(why.clone())
                            .written()
                            .unwrap_or_default(),
                        after: steps,
                    };
                }
                match a_proposal_answered(&said, answer, steps) {
                    Ok(more) => steps = more,
                    Err(happened) => return *happened,
                }
            }
            // **One command, where no verb fits** (ADR 0149). The daemon reads
            // the person's level and answers one of three ways, and this loop
            // decides nothing from the command itself.
            FromAnAgent::Run { .. } => match door.asking(&next) {
                // At *ask me each time* it waits for the person, under the same
                // numbers a change waits under — so the turn ends as it does
                // for a proposal, and is held open for the answer.
                Ok(ToAnAgent::Proposed(standing)) => {
                    return WhatHappened::AChangeIsWaiting {
                        number: standing.number(),
                        sentence: standing.sentence().text().to_owned(),
                        proposed: said.clone(),
                        after: steps,
                        stands_for: standing.lapses_in().map(std::time::Duration::from_secs),
                    };
                }
                // It ran — at full access — or it was refused: either way the
                // model is told, as a step, and the turn goes on. A refusal is
                // a step for this module's header's reason.
                Ok(
                    answer @ (ToAnAgent::Did(_)
                    | ToAnAgent::DoneWithoutAsking { .. }
                    | ToAnAgent::Refused(_)),
                ) => {
                    steps.push(AStep::of(&said, &as_a_step(&answer)));
                }
                Ok(ToAnAgent::Answered { .. }) => {
                    return WhatHappened::TheMachineCouldNotBeAsked {
                        why: "a command was answered as though a model had been asked".to_owned(),
                        after: steps,
                    };
                }
                Err(not_answered) => return could_not_be_asked(not_answered, steps),
            },
            // The model asked for a question to be put to a model, which is
            // what we just did for it. Asking again would be the same round
            // with nothing added, so the turn ends rather than spending the
            // bound on a loop with no step in it.
            FromAnAgent::Ask { .. } if speaks_of_the_verbs(&said, request, verbs) => {
                steps.push(AStep::of(&said, NOT_FOR_THE_PERSON));
            }
            FromAnAgent::Ask { .. } => {
                return WhatHappened::ItWasAnsweredInWords { said, after: steps };
            }
        }
    }

    WhatHappened::ItRanOutOfRounds { after: steps }
}

/// **What a proposal's answer comes to**: the steps to go on with, or how the
/// turn ends. The one reading of a proposal's answer, shared by the loop and
/// by the agent sending a call again once the person let alo use the
/// application it needed — so the second sending is read exactly as the first.
///
/// # Errors
/// The end the answer makes: a change waiting, or the machine answering
/// something a proposal cannot earn.
pub fn a_proposal_answered(
    said: &str,
    answer: Result<ToAnAgent, crate::NotAnswered>,
    mut steps: Vec<AStep>,
) -> Result<Vec<AStep>, Box<WhatHappened>> {
    match answer {
        Ok(ToAnAgent::Proposed(standing)) => {
            return Err(Box::new(WhatHappened::AChangeIsWaiting {
                number: standing.number(),
                sentence: standing.sentence().text().to_owned(),
                proposed: said.to_owned(),
                after: steps,
                stands_for: standing.lapses_in().map(std::time::Duration::from_secs),
            }));
        }
        // **A refused proposal is a step too, for the same reason a
        // refused read is**, and this arm used to end the turn.
        //
        // It was right while a refused proposal could only mean *the
        // grants said no*, which no amount of trying again fixes. Since
        // `alo_turn::the_sentence_is_about_something` it can also mean
        // *there is nothing at that path* — which is exactly what a
        // model that guessed a filename needs to be told, and it has
        // rounds left to use. Measured: `gpt-4o-mini` proposed
        // `March-invoice.pdf` in a folder holding `march.pdf`, and
        // ending here meant the one refusal that could teach it was the
        // one it never saw.
        //
        // **The loop does not tell the two apart**, and will not: which
        // refusals are worth another go is the capability model's
        // opinion and it has exactly one per request. A model that
        // proposes the same forbidden thing until the bound stops it is
        // a short turn and a record full of correct refusals, which is
        // the cheaper mistake.
        Ok(ToAnAgent::Refused(why)) => {
            let line = ToAnAgent::Refused(why).written().unwrap_or_default();
            steps.push(AStep::of(said, &line));
        }
        // **Carried out at once, because the person chose full access**
        // (ADR 0149): a step, as a command that ran at full access is,
        // and the turn goes on. What the person is told about it is in
        // the step, and `WhatHappened::done_without_asking` reads it
        // back for them whichever way the turn ends.
        Ok(answer @ ToAnAgent::DoneWithoutAsking { .. }) => {
            steps.push(AStep::of(said, &as_a_step(&answer)));
        }
        Ok(ToAnAgent::Did(_) | ToAnAgent::Answered { .. }) => {
            return Err(Box::new(WhatHappened::TheMachineCouldNotBeAsked {
                why: "a change was answered as though it had already run".to_owned(),
                after: steps,
            }));
        }
        Err(NotAnswered::InstallUnverified(said)) => {
            return Err(Box::new(WhatHappened::ItWasRefused { said, after: steps }));
        }
        Err(not_answered) => return Err(Box::new(could_not_be_asked(not_answered, steps))),
    }
    Ok(steps)
}

/// Whether `request` calls a verb that takes an application.
fn it_takes_an_application(request: &FromAnAgent, verbs: &Verbs) -> bool {
    let (FromAnAgent::Propose { verb, .. } | FromAnAgent::Read { verb, .. }) = request else {
        return false;
    };
    verbs.of(verb).is_some_and(|declared| {
        declared
            .args()
            .iter()
            .any(|arg| *arg.takes() == alo_capability::Takes::Application)
    })
}

/// One answer, as the line a model is shown.
///
/// What the daemon really said, re-serialised by the protocol's own writer —
/// the one place that decides how a message reads. **Whether it was a refusal
/// is not answered here**, because the loop no longer asks: a refusal is a step
/// either way.
fn as_a_step(answer: &ToAnAgent) -> String {
    answer
        .written()
        .unwrap_or_else(|_| "{\"format\":1,\"tells\":{}}".to_owned())
}

/// The door failed, and how far the turn had got.
fn could_not_be_asked(why: NotAnswered, after: Vec<AStep>) -> WhatHappened {
    WhatHappened::TheMachineCouldNotBeAsked {
        why: why.to_string(),
        after,
    }
}

/// Make one model decision, then one normally authorized install at most.
/// No second inference can invent success or repeat an uncertain effect.
fn install_once(request: &str, id: &str, door: &mut dyn TheDoor) -> WhatHappened {
    one_action(
        crate::explicit_install::question(request),
        |text| crate::explicit_install::proposal(id, text),
        "I could not confirm the requested app and source. No installation was requested.",
        door,
    )
}

/// A fresh, explicit file request has no dependent actions.
#[must_use]
pub fn single_file_target<'a>(
    earlier: &TheConversationSoFar,
    window: Option<&TheWindowOffered>,
    request: &'a str,
    verbs: &Verbs,
) -> Option<&'a str> {
    match (
        window,
        earlier.is_empty(),
        verbs.of("open_file_in_application"),
    ) {
        (None, true, Some(_)) => crate::explicit_file::target(request),
        _ => None,
    }
}

/// Validate the entire model plan before handing it to the daemon once.
fn one_action(
    question: String,
    validate: impl FnOnce(&str) -> Option<FromAnAgent>,
    refusal: &str,
    door: &mut dyn TheDoor,
) -> WhatHappened {
    let proposed = match door.asking(&FromAnAgent::Ask {
        question,
        answered: Answered::InWords,
    }) {
        Ok(ToAnAgent::Answered { text, .. }) => validate(&text),
        Ok(ToAnAgent::Refused(why)) => {
            return WhatHappened::ItWasRefused {
                said: why.text().into(),
                after: vec![],
            };
        }
        Err(why) => return could_not_be_asked(why, vec![]),
        Ok(_) => None,
    };
    let Some(next) = proposed else {
        return WhatHappened::ItWasRefused {
            said: refusal.into(),
            after: vec![],
        };
    };
    let answer = door.asking(&next);
    if let Ok(ToAnAgent::Refused(why)) = &answer {
        return WhatHappened::ItWasRefused {
            said: why.text().into(),
            after: vec![],
        };
    }
    match a_proposal_answered(&next.written().unwrap_or_default(), answer, vec![]) {
        Ok(after) => WhatHappened::ItWasAnsweredInWords {
            said: String::new(),
            after,
        },
        Err(result) => *result,
    }
}

/// A fresh, single-target install can finish at the approval card. This
/// selects a plan only. The daemon decides whether the change may run.
#[must_use]
pub fn single_install_target<'a>(
    earlier: &TheConversationSoFar,
    window: Option<&TheWindowOffered>,
    request: &'a str,
    verbs: &Verbs,
) -> Option<&'a str> {
    match (window, earlier.is_empty(), verbs.of("install_application")) {
        (None, true, Some(_)) => crate::explicit_install::target(request),
        _ => None,
    }
}
