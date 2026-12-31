//! The engine with a real wrapper: the cases 65 to 71. Every command ends by itself at once.

use std::collections::BTreeMap;
use std::fs;

use pero_acceptance::{CANARY_ENV, tree};
use pero_config::resolve_workdir;
use pero_contracts::state::{
    FailureReason, NotRunReason, RunStatus, StateFile, StepState, StepStatus,
};
use pero_contracts::workflow::{ParamName, ParamValue};
use pero_engine::RunError;

use crate::support::{Real, TOKEN_VALUE, demo, secret_name, step_id};

/// Fails unless the run ended with `Ok` of this status.
fn assert_status(answer: Result<RunStatus, RunError>, expected: RunStatus) {
    match answer {
        Ok(status) => assert_eq!(status, expected, "the status that end() answered"),
        Err(error) => panic!("end() answered with an error, not with {expected}: {error:?}"),
    }
}

/// Whether `bytes` holds `part`.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

#[tokio::test(flavor = "local")]
async fn case_65_one_command() {
    let real = Real::new("steps:\n  - {id: a, run: echo a}\n").await;

    let answer = real.run_to_its_end().await;

    assert_status(answer, RunStatus::Success);
    let state = real.stored_step("a").await;
    assert_eq!(state.status, StepStatus::Success);
    assert_eq!(state.attempts.len(), 1);
    let attempt = &state.attempts[0];
    assert!(attempt.process.is_some(), "the attempt names no process");
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, None);
    assert_eq!(attempt.signal, None);
    assert_eq!(
        attempt.ended_at,
        Some(real.stored_result("a").await.ended_at)
    );
    assert_eq!(real.log_texts("a").await, vec!["a".to_owned()]);
    assert_eq!(real.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_66_what_a_command_finds_in_its_environment() {
    let body = "params:\n  region: {type: string, default: eu}\n  limit: {type: number, default: 3}\n  full: {type: bool, default: false}\nsteps:\n  - id: a\n    run: env > \"$PERO_OUTPUT_DIR/env.txt\"\n    secrets: [TOKEN]\n";
    let real = Real::with_space_file(body, "[vars]\nREGION = \"eu\"\nBUCKET = \"main\"\n").await;
    real.provider.set("TOKEN", TOKEN_VALUE);
    let region = ParamName::new("region").expect("a parameter name");
    let given = BTreeMap::from([(region, ParamValue::String("us".to_owned()))]);

    let run = real.started(given).await;
    let answer = pero_acceptance::within("the end of the run", run.end()).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(real.provider.fetches(), vec![vec![secret_name("TOKEN")]]);
    let text = String::from_utf8(real.output("a", "env.txt")).expect("env.txt is UTF-8");
    let mut found = BTreeMap::new();
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            panic!("a line of env.txt is no variable: {line:?}");
        };
        let twice = found.insert(name.to_owned(), value.to_owned());
        assert_eq!(twice, None, "the variable {name} is there twice");
    }

    let mut expected = real.env("a");
    for (name, value) in [
        ("PERO_PARAM_FULL", "false"),
        ("PERO_PARAM_LIMIT", "3"),
        ("PERO_PARAM_REGION", "us"),
        ("PERO_VAR_BUCKET", "main"),
        ("PERO_VAR_REGION", "eu"),
        ("TOKEN", TOKEN_VALUE),
    ] {
        expected.insert(name.to_owned(), value.to_owned());
    }
    for (name, value) in &expected {
        assert_eq!(found.get(name), Some(value), "the variable {name}");
    }
    for name in found.keys() {
        assert!(
            expected.contains_key(name) || ["PWD", "OLDPWD", "SHLVL", "_"].contains(&name.as_str()),
            "the command found the variable {name}"
        );
        assert!(!name.starts_with("PERO_DAEMON_"), "{name}");
        assert_ne!(name, "PERO_TEST_CLOCK");
        assert_ne!(name, CANARY_ENV);
    }
}

