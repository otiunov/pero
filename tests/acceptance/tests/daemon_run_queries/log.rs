//! Cases 34 to 48: `run_log`.

use std::rc::Rc;

use pero_contracts::api::{
    Caller, ErrorCode, LogItem, RunLogRequest, RunLogResponse, RunRef, log_entry_bytes,
};
use pero_contracts::state::{CommandList, RunStatus, StepKey, StepStatus};
use pero_contracts::step_log::{LogEntry, LogPosition, LogStream};
use pero_state::{DamagedLines, LogRead, ReadLogError, ReadStateError, StorageError};
use tokio::task::JoinError;

use crate::support::{
    ALICE, AnswerExt, Call, ID, LogRequestExt, Records, Said, Scene, Script, Wanted, ask,
    assert_records, at, att, clean, cut, damage, e1, e6, fetch, file_d1, file_e1, folder, got,
    hook, item, items, join_error, line, line_of, load, log_bytes, log_of, r, ready, remove,
    staged_io, state, step, told, transform, value, write,
};

/// The search text of case 47.
const NEEDLE: &str = "tok-3f9a-needle";

/// What a row expects of the answer: a success, or a code and a message.
pub type WantedAnswer = Result<RunLogResponse, (ErrorCode, String)>;

/// M9 for `fetch` of `r(0)`.
fn unread() -> String {
    format!("the log of the step fetch of the run {ID} could not be read")
}

/// W7 for `fetch` of `r(0)` with this `<what>`.
fn w7(what: &str) -> Wanted {
    (
        log::Level::Error,
        Said::Is(format!(
            "run_log of the step fetch of the run {} failed: {what}",
            at(&r(0))
        )),
    )
}

/// An `error` record that ends with this text.
fn w7_ends(end: &str) -> Wanted {
    (log::Level::Error, Said::Ends(end.to_owned()))
}

/// The text of W8 for the attempt `n` of `fetch` of this run.
fn damaged_text(run: &RunRef, n: u32, count: u32, first: Option<u64>) -> String {
    let start = format!(
        "the log of the attempt {n} of the step fetch of the run {} has damaged lines: {count}",
        at(run)
    );
    match first {
        Some(position) => format!("{start}, the first is at the position {position}"),
        None => start,
    }
}

/// W8 for the attempt `n` of `fetch` of `r(0)`.
fn w8(n: u32, count: u32, first: Option<u64>) -> Wanted {
    (
        log::Level::Warn,
        Said::Is(damaged_text(&r(0), n, count, first)),
    )
}

/// W9 for the attempt `n` of `fetch` of `r(0)`.
fn w9(n: u32) -> Wanted {
    (
        log::Level::Warn,
        Said::Is(format!(
            "run_log stopped at its bound in the log of the attempt {n} of the step fetch of the run {}",
            at(&r(0))
        )),
    )
}

/// A read of the store with these damaged lines.
fn read(answer: RunLogResponse, cut: bool, count: u32, first: Option<u64>) -> LogRead {
    LogRead {
        answer,
        cut,
        damaged: DamagedLines {
            count,
            first: first.map(LogPosition::new),
        },
    }
}

/// The request for `fetch` of `r(0)` with nothing else set.
fn fetch_of_r0() -> RunLogRequest {
    log_of(&r(0), &fetch())
}

/// One row of a case with a scripted store: what is staged, the request by `ALICE`, the
/// answer, the records, and the calls of the store after the one `ReadLog`.
pub struct LogRow {
    pub label: String,
    pub script: Script,
    pub request: RunLogRequest,
    pub want: WantedAnswer,
    pub records: Vec<Wanted>,
    pub then: Vec<Call>,
}

/// A row whose store answers this read: the calls are the one `ReadLog`.
fn read_row(
    label: &str,
    request: RunLogRequest,
    staged: LogRead,
    want: WantedAnswer,
    records: Vec<Wanted>,
) -> LogRow {
    LogRow {
        label: label.to_owned(),
        script: Script::new().log(Ok(staged)),
        request,
        want,
        records,
        then: Vec::new(),
    }
}

/// A row whose store answers this read, and whose answer is the staged one, unchanged.
fn sent_row(label: &str, request: RunLogRequest, staged: LogRead, records: Vec<Wanted>) -> LogRow {
    let want = Ok(staged.answer.clone());
    read_row(label, request, staged, want, records)
}

/// A row whose store answers this read, and whose answer is `internal` with M9.
fn unread_row(
    label: &str,
    request: RunLogRequest,
    staged: LogRead,
    records: Vec<Wanted>,
) -> LogRow {
    read_row(
        label,
        request,
        staged,
        Err((ErrorCode::Internal, unread())),
        records,
    )
}

