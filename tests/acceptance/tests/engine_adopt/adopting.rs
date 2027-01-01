//! The cases 1 to 9: `adopt` and its answers.

use std::collections::BTreeSet;
use std::path::Path;

use pero_contracts::ContentHash;
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{RunRequest, RunRequestKind, RunState, RunStatus, StepStatus};
use pero_engine::{AdoptError, Adoption};
use pero_state::NewRun;

use crate::kit::{
    HOOKS, Kit, Liveness, SRCP, adopt_of, again, key_of, new_run, open_attempt, p1, remove_file,
    start_run, write_file,
};
use crate::support::{
    CHAIN, HEAD, ONE, PAR, alice, assert_status, at, context, ended, names, rid_ref, run_state,
    space, waiting,
};

// ------------------------------------------------------------------ case 1

/// `adopt` at T0 + 100 s, twice: both answers are `Ok(NotActive)`, the list of events is
/// empty, and the data root is what it was.
async fn not_active_twice(kit: &Kit) {
    let engine = kit.engine();
    let before = kit.fx.data_tree();
    for call in 1..=2 {
        let answer = kit.adopt_at(&engine, 100).await;
        assert!(
            matches!(answer, Ok(Adoption::NotActive)),
            "the answer {call} is {answer:?}"
        );
    }
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.fx.data_tree(), before);
}

#[tokio::test(flavor = "local")]
async fn case_01_a_run_that_never_existed_is_not_active() {
    let kit = Kit::bare();
    not_active_twice(&kit).await;
}

#[tokio::test(flavor = "local")]
async fn case_01_a_finished_run_without_a_marker_is_not_active() {
    let kit = Kit::bare();
    // The last write of the seeding store removes the marker.
    kit.seed_with(
        &new_run(ONE),
        &[kit.success("a", 5)],
        &[
            run_state(RunStatus::Running, None),
            run_state(RunStatus::Success, Some(at(5))),
        ],
    )
    .await;
    assert_eq!(kit.fx.active().await, Vec::<RunRef>::new());
    not_active_twice(&kit).await;
}

// ------------------------------------------------------------------ case 2

#[tokio::test(flavor = "local")]
async fn case_02_a_marker_that_a_creation_left() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Queued, &[]).await;
    remove_file(&kit.run_json(&rid_ref()));
    let engine = kit.engine();
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);
    let folder = kit.fx.run_files().dir;
    let before = pero_acceptance::tree(Path::new(&folder));

    let first = kit.adopt_at(&engine, 100).await;
    assert!(matches!(first, Ok(Adoption::Leftover)), "{first:?}");
    assert_eq!(kit.fx.active().await, Vec::<RunRef>::new());

    let second = kit.adopt_at(&engine, 100).await;
    assert!(matches!(second, Ok(Adoption::NotActive)), "{second:?}");
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(pero_acceptance::tree(Path::new(&folder)), before);
}

// ------------------------------------------------------------------ case 3

/// Seeded: HOOKS; run `running`; `a: success(5)`; then `run.json` is replaced with the bytes
/// of the finished state with this status and `ended_at` T0 + 5 s.
async fn finished_with_a_marker(status: RunStatus) -> (Kit, RunState) {
    let kit = Kit::bare();
    kit.seed(HOOKS, RunStatus::Running, &[kit.success("a", 5)])
        .await;
    let finished = run_state(status, Some(at(5)));
    kit.replace_run_json(&finished);
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);
    (kit, finished)
}

async fn a_finished_run_loses_its_marker(status: RunStatus) {
    let (kit, finished) = finished_with_a_marker(status).await;
    let engine = kit.engine();

    let answer = kit.adopt_at(&engine, 100).await;
    match answer {
        Ok(Adoption::Finished(answered)) => assert_eq!(answered, status),
        other => panic!("adopt did not answer Ok(Finished): {other:?}"),
    }
    let write = format!("run {status}");
    assert_eq!(kit.fx.names(), names(&[&write]));
    assert_eq!(kit.fx.run_writes(), vec![finished]);
    assert_eq!(kit.fx.active().await, Vec::<RunRef>::new());

    // Nothing follows: no launch, no state of an entry.
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[&write]));
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
    let stored: Vec<String> = kit
        .fx
        .stored_steps(&rid_ref())
        .await
        .into_iter()
        .map(|state| state.step.to_string())
        .collect();
    assert_eq!(stored, names(&["a"]));

    let second = kit.adopt_at(&engine, 100).await;
    assert!(matches!(second, Ok(Adoption::NotActive)), "{second:?}");
}

#[tokio::test(flavor = "local")]
async fn case_03_a_run_found_as_success_with_its_marker() {
    a_finished_run_loses_its_marker(RunStatus::Success).await;
}

