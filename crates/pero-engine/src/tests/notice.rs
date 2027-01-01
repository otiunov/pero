//! A notice without a run: what the acceptance tests cannot reach from outside. The cases
//! are the unit cases 29 to 37 of `tasks/206-engine-notify-without-run/test-cases.md`, with
//! the two additions of the ruling in `design-review-1.md` (B.1 in case 35, B.4 in case 32).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use pero_contracts::state::{Attempt, FailureReason, StepResult};
use pero_contracts::workflow::Hook;
use pero_contracts::{RunId, SharedClock, SpaceName};
use pero_state::{CommandError, CommandFiles, CommandStore, CommandSweep, FileStore, LogRead};
use pero_wrapper::StartError;

use super::broken::{RECORDER, record_the_log};
use super::support::{
    Bench, TOKEN_VALUE, TestLauncher, TestProvider, TestStarted, at, demo, key, t0, w,
};
use crate::notice::Call;
use crate::{
    CheckRequest, CheckVerdict, DETAIL_NO_RESULT, Engine, EngineSettings, NoCheckerError, Notice,
    NoticeCommandError, NoticeError, ResultChecker, StepLaunch, StepLauncher, error_line,
};

const K0: &str = "notify_failed.0";
const K1: &str = "notify_failed.1";

/// A space file with one default command.
const ONE: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\n";

/// A space file with two default commands.
const PAIR: &str = "[[notify.failed]]\nrun = \"echo n0\"\ntimeout = \"30s\"\n\n[[notify.failed]]\nrun = \"echo n1\"\ntimeout = \"30s\"\n";

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

/// The id number `n` of a call with the entropy 7, made at T0 + `secs` seconds.
fn id(secs: u64, n: u32) -> RunId {
    RunId::new(at(secs), 7 + n)
}

fn note(space: SpaceName) -> Notice {
    Notice::new(space, "the workflow file pero/w.yaml is rejected", 7).workflow(w())
}

// ---------------------------------------------------------------------- the stand-ins

/// What the recording store answers to a `create_command` in place of the file store.
enum Create {
    NotAFolder,
    Taken,
}

/// A `CommandStore` around the `FileStore` of a bench, and nothing else: it is no
/// `RunStore` and no `WorkflowStore`. It records every call and can refuse.
struct RecCommands {
    files: Rc<FileStore>,
    calls: RefCell<Vec<String>>,
    /// The answers of the next calls of `create_command`; after them the file store answers.
    creates: RefCell<VecDeque<Create>>,
    /// How many of the next calls of `remove_command` fail.
    removals_fail: Cell<u32>,
}

impl RecCommands {
    fn new(bench: &Bench) -> Rc<RecCommands> {
        Rc::new(RecCommands {
            files: Rc::clone(&bench.files),
            calls: RefCell::default(),
            creates: RefCell::default(),
            removals_fail: Cell::new(0),
        })
    }

    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl CommandStore for RecCommands {
    async fn create_command(&self, command: &RunId) -> Result<CommandFiles, CommandError> {
        self.calls.borrow_mut().push(format!("create {command}"));
        let answer = self.creates.borrow_mut().pop_front();
        match answer {
            Some(Create::NotAFolder) => Err(CommandError::NotAFolder {
                path: "/stand-in/commands".to_owned(),
            }),
            Some(Create::Taken) => Err(CommandError::IdTaken {
                command: command.clone(),
                path: format!("/stand-in/commands/{command}"),
            }),
            None => self.files.create_command(command).await,
        }
    }

    async fn command_result(&self, command: &RunId) -> Result<Option<StepResult>, CommandError> {
        self.calls.borrow_mut().push(format!("result {command}"));
        self.files.command_result(command).await
    }

    async fn command_log(
        &self,
        command: &RunId,
        limit: Option<NonZeroU32>,
        max_bytes: Option<NonZeroU32>,
    ) -> Result<LogRead, CommandError> {
        self.calls.borrow_mut().push(format!("log {command}"));
        self.files.command_log(command, limit, max_bytes).await
    }

    async fn remove_command(&self, command: &RunId) -> Result<bool, CommandError> {
        self.calls.borrow_mut().push(format!("remove {command}"));
        if self.removals_fail.get() > 0 {
            self.removals_fail.set(self.removals_fail.get() - 1);
            return Err(CommandError::NotOwned {
                command: command.clone(),
            });
        }
        self.files.remove_command(command).await
    }

    async fn sweep_commands(&self) -> Result<CommandSweep, CommandError> {
        self.calls.borrow_mut().push("sweep".to_owned());
        self.files.sweep_commands().await
    }
}

/// A launcher around the one of the bench that refuses one command, or panics.
struct Odd {
    inner: Rc<TestLauncher>,
    refused: Option<&'static str>,
    panics: bool,
}

impl StepLauncher for Odd {
    type Started = TestStarted;

