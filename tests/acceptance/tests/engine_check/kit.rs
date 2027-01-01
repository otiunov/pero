//! What the frozen support file of task 200 lacks for the cases of this task (specification,
//! TC3 to TC6): the workflow texts and the two files of a check, the stand-ins for the
//! checker, the counting clock, the engines of the cases, the end of an attempt after the
//! first one (201 TH4, written again here), the end of an entry of a close (202 TK4) and the
//! waits of a test. Everything here is built from the public items of that file and of
//! `pero_engine`.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::fs;
use std::future::poll_fn;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Poll, Waker};

use pero_acceptance::within;
use pero_contracts::state::{Attempt, Exit, StateFile, StepKey, StepResult, StepState};
use pero_contracts::workflow::ResultCheck;
use pero_contracts::{Clock, ManualClock, SharedClock, Sleep, Timestamp};
use pero_engine::{
    CHECK_TIME_LIMIT, CheckRequest, CheckVerdict, Engine, Gate, NoHistory, ResultChecker, RunStart,
    StartedRun, StepLaunch, Unlimited, check_result,
};
use pero_state::{AttemptFiles, RunStore};

use crate::support::{
    Event, Fixture, Log, RecLauncher, RecProvider, RecStore, at, key, result, rid, rid_ref,
};

// ------------------------------------------------------------------ the workflow texts

/// `CHKONE` of the test cases.
pub const CHKONE: &str =
    "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}\n";

/// `CHK` of the test cases.
pub const CHK: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `CHKR` of the test cases.
pub const CHKR: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}, retries: {attempts: 2, delay: 30s}}\n";

/// `CHKSIDE` of the test cases.
pub const CHKSIDE: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b}\n";

/// `CHKPAR` of the test cases.
pub const CHKPAR: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}\n  - {id: b, run: echo b}\n";

/// `CHK2` of the test cases.
pub const CHK2: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}\n  - {id: b, run: echo b, check: {file: result.json, schema: schema.json}}\n";

/// `CHKWD` of the test cases.
pub const CHKWD: &str = "steps:\n  - {id: a, run: echo a, workdir: jobs/export, check: {file: ./out//result.json, schema: schemas/./s.json}}\n";

/// `CHKBAD` of the test cases.
pub const CHKBAD: &str = "steps:\n  - {id: a, run: echo a, check: {file: ../result.json, schema: schema.json}, retries: {attempts: 2}}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `CHKHOOK` of the test cases.
pub const CHKHOOK: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}\non_success:\n  - {run: echo ok}\non_failure:\n  - {run: echo bad}\n";

// ------------------------------------------------------------------ the two files

/// The schema `S` of the test cases.
pub const S: &str = r#"{"type":"object","required":["rows"],"properties":{"rows":{"type":"integer","minimum":1}},"additionalProperties":false}"#;

/// `<ROOT>/apps`.
pub fn apps(fx: &Fixture) -> String {
    format!("{}/apps", fx.root)
}

/// `OUT(x)` of the test cases.
pub fn out(fx: &Fixture, x: &str) -> String {
    fx.step_files(x).output_dir
}

/// The schema file: `ROOT/apps/schema.json`.
pub fn schema_file(fx: &Fixture) -> String {
    format!("{}/schema.json", apps(fx))
}

/// The result file: `OUT(a)/result.json`.
pub fn result_file(fx: &Fixture) -> String {
    format!("{}/result.json", out(fx, "a"))
}

