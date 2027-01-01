//! Hooks and notifications as real commands: the cases 29 to 31 (specification, 5.2, 5.3,
//! 5.5 to 5.8). Every command ends by itself at once.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use pero_acceptance::{t0, tree};
use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_contracts::workflow::{ParamName, ParamValue};
use pero_contracts::{Duration, RunId, Timestamp};
use pero_state::RunStore;

use crate::kit::{
    TOKEN_202, assert_status, engine, key_of, log_texts, result_of, run_to_its_end, set_clocks,
    state_of, stored, stored_entries,
};
use crate::support::{Real, rid_ref};

/// `REAL_HOOKS` of the test cases, after `HEAD`.
const REAL_HOOKS: &str = "steps:\n  - id: a\n    run: echo a > \"$PERO_OUTPUT_DIR/data\"\non_success:\n  - run: echo \"$PERO_EVENT $PERO_RUN_STATUS $PERO_SPACE $PERO_WORKFLOW [$PERO_FAILED_STEP]\"; echo \"$PERO_RUN_DIR\"; cat \"$PERO_INPUTS_DIR/a/output/data\"\nalways:\n  - run: echo \"$PERO_EVENT\" > \"$PERO_OUTPUT_DIR/seen\"\n";

/// `REAL_FAIL` of the test cases, after `HEAD`.
const REAL_FAIL: &str = "steps:\n  - id: a\n    run: exit 1\non_success:\n  - run: echo never\non_failure:\n  - secrets: [TOKEN]\n    run: echo \"bad $PERO_FAILED_STEP $TOKEN\"; exit 3\n  - run: echo \"$PERO_EVENT $PERO_RUN_STATUS\"\nalways:\n  - run: echo end\n";

/// `REAL_NOTE` of the test cases, after `HEAD`.
const REAL_NOTE: &str = "steps:\n  - id: a\n    run: test \"$PERO_PARAM_OK\" = yes\nparams:\n  ok: {type: string, default: \"yes\"}\n";

/// The space file `SPACE_REAL` of the test cases.
const SPACE_REAL: &str = "[[notify.failed]]\nrun = 'echo \"$PERO_EVENT $PERO_RUN_STATUS $PERO_SPACE $PERO_WORKFLOW [$PERO_FAILED_STEP]\"'\ntimeout = \"30s\"\n\n[[notify.recovered]]\nrun = 'echo \"$PERO_EVENT $PERO_RUN_STATUS [$PERO_FAILED_STEP]\"'\ntimeout = \"30s\"\n";

/// T0 + `secs` seconds.
fn at(secs: u64) -> Timestamp {
    match t0().checked_add(Duration::from_secs(secs)) {
        Some(moment) => moment,
        None => panic!("T0 + {secs} s is no timestamp"),
    }
}

/// Whether `bytes` holds `part`.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

