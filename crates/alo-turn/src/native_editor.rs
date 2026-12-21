//! A single already offered and verified editor document. No model-supplied
//! target, text-as-commands, simulated keys or fallback to another window.
//! Only a trusted turn owner may construct this session. AT-SPI cannot
//! compare and swap. The owner must exclude concurrent input while editing.

use alo_adapters::{
    AccessibilityTree, NodeAt, Role,
    editor_session::{DraftSession, Editor, Failure, Revision},
    places_for_text::{document_places, is_one_line, why_typing_refuses},
};
use alo_files::editor_copy::{CopyFailure, save_copy_readback};
use std::fs::File;

/// Live authority supplied by the daemon. A denied or interrupted turn must
/// fail closed. No grant is inferred from an offered window or a prior edit.
pub trait Access {
    /// Check the current grant and compositor binding, including cancellation.
    /// # Errors
    /// Refuse a stale document, expired grant or stopped task.
    fn check(&self, application: &str, document: &NodeAt) -> Result<(), Failure>;
    /// Generate text locally using only the verified document.
    /// # Errors
    /// No tool calls or remote provider fallback are allowed.
    fn generate(&mut self, how: Revision, text: &str) -> Result<String, Failure>;
    /// Redeem a single document replacement and hold exclusive access through
    /// dispatch. The token must bind both versions and the original document.
    type Guard;
    /// # Errors
    /// Deny if the exact edit or exclusive access cannot be authorized.
    fn replacing(
        &mut self,
        document: &NodeAt,
        old: &str,
        new: &str,
    ) -> Result<Self::Guard, Failure>;
    /// Redeem one explicit copy approval and open the granted output folder.
    /// # Errors
    /// No destination on denial, cancellation or expiration.
    fn destination(&mut self, document: &NodeAt, name: &str, text: &str) -> Result<File, Failure>;
    /// Revalidate the directory handle and current folder grant at publication.
    fn still_allowed(&self, folder: &File) -> bool;
}

/// An editor host with no independent authority. Its identity stays fixed.
pub struct NativeEditor<'a, A> {
    /// Native accessibility transport.
    tree: &'a dyn AccessibilityTree,
    /// Trusted owner of the current task.
    access: A,
    /// Sandbox identity.
    app: String,
    /// Full window title after the initial draft.
    title: String,
    /// Original bus owner and document path.
    document: NodeAt,
    /// Single-use receipt after save_copy_readback independently reopened and compared bytes.
    checked: Option<(String, String)>,
}

impl<'a, A: Access> NativeEditor<'a, A> {
    /// Bind the exact document used for the initial verified insertion.
    /// # Errors
    /// Refuse an unavailable or different document.
    pub fn attach(
        tree: &'a dyn AccessibilityTree,
        access: A,
        app: String,
        title: String,
        document: NodeAt,
        draft: String,
    ) -> Result<DraftSession<Self>, Failure> {
        if app.is_empty() || title.is_empty() || alo_capability::is_a_persons_own(&app) {
            return Err(Failure::Denied);
        }
        DraftSession::attach(
            Self {
                tree,
                access,
                app,
                title,
                document,
                checked: None,
            },
            draft,
        )
    }
}

impl<A: Access> Editor for NativeEditor<'_, A> {
    fn read(&mut self) -> Result<String, Failure> {
        self.access.check(&self.app, &self.document)?;
        let places = document_places(self.tree, &self.app, &self.document.holder)
            .map_err(|_| Failure::Changed)?;
        let [place] = places.as_slice() else {
            return Err(Failure::Changed);
        };
        if place.at != self.document
            || place.window != self.title
            || !place.name.is_empty()
            || !matches!(
                Role::of_the_tree(place.role),
                Role::Document | Role::TextField
            )
            || is_one_line(place.role, &place.states)
            || why_typing_refuses(self.tree, &place.at, place.role, &place.states).is_some()
            || !self.tree.takes_text(&place.at).unwrap_or(false)
        {
            return Err(Failure::Changed);
        }
        // Walking the tree and fetching text each cross a process boundary.
        // Cancellation or revocation during either must invalidate the result.
        self.access.check(&self.app, &self.document)?;
        let text = self
            .tree
            .text(&self.document)
            .map_err(|_| Failure::Changed)?;
        self.access.check(&self.app, &self.document)?;
        Ok(text)
    }
    fn revise(&mut self, how: Revision, text: &str) -> Result<String, Failure> {
        self.access.check(&self.app, &self.document)?;
        let revised = self.access.generate(how, text)?;
        if !crate::draft_details::preserves_schedule(text, &revised) {
            return Err(Failure::InvalidRevision);
        }
        Ok(revised)
    }
    fn replace(&mut self, expected: &str, text: &str) -> Result<(), Failure> {
        let _guard = self.access.replacing(&self.document, expected, text)?;
        if self.read()? != expected {
            return Err(Failure::Changed);
        }
        if self.tree.replace_document(&self.document, text) != Ok(true) {
            return Err(Failure::Unverified);
        }
        if self.read().as_deref() != Ok(text) {
            return Err(Failure::Unverified);
        }
        Ok(())
    }
    fn save_new(&mut self, name: &str, expected: &str) -> Result<(), Failure> {
        self.checked = None;
        let folder = self.access.destination(&self.document, name, expected)?;
        if self.read()? != expected {
            return Err(Failure::Changed);
        }
        let observed = save_copy_readback(&folder, name, expected, || {
            self.read().as_deref() == Ok(expected) && self.access.still_allowed(&folder)
        })
        .map_err(|why| match why {
            CopyFailure::Cancelled => Failure::Denied,
            CopyFailure::Exists => Failure::Exists,
            CopyFailure::Invalid => Failure::Clarify,
            CopyFailure::Unverified | CopyFailure::Unavailable => Failure::Unverified,
        })?;
        self.checked = Some((name.into(), observed));
        Ok(())
    }
    fn read_copy(&mut self, name: &str) -> Result<String, Failure> {
        let (file, checked) = self.checked.take().ok_or(Failure::Unverified)?;
        if file != name {
            return Err(Failure::Unverified);
        }
        self.access.check(&self.app, &self.document)?;
        Ok(checked)
    }
}

#[cfg(test)]
#[path = "native_editor_tests.rs"]
mod tests;