#[tokio::test(flavor = "local")]
async fn case_03_a_run_found_as_failed_with_its_marker() {
    a_finished_run_loses_its_marker(RunStatus::Failed).await;
}

#[tokio::test(flavor = "local")]
async fn case_03_a_run_found_as_cancelled_with_its_marker() {
    a_finished_run_loses_its_marker(RunStatus::Cancelled).await;
}

#[tokio::test(flavor = "local")]
async fn case_03_a_refused_write_of_the_finished_state() {
    let (kit, _) = finished_with_a_marker(RunStatus::Success).await;
    let engine = kit.engine();
    kit.fx.store.fail_write("run success");

    let first = kit.adopt_at(&engine, 100).await;
    assert!(matches!(first, Err(AdoptError::Write { .. })), "{first:?}");
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);

    // The engine does not hold the run after the error.
    let second = kit.adopt_at(&engine, 100).await;
    match second {
        Ok(Adoption::Finished(status)) => assert_eq!(status, RunStatus::Success),
        other => panic!("the second adopt did not answer Ok(Finished): {other:?}"),
    }
    assert_eq!(kit.fx.active().await, Vec::<RunRef>::new());
}

// ------------------------------------------------------------------ case 4

#[tokio::test(flavor = "local")]
async fn case_04_a_run_that_the_engine_drives_is_held() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.looked().await;

    let second = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(second, Err(AdoptError::Held { .. })), "{second:?}");
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.fx.clock.pending_sleeps(), 1);

    kit.res("a", 1, 101, 0);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::Success);

    let third = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(third, Ok(Adoption::NotActive)), "{third:?}");
}

#[tokio::test(flavor = "local")]
async fn case_04_a_run_that_the_engine_started_is_held() {
    let kit = Kit::accepted(ONE).await;
    let engine = kit.engine();

    let run = start_run(&engine).await;
    let before = kit.fx.names();
    let answer = adopt_of(&engine, &run.run_ref()).await;
    assert!(matches!(answer, Err(AdoptError::Held { .. })), "{answer:?}");
    assert_eq!(kit.fx.names(), before);

    kit.ends("a", 5, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_04_a_run_that_broke_is_adopted_again() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();
    kit.fx.store.fail_write("a lost");

    let first = kit.driven_at(&engine, 100).await;
    let answer = ended(first).await;
    assert!(answer.is_err(), "the first end() answered {answer:?}");

    let second = kit.driven_at(&engine, 100).await;
    assert_status(ended(second).await, RunStatus::NeedsAttention);

    assert_eq!(
        kit.fx.names(),
        names(&["a lost", "a lost", "run needs_attention"])
    );
    let failed: Vec<bool> = kit.fx.events().iter().map(|event| event.failed()).collect();
    assert_eq!(failed, vec![true, false, false]);
    assert_eq!(kit.launcher.questions(&p1()), 2);
}

// ------------------------------------------------------------------ case 5

/// The address of the run `RID` of `other/w`.
fn other_ref() -> RunRef {
    RunRef {
        space: space("other"),
        ..rid_ref()
    }
}

/// A run of `other/w` with the id `RID`, created through the seeding store from the
/// documents of the fixture with the space changed; run `running`. The answer is its run
/// state.
async fn a_run_of_another_space(kit: &Kit) -> RunState {
    let mut new = new_run(ONE);
    new.state.space = space("other");
    new.context.space = space("other");
    let running = RunState {
        status: RunStatus::Running,
        ..new.state.clone()
    };
    kit.seed_with(&new, &[], std::slice::from_ref(&running))
        .await;
    running
}

#[tokio::test(flavor = "local")]
async fn case_05_a_space_that_is_not_configured() {
    let kit = Kit::bare();
    a_run_of_another_space(&kit).await;
    let engine = kit.engine();

    for call in 1..=2 {
        let answer = adopt_of(&engine, &other_ref()).await;
        assert!(
            matches!(answer, Err(AdoptError::UnknownSpace { .. })),
            "the answer {call} is {answer:?}"
        );
    }
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.fx.active().await, vec![other_ref()]);
}

#[tokio::test(flavor = "local")]
async fn case_05_a_finished_run_of_a_space_that_is_not_configured() {
    let kit = Kit::bare();
    let running = a_run_of_another_space(&kit).await;
    let finished = RunState {
        status: RunStatus::Success,
        ended_at: Some(at(5)),
        ..running
    };
    kit.replace_run_json(&finished);
    let engine = kit.engine();

    let first = adopt_of(&engine, &other_ref()).await;
    match first {
        Ok(Adoption::Finished(status)) => assert_eq!(status, RunStatus::Success),
        other => panic!("adopt did not answer Ok(Finished): {other:?}"),
    }
    assert_eq!(kit.fx.names(), names(&["run success"]));
    assert_eq!(kit.fx.run_writes(), vec![finished]);
    assert_eq!(kit.fx.active().await, Vec::<RunRef>::new());

    let second = adopt_of(&engine, &other_ref()).await;
    assert!(matches!(second, Ok(Adoption::NotActive)), "{second:?}");
}

