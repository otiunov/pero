//! The system space as the run engine sees it: the cases 36 and 37 (specification, X5).
//!
//! The engine runs in the test process. Its clock is a `ManualClock` at `t0()`, which no
//! case moves; its launcher is the launcher of the sandbox; its store is a `FileStore` on
//! the data root of the sandbox; its secret provider is an `EnvFileSecrets` of its spaces.
//! Every wait goes through `pero_acceptance::within`.
//!
//! Case 36 starts no process (design review 1, finding F2). Case 37 is the one case of this
//! target with a real `pero wrapper`: the launcher of the harness starts it, and the program
//! of the step is the script `P` of the fixture, which ends by itself with the code 0. No
//! case runs the cleanup.

use std::fs;
use std::rc::Rc;
use std::sync::Arc;

use pero_acceptance::{STEP_PATH, launcher, t0, within};
use pero_config::{EnvFileSecrets, Spaces};
use pero_contracts::state::{Actor, RunStatus};
use pero_contracts::{Duration, Interval, ManualClock, SharedClock};
use pero_engine::{Engine, EngineSettings, RunStart, StartRunError};
use pero_ops::{Ensured, ensure_built_in};
use pero_preflight::{CheckEnvironment, check_file};
use pero_state::FileStore;

use crate::fixture::{Fix, TEXT, names_of_the_system_space, prune};
use crate::support::{added, exists, sys, system, text_of};

/// The engine of the cases: the real launcher, and the secret provider of the crate.
type RealEngine = Engine<FileStore, EnvFileSecrets, pero_wrapper::Launcher>;

/// The store on the data root of the sandbox.
fn store_of(fix: &Fix) -> Rc<FileStore> {
    match FileStore::new(fix.data()) {
        Ok(store) => Rc::new(store),
        Err(error) => panic!("the data root of the sandbox is refused: {error:?}"),
    }
}

/// `ensure_built_in(&store, &SYS, &PRUNE, TEXT, t0(), check)` with the check of case 34
/// against the system space of `a`, which must answer `Created` with the version 1.
async fn write_the_definition(fix: &Fix, store: &FileStore, a: &Spaces) {
    let names = names_of_the_system_space(a).await;
    let environment = CheckEnvironment::of(&fix.config, system(a), names.as_ref(), None);
    let check = |bytes: &[u8]| check_file(bytes, &environment).report;
    let answer = within(
        "the write of the definition",
        ensure_built_in(store, &sys(), &prune(), TEXT, t0(), check),
    )
    .await;
    match answer {
        Ok(Ensured::Created { accepted, .. }) => assert_eq!(accepted.version, 1),
        other => panic!("expected Ok(Created), got {other:?}"),
    }
}

/// An engine with these spaces and with `EnvFileSecrets::new` of them.
fn engine_with(fix: &Fix, store: &Rc<FileStore>, spaces: &Spaces) -> RealEngine {
    let clock: SharedClock = Arc::new(ManualClock::new(t0()));
    Engine::new(
        Rc::clone(store),
        Rc::new(spaces.clone()),
        Rc::new(EnvFileSecrets::new(spaces)),
        Rc::new(launcher(&fix.sandbox)),
        clock,
        EngineSettings::new(STEP_PATH, "testhost"),
    )
}

/// `RunStart::manual(SYS, PRUNE, a user, the day that ends at t0(), 7)`.
fn start() -> RunStart {
    let Some(day_before) = t0().checked_sub(Duration::from_secs(86_400)) else {
        panic!("T0 − 1 day is no timestamp");
    };
    let interval = match Interval::new(day_before, t0()) {
        Ok(interval) => interval,
        Err(error) => panic!("the interval of the cases is refused: {error}"),
    };
    let user = Actor::User {
        name: "alice".to_owned(),
    };
    RunStart::manual(sys(), prune(), user, interval, 7)
}

/// The text of a file that the program wrote next to itself.
fn text_beside(fix: &Fix, suffix: &str) -> String {
    let path = fix.beside(suffix);
    match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read the file {path:?}: {error}"),
    }
}

/// A path with every link resolved.
fn canonical(path: &str) -> String {
    match fs::canonicalize(path) {
        Ok(path) => text_of(&path),
        Err(error) => panic!("cannot resolve the path {path:?}: {error}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_36_an_engine_built_in_front_of_the_addition_does_not_know_the_space() {
    let fix = Fix::new();
    let a = added(&fix.spaces, &fix.config, &fix.daemon_values());
    let store = store_of(&fix);
    write_the_definition(&fix, &store, &a).await;

    // The spaces in front of the addition.
    let engine = engine_with(&fix, &store, &fix.spaces);
    let answer = within("the answer of start_run", engine.start_run(start())).await;

    match answer {
        Err(StartRunError::UnknownSpace { space }) => assert_eq!(space, sys()),
        Err(other) => panic!("expected UnknownSpace, got {other:?}"),
        Ok(run) => panic!(
            "an engine without the system space started the run {:?}",
            run.run_ref()
        ),
    }
    // Nothing was started.
    assert!(!exists(&fix.beside("args")));
}

#[tokio::test(flavor = "local")]
async fn case_37_an_engine_built_after_the_addition_runs_the_definition_in_the_system_space() {
    let fix = Fix::new();
    let a = added(&fix.spaces, &fix.config, &fix.daemon_values());
    let store = store_of(&fix);
    write_the_definition(&fix, &store, &a).await;

    let engine = engine_with(&fix, &store, &a);
    let run = match within("the answer of start_run", engine.start_run(start())).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    };
    let end = within("the end of the run", run.end()).await;

    match end {
        Ok(status) => assert_eq!(status, RunStatus::Success),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }

    // The program of the variable `PERO_EXE`, with the two arguments.
    assert_eq!(text_beside(&fix, "args"), "2\nprune\n--step\n");

    // Exactly one name with the prefix for every variable of the space, with its value.
    let environment = text_beside(&fix, "env");
    let mut of_the_space: Vec<&str> = environment
        .lines()
        .filter(|line| line.starts_with("PERO_VAR_"))
        .collect();
    of_the_space.sort_unstable();
    assert_eq!(
        of_the_space,
        [
            format!("PERO_VAR_PERO_EXE={}", fix.program),
            format!("PERO_VAR_PRUNE_DATA_ROOT={}", fix.data()),
            "PERO_VAR_PRUNE_KEEP_RUNS=90d".to_owned(),
            "PERO_VAR_REGION=eu".to_owned(),
        ]
    );

    // In the apps root.
    let cwd = text_beside(&fix, "cwd");
    assert_eq!(
        canonical(cwd.trim_end_matches('\n')),
        canonical(&fix.apps())
    );
}