#[tokio::test(flavor = "local")]
async fn case_29_hooks_run_as_commands() {
    let real = Real::new(REAL_HOOKS).await;

    let (run, answer) = run_to_its_end(&engine(&real), BTreeMap::new()).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(run, rid_ref());
    let hook = state_of(&real, &run, "on_success.0").await;
    assert_eq!(hook.status, StepStatus::Success);
    assert_eq!(hook.attempts.len(), 1, "{hook:?}");
    let attempt = &hook.attempts[0];
    assert_eq!(attempt.number, 1);
    assert!(attempt.process.is_some(), "the attempt names no process");
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, None);
    let result = result_of(&real, &run, "on_success.0").await;
    assert_eq!(result.step, key_of("on_success.0"));
    assert_eq!(result.attempt, 1);
    assert_eq!(result.run_id, run.run_id);
    assert_eq!(
        log_texts(&real, &run, "on_success.0").await,
        vec![
            "on_success success demo w []".to_owned(),
            real.store.run_files(&run).dir,
            "a".to_owned(),
        ]
    );

    let always = state_of(&real, &run, "always.0").await;
    assert_eq!(always.status, StepStatus::Success);
    let out = real.store.step_files(&run, &key_of("always.0")).output_dir;
    let seen = format!("{out}/seen");
    match fs::read(&seen) {
        Ok(bytes) => assert_eq!(bytes, b"always\n"),
        Err(error) => panic!("cannot read the file {seen}: {error}"),
    }
    assert_eq!(stored(&real, &run, "on_failure.0").await, None);
    assert_eq!(real.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_30_a_hook_that_fails_the_entry_after_it_and_a_masked_secret() {
    let real = Real::new(REAL_FAIL).await;
    real.provider.set("TOKEN", TOKEN_202);

    let (run, answer) = run_to_its_end(&engine(&real), BTreeMap::new()).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(stored(&real, &run, "on_success.0").await, None);

    let first = state_of(&real, &run, "on_failure.0").await;
    assert_eq!(first.status, StepStatus::Failed);
    assert_eq!(first.attempts.len(), 1, "{first:?}");
    assert_eq!(first.attempts[0].exit_code, Some(3));
    assert_eq!(first.attempts[0].reason, Some(FailureReason::ExitCode));
    let lines = log_texts(&real, &run, "on_failure.0").await;
    let [line] = lines.as_slice() else {
        panic!("the log of on_failure.0 has not one line: {lines:?}");
    };
    assert!(line.starts_with("bad a "), "{line:?}");
    assert!(
        !line.contains(TOKEN_202),
        "the log line holds the secret value"
    );
    // A masked secret: the command got the value, and the wrapper wrote something in its place.
    assert_ne!(
        line.trim_end(),
        "bad a",
        "nothing stands in the place of the secret: it did not reach the command"
    );

    let second = state_of(&real, &run, "on_failure.1").await;
    assert_eq!(second.status, StepStatus::Success);
    assert_eq!(
        log_texts(&real, &run, "on_failure.1").await,
        vec!["on_failure failed".to_owned()]
    );
    let always = state_of(&real, &run, "always.0").await;
    assert_eq!(always.status, StepStatus::Success);
    assert_eq!(
        log_texts(&real, &run, "always.0").await,
        vec!["end".to_owned()]
    );

    // No file below the run folder holds the bytes of the value.
    let files = tree(Path::new(&real.store.run_files(&run).dir));
    assert!(!files.is_empty());
    for (name, content) in files {
        assert!(!name.contains(TOKEN_202), "the name of {name}");
        if let Some(bytes) = &content {
            assert!(!holds(bytes, TOKEN_202.as_bytes()), "the file {name}");
        }
    }
    assert_eq!(real.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_31_the_default_notification_of_a_space_fired_silenced_recovered() {
    let real = Real::with_space_file(REAL_NOTE, SPACE_REAL).await;
    let engine = engine(&real);
    let ok = ParamName::new("ok").expect("a parameter name");
    let no = BTreeMap::from([(ok, ParamValue::String("no".to_owned()))]);

    // Four runs, each started when the one before has ended. Both clocks are moved before
    // each later run, that of the wrappers first.
    let mut runs = Vec::new();
    let mut answers = Vec::new();
    for (secs, params) in [
        (0, no.clone()),
        (3600, no),
        (7200, BTreeMap::new()),
        (10800, BTreeMap::new()),
    ] {
        if secs > 0 {
            set_clocks(&real, at(secs));
        }
        let (run, answer) = run_to_its_end(&engine, params).await;
        assert_eq!(run.run_id, RunId::new(at(secs), 7));
        runs.push(run);
        answers.push(answer);
    }

    let mut answers = answers.into_iter();
    for expected in [
        RunStatus::Failed,
        RunStatus::Failed,
        RunStatus::Success,
        RunStatus::Success,
    ] {
        assert_status(answers.next().expect("four answers"), expected);
    }

    // Run 1: the default command of the space ran, and it learned the run.
    let fired = state_of(&real, &runs[0], "notify_failed.0").await;
    assert_eq!(fired.status, StepStatus::Success);
    assert_eq!(
        log_texts(&real, &runs[0], "notify_failed.0").await,
        vec!["notify_failed failed demo w [a]".to_owned()]
    );
    assert_eq!(stored_entries(&real, &runs[0]).await, ["notify_failed.0"]);

    // Run 2: silenced.
    assert_eq!(stored(&real, &runs[1], "notify_failed.0").await, None);
    assert_eq!(stored_entries(&real, &runs[1]).await, Vec::<String>::new());

    // Run 3: recovered.
    let recovered = state_of(&real, &runs[2], "notify_recovered.0").await;
    assert_eq!(recovered.status, StepStatus::Success);
    assert_eq!(
        log_texts(&real, &runs[2], "notify_recovered.0").await,
        vec!["notify_recovered success []".to_owned()]
    );
    assert_eq!(
        stored_entries(&real, &runs[2]).await,
        ["notify_recovered.0"]
    );

    // Run 4: nothing.
    assert_eq!(stored_entries(&real, &runs[3]).await, Vec::<String>::new());
    assert_eq!(real.active().await, vec![]);
}
