//! Cases 25 to 33: `run_show`.

use std::rc::Rc;

use pero_contracts::StepId;
use pero_contracts::api::{ErrorCode, RunDetail, RunRef};
use pero_contracts::state::{LogStopCause, RunStatus, StepStatus};
use pero_contracts::workflow::Workflow;
use pero_state::{ReadStateError, StorageError};

use crate::support::{
    ALICE, BOB, Call, Scene, Script, YAML, ask, at, att, chain, context, damage, error_record,
    fetch, hook, load, r, remove, rr, show, staged_io, state, step, transform, value, write,
};

/// M1 for this run.
pub fn no_run(run: &RunRef) -> String {
    format!(
        "the workflow {} of the space {} has no run {}",
        run.workflow, run.space, run.run_id
    )
}

/// M2 for this run.
pub fn unread(run: &RunRef) -> String {
    format!("the run {} could not be read", at(run))
}

/// The start of W6 for this run.
fn failed(run: &RunRef) -> String {
    format!("run_show of the run {} failed: ", at(run))
}

/// The workflow that the bytes hold.
pub fn parsed(yaml: &[u8]) -> Workflow {
    match pero_workflow::parse_bytes(yaml) {
        Ok(workflow) => workflow,
        Err(error) => panic!("the workflow text of a case was refused: {error}"),
    }
}

/// The chain of the error that `parse_bytes` returns for bytes that are no workflow.
fn refused(yaml: &[u8]) -> String {
    match pero_workflow::parse_bytes(yaml) {
        Ok(_) => panic!("the bytes {yaml:?} are a workflow"),
        Err(error) => chain(&error),
    }
}

/// The ids of these steps.
fn ids(names: &[&str]) -> Vec<StepId> {
    names
        .iter()
        .map(|name| StepId::new(*name).unwrap())
        .collect()
}

#[test]
fn case_25_the_view_of_a_run() {
    let scene = Scene::new();
    let run = r(1);
    let mut reused = step(&run, &fetch(), StepStatus::Success, &[]);
    reused.reused_from = Some(r(0).run_id);
    let mut a = att(1, true);
    a.log_stop = Some(LogStopCause::WriteFailed);
    let transformed = step(&run, &transform(), StepStatus::Failed, &[a.clone()]);
    let hooked = step(&run, &hook(), StepStatus::Success, &[att(2, true)]);
    scene.made_with(
        &run,
        RunStatus::Failed,
        YAML,
        vec![hooked.clone(), reused.clone(), transformed.clone()],
    );

    let want = RunDetail::new(
        &state(&run, RunStatus::Failed),
        &context(&run, YAML),
        &parsed(YAML),
        vec![reused, transformed, hooked],
    );
    let told = ask(&scene.value(), &ALICE, show(&run));
    told.is("run_show of r(1)", &want)
        .silent("run_show of r(1)");
    let detail = told.success("run_show of r(1)");

    let keys: Vec<String> = detail
        .steps
        .iter()
        .map(|view| view.step.to_string())
        .collect();
    assert_eq!(keys, ["fetch", "transform", "load", "on_failure.0"]);
    let [fetched, transformed, loaded, hooked] = detail.steps.as_slice() else {
        panic!("the view has {} steps", detail.steps.len());
    };
    assert_eq!(fetched.reused_from, Some(r(0).run_id));
    assert_eq!(fetched.attempts, Vec::new());
    assert_eq!(transformed.attempts, vec![a]);
    assert_eq!(
        transformed.attempts[0].log_stop,
        Some(LogStopCause::WriteFailed)
    );
    assert_eq!(loaded.status, StepStatus::Waiting);
    assert_eq!(loaded.attempts, Vec::new());
    assert_eq!(loaded.needs, ids(&["transform"]));
    assert_eq!(hooked.attempts, vec![att(2, true)]);
    assert_eq!(detail.run.workflow_version, 7);
}

#[test]
fn case_26_no_such_run() {
    // (a)
    let scene = Scene::history();
    let v = scene.value();
    ask(&v, &ALICE, show(&r(9)))
        .refused(
            "r(9)",
            ErrorCode::NotFound,
            "the workflow portal-export of the space team has no run 2026-12-10T03-09-00Z_0000",
        )
        .silent("r(9)");
    ask(&v, &ALICE, show(&rr("team", "gone", 0)))
        .refused(
            "a run of the workflow gone",
            ErrorCode::NotFound,
            "the workflow gone of the space team has no run 2026-12-10T03-00-00Z_0000",
        )
        .silent("a run of the workflow gone");

    // (b)
    let run = r(0);
    let script = Rc::new(Script::new().state(Ok(None)));
    ask(&value(&script), &ALICE, show(&run))
        .refused(
            "a store without the run",
            ErrorCode::NotFound,
            &no_run(&run),
        )
        .silent("a store without the run");
    assert_eq!(script.calls(), vec![Call::RunState(run)]);
    script.spent("case 26 (b)");
}

