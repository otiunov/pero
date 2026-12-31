//! Case 46: the other interfaces of the store and the places do not see each other
//! (specification, section 8.9, CN1 to CN3; section 10).
//!
//! `list_active` and `read_run_state` of the case are `RunStore::active_runs` and
//! `RunStore::run_state` (design review 1, finding 3). The run list that CN2 names,
//! `HistoryStore::list_runs`, is taken beside the five answers of the case.

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunState, RunStatus};
use pero_state::{
    FileStore, HistoryStore, OldRuns, OldRunsQuery, PruneStore, RunQuery, RunRemoval, RunScope,
    RunStanding, RunStore,
};

use crate::support::{Seen, Tmp, c, made, plus, ready, remove, run_of, swept, t0, write};

/// The answers of the neighbours that case 46 takes twice.
#[derive(Debug, PartialEq)]
struct Answers {
    /// `RunStore::active_runs()`.
    active: Vec<RunRef>,
    /// `RunStore::run_state(r(0))`.
    state: Option<RunState>,
    /// `PruneStore::old_runs` without `after` and with the limit 100.
    old: OldRuns,
    /// `PruneStore::run_standing(r(0))`.
    standing: RunStanding,
    /// `PruneStore::runs_size()`, in its `bytes` and its `entries`.
    size: (u64, u64),
    /// `HistoryStore::list_runs` for the workflow, as it prints itself.
    listed: String,
}

/// Takes the answers, each of which must be `Ok`.
fn answers(store: &FileStore, r0: &RunRef) -> Answers {
    let active = match ready(store.active_runs()) {
        Ok(active) => active,
        Err(error) => panic!("active_runs failed: {error:?}"),
    };
    let state = match ready(store.run_state(r0)) {
        Ok(state) => state,
        Err(error) => panic!("run_state failed: {error:?}"),
    };
    let query = OldRunsQuery {
        after: None,
        limit: 100,
    };
    let old = match ready(store.old_runs(&query)) {
        Ok(old) => old,
        Err(error) => panic!("old_runs failed: {error:?}"),
    };
    let standing = match ready(store.run_standing(r0)) {
        Ok(standing) => standing,
        Err(error) => panic!("run_standing failed: {error:?}"),
    };
    let size = match ready(store.runs_size()) {
        Ok(size) => (size.bytes, size.entries),
        Err(error) => panic!("runs_size failed: {error:?}"),
    };
    let query = RunQuery {
        scope: RunScope::Workflow {
            space: r0.space.clone(),
            workflow: r0.workflow.clone(),
        },
        active_only: false,
        after: None,
        limit: 50,
    };
    let listed = match ready(store.list_runs(&query)) {
        Ok(page) => format!("{page:?}"),
        Err(error) => panic!("list_runs failed: {error:?}"),
    };
    Answers {
        active,
        state,
        old,
        standing,
        size,
        listed,
    }
}

/// The part of `TMP` is as it was.
#[track_caller]
fn assert_same(before: &Seen, after: &Seen, what: &str) {
    assert!(
        before == after,
        "{what} changed {:?}",
        before.differences(after)
    );
}

#[test]
fn case_46_the_runs_and_the_places_do_not_see_each_other() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (r0, r1) = (run_of(c(0)), run_of(c(1)));
    made(&store, &r0, RunStatus::Success);
    made(&store, &r1, RunStatus::Running);
    let later = plus(t0(), 30 * 24 * 3_600);

    // The answers without a place.
    let without = answers(&store, &r0);
    assert_eq!(without.active, vec![r1.clone()]);
    assert_eq!(
        without.state.as_ref().map(|state| state.status),
        Some(RunStatus::Success)
    );
    assert_eq!(without.old.runs, [r0.clone(), r1.clone()]);

    // The same answers with two places of the value, a leftover place and a parked folder,
    // two of them with the ids of the two runs.
    tmp.placed(&store, &c(0));
    tmp.placed(&store, &c(1));
    tmp.filled(&c(2));
    write(&format!("{}/file.txt", tmp.parked(&c(3))), b"old");
    let with = answers(&store, &r0);
    assert_eq!(without, with);

    // The cleanup of the runs changes no path below `COMMANDS`.
    let places = tmp.seen().only("data/commands");
    let sweep = match ready(store.sweep_leftovers(later)) {
        Ok(sweep) => sweep,
        Err(error) => panic!("sweep_leftovers failed: {error:?}"),
    };
    assert_eq!(
        (sweep.parked, sweep.temporary, sweep.failed),
        (0, 0, 0),
        "{sweep:?}"
    );
    match ready(store.remove_run(&r0, later)) {
        Ok(RunRemoval::Removed { .. }) => {}
        other => panic!("remove_run gave {other:?}"),
    }
    assert_same(
        &places,
        &tmp.seen().only("data/commands"),
        "the cleanup of the runs",
    );

    // The removal of a place and the sweep of the places change nothing beside `COMMANDS`.
    let beside = tmp.seen().without("data/commands");
    match remove(&store, &c(0)) {
        Ok(true) => {}
        other => panic!("remove_command gave {other:?}"),
    }
    let sweep = swept(&store);
    assert_eq!((sweep.removed, sweep.in_use), (2, 1), "{sweep:?}");
    assert_same(
        &beside,
        &tmp.seen().without("data/commands"),
        "the removal and the sweep of the places",
    );
}
