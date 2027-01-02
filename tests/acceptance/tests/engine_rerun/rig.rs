//! What the three frozen files lack for the cases of this task (specification, TR2 to TR7):
//! the workflow texts that `test-cases.md` defines, the base of a rerun as an earlier run
//! left it on disk, the call of `rerun`, the documents of a rerun that an earlier daemon
//! left, and the looks at the place of the output of a reused step. Everything here is
//! built from the public items of `support` and `kit`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;

use pero_acceptance::{t0, within};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Attempt, FailureReason, NotRunReason, RunContext, RunState, RunStatus, StepState, StepStatus,
    Trigger,
};
use pero_contracts::{Duration, RunId, Timestamp};
use pero_engine::{Engine, Gate, Rerun, RerunError, ResultChecker, StartedRun};
use pero_state::{HistoryStore, NewRun, RunStore};

use crate::kit::{Kit, KitLauncher, one_attempt};
use crate::support::{
    CHAIN, RecProvider, RecStore, alice, context, demo, key, rid_ref, run_state, step_id,
    step_state, text, w, waiting, workflow_of,
};

// ------------------------------------------------------------------ the workflow texts

/// `PARAMS2` of the test cases.
pub const PARAMS2: &str = "params:\n  region: {type: string, default: eu}\n  limit: {type: number, default: 5}\n  mode: {type: string, default: x}\nsteps:\n  - {id: a, run: echo a}\n";

/// `PARAMS3` of the test cases.
pub const PARAMS3: &str = "params:\n  region: {type: choice, choices: [eu, apac], default: eu}\nsteps:\n  - {id: a, run: echo a}\n";

/// `ONLY_AB` of the test cases.
pub const ONLY_AB: &str =
    "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `NEEDS_SECRET` of the test cases.
pub const NEEDS_SECRET: &str =
    "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a], secrets: [TOKEN]}\n";

/// The file that a test writes into the output folder of a step that succeeded in a base
/// (TR2). It holds the id of the step.
pub const MADE: &str = "made.txt";

// ------------------------------------------------------------------ the base (TR2)

/// The moment `s` seconds before T0.
pub fn before_t0(s: u64) -> Timestamp {
    match t0().checked_sub(Duration::from_secs(s)) {
        Some(moment) => moment,
        None => panic!("T0 − {s} s is no timestamp"),
    }
}

/// The id of `B(s)`: that of T0 − `s` s with the entropy 7.
pub fn base_id(s: u64) -> RunId {
    RunId::new(before_t0(s), 7)
}

/// The address of `B(s)`.
pub fn base(s: u64) -> RunRef {
    RunRef {
        space: demo(),
        workflow: w(),
        run_id: base_id(s),
    }
}

/// "Base W, S: states", before it is on disk.
pub struct Base {
    s: u64,
    body: String,
    status: RunStatus,
    states: Vec<StepState>,
    context: RunContext,
    ended: bool,
    bare: Vec<String>,
}

impl Base {
    /// `B(s)` with the body W and the run status S. Every step keeps the state `waiting`
    /// until [`Base::states`] names another one.
    pub fn new(s: u64, body: &str, status: RunStatus) -> Base {
        Base {
            s,
            body: body.to_owned(),
            status,
            states: Vec::new(),
            context: RunContext {
                run_id: base_id(s),
                started_at: before_t0(s),
                ..context(body)
            },
            ended: true,
            bare: Vec::new(),
        }
    }

    /// The step states of the case. Each gets the run id of the base when it is seeded.
    pub fn states(mut self, states: Vec<StepState>) -> Base {
        self.states = states;
        self
    }

    /// Changes the context that the base is created with.
    pub fn context(mut self, change: impl FnOnce(&mut RunContext)) -> Base {
        change(&mut self.context);
        self
    }

    /// The finished run state of the base has no `ended_at`.
    pub fn without_end(mut self) -> Base {
        self.ended = false;
        self
    }

    /// The output folder of the step `x` is not created, although its state is `success`.
    pub fn without_output(mut self, x: &str) -> Base {
        self.bare.push(x.to_owned());
        self
    }