#[tokio::test(flavor = "local")]
async fn case_67_where_a_command_runs() {
    let real = Real::new(
        "steps:\n  - id: a\n    workdir: jobs\n    run: pwd -P > \"$PERO_OUTPUT_DIR/pwd.txt\"\n",
    )
    .await;
    let jobs = real.sandbox.apps_root().join("jobs");
    fs::create_dir(&jobs).expect("the folder jobs can be created in the apps root");

    let answer = real.run_to_its_end().await;

    assert_status(answer, RunStatus::Success);
    let canonical = jobs.canonicalize().expect("the folder jobs resolves");
    let canonical = canonical.to_str().expect("the folder jobs is UTF-8");
    assert_eq!(
        String::from_utf8_lossy(&real.output("a", "pwd.txt")),
        format!("{canonical}\n")
    );
    let roots = match real.spaces.get(&demo()) {
        Some(space) => space.apps_roots().to_vec(),
        None => panic!("the spaces of the fixture have no space demo"),
    };
    let resolved = resolve_workdir(Some("jobs"), &roots, None).expect("the lookup finds jobs");
    let invocation = real.stored_step("a").await.invocation;
    assert_eq!(
        invocation.map(|invocation| invocation.workdir),
        Some(resolved)
    );
}

#[tokio::test(flavor = "local")]
async fn case_68_the_context_file() {
    let real = Real::new(
        "steps:\n  - id: a\n    run: cat \"$PERO_CONTEXT_FILE\" > \"$PERO_OUTPUT_DIR/context.json\"\n",
    )
    .await;

    let answer = real.run_to_its_end().await;

    assert_status(answer, RunStatus::Success);
    let context = real.stored_context().await;
    assert_eq!(
        real.output("a", "context.json"),
        context.to_json().expect("the context can be written")
    );
}

#[tokio::test(flavor = "local")]
async fn case_69_the_output_of_an_earlier_step() {
    let real = Real::new(
        "steps:\n  - id: a\n    run: echo 42 > \"$PERO_OUTPUT_DIR/n.txt\"\n  - id: b\n    needs: [a]\n    run: cat \"$PERO_INPUTS_DIR/a/output/n.txt\" > \"$PERO_OUTPUT_DIR/copy.txt\"\n",
    )
    .await;

    let answer = real.run_to_its_end().await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(real.output("b", "copy.txt"), b"42\n".to_vec());
}

#[tokio::test(flavor = "local")]
async fn case_70_a_secret_in_the_output() {
    let real =
        Real::new("steps:\n  - id: a\n    run: echo \"token=$TOKEN\"\n    secrets: [TOKEN]\n")
            .await;
    real.provider.set("TOKEN", TOKEN_VALUE);

    let answer = real.run_to_its_end().await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(real.log_texts("a").await, vec!["token=***".to_owned()]);
    let files = tree(real.sandbox.data_root());
    assert!(!files.is_empty());
    for (name, content) in files {
        assert!(!name.contains(TOKEN_VALUE), "the name of {name}");
        if let Some(bytes) = content {
            assert!(!holds(&bytes, TOKEN_VALUE.as_bytes()), "the file {name}");
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_71_a_command_that_fails() {
    let real = Real::new(
        "steps:\n  - {id: a, run: exit 3}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c, needs: [b]}\n",
    )
    .await;

    let answer = real.run_to_its_end().await;

    assert_status(answer, RunStatus::Failed);
    let a = real.stored_step("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(a.attempts.len(), 1);
    assert_eq!(a.attempts[0].exit_code, Some(3));
    assert_eq!(a.attempts[0].reason, Some(FailureReason::ExitCode));
    for x in ["b", "c"] {
        let StepState {
            status,
            not_run,
            attempts,
            ..
        } = real.stored_step(x).await;
        assert_eq!(status, StepStatus::NotRun, "the step {x}");
        assert_eq!(
            not_run,
            Some(NotRunReason::StepFailed { step: step_id("a") }),
            "the step {x}"
        );
        assert!(attempts.is_empty(), "the step {x}");
    }
}
