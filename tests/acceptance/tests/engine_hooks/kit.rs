//! What the frozen support file of task 200 lacks for the cases of this task (specification,
//! TK3 to TK6): the workflow texts and the space files, a launcher stand-in that can end the
//! wait of every attempt of every run, the recording history, the engine with a history, the
//! earlier runs, and the documents that the cases expect for an entry. Everything here is
//! built from the public items of that file.
//!
//! **Why a launcher of its own.** The frozen file ends a wait through a step id and, for a
//! wait without a result, only in the run `RID`. A command of a hook has a key with a dot,
//! and the cases 20 and 24 end attempts of later runs (design review 1, finding F2). So
//! [`EndLauncher`] stands around the launcher of the fixture: the frozen one still records
//! `start K` with what the store held, and still refuses by name, and this one holds the end
//! of the wait. The ends of the frozen `Fixture` (`end`, `end_without`, `end_of` and the
//! like) do nothing for an engine that was built here; a test uses those of [`Bench`].

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::future::poll_fn;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::pin::Pin;
use std::process::ExitStatus;
use std::rc::Rc;
use std::task::{Poll, Waker};

use pero_acceptance::{t0, within};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Attempt, Exit, FailureReason, Invocation, ProcessRef, RunContext, RunState, RunStatus,
    StateFile, StepKey, StepResult, StepState, StepStatus,
};
use pero_contracts::{Clock, Duration, RunId, SharedClock, Timestamp};
use pero_engine::{
    Engine, Gate, NoHistory, RunError, RunStart, StartedAttempt, StartedRun, StepLaunch,
    StepLauncher, StopFn, Unlimited,
};
use pero_state::{
    AttemptFiles, FileStore, HistoryStore, ListRunsError, NewRun, RunPage, RunQuery, RunScope,
    RunStore, StepFiles,
};
use pero_wrapper::{StartError, WaitError};

use crate::support::{
    Event, Fixture, RecLauncher, RecProvider, RecStarted, RecStore, at, context, demo, rid,
    rid_ref, run_state, step_state, w, waiting, workflow_of,
};

// ------------------------------------------------------------------ the workflow texts

/// `HOOKS` of the test cases.
pub const HOOKS: &str = "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\n";

/// `CHAINH` of the test cases.
pub const CHAINH: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\n";

/// `TWO` of the test cases.
pub const TWO: &str = "steps:\n  - {id: a, run: echo a}\non_failure:\n  - {run: echo f0}\n  - {run: echo f1}\nalways:\n  - {run: echo e0}\n  - {run: echo e1}\n";

/// `SET` of the test cases.
pub const SET: &str = "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok, workdir: jobs, timeout: 90s, secrets: [TOKEN]}\n  - {run: echo ok2}\n";

/// `SRC` of the test cases.
pub const SRC: &str =
    "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok, workdir: ./hooks}\n";

/// `RESERVED_HOOK` of the test cases.
pub const RESERVED_HOOK: &str = "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok, secrets: [PERO_X]}\n  - {run: echo ok2}\n";

/// `RETRY` of the test cases.
pub const RETRY: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\n";

/// `THREE` of the test cases.
pub const THREE: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c}\non_failure:\n  - {run: echo bad}\n";

/// `PAIR` of the test cases.
pub const PAIR: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\nnotify:\n  failed:\n    - {run: echo nf}\n";

/// `NOTE` of the test cases.
pub const NOTE: &str = "steps:\n  - {id: a, run: echo a}\nnotify:\n  failed:\n    - {run: echo nf}\n  recovered:\n    - {run: echo nr}\n";

/// `REPLACE` of the test cases.
pub const REPLACE: &str =
    "steps:\n  - {id: a, run: echo a}\nnotify:\n  mode: replace\n  failed:\n    - {run: echo nf}\n";

/// `MUTE` of the test cases.
pub const MUTE: &str = "steps:\n  - {id: a, run: echo a}\nnotify: {mode: replace}\n";

/// `ALL` of the test cases: the text of `HOOKS`, and after it the `notify` block.
pub const ALL: &str = "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\nnotify:\n  failed:\n    - {run: echo nf}\n  recovered:\n    - {run: echo nr}\n";