/// Writes a file of a case. Its folder is there already.
pub fn put(path: &str, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// Writes or replaces the schema file.
pub fn put_schema(fx: &Fixture, text: &str) {
    put(&schema_file(fx), text.as_bytes());
}

/// Writes or replaces the result file. The engine has created `OUT(a)` before the launch of
/// `a` (200 A3), and a test writes the file after that launch.
pub fn put_result(fx: &Fixture, text: &str) {
    put(&result_file(fx), text.as_bytes());
}

/// A bound on a size as a length.
pub fn bytes(bound: u64) -> usize {
    match usize::try_from(bound) {
        Ok(bound) => bound,
        Err(error) => panic!("the bound {bound} is no length: {error}"),
    }
}

/// `MISMATCH` of the test cases.
pub fn mismatch(fx: &Fixture) -> String {
    format!(
        "the result file {} does not match the schema file {}",
        result_file(fx),
        schema_file(fx)
    )
}

/// The `check` that `C` of the workflow texts names.
pub fn check() -> ResultCheck {
    ResultCheck {
        file: "result.json".to_owned(),
        schema: "schema.json".to_owned(),
    }
}

/// `REQ(x)` of the test cases.
pub fn req(fx: &Fixture, x: &str) -> CheckRequest {
    CheckRequest::new(out(fx, x), apps(fx), check())
}

// ------------------------------------------------------------------ the time limit

/// The moment at which a check that was called at T0 + `secs` s runs out of its time.
pub fn limit_after(secs: u64) -> Timestamp {
    at(secs + limit_secs())
}

/// `CHECK_TIME_LIMIT` in seconds.
pub fn limit_secs() -> u64 {
    CHECK_TIME_LIMIT.as_secs()
}

/// One millisecond before `moment`.
pub fn just_before(moment: Timestamp) -> Timestamp {
    match Timestamp::from_unix_millis(moment.as_unix_millis() - 1) {
        Ok(before) => before,
        Err(error) => panic!("no timestamp one millisecond before {moment}: {error}"),
    }
}

// ------------------------------------------------------------------ the counting clock

/// The counting clock of TC4: it passes `now` and `sleep_until` on to the `ManualClock` of
/// the fixture and counts every `sleep_until`. The default `sleep` of the trait reaches
/// `sleep_until`, so every sleep that the engine creates is counted once.
pub struct CountingClock {
    inner: Arc<ManualClock>,
    sleeps: AtomicUsize,
}

impl CountingClock {
    /// "The sleeps counted".
    pub fn sleeps(&self) -> usize {
        self.sleeps.load(Ordering::SeqCst)
    }
}

impl Clock for CountingClock {
    fn now(&self) -> Timestamp {
        self.inner.now()
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        self.sleeps.fetch_add(1, Ordering::SeqCst);
        self.inner.sleep_until(deadline)
    }
}

// ------------------------------------------------------------------ the checkers

/// The names of the events of the fixture as they stand.
fn names_of(log: &Log) -> Vec<String> {
    log.events().iter().map(Event::name).collect()
}

/// One call of a checker: the request, and the names of the events at that moment.
#[derive(Debug, Clone)]
pub struct Asked {
    pub request: CheckRequest,
    pub events: Vec<String>,
}

/// The judging checker of TC4: it keeps every request, and answers at the first poll with
/// what `check_result` says of the members of the request.
pub struct Judging {
    log: Rc<Log>,
    asked: RefCell<Vec<Asked>>,
}

impl Judging {
    /// Every call, in order.
    pub fn asked(&self) -> Vec<Asked> {
        self.asked.borrow().clone()
    }

    /// "The requests".
    pub fn requests(&self) -> Vec<CheckRequest> {
        self.asked().into_iter().map(|call| call.request).collect()
    }
}

impl ResultChecker for Judging {
    type Error = Infallible;

    async fn check(&self, request: &CheckRequest) -> Result<CheckVerdict, Infallible> {
        self.asked.borrow_mut().push(Asked {
            request: request.clone(),
            events: names_of(&self.log),
        });
        Ok(CheckVerdict::from(check_result(
            &request.output_dir,
            &request.workdir,
            &request.check,
        )))
    }
}

/// The error of the scripted checker: its `Display` text is the text that the test gave, and
/// its cause, when the test gave one, is an error with the text of the cause.
#[derive(Debug)]
pub struct Refusal {
    text: String,
    cause: Option<Cause>,
}

/// The cause of a [`Refusal`].
#[derive(Debug)]
struct Cause(String);

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

impl fmt::Display for Cause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for Cause {}

impl Error for Refusal {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_ref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

/// What the scripted checker does with one call.
pub enum Instruction {
    /// Answers this verdict at the first poll.
    Answer(CheckVerdict),
    /// Refuses at the first poll with an error of this text and, when given, this cause.
    Refuse(Refusal),
    /// Stays pending until the test gives the answer.
    Hold,
}

impl Instruction {
    /// *Refuse* with a text.
    pub fn refuse(text: &str) -> Instruction {
        Instruction::Refuse(Refusal {
            text: text.to_owned(),
            cause: None,
        })
    }

    /// *Refuse* with a text and a cause.
    pub fn refuse_because(text: &str, cause: &str) -> Instruction {
        Instruction::Refuse(Refusal {
            text: text.to_owned(),
            cause: Some(Cause(cause.to_owned())),
        })
    }
}

/// A check that the scripted checker holds.
#[derive(Default)]
struct Held {
    answer: RefCell<Option<CheckVerdict>>,
    waiting: RefCell<Option<Waker>>,
}

/// What the scripted checker and its held futures share.
struct Script {
    log: Rc<Log>,
    instructions: RefCell<VecDeque<Instruction>>,
    asked: RefCell<Vec<Asked>>,
    /// The checks that are held and have no answer yet, in the order of their calls.
    held: RefCell<VecDeque<Rc<Held>>>,
    /// For every held check that was dropped before it gave an answer: the names of the
    /// events at that moment.
    drops: RefCell<Vec<Vec<String>>>,
    /// Who waits for a check to be held.
    watchers: RefCell<Vec<Waker>>,
}

/// A held check inside its future. Dropped before the future has given its answer, it counts
/// the drop.
struct Holding {
    script: Rc<Script>,
    held: Rc<Held>,
    answered: bool,
}

impl Drop for Holding {
    fn drop(&mut self) {
        self.script
            .held
            .borrow_mut()
            .retain(|held| !Rc::ptr_eq(held, &self.held));
        if !self.answered {
            let events = names_of(&self.script.log);
            self.script.drops.borrow_mut().push(events);
        }
    }
}

/// The scripted checker of TC4: it keeps every request, and for each call it takes the next
/// instruction that the test gave it. A call without an instruction fails the test.
pub struct Scripted {
    script: Rc<Script>,
}

impl Scripted {
    /// The scripted checker with these instructions, in the order of the calls.
    pub fn new(fx: &Fixture, instructions: Vec<Instruction>) -> Rc<Scripted> {
        Rc::new(Scripted {
            script: Rc::new(Script {
                log: Rc::clone(&fx.log),
                instructions: RefCell::new(instructions.into()),
                asked: RefCell::default(),
                held: RefCell::default(),
                drops: RefCell::default(),
                watchers: RefCell::default(),
            }),
        })
    }

    /// Every call, in order.
    pub fn asked(&self) -> Vec<Asked> {
        self.script.asked.borrow().clone()
    }

    /// "The requests".
    pub fn requests(&self) -> Vec<CheckRequest> {
        self.asked().into_iter().map(|call| call.request).collect()
    }

    /// "The drops": for every held check that was dropped without an answer, the names of the
    /// events at that moment.
    pub fn drops(&self) -> Vec<Vec<String>> {
        self.script.drops.borrow().clone()
    }

    /// "The test answers V": gives the check that is held longest its answer.
    pub fn answer(&self, verdict: CheckVerdict) {
        let Some(held) = self.script.held.borrow_mut().pop_front() else {
            panic!("the scripted checker holds no check that the test could answer");
        };
        *held.answer.borrow_mut() = Some(verdict);
        let waiting = held.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }

    /// Completes when the checker holds a check.
    async fn holding(&self) {
        poll_fn(|context| {
            if !self.script.held.borrow().is_empty() {
                return Poll::Ready(());
            }
            self.script
                .watchers
                .borrow_mut()
                .push(context.waker().clone());
            Poll::Pending
        })
        .await;
    }
}

impl ResultChecker for Scripted {
    type Error = Refusal;

    async fn check(&self, request: &CheckRequest) -> Result<CheckVerdict, Refusal> {
        let script = &self.script;
        script.asked.borrow_mut().push(Asked {
            request: request.clone(),
            events: names_of(&script.log),
        });
        let instruction = script.instructions.borrow_mut().pop_front();
        match instruction {
            None => panic!("the scripted checker was called without an instruction: {request:?}"),
            Some(Instruction::Answer(verdict)) => Ok(verdict),
            Some(Instruction::Refuse(refusal)) => Err(refusal),
            Some(Instruction::Hold) => {
                let held = Rc::new(Held::default());
                script.held.borrow_mut().push_back(Rc::clone(&held));
                let mut holding = Holding {
                    script: Rc::clone(script),
                    held: Rc::clone(&held),
                    answered: false,
                };
                let watchers: Vec<Waker> = script.watchers.borrow_mut().drain(..).collect();
                for waker in watchers {
                    waker.wake();
                }
                let verdict = poll_fn(|context| {
                    if let Some(verdict) = held.answer.borrow_mut().take() {
                        return Poll::Ready(verdict);
                    }
                    *held.waiting.borrow_mut() = Some(context.waker().clone());
                    Poll::Pending
                })
                .await;
                holding.answered = true;
                Ok(verdict)
            }
        }
    }
}

// ------------------------------------------------------------------ the engines

/// The engine of the fixture with the gate `G` and the checker `C`.
pub type Checked<C, G = Unlimited> = Engine<RecStore, RecProvider, RecLauncher, G, NoHistory, C>;

/// An engine of TC5 with its checker and its counting clock.
pub struct Bench<C> {
    pub engine: Checked<C>,
    pub checker: Rc<C>,
    pub clock: Arc<CountingClock>,
}

/// `Engine::new` with the store, the spaces, the provider and the launcher of the fixture,
/// the counting clock and `Fixture::settings()`, then `with_checker` (TC5).
fn bench<C: ResultChecker + 'static>(fx: &Fixture, checker: Rc<C>) -> Bench<C> {
    let counting = Arc::new(CountingClock {
        inner: Arc::clone(&fx.clock),
        sleeps: AtomicUsize::new(0),
    });
    let clock: SharedClock = counting.clone();
    let engine = Engine::new(
        Rc::clone(&fx.store),
        Rc::clone(&fx.spaces),
        Rc::clone(&fx.provider),
        Rc::clone(&fx.launcher),
        clock,
        Fixture::settings(),
    )
    .with_checker(Rc::clone(&checker));
    Bench {
        engine,
        checker,
        clock: counting,
    }
}

/// "The judging engine".
pub fn judging(fx: &Fixture) -> Bench<Judging> {
    let checker = Rc::new(Judging {
        log: Rc::clone(&fx.log),
        asked: RefCell::default(),
    });
    bench(fx, checker)
}

/// "The scripted engine", with these instructions.
pub fn scripted(fx: &Fixture, instructions: Vec<Instruction>) -> Bench<Scripted> {
    bench(fx, Scripted::new(fx, instructions))
}

/// `start_run`, which the case expects to succeed, for an engine with any gate and any
/// checker.
pub async fn started<G, C>(engine: &Checked<C, G>, start: RunStart) -> StartedRun
where
    G: Gate + 'static,
    C: ResultChecker + 'static,
{
    match within("the answer of start_run", engine.start_run(start)).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    }
}

