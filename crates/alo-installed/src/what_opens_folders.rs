//! **File managers for double-click routing.** A folder handler may also
//! be a text editor opening a project directory. Preserve explicit requests
//! for such editors so an empty document can be opened for writing instead
//! of asking the default opener to infer a type from zero bytes.
//!
//! Read off the same walk as [`crate::read`], so the two answers agree about
//! which entries count, and earlier places win.

use std::collections::BTreeSet;
use std::path::PathBuf;

/// The media type of a folder, which a file manager's entry declares it opens.
pub const A_FOLDER: &str = "inode/directory";

/// Folder handlers eligible for file-manager routing, earlier places winning.
#[must_use]
pub fn what_opens_folders(places: &[PathBuf]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut opening = BTreeSet::new();
    for place in places {
        for entry in crate::entries_under(place) {
            // **The first entry for an identifier is the one**, the walk's own
            // rule: a person's copy that no longer opens folders is not one.
            if !seen.insert(entry.identifier.clone()) {
                continue;
            }
            if !entry.said.is_plain_text_editor()
                && entry.said.opens.iter().any(|kind| kind == A_FOLDER)
            {
                opening.insert(entry.identifier);
            }
        }
    }
    opening
}

#[cfg(test)]
#[path = "what_opens_folders_tests.rs"]
mod tests;