/// Sends the request of the row by `ALICE`, with this search text when one is given, and
/// holds what the row expects. With a search text, neither the message nor a record holds
/// it.
pub async fn run_log_row(row: LogRow, search: Option<&str>) {
    let label = row.label.as_str();
    let mut request = row.request;
    if let Some(text) = search {
        request.search = Some(text.to_owned());
    }
    let script = Rc::new(row.script);
    let told = told(&value(&script), &ALICE, request.clone()).await;
    match &row.want {
        Ok(answer) => {
            told.is(label, answer);
        }
        Err((code, message)) => {
            told.refused(label, *code, message);
        }
    }
    assert_records(label, &told.records, &row.records);
    let mut calls = vec![Call::ReadLog(request)];
    calls.extend(row.then);
    assert_eq!(script.calls(), calls, "{label}: the calls");
    script.spent(label);
    if let Some(text) = search {
        if let Err(error) = &told.answer {
            assert!(
                !error.message.contains(text),
                "{label}: the message holds the search text: {:?}",
                error.message
            );
        }
        for (_, record) in &told.records {
            assert!(
                !record.contains(text),
                "{label}: a record holds the search text: {record:?}"
            );
        }
    }
}

/// Every row, outside a runtime.
fn run_rows(rows: Vec<LogRow>, search: Option<&str>) {
    for row in rows {
        ready(run_log_row(row, search));
    }
}

/// The rows at these places of a table, counted from 0. The stores of the other rows are
/// thrown away.
fn pick(rows: Vec<LogRow>, places: &[usize]) -> Vec<LogRow> {
    let mut picked = Vec::new();
    for (place, row) in rows.into_iter().enumerate() {
        if places.contains(&place) {
            picked.push(row);
        } else {
            row.script.discard();
        }
    }
    picked
}

// ---------------------------------------------------------------------------------------
// Case 34
// ---------------------------------------------------------------------------------------

#[test]
fn case_34_the_request_as_it_came_one_call_the_answer_unchanged() {
    let rows = vec![
        sent_row(
            "34 (a)",
            fetch_of_r0(),
            clean(got(3, items![e1@0, e2@45], 97)),
            Vec::new(),
        ),
        sent_row(
            "34 (b)",
            log_of(&r(0), &hook())
                .attempt(2)
                .after(45)
                .search("page")
                .limit(7)
                .max_bytes(120),
            clean(got(9, items![e4@131, e1@140], 200).more().ended()),
            Vec::new(),
        ),
    ];
    run_rows(rows, None);
}

// ---------------------------------------------------------------------------------------
// Cases 35 and 36
// ---------------------------------------------------------------------------------------

/// The eight requests of the table of case 35, each with its answer.
pub fn requests_35() -> Vec<(&'static str, RunLogRequest, RunLogResponse)> {
    let run = r(0);
    let whole = || items![e1@0, e2@45, e3@97, e4@131, e5@176];
    vec![
        ("FETCH", log_of(&run, &fetch()), got(3, whole(), 214)),
        (
            "FETCH, attempt: 1",
            log_of(&run, &fetch()).attempt(1),
            got(1, items![e1@0, e2@45, e3@97], 131).ended(),
        ),
        (
            "FETCH, attempt: 2",
            log_of(&run, &fetch()).attempt(2),
            got(2, items![e1@0, g3@45, e4@131, e5@176, e6@214], 244).ended(),
        ),
        (
            "FETCH, limit: 2",
            log_of(&run, &fetch()).limit(2),
            got(3, items![e4@131, e5@176], 214),
        ),
        (
            "FETCH, search: page",
            log_of(&run, &fetch()).search("page"),
            got(3, items![e1@0, e4@131], 214),
        ),
        (
            "FETCH, search: page, limit: 1",
            log_of(&run, &fetch()).search("page").limit(1),
            got(3, items![e4@131], 214),
        ),
        (
            "FETCH, max_bytes: 1",
            log_of(&run, &fetch()).max_bytes(1),
            got(3, items![e5@176], 214),
        ),
        (
            "HOOK",
            log_of(&run, &hook()),
            got(1, items![e1@0, e2@45, e3@97], 131).ended(),
        ),
    ]
}

/// The eight requests of case 35 over `LOGS`, by this caller: each answer is the one of the
/// table and the `answer` of the oracle. The records of the eight calls are returned.
pub async fn end_search_attempts(scene: &Scene, caller: &Caller) -> Records {
    let v = scene.value();
    let mut records = Records::new();
    for (label, request, want) in requests_35() {
        let oracle = scene.log_oracle_async(&request).await;
        let told = told(&v, caller, request).await;
        told.is(label, &want);
        assert_eq!(oracle.answer, want, "{label}: the oracle");
        records.extend(told.records);
    }
    records
}

#[test]
fn case_35_the_end_of_a_log_a_search_and_the_attempts() {
    let scene = Scene::logs();
    let records = ready(end_search_attempts(&scene, &ALICE));
    assert!(records.is_empty(), "records were written: {records:?}");
}

