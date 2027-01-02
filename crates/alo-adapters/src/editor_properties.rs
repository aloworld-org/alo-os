//! Read-only evidence from GNOME Text Editor 50.1's Document Properties.
//! Its panel follows the visible page. Inactive tabs also expose paths, so
//! neither a title nor an arbitrary matching label identifies the page.

use crate::places_for_text::{EDITABLE, FOCUSED, SHOWING, holds, is_one_line};
use crate::walking::{DEEPEST, MOST_ASKED};
use crate::{AccessibilityTree, NodeAt, Role, TreeFault};
use std::collections::BTreeSet;
use std::path::Path;

// AT-SPI roles used by the native properties panel.
/// AT-SPI list role.
const LIST: u32 = 31;
/// AT-SPI list item role.
const ROW: u32 = 32;
/// AT-SPI label role.
const LABEL: u32 = 29;
/// AT-SPI text box role.
const TEXT: u32 = 61;

/// Resolve the focused field from the launch receipt and return it only if
/// the visible page matches the granted path and original descriptor.
/// The caller supplies a live authority, cancellation and deadline check
/// shared by both walks. No content, title or label leaves the adapter.
///
/// This is read-only evidence from an already open properties panel.
/// It cannot authorize input or guarantee focus after this observation.
///
/// # Errors
/// Propagates tree failures, including an ambiguous or lost editor field.
/// A document mismatch returns no field.
pub fn active_pinned_field(
    tree: &dyn AccessibilityTree,
    instance: &str,
    path: &Path,
    pinned: &std::fs::File,
    mut current: impl FnMut() -> bool,
) -> Result<Option<NodeAt>, TreeFault> {
    let field = crate::places_for_text::editor_field_in_instance(tree, instance, &mut current)?;
    let matched = matches_pinned_document(tree, &field, instance, path, pinned, current)?;
    Ok(matched.then_some(field))
}

/// Check the previously selected field, native page and pinned file together.
/// Supply only the launcher's instance ID, the granted path and its original
/// open descriptor. The caller must check live authority, cancellation and
/// the deadline in `current`. Recheck before each tree lookup and
/// after the final field read. An in-flight lookup cannot be interrupted.
///
/// This read-only observation is not a write permit or an atomic operation.
/// The caller still needs separate approval and exclusive access for an edit.
///
/// # Errors
/// Propagates accessibility failures. A mismatch or lost grant returns false.
pub fn matches_pinned_document(
    tree: &dyn AccessibilityTree,
    field: &NodeAt,
    instance: &str,
    path: &Path,
    pinned: &std::fs::File,
    mut current: impl FnMut() -> bool,
) -> Result<bool, TreeFault> {
    let same_file = || tree.editor_sees_file(&field.holder, instance, path, pinned);
    if !current() || !same_file() || !current() || !scan_panel(tree, field, path, &mut current)? {
        return Ok(false);
    }
    if !current() || !same_file() || !current() {
        return Ok(false);
    }
    let last = tree.facts(field)?;
    Ok(current()
        && last.role == TEXT
        && !is_one_line(last.role, &last.states)
        && holds(&last.states, SHOWING)
        && holds(&last.states, EDITABLE)
        && holds(&last.states, FOCUSED))
}

/// Check the exact granted path against the open English properties panel
/// and the previously identified editor field. Never open the panel, read
/// the text buffer, or return any labels. This snapshot is not atomic and
/// cannot authorize a write. Check the launch, pinned file and grant separately.
///
/// # Errors
/// Propagates registry and traversal failures. Incomplete or ambiguous
/// evidence cannot confirm a document.
pub fn shows_document(
    tree: &dyn AccessibilityTree,
    field: &NodeAt,
    path: &Path,
) -> Result<bool, TreeFault> {
    scan_panel(tree, field, path, || true)
}

/// Walk from the verified owner, consulting the caller before each node and final owner lookup.
fn scan_panel(
    tree: &dyn AccessibilityTree,
    field: &NodeAt,
    path: &Path,
    mut current: impl FnMut() -> bool,
) -> Result<bool, TreeFault> {
    let (Some(name), Some(folder)) = (path.file_name(), path.parent()) else {
        return Ok(false);
    };
    if !path.is_absolute() {
        return Ok(false);
    }
    let root = || {
        let mut roots = tree
            .applications()?
            .into_iter()
            .filter(|app| app.at.holder == field.holder);
        let app = roots.next().ok_or(TreeFault::Vanished)?;
        if app.is.as_deref() != Some(crate::text_editor::APPLICATION) || roots.next().is_some() {
            return Err(TreeFault::Vanished);
        }
        Ok(app.at)
    };
    let start = root()?;
    let mut pending = vec![(start.clone(), 0_usize, false, None, None)];
    let mut seen = BTreeSet::new();
    let mut windows = 0_usize;
    let mut fields = Vec::new();
    let mut rows = Vec::new();
    let mut labels: [Vec<String>; 2] = Default::default();
    while let Some((at, depth, mut window, parent_list, mut row)) = pending.pop() {
        if at.holder != field.holder
            || !seen.insert(at.clone())
            || seen.len() > MOST_ASKED
            || depth > DEEPEST
        {
            return Err(TreeFault::Vanished);
        }
        if !current() {
            return Ok(false);
        }
        let facts = tree.facts(&at)?;
        if facts.unlisted_children {
            return Err(TreeFault::Vanished);
        }
        let showing = holds(&facts.states, SHOWING);
        if Role::of_the_tree(facts.role) == Role::Window {
            window = true;
            windows += 1;
        }
        if facts.role == TEXT && holds(&facts.states, EDITABLE) && showing {
            if at != *field
                || !holds(&facts.states, FOCUSED)
                || is_one_line(facts.role, &facts.states)
            {
                return Ok(false);
            }
            fields.push(window);
        }
        if facts.role == ROW {
            row = match facts.name.as_str() {
                "File Name" => Some(0_usize),
                "Location" => Some(1_usize),
                _ => None,
            };
            if row.is_some() {
                let Some(list) = parent_list else {
                    return Ok(false);
                };
                if !showing {
                    return Ok(false);
                }
                rows.push((window, list));
            }
        }
        if let Some(index) = row
            && facts.role == LABEL
        {
            if !showing {
                return Ok(false);
            }
            labels
                .get_mut(index)
                .ok_or(TreeFault::Vanished)?
                .push(facts.name);
        }
        let list = (facts.role == LIST && showing).then_some(at);
        for child in facts.children.into_iter().rev() {
            pending.push((child, depth + 1, window, list.clone(), row));
        }
    }
    let (1, [true], [(true, list), (true, other)]) = (windows, fields.as_slice(), rows.as_slice())
    else {
        return Ok(false);
    };
    Ok(list == other
        && labels[0] == ["File Name", name.to_str().ok_or(TreeFault::Vanished)?]
        && labels[1] == ["Location", folder.to_str().ok_or(TreeFault::Vanished)?]
        && current()
        && root()? == start)
}

#[cfg(test)]
#[path = "editor_properties_tests.rs"]
mod tests;
