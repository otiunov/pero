//! The unit cases of the rerun (task 207): what the acceptance tests cannot reach from
//! outside. Each test names its case of `tasks/207-engine-rerun-reuse/test-cases.md`, U1 to
//! U13. The last two tests are the case that design review 2 of that task asks of the
//! second of 204 and 207 to land (its finding F10): the links of the reused steps in a
//! take-up that starts with a cancel request.
//!
//! The base of a rerun is `B`: a finished run of `demo/w` that was created 60 s before T0
//! with the entropy 7. The clock of the bench shows T0, so a rerun with the entropy 7 is
//! the run `rid()`.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::rc::Rc;

use pero_contracts::api::{RunListResponse, RunRef};
use pero_contracts::state::{
    AcceptedThrough, Actor, FailureReason, RunContext, RunRequest, RunRequestKind, RunState,
    RunStatus, StateFile, StepState, StepStatus, Trigger,
};
use pero_contracts::workflow::{ParamName, ParamType, ParamValue, ParamValueError, Workflow};
use pero_contracts::{ContentHash, Duration, RunId, StepId};
use pero_state::{
    CreateRunError, FileStore, ForeignEntries, HistoryStore, ListRunsError, NewRun, NewVersion,
    ReadStateError, ReadWorkflowError, RunPage, RunQuery, RunStore, StorageError, WorkflowStore,
};

use super::broken::{RECORDER, record_the_log};
use super::support::{Bench, HEAD, at, context_of, demo, key, names, rid, run_of, t0, w};
use crate::attempt::{check_reused_output, link_reused_output};
use crate::rerun::{plan_reuse, rerun_params};
use crate::{
    Adoption, CheckRequest, CheckVerdict, RUN_ID_TRIES, Rerun, RerunError, ResultChecker, RunError,
    StepStartError, error_line,
};

/// Three steps in a row.
const CHAIN: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c, needs: [b]}\n";

/// Two steps side by side.
const SIDE: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: c, run: echo c}\n";

// ---------------------------------------------------------------------- the base

fn base_id() -> RunId {
    RunId::new(t0().checked_sub(Duration::from_secs(60)).unwrap(), 7)
}

/// The address of `B`.
fn base() -> RunRef {
    run_of(base_id().as_ref())
}

fn step_id(x: &str) -> StepId {
    key(x).as_step().unwrap().clone()
}

fn alice() -> Actor {
    Actor::User {
        name: "alice".to_owned(),
    }
}

/// `rerun(B, x)` with the entropy 7.
fn rerun_from(x: &str) -> Rerun {
    Rerun::new(base(), step_id(x), alice(), 7)
}

fn workflow(body: &str) -> Workflow {
    pero_workflow::check_bytes(format!("{HEAD}{body}").as_bytes())
        .result
        .unwrap()
}