#[test]
fn case_36_following_a_log() {
    let scene = Scene::logs();
    let v = scene.value();
    let run = r(0);
    let follow = |after: u64| log_of(&run, &fetch()).attempt(3).limit(2).after(after);

    // Every call goes through `ready`: none waits.
    let mut after = 0;
    for (label, want) in [
        ("after: 0", got(3, items![e1@0, e2@45], 97).more()),
        ("the second page", got(3, items![e3@97, e4@131], 176).more()),
        ("the third page", got(3, items![e5@176], 214)),
        ("at the end", got(3, Vec::new(), 214)),
    ] {
        let told = ask(&v, &ALICE, follow(after));
        told.is(label, &want).silent(label);
        after = told.success(label).next.get();
    }
    assert_eq!(after, 214);

    scene.append(&run, &fetch(), 3, &line_of(&e6()));
    ask(&v, &ALICE, follow(214))
        .is("after a line was added", &got(3, items![e6@214], 244))
        .silent("after a line was added");

    scene.put_step(
        &run,
        &step(
            &run,
            &fetch(),
            StepStatus::Success,
            &[att(1, true), att(2, true), att(3, true)],
        ),
    );
    ask(&v, &ALICE, follow(244))
        .is("after the attempt ended", &got(3, Vec::new(), 244).ended())
        .silent("after the attempt ended");

    // The attempt 2, which has a note.
    let second = |after: u64| log_of(&run, &fetch()).attempt(2).after(after);
    for (label, after, want) in [
        (
            "the attempt 2, after: 0",
            0,
            got(2, items![e1@0, g3@45, e4@131, e5@176, e6@214], 244).ended(),
        ),
        (
            "the attempt 2, after: 45",
            45,
            got(2, items![g3@45, e4@131, e5@176, e6@214], 244).ended(),
        ),
        (
            "the attempt 2, after: 131",
            131,
            got(2, items![e4@131, e5@176, e6@214], 244).ended(),
        ),
    ] {
        ask(&v, &ALICE, second(after))
            .is(label, &want)
            .silent(label);
    }
}

// ---------------------------------------------------------------------------------------
// Case 37
// ---------------------------------------------------------------------------------------

/// The staged error of a command without a state.
fn staged_no_state() -> ReadLogError {
    ReadLogError::NoStepState {
        path: "/staged/state.json".to_owned(),
    }
}

/// The rows of case 37.
pub fn rows_37() -> Vec<LogRow> {
    let run = r(0);
    let not_found = |message: String| Err((ErrorCode::NotFound, message));
    let row = |label: &str, script: Script, request: RunLogRequest, want: WantedAnswer| LogRow {
        label: format!("37: {label}"),
        script,
        request,
        want,
        records: Vec::new(),
        then: Vec::new(),
    };
    let with_state = |mut row: LogRow| {
        row.then = vec![Call::RunState(run.clone())];
        row
    };
    vec![
        with_state(row(
            "no step state and no run",
            Script::new().log(Err(staged_no_state())).state(Ok(None)),
            fetch_of_r0(),
            not_found(format!(
                "the workflow portal-export of the space team has no run {ID}"
            )),
        )),
        with_state(row(
            "no step state in a run",
            Script::new()
                .log(Err(staged_no_state()))
                .state(Ok(Some(state(&run, RunStatus::Running)))),
            fetch_of_r0(),
            not_found(format!("the step fetch of the run {ID} has no state")),
        )),
        with_state(row(
            "no step state and a run state that cannot be read",
            Script::new()
                .log(Err(staged_no_state()))
                .state(Err(ReadStateError::Misplaced {
                    path: "/staged/run.json".to_owned(),
                    kind: "run state",
                })),
            fetch_of_r0(),
            not_found(format!("the step fetch of the run {ID} has no state")),
        )),
        with_state(row(
            "no step state of a command of a hook",
            Script::new()
                .log(Err(staged_no_state()))
                .state(Ok(Some(state(&run, RunStatus::Running)))),
            log_of(&run, &hook()),
            not_found(format!(
                "the step on_failure.0 of the run {ID} has no state"
            )),
        )),
        row(
            "no attempt 4",
            Script::new().log(Err(ReadLogError::NoAttempt {
                run: run.clone(),
                step: fetch(),
                attempt: Some(4),
            })),
            fetch_of_r0().attempt(4),
            not_found(format!("the step fetch of the run {ID} has no attempt 4")),
        ),
        row(
            "no attempt",
            Script::new().log(Err(ReadLogError::NoAttempt {
                run: run.clone(),
                step: fetch(),
                attempt: None,
            })),
            fetch_of_r0(),
            not_found(format!("the step fetch of the run {ID} has no attempt")),
        ),
        row(
            "no log of the attempt 2",
            Script::new().log(Err(ReadLogError::NoLog {
                path: "/staged/attempt-2.log".to_owned(),
            })),
            fetch_of_r0().attempt(2),
            not_found(format!(
                "the attempt 2 of the step fetch of the run {ID} has ended and has no log"
            )),
        ),
        row(
            "no log of the latest attempt",
            Script::new().log(Err(ReadLogError::NoLog {
                path: "/staged/attempt-2.log".to_owned(),
            })),
            fetch_of_r0(),
            not_found(format!(
                "the latest attempt of the step fetch of the run {ID} has ended and has no log"
            )),
        ),
        row(
            "no position",
            Script::new().log(Err(ReadLogError::NotAPosition {
                path: "/staged/attempt-1.log".to_owned(),
                after: LogPosition::new(10),
            })),
            fetch_of_r0().attempt(1).after(10),
            Err((
                ErrorCode::Invalid,
                format!(
                    "10 is not a position of the log of the attempt 1 of the step fetch of the run {ID}"
                ),
            )),
        ),
    ]
}

