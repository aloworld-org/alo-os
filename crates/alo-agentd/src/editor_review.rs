//! Single-use, in-process approvals for an already authenticated editor.
//! Neither a model message nor a task-history entry can be deserialized as
//! consent. A fresh allocation distinguishes even identical successive edits.

use alo_adapters::{NodeAt, editor_session::Failure};
use std::{path::Path, sync::Arc};

/// Exact content presented to the owner of the offered surface. No Debug
/// implementation because the text and destination are private.
pub enum Change<'a> {
    /// Replace the current unsaved buffer.
    Replace {
        /// Expected preimage, independently checked again under the lease.
        old: &'a str,
        /// Entire replacement.
        new: &'a str,
    },
    /// Publish a new file without overwriting an existing one.
    Copy {
        /// Complete path in the selected folder.
        path: &'a Path,
        /// Bytes represented as UTF-8.
        text: &'a str,
    },
}

/// A single immutable review. Only the trusted review owner receives it.
pub struct Review<'a> {
    /// Original application grant subject.
    app: &'a str,
    /// Unique accessibility owner and object.
    document: &'a NodeAt,
    /// The edit being reviewed, never an action inferred from display text.
    change: Change<'a>,
    /// Capability specific to this review.
    id: Arc<()>,
}

/// Opaque, non-cloneable response. Dropping a review or losing a response
/// cannot approve any other change.
pub struct Allowed(Arc<()>);

impl Review<'_> {
    /// What the person is being asked to approve.
    #[must_use]
    pub fn details(&self) -> (&str, &NodeAt, &Change<'_>) {
        (self.app, self.document, &self.change)
    }

    /// The trusted owner may consume this review once on an explicit
    /// affirmative response matching the still-visible decision.
    #[must_use]
    pub fn allow_once(self) -> Allowed {
        Allowed(self.id)
    }
}

/// Keep the matching half in the daemon until review returns.
pub(super) struct Pending(Arc<()>);

impl Pending {
    /// A distinct decision for each submission, including repeated text.
    pub(super) fn begin<'a>(
        app: &'a str,
        document: &'a NodeAt,
        change: Change<'a>,
    ) -> (Self, Review<'a>) {
        let id = Arc::new(());
        (
            Self(id.clone()),
            Review {
                app,
                document,
                change,
                id,
            },
        )
    }

    /// Consume both ends, including on mismatch. Never retry a stale response.
    pub(super) fn redeem(self, allowed: Allowed) -> Result<(), Failure> {
        if Arc::ptr_eq(&self.0, &allowed.0) {
            Ok(())
        } else {
            Err(Failure::Denied)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_identical_edits_require_independent_answers() {
        let doc = NodeAt {
            holder: ":1.5".into(),
            object: "/text".into(),
        };
        let ask = || {
            Pending::begin(
                "org.example.Editor",
                &doc,
                Change::Replace {
                    old: "Friday",
                    new: "Join us Friday",
                },
            )
        };
        let (first, original) = ask();
        let (second, repeated) = ask();
        let (app, at, change) = original.details();
        assert_eq!(app, "org.example.Editor");
        assert_eq!(at, &doc);
        assert!(matches!(
            change,
            Change::Replace {
                old: "Friday",
                new: "Join us Friday"
            }
        ));
        assert_eq!(second.redeem(original.allow_once()), Err(Failure::Denied));
        assert_eq!(first.redeem(repeated.allow_once()), Err(Failure::Denied));
        let (pending, review) = ask();
        assert_eq!(pending.redeem(review.allow_once()), Ok(()));
    }

    #[test]
    fn an_edit_cannot_approve_publication_or_a_different_document() {
        let doc = NodeAt {
            holder: ":1.5".into(),
            object: "/text".into(),
        };
        let other = NodeAt {
            holder: ":1.6".into(),
            object: "/text".into(),
        };
        let app = "org.example.Editor";
        let (_, edit) = Pending::begin(
            app,
            &doc,
            Change::Replace {
                old: "",
                new: "Friday",
            },
        );
        let copy = || Change::Copy {
            path: Path::new("/Documents/Invitation.txt"),
            text: "Friday",
        };
        let (pending, review) = Pending::begin(app, &doc, copy());
        assert_eq!(pending.redeem(edit.allow_once()), Err(Failure::Denied));
        let (different, _) = Pending::begin(app, &other, copy());
        assert_eq!(different.redeem(review.allow_once()), Err(Failure::Denied));
    }
}