/// A state of the run with this id that holds nothing but its status.
fn state(run_id: &RunId, x: &str, status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: run_id.clone(),
        step: key(x),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// `x: reused(R)`.
fn reused(run_id: &RunId, x: &str, origin: &RunId) -> StepState {
    StepState {
        reused_from: Some(origin.clone()),
        ..state(run_id, x, StepStatus::Reused)
    }
}

/// `OUT(R, x)`.
fn out(bench: &Bench, run: &RunRef, x: &str) -> String {
    bench.files.step_files(run, &key(x)).output_dir
}

/// Whether nothing stands at the place; the look follows no link.
fn nothing_at(place: &str) -> bool {
    matches!(
        std::fs::symlink_metadata(place),
        Err(error) if error.kind() == ErrorKind::NotFound
    )
}

fn link_text(place: &str) -> String {
    std::fs::read_link(place)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned()
}

/// Lets every task of the runtime that can run do so, several times over. No time passes.
async fn turns() {
    for _ in 0..32 {
        tokio::task::yield_now().await;
    }
}

/// A run of `body` as an earlier daemon left it: created and written through a store value
/// of its own, which is dropped, so the store of the bench does not own the run. Every
/// step of the body keeps the state `waiting` unless `states` names another one; a state
/// whose key is no step of the body is written as well. The run state is written once
/// more, with `status`, unless that is `queued` and the state holds no request; a finished
/// status gets an end one second after the start. `change` may alter the context and the
/// run state of that last write.
async fn seed(
    bench: &Bench,
    run: &RunRef,
    body: &str,
    status: RunStatus,
    states: &[StepState],
    change: impl FnOnce(&mut RunContext, &mut RunState),
) {
    let text = format!("{HEAD}{body}");
    let started_at = run.run_id.start();
    let run_state = RunState {
        format: RunState::FORMAT,
        run_id: run.run_id.clone(),
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        status: RunStatus::Queued,
        started_at,
        ended_at: None,
        requests: Vec::new(),
    };
    let mut context = RunContext {
        started_at,
        workflow_hash: ContentHash::of(text.as_bytes()),
        ..context_of(run)
    };
    let mut last = RunState {
        status,
        ended_at: matches!(
            status,
            RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
        )
        .then(|| started_at.checked_add(Duration::from_secs(1)).unwrap()),
        ..run_state.clone()
    };
    change(&mut context, &mut last);

    let seeding = FileStore::new(format!("{}/data", bench.root)).unwrap();
    let new = NewRun {
        state: run_state,
        context,
        workflow: text.into_bytes(),
        steps: workflow(body)
            .steps
            .iter()
            .map(|step| state(&run.run_id, step.id.as_str(), StepStatus::Waiting))
            .collect(),
    };
    seeding.create_run(&new).await.unwrap();
    for state in states {
        seeding.write_step_state(run, state).await.unwrap();
    }
    if status != RunStatus::Queued || !last.requests.is_empty() {
        seeding.write_run_state(&last).await.unwrap();
    }
}

/// Seeds `B` with the body, the finished status and these states, and gives every step
/// that succeeded there its output folder with the file `made.txt`.
async fn seed_base(bench: &Bench, body: &str, status: RunStatus, states: &[StepState]) {
    seed(bench, &base(), body, status, states, |_, _| {}).await;
    for state in states {
        if state.status == StepStatus::Success {
            let folder = out(bench, &base(), &state.step.to_string());
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(format!("{folder}/made.txt"), state.step.to_string()).unwrap();
        }
    }
}

/// "Base as case 1": `B` of `CHAIN`, `failed`, with `a: success`, `b: failed`, `c: not_run`.
async fn seed_chain(bench: &Bench) {
    let id = base_id();
    seed_base(
        bench,
        CHAIN,
        RunStatus::Failed,
        &[
            state(&id, "a", StepStatus::Success),
            state(&id, "b", StepStatus::Failed),
            state(&id, "c", StepStatus::NotRun),
        ],
    )
    .await;
}

// ---------------------------------------------------------------------- which steps are reused

const STATUSES: [StepStatus; 9] = [
    StepStatus::Waiting,
    StepStatus::Running,
    StepStatus::Success,
    StepStatus::Failed,
    StepStatus::Skipped,
    StepStatus::NotRun,
    StepStatus::WaitingForRetry,
    StepStatus::Lost,
    StepStatus::Reused,
];

/// U1 (RU1 to RU4): every status of a state in the base, with and without `reused_from`,
/// with and without a folder, as the chosen step and as another. A `reused` state without
/// `reused_from` runs again also when a folder stands at the place of the step in the base:
/// the look of this test answers for every run.
#[test]
fn u1_the_table_of_plan_reuse() {
    let workflow = workflow(SIDE);
    let earlier: RunId = "2026-12-20T03-00-00Z_0009".parse().unwrap();
    let mut rows = 0;
    for status in STATUSES {
        for from in [None, Some(earlier.clone())] {
            for folder in [false, true] {
                for chosen in [false, true] {
                    let mut in_base = state(&base_id(), "a", status);
                    in_base.reused_from.clone_from(&from);
                    let from_step = step_id(if chosen { "a" } else { "c" });

                    let planned = plan_reuse(&workflow, &from_step, &[in_base], |_, _| folder);

                    let expected = match (status, &from) {
                        _ if chosen || !folder => None,
                        (StepStatus::Success, _) => Some(base_id()),
                        (StepStatus::Reused, Some(origin)) => Some(origin.clone()),
                        _ => None,
                    };
                    // `c` has no state in the base, so it runs again in every row.
                    assert_eq!(
                        planned,
                        [expected, None],
                        "{status}, reused_from {from:?}, folder {folder}, chosen {chosen}"
                    );
                    rows += 1;
                }
            }
        }
    }
    assert_eq!(rows, 72);

    // A base without a state of either step.
    assert_eq!(
        plan_reuse(&workflow, &step_id("c"), &[], |_, _| true),
        [None, None]
    );
}

/// U2 (RU3): a step that stands in the file before a step it needs is reached by the
/// closure, through two steps, against the order of the file; a step beside them is not.
#[test]
fn u2_the_closure_reaches_a_step_that_stands_before_the_step_it_needs() {
    let workflow = workflow(
        "steps:\n  - {id: d, run: echo d, needs: [b]}\n  - {id: b, run: echo b, needs: [c]}\n  - {id: c, run: echo c}\n  - {id: e, run: echo e}\n",
    );
    let id = base_id();
    let states: Vec<StepState> = ["d", "b", "c", "e"]
        .iter()
        .map(|x| state(&id, x, StepStatus::Success))
        .collect();

    let planned = plan_reuse(&workflow, &step_id("c"), &states, |_, _| true);
    assert_eq!(planned, [None, None, None, Some(id.clone())]);

    // From the step at the end of the chain only that step runs again.
    let planned = plan_reuse(&workflow, &step_id("d"), &states, |_, _| true);
    assert_eq!(
        planned,
        [None, Some(id.clone()), Some(id.clone()), Some(id)]
    );
}

/// U3 (RU5, RU6): a look is asked for only for a state that is `success` or `reused` with
/// a `reused_from`, with the run that would be the origin, never for the chosen step, and
/// never for a state whose key is no step of the workflow.
#[test]
fn u3_plan_reuse_looks_only_where_a_result_may_be() {
    let workflow = workflow(
        "steps:\n  - {id: p, run: echo p}\n  - {id: q, run: echo q}\n  - {id: r, run: echo r}\n  - {id: s, run: echo s}\n  - {id: t, run: echo t}\n  - {id: u, run: echo u}\n",
    );
    let id = base_id();
    let earlier: RunId = "2026-12-20T03-00-00Z_0009".parse().unwrap();
    let mut states = vec![
        state(&id, "p", StepStatus::Success),
        reused(&id, "q", &earlier),
        state(&id, "r", StepStatus::Reused),
        // The chosen step, with a result.
        state(&id, "t", StepStatus::Success),
        state(&id, "zz", StepStatus::Success),
        reused(&id, "yy", &earlier),
        state(&id, "always.0", StepStatus::Success),
    ];
    for status in STATUSES {
        if !matches!(status, StepStatus::Success | StepStatus::Reused) {
            states.push(state(&id, "s", status));
            let looks = RefCell::new(Vec::new());
            let planned = plan_reuse(&workflow, &step_id("t"), &states, |run, step| {
                looks.borrow_mut().push((run.clone(), step.clone()));
                true
            });
            states.pop();

            assert_eq!(
                looks.into_inner(),
                [(id.clone(), step_id("p")), (earlier.clone(), step_id("q"))],
                "{status}"
            );
            assert_eq!(
                planned,
                [
                    Some(id.clone()),
                    Some(earlier.clone()),
                    None,
                    None,
                    None,
                    None
                ],
                "{status}"
            );
        }
    }
}

// ---------------------------------------------------------------------- the parameters

const SIX: &str = "params:\n  alpha: {type: choice, choices: [x, y], default: x}\n  beta: {type: choice, choices: [x, y], default: x}\n  kept: {type: number, default: 5}\n  list: {type: string, default: d}\n  plain: {type: string, default: p}\n  same: {type: string, default: s}\nsteps:\n  - {id: a, run: echo a}\n";

fn json_map(json: &str) -> BTreeMap<String, serde_json::Value> {
    serde_json::from_str(json).unwrap()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// U4 (NR4): a value of the base that is no scalar is not carried; a value that the caller
/// of the base did not give is not carried; a carried value stays overridden also when it
/// equals the current default; a name that the current version does not declare is
/// dropped; and of two refused values the first name in the order of the names is answered.
#[test]
fn u4_the_parameters_of_a_rerun() {
    let workflow = workflow(SIX);
    let mut context = context_of(&base());
    context.params =
        json_map(r#"{"alpha":"y","gone":true,"kept":7,"list":["a"],"plain":"other","same":"s"}"#);
    // `beta` is named as given and has no value; `alpha` and `plain` were not given.
    context.overridden = set(&["beta", "gone", "kept", "list", "same"]);

    let (params, overridden) = rerun_params(&workflow, &context).unwrap();
    assert_eq!(
        params,
        json_map(r#"{"alpha":"x","beta":"x","kept":7,"list":"d","plain":"p","same":"s"}"#)
    );
    assert_eq!(overridden, set(&["kept", "same"]));

    // The other values that are no scalar.
    for json in [r#"{"list":null}"#, r#"{"list":{"a":1}}"#] {
        context.params = json_map(json);
        context.overridden = set(&["list"]);
        let (params, overridden) = rerun_params(&workflow, &context).unwrap();
        assert_eq!(params["list"], serde_json::json!("d"), "{json}");
        assert!(overridden.is_empty(), "{json}");
    }

    // Two refused values: the first name decides.
    context.params = json_map(r#"{"alpha":"z","beta":"w","kept":"seven"}"#);
    context.overridden = set(&["alpha", "beta", "kept"]);
    let (name, source) = rerun_params(&workflow, &context).unwrap_err();
    assert_eq!(name, ParamName::new("alpha").unwrap());
    assert!(
        matches!(&source, ParamValueError::NotAChoice { value, .. } if value == "z"),
        "{source:?}"
    );

    // A value that would be refused and that the caller did not give refuses nothing.
    context.overridden = set(&["beta", "kept"]);
    let (name, _) = rerun_params(&workflow, &context).unwrap_err();
    assert_eq!(name, ParamName::new("beta").unwrap());
    context.overridden = set(&["kept"]);
    let (name, source) = rerun_params(&workflow, &context).unwrap_err();
    assert_eq!(name, ParamName::new("kept").unwrap());
    assert!(
        matches!(
            &source,
            ParamValueError::WrongType {
                expected: ParamType::Number,
                value: ParamValue::String(_)
            }
        ),
        "{source:?}"
    );
}

// ---------------------------------------------------------------------- the texts

/// U5 (section 4): the text of every variant of `RerunError`, those of the messages M1,
/// M2, M6, M8, M9 and M12 of 159 among them, and the size of the value.
#[test]
fn u5_the_texts_of_the_rerun_errors() {
    let id = base_id();
    let file_error = pero_workflow::check_bytes(b"format: 1\nname: w\nsteps: []\n")
        .result
        .unwrap_err();
    let read = || {
        Box::new(ReadStateError::Storage(StorageError::Read {
            path: "/gone".to_owned(),
            source: std::io::Error::other("refused"),
        }))
    };
    let rows = [
        (
            RerunError::UnknownSpace { space: demo() },
            "the space demo is not known".to_owned(),
        ),
        (
            RerunError::NoWorkflow {
                space: demo(),
                workflow: w(),
            },
            "the workflow w has no accepted version in the space demo".to_owned(),
        ),
        (
            RerunError::ReadWorkflow {
                space: demo(),
                workflow: w(),
                source: Box::new(ReadWorkflowError::CopyMissing {
                    path: "/gone".to_owned(),
                }),
            },
            "cannot read the accepted workflow w of the space demo".to_owned(),
        ),
        (
            RerunError::Workflow {
                space: demo(),
                workflow: w(),
                version: 3,
                source: Box::new(file_error),
            },
            "the accepted copy of the workflow w of the space demo, version 3, is not valid"
                .to_owned(),
        ),
        (
            RerunError::NoRun { run: base() },
            format!("the workflow w of the space demo has no run {id}"),
        ),
        (
            RerunError::ReadBase {
                run: base(),
                source: read(),
            },
            format!("cannot read the documents of the run {id}"),
        ),
        (
            RerunError::NoStep {
                workflow: w(),
                step: step_id("x"),
            },
            "the workflow w has no step x".to_owned(),
        ),
        (
            RerunError::NotFinished {
                run: base(),
                status: RunStatus::Running,
            },
            format!(
                "the run {id} of the workflow w is not finished and cannot be the base of a rerun"
            ),
        ),
        (
            RerunError::NoContext { run: base() },
            format!("the run {id} has no run context"),
        ),
        (
            RerunError::LastAttempt { run: base() },
            format!(
                "the run {id} of the workflow w has the largest run attempt and cannot be the base of a rerun"
            ),
        ),
        (
            RerunError::StepAlive {
                run: base(),
                step: step_id("b"),
            },
            format!("the step b of the run {id} still runs and cannot be started by a rerun"),
        ),
        (
            RerunError::Param {
                run: base(),
                name: ParamName::new("region").unwrap(),
                source: Box::new(ParamValueError::NotAChoice {
                    value: "us".to_owned(),
                    choices: vec!["eu".to_owned()],
                }),
            },
            format!(
                "the value that the run {id} has for the parameter region is refused by the current version of the workflow w"
            ),
        ),
        (
            RerunError::Create {
                space: demo(),
                workflow: w(),
                source: Box::new(CreateRunError::ContextMismatch { run: rid() }),
            },
            "cannot create a run of the workflow w of the space demo".to_owned(),
        ),
        (
            RerunError::IdsTaken {
                space: demo(),
                workflow: w(),
                tried: 16,
            },
            "no free run id for the workflow w of the space demo after 16 tries".to_owned(),
        ),
    ];
    for (error, text) in rows {
        assert_eq!(error.to_string(), text);
    }

    assert!(
        size_of::<RerunError>() <= 128,
        "{}",
        size_of::<RerunError>()
    );
}

/// U11 (LK3, section 4): `error_line` of `ReusedOutput` and the text of `ReusedLink` begin
/// with the same words and name the step, the run and the path; the second ends with
/// `: the link there names ` and the text it was given. A control character of that text
/// does not break the line.
#[test]
fn u11_the_two_texts_of_a_reused_output_begin_alike() {
    let id = base_id();
    let head =
        format!("the output of the step a, reused from the run {id}, cannot be reached at /x/out");
    let output = StepStartError::ReusedOutput {
        step: step_id("a"),
        run: id.clone(),
        path: "/x/out".to_owned(),
        source: std::io::Error::other("no such place"),
    };
    assert_eq!(output.to_string(), head);
    assert_eq!(error_line(&output), format!("{head}: no such place"));

    let link = StepStartError::ReusedLink {
        step: step_id("a"),
        run: id.clone(),
        path: "/x/out".to_owned(),
        found: "/elsewhere/out".to_owned(),
    };
    let text = format!("{head}: the link there names /elsewhere/out");
    assert_eq!(link.to_string(), text);
    assert_eq!(error_line(&link), text);

    let planted = StepStartError::ReusedLink {
        step: step_id("a"),
        run: id,
        path: "/x/out".to_owned(),
        found: "/else\nwhere".to_owned(),
    };
    assert_eq!(
        error_line(&planted),
        format!("{head}: the link there names /else\u{fffd}where")
    );
}

// ---------------------------------------------------------------------- the link and its check

/// U6 (LK1, LK2): the link helper makes a link, also to nothing; a link that is there
/// keeps its text; a folder and a file that are there stay; a missing parent is an error
/// for the log of the caller, and nothing is made.
#[test]
fn u6_the_link_of_a_reused_step() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let root = root.to_str().unwrap();
    let origin = format!("{root}/origin");
    std::fs::create_dir(&origin).unwrap();

    let place = format!("{root}/place");
    link_reused_output(&origin, &place).unwrap();
    assert_eq!(link_text(&place), origin);

    let to_nothing = format!("{root}/to-nothing");
    link_reused_output(&format!("{root}/nothing"), &to_nothing).unwrap();
    assert_eq!(link_text(&to_nothing), format!("{root}/nothing"));

    // A link that is there keeps its text.
    link_reused_output(&format!("{root}/other"), &place).unwrap();
    assert_eq!(link_text(&place), origin);

    let made = format!("{root}/made");
    std::fs::create_dir(&made).unwrap();
    std::fs::write(format!("{made}/kept.txt"), "kept").unwrap();
    link_reused_output(&origin, &made).unwrap();
    assert!(std::fs::symlink_metadata(&made).unwrap().is_dir());
    assert_eq!(
        std::fs::read_to_string(format!("{made}/kept.txt")).unwrap(),
        "kept"
    );

    let file = format!("{root}/file");
    std::fs::write(&file, "a file").unwrap();
    link_reused_output(&origin, &file).unwrap();
    assert!(std::fs::symlink_metadata(&file).unwrap().is_file());

    let error = link_reused_output(&origin, &format!("{root}/no/place")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(nothing_at(&format!("{root}/no")));
}

/// U6 (LK3): the check over a temporary folder. The right link to a folder passes; nothing
/// at the place, a folder, a file, the right link to nothing and the right link to a file
/// are `ReusedOutput`; a link with another text is `ReusedLink` with that text, also when
/// that link leads to a folder, and also when the text names the same folder in other
/// words.
#[test]
fn u6_the_check_of_a_reused_output() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let root = root.to_str().unwrap();
    let (step, run) = (step_id("a"), base_id());
    let origin = format!("{root}/origin");
    std::fs::create_dir(&origin).unwrap();
    let other = format!("{root}/other");
    std::fs::create_dir(&other).unwrap();
    let file = format!("{root}/file");
    std::fs::write(&file, "a file").unwrap();
    let link = |target: &str, name: &str| {
        let place = format!("{root}/{name}");
        std::os::unix::fs::symlink(target, &place).unwrap();
        place
    };

    let right = link(&origin, "right");
    check_reused_output(&step, &run, &origin, &right).unwrap();

    let gone = format!("{root}/gone");
    let unreached = [
        // Nothing at the place, a folder and a file: no link can be read.
        (format!("{root}/nothing"), origin.clone()),
        (other.clone(), origin.clone()),
        (file.clone(), origin.clone()),
        // The right link, to nothing and to a file: no folder opens.
        (link(&gone, "to-gone"), gone.clone()),
        (link(&file, "to-file"), file.clone()),
    ];
    for (place, expected) in unreached {
        let error = check_reused_output(&step, &run, &expected, &place).unwrap_err();
        assert!(
            matches!(
                &error,
                StepStartError::ReusedOutput { step: named, run: from, path, .. }
                    if *named == step && *from == run && *path == place
            ),
            "{place}: {error:?}"
        );
    }

    let another = [
        link(&other, "to-other"),
        link(&gone, "another-to-gone"),
        link(&format!("{origin}/"), "with-slash"),
        link(&format!("{root}/other/../origin"), "around"),
        link("origin", "relative"),
    ];
    for place in another {
        let text = link_text(&place);
        let error = check_reused_output(&step, &run, &origin, &place).unwrap_err();
        assert!(
            matches!(
                &error,
                StepStartError::ReusedLink { step: named, run: from, path, found }
                    if *named == step && *from == run && *path == place && *found == text
            ),
            "{place}: {error:?}"
        );
    }
}

/// U6 (LK2): a link that cannot be made, here for a missing parent, is only logged: one
/// line at `warn`, and the run goes on to its end.
#[tokio::test(flavor = "local")]
async fn u6_a_link_that_cannot_be_made_is_only_logged() {
    record_the_log();
    let bench = Bench::new(SIDE).await;
    let id = base_id();
    seed_base(
        &bench,
        SIDE,
        RunStatus::Failed,
        &[
            state(&id, "a", StepStatus::Success),
            state(&id, "c", StepStatus::Failed),
        ],
    )
    .await;
    bench.launcher.at_once("c");
    let engine = bench.engine();
    let new = RunId::new(t0(), 2071);
    let run_ref = run_of(new.as_ref());

    let run = engine
        .rerun(Rerun::new(base(), step_id("c"), alice(), 2071))
        .await
        .unwrap();
    assert_eq!(run.run_ref(), run_ref);
    // The run task has done nothing yet: the folder of the reused step goes away.
    let step_files = bench.files.step_files(&run_ref, &key("a"));
    std::fs::remove_dir_all(&step_files.dir).unwrap();

    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert!(nothing_at(&step_files.dir));
    assert_eq!(bench.launcher.launched(), ["c"]);
    let warnings: Vec<String> = RECORDER
        .lines_of(new.as_ref())
        .into_iter()
        .filter(|(level, _)| *level == log::Level::Warn)
        .map(|(_, line)| line)
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].starts_with(&format!(
            "run {new} of the workflow w in the space demo, step a: cannot make the link to the output that is reused from the run {id}: "
        )),
        "{warnings:?}"
    );
}

/// U10 (LK1): a run task whose write of `running` is refused makes no link.
#[tokio::test(flavor = "local")]
async fn u10_a_refused_write_of_running_makes_no_link() {
    let bench = Bench::new(CHAIN).await;
    seed_chain(&bench).await;
    bench.store.refuse("run running");
    let engine = bench.engine();

    let run = engine.rerun(rerun_from("b")).await.unwrap();

    assert!(matches!(
        run.end().await,
        Err(RunError::WriteRunState { .. })
    ));
    assert_eq!(bench.events.names(), names(&["create", "run running"]));
    assert_eq!(bench.step("a").await.status, StepStatus::Reused);
    assert!(nothing_at(&out(&bench, &rid(), "a")));
}

/// U9 (LK3): a step with retries whose reused input cannot be opened. Every attempt ends
/// `start_failed` with the words of LK3, the retry rule decides the wait as for every
/// start failure, and neither the provider nor the launcher is called.
#[tokio::test(flavor = "local")]
async fn u9_a_reused_input_that_cannot_be_opened_is_retried_like_every_start_failure() {
    const RETRIED: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a], secrets: [TOKEN], retries: {attempts: 2, delay: 30s}}\n";
    let bench = Bench::new(RETRIED).await;
    let id = base_id();
    seed_base(
        &bench,
        RETRIED,
        RunStatus::Failed,
        &[
            state(&id, "a", StepStatus::Success),
            state(&id, "b", StepStatus::Failed),
        ],
    )
    .await;
    let engine = bench.engine();

    let run = engine.rerun(rerun_from("b")).await.unwrap();
    std::fs::remove_dir_all(out(&bench, &base(), "a")).unwrap();
    bench.events.seen("b waiting_for_retry").await;

    let head = format!(
        "the output of the step a, reused from the run {id}, cannot be reached at {}: ",
        out(&bench, &rid(), "a")
    );
    let waiting = bench.step("b").await;
    assert_eq!(waiting.status, StepStatus::WaitingForRetry);
    assert_eq!(waiting.retry_at, Some(at(30)));
    assert_eq!(waiting.attempts.len(), 1);
    assert_eq!(bench.clock.pending_sleeps(), 1);
    assert_eq!(bench.clock.next_deadline(), Some(at(30)));

    bench.clock.set(at(30));
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    let failed = bench.step("b").await;
    assert_eq!(failed.status, StepStatus::Failed);
    assert_eq!(failed.retry_at, None);
    assert_eq!(failed.attempts.len(), 2);
    for (attempt, started) in failed.attempts.iter().zip([t0(), at(30)]) {
        assert_eq!(attempt.reason, Some(FailureReason::StartFailed));
        assert_eq!(attempt.started_at, started);
        assert_eq!(attempt.ended_at, Some(started));
        assert_eq!(attempt.process, None);
        let detail = attempt.detail.as_deref().unwrap();
        assert!(detail.starts_with(&head), "{detail}");
    }
    assert_eq!(failed.invocation, None);
    // The link was made, and it names a folder that is gone.
    assert_eq!(
        link_text(&out(&bench, &rid(), "a")),
        out(&bench, &base(), "a")
    );
    assert!(bench.launcher.launched().is_empty());
    assert_eq!(
        bench.events.names(),
        names(&[
            "create",
            "run running",
            "b waiting_for_retry",
            "b failed",
            "run failed",
        ])
    );
}

