//! What a run task waits for: the requests to the gate, the waits for a retry and the ends
//! of attempts, as one set of futures that the task polls itself.
//!
//! The futures live inside the run task and not in tasks of their own, so a request that is
//! dropped is dropped at that moment, and everything that is ready at the same moment is
//! handed over together, in the order in which it was added.

use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Wake, Waker};

/// The waker of the run task, as the last poll of the set gave it.
#[derive(Default)]
struct Task {
    waker: Mutex<Option<Waker>>,
}

impl Task {
    /// The lock. A poisoned lock is used as it is: the state is one value that no holder
    /// leaves half-changed.
    fn lock(&self) -> MutexGuard<'_, Option<Waker>> {
        self.waker.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The waker of one future of the set: it notes that this future wants a poll and wakes the
/// run task. So an event polls the future it belongs to and no other.
struct Flag {
    woken: AtomicBool,
    task: Arc<Task>,
}

impl Wake for Flag {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.woken.store(true, Ordering::Release);
        // Outside the lock: the waker of the task is foreign code.
        let waker = self.task.lock().clone();
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

struct Slot<T> {
    flag: Arc<Flag>,
    /// Whether the future is a request to the gate or a wait for a retry, which
    /// `drop_requests` drops.
    request: bool,
    future: Pin<Box<dyn Future<Output = T>>>,
}

/// A set of futures with one output type, polled by the task that owns it.
pub(crate) struct Pending<T> {
    slots: Vec<Slot<T>>,
    task: Arc<Task>,
}

impl<T> Pending<T> {
    pub(crate) fn new() -> Pending<T> {
        Pending {
            slots: Vec::new(),
            task: Arc::new(Task::default()),
        }
    }

    /// Adds a request to the gate. It is polled first at the next `ready`.
    pub(crate) fn request(&mut self, future: impl Future<Output = T> + 'static) {
        self.push(true, Box::pin(future));
    }

    /// Adds the wait for a retry. It is dropped with the requests to the gate, and with it
    /// the sleep that it holds.
    pub(crate) fn wait(&mut self, future: impl Future<Output = T> + 'static) {
        self.push(true, Box::pin(future));
    }

    /// Adds a future that is not dropped before it completes: the end of an attempt.
    pub(crate) fn attempt(&mut self, future: impl Future<Output = T> + 'static) {
        self.push(false, Box::pin(future));
    }

    fn push(&mut self, request: bool, future: Pin<Box<dyn Future<Output = T>>>) {
        self.slots.push(Slot {
            flag: Arc::new(Flag {
                // A new future has never been polled, so it wants a poll.
                woken: AtomicBool::new(true),
                task: Arc::clone(&self.task),
            }),
            request,
            future,
        });
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Drops every request to the gate and every wait for a retry that has not completed.
    pub(crate) fn drop_requests(&mut self) {
        self.slots.retain(|slot| !slot.request);
    }

    /// Completes when at least one future has completed, with the outputs of all that
    /// completed in the same poll, in the order in which they were added. On an empty set
    /// it never completes.
    pub(crate) async fn ready(&mut self) -> Vec<T> {
        poll_fn(|context| {
            *self.task.lock() = Some(context.waker().clone());
            let mut done = Vec::new();
            let slots = std::mem::take(&mut self.slots);
            for mut slot in slots {
                if slot.flag.woken.swap(false, Ordering::AcqRel) {
                    let waker = Waker::from(Arc::clone(&slot.flag));
                    let mut own = Context::from_waker(&waker);
                    if let Poll::Ready(output) = slot.future.as_mut().poll(&mut own) {
                        done.push(output);
                        continue;
                    }
                }
                self.slots.push(slot);
            }
            if done.is_empty() {
                Poll::Pending
            } else {
                Poll::Ready(done)
            }
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    /// A future that completes when its cell holds `true`, and counts its polls.
    fn gated(
        open: &Rc<Cell<bool>>,
        polls: &Rc<Cell<u32>>,
        output: u32,
    ) -> impl Future<Output = u32> + use<> {
        let (open, polls) = (Rc::clone(open), Rc::clone(polls));
        poll_fn(move |_| {
            polls.set(polls.get() + 1);
            if open.get() {
                Poll::Ready(output)
            } else {
                Poll::Pending
            }
        })
    }

    fn poll_once<T>(set: &mut Pending<T>) -> Poll<Vec<T>> {
        let mut context = Context::from_waker(Waker::noop());
        std::pin::pin!(set.ready()).poll(&mut context)
    }

    #[test]
    fn what_is_ready_together_comes_together_in_the_order_it_was_added() {
        let polls = Rc::new(Cell::new(0));
        let open = Rc::new(Cell::new(true));
        let closed = Rc::new(Cell::new(false));
        let mut set = Pending::new();
        set.request(gated(&open, &polls, 1));
        set.attempt(gated(&closed, &polls, 2));
        set.request(gated(&open, &polls, 3));
        assert_eq!(poll_once(&mut set), Poll::Ready(vec![1, 3]));
        assert!(!set.is_empty());
    }

    #[test]
    fn a_future_that_was_not_woken_is_not_polled_again() {
        let polls = Rc::new(Cell::new(0));
        let closed = Rc::new(Cell::new(false));
        let mut set = Pending::new();
        set.attempt(gated(&closed, &polls, 1));
        assert_eq!(poll_once(&mut set), Poll::Pending);
        assert_eq!(poll_once(&mut set), Poll::Pending);
        assert_eq!(polls.get(), 1);
    }

    #[test]
    fn dropping_the_requests_keeps_the_attempts() {
        let polls = Rc::new(Cell::new(0));
        let closed = Rc::new(Cell::new(false));
        let mut set = Pending::new();
        set.request(gated(&closed, &polls, 1));
        set.attempt(gated(&closed, &polls, 2));
        set.drop_requests();
        assert!(!set.is_empty());
        set.drop_requests();
        closed.set(true);
        // The attempt was never polled, so it still wants its first poll.
        assert_eq!(poll_once(&mut set), Poll::Ready(vec![2]));
        assert!(set.is_empty());
    }

    #[tokio::test(flavor = "local")]
    async fn a_wake_of_one_future_wakes_the_task_and_polls_only_that_future() {
        let polls_a = Rc::new(Cell::new(0));
        let polls_b = Rc::new(Cell::new(0));
        let waker_a: Rc<Cell<Option<Waker>>> = Rc::new(Cell::new(None));
        let open = Rc::new(Cell::new(false));
        let closed = Rc::new(Cell::new(false));

        let mut set = Pending::new();
        let (open_a, polls, kept) = (Rc::clone(&open), Rc::clone(&polls_a), Rc::clone(&waker_a));
        set.attempt(poll_fn(move |context| {
            polls.set(polls.get() + 1);
            if open_a.get() {
                Poll::Ready(1)
            } else {
                kept.set(Some(context.waker().clone()));
                Poll::Pending
            }
        }));
        set.attempt(gated(&closed, &polls_b, 2));

        let task = tokio::task::spawn_local(async move { set.ready().await });
        tokio::task::yield_now().await;
        assert!(!task.is_finished());
        open.set(true);
        waker_a.take().unwrap().wake();
        assert_eq!(task.await.unwrap(), vec![1]);
        assert_eq!(polls_a.get(), 2);
        assert_eq!(polls_b.get(), 1);
    }
}
