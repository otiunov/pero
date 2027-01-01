//! What the frozen support file of task 200 lacks for the cases of this task (specification,
//! TN4 and TN5): the space files, the engine over the `FileStore` of the fixture, a launcher
//! stand-in whose waits end when the test says so, with `Ok` or with an error, a history that
//! counts its calls, the ends of a command, and the looks at the disk. Everything here is
//! built from the public items of that file.
//!
//! **Why a launcher of its own.** The frozen launcher ends a wait only in its one run and only
//! with `Ok`. A command of a notice has an id of its own, and the cases 11 and 22 end a wait
//! with an error and the waits of two calls. So [`EndLauncher`] stands around the launcher of
//! the fixture: the frozen one still records `start K` with what the store held, still refuses
//! by name and still gives the process, and this one holds the end of the wait. The ends of
//! the frozen `Fixture` (`end`, `end_without` and the like) do nothing for an engine that was
//! built here; a test uses those of [`Bench`].

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::future::poll_fn;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::rc::Rc;
use std::task::{Poll, Waker};

use pero_acceptance::within;
use pero_contracts::state::{
    Attempt, CommandList, Exit, FailureReason, ProcessRef, StateFile, StepKey, StepResult,
};
use pero_contracts::workflow::SecretName;
use pero_contracts::{Clock, RunId, SharedClock, SpaceName, Timestamp};
use pero_engine::{
    Engine, Notice, NoticeCommand, NoticeError, NoticeReport, StartedAttempt, StepLaunch,
    StepLauncher, StopFn,
};
use pero_state::{CommandStore, FileStore, HistoryStore, ListRunsError, RunPage, RunQuery};
use pero_wrapper::{StartError, WaitError};
use tokio::task::JoinHandle;

use crate::support::{Event, Fixture, RecLauncher, RecProvider, RecStarted, at, demo, w};
use crate::told::{TEXT, notice_env};

// ------------------------------------------------------------------ the space files

/// `S_ONE` of the test cases.
pub const S_ONE: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\n";

/// `S_PAIR` of the test cases.
pub const S_PAIR: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"30s\"\n";

/// `S_THREE` of the test cases: the text of `S_PAIR`, an empty line, and a third command.
pub const S_THREE: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"30s\"\n\n[[notify.failed]]\nrun = \"echo n2\"\ntimeout = \"30s\"\n";

/// `S_TWO` of the test cases.
pub const S_TWO: &str = "[vars]\nTEAM = \"data\"\n\n[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"45s\"\nworkdir = \"jobs\"\nsecrets = [\"HOOK_TOKEN\"]\n";

