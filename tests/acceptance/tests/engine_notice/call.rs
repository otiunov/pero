//! The call and the list: the cases 1 to 4 and 8 (specification, 5.1, 5.2, 5.9).

use std::collections::BTreeMap;
use std::rc::Rc;

use pero_acceptance::within;
use pero_contracts::Duration;
use pero_contracts::state::{Attempt, Exit, FailureReason};
use pero_engine::{Notice, NoticeCommand, NoticeError, StepLaunch};

use crate::kit::{
    Bench, HOOK_VALUE, K0, K1, K2, S_PAIR, S_THREE, S_TWO, START_K0, START_K1, START_K2, call,
    commands_of, env, id, key, note, opened, report, report_of, with,
};
use crate::support::{at, exited, names, process, space};
use crate::told::TEXT;

/// The body of the workflow of case 4, after `HEAD`: it has a `notify` block of its own that
/// replaces the default of the space.
const OWN_NOTIFY: &str = "steps:\n  - {id: a, run: echo a}\nnotify:\n  mode: replace\n  failed:\n    - {run: echo own}\n";

/// One row of the launch table of case 1.
struct Row<'a> {
    index: u32,
    id_secs: u64,
    command: &'a str,
    workdir: String,
    env: BTreeMap<String, String>,
    timeout: u64,
    mask: Vec<String>,
}

/// Fails unless the launch is the row of the table.
fn assert_launch(bench: &Bench, launch: &StepLaunch, row: &Row<'_>) {
    let place = id(row.id_secs, row.index);
    let k = key(row.index);
    assert_eq!(launch.run_id, place, "the id of the launch of {k}");
    assert_eq!(launch.step, k);
    assert_eq!(launch.attempt, 1, "the attempt of the launch of {k}");
    assert_eq!(launch.command, row.command);
    assert_eq!(launch.workdir, row.workdir, "the workdir of {k}");
    assert_eq!(launch.env, row.env, "the environment of {k}");
    assert_eq!(
        launch.timeout,
        Some(Duration::from_secs(row.timeout)),
        "the timeout of {k}"
    );
    assert_eq!(launch.grace, Duration::from_secs(60), "the grace of {k}");
    assert_eq!(launch.result_file, bench.result_file(&place));
    assert_eq!(launch.log_file, bench.log_file(&place));
    assert_eq!(launch.mask, row.mask, "the mask of {k}");
}

#[tokio::test(flavor = "local")]
async fn case_01_two_commands_run_in_order_each_in_a_place_of_its_own() {
    let bench = Bench::with_space_file(S_TWO);
    let jobs = bench.fx.folder("apps/jobs");
    bench.fx.provider.set(&[("HOOK_TOKEN", HOOK_VALUE)]);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    // Nothing follows while `K0` runs: the list of events holds its launch only.
    bench.fx.settle().await;
    assert_eq!(bench.fx.names(), names(&[START_K0]), "while K0 ran");
    assert!(
        bench.has_place(&id(0, 0)),
        "the place of K0 is no folder while K0 runs"
    );

    bench.ends(K0, 5, exited(0));
    bench.fx.seen(START_K1).await;
    assert!(
        !bench.place_exists(&id(0, 0)),
        "the place of K0 is still there when K1 is launched"
    );
    assert!(
        bench.has_place(&id(5, 1)),
        "the place of K1 is no folder when K1 is launched"
    );
    bench.ends(K1, 9, exited(0));
    let report = report(task).await;

    assert_eq!(
        report.commands,
        vec![
            NoticeCommand::new(
                key(0),
                Attempt {
                    ended_at: Some(at(5)),
                    exit_code: Some(0),
                    process: Some(process()),
                    ..opened(0)
                }
            ),
            NoticeCommand::new(
                key(1),
                Attempt {
                    ended_at: Some(at(9)),
                    exit_code: Some(0),
                    process: Some(process()),
                    ..opened(5)
                }
            ),
        ]
    );
    for command in &report.commands {
        assert!(command.succeeded(), "{command:?}");
    }
    assert_eq!(bench.fx.names(), names(&[START_K0, "fetch", START_K1]));

    let launches = bench.fx.launches();
    assert_eq!(launches.len(), 2);
    let shared = with(env("w", TEXT), &[("PERO_VAR_TEAM", "data")]);
    assert_launch(
        &bench,
        &launches[0],
        &Row {
            index: 0,
            id_secs: 0,
            command: "echo n0",
            workdir: format!("{}/apps", bench.fx.root),
            env: shared.clone(),
            timeout: 30,
            mask: Vec::new(),
        },
    );
    assert_launch(
        &bench,
        &launches[1],
        &Row {
            index: 1,
            id_secs: 5,
            command: "echo n1",
            workdir: jobs,
            env: with(shared, &[("HOOK_TOKEN", HOOK_VALUE)]),
            timeout: 45,
            mask: vec![HOOK_VALUE.to_owned()],
        },
    );
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the answer"
    );
}

