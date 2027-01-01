//! The checks of a start, the place and its id: the cases 14 to 21 (specification, 5.3, 5.4,
//! 5.6).

use std::fs;

use pero_acceptance::{t0, within};
use pero_contracts::RunId;
use pero_engine::{Notice, StepLaunch};

use crate::kit::{
    Bench, HOOK_VALUE, K0, K1, S_NOWHERE, S_ONE, S_PAIR, S_RESERVED, S_SECRET, S_SRC, START_K0,
    START_K1, ZED_VALUE, call, commands_of, detail_of, env, id, key, note, report, report_of,
    start_failed, with,
};
use crate::support::{at, demo, exited, names, secret_name, w};
use crate::told::TEXT;

#[tokio::test(flavor = "local")]
async fn case_14_the_secrets_reach_the_command_and_are_fetched_after_the_place_is_made() {
    let bench = Bench::with_space_file(S_SECRET);
    bench
        .fx
        .provider
        .set(&[("HOOK_TOKEN", HOOK_VALUE), ("ZED_TOKEN", ZED_VALUE)]);
    bench.fx.provider.watch(&bench.place(&id(0, 0)));
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(0));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    commands_of(&report, &[key(0), key(1)]);
    assert_eq!(bench.fx.names(), names(&["fetch", START_K0, START_K1]));
    // One call, for the space of the notice, with the names in the order of the command,
    // and the place was a folder when the provider was called.
    assert_eq!(
        bench.fetches(),
        vec![(
            demo(),
            vec![secret_name("ZED_TOKEN"), secret_name("HOOK_TOKEN")],
            Some(true)
        )]
    );
    let first = bench.launch(K0);
    assert_eq!(
        first.env,
        with(
            env("w", TEXT),
            &[("HOOK_TOKEN", HOOK_VALUE), ("ZED_TOKEN", ZED_VALUE)]
        ),
        "the environment of K0"
    );
    // The order of the names, not that of the command.
    assert_eq!(first.mask, [HOOK_VALUE, ZED_VALUE]);
    let second = bench.launch(K1);
    assert_eq!(second.env, env("w", TEXT), "the environment of K1");
    assert_eq!(second.mask, Vec::<String>::new());
    let debug = format!("{report:?}");
    assert!(
        !debug.contains(HOOK_VALUE) && !debug.contains(ZED_VALUE),
        "the Debug text of the report holds a secret value"
    );
}

#[tokio::test(flavor = "local")]
async fn case_15_secrets_that_cannot_be_fetched() {
    let bench = Bench::with_space_file(S_SECRET);
    bench.fx.provider.refuse();
    bench.fx.provider.watch(&bench.place(&id(0, 0)));
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K1).await;
    assert!(
        !bench.place_exists(&id(0, 0)),
        "the place of K0 is still there when K1 is launched"
    );
    bench.ends(K1, 5, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    let attempt = &commands[0].attempt;
    let detail = detail_of(attempt);
    assert!(
        detail.starts_with("cannot fetch the secrets: "),
        "{detail:?}"
    );
    assert_eq!(*attempt, start_failed(0, detail));
    // The launcher was not called for K0.
    assert_eq!(bench.fx.names(), names(&["fetch", START_K1]));
    let fetches = bench.fetches();
    assert_eq!(fetches.len(), 1);
    assert_eq!(fetches[0].2, Some(true), "the place at the fetch");
    assert_eq!(bench.launch(K1).run_id, id(0, 1));
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the answer"
    );
}

#[tokio::test(flavor = "local")]
async fn case_16_a_secret_with_a_reserved_name() {
    let bench = Bench::with_space_file(S_RESERVED);
    bench.fx.provider.set(&[
        ("HOOK_TOKEN", HOOK_VALUE),
        ("PERO_X", "x-206-not-real"),
        ("PERO_Y", "y-206-not-real"),
    ]);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K1).await;
    // The refused command made no id and no place: K1 has the first id, and its place is
    // the one entry.
    assert_eq!(bench.launch(K1).run_id, id(0, 0));
    assert_eq!(bench.held(), [id(0, 0).to_string()]);
    bench.ends(K1, 5, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    assert_eq!(
        commands[0].attempt,
        start_failed(
            0,
            "the secret PERO_Y has a reserved name and cannot be passed to a step"
        )
    );
    // No `fetch`.
    assert_eq!(bench.fx.names(), names(&[START_K1]));
}

/// The first and the third form of case 17: on `S_SRC` with the folder `ROOT/clone/ops`, the
/// call with the notice that `notice_for` makes from `ROOT`; `K0` ends with code 0 at
/// T0 + 5 s and `K1` with code 0 at T0 + 6 s. Both succeeded, `K0` ran in `ROOT/clone/ops`
/// and `K1` in `ROOT/apps`.
async fn below_the_source_root(notice_for: impl FnOnce(&str) -> Notice) {
    let bench = Bench::with_space_file(S_SRC);
    let ops = bench.fx.folder("clone/ops");
    let engine = bench.engine();

    let task = call(&engine, notice_for(&bench.fx.root));
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(0));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    for command in commands_of(&report, &[key(0), key(1)]) {
        assert!(command.succeeded(), "{command:?}");
    }
    assert_eq!(bench.launch(K0).workdir, ops);
    assert_eq!(bench.launch(K1).workdir, format!("{}/apps", bench.fx.root));
}

#[tokio::test(flavor = "local")]
async fn case_17_form_1_a_working_directory_below_the_source_root() {
    below_the_source_root(|root| note().source_root(format!("{root}/clone"))).await;
}

