//! Section 10 of the test cases, the part with the real engine: the cases 68 and 69.
//!
//! The starter is a `pero_engine::Engine` over FS, with stand-ins for the secrets and for the
//! launcher. The launcher starts nothing and never ends an attempt, so a run that the engine
//! created stays active for as long as the test lasts.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitStatus;
use std::rc::Rc;

use pero_config::{SecretProvider, SecretValue, SecretsError};
use pero_contracts::state::{Actor, ProcessRef, Trigger};
use pero_contracts::workflow::SecretName;
use pero_contracts::{RunId, SpaceName};
use pero_engine::{
    Engine, EngineSettings, NoChecker, NoHistory, StartedAttempt, StepLaunch, StepLauncher, StopFn,
    Unlimited,
};
use pero_scheduler::Scheduler;
use pero_wrapper::{StartError, StopRequest, WaitError};

use crate::support::{Bench, D, Entropy, Fs, i, t, ts, turn};

/// A provider that knows no secret. The workflows of these cases name none.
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

/// A launcher that starts no process and never ends an attempt.
struct NeverEnds;

/// An attempt of `NeverEnds`.
struct Endless;

impl StepLauncher for NeverEnds {
    type Started = Endless;

    async fn start(&self, _launch: StepLaunch) -> Result<Endless, StartError> {
        Ok(Endless)
    }
}

impl StartedAttempt for Endless {
    fn process(&self) -> Option<&ProcessRef> {
        None
    }

    fn stopper(&self) -> StopFn {
        Box::new(|| Ok(StopRequest::NotSent))
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        std::future::pending().await
    }
}

/// The engine of these cases.
type RealEngine = Engine<Fs, NoSecrets, NeverEnds, Unlimited, NoHistory, NoChecker>;

/// The clock of both cases.
fn five_past() -> pero_contracts::Timestamp {
    ts("2026-12-25T03:05:00.000Z")
}

/// `team/daily` (D) accepted with the file `I(23, 24)`, at the clock of the cases.
async fn start_of_case_68() -> Bench {
    let bench = Bench::new(five_past());
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(23, 24)).await;
    bench
}

/// A scheduler whose starter is the real engine over FS, loaded and not released.
async fn load_with_engine(bench: &Bench) -> Rc<Scheduler<Fs, RealEngine>> {
    let engine: Rc<RealEngine> = Rc::new(Engine::new(
        Rc::clone(&bench.fs),
        Rc::clone(&bench.spaces),
        Rc::new(NoSecrets),
        Rc::new(NeverEnds),
        bench.shared_clock(),
        EngineSettings::new("/usr/bin:/bin", "testhost"),
    ));
    bench
        .load_over(&bench.spaces, &engine, &Entropy::default())
        .await
}

/// Case 68: the engine creates the scheduled run, and a crash before the write of the file
/// does not start it a second time.
#[tokio::test(flavor = "local")]
async fn case_68_the_engine_creates_the_run_and_a_restart_adopts_its_fire_time() {
    let bench = start_of_case_68().await;
    bench.fs.fail_next("write_last_interval");

    let scheduler = load_with_engine(&bench).await;
    scheduler.release();
    turn(&scheduler).await;

    let runs = bench.active_runs().await;
    assert_eq!(runs.len(), 1, "one active run: {runs:?}");
    let run = &runs[0];
    assert_eq!(run.space.as_str(), "team");
    assert_eq!(run.workflow.as_str(), "daily");
    assert_eq!(run.run_id, RunId::new(five_past(), 7));
    let context = bench.context(run).await;
    assert_eq!(
        context.trigger,
        Trigger::Schedule {
            scheduled_for: t(25)
        }
    );
    assert_eq!(context.started_by, Actor::Daemon);
    assert_eq!(context.interval, i(24, 25));
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));

    let second = bench.load().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    second.scheduler.release();
    let turned = second.turned().await;
    assert_eq!(turned.calls, []);
    assert_eq!(second.rec.count(), 0);
}

/// Case 69: a copy that parses and is not valid has an entry and fails at its start, and the
/// other workflow is started.
#[tokio::test(flavor = "local")]
async fn case_69_a_copy_that_is_not_valid_fails_at_its_start_alone() {
    let bench = start_of_case_68().await;
    let twice = "format: 1\nname: twice\ndefaults: {timeout: 1m}\nschedule: {cron: \"0 3 * * *\"}\n\
                 steps:\n  - {id: only, run: \"true\"}\n  - {id: only, run: \"true\"}\n";
    assert!(
        pero_workflow::parse(twice).is_ok(),
        "the text of team/twice parses"
    );
    assert!(
        pero_workflow::check_bytes(twice.as_bytes()).result.is_err(),
        "the text of team/twice is not valid"
    );
    bench.accept_text("team", "twice", twice).await;
    bench.put_file("team", "twice", i(23, 24)).await;

    let scheduler = load_with_engine(&bench).await;
    assert_eq!(scheduler.scheduled(), 2);
    scheduler.release();
    turn(&scheduler).await;

    let runs = bench.active_runs().await;
    assert_eq!(runs.len(), 1, "one active run: {runs:?}");
    assert_eq!(runs[0].space.as_str(), "team");
    assert_eq!(runs[0].workflow.as_str(), "daily");
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    assert_eq!(bench.file("team", "twice").await, Some(i(23, 24)));
}
