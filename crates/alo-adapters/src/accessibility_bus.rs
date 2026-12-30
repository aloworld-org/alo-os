//! The session's accessibility tree, reached over its own bus.
//!
//! The one file in the fallback that touches the machine. Applications publish
//! their trees on the accessibility bus that at-spi2 runs beside the person's
//! session — the tree Orca reads (ADR 0011: rented, configured, never
//! patched). [`AccessibleSession`] asks it exactly the questions
//! [`AccessibilityTree`] lists, one method call each, and nothing else:
//!
//! - **no position, size or picture is ever asked for** — `Image` is not
//!   called, and of `Component` only `ScrollTo` is, which takes a scroll type
//!   and answers yes or no (`crate::scrolling`, 2026-11-17): nothing here has a
//!   use for where a thing is;
//! - **nothing is subscribed to** — no event is registered with the registry
//!   and no match rule is added, so nothing arrives that was not asked for, and
//!   every call is a plain method call rather than a proxy, which would ask the
//!   bus for signals;
//! - **text is asked only when the walk asks it**, which is never of a password
//!   field (`crate::walking`).
//!
//! It is made for one turn and dropped with it: the connection closes when it
//! does, so nothing stays attached to a person's applications between turns.

use std::time::Duration;

use alo_portals::Sandboxes;
use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

use crate::accessibility_tree::{
    AccessibilityTree, Bounds, Edge, Facts, NodeAt, Running, TreeFault,
};
use crate::whose_connection::application_of;

/// How long an application has to answer one question.
///
/// A tree is read with many small questions, so each is short: an application
/// that takes this long over one is not going to be read in a time a person
/// would wait for.
pub const HOW_LONG: Duration = Duration::from_secs(5);

/// The registry every application's root is listed under.
const REGISTRY: &str = "org.a11y.atspi.Registry";

/// The object an application's tree starts at.
const ROOT: &str = "/org/a11y/atspi/accessible/root";

/// The interface every thing in a tree answers.
const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";

/// The interface a thing with text answers.
const TEXT: &str = "org.a11y.atspi.Text";

/// The interface a thing that can be acted on answers.
const ACTION: &str = "org.a11y.atspi.Action";

/// The interface through which text is put into a thing (ADR 0153).
const EDITABLE_TEXT: &str = "org.a11y.atspi.EditableText";

/// The interface a slider, a progress bar or a meter says its number through.
const VALUE: &str = "org.a11y.atspi.Value";

/// The interface through which a thing is scrolled onto the screen — and the
/// only one of its methods called here, `ScrollTo`.
const COMPONENT: &str = "org.a11y.atspi.Component";
/// The interface through which a list's children are chosen
/// (`accessible.choose_option`, `accessible.select_item`).
const SELECTION: &str = "org.a11y.atspi.Selection";

/// The accessibility tree of one session, for one turn.
#[derive(Debug)]
pub struct AccessibleSession {
    /// The connection to the accessibility bus.
    bus: Connection,
    /// Where each process's sandbox is read.
    sandboxes: Sandboxes,
}

impl AccessibleSession {
    /// The signed-in person's own session's tree.
    ///
    /// # Errors
    /// [`TreeFault::NotThere`] when the session has no accessibility bus.
    pub fn of_this_person() -> Result<Self, TreeFault> {
        let session = Builder::session()
            .map(|builder| builder.method_timeout(HOW_LONG))
            .and_then(Builder::build)
            .map_err(|_| TreeFault::NotThere)?;
        let address = Self::address_on(&session)?;
        Self::at(&address, Sandboxes::of_this_machine())
    }

    /// The accessibility bus the session bus at `session` announces — for a
    /// test with a session of its own.
    ///
    /// # Errors
    /// [`TreeFault::NotThere`] when nothing announces one.
    pub fn announced_on(session: &str) -> Result<String, TreeFault> {
        let session = Builder::address(session)
            .map(|builder| builder.method_timeout(HOW_LONG))
            .and_then(Builder::build)
            .map_err(|_| TreeFault::NotThere)?;
        Self::address_on(&session)
    }

    /// The tree on the accessibility bus at `address`, with sandboxes read
    /// under `sandboxes`.
    ///
    /// # Errors
    /// [`TreeFault::NotThere`] when nothing answers there.
    pub fn at(address: &str, sandboxes: Sandboxes) -> Result<Self, TreeFault> {
        let bus = Builder::address(address)
            .map(|builder| builder.method_timeout(HOW_LONG))
            .and_then(Builder::build)
            .map_err(|_| TreeFault::NotThere)?;
        Ok(Self { bus, sandboxes })
    }

