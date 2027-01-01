//! The result check in the end sequence, with a checker that answers what the test tells
//! it: the unit cases 46 to 48, 50 and 51 of 205, and the unit test that the ruling of
//! design review 2 asks for CK8.
//!
//! A test waits for an event of the bench, never for time. A check that is held stays
//! pending until the test answers it or moves the clock past the limit.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use pero_contracts::state::{
    Actor, Exit, FailureReason, RunContext, RunState, RunStatus, StateFile, StepResult, StepState,
    StepStatus, Trigger,
};
use pero_contracts::{Duration, RunId};
use pero_state::{FileStore, NewRun, RunStore};

use super::broken::{RECORDER, record_the_log};
use super::support::{
    Bench, Events, HEAD, TOKEN_VALUE, TestLauncher, TestProvider, TestStore, at, demo, interval,
    key, names, rid, start, t0, w,
};
use crate::attempt::open;
use crate::check::CheckError;
use crate::{
    Adoption, CHECK_TIME_LIMIT, CheckFailure, CheckRequest, CheckVerdict, DETAIL_CHECK_TIMED_OUT,
    Engine, NoHistory, ResultChecker, RunStart, Unlimited,
};

/// One step with a `check` and no retry.
const CHKONE: &str =
    "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}\n";

/// What the checker of a test does with its next call.
enum Script {
    /// Answers this verdict at the first poll.
    Answer(CheckVerdict),
    /// Refuses with an error of this text, which has the cause `its cause`.
    Refuse(&'static str),
    /// Stays pending until the test gives the answer.
    Hold,
}

/// The error of the checker of a test.
#[derive(Debug, thiserror::Error)]
#[error("{text}")]
struct Refused {
    text: &'static str,
    #[source]
    cause: Cause,
}

#[derive(Debug, thiserror::Error)]
#[error("its cause")]
struct Cause;

/// A checker that judges nothing: it records its requests, pushes the event `check` for
/// every call, and does what the script of the test says.
struct TestChecker {
    events: Rc<Events>,
    script: RefCell<VecDeque<Script>>,
    requests: RefCell<Vec<CheckRequest>>,
    /// The answer of the test for the check that is held.
    answer: RefCell<Option<CheckVerdict>>,
    waiting: RefCell<Option<Waker>>,
}

impl TestChecker {
    fn new(bench: &Bench, script: impl IntoIterator<Item = Script>) -> Rc<TestChecker> {
        Rc::new(TestChecker {
            events: Rc::clone(&bench.events),
            script: RefCell::new(script.into_iter().collect()),
            requests: RefCell::default(),
            answer: RefCell::new(None),
            waiting: RefCell::new(None),
        })
    }

    /// Answers the check that is held.
    fn answer(&self, verdict: CheckVerdict) {
        *self.answer.borrow_mut() = Some(verdict);
        let waiting = self.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }

    fn asked(&self) -> usize {
        self.requests.borrow().len()
    }
}

impl ResultChecker for TestChecker {
    type Error = Refused;