/// The space file `SPACE_N` of the test cases.
pub const SPACE_N: &str = "[[notify.failed]]\nrun = \"echo df\"\ntimeout = \"30s\"\n\n[[notify.recovered]]\nrun = \"echo dr\"\ntimeout = \"30s\"\n";

/// The space file `SPACE_S` of the test cases.
pub const SPACE_S: &str = "[[notify.failed]]\nrun = \"echo df\"\ntimeout = \"45s\"\nworkdir = \"./ops\"\nsecrets = [\"HOOK_TOKEN\"]\n";

/// The secret value of the cases 5 and 6. It is made up.
pub const TOKEN_202: &str = "tok-202-not-real";

/// The secret value of case 23. It is made up.
pub const HOOK_TOKEN_202: &str = "hook-202-not-real";

// ------------------------------------------------------------------ keys and names

/// The key that the text `k` names: a step, such as `a`, or an entry, such as
/// `on_success.0`.
pub fn key_of(k: &str) -> StepKey {
    match k.parse() {
        Ok(key) => key,
        Err(error) => panic!("{k:?} is no step key: {error}"),
    }
}

/// Whether the text of a key names an entry.
pub fn is_entry(k: &str) -> bool {
    matches!(key_of(k), StepKey::Entry { .. })
}

/// "The quartet of `K`": `K waiting`, `K running`, `start K`, `K running`.
pub fn quartet(k: &str) -> Vec<String> {
    vec![
        format!("{k} waiting"),
        format!("{k} running"),
        format!("start {k}"),
        format!("{k} running"),
    ]
}

/// The names of events that a test writes as a list of parts: a part is one name, or the
/// quartet of the entry that follows a `*`, as in `"*on_success.0"`.
pub fn sequence(parts: &[&str]) -> Vec<String> {
    let mut all = Vec::new();
    for part in parts {
        match part.strip_prefix('*') {
            Some(k) => all.extend(quartet(k)),
            None => all.push((*part).to_owned()),
        }
    }
    all
}

/// The address of the run of `demo` and `w` that started `secs` seconds after T0 with the
/// entropy 7.
pub fn later_run(secs: u64) -> RunRef {
    RunRef {
        space: demo(),
        workflow: w(),
        run_id: RunId::new(at(secs), 7),
    }
}

// ------------------------------------------------------------------ the launcher

/// The end of the wait of one attempt.
struct Open {
    /// The run of the attempt.
    run_id: RunId,
    /// The text of the key of the attempt.
    key: String,
    ended: Cell<bool>,
    /// Whether the engine has polled the wait of the attempt.
    awaited: Cell<bool>,
    waiting: RefCell<Option<Waker>>,
}

/// Who waits for the engine to await an attempt.
#[derive(Default)]
struct Watch {
    wakers: RefCell<Vec<Waker>>,
}

impl Watch {
    fn wake(&self) {
        let wakers: Vec<Waker> = self.wakers.borrow_mut().drain(..).collect();
        for waker in wakers {
            waker.wake();
        }
    }
}

/// The launcher of this target: the recording launcher of the fixture, with an end of the
/// wait that a test reaches for every key and every run. It starts nothing.
pub struct EndLauncher {
    inner: Rc<RecLauncher>,
    /// The attempts that were started and not yet ended, in the order of their launches.
    open: RefCell<Vec<Rc<Open>>>,
    watch: Rc<Watch>,
}

impl EndLauncher {
    /// Ends the wait of the attempt of `k` of this run.
    pub fn end(&self, run_id: &RunId, k: &str) {
        let mut open = self.open.borrow_mut();
        let found = open
            .iter()
            .position(|end| end.run_id == *run_id && end.key == k);
        let Some(found) = found else {
            panic!("the stand-in launcher holds no open attempt of {k} of the run {run_id}");
        };
        let end = open.remove(found);
        end.ended.set(true);
        let waiting = end.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }

    /// The first open attempt whose wait the engine has polled.
    fn awaited(&self) -> Option<(RunId, String)> {
        self.open
            .borrow()
            .iter()
            .find(|end| end.awaited.get())
            .map(|end| (end.run_id.clone(), end.key.clone()))
    }

