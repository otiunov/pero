//! The runs that an engine holds: those it drives, those that are being taken up, and
//! those that rest in needs attention, each of which keeps its run permit here.
//!
//! The list is private to the crate. An entry is in one of three places. A run that is
//! being taken up has a call of `adopt` or of `cancel` that reads its documents. A driven
//! run has a run task, and its entry holds what that task and `cancel` share. A run that
//! rests costs its address and its run permit, kept without its type, so the engine needs
//! no bound on its gate for it.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunContext, RunRequestKind, RunState};
use tokio::sync::{Mutex, Notify};

/// Whether a run state holds a cancel request.
pub(crate) fn has_cancel_request(state: &RunState) -> bool {
    state
        .requests
        .iter()
        .any(|request| request.kind == RunRequestKind::Cancel)
}

/// What the run task of a driven run and `cancel` share.
pub(crate) struct Shared {
    /// The run state as the engine holds it: the state that the store took last. The lock
    /// orders the writes of the run state of this run: it is held across every such write
    /// and across the looks of the run task that must not be overtaken, and nothing but
    /// the store is awaited while it is held. It orders the writes of one daemon in
    /// memory; it is no lock on a file.
    pub(crate) state: Mutex<RunState>,
    /// The context of the run, for the summary that `cancel` answers with.
    pub(crate) context: Rc<RunContext>,
    /// Whether `state` holds a cancel request. It changes only while the lock is held, and
    /// the run task reads it without the lock where a look may be overtaken.
    requested: Cell<bool>,
    /// Wakes the run task when the request is recorded.
    wake: Notify,
    /// The run task has taken its last look: it has ended or has put the run to rest, and
    /// the list no longer holds this value. It is set while the lock is held.
    ended: Cell<bool>,
}

impl Shared {
    pub(crate) fn new(state: RunState, context: Rc<RunContext>) -> Shared {
        Shared {
            requested: Cell::new(has_cancel_request(&state)),
            state: Mutex::new(state),
            context,
            wake: Notify::new(),
            ended: Cell::new(false),
        }
    }

    /// Whether the run state holds a cancel request.
    pub(crate) fn requested(&self) -> bool {
        self.requested.get()
    }

    /// Notes that the request is recorded, and wakes the run task. The caller holds the
    /// lock and has put the request into the state.
    pub(crate) fn note_request(&self) {
        self.requested.set(true);
        self.wake.notify_one();
    }

    /// Completes when the run task was woken. A wake says nothing by itself: the one who
    /// waits looks at `requested`.
    pub(crate) async fn woken(&self) {
        self.wake.notified().await;
    }

    /// Whether the run task has taken its last look.
    pub(crate) fn ended(&self) -> bool {
        self.ended.get()
    }

    /// The run task has taken its last look.
    pub(crate) fn end(&self) {
        self.ended.set(true);
    }
}

/// Where a run is in the list.
enum Place {
    /// An `adopt` or a `cancel` reads its documents.
    TakingUp,
    /// A run task drives it.
    Driven(Rc<Shared>),
    /// It rests in needs attention, with its run permit, which is kept without its type.
    Resting(Box<dyn Any>),
}

/// What a look at the list found for a run.
pub(crate) enum Found {
    /// The list does not hold the run.
    Absent,
    /// The run is being taken up.
    TakingUp,
    /// A run task drives the run.
    Driven(Rc<Shared>),
    /// The run rests.
    Resting,
}

/// The list of one engine. Every clone of the engine shares it.
#[derive(Default)]
pub(crate) struct HeldRuns {
    runs: RefCell<Vec<(RunRef, Place)>>,
    /// Wakes those who wait for a change of the list.
    changed: Notify,
}

impl HeldRuns {
    /// The place of the run.
    pub(crate) fn find(&self, run: &RunRef) -> Found {
        let runs = self.runs.borrow();
        match runs.iter().find(|(held, _)| held == run) {
            None => Found::Absent,
            Some((_, Place::TakingUp)) => Found::TakingUp,
            Some((_, Place::Driven(shared))) => Found::Driven(Rc::clone(shared)),
            Some((_, Place::Resting(_))) => Found::Resting,
        }
    }

    /// Completes at the next change of the list. The caller looks at the list and awaits
    /// this without giving way in between, so no change is missed.
    pub(crate) async fn changed(&self) {
        self.changed.notified().await;
    }

    #[cfg(test)]
    pub(crate) fn holds(&self, run: &RunRef) -> bool {
        !matches!(self.find(run), Found::Absent)
    }
}