    async fn check(&self, request: &CheckRequest) -> Result<CheckVerdict, Refused> {
        self.requests.borrow_mut().push(request.clone());
        self.events.push("check".to_owned());
        let next = self.script.borrow_mut().pop_front();
        match next {
            Some(Script::Answer(verdict)) => Ok(verdict),
            Some(Script::Refuse(text)) => Err(Refused { text, cause: Cause }),
            Some(Script::Hold) => {
                poll_fn(|context| {
                    if let Some(verdict) = self.answer.borrow_mut().take() {
                        return Poll::Ready(Ok(verdict));
                    }
                    *self.waiting.borrow_mut() = Some(context.waker().clone());
                    Poll::Pending
                })
                .await
            }
            None => panic!("the checker was called without an instruction of the test"),
        }
    }
}

type Checked = Engine<TestStore, TestProvider, TestLauncher, Unlimited, NoHistory, TestChecker>;

fn checked(bench: &Bench, checker: &Rc<TestChecker>) -> Checked {
    bench.engine().with_checker(Rc::clone(checker))
}

/// A verdict that failed, with a line that no other text of a test holds.
fn mismatch() -> CheckVerdict {
    CheckVerdict::Failed(CheckFailure::of(&CheckError::Mismatch {
        file: "/x/unit-r.json".to_owned(),
        schema: "/x/unit-s.json".to_owned(),
    }))
}

const MISMATCH_LINE: &str =
    "the result file /x/unit-r.json does not match the schema file /x/unit-s.json";

/// Case 48 (5.3): the text of the time limit names the limit.
#[test]
fn case_48_the_detail_of_a_check_out_of_time_names_the_limit() {
    assert_eq!(
        DETAIL_CHECK_TIMED_OUT,
        format!("the result check gave no answer within {CHECK_TIME_LIMIT}")
    );
    assert_eq!(CHECK_TIME_LIMIT, Duration::from_secs(10));
}

/// Case 46 (CK7, 200 E2): the result of an attempt is read once, whatever its check does,
/// and the checker is asked at most once for it.
#[tokio::test(flavor = "local")]
async fn case_46_the_result_of_an_attempt_is_read_once_when_a_check_follows() {
    // Without a check: the checker has no instruction, so a call would fail the test.
    let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n").await;
    let checker = TestChecker::new(&bench, []);
    let run = checked(&bench, &checker).start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(*bench.store.results_read.borrow(), names(&["a 1"]));
    assert_eq!(checker.asked(), 0);

    let rows = [
        (Script::Answer(CheckVerdict::Passed), RunStatus::Success),
        (Script::Answer(mismatch()), RunStatus::Failed),
        (Script::Refuse("the checker broke"), RunStatus::Failed),
        (Script::Hold, RunStatus::Failed),
    ];
    for (row, (script, expected)) in rows.into_iter().enumerate() {
        let held = matches!(script, Script::Hold);
        let bench = Bench::new(CHKONE).await;
        let checker = TestChecker::new(&bench, [script]);
        let run = checked(&bench, &checker).start_run(start()).await.unwrap();
        bench.events.seen_times("a running", 2).await;
        bench.clock.set(at(5));
        bench.launcher.end("a", 0);
        bench.events.seen("check").await;
        if held {
            // The check runs out of time.
            assert_eq!(bench.clock.next_deadline(), Some(at(15)), "row {row}");
            bench.clock.set(at(15));
        }
        assert_eq!(run.end().await.unwrap(), expected, "row {row}");

        assert_eq!(
            *bench.store.results_read.borrow(),
            names(&["a 1"]),
            "row {row}"
        );
        assert_eq!(checker.asked(), 1, "row {row}");
        // The request is built from the store, the state of the step and the workflow.
        let request = checker.requests.borrow()[0].clone();
        assert_eq!(request.output_dir, bench.output_dir("a"), "row {row}");
        assert_eq!(request.workdir, format!("{}/apps", bench.root), "row {row}");
        assert_eq!(request.check.file, "result.json", "row {row}");
        assert_eq!(request.check.schema, "schema.json", "row {row}");
        assert_eq!(bench.clock.pending_sleeps(), 0, "row {row}");
    }
}

/// Case 47 (LC1 to LC4, SC4): one line at `warn` for a check that could not be made and
/// one for a check that gave no answer in time; none for a check that passed or failed.
/// No line holds the `detail` of a failed check, a command text or a secret value.
#[tokio::test(flavor = "local")]
async fn case_47_what_a_check_logs() {
    record_the_log();
    const BODY: &str = "steps:\n  - {id: a, run: echo hidden-command, secrets: [TOKEN], check: {file: result.json, schema: schema.json}}\n";
    // The script; an entropy that no other test uses, so that the lines of the run are
    // found by its id; the line at `warn`, after the head of the run.
    let rows = [
        (Script::Answer(CheckVerdict::Passed), 2051, None),
        (Script::Answer(mismatch()), 2052, None),
        (
            Script::Refuse("the checker broke\nin two lines"),
            2053,
            Some(
                ", step a, attempt 1: the result check could not be made: the checker broke\u{fffd}in two lines: its cause",
            ),
        ),
        (
            Script::Hold,
            2054,
            Some(", step a, attempt 1: the result check gave no answer within 10s"),
        ),
    ];
    for (script, entropy, expected) in rows {
        let held = matches!(script, Script::Hold);
        let bench = Bench::new(BODY).await;
        let checker = TestChecker::new(&bench, [script]);
        let begin = RunStart::manual(demo(), w(), Actor::Daemon, interval(), entropy);
        let run = checked(&bench, &checker).start_run(begin).await.unwrap();
        let id = RunId::new(t0(), entropy).to_string();
        assert_eq!(run.run_ref().run_id.to_string(), id);
        bench.events.seen_times("a running", 2).await;
        bench.clock.set(at(5));
        bench.launcher.end("a", 0);
        bench.events.seen("check").await;
        if held {
            bench.clock.set(at(15));
        }
        run.end().await.unwrap();

        let lines = RECORDER.lines_of(&id);
        for (_, line) in &lines {
            assert!(!line.contains(TOKEN_VALUE), "{line}");
            assert!(!line.contains("hidden-command"), "{line}");
            assert!(!line.contains(MISMATCH_LINE), "{line}");
            assert!(!line.contains("unit-r.json"), "{line}");
            assert!(!line.chars().any(char::is_control), "{line:?}");
        }
        let warned: Vec<&str> = lines
            .iter()
            .filter(|(level, _)| *level == log::Level::Warn)
            .map(|(_, line)| line.as_str())
            .collect();
        let about_a_check = lines
            .iter()
            .filter(|(_, line)| line.contains("result check"))
            .count();
        match expected {
            None => {
                assert_eq!(warned, Vec::<&str>::new(), "entropy {entropy}");
                assert_eq!(about_a_check, 0, "entropy {entropy}");
            }
            Some(tail) => {
                let line = format!("run {id} of the workflow w in the space demo{tail}");
                assert_eq!(warned, vec![line.as_str()], "entropy {entropy}");
                assert_eq!(about_a_check, 1, "entropy {entropy}");
            }
        }
        assert!(
            !lines.iter().any(|(level, _)| *level == log::Level::Error),
            "{lines:?}"
        );
    }
}

/// Case 50 (CK2): a step state without an invocation. The checker is not called, no sleep
/// is created for the check, and the attempt gets `check_failed` with a line that says
/// what is missing.
///
/// 200 A5 rules such a state out for an attempt with a result, so the test takes up a run
/// that a store value of its own left behind: an open attempt of `a`, its result, and a
/// state that names no invocation.
#[tokio::test(flavor = "local")]
async fn case_50_a_state_without_an_invocation_fails_the_check_and_asks_nobody() {
    let bench = Bench::new(CHKONE).await;
    let text = format!("{HEAD}{CHKONE}");
    let read = pero_workflow::check_bytes(text.as_bytes());
    assert!(read.result.is_ok());

    let run_state = RunState {
        format: RunState::FORMAT,
        run_id: rid().run_id,
        space: rid().space,
        workflow: rid().workflow,
        status: RunStatus::Queued,
        started_at: t0(),
        ended_at: None,
        requests: Vec::new(),
    };
    let context = RunContext {
        format: RunContext::FORMAT,
        run_id: rid().run_id,
        space: rid().space,
        workflow: rid().workflow,
        workflow_version: 1,
        workflow_hash: read.hash,
        trigger: Trigger::Manual,
        started_by: Actor::Daemon,
        started_at: t0(),
        interval: interval(),
        run_attempt: 1,
        params: Default::default(),
        overridden: Default::default(),
        vars: Default::default(),
        source_root: None,
    };
    let step = StepState {
        format: StepState::FORMAT,
        run_id: rid().run_id,
        step: key("a"),
        status: StepStatus::Running,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: vec![open(1, t0())],
    };
    let seeding = FileStore::new(format!("{}/data", bench.root)).unwrap();
    let new = NewRun {
        state: run_state.clone(),
        context,
        workflow: text.into_bytes(),
        steps: vec![step],
    };
    seeding.create_run(&new).await.unwrap();
    seeding
        .write_run_state(&RunState {
            status: RunStatus::Running,
            ..run_state
        })
        .await
        .unwrap();
    drop(seeding);
    let result = StepResult {
        format: StepResult::FORMAT,
        run_id: rid().run_id,
        step: key("a"),
        attempt: 1,
        started_at: t0(),
        ended_at: at(5),
        exit: Exit::Exited { code: 0 },
        stop: None,
        log_stop: None,
    };
    let result_file = bench.files.attempt_files(&rid(), &key("a"), 1).result_file;
    let result_file = std::path::Path::new(&result_file);
    std::fs::create_dir_all(result_file.parent().unwrap()).unwrap();
    std::fs::write(result_file, result.to_json().unwrap()).unwrap();

    bench.clock.set(at(60));
    let checker = TestChecker::new(&bench, []);
    let Adoption::Driven(run) = checked(&bench, &checker).adopt(&rid()).await.unwrap() else {
        panic!("the run was not taken up");
    };
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    assert_eq!(checker.asked(), 0);
    assert_eq!(bench.events.count("check"), 0);
    let state = bench.step("a").await;
    assert_eq!(state.status, StepStatus::Failed);
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state.attempts[0].ended_at, Some(at(5)));
    assert_eq!(state.attempts[0].exit_code, Some(0));
    assert_eq!(state.attempts[0].reason, Some(FailureReason::CheckFailed));
    assert_eq!(
        state.attempts[0].detail.as_deref(),
        Some("the result check could not be made: the step state names no working directory")
    );
    assert_eq!(bench.clock.pending_sleeps(), 0);
}