#[test]
fn case_27_the_reads_in_order() {
    let run = r(0);
    let mut c = context(&run, YAML);
    c.workflow_version = 41;
    let one = step(&run, &fetch(), StepStatus::Success, &[att(1, true)]);
    let script = Rc::new(
        Script::new()
            .state(Ok(Some(state(&run, RunStatus::Success))))
            .context(Ok(Some(c.clone())))
            .copy(Ok(YAML.to_vec()))
            .steps(Ok(vec![one.clone()]))
            .state(Ok(Some(state(&run, RunStatus::Success)))),
    );
    let want = RunDetail::new(
        &state(&run, RunStatus::Success),
        &c,
        &parsed(YAML),
        vec![one],
    );
    ask(&value(&script), &ALICE, show(&run)).is("run_show of r(0)", &want);
    assert_eq!(c.workflow_version, 41);
    assert_eq!(
        script.calls(),
        vec![
            Call::RunState(run.clone()),
            Call::RunContext(run.clone()),
            Call::WorkflowCopy(c),
            Call::StepStates(run.clone()),
            Call::RunState(run),
        ]
    );
    script.spent("case 27");
}

/// What a row of the cases 28 to 32 expects of `run_show` of `r(0)`.
pub enum Want {
    /// `not_found` with M1 and no record.
    Gone,
    /// `internal` with M2 and one record W6 with this `<what>`.
    Unread(String),
}

/// One row of the cases 28 to 32: a scripted store, what the answer is, and the calls where
/// the case names them.
pub struct ShowRow {
    pub label: &'static str,
    pub script: Script,
    pub want: Want,
    pub calls: Option<Vec<Call>>,
}

/// A store whose first `run_state` answers `state(r(0), success)`.
fn there() -> Script {
    Script::new().state(Ok(Some(state(&r(0), RunStatus::Success))))
}

/// The error of the second read of the run state in case 32.
fn second_read() -> ReadStateError {
    ReadStateError::Storage(StorageError::Read {
        path: "/staged/run.json".to_owned(),
        source: staged_io(),
    })
}

/// The rows of case 28: the last `run_state` answers `Ok(None)`.
pub fn rows_28() -> Vec<ShowRow> {
    let run = r(0);
    let c = context(&run, YAML);
    let one = step(&run, &fetch(), StepStatus::Success, &[att(1, true)]);
    let state_call = || Call::RunState(run.clone());
    let context_call = || Call::RunContext(run.clone());
    let copy_call = || Call::WorkflowCopy(c.clone());
    let steps_call = || Call::StepStates(run.clone());
    vec![
        ShowRow {
            label: "28: every read is healthy",
            script: there()
                .context(Ok(Some(c.clone())))
                .copy(Ok(YAML.to_vec()))
                .steps(Ok(vec![one]))
                .state(Ok(None)),
            want: Want::Gone,
            calls: Some(vec![
                state_call(),
                context_call(),
                copy_call(),
                steps_call(),
                state_call(),
            ]),
        },
        ShowRow {
            label: "28: no run context",
            script: there().context(Ok(None)).state(Ok(None)),
            want: Want::Gone,
            calls: Some(vec![state_call(), context_call(), state_call()]),
        },
        ShowRow {
            label: "28: no workflow copy",
            script: there()
                .context(Ok(Some(c.clone())))
                .copy(Err(ReadStateError::CopyMissing {
                    path: "/staged/workflow.yaml".to_owned(),
                }))
                .state(Ok(None)),
            want: Want::Gone,
            calls: Some(vec![
                state_call(),
                context_call(),
                copy_call(),
                state_call(),
            ]),
        },
        ShowRow {
            label: "28: the step states cannot be listed",
            script: there()
                .context(Ok(Some(c.clone())))
                .copy(Ok(YAML.to_vec()))
                .steps(Err(ReadStateError::Storage(StorageError::ListFolder {
                    path: "/staged/steps".to_owned(),
                    source: staged_io(),
                })))
                .state(Ok(None)),
            want: Want::Gone,
            calls: Some(vec![
                state_call(),
                context_call(),
                copy_call(),
                steps_call(),
                state_call(),
            ]),
        },
    ]
}