    /// How many attempts are started and not ended.
    pub fn open_attempts(&self) -> usize {
        self.open.borrow().len()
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
            ended: Cell::new(false),
            awaited: Cell::new(false),
            waiting: RefCell::new(None),
        });
        self.open.borrow_mut().push(Rc::clone(&end));
        Ok(EndStarted {
            inner,
            end,
            watch: Rc::clone(&self.watch),
        })
    }
}

/// An attempt that [`EndLauncher`] started.
pub struct EndStarted {
    inner: RecStarted,
    end: Rc<Open>,
    watch: Rc<Watch>,
}

impl StartedAttempt for EndStarted {
    fn process(&self) -> Option<&ProcessRef> {
        self.inner.process()
    }

    fn stopper(&self) -> StopFn {
        self.inner.stopper()
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        let EndStarted { inner, end, watch } = self;
        poll_fn(|context| {
            if !end.awaited.replace(true) {
                watch.wake();
            }
            if end.ended.get() {
                return Poll::Ready(());
            }
            *end.waiting.borrow_mut() = Some(context.waker().clone());
            Poll::Pending
        })
        .await;
        // The wait of the frozen launcher is never awaited: its end is private to that file.
        drop(inner);
        Ok(ExitStatus::from_raw(0))
    }
}

// ------------------------------------------------------------------ the history

/// The recording history of TK6: it passes every call on to the `FileStore`, keeps every
/// query it got, and can be told to fail its next call.
pub struct RecHistory {
    inner: Rc<FileStore>,
    queries: RefCell<Vec<RunQuery>>,
    /// `next` of every answer, and `None` for a call that failed.
    nexts: RefCell<Vec<Option<RunRef>>>,
    fail_next: Cell<bool>,
    path: String,
}

impl RecHistory {
    /// Answers the next call with `ListRunsError::NotAFolder`, without passing it on.
    pub fn fail_next(&self) {
        self.fail_next.set(true);
    }

    /// Every query, in the order of the calls.
    pub fn queries(&self) -> Vec<RunQuery> {
        self.queries.borrow().clone()
    }

    /// `answer.next` of every answer, in the order of the calls.
    pub fn nexts(&self) -> Vec<Option<RunRef>> {
        self.nexts.borrow().clone()
    }
}

impl HistoryStore for RecHistory {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        self.queries.borrow_mut().push(query.clone());
        if self.fail_next.replace(false) {
            self.nexts.borrow_mut().push(None);
            return Err(ListRunsError::NotAFolder {
                path: self.path.clone(),
            });
        }
        let answer = self.inner.list_runs(query).await;
        let next = match &answer {
            Ok(page) => page.answer.next.clone(),
            Err(_) => None,
        };
        self.nexts.borrow_mut().push(next);
        answer
    }
}

// ------------------------------------------------------------------ the bench

/// The engine of this target: the stand-ins of the fixture, the launcher of this file, a
/// gate and a history.
pub type Hooked<G, H> = Engine<RecStore, RecProvider, EndLauncher, G, H>;

/// The fixture of `test-cases.md`, "The fixture of `engine_hooks`": the fixture of
/// `engine_core`, the launcher of this file around its launcher, and the recording history
/// around its `FileStore`.
pub struct Bench {
    pub fx: Fixture,
    pub launcher: Rc<EndLauncher>,
    pub history: Rc<RecHistory>,
    /// The workflow text after `HEAD` that the fixture accepted.
    body: String,
}

impl Bench {
    /// The bench with `HEAD` + `body` accepted as version 1 of `w`, without a source root and
    /// without a space file.
    pub async fn new(body: &str) -> Bench {
        Bench::build(Fixture::bare(), body, None).await
    }

    /// The bench whose space `demo` has this space file, with `HEAD` + `body` accepted
    /// without a source root.
    pub async fn with_space_file(space_file: &str, body: &str) -> Bench {
        Bench::build(Fixture::with_space_file(space_file), body, None).await
    }

    /// The bench around a fixture that the case built itself, with `HEAD` + `body` accepted
    /// with this source root. A case that needs a source root below `ROOT` knows `ROOT` only
    /// when the fixture is built, so it builds the fixture first.
    pub async fn accepted_in(fx: Fixture, body: &str, source_root: Option<&str>) -> Bench {
        Bench::build(fx, body, source_root).await
    }

