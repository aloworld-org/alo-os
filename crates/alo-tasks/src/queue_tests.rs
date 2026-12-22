//! Ordering and cancellation contracts for the agent queue.
use super::{Cancellation, TaskQueue};

#[test]
/// A cancelled request never reaches the worker or appears in diagnostics.
fn removing_a_waiter_preserves_the_order_of_the_others() {
    let mut queue = TaskQueue::default();
    assert_eq!(queue.start_next(), None);
    let first = queue.submit("one");
    let middle = queue.submit("private draft");
    let last = queue.submit("three");
    assert!(format!("{queue:?}").contains("waiting: 3"));
    assert!(!format!("{queue:?}").contains("private draft"));
    assert_eq!(queue.cancel(&middle), Cancellation::Removed);
    assert_eq!(queue.cancel(&middle), Cancellation::Absent);
    assert_eq!(queue.start_next(), Some((first.clone(), "one")));
    assert!(!queue.finish(&last));
    assert_eq!(queue.start_next(), None);
    assert!(queue.finish(&first));
    assert_eq!(queue.start_next(), Some((last.clone(), "three")));
    assert!(queue.finish(&last));
    assert_eq!(queue.start_next(), None);
}

#[test]
/// Repeated Stop and stale completion cannot affect the next request.
fn a_stop_needs_a_terminal_reply_even_for_identical_requests() {
    let mut queue = TaskQueue::default();
    let first = queue.submit(1);
    let second = queue.submit(1);
    assert_eq!(queue.start_next(), Some((first.clone(), 1)));
    assert_eq!(queue.cancel(&first), Cancellation::SignalWorker);
    assert_eq!(queue.cancel(&first), Cancellation::Stopping);
    assert_eq!(queue.start_next(), None);
    assert!(queue.finish(&first));
    assert_eq!(queue.start_next(), Some((second.clone(), 1)));
    assert!(!queue.finish(&first));
    assert_eq!(queue.cancel(&first), Cancellation::Absent);
    assert_eq!(queue.cancel(&second), Cancellation::SignalWorker);
    assert!(queue.finish(&second));
}

#[test]
/// Tickets belong to a single queue.
fn foreign_replies_cannot_release_or_cancel_a_turn() {
    let mut queue = TaskQueue::default();
    let first = queue.submit(1);
    let foreign = TaskQueue::default().submit(1);
    assert_eq!(queue.cancel(&foreign), Cancellation::Absent);
    assert_eq!(queue.start_next(), Some((first.clone(), 1)));
    assert!(!queue.finish(&foreign));
    assert_eq!(queue.cancel(&foreign), Cancellation::Absent);
    assert!(queue.finish(&first));
}
