//! The calls of the cases 8, 10, 36 and 45 with their answers. Each of these cases runs them
//! in its own test, and case 5 runs them again over a data root whose `runs` and `active`
//! are plain files.

use pero_state::{Acceptance, FileStore, Removal, WorkflowStore};

use crate::support::{
    RB, Tmp, Y1, Y2, alice, apply, apply_from, bob, bytes_of, changed, copy, json, last,
    last_interval, names, pair, paused, paused_state, ready, rec_v1, rec_v2, record, sp, t, wf,
};

/// The calls of case 8 on a store in which the workflow does not exist: the first accept,
/// and the reads after it.
pub fn calls_of_case_8(store: &FileStore) {
    let acceptance = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();

    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: rec_v1(),
            damaged: None,
        }
    );
    assert_eq!(record(store), Some(rec_v1()));
    assert_eq!(copy(store), Some(pair(rec_v1(), Y1)));
    assert_eq!(names(store, "team"), ["portal-export"]);
}

/// The call of case 10 on `V1`: the second version, from the clone of Bob.
pub fn call_of_case_10(store: &FileStore) {
    let acceptance = ready(store.accept_workflow(&apply_from(Y2, 1, bob(), RB), None)).unwrap();

    assert_eq!(
        acceptance,
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec_v2(),
            damaged: None,
        }
    );
}

/// The calls of case 45 on a workflow that exists and has neither of the two documents.
pub fn calls_of_case_45(tmp: &Tmp, store: &FileStore) {
    assert_eq!(paused_state(store), None);
    assert_eq!(last_interval(store), None);

    for state in [paused(true, 1, alice()), paused(false, 2, bob())] {
        let before = tmp.tree();
        ready(store.write_paused_state(&state)).unwrap();
        assert_eq!(
            changed(&before, &tmp.tree()),
            [tmp.name(&tmp.paused())],
            "{state:?}"
        );
        assert_eq!(bytes_of(&tmp.paused()), json(&state));
        assert_eq!(paused_state(store), Some(state));
    }
    assert_eq!(last_interval(store), None);

    for interval in [last(0, 1), last(1, 2)] {
        let before = tmp.tree();
        ready(store.write_last_interval(&interval)).unwrap();
        assert_eq!(
            changed(&before, &tmp.tree()),
            [tmp.name(&tmp.last())],
            "{interval:?}"
        );
        assert_eq!(bytes_of(&tmp.last()), json(&interval));
        assert_eq!(last_interval(store), Some(interval));
    }
    assert_eq!(paused_state(store), Some(paused(false, 2, bob())));
}

/// The removal of case 36 on a workflow whose record is that of `V2`.
pub fn removal_of_case_36(store: &FileStore) {
    let removal = ready(store.remove_workflow(&sp(), &wf(), t(3), &bob())).unwrap();

    assert_eq!(removal, Removal::Removed(rec_v2()));
}