#[test]
fn case_37_what_is_not_found_and_what_is_invalid() {
    let rows = rows_37();
    assert_eq!(rows.len(), 9);
    run_rows(rows, None);
}

// ---------------------------------------------------------------------------------------
// Case 38
// ---------------------------------------------------------------------------------------

/// The two step states that case 38 adds to `LOGS`.
pub async fn add_38(scene: &Scene) {
    let run = r(0);
    let mut reused = step(&run, &transform(), StepStatus::Success, &[]);
    reused.reused_from = Some(r(7).run_id);
    scene.put_step_async(&run, &reused).await;
    scene
        .put_step_async(
            &run,
            &step(
                &run,
                &load(),
                StepStatus::Failed,
                &[att(1, true), att(2, false)],
            ),
        )
        .await;
}

/// One request of the table of case 38 with its answer.
pub type FileRow = (String, RunLogRequest, WantedAnswer);

/// The table of case 38: a row with two positions is two requests.
pub fn rows_38() -> Vec<FileRow> {
    let run = r(0);
    let not_found = |message: String| Err((ErrorCode::NotFound, message));
    let invalid = |message: String| Err((ErrorCode::Invalid, message));
    let no_log_1 = || {
        not_found(format!(
            "the attempt 1 of the step load of the run {ID} has ended and has no log"
        ))
    };
    let no_position = |after: u64, n: u32, key: &StepKey| {
        invalid(format!(
            "{after} is not a position of the log of the attempt {n} of the step {key} of the run {ID}"
        ))
    };
    let on_success_1 = StepKey::Entry {
        list: CommandList::OnSuccess,
        index: 1,
    };
    let rows: Vec<(&str, RunLogRequest, WantedAnswer)> =
        vec![
        (
            "FETCH of r(9)",
            log_of(&r(9), &fetch()),
            not_found(
                "the workflow portal-export of the space team has no run 2026-12-10T03-09-00Z_0000"
                    .to_owned(),
            ),
        ),
        (
            "on_success.1",
            log_of(&run, &on_success_1),
            not_found(format!("the step on_success.1 of the run {ID} has no state")),
        ),
        (
            "FETCH, attempt: 4",
            log_of(&run, &fetch()).attempt(4),
            not_found(format!("the step fetch of the run {ID} has no attempt 4")),
        ),
        (
            "FETCH, attempt: 0",
            log_of(&run, &fetch()).attempt(0),
            not_found(format!("the step fetch of the run {ID} has no attempt 0")),
        ),
        (
            "TRANSFORM",
            log_of(&run, &transform()),
            not_found(format!("the step transform of the run {ID} has no attempt")),
        ),
        (
            "TRANSFORM, attempt: 1",
            log_of(&run, &transform()).attempt(1),
            not_found(format!("the step transform of the run {ID} has no attempt 1")),
        ),
        (
            "LOAD, attempt: 1",
            log_of(&run, &load()).attempt(1),
            no_log_1(),
        ),
        (
            "LOAD, attempt: 1, after: 0",
            log_of(&run, &load()).attempt(1).after(0),
            no_log_1(),
        ),
        (
            "LOAD, attempt: 1, after: 999",
            log_of(&run, &load()).attempt(1).after(999),
            no_log_1(),
        ),
        ("LOAD", log_of(&run, &load()), Ok(got(2, Vec::new(), 0))),
        (
            "LOAD, attempt: 2, after: 0",
            log_of(&run, &load()).attempt(2).after(0),
            Ok(got(2, Vec::new(), 0)),
        ),
        (
            "LOAD, attempt: 2, after: 5",
            log_of(&run, &load()).attempt(2).after(5),
            no_position(5, 2, &load()),
        ),
        (
            "FETCH, attempt: 1, after: 10",
            log_of(&run, &fetch()).attempt(1).after(10),
            no_position(10, 1, &fetch()),
        ),
        (
            "FETCH, attempt: 1, after: 131",
            log_of(&run, &fetch()).attempt(1).after(131),
            Ok(got(1, Vec::new(), 131).ended()),
        ),
        (
            "FETCH, attempt: 1, after: 132",
            log_of(&run, &fetch()).attempt(1).after(132),
            no_position(132, 1, &fetch()),
        ),
        (
            "FETCH, attempt: 1, after: 1000",
            log_of(&run, &fetch()).attempt(1).after(1000),
            no_position(1000, 1, &fetch()),
        ),
    ];
    rows.into_iter()
        .map(|(label, request, want)| (format!("38: {label}"), request, want))
        .collect()
}

