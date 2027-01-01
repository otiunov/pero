//! The close of a run that comes to need attention: the cases 12, 13 and 28 (specification,
//! CL2, CL4, CV2, CG3 and NF1).

use std::rc::Rc;

use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_engine::DETAIL_NO_RESULT;

use crate::kit::{Bench, PAIR, THREE, key_of, one_attempt, sequence, started};
use crate::support::{Event, assert_status, at, ended, exited, names, rid_ref, run_state, start};

/// Case 12 up to the look of the test: PAIR, both steps are launched, the wait of `a` ends
/// with no result at T0 + 5 s, and nothing follows `run needs_attention` while `b` runs.
async fn a_is_lost_while_b_runs(b: &Bench) -> pero_engine::StartedRun {
    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.launched_now("b").await;
    b.end_without("a", 5);
    b.fx.seen("run needs_attention").await;

    b.fx.settle().await;
    assert_eq!(
        b.after("start b"),
        names(&["b running", "a lost", "run needs_attention"])
    );
    assert_eq!(
        b.fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::NeedsAttention, None)
    );
    assert_eq!(b.stored_entries(&rid_ref()).await, Vec::<String>::new());
    run
}

/// What both forms of case 12 expect after the end of `b`.
async fn the_attention_close(b: &Bench, run: pero_engine::StartedRun, b_end: &str) {
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 10, exited(0));
    b.launched_now("notify_failed.0").await;
    b.end("notify_failed.0", 11, exited(0));
    let answer = ended(run).await;
    b.fx.settle().await;

    assert_status(answer, RunStatus::NeedsAttention);
    assert_eq!(
        b.after("run needs_attention"),
        sequence(&[
            b_end,
            "*on_failure.0",
            "on_failure.0 success",
            "*notify_failed.0",
            "notify_failed.0 success",
        ])
    );

    // `launch` fails when the launcher was called more than once for the key.
    let on_failure = b.launch("on_failure.0");
    assert_eq!(on_failure.command, "echo bad");
    assert_eq!(
        on_failure.env,
        b.henv("on_failure.0", "needs_attention", "a")
    );
    assert_eq!(
        one_attempt(&b.stored("on_failure.0").await).started_at,
        at(9)
    );
    let notify = b.launch("notify_failed.0");
    assert_eq!(notify.command, "echo nf");
    assert_eq!(
        notify.env,
        b.henv("notify_failed.0", "needs_attention", "a")
    );
    assert_eq!(b.launched_entries(), ["on_failure.0", "notify_failed.0"]);

    // `always` does not run: the run has not ended.
    assert!(
        b.fx.names().iter().all(|name| !name.contains("always.0")),
        "{:?}",
        b.fx.names()
    );
    b.assert_never_started("always.0").await;

    // The status was written once, and the run is not finished.
    assert_eq!(
        b.fx.run_writes(),
        vec![
            run_state(RunStatus::Running, None),
            run_state(RunStatus::NeedsAttention, None),
        ]
    );
    assert_eq!(b.fx.active().await, vec![rid_ref()]);
    assert_eq!(b.fx.stored_run(&rid_ref()).await.ended_at, None);
}

#[tokio::test(flavor = "local")]
async fn case_12_the_attention_close_waits_until_nothing_runs() {
    let b = Bench::new(PAIR).await;

    let run = a_is_lost_while_b_runs(&b).await;
    b.end("b", 9, exited(0));

    the_attention_close(&b, run, "b success").await;
}

#[tokio::test(flavor = "local")]
async fn case_12_second_form_two_lost_steps_have_one_close() {
    let b = Bench::new(PAIR).await;

    let run = a_is_lost_while_b_runs(&b).await;
    b.end_without("b", 9);

    the_attention_close(&b, run, "b lost").await;
    assert_eq!(b.fx.count("run needs_attention"), 1);
}

#[tokio::test(flavor = "local")]
async fn case_13_the_failed_step_is_the_lost_one_and_the_gate_is_asked() {
    let b = Bench::new(THREE).await;
    let gate = b.fx.gate_at_once();
    let engine = b.engine().with_gate(Rc::clone(&gate));

    let run = started(&engine, start()).await;
    b.launched_now("c").await;
    b.end("a", 5, exited(0));
    b.fx.seen("a success").await;
    b.end("b", 6, exited(1));
    b.fx.seen("b failed").await;
    b.end_without("c", 7);
    b.launched_now("on_failure.0").await;
    b.end_without("on_failure.0", 8);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    // The gate was asked for the entry, without a pool, after the run entered the status.
    let asked: Vec<_> =
        b.fx.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::AskStep { run, step, pool } if step == key_of("on_failure.0") => {
                    Some((run, pool))
                }
                _ => None,
            })
            .collect();
    assert_eq!(asked, vec![(rid_ref(), None)]);
    let ask = b.fx.index("ask on_failure.0");
    assert!(b.fx.index("c lost") < ask);
    assert!(b.fx.index("run needs_attention") < ask);

    assert_eq!(
        b.launch("on_failure.0").env,
        b.henv("on_failure.0", "needs_attention", "c")
    );
    let entry = b.stored("on_failure.0").await;
    assert_eq!(entry.status, StepStatus::Lost);
    let attempt = one_attempt(&entry);
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    assert_eq!(attempt.detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert_eq!(attempt.ended_at, Some(at(8)));
    assert_eq!(
        b.fx.stored_run(&rid_ref()).await.status,
        RunStatus::NeedsAttention
    );
    assert_eq!(b.fx.count("run needs_attention"), 1);
}

#[tokio::test(flavor = "local")]
async fn case_13_second_form_the_first_failed_step_when_none_is_lost() {
    let b = Bench::new(THREE).await;
    let gate = b.fx.gate_at_once();
    let engine = b.engine().with_gate(Rc::clone(&gate));

    let run = started(&engine, start()).await;
    b.launched_now("c").await;
    b.end("a", 5, exited(0));
    b.fx.seen("a success").await;
    b.end("b", 6, exited(1));
    b.fx.seen("b failed").await;
    b.end("c", 7, exited(2));
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 8, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        b.launch("on_failure.0").env,
        b.henv("on_failure.0", "failed", "b")
    );
}

#[tokio::test(flavor = "local")]
async fn case_28_needs_attention_is_silenced_like_a_failure() {
    let b = Bench::new(PAIR).await;
    b.earlier(3600, RunStatus::Failed).await;

    let run = a_is_lost_while_b_runs(&b).await;
    b.end("b", 9, exited(0));
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 10, exited(0));
    let answer = ended(run).await;
    b.fx.settle().await;

    assert_status(answer, RunStatus::NeedsAttention);
    assert_eq!(b.launched_entries(), ["on_failure.0"]);
    assert_eq!(
        b.fx.names().last().map(String::as_str),
        Some("on_failure.0 success")
    );
    assert_eq!(b.stored_entries(&rid_ref()).await, ["on_failure.0"]);
}
