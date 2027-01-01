//! What the next attempt of a step is started with, and the order of retries that are due
//! together: the cases 13, 15 and 17 (specification, WT3, WT5 and WT6).

use std::fs;

use pero_contracts::state::RunStatus;

use crate::kit::{
    BOTH, SECR, WAIT2, at_launches, end_attempt, launched_again, launches_of, pending,
};
use crate::support::{
    Event, Fixture, assert_status, at, ended, exited, holds, names, start, started,
};

/// The two values of the secret `TOKEN` in case 13. Both are made up.
const FIRST_VALUE: &str = "one-201-not-real";
const SECOND_VALUE: &str = "two-201-not-real";

#[tokio::test(flavor = "local")]
async fn case_13_the_secrets_are_fetched_at_every_attempt() {
    let fx = Fixture::new(SECR).await;
    fx.provider.set(&[("TOKEN", FIRST_VALUE)]);

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    fx.provider.set(&[("TOKEN", SECOND_VALUE)]);
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "fetch",
            "a running",
            "start a",
            "a running",
            "a waiting_for_retry",
            "fetch",
            "a running",
            "start a",
            "a running",
            "a success",
            "run success",
        ])
    );
    let launches = launches_of(&fx, "a");
    assert_eq!(launches.len(), 2);
    for (launch, value) in launches.iter().zip([FIRST_VALUE, SECOND_VALUE]) {
        let mut env = fx.env("a");
        env.insert("TOKEN".to_owned(), value.to_owned());
        assert_eq!(launch.env, env, "attempt {}", launch.attempt);
        assert_eq!(
            launch.mask,
            vec![value.to_owned()],
            "attempt {}",
            launch.attempt
        );
    }

    // Neither value is in a file below the data root or in a document of a write.
    let tree = fx.data_tree();
    assert!(!tree.is_empty());
    for (name, content) in tree {
        assert!(!name.contains("201-not-real"), "the name of {name}");
        if let Some(bytes) = &content {
            assert!(!holds(bytes, b"201-not-real"), "the file {name}");
        }
    }
    for event in fx.events().iter().filter(|event| event.is_write()) {
        let document = format!("{event:?}");
        assert!(!document.contains("201-not-real"), "{document}");
    }
}

/// The action of case 15 up to the two waits: both steps are launched, attempt 1 of `b`
/// ends with code 1 at T0 + 5 s, then attempt 1 of `a`, and the clock holds two pending
/// sleeps.
async fn both_wait(fx: &Fixture) {
    fx.launched("a").await;
    fx.launched("b").await;
    end_attempt(fx, "b", 1, 5, exited(1));
    // "Then" between two ends: the test awaits what the first end brings.
    fx.seen("b waiting_for_retry").await;
    end_attempt(fx, "a", 1, 5, exited(1));
    fx.seen("a waiting_for_retry").await;
    pending(fx, 2).await;
}

#[tokio::test(flavor = "local")]
async fn case_15_retries_that_are_due_together_start_in_the_order_of_the_file() {
    let fx = Fixture::new(BOTH).await;

    let run = started(&fx.engine(), start()).await;
    both_wait(&fx).await;
    // One move of the clock makes both retries due.
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    launched_again(&fx, "b", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    fx.seen("a success").await;
    end_attempt(&fx, "b", 2, 40, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    // The write of `b` is the first of the two, and `a` is started first all the same.
    let all = fx.names();
    let waiting_b = fx.index("b waiting_for_retry");
    let waiting_a = fx.index("a waiting_for_retry");
    assert_eq!(waiting_a, waiting_b + 1, "{all:?}");
    assert_eq!(
        all[waiting_a + 1..waiting_a + 7],
        names(&[
            "a running",
            "start a",
            "a running",
            "b running",
            "start b",
            "b running",
        ]),
        "{all:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_15_retries_that_are_due_together_ask_the_gate_in_the_order_of_the_file() {
    let fx = Fixture::new(BOTH).await;
    let gate = fx.gate_by_hand();

    let run = started(&fx.gated(&gate), start()).await;
    gate.grant("run");
    gate.grant("a");
    gate.grant("b");
    both_wait(&fx).await;
    // Both permits are given back before the waits (WT1).
    fx.seen("drop a").await;
    fx.seen("drop b").await;
    fx.settle().await;
    let before = fx.names().len();

    fx.clock.set(at(35));
    fx.seen_times("ask a", 2).await;
    fx.seen_times("ask b", 2).await;
    fx.settle().await;
    assert_eq!(fx.names()[before..], names(&["ask a", "ask b"]));
    let asked: Vec<String> = fx
        .events()
        .into_iter()
        .filter(Event::is_request)
        .map(|event| event.name())
        .collect();
    assert_eq!(
        asked,
        names(&["ask run", "ask a", "ask b", "ask a", "ask b"])
    );

    gate.grant("a");
    gate.grant("b");
    launched_again(&fx, "a", 2).await;
    launched_again(&fx, "b", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    fx.seen("a success").await;
    end_attempt(&fx, "b", 2, 40, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_17_the_output_folder_is_kept_and_a_step_does_not_learn_its_attempt() {
    let fx = Fixture::new(WAIT2).await;

    let _run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    let kept = format!("{}/kept.txt", fx.step_files("a").output_dir);
    fs::write(&kept, b"one").expect("a file can be written into the output folder");
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;

    assert_eq!(fs::read(&kept).ok(), Some(b"one".to_vec()));
    let calls = at_launches(&fx, "a");
    assert_eq!(calls.len(), 2);
    assert!(
        calls[1].1,
        "the output folder of a was no folder at the second call of the launcher"
    );
    // The environment of the second launch is that of the first, name for name: nothing in
    // it says the number of the attempt.
    let launches = launches_of(&fx, "a");
    assert_eq!(launches.len(), 2);
    assert_eq!(launches[1].attempt, 2);
    for launch in &launches {
        assert_eq!(launch.env, fx.env("a"), "attempt {}", launch.attempt);
    }
}