#[tokio::test(flavor = "local")]
async fn case_02_an_empty_list_answers_at_once_and_touches_nothing() {
    let bench = Bench::bare();
    let engine = bench.engine();

    let answer = within("the answer of notify_failed", engine.notify_failed(note())).await;

    let report = report_of(answer);
    assert!(report.commands.is_empty(), "{report:?}");
    assert_eq!(bench.fx.names(), Vec::<String>::new());
    assert_eq!(bench.fx.data_tree(), BTreeMap::new());
}

#[tokio::test(flavor = "local")]
async fn case_03_form_1_an_unknown_space_is_the_error_of_the_call() {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();
    let notice = Notice::new(space("nowhere"), TEXT, 7);

    let answer = within("the answer of notify_failed", engine.notify_failed(notice)).await;

    let error = match answer {
        Ok(report) => panic!("a notice for an unknown space has a report: {report:?}"),
        Err(error) => error,
    };
    assert_eq!(error.to_string(), "the space nowhere is not known");
    let NoticeError::UnknownSpace { space: named } = error else {
        panic!("the error is not UnknownSpace: {error:?}");
    };
    assert_eq!(named, space("nowhere"));
    // Nothing ran.
    bench.fx.settle().await;
    assert_eq!(bench.fx.names(), Vec::<String>::new());
    assert_eq!(bench.fx.data_tree(), BTreeMap::new());
}

#[tokio::test(flavor = "local")]
async fn case_03_form_2_a_call_that_is_never_polled_does_nothing() {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();

    let never_polled = engine.notify_failed(note());
    drop(never_polled);

    bench.fx.settle().await;
    assert_eq!(bench.fx.names(), Vec::<String>::new());
    assert_eq!(bench.fx.data_tree(), BTreeMap::new());
}

#[tokio::test(flavor = "local")]
async fn case_04_nothing_is_asked_of_the_gate_or_of_the_history_and_nothing_is_kept() {
    let bench = Bench::with_space_file(S_PAIR);
    let acceptance = bench.fx.accept(OWN_NOTIFY, None).await;
    assert_eq!(acceptance.accepted.version, 1, "{acceptance:?}");
    let history = bench.history();
    let engine = bench
        .engine()
        .with_gate(bench.fx.gate_at_once())
        .with_history(Rc::clone(&history));
    let before = bench.fx.data_tree();
    assert!(!before.is_empty(), "the accepted workflow left no file");

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(1));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    assert_eq!(commands[0].attempt.reason, Some(FailureReason::ExitCode));
    // No `ask …`, no `grant` and no `drop …`.
    assert_eq!(bench.fx.names(), names(&[START_K0, START_K1]));
    assert_eq!(history.calls(), 0, "the calls of the history");
    let run: Vec<String> = bench
        .fx
        .launches()
        .into_iter()
        .map(|launch| launch.command)
        .collect();
    assert_eq!(run, ["echo n0", "echo n1"]);
    // The stand-in found no state of a step and no output folder at either launch.
    assert_eq!(
        bench.found_at_launches(),
        [(K0.to_owned(), false, false), (K1.to_owned(), false, false)]
    );
    let mut expected = before;
    expected.insert("commands".to_owned(), None);
    assert_eq!(bench.fx.data_tree(), expected);
    assert_eq!(bench.fx.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_08_a_command_that_fails_does_not_stop_the_next_one() {
    let bench = Bench::with_space_file(S_THREE);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 1, exited(3));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 2, Exit::Signaled { signal: 9 });
    bench.fx.seen(START_K2).await;
    bench.ends(K2, 3, exited(0));
    let report = report(task).await;

    assert_eq!(
        report.commands,
        vec![
            NoticeCommand::new(
                key(0),
                Attempt {
                    ended_at: Some(at(1)),
                    exit_code: Some(3),
                    reason: Some(FailureReason::ExitCode),
                    process: Some(process()),
                    ..opened(0)
                }
            ),
            NoticeCommand::new(
                key(1),
                Attempt {
                    ended_at: Some(at(2)),
                    signal: Some(9),
                    reason: Some(FailureReason::Signal),
                    process: Some(process()),
                    ..opened(1)
                }
            ),
            NoticeCommand::new(
                key(2),
                Attempt {
                    ended_at: Some(at(3)),
                    exit_code: Some(0),
                    process: Some(process()),
                    ..opened(2)
                }
            ),
        ]
    );
    let succeeded: Vec<bool> = report
        .commands
        .iter()
        .map(NoticeCommand::succeeded)
        .collect();
    assert_eq!(succeeded, [false, false, true]);
    assert_eq!(bench.fx.launched_steps(), [K0, K1, K2]);
}
