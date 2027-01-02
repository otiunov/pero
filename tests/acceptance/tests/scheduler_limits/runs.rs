//! Section 5 of the test cases, direct cases: runs of one workflow. The cases 23 to 27.

use std::pin::pin;

use pero_engine::Gate;

use crate::own::{load, open_gate, pending, ready, run, run_w, spaces_s, wf};

/// Case 23: one run at a time.
#[tokio::test(flavor = "local")]
async fn case_23_one_run_at_a_time() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, one) = (run_w(1), run_w(2), wf(1));

    let mut first = pin!(limits.run(&r1, &one));
    let mut second = pin!(limits.run(&r2, &one));
    let permit_1 = ready("R1", first.as_mut());
    pending("R2", second.as_mut());

    drop(permit_1);
    let _permit_2 = ready("R2 after the drop of R1", second.as_mut());
}

/// Case 24: two at a time.
#[tokio::test(flavor = "local")]
async fn case_24_two_at_a_time() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, r3, two) = (run_w(1), run_w(2), run_w(3), wf(2));

    let mut first = pin!(limits.run(&r1, &two));
    let mut second = pin!(limits.run(&r2, &two));
    let mut third = pin!(limits.run(&r3, &two));
    let _permit_1 = ready("R1", first.as_mut());
    let _permit_2 = ready("R2", second.as_mut());
    pending("R3", third.as_mut());
}

/// Case 25: workflows are apart, and a run takes no place of the global limit.
#[tokio::test(flavor = "local")]
async fn case_25_workflows_are_apart() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (demo_w, demo_v, prod_w) = (
        run("demo", "w", 1),
        run("demo", "v", 2),
        run("prod", "w", 3),
    );
    let one = wf(1);

    let mut first = pin!(limits.run(&demo_w, &one));
    let mut second = pin!(limits.run(&demo_v, &one));
    let mut third = pin!(limits.run(&prod_w, &one));
    let _demo_w = ready("the run of demo/w", first.as_mut());
    let _demo_v = ready("the run of demo/v", second.as_mut());
    let _prod_w = ready("the run of prod/w", third.as_mut());

    assert_eq!(limits.steps(), load(1, 0, 0));
}

/// Case 26: strict order within a workflow.
#[tokio::test(flavor = "local")]
async fn case_26_strict_order_within_a_workflow() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, r3) = (run_w(1), run_w(2), run_w(3));
    let (one, two) = (wf(1), wf(2));

    let mut first = pin!(limits.run(&r1, &one));
    let permit_1 = ready("R1", first.as_mut());
    let mut second = pin!(limits.run(&r2, &one));
    let mut third = pin!(limits.run(&r3, &two));
    pending("R2", second.as_mut());
    pending(
        "R3, although one place taken is fewer than its 2",
        third.as_mut(),
    );
    pending("R3, polled again", third.as_mut());
    pending("R2, polled again", second.as_mut());

    drop(permit_1);
    let _permit_3 = ready("R3 after the drop of R1", third.as_mut());
    let _permit_2 = ready("R2 after the drop of R1", second.as_mut());
}

/// Case 27, first order: the permit of R1 is dropped, then the future of R2, which was
/// served and not polled.
#[tokio::test(flavor = "local")]
async fn case_27_dropped_run_requests_the_permit_first() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, r3, one) = (run_w(1), run_w(2), run_w(3), wf(1));

    let mut first = pin!(limits.run(&r1, &one));
    let permit_1 = ready("R1", first.as_mut());
    let mut second = Box::pin(limits.run(&r2, &one));
    let mut third = pin!(limits.run(&r3, &one));
    pending("R2", second.as_mut());
    pending("R3", third.as_mut());

    drop(permit_1);
    drop(second);
    let _permit_3 = ready("R3", third.as_mut());
}

/// Case 27, second order: the future of R2 is dropped while it waits, then the permit of R1.
#[tokio::test(flavor = "local")]
async fn case_27_dropped_run_requests_the_future_first() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, r3, one) = (run_w(1), run_w(2), run_w(3), wf(1));

    let mut first = pin!(limits.run(&r1, &one));
    let permit_1 = ready("R1", first.as_mut());
    let mut second = Box::pin(limits.run(&r2, &one));
    let mut third = pin!(limits.run(&r3, &one));
    pending("R2", second.as_mut());
    pending("R3", third.as_mut());

    drop(second);
    drop(permit_1);
    let _permit_3 = ready("R3", third.as_mut());
}