// ---------------------------------------------------------------------- the call

/// U12 (RR2): the four reads of RR1 are asked for once each and in their order, none
/// after a refusal, and `workflow_copy` never. The accepted workflow is read before the
/// run state of the base: a call with no accepted version and no run answers `NoWorkflow`.
#[tokio::test(flavor = "local")]
async fn u12_the_reads_of_a_rerun_and_their_order() {
    // Nothing accepted and no run.
    let bare = Bench::bare();
    let answer = bare.engine().rerun(rerun_from("b")).await;
    assert!(
        matches!(
            &answer,
            Err(RerunError::NoWorkflow { space, workflow }) if *space == demo() && *workflow == w()
        ),
        "{answer:?}"
    );
    assert_eq!(*bare.store.calls.borrow(), ["accepted_workflow"]);

    // An accepted version and no run, with a step that the version does not have.
    let bench = Bench::new(CHAIN).await;
    let engine = bench.engine();
    let answer = engine.rerun(rerun_from("x")).await;
    assert!(
        matches!(&answer, Err(RerunError::NoRun { run }) if *run == base()),
        "{answer:?}"
    );
    assert_eq!(
        *bench.store.calls.borrow(),
        ["accepted_workflow", "run_state"]
    );

    let calls_of = |bench: &Bench| std::mem::take(&mut *bench.store.calls.borrow_mut());
    calls_of(&bench);
    seed_chain(&bench).await;

    let answer = engine.rerun(rerun_from("x")).await;
    assert!(
        matches!(
            &answer,
            Err(RerunError::NoStep { workflow, step }) if *workflow == w() && *step == step_id("x")
        ),
        "{answer:?}"
    );
    assert_eq!(calls_of(&bench), ["accepted_workflow", "run_state"]);

    bench.store.fail("step_states");
    let answer = engine.rerun(rerun_from("b")).await;
    assert!(
        matches!(&answer, Err(RerunError::ReadBase { run, .. }) if *run == base()),
        "{answer:?}"
    );
    let four = [
        "accepted_workflow",
        "run_state",
        "run_context",
        "step_states",
    ];
    assert_eq!(calls_of(&bench), four);
    assert!(bench.events.names().is_empty());

    // A call that creates the run: the same four, and nothing else until it answers.
    let run = engine.rerun(rerun_from("b")).await.unwrap();
    assert_eq!(calls_of(&bench), four);
    assert_eq!(bench.events.names(), names(&["create"]));
    bench.launcher.auto(&[]);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    // The run task reads nothing of a run either.
    assert!(calls_of(&bench).is_empty());
}

