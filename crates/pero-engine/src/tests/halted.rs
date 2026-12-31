//! A run that needs attention or is broken starts nothing more: a step that becomes ready
//! afterwards is not asked for, and a permit that is there for such a run is given back.
//!
//! In every scene the step that must not start would end at once if it started, and the
//! gate has its permit ready, so a wrong start ends the run and fails the comparison
//! instead of leaving the test waiting.

use pero_contracts::state::{RunStatus, StepStatus};

use super::support::{Bench, key, names, start};
use crate::RunError;

/// `c` needs only `b`; `a` stands beside them.
const BESIDE: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c, needs: [b]}\n";

/// L2, G5, A9: `a` is lost while `b` runs. `b` then succeeds, which would make `c` ready:
/// the gate is not asked for `c`, and `c` does not start.
#[tokio::test(flavor = "local")]
async fn a_step_that_becomes_ready_in_a_run_that_needs_attention_is_not_asked_for() {
    let bench = Bench::new(BESIDE).await;
    bench.launcher.at_once("c");
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    for what in ["run", "a", "b", "c"] {
        gate.grant(what);
    }
    bench.events.seen_times("b running", 2).await;

    bench.launcher.end_without("a");
    bench.events.seen("run needs_attention").await;
    bench.launcher.end("b", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);

    assert_eq!(
        bench.events.after("run needs_attention"),
        names(&["b success", "drop b", "drop run"])
    );
    assert_eq!(bench.events.count("ask c"), 0);
    assert_eq!(bench.launcher.launched(), ["a", "b"]);
    let c = bench.step("c").await;
    assert_eq!(c.status, StepStatus::Waiting);
    assert!(c.attempts.is_empty());
    assert_eq!(bench.run().await.status, RunStatus::NeedsAttention);
}

/// Z1 point 1, G5: the store refuses the end of `a`, so the run is broken while `b` runs.
/// `b` then succeeds, which would make `c` ready: the gate is not asked for `c`, and `c`
/// does not start.
#[tokio::test(flavor = "local")]
async fn a_step_that_becomes_ready_in_a_broken_run_is_not_asked_for() {
    let bench = Bench::new(BESIDE).await;
    bench.launcher.at_once("c");
    bench.store.refuse("a success");
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    for what in ["run", "a", "b", "c"] {
        gate.grant(what);
    }
    bench.events.seen_times("b running", 2).await;

    bench.launcher.end("a", 0);
    bench.events.seen("drop a").await;
    bench.launcher.end("b", 0);
    let error = run.end().await.unwrap_err();

    assert!(matches!(error, RunError::WriteStepState { step, .. } if step == key("a")));
    assert_eq!(
        bench.events.after("a success"),
        names(&["drop a", "b success", "drop b", "drop run"])
    );
    assert_eq!(bench.events.count("ask c"), 0);
    assert_eq!(bench.launcher.launched(), ["a", "b"]);
    assert_eq!(bench.step("c").await.status, StepStatus::Waiting);
    assert_eq!(bench.run().await.status, RunStatus::Running);
}

/// L2, Z1 point 1, E6, A8: the permit of `b` is granted in the same turn in which the end
/// of the lost attempt of `a` arrives. `b` does not start and its permit is dropped; the
/// permit of the lost attempt is dropped as well, before the run state is written.
#[tokio::test(flavor = "local")]
async fn a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing() {
    let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n").await;
    bench.launcher.at_once("b");
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    gate.grant("run");
    gate.grant("a");
    bench.events.seen_times("a running", 2).await;
    assert_eq!(bench.events.count("ask b"), 1);

    // Nothing is polled between the end of `a` and the grant for `b`.
    bench.launcher.end_without("a");
    gate.grant("b");
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);

    assert_eq!(
        bench.events.after("a lost"),
        names(&["drop a", "run needs_attention", "drop b", "drop run"])
    );
    assert_eq!(bench.launcher.launched(), ["a"]);
    let b = bench.step("b").await;
    assert_eq!(b.status, StepStatus::Waiting);
    assert!(b.attempts.is_empty());
}