#[test]
fn case_38_the_same_over_files() {
    let scene = Scene::logs();
    ready(add_38(&scene));
    let v = scene.value();
    for (label, request, want) in rows_38() {
        let told = ask(&v, &ALICE, request);
        match &want {
            Ok(answer) => told.is(&label, answer),
            Err((code, message)) => told.refused(&label, *code, message),
        };
        told.silent(&label);
    }

    let run = r(0);
    scene.put_step(
        &run,
        &step(&run, &load(), StepStatus::Failed, &[att(1, true)]),
    );
    ask(&v, &ALICE, log_of(&run, &load()))
        .refused(
            "LOAD, whose one attempt has ended",
            ErrorCode::NotFound,
            &format!(
                "the latest attempt of the step load of the run {ID} has ended and has no log"
            ),
        )
        .silent("LOAD, whose one attempt has ended");
}

// ---------------------------------------------------------------------------------------
// Case 39
// ---------------------------------------------------------------------------------------

/// A row of case 39 (a): a staged error and its chain.
fn row_39(label: &str, error: ReadLogError, chain: &str) -> LogRow {
    LogRow {
        label: format!("39 (a): {label}"),
        script: Script::new().log(Err(error)),
        request: fetch_of_r0().attempt(1),
        want: Err((ErrorCode::Internal, unread())),
        records: vec![w7(chain)],
        then: Vec::new(),
    }
}

/// The rows of case 39 (a) that need no runtime.
pub fn rows_39a() -> Vec<LogRow> {
    let path = || "/staged/attempt-1.log".to_owned();
    vec![
        row_39(
            "NotAFile",
            ReadLogError::NotAFile { path: path() },
            "the entry /staged/attempt-1.log is not a regular file",
        ),
        row_39(
            "NotALog",
            ReadLogError::NotALog { path: path() },
            "the file /staged/attempt-1.log does not begin with the header of a step log",
        ),
        row_39(
            "NoNote",
            ReadLogError::NoNote {
                path: path(),
                at: LogPosition::new(45),
            },
            "the step log /staged/attempt-1.log has no note at the position 45 that its header names",
        ),
        row_39(
            "NoLineEnd",
            ReadLogError::NoLineEnd { path: path() },
            "the step log /staged/attempt-1.log has 67108864 bytes without a line feed",
        ),
        row_39(
            "State",
            ReadLogError::State(ReadStateError::Misplaced {
                path: "/staged/state.json".to_owned(),
                kind: "step state",
            }),
            "the step state in the file /staged/state.json belongs to another place",
        ),
        row_39(
            "Storage",
            ReadLogError::Storage(StorageError::Read {
                path: path(),
                source: staged_io(),
            }),
            "cannot read the file /staged/attempt-1.log: staged",
        ),
    ]
}

/// The row of case 39 (a) with an error of the runtime.
pub fn row_39_worker(join: JoinError) -> LogRow {
    let chain = format!("the reading of the step log did not finish: {join}");
    row_39("Worker", ReadLogError::Worker { source: join }, &chain)
}

#[test]
fn case_39_a_log_that_cannot_be_read() {
    assert_eq!(
        unread(),
        "the log of the step fetch of the run 2026-12-10T03-00-00Z_0000 could not be read"
    );
    let rows = rows_39a();
    assert_eq!(rows.len(), 6);
    run_rows(rows, None);
}

#[tokio::test(flavor = "local")]
async fn case_39_a_log_that_cannot_be_read_on_a_runtime() {
    run_log_row(row_39_worker(join_error().await), None).await;
}

/// `FETCH` of `RUN`, `attempt: 1`, over the files of a row of case 39 (b): `internal` with
/// M9, and one `error` record that starts as W7 starts and holds these texts.
#[track_caller]
fn unread_over_files(scene: &Scene, label: &str, holds: &[&str]) {
    let run = r(0);
    let told = ask(&scene.value(), &ALICE, log_of(&run, &fetch()).attempt(1));
    told.refused(label, ErrorCode::Internal, &unread());
    let [(level, text)] = told.records.as_slice() else {
        panic!("{label}: the records: {:?}", told.records);
    };
    assert_eq!(*level, log::Level::Error, "{label}: {text}");
    let start = format!("run_log of the step fetch of the run {} failed: ", at(&run));
    assert!(
        text.starts_with(&start),
        "{label}: the record does not start as W7: {text}"
    );
    for part in holds {
        assert!(
            text.contains(part),
            "{label}: the record does not hold {part:?}: {text}"
        );
    }
}

#[test]
fn case_39_a_log_that_cannot_be_read_over_files() {
    let run = r(0);

    let scene = Scene::logs();
    let path = scene.log(&run, &fetch(), 1);
    write(&path, b"not a log\n");
    unread_over_files(
        &scene,
        "39 (b): no header",
        &["does not begin with the header of a step log", &path],
    );

    write(&path, b"pero-log 2\n");
    unread_over_files(
        &scene,
        "39 (b): a newer format",
        &[
            "has a format that this version of Pero does not read",
            &path,
        ],
    );

    write(
        &path,
        &log_bytes(
            Some(45),
            &[e1(), crate::support::e2(), crate::support::e3()],
        ),
    );
    unread_over_files(
        &scene,
        "39 (b): no note",
        &["has no note at the position 45 that its header names"],
    );

    remove(&path);
    folder(&path);
    unread_over_files(&scene, "39 (b): a folder", &["is not a regular file"]);

    // `E1` again: a new scene has it, and the folder of the row before is not in it.
    let scene = Scene::logs();
    let state_file = scene.state_json(&run, &fetch());
    damage(&state_file);
    unread_over_files(&scene, "39 (b): a damaged step state", &[&state_file]);
}

