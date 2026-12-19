//! What a task changed, as a person is told it.
//!
//! Carried beside [`crate::Stopping::Stopped`] because *the work has ended* and
//! *this is what it did first* are one sentence to the person reading them, and
//! two values that can come apart if they are stored apart.

/// Actions recorded as successful. The Stop summary counts confirmed
/// approvals. An empty list leaves unreported side effects possible.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WhatChanged {
    /// One line per change, in record order.
    done: Vec<String>,
}

impl WhatChanged {
    /// Nothing, yet.
    #[must_use]
    pub fn nothing() -> Self {
        Self::default()
    }

    /// This happened, said the way a person is told it.
    pub fn and_then(&mut self, done: impl Into<String>) {
        self.done.push(done.into());
    }

    /// All recorded actions, in order.
    #[must_use]
    pub fn each(&self) -> &[String] {
        &self.done
    }

    /// Whether the record contains no confirmed actions.
    #[must_use]
    pub fn nothing_happened(&self) -> bool {
        self.done.is_empty()
    }

    /// How many changes, for a sentence that counts them.
    #[must_use]
    pub fn how_many(&self) -> usize {
        self.done.len()
    }
}
