//! The parts of the take-up and of a close that is taken up which need no run task: each
//! test calls a function over a workflow and a list of states and compares its answer.

use pero_contracts::state::{StateFile, StepState, StepStatus};
use pero_contracts::workflow::Workflow;

use super::*;
use crate::tests::support::{HEAD, at, key, rid, t0};

fn workflow(body: &str) -> Workflow {
    pero_workflow::check_bytes(format!("{HEAD}{body}").as_bytes())
        .result
        .unwrap()
}

fn state(x: &str, status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: rid().run_id,
        step: key(x),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

fn with_open(mut state: StepState) -> StepState {
    state.attempts.push(open(1, t0()));
    state
}

fn with_ended(mut state: StepState) -> StepState {
    let mut attempt = open(1, t0());
    attempt.ended_at = Some(at(1));
    state.attempts.push(attempt);
    state
}

/// The marks of a take-up as the places of the steps and the ids that they name.
fn marks(body: &str, steps: &[StepState]) -> Vec<(usize, String)> {
    let workflow = workflow(body);
    let graph = Graph::new(&workflow, steps);
    unmarked_after_failures(&graph, steps)
        .into_iter()
        .map(|(index, failed)| (index, failed.as_str().to_owned()))
        .collect()
}

const CHAIN: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c, needs: [b]}\n";
const JOIN: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c, needs: [a, b]}\n";

/// Case 52: a chain.
#[test]
fn case_52_a_chain_behind_a_failed_step_is_marked_in_the_order_of_the_file() {
    let steps = [
        with_ended(state("a", StepStatus::Failed)),
        state("b", StepStatus::Waiting),
        state("c", StepStatus::Waiting),
    ];
    assert_eq!(
        marks(CHAIN, &steps),
        vec![(1, "a".to_owned()), (2, "a".to_owned())]
    );
    // Nothing failed: nothing is marked.
    let steps = [
        with_ended(state("a", StepStatus::Success)),
        state("b", StepStatus::Waiting),
        state("c", StepStatus::Waiting),
    ];
    assert!(marks(CHAIN, &steps).is_empty());
}

/// Case 52: two failed steps that one step needs.
#[test]
fn case_52_a_step_names_the_first_of_two_failed_steps_and_is_marked_once() {
    let steps = [
        with_ended(state("a", StepStatus::Failed)),
        with_ended(state("b", StepStatus::Failed)),
        state("c", StepStatus::Waiting),
    ];
    assert_eq!(marks(JOIN, &steps), vec![(2, "a".to_owned())]);
    // With only the second one failed, it is the one that is named.
    let steps = [
        with_ended(state("a", StepStatus::Success)),
        with_ended(state("b", StepStatus::Failed)),
        state("c", StepStatus::Waiting),
    ];
    assert_eq!(marks(JOIN, &steps), vec![(2, "b".to_owned())]);
}

/// Case 52: a step that is already `not_run`, and a step with an attempt.
#[test]
fn case_52_a_step_that_is_marked_or_has_an_attempt_is_left_as_it_is() {
    let steps = [
        with_ended(state("a", StepStatus::Failed)),
        state("b", StepStatus::NotRun),
        state("c", StepStatus::Waiting),
    ];
    assert_eq!(marks(CHAIN, &steps), vec![(2, "a".to_owned())]);

    // A step that waits with an attempt is not one that never started.
    let steps = [
        with_ended(state("a", StepStatus::Failed)),
        with_ended(state("b", StepStatus::Waiting)),
        with_open(state("c", StepStatus::Running)),
    ];
    assert!(marks(CHAIN, &steps).is_empty());

    // Every other status is left alone as well.
    for status in [
        StepStatus::Success,
        StepStatus::Reused,
        StepStatus::Failed,
        StepStatus::Lost,
        StepStatus::WaitingForRetry,
    ] {
        let steps = [
            with_ended(state("a", StepStatus::Failed)),
            state("b", status),
            state("c", StepStatus::NotRun),
        ];
        assert!(marks(CHAIN, &steps).is_empty(), "{status}");
    }
}