/// `S_SECRET` of the test cases.
pub const S_SECRET: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\nsecrets = [\"ZED_TOKEN\", \"HOOK_TOKEN\"]\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"30s\"\n";

/// `S_RESERVED` of the test cases.
pub const S_RESERVED: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\nsecrets = [\"HOOK_TOKEN\", \"PERO_Y\", \"PERO_X\"]\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"30s\"\n";

/// `S_SRC` of the test cases.
pub const S_SRC: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\nworkdir = \"./ops\"\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"30s\"\n";

/// `S_NOWHERE` of the test cases.
pub const S_NOWHERE: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\nworkdir = \"missing\"\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"30s\"\n";

// ------------------------------------------------------------------ names and values

/// `HOOK_VALUE` of the test cases. It is made up.
pub const HOOK_VALUE: &str = "hook-206-not-real";

/// `ZED_VALUE` of the test cases. It is made up.
pub const ZED_VALUE: &str = "zed-206-not-real";

/// `K0` of the test cases, as the text of its key.
pub const K0: &str = "notify_failed.0";

/// `K1` of the test cases.
pub const K1: &str = "notify_failed.1";

/// `K2` of the test cases.
pub const K2: &str = "notify_failed.2";

/// The event of the launch of `K0`.
pub const START_K0: &str = "start notify_failed.0";

/// The event of the launch of `K1`.
pub const START_K1: &str = "start notify_failed.1";

/// The event of the launch of `K2`.
pub const START_K2: &str = "start notify_failed.2";

/// The key of the command at this position of the list: the value that the specification
/// names, not a text that is parsed.
pub fn key(index: u32) -> StepKey {
    StepKey::Entry {
        list: CommandList::NotifyFailed,
        index,
    }
}

/// `NOTE` of the test cases.
pub fn note() -> Notice {
    Notice::new(demo(), TEXT, 7).workflow(w())
}

/// `ID(s, n)` of the test cases: the id number `n` of a call whose entropy is 7, made when
/// the clock stood at T0 + `secs` s.
pub fn id(secs: u64, n: u32) -> RunId {
    RunId::new(at(secs), 7 + n)
}

/// `ENV(W, M)` of the test cases.
pub fn env(workflow: &str, message: &str) -> BTreeMap<String, String> {
    notice_env("/usr/bin:/bin", workflow, message)
}

/// A map with these entries more.
pub fn with(mut map: BTreeMap<String, String>, more: &[(&str, &str)]) -> BTreeMap<String, String> {
    for (name, value) in more {
        map.insert((*name).to_owned(), (*value).to_owned());
    }
    map
}

/// The attempt 1 that started at T0 + `secs` s and has nothing else.
pub fn opened(secs: u64) -> Attempt {
    Attempt {
        number: 1,
        started_at: at(secs),
        ended_at: None,
        exit_code: None,
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    }
}

/// The attempt of a command that could not be started at T0 + `secs` s: it ended when it
/// started, has the reason `start_failed`, this detail and no process.
pub fn start_failed(secs: u64, detail: &str) -> Attempt {
    Attempt {
        ended_at: Some(at(secs)),
        reason: Some(FailureReason::StartFailed),
        detail: Some(detail.to_owned()),
        ..opened(secs)
    }
}

/// The detail of an attempt, or the empty text.
pub fn detail_of(attempt: &Attempt) -> &str {
    attempt.detail.as_deref().unwrap_or_default()
}

// ------------------------------------------------------------------ the launcher

/// The end of the wait of one command.
struct Open {
    /// The id of the place of the command.
    run_id: RunId,
    /// The text of the key of the command.
    key: String,
    /// `None` while the command runs; then whether its wait fails.
    failed: Cell<Option<bool>>,
    waiting: RefCell<Option<Waker>>,
}

/// The launcher of this target: the recording launcher of the fixture, with an end of the
/// wait that a test reaches by the id of the command. It starts nothing.
pub struct EndLauncher {
    inner: Rc<RecLauncher>,
    /// The commands that were started and not yet ended, in the order of their launches.
    open: RefCell<Vec<Rc<Open>>>,
}

impl EndLauncher {
    /// Ends the wait of the command `k` with this id: with `Ok`, or with
    /// `Err(WaitError::Wait { .. })` when `failed` is set.
    fn finish(&self, run_id: &RunId, k: &str, failed: bool) {
        let mut open = self.open.borrow_mut();
        let found = open
            .iter()
            .position(|end| end.run_id == *run_id && end.key == k);
        let Some(found) = found else {
            panic!("the stand-in launcher holds no open command {k} with the id {run_id}");
        };
        let end = open.remove(found);
        end.failed.set(Some(failed));
        let waiting = end.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }
}

impl StepLauncher for EndLauncher {
    type Started = EndStarted;

    async fn start(&self, launch: StepLaunch) -> Result<EndStarted, StartError> {
        let (run_id, key) = (launch.run_id.clone(), launch.step.to_string());
        // The frozen launcher records `start K` and refuses by name.
        let inner = self.inner.start(launch).await?;
        let end = Rc::new(Open {
            run_id,
            key,
            failed: Cell::new(None),
            waiting: RefCell::new(None),
        });
        self.open.borrow_mut().push(Rc::clone(&end));
        Ok(EndStarted { inner, end })
    }
}

/// A command that [`EndLauncher`] started.
pub struct EndStarted {
    inner: RecStarted,
    end: Rc<Open>,
}

impl StartedAttempt for EndStarted {
    fn process(&self) -> Option<&ProcessRef> {
        self.inner.process()
    }

    fn stopper(&self) -> StopFn {
        // The stopper of the frozen launcher records `stop K`, which the fixture refuses
        // when it is dropped.
        self.inner.stopper()
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        let EndStarted { inner, end } = self;
        let failed = poll_fn(|context| {
            if let Some(failed) = end.failed.get() {
                return Poll::Ready(failed);
            }
            *end.waiting.borrow_mut() = Some(context.waker().clone());
            Poll::Pending
        })
        .await;
        // The wait of the frozen launcher is never awaited: its end is private to that file.
        drop(inner);
        if failed {
            return Err(WaitError::Wait {
                pid: 2_147_483_647,
                source: io::Error::other("the stand-in was told to fail this wait"),
            });
        }
        Ok(ExitStatus::from_raw(0))
    }
}

// ------------------------------------------------------------------ the history

/// The recording history of TN4: it passes every call on to the `FileStore` and counts them.
pub struct CountingHistory {
    inner: Rc<FileStore>,
    calls: Cell<u32>,
}

impl CountingHistory {
    /// How often `list_runs` was called.
    pub fn calls(&self) -> u32 {
        self.calls.get()
    }
}

impl HistoryStore for CountingHistory {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        self.calls.set(self.calls.get() + 1);
        self.inner.list_runs(query).await
    }
}

// ------------------------------------------------------------------ the bench

/// The engine of this target with the gate `G` and the history `H`: its store is the
/// `FileStore` of the fixture, which is a `CommandStore`.
pub type Notifier<G = pero_engine::Unlimited, H = pero_engine::NoHistory> =
    Engine<FileStore, RecProvider, EndLauncher, G, H>;

/// The fixture of `test-cases.md`, "The fixture of `engine_notice`": the fixture of
/// `engine_core` and the launcher of this file around its launcher.
pub struct Bench {
    pub fx: Fixture,
    pub launcher: Rc<EndLauncher>,
}

impl Bench {
    /// The bench whose space `demo` has this space file. Nothing is accepted.
    pub fn with_space_file(space_file: &str) -> Bench {
        Bench::around(Fixture::with_space_file(space_file))
    }

    /// The bench whose space `demo` has no default notification. Nothing is accepted.
    pub fn bare() -> Bench {
        Bench::around(Fixture::bare())
    }

    fn around(fx: Fixture) -> Bench {
        let launcher = Rc::new(EndLauncher {
            inner: Rc::clone(&fx.launcher),
            open: RefCell::default(),
        });
        Bench { fx, launcher }
    }

    /// The engine of the cases: `Engine::new` over the `FileStore` of the fixture, with its
    /// spaces, its provider, the launcher of this file, its clock and its settings. The
    /// recording store of the fixture is not used.
    pub fn engine(&self) -> Notifier {
        let clock: SharedClock = self.fx.clock.clone();
        Engine::new(
            Rc::clone(&self.fx.files),
            Rc::clone(&self.fx.spaces),
            Rc::clone(&self.fx.provider),
            Rc::clone(&self.launcher),
            clock,
            Fixture::settings(),
        )
    }

    /// The recording history of TN4 around the `FileStore` of the fixture.
    pub fn history(&self) -> Rc<CountingHistory> {
        Rc::new(CountingHistory {
            inner: Rc::clone(&self.fx.files),
            calls: Cell::new(0),
        })
    }

    // -------------------------------------------------------------- the disk

    /// `COMMANDS` of the test cases.
    pub fn commands(&self) -> String {
        format!("{}/data/commands", self.fx.root)
    }

    /// `PLACE(id)` of the test cases.
    pub fn place(&self, id: &RunId) -> String {
        format!("{}/{id}", self.commands())
    }

    /// The result file of `PLACE(id)`.
    pub fn result_file(&self, id: &RunId) -> String {
        format!("{}/result.json", self.place(id))
    }

    /// The log file of `PLACE(id)`.
    pub fn log_file(&self, id: &RunId) -> String {
        format!("{}/output.log", self.place(id))
    }

    /// Whether `PLACE(id)` is a folder.
    pub fn has_place(&self, id: &RunId) -> bool {
        is_folder(&self.place(id))
    }

    /// Whether anything is at `PLACE(id)`.
    pub fn place_exists(&self, id: &RunId) -> bool {
        fs::symlink_metadata(self.place(id)).is_ok()
    }

    /// The names of the entries of `COMMANDS`, in their order. Fails unless `COMMANDS` is a
    /// folder.
    pub fn held(&self) -> Vec<String> {
        let commands = self.commands();
        assert!(is_folder(&commands), "{commands} is no folder");
        let entries = match fs::read_dir(&commands) {
            Ok(entries) => entries,
            Err(error) => panic!("cannot list the folder {commands}: {error}"),
        };
        let mut names: Vec<String> = entries
            .map(|entry| match entry {
                Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
                Err(error) => panic!("cannot list the folder {commands}: {error}"),
            })
            .collect();
        names.sort();
        names
    }

    /// Makes a place through the `FileStore` of the fixture, as a test does that wants an id
    /// to be taken.
    pub async fn take(&self, id: &RunId) {
        let made = within("the creation of a place", self.fx.files.create_command(id)).await;
        if let Err(error) = made {
            panic!("the store makes no place for {id}: {error:?}");
        }
    }

    // -------------------------------------------------------------- the launches

    /// The one launch of `k`. Fails when the launcher was not called for it exactly once.
    pub fn launch(&self, k: &str) -> StepLaunch {
        let mut launches: Vec<StepLaunch> = self
            .fx
            .launches()
            .into_iter()
            .filter(|launch| launch.step.to_string() == k)
            .collect();
        let Some(launch) = launches.pop() else {
            panic!("the launcher was not called for {k}: {:?}", self.fx.names());
        };
        assert!(
            launches.is_empty(),
            "the launcher was called more than once for {k}: {:?}",
            self.fx.names()
        );
        launch
    }

    /// What the stand-in launcher found at every launch: the text of the key, whether the
    /// store held a state of a step for it, and whether an output folder was there.
    pub fn found_at_launches(&self) -> Vec<(String, bool, bool)> {
        self.fx
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Start {
                    launch,
                    held,
                    output_dir,
                } => Some((launch.step.to_string(), held.is_some(), output_dir)),
                _ => None,
            })
            .collect()
    }

    /// Every call of the provider: the space, the names and what the watched path was.
    pub fn fetches(&self) -> Vec<(SpaceName, Vec<SecretName>, Option<bool>)> {
        self.fx
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Fetch {
                    space,
                    names,
                    watched,
                } => Some((space, names, watched)),
                _ => None,
            })
            .collect()
    }

    // -------------------------------------------------------------- the end of a command

    /// The result of TN5 for this launch: the id of the launch, its key, the attempt 1, the
    /// start at the moment that the clock still shows, this end, this exit, no `stop` and no
    /// `log_stop`.
    pub fn result(&self, launch: &StepLaunch, ended_at: Timestamp, exit: Exit) -> StepResult {
        StepResult {
            format: StepResult::FORMAT,
            run_id: launch.run_id.clone(),
            step: launch.step.clone(),
            attempt: 1,
            started_at: self.fx.clock.now(),
            ended_at,
            exit,
            stop: None,
            log_stop: None,
        }
    }

    /// Writes these bytes to `result_file` of the launch, as the wrapper would: the whole
    /// file at once, with one rename. The folder must be there: the store made it.
    pub fn put_bytes(&self, launch: &StepLaunch, bytes: &[u8]) {
        let temporary = format!("{}.stand-in", launch.result_file);
        if let Err(error) = fs::write(&temporary, bytes) {
            panic!("cannot write the file {temporary}: {error}");
        }
        if let Err(error) = fs::rename(&temporary, &launch.result_file) {
            panic!("cannot move the result to {}: {error}", launch.result_file);
        }
    }

    /// Writes this result to `result_file` of the launch, and ends nothing.
    pub fn put(&self, launch: &StepLaunch, result: &StepResult) {
        let bytes = match result.to_json() {
            Ok(bytes) => bytes,
            Err(error) => panic!("the result of {} cannot be written: {error}", launch.step),
        };
        self.put_bytes(launch, &bytes);
    }

    /// Sets the clock to T0 + `secs` s and ends the wait of this launch with `Ok`.
    pub fn wait_ends_of(&self, launch: &StepLaunch, secs: u64) {
        self.fx.clock.set(at(secs));
        self.launcher
            .finish(&launch.run_id, &launch.step.to_string(), false);
    }

    /// TN5 for a result that the test built: writes it, sets the clock to T0 + `secs` s and
    /// ends the wait of the launch with `Ok`.
    pub fn ends_with_of(&self, launch: &StepLaunch, secs: u64, result: &StepResult) {
        self.put(launch, result);
        self.wait_ends_of(launch, secs);
    }

    /// "The command of this launch ends with E at T0 + `secs` s" (TN5).
    pub fn ends_of(&self, launch: &StepLaunch, secs: u64, exit: Exit) {
        let result = self.result(launch, at(secs), exit);
        self.ends_with_of(launch, secs, &result);
    }

    /// "The command `K` ends with E at T0 + `secs` s" (TN5), for the one launch of `k`.
    pub fn ends(&self, k: &str, secs: u64, exit: Exit) {
        self.ends_of(&self.launch(k), secs, exit);
    }

    /// "The wait of `K` ends with no result at T0 + `secs` s": sets the clock and ends the
    /// wait with `Ok`. Whatever is at the result file stays as it is.
    pub fn wait_ends(&self, k: &str, secs: u64) {
        self.wait_ends_of(&self.launch(k), secs);
    }

    /// "The wait of `K` fails at T0 + `secs` s": sets the clock and ends the wait with
    /// `Err(WaitError::Wait { .. })`.
    pub fn wait_fails(&self, k: &str, secs: u64) {
        self.fx.clock.set(at(secs));
        self.launcher.finish(&self.launch(k).run_id, k, true);
    }
}

