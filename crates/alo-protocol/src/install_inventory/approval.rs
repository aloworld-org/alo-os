//! Approve the numbered proposal once, requesting local install evidence
//! if available. Only the person's door may interpret this envelope.
use super::{InventoryObservation, LONGEST, LONGEST_ANSWER, Told, VERSION, object};
use crate::{Done, ToAPerson};
use serde::{Deserialize, Serialize};

/// No capability, target or outcome can be supplied by the caller.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    /// Opt-in version.
    format: u32,
    /// The number shown on the existing approval card.
    approve_with_inventory: u64,
}

/// A reply is bound to the number even if no inventory was available.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    /// Opt-in version.
    format: u32,
    /// The number redeemed or refused.
    approval: u64,
    /// Preserve refusals and loss of undo.
    tells: Told,
    /// Missing evidence must be explicit.
    #[serde(deserialize_with = "Option::deserialize")]
    inventory: Option<InventoryObservation>,
}

/// Opt in when approving an existing proposal on the person's connection.
#[must_use]
pub fn request(number: u64) -> Option<String> {
    serde_json::to_string(&Request {
        format: VERSION,
        approve_with_inventory: number,
    })
    .ok()
}

/// Translate only this envelope into the ordinary one-shot approval.
#[must_use]
pub fn read_request(line: &str) -> Option<u64> {
    if !object(line, LONGEST) {
        return None;
    }
    let request: Request = serde_json::from_str(line).ok()?;
    (request.format == VERSION).then_some(request.approve_with_inventory)
}

/// Only a local install can supply a positive observation. A remote
/// success or unrelated change may have no local evidence.
fn consistent(tells: &Told, inventory: Option<InventoryObservation>) -> bool {
    use InventoryObservation::{Missing, Present, Unknown};
    matches!(
        (tells, inventory),
        (Told::Did(_) | Told::DidAndCannotBeUndone(_), None)
            | (
                Told::Did(Done::Installed { .. })
                    | Told::DidAndCannotBeUndone(Done::Installed { .. }),
                Some(Present)
            )
            | (Told::Refused(_), None | Some(Missing | Unknown))
    )
}

/// Return the original result and the same attempt's inventory.
#[must_use]
pub fn reply(
    number: u64,
    answer: ToAPerson,
    inventory: Option<InventoryObservation>,
) -> Option<String> {
    let tells = Told::from(answer);
    if !consistent(&tells, inventory) {
        return None;
    }
    serde_json::to_string(&Reply {
        format: VERSION,
        approval: number,
        tells,
        inventory,
    })
    .ok()
    .filter(|line| line.len() <= LONGEST_ANSWER)
}

/// A mismatched or incomplete reply is unresolved. Never resend to recover it.
#[must_use]
pub fn read_reply(number: u64, line: &str) -> Option<(ToAPerson, Option<InventoryObservation>)> {
    if !object(line, LONGEST_ANSWER) {
        return None;
    }
    let Reply {
        format,
        approval,
        tells,
        inventory,
    } = serde_json::from_str(line).ok()?;
    if format != VERSION || approval != number || !consistent(&tells, inventory) {
        return None;
    }
    let answer = match tells {
        Told::Did(done) => ToAPerson::Did(done),
        Told::DidAndCannotBeUndone(done) => ToAPerson::DidAndCannotBeUndone(done),
        Told::Refused(why) => ToAPerson::Refused(why),
        _ => return None,
    };
    Some((answer, inventory))
}