/// U12 (RR2), the refusals between the reads: a base that is not finished is refused
/// after two reads, and a base without a context or with the largest run attempt after
/// three.
#[tokio::test(flavor = "local")]
async fn u12_no_read_follows_a_refusal() {
    let bench = Bench::new(CHAIN).await;
    let engine = bench.engine();
    let three = ["accepted_workflow", "run_state", "run_context"];

    let running = run_of(RunId::new(at(1), 1).as_ref());
    seed(&bench, &running, CHAIN, RunStatus::Running, &[], |_, _| {}).await;
    let answer = engine
        .rerun(Rerun::new(running.clone(), step_id("b"), alice(), 7))
        .await;
    assert!(
        matches!(
            &answer,
            Err(RerunError::NotFinished { run, status: RunStatus::Running }) if *run == running
        ),
        "{answer:?}"
    );
    assert_eq!(
        *bench.store.calls.borrow(),
        ["accepted_workflow", "run_state"]
    );
    bench.store.calls.borrow_mut().clear();

    let last = run_of(RunId::new(at(2), 2).as_ref());
    seed(
        &bench,
        &last,
        CHAIN,
        RunStatus::Failed,
        &[],
        |context, _| {
            context.run_attempt = u32::MAX;
        },
    )
    .await;
    let answer = engine
        .rerun(Rerun::new(last.clone(), step_id("b"), alice(), 7))
        .await;
    assert!(
        matches!(&answer, Err(RerunError::LastAttempt { run }) if *run == last),
        "{answer:?}"
    );
    assert_eq!(*bench.store.calls.borrow(), three);
    bench.store.calls.borrow_mut().clear();

    seed_chain(&bench).await;
    std::fs::remove_file(bench.files.run_files(&base()).context_file).unwrap();
    let answer = engine.rerun(rerun_from("b")).await;
    assert!(
        matches!(&answer, Err(RerunError::NoContext { run }) if *run == base()),
        "{answer:?}"
    );
    assert_eq!(*bench.store.calls.borrow(), three);
    assert!(bench.events.names().is_empty());
}

