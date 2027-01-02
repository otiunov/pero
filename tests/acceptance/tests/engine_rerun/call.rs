//! The cases 1 to 8: the call and the new run (specification, 5.1 and 5.4).

use pero_acceptance::t0;
use pero_contracts::api::RunSummary;
use pero_contracts::state::{RunStatus, StepState, Trigger};
use pero_contracts::{Interval, RunId};
use pero_engine::RerunError;
use pero_state::{CreateRunError, RunStore};

use crate::kit::Kit;
use crate::rig::{
    assert_steps, base_id, base_of_case_1, base_of_case_4, before_t0, nothing_at, out_new, refused,
    rerun, rerun_context, reused, tree_of, tree_outside_the_new_run,
};
use crate::support::{
    CHAIN, Event, assert_status, at, demo, ended, names, rid_ref, run_state, step_id, w,
};

/// The trigger of a rerun of `B(60)` from the step `b`.
fn rerun_of_b() -> Trigger {
    Trigger::Rerun {
        based_on: base_id(60),
        from_step: step_id("b"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_01_a_rerun_is_created() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let base_folder = kit.fx.store.run_files(&base).dir;
    let before = tree_of(&base_folder);
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;

    // RR3: the creation is the only thing that has happened, and no link was made. Both are
    // looked at before the test awaits again.
    assert_eq!(kit.fx.names(), names(&["create"]));
    assert!(nothing_at(&out_new(&kit, "a")));
    // RR6: every file of the folder of the base has its bytes.
    assert_eq!(tree_of(&base_folder), before);

    // The summary: the run `RID`, `queued`, the trigger `rerun` with `B(60)` and `b`, the
    // interval of the base, started by `alice()`.
    let state = run_state(RunStatus::Queued, None);
    let context = rerun_context(CHAIN, "b");
    assert_eq!(run.run_ref(), rid_ref());
    assert_eq!(*run.summary(), RunSummary::new(&state, &context));
    assert_eq!(run.summary().status, RunStatus::Queued);
    assert_eq!(run.summary().trigger, rerun_of_b());

    assert_eq!(kit.fx.stored_run(&rid_ref()).await, state);
    let stored = kit.fx.stored_context(&rid_ref()).await;
    assert_eq!(stored.run_attempt, 2);
    assert_eq!(stored, context);
    assert_steps(&kit, &[("a", Some(60)), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_02_the_rerun_runs_to_its_end_and_writes_nothing_outside_its_folder() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let before = kit.fx.data_tree();
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    kit.ends("b", 1, 0).await;
    kit.ends("c", 2, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&[
            "create",
            "run running",
            "b running",
            "start b",
            "b running",
            "b success",
            "c running",
            "start c",
            "c running",
            "c success",
            "run success",
        ])
    );
    // No `start a` and no write of `a`: its state is the one that the creation wrote.
    assert_eq!(kit.fx.count("start a"), 0);
    assert_eq!(kit.writes("a"), Vec::<StepState>::new());
    assert_eq!(kit.stored("a").await, reused("a", &base_id(60)));
    // RR6, NR6: outside the new run the data root is what it was before the call, entry for
    // entry and byte for byte.
    assert_eq!(tree_outside_the_new_run(&kit), before);
}

#[tokio::test(flavor = "local")]
async fn case_03_the_interval_and_the_run_attempt_of_the_base() {
    let kit = Kit::accepted(CHAIN).await;
    let old = match Interval::new(before_t0(3 * 86_400), before_t0(2 * 86_400)) {
        Ok(interval) => interval,
        Err(error) => panic!("the interval of the case is refused: {error}"),
    };
    let base = base_of_case_1(&kit)
        .context(|context| {
            context.interval = old;
            context.run_attempt = 3;
        })
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;

    let context = kit.fx.stored_context(&run.run_ref()).await;
    assert_eq!(context.interval, old);
    assert_eq!(context.run_attempt, 4);
}

#[tokio::test(flavor = "local")]
async fn case_04_a_rerun_from_the_first_step_reuses_nothing() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_4(&kit).seed(&kit).await;
    let engine = kit.engine();

    rerun(&engine, &base, "a").await;

    assert_steps(&kit, &[("a", None), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_05_a_rerun_from_the_last_step_reuses_the_others() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_4(&kit).seed(&kit).await;
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    assert_steps(&kit, &[("a", Some(60)), ("b", Some(60)), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_06_a_run_id_that_is_taken() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    // A finished run with the id `RID`: the earlier run `P(0, success)` of the frozen kit.
    let taken = kit.earlier(CHAIN, 0, RunStatus::Success).await;
    assert_eq!(taken, rid_ref());
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;

    let next = RunId::new(t0(), 8);
    assert_eq!(run.run_ref().run_id, next);
    let steps = kit.fx.stored_steps(&run.run_ref()).await;
    assert_eq!(steps.len(), 3, "{steps:?}");
    for state in &steps {
        assert_eq!(state.run_id, next, "{state:?}");
    }
    // RR3, RR4: the writes are the two calls of `create_run`, of which the last succeeded.
    let events = kit.fx.events();
    let [first, second] = events.as_slice() else {
        panic!("not two events: {:?}", kit.fx.names());
    };
    assert!(
        matches!(first, Event::Create { failed: true, .. }),
        "{first:?}"
    );
    assert!(
        matches!(second, Event::Create { failed: false, .. }),
        "{second:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_07_the_store_refuses_the_creation() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    kit.fx.store.fail_create();
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    let error = refused(&engine, &base, "b").await;

    match error {
        RerunError::Create {
            space,
            workflow,
            source,
        } => {
            assert_eq!(space, demo());
            assert_eq!(workflow, w());
            assert!(
                matches!(*source, CreateRunError::ContextMismatch { .. }),
                "{source:?}"
            );
        }
        other => panic!("not RerunError::Create: {other:?}"),
    }
    // A run task that was started by mistake works only when the test gives way to the
    // runtime.
    kit.fx.settle().await;
    // No write but the refused creation; the gate and the launcher were not called.
    assert_eq!(kit.fx.names(), names(&["create"]));
    assert!(kit.fx.events().iter().all(Event::failed));
    assert_eq!(kit.launcher.all_questions(), 0);
    // No run folder of `RID`.
    assert!(nothing_at(&kit.fx.run_files().dir));
}

#[tokio::test(flavor = "local")]
async fn case_08_two_reruns_of_one_base() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let engine = kit.engine();

    let first = rerun(&engine, &base, "b").await;
    kit.fx.clock.set(at(1));
    let second = rerun(&engine, &base, "b").await;

    assert_eq!(first.run_ref(), rid_ref());
    assert_ne!(first.run_ref().run_id, second.run_ref().run_id);
    for run in [&first, &second] {
        let context = kit.fx.stored_context(&run.run_ref()).await;
        assert_eq!(context.run_attempt, 2, "{context:?}");
        assert_eq!(context.trigger, rerun_of_b(), "{context:?}");
    }
}
