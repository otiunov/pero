//! The step of the definition with a real wrapper: the cases 25 to 29 (specification, W6 to
//! W9, and W3, W4, D8, D14 and D15). The engine runs in the test process; the one attempt of
//! the step is a real `pero wrapper`. The program of the step is a script of the test: no
//! case of this block starts the cleanup (T4).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use pero_acceptance::{poll_until, t0, within};
use pero_contracts::Duration;
use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_ops::ensure_built_in;
use pero_wrapper::GROUP_POLL;

use crate::fixture::{Fix, HOLD, record};
use crate::support::{
    TEXT, copy_of, created, exists, ops, pass, prune, read_file, refused, text_of,
};

/// The text of a file that the program wrote.
fn text_beside(fix: &Fix, suffix: &str) -> String {
    let path = fix.beside(suffix);
    match String::from_utf8(read_file(&path)) {
        Ok(text) => text,
        Err(error) => panic!("the file {path:?} is not UTF-8: {error}"),
    }
}

/// `P.args` holds the three lines `2`, `prune`, `--step`.
#[track_caller]
fn assert_args(fix: &Fix) {
    assert_eq!(text_beside(fix, "args"), "2\nprune\n--step\n");
}

/// A path with every link resolved.
fn canonical(path: &str) -> String {
    match fs::canonicalize(path) {
        Ok(path) => text_of(&path),
        Err(error) => panic!("cannot resolve the path {path:?}: {error}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_25_the_step_starts_the_executable_of_the_space_with_prune_and_step() {
    let fix = Fix::new(&record(0)).await;
    // The fixture holds W3 for a space that `pero-config` built: the real check passed.
    let data_root = text_of(fix.sandbox.data_root());
    assert_eq!(
        fix.vars,
        [
            ("PERO_EXE".to_owned(), fix.program.clone()),
            ("PRUNE_DATA_ROOT".to_owned(), data_root.clone()),
            ("PRUNE_KEEP_RUNS".to_owned(), "90d".to_owned()),
        ]
    );

    let (_, end) = fix.run_to_its_end().await;

    match end {
        Ok(status) => assert_eq!(status, RunStatus::Success),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
    assert_args(&fix);

    let text = text_beside(&fix, "env");
    let mut found = BTreeMap::new();
    for line in text.lines() {
        for start in ["HOME=", "PERO_CONFIG=", "PERO_TEST_CLOCK=", "PERO_DAEMON_"] {
            assert!(
                !line.starts_with(start),
                "the environment of the program holds the line {line:?}"
            );
        }
        let Some((name, value)) = line.split_once('=') else {
            panic!("a line of the environment of the program is no variable: {line:?}");
        };
        let twice = found.insert(name.to_owned(), value.to_owned());
        assert_eq!(twice, None, "the variable {name} is there twice");
    }
    let of_the_space: BTreeMap<String, String> = found
        .into_iter()
        .filter(|(name, _)| name.starts_with("PERO_VAR_"))
        .collect();
    let expected: BTreeMap<String, String> = [
        ("PERO_VAR_PERO_EXE", fix.program.clone()),
        ("PERO_VAR_PRUNE_DATA_ROOT", data_root),
        ("PERO_VAR_PRUNE_KEEP_RUNS", "90d".to_owned()),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect();
    assert_eq!(of_the_space, expected);

    let cwd = text_beside(&fix, "cwd");
    assert_eq!(
        canonical(cwd.trim_end_matches('\n')),
        canonical(&text_of(fix.sandbox.apps_root()))
    );
}

#[tokio::test(flavor = "local")]
async fn case_26_a_path_with_a_space_and_a_dollar_sign_is_started_as_it_is() {
    let fix = Fix::in_folder("a b$c", &record(0)).await;
    assert!(fix.program.ends_with("/a b$c/program"), "{:?}", fix.program);

    let (_, end) = fix.run_to_its_end().await;

    match end {
        Ok(status) => assert_eq!(status, RunStatus::Success),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
    assert_args(&fix);
}

#[tokio::test(flavor = "local")]
async fn case_27_a_cleanup_that_fails_is_a_failed_run_with_one_attempt() {
    let fix = Fix::new(&record(1)).await;

    let (run, end) = fix.run_to_its_end().await;

    match end {
        Ok(status) => assert_eq!(status, RunStatus::Failed),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
    let state = fix.stored_step(&run).await;
    assert_eq!(state.status, StepStatus::Failed);
    assert_eq!(state.attempts.len(), 1, "{:?}", state.attempts);
    assert_eq!(state.attempts[0].exit_code, Some(1));
    assert_args(&fix);
}

#[tokio::test(flavor = "local")]
async fn case_28_without_the_variables_the_check_refuses_and_the_step_starts_nothing() {
    // The space file of `ops` has no `[vars]`.
    let fix = Fix::prepare("tools", &record(0), false);

    // The call with the real check is looked at first.
    let report = refused(fix.ensure_with_the_real_check().await, &ops(), &prune());
    assert_eq!(report.findings.len(), 2, "{:?}", report.findings);
    for name in ["PERO_EXE", "PRUNE_DATA_ROOT"] {
        let naming = report
            .findings
            .iter()
            .filter(|finding| finding.message.contains(name))
            .count();
        assert_eq!(
            naming, 1,
            "the findings that name {name}: {:?}",
            report.findings
        );
    }
    assert_eq!(copy_of(&fix.store, &ops(), &prune()).await, None);

    // Then the definition is written with a check that passes.
    let calls = Cell::new(0);
    let answer = within(
        "the write of the definition",
        ensure_built_in(
            &*fix.store,
            &ops(),
            &prune(),
            TEXT,
            t0(),
            pass(TEXT, &calls),
        ),
    )
    .await;
    let (accepted, _) = created(answer);
    assert_eq!(accepted.version, 1);

    let (run, end) = fix.run_to_its_end().await;

    match end {
        Ok(status) => assert_eq!(status, RunStatus::Failed),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
    let state = fix.stored_step(&run).await;
    assert_eq!(state.attempts.len(), 1, "{:?}", state.attempts);
    match state.attempts[0].exit_code {
        Some(code) => assert_ne!(code, 0),
        None => panic!("the attempt has no exit code: {:?}", state.attempts[0]),
    }
    // The program was not started.
    assert!(!exists(&fix.beside("args")));
}

#[tokio::test(flavor = "local")]
async fn case_29_the_step_is_stopped_after_three_hours() {
    // The program ends by itself after 25 seconds, also when the test fails or the wrapper
    // does nothing.
    let fix = Fix::new(HOLD).await;

    let run = fix.started().await;
    let address = run.run_ref();
    let end = tokio::task::spawn_local(run.end());
    let ready = fix.beside("ready");
    poll_until("the file of the program that says it runs", || {
        Path::new(&ready).is_file().then_some(())
    })
    .await;
    assert_eq!(fix.active().await, std::slice::from_ref(&address));

    // The three hours pass on the clock of the wrapper, which is the clock file of the
    // sandbox. Then the wrapper polls the group of the command on that clock, so the test
    // moves it at every poll that finds the run unfinished. The clock of the engine stands
    // still. How many moves that takes is not asserted.
    let Some(limit) = t0().checked_add(Duration::from_secs(3 * 60 * 60)) else {
        panic!("T0 + 3 hours is no timestamp");
    };
    fix.sandbox.clock().set(limit);
    poll_until("the end of the run", || {
        if end.is_finished() {
            return Some(());
        }
        fix.sandbox.clock().advance(GROUP_POLL);
        None
    })
    .await;
    let answer = match within("the answer of the task that awaits the end", end).await {
        Ok(answer) => answer,
        Err(error) => panic!("the task that awaits the end of the run failed: {error}"),
    };

    match answer {
        Ok(status) => assert_eq!(status, RunStatus::Failed),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
    let state = fix.stored_step(&address).await;
    assert_eq!(state.attempts.len(), 1, "{:?}", state.attempts);
    assert_eq!(state.attempts[0].reason, Some(FailureReason::Timeout));
    let result = fix.stored_result(&address).await;
    assert!(
        result.ended_at >= limit,
        "the attempt ended at {}, before the three hours had passed",
        result.ended_at
    );
    assert_eq!(fix.active().await, []);
}
