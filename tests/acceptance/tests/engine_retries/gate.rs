//! The gate and a retry: the cases 18 and 19 (specification, GT1 to GT3, HL1 and HL3).
//!
//! As in the target `engine_core`, a case whose last expected event is the drop of a permit
//! or of a request awaits that event before it compares the list.

use pero_contracts::state::{RunStatus, StepStatus};
use pero_contracts::workflow::PoolName;

use crate::kit::{
    POOLR, SIDE, end_attempt, failed_with, launched_again, pending, state_of, succeeded, waits,
};
use crate::support::{
    Event, Fixture, assert_status, at, ended, exited, key, names, rid_ref, start, started,
};

#[tokio::test(flavor = "local")]
async fn case_18_the_gate_is_asked_once_per_attempt() {
    let fx = Fixture::new(POOLR).await;
    let gate = fx.gate_by_hand();

    let run = started(&fx.gated(&gate), start()).await;
    gate.grant("run");
    fx.seen("ask a").await;
    gate.grant("a");
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    fx.seen("drop a").await;

    // While the step waits it holds no permit, and it has asked for none.
    let mut expected = names(&[
        "create",
        "ask run",
        "grant",
        "run running",
        "ask a",
        "grant",
        "a running",
        "start a",
        "a running",
        "a waiting_for_retry",
        "drop a",
    ]);
    pending(&fx, 1).await;
    fx.settle().await;
    assert_eq!(fx.names(), expected);

    // The retry is due: the gate is asked, and until it answers the step still waits.
    fx.clock.set(at(35));
    fx.seen_times("ask a", 2).await;
    fx.settle().await;
    expected.push("ask a".to_owned());
    assert_eq!(fx.names(), expected);
    let a1 = failed_with(1, 0, 5, 1);
    assert_eq!(
        fx.stored_step("a").await,
        waits(&fx, "a", 35, vec![a1.clone()])
    );

    fx.clock.set(at(50));
    gate.grant("a");
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 55, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
    fx.seen("drop run").await;

    expected.extend(names(&[
        "grant",
        "a running",
        "start a",
        "a running",
        "a success",
        "drop a",
        "run success",
        "drop run",
    ]));
    assert_eq!(fx.names(), expected);
    // Both requests for `a` name the pool `db`.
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
        vec![(key("a"), Some(db.clone())), (key("a"), Some(db))]
    );
    // Attempt 2 started when its permit came, not when the retry was due.
    assert_eq!(
        fx.stored_step("a").await,
        state_of(
            &fx,
            "a",
            StepStatus::Success,
            None,
            vec![a1, succeeded(2, 50, 55)],
        )
    );
}

#[tokio::test(flavor = "local")]
async fn case_19_a_retry_that_waits_for_its_permit_when_the_run_needs_attention() {
    let fx = Fixture::new(SIDE).await;
    let gate = fx.gate_by_hand();

    let run = started(&fx.gated(&gate), start()).await;
    gate.grant("run");
    fx.seen("ask a").await;
    fx.seen("ask b").await;
    gate.grant("a");
    gate.grant("b");
    fx.launched("a").await;
    fx.launched("b").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    fx.clock.set(at(35));
    // The retry asks for its permit, and the test does not grant it.
    fx.seen_times("ask a", 2).await;
    fx.end_without("b", 40);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    fx.seen("drop ask a").await;
    fx.settle().await;
    // Nothing is compared about the run permit (200 G4).
    let events = fx.events();
    let names_of_all = fx.names();
    let needs_attention = fx.index("run needs_attention");
    let after = &events[needs_attention + 1..];
    assert!(
        after.iter().any(|event| event.name() == "drop ask a"),
        "{names_of_all:?}"
    );
    for event in after {
        assert!(
            !event.is_request() && !event.is_launch() && !event.is_write(),
            "{names_of_all:?}"
        );
    }
    assert_eq!(fx.count("start a"), 1);
    assert_eq!(
        fx.stored_step("a").await,
        waits(&fx, "a", 35, vec![failed_with(1, 0, 5, 1)])
    );
    assert_eq!(fx.clock.pending_sleeps(), 0);
}
