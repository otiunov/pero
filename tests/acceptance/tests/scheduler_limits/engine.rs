//! Section 8 of the test cases, cases with the engine: the cases 42 to 52, and the cases 84,
//! 85 and 88 of section 11.5, which start their runs through the same starter.
//!
//! R1 of a case is the run `RID` of the fixture wherever the case ends one of its attempts
//! with a helper that is tied to `RID`; a second run of `w` that is started at T0 with the
//! entropy 8 has the id `SECOND`.

use std::rc::Rc;

use pero_acceptance::within;
use pero_contracts::api::RunRef;
use pero_contracts::state::{Actor, RunStatus, StepStatus, Trigger};
use pero_contracts::workflow::OnOverlap;
use pero_contracts::{Clock, RunId};
use pero_engine::{StartRunError, StartedRun};
use pero_scheduler::{LimitedStarts, Limits, StartRuns, Started};

use crate::adopt_kit::Kit;
use crate::cancel_kit::{self, Cancelling, Rig, Wait, asked, assert_ended, cancel_of};
use crate::own::{
    ALWAYS2, DB1, QUEUE1, SKIP1, TWO, allowed, assert_busy, due, launched, launches, load,
    open_gate, pool_load, reserve_w, rig_starts, run_written, scheduled, scheduled_run,
    scheduled_skip, second, status_of, steps_read, store_calls,
};
use crate::support::{
    Fixture, ONE, assert_status, ended, exited, rid, rid_ref, start, start_with, started,
};

/// The workflow of case 43: the two steps `a` and `b`, neither with needs.
const AB: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n";

/// The workflow of case 44: two runs at a time, the one step `a` and one `on_success` command.
const HOOK2: &str = "concurrency: {max_runs: 2}\nsteps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok}\n";

/// The workflow of case 45: two runs at a time, `a` in the pool `db`, `b` and `c` without a
/// pool, all without needs.
const POOL2: &str = "concurrency: {max_runs: 2}\nsteps:\n  - {id: a, run: echo a, pool: db}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c}\n";

/// `start_run` of the fixture's start with this entropy, under the watchdog.
async fn start_as(engine: &Cancelling<Limits>, entropy: u32) -> StartedRun {
    match within(
        "the answer of start_run",
        engine.start_run(start_with(entropy)),
    )
    .await
    {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    }
}

/// Case 42: the starter and its engine.
#[tokio::test(flavor = "local")]
async fn case_42_the_starter_and_its_engine() {
    let fixture = Fixture::new(ONE).await;
    let limits = open_gate(8, &fixture.spaces);
    let starter = LimitedStarts::new(fixture.engine(), Rc::clone(&limits));
    assert!(
        Rc::ptr_eq(starter.limits(), &limits),
        "limits() is the Rc that new() was given"
    );

    let run = started(starter.engine(), start()).await;
    fixture.launched("a").await;
    assert_eq!(limits.steps(), load(8, 1, 0), "while the attempt runs");

    fixture.end("a", 5, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
    assert_eq!(limits.steps(), load(8, 0, 0), "after the run has ended");
}

/// Case 43: two steps and one place.
#[tokio::test(flavor = "local")]
async fn case_43_two_steps_and_one_place() {
    let rig = Rig::accepted(AB).await;
    let (limits, starter) = rig_starts(&rig, 1);

    let run = cancel_kit::start_run(starter.engine()).await;
    rig.launched("a").await;
    rig.fx.settle().await;
    assert_eq!(launches(&rig.fx), launched(&[(&rid_ref(), "a")]));
    assert_eq!(rig.fx.stored_step("b").await.status, StepStatus::Waiting);
    assert_eq!(limits.steps(), load(1, 1, 1));

    rig.ends("a", 5, 0);
    rig.launched("b").await;
    assert!(
        rig.fx.index("a success") < rig.fx.index("start b"),
        "b is launched after the write of the end of a: {:?}",
        rig.fx.names()
    );
    assert_eq!(limits.steps(), load(1, 1, 0), "while b runs");

    rig.ends("b", 6, 0);
    assert_ended(cancel_kit::ended(run).await, RunStatus::Success);
    assert_eq!(limits.steps(), load(1, 0, 0));
}

/// Case 44: a hook waits like a step.
#[tokio::test(flavor = "local")]
async fn case_44_a_hook_waits_like_a_step() {
    let rig = Rig::accepted(HOOK2).await;
    let (limits, starter) = rig_starts(&rig, 1);
    let engine = starter.engine();
    let (r1, r2) = (rid_ref(), second());

    let first = start_as(engine, 7).await;
    rig.launched("a").await;
    let other = start_as(engine, 8).await;
    assert_eq!((first.run_ref(), other.run_ref()), (r1.clone(), r2.clone()));
    rig.fx.settle().await;
    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));
    assert_eq!(limits.steps(), load(1, 1, 1));

    rig.ends("a", 5, 0);
    rig.launched_in(&r2.run_id, "a").await;
    steps_read(&rig.fx, &limits, load(1, 1, 1)).await;
    assert_eq!(
        launches(&rig.fx),
        launched(&[(&r1, "a"), (&r2, "a")]),
        "a of R2 is launched, and no hook command"
    );

    rig.ends_in(&r2.run_id, "a", 6, 0);
    rig.launched("on_success.0").await;
    steps_read(&rig.fx, &limits, load(1, 1, 1)).await;
    assert_eq!(
        launches(&rig.fx),
        launched(&[(&r1, "a"), (&r2, "a"), (&r1, "on_success.0")]),
        "the on_success command of R1 is launched, and not that of R2"
    );

    rig.ends("on_success.0", 7, 0);
    rig.launched_in(&r2.run_id, "on_success.0").await;
    assert_eq!(
        launches(&rig.fx),
        launched(&[
            (&r1, "a"),
            (&r2, "a"),
            (&r1, "on_success.0"),
            (&r2, "on_success.0"),
        ])
    );
    assert_ended(cancel_kit::ended(first).await, RunStatus::Success);
    assert_eq!(limits.steps(), load(1, 1, 0));

    rig.ends_in(&r2.run_id, "on_success.0", 8, 0);
    assert_ended(cancel_kit::ended(other).await, RunStatus::Success);
    assert_eq!(limits.steps(), load(1, 0, 0));
}