    /// Seeds the base as TR2 says, through `Kit::seed_with`: the documents of a run of the
    /// body with the id of `B(s)` and its `started_at`, then the step states of the case
    /// with that run id, then one run state with the status of the case and, for a finished
    /// status, `ended_at` one second after the start. A base that is `queued` keeps the run
    /// state that the creation wrote. Then, for every state with the status `success`, the
    /// output folder with the file `made.txt`, which holds the id of the step.
    pub async fn seed(self, kit: &Kit) -> RunRef {
        let run_id = base_id(self.s);
        let started_at = before_t0(self.s);
        let created = RunState {
            run_id: run_id.clone(),
            started_at,
            ..run_state(RunStatus::Queued, None)
        };
        let new = NewRun {
            state: created.clone(),
            context: self.context,
            workflow: text(&self.body).into_bytes(),
            steps: workflow_of(&self.body)
                .steps
                .iter()
                .map(|step| StepState {
                    run_id: run_id.clone(),
                    ..waiting(step.id.as_str())
                })
                .collect(),
        };
        let states: Vec<StepState> = self
            .states
            .into_iter()
            .map(|state| StepState {
                run_id: run_id.clone(),
                ..state
            })
            .collect();
        let finished = matches!(
            self.status,
            RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
        );
        let runs = match self.status {
            RunStatus::Queued => Vec::new(),
            status => vec![RunState {
                status,
                ended_at: (finished && self.ended)
                    .then(|| started_at.checked_add(Duration::from_secs(1)))
                    .flatten(),
                ..created
            }],
        };
        kit.seed_with(&new, &states, &runs).await;

        let run = base(self.s);
        for state in &states {
            let x = state.step.to_string();
            if state.status == StepStatus::Success && !self.bare.contains(&x) {
                make_output(kit, &run, &x);
            }
        }
        run
    }
}

/// "Base as case 1": `B(60)` of `CHAIN`, `failed`, with `a: success`, `b: failed` and
/// `c: not_run`, before it is on disk.
pub fn base_of_case_1(kit: &Kit) -> Base {
    Base::new(60, CHAIN, RunStatus::Failed).states(vec![
        kit.success("a", 1),
        kit.failed("b", 1),
        not_run("c", "b"),
    ])
}

/// "Base as case 4": `B(60)` of `CHAIN`, `success`, with all three steps `success`.
pub fn base_of_case_4(kit: &Kit) -> Base {
    Base::new(60, CHAIN, RunStatus::Success).states(vec![
        kit.success("a", 1),
        kit.success("b", 1),
        kit.success("c", 1),
    ])
}

/// A map of parameter values as a JSON text gives it.
pub fn params(json: &str) -> BTreeMap<String, serde_json::Value> {
    match serde_json::from_str(json) {
        Ok(map) => map,
        Err(error) => panic!("{json:?} is no JSON object: {error}"),
    }
}

