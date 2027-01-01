//! The texts of the errors, the `Debug` text of a launch, the size of an error value, and
//! the gate that admits everything.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::task::{Context, Poll, Waker};

use pero_config::{SecretsError, WorkdirError};
use pero_contracts::Duration;
use pero_contracts::workflow::{
    ParamName, ParamType, ParamValue, ParamValueError, PoolName, SecretName, Workflow,
};
use pero_state::{CreateRunError, ReadWorkflowError, WriteStateError};
use pero_wrapper::StartError;

use super::support::{TOKEN_VALUE, demo, key, rid, w};
use crate::{
    DETAIL_BAD_RESULT, DETAIL_NO_RESULT, Gate, RunError, StartRunError, StepLaunch, StepStartError,
    Unlimited, error_line,
};

fn param(name: &str) -> ParamName {
    ParamName::new(name).unwrap()
}

/// Case 75 (4.6): the `Display` text of every variant of the three error types.
#[test]
fn case_75_the_texts_of_the_errors() {
    let file_error = pero_workflow::check_bytes(b"format: 1\nname: w\nsteps: []\n")
        .result
        .unwrap_err();
    let start_run = [
        (
            StartRunError::UnknownSpace { space: demo() },
            "the space demo is not known",
        ),
        (
            StartRunError::NoWorkflow {
                space: demo(),
                workflow: w(),
            },
            "the workflow w has no accepted version in the space demo",
        ),
        (
            StartRunError::ReadWorkflow {
                space: demo(),
                workflow: w(),
                source: Box::new(ReadWorkflowError::CopyMissing {
                    path: "/gone".to_owned(),
                }),
            },
            "cannot read the accepted workflow w of the space demo",
        ),
        (
            StartRunError::Workflow {
                space: demo(),
                workflow: w(),
                version: 3,
                source: Box::new(file_error),
            },
            "the accepted copy of the workflow w of the space demo, version 3, is not valid",
        ),
        (
            StartRunError::UnknownParam {
                workflow: w(),
                name: param("zzz"),
            },
            "the workflow w has no parameter zzz",
        ),
        (
            StartRunError::ParamValue {
                workflow: w(),
                name: param("limit"),
                source: Box::new(ParamValueError::WrongType {
                    expected: ParamType::Number,
                    value: ParamValue::Bool(true),
                }),
            },
            "the value of the parameter limit of the workflow w is refused",
        ),
        (
            StartRunError::ParamNul {
                workflow: w(),
                name: param("region"),
            },
            "the value of the parameter region of the workflow w holds a NUL character",
        ),
        (
            StartRunError::Create {
                space: demo(),
                workflow: w(),
                source: Box::new(CreateRunError::ContextMismatch { run: rid() }),
            },
            "cannot create a run of the workflow w of the space demo",
        ),
        (
            StartRunError::IdsTaken {
                space: demo(),
                workflow: w(),
                tried: 16,
            },
            "no free run id for the workflow w of the space demo after 16 tries",
        ),
    ];
    for (error, text) in start_run {
        assert_eq!(error.to_string(), text);
    }

    let not_owned = || Box::new(WriteStateError::NotOwned { run: rid() });
    let run = [
        (
            RunError::WriteRunState {
                run: rid(),
                source: not_owned(),
            },
            "cannot write the state of the run 2026-12-25T03-00-00Z_0007",
        ),
        (
            RunError::WriteStepState {
                run: rid(),
                step: key("a"),
                source: not_owned(),
            },
            "cannot write the state of the step a of the run 2026-12-25T03-00-00Z_0007",
        ),
        (
            RunError::Stuck { run: rid() },
            "the run 2026-12-25T03-00-00Z_0007 has a step that waits and nothing that could start it",
        ),
        (
            RunError::Unsettled {
                run: rid(),
                step: key("on_success.0"),
            },
            "the command on_success.0 of the run 2026-12-25T03-00-00Z_0007 left no result and its wrapper was not seen to end",
        ),
        (
            RunError::Gone { run: rid() },
            "the task of the run 2026-12-25T03-00-00Z_0007 ended without an answer",
        ),
    ];
    for (error, text) in run {
        assert_eq!(error.to_string(), text);
    }

    let step_start = [
        (
            StepStartError::NoTimeout { step: key("a") },
            "the step a has no timeout",
        ),
        (
            StepStartError::ReservedSecret {
                name: SecretName::new("PERO_RUN_ID").unwrap(),
            },
            "the secret PERO_RUN_ID has a reserved name and cannot be passed to a step",
        ),
        (
            StepStartError::Workdir(Box::new(WorkdirError::Empty)),
            "cannot find the working directory",
        ),
        (
            StepStartError::WorkdirLookup,
            "the lookup of the working directory did not finish",
        ),
        (
            StepStartError::OutputDir {
                path: "/x".to_owned(),
                source: std::io::Error::other("first\tsecond"),
            },
            "cannot create the output folder /x",
        ),
        (
            StepStartError::Secrets(Box::new(SecretsError::UnknownSpace { space: demo() })),
            "cannot fetch the secrets",
        ),
        (
            StepStartError::Launch(Box::new(StartError::Spawn {
                executable: PathBuf::from("/nonexistent/pero"),
                source: std::io::Error::other("no such program"),
            })),
            "cannot start the wrapper",
        ),
    ];
    let lines = [
        "the step a has no timeout",
        "the secret PERO_RUN_ID has a reserved name and cannot be passed to a step",
        "cannot find the working directory: the working directory is empty: leave it out to run in the apps root itself",
        "the lookup of the working directory did not finish",
        "cannot create the output folder /x: first\u{fffd}second",
        "cannot fetch the secrets: there is no space demo",
        "cannot start the wrapper: cannot start the wrapper /nonexistent/pero: no such program",
    ];
    for ((error, text), line) in step_start.into_iter().zip(lines) {
        assert_eq!(error.to_string(), text);
        // The cause is kept, so the line of the error names it.
        assert_eq!(error_line(&error), line);
    }

    assert_eq!(DETAIL_NO_RESULT, "the process is gone and left no result");
    assert_eq!(DETAIL_BAD_RESULT, "the step result cannot be used: ");
}