/// Case 45: a step waits for its pool, the others of its run do not.
#[tokio::test(flavor = "local")]
async fn case_45_a_step_waits_for_its_pool_the_others_do_not() {
    let kit = Kit::with_space_file(DB1);
    kit.fx.accept(POOL2, None).await;
    let limits = open_gate(8, &kit.fx.spaces);
    let starter = LimitedStarts::new(kit.engine(), Rc::clone(&limits));
    let engine = starter.engine();
    let (r1, r2) = (rid_ref(), second());

    let _first = match within("the answer of start_run", engine.start_run(start())).await {
        Ok(run) => run,
        Err(error) => panic!("start_run of R1 failed: {error:?}"),
    };
    kit.launched("a").await;
    let _other = match within("the answer of start_run", engine.start_run(start_with(8))).await {
        Ok(run) => run,
        Err(error) => panic!("start_run of R2 failed: {error:?}"),
    };
    // Each launch writes `x running` twice, around the call of the launcher.
    kit.fx.seen_times("b running", 4).await;
    kit.fx.seen_times("c running", 4).await;
    kit.fx.settle().await;

    let mut seen = launches(&kit.fx);
    seen.sort();
    let mut expected = launched(&[(&r1, "a"), (&r1, "b"), (&r1, "c"), (&r2, "b"), (&r2, "c")]);
    expected.sort();
    assert_eq!(seen, expected, "a of R2 is not launched");
    assert_eq!(pool_load(&limits, "demo", "db"), load(1, 1, 1));
    assert_eq!(limits.steps(), load(8, 5, 1));

    kit.ends("a", 5, 0).await;
    kit.fx.seen_times("start a", 2).await;
    assert!(
        launches(&kit.fx).contains(&(r2.run_id.to_string(), "a".to_owned())),
        "a of R2 is launched after the end of a of R1: {:?}",
        launches(&kit.fx)
    );
}