// ---------------------------------------------------------------------------------------
// Cases 40 to 43
// ---------------------------------------------------------------------------------------

/// The rows of case 40.
fn rows_40() -> Vec<LogRow> {
    let request = || fetch_of_r0().attempt(1).after(0);
    vec![
        sent_row(
            "40 (a)",
            request(),
            cut(got(1, items![e1@0], 45).more().ended()),
            vec![w9(1)],
        ),
        sent_row(
            "40 (b)",
            request(),
            cut(got(1, Vec::new(), 500).more().ended()),
            vec![w9(1)],
        ),
    ]
}

#[test]
fn case_40_a_cut_read_that_goes_on_from_a_position_is_sent() {
    for row in rows_40() {
        let Ok(answer) = &row.want else {
            panic!("{}: the row expects no success", row.label);
        };
        assert!(answer.ended && answer.more, "{}", row.label);
        ready(run_log_row(row, None));
    }
}

/// A staged answer of case 41: the attempt 7, not ended, with this many entries, each `e1`
/// at the position 45 times its index.
pub fn tail(count: u64) -> RunLogResponse {
    let entries: Vec<LogItem> = (0..count).map(|index| item(e1(), 45 * index)).collect();
    got(7, entries, 45 * count)
}

/// The rows of case 41.
pub fn rows_41() -> Vec<LogRow> {
    let too_large = || {
        Err((
            ErrorCode::Internal,
            format!(
                "the log of the attempt 7 of the step fetch of the run {ID} is too large to be read from its end"
            ),
        ))
    };
    let sent = |label: &str, request: RunLogRequest, count: u64| {
        sent_row(label, request, cut(tail(count)), vec![w9(7)])
    };
    let refused = |label: &str, request: RunLogRequest, count: u64| {
        read_row(
            label,
            request,
            cut(tail(count)),
            too_large(),
            vec![w9(7), w7("the log is too large to be read from its end")],
        )
    };
    vec![
        sent("41: limit: 3, 3 entries", fetch_of_r0().limit(3), 3),
        refused("41: limit: 3, 2 entries", fetch_of_r0().limit(3), 2),
        refused("41: limit: 3, no entry", fetch_of_r0().limit(3), 0),
        refused("41: limit: 3, 4 entries", fetch_of_r0().limit(3), 4),
        sent("41: no limit, 200 entries", fetch_of_r0(), 200),
        refused("41: no limit, 199 entries", fetch_of_r0(), 199),
        refused(
            "41: search: page, limit: 3, 1 entry",
            fetch_of_r0().search("page").limit(3),
            1,
        ),
    ]
}

#[test]
fn case_41_a_cut_read_from_the_end() {
    let rows = rows_41();
    assert_eq!(rows.len(), 7);
    run_rows(rows, None);
}

/// The rows of case 42.
pub fn rows_42() -> Vec<LogRow> {
    let largest = || vec![w7("a position of the answer is the largest number")];
    vec![
        unread_row(
            "42: next is the largest number",
            fetch_of_r0(),
            clean(got(1, Vec::new(), u64::MAX)),
            largest(),
        ),
        unread_row(
            "42: a position of an entry is the largest number",
            fetch_of_r0(),
            clean(got(1, vec![item(e1(), u64::MAX)], 0)),
            largest(),
        ),
        unread_row(
            "42: next is the largest number, with after",
            fetch_of_r0().attempt(1).after(5),
            clean(got(1, Vec::new(), u64::MAX).more()),
            largest(),
        ),
        sent_row(
            "42: one below the largest number",
            fetch_of_r0(),
            clean(got(1, vec![item(e1(), u64::MAX - 1)], u64::MAX - 1)),
            Vec::new(),
        ),
    ]
}

#[test]
fn case_42_the_largest_number() {
    run_rows(rows_42(), None);
}

/// The rows of case 43.
pub fn rows_43() -> Vec<LogRow> {
    let request = || fetch_of_r0().attempt(1).after(100);
    vec![
        unread_row(
            "43: next is below after",
            request(),
            clean(got(1, Vec::new(), 99)),
            vec![w7(
                "the answer for the position 100 goes on at the position 99",
            )],
        ),
        unread_row(
            "43: more, and next is after",
            request(),
            clean(got(1, Vec::new(), 100).more()),
            vec![w7_ends(
                "the answer for the position 100 goes on at the position 100",
            )],
        ),
        sent_row(
            "43: the end of a log that is followed",
            request(),
            clean(got(1, Vec::new(), 100)),
            Vec::new(),
        ),
        sent_row(
            "43: an answer that goes on",
            request(),
            clean(got(1, items![e1@100], 145).more()),
            Vec::new(),
        ),
        sent_row(
            "43: without after",
            fetch_of_r0(),
            clean(got(1, Vec::new(), 0).more()),
            Vec::new(),
        ),
    ]
}

