//! Section 2 of the test cases, direct cases: general. The cases 1 to 4.

use std::pin::pin;

use pero_contracts::workflow::OnOverlap;
use pero_engine::Gate;

use crate::own::{
    allowed, gate, load, loads, max, open_gate, pools_of, ready, run_w, spaces_s, wf, workflow,
};
use crate::support::{demo, key};

/// Case 1: a new gate is held, holds nothing, and shows every pool of every space.
#[tokio::test(flavor = "local")]
async fn case_1_a_new_gate() {
    let s = spaces_s();
    let limits = gate(8, &s.spaces);

    assert!(!limits.is_open(), "a new gate is held");
    assert_eq!(limits.steps(), load(8, 0, 0));
    let of_prod = loads(&[
        ("db", load(2, 0, 0)),
        ("heavy", load(1, 0, 0)),
        ("shared", load(2, 0, 0)),
    ]);
    assert_eq!(pools_of(&limits, "prod"), of_prod);
    assert_eq!(pools_of(&limits, "dev"), of_prod);
    assert_eq!(
        pools_of(&limits, "own"),
        loads(&[
            ("db", load(1, 0, 0)),
            ("heavy", load(1, 0, 0)),
            ("shared", load(2, 0, 0)),
        ])
    );
    assert_eq!(
        pools_of(&limits, "solo"),
        loads(&[("shared", load(2, 0, 0))])
    );
    assert_eq!(
        pools_of(&limits, "ghost"),
        loads(&[]),
        "a space that is not configured has no pools"
    );
}

/// Case 2: `release` opens the gate, and the second call changes nothing.
#[tokio::test(flavor = "local")]
async fn case_2_release() {
    let s = spaces_s();
    let limits = gate(8, &s.spaces);
    assert!(!limits.is_open());

    limits.release();
    assert!(limits.is_open(), "after the first release()");
    limits.release();
    assert!(limits.is_open(), "after the second release()");
}

/// Case 3: a future that was never polled has asked nothing and holds nothing.
#[tokio::test(flavor = "local")]
async fn case_3_a_future_that_never_asked() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (first, second) = (run_w(1), run_w(2));
    let (one, a) = (wf(1), key("a"));

    let step = Box::pin(limits.step(&first, &a, None));
    let run = Box::pin(limits.run(&first, &one));
    drop(step);
    drop(run);
    assert_eq!(limits.steps(), load(1, 0, 0));

    let mut step = pin!(limits.step(&second, &a, None));
    let _step = ready("the second step request", step.as_mut());
    let mut run = pin!(limits.run(&second, &one));
    let _run = ready("the second run request", run.as_mut());
}

/// Case 4: a step permit, a run permit and a reservation are dropped after the last
/// `Rc<Limits>`, and nothing panics.
#[tokio::test(flavor = "local")]
async fn case_4_a_permit_and_a_reservation_outlive_the_gate() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (held, one, a) = (run_w(1), wf(1), key("a"));

    let step_permit = {
        let mut step = pin!(limits.step(&held, &a, None));
        ready("the step request", step.as_mut())
    };
    let run_permit = {
        let mut run = pin!(limits.run(&held, &one));
        ready("the run request", run.as_mut())
    };
    let reservation = allowed(
        "the reservation of demo/v",
        limits.reserve(&demo(), &workflow("v"), max(1), OnOverlap::Skip),
    );

    drop(limits);
    drop(step_permit);
    drop(run_permit);
    drop(reservation);
}