/// Case 46: a scheduled start is skipped.
#[tokio::test(flavor = "local")]
async fn case_46_a_scheduled_start_is_skipped() {
    let rig = Rig::accepted(SKIP1).await;
    let (_limits, starter) = rig_starts(&rig, 8);

    let first = scheduled_run("the first start", &starter, &due(1, 1, OnOverlap::Skip), 1).await;
    let before = store_calls(&rig.fx);
    scheduled_skip("the second start", &starter, &due(2, 1, OnOverlap::Skip), 2).await;
    assert_eq!(
        store_calls(&rig.fx),
        before,
        "no call of the store between the two answers"
    );
    assert_eq!(rig.fx.active().await, vec![first.clone()]);

    rig.launched_in(&first.run_id, "a").await;
    rig.ends_in(&first.run_id, "a", 5, 0);
    run_written(&rig.fx, "success", 1).await;
    assert_eq!(status_of(&rig.fx, &first).await, RunStatus::Success);

    let third = scheduled_run("the third start", &starter, &due(3, 1, OnOverlap::Skip), 3).await;
    assert_ne!(third, first);
}

/// Case 47: what a scheduled run is.
#[tokio::test(flavor = "local")]
async fn case_47_what_a_scheduled_run_is() {
    let rig = Rig::accepted(SKIP1).await;
    let (_limits, starter) = rig_starts(&rig, 8);
    let due_run = due(1, 1, OnOverlap::Skip);

    let run = scheduled_run("the start", &starter, &due_run, 7).await;

    assert_eq!(
        run,
        RunRef {
            space: due_run.space.clone(),
            workflow: due_run.workflow.clone(),
            run_id: RunId::new(rig.fx.clock.now(), 7),
        }
    );
    assert_eq!(run.run_id, rid(), "the time of the clock and the entropy 7");
    let context = rig.fx.stored_context(&run).await;
    assert_eq!(
        context.trigger,
        Trigger::Schedule {
            scheduled_for: due_run.scheduled_for,
        }
    );
    assert_eq!(context.started_by, Actor::Daemon);
    assert_eq!(context.interval, due_run.interval);
    assert_eq!(context.run_id, run.run_id);
}

/// Case 48: a start that fails is an error and keeps no place.
#[tokio::test(flavor = "local")]
async fn case_48_a_start_that_fails_is_an_error_and_keeps_no_place() {
    let rig = Rig::accepted(SKIP1).await;
    let (_limits, starter) = rig_starts(&rig, 8);
    let due_run = due(1, 1, OnOverlap::Skip);

    rig.fx.store.fail_create();
    match scheduled(&starter, &due_run, 1).await {
        Err(StartRunError::Create { .. }) => {}
        other => panic!("the start did not answer Err(StartRunError::Create): {other:?}"),
    }
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new(), "no run exists");

    let run = scheduled_run("the second start", &starter, &due_run, 2).await;
    assert_eq!(rig.fx.active().await, vec![run]);
}

/// Case 49: the queue of one.
#[tokio::test(flavor = "local")]
async fn case_49_the_queue_of_one() {
    let rig = Rig::accepted(QUEUE1).await;
    let (_limits, starter) = rig_starts(&rig, 8);

    let first = scheduled_run("the first start", &starter, &due(1, 1, OnOverlap::Queue), 1).await;
    let queued = scheduled_run(
        "the second start",
        &starter,
        &due(2, 1, OnOverlap::Queue),
        2,
    )
    .await;
    let before = store_calls(&rig.fx);
    scheduled_skip("the third start", &starter, &due(3, 1, OnOverlap::Queue), 3).await;
    assert_eq!(
        store_calls(&rig.fx),
        before,
        "a skipped start calls no store"
    );

    rig.launched_in(&first.run_id, "a").await;
    rig.fx.settle().await;
    assert_eq!(status_of(&rig.fx, &first).await, RunStatus::Running);
    assert_eq!(status_of(&rig.fx, &queued).await, RunStatus::Queued);
    assert_eq!(
        launches(&rig.fx),
        launched(&[(&first, "a")]),
        "nothing of the second run is launched while the first runs"
    );

    rig.ends_in(&first.run_id, "a", 5, 0);
    run_written(&rig.fx, "success", 1).await;
    rig.launched_in(&queued.run_id, "a").await;
    assert_eq!(status_of(&rig.fx, &first).await, RunStatus::Success);
    assert_eq!(status_of(&rig.fx, &queued).await, RunStatus::Running);
    assert_eq!(
        launches(&rig.fx),
        launched(&[(&first, "a"), (&queued, "a")])
    );

    let fourth = scheduled_run(
        "the fourth start",
        &starter,
        &due(4, 1, OnOverlap::Queue),
        4,
    )
    .await;
    rig.fx.settle().await;
    assert_eq!(status_of(&rig.fx, &fourth).await, RunStatus::Queued);
    scheduled_skip("the fifth start", &starter, &due(5, 1, OnOverlap::Queue), 5).await;
}