// ------------------------------------------------------------------ the end of an attempt

/// `ATT(x, n)` of the test cases.
pub fn att(fx: &Fixture, x: &str, n: u32) -> AttemptFiles {
    fx.store.attempt_files(&rid_ref(), &key(x), n)
}

/// The key that the text `k` names: a step, such as `a`, or an entry, such as
/// `on_failure.0`.
pub fn key_of(k: &str) -> StepKey {
    match k.parse() {
        Ok(key) => key,
        Err(error) => panic!("{k:?} is no step key: {error}"),
    }
}

/// The launches of `k` in the run `RID`, in their order.
pub fn launches_of(fx: &Fixture, k: &str) -> Vec<StepLaunch> {
    let key = key_of(k);
    fx.launches()
        .into_iter()
        .filter(|launch| launch.run_id == rid() && launch.step == key)
        .collect()
}

/// The result of the attempt `n` of the step `x`: as `result` of the support file, with
/// this number. The engine does not read `started_at` of a result, so T0 serves for every
/// attempt (201 TH4).
pub fn result_of(x: &str, n: u32, secs: u64, exit: Exit) -> StepResult {
    StepResult {
        attempt: n,
        ..result(x, secs, exit)
    }
}

/// Writes a result as the wrapper would: the whole file at once, under its name, with one
/// rename.
fn write_result(result_file: &str, result: &StepResult) {
    let bytes = match result.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("the result for {result_file} cannot be written: {error}"),
    };
    let path = Path::new(result_file);
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!("cannot create the folder {}: {error}", parent.display());
    }
    let temporary = format!("{result_file}.stand-in");
    if let Err(error) = fs::write(&temporary, &bytes) {
        panic!("cannot write the file {temporary}: {error}");
    }
    if let Err(error) = fs::rename(&temporary, path) {
        panic!("cannot move the result to {result_file}: {error}");
    }
}