/// RS1: an attempt that a later daemon finds with its result is checked in the same end
/// sequence, by the checker of that daemon, with the request built from the state of the
/// step and the workflow of the run.
#[tokio::test(flavor = "local")]
async fn an_attempt_that_is_taken_up_with_its_result_is_checked_by_the_later_engine() {
    let bench = Bench::new(CHKONE).await;
    // The first engine starts the attempt and is then left alone, as a daemon that died:
    // its launcher never reports the end.
    let first = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    let launch = bench.launcher.launch("a");
    bench.clock.set(at(5));
    let result = bench.launcher.result("a", Exit::Exited { code: 0 });
    std::fs::write(&launch.result_file, result.to_json().unwrap()).unwrap();

    bench.clock.set(at(60));
    let checker = TestChecker::new(&bench, [Script::Answer(mismatch())]);
    let Adoption::Driven(run) = checked(&bench, &checker).adopt(&rid()).await.unwrap() else {
        panic!("the run was not taken up");
    };
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    assert_eq!(checker.asked(), 1);
    let request = checker.requests.borrow()[0].clone();
    assert_eq!(request.output_dir, bench.output_dir("a"));
    assert_eq!(request.workdir, launch.workdir);
    let state = bench.step("a").await;
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state.attempts[0].ended_at, Some(at(5)));
    assert_eq!(state.attempts[0].reason, Some(FailureReason::CheckFailed));
    assert_eq!(state.attempts[0].detail.as_deref(), Some(MISMATCH_LINE));
    drop(first);
}

