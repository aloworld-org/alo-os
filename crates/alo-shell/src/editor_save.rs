//! Saving an application draft uses only a verified native document. No
//! fall-through to a model for a denied copy. Keep all I/O off the frame loop.
use crate::{Server, application_review::Target, the_tasks_a_person_opened::WhichTask};
use alo_adapters::{
    AccessibilityTree, AccessibleSession, Role,
    places_for_text::{document_places, is_one_line, why_typing_refuses},
};
use alo_capability::{Ask, Grantee, Held, Reach};
use alo_changing::editor_copy::{Question, Ticket};
use alo_protocol::editor_copy::{Reply, Snapshot};
use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, Sender, TryRecvError, channel},
    time::SystemTime,
};

/// Only names representable in the compact whole sentence are accepted.
fn name_of(request: &str) -> Option<&str> {
    let s = request.trim().trim_end_matches(['.', '!']).trim();
    let s = if s.get(..7)?.eq_ignore_ascii_case("please ") {
        &s[7..]
    } else {
        s
    };
    ["save it as ", "save as "].into_iter().find_map(|p| {
        s.get(..p.len())?
            .eq_ignore_ascii_case(p)
            .then(|| s[p.len()..].trim())
    })
}

/// Only the original document may supply the copy.
struct Source {
    /// Installed application.
    app: String,
    /// Full offered title.
    title: String,
    /// Active grant store.
    grants: PathBuf,
    /// Configured agent.
    who: Grantee,
    /// Authenticated daemon.
    socket: PathBuf,
}
impl Source {
    /// Read, do not cache, current grants.
    fn grant(&self) -> Option<Held> {
        let now = SystemTime::now();
        let grants = alo_remembering::remembered(&self.grants, now).ok()?;
        let id = grants
            .permitting(&self.who, &Ask::Application(self.app.clone()), now)
            .ok()?;
        grants
            .held_by(&self.who, now)
            .find(|h| h.id == id && matches!(&h.grant.reach,Reach::Application(a) if a==&self.app))
            .cloned()
    }
    /// Require one identifiable sandbox and one complete editable document.
    fn snapshot(&self, tree: &dyn AccessibilityTree, grant: &Held, name: &str) -> Option<Snapshot> {
        if self.grant()?.ne(grant) {
            return None;
        }
        let apps: Vec<_> = tree
            .applications()
            .ok()?
            .into_iter()
            .filter(|a| a.is.as_ref() == Some(&self.app))
            .collect();
        let [app] = apps.as_slice() else { return None };
        let places = document_places(tree, &self.app, &app.at.holder).ok()?;
        let [p] = places.as_slice() else { return None };
        if p.window != self.title
            || !p.name.is_empty()
            || !matches!(Role::of_the_tree(p.role), Role::Document | Role::TextField)
            || is_one_line(p.role, &p.states)
            || why_typing_refuses(tree, &p.at, p.role, &p.states).is_some()
            || !tree.takes_text(&p.at).ok()?
            || self.grant()?.ne(grant)
        {
            return None;
        }
        let text = tree.text(&p.at).ok()?;
        if self.grant()?.ne(grant) {
            return None;
        }
        Some(Snapshot {
            app: self.app.clone(),
            owner: p.at.holder.clone(),
            object: p.at.object.clone(),
            name: name.into(),
            text,
        })
    }
    /// Compare fresh content and object identity after the decision.
    fn run(&self, name: &str, send: &Sender<Event>) -> Option<Reply> {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let entries = alo_installed::where_entries_live(
            home.as_deref(),
            std::env::var_os("XDG_DATA_HOME").as_deref(),
            std::env::var_os("XDG_DATA_DIRS").as_deref(),
        );
        alo_installed::plain_text_editor(&entries, &self.app)?;
        let grant = self.grant()?;
        let tree = AccessibleSession::of_this_person().ok()?;
        let snap = self.snapshot(&tree, &grant, name)?;
        let ticket = Ticket::prepare(&self.socket, snap)?;
        Some(ticket.decide(
            |q| drop(send.send(Event::Review(q))),
            |before| {
                self.snapshot(&tree, &grant, name).is_some_and(|after| {
                    after.owner == before.owner
                        && after.object == before.object
                        && after.text == before.text
                })
            },
        ))
    }
}
/// Messages from the single active editor save.
#[derive(Debug)]
enum Event {
    /// Prepared.
    Review(Question),
    /// Terminal evidence.
    Finish(Reply),
}
/// Frame loop binding for one pending worker.
#[derive(Debug)]
pub(crate) struct Saving {
    /// Originating task.
    which: WhichTask,
    /// Surface generation at submission.
    target: Target,
    /// No document bytes here.
    events: Receiver<Event>,
}
impl Server {
    /// Claim only a single-file save from an existing application conversation.
    pub(crate) fn start_editor_save(
        &mut self,
        which: WhichTask,
        request: &str,
        strings: &alo_strings::Strings,
    ) -> bool {
        let Some(stem) = name_of(request) else {
            return false;
        };
        if !self.tasks().is_in_application(which) {
            return false;
        }
        let started = (|| {
            if self.alo_in_a_window.saving.is_some()
                || !(1..=10).contains(&stem.len())
                || !stem
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                return None;
            }
            let places = self.settings_places.as_ref()?;
            let window = self.the_window_a_task_is_about(which)?;
            let target = self
                .surfaces
                .review_target(self.alo_in_a_window.the_window_of(which)?)?;
            let source = Source {
                app: window.application().into(),
                title: window.title().into(),
                grants: places.grants().into(),
                who: Grantee::named(places.agent()?),
                socket: places.daemon().into(),
            };
            let name = format!("{stem}.txt");
            let (send, events) = channel();
            std::thread::Builder::new()
                .name("alo-editor-copy".into())
                .spawn(move || {
                    let result = source.run(&name, &send).unwrap_or(Reply::Denied);
                    drop(send.send(Event::Finish(result)));
                })
                .ok()?;
            self.alo_in_a_window.saving = Some(Saving {
                which,
                target,
                events,
            });
            Some(())
        })();
        if started.is_none() {
            self.an_answer_came_back(
                which,
                "Could not start the copy. Use a short file name and check access.".into(),
                false,
                None,
                None,
                strings,
            );
        }
        true
    }
    /// Never reuse a pending question after closing or changing the window.
    pub(crate) fn poll_editor_save(&mut self, strings: &alo_strings::Strings) {
        let Some(saving) = self.alo_in_a_window.saving.take() else {
            return;
        };
        let which = saving.which;
        let result = match saving.events.try_recv() {
            Err(TryRecvError::Empty) => {
                self.alo_in_a_window.saving = Some(saving);
                return;
            }
            Err(TryRecvError::Disconnected) => Reply::Unverified,
            Ok(Event::Review(q)) => {
                if let Some(surface) = self.alo_in_a_window.the_window_of(which).cloned()
                    && self.surfaces.review_target(&surface) == Some(saving.target.clone())
                    && self.review_editor_copy(&surface, which, q)
                {
                    self.alo_in_a_window.saving = Some(saving);
                    return;
                }
                Reply::Denied
            }
            Ok(Event::Finish(reply)) => reply,
        };
        self.alo_in_a_window.copy = None;
        if !self.tasks().is_in_application(which)
            || !self
                .tasks()
                .the(which)
                .is_some_and(|t| t.what_is_happening() == alo_tasks::words::ALO_IS_WORKING)
        {
            return;
        }
        let text = match result {
            Reply::Saved => "Saved and verified a new copy in Documents.",
            Reply::Denied => "Copy not saved. Check the document, file name and permissions.",
            _ => "Couldn’t verify the copy. Check Documents before trying again.",
        };
        self.an_answer_came_back(which, text.into(), false, None, None, strings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_request_preserves_case_and_does_not_claim_unrelated_turns() {
        assert_eq!(name_of("Please save it as Invitation."), Some("Invitation"));
        assert_eq!(name_of("Save as Recap"), Some("Recap"));
        assert_eq!(name_of("Make it shorter."), None);
        assert_eq!(name_of("Where can I save it as a PDF?"), None);
    }
}