#[test]
fn case_43_an_answer_that_does_not_go_on() {
    run_rows(rows_43(), None);
}

// ---------------------------------------------------------------------------------------
// Cases 44 and 45
// ---------------------------------------------------------------------------------------

#[test]
fn case_44_an_attempt_that_a_signal_ended() {
    let scene = Scene::logs();
    let run = r(0);
    let mut k = att(1, true);
    k.exit_code = None;
    k.signal = Some(15);
    scene.put_step(&run, &step(&run, &transform(), StepStatus::Failed, &[k]));
    scene.put(&run, &transform(), 1, &file_e1());
    let v = scene.value();

    ask(&v, &ALICE, log_of(&run, &transform())).is(
        "TRANSFORM",
        &got(1, items![e1@0, e2@45, e3@97], 131).ended(),
    );
    ask(&v, &ALICE, log_of(&run, &transform()).attempt(1).after(131)).is(
        "TRANSFORM, attempt: 1, after: 131",
        &got(1, Vec::new(), 131).ended(),
    );
    let fetched = ask(&v, &ALICE, log_of(&run, &fetch())).success("FETCH");
    assert!(!fetched.ended, "FETCH, whose attempt 3 has no ended_at");
}

#[test]
fn case_45_one_attempt_number_twice() {
    let scene = Scene::logs();
    let run = r(0);
    scene.put_step(
        &run,
        &step(
            &run,
            &load(),
            StepStatus::Running,
            &[att(1, true), att(1, false)],
        ),
    );
    scene.put(&run, &load(), 1, &file_e1());
    let v = scene.value();
    let requests = || {
        [
            ("LOAD", log_of(&run, &load())),
            ("LOAD, attempt: 1", log_of(&run, &load()).attempt(1)),
        ]
    };

    let want = got(1, items![e1@0, e2@45, e3@97], 131);
    for (label, request) in requests() {
        let oracle = ready(scene.log_oracle_async(&request));
        ask(&v, &ALICE, request).is(label, &want);
        assert_eq!(oracle.answer, want, "{label}: the oracle");
    }

    scene.put_step(
        &run,
        &step(
            &run,
            &load(),
            StepStatus::Running,
            &[att(1, false), att(1, true)],
        ),
    );
    let want = want.ended();
    for (label, request) in requests() {
        let oracle = ready(scene.log_oracle_async(&request));
        ask(&v, &ALICE, request).is(label, &want);
        assert_eq!(
            oracle.answer, want,
            "{label}, the ended one last: the oracle"
        );
    }
}

// ---------------------------------------------------------------------------------------
// Cases 46 and 47
// ---------------------------------------------------------------------------------------

/// The rows of case 46 (a), (b) and (c).
pub fn rows_46() -> Vec<LogRow> {
    vec![
        sent_row(
            "46 (a)",
            fetch_of_r0(),
            read(got(2, items![e1@0], 45), false, 3, Some(45)),
            vec![w8(2, 3, Some(45))],
        ),
        sent_row(
            "46 (b)",
            fetch_of_r0(),
            read(got(2, items![e1@0], 45), false, 2, None),
            vec![(
                log::Level::Warn,
                Said::Ends("has damaged lines: 2".to_owned()),
            )],
        ),
        sent_row(
            "46 (c)",
            fetch_of_r0().attempt(2).after(0),
            read(got(2, items![e1@0], 45).more(), true, 3, Some(45)),
            vec![w8(2, 3, Some(45)), w9(2)],
        ),
    ]
}

#[test]
fn case_46_damaged_lines() {
    run_rows(rows_46(), None);

    // (d)
    let scene = Scene::logs();
    let run = r(0);
    scene.put(&run, &fetch(), 1, &file_d1());
    let told = ask(&scene.value(), &ALICE, log_of(&run, &fetch()).attempt(1));
    told.is("46 (d)", &got(1, items![e1@0, e4@58], 103).ended());
    told.wrote(
        "46 (d)",
        &[(log::Level::Warn, damaged_text(&run, 1, 1, Some(45)))],
    );
}

/// The row of case 53.
pub fn row_53() -> LogRow {
    unread_row(
        "53",
        fetch_of_r0(),
        read(got(1, Vec::new(), u64::MAX), true, 1, Some(45)),
        vec![
            w8(1, 1, Some(45)),
            w9(1),
            w7_ends("a position of the answer is the largest number"),
        ],
    )
}

/// The rows of case 47 that need no runtime.
fn rows_47() -> Vec<LogRow> {
    let mut rows = rows_39a();
    rows.extend(pick(rows_41(), &[1]));
    rows.extend(pick(rows_42(), &[0]));
    rows.extend(pick(rows_43(), &[0, 1]));
    rows.extend(pick(rows_46(), &[0, 2]));
    rows.extend(rows_37());
    rows
}

