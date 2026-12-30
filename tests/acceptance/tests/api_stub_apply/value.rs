//! Case 36: the stub as a value (specification, GE5; 154, V3 and V4).
//!
//! A stub that is made from the snapshot of another answers every request as that one does.
//! This is one of the rules under which two answers of the stub are compared with each other
//! (F2), and the only thing that the case says about the snapshot after commands that changed
//! the state: it is never compared with a seed that the test builds.

use std::sync::Arc;

use pero_api::stub::Stub;

use crate::support::{Answer, BOB, CAROL, ROOT, Started, assert_is, base, chain, show, start};
use crate::values::{NIGHTLY, YM2, YM2B};

#[test]
fn case_36_a_stub_made_from_a_snapshot_answers_as_the_stub_does() {
    let started = start(base());
    started.at(100);

    // An apply that creates, an apply that replaces, a pause, and a delete.
    for (what, answer) in [
        (
            "the apply of NIGHTLY",
            started.apply(BOB, "sandbox", NIGHTLY, Some(ROOT), None),
        ),
        (
            "the apply of YM2B",
            started.apply(CAROL, "sandbox", YM2B, None, None),
        ),
        (
            "the pause of nightly-load",
            started.pause(BOB, "sandbox", "nightly-load"),
        ),
        (
            "the delete of adhoc-report",
            started.delete(BOB, "sandbox", "adhoc-report"),
        ),
    ] {
        assert_eq!(answer.0, 200, "{what}: {}", show(&answer));
    }

    // The copy has the clock of the stub: the clones of a `ManualClock` share one time.
    let snapshot = started.snapshot();
    let copy = match Stub::new(snapshot.clone(), Arc::new(started.clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("the snapshot is refused as a seed: {}", chain(&error)),
    };
    let copy = Started {
        clock: started.clock.clone(),
        stub: copy,
        seed: snapshot,
    };
    assert!(
        copy.snapshot() == started.snapshot(),
        "the snapshot of the copy is not the snapshot of the stub"
    );

    let asked = |on: &Started| -> [Answer; 3] {
        [
            on.list(CAROL, None),
            on.call(CAROL, "daemon_status", "{}"),
            on.show(BOB, "sandbox", "nightly-load"),
        ]
    };
    for (what, (of_stub, of_copy)) in ["workflow_list", "daemon_status", "workflow_show"]
        .into_iter()
        .zip(asked(&started).iter().zip(&asked(&copy)))
    {
        assert_eq!(of_stub.0, 200, "{what}: {}", show(of_stub));
        assert_is(&format!("{what} on the copy"), of_copy, of_stub);
    }

    // A command that changes the state, on each of the two: an apply of a name that was
    // deleted. What the two answer is the same, whatever the model says about the version.
    started.at(200);
    let of_stub = started.apply(BOB, "sandbox", YM2, None, None);
    let of_copy = copy.apply(BOB, "sandbox", YM2, None, None);
    assert_eq!(of_stub.0, 200, "the apply of YM2: {}", show(&of_stub));
    assert_is("the apply of YM2 on the copy", &of_copy, &of_stub);
}
