//! The check in a run, with the judging engine: the cases 1 to 13 (specification, 6.1 to
//! 6.5). The checker of these cases judges the two files in the test process, with
//! `check_result`.

use pero_contracts::state::{
    Attempt, Exit, FailureReason, LogStopCause, NotRunReason, RunStatus, StepResult, StepState,
    StepStatus, StopCause,
};
use pero_contracts::workflow::ResultCheck;
use pero_engine::{
    CheckRequest, DETAIL_BAD_RESULT, DETAIL_NO_RESULT, MAX_RESULT_BYTES, MAX_SCHEMA_BYTES,
    RunError, check_detail, check_result,
};

use crate::kit::{
    CHK, CHKBAD, CHKR, CHKSIDE, CHKWD, S, after_first_launches, apps, bytes, check, end_attempt,
    end_attempt_with, judging, launched_again, mismatch, one_attempt, out, pending, put,
    put_result, put_schema, req, result_file, result_of, schema_file, started, write_named,
};
use crate::support::{
    Fixture, assert_status, at, ended, ended_attempt, ending, exited, holds, joined, key, names,
    rid_ref, start, step_id, step_state,
};

/// The made-up token that the cases 9 and 36 plant in the two files.
const TOKEN: &[u8] = b"205-not-real";

#[tokio::test(flavor = "local")]
async fn case_01_a_result_that_matches() {
    let fx = Fixture::new(CHK).await;
    put_schema(&fx, S);
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    put_result(&fx, r#"{"rows":3}"#);
    end_attempt(&fx, "a", 1, 5, exited(0));
    fx.seen("a success").await;
    let pending_after_a = fx.clock.pending_sleeps();
    fx.launched("b").await;
    end_attempt(&fx, "b", 1, 6, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    // No reason and no detail.
    assert_eq!(
        fx.stored_step("a").await.attempts,
        vec![Attempt {
            exit_code: Some(0),
            ..ended_attempt(5)
        }]
    );
    let asked = bench.checker.asked();
    assert_eq!(bench.checker.requests(), vec![req(&fx, "a")]);
    assert!(
        !asked[0].events.contains(&"a success".to_owned()),
        "the events at the request: {:?}",
        asked[0].events
    );
    assert_eq!(bench.clock.sleeps(), 1, "the sleeps counted");
    assert_eq!(pending_after_a, 0, "the pending sleeps after `a success`");
}

#[tokio::test(flavor = "local")]
async fn case_02_a_result_that_does_not_match() {
    let fx = Fixture::new(CHK).await;
    put_schema(&fx, S);
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    put_result(&fx, r#"{"rows":0}"#);
    end_attempt(&fx, "a", 1, 5, exited(0));
    assert_status(ended(run).await, RunStatus::Failed);

    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&["a failed", "b not_run", "run failed"])
    );
    assert_eq!(
        write_named(&fx, "a failed"),
        StepState {
            invocation: Some(fx.echo("a")),
            attempts: vec![Attempt {
                exit_code: Some(0),
                reason: Some(FailureReason::CheckFailed),
                detail: Some(mismatch(&fx)),
                ..ended_attempt(5)
            }],
            ..step_state("a", StepStatus::Failed)
        }
    );
    let b = fx.stored_step("b").await;
    assert_eq!(b.status, StepStatus::NotRun);
    assert_eq!(
        b.not_run,
        Some(NotRunReason::StepFailed { step: step_id("a") })
    );
}

/// What a row of case 3 expects of the `detail`.
enum Detail {
    Is(String),
    StartsWith(String),
}

#[tokio::test(flavor = "local")]
async fn case_03_files_that_cannot_be_used() {
    // The fixture of a row is built before its texts: they name `ROOT`.
    type Row = fn(&Fixture) -> (Option<String>, Option<String>, Detail);
    let rows: Vec<(&str, Row)> = vec![
        ("no result file", |fx| {
            (
                None,
                Some(S.to_owned()),
                Detail::StartsWith(format!(
                    "cannot open the result file: cannot walk the path {}: ",
                    result_file(fx)
                )),
            )
        }),
        ("no schema file", |fx| {
            (
                Some(r#"{"rows":3}"#.to_owned()),
                None,
                Detail::StartsWith(format!(
                    "cannot open the schema file: cannot walk the path {}: ",
                    schema_file(fx)
                )),
            )
        }),
        ("a result that is cut", |fx| {
            (
                Some(r#"{"rows":"#.to_owned()),
                Some(S.to_owned()),
                Detail::Is(format!(
                    "the result file {} is not JSON: the text ends too early at line 1, column 8",
                    result_file(fx)
                )),
            )
        }),
        ("a result over its bound", |fx| {
            (
                Some("x".repeat(bytes(MAX_RESULT_BYTES) + 1)),
                Some(S.to_owned()),
                Detail::Is(format!(
                    "the result file {} is larger than {MAX_RESULT_BYTES} bytes",
                    result_file(fx)
                )),
            )
        }),
        ("a document that is no schema", |fx| {
            (
                Some(r#"{"rows":3}"#.to_owned()),
                Some(r#"{"type":5}"#.to_owned()),
                Detail::Is(format!(
                    "the schema file {} is not a JSON Schema",
                    schema_file(fx)
                )),
            )
        }),
        ("a reference to an address", |fx| {
            (
                Some(r#"{"rows":3}"#.to_owned()),
                Some(r#"{"$ref":"https://example.invalid/s.json"}"#.to_owned()),
                Detail::Is(format!(
                    "the schema file {} refers to a document, a part or a meta-schema that it does not hold",
                    schema_file(fx)
                )),
            )
        }),
        ("a schema over its bound", |fx| {
            // `{"description":"` and `"}` are 18 bytes: one byte more than the bound.
            let schema = format!(
                r#"{{"description":"{}"}}"#,
                "a".repeat(bytes(MAX_SCHEMA_BYTES) + 1 - 18)
            );
            assert_eq!(schema.len(), bytes(MAX_SCHEMA_BYTES) + 1);
            (
                Some(r#"{"rows":3}"#.to_owned()),
                Some(schema),
                Detail::Is(format!(
                    "the schema file {} is larger than {MAX_SCHEMA_BYTES} bytes",
                    schema_file(fx)
                )),
            )
        }),
    ];

    for (row, files) in rows {
        let fx = Fixture::new(CHK).await;
        let (result, schema, expected) = files(&fx);
        if let Some(schema) = &schema {
            put_schema(&fx, schema);
        }
        let bench = judging(&fx);

        let run = started(&bench.engine, start()).await;
        fx.launched("a").await;
        if let Some(result) = &result {
            put_result(&fx, result);
        }
        end_attempt(&fx, "a", 1, 5, exited(0));
        assert_status(ended(run).await, RunStatus::Failed);

        let state = fx.stored_step("a").await;
        let attempt = one_attempt(&state);
        assert_eq!(attempt.exit_code, Some(0), "{row}");
        assert_eq!(attempt.signal, None, "{row}");
        assert_eq!(attempt.reason, Some(FailureReason::CheckFailed), "{row}");
        let detail = attempt.detail.clone().unwrap_or_default();
        match expected {
            Detail::Is(text) => assert_eq!(detail, text, "{row}"),
            Detail::StartsWith(text) => {
                assert!(detail.starts_with(&text), "{row}: {detail:?}");
            }
        }
        // The same line as the function gives the test for the same two files.
        let Err(error) = check_result(&out(&fx, "a"), &apps(&fx), &check()) else {
            panic!("{row}: check_result passes the two files of the row");
        };
        assert_eq!(detail, check_detail(&error), "{row}");
    }
}

/// How the attempt of `a` ends in a row of case 4.
enum End {
    Result(Exit, Option<StopCause>),
    NoResult,
    Bytes(&'static [u8]),
}

/// What a row of case 4 expects of the `detail`.
enum Left {
    Absent,
    Is(&'static str),
    StartsWith(&'static str),
}

#[tokio::test(flavor = "local")]
async fn case_04_no_check_for_an_attempt_that_failed_anyway() {
    use FailureReason::{ExitCode, Lost, Signal, StartFailed, Stopped, Timeout};
    let not_started = Exit::NotStarted {
        error: "no such shell".to_owned(),
    };
    // The end of `a`; the status; the reason; `exit_code`; `signal`; the `detail`; the answer
    // of `end()`.
    let rows = vec![
        (
            End::Result(exited(3), None),
            StepStatus::Failed,
            ExitCode,
            Some(3),
            None,
            Left::Absent,
            RunStatus::Failed,
        ),
        (
            End::Result(Exit::Signaled { signal: 9 }, None),
            StepStatus::Failed,
            Signal,
            None,
            Some(9),
            Left::Absent,
            RunStatus::Failed,
        ),
        (
            End::Result(exited(0), Some(StopCause::Timeout)),
            StepStatus::Failed,
            Timeout,
            Some(0),
            None,
            Left::Absent,
            RunStatus::Failed,
        ),
        (
            End::Result(exited(0), Some(StopCause::Requested)),
            StepStatus::Failed,
            Stopped,
            Some(0),
            None,
            Left::Absent,
            RunStatus::Failed,
        ),
        (
            End::Result(not_started, None),
            StepStatus::Failed,
            StartFailed,
            None,
            None,
            Left::Is("no such shell"),
            RunStatus::Failed,
        ),
        (
            End::NoResult,
            StepStatus::Lost,
            Lost,
            None,
            None,
            Left::Is(DETAIL_NO_RESULT),
            RunStatus::NeedsAttention,
        ),
        (
            End::Bytes(b"{"),
            StepStatus::Lost,
            Lost,
            None,
            None,
            Left::StartsWith(DETAIL_BAD_RESULT),
            RunStatus::NeedsAttention,
        ),
    ];

    for (row, (end, status, reason, exit_code, signal, detail, answer)) in
        rows.into_iter().enumerate()
    {
        // Neither file exists.
        let fx = Fixture::new(CHK).await;
        let bench = judging(&fx);

        let run = started(&bench.engine, start()).await;
        fx.launched("a").await;
        match end {
            End::Result(exit, stop) => {
                let result = StepResult {
                    stop,
                    ..result_of("a", 1, 5, exit)
                };
                end_attempt_with(&fx, "a", 1, 5, &result);
            }
            End::NoResult => fx.end_without("a", 5),
            End::Bytes(bytes) => fx.end_bytes("a", 5, bytes),
        }
        assert_status(ended(run).await, answer);

        let state = fx.stored_step("a").await;
        assert_eq!(state.status, status, "row {row}");
        let attempt = one_attempt(&state);
        assert_eq!(attempt.reason, Some(reason), "row {row}");
        assert_eq!(attempt.exit_code, exit_code, "row {row}");
        assert_eq!(attempt.signal, signal, "row {row}");
        match detail {
            Left::Absent => assert_eq!(attempt.detail, None, "row {row}"),
            Left::Is(text) => assert_eq!(attempt.detail.as_deref(), Some(text), "row {row}"),
            Left::StartsWith(text) => {
                let detail = attempt.detail.as_deref().unwrap_or_default();
                assert!(detail.starts_with(text), "row {row}: {detail:?}");
            }
        }
        assert_eq!(bench.checker.requests(), Vec::new(), "row {row}");
        assert_eq!(bench.clock.sleeps(), 0, "row {row}: the sleeps counted");
    }
}

#[tokio::test(flavor = "local")]
async fn case_05_a_failed_check_is_retried_and_the_next_attempt_is_checked_again() {
    let fx = Fixture::new(CHKR).await;
    put_schema(&fx, S);
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    put_result(&fx, r#"{"rows":0}"#);
    end_attempt(&fx, "a", 1, 5, exited(0));
    fx.seen("a waiting_for_retry").await;
    pending(&fx, 1).await;
    let deadline = fx.clock.next_deadline();
    put_result(&fx, r#"{"rows":3}"#);
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&[
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a success",
            "run success",
        ])
    );
    let waiting = write_named(&fx, "a waiting_for_retry");
    assert_eq!(waiting.retry_at, Some(at(35)));
    assert_eq!(deadline, Some(at(35)), "the deadline that the test read");
    let first = one_attempt(&waiting);
    assert_eq!(first.ended_at, Some(at(5)));
    assert_eq!(first.exit_code, Some(0));
    assert_eq!(first.reason, Some(FailureReason::CheckFailed));
    assert_eq!(first.detail, Some(mismatch(&fx)));

    let last = fx.stored_step("a").await;
    let [unchanged, second] = last.attempts.as_slice() else {
        panic!("the last state of a has not two attempts: {last:?}");
    };
    assert_eq!(unchanged, first);
    assert_eq!(second.exit_code, Some(0));
    assert_eq!(second.reason, None);

    assert_eq!(bench.checker.requests(), vec![req(&fx, "a"), req(&fx, "a")]);
    // Two checks and one wait.
    assert_eq!(bench.clock.sleeps(), 3, "the sleeps counted");
}

#[tokio::test(flavor = "local")]
async fn case_06_a_file_of_an_earlier_attempt_passes_the_check() {
    let fx = Fixture::new(CHKR).await;
    put_schema(&fx, S);
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    put_result(&fx, r#"{"rows":3}"#);
    end_attempt(&fx, "a", 1, 5, exited(1));
    fx.seen("a waiting_for_retry").await;
    pending(&fx, 1).await;
    fx.clock.set(at(35));
    // The second attempt writes nothing: the file of the first one is still there.
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    let state = fx.stored_step("a").await;
    let [first, second] = state.attempts.as_slice() else {
        panic!("a has not two attempts: {state:?}");
    };
    assert_eq!(first.reason, Some(FailureReason::ExitCode));
    assert_eq!(first.detail, None);
    assert_eq!(second.reason, None);
    let asked = bench.checker.asked();
    assert_eq!(asked.len(), 1, "the requests: {asked:?}");
    assert!(
        asked[0].events.contains(&"a waiting_for_retry".to_owned()),
        "the events at the request: {:?}",
        asked[0].events
    );
}

#[tokio::test(flavor = "local")]
async fn case_07_the_schema_is_read_at_every_check() {
    let fx = Fixture::new(CHKR).await;
    put_schema(&fx, r#"{"type":"array"}"#);
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    put_result(&fx, r#"{"rows":3}"#);
    end_attempt(&fx, "a", 1, 5, exited(0));
    fx.seen("a waiting_for_retry").await;
    pending(&fx, 1).await;
    put_schema(&fx, S);
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    let state = fx.stored_step("a").await;
    let [first, second] = state.attempts.as_slice() else {
        panic!("a has not two attempts: {state:?}");
    };
    assert_eq!(first.reason, Some(FailureReason::CheckFailed));
    assert_eq!(first.detail, Some(mismatch(&fx)));
    assert_eq!(second.reason, None);
}

/// The start and the action of case 8, with these two texts in `OUT(a)/out/result.json` and
/// in `OUT(a)/result.json`. Returns the answer of `end()`.
async fn looked_up(
    fx: &Fixture,
    in_the_folder: &str,
    beside_it: &str,
) -> (Result<RunStatus, RunError>, Vec<CheckRequest>) {
    fx.folder("apps/jobs/export/schemas");
    fx.folder("apps/schemas");
    put(
        &format!("{}/jobs/export/schemas/s.json", apps(fx)),
        S.as_bytes(),
    );
    put(&format!("{}/schemas/s.json", apps(fx)), b"true");
    let bench = judging(fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    let folder = format!("{}/out", out(fx, "a"));
    if let Err(error) = std::fs::create_dir(&folder) {
        panic!("cannot create the folder {folder}: {error}");
    }
    put(&format!("{folder}/result.json"), in_the_folder.as_bytes());
    put_result(fx, beside_it);
    end_attempt(fx, "a", 1, 5, exited(0));
    (ended(run).await, bench.checker.requests())
}

#[tokio::test(flavor = "local")]
async fn case_08_where_the_two_files_are_looked_up() {
    let fx = Fixture::new(CHKWD).await;

    let (answer, requests) = looked_up(&fx, r#"{"rows":0}"#, r#"{"rows":3}"#).await;

    assert_status(answer, RunStatus::Failed);
    let state = fx.stored_step("a").await;
    let workdir = format!("{}/jobs/export", apps(&fx));
    assert_eq!(
        state.invocation.as_ref().map(|it| it.workdir.as_str()),
        Some(workdir.as_str())
    );
    // The two texts are those of the workflow, unchanged.
    assert_eq!(
        requests,
        vec![CheckRequest::new(
            out(&fx, "a"),
            workdir.clone(),
            ResultCheck {
                file: "./out//result.json".to_owned(),
                schema: "schemas/./s.json".to_owned(),
            },
        )]
    );
    assert_eq!(
        one_attempt(&state).detail,
        Some(format!(
            "the result file {}/out/result.json does not match the schema file {workdir}/schemas/s.json",
            out(&fx, "a")
        ))
    );
}

#[tokio::test(flavor = "local")]
async fn case_08_the_same_start_with_the_two_results_exchanged() {
    let fx = Fixture::new(CHKWD).await;

    let (answer, _) = looked_up(&fx, r#"{"rows":3}"#, r#"{"rows":0}"#).await;

    assert_status(answer, RunStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_09_nothing_of_either_file_is_in_a_state_document() {
    let rows = [
        (r#"{"rows":3,"tok-205-not-real":1}"#, S),
        (
            r#"{"rows":"tok-205-not-real"}"#,
            r#"{"type":"object","properties":{"rows":{"const":"key-205-not-real"}},"description":"key-205-not-real"}"#,
        ),
        (r#"{"rows":3} tok-205-not-real"#, S),
        ("1", r#"{"type":5,"description":"key-205-not-real"}"#),
        (
            "1",
            r#"{"properties":{"key-205-not-real":{"minimum":"x"}}}"#,
        ),
        (
            "1",
            r#"{"$ref":"https://example.invalid/key-205-not-real.json"}"#,
        ),
    ];

    for (row, (result, schema)) in rows.into_iter().enumerate() {
        let fx = Fixture::new(CHK).await;
        put_schema(&fx, schema);
        let bench = judging(&fx);

        let run = started(&bench.engine, start()).await;
        fx.launched("a").await;
        put_result(&fx, result);
        end_attempt(&fx, "a", 1, 5, exited(0));
        assert_status(ended(run).await, RunStatus::Failed);

        let state = fx.stored_step("a").await;
        assert_eq!(
            one_attempt(&state).reason,
            Some(FailureReason::CheckFailed),
            "row {row}"
        );

        // No file below `ROOT/data` other than the result file of the step.
        let data = format!("{}/data/", fx.root);
        let result_file = result_file(&fx);
        let Some(planted) = result_file.strip_prefix(&data) else {
            panic!("the result file {result_file} is not below {data}");
        };
        let tree = fx.data_tree();
        assert!(
            tree.contains_key(planted),
            "row {row}: the tree has no {planted}"
        );
        for (name, content) in &tree {
            if name == planted {
                continue;
            }
            let Some(content) = content else {
                continue;
            };
            assert!(
                !holds(content, TOKEN),
                "row {row}: the file {name} holds the token"
            );
        }
        // No document of a write of the list of events.
        for event in fx.events().iter().filter(|event| event.is_write()) {
            let document = format!("{event:?}");
            assert!(
                !holds(document.as_bytes(), TOKEN),
                "row {row}: the document of the write {:?} holds the token: {document}",
                event.name()
            );
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_10_a_text_of_the_check_that_is_refused() {
    // No file is written.
    let fx = Fixture::new(CHKBAD).await;
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    // The test never moves the clock by itself: the retry has no delay.
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 6, exited(0));
    assert_status(ended(run).await, RunStatus::Failed);

    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&[
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a failed",
            "b not_run",
            "run failed",
        ])
    );
    let state = fx.stored_step("a").await;
    assert_eq!(state.attempts.len(), 2, "{state:?}");
    for attempt in &state.attempts {
        assert_eq!(attempt.exit_code, Some(0));
        assert_eq!(attempt.reason, Some(FailureReason::CheckFailed));
        assert_eq!(
            attempt.detail.as_deref(),
            Some(r#"check.file "../result.json" holds the path component "..""#)
        );
    }
    let requests = bench.checker.requests();
    assert_eq!(requests.len(), 2, "{requests:?}");
    for request in &requests {
        assert_eq!(request.check.file, "../result.json");
    }
}

/// The start and the action of case 11: `a` ends with `exited`, code 0, and
/// `log_stop: write_failed`, at T0 + 5 s. Returns the attempt of `a`.
async fn with_a_log_stop(result: Option<&str>) -> (Fixture, StepState) {
    let fx = Fixture::new(CHK).await;
    put_schema(&fx, S);
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    if let Some(result) = result {
        put_result(&fx, result);
    }
    let stopped = StepResult {
        log_stop: Some(LogStopCause::WriteFailed),
        ..result_of("a", 1, 5, exited(0))
    };
    end_attempt_with(&fx, "a", 1, 5, &stopped);
    if result.is_some() {
        // The check passes, so `b` is started: it ends, so that the run does.
        fx.launched("b").await;
        end_attempt(&fx, "b", 1, 6, exited(0));
    }
    // The case names no answer of `end()`.
    let _ = ended(run).await;
    let state = fx.stored_step("a").await;
    (fx, state)
}

#[tokio::test(flavor = "local")]
async fn case_11_the_log_stop_of_an_attempt_whose_check_failed() {
    let (fx, state) = with_a_log_stop(None).await;

    let attempt = one_attempt(&state);
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, Some(FailureReason::CheckFailed));
    let detail = attempt.detail.as_deref().unwrap_or_default();
    let start = format!(
        "cannot open the result file: cannot walk the path {}: ",
        result_file(&fx)
    );
    assert!(detail.starts_with(&start), "{detail:?}");
    assert_eq!(attempt.log_stop, Some(LogStopCause::WriteFailed));
}

#[tokio::test(flavor = "local")]
async fn case_11_the_log_stop_of_an_attempt_whose_check_passed() {
    let (fx, state) = with_a_log_stop(Some(r#"{"rows":3}"#)).await;

    assert!(
        fx.names().contains(&"a success".to_owned()),
        "{:?}",
        fx.names()
    );
    assert_eq!(state.status, StepStatus::Success);
    let attempt = one_attempt(&state);
    assert_eq!(attempt.log_stop, Some(LogStopCause::WriteFailed));
    assert_eq!(attempt.reason, None);
}

#[tokio::test(flavor = "local")]
async fn case_12_the_check_in_a_run_that_needs_attention() {
    let fx = Fixture::new(CHKSIDE).await;
    put_schema(&fx, S);
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    fx.launched("b").await;
    fx.end_without("b", 5);
    // "Then" between two ends: the test awaits what the first end brings.
    fx.seen("run needs_attention").await;
    put_result(&fx, r#"{"rows":0}"#);
    end_attempt(&fx, "a", 1, 9, exited(0));
    // No move of the clock.
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    fx.settle().await;
    assert_eq!(
        after_first_launches(&fx, &["a", "b"]),
        names(&["b lost", "run needs_attention", "a waiting_for_retry"])
    );
    let state = fx.stored_step("a").await;
    let attempt = one_attempt(&state);
    assert_eq!(attempt.reason, Some(FailureReason::CheckFailed));
    assert_eq!(attempt.detail, Some(mismatch(&fx)));
    assert_eq!(state.retry_at, Some(at(39)));
    assert_eq!(bench.checker.requests().len(), 1);
    assert_eq!(fx.clock.pending_sleeps(), 0);
    assert_eq!(bench.clock.sleeps(), 1, "the sleeps counted");
}

#[tokio::test(flavor = "local")]
async fn case_13_the_check_in_a_broken_run() {
    let fx = Fixture::new(CHKSIDE).await;
    put_schema(&fx, S);
    fx.store.fail_write("b success");
    let bench = judging(&fx);

    let run = started(&bench.engine, start()).await;
    let end = ending(run);
    fx.launched("a").await;
    fx.launched("b").await;
    end_attempt(&fx, "b", 1, 5, exited(0));
    // The write that the store fails.
    fx.seen("b success").await;
    fx.settle().await;
    let answered_early = end.is_finished();
    put_result(&fx, r#"{"rows":0}"#);
    end_attempt(&fx, "a", 1, 9, exited(0));
    let answer = joined(end).await;

    let Err(RunError::WriteStepState { step, .. }) = answer else {
        panic!("not RunError::WriteStepState: {answer:?}");
    };
    assert_eq!(step, key("b"));
    // `end()` gives it only after the event `a waiting_for_retry`.
    assert!(
        !answered_early,
        "end() answered while the attempt of a was open"
    );
    let events = fx.events();
    let write = events
        .iter()
        .find(|event| event.name() == "a waiting_for_retry");
    let Some(write) = write else {
        panic!("no write `a waiting_for_retry`: {:?}", fx.names());
    };
    // That write passed.
    assert!(!write.failed(), "the write `a waiting_for_retry` failed");

    let a = fx.stored_step("a").await;
    assert_eq!(a.status, StepStatus::WaitingForRetry);
    assert_eq!(a.retry_at, Some(at(39)));
    let attempt = one_attempt(&a);
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, Some(FailureReason::CheckFailed));
    assert_eq!(attempt.detail, Some(mismatch(&fx)));
    assert_eq!(fx.stored_step("b").await.status, StepStatus::Running);
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Running);
    assert_eq!(bench.checker.requests().len(), 1);
    assert_eq!(fx.clock.pending_sleeps(), 0);
    assert_eq!(fx.count("start a"), 1);
}