/// The rows of case 29: both `run_state` calls answer `state(r(0), success)`.
pub fn rows_29() -> Vec<ShowRow> {
    let run = r(0);
    let c = context(&run, YAML);
    let again = || Ok(Some(state(&run, RunStatus::Success)));
    vec![
        ShowRow {
            label: "29: no run context",
            script: there().context(Ok(None)).state(again()),
            want: Want::Unread("the run has a run state and no run context".to_owned()),
            calls: None,
        },
        ShowRow {
            label: "29: a misplaced run context",
            script: there()
                .context(Err(ReadStateError::Misplaced {
                    path: "/staged/context.json".to_owned(),
                    kind: "run context",
                }))
                .state(again()),
            want: Want::Unread(
                "the run context in the file /staged/context.json belongs to another place"
                    .to_owned(),
            ),
            calls: None,
        },
        ShowRow {
            label: "29: no workflow copy",
            script: there()
                .context(Ok(Some(c.clone())))
                .copy(Err(ReadStateError::CopyMissing {
                    path: "/staged/workflow.yaml".to_owned(),
                }))
                .state(again()),
            want: Want::Unread("the workflow copy /staged/workflow.yaml is missing".to_owned()),
            calls: None,
        },
        ShowRow {
            label: "29: a copy that is no workflow",
            script: there()
                .context(Ok(Some(c.clone())))
                .copy(Ok(b"steps: [".to_vec()))
                .state(again()),
            want: Want::Unread(format!(
                "the workflow copy cannot be read as a workflow: {}",
                refused(b"steps: [")
            )),
            calls: None,
        },
        ShowRow {
            label: "29: a step state that cannot be read",
            script: there()
                .context(Ok(Some(c.clone())))
                .copy(Ok(YAML.to_vec()))
                .steps(Err(ReadStateError::Storage(StorageError::Read {
                    path: "/staged/steps/fetch/state.json".to_owned(),
                    source: staged_io(),
                })))
                .state(again()),
            want: Want::Unread(
                "cannot read the file /staged/steps/fetch/state.json: staged".to_owned(),
            ),
            calls: None,
        },
    ]
}

/// The row of case 31: the first read fails.
pub fn row_31() -> ShowRow {
    ShowRow {
        label: "31: the first read fails",
        script: Script::new().state(Err(ReadStateError::Misplaced {
            path: "/staged/run.json".to_owned(),
            kind: "run state",
        })),
        want: Want::Unread(
            "the run state in the file /staged/run.json belongs to another place".to_owned(),
        ),
        calls: Some(vec![Call::RunState(r(0))]),
    }
}

/// The rows of case 32: the second read of the run state fails.
pub fn rows_32() -> Vec<ShowRow> {
    let run = r(0);
    let c = context(&run, YAML);
    let one = step(&run, &fetch(), StepStatus::Success, &[att(1, true)]);
    let what = "cannot read the file /staged/run.json: staged";
    vec![
        ShowRow {
            label: "32 (a): the four reads are healthy",
            script: there()
                .context(Ok(Some(c.clone())))
                .copy(Ok(YAML.to_vec()))
                .steps(Ok(vec![one]))
                .state(Err(second_read())),
            want: Want::Unread(what.to_owned()),
            calls: None,
        },
        ShowRow {
            label: "32 (b): no workflow copy",
            script: there()
                .context(Ok(Some(c)))
                .copy(Err(ReadStateError::CopyMissing {
                    path: "/staged/workflow.yaml".to_owned(),
                }))
                .state(Err(second_read())),
            want: Want::Unread(what.to_owned()),
            calls: None,
        },
    ]
}

/// `run_show` of `r(0)` by `ALICE` over the store of the row, with what the row expects.
#[track_caller]
fn run_show_row(row: ShowRow) {
    let run = r(0);
    let label = row.label;
    let script = Rc::new(row.script);
    let told = ask(&value(&script), &ALICE, show(&run));
    match &row.want {
        Want::Gone => {
            told.refused(label, ErrorCode::NotFound, &no_run(&run))
                .silent(label);
        }
        Want::Unread(what) => {
            told.refused(label, ErrorCode::Internal, &unread(&run))
                .wrote(label, &[error_record(format!("{}{what}", failed(&run)))]);
        }
    }
    if let Some(calls) = row.calls {
        assert_eq!(script.calls(), calls, "{label}: the calls");
    }
    script.spent(label);
}

#[test]
fn case_28_a_run_that_is_removed_while_it_is_read() {
    for row in rows_28() {
        run_show_row(row);
    }
}