/// Case 51 (5.4; 200 section 8, rule 1): `with_gate`, `with_history` and `with_checker`
/// give an engine of the same type in each of their six orders, and each such engine
/// checks a run of one step once.
#[tokio::test(flavor = "local")]
async fn case_51_the_three_builders_give_the_same_engine_in_any_order() {
    async fn checks_once(bench: &Bench, checker: &Rc<TestChecker>, engine: Checked) {
        let run = engine.start_run(start()).await.unwrap();
        bench.events.seen_times("a running", 2).await;
        bench.launcher.end("a", 0);
        assert_eq!(run.end().await.unwrap(), RunStatus::Success);
        assert_eq!(checker.asked(), 1);
        assert_eq!(bench.step("a").await.status, StepStatus::Success);
    }
    let gate = || Rc::new(Unlimited);
    let history = || Rc::new(NoHistory);
    let passed = || [Script::Answer(CheckVerdict::Passed)];

    let bench = Bench::new(CHKONE).await;
    let checker = TestChecker::new(&bench, passed());
    let engine: Checked = bench
        .engine()
        .with_gate(gate())
        .with_history(history())
        .with_checker(Rc::clone(&checker));
    checks_once(&bench, &checker, engine).await;

    let bench = Bench::new(CHKONE).await;
    let checker = TestChecker::new(&bench, passed());
    let engine: Checked = bench
        .engine()
        .with_gate(gate())
        .with_checker(Rc::clone(&checker))
        .with_history(history());
    checks_once(&bench, &checker, engine).await;

    let bench = Bench::new(CHKONE).await;
    let checker = TestChecker::new(&bench, passed());
    let engine: Checked = bench
        .engine()
        .with_history(history())
        .with_gate(gate())
        .with_checker(Rc::clone(&checker));
    checks_once(&bench, &checker, engine).await;

    let bench = Bench::new(CHKONE).await;
    let checker = TestChecker::new(&bench, passed());
    let engine: Checked = bench
        .engine()
        .with_history(history())
        .with_checker(Rc::clone(&checker))
        .with_gate(gate());
    checks_once(&bench, &checker, engine).await;

    let bench = Bench::new(CHKONE).await;
    let checker = TestChecker::new(&bench, passed());
    let engine: Checked = bench
        .engine()
        .with_checker(Rc::clone(&checker))
        .with_gate(gate())
        .with_history(history());
    checks_once(&bench, &checker, engine).await;

    let bench = Bench::new(CHKONE).await;
    let checker = TestChecker::new(&bench, passed());
    let engine: Checked = bench
        .engine()
        .with_checker(Rc::clone(&checker))
        .with_history(history())
        .with_gate(gate());
    checks_once(&bench, &checker, engine).await;
}

