//! Task controls are local to the window. No control is a message to the model.
use crate::{ATask, Stopping, TheStatus, WhoSaidIt, words};

/// What the shell has actually observed about the current request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Progress {
    /// The conversation determines whose turn it is.
    #[default]
    Conversation,
    /// An answer has left the card but the daemon has not replied.
    Answering(bool),
    /// The agent has the daemon's result and still owns the turn.
    FollowingUp,
    /// The daemon confirmed a refusal that ended this turn.
    Declined,
    /// The agent could not finish this request.
    Interrupted,
}

/// Controls belonging to one task, independent of keyboard focus.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Controls {
    /// Waiting for an earlier desktop request to release the agent.
    pub(crate) queued: bool,
    /// Block new approvals and outgoing replies, without claiming to suspend a process.
    pub(crate) paused: bool,
    /// Show local history outside the conversation sent to the model.
    pub(crate) inspecting: bool,
    /// The last event observed from the agent or daemon.
    pub(crate) progress: Progress,
}

impl ATask {
    /// Distinguish a waiting request from a dispatched request.
    pub fn queued_for_agent(&mut self, waiting: bool) {
        self.controls.queued = waiting;
    }

    /// Record the interval between a card being answered and the daemon responding.
    pub fn answering_change(&mut self, allowed: bool) {
        self.controls.progress = Progress::Answering(allowed);
    }

    /// A confirmed decline ends this turn without a success mark.
    pub fn decline_confirmed(&mut self) {
        self.controls.progress = Progress::Declined;
    }

    /// The machine failed to finish the request. Keep the reason in activity.
    pub fn interrupted(&mut self, reason: String) {
        self.and_then(crate::Act::went_wrong(reason));
        self.controls.progress = Progress::Interrupted;
    }

    /// True until the current request releases the agent, including after approval.
    #[must_use]
    pub fn busy(&self) -> bool {
        matches!(
            self.controls.progress,
            Progress::Answering(_) | Progress::FollowingUp
        ) || self.conversation().is_alos_turn()
            || self.activity().doing_now().is_some()
    }

    /// Pause at the next approval or outgoing reply. Never grant permission on resume.
    pub fn toggle_pause(&mut self) {
        if matches!(self.stopping(), Stopping::NobodyAsked) {
            self.controls.paused = !self.controls.paused;
        }
    }

    /// Whether outgoing replies and new approvals are on hold.
    #[must_use]
    pub const fn paused(&self) -> bool {
        self.controls.paused
    }

    /// Show or hide the local decision history.
    pub const fn toggle_inspection(&mut self) {
        self.controls.inspecting = !self.controls.inspecting;
    }

    /// Whether the task's local history is visible.
    #[must_use]
    pub const fn inspecting(&self) -> bool {
        self.controls.inspecting
    }

    /// Restore the last request for editing. Never replay a decision or overwrite work.
    pub fn prepare_retry(&mut self) {
        if !self.may_close_without_asking()
            || !self.the_draft().is_empty()
            || self.held().is_some()
            || self.paused()
        {
            return;
        }
        if let Some(request) = self
            .conversation()
            .each()
            .iter()
            .rev()
            .find(|turn| *turn.who() == WhoSaidIt::ThePerson)
        {
            self.the_person_is_typing(request.said().to_owned());
        }
    }

    /// A more specific label for the window. Stopping always takes precedence.
    #[must_use]
    pub fn progress_word(&self) -> alo_strings::Word {
        if self.its_status() != TheStatus::AloIsWorking {
            return self.what_is_happening();
        }
        match self.controls.progress {
            Progress::Answering(true) => words::EXECUTING,
            Progress::Answering(false) => words::DECLINING,
            Progress::FollowingUp => words::FOLLOWING_UP,
            Progress::Declined => words::DENIED,
            Progress::Interrupted => words::INTERRUPTED,
            Progress::Conversation if self.conversation().is_alos_turn() => words::PLANNING,
            Progress::Conversation => self.what_is_happening(),
        }
    }
}