/// D20: an error value of this crate is at most 128 bytes.
#[test]
fn an_error_value_is_small() {
    assert!(
        size_of::<StartRunError>() <= 128,
        "{}",
        size_of::<StartRunError>()
    );
    assert!(size_of::<RunError>() <= 128, "{}", size_of::<RunError>());
    assert!(
        size_of::<StepStartError>() <= 128,
        "{}",
        size_of::<StepStartError>()
    );
}

/// Case 82 (P3, S5): the `Debug` text of a launch shows the names of the environment and
/// the number of values to mask, and no value, and not the command.
#[test]
fn case_82_the_debug_text_of_a_launch() {
    let launch = StepLaunch {
        run_id: rid().run_id,
        step: key("a"),
        attempt: 1,
        command: "echo hidden-command".to_owned(),
        workdir: "/srv/apps/jobs".to_owned(),
        env: BTreeMap::from([
            ("PATH".to_owned(), "/hidden/bin".to_owned()),
            ("TOKEN".to_owned(), TOKEN_VALUE.to_owned()),
        ]),
        timeout: Some(Duration::from_secs(60)),
        grace: Duration::from_secs(60),
        result_file: "/data/result.json".to_owned(),
        log_file: "/data/log".to_owned(),
        mask: vec![TOKEN_VALUE.to_owned()],
    };
    for text in [format!("{launch:?}"), format!("{launch:#?}")] {
        for shown in [
            "StepLaunch",
            "2026-12-25T03-00-00Z_0007",
            "attempt: 1",
            "/srv/apps/jobs",
            "\"PATH\"",
            "\"TOKEN\"",
            "mask_values: 1",
        ] {
            assert!(text.contains(shown), "{shown} is not in {text}");
        }
        for hidden in [TOKEN_VALUE, "hidden", "echo"] {
            assert!(!text.contains(hidden), "{hidden} is in {text}");
        }
    }
    assert_eq!(
        format!("{launch:?}"),
        format!(
            "StepLaunch {{ run_id: {:?}, step: {:?}, attempt: 1, workdir: \"/srv/apps/jobs\", env_names: [\"PATH\", \"TOKEN\"], mask_values: 1, .. }}",
            launch.run_id, launch.step
        )
    );
}

/// G6: `Unlimited` completes both requests at the first poll.
#[test]
fn the_gate_that_admits_everything_answers_at_the_first_poll() {
    let workflow: Workflow =
        serde_json::from_str(r#"{"format":1,"name":"w","steps":[{"id":"a","run":"echo a"}]}"#)
            .unwrap();
    let pool = PoolName::new("db").unwrap();
    let mut context = Context::from_waker(Waker::noop());

    let run_ref = rid();
    let step = key("a");
    let run = std::pin::pin!(Unlimited.run(&run_ref, &workflow));
    assert_eq!(run.poll(&mut context), Poll::Ready(()));
    let with_pool = std::pin::pin!(Unlimited.step(&run_ref, &step, Some(&pool)));
    assert_eq!(with_pool.poll(&mut context), Poll::Ready(()));
    let without = std::pin::pin!(Unlimited.step(&run_ref, &step, None));
    assert_eq!(without.poll(&mut context), Poll::Ready(()));
}
