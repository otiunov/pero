//! Helpers shared by the test modules of this target: the commands of `test-cases.md` and
//! what its section “What the support of the new target gives” names. Written anew: nothing
//! here is taken from another target.
//!
//! Nothing here sends a signal, and nothing here builds a `ProcessRef`. A process id that is
//! read from a file becomes a [`Seen`], which can only be looked up. [`checked`] moves the
//! clock of the sandbox and reads the state of the wrapper process, and does nothing else.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use pero_acceptance::{STEP_PATH, Sandbox, launcher, t0, wait_for, wait_wrapper};
use pero_contracts::state::{StateFile, StepKey, StepResult};
use pero_contracts::step_log::{LogEntry, LogHeader, LogStream, MAX_HEADER_LEN};
use pero_contracts::{Duration, RunId, StepId, Timestamp};
use pero_platform::{Pid, ProcessStart, process_is_alive, process_start};
use pero_wrapper::{Launcher, StartedStep, StepStart};

// The commands of `test-cases.md`, byte for byte. Each ends by itself after at most 200
// rounds of a tenth of a second, 23 seconds as measured, whatever the wrapper does, and so
// does the process that it leaves when its shell dies (XG5). None signals anything.

/// A shell, whose process id is in `shell.txt`, that dies of the termination signal, and a
/// child, whose process id is in `child.txt`, that ignores it. The child answers `ping1.txt`
/// with `pong1.txt` and `ping2.txt` with `pong2.txt`, and writes `survived.txt` only when
/// nothing has ended it before its own end.
pub const LINGER: &str = "echo $$ > shell.txt; (trap '' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; i=0; while [ $i -lt 200 ]; do for n in 1 2; do if [ -f ping$n.txt ] && [ ! -f pong$n.txt ]; then echo pong > pong$n.txt; fi; done; sleep 0.1; i=$((i+1)); done; echo survived > survived.txt) & wait";

/// The same shell, and a child that notes the termination signal in `term.txt`, goes on until
/// the test writes `go.txt`, then writes `saved.txt` and ends.
pub const FINISH: &str = "echo $$ > shell.txt; (trap 'echo term > term.txt' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; i=0; while [ ! -f go.txt ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; echo saved > saved.txt) & wait";

/// LINGER with output: the shell writes the line `before`, the child writes the line `alive`
/// when the test writes `ping.txt`, and the line `survived` only when nothing has ended it
/// before its own end.
pub const LINGERLOG: &str = "echo before; echo $$ > shell.txt; (trap '' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; i=0; while [ $i -lt 200 ]; do if [ -f ping.txt ] && [ ! -f pong.txt ]; then echo alive; echo pong > pong.txt; fi; sleep 0.1; i=$((i+1)); done; echo survived) & wait";

/// The header of a log file: the 11 bytes `pero-log 1` and a line feed.
const HEADER: &[u8] = b"pero-log 1\n";

/// `Out` of the test cases.
pub const OUT: LogStream = LogStream::Out;

/// This many seconds.
pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// T0 and this many seconds.
pub fn t0_plus(seconds: u64) -> Timestamp {
    t0().checked_add(secs(seconds)).unwrap()
}

/// The path as text; the sandbox keeps its paths valid UTF-8.
fn text_of(path: &Path) -> &str {
    match path.to_str() {
        Some(text) => text,
        None => panic!("the path {} is not valid UTF-8", path.display()),
    }
}

/// All the bytes of a file, which must exist.
fn read_bytes(path: &Path) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

