//! Cases 53 to 56: the order of the records, an everyday answer, the form of a message and
//! the codes.

use std::rc::Rc;

use pero_api::queries::RunQueries;
use pero_contracts::api::{AccessLevel, ErrorCode, RunRef};
use pero_contracts::state::RunStatus;
use pero_contracts::step_log::LogPosition;
use pero_state::{ReadLogError, ReadStateError};

use crate::caller::{nine, three};
use crate::list::{ListRow, row_23_worker, rows_23};
use crate::log::{
    LogRow, add_38, requests_35, row_39_worker, row_53, rows_37, rows_38, rows_39a, run_log_row,
    tail,
};
use crate::show::{ShowRow, row_31, rows_28, rows_29, rows_32};
use crate::support::{
    ALICE, BOB, ID, ListRequestExt, LogRequestExt, NOBODY, Recording, Scene, Script, Users, ask,
    cut, fetch, heard, join_error, list, log_of, r, ready, run_id, show, space, state, step_key,
    told, value, workflow,
};

#[test]
fn case_53_the_order_of_the_records_of_one_read() {
    ready(run_log_row(row_53(), None));
}

#[test]
fn case_54_an_everyday_answer_writes_no_record() {
    let scene = Scene::both();
    ready(add_38(&scene));
    let v = scene.value();

    let ((), records) = heard(|| {
        ask(&v, &BOB, list()).success("the list without a space");
        ask(&v, &BOB, list().space("team")).success("the list of team");

        ask(&v, &BOB, show(&r(0))).success("run_show of r(0)");
        ask(&v, &BOB, show(&r(9))).error("run_show of r(9)", ErrorCode::NotFound);

        for (label, request, _) in requests_35() {
            ask(&v, &ALICE, request).success(label);
        }

        ask(&v, &ALICE, list().workflow("billing")).error(
            "the list of a workflow without a space",
            ErrorCode::BadRequest,
        );
        ask(&v, &ALICE, log_of(&r(0), &fetch()).after(0))
            .error("run_log with after and no attempt", ErrorCode::BadRequest);
        ask(&v, &ALICE, log_of(&r(0), &fetch()).search(""))
            .error("run_log with an empty search", ErrorCode::BadRequest);

        for outcome in three(&v, &NOBODY, None, &r(0)) {
            match &outcome.error {
                Some(error) => assert_eq!(
                    error.code,
                    ErrorCode::Unauthenticated,
                    "{} by NOBODY",
                    outcome.command
                ),
                None => panic!("{} by NOBODY is a success", outcome.command),
            }
        }

        let outcomes = nine(&v);
        assert_eq!(outcomes.len(), 9);
        for (space_name, outcome) in outcomes {
            match &outcome.error {
                Some(error) => assert_eq!(
                    error.code,
                    ErrorCode::NotFound,
                    "{} in the space {space_name}",
                    outcome.command
                ),
                None => panic!("{} in the space {space_name} is a success", outcome.command),
            }
        }

        let mut successes = 0;
        for (label, request, want) in rows_38() {
            let told = ask(&v, &ALICE, request);
            match want {
                Ok(_) => {
                    told.success(&label);
                    successes += 1;
                }
                Err((code, _)) => {
                    told.error(&label, code);
                }
            }
        }
        assert_eq!(successes, 3, "the successes of the table of case 38");
    });
    assert!(
        records.is_empty(),
        "everyday answers wrote records: {records:?}"
    );
}