/// Case 50: a cancel frees the queue.
#[tokio::test(flavor = "local")]
async fn case_50_a_cancel_frees_the_queue() {
    let rig = Rig::accepted(QUEUE1).await;
    let (_limits, starter) = rig_starts(&rig, 8);
    let first = scheduled_run("the first start", &starter, &due(1, 1, OnOverlap::Queue), 1).await;
    let queued = scheduled_run(
        "the second start",
        &starter,
        &due(2, 1, OnOverlap::Queue),
        2,
    )
    .await;
    rig.launched_in(&first.run_id, "a").await;
    rig.fx.settle().await;
    assert_eq!(status_of(&rig.fx, &queued).await, RunStatus::Queued);

    if let Err(error) = cancel_of(starter.engine(), &queued).await {
        panic!("the cancel of the queued run failed: {error:?}");
    }
    run_written(&rig.fx, "cancelled", 1).await;
    assert_eq!(status_of(&rig.fx, &queued).await, RunStatus::Cancelled);

    let next = scheduled_run(
        "the start after the cancel",
        &starter,
        &due(3, 1, OnOverlap::Queue),
        3,
    )
    .await;
    rig.fx.settle().await;
    assert_eq!(status_of(&rig.fx, &next).await, RunStatus::Queued);
    scheduled_skip(
        "the further start",
        &starter,
        &due(4, 1, OnOverlap::Queue),
        4,
    )
    .await;
    assert_eq!(launches(&rig.fx), launched(&[(&first, "a")]));
}

/// Case 51: a run that needs attention keeps its place.
#[tokio::test(flavor = "local")]
async fn case_51_a_run_that_needs_attention_keeps_its_place() {
    let rig = Rig::accepted(SKIP1).await;
    let (limits, starter) = rig_starts(&rig, 8);

    let first = scheduled_run("the first start", &starter, &due(1, 1, OnOverlap::Skip), 7).await;
    assert_eq!(first, rid_ref());
    rig.launched("a").await;
    rig.ends_without("a", 5, Wait::Exit0);
    run_written(&rig.fx, &RunStatus::NeedsAttention.to_string(), 1).await;
    assert_eq!(status_of(&rig.fx, &first).await, RunStatus::NeedsAttention);
    assert_eq!(limits.steps(), load(8, 0, 0));

    scheduled_skip(
        "the start while the run rests in needs attention",
        &starter,
        &due(2, 1, OnOverlap::Skip),
        2,
    )
    .await;

    if let Err(error) = cancel_of(starter.engine(), &first).await {
        panic!("the cancel of the resting run failed: {error:?}");
    }
    run_written(&rig.fx, "cancelled", 1).await;
    assert_eq!(status_of(&rig.fx, &first).await, RunStatus::Cancelled);

    let next = scheduled_run(
        "the start after the cancel",
        &starter,
        &due(3, 1, OnOverlap::Skip),
        3,
    )
    .await;
    assert_ne!(next, first);
}

/// Case 52: a run that is cancelled before it asked.
#[tokio::test(flavor = "local")]
async fn case_52_a_run_that_is_cancelled_before_it_asked() {
    let rig = Rig::accepted(SKIP1).await;
    let (limits, starter) = rig_starts(&rig, 8);

    // Nothing between the answer of the start and the answer of the cancel gives way: the
    // file store completes every call in place.
    let first = scheduled_run("the first start", &starter, &due(1, 1, OnOverlap::Skip), 1).await;
    if let Err(error) = cancel_of(starter.engine(), &first).await {
        panic!("the cancel failed: {error:?}");
    }
    assert_busy(
        "reserve between the cancel and the first poll of the run task",
        &limits,
        1,
    );

    run_written(&rig.fx, "cancelled", 1).await;
    assert_eq!(status_of(&rig.fx, &first).await, RunStatus::Cancelled);
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing was launched");

    let next = scheduled_run(
        "the start after the cancel",
        &starter,
        &due(2, 1, OnOverlap::Skip),
        2,
    )
    .await;
    assert_ne!(next, first);
}

