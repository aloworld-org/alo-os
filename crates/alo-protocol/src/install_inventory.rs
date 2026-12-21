//! Opt-in agent install proposals. A format-1 reader refuses the whole
//! request before dispatch. A missing reply never permits replay.

use crate::told::Told;
use crate::what_the_agent_says_back::InventoryObservation;
use crate::{Argument, Done, FromAnAgent, LONGEST, LONGEST_ANSWER, ToAnAgent};
use serde::{Deserialize, Serialize};

/// Wire version reserved for explicit inventory requests.
const VERSION: u32 = 2;
/// Only this capability can use this request.
const INSTALL: &str = "install_application";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// An install proposal on the agent socket.
struct Request {
    /// Envelope version.
    format: u32,
    /// Original arguments in order.
    install_with_inventory: Vec<Argument>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// One result and the check from the same attempt.
struct Reply {
    /// Envelope version.
    format: u32,
    /// Existing result including any refusal.
    tells: Told,
    /// Require explicit null for an unobserved proposal.
    #[serde(deserialize_with = "Option::deserialize")]
    inventory: Option<InventoryObservation>,
}

/// Reject positional envelopes, oversized lines and embedded line breaks.
fn object(line: &str, limit: usize) -> bool {
    line.len() <= limit
        && line.trim_start().starts_with('{')
        && !line.trim_end_matches(['\r', '\n']).contains(['\r', '\n'])
}

/// Opt in only for an install proposal. Preserve the exact arguments for
/// normal validation and grant checks.
#[must_use]
pub fn request(proposal: &FromAnAgent) -> Option<String> {
    let FromAnAgent::Propose { verb, given } = proposal else {
        return None;
    };
    if verb != INSTALL {
        return None;
    }
    serde_json::to_string(&Request {
        format: VERSION,
        install_with_inventory: given.clone(),
    })
    .ok()
    .filter(|line| line.len() <= LONGEST)
}

/// Recover a proposal, never a grant or an observation.
#[must_use]
pub fn read_request(line: &str) -> Option<FromAnAgent> {
    if !object(line, LONGEST) {
        return None;
    }
    let request: Request = serde_json::from_str(line).ok()?;
    (request.format == VERSION).then_some(FromAnAgent::Propose {
        verb: INSTALL.to_owned(),
        given: request.install_with_inventory,
    })
}

/// Only a verified automatic install may unlock dependent work.
fn consistent(tells: &Told, inventory: Option<InventoryObservation>) -> bool {
    use InventoryObservation::{Missing, Present, Unknown};
    matches!(
        (tells, inventory),
        (
            Told::DoneWithoutAsking {
                did: Done::Installed { .. },
                ..
            },
            Some(Present)
        ) | (Told::Refused(_), None | Some(Missing | Unknown))
            | (Told::Proposed(_), None)
    )
}

/// Pair a daemon reply with its independent inventory check. Pending
/// approvals and refusals before completion have no observation.
#[must_use]
pub fn reply(answer: ToAnAgent, inventory: Option<InventoryObservation>) -> Option<String> {
    let tells = Told::from(answer);
    if !consistent(&tells, inventory) {
        return None;
    }
    serde_json::to_string(&Reply {
        format: VERSION,
        tells,
        inventory,
    })
    .ok()
    .filter(|line| line.len() <= LONGEST_ANSWER)
}

/// Reject contradictory evidence. Keep the refusal even if the installer
/// exited successfully so a dependent step cannot use an unverified app.
#[must_use]
pub fn read_reply(line: &str) -> Option<(ToAnAgent, Option<InventoryObservation>)> {
    if !object(line, LONGEST_ANSWER) {
        return None;
    }
    let Reply {
        format,
        tells,
        inventory,
    } = serde_json::from_str(line).ok()?;
    if format != VERSION || !consistent(&tells, inventory) {
        return None;
    }
    let answer = match tells {
        Told::DoneWithoutAsking { did, said } => ToAnAgent::DoneWithoutAsking { did, said },
        Told::Proposed(standing) => ToAnAgent::Proposed(standing),
        Told::Refused(why) => ToAnAgent::Refused(why),
        _ => return None,
    };
    Some((answer, inventory))
}

/// Optional evidence on the person's approval socket.
pub mod approval;