/// "Attempt `n` of `x` ends with this result at T0 + `secs` s" (201 TH4): writes the result
/// to `ATT(x, n).result_file`, sets the clock and ends the wait of `x`.
///
/// The attempt `n` must be the one that the launcher started last for `x`, and the launcher
/// must have been given that path for it: a wrapper writes where its launch says, and the
/// engine reads where the store says.
pub fn end_attempt_with(fx: &Fixture, x: &str, n: u32, secs: u64, result: &StepResult) {
    let Some(launch) = launches_of(fx, x).pop() else {
        panic!("the launcher was not called for the step {x}");
    };
    assert_eq!(
        launch.attempt, n,
        "the number of the attempt of {x} that the launcher started last"
    );
    let result_file = att(fx, x, n).result_file;
    assert_eq!(
        launch.result_file, result_file,
        "the result file that the launcher got for the attempt {n} of {x}"
    );
    write_result(&result_file, result);
    fx.end_without(x, secs);
}

/// "Attempt `n` of `x` ends with E at T0 + `secs` s", with no `stop` and no `log_stop`.
pub fn end_attempt(fx: &Fixture, x: &str, n: u32, secs: u64, exit: Exit) {
    end_attempt_with(fx, x, n, secs, &result_of(x, n, secs, exit));
}