/// U7 (RR4): every try has the time of its own moment and the entropy plus the number of
/// tries; after `RUN_ID_TRIES` answers `IdTaken` the call answers `IdsTaken`, and a call
/// whose second try is free creates the run of that try.
#[tokio::test(flavor = "local")]
async fn u7_the_tries_of_a_run_id() {
    let bench = Bench::new(CHAIN).await;
    seed_chain(&bench).await;
    let engine = bench.engine();
    bench.store.take_ids(RUN_ID_TRIES);

    let answer = engine.rerun(rerun_from("b")).await;

    assert!(
        matches!(
            &answer,
            Err(RerunError::IdsTaken { space, workflow, tried: 16 })
                if *space == demo() && *workflow == w()
        ),
        "{answer:?}"
    );
    assert_eq!(bench.events.names(), vec!["create".to_owned(); 16]);
    {
        let created = bench.store.created.borrow();
        assert_eq!(created.len(), 16);
        // The stand-in moves the clock by two seconds at every answer.
        for (new, tried) in created.iter().zip(0u32..) {
            let moment = at(u64::from(tried) * 2);
            let run_id = RunId::new(moment, 7 + tried);
            assert_eq!(new.state.run_id, run_id, "try {tried}");
            assert_eq!(new.state.started_at, moment);
            assert_eq!(new.context.run_id, run_id);
            assert_eq!(new.context.started_at, moment);
            assert!(new.steps.iter().all(|state| state.run_id == run_id));
            assert_eq!(new.steps[0].reused_from, Some(base_id()));
        }
    }
    assert!(bench.files_active().await.is_empty());
    assert!(!engine.held.holds(&rid()));

    // The clock shows T0 + 32 s now. One id is taken, and the next try is free.
    bench.store.take_ids(1);
    bench.launcher.auto(&[]);
    let run = engine.rerun(rerun_from("b")).await.unwrap();
    let expected = RunId::new(at(34), 8);
    assert_eq!(run.run_ref().run_id, expected);
    assert_eq!(run.summary().started_at, at(34));
    let new = run.run_ref();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.context(&new).await.started_at, at(34));
    assert_eq!(
        link_text(&out(&bench, &new, "a")),
        out(&bench, &base(), "a")
    );
}