/// The names of parameters as a test writes them.
pub fn overridden(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The context of a base of `PARAMS` whose caller gave `region` the value `us`: the values
/// of the three parameters, and `overridden` with `region`.
pub fn region_us(context: &mut RunContext) {
    context.params = params(r#"{"region":"us","limit":3,"full":false}"#);
    context.overridden = overridden(&["region"]);
}

/// `x: not_run`, because the step `failed` failed.
pub fn not_run(x: &str, failed: &str) -> StepState {
    StepState {
        not_run: Some(NotRunReason::StepFailed {
            step: step_id(failed),
        }),
        ..step_state(x, StepStatus::NotRun)
    }
}

/// `x: not_run` in a run that was cancelled.
pub fn not_run_cancelled(x: &str) -> StepState {
    StepState {
        not_run: Some(NotRunReason::Cancelled),
        ..step_state(x, StepStatus::NotRun)
    }
}

/// `x: reused(R)`: the status `reused`, `reused_from` R, no attempt.
pub fn reused(x: &str, origin: &RunId) -> StepState {
    StepState {
        reused_from: Some(origin.clone()),
        ..step_state(x, StepStatus::Reused)
    }
}

// ------------------------------------------------------------------ the output of a step

/// `OUT(R, x)`.
pub fn out(kit: &Kit, run: &RunRef, x: &str) -> String {
    kit.fx.store.step_files(run, &key(x)).output_dir
}

/// `OUT(RID, x)`.
pub fn out_new(kit: &Kit, x: &str) -> String {
    kit.fx.step_files(x).output_dir
}

/// Creates a folder with its parents, which must succeed.
pub fn make_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

/// Removes a folder with everything in it, which must succeed.
pub fn remove_folder(path: &str) {
    if let Err(error) = fs::remove_dir_all(path) {
        panic!("cannot remove the folder {path}: {error}");
    }
}

/// Creates `OUT(R, x)` and writes the file `made.txt` there, which holds the id of the step.
pub fn make_output(kit: &Kit, run: &RunRef, x: &str) {
    let folder = out(kit, run, x);
    make_folder(&folder);
    let file = format!("{folder}/{MADE}");
    if let Err(error) = fs::write(&file, x.as_bytes()) {
        panic!("cannot write the file {file}: {error}");
    }
}

/// The text of a file.
pub fn read_text(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read the file {path}: {error}"),
    }
}

/// Makes a symbolic link at `place` whose text is `target`, which must succeed.
pub fn make_link(target: &str, place: &str) {
    if let Err(error) = std::os::unix::fs::symlink(target, place) {
        panic!("cannot make the link {place} to {target}: {error}");
    }
}

/// The text of the symbolic link at `place`, read with `std::fs::read_link` (TR6).
pub fn link_text(place: &str) -> String {
    match fs::read_link(place) {
        Ok(target) => match target.to_str() {
            Some(text) => text.to_owned(),
            None => panic!("the link {place} has a text that is not UTF-8"),
        },
        Err(error) => panic!("no symbolic link at {place}: {error}"),
    }
}

/// "Nothing is at the place": a look that finds nothing (TR6). The look follows no link.
pub fn nothing_at(place: &str) -> bool {
    match fs::symlink_metadata(place) {
        Ok(_) => false,
        Err(error) if error.kind() == ErrorKind::NotFound => true,
        Err(error) => panic!("cannot look at {place}: {error}"),
    }
}

/// Whether a folder is at the place itself. A symbolic link to a folder is no folder.
pub fn folder_at(place: &str) -> bool {
    match fs::symlink_metadata(place) {
        Ok(found) => found.is_dir(),
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        Err(error) => panic!("cannot look at {place}: {error}"),
    }
}

/// Fails unless `OUT(RID, x)` is the link of LK1 to the output of `x` in the run `origin`.
pub fn assert_link(kit: &Kit, x: &str, origin: &RunRef) {
    assert_eq!(
        link_text(&out_new(kit, x)),
        out(kit, origin, x),
        "the text of the link at the place of the output of {x}"
    );
}

// ------------------------------------------------------------------ the tree

/// The tree of a folder, as `Fixture::data_tree` gives that of the data root.
pub fn tree_of(folder: &str) -> BTreeMap<String, Option<Vec<u8>>> {
    pero_acceptance::tree(std::path::Path::new(folder))
}

/// "The tree outside the new run": the entries of `Fixture::data_tree()` whose path is not
/// the folder of `RID` and does not lie in it.
pub fn tree_outside_the_new_run(kit: &Kit) -> BTreeMap<String, Option<Vec<u8>>> {
    let data = format!("{}/data/", kit.fx.root);
    let folder = kit.fx.run_files().dir;
    let Some(relative) = folder.strip_prefix(&data) else {
        panic!("the run folder {folder} is not below {data}");
    };
    let inside = format!("{relative}/");
    kit.fx
        .data_tree()
        .into_iter()
        .filter(|(path, _)| path != relative && !path.starts_with(&inside))
        .collect()
}

// ------------------------------------------------------------------ the call (TR3)

/// An engine of this target: the stand-ins of the fixture and the launcher of the kit, with
/// any gate, any history and any checker (TR4).
pub type Rig<G, H, C> = Engine<RecStore, RecProvider, KitLauncher, G, H, C>;

/// `rerun(B, x)`: `Engine::rerun(Rerun::new(B, step x, alice(), 7))` under `within`.
pub async fn rerun_of<G, H, C>(
    engine: &Rig<G, H, C>,
    base: &RunRef,
    x: &str,
) -> Result<StartedRun, RerunError>
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    let rerun = Rerun::new(base.clone(), step_id(x), alice(), 7);
    within("the answer of rerun", engine.rerun(rerun)).await
}

/// `rerun(B, x)`, which the case expects to succeed.
pub async fn rerun<G, H, C>(engine: &Rig<G, H, C>, base: &RunRef, x: &str) -> StartedRun
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    match rerun_of(engine, base, x).await {
        Ok(run) => run,
        Err(error) => panic!("rerun failed: {error:?}"),
    }
}

