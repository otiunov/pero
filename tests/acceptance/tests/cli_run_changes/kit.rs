//! What this target needs beyond the helpers of 152 (`support`, which is
//! `tests/acceptance/tests/cli/support.rs`, taken in unchanged): the texts, the seeds, the
//! bodies and the readers of the section “Conventions” of
//! `tasks/167-cli-run-changes/test-cases.md`, under the names that the document gives them.
//!
//! What a helper of this file never does: compare a message of the stub with a text, or write
//! the value of `RUN_ID_TRIES`. No helper holds a user id: a seed names the user of the test
//! itself through `support::me_seed`.

use std::collections::{BTreeMap, BTreeSet};

use clap::error::ErrorKind;
use pero_acceptance::t0;
use pero_api::cli::CliError;
use pero_api::client::ClientError;
use pero_api::stub::{RUN_ID_TRIES, RunSeed, Seed};
use pero_contracts::api::{
    AccessLevel, ErrorCode, ManagedBy, ResponseError, RunDetail, RunListRequest, RunRef,
    RunResponse, RunShowRequest,
};
use pero_contracts::state::{Actor, RunStatus};
use pero_contracts::workflow::ParamName;
use pero_contracts::{Interval, RunId, StepId, Timestamp};
use serde_json::Value;

use crate::support::{Called, On, assert_refused, chain, me_seed, parse, rec, space, workflow};

// ---------------------------------------------------------------------------------------
// The workflow and the runs of the seeds
// ---------------------------------------------------------------------------------------

/// `EXPORT`: the text of the workflow `export`, with one parameter of each type.
pub const EXPORT: &str = "format: 1\nname: export\nparams:\n  full_refresh:\n    type: bool\n    default: false\n  label:\n    type: string\n    default: \"plain\"\n  limit:\n    type: number\n    default: 10\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nsteps:\n  - id: fetch\n    run: echo fetch\n    timeout: 1m\n  - id: load\n    needs: [fetch]\n    run: echo load\n    timeout: 1m\n";

/// `FILE`: the path of the file of `export`. It is a text: the stub reads no file.
pub const FILE: &str = "/srv/pero/spaces/demo/main/pero/export.yaml";

/// `DONE`: the run id of the finished run of the seeds.
pub const DONE: &str = "2026-12-24T03-00-00Z_done";
/// `LOST`: the run id of the run that needs attention.
pub const LOST: &str = "2026-12-24T04-00-00Z_lost";
/// `LIVE`: the run id of the running run.
pub const LIVE: &str = "2026-12-24T05-00-00Z_live";
/// `GONE`: a run id that no seed has.
pub const GONE: &str = "2026-12-24T06-00-00Z_gone";
/// `NEW`: the run id of the bodies `R`, `R_ODD` and `R_ASKED`.
pub const NEW: &str = "2026-12-25T03-00-00Z_k7f2";

/// A run id of the test cases as a value.
#[track_caller]
pub fn run_id(text: &str) -> RunId {
    match text.parse() {
        Ok(run_id) => run_id,
        Err(error) => panic!("{text} is no run id: {error}"),
    }
}

/// A step of the test cases as a value.
pub fn step(name: &str) -> StepId {
    StepId::new(name).unwrap()
}

/// A moment of the test cases.
#[track_caller]
fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(moment) => moment,
        Err(error) => panic!("{text} is no timestamp: {error}"),
    }
}

/// `tester`: the actor of the user of the test.
pub fn tester() -> Actor {
    Actor::User {
        name: "tester".to_owned(),
    }
}

/// `at(id)`: the address of a run of `export` in `demo`.
#[track_caller]
pub fn at(id: &str) -> RunRef {
    RunRef {
        space: space("demo"),
        workflow: workflow("export"),
        run_id: run_id(id),
    }
}

/// `DAY`: the interval of the seeded runs.
pub fn day() -> Interval {
    Interval::new(
        ts("2026-12-23T00:00:00.000Z"),
        ts("2026-12-24T00:00:00.000Z"),
    )
    .unwrap()
}

/// `done`: a finished run.
pub fn done() -> RunSeed {
    RunSeed::new(&at(DONE), 1, EXPORT, RunStatus::Success, day())
        .ended_at(ts("2026-12-24T03:05:00.000Z"))
}

/// `lost`: a run that needs attention.
pub fn lost() -> RunSeed {
    RunSeed::new(&at(LOST), 1, EXPORT, RunStatus::NeedsAttention, day())
}