#[test]
fn case_29_a_run_that_is_there_and_cannot_be_read() {
    let run = r(0);
    assert_eq!(
        unread(&run),
        "the run 2026-12-10T03-00-00Z_0000 of the workflow portal-export of the space team could not be read"
    );
    for row in rows_29() {
        run_show_row(row);
    }
}

/// What the record of a row of case 30 holds.
enum Holds {
    Text(String),
    End(String),
}

/// `run_show` of a damaged run over the files: `internal` with M2, and one `error` record
/// that starts as W6 starts and holds what the row names.
#[track_caller]
fn unread_over_files(scene: &Scene, label: &str, run: &RunRef, holds: Holds) {
    let told = ask(&scene.value(), &ALICE, show(run));
    told.refused(label, ErrorCode::Internal, &unread(run));
    let [(level, text)] = told.records.as_slice() else {
        panic!("{label}: the records: {:?}", told.records);
    };
    assert_eq!(*level, log::Level::Error, "{label}: {text}");
    assert!(
        text.starts_with(&failed(run)),
        "{label}: the record does not start as W6: {text}"
    );
    let held = match &holds {
        Holds::Text(part) => text.contains(part.as_str()),
        Holds::End(end) => text.ends_with(end.as_str()),
    };
    assert!(
        held,
        "{label}: the record holds not what the row names: {text}"
    );
}

#[test]
fn case_30_the_same_over_files() {
    let scene = Scene::new();

    let run = r(2);
    scene.made(&run, RunStatus::Success);
    let context_file = scene.context_file(&run);
    damage(&context_file);
    unread_over_files(
        &scene,
        "a damaged run context",
        &run,
        Holds::Text(context_file.clone()),
    );
    remove(&context_file);
    unread_over_files(
        &scene,
        "no run context",
        &run,
        Holds::End("the run has a run state and no run context".to_owned()),
    );

    let run = r(3);
    scene.made(&run, RunStatus::Success);
    let copy = scene.copy(&run);
    write(&copy, b"other bytes\n");
    unread_over_files(
        &scene,
        "a copy with other bytes",
        &run,
        Holds::Text(copy.clone()),
    );
    remove(&copy);
    unread_over_files(
        &scene,
        "no workflow copy",
        &run,
        Holds::End(format!("the workflow copy {copy} is missing")),
    );

    let run = r(4);
    scene.made_with(&run, RunStatus::Success, b"steps: [", Vec::new());
    unread_over_files(
        &scene,
        "a copy that is no workflow",
        &run,
        Holds::Text("the workflow copy cannot be read as a workflow: ".to_owned()),
    );

    let run = r(5);
    scene.made_with(
        &run,
        RunStatus::Running,
        YAML,
        vec![step(&run, &fetch(), StepStatus::Running, &[att(1, false)])],
    );
    let state_file = scene.state_json(&run, &fetch());
    damage(&state_file);
    unread_over_files(
        &scene,
        "a damaged step state",
        &run,
        Holds::Text(state_file),
    );

    let run = r(6);
    scene.made(&run, RunStatus::Success);
    let run_file = scene.run_json(&run);
    damage(&run_file);
    unread_over_files(&scene, "a damaged run state", &run, Holds::Text(run_file));
}

#[test]
fn case_31_the_first_read_fails() {
    run_show_row(row_31());
}

#[test]
fn case_32_the_second_read_fails() {
    for row in rows_32() {
        run_show_row(row);
    }
}

#[test]
fn case_33_a_run_that_is_not_finished_and_a_view_without_any_step_state() {
    let scene = Scene::new();
    let run = r(4);
    scene.made(&run, RunStatus::Running);
    let want = RunDetail::new(
        &state(&run, RunStatus::Running),
        &context(&run, YAML),
        &parsed(YAML),
        Vec::new(),
    );
    let told = ask(&scene.value(), &BOB, show(&run));
    told.is("run_show of r(4)", &want)
        .silent("run_show of r(4)");
    let detail = told.success("run_show of r(4)");
    let keys: Vec<_> = detail.steps.iter().map(|view| view.step.clone()).collect();
    assert_eq!(keys, vec![fetch(), transform(), load()]);
    for view in &detail.steps {
        assert_eq!(view.status, StepStatus::Waiting, "{}", view.step);
        assert_eq!(view.attempts, Vec::new(), "{}", view.step);
    }
    assert_eq!(detail.run.status, RunStatus::Running);
    assert_eq!(detail.run.ended_at, None);
}