/// Creates one folder.
fn create_folder(path: &Path) {
    if let Err(error) = std::fs::create_dir(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

/// The run id of every step.
fn run_id() -> RunId {
    RunId::new(t0(), 7)
}

/// The step key of every step: the step `s`.
fn step_key() -> StepKey {
    StepKey::Step(StepId::new("s").unwrap())
}

// A process of a step.

/// A process whose id a command wrote into a file, together with its start. It is only
/// looked up: nothing can be signalled through this value (XG10).
pub struct Seen {
    name: String,
    pid: Pid,
    start: ProcessStart,
}

impl Seen {
    /// “It has ended”: waits until the system says that no process with this id and this
    /// start is alive. Only looks; an error of the look means “not yet”.
    pub fn wait_ended(&self) {
        let what = format!("the process {} of {} to end", self.pid, self.name);
        wait_for(&what, || {
            matches!(process_is_alive(self.pid, &self.start), Ok(false)).then_some(())
        });
    }
}

// The log.

/// A line of a log as the test cases write it: (time, stream, continued, text).
pub type Line = (Timestamp, LogStream, bool, String);

/// A line with this text.
pub fn line(at: Timestamp, stream: LogStream, continued: bool, text: &str) -> Line {
    (at, stream, continued, text.to_owned())
}

/// The bytes of a log file, read as section 8.3 of the 121 specification says.
struct LogRead {
    /// The entries: every piece that ends with a line feed.
    lines: Vec<Line>,
    /// How many bytes follow the last line feed: an entry that is being written. They are
    /// left out of `lines`.
    unfinished: usize,
}

/// Reads the bytes of a log file: the first 11 bytes must be the header, and
/// `LogHeader::decode` of the first bytes must give a header without a note and the length
/// 11; the rest is cut at line feeds, and every piece that ends with a line feed must be a
/// `LogEntry::Line` under `LogEntry::decode`.
fn read_log(bytes: &[u8]) -> LogRead {
    let first = &bytes[..bytes.len().min(MAX_HEADER_LEN)];
    assert!(
        bytes.starts_with(HEADER),
        "the log file does not begin with the header: its first bytes are {:?}",
        String::from_utf8_lossy(first)
    );
    match LogHeader::decode(first) {
        Ok((header, 11)) if header.gap_at.is_none() => {}
        other => {
            panic!("the header of the log file is not one of 11 bytes without a note: {other:?}")
        }
    }

    let entries = &bytes[HEADER.len()..];
    let complete = entries
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |last| last + 1);
    let lines = entries[..complete]
        .split_inclusive(|byte| *byte == b'\n')
        .map(|piece| match LogEntry::decode(&piece[..piece.len() - 1]) {
            Ok(LogEntry::Line(line)) => (line.at, line.stream, line.continued, line.text),
            other => panic!(
                "a line of the log file is no line of a log: {other:?}: {:?}",
                String::from_utf8_lossy(&piece[..piece.len().min(120)])
            ),
        })
        .collect();
    LogRead {
        lines,
        unfinished: entries.len() - complete,
    }
}

// A case.

/// The start of a case: a sandbox, its launcher, and the folders `work` and `attempt` below
/// the apps root, both created. The result file is `attempt/attempt-1.result.json` and the
/// log file is `attempt/attempt-1.log`.
pub struct Case {
    sb: Sandbox,
    launcher: Launcher,
    pub work: PathBuf,
    result_file: PathBuf,
    log_file: PathBuf,
}

impl Case {
    pub fn new() -> Case {
        let sb = Sandbox::new();
        let launcher = launcher(&sb);
        let work = sb.apps_root().join("work");
        let attempt = sb.apps_root().join("attempt");
        create_folder(&work);
        create_folder(&attempt);
        Case {
            result_file: attempt.join("attempt-1.result.json"),
            log_file: attempt.join("attempt-1.log"),
            sb,
            launcher,
            work,
        }
    }

    /// “The step of COMMAND”, without a timeout, without a grace and without a log file: a
    /// case adds `.timeout(…)`, `.grace(…)` and the log file where it names them.
    pub fn step(&self, command: &str) -> StepStart {
        StepStart::new(
            run_id(),
            step_key(),
            1,
            command,
            text_of(&self.work),
            text_of(&self.result_file),
        )
        .env(BTreeMap::from([("PATH".to_owned(), STEP_PATH.to_owned())]))
    }

    /// “The step of COMMAND with the limits”: the timeout `1m` and the grace `10s`.
    pub fn step_with_limits(&self, command: &str) -> StepStart {
        self.step(command).timeout(secs(60)).grace(secs(10))
    }

    /// “With the log file”: the log of this step goes to the log file of the case.
    pub fn with_log_file(&self, step: StepStart) -> StepStart {
        step.log_file(text_of(&self.log_file))
    }

    /// “Start”: `launcher.start(step).await`, which must be `Ok`.
    pub async fn start(&self, step: StepStart) -> StartedStep {
        match self.launcher.start(step).await {
            Ok(started) => started,
            Err(error) => panic!("the launcher did not start the step: {error:?}"),
        }
    }

    /// “Wait for `x.txt`”: until the file exists in the working directory of the command.
    pub fn wait_for_file(&self, name: &str) {
        let path = self.work.join(name);
        wait_for(&format!("the file {}", path.display()), || {
            path.exists().then_some(())
        });
    }

    /// “Write `x.txt`”: puts an empty file of this name into the working directory of the
    /// command.
    pub fn write_file(&self, name: &str) {
        let path = self.work.join(name);
        if let Err(error) = std::fs::write(&path, b"") {
            panic!("cannot write {}: {error}", path.display());
        }
    }

    /// The text of a file of the working directory of the command, which must exist.
    pub fn read_file(&self, name: &str) -> String {
        let path = self.work.join(name);
        match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => panic!("cannot read {}: {error}", path.display()),
        }
    }

    /// “The process of `x.txt`”: the number in this file of the working directory made a
    /// `Pid`, together with its start, read once, which the system must be able to tell at
    /// this moment. The id is only looked up.
    pub fn process_of(&self, name: &str) -> Seen {
        let text = self.read_file(name);
        let number: u32 = match text.trim().parse() {
            Ok(number) => number,
            Err(error) => panic!("{name} holds {text:?}, which is no number: {error}"),
        };
        let pid = match Pid::new(number) {
            Ok(pid) => pid,
            Err(error) => panic!("{name} holds {number}, which is no process id: {error}"),
        };
        match process_start(pid) {
            Ok(Some(start)) => Seen {
                name: name.to_owned(),
                pid,
                start,
            },
            other => panic!("the process {pid} of {name} does not run at this moment: {other:?}"),
        }
    }

    /// “Move the clock by d”.
    pub fn move_clock(&self, by: Duration) {
        self.sb.clock().advance(by);
    }

    /// “No result yet”: the result file does not exist at this moment.
    pub fn no_result_yet(&self) {
        assert!(
            !self.result_file.exists(),
            "the result file {} exists already",
            self.result_file.display()
        );
    }

    /// “The result”: waits until the result file exists and reads it. The wrapper writes the
    /// file through a temporary file and a rename, so a file that exists is whole. Checks the
    /// format, the run id, the step, the attempt 1 and `started_at == T0`.
    pub fn result(&self) -> StepResult {
        let what = format!("the result file {}", self.result_file.display());
        wait_for(&what, || self.result_file.exists().then_some(()));
        let bytes = read_bytes(&self.result_file);
        let result = match StepResult::from_json(&bytes) {
            Ok(result) => result,
            Err(error) => panic!(
                "the result file holds no step result: {error:?}: {:?}",
                String::from_utf8_lossy(&bytes)
            ),
        };
        assert_eq!(result.format, StepResult::FORMAT, "{result:?}");
        assert_eq!(result.run_id, run_id(), "{result:?}");
        assert_eq!(result.step, step_key(), "{result:?}");
        assert_eq!(result.attempt, 1, "{result:?}");
        assert_eq!(result.started_at, t0(), "{result:?}");
        result
    }

    /// One look at the log while the step may still run: the lines of the file as it is at
    /// this moment. A log file that does not exist yet counts as no lines. Bytes after the
    /// last line feed are an entry that is being written and are left out.
    fn look_at_log(&self) -> Vec<Line> {
        match std::fs::read(&self.log_file) {
            Ok(bytes) => read_log(&bytes).lines,
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => panic!("cannot read {}: {error}", self.log_file.display()),
        }
    }

    /// “Wait until the log has n lines”: `wait_for` until the log, read anew at every look,
    /// has at least `n` lines. Returns the lines of the look that ended the wait.
    pub fn wait_for_log_lines(&self, n: usize) -> Vec<Line> {
        let what = format!("{n} lines in the log file {}", self.log_file.display());
        wait_for(&what, || {
            let lines = self.look_at_log();
            (lines.len() >= n).then_some(lines)
        })
    }

    /// “The log, read after the wrapper has ended”: the file must exist and end with a line
    /// feed.
    pub fn final_log(&self) -> Vec<Line> {
        let read = read_log(&read_bytes(&self.log_file));
        assert_eq!(
            read.unfinished, 0,
            "the final log does not end with a line feed: {} bytes follow the last one",
            read.unfinished
        );
        read.lines
    }
}

