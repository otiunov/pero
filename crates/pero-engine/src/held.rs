//! The runs that an engine holds: those it drives, those it is adopting, and those that
//! rest in needs attention, each of which keeps its run permit here.
//!
//! The list is private to the crate. A run that rests costs one entry: its address and its
//! run permit, kept without its type, so the engine needs no bound on its gate for it.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use pero_contracts::api::RunRef;

/// The run permit of a run that rests, without its type. A run that is driven or being
/// adopted has none here: its run task holds it.
type Kept = Option<Box<dyn Any>>;

/// The list of one engine. Every clone of the engine shares it.
#[derive(Default)]
pub(crate) struct HeldRuns {
    runs: RefCell<Vec<(RunRef, Kept)>>,
}

impl HeldRuns {
    #[cfg(test)]
    pub(crate) fn holds(&self, run: &RunRef) -> bool {
        self.runs.borrow().iter().any(|(held, _)| held == run)
    }
}

/// One run in the list, from the moment it is noted. Dropping it takes the run out of the
/// list, unless it was put to rest: so a run whose task ends in any way, or whose adoption
/// ends with anything but a run task, leaves the list.
pub(crate) struct Hold {
    list: Rc<HeldRuns>,
    run: RunRef,
    /// The run permit of a run that rests from now on.
    resting: Option<Box<dyn Any>>,
}

impl Hold {
    /// Notes the run in the list. `None`: the list holds it already.
    pub(crate) fn take(list: &Rc<HeldRuns>, run: &RunRef) -> Option<Hold> {
        let mut runs = list.runs.borrow_mut();
        if runs.iter().any(|(held, _)| held == run) {
            return None;
        }
        runs.push((run.clone(), None));
        Some(Hold {
            list: Rc::clone(list),
            run: run.clone(),
            resting: None,
        })
    }

    /// The run rests in needs attention: it stays in the list with its run permit, until
    /// the list itself is dropped.
    pub(crate) fn rest(mut self, permit: Box<dyn Any>) {
        self.resting = Some(permit);
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let mut runs = self.list.runs.borrow_mut();
        match self.resting.take() {
            Some(permit) => {
                if let Some((_, kept)) = runs.iter_mut().find(|(held, _)| *held == self.run) {
                    *kept = Some(permit);
                }
            }
            // The entry of a run that does not rest holds no permit, so nothing of a gate
            // is dropped under the borrow.
            None => runs.retain(|(held, _)| *held != self.run),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::tests::support::{rid, run_of};

    struct Permit(Rc<Cell<u32>>);

    impl Drop for Permit {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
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
}