    async fn build(fx: Fixture, body: &str, source_root: Option<&str>) -> Bench {
        fx.accept(body, source_root).await;
        let launcher = Rc::new(EndLauncher {
            inner: Rc::clone(&fx.launcher),
            open: RefCell::default(),
            watch: Rc::default(),
        });
        let history = Rc::new(RecHistory {
            inner: Rc::clone(&fx.files),
            queries: RefCell::default(),
            nexts: RefCell::default(),
            fail_next: Cell::new(false),
            path: format!("{}/data/runs", fx.root),
        });
        Bench {
            fx,
            launcher,
            history,
            body: body.to_owned(),
        }
    }

    /// The engine without a history: `Engine::new` as 200 has it.
    pub fn engine_without_history(&self) -> Hooked<Unlimited, NoHistory> {
        let clock: SharedClock = self.fx.clock.clone();
        Engine::new(
            Rc::clone(&self.fx.store),
            Rc::clone(&self.fx.spaces),
            Rc::clone(&self.fx.provider),
            Rc::clone(&self.launcher),
            clock,
            Fixture::settings(),
        )
    }

    /// The engine of the cases: its history is the `FileStore` of the fixture.
    pub fn engine(&self) -> Hooked<Unlimited, FileStore> {
        self.engine_without_history()
            .with_history(Rc::clone(&self.fx.files))
    }

    /// The engine with the recording history.
    pub fn engine_recording(&self) -> Hooked<Unlimited, RecHistory> {
        self.engine_without_history()
            .with_history(Rc::clone(&self.history))
    }

    // -------------------------------------------------------------- the places of RID

    /// `STEP(K)` of the test cases.
    pub fn step_files(&self, k: &str) -> StepFiles {
        self.fx.store.step_files(&rid_ref(), &key_of(k))
    }

    /// `OUT(K)` of the test cases.
    pub fn out(&self, k: &str) -> String {
        self.step_files(k).output_dir
    }

    /// `ATT(K, n)` of the test cases.
    pub fn att(&self, k: &str, n: u32) -> AttemptFiles {
        self.fx.store.attempt_files(&rid_ref(), &key_of(k), n)
    }

    /// `HENV(K, S, F)` of the test cases, written by hand: the variables of `ENV(x)` of 200
    /// with the output folder of `K`, and the six variables of a close.
    pub fn henv(&self, k: &str, status: &str, failed_step: &str) -> BTreeMap<String, String> {
        let StepKey::Entry { list, .. } = key_of(k) else {
            panic!("{k:?} is no entry");
        };
        let mut env = self.fx.env("a");
        for (name, value) in [
            ("PERO_OUTPUT_DIR", self.out(k)),
            ("PERO_SPACE", "demo".to_owned()),
            ("PERO_WORKFLOW", "w".to_owned()),
            ("PERO_RUN_DIR", self.fx.run_files().dir),
            ("PERO_EVENT", list.to_string()),
            ("PERO_RUN_STATUS", status.to_owned()),
            ("PERO_FAILED_STEP", failed_step.to_owned()),
        ] {
            env.insert(name.to_owned(), value);
        }
        env
    }

    /// `<ROOT>/apps`.
    pub fn apps(&self) -> String {
        format!("{}/apps", self.fx.root)
    }

    // -------------------------------------------------------------- the launches

    /// The keys that the launcher was called for, in their order, for every run.
    pub fn launched(&self) -> Vec<String> {
        self.fx.launched_steps()
    }

    /// The entries that the launcher was called for, in their order, for every run.
    pub fn launched_entries(&self) -> Vec<String> {
        self.launched()
            .into_iter()
            .filter(|k| is_entry(k))
            .collect()
    }

    /// The entries of the two notification lists that the launcher was called for.
    pub fn launched_notifications(&self) -> Vec<String> {
        self.launched()
            .into_iter()
            .filter(|k| k.starts_with("notify_"))
            .collect()
    }

    /// Every launch of `k` in this run, in the order of the calls.
    pub fn launches_in(&self, run_id: &RunId, k: &str) -> Vec<StepLaunch> {
        let key = key_of(k);
        self.fx
            .launches()
            .into_iter()
            .filter(|launch| launch.run_id == *run_id && launch.step == key)
            .collect()
    }