/// U8 (NR5, RR1): the variables of the space at the call, the source root, the version and
/// the hash of the accepted record are in the context, and nothing of them comes from the
/// base.
#[tokio::test(flavor = "local")]
async fn u8_the_context_is_that_of_the_moment_of_the_rerun() {
    let bench = Bench::with_space("demo", "[vars]\nTEAM = \"blue-207\"\n");
    bench.accept(CHAIN).await;
    seed_chain(&bench).await;
    // Version 2, with a source root.
    let source_root = format!("{}/clone", bench.root);
    std::fs::create_dir_all(&source_root).unwrap();
    let text = format!("{HEAD}{SIDE}");
    let new = NewVersion {
        space: demo(),
        workflow: w(),
        yaml: text.clone(),
        accepted_at: t0(),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: Some(source_root.clone()),
        source_file: None,
    };
    bench.files.accept_workflow(&new, None).await.unwrap();
    let engine = bench.engine();

    let run = engine.rerun(rerun_from("c")).await.unwrap();

    let context = bench.context(&rid()).await;
    let in_base = bench.context(&base()).await;
    assert!(in_base.vars.is_empty());
    assert_eq!(
        context.vars,
        BTreeMap::from([("TEAM".to_owned(), "blue-207".to_owned())])
    );
    assert_eq!(context.source_root, Some(source_root));
    assert_eq!(context.workflow_version, 2);
    assert_eq!(context.workflow_hash, ContentHash::of(text.as_bytes()));
    assert_eq!(context.interval, in_base.interval);
    assert_eq!(context.run_attempt, 2);
    assert_eq!(context.started_by, alice());
    assert_eq!(
        context.trigger,
        Trigger::Rerun {
            based_on: base_id(),
            from_step: step_id("c"),
        }
    );
    let copy = bench.files.workflow_copy(&context).await.unwrap();
    assert_eq!(copy, text.into_bytes());
    assert_eq!(bench.step("a").await.reused_from, Some(base_id()));
    bench.launcher.auto(&[]);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
}

