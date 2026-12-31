//! Real processes. In this module, and in no other, the product holds the sender of the
//! system: every test here calls the public `run_wrapper` or `Launcher::new`.
//!
//! None of them makes the product send: every command ends at once by itself, and no test
//! sets a timeout or makes a stop request. They have no watchdog, because code of this crate
//! may not read real time. The first six are the unit tests of 020-skeleton, its cases 61 to
//! 66, unchanged in what they assert (case 63 of 120-wrapper-run). The last two are cases 96
//! and 97 of 121-wrapper-logs: their commands end at once and leave nothing behind, because
//! the clock of these tests never moves and the bound of the capture would never pass.
//! The two after them are cases 46 and 47 of 124-wrapper-links: the command is `echo out`,
//! and what the tests stage in the attempt folder is a link into their own temporary folder
//! or a folder, never a named pipe, a socket or a device.

use std::collections::BTreeMap;
use std::error::Error;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use pero_contracts::SharedClock;
use pero_contracts::state::{Exit, StateFile, StepResult};

use crate::{Launcher, StartError, StepStart, WrapperArgs, WrapperError, run_wrapper};

use super::support::{Folders, document, key, manual_clock, names, run_id, t0, text};

fn clock() -> SharedClock {
    Arc::new(manual_clock())
}