/// Case 84: the `always` command of a cancelled run waits for a place.
#[tokio::test(flavor = "local")]
async fn case_84_the_always_command_of_a_cancelled_run_waits() {
    let rig = Rig::accepted(ALWAYS2).await;
    let (limits, starter) = rig_starts(&rig, 1);

    let r1 = scheduled_run("the first start", &starter, &due(1, 2, OnOverlap::Skip), 7).await;
    let r2 = scheduled_run("the second start", &starter, &due(2, 2, OnOverlap::Skip), 8).await;
    assert_eq!((r1.clone(), r2.clone()), (rid_ref(), second()));

    rig.launched("a").await;
    rig.fx.settle().await;
    assert_eq!(limits.steps(), load(1, 1, 1));

    asked(cancel_of(starter.engine(), &r2).await);
    rig.fx.settle().await;
    assert_eq!(
        limits.steps(),
        load(1, 1, 1),
        "the always command of R2 waits"
    );
    assert_ne!(status_of(&rig.fx, &r2).await, RunStatus::Cancelled);
    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));

    rig.ends("a", 5, 0);
    rig.launched_in(&r2.run_id, "always.0").await;
    // The always command of R1 waits.
    steps_read(&rig.fx, &limits, load(1, 1, 1)).await;
    assert_eq!(
        launches(&rig.fx),
        launched(&[(&r1, "a"), (&r2, "always.0")])
    );

    rig.ends_in(&r2.run_id, "always.0", 6, 0);
    rig.launched("always.0").await;
    run_written(&rig.fx, "cancelled", 1).await;
    assert_eq!(status_of(&rig.fx, &r2).await, RunStatus::Cancelled);

    rig.ends("always.0", 7, 0);
    run_written(&rig.fx, "success", 1).await;
    assert_eq!(status_of(&rig.fx, &r1).await, RunStatus::Success);
    assert_eq!(limits.steps(), load(1, 0, 0));
}

/// Case 85: a `bind` that comes late.
#[tokio::test(flavor = "local")]
async fn case_85_a_bind_that_comes_late() {
    let rig = Rig::accepted(TWO).await;
    let (limits, starter) = rig_starts(&rig, 8);

    let reservation = allowed(
        "the reservation of the run",
        reserve_w(&limits, 2, OnOverlap::Skip),
    );
    let run = cancel_kit::start_run(starter.engine()).await;
    assert_eq!(run.run_ref(), rid_ref());
    rig.launched("a").await;
    reservation.bind(run);

    assert_busy(
        "reserve while the run holds a place and its reservation still waits",
        &limits,
        2,
    );

    rig.ends("a", 5, 0);
    run_written(&rig.fx, "success", 1).await;
    assert_eq!(status_of(&rig.fx, &rid_ref()).await, RunStatus::Success);

    let _free = allowed(
        "reserve after the run task has ended",
        reserve_w(&limits, 1, OnOverlap::Skip),
    );
}

/// Case 88: the look at a run task that has ended does not depend on the budget of the
/// caller.
#[tokio::test(flavor = "local")]
async fn case_88_the_look_does_not_depend_on_the_budget_of_the_caller() {
    let rig = Rig::accepted(ONE).await;
    let (_limits, starter) = rig_starts(&rig, 8);
    let starter = Rc::new(starter);

    let first = scheduled_run("the first start", &*starter, &due(1, 1, OnOverlap::Skip), 1).await;
    if let Err(error) = cancel_of(starter.engine(), &first).await {
        panic!("the cancel failed: {error:?}");
    }
    run_written(&rig.fx, "cancelled", 1).await;
    assert_eq!(status_of(&rig.fx, &first).await, RunStatus::Cancelled);

    let task = {
        let starter = Rc::clone(&starter);
        let next = due(2, 1, OnOverlap::Skip);
        tokio::task::spawn_local(async move {
            let mut turns = 0_u32;
            while tokio::task::coop::has_budget_remaining() {
                tokio::task::coop::consume_budget().await;
                turns += 1;
            }
            let answer = starter.start_scheduled(&next, 2).await;
            (turns, answer)
        })
    };
    let (turns, answer) = match within("the task that uses its budget up", task).await {
        Ok(done) => done,
        Err(error) => panic!("the task that uses its budget up failed: {error}"),
    };

    assert!(turns >= 1, "the loop ran {turns} times");
    match answer {
        Ok(Started::Run(next)) => assert_ne!(next, first),
        other => panic!("the start did not answer Ok(Started::Run): {other:?}"),
    }
}