/// CK8, the unit test that the ruling of design review 2 asks for (its B5): a retry that
/// came due while a check is under way is not started before the write of that check.
///
/// `a` waits for its retry, which is due at T0 + 35 s. `b` ends at T0 + 30 s and its check
/// is held; its limit is T0 + 40 s. The clock goes to T0 + 36 s: the retry of `a` is due,
/// and the check has not run out of time.
#[tokio::test(flavor = "local")]
async fn no_retry_that_came_due_is_started_while_a_check_is_under_way() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b, check: {file: result.json, schema: schema.json}}\n",
    )
    .await;
    let checker = TestChecker::new(&bench, [Script::Hold]);
    let run = checked(&bench, &checker).start_run(start()).await.unwrap();
    bench.events.seen_times("b running", 2).await;

    bench.clock.set(at(5));
    bench.launcher.end("a", 1);
    bench.events.seen("a waiting_for_retry").await;
    assert_eq!(bench.step("a").await.retry_at, Some(at(35)));

    bench.clock.set(at(30));
    bench.launcher.end("b", 0);
    bench.events.seen("check").await;
    // The wait of `a` for its retry, and the limit of the check of `b`.
    assert_eq!(bench.clock.pending_sleeps(), 2);

    bench.clock.set(at(36));
    for _ in 0..32 {
        tokio::task::yield_now().await;
    }
    // While the check is held: no launch of attempt 2 of `a`, and no write at all.
    assert_eq!(bench.launcher.launched(), ["a", "b"]);
    assert_eq!(bench.events.after("check"), Vec::<String>::new());
    assert_eq!(bench.step("a").await.status, StepStatus::WaitingForRetry);
    assert_eq!(bench.step("b").await.status, StepStatus::Running);

    checker.answer(CheckVerdict::Passed);
    bench.events.seen_times("a running", 4).await;
    // First the one write of the end of `b`, and only then the start of attempt 2.
    assert_eq!(
        bench.events.after("check"),
        names(&["b success", "a running", "start a", "a running"])
    );
    let order: Vec<String> = bench
        .launcher
        .launches
        .borrow()
        .iter()
        .map(|launch| format!("{} {}", launch.step, launch.attempt))
        .collect();
    assert_eq!(order, names(&["a 1", "b 1", "a 2"]));

    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(checker.asked(), 1);
    assert_eq!(bench.clock.pending_sleeps(), 0);
}