    /// The one launch of `k` in the run `RID`.
    pub fn launch(&self, k: &str) -> StepLaunch {
        let mut launches = self.launches_in(&rid(), k);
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

    /// What the store held for `k` of the run `RID` when the launcher was called for it, and
    /// whether its output folder was a folder then.
    pub fn at_launch(&self, k: &str) -> (Option<StepState>, bool) {
        let key = key_of(k);
        let found = self.fx.events().into_iter().find_map(|event| match event {
            Event::Start {
                launch,
                held,
                output_dir,
            } if launch.run_id == rid() && launch.step == key => {
                Some((held.map(|state| *state), output_dir))
            }
            _ => None,
        });
        match found {
            Some(found) => found,
            None => panic!("the launcher was not called for {k}"),
        }
    }

    // -------------------------------------------------------------- the writes

    /// The documents of the writes of the state of `k`, in their order, for every run.
    pub fn writes(&self, k: &str) -> Vec<StepState> {
        let key = key_of(k);
        self.fx
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Step { state, .. } if state.step == key => Some(*state),
                _ => None,
            })
            .collect()
    }

    /// The names of the events after the first event of this name.
    pub fn after(&self, name: &str) -> Vec<String> {
        self.fx.names_after(name)
    }

    /// The names of the events that name an entry.
    pub fn entry_events(&self) -> Vec<String> {
        self.fx
            .names()
            .into_iter()
            .filter(|name| {
                [
                    "on_success.",
                    "on_failure.",
                    "always.",
                    "notify_failed.",
                    "notify_recovered.",
                ]
                .iter()
                .any(|list| name.contains(list))
            })
            .collect()
    }

    /// The names of the events that are a write or a launch.
    pub fn writes_and_launches(&self) -> Vec<String> {
        self.fx
            .events()
            .iter()
            .filter(|event| event.is_write() || event.is_launch())
            .map(Event::name)
            .collect()
    }

    // -------------------------------------------------------------- reads of the store

    /// The state of `k` of this run that the store holds, if it holds one.
    pub async fn stored_in(&self, run: &RunRef, k: &str) -> Option<StepState> {
        let key = key_of(k);
        let read = self.fx.store.step_state(run, &key);
        match within("a step state of the store", read).await {
            Ok(state) => state,
            Err(error) => panic!("the store cannot read the state of {k}: {error:?}"),
        }
    }

    /// The state of `k` of the run `RID` that the store holds.
    pub async fn stored(&self, k: &str) -> StepState {
        match self.stored_in(&rid_ref(), k).await {
            Some(state) => state,
            None => panic!("the store has no state of {k}"),
        }
    }

    /// Fails unless the store has no state of `k` in the run `RID` and no folder for it.
    pub async fn assert_never_started(&self, k: &str) {
        assert_eq!(
            self.stored_in(&rid_ref(), k).await,
            None,
            "the store has a state of {k}"
        );
        let dir = self.step_files(k).dir;
        assert!(
            !Path::new(&dir).exists(),
            "the step folder of {k} exists: {dir}"
        );
    }

    /// The keys of the states of this run that the store holds and that name an entry.
    pub async fn stored_entries(&self, run: &RunRef) -> Vec<String> {
        self.fx
            .stored_steps(run)
            .await
            .into_iter()
            .map(|state| state.step.to_string())
            .filter(|k| is_entry(k))
            .collect()
    }

    // -------------------------------------------------------------- the end of an attempt

    /// The launch of `k` in this run that the launcher got last, for the end of its wait.
    fn last_launch(&self, run_id: &RunId, k: &str) -> StepLaunch {
        match self.launches_in(run_id, k).pop() {
            Some(launch) => launch,
            None => panic!(
                "the launcher was not called for {k} of the run {run_id}: {:?}",
                self.fx.names()
            ),
        }
    }

    /// TK4 for any run: writes the result of the attempt of `k` that was launched last to
    /// `result_file` of its `StepLaunch`, as the wrapper would, with one rename; sets the
    /// clock to `moment`; and ends the wait of `k`.
    pub fn end_at(&self, run_id: &RunId, k: &str, moment: Timestamp, exit: Exit) {
        let launch = self.last_launch(run_id, k);
        let result = StepResult {
            format: StepResult::FORMAT,
            run_id: run_id.clone(),
            step: launch.step.clone(),
            attempt: launch.attempt,
            // The attempt started at the moment that the clock still shows.
            started_at: self.fx.clock.now(),
            ended_at: moment,
            exit,
            stop: None,
            log_stop: None,
        };
        let bytes = match result.to_json() {
            Ok(bytes) => bytes,
            Err(error) => panic!("the result of {k} cannot be written: {error}"),
        };
        write_result(&launch.result_file, &bytes);
        self.fx.clock.set(moment);
        self.launcher.end(run_id, k);
    }

    /// "`K` ends with E at T0 + `secs` s", in the run `RID`.
    pub fn end(&self, k: &str, secs: u64, exit: Exit) {
        self.end_at(&rid(), k, at(secs), exit);
    }

    /// "The wait of `K` ends with no result at T0 + `secs` s", in the run `RID`.
    pub fn end_without(&self, k: &str, secs: u64) {
        self.fx.clock.set(at(secs));
        self.launcher.end(&rid(), k);
    }

    /// Waits until `k` of the run `RID` is launched and the state with its process is
    /// written: the second `K running`.
    pub async fn launched_now(&self, k: &str) {
        self.fx.launched(k).await;
    }

    /// "Every attempt that is launched ends with code 0": awaits the end of the run, and
    /// until then ends every attempt whose wait the engine awaits, one second after the
    /// moment that the clock shows, with the code that `codes` names for its key, or 0.
    pub async fn run_out(
        &self,
        run: StartedRun,
        codes: &[(&str, i32)],
    ) -> Result<RunStatus, RunError> {
        let mut task = tokio::task::spawn_local(run.end());
        loop {
            let next = poll_fn(|context| {
                if let Poll::Ready(answer) = Pin::new(&mut task).poll(context) {
                    return Poll::Ready(Err(answer));
                }
                if let Some(place) = self.launcher.awaited() {
                    return Poll::Ready(Ok(place));
                }
                self.launcher
                    .watch
                    .wakers
                    .borrow_mut()
                    .push(context.waker().clone());
                Poll::Pending
            });
            match within("the next launch or the end of the run", next).await {
                Ok((run_id, k)) => {
                    let code = codes
                        .iter()
                        .find(|(named, _)| *named == k)
                        .map_or(0, |(_, code)| *code);
                    let Some(moment) = self.fx.clock.now().checked_add(Duration::from_secs(1))
                    else {
                        panic!("the clock cannot be moved by one second");
                    };
                    self.end_at(&run_id, &k, moment, Exit::Exited { code });
                }
                Err(Ok(answer)) => return answer,
                Err(Err(error)) => {
                    panic!("the task that awaits the end of the run failed: {error}")
                }
            }
        }
    }

    // -------------------------------------------------------------- earlier runs

    /// "An earlier run `P(s, X)`" of TK5: a run of `demo/w` whose id is that of T0 − `s` s
    /// with the entropy 7, created through the `FileStore` of the fixture with the documents
    /// of the run of the fixture, and then written once with the status `X`. For `queued`
    /// nothing is written after the creation. No event of the fixture records it.
    pub async fn earlier(&self, s: u64, status: RunStatus) -> RunRef {
        let Some(started_at) = t0().checked_sub(Duration::from_secs(s)) else {
            panic!("T0 − {s} s is no timestamp");
        };
        let run_id = RunId::new(started_at, 7);
        let state = RunState {
            run_id: run_id.clone(),
            started_at,
            ..run_state(RunStatus::Queued, None)
        };
        let new = NewRun {
            state: state.clone(),
            context: RunContext {
                run_id: run_id.clone(),
                started_at,
                ..context(&self.body)
            },
            workflow: crate::support::text(&self.body).into_bytes(),
            steps: workflow_of(&self.body)
                .steps
                .iter()
                .map(|step| StepState {
                    run_id: run_id.clone(),
                    ..waiting(step.id.as_str())
                })
                .collect(),
        };
        let run = new.run_ref();
        let files = &self.fx.files;
        if let Err(error) = within("the creation of an earlier run", files.create_run(&new)).await {
            panic!("the store refuses the earlier run {run_id}: {error:?}");
        }
        if status == RunStatus::Queued {
            return run;
        }
        let finished = matches!(
            status,
            RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
        );
        let written = RunState {
            status,
            ended_at: finished
                .then(|| started_at.checked_add(Duration::from_secs(1)))
                .flatten(),
            ..state
        };
        let write = files.write_run_state(&written);
        if let Err(error) = within("the write of an earlier run", write).await {
            panic!("the store refuses the state {status} of the earlier run {run_id}: {error:?}");
        }
        run
    }
}

