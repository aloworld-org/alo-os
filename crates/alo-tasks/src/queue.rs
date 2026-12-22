//! In-memory ordering for requests that share one agent. A ticket identifies
//! one submission, even when several came from the same window. It carries no
//! authority. Dispatch must still use the current grants and approval checks.

use std::{collections::VecDeque, fmt, sync::Arc};

/// A process-local identity. Old replies retain their allocation, so they
/// cannot match a later submission or a different queue.
#[derive(Clone, Debug)]
pub struct Ticket(Arc<()>);

impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Ticket {}

/// What the caller must do after a Stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cancellation {
    /// Removed before dispatch.
    Removed,
    /// Signal the active worker once. Wait for its terminal reply.
    SignalWorker,
    /// A signal was already requested.
    Stopping,
    /// No such submission remains here.
    Absent,
}

/// One active request and a FIFO of work that has not started. No replay
/// after restart. The worker owns the active payload, including across review.
pub struct TaskQueue<T> {
    /// Requests in submission order, excluding the active worker.
    waiting: VecDeque<(Ticket, T)>,
    /// The only ticket allowed to release the worker slot.
    active: Option<Ticket>,
    /// Whether the caller has already been asked to signal this worker.
    stopping: bool,
}

impl<T> Default for TaskQueue<T> {
    fn default() -> Self {
        Self {
            waiting: VecDeque::new(),
            active: None,
            stopping: false,
        }
    }
}

impl<T> fmt::Debug for TaskQueue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskQueue")
            .field("waiting", &self.waiting.len())
            .field("active", &self.active.is_some())
            .field("stopping", &self.stopping)
            .finish()
    }
}

impl<T> TaskQueue<T> {
    /// Keep the ticket for cancellation.
    #[must_use]
    pub fn submit(&mut self, request: T) -> Ticket {
        let ticket = Ticket(Arc::new(()));
        self.waiting.push_back((ticket.clone(), request));
        ticket
    }

    /// Take the oldest remaining request if the previous turn has ended.
    pub fn start_next(&mut self) -> Option<(Ticket, T)> {
        if self.active.is_some() {
            return None;
        }
        let (ticket, request) = self.waiting.pop_front()?;
        self.active = Some(ticket.clone());
        Some((ticket, request))
    }

    /// A Stop request cannot establish whether any effect already occurred.
    #[must_use]
    pub fn cancel(&mut self, ticket: &Ticket) -> Cancellation {
        if self.active.as_ref() == Some(ticket) {
            if self.stopping {
                return Cancellation::Stopping;
            }
            self.stopping = true;
            return Cancellation::SignalWorker;
        }
        if let Some(index) = self.waiting.iter().position(|(id, _)| id == ticket) {
            self.waiting.remove(index);
            return Cancellation::Removed;
        }
        Cancellation::Absent
    }

    /// Release on a terminal reply or failed dispatch. Intermediate replies,
    /// including approval cards, must leave the turn active.
    #[must_use]
    pub fn finish(&mut self, ticket: &Ticket) -> bool {
        if self.active.as_ref() != Some(ticket) {
            return false;
        }
        self.active = None;
        self.stopping = false;
        true
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