/// TU8: a need is met by a step that succeeded or is reused, counted from the states that
/// the run task starts with.
#[test]
fn a_need_is_met_by_success_and_by_reused() {
    let workflow = workflow(JOIN);
    let unmet = |a: StepStatus, b: StepStatus| {
        let steps = [
            state("a", a),
            state("b", b),
            state("c", StepStatus::Waiting),
        ];
        Graph::new(&workflow, &steps).unmet
    };
    assert_eq!(
        unmet(StepStatus::Waiting, StepStatus::Waiting),
        vec![0, 0, 2]
    );
    assert_eq!(
        unmet(StepStatus::Success, StepStatus::Waiting),
        vec![0, 0, 1]
    );
    assert_eq!(
        unmet(StepStatus::Reused, StepStatus::Success),
        vec![0, 0, 0]
    );
    for status in [
        StepStatus::Running,
        StepStatus::WaitingForRetry,
        StepStatus::Failed,
        StepStatus::Lost,
        StepStatus::NotRun,
    ] {
        assert_eq!(unmet(status, StepStatus::Reused), vec![0, 0, 1], "{status}");
    }
    // The states of a run that was just created are all `waiting`: every need counts.
    let graph = Graph::new(&workflow, &[]);
    assert_eq!(graph.unmet, vec![0, 0, 2]);
    assert_eq!(graph.dependents, vec![vec![2], vec![2], vec![]]);
}

/// Case 53: whether an entry is due.
#[test]
fn case_53_an_entry_is_due_without_a_state_and_without_an_attempt() {
    let entries = [
        state("on_failure.0", StepStatus::Waiting),
        with_open(state("on_failure.1", StepStatus::Running)),
        with_ended(state("always.0", StepStatus::Success)),
    ];
    // No state.
    assert!(entry_is_due(&[], &key("on_failure.0")));
    assert!(entry_is_due(&entries, &key("on_failure.2")));
    assert!(entry_is_due(&entries, &key("on_success.0")));
    // A state without an attempt.
    assert!(entry_is_due(&entries, &key("on_failure.0")));
    // A state with an open attempt, and one with an ended attempt.
    assert!(!entry_is_due(&entries, &key("on_failure.1")));
    assert!(!entry_is_due(&entries, &key("always.0")));
}

/// Case 53: whether a list has fired.
#[test]
fn case_53_a_list_has_fired_when_an_entry_of_it_has_a_state() {
    // A list with no state.
    assert!(!list_has_fired(&[], CommandList::NotifyFailed));
    // With one state, also one that has no attempt yet.
    let entries = [state("notify_failed.0", StepStatus::Waiting)];
    assert!(list_has_fired(&entries, CommandList::NotifyFailed));
    let entries = [with_ended(state("notify_failed.1", StepStatus::Success))];
    assert!(list_has_fired(&entries, CommandList::NotifyFailed));
    // With a state of another list only.
    let entries = [
        with_ended(state("on_failure.0", StepStatus::Success)),
        with_ended(state("notify_recovered.0", StepStatus::Success)),
    ];
    assert!(!list_has_fired(&entries, CommandList::NotifyFailed));
    assert!(list_has_fired(&entries, CommandList::NotifyRecovered));
}

/// An open attempt is the last attempt of a state when it has no end.
#[test]
fn only_the_last_attempt_of_a_state_can_be_open() {
    assert!(open_attempt(&state("a", StepStatus::Waiting)).is_none());
    assert!(open_attempt(&with_ended(state("a", StepStatus::Success))).is_none());
    assert!(open_attempt(&with_open(state("a", StepStatus::Running))).is_some());
    let mut twice = with_ended(state("a", StepStatus::Running));
    twice.attempts.push(open(2, at(2)));
    assert_eq!(open_attempt(&twice).map(|attempt| attempt.number), Some(2));
    // An open attempt that is not the last one is no open attempt of the state.
    let mut odd = with_open(state("a", StepStatus::Failed));
    let mut ended = open(2, at(2));
    ended.ended_at = Some(at(3));
    odd.attempts.push(ended);
    assert!(open_attempt(&odd).is_none());
}