/// Writes a result as the wrapper would: the whole file at once, under its name.
fn write_result(result_file: &str, bytes: &[u8]) {
    let path = Path::new(result_file);
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!("cannot create the folder {}: {error}", parent.display());
    }
    let temporary = format!("{result_file}.stand-in");
    if let Err(error) = fs::write(&temporary, bytes) {
        panic!("cannot write the file {temporary}: {error}");
    }
    if let Err(error) = fs::rename(&temporary, path) {
        panic!("cannot move the result to {result_file}: {error}");
    }
}

// ------------------------------------------------------------------ the engine under test

/// `start_run`, which the case expects to succeed.
pub async fn started<G, H>(engine: &Hooked<G, H>, start: RunStart) -> StartedRun
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    match within("the answer of start_run", engine.start_run(start)).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    }
}

// ------------------------------------------------------------------ expected documents

/// The state of `k` of the run `RID` with this status and nothing else.
pub fn state_of(k: &str, status: StepStatus) -> StepState {
    StepState {
        step: key_of(k),
        ..step_state("a", status)
    }
}

/// The invocation of an entry of the run `RID`: this command, this working directory, the
/// machine `testhost` and this environment.
pub fn invocation(command: &str, workdir: &str, env: BTreeMap<String, String>) -> Invocation {
    Invocation {
        command: command.to_owned(),
        workdir: workdir.to_owned(),
        machine: "testhost".to_owned(),
        env,
    }
}