/// One run in the list that is being taken up or driven. Dropping it takes the run out of
/// the list, unless it was put to rest: so a run whose task ends in any way, or whose
/// take-up ends with anything but a run task, leaves the list.
pub(crate) struct Hold {
    list: Rc<HeldRuns>,
    run: RunRef,
    /// The run permit of a run that rests from now on.
    resting: Option<Box<dyn Any>>,
}

impl Hold {
    /// Notes the run in the list as being taken up. `None`: the list holds it already.
    pub(crate) fn take(list: &Rc<HeldRuns>, run: &RunRef) -> Option<Hold> {
        let mut runs = list.runs.borrow_mut();
        if runs.iter().any(|(held, _)| held == run) {
            return None;
        }
        runs.push((run.clone(), Place::TakingUp));
        drop(runs);
        list.changed.notify_waiters();
        Some(Hold {
            list: Rc::clone(list),
            run: run.clone(),
            resting: None,
        })
    }

    /// Takes a run that rests back out of its rest, together with its run permit: the run
    /// stays in the list, as being taken up. `None`: the run does not rest.
    pub(crate) fn take_back(list: &Rc<HeldRuns>, run: &RunRef) -> Option<(Hold, Box<dyn Any>)> {
        let mut runs = list.runs.borrow_mut();
        let (_, place) = runs
            .iter_mut()
            .find(|(held, place)| held == run && matches!(place, Place::Resting(_)))?;
        let Place::Resting(permit) = std::mem::replace(place, Place::TakingUp) else {
            return None;
        };
        drop(runs);
        list.changed.notify_waiters();
        let hold = Hold {
            list: Rc::clone(list),
            run: run.clone(),
            resting: None,
        };
        Some((hold, permit))
    }

    /// The run has a run task from now on.
    pub(crate) fn drive(&self, shared: &Rc<Shared>) {
        let mut runs = self.list.runs.borrow_mut();
        if let Some((_, place)) = runs.iter_mut().find(|(held, _)| *held == self.run) {
            // Neither place that this replaces holds a permit, so nothing of a gate is
            // dropped under the borrow.
            *place = Place::Driven(Rc::clone(shared));
        }
        drop(runs);
        self.list.changed.notify_waiters();
    }

    /// The run rests in needs attention: it stays in the list with its run permit, until a
    /// `cancel` takes it back out or the list itself is dropped.
    pub(crate) fn rest(mut self, permit: Box<dyn Any>) {
        self.resting = Some(permit);
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let mut runs = self.list.runs.borrow_mut();
        match self.resting.take() {
            Some(permit) => {
                if let Some((_, place)) = runs.iter_mut().find(|(held, _)| *held == self.run) {
                    *place = Place::Resting(permit);
                }
            }
            // The entry of a run that does not rest holds no permit, so nothing of a gate
            // is dropped under the borrow.
            None => runs.retain(|(held, _)| *held != self.run),
        }
        drop(runs);
        self.list.changed.notify_waiters();
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Waker};

    use pero_contracts::state::{RunStatus, StateFile};

    use super::*;
    use crate::tests::support::{rid, run_of, t0};

    struct Permit(Rc<Cell<u32>>);

    impl Drop for Permit {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    fn shared() -> Rc<Shared> {
        let state = RunState {
            format: RunState::FORMAT,
            run_id: rid().run_id,
            space: rid().space,
            workflow: rid().workflow,
            status: RunStatus::Running,
            started_at: t0(),
            ended_at: None,
            requests: Vec::new(),
        };
        let context = crate::tests::support::context_of(&rid());
        Rc::new(Shared::new(state, Rc::new(context)))
    }

    /// Whether a waiter of a change of the list that was polled once is woken by `change`.
    fn wakes(list: &Rc<HeldRuns>, change: impl FnOnce()) -> bool {
        let mut waiter = pin!(list.changed());
        let mut context = Context::from_waker(Waker::noop());
        assert!(waiter.as_mut().poll(&mut context).is_pending());
        change();
        waiter.as_mut().poll(&mut context).is_ready()
    }