/// `rerun(B, x)`, which the case expects to be refused.
pub async fn refused<G, H, C>(engine: &Rig<G, H, C>, base: &RunRef, x: &str) -> RerunError
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    match rerun_of(engine, base, x).await {
        Ok(run) => panic!("rerun created the run {}", run.run_ref().run_id),
        Err(error) => error,
    }
}

/// `rerun(B, x)`, which the case expects to be refused, with "nothing was written": the list
/// of events of the fixture is empty after 32 turns of the runtime, and
/// `Fixture::data_tree()` is what it was before the call.
pub async fn refused_and_nothing_written<G, H, C>(
    kit: &Kit,
    engine: &Rig<G, H, C>,
    base: &RunRef,
    x: &str,
) -> RerunError
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    let before = kit.fx.data_tree();
    let error = refused(engine, base, x).await;
    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        Vec::<String>::new(),
        "the events after a rerun that was refused"
    );
    assert_eq!(
        kit.fx.data_tree(),
        before,
        "the data root after a rerun that was refused"
    );
    error
}

// ------------------------------------------------------------------ the new run

/// The context that NR3 to NR5 give the rerun of `B(60)` from the step `from` in the fixture:
/// the current version is version 1 with the body `body`, without a source root and without
/// a variable of the space; the base has the interval of the fixture and the run attempt 1.
pub fn rerun_context(body: &str, from: &str) -> RunContext {
    RunContext {
        trigger: Trigger::Rerun {
            based_on: base_id(60),
            from_step: step_id(from),
        },
        run_attempt: 2,
        ..context(body)
    }
}

/// What `create_run` was given for the rerun of `B(60)` from the step `from`, as an earlier
/// daemon left it on disk: the run `RID`, `queued`, with `rerun_context` and these step
/// states.
pub fn rerun_on_disk(body: &str, from: &str, steps: Vec<StepState>) -> NewRun {
    NewRun {
        state: run_state(RunStatus::Queued, None),
        context: rerun_context(body, from),
        workflow: text(body).into_bytes(),
        steps,
    }
}

/// Fails unless the store holds, for the run `RID`, exactly these steps in the order of
/// their keys, each as NR2 says: a step with `Some(s)` has the status `reused`, the origin
/// `B(s)` in `reused_from` and nothing else; a step with `None` is `waiting` with nothing
/// else.
pub async fn assert_steps(kit: &Kit, expected: &[(&str, Option<u64>)]) {
    let wanted: Vec<StepState> = expected
        .iter()
        .map(|(x, origin)| match origin {
            Some(s) => reused(x, &base_id(*s)),
            None => waiting(x),
        })
        .collect();
    assert_eq!(
        kit.fx.stored_steps(&rid_ref()).await,
        wanted,
        "the step states of the new run"
    );
}

// ------------------------------------------------------------------ a start that LK3 refuses

/// `HEAD_LK3(x, R)`: the words with which the `detail` of an attempt begins when the output
/// of the reused step `x`, whose origin is the run `R`, cannot be reached in the run `RID`.
pub fn head_lk3(kit: &Kit, x: &str, origin: &RunId) -> String {
    format!(
        "the output of the step {x}, reused from the run {origin}, cannot be reached at {}",
        out_new(kit, x)
    )
}

/// The one attempt of the step `x` of the run `RID`, which the case expects to be `failed`
/// with the reason `start_failed` and a `detail` that begins with `head` and goes on with
/// `: `.
pub async fn start_failure(kit: &Kit, x: &str, head: &str) -> Attempt {
    let state = kit.stored(x).await;
    assert_eq!(state.status, StepStatus::Failed, "{state:?}");
    let attempt = one_attempt(&state).clone();
    assert_eq!(
        attempt.reason,
        Some(FailureReason::StartFailed),
        "{attempt:?}"
    );
    let Some(detail) = attempt.detail.as_deref() else {
        panic!("the attempt of {x} has no detail: {attempt:?}");
    };
    let Some(rest) = detail.strip_prefix(head) else {
        panic!("the detail of the attempt of {x} does not begin with {head:?}: {detail:?}");
    };
    assert!(rest.starts_with(": "), "{detail:?}");
    attempt
}