// ------------------------------------------------------------------ case 6

/// `adopt` at T0 + 100 s, twice: both answers are an error that `expected` accepts, the list
/// of events is empty, `active()` holds `RID`, and the record of the workflow was not read.
async fn refused_twice(kit: &Kit, expected: impl Fn(&AdoptError) -> bool) {
    let engine = kit.engine();
    for call in 1..=2 {
        match kit.adopt_at(&engine, 100).await {
            Err(error) => assert!(expected(&error), "the answer {call} is {error:?}"),
            Ok(answer) => panic!("the answer {call} is Ok({answer:?})"),
        }
    }
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);
    assert_eq!(kit.fx.store.record_reads(), 0);
}

/// Whether the error is `StepState` with the key `k`.
fn step_state_of(error: &AdoptError, k: &str) -> bool {
    matches!(error, AdoptError::StepState { step, .. } if *step == key_of(k))
}

#[tokio::test(flavor = "local")]
async fn case_06_a_run_state_that_does_not_read() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[]).await;
    write_file(&kit.run_json(&rid_ref()), b"");
    refused_twice(&kit, |error| matches!(error, AdoptError::Read { .. })).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_run_without_a_context() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[]).await;
    remove_file(&kit.fx.run_files().context_file);
    refused_twice(&kit, |error| matches!(error, AdoptError::NoContext { .. })).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_context_that_does_not_read() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[]).await;
    write_file(&kit.fx.run_files().context_file, b"");
    refused_twice(&kit, |error| matches!(error, AdoptError::Read { .. })).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_run_without_its_workflow_copy() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[]).await;
    remove_file(&format!("{}/workflow.yaml", kit.fx.run_files().dir));
    refused_twice(&kit, |error| matches!(error, AdoptError::Read { .. })).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_step_state_that_does_not_read() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[]).await;
    write_file(&format!("{}/state.json", kit.fx.step_files("a").dir), b"");
    refused_twice(&kit, |error| matches!(error, AdoptError::Read { .. })).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_workflow_copy_that_does_not_pass_the_check() {
    let kit = Kit::bare();
    let bytes = format!("{HEAD}steps: 7\n").into_bytes();
    let mut new = new_run(ONE);
    new.context.workflow_hash = ContentHash::of(&bytes);
    new.workflow = bytes;
    new.steps = Vec::new();
    kit.seed_with(&new, &[], &[run_state(RunStatus::Running, None)])
        .await;
    refused_twice(&kit, |error| matches!(error, AdoptError::Workflow { .. })).await;
}

/// CHAIN, created with the states of `a` and `c` only.
fn chain_without_b() -> NewRun {
    NewRun {
        steps: vec![waiting("a"), waiting("c")],
        ..new_run(CHAIN)
    }
}