    /// The name this reader holds on the accessibility bus — what a person
    /// auditing the bus sees every question here come from.
    #[must_use]
    pub fn asks_as(&self) -> Option<String> {
        self.bus.unique_name().map(ToString::to_string)
    }

    /// Does this unique accessibility connection belong to the Flatpak
    /// instance the desktop launched? Pass the launcher's ID, never a value
    /// from the agent. This check grants no read or write permission and
    /// cannot establish which document is active.
    #[must_use]
    pub fn is_flatpak_instance(&self, holder: &str, application: &str, instance: &str) -> bool {
        holder.starts_with(':')
            && crate::whose_connection::with_peer(&self.bus, holder, |held| {
                self.sandboxes.matches_instance(held, application, instance)
            }) == Some(true)
    }

    /// The accessibility bus a session bus announces.
    fn address_on(session: &Connection) -> Result<String, TreeFault> {
        session
            .call_method(
                Some("org.a11y.Bus"),
                "/org/a11y/bus",
                Some("org.a11y.Bus"),
                "GetAddress",
                &(),
            )
            .map_err(|_| TreeFault::NotThere)?
            .body()
            .deserialize::<String>()
            .map_err(|_| TreeFault::NotThere)
    }

    /// One method call, answered with `T`.
    fn ask<T, B>(
        &self,
        at: &NodeAt,
        interface: &str,
        method: &str,
        body: &B,
    ) -> Result<T, TreeFault>
    where
        T: for<'d> zbus::export::serde::Deserialize<'d> + zbus::zvariant::Type,
        B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType,
    {
        self.bus
            .call_method(
                Some(at.holder.as_str()),
                at.object.as_str(),
                Some(interface),
                method,
                body,
            )
            .map_err(|why| heard(&why))?
            .body()
            .deserialize::<T>()
            .map_err(|_| TreeFault::Vanished)
    }
}

impl AccessibilityTree for AccessibleSession {
    fn is_flatpak_instance(&self, holder: &str, application: &str, instance: &str) -> bool {
        AccessibleSession::is_flatpak_instance(self, holder, application, instance)
    }

    fn editor_sees_file(
        &self,
        holder: &str,
        instance: &str,
        path: &std::path::Path,
        pinned: &std::fs::File,
    ) -> bool {
        // Keep one process descriptor through both checks. A separate PID
        // lookup could attest a different process from the field's owner.
        holder.starts_with(':')
            && crate::whose_connection::with_peer(&self.bus, holder, |held| {
                self.sandboxes
                    .matches_instance(held, crate::text_editor::APPLICATION, instance)
                    && self.sandboxes.sees_same_file(held, path, pinned)
            }) == Some(true)
    }

    fn applications(&self) -> Result<Vec<Running>, TreeFault> {
        let registry = NodeAt {
            holder: REGISTRY.to_owned(),
            object: ROOT.to_owned(),
        };
        let listed: Vec<(String, OwnedObjectPath)> = self
            .ask(&registry, ACCESSIBLE, "GetChildren", &())
            .map_err(|fault| match fault {
                TreeFault::Vanished => TreeFault::NotThere,
                other => other,
            })?;
        Ok(listed
            .into_iter()
            .map(|(holder, object)| Running {
                is: application_of(&self.bus, &holder, &self.sandboxes),
                at: NodeAt {
                    holder,
                    object: object.to_string(),
                },
            })
            .collect())
    }

    fn facts(&self, at: &NodeAt) -> Result<Facts, TreeFault> {
        let role: u32 = self.ask(at, ACCESSIBLE, "GetRole", &())?;
        let name: OwnedValue = self.ask(
            at,
            "org.freedesktop.DBus.Properties",
            "Get",
            &(ACCESSIBLE, "Name"),
        )?;
        let name = String::try_from(name).unwrap_or_default();
        let states: Vec<u32> = self.ask(at, ACCESSIBLE, "GetState", &())?;
        let interfaces: Vec<String> = self.ask(at, ACCESSIBLE, "GetInterfaces", &())?;
        let count: OwnedValue = self.ask(
            at,
            "org.freedesktop.DBus.Properties",
            "Get",
            &(ACCESSIBLE, "ChildCount"),
        )?;
        let count = child_count(count)?;
        // A list of a hundred thousand rows is not asked for row by row: past
        // what a walk asks about at once, the rest are said to be there and
        // unread. **What it asks about, not what it reads**: most rows of a long
        // list are off the screen and are passed over unread.
        let most = i32::try_from(crate::walking::MOST_ASKED).unwrap_or(i32::MAX);

        let mut children = Vec::new();
        for index in 0..count.min(most) {
            let (holder, object): (String, OwnedObjectPath) =
                match self.ask(at, ACCESSIBLE, "GetChildAtIndex", &(index,)) {
                    Ok(child) => child,
                    Err(TreeFault::Vanished) => continue,
                    Err(fault) => return Err(fault),
                };
            // A tree answers a child it does not have with an empty holder
            // and the null object.
            if holder.is_empty() || object.as_str() == "/org/a11y/atspi/null" {
                continue;
            }
            children.push(NodeAt {
                holder,
                object: object.to_string(),
            });
        }
        let unlisted_children = incomplete(count, children.len());
        Ok(Facts {
            role,
            name,
            states,
            children,
            has_text: interfaces.iter().any(|interface| interface == TEXT),
            unlisted_children,
        })
    }

