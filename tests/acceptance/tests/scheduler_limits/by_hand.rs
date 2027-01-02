//! Section 11.2 of the test cases: the opening, call by call. The cases 74 to 78.
//!
//! Each case stands on the setting H(n): one run, R, is adopted with the real engine, which
//! is the only way to a `StartedRun` for `Limits::adopted`. From then on the case awaits
//! nothing, so no task is polled and the run task of R never runs: the case itself makes the
//! gate calls of R, with `rid_ref()`, the key of `a` and the workflow it names.

use std::pin::pin;
use std::rc::Rc;
use std::task::Poll;

use pero_contracts::state::RunStatus;
use pero_contracts::workflow::OnOverlap;
use pero_engine::Gate;
use pero_scheduler::Limits;

use crate::adopt_kit::p1;
use crate::cancel_kit::{Cancelling, Rig};
use crate::own::{
    TWO, adopt_into, assert_busy, counting, gate, load, pending, poll_with, pools_of, ready,
    reserve_w, rig_engine, run, run_w, wf,
};
use crate::support::{ONE, key, rid_ref, workflow_of};

/// The setting H(n). The rig and the engine are kept for as long as the case lasts.
struct Held {
    limits: Rc<Limits>,
    _engine: Cancelling<Limits>,
    _rig: Rig,
}

/// H(n): the rig with `ONE` accepted; `p1()` alive; R, the run `RID`, seeded `running` with
/// an open attempt of `a`; a new engine with gate(n); `adopt` of R, the answer handed to
/// `adopted`; `release()`; `is_open()` is false.
async fn h(max_steps: u32) -> Held {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&p1());
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    let limits = gate(max_steps, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);
    adopt_into(&engine, &limits, &rid_ref()).await;
    limits.release();
    assert!(!limits.is_open(), "H(n): the gate is held for R");
    Held {
        limits,
        _engine: engine,
        _rig: rig,
    }
}

/// Case 74: no step is served inside the `run_again` that opens, and the place of that run
/// is taken first.
#[tokio::test(flavor = "local")]
async fn case_74_no_step_is_served_inside_the_run_again_that_opens() {
    let held = h(1).await;
    let limits = &held.limits;
    let (r, b_run, q) = (rid_ref(), run("demo", "other", 1), run_w(2));
    let (one, a) = (wf(1), key("a"));
    let (calls, waker) = counting();

    let mut b = pin!(limits.step(&b_run, &a, None));
    assert!(
        poll_with(b.as_mut(), &waker).is_pending(),
        "B on the held gate is Ready, and the case expects Pending"
    );
    let mut run_of_q = pin!(limits.run(&q, &one));
    pending("Gate::run of Q on the held gate", run_of_q.as_mut());
    assert_busy("reserve with Skip while R is awaited", limits, 1);

    let mut again = pin!(limits.run_again(&r, &one));
    let run_permit = ready("run_again of R", again.as_mut());
    assert!(limits.is_open(), "the run_again of R opens the gate");
    assert_eq!(limits.steps(), load(1, 0, 1));
    assert!(
        calls.count() >= 1,
        "the waker of B was called {} times after the run_again that opens",
        calls.count()
    );
    pending(
        "Gate::run of Q, the place of R being taken first",
        run_of_q.as_mut(),
    );

    let mut step_again = pin!(limits.step_again(&r, &a, None));
    let step_permit = ready("step_again of R for a", step_again.as_mut());
    assert_eq!(limits.steps(), load(1, 1, 1));
    assert!(
        poll_with(b.as_mut(), &waker).is_pending(),
        "B is Ready while the attempt of R holds the place"
    );
    assert_eq!(limits.steps(), load(1, 1, 1));

    drop(step_permit);
    assert_eq!(limits.steps(), load(1, 1, 0));
    let Poll::Ready(permit_of_b) = poll_with(b.as_mut(), &waker) else {
        panic!("B is Pending after the drop of the step permit of R");
    };

    drop(run_permit);
    let _run_permit_of_q = ready("Gate::run of Q after the drop of R", run_of_q.as_mut());

    drop(permit_of_b);
    assert_eq!(limits.steps(), load(1, 0, 0));
}

/// Case 75, first form: a waiting request that is polled makes the pass, and the pass
/// serves B, which came first.
#[tokio::test(flavor = "local")]
async fn case_75_a_waiting_request_that_is_polled_makes_the_pass() {
    let held = h(1).await;
    let limits = &held.limits;
    let (r, b_run, c_run) = (rid_ref(), run("demo", "other", 1), run("demo", "other", 2));
    let (one, a) = (wf(1), key("a"));

    let mut b = pin!(limits.step(&b_run, &a, None));
    let mut c = pin!(limits.step(&c_run, &a, None));
    pending("B on the held gate", b.as_mut());
    pending("C on the held gate", c.as_mut());

    let mut again = pin!(limits.run_again(&r, &one));
    let _run_permit = ready("run_again of R", again.as_mut());
    assert_eq!(limits.steps(), load(1, 0, 2));

    pending("C, whose poll serves B", c.as_mut());
    assert_eq!(limits.steps(), load(1, 1, 1));
    let _permit_of_b = ready("B", b.as_mut());
}

