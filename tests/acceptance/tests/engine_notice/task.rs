//! The task of a call, and time: the cases 22, 23, 25 and 26 (specification, 5.3, 5.9, 5.10).

use std::collections::BTreeSet;

use pero_acceptance::within;
use pero_contracts::RunId;
use pero_contracts::state::{Attempt, Exit, FailureReason, StepResult, StopCause};
use pero_engine::NoticeCommand;

use crate::kit::{
    Bench, K0, K1, S_ONE, S_PAIR, START_K0, START_K1, call, commands_of, id, key, note, opened,
    report,
};
use crate::support::{at, exited, names, process};

#[tokio::test(flavor = "local")]
async fn case_22_two_calls_at_once_share_no_place_and_an_equal_call_runs_the_list_again() {
    let bench = Bench::with_space_file(S_ONE);
    let engine = bench.engine();

    let first = call(&engine, note());
    let second = call(&engine, note());
    bench.fx.seen_times(START_K0, 2).await;
    let launches = bench.fx.launches();
    assert_eq!(launches.len(), 2);
    let ids: BTreeSet<RunId> = launches
        .iter()
        .map(|launch| launch.run_id.clone())
        .collect();
    assert_eq!(ids, BTreeSet::from([id(0, 0), id(0, 1)]));
    assert_ne!(launches[0].result_file, launches[1].result_file);
    for launch in &launches {
        assert!(
            bench.has_place(&launch.run_id),
            "the place {} is no folder while both calls run",
            launch.run_id
        );
    }
    // Each command ends through its own launch.
    bench.ends_of(&launches[0], 5, exited(0));
    bench.ends_of(&launches[1], 5, exited(0));
    for task in [first, second] {
        let report = report(task).await;
        let commands = commands_of(&report, &[key(0)]);
        assert!(commands[0].succeeded(), "{:?}", commands[0]);
    }

    // A later call with an equal notice runs the list again.
    let third = call(&engine, note());
    bench.fx.seen_times(START_K0, 3).await;
    let launches = bench.fx.launches();
    assert_eq!(launches.len(), 3);
    assert_eq!(launches[2].run_id, id(5, 0));
    bench.ends_of(&launches[2], 6, exited(0));
    let report = report(third).await;

    commands_of(&report, &[key(0)]);
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the calls"
    );
}

#[tokio::test(flavor = "local")]
async fn case_23_a_call_that_is_dropped_still_runs_every_command_and_removes_every_place() {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    task.abort();
    match within("the end of the aborted call", task).await {
        Ok(answer) => panic!("the aborted call answered: {answer:?}"),
        Err(error) => assert!(error.is_cancelled(), "{error}"),
    }
    // Nothing follows, and the place of K0 is still there.
    bench.fx.settle().await;
    assert_eq!(bench.fx.names(), names(&[START_K0]));
    assert!(
        bench.has_place(&id(0, 0)),
        "the place of K0 is gone after the call was dropped"
    );

    bench.ends(K0, 5, exited(0));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    bench.fx.settle().await;

    assert_eq!(bench.fx.names(), names(&[START_K0, START_K1]));
    assert_eq!(bench.launch(K1).run_id, id(5, 1));
    assert_eq!(bench.held(), Vec::<String>::new(), "COMMANDS at the end");
}

#[tokio::test(flavor = "local")]
async fn case_25_the_engine_sets_no_timer_and_stops_nothing() {
    const DAY: u64 = 86_400;
    let bench = Bench::with_space_file(S_ONE);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    // Far beyond the timeout of 30 s and the grace.
    bench.fx.clock.set(at(DAY));
    bench.fx.settle().await;
    assert!(
        !task.is_finished(),
        "the call answered when the clock had passed the timeout"
    );
    assert_eq!(bench.fx.names(), names(&[START_K0]));
    assert!(
        bench.has_place(&id(0, 0)),
        "the place of K0 is gone before K0 ended"
    );

    let launch = bench.launch(K0);
    let result = StepResult {
        stop: Some(StopCause::Timeout),
        ..bench.result(&launch, at(DAY + 1), Exit::Signaled { signal: 15 })
    };
    bench.ends_with_of(&launch, DAY + 1, &result);
    let report = report(task).await;

    assert_eq!(
        report.commands,
        vec![NoticeCommand::new(
            key(0),
            Attempt {
                ended_at: Some(at(DAY + 1)),
                signal: Some(15),
                reason: Some(FailureReason::Timeout),
                process: Some(process()),
                ..opened(0)
            }
        )]
    );
    // No `stop …`: the fixture checks that again when it is dropped.
    assert_eq!(bench.fx.names(), names(&[START_K0]));
}

#[tokio::test(flavor = "local")]
async fn case_26_a_launcher_that_names_no_process() {
    let bench = Bench::with_space_file(S_ONE);
    bench.fx.launcher.without_process();
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(0));
    let report = report(task).await;

    assert_eq!(
        report.commands,
        vec![NoticeCommand::new(
            key(0),
            Attempt {
                ended_at: Some(at(5)),
                exit_code: Some(0),
                ..opened(0)
            }
        )]
    );
}
