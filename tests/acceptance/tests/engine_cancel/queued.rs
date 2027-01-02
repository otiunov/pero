//! The cases 36 and 37: a run that is queued.

use pero_contracts::state::RunStatus;

use crate::kit::{Rig, asked, assert_cancelled, cancel_of, requested, start_run};
use crate::support::{CHAIN, names, rid_ref, run_state};

// ------------------------------------------------------------------ case 36

/// `W` with the gate by hand; the run is started and `ask run` was seen; `cancel`, at
/// T0 + `secs` s where the case gives a time. What case 36 expects is asserted, for a
/// workflow with these steps. The rig is given back for what a case adds.
pub async fn a_run_that_waits_for_its_place(body: &str, steps: &[&str], secs: Option<u64>) -> Rig {
    let rig = Rig::accepted(body).await;
    let engine = rig.engine().with_gate(rig.gate_by_hand());
    let run = start_run(&engine).await;
    rig.fx.seen("ask run").await;

    let answer = match secs {
        Some(secs) => rig.cancel_at(&engine, secs).await,
        None => cancel_of(&engine, &rid_ref()).await,
    };

    assert_eq!(asked(answer).status, RunStatus::Queued);
    let recorded = secs.unwrap_or(0);
    match secs {
        Some(secs) => rig.ends_cancelled_at(run, secs, &[recorded]).await,
        None => rig.ends_cancelled(run, &[recorded]).await,
    }
    rig.fx.settle().await;

    let mut expected = names(&["run queued", "drop ask run"]);
    expected.extend(steps.iter().map(|step| format!("{step} not_run")));
    expected.push("run cancelled".to_owned());
    // So there is no `run running`, no `grant`, no `drop run`, no `ask a` and no `fetch`.
    assert_eq!(rig.merged_after("ask run", 1), expected);
    // The state of `run queued` holds the request.
    let queued = requested(run_state(RunStatus::Queued, None), &[recorded]);
    assert_eq!(rig.fx.run_writes().first(), Some(&queued));
    assert_eq!(rig.fx.launched_steps(), names(&[]));
    rig
}

#[tokio::test(flavor = "local")]
async fn case_36_a_run_that_waits_for_its_place() {
    a_run_that_waits_for_its_place(CHAIN, &["a", "b", "c"], Some(10)).await;
}

// ------------------------------------------------------------------ case 37

#[tokio::test(flavor = "local")]
async fn case_37_a_cancel_before_the_run_task_has_run() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_by_hand());
    let run = start_run(&engine).await;

    // Nothing is awaited between the answer of `start_run` and the call, and nothing between
    // its answer and the read of the list.
    let answer = rig.cancel_at(&engine, 0).await;
    let at_the_answer = rig.fx.names();

    asked(answer);
    assert!(
        !at_the_answer.contains(&"ask run".to_owned()),
        "{at_the_answer:?}"
    );
    rig.ends_cancelled(run, &[0]).await;
    rig.fx.settle().await;
    assert_eq!(rig.fx.count("ask run"), 0, "{:?}", rig.fx.names());
    for step in ["a", "b", "c"] {
        assert_cancelled(&rig.stored(step).await);
    }
}