/// `live`: a running run.
pub fn live() -> RunSeed {
    RunSeed::new(&at(LIVE), 1, EXPORT, RunStatus::Running, day())
}

/// The record and the text of `export` in `demo`, as every seed of the target has them.
fn with_export(seed: Seed) -> Seed {
    seed.workflow(rec("demo", "export", 1, EXPORT, FILE), EXPORT)
}

/// `DEMO(level)`: the user of the test with this level in the folder-managed space `demo`,
/// which has the accepted workflow `export`.
pub fn demo(level: AccessLevel) -> Seed {
    let demo = space("demo");
    with_export(
        me_seed()
            .space(&demo, ManagedBy::Folder)
            .grant(&demo, "tester", level),
    )
}

/// `RUNS(level)`: `DEMO(level)` with the three runs.
pub fn runs(level: AccessLevel) -> Seed {
    demo(level).run(done()).run(lost()).run(live())
}

/// `NOBODY`: a seed without a user, so every request of the test process is
/// `unauthenticated`.
pub fn nobody() -> Seed {
    with_export(Seed::new().space(&space("demo"), ManagedBy::Folder))
        .run(done())
        .run(lost())
        .run(live())
}

/// `FULL(seed)`: every address that a start or a rerun at `t0()` tries is taken. The number of
/// the tries is the constant of the stub; its value stands nowhere.
pub fn full(seed: Seed) -> Seed {
    (0..RUN_ID_TRIES).fold(seed, |seed, entropy| {
        seed.unusable_run(&RunRef {
            space: space("demo"),
            workflow: workflow("export"),
            run_id: RunId::new(t0(), entropy),
        })
    })
}

// ---------------------------------------------------------------------------------------
// The bodies of the requests
// ---------------------------------------------------------------------------------------

/// `SHOW`: the body that names `export` in `demo`. It is the body of `workflow_show`, of
/// `run_list` and of a `run_start` without parameters.
pub const SHOW: &str = r#"{"space":"demo","workflow":"export"}"#;