/// The open attempt 1 that started at T0 + `started` s and has nothing else.
pub fn open_attempt(started: u64) -> Attempt {
    Attempt {
        number: 1,
        started_at: at(started),
        ended_at: None,
        exit_code: None,
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    }
}

/// The one attempt of the state of an entry, which the case expects to have exactly one.
pub fn one_attempt(state: &StepState) -> &Attempt {
    let [attempt] = state.attempts.as_slice() else {
        panic!("{} has not one attempt: {state:?}", state.step);
    };
    attempt
}

/// Fails unless the state is `failed` with one attempt that started and ended at
/// T0 + `secs` s, has the reason `start_failed`, a `detail` that is not empty and no process.
pub fn assert_start_failed(state: &StepState, secs: u64) {
    assert_eq!(state.status, StepStatus::Failed, "{state:?}");
    let attempt = one_attempt(state);
    assert_eq!(attempt.number, 1);
    assert_eq!(attempt.started_at, at(secs), "{attempt:?}");
    assert_eq!(attempt.ended_at, Some(at(secs)), "{attempt:?}");
    assert_eq!(attempt.reason, Some(FailureReason::StartFailed));
    assert_eq!(attempt.exit_code, None);
    assert_eq!(attempt.process, None, "{attempt:?}");
    let detail = attempt.detail.as_deref().unwrap_or_default();
    assert!(!detail.is_empty(), "the attempt has no detail: {attempt:?}");
    assert_eq!(state.retry_at, None);
}

/// The queries of a look-back that the recording history got: every one has the scope of
/// `demo` and `w`, `active_only` false and the limit 1, the first asks for what follows
/// `run`, and every later one for what follows the `next` of the answer before it. Returns
/// their number.
pub fn assert_look_back(history: &RecHistory, run: &RunRef) -> usize {
    let queries = history.queries();
    let nexts = history.nexts();
    for (index, query) in queries.iter().enumerate() {
        assert_eq!(
            query.scope,
            RunScope::Workflow {
                space: demo(),
                workflow: w()
            },
            "the scope of the query {index}"
        );
        assert!(!query.active_only, "the query {index} asks for active runs");
        assert_eq!(query.limit, 1, "the limit of the query {index}");
        if index == 0 {
            assert_eq!(query.after, Some(run.clone()), "`after` of the first query");
        } else {
            assert!(
                nexts[index - 1].is_some(),
                "the answer {} had no next",
                index - 1
            );
            assert_eq!(
                query.after,
                nexts[index - 1],
                "`after` of the query {index}"
            );
        }
    }
    queries.len()
}
