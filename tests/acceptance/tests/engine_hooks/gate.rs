//! The gate in a close, and a run that has nothing to close: the cases 8 and 10
//! (specification, 5.1, 5.2 and 5.9).

use std::rc::Rc;

use pero_contracts::state::RunStatus;

use crate::kit::{Bench, HOOKS, key_of, sequence, started};
use crate::support::{Event, ONE, assert_status, ended, exited, names, rid_ref, start};

#[tokio::test(flavor = "local")]
async fn case_08_the_gate_is_asked_for_every_entry_one_at_a_time() {
    let b = Bench::new(HOOKS).await;
    let gate = b.fx.gate_by_hand();
    let engine = b.engine().with_gate(Rc::clone(&gate));

    let run = started(&engine, start()).await;
    gate.grant("run");
    gate.grant("a");
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    b.fx.seen("ask on_success.0").await;

    // The first look: the entry waits for its permit, and nothing of it is written.
    b.fx.settle().await;
    assert_eq!(b.after("a success"), names(&["drop a", "ask on_success.0"]));
    assert_eq!(b.stored_entries(&rid_ref()).await, Vec::<String>::new());

    gate.grant("on_success.0");
    b.launched_now("on_success.0").await;
    assert_eq!(
        b.after("ask on_success.0"),
        sequence(&["grant", "*on_success.0"])
    );
    b.end("on_success.0", 6, exited(0));
    b.fx.seen("ask always.0").await;

    // The second look: the request for `always.0` came after the end of the entry before
    // it, and nothing follows it.
    b.fx.settle().await;
    assert_eq!(
        b.after("ask on_success.0"),
        sequence(&[
            "grant",
            "*on_success.0",
            "on_success.0 success",
            "drop on_success.0",
            "ask always.0",
        ])
    );

    gate.grant("always.0");
    b.launched_now("always.0").await;
    b.end("always.0", 7, exited(0));
    let answer = ended(run).await;
    b.fx.seen("drop run").await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(
        b.after("ask always.0"),
        sequence(&[
            "grant",
            "*always.0",
            "always.0 success",
            "drop always.0",
            "run success",
            "drop run",
        ])
    );

    // Every request names the run, the key and no pool, and each was made once.
    let asked: Vec<_> =
        b.fx.events()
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
        vec![
            (key_of("a"), None),
            (key_of("on_success.0"), None),
            (key_of("always.0"), None),
        ]
    );
}

/// Case 10: ONE, the recording gate at once and the recording history; `a` ends with this
/// code at T0 + 5 s.
async fn nothing_to_close(code: i32, status: RunStatus, step_end: &str, run_end: &str) {
    let b = Bench::new(ONE).await;
    let gate = b.fx.gate_at_once();
    let engine = b.engine_recording().with_gate(Rc::clone(&gate));

    let run = started(&engine, start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(code));
    let answer = ended(run).await;
    b.fx.seen("drop run").await;
    b.fx.settle().await;

    assert_status(answer, status);
    assert_eq!(
        b.writes_and_launches(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            step_end,
            run_end,
        ])
    );
    let requests: Vec<String> =
        b.fx.events()
            .iter()
            .filter(|event| event.is_request())
            .map(Event::name)
            .collect();
    assert_eq!(requests, names(&["ask run", "ask a"]));
    assert_eq!(
        b.history.queries(),
        vec![],
        "the history was read for a workflow without a notification"
    );
    assert_eq!(b.fx.clock.pending_sleeps(), 0);
    assert_eq!(b.fx.count("fetch"), 0);
    assert_eq!(b.fx.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_10_nothing_to_close() {
    nothing_to_close(0, RunStatus::Success, "a success", "run success").await;
}

#[tokio::test(flavor = "local")]
async fn case_10_second_form_nothing_to_close_after_a_failure() {
    nothing_to_close(1, RunStatus::Failed, "a failed", "run failed").await;
}