    async fn start(&self, launch: StepLaunch) -> Result<TestStarted, StartError> {
        assert!(!self.panics, "the launcher of the test panics");
        if self.refused == Some(launch.step.to_string().as_str()) {
            return Err(StartError::Spawn {
                executable: PathBuf::from("/stand-in/pero"),
                source: std::io::Error::other("no such program"),
            });
        }
        self.inner.start(launch).await
    }
}

/// Something that is no `Gate`.
struct NoGate;

/// Something that is no `HistoryStore`.
struct NoPast;

/// Something that is no `ResultChecker`.
struct NoCheck;

/// A `ResultChecker` that is not the one of `Engine::new`. A notice never asks it.
struct OtherChecker;

impl ResultChecker for OtherChecker {
    type Error = NoCheckerError;

    async fn check(&self, _request: &CheckRequest) -> Result<CheckVerdict, NoCheckerError> {
        panic!("a notice without a run asked the result checker");
    }
}

type Bare<S, L> = Engine<S, TestProvider, L, NoGate, NoPast, NoCheck>;

/// An engine built by a struct literal, so with a store that is a `CommandStore` alone, a
/// gate that is no gate, a history that is no history and a checker that is no checker.
/// It names every member of `Engine`: a task that adds one adds it here.
fn bare<S, L>(bench: &Bench, store: &Rc<S>, launcher: &Rc<L>) -> Bare<S, L> {
    let clock: SharedClock = bench.clock.clone();
    Engine {
        store: Rc::clone(store),
        spaces: Rc::clone(&bench.spaces),
        secrets: bench.provider(),
        launcher: Rc::clone(launcher),
        gate: Rc::new(NoGate),
        history: Rc::new(NoPast),
        checker: Rc::new(NoCheck),
        clock,
        settings: Rc::new(EngineSettings::new("/usr/bin:/bin", "testhost")),
        held: Rc::default(),
    }
}

fn place(bench: &Bench, id: &RunId) -> String {
    format!("{}/data/commands/{id}", bench.root)
}

// ---------------------------------------------------------------------- the cases

/// Case 29 (XA2, XA6): a command without a timeout does not start, and nothing is called.
#[tokio::test(flavor = "local")]
async fn case_29_a_command_without_a_timeout_does_not_start() {
    let bench = Bench::with_space("demo", ONE);
    let store = RecCommands::new(&bench);
    let clock: SharedClock = bench.clock.clone();
    let mut call = Call {
        store: Rc::clone(&store),
        secrets: bench.provider(),
        launcher: Rc::clone(&bench.launcher),
        clock,
        space: demo(),
        told: "the space demo".to_owned(),
        apps_roots: vec![format!("{}/apps", bench.root)],
        source_root: None,
        env: BTreeMap::new(),
        entropy: 7,
        made: 0,
    };
    let hook = Hook {
        workdir: None,
        run: "echo n0".to_owned(),
        timeout: None,
        secrets: Vec::new(),
    };

    let command = call.command(0, &hook).await;

    assert_eq!(command.key, key(K0));
    assert_eq!(
        command.attempt,
        Attempt {
            number: 1,
            started_at: t0(),
            ended_at: Some(t0()),
            exit_code: None,
            signal: None,
            reason: Some(FailureReason::StartFailed),
            detail: Some("the step notify_failed.0 has no timeout".to_owned()),
            process: None,
            log_stop: None,
        }
    );
    assert!(!command.succeeded());
    assert!(store.calls().is_empty());
    assert!(bench.events.names().is_empty());
    assert_eq!(call.made, 0);
}

/// Case 30, first form (XE2, XR1, XN2, XL3): for every command the place is made, the
/// result read once and the place removed once; the log and the sweep are never asked.
#[tokio::test(flavor = "local")]
async fn case_30_the_store_is_asked_exactly_what_the_statements_say() {
    let bench = Bench::with_space("demo", PAIR);
    bench.launcher.auto(&[]);
    let store = RecCommands::new(&bench);
    let engine = bare(&bench, &store, &bench.launcher);

    let report = engine.notify_failed(note(demo())).await.unwrap();

    assert_eq!(report.commands.len(), 2);
    assert!(report.commands.iter().all(|command| command.succeeded()));
    let (first, second) = (id(0, 0), id(0, 1));
    assert_eq!(
        store.calls(),
        [
            format!("create {first}"),
            format!("result {first}"),
            format!("remove {first}"),
            format!("create {second}"),
            format!("result {second}"),
            format!("remove {second}"),
        ]
    );
    assert_eq!(bench.launcher.launched(), [K0, K1]);
}

/// Case 30, second form (XR1, XE2): a launch that is refused has its place made and
/// removed, and no result is read for it.
#[tokio::test(flavor = "local")]
async fn case_30_form_2_a_refused_launch_reads_no_result() {
    let bench = Bench::with_space("demo", PAIR);
    bench.launcher.auto(&[]);
    let store = RecCommands::new(&bench);
    let launcher = Rc::new(Odd {
        inner: Rc::clone(&bench.launcher),
        refused: Some(K0),
        panics: false,
    });
    let engine = bare(&bench, &store, &launcher);

    let report = engine.notify_failed(note(demo())).await.unwrap();

    let first = &report.commands[0];
    assert_eq!(first.attempt.reason, Some(FailureReason::StartFailed));
    assert_eq!(first.attempt.ended_at, Some(t0()));
    assert_eq!(first.attempt.process, None);
    assert!(report.commands[1].succeeded());
    let (first, second) = (id(0, 0), id(0, 1));
    assert_eq!(
        store.calls(),
        [
            format!("create {first}"),
            format!("remove {first}"),
            format!("create {second}"),
            format!("result {second}"),
            format!("remove {second}"),
        ]
    );
    assert_eq!(bench.launcher.launched(), [K1]);
}

/// Case 31 (XR2, XI4): a removal that fails changes no answer, is not repeated, stops
/// nothing, and is one line at `warn` with the space, the id and the line of the error.
#[tokio::test(flavor = "local")]
async fn case_31_a_removal_that_fails() {
    record_the_log();
    let bench = Bench::with_space("rem31", PAIR);
    bench.launcher.auto(&[]);
    let store = RecCommands::new(&bench);
    store.removals_fail.set(1);
    let engine = bare(&bench, &store, &bench.launcher);

    let report = engine.notify_failed(note(space("rem31"))).await.unwrap();

    assert_eq!(report.commands.len(), 2);
    for (command, expected) in report.commands.iter().zip([K0, K1]) {
        assert_eq!(command.key, key(expected));
        assert!(command.succeeded());
        assert_eq!(command.attempt.exit_code, Some(0));
        assert_eq!(command.attempt.detail, None);
    }
    let (first, second) = (id(0, 0), id(0, 1));
    assert_eq!(
        store.calls(),
        [
            format!("create {first}"),
            format!("result {first}"),
            format!("remove {first}"),
            format!("create {second}"),
            format!("result {second}"),
            format!("remove {second}"),
        ]
    );
    // The place whose removal failed stays; the other is gone.
    assert!(Path::new(&place(&bench, &first)).is_dir());
    assert!(!Path::new(&place(&bench, &second)).exists());

    let warnings: Vec<String> = RECORDER
        .lines_of("rem31")
        .into_iter()
        .filter(|(level, _)| *level == log::Level::Warn)
        .map(|(_, line)| line)
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let line = &warnings[0];
    assert!(line.contains("the space rem31"), "{line}");
    assert!(line.contains(&first.to_string()), "{line}");
    assert!(
        line.contains(&error_line(&CommandError::NotOwned { command: first })),
        "{line}"
    );
}

/// Case 32, first form (XP1, XP2, XP3, and B.4 of the ruling): an error of the store that
/// is not `IdTaken` ends the command at once, and the id that was made is counted: the
/// second command asks for the id number 1.
#[tokio::test(flavor = "local")]
async fn case_32_an_error_of_the_store_that_is_not_id_taken() {
    let bench = Bench::with_space("demo", PAIR);
    bench.launcher.auto(&[]);
    let store = RecCommands::new(&bench);
    store.creates.borrow_mut().push_back(Create::NotAFolder);
    let engine = bare(&bench, &store, &bench.launcher);

    let report = engine.notify_failed(note(demo())).await.unwrap();

    let refused = NoticeCommandError::Place(Box::new(CommandError::NotAFolder {
        path: "/stand-in/commands".to_owned(),
    }));
    let first = &report.commands[0].attempt;
    assert_eq!(first.reason, Some(FailureReason::StartFailed));
    assert_eq!(
        first.detail.as_deref(),
        Some("cannot make the place of the command: the entry /stand-in/commands is not a folder")
    );
    assert_eq!(first.detail, Some(error_line(&refused)));
    assert!(report.commands[1].succeeded());

    // One call for the first command, and the number 1 for the second: not the number 0
    // again.
    let (first, second) = (id(0, 0), id(0, 1));
    assert_eq!(
        store.calls(),
        [
            format!("create {first}"),
            format!("create {second}"),
            format!("result {second}"),
            format!("remove {second}"),
        ]
    );
    assert_eq!(bench.launcher.launch(K1).run_id, second);
    assert_eq!(bench.launcher.launched(), [K1]);
}

/// Case 32, second form (XP1, XP2): a taken id gives the next one, and the count goes on
/// over the commands of the call.
#[tokio::test(flavor = "local")]
async fn case_32_form_2_the_count_of_the_ids() {
    let bench = Bench::with_space("demo", PAIR);
    bench.launcher.auto(&[]);
    let store = RecCommands::new(&bench);
    store
        .creates
        .borrow_mut()
        .extend([Create::Taken, Create::Taken]);
    let engine = bare(&bench, &store, &bench.launcher);

    let report = engine.notify_failed(note(demo())).await.unwrap();

    assert!(report.commands.iter().all(|command| command.succeeded()));
    let ids = [id(0, 0), id(0, 1), id(0, 2), id(0, 3)];
    assert_eq!(
        store.calls(),
        [
            format!("create {}", ids[0]),
            format!("create {}", ids[1]),
            format!("create {}", ids[2]),
            format!("result {}", ids[2]),
            format!("remove {}", ids[2]),
            format!("create {}", ids[3]),
            format!("result {}", ids[3]),
            format!("remove {}", ids[3]),
        ]
    );
    let launches = bench.launcher.launches.borrow();
    assert_eq!(launches[0].run_id, ids[2]);
    assert_eq!(launches[1].run_id, ids[3]);
}

/// Case 33 (XD6): the method is there on an engine on which every `with_…` method of
/// `Engine` was called. A task that adds such a method calls it here.
#[tokio::test(flavor = "local")]
async fn case_33_the_method_is_there_with_every_collaborator_replaced() {
    let bench = Bench::bare();
    let clock: SharedClock = bench.clock.clone();
    let engine = Engine::new(
        Rc::clone(&bench.files),
        Rc::clone(&bench.spaces),
        bench.provider(),
        Rc::clone(&bench.launcher),
        clock,
        EngineSettings::new("/usr/bin:/bin", "testhost"),
    )
    .with_gate(bench.gate())
    .with_history(Rc::clone(&bench.files))
    .with_checker(Rc::new(OtherChecker));

    let report = engine.notify_failed(note(demo())).await.unwrap();

    assert!(report.commands.is_empty());
    assert!(bench.events.names().is_empty());
    assert!(!Path::new(&format!("{}/data/commands", bench.root)).exists());
}

/// Case 34 (XC5): a task that ends without an answer is `Gone` with the space of the notice.
#[tokio::test(flavor = "local")]
async fn case_34_a_task_that_ends_without_an_answer() {
    let bench = Bench::with_space("demo", ONE);
    let launcher = Rc::new(Odd {
        inner: Rc::clone(&bench.launcher),
        refused: None,
        panics: true,
    });
    let engine = bare(&bench, &bench.files, &launcher);

    let answer = engine.notify_failed(note(demo())).await;

    let Err(NoticeError::Gone { space: named }) = answer else {
        panic!("not Gone: {answer:?}");
    };
    assert_eq!(named, demo());
}

/// Case 35 (XI1, XI2, XI3, XI5, XC1, XC3, XE1, XS5, and B.1 of the ruling): the lines of
/// the log, and what no line holds. The first command names a secret whose value holds
/// `not-real`, and every captured line is compared with that value.
#[tokio::test(flavor = "local")]
async fn case_35_the_lines_of_the_log() {
    record_the_log();
    const TOLD: &str = "[vars]\nTEAM = \"var-value-35\"\n\n[[notify.failed]]\nrun = \"echo hidden-command-35\"\ntimeout = \"30s\"\nsecrets = [\"TOKEN\"]\n\n[[notify.failed]]\nrun = \"echo hidden-command-35\"\ntimeout = \"30s\"\n";
    const LOST: &str = "[[notify.failed]]\nrun = \"echo hidden-command-35\"\ntimeout = \"30s\"\n";
    const TEXT: &str = "hidden notice text 35";
    assert!(TOKEN_VALUE.contains("not-real"));

    // Two commands, of which the first, the one with the secret, ends with the code 3.
    let told = Bench::with_space("told35", TOLD);
    told.launcher.auto(&[(K0, 3)]);
    let engine = bare(&told, &told.files, &told.launcher);
    let notice = Notice::new(space("told35"), TEXT, 7).workflow(w());
    let report = engine.notify_failed(notice).await.unwrap();
    assert_eq!(
        report.commands[0].attempt.reason,
        Some(FailureReason::ExitCode)
    );
    assert!(report.commands[1].succeeded());
    // The secret value and the variable were in play.
    assert_eq!(told.events.count("fetch"), 1);
    assert_eq!(told.launcher.launches.borrow()[0].mask, [TOKEN_VALUE]);
    assert_eq!(
        told.launcher.launches.borrow()[0].env["PERO_VAR_TEAM"],
        "var-value-35"
    );

    // One command whose wait fails and that left no result: it is lost.
    let lost = Bench::with_space("lost35", LOST);
    lost.launcher.fail_wait(K0);
    let engine = bare(&lost, &lost.files, &lost.launcher);
    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move {
            engine
                .notify_failed(Notice::new(space("lost35"), TEXT, 7))
                .await
        })
    };
    lost.events.seen("start notify_failed.0").await;
    lost.launcher.end_without(K0);
    let report = call.await.unwrap().unwrap();
    assert_eq!(report.commands[0].attempt.reason, Some(FailureReason::Lost));

    // An unknown space and an empty list.
    let unknown = engine
        .notify_failed(Notice::new(space("nowhere35"), TEXT, 7))
        .await;
    assert!(matches!(unknown, Err(NoticeError::UnknownSpace { .. })));
    let empty = Bench::with_space("empty35", "[vars]\nTEAM = \"var-value-35\"\n");
    let engine = bare(&empty, &empty.files, &empty.launcher);
    let report = engine
        .notify_failed(Notice::new(space("empty35"), TEXT, 7))
        .await
        .unwrap();
    assert!(report.commands.is_empty());

    let told_lines = RECORDER.lines_of("told35");
    let infos: Vec<&String> = told_lines
        .iter()
        .filter(|(level, _)| *level == log::Level::Info)
        .map(|(_, line)| line)
        .collect();
    assert_eq!(infos.len(), 1, "{told_lines:?}");
    assert!(infos[0].contains("the space told35"), "{}", infos[0]);
    assert!(infos[0].contains("workflow w"), "{}", infos[0]);
    assert!(infos[0].contains("2 commands"), "{}", infos[0]);
    let warnings: Vec<&String> = told_lines
        .iter()
        .filter(|(level, _)| *level == log::Level::Warn)
        .map(|(_, line)| line)
        .collect();
    assert_eq!(warnings.len(), 1, "{told_lines:?}");
    assert!(warnings[0].contains("the space told35"), "{}", warnings[0]);
    assert!(warnings[0].contains("workflow w"), "{}", warnings[0]);
    assert!(warnings[0].contains(K0), "{}", warnings[0]);
    assert!(warnings[0].contains("exit_code"), "{}", warnings[0]);
    assert_eq!(told_lines.len(), 2, "{told_lines:?}");

    let lost_lines = RECORDER.lines_of("lost35");
    assert_eq!(lost_lines.len(), 3, "{lost_lines:?}");
    assert_eq!(
        lost_lines
            .iter()
            .filter(|(level, _)| *level == log::Level::Info)
            .count(),
        1
    );
    let warnings: Vec<&String> = lost_lines
        .iter()
        .filter(|(level, _)| *level == log::Level::Warn)
        .map(|(_, line)| line)
        .collect();
    assert_eq!(warnings.len(), 2, "{lost_lines:?}");
    // The order of the two lines is that of the code: the wait, then the end. No
    // statement gives it.
    assert!(warnings[0].contains("the space lost35"), "{}", warnings[0]);
    assert!(warnings[0].contains(K0), "{}", warnings[0]);
    assert!(
        warnings[0].contains("the wait broke\u{FFFD}in two lines"),
        "{}",
        warnings[0]
    );
    assert!(warnings[1].contains("the space lost35"), "{}", warnings[1]);
    assert!(warnings[1].contains(K0), "{}", warnings[1]);
    assert!(warnings[1].contains("lost"), "{}", warnings[1]);
    assert!(warnings[1].contains(DETAIL_NO_RESULT), "{}", warnings[1]);
    assert!(!warnings[1].contains("workflow"), "{}", warnings[1]);

    assert!(RECORDER.lines_of("nowhere35").is_empty());
    assert!(RECORDER.lines_of("empty35").is_empty());

    for (_, line) in told_lines.iter().chain(&lost_lines) {
        assert!(!line.contains(TOKEN_VALUE), "a secret value: {line}");
        assert!(!line.contains("not-real"), "a secret value: {line}");
        assert!(!line.contains("hidden-command-35"), "a command: {line}");
        assert!(!line.contains(TEXT), "the text of the notice: {line}");
        assert!(!line.contains("var-value-35"), "a variable: {line}");
        assert!(!line.chars().any(char::is_control), "{line:?}");
    }
}