    /// RG1, RG2, RG5: a run is in the list once, and leaves it with its hold.
    #[test]
    fn a_run_is_held_once_and_leaves_the_list_with_its_hold() {
        let list = Rc::new(HeldRuns::default());
        let hold = Hold::take(&list, &rid()).unwrap();
        assert!(Hold::take(&list, &rid()).is_none());
        let other = run_of("2026-12-25T03-00-00Z_0008");
        assert!(Hold::take(&list, &other).is_some());
        assert!(!list.holds(&other));
        assert!(list.holds(&rid()));
        drop(hold);
        assert!(!list.holds(&rid()));
        assert!(Hold::take(&list, &rid()).is_some());
    }

    /// RG3, RG4: a run that rests stays in the list and keeps its permit until the list is
    /// dropped.
    #[test]
    fn a_run_that_rests_keeps_its_permit_until_the_list_is_dropped() {
        let dropped = Rc::new(Cell::new(0));
        let list = Rc::new(HeldRuns::default());
        let hold = Hold::take(&list, &rid()).unwrap();
        hold.rest(Box::new(Permit(Rc::clone(&dropped))));
        assert!(list.holds(&rid()));
        assert!(Hold::take(&list, &rid()).is_none());
        assert_eq!(dropped.get(), 0);
        drop(list);
        assert_eq!(dropped.get(), 1);
    }

    /// Case 67 (CA1, CA5, CA7, 203 RG4): a run is noted, driven, put to rest, taken back
    /// out with its permit, put to rest again, and dropped. At every step the list says the
    /// place, the permit is dropped once and only at the end, and a waiter of a change of
    /// the list is woken at every change.
    #[test]
    fn case_67_the_three_places_and_the_take_back() {
        let dropped = Rc::new(Cell::new(0));
        let list = Rc::new(HeldRuns::default());
        assert!(matches!(list.find(&rid()), Found::Absent));

        // Noted: being taken up.
        let mut hold = None;
        assert!(wakes(&list, || hold = Hold::take(&list, &rid())));
        let hold = hold.unwrap();
        assert!(matches!(list.find(&rid()), Found::TakingUp));
        assert!(Hold::take_back(&list, &rid()).is_none());

        // Driven: the list hands out what the run task shares.
        let shared = shared();
        assert!(wakes(&list, || hold.drive(&shared)));
        assert!(matches!(list.find(&rid()), Found::Driven(found) if Rc::ptr_eq(&found, &shared)));
        assert!(Hold::take_back(&list, &rid()).is_none());
        assert!(Hold::take(&list, &rid()).is_none());

        // Put to rest with its permit.
        let permit = Permit(Rc::clone(&dropped));
        assert!(wakes(&list, || hold.rest(Box::new(permit))));
        assert!(matches!(list.find(&rid()), Found::Resting));
        assert!(Hold::take(&list, &rid()).is_none());
        assert_eq!(dropped.get(), 0);

        // Taken back out, with the permit in its type again.
        let mut taken = None;
        assert!(wakes(&list, || taken = Hold::take_back(&list, &rid())));
        let (hold, permit) = taken.unwrap();
        assert!(matches!(list.find(&rid()), Found::TakingUp));
        let permit = permit.downcast::<Permit>().unwrap();
        assert_eq!(dropped.get(), 0);
        // A permit of another type is not handed out as this one.
        let other: Box<dyn Any> = Box::new(7_u32);
        assert!(other.downcast::<Permit>().is_err());

        // At rest again, after a take-up that failed.
        assert!(wakes(&list, || hold.rest(permit)));
        assert!(matches!(list.find(&rid()), Found::Resting));
        assert_eq!(dropped.get(), 0);

        // Taken back and dropped: the run leaves the list, and the permit goes with its
        // holder, once.
        let (hold, permit) = Hold::take_back(&list, &rid()).unwrap();
        assert!(wakes(&list, || drop(hold)));
        assert!(matches!(list.find(&rid()), Found::Absent));
        assert_eq!(dropped.get(), 0);
        drop(permit);
        assert_eq!(dropped.get(), 1);
        drop(list);
        assert_eq!(dropped.get(), 1);
    }

    /// The request of a shared state: it is read from the state at the start, and a note of
    /// it wakes the run task.
    #[test]
    fn a_shared_state_knows_its_request_and_wakes_the_run_task() {
        let shared = shared();
        assert!(!shared.requested());
        assert!(!shared.ended());
        let mut woken = pin!(shared.woken());
        let mut context = Context::from_waker(Waker::noop());
        assert!(woken.as_mut().poll(&mut context).is_pending());
        shared.note_request();
        assert!(shared.requested());
        assert!(woken.as_mut().poll(&mut context).is_ready());
        shared.end();
        assert!(shared.ended());
    }
}