/// U8 (RR1): an accepted copy that does not pass the check is `Workflow`, with the version
/// of the record, and nothing of the base is read.
#[tokio::test(flavor = "local")]
async fn u8_an_accepted_copy_that_is_not_valid() {
    let bench = Bench::new(CHAIN).await;
    seed_chain(&bench).await;
    bench.accept("steps: []\n").await;

    let answer = bench.engine().rerun(rerun_from("b")).await;

    let Err(RerunError::Workflow {
        space,
        workflow,
        version,
        source,
    }) = answer
    else {
        panic!("{answer:?}");
    };
    assert_eq!((space, workflow, version), (demo(), w(), 2));
    assert_eq!(
        source.to_string(),
        "fault 1 of 1: the workflow has no steps"
    );
    assert_eq!(*bench.store.calls.borrow(), ["accepted_workflow"]);
    assert!(bench.events.names().is_empty());
}

// ---------------------------------------------------------------------- the engine of the daemon

/// A history that is not the default one.
struct EmptyHistory;

impl HistoryStore for EmptyHistory {
    async fn list_runs(&self, _query: &RunQuery) -> Result<RunPage, ListRunsError> {
        Ok(RunPage {
            answer: RunListResponse {
                runs: Vec::new(),
                next: None,
            },
            cut: false,
            unlisted: Vec::new(),
            foreign: ForeignEntries::default(),
        })
    }
}

/// A checker that passes every check and keeps its requests.
#[derive(Default)]
struct Recording {
    requests: RefCell<Vec<CheckRequest>>,
}

impl ResultChecker for Recording {
    type Error = std::convert::Infallible;

    async fn check(&self, request: &CheckRequest) -> Result<CheckVerdict, Self::Error> {
        self.requests.borrow_mut().push(request.clone());
        Ok(CheckVerdict::Passed)
    }
}

/// Two steps side by side, each with a `check`.
const CHECKED: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}\n  - {id: b, run: echo b, check: {file: result.json, schema: schema.json}}\n";

async fn seed_checked(bench: &Bench) {
    let id = base_id();
    seed_base(
        bench,
        CHECKED,
        RunStatus::Failed,
        &[
            state(&id, "a", StepStatus::Success),
            state(&id, "b", StepStatus::Failed),
        ],
    )
    .await;
}

