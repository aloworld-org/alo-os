//! One live agent turn across the Dock, application windows and terminal.
//! Keep request context in memory. Resolve authority only at dispatch.
use crate::what_a_person_asked_goes_to_the_agent::WhoAsked;
use alo_instructing::{TheConversationSoFar, TheWindowOffered};
use alo_tasks::queue::{Cancellation, TaskQueue, Ticket};

/// Input as submitted, before adding the current grants.
pub(crate) struct Request {
    /// Destination of replies and Stop.
    pub who: WhoAsked,
    /// The new line.
    pub words: String,
    /// Earlier turns, if any.
    pub earlier: TheConversationSoFar,
    /// Never silently retarget a delayed window request.
    pub window: Option<TheWindowOffered>,
}

impl Request {
    /// A closed task or changed window invalidates the original target.
    pub fn stale(
        &self,
        task: Option<&alo_tasks::ATask>,
        current: Option<TheWindowOffered>,
    ) -> bool {
        task.is_none() || self.window != current
    }
}

/// Only the desktop thread changes ownership. Worker threads post replies.
#[derive(Default, Debug)]
pub(crate) struct DesktopQueue {
    /// The only source of dispatch order.
    queue: TaskQueue<Request>,
    /// Tickets for queued Stop requests.
    waiting: Vec<(WhoAsked, Ticket)>,
    /// Kept through approval and the daemon's answer.
    active: Option<(WhoAsked, Ticket)>,
}

impl DesktopQueue {
    /// Preserve the user's submission without caching grants.
    pub fn submit(
        &mut self,
        who: WhoAsked,
        words: String,
        earlier: TheConversationSoFar,
        window: Option<TheWindowOffered>,
    ) {
        let ticket = self.queue.submit(Request {
            who,
            words,
            earlier,
            window,
        });
        self.waiting.push((who, ticket));
    }

    /// Take one request only when its predecessor has terminated.
    pub fn next(&mut self) -> Option<Request> {
        let (ticket, request) = self.queue.start_next()?;
        self.waiting.retain(|(_, id)| *id != ticket);
        self.active = Some((request.who, ticket));
        Some(request)
    }

    /// Keep a card's slot even for a legacy worker that will not continue.
    /// Return whether the card must pass the answer back on the same socket.
    pub fn after_reply(&mut self, who: WhoAsked, asking: bool, continues: bool) -> bool {
        if asking {
            return continues;
        }
        self.finish(who);
        false
    }

    /// Terminal agent response or daemon reply without a continuation.
    pub fn finish(&mut self, who: WhoAsked) {
        if let Some((owner, id)) = &self.active
            && *owner == who
            && self.queue.finish(id)
        {
            self.active = None;
        }
    }

    /// Withdraw a waiting task locally. Never release a running worker here.
    pub fn stop(&mut self, who: WhoAsked) -> Cancellation {
        if let Some((owner, id)) = &self.active
            && *owner == who
        {
            return self.queue.cancel(id);
        }
        let Some(index) = self.waiting.iter().position(|(owner, _)| *owner == who) else {
            return Cancellation::Absent;
        };
        let (_, id) = self.waiting.remove(index);
        self.queue.cancel(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::the_tasks_a_person_opened::WhichTask;

    /// A waiting task can be stopped while another window owns the card.
    #[test]
    fn only_a_terminal_reply_releases_a_stopped_turn() {
        let first = WhoAsked::ATaskWindow(WhichTask::numbered(0));
        let other = WhoAsked::ATaskWindow(WhichTask::numbered(1));
        let mut queue = DesktopQueue::default();
        for who in [first, other, WhoAsked::TheTerminal] {
            queue.submit(who, "private".into(), TheConversationSoFar::nothing(), None);
        }
        assert_eq!(queue.next().map(|r| r.who), Some(first));
        assert_eq!(queue.stop(other), Cancellation::Removed);
        assert_eq!(queue.stop(other), Cancellation::Absent);
        queue.finish(other);
        assert!(queue.next().is_none());
        assert_eq!(queue.stop(first), Cancellation::SignalWorker);
        assert_eq!(queue.stop(first), Cancellation::Stopping);
        assert!(queue.next().is_none());
        queue.finish(first);
        assert_eq!(queue.stop(first), Cancellation::Absent);
        assert_eq!(queue.next().map(|r| r.who), Some(WhoAsked::TheTerminal));
        queue.finish(first);
        queue.submit(first, "later".into(), TheConversationSoFar::nothing(), None);
        assert!(queue.next().is_none());
        queue.finish(WhoAsked::TheTerminal);
        assert_eq!(queue.next().map(|r| r.words), Some("later".into()));
        queue.finish(first);
        assert!(queue.next().is_none());
    }

    /// A receipt-only card also holds the turn until the daemon replies.
    #[test]
    fn both_card_protocols_hold_the_slot_until_the_terminal_reply() {
        let first = WhoAsked::ATaskWindow(WhichTask::numbered(0));
        let other = WhoAsked::ATaskWindow(WhichTask::numbered(1));
        for continues in [false, true] {
            let mut queue = DesktopQueue::default();
            for who in [first, other] {
                queue.submit(who, "one".into(), TheConversationSoFar::nothing(), None);
            }
            assert_eq!(queue.next().map(|r| r.who), Some(first));
            assert_eq!(queue.after_reply(first, true, continues), continues);
            assert!(queue.next().is_none());
            assert!(!queue.after_reply(first, false, continues));
            assert_eq!(queue.next().map(|r| r.who), Some(other));
        }
    }

    /// The window can disappear while a different task waits for approval.
    #[test]
    fn a_delayed_request_needs_the_original_window_and_task() {
        let task = alo_tasks::ATask::asked_for("one", alo_models::InferenceSource::ThisMachine);
        let window = TheWindowOffered::of("Friday", "Geany");
        assert!(window.is_some());
        let request = Request {
            who: WhoAsked::ATaskWindow(WhichTask::numbered(1)),
            words: "one".into(),
            earlier: TheConversationSoFar::nothing(),
            window: window.clone(),
        };
        assert!(!request.stale(Some(&task), window.clone()));
        assert!(request.stale(None, window));
        assert!(request.stale(Some(&task), None));
        assert!(request.stale(Some(&task), TheWindowOffered::of("Monday", "Geany")));
    }
}