#[test]
fn case_47_the_search_text_is_in_no_record_and_no_message() {
    let rows = rows_47();
    assert_eq!(rows.len(), 6 + 1 + 1 + 2 + 2 + 9);
    run_rows(rows, Some(NEEDLE));
}

#[tokio::test(flavor = "local")]
async fn case_47_the_search_text_is_in_no_record_and_no_message_on_a_runtime() {
    run_log_row(row_39_worker(join_error().await), Some(NEEDLE)).await;
}

#[test]
fn case_47_the_search_text_is_in_no_message_over_files() {
    let scene = Scene::logs();
    ready(add_38(&scene));
    let v = scene.value();
    for (label, request, want) in rows_38() {
        let told = ask(&v, &ALICE, request.search(NEEDLE));
        match (&told.answer, &want) {
            (Ok(_), Ok(_)) => {}
            (Err(error), Err((code, _))) => {
                assert_eq!(error.code, *code, "{label}: {:?}", error.message);
                assert!(
                    !error.message.contains(NEEDLE),
                    "{label}: the message holds the search text: {:?}",
                    error.message
                );
            }
            (other, _) => panic!("{label}, with a search text: {other:?}\n  want {want:?}"),
        }
    }
}

// ---------------------------------------------------------------------------------------
// Case 48
// ---------------------------------------------------------------------------------------

/// `m(n)` of case 48.
fn m(n: u64) -> LogEntry {
    line(
        "2026-12-10T03:00:00.000Z",
        LogStream::Out,
        false,
        &format!("n{n:04}"),
    )
}

/// The entries `m(from)` to `m(to)`, each at the position 35 times its number.
fn many(from: u64, to: u64) -> Vec<LogItem> {
    (from..=to).map(|n| item(m(n), 35 * n)).collect()
}

/// The JSON of the answer has at most `6 × bytes + 128` bytes.
#[track_caller]
fn assert_size(label: &str, answer: &RunLogResponse) {
    let bytes: u64 = answer
        .entries
        .iter()
        .map(|item| log_entry_bytes(&item.entry))
        .sum();
    let json = serde_json::to_vec(answer).unwrap();
    assert!(
        json.len() as u64 <= 6 * bytes + 128,
        "{label}: the JSON has {} bytes for {bytes} bytes of log",
        json.len()
    );
}

#[test]
fn case_48_the_limits_the_size_of_the_json_and_the_text_of_a_line() {
    // (a)
    let scene = Scene::logs();
    let run = r(0);
    let entries: Vec<LogEntry> = (0..1500).map(m).collect();
    assert_eq!(line_of(&m(0)).len(), 35);
    scene.put(&run, &hook(), 1, &log_bytes(None, &entries));
    let v = scene.value();
    let rows: Vec<(&str, RunLogRequest, RunLogResponse)> = vec![
        (
            "48 (a): without a limit",
            log_of(&run, &hook()),
            got(1, many(1300, 1499), 52500).ended(),
        ),
        (
            "48 (a): limit: 1000",
            log_of(&run, &hook()).limit(1000),
            got(1, many(500, 1499), 52500).ended(),
        ),
        (
            "48 (a): max_bytes: 1",
            log_of(&run, &hook()).max_bytes(1),
            got(1, many(1499, 1499), 52500).ended(),
        ),
        (
            "48 (a): attempt: 1, after: 0, limit: 1000",
            log_of(&run, &hook()).attempt(1).after(0).limit(1000),
            got(1, many(0, 999), 35000).more().ended(),
        ),
    ];
    for (label, request, want) in rows {
        let answer = ask(&v, &ALICE, request).success(label);
        assert!(
            answer == want,
            "{label}: {} entries, the first {:?}, the last {:?}, next {}, more {}, ended {}",
            answer.entries.len(),
            answer.entries.first(),
            answer.entries.last(),
            answer.next.get(),
            answer.more,
            answer.ended
        );
        assert_size(label, &answer);
    }

    // (b)
    let scene = Scene::logs();
    let odd = line(
        "2026-12-10T03:00:07.000Z",
        LogStream::Out,
        false,
        "token=*** \"quoted\" back\\slash\ttab \u{e9}\u{1F600}",
    );
    let bytes = line_of(&odd);
    scene.put(
        &run,
        &hook(),
        1,
        &log_bytes(None, std::slice::from_ref(&odd)),
    );
    let answer = ask(&scene.value(), &ALICE, log_of(&run, &hook())).success("48 (b)");
    assert_eq!(answer.entries, vec![item(odd.clone(), 0)], "48 (b)");
    let (LogEntry::Line(got_line), LogEntry::Line(odd_line)) = (&answer.entries[0].entry, &odd)
    else {
        panic!("48 (b): the entry is no line: {:?}", answer.entries[0]);
    };
    assert_eq!(got_line.text.as_bytes(), odd_line.text.as_bytes(), "48 (b)");
    assert_eq!(answer.next.get(), bytes.len() as u64, "48 (b)");
}
