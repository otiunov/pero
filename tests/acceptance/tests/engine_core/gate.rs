//! The gate: the cases 56 to 58 and 91 to 93 (specification, 4.3, 5.12 and A8).
//!
//! A case whose last expected event is the drop of a permit or of a request awaits that
//! event through `within` before it compares the list: the specification does not say at
//! which moment a drop happens, only that it does (design review 2, finding 3).

use pero_contracts::state::{RunStatus, StepStatus};
use pero_contracts::workflow::PoolName;
use pero_engine::RunError;
use pero_state::WriteStateError;

use crate::support::{
    CHAIN, Event, Fixture, ONE, PAR, POOL, assert_status, ended, exited, key, names, rid_ref,
    start, started, statuses, step_id, waiting, wd,
};

/// The names of the events without those of this name.
fn without(all: Vec<String>, name: &str) -> Vec<String> {
    all.into_iter().filter(|event| event != name).collect()
}

/// Waits until the gate was asked for the three steps `a`, `b` and `c`.
async fn three_requests(fx: &Fixture) {
    for request in ["ask a", "ask b", "ask c"] {
        fx.seen(request).await;
    }
}

#[tokio::test(flavor = "local")]
async fn case_56_a_run_waits_for_its_admission() {
    let fx = Fixture::new(ONE).await;
    let gate = fx.gate_by_hand();

    let run = started(&fx.gated(&gate), start()).await;
    fx.seen("ask run").await;

    // While the request waits, the run is `queued` and nothing is launched.
    fx.settle().await;
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Queued);
    assert_eq!(fx.names(), names(&["create", "ask run"]));

    gate.grant("run");
    fx.seen("ask a").await;
    gate.grant("a");
    fx.seen("start a").await;
    fx.end("a", 5, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
    fx.seen("drop run").await;

    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "ask run",
            "grant",
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
            "a success",
            "drop a",
            "run success",
            "drop run",
        ])
    );
    let asked: Vec<Event> = fx
        .events()
        .into_iter()
        .filter(|event| matches!(event, Event::AskRun { .. }))
        .collect();
    let [Event::AskRun { run, workflow }] = asked.as_slice() else {
        panic!("Gate::run was not asked once: {:?}", fx.names());
    };
    assert_eq!(*run, rid_ref());
    let steps: Vec<_> = workflow.steps.iter().map(|step| step.id.clone()).collect();
    assert_eq!(steps, vec![step_id("a")]);
    // The two grants are those of the run and of `a`, in that order.
    let granted: Vec<String> = fx
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Grant { what } => Some(what),
            _ => None,
        })
        .collect();
    assert_eq!(granted, names(&["run", "a"]));
}

