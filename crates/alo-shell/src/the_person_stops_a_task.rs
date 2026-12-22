//! **The person pressed Stop**: what the window does at once, and what it waits
//! for ([ADR 0139](../../../docs/decisions/0139-stop-reaches-alo-and-cancels-what-it-sent.md)).
//!
//! At the press the task says *stopping* — the request was asked, nothing is
//! claimed — and the Stop is handed to the frame loop, which owns the door to
//! the agent (`crate::stopping_what_was_asked`). *Stopped* is said only when the
//! agent's side has closed (`Server::an_answer_came_back` with `stopped`).
//!
//! # What a Stop never does
//!
//! - **It never answers a change.** A change waiting on this task's card lapses:
//!   neither approved nor declined, the card's two answers go, and the turn it
//!   lived in is stopped on the connection the card kept.
//! - **It never sends a held reply.** One waiting to be sent is given back to
//!   the reply box, so nothing the person typed is lost and nothing goes.

use alo_tasks::TheOneButton;

use crate::the_tasks_a_person_opened::WhichTask;

/// A Stop waiting for the frame loop to carry it to the agent.
#[derive(Debug)]
pub struct AStop {
    /// The task it is for.
    pub which: WhichTask,
    /// The connection a card kept the agent's turn open on, when a change was
    /// waiting; [`None`] when the request is still being read.
    pub held_turn: Option<std::os::unix::net::UnixStream>,
}

impl crate::Server {
    /// **The person pressed Stop in this task.** Answers whether there was
    /// anything to stop: only a task the one button shows Stop for.
    pub(crate) fn the_person_stops_a_task(&mut self, which: WhichTask) -> bool {
        let waiting = &mut self.the_change_waiting;
        let Some(task) = self.the_tasks.the_mut(which) else {
            return false;
        };
        if task.the_one_button() != TheOneButton::Stop {
            return false;
        }
        let only_queued =
            !task.busy() && !task.is_waiting_for_the_person() && task.held().is_some();
        if let Some(mut held) = task.take_held() {
            if !task.the_draft().is_empty() {
                held.push('\n');
                held.push_str(task.the_draft());
            }
            task.the_person_is_typing(held);
        }
        // No agent owns this turn. Stop withdraws the queued reply locally.
        if only_queued {
            if task.paused() {
                task.toggle_pause();
            }
            return true;
        }
        task.stop();
        let held_turn = if task.permissions().asking().is_some() {
            waiting.let_go_unanswered(task)
        } else {
            None
        };
        // **A turn paused for an application is held by the sheet**, so the
        // Stop travels on that one (`crate::a_paused_turn_is_told`).
        let held_turn = held_turn.or_else(|| self.the_paused_turn_of(which));
        self.stops.push(AStop { which, held_turn });
        // **And a sheet it asked for an application on comes down**, granting
        // nothing: a stopped task has ended (`crate::the_application_sheet`).
        self.application_sheet
            .the_task_ended(which, std::time::Instant::now());
        // **And a grant it was given for *This task* goes**, the instant it is
        // stopped (the owner, 2026-11-16).
        self.a_tasks_grants_end(which);
        true
    }

    /// Deliver Stop once per press. A missing socket alone cannot confirm
    /// completion while an agent or daemon reply is still in transit.
    pub(crate) fn deliver_stops(
        &mut self,
        queue: &mut crate::desktop_queue::DesktopQueue,
        door: &crate::what_a_person_asked_goes_to_the_agent::TheAgentsDoor,
    ) {
        use crate::stopping_what_was_asked::TheStop;
        use crate::what_a_person_asked_goes_to_the_agent::WhoAsked;
        use alo_tasks::queue::Cancellation;

        for stop in self.take_the_stops() {
            let who = WhoAsked::ATaskWindow(stop.which);
            let cancellation = queue.stop(who);
            if cancellation == Cancellation::Removed {
                self.it_really_stopped(stop.which);
            } else if let Some(turn) = stop.held_turn {
                door.stop_a_held_turn(who, turn);
            } else {
                match door.stop(who) {
                    TheStop::NothingWasRunning if cancellation == Cancellation::Absent => {
                        self.it_really_stopped(stop.which);
                    }
                    TheStop::NothingWasRunning | TheStop::Sent => {}
                    TheStop::CouldNotBeSent => self.its_stop_could_not_be_delivered(stop.which),
                }
            }
        }
    }

    /// Take the Stops waiting to be carried to the agent.
    ///
    /// **Taken rather than read**, so one press stops once.
    pub fn take_the_stops(&mut self) -> Vec<AStop> {
        std::mem::take(&mut self.stops)
    }

    /// **The Stop could not be handed to the agent**, so nothing can confirm
    /// the work ended: the task says *Stop requested · not confirmed*, never
    /// *stopped*, and a window *Stop and close* asked about stays open,
    /// because work may still be running in it.
    pub(crate) fn its_stop_could_not_be_delivered(&mut self, which: WhichTask) {
        if let Some(task) = self.the_tasks.the_mut(which) {
            task.its_stop_could_not_be_confirmed();
        }
        self.close_when_stopped.retain(|asked| *asked != which);
    }

    /// **The agent has gone after a Stop**: the task says *stopped*, naming
    /// the changes the person allowed before it, and nothing else.
    pub(crate) fn it_really_stopped(&mut self, which: WhichTask) {
        if let Some(task) = self.the_tasks.the_mut(which) {
            let changed = task.what_it_changed();
            task.it_stopped(changed);
        }
        // **And a window *Stop and close* asked for closes now**, and not
        // before (`crate::asking_before_closing`).
        self.close_it_if_it_was_asked(which);
    }
}

#[cfg(test)]
#[path = "the_person_stops_a_task_tests.rs"]
mod tests;