#[tokio::test(flavor = "local")]
async fn case_06_a_step_without_a_state() {
    let kit = Kit::bare();
    kit.seed_with(
        &chain_without_b(),
        &[],
        &[run_state(RunStatus::Running, None)],
    )
    .await;
    refused_twice(&kit, |error| step_state_of(error, "b")).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_running_step_without_an_attempt() {
    let kit = Kit::bare();
    let a = kit.state("a", StepStatus::Running, Vec::new());
    kit.seed(ONE, RunStatus::Running, &[a]).await;
    refused_twice(&kit, |error| step_state_of(error, "a")).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_waiting_step_with_an_open_attempt() {
    let kit = Kit::bare();
    let a = kit.state("a", StepStatus::Waiting, vec![open_attempt(1, 0)]);
    kit.seed(ONE, RunStatus::Running, &[a]).await;
    refused_twice(&kit, |error| step_state_of(error, "a")).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_the_first_state_in_the_order_of_the_file_is_named() {
    let kit = Kit::bare();
    let c = kit.state("c", StepStatus::Running, Vec::new());
    kit.seed_with(
        &chain_without_b(),
        &[c],
        &[run_state(RunStatus::Running, None)],
    )
    .await;
    refused_twice(&kit, |error| step_state_of(error, "b")).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_an_entry_that_succeeded_with_an_open_attempt() {
    let kit = Kit::bare();
    let entry = kit.state("always.0", StepStatus::Success, vec![open_attempt(1, 0)]);
    kit.seed(HOOKS, RunStatus::Running, &[kit.success("a", 5), entry])
        .await;
    refused_twice(&kit, |error| step_state_of(error, "always.0")).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_run_that_lost_its_state_after_the_store_took_it() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[]).await;
    remove_file(&kit.fx.run_files().context_file);
    let engine = kit.engine();

    let first = kit.adopt_at(&engine, 100).await;
    assert!(
        matches!(first, Err(AdoptError::NoContext { .. })),
        "{first:?}"
    );

    // The store owns the run since the first call, so the marker is no leftover.
    remove_file(&kit.run_json(&rid_ref()));
    let second = kit.adopt_at(&engine, 100).await;
    assert!(
        matches!(second, Err(AdoptError::NoRunState { .. })),
        "{second:?}"
    );
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);
}

// ------------------------------------------------------------------ case 7

#[tokio::test(flavor = "local")]
async fn case_07_a_run_with_a_cancel_request_is_not_adopted() {
    let kit = Kit::bare();
    let requested = RunState {
        requests: vec![RunRequest {
            kind: RunRequestKind::Cancel,
            by: alice(),
            at: at(50),
        }],
        ..run_state(RunStatus::Running, None)
    };
    kit.seed_with(&new_run(ONE), &[kit.open_with("a", &p1())], &[requested])
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let answer = kit.adopt_at(&engine, 100).await;
    assert!(
        matches!(answer, Err(AdoptError::CancelRequested { .. })),
        "{answer:?}"
    );
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);
}

// ------------------------------------------------------------------ case 8

#[tokio::test(flavor = "local")]
async fn case_08_adopt_writes_and_asks_nothing_and_the_run_task_does() {
    let kit = Kit::bare();
    kit.seed(
        CHAIN,
        RunStatus::Running,
        &[kit.success("a", 5), kit.open_with("b", &p1())],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let gate = kit.gate_by_hand();
    let engine = kit.engine_gated(&gate);

    // 1. `adopt` answers before its run task has worked.
    let run = kit.driven_at(&engine, 100).await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(gate.again(), again(&[]));
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.store.record_reads(), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    assert_eq!(run.run_ref(), rid_ref());
    assert_eq!(
        *run.summary(),
        RunSummary::new(&run_state(RunStatus::Running, None), &context(CHAIN))
    );

    // 2. The run asks for its permit as a run that already ran.
    kit.fx.seen("ask run").await;
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["ask run"]));
    assert_eq!(gate.again(), again(&[("again run", None)]));
    assert_eq!(kit.launcher.questions(&p1()), 0);

    // 3. The open attempt asks for its permit, and is not watched before it has it.
    gate.grant("run");
    kit.fx.seen("ask b").await;
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["ask run", "grant", "ask b"]));
    assert_eq!(
        gate.again(),
        again(&[("again run", None), ("again b", None)])
    );
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);

    // 4. With its permit the attempt is watched.
    gate.grant("b");
    kit.looked().await;
    assert_eq!(kit.launcher.questions(&p1()), 1);

    // 5. The result ends the watch, and the run goes on as a run of 200.
    kit.res("b", 1, 101, 0);
    kit.waits_pass(1).await;
    kit.fx.seen("ask c").await;
    gate.grant("c");
    kit.ends("c", 110, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&[
            "ask run",
            "grant",
            "ask b",
            "grant",
            "b success",
            "drop b",
            "ask c",
            "grant",
            "c running",
            "start c",
            "c running",
            "c success",
            "drop c",
            "run success",
            "drop run",
        ])
    );
    // `c` was asked for through `Gate::step`.
    assert_eq!(
        gate.again(),
        again(&[("again run", None), ("again b", None)])
    );
}

// ------------------------------------------------------------------ case 9

#[tokio::test(flavor = "local")]
async fn case_09_the_documents_of_the_run_are_its_source() {
    let kit = Kit::bare();
    let root = kit.fx.root.clone();
    kit.fx.accept(PAR, Some(&format!("{root}/other"))).await;
    kit.fx.folder("clone/jobs");

    let mut new = new_run(SRCP);
    new.context.workflow_version = 2;
    new.context.source_root = Some(format!("{root}/clone"));
    new.context
        .params
        .insert("region".to_owned(), serde_json::Value::from("us"));
    new.context.overridden = BTreeSet::from(["region".to_owned()]);
    kit.seed_with(&new, &[], &[]).await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("a", 101, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.fx.launched_steps(), names(&["a"]));
    let launch = kit.launch("a");
    assert_eq!(launch.command, "echo a");
    assert_eq!(launch.workdir, format!("{root}/clone/jobs"));
    assert_eq!(
        launch.env.get("PERO_PARAM_REGION").map(String::as_str),
        Some("us")
    );
    let invocation = kit.stored("a").await.invocation;
    assert_eq!(
        invocation.map(|invocation| invocation.workdir),
        Some(format!("{root}/clone/jobs"))
    );
    assert_eq!(kit.fx.store.record_reads(), 0);
}