#[tokio::test(flavor = "local")]
async fn case_57_a_step_that_waits_for_its_permit_holds_back_nothing() {
    let fx = Fixture::new(POOL).await;
    let gate = fx.gate_by_hand();

    let run = started(&fx.gated(&gate), start()).await;
    gate.grant("run");
    three_requests(&fx).await;

    // The gate was asked for `a` with the pool `db`, then for `b` and `c` without a pool.
    let db = PoolName::new("db").expect("a pool name");
    let asked: Vec<_> = fx
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::AskStep { run, step, pool } => {
                assert_eq!(run, rid_ref());
                Some((step, pool))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        asked,
        vec![(key("a"), Some(db)), (key("b"), None), (key("c"), None)]
    );

    gate.grant("b");
    fx.launched("b").await;
    fx.end("b", 5, exited(0));
    fx.seen("b success").await;

    // While `a` and `c` wait for their permits, their states are `waiting`.
    fx.settle().await;
    assert_eq!(fx.stored_step("a").await, waiting("a"));
    assert_eq!(fx.stored_step("c").await, waiting("c"));
    assert_eq!(fx.launched_steps(), names(&["b"]));

    gate.grant("a");
    gate.grant("c");
    fx.launched("c").await;
    fx.end("a", 6, exited(0));
    fx.seen("a success").await;
    fx.end("c", 7, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(fx.launched_steps(), names(&["b", "a", "c"]));
}

#[tokio::test(flavor = "local")]
async fn case_58_a_lost_attempt_drops_the_pending_requests() {
    let fx = Fixture::new(PAR).await;
    let gate = fx.gate_by_hand();

    let run = started(&fx.gated(&gate), start()).await;
    gate.grant("run");
    three_requests(&fx).await;
    gate.grant("a");
    fx.launched("a").await;
    fx.end_without("a", 5);
    assert_status(ended(run).await, RunStatus::NeedsAttention);
    fx.seen("drop ask b").await;
    fx.seen("drop ask c").await;
    fx.settle().await;

    // Nothing is compared about the run permit (G4, A18).
    let after = fx.names_after("run needs_attention");
    assert!(after.contains(&"drop ask b".to_owned()), "{after:?}");
    assert!(after.contains(&"drop ask c".to_owned()), "{after:?}");
    for event in &after {
        assert!(!event.starts_with("ask "), "{after:?}");
        assert!(!event.starts_with("start "), "{after:?}");
    }
    assert_eq!(
        fx.stored_statuses().await,
        statuses(&[
            ("a", StepStatus::Lost),
            ("b", StepStatus::Waiting),
            ("c", StepStatus::Waiting),
        ])
    );
    assert_eq!(fx.launched_steps(), names(&["a"]));
}

#[tokio::test(flavor = "local")]
async fn case_91_a_start_that_fails_gives_its_permit_back() {
    let fx = Fixture::new(&wd("nope")).await;
    let gate = fx.gate_at_once();

    let run = started(&fx.gated(&gate), start()).await;
    assert_status(ended(run).await, RunStatus::Failed);
    fx.seen("drop run").await;

    assert_eq!(
        without(fx.names(), "drop a"),
        names(&[
            "create",
            "ask run",
            "grant",
            "run running",
            "ask a",
            "grant",
            "a failed",
            "b not_run",
            "run failed",
            "drop run",
        ])
    );
    assert_eq!(fx.count("drop a"), 1);
    assert!(fx.index("a failed") < fx.index("drop a"));
    assert!(fx.index("drop a") < fx.index("run failed"));
    assert_eq!(fx.count("ask b"), 0);
}

#[tokio::test(flavor = "local")]
async fn case_92_a_launch_that_is_refused_gives_its_permit_back() {
    let fx = Fixture::new(CHAIN).await;
    fx.launcher.refuse("a");
    let gate = fx.gate_at_once();

    let run = started(&fx.gated(&gate), start()).await;
    assert_status(ended(run).await, RunStatus::Failed);
    fx.seen("drop run").await;

    assert_eq!(
        without(fx.names(), "drop a"),
        names(&[
            "create",
            "ask run",
            "grant",
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a failed",
            "b not_run",
            "c not_run",
            "run failed",
            "drop run",
        ])
    );
    assert_eq!(fx.count("drop a"), 1);
    assert!(fx.index("a failed") < fx.index("drop a"));
    assert!(fx.index("drop a") < fx.index("run failed"));
    assert_eq!(fx.count("ask b"), 0);
    assert_eq!(fx.count("ask c"), 0);
}

#[tokio::test(flavor = "local")]
async fn case_93_a_broken_run_drops_its_pending_requests() {
    let fx = Fixture::new(PAR).await;
    fx.store.fail_write("a success");
    let gate = fx.gate_by_hand();

    let run = started(&fx.gated(&gate), start()).await;
    gate.grant("run");
    three_requests(&fx).await;
    gate.grant("a");
    fx.seen("start a").await;
    fx.end("a", 5, exited(0));
    let answer = ended(run).await;

    match answer {
        Err(RunError::WriteStepState { run, step, source }) => {
            assert_eq!(run, rid_ref());
            assert_eq!(step, key("a"));
            assert!(
                matches!(*source, WriteStateError::NotOwned { .. }),
                "{source:?}"
            );
        }
        other => panic!("not RunError::WriteStepState: {other:?}"),
    }
    fx.seen("drop ask b").await;
    fx.seen("drop ask c").await;
    fx.settle().await;

    let events = fx.events();
    let failed = events
        .iter()
        .position(Event::failed)
        .expect("a write of the list failed");
    assert_eq!(events[failed].name(), "a success");
    let after: Vec<String> = events[failed + 1..].iter().map(Event::name).collect();
    assert!(after.contains(&"drop ask b".to_owned()), "{after:?}");
    assert!(after.contains(&"drop ask c".to_owned()), "{after:?}");
    for event in &events[failed + 1..] {
        assert!(
            !event.is_request() && !event.is_launch() && !event.is_write(),
            "{after:?}"
        );
    }
    assert_eq!(
        fx.stored_statuses().await,
        statuses(&[
            ("a", StepStatus::Running),
            ("b", StepStatus::Waiting),
            ("c", StepStatus::Waiting),
        ])
    );
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Running);
    assert_eq!(fx.launched_steps(), names(&["a"]));
}