async fn run(input: &[u8]) -> Result<(), WrapperError> {
    let mut input = input;
    run_wrapper(WrapperArgs {}, clock(), &mut input).await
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
                log_stop: None,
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

/// Case 64 (P1): the wrapper process leads a process group of its own.
#[tokio::test(flavor = "local")]
async fn the_wrapper_process_leads_its_own_process_group() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/record-wrapper.sh");
    let folders = Folders::new();
    let seen = folders.out.join("seen");
    std::fs::create_dir(&seen).unwrap();

    let launcher = Launcher::new(&script, Some(seen.join("clock").into_os_string()));
    let started = launcher.start(folders.step("exit 0")).await.unwrap();
    let process = started.process().cloned().unwrap();
    assert_eq!(started.wait().await.unwrap().code(), Some(7));

    let read = |name: &str| std::fs::read_to_string(seen.join(name)).unwrap();
    let pid: u32 = read("pid.txt").trim().parse().unwrap();
    let pgid: u32 = read("pgid.txt").trim().parse().unwrap();
    assert_eq!(pid, process.pid);
    assert_eq!(pgid, pid);

    // The group of the test process is another one.
    let own = std::process::Command::new("/bin/ps")
        .args(["-o", "pgid=", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    let own: u32 = String::from_utf8(own.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert_ne!(pgid, own);
}

/// Case 65 (C2), and case 98 of 121-wrapper-logs: a step without a log file keeps `/dev/null`
/// for its two outputs.
#[tokio::test(flavor = "local")]
async fn the_three_standard_streams_of_the_command_are_dev_null() {
    let folders = Folders::new();
    let step = folders.step(
        "if [ /dev/fd/0 -ef /dev/null ] && [ /dev/fd/1 -ef /dev/null ] && [ /dev/fd/2 -ef /dev/null ]; then echo same > fds.txt; else echo other > fds.txt; fi",
    );
    run(&document(&step)).await.unwrap();
    assert_eq!(folders.result().exit, Exit::Exited { code: 0 });
    assert_eq!(
        std::fs::read_to_string(folders.work.join("fds.txt")).unwrap(),
        "same\n"
    );
}

/// Case 66 (C3): the command starts with the default action for SIGPIPE.
#[tokio::test(flavor = "local")]
async fn a_command_that_writes_into_a_closed_pipe_dies_of_sigpipe() {
    let folders = Folders::new();
    let step = folders
        .step("(yes; echo $? > yes.txt) | head -n 1 > /dev/null")
        .env(BTreeMap::from([(
            "PATH".to_owned(),
            "/usr/bin:/bin".to_owned(),
        )]));
    run(&document(&step)).await.unwrap();
    assert_eq!(folders.result().stop, None);
    assert_eq!(
        std::fs::read_to_string(folders.work.join("yes.txt")).unwrap(),
        "141\n"
    );
}

/// The lines of a log file: its header, and then (stream, text) of every entry.
fn log_lines(path: &Path) -> Vec<(pero_contracts::step_log::LogStream, String)> {
    let bytes = std::fs::read(path).unwrap();
    let rest = bytes.strip_prefix(b"pero-log 1\n").expect("the header");
    super::encoder::lines_of(rest)
        .into_iter()
        .map(|(at, stream, continued, text)| {
            assert_eq!(at, t0());
            assert!(!continued);
            (stream, text)
        })
        .collect()
}

/// Case 96 of 121-wrapper-logs (O1, O2, XL4).
#[tokio::test(flavor = "local")]
async fn the_two_outputs_of_a_command_are_written_to_its_log() {
    use pero_contracts::step_log::LogStream;

    let folders = Folders::new();
    let log = folders.out.join("attempt-1.log");
    let step = folders
        .step("echo out; echo \"err $TOKEN\" >&2; if [ /dev/fd/0 -ef /dev/null ]; then echo null > stdin.txt; fi")
        .env(BTreeMap::from([(
            "TOKEN".to_owned(),
            "tok-121-not-real".to_owned(),
        )]))
        .log_file(text(&log))
        .mask(["tok-121-not-real"]);
    run(&document(&step)).await.unwrap();

    assert_eq!(folders.result().exit, Exit::Exited { code: 0 });
    assert_eq!(folders.result().ended_at, t0());
    // Case 46 of 123-wrapper-log-cap (CS2, CK5): a document without a cap, and a log that
    // was not given up.
    assert_eq!(folders.result().log_stop, None);
    let mut lines = log_lines(&log);
    lines.sort_by_key(|line| line.0 == LogStream::Err);
    assert_eq!(
        lines,
        [
            (LogStream::Out, "out".to_owned()),
            (LogStream::Err, "err ***".to_owned()),
        ]
    );
    assert_eq!(names(&folders.out), ["attempt-1.log", "result.json"]);
    assert_eq!(
        std::fs::read_to_string(folders.work.join("stdin.txt")).unwrap(),
        "null\n"
    );
}

/// Case 97 of 121-wrapper-logs (G8).
#[tokio::test(flavor = "local")]
async fn a_command_that_cannot_be_started_leaves_a_log_of_the_header() {
    let folders = Folders::new();
    let log = folders.out.join("attempt-1.log");
    let step = StepStart::new(
        run_id(),
        key(),
        1,
        "exit 0",
        text(&folders.work.join("missing")),
        text(&folders.result_file()),
    )
    .log_file(text(&log));
    run(&document(&step)).await.unwrap();

    assert!(matches!(folders.result().exit, Exit::NotStarted { .. }));
    assert_eq!(std::fs::read(&log).unwrap(), b"pero-log 1\n");
    assert_eq!(names(&folders.out), ["attempt-1.log", "result.json"]);
}

/// A place of 124-wrapper-links with a step whose log and result are in its folder
/// `attempt` and whose command is `echo out`.
fn linked_step(place: &super::newfile::Place) -> StepStart {
    let work = place.attempt.parent().unwrap().join("work");
    std::fs::create_dir(&work).unwrap();
    StepStart::new(
        run_id(),
        key(),
        1,
        "echo out",
        text(&work),
        text(&place.attempt.join("attempt-1.result.json")),
    )
    .env(BTreeMap::from([(
        "PATH".to_owned(),
        "/usr/bin:/bin".to_owned(),
    )]))
    .log_file(text(&place.attempt.join("attempt-1.log")))
}

/// Case 46 of 124-wrapper-links (NS1, NS4, NG1): a symbolic link at both temporary names
/// is removed, and nothing is written through it.
#[tokio::test(flavor = "local")]
async fn links_at_both_temporary_names_are_removed_and_not_written_through() {
    use super::newfile::{Place, Staged, assert_nothing, plain_file};
    use pero_contracts::step_log::LogStream;

    let place = Place::new();
    let step = linked_step(&place);
    let log = place.attempt.join("attempt-1.log");
    let result = place.attempt.join("attempt-1.result.json");
    let tmp_log = place.attempt.join(".attempt-1.log.tmp");
    let tmp_result = place.attempt.join(".attempt-1.result.json.tmp");
    place.stage(Staged::LinkToFile, &tmp_log, false);
    place.stage(Staged::LinkToFile, &tmp_result, true);

    run(&document(&step)).await.unwrap();

    let written = StepResult::from_json(&plain_file(&result)).unwrap();
    assert_eq!(written.exit, Exit::Exited { code: 0 });
    assert_eq!(written.log_stop, None);
    plain_file(&log);
    assert_eq!(log_lines(&log), [(LogStream::Out, "out".to_owned())]);
    assert_nothing(&tmp_log);
    assert_nothing(&tmp_result);
    assert_eq!(
        names(&place.attempt),
        ["attempt-1.log", "attempt-1.result.json"]
    );
    place.assert_outside_unchanged();
}

/// Case 47 of 124-wrapper-links (NS2, NF4): a folder at the temporary name of the result.
#[tokio::test(flavor = "local")]
async fn a_folder_at_the_temporary_name_of_the_result_is_a_write_error() {
    use super::newfile::{Place, Staged, assert_nothing, assert_staged_folder, plain_file};
    use pero_contracts::step_log::LogStream;
    use pero_platform::AtomicWriteError;

    let place = Place::new();
    let step = linked_step(&place);
    let log = place.attempt.join("attempt-1.log");
    let result = place.attempt.join("attempt-1.result.json");
    let tmp_result = place.attempt.join(".attempt-1.result.json.tmp");
    place.stage(Staged::Folder, &tmp_result, true);

    let error = run(&document(&step)).await.unwrap_err();
    let WrapperError::Write { path, source } = &error else {
        panic!("expected Write, found {error:?}");
    };
    assert_eq!(path, &text(&result));
    let AtomicWriteError::Create { temp, source } = source else {
        panic!("expected Create, found {source:?}");
    };
    assert_eq!(temp, &tmp_result);
    assert_eq!(source.kind(), std::io::ErrorKind::IsADirectory);

    assert_nothing(&result);
    assert_staged_folder(&tmp_result);
    // The log is complete.
    plain_file(&log);
    assert_eq!(log_lines(&log), [(LogStream::Out, "out".to_owned())]);
    assert_eq!(
        names(&place.attempt),
        [".attempt-1.result.json.tmp", "attempt-1.log"]
    );
    place.assert_outside_unchanged();
}
