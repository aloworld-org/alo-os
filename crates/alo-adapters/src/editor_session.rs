//! Follow-ups for an explicitly offered editor's unsaved draft.
//!
//! The caller owns a single live document capability. Drop this session on
//! disconnect, revocation or document change. No document text goes into
//! task history. A save creates a named copy and leaves the buffer editable.

/// Why a turn could not finish. An uncertain mutation must never be replayed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failure {
    /// Ask the person for a supported instruction or safe file name.
    Clarify,
    /// The buffer is no longer the draft we checked.
    Changed,
    /// Permission denied or revoked.
    Denied,
    /// No usable revision was generated.
    InvalidRevision,
    /// No previous verified edit is available.
    NoUndo,
    /// The proposed new file already exists.
    Exists,
    /// Execution may have happened. Inspect the result before continuing.
    Unverified,
}

/// Only these two transformations may reach the local model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision {
    /// Keep the meaning and use professional wording.
    Formal,
    /// Preserve the core message in fewer characters.
    Shorter,
}

/// User-visible outcomes after a separate read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verified {
    /// The revised document matches exactly.
    Revised,
    /// A newly created copy matches the buffer.
    Saved,
    /// The buffer matches the preceding version. Saved copies are untouched.
    Restored,
}

/// A trusted host binds this to one live editor and a single granted output
/// directory. Recheck grants and document identity at every operation.
/// The model never chooses a target, a path or a permission.
pub trait Editor {
    /// Read the complete editable buffer. Refuse ambiguous or truncated data.
    /// # Errors
    /// Return a failure if the grant or document cannot be confirmed.
    fn read(&mut self) -> Result<String, Failure>;
    /// Generate plain text locally, with no tool access.
    /// # Errors
    /// Refuse if local inference is unavailable.
    fn revise(&mut self, how: Revision, text: &str) -> Result<String, Failure>;
    /// Recheck authority, compare the live buffer and replace only on equality.
    /// # Errors
    /// Fail closed on missing permission or a changed document.
    fn replace(&mut self, expected: &str, text: &str) -> Result<(), Failure>;
    /// Ask the person for one creation of this exact copy. Check the buffer
    /// again after approval. Never overwrite or follow an existing destination.
    /// # Errors
    /// A dismissal, cancellation or grant change must prevent the write.
    fn save_new(&mut self, name: &str, expected: &str) -> Result<(), Failure>;
    /// Read the new copy independently.
    /// # Errors
    /// Refuse if its identity or grant cannot be confirmed.
    fn read_copy(&mut self, name: &str) -> Result<String, Failure>;
}

/// A live, non-serializable draft and one level of undo. No Debug output.
pub struct DraftSession<E> {
    /// Authority bound to the offered document.
    editor: E,
    /// Most recent independently confirmed content.
    current: String,
    /// Before the last verified revision, cleared on undo.
    previous: Option<String>,
    /// Block new work until an interrupted change is reconciled.
    uncertain: bool,
}

impl<E: Editor> DraftSession<E> {
    /// Attach only after the original proposal and editor readback agree.
    /// # Errors
    /// Refuses blank, oversized and mismatching buffers.
    pub fn attach(mut editor: E, draft: String) -> Result<Self, Failure> {
        if !valid(&draft) || editor.read()? != draft {
            return Err(Failure::Changed);
        }
        Ok(Self {
            editor,
            current: draft,
            previous: None,
            uncertain: false,
        })
    }

    /// Apply a single contextual instruction without automatic retries.
    /// # Errors
    /// Refuses unsupported instructions and stale or unverified state.
    pub fn follow_up(&mut self, request: &str) -> Result<Verified, Failure> {
        if self.uncertain {
            return Err(Failure::Unverified);
        }
        if self.editor.read()? != self.current {
            return Err(Failure::Changed);
        }
        let text = request.trim().trim_end_matches(['.', '!']).trim();
        let lower = text.to_ascii_lowercase();
        let command = lower.strip_prefix("please ").unwrap_or(&lower);
        if let Some(name) = command
            .strip_prefix("save it as ")
            .or_else(|| command.strip_prefix("save as "))
        {
            let name = text
                .get(text.len().saturating_sub(name.len())..)
                .ok_or(Failure::Clarify)?;
            if name.len() > 64
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                return Err(Failure::Clarify);
            }
            let file = format!("{name}.txt");
            self.change(|editor, current| editor.save_new(&file, current))?;
            if self.editor.read_copy(&file).as_ref() != Ok(&self.current) {
                return Err(Failure::Unverified);
            }
            self.uncertain = false;
            return Ok(Verified::Saved);
        }
        let how = match command {
            "make it more professional" | "make it more formal" => Some(Revision::Formal),
            "make it shorter" | "shorten it" => Some(Revision::Shorter),
            "undo" | "undo the last change" => None,
            _ => return Err(Failure::Clarify),
        };
        let next = if let Some(mode) = how {
            let candidate = self.editor.revise(mode, &self.current)?;
            if !valid(&candidate)
                || candidate == self.current
                || (mode == Revision::Shorter
                    && candidate.chars().count() >= self.current.chars().count())
            {
                return Err(Failure::InvalidRevision);
            }
            candidate
        } else {
            self.previous.clone().ok_or(Failure::NoUndo)?
        };
        self.change(|editor, current| editor.replace(current, &next))?;
        if self.editor.read().as_ref() != Ok(&next) {
            return Err(Failure::Unverified);
        }
        self.uncertain = false;
        let old = std::mem::replace(&mut self.current, next);
        self.previous = how.map(|_| old);
        Ok(if how.is_some() {
            Verified::Revised
        } else {
            Verified::Restored
        })
    }

    /// Keep the session blocked across interruption or lost acknowledgement.
    fn change(
        &mut self,
        apply: impl FnOnce(&mut E, &str) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        self.uncertain = true;
        match apply(&mut self.editor, &self.current) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.uncertain = error == Failure::Unverified;
                Err(error)
            }
        }
    }
}

/// Same size bound as the initial draft.
fn valid(text: &str) -> bool {
    !text.trim().is_empty()
        && text.len() <= 4000
        && !text.chars().any(|c| c.is_control() && c != '\n')
}

#[cfg(test)]
#[path = "editor_session_tests.rs"]
mod tests;
