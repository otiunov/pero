//! The order of steps: long chains, steps that the file names before what they need,
//! permits that are there together, and a failure beside a step that waits.

use pero_contracts::StepId;
use pero_contracts::state::{NotRunReason, RunStatus, StepStatus};
use pero_workflow::MAX_STEPS;

use super::support::{Bench, names, start};

/// A chain of `count` steps `s0`, `s1`, …: each needs the one before it.
fn chain(count: usize) -> String {
    let mut body = "steps:\n  - {id: s0, run: echo 0}\n".to_owned();
    for place in 1..count {
        body.push_str(&format!(
            "  - {{id: s{place}, run: echo {place}, needs: [s{}]}}\n",
            place - 1
        ));
    }
    body
}

/// Case 73, first half (O9): a chain of `MAX_STEPS` steps runs to its end, one step after
/// the other.
#[tokio::test(flavor = "local")]
async fn case_73_a_chain_of_max_steps_runs_to_its_end() {
    let bench = Bench::new(&chain(MAX_STEPS)).await;
    bench.launcher.auto(&[]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);

    let expected: Vec<String> = (0..MAX_STEPS).map(|place| format!("s{place}")).collect();
    assert_eq!(bench.launcher.launched(), expected);
    assert_eq!(bench.events.names().last().unwrap(), "run success");
}

/// Case 73, second half (O9, N1): a failure of the first step of the chain marks all
/// others, in the order of the file.
#[tokio::test(flavor = "local")]
async fn case_73_a_failure_of_the_first_step_marks_the_whole_chain() {
    let bench = Bench::new(&chain(MAX_STEPS)).await;
    bench.launcher.auto(&[("s0", 1)]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    assert_eq!(bench.launcher.launched(), ["s0"]);
    let mut expected: Vec<String> = (1..MAX_STEPS)
        .map(|place| format!("s{place} not_run"))
        .collect();
    expected.push("run failed".to_owned());
    assert_eq!(bench.events.after("s0 failed"), expected);
    let last = bench.step(&format!("s{}", MAX_STEPS - 1)).await;
    assert_eq!(
        last.not_run,
        Some(NotRunReason::StepFailed {
            step: StepId::new("s0").unwrap()
        })
    );
}

/// The file names a step before the step it needs, which the format allows.
const BACKWARDS: &str = "steps:\n  - {id: c, run: echo c, needs: [b]}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: a, run: echo a}\n";

/// N1: the steps that need a failed step are written in the order of the file, also when
/// the file names them before the step they need.
#[tokio::test(flavor = "local")]
async fn steps_written_before_what_they_need_become_not_run_in_the_order_of_the_file() {
    let bench = Bench::new(BACKWARDS).await;
    bench.launcher.auto(&[("a", 1)]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    assert_eq!(
        bench.events.after("a failed"),
        names(&["c not_run", "b not_run", "run failed"])
    );
    for step in ["c", "b"] {
        let state = bench.step(step).await;
        assert_eq!(state.status, StepStatus::NotRun);
        assert_eq!(
            state.not_run,
            Some(NotRunReason::StepFailed {
                step: StepId::new("a").unwrap()
            })
        );
        assert!(state.attempts.is_empty() && state.invocation.is_none());
    }
}

/// O2: the same file runs in the order of the dependencies when every step succeeds.
#[tokio::test(flavor = "local")]
async fn steps_written_before_what_they_need_run_after_it() {
    let bench = Bench::new(BACKWARDS).await;
    bench.launcher.auto(&[]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.launcher.launched(), ["a", "b", "c"]);
}

/// Case 78 (O5): permits that are there at the same moment start in the order of the file,
/// whatever the order in which the gate gave them.
#[tokio::test(flavor = "local")]
async fn case_78_permits_that_are_there_together_start_in_the_order_of_the_file() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c}\n",
    )
    .await;
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    gate.grant("run");
    bench.events.seen("ask c").await;
    assert_eq!(
        bench.events.after("run running"),
        names(&["ask a", "ask b", "ask c"])
    );

    // Nothing is polled between the three grants.
    gate.grant("c");
    gate.grant("a");
    gate.grant("b");
    bench.events.seen_times("c running", 2).await;
    assert_eq!(bench.launcher.launched(), ["a", "b", "c"]);
    assert_eq!(
        bench.events.after("ask c"),
        names(&[
            "a running",
            "start a",
            "a running",
            "b running",
            "start b",
            "b running",
            "c running",
            "start c",
            "c running",
        ])
    );

    for step in ["a", "b", "c"] {
        bench.launcher.end(step, 0);
    }
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
}

/// O5: the request for `x` is made after the request for `y`, because `x` needs `a`, and
/// `x` stands before `y` in the file. Both permits are there at the same moment: `x`
/// starts first.
#[tokio::test(flavor = "local")]
async fn a_later_request_for_an_earlier_step_starts_first_when_both_permits_are_there() {
    let bench = Bench::new(
        "steps:\n  - {id: x, run: echo x, needs: [a]}\n  - {id: y, run: echo y}\n  - {id: a, run: echo a}\n",
    )
    .await;
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    gate.grant("run");
    gate.grant("a");
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    bench.events.seen("ask x").await;
    let asked: Vec<String> = bench
        .events
        .names()
        .into_iter()
        .filter(|event| event.starts_with("ask "))
        .collect();
    assert_eq!(asked, names(&["ask run", "ask y", "ask a", "ask x"]));

    // Nothing is polled between the two grants.
    gate.grant("y");
    gate.grant("x");
    bench.events.seen_times("y running", 2).await;
    assert_eq!(bench.launcher.launched(), ["a", "x", "y"]);

    bench.launcher.end("x", 0);
    bench.launcher.end("y", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
}

/// N4: a step that waits for a step it needs is not marked when a step it does not need
/// fails, and it starts when what it needs has succeeded.
#[tokio::test(flavor = "local")]
async fn a_step_that_waits_for_what_it_needs_is_not_marked_by_another_failure() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c, needs: [b]}\n",
    )
    .await;
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("b running", 2).await;

    bench.launcher.end("a", 1);
    bench.events.seen("a failed").await;
    tokio::task::yield_now().await;
    assert_eq!(bench.events.names().last().unwrap(), "a failed");
    assert_eq!(bench.step("c").await.status, StepStatus::Waiting);

    bench.launcher.end("b", 0);
    bench.events.seen_times("c running", 2).await;
    bench.launcher.end("c", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    assert_eq!(
        bench.events.after("a failed"),
        names(&[
            "b success",
            "c running",
            "start c",
            "c running",
            "c success",
            "run failed",
        ])
    );
    assert_eq!(bench.step("c").await.status, StepStatus::Success);
}