/// Case 36 (4.2, XN1, XD6): the bounds are the three of the specification. The store is a
/// `CommandStore` alone, the gate is no `Gate`, the history no `HistoryStore` and the
/// checker no `ResultChecker`.
#[tokio::test(flavor = "local")]
async fn case_36_the_bounds_are_the_three_of_the_specification() {
    let bench = Bench::with_space("demo", ONE);
    bench.launcher.auto(&[]);
    let store = RecCommands::new(&bench);
    let engine: Engine<RecCommands, TestProvider, TestLauncher, NoGate, NoPast, NoCheck> =
        bare(&bench, &store, &bench.launcher);

    let report = engine.notify_failed(note(demo())).await.unwrap();

    assert_eq!(report.commands.len(), 1);
    assert_eq!(report.commands[0].key, key(K0));
    assert!(report.commands[0].succeeded());
    assert_eq!(report.commands[0].attempt.exit_code, Some(0));
    assert_eq!(bench.launcher.launch(K0).run_id, id(0, 0));
}

/// Case 37 (XT6, XT3): a runtime that is dropped stops nothing and removes nothing.
#[test]
fn case_37_a_runtime_that_is_dropped_stops_nothing_and_removes_nothing() {
    let bench = Bench::with_space("demo", ONE);
    let store = RecCommands::new(&bench);
    let engine = bare(&bench, &store, &bench.launcher);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build_local(Default::default())
        .unwrap();

    runtime.block_on(async {
        let call =
            tokio::task::spawn_local(async move { engine.notify_failed(note(demo())).await });
        bench.events.seen("start notify_failed.0").await;
        // The call is still under way: its command has not ended.
        assert!(!call.is_finished());
    });
    drop(runtime);

    // No `stop notify_failed.0`: the stopper of the stand-in was never called.
    assert_eq!(bench.events.names(), ["start notify_failed.0"]);
    let first = id(0, 0);
    assert_eq!(store.calls(), [format!("create {first}")]);
    assert!(Path::new(&place(&bench, &first)).is_dir());
}