/// U13 (section 4, RC1, RC3): `rerun` on an engine on which `with_gate`, `with_history`
/// and `with_checker` were all called, each with a type that is not the default. It
/// answers `Ok`, the gate is asked for the run and for the step that runs again, and the
/// checker is asked once, for that step and never for the reused one.
#[tokio::test(flavor = "local")]
async fn u13_rerun_on_the_engine_of_the_daemon() {
    let bench = Bench::new(CHECKED).await;
    seed_checked(&bench).await;
    let gate = bench.gate();
    let checker = Rc::new(Recording::default());
    let engine = bench
        .engine()
        .with_gate(Rc::clone(&gate))
        .with_history(Rc::new(EmptyHistory))
        .with_checker(Rc::clone(&checker));

    let run = engine.rerun(rerun_from("b")).await.unwrap();
    assert_eq!(run.summary().status, RunStatus::Queued);
    assert!(engine.held.holds(&rid()));
    gate.grant("run");
    gate.grant("b");
    bench.events.seen_times("b running", 2).await;
    bench.launcher.end("b", 0);

    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    let requests = checker.requests.borrow().clone();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].output_dir, out(&bench, &rid(), "b"));
    assert_eq!(requests[0].workdir, format!("{}/apps", bench.root));
    assert_eq!(
        bench.step("a").await,
        reused(&rid().run_id, "a", &base_id())
    );
    assert_eq!(bench.step("b").await.status, StepStatus::Success);
    assert_eq!(
        bench.events.names(),
        names(&[
            "create",
            "ask run",
            "run running",
            "ask b",
            "b running",
            "start b",
            "b running",
            "b success",
            "drop b",
            "run success",
            "drop run",
        ])
    );
}

/// U13: the same call on an engine with the three defaults answers `Ok`. That engine has
/// no checker, so the check that is due for the step that runs again fails its attempt.
#[tokio::test(flavor = "local")]
async fn u13_rerun_on_an_engine_with_the_defaults() {
    let bench = Bench::new(CHECKED).await;
    seed_checked(&bench).await;
    bench.launcher.at_once("b");

    let run = bench.engine().rerun(rerun_from("b")).await.unwrap();

    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    assert_eq!(bench.launcher.launched(), ["b"]);
    let failed = bench.step("b").await;
    assert_eq!(failed.attempts[0].reason, Some(FailureReason::CheckFailed));
    assert_eq!(bench.step("a").await.status, StepStatus::Reused);
}

// ---------------------------------------------------------------------- a take-up with the request

/// A chain of two steps with an entry of `always`.
const ENDED: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\nalways:\n  - {run: echo end}\n";

fn cancel_request(state: &mut RunState) {
    state.requests.push(RunRequest {
        kind: RunRequestKind::Cancel,
        by: alice(),
        at: t0(),
    });
}

/// Design review 2, F10 (LK1 with 204 RS3): the take-up of a run task that starts with
/// the cancel request makes the links of the reused steps, after the permit of the run and
/// before anything of the close. A rerun that an earlier daemon left `running`, with the
/// request, one reused step and no link: when its `always` entry is launched, the place of
/// the output of the reused step holds the link to the origin.
#[tokio::test(flavor = "local")]
async fn f10_a_cancelling_take_up_makes_the_links_before_the_always_entry_starts() {
    let bench = Bench::new(ENDED).await;
    let new = rid().run_id;
    seed(
        &bench,
        &rid(),
        ENDED,
        RunStatus::Running,
        &[reused(&new, "a", &base_id())],
        |context, state| {
            context.run_attempt = 2;
            context.trigger = Trigger::Rerun {
                based_on: base_id(),
                from_step: step_id("b"),
            };
            cancel_request(state);
        },
    )
    .await;
    let place = out(&bench, &rid(), "a");
    assert!(nothing_at(&place));
    let gate = bench.gate();
    let engine = bench.gated(&gate);

    let Adoption::Driven(run) = engine.adopt(&rid()).await.unwrap() else {
        panic!("the run was not adopted");
    };
    assert!(run.summary().cancel_requested);
    // Nothing is made before the run has its place.
    turns().await;
    assert!(nothing_at(&place));
    gate.grant("run");
    gate.grant("always.0");
    bench.events.seen("start always.0").await;

    // The entry was launched, and the link stands: its text is the path of the store for
    // the output of the step in the origin, which need not exist.
    assert_eq!(link_text(&place), out(&bench, &base(), "a"));
    let launch = bench.launcher.launch("always.0");
    assert_eq!(
        launch.env["PERO_INPUTS_DIR"],
        bench.files.run_files(&rid()).steps_dir
    );

    bench.launcher.end("always.0", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(bench.launcher.launched(), ["always.0"]);
    assert_eq!(bench.step("a").await, reused(&new, "a", &base_id()));
    assert_eq!(bench.step("b").await.status, StepStatus::NotRun);
    assert_eq!(link_text(&place), out(&bench, &base(), "a"));
    assert_eq!(bench.events.count("a reused"), 0);
}

/// Design review 2, F10, the other side (204 QR1): a rerun that is cancelled as a queued
/// run never writes `running` and gets no link.
#[tokio::test(flavor = "local")]
async fn f10_a_rerun_that_is_cancelled_as_a_queued_run_gets_no_link() {
    let bench = Bench::new(ENDED).await;
    let new = rid().run_id;
    seed(
        &bench,
        &rid(),
        ENDED,
        RunStatus::Queued,
        &[reused(&new, "a", &base_id())],
        |_, state| cancel_request(state),
    )
    .await;
    assert_eq!(bench.run().await.status, RunStatus::Queued);
    let engine = bench.engine();

    let Adoption::Driven(run) = engine.adopt(&rid()).await.unwrap() else {
        panic!("the run was not adopted");
    };

    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);
    assert!(nothing_at(&out(&bench, &rid(), "a")));
    assert!(bench.launcher.launched().is_empty());
    assert_eq!(bench.events.count("run running"), 0);
    assert_eq!(bench.step("a").await, reused(&new, "a", &base_id()));
}