// The checks of a case (TR1 to TR3).

/// How far one look of [`checked`] moves the clock after the checks of a case have failed:
/// 3600 seconds.
const LET_GO_STEP: u64 = 3600;

/// The process of the wrapper of this step, as `wait_wrapper` takes it: the id made a `Pid`
/// and the start made a `ProcessStart`. `None` for a step without a process and for an id or
/// a start that does not convert: then there is nothing to wait for.
fn wrapper_process(started: &StartedStep) -> Option<(Pid, ProcessStart)> {
    let process = started.process()?;
    let pid = Pid::new(process.pid).ok()?;
    let start = ProcessStart::from_str(&process.start).ok()?;
    Some((pid, start))
}

/// Runs the checks of a case: everything between `Launcher::start` and `wait_wrapper` (TR1).
///
/// A wrapper that waits for the group of its step under a clock that stands never ends by
/// itself (XG7). So when the checks panic, this function lets the wrapper go before it lets
/// the panic go on (TR2): it waits, with `wait_for`, at a look that first moves the clock of
/// the sandbox forward by 3600 seconds and then answers whether the wrapper process has
/// ended. A look repeats the move, so a wrapper that needed its deadline, then the end of
/// its grace, then the bound of its capture, gets each of them. When that second wait fails
/// on its watchdog too, the wrapper hangs for a fault of its own: that panic is dropped, and
/// the first one is the one reported.
///
/// It sends no signal and holds nothing that could (TR3): it moves the clock and reads the
/// state of one process, the wrapper that the test started and still holds as a child that
/// nothing has collected.
pub fn checked<T>(case: &Case, started: &StartedStep, checks: impl FnOnce() -> T) -> T {
    let first = match catch_unwind(AssertUnwindSafe(checks)) {
        Ok(value) => return value,
        Err(payload) => payload,
    };

    if let Some((pid, start)) = wrapper_process(started) {
        let what = format!(
            "the wrapper process {pid} to end after its case has failed, with the clock moved by {LET_GO_STEP} seconds at every look"
        );
        let let_go = || {
            wait_for(&what, || {
                case.move_clock(secs(LET_GO_STEP));
                // An error of the look means "not yet".
                matches!(process_is_alive(pid, &start), Ok(false)).then_some(())
            });
        };
        // The panic of a second wait that fails is dropped: the first one is reported.
        let _ = catch_unwind(AssertUnwindSafe(let_go));
    }

    resume_unwind(first)
}

/// “The wrapper ends with 0”: `wait_wrapper` gives a status with the code 0 (TR4).
pub async fn wrapper_ends_with_0(started: StartedStep) {
    let status = wait_wrapper(started).await;
    assert_eq!(status.code(), Some(0), "{status:?}");
}