#[test]
fn case_55_the_form_of_a_message_with_the_longest_names() {
    let s = "s".repeat(64);
    let w = "w".repeat(64);
    let x = "x".repeat(64);
    let run = RunRef {
        space: space(&s),
        workflow: workflow(&w),
        run_id: run_id(ID),
    };
    let key = step_key(&x);
    let misplaced = || ReadStateError::Misplaced {
        path: "/staged/run.json".to_owned(),
        kind: "run state",
    };
    let v = |script: &Rc<Script>| {
        RunQueries::new(
            Rc::clone(script),
            Rc::new(Users::new()),
            Rc::new(Recording::admits(&[(s.as_str(), AccessLevel::Reader)])),
        )
    };
    let mut messages: Vec<(&str, ErrorCode, String, String)> = Vec::new();

    // `run_show`.
    let script = Rc::new(Script::new().state(Ok(None)));
    let error = ask(&v(&script), &ALICE, show(&run)).answer.unwrap_err();
    messages.push((
        "M1",
        error.code,
        error.message,
        format!("the workflow {w} of the space {s} has no run {ID}"),
    ));

    let script = Rc::new(Script::new().state(Err(misplaced())));
    let error = ask(&v(&script), &ALICE, show(&run)).answer.unwrap_err();
    messages.push((
        "M2",
        error.code,
        error.message,
        format!("the run {ID} of the workflow {w} of the space {s} could not be read"),
    ));

    // `run_log`.
    let most = u32::MAX;
    let rows = vec![
        (
            "M4",
            Script::new()
                .log(Err(ReadLogError::NoStepState {
                    path: "/staged/state.json".to_owned(),
                }))
                .state(Ok(Some(state(&run, RunStatus::Running)))),
            log_of(&run, &key),
            format!("the step {x} of the run {ID} has no state"),
        ),
        (
            "M5",
            Script::new().log(Err(ReadLogError::NoAttempt {
                run: run.clone(),
                step: key.clone(),
                attempt: Some(most),
            })),
            log_of(&run, &key).attempt(most),
            format!("the step {x} of the run {ID} has no attempt 4294967295"),
        ),
        (
            "M7",
            Script::new().log(Err(ReadLogError::NoLog {
                path: "/staged/attempt.log".to_owned(),
            })),
            log_of(&run, &key).attempt(most),
            format!(
                "the attempt 4294967295 of the step {x} of the run {ID} has ended and has no log"
            ),
        ),
        (
            "M8",
            Script::new().log(Err(ReadLogError::NotAPosition {
                path: "/staged/attempt.log".to_owned(),
                after: LogPosition::new(u64::MAX - 1),
            })),
            log_of(&run, &key).attempt(most).after(u64::MAX - 1),
            format!(
                "18446744073709551614 is not a position of the log of the attempt 4294967295 of the step {x} of the run {ID}"
            ),
        ),
        (
            "M10",
            Script::new().log(Ok(cut(tail(2)))),
            log_of(&run, &key).limit(3),
            format!(
                "the log of the attempt 7 of the step {x} of the run {ID} is too large to be read from its end"
            ),
        ),
    ];
    for (id, script, request, text) in rows {
        let script = Rc::new(script);
        let error = ask(&v(&script), &ALICE, request).answer.unwrap_err();
        script.spent(id);
        messages.push((id, error.code, error.message, text));
    }

    let codes: Vec<(&str, ErrorCode)> = messages
        .iter()
        .map(|(id, code, _, _)| (*id, *code))
        .collect();
    assert_eq!(
        codes,
        [
            ("M1", ErrorCode::NotFound),
            ("M2", ErrorCode::Internal),
            ("M4", ErrorCode::NotFound),
            ("M5", ErrorCode::NotFound),
            ("M7", ErrorCode::NotFound),
            ("M8", ErrorCode::Invalid),
            ("M10", ErrorCode::Internal),
        ]
    );
    for (id, _, message, text) in &messages {
        assert_eq!(message, text, "{id}");
        assert!(
            message.chars().count() < 260,
            "{id} has {} characters",
            message.chars().count()
        );
    }
}

/// A code that no staged error of a store may give.
#[track_caller]
fn assert_code(label: &str, command: &str, code: ErrorCode) {
    let refused = match code {
        ErrorCode::Conflict | ErrorCode::Unavailable | ErrorCode::Forbidden => true,
        ErrorCode::Invalid => command != "run_log",
        _ => false,
    };
    assert!(!refused, "{label}: {command} answered with the code {code}");
}

/// A staged error of `list_runs` gives `internal`.
async fn list_code(row: ListRow) {
    let script = Rc::new(Script::new().list(Err(row.error)));
    let told = told(&value(&script), &BOB, list()).await;
    let error = told.error(row.label, ErrorCode::Internal);
    assert_code(row.label, "run_list", error.code);
}

/// A staged error of a read of `run_show` gives `internal` or `not_found`.
fn show_code(row: ShowRow) {
    let script = Rc::new(row.script);
    let told = ask(&value(&script), &ALICE, show(&r(0)));
    let Err(error) = &told.answer else {
        panic!("{}: a success", row.label);
    };
    assert!(
        matches!(error.code, ErrorCode::Internal | ErrorCode::NotFound),
        "{}: run_show answered with the code {}",
        row.label,
        error.code
    );
    assert_code(row.label, "run_show", error.code);
}

/// A staged error of `read_log` gives none of the codes that a store may not give.
async fn log_code(row: LogRow) {
    let script = Rc::new(row.script);
    let told = told(&value(&script), &ALICE, row.request).await;
    let Err(error) = &told.answer else {
        panic!("{}: a success", row.label);
    };
    assert_code(&row.label, "run_log", error.code);
}

#[test]
fn case_56_the_codes() {
    for row in rows_23() {
        ready(list_code(row));
    }
    let mut shows = rows_28();
    shows.extend(rows_29());
    shows.push(row_31());
    shows.extend(rows_32());
    for row in shows {
        show_code(row);
    }
    let mut logs = rows_37();
    logs.extend(rows_39a());
    for row in logs {
        ready(log_code(row));
    }
}

#[tokio::test(flavor = "local")]
async fn case_56_the_codes_on_a_runtime() {
    list_code(row_23_worker(join_error().await)).await;
    log_code(row_39_worker(join_error().await)).await;
}
