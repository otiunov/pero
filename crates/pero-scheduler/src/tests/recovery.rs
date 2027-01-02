//! The log of a whole recovery: `Scheduler::recover` is called over the store of the bench,
//! with the merged engine behind the gate, and every record that the call wrote is read.
//!
//! The functions that write the lines have their own tests beside them, for the words and
//! the levels. These tests hold what only the call can show: that `recover` writes the line
//! of a marker once, writes the line at the end, and writes nothing when it answers an
//! error (test cases U1 to U4; specification R44 to R47).
//!
//! The engine never launches here: no run of these tests is driven.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::rc::Rc;

use pero_config::{SecretProvider, SecretValue, SecretsError};
use pero_contracts::api::RunRef;
use pero_contracts::state::ProcessRef;
use pero_contracts::workflow::SecretName;
use pero_contracts::{RunId, SpaceName};
use pero_engine::{
    AdoptError, Engine, EngineSettings, NoChecker, NoHistory, StartedAttempt, StepLaunch,
    StepLauncher, StopFn,
};
use pero_wrapper::{StartError, WaitError};

use super::{Bench, Store, capture, daily, name, records, t, team};
use crate::{LimitedStarts, Limits, RecoverError, RecoveryOutcome, Scheduler};

/// A secret provider without secrets.
struct NoSecrets;

impl SecretProvider for NoSecrets {
    async fn names(&self, _space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        Ok(BTreeSet::new())
    }

    async fn fetch(
        &self,
        _space: &SpaceName,
        _names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        Ok(BTreeMap::new())
    }
}

/// A launcher that starts nothing: every start is refused.
struct NoLaunch;

/// The attempt of [`NoLaunch`]: there is none.
enum NeverStarted {}

impl StepLauncher for NoLaunch {
    type Started = NeverStarted;

    async fn start(&self, _launch: StepLaunch) -> Result<NeverStarted, StartError> {
        Err(StartError::Spawn {
            executable: PathBuf::from("/nonexistent/pero"),
            source: io::Error::new(io::ErrorKind::NotFound, "this launcher starts nothing"),
        })
    }
}

impl StartedAttempt for NeverStarted {
    fn process(&self) -> Option<&ProcessRef> {
        match *self {}
    }

    fn stopper(&self) -> StopFn {
        match *self {}
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        match self {}
    }
}

type Starts = LimitedStarts<Store, NoSecrets, NoLaunch, NoHistory, NoChecker>;

/// A daemon at its start over the store of the bench: a held gate, the engine behind it,
/// and the scheduler loaded with that starter.
async fn stage(bench: &Bench) -> Scheduler<Store, Starts> {
    let limits = Rc::new(Limits::new(8, Rc::clone(&bench.spaces)));
    let engine = Engine::new(
        Rc::clone(&bench.store),
        Rc::clone(&bench.spaces),
        Rc::new(NoSecrets),
        Rc::new(NoLaunch),
        bench.clock.clone(),
        EngineSettings::new("/usr/bin:/bin", "testhost"),
    );
    let starter = Rc::new(LimitedStarts::new(engine, limits));
    Scheduler::load(
        Rc::clone(&bench.store),
        Rc::clone(&bench.spaces),
        starter,
        bench.clock.clone(),
        Box::new(|| 7),
    )
    .await
    .unwrap()
}

/// The run of `team/daily` whose id starts at `T(day)`.
fn run_on(day: u32) -> RunRef {
    RunRef {
        space: team(),
        workflow: name("daily"),
        run_id: RunId::new(t(day), 7),
    }
}

/// The line of the gate, which opens inside `Limits::release` when no run is awaited. It is
/// the gate's own line (211) and the only record of a recovery that `recover` does not write.
const OPEN: &str = "the limits are open; run places taken: 0";

/// U3 (R46): a recovery without a marker writes the line at the end, with zeros, and
/// nothing else of its own.
#[tokio::test(flavor = "local")]
async fn a_recovery_without_a_marker_logs_the_line_at_the_end_with_zeros() {
    let bench = daily().await;
    let scheduler = stage(&bench).await;
    capture();

    let recovery = scheduler.recover().await.unwrap();

    assert!(recovery.runs.is_empty());
    assert_eq!(
        records(),
        [
            (log::Level::Info, OPEN.to_owned()),
            (
                log::Level::Info,
                "the recovery is done: 0 markers; 0 driven, 0 finished, 0 leftover, 0 not \
                 active, 0 failed"
                    .to_owned()
            )
        ]
    );
}

/// U4 (R2, R47): a list that cannot be read is the error of the call, with the error of the
/// store as its source, and `recover` logs nothing for it and releases nothing.
#[tokio::test(flavor = "local")]
async fn a_recovery_whose_list_cannot_be_read_logs_nothing() {
    let bench = daily().await;
    let scheduler = stage(&bench).await;
    bench.store.fail_active.set(true);
    capture();

    let error = scheduler.recover().await.unwrap_err();

    assert!(records().is_empty(), "{:?}", records());
    assert!(matches!(error, RecoverError::ActiveRuns(_)));
    assert_eq!(error.to_string(), "cannot list the active runs");
    assert_eq!(
        error.source().unwrap().to_string(),
        "cannot list the folder /data/active"
    );
    assert!(!scheduler.is_released());
}

/// U1, U2 and U3 through the call (R44, R45, R46): every marker gets its line once, in the
/// order of the adoptions, and the line at the end follows with the counts. The older
/// address has no marker, so it is not active; the newer run has no context, so its
/// adoption fails.
#[tokio::test(flavor = "local")]
async fn a_recovery_logs_each_marker_once_and_then_the_line_at_the_end() {
    let bench = daily().await;
    bench.scheduled_run("daily", 23).await;
    bench.store.no_context.set(true);
    let (gone, failed) = (run_on(22), run_on(23));
    bench.store.extra_active.borrow_mut().push(gone.clone());
    let scheduler = stage(&bench).await;
    capture();

    let recovery = scheduler.recover().await.unwrap();

    let [first, second] = recovery.runs.as_slice() else {
        panic!("not two entries: {recovery:?}");
    };
    assert_eq!(first.run, gone);
    assert!(matches!(first.outcome, RecoveryOutcome::NotActive));
    assert_eq!(second.run, failed);
    assert!(matches!(
        second.outcome,
        RecoveryOutcome::Failed(AdoptError::NoContext { .. })
    ));

    let (gone, failed) = (&gone.run_id, &failed.run_id);
    assert_eq!(
        records(),
        [
            (
                log::Level::Info,
                format!(
                    "run {gone} of the workflow daily in the space team: its marker was gone \
                     when the run was taken"
                )
            ),
            (
                log::Level::Error,
                format!(
                    "run {failed} of the workflow daily in the space team: the run was not \
                     adopted; it keeps its marker and is tried again at the next start of the \
                     daemon: the run {failed} has no run context"
                )
            ),
            (log::Level::Info, OPEN.to_owned()),
            (
                log::Level::Info,
                "the recovery is done: 2 markers; 0 driven, 0 finished, 0 leftover, 1 not \
                 active, 1 failed"
                    .to_owned()
            ),
        ]
    );
}