/// The body that names a workflow of a space, for a name that `SHOW` does not have.
pub fn named(space_name: &str, workflow_name: &str) -> String {
    format!(r#"{{"space":"{space_name}","workflow":"{workflow_name}"}}"#)
}

/// `ADDR(id)`: the body of `run_resume`, of `run_cancel` and of `run_show`.
pub fn addr(id: &str) -> String {
    format!(r#"{{"space":"demo","workflow":"export","run_id":"{id}"}}"#)
}

/// `RERUN(id, step)`: the body of `run_rerun`.
pub fn rerun_body(id: &str, from_step: &str) -> String {
    rerun_of("demo", "export", id, from_step)
}

/// The body of `run_rerun` for a workflow of a space.
pub fn rerun_of(space_name: &str, workflow_name: &str, id: &str, from_step: &str) -> String {
    format!(
        r#"{{"space":"{space_name}","workflow":"{workflow_name}","run_id":"{id}","from_step":"{from_step}"}}"#
    )
}

/// `START(P)`: the body of `run_start` with the member `params`, where `P` is the JSON text
/// that the case writes. The text is put into the body as it stands.
pub fn start(params: &str) -> String {
    format!(r#"{{"space":"demo","workflow":"export","params":{params}}}"#)
}

// ---------------------------------------------------------------------------------------
// The canned bodies and the texts
// ---------------------------------------------------------------------------------------

/// `REFUSED`: the message of the errors that the cases 34 to 36 serve.
pub const REFUSED: &str = "the request was refused";

/// `STRANGE`: a body that reads as the answer of none of the five commands that the four
/// functions send.
pub const STRANGE: &str = r#"{"added_later":true}"#;

/// `R`: a body that reads as a `RunResponse`.
pub const R: &str = r#"{"run":{"space":"demo","workflow":"export","run_id":"2026-12-25T03-00-00Z_k7f2","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"tester"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":1}}"#;

/// `R_ODD`: `R` with a name that holds the characters U+001B, U+202E and U+007F, written as
/// escapes of JSON, six characters each.
pub const R_ODD: &str = r#"{"run":{"space":"demo","workflow":"export","run_id":"2026-12-25T03-00-00Z_k7f2","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"a\u001b[2Jb\u202ec\u007f"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":1}}"#;

/// `R_ASKED`: `R` with `"cancel_requested":true` in the place of `"cancel_requested":false`,
/// and no other difference.
#[track_caller]
pub fn r_asked() -> String {
    let (before, after) = (r#""cancel_requested":false"#, r#""cancel_requested":true"#);
    assert_eq!(R.matches(before).count(), 1, "{R}");
    R.replace(before, after)
}

/// `W`: a body that reads as a `WorkflowDetail`, with the four parameters of `EXPORT`.
pub const W: &str = r#"{"summary":{"space":"demo","workflow":"export","accepted":{"version":1,"hash":"sha256:719000ffd1224a56859c56d2c04e8920ea5c72df1930341f9b9da3502c49ca88","accepted_at":"2026-12-25T03:00:00.000Z","accepted_by":{"kind":"user","name":"tester"},"through":"reload","source_root":"/srv/pero/spaces/demo/main","source_file":"/srv/pero/spaces/demo/main/pero/export.yaml"},"schedule":{"paused":false,"active":false}},"definition":{"format":1,"name":"export","params":{"full_refresh":{"type":"bool","default":false},"label":{"type":"string","default":"plain"},"limit":{"type":"number","default":10},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}},"steps":[{"id":"fetch","run":"echo fetch","timeout":"1m"},{"id":"load","needs":["fetch"],"run":"echo load","timeout":"1m"}]},"yaml":"format: 1\nname: export\nparams:\n  full_refresh:\n    type: bool\n    default: false\n  label:\n    type: string\n    default: \"plain\"\n  limit:\n    type: number\n    default: 10\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nsteps:\n  - id: fetch\n    run: echo fetch\n    timeout: 1m\n  - id: load\n    needs: [fetch]\n    run: echo load\n    timeout: 1m\n"}"#;

/// `W_ODD`: a body that reads as a `WorkflowDetail` and that no daemon gives: its `definition`
/// declares `limit` as a number, and its `yaml` declares it as a string.
pub const W_ODD: &str = r#"{"summary":{"space":"demo","workflow":"export","accepted":{"version":1,"hash":"sha256:719000ffd1224a56859c56d2c04e8920ea5c72df1930341f9b9da3502c49ca88","accepted_at":"2026-12-25T03:00:00.000Z","accepted_by":{"kind":"user","name":"tester"},"through":"reload","source_root":"/srv/pero/spaces/demo/main","source_file":"/srv/pero/spaces/demo/main/pero/export.yaml"},"schedule":{"paused":false,"active":false}},"definition":{"format":1,"name":"export","params":{"limit":{"type":"number","default":10}},"steps":[{"id":"fetch","run":"echo fetch","timeout":"1m"}]},"yaml":"format: 1\nname: export\nparams:\n  limit:\n    type: string\n    default: \"ten\"\nsteps:\n  - id: fetch\n    run: echo fetch\n    timeout: 1m\n"}"#;

/// `USAGE_RUN`: the full usage of `pero run`, as the binary shows it.
pub const USAGE_RUN: &str = "Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>";

/// The line of `--json` in a help, behind the option.
pub const JSON_HELP: &str = "Print the answer of the daemon as one line of JSON, for a script";

/// The line of `--param` in a help, behind the option and its value name.
pub const PARAM_HELP: &str = "Give a parameter a value, once for each parameter. Not for a secret: the process list shows it";

/// The text that a command writes for the run id of the bodies `R`, `R_ODD` and `R_ASKED`.
pub fn new_line() -> String {
    format!("{NEW}\n")
}

/// The text of `pero resume` for the run id of the canned bodies.
pub const RESUME_NEW: &str = "resume requested for the run 2026-12-25T03-00-00Z_k7f2\n";

/// The text of `pero cancel` for the run id of the canned bodies.
pub const CANCEL_NEW: &str = "cancel requested for the run 2026-12-25T03-00-00Z_k7f2\n";

// ---------------------------------------------------------------------------------------
// Readers
// ---------------------------------------------------------------------------------------

/// The JSON value of a text of the test.
#[track_caller]
pub fn json(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("{text} is no JSON: {error}"),
    }
}

/// A set of names, as `overridden` of a `RunDetail` is one.
pub fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The values of `--param` as `ParamArgs::values` holds them: the text by the name.
pub fn values(pairs: &[(&str, &str)]) -> BTreeMap<ParamName, String> {
    pairs
        .iter()
        .map(|(name, text)| (ParamName::new(*name).unwrap(), (*text).to_owned()))
        .collect()
}

/// `listed`: the set of the run ids of `answer_of::<RunListRequest>(SHOW).runs`.
#[track_caller]
pub fn listed(on: &On) -> BTreeSet<RunId> {
    on.answer_of::<RunListRequest>(SHOW)
        .runs
        .into_iter()
        .map(|run| run.run_id)
        .collect()
}

/// “`listed` has exactly one run id `N`”: that run id.
#[track_caller]
pub fn the_one_listed(on: &On) -> RunId {
    let listed = listed(on);
    let mut ids = listed.iter();
    match (ids.next(), ids.next()) {
        (Some(run_id), None) => run_id.clone(),
        _ => panic!("the server lists not exactly one run: {listed:?}"),
    }
}

/// “`listed` has exactly two run ids, this one and one other, `N`”: the other one.
#[track_caller]
pub fn the_other_listed(on: &On, known: &str) -> RunId {
    let known = run_id(known);
    let listed = listed(on);
    let others: Vec<&RunId> = listed.iter().filter(|run_id| **run_id != known).collect();
    match (listed.len(), others.as_slice()) {
        (2, [other]) => (*other).clone(),
        _ => panic!("the server lists not exactly {known} and one other run: {listed:?}"),
    }
}

/// `shown(id)`: `answer_of::<RunShowRequest>(ADDR(id))`.
#[track_caller]
pub fn shown(on: &On, id: &str) -> RunDetail {
    on.answer_of::<RunShowRequest>(&addr(id))
}

/// The parameters of a shown run as one JSON value.
pub fn params_of(detail: &RunDetail) -> Value {
    serde_json::to_value(&detail.params).unwrap()
}

/// `api(e)`: the code of an error of the daemon that a command returns as
/// `CliError::Client(ClientError::Response(ResponseError::Api(error)))`.
#[track_caller]
pub fn api(error: &CliError) -> ErrorCode {
    match error {
        CliError::Client(ClientError::Response(ResponseError::Api(api))) => api.code,
        other => panic!("the error is no error of the daemon: {other:?}"),
    }
}

/// “→ `Ok`” where the text is compared afterwards: the command did not fail.
#[track_caller]
pub fn succeeded(called: &Called) {
    if let Err(error) = &called.result {
        panic!(
            "the command failed: {}: {error:?}; it wrote {:?}",
            chain(error),
            called.text
        );
    }
}

/// “→ `Ok`, written with one write. The text is one line; read strictly as a `RunResponse`
/// `a`, the text equals `serde_json::to_string(&a)` and a line feed”: that answer.
#[track_caller]
pub fn one_json_line(called: &Called) -> RunResponse {
    succeeded(called);
    assert_eq!(called.writes, 1, "the command wrote {:?}", called.text);
    let Some(line) = called.text.strip_suffix('\n') else {
        panic!("the text does not end with a line feed: {:?}", called.text);
    };
    assert!(!line.contains('\n'), "{:?}", called.text);
    // Read strictly: the type rejects an unknown member.
    let answer: RunResponse = match serde_json::from_str(line) {
        Ok(answer) => answer,
        Err(error) => panic!("the text {line:?} is no answer of a run command: {error}"),
    };
    assert_eq!(
        called.text,
        format!("{}\n", serde_json::to_string(&answer).unwrap())
    );
    answer
}

// ---------------------------------------------------------------------------------------
// Answers of `clap`
// ---------------------------------------------------------------------------------------

/// `T(e)`: the text of an error of `clap`.
pub fn rendered(error: &clap::Error) -> String {
    error.render().to_string()
}

/// “Refused as `K`”: refused, and the kind of the error is this one. Returns `T` of the error.
#[track_caller]
pub fn refused_as<A: clap::Args + std::fmt::Debug>(args: &[&str], kind: ErrorKind) -> String {
    assert_refused::<A>(args);
    match parse::<A>(args) {
        Ok(parsed) => panic!("the arguments {args:?} are accepted as {parsed:?}"),
        Err(error) => {
            assert_eq!(error.kind(), kind, "{args:?}: {error}");
            rendered(&error)
        }
    }
}

/// The reason of the specification, 5.2, for an argument of `--param` without `=`.
pub fn no_equals(argument: &str) -> String {
    format!("the parameter {argument:?} has no '=': a parameter is given as NAME=VALUE")
}

/// “A line of the text equals `X`”: one of its lines, without its line feed, is `X`.
pub fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|found| found == line)
}

/// The place of the first line that holds the first text and ends with the second.
pub fn line_with(text: &str, holds: &str, ends: &str) -> Option<usize> {
    text.lines()
        .position(|line| line.contains(holds) && line.ends_with(ends))
}