    fn text(&self, at: &NodeAt) -> Result<String, TreeFault> {
        self.ask(at, TEXT, "GetText", &(0_i32, -1_i32))
    }

    fn actions(&self, at: &NodeAt) -> Result<Vec<String>, TreeFault> {
        let actions: Vec<(String, String, String)> = self.ask(at, ACTION, "GetActions", &())?;
        Ok(actions.into_iter().map(|(name, _, _)| name).collect())
    }

    fn act(&self, at: &NodeAt, action: usize) -> Result<bool, TreeFault> {
        let index = i32::try_from(action).map_err(|_| TreeFault::Vanished)?;
        self.ask(at, ACTION, "DoAction", &(index,))
    }

    fn value(&self, at: &NodeAt) -> Result<Option<f64>, TreeFault> {
        let interfaces: Vec<String> = self.ask(at, ACCESSIBLE, "GetInterfaces", &())?;
        if !offers(&interfaces, VALUE) {
            return Ok(None);
        }
        let value: OwnedValue = self.ask(
            at,
            "org.freedesktop.DBus.Properties",
            "Get",
            &(VALUE, "CurrentValue"),
        )?;
        Ok(f64::try_from(value).ok().filter(|value| value.is_finite()))
    }

    fn range(&self, at: &NodeAt) -> Result<Option<Bounds>, TreeFault> {
        let interfaces: Vec<String> = self.ask(at, ACCESSIBLE, "GetInterfaces", &())?;
        if !offers(&interfaces, VALUE) {
            return Ok(None);
        }
        let read = |property: &str| -> Result<Option<f64>, TreeFault> {
            let value: OwnedValue = self.ask(
                at,
                "org.freedesktop.DBus.Properties",
                "Get",
                &(VALUE, property),
            )?;
            Ok(f64::try_from(value).ok().filter(|value| value.is_finite()))
        };
        Ok(Bounds::said(
            read("MinimumValue")?,
            read("MaximumValue")?,
            read("MinimumIncrement")?,
        ))
    }

    fn set_value(&self, at: &NodeAt, value: f64) -> Result<bool, TreeFault> {
        self.bus
            .call_method(
                Some(at.holder.as_str()),
                at.object.as_str(),
                Some("org.freedesktop.DBus.Properties"),
                "Set",
                &(VALUE, "CurrentValue", zbus::zvariant::Value::from(value)),
            )
            .map(|_| true)
            .or_else(|why| match heard(&why) {
                // **A refusal is an answer**: a value the application will not
                // take is said as one rather than as a thing that vanished.
                TreeFault::Vanished => Ok(false),
                fault => Err(fault),
            })
    }

    fn select_in(&self, list: &NodeAt, at: &NodeAt) -> Result<Option<bool>, TreeFault> {
        let interfaces: Vec<String> = self.ask(list, ACCESSIBLE, "GetInterfaces", &())?;
        if !offers(&interfaces, SELECTION) {
            return Ok(None);
        }
        let index = a_place(self.ask(at, ACCESSIBLE, "GetIndexInParent", &())?)?;
        self.ask(list, SELECTION, "SelectChild", &(index,))
            .map(Some)
    }

    fn takes_text(&self, at: &NodeAt) -> Result<bool, TreeFault> {
        let interfaces: Vec<String> = self.ask(at, ACCESSIBLE, "GetInterfaces", &())?;
        Ok(interfaces
            .iter()
            .any(|interface| interface == EDITABLE_TEXT))
    }

    fn caret(&self, at: &NodeAt) -> Result<Option<usize>, TreeFault> {
        let caret: OwnedValue = self.ask(
            at,
            "org.freedesktop.DBus.Properties",
            "Get",
            &(TEXT, "CaretOffset"),
        )?;
        Ok(i32::try_from(caret)
            .ok()
            .and_then(|caret| usize::try_from(caret).ok()))
    }

