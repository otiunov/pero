//! Unit tests of the wrapper: cases 61 to 66 of 020-skeleton.
//!
//! Every command that a test runs ends by itself at once, and nothing is signalled.

use std::collections::BTreeMap;
use std::error::Error;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pero_contracts::state::{Exit, StateFile, StepKey, StepResult};
use pero_contracts::{ManualClock, RunId, SharedClock, StepId, Timestamp};

use crate::{Launcher, StartError, StepStart, WrapperArgs, WrapperError, run_wrapper};

fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

fn clock() -> SharedClock {
    Arc::new(ManualClock::new(t0()))
}

fn run_id() -> RunId {
    RunId::new(t0(), 7)
}

fn key() -> StepKey {
    StepKey::Step(StepId::new("hello").unwrap())
}

fn text(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

/// A temporary folder with a working directory `work` and a folder `out` for the result file.
struct Folders {
    _temp: tempfile::TempDir,
    work: PathBuf,
    out: PathBuf,
}

impl Folders {
    fn new() -> Folders {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let work = root.join("work");
        let out = root.join("out");
        std::fs::create_dir(&work).unwrap();
        std::fs::create_dir(&out).unwrap();
        Folders {
            _temp: temp,
            work,
            out,
        }
    }

    fn result_file(&self) -> PathBuf {
        self.out.join("result.json")
    }

    fn step(&self, command: &str) -> StepStart {
        StepStart::new(
            run_id(),
            key(),
            1,
            command,
            text(&self.work),
            text(&self.result_file()),
        )
    }

    fn result(&self) -> StepResult {
        StepResult::from_json(&std::fs::read(self.result_file()).unwrap()).unwrap()
    }
}

fn document(step: &StepStart) -> Vec<u8> {
    serde_json::to_vec(&step.document).unwrap()
}

async fn run(input: &[u8]) -> Result<(), WrapperError> {
    let mut input = input;
    run_wrapper(WrapperArgs {}, clock(), &mut input).await
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Case 61 (W4, W5, W6).
#[tokio::test(flavor = "local")]
async fn the_wrapper_writes_the_result_of_a_command_that_exits() {
    for code in [0, 3] {
        let folders = Folders::new();
        let step = folders.step(&format!("exit {code}"));
        run(&document(&step)).await.unwrap();

        assert_eq!(
            folders.result(),
            StepResult {
                format: StepResult::FORMAT,
                run_id: run_id(),
                step: key(),
                attempt: 1,
                started_at: t0(),
                ended_at: t0(),
                exit: Exit::Exited { code },
                stop: None,
            }
        );
        assert_eq!(names(&folders.out), ["result.json"]);
    }
}

/// Case 62 (W4).
#[tokio::test(flavor = "local")]
async fn the_command_gets_its_folder_its_environment_and_its_own_process_group() {
    let folders = Folders::new();
    let env = BTreeMap::from([
        ("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
        ("A".to_owned(), "b".to_owned()),
    ]);
    let step = folders
        .step("pwd -P > where.txt; env > env.txt; echo $$ > pid.txt; ps -o pgid= -p $$ > pgid.txt")
        .env(env);
    run(&document(&step)).await.unwrap();
    assert_eq!(folders.result().exit, Exit::Exited { code: 0 });

    let read = |name: &str| std::fs::read_to_string(folders.work.join(name)).unwrap();
    assert_eq!(read("where.txt").trim_end(), text(&folders.work));

    let env = read("env.txt");
    let shell_sets = ["PWD", "OLDPWD", "SHLVL", "_"];
    for line in env.lines() {
        let (name, value) = line.split_once('=').unwrap();
        match name {
            "PATH" => assert_eq!(value, "/usr/bin:/bin"),
            "A" => assert_eq!(value, "b"),
            other => assert!(shell_sets.contains(&other), "unexpected variable {line}"),
        }
    }
    assert!(env.lines().any(|line| line == "PATH=/usr/bin:/bin"));
    assert!(env.lines().any(|line| line == "A=b"));

    let pid: u32 = read("pid.txt").trim().parse().unwrap();
    let pgid: u32 = read("pgid.txt").trim().parse().unwrap();
    assert_eq!(pgid, pid);
    assert_ne!(pid, std::process::id());
}

/// Case 63 (W5).
#[tokio::test(flavor = "local")]
async fn a_command_that_cannot_be_started_is_reported_as_not_started() {
    let folders = Folders::new();
    let missing = folders.work.join("missing");
    let step = StepStart::new(
        run_id(),
        key(),
        1,
        "exit 0",
        text(&missing),
        text(&folders.result_file()),
    );
    run(&document(&step)).await.unwrap();

    let result = folders.result();
    match &result.exit {
        Exit::NotStarted { error } => assert!(!error.is_empty()),
        other => panic!("expected NotStarted, found {other:?}"),
    }
    assert_eq!(result.ended_at, result.started_at);
    assert_eq!(result.stop, None);
}

/// A reader that fails.
struct Broken;

impl Read for Broken {
    fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("broken"))
    }
}

/// Case 64 (W6).
#[tokio::test(flavor = "local")]
async fn an_input_that_holds_no_step_starts_nothing_and_writes_nothing() {
    let folders = Folders::new();

    let error = run(b"").await.unwrap_err();
    assert!(matches!(error, WrapperError::Input(_)));
    assert_eq!(error.to_string(), "standard input does not hold a step");

    // One more member: the command would leave a file if it ran.
    let step = folders.step("echo ran > ran.txt");
    let mut value: serde_json::Value = serde_json::from_slice(&document(&step)).unwrap();
    value["extra"] = serde_json::json!(1);
    let error = run(&serde_json::to_vec(&value).unwrap()).await.unwrap_err();
    assert!(matches!(error, WrapperError::Input(_)));

    let error = run_wrapper(WrapperArgs {}, clock(), &mut Broken)
        .await
        .unwrap_err();
    assert!(matches!(error, WrapperError::Read(_)));
    assert_eq!(
        error.to_string(),
        "cannot read the step from standard input"
    );

    assert!(names(&folders.work).is_empty());
    assert!(names(&folders.out).is_empty());
}

/// Case 65 (W1, W3).
#[tokio::test(flavor = "local")]
async fn start_runs_the_executable_as_the_wrapper_and_hands_the_step_over() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/record-wrapper.sh");
    let folders = Folders::new();
    let seen = folders.out.join("seen");
    std::fs::create_dir(&seen).unwrap();
    let test_clock = seen.join("clock");

    let step = folders.step("echo ran > ran.txt");
    let launcher = Launcher::new(&script, Some(test_clock.clone().into_os_string()));
    let started = launcher.start(step).await.unwrap();
    let process = started.process().cloned();
    let status = started.wait().await.unwrap();
    assert_eq!(status.code(), Some(7));

    let read = |name: &str| std::fs::read_to_string(seen.join(name)).unwrap();
    assert_eq!(read("args.txt"), "wrapper\n");

    let env = read("env.txt");
    let expected = format!("PERO_TEST_CLOCK={}", text(&test_clock));
    assert!(env.lines().any(|line| line == expected), "{env}");
    assert!(std::env::var_os("CARGO_PKG_NAME").is_some());
    assert!(!env.lines().any(|line| line.starts_with("CARGO_PKG_NAME=")));

    let process = process.expect("the start of the wrapper process was read");
    assert_eq!(process.pid, read("pid.txt").trim().parse::<u32>().unwrap());
    assert!(!process.start.is_empty());

    // The standard input was one JSON document, and it is the step.
    let input = std::fs::read(seen.join("stdin.txt")).unwrap();
    serde_json::from_slice::<serde_json::Value>(&input).unwrap();
    run(&input).await.unwrap();
    assert_eq!(
        std::fs::read_to_string(folders.work.join("ran.txt")).unwrap(),
        "ran\n"
    );
    assert_eq!(folders.result().exit, Exit::Exited { code: 0 });
}

/// Case 66 (W2).
#[tokio::test(flavor = "local")]
async fn an_executable_that_does_not_exist_gives_a_spawn_error() {
    let folders = Folders::new();
    let missing = folders.work.join("no-such-pero");
    let error = Launcher::new(&missing, None)
        .start(folders.step("exit 0"))
        .await
        .unwrap_err();
    match &error {
        StartError::Spawn { executable, .. } => assert_eq!(executable, &missing),
        other => panic!("expected Spawn, found {other:?}"),
    }
    assert_eq!(
        error.to_string(),
        format!("cannot start the wrapper {}", missing.display())
    );
    assert!(error.source().is_some());
    assert!(!folders.result_file().exists());
}