/// Case 75, second form: the request that is polled is served in that poll.
#[tokio::test(flavor = "local")]
async fn case_75_a_waiting_request_is_served_in_the_poll_that_makes_the_pass() {
    let held = h(1).await;
    let limits = &held.limits;
    let (r, b_run) = (rid_ref(), run("demo", "other", 1));
    let (one, a) = (wf(1), key("a"));

    let mut b = pin!(limits.step(&b_run, &a, None));
    pending("B on the held gate", b.as_mut());

    let mut again = pin!(limits.run_again(&r, &one));
    let _run_permit = ready("run_again of R", again.as_mut());
    assert_eq!(limits.steps(), load(1, 0, 1));

    let _permit_of_b = ready("B, in the poll that makes the pass", b.as_mut());
    assert_eq!(limits.steps(), load(1, 1, 0));
}

/// Case 76: a new request makes the pass, and does not overtake.
#[tokio::test(flavor = "local")]
async fn case_76_a_new_request_makes_the_pass_and_does_not_overtake() {
    let held = h(1).await;
    let limits = &held.limits;
    let (r, b_run, c_run) = (rid_ref(), run("demo", "other", 1), run("demo", "other", 2));
    let (one, a) = (wf(1), key("a"));

    let mut b = pin!(limits.step(&b_run, &a, None));
    pending("B on the held gate", b.as_mut());

    let mut again = pin!(limits.run_again(&r, &one));
    let _run_permit = ready("run_again of R", again.as_mut());

    let mut c = pin!(limits.step(&c_run, &a, None));
    pending("C, which asks after the opening", c.as_mut());
    assert_eq!(limits.steps(), load(1, 1, 1));
    let _permit_of_b = ready("B", b.as_mut());
}

/// Case 77: a freed place makes the pass; a free place alone does not.
#[tokio::test(flavor = "local")]
async fn case_77_a_freed_place_makes_the_pass_a_free_place_alone_does_not() {
    let held = h(2).await;
    let limits = &held.limits;
    let (r, x, b_run) = (
        rid_ref(),
        run("demo", "unnamed", 1),
        run("demo", "other", 2),
    );
    let (one, a) = (wf(1), key("a"));

    let mut of_x = pin!(limits.step_again(&x, &a, None));
    let permit_of_x = ready("step_again of X", of_x.as_mut());
    let mut b = pin!(limits.step(&b_run, &a, None));
    pending("B on the held gate", b.as_mut());
    assert_eq!(limits.steps(), load(2, 1, 1));

    let mut again = pin!(limits.run_again(&r, &one));
    let _run_permit = ready("run_again of R", again.as_mut());
    assert!(limits.is_open(), "the run_again of R opens the gate");
    assert_eq!(
        limits.steps(),
        load(2, 1, 1),
        "B still waits, although a place is free"
    );

    drop(permit_of_x);
    assert_eq!(limits.steps(), load(2, 1, 0));
    let _permit_of_b = ready("B", b.as_mut());
}

/// Case 78: only a step request or a freed step place makes the pass.
#[tokio::test(flavor = "local")]
async fn case_78_only_a_step_request_or_a_freed_step_place_makes_the_pass() {
    let held = h(3).await;
    let limits = &held.limits;
    let (r, b_run, q, unnamed) = (rid_ref(), run("demo", "other", 1), run_w(2), run_w(3));
    let (two, a, b_key) = (workflow_of(TWO), key("a"), key("b"));

    let mut b = pin!(limits.step(&b_run, &a, None));
    pending("B on the held gate", b.as_mut());

    let mut again = pin!(limits.run_again(&r, &two));
    let _run_permit = ready("run_again of R", again.as_mut());
    assert_eq!(limits.steps(), load(3, 0, 1));

    let mut first = pin!(limits.step_again(&r, &a, None));
    let _permit_of_a = ready("step_again of R for a", first.as_mut());
    assert_eq!(limits.steps(), load(3, 1, 1));

    let mut second = pin!(limits.step_again(&r, &b_key, None));
    let _permit_of_b_key = ready("step_again of R for b", second.as_mut());
    assert_eq!(limits.steps(), load(3, 2, 1));

    let mut run_of_q = pin!(limits.run(&q, &two));
    let run_permit_of_q = ready("Gate::run of Q", run_of_q.as_mut());
    assert_eq!(limits.steps(), load(3, 2, 1), "after Gate::run of Q");

    drop(run_permit_of_q);
    assert_eq!(
        limits.steps(),
        load(3, 2, 1),
        "after the drop of the run permit of Q"
    );

    let mut of_unnamed = pin!(limits.run_again(&unnamed, &two));
    let _run_permit_of_unnamed = ready("run_again of a run that nobody named", of_unnamed.as_mut());
    assert_eq!(
        limits.steps(),
        load(3, 2, 1),
        "after run_again of a run that nobody named"
    );

    assert!(limits.is_open());
    drop(pools_of(limits, "demo"));
    drop(reserve_w(limits, 2, OnOverlap::Skip));
    assert_eq!(
        limits.steps(),
        load(3, 2, 1),
        "after is_open(), pools_of and reserve"
    );

    let _permit_of_b = ready("B", b.as_mut());
    assert_eq!(limits.steps(), load(3, 3, 0));
}