    fn insert_text(&self, at: &NodeAt, position: usize, text: &str) -> Result<bool, TreeFault> {
        let position = i32::try_from(position).map_err(|_| TreeFault::Vanished)?;
        let length = i32::try_from(text.chars().count()).map_err(|_| TreeFault::Vanished)?;
        self.ask(at, EDITABLE_TEXT, "InsertText", &(position, text, length))
    }

    fn replace_document(&self, at: &NodeAt, text: &str) -> Result<bool, TreeFault> {
        self.ask(at, EDITABLE_TEXT, "SetTextContents", &(text,))
    }

    fn scroll_to(&self, at: &NodeAt, edge: Edge) -> Result<bool, TreeFault> {
        // `AtspiScrollType`: 2 is the top edge, 3 the bottom edge.
        let scroll_type: u32 = match edge {
            Edge::Top => 2,
            Edge::Bottom => 3,
        };
        self.ask(at, COMPONENT, "ScrollTo", &(scroll_type,))
    }

    fn attributes(&self, at: &NodeAt) -> Result<Vec<(String, String)>, TreeFault> {
        let said: std::collections::HashMap<String, String> =
            self.ask(at, ACCESSIBLE, "GetAttributes", &())?;
        let mut said: Vec<(String, String)> = said.into_iter().collect();
        said.sort_unstable();
        Ok(said)
    }
}

/// What an error from the bus means for one question.
fn heard(why: &zbus::Error) -> TreeFault {
    match why {
        zbus::Error::MethodError(name, _, _) => {
            let name = name.as_str();
            let bus = |suffix: &str| name == format!("org.freedesktop.DBus.Error.{suffix}");
            if bus("NoReply") || bus("Timeout") || bus("TimedOut") {
                TreeFault::DidNotAnswer
            } else {
                TreeFault::Vanished
            }
        }
        zbus::Error::InputOutput(io) if io.kind() == std::io::ErrorKind::TimedOut => {
            TreeFault::DidNotAnswer
        }
        _ => TreeFault::NotThere,
    }
}

/// Whether a thing whose interfaces are `interfaces` offers `interface`,
/// matched exactly.
fn offers(interfaces: &[String], interface: &str) -> bool {
    interfaces.iter().any(|offered| offered == interface)
}

/// A thing's place among its parent's children, as `GetIndexInParent` said
/// it — or, for the `-1` a tree answers about a thing no longer in its list,
/// [`TreeFault::Vanished`].
fn a_place(index: i32) -> Result<i32, TreeFault> {
    if index >= 0 {
        Ok(index)
    } else {
        Err(TreeFault::Vanished)
    }
}

/// A malformed count cannot establish how many children to query.
fn child_count(value: OwnedValue) -> Result<i32, TreeFault> {
    i32::try_from(value).map_err(|_| TreeFault::Vanished)
}

/// A skipped, vanished or null child leaves a gap just like a truncated
/// list. An editor must never infer a unique document from such a walk.
fn incomplete(reported: i32, listed: usize) -> bool {
    usize::try_from(reported) != Ok(listed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_count_requires_the_declared_wire_type() {
        assert_eq!(child_count(OwnedValue::from(1_i32)), Ok(1));
        assert_eq!(
            child_count(OwnedValue::from(true)),
            Err(TreeFault::Vanished)
        );
    }

    #[test]
    fn only_a_complete_child_list_can_identify_a_document() {
        assert!(!incomplete(0, 0));
        assert!(!incomplete(2, 2));
        assert!(incomplete(-1, 0));
        assert!(incomplete(2, 1));
        assert!(incomplete(1, 2));
    }

    /// **A number is asked only of a thing that offers one**, matched by the
    /// interface's whole name — a slider says `Value`, a button does not.
    #[test]
    fn an_interface_is_offered_only_when_it_is_named_exactly() {
        let slider = vec![ACCESSIBLE.to_owned(), VALUE.to_owned()];
        let button = vec![ACCESSIBLE.to_owned(), ACTION.to_owned()];
        assert!(offers(&slider, VALUE));
        assert!(!offers(&button, VALUE));
        assert!(!offers(&[format!("{VALUE}2")], VALUE));
        assert!(!offers(&[], VALUE));
    }

    /// **A place is a place from the first child on**; the `-1` of a thing
    /// that left its list is a thing that vanished, and nothing is chosen.
    #[test]
    fn a_place_is_from_the_first_child_and_minus_one_has_vanished() {
        assert_eq!(a_place(0), Ok(0));
        assert_eq!(a_place(3), Ok(3));
        assert_eq!(a_place(-1), Err(TreeFault::Vanished));
    }
}