/// "The entry `k` ends with code 0 at T0 + `secs` s" (202 TK4): writes the result of the
/// attempt of `k` that was launched last to `result_file` of its `StepLaunch`, with one
/// rename, sets the clock and ends the wait of `k`.
pub fn end_entry(fx: &Fixture, k: &str, secs: u64) {
    let Some(launch) = launches_of(fx, k).pop() else {
        panic!("the launcher was not called for the entry {k}");
    };
    let result = StepResult {
        format: StepResult::FORMAT,
        run_id: rid(),
        step: launch.step.clone(),
        attempt: launch.attempt,
        // The attempt started at the moment that the clock still shows.
        started_at: fx.clock.now(),
        ended_at: at(secs),
        exit: Exit::Exited { code: 0 },
        stop: None,
        log_stop: None,
    };
    write_result(&launch.result_file, &result);
    fx.end_without(k, secs);
}

// ------------------------------------------------------------------ what a test awaits

/// Waits until the clock of the fixture holds `count` pending sleeps (TC6).
pub async fn pending(fx: &Fixture, count: usize) {
    within(
        &format!("{count} pending sleep(s) of the clock"),
        fx.clock.wait_for_pending(count),
    )
    .await;
}

/// "The check of `x` is held", after the end of the attempt of `x`: waits for one pending
/// sleep of the clock, and for the call that the scripted checker holds. An engine that
/// calls the checker as CK3 says has made the call when its sleep is there.
pub async fn held(fx: &Fixture, checker: &Scripted) {
    pending(fx, 1).await;
    within("a check that the scripted checker holds", checker.holding()).await;
}

/// Waits until the attempt `n` of the step `x` is launched and the state with its process
/// is written, for a step whose earlier attempts all came to a launch: every such attempt
/// brings two writes `x running`.
pub async fn launched_again(fx: &Fixture, x: &str, n: usize) {
    fx.seen_times(&format!("{x} running"), 2 * n).await;
}

// ------------------------------------------------------------------ the list of events

/// The events after the first launch of each of these steps: after the last of their second
/// writes `x running`.
fn events_after_first_launches(fx: &Fixture, steps: &[&str]) -> Vec<Event> {
    let all = fx.events();
    let mut last = 0;
    for x in steps {
        let name = format!("{x} running");
        let second = all
            .iter()
            .enumerate()
            .filter(|(_, event)| event.name() == name)
            .map(|(index, _)| index)
            .nth(1);
        let Some(second) = second else {
            panic!("the step {x} was not launched: {:?}", fx.names());
        };
        last = last.max(second);
    }
    all[last + 1..].to_vec()
}

/// The names of the events after the first launch of each of these steps.
pub fn after_first_launches(fx: &Fixture, steps: &[&str]) -> Vec<String> {
    events_after_first_launches(fx, steps)
        .iter()
        .map(Event::name)
        .collect()
}

/// The names of the events after the first launch of each of these steps that are a write
/// or a launch.
pub fn writes_and_launches_after(fx: &Fixture, steps: &[&str]) -> Vec<String> {
    events_after_first_launches(fx, steps)
        .iter()
        .filter(|event| event.is_write() || event.is_launch())
        .map(Event::name)
        .collect()
}

/// The one document of the one write of this name: `a failed`.
pub fn write_named(fx: &Fixture, name: &str) -> StepState {
    let mut writes: Vec<StepState> = fx
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Step { state, .. } if format!("{} {}", state.step, state.status) == name => {
                Some(*state)
            }
            _ => None,
        })
        .collect();
    let Some(write) = writes.pop() else {
        panic!("no write {name:?} in {:?}", fx.names());
    };
    assert!(
        writes.is_empty(),
        "more than one write {name:?} in {:?}",
        fx.names()
    );
    write
}

/// "The quartet of `k`": `k waiting`, `k running`, `start k`, `k running`.
pub fn quartet(k: &str) -> Vec<String> {
    vec![
        format!("{k} waiting"),
        format!("{k} running"),
        format!("start {k}"),
        format!("{k} running"),
    ]
}

// ------------------------------------------------------------------ the documents

/// "The attempt of `x`": the one attempt of a state that has exactly one.
pub fn one_attempt(state: &StepState) -> &Attempt {
    let [attempt] = state.attempts.as_slice() else {
        panic!("{} has not one attempt: {state:?}", state.step);
    };
    attempt
}
