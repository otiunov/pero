//! Section 6 of the test cases, direct cases: what a restart found, and the held gate. The
//! cases 28 to 33.

use std::pin::pin;

use pero_engine::Gate;

use crate::own::{
    gate, load, open_gate, pending, pool, pool_load, ready, run, run_w, spaces_s, wf,
};
use crate::support::key;

/// Case 28: `run_again` never waits.
#[tokio::test(flavor = "local")]
async fn case_28_run_again_never_waits() {
    let s = spaces_s();
    let limits = gate(8, &s.spaces);
    let (r1, r2, r3, one) = (run_w(1), run_w(2), run_w(3), wf(1));

    let mut first = pin!(limits.run_again(&r1, &one));
    let permit_1 = ready("run_again of R1, on the held gate", first.as_mut());

    limits.release();
    let mut second = pin!(limits.run_again(&r2, &one));
    let permit_2 = ready("run_again of R2, above the limit", second.as_mut());

    let mut third = pin!(limits.run(&r3, &one));
    pending("Gate::run of R3", third.as_mut());

    drop(permit_1);
    pending("R3 after the drop of R1", third.as_mut());
    drop(permit_2);
    let _permit_3 = ready("R3 after the drop of R2", third.as_mut());
}

/// Case 29: `step_again` never waits.
#[tokio::test(flavor = "local")]
async fn case_29_step_again_never_waits() {
    let s = spaces_s();
    let limits = gate(1, &s.spaces);
    let (ra, rb, rc) = (
        run("demo", "a", 1),
        run("demo", "b", 2),
        run("demo", "c", 3),
    );
    let step = key("s");

    let mut a = pin!(limits.step_again(&ra, &step, None));
    let permit_a = ready("step_again of A, on the held gate", a.as_mut());

    limits.release();
    let mut b = pin!(limits.step_again(&rb, &step, None));
    let permit_b = ready("step_again of B, above the limit", b.as_mut());
    assert_eq!(limits.steps(), load(1, 2, 0));

    let mut c = pin!(limits.step(&rc, &step, None));
    pending("Gate::step of C", c.as_mut());

    drop(permit_a);
    pending("C after the drop of A", c.as_mut());
    drop(permit_b);
    let _permit_c = ready("C after the drop of B", c.as_mut());
}

/// Case 30: `step_again` with a pool.
#[tokio::test(flavor = "local")]
async fn case_30_step_again_with_a_pool() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, r3) = (
        run("prod", "a", 1),
        run("prod", "b", 2),
        run("prod", "c", 3),
    );
    let (step, heavy, unknown) = (key("s"), pool("heavy"), pool("nowhere"));

    let mut first = pin!(limits.step(&r1, &step, Some(&heavy)));
    let _first = ready("Gate::step with heavy", first.as_mut());
    let mut second = pin!(limits.step_again(&r2, &step, Some(&heavy)));
    let _second = ready("step_again with heavy", second.as_mut());
    let mut third = pin!(limits.step_again(&r3, &step, Some(&unknown)));
    let _third = ready(
        "step_again with a pool that prod does not have",
        third.as_mut(),
    );

    assert_eq!(pool_load(&limits, "prod", "heavy"), load(1, 2, 0));
    assert_eq!(limits.steps(), load(8, 3, 0));
}

/// Case 31: a held gate admits nothing.
#[tokio::test(flavor = "local")]
async fn case_31_a_held_gate_admits_nothing() {
    let s = spaces_s();
    let limits = gate(8, &s.spaces);
    let (r1, r2, one, step) = (run_w(1), run("demo", "v", 2), wf(1), key("s"));

    let mut run_request = pin!(limits.run(&r1, &one));
    let mut step_request = pin!(limits.step(&r2, &step, None));
    pending("Gate::run on the held gate", run_request.as_mut());
    pending("Gate::step on the held gate", step_request.as_mut());
    assert_eq!(limits.steps(), load(8, 0, 1));

    limits.release();
    assert_eq!(
        limits.steps(),
        load(8, 1, 0),
        "after release(), before any poll"
    );
    let _step = ready("Gate::step after release()", step_request.as_mut());
    let _run = ready("Gate::run after release()", run_request.as_mut());
}

/// Case 32: the order of arrival is kept through the opening.
#[tokio::test(flavor = "local")]
async fn case_32_the_order_of_arrival_is_kept_through_the_opening() {
    let s = spaces_s();
    let limits = gate(1, &s.spaces);
    let (rb, rc, step) = (run("demo", "b", 1), run("demo", "c", 2), key("s"));

    let mut b = pin!(limits.step(&rb, &step, None));
    let mut c = pin!(limits.step(&rc, &step, None));
    pending("B on the held gate", b.as_mut());
    pending("C on the held gate", c.as_mut());

    limits.release();
    pending("C after release()", c.as_mut());
    let _b = ready("B after release()", b.as_mut());
}

/// Case 33: what already runs is counted before anything new is admitted.
#[tokio::test(flavor = "local")]
async fn case_33_what_already_runs_is_counted_before_anything_new() {
    let s = spaces_s();
    let limits = gate(1, &s.spaces);
    let (q, r, one, step) = (run_w(1), run_w(2), wf(1), key("a"));

    let mut run_of_q = pin!(limits.run(&q, &one));
    let mut step_of_q = pin!(limits.step(&q, &step, None));
    pending("Gate::run of Q on the held gate", run_of_q.as_mut());
    pending("Gate::step of Q on the held gate", step_of_q.as_mut());

    let mut run_of_r = pin!(limits.run_again(&r, &one));
    let run_permit_of_r = ready("run_again of R", run_of_r.as_mut());
    let mut step_of_r = pin!(limits.step_again(&r, &step, None));
    let step_permit_of_r = ready("step_again of R", step_of_r.as_mut());

    limits.release();
    pending("Gate::run of Q while R holds", run_of_q.as_mut());
    pending("Gate::step of Q while R holds", step_of_q.as_mut());

    drop(step_permit_of_r);
    drop(run_permit_of_r);
    let _run_of_q = ready("Gate::run of Q after the drops", run_of_q.as_mut());
    let _step_of_q = ready("Gate::step of Q after the drops", step_of_q.as_mut());
}