#[tokio::test(flavor = "local")]
async fn case_17_form_2_without_a_source_root_the_command_does_not_start() {
    let bench = Bench::with_space_file(S_SRC);
    bench.fx.folder("clone/ops");
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 5, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    assert_eq!(
        commands[0].attempt,
        start_failed(
            0,
            "cannot find the working directory: the working directory \"./ops\" is relative to the source of the workflow, and the workflow has no source root"
        )
    );
    assert_eq!(bench.fx.names(), names(&[START_K1]));
    assert_eq!(bench.launch(K1).run_id, id(0, 0));
}

#[tokio::test(flavor = "local")]
async fn case_17_form_3_the_last_source_root_wins() {
    below_the_source_root(|root| {
        note()
            .source_root(format!("{root}/elsewhere"))
            .source_root(format!("{root}/clone"))
    })
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_18_a_working_directory_that_is_not_found() {
    let bench = Bench::with_space_file(S_NOWHERE);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 5, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    let attempt = &commands[0].attempt;
    let detail = detail_of(attempt);
    assert!(
        detail.starts_with("cannot find the working directory: "),
        "{detail:?}"
    );
    assert_eq!(*attempt, start_failed(0, detail));
    assert_eq!(bench.fx.names(), names(&[START_K1]));
    assert_eq!(bench.launch(K1).run_id, id(0, 0));
}

#[tokio::test(flavor = "local")]
async fn case_19_the_place_cannot_be_made() {
    let bench = Bench::with_space_file(S_SECRET);
    bench
        .fx
        .provider
        .set(&[("HOOK_TOKEN", HOOK_VALUE), ("ZED_TOKEN", ZED_VALUE)]);
    bench.fx.folder("data");
    let commands_path = bench.commands();
    fs::write(&commands_path, b"x").expect("a file can be written at COMMANDS");
    let engine = bench.engine();

    // No command is launched, so the call answers by itself.
    let answer = within("the answer of notify_failed", engine.notify_failed(note())).await;

    let report = report_of(answer);
    for command in commands_of(&report, &[key(0), key(1)]) {
        let detail = detail_of(&command.attempt);
        assert!(
            detail.starts_with("cannot make the place of the command: "),
            "{}: {detail:?}",
            command.key
        );
        assert_eq!(command.attempt, start_failed(0, detail), "{}", command.key);
    }
    // No launch, and no `fetch` for K0, whose secrets come after its place.
    assert_eq!(bench.fx.names(), Vec::<String>::new());
    assert_eq!(
        fs::read(&commands_path).expect("COMMANDS can still be read as a file"),
        b"x"
    );
}

/// Fails unless the launch has this id and the two files of its place.
fn assert_in_place(bench: &Bench, launch: &StepLaunch, place: &RunId) {
    assert_eq!(launch.run_id, *place);
    assert_eq!(launch.result_file, bench.result_file(place));
    assert_eq!(launch.log_file, bench.log_file(place));
}

#[tokio::test(flavor = "local")]
async fn case_20_a_taken_id_gives_the_next_one() {
    let bench = Bench::with_space_file(S_ONE);
    bench.take(&id(0, 0)).await;
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0)]);
    assert!(commands[0].succeeded(), "{:?}", commands[0]);
    assert_in_place(&bench, &bench.launch(K0), &id(0, 1));
    // The place of the test is still there, and nothing else.
    assert_eq!(bench.held(), [id(0, 0).to_string()]);
}

#[tokio::test(flavor = "local")]
async fn case_20_form_2_the_entropy_wraps() {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();
    let notice = Notice::new(demo(), TEXT, u32::MAX).workflow(w());

    let task = call(&engine, notice);
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(0));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    for command in commands_of(&report, &[key(0), key(1)]) {
        assert!(command.succeeded(), "{command:?}");
    }
    // The id number 0 has the entropy of the notice, and the id number 1 wraps to 0.
    assert_in_place(&bench, &bench.launch(K0), &RunId::new(t0(), u32::MAX));
    assert_in_place(&bench, &bench.launch(K1), &RunId::new(at(5), 0));
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the answer"
    );
}

#[tokio::test(flavor = "local")]
async fn case_21_sixteen_taken_ids_end_one_command_and_the_count_goes_on() {
    let bench = Bench::with_space_file(S_PAIR);
    let mut taken = Vec::new();
    for n in 0..16 {
        bench.take(&id(0, n)).await;
        taken.push(id(0, n).to_string());
    }
    taken.sort();
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 5, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    assert_eq!(
        commands[0].attempt,
        start_failed(0, "no free command id after 16 tries")
    );
    assert_eq!(bench.fx.names(), names(&[START_K1]));
    // `ID(0, 16)`: the count of the ids goes on over the commands of the call.
    let launch = bench.launch(K1);
    assert_eq!(launch.run_id, id(0, 16));
    assert_eq!(launch.run_id, RunId::new(t0(), 23));
    assert_eq!(launch.run_id.to_string(), "2026-12-25T03-00-00Z_000n");
    assert_eq!(bench.held(), taken, "COMMANDS after the answer");
}

#[tokio::test(flavor = "local")]
async fn case_21_form_2_fifteen_taken_ids_leave_the_sixteenth() {
    let bench = Bench::with_space_file(S_PAIR);
    let mut taken = Vec::new();
    for n in 0..15 {
        bench.take(&id(0, n)).await;
        taken.push(id(0, n).to_string());
    }
    taken.sort();
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(0));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    for command in commands_of(&report, &[key(0), key(1)]) {
        assert!(command.succeeded(), "{command:?}");
    }
    assert_eq!(bench.fx.names(), names(&[START_K0, START_K1]));
    // The sixteenth id of `K0` is tried and is free.
    assert_in_place(&bench, &bench.launch(K0), &id(0, 15));
    assert_eq!(bench.launch(K1).run_id, id(5, 16));
    assert_eq!(bench.held(), taken, "COMMANDS after the answer");
}