/// Whether this path is a folder itself, not a link to one.
pub fn is_folder(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_dir())
}

// ------------------------------------------------------------------ the engine under test

/// "The call": `notify_failed` with this notice, in a task of its own.
pub fn call<G: 'static, H: 'static>(
    engine: &Notifier<G, H>,
    notice: Notice,
) -> JoinHandle<Result<NoticeReport, NoticeError>> {
    let engine = engine.clone();
    tokio::task::spawn_local(async move { engine.notify_failed(notice).await })
}

/// The answer of a call that was started with [`call`], awaited through `within`.
pub async fn answer(
    task: JoinHandle<Result<NoticeReport, NoticeError>>,
) -> Result<NoticeReport, NoticeError> {
    match within("the answer of notify_failed", task).await {
        Ok(answer) => answer,
        Err(error) => panic!("the task that awaits notify_failed failed: {error}"),
    }
}

/// The report of an answer that the case expects to be `Ok`.
pub fn report_of(answer: Result<NoticeReport, NoticeError>) -> NoticeReport {
    match answer {
        Ok(report) => report,
        Err(error) => panic!("notify_failed answered with an error: {error:?}"),
    }
}

/// The report of a call that was started with [`call`], which the case expects to be `Ok`.
pub async fn report(task: JoinHandle<Result<NoticeReport, NoticeError>>) -> NoticeReport {
    report_of(answer(task).await)
}

/// The commands of a report, which the case expects to be these keys in this order: one
/// entry for every command of the list (XC4).
pub fn commands_of(report: &NoticeReport, keys: &[StepKey]) -> Vec<NoticeCommand> {
    let found: Vec<StepKey> = report
        .commands
        .iter()
        .map(|command| command.key.clone())
        .collect();
    assert_eq!(found, keys, "the keys of the report: {report:?}");
    report.commands.clone()
}
