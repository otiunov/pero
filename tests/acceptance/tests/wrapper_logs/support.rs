//! Helpers shared by the test modules of this target: the commands and the conventions of
//! `test-cases.md` (“Conventions of cases 51 to 74 and 134”, “The commands”).
//!
//! Nothing here sends a signal, builds a `ProcessRef` or looks at a process. The gates of the
//! commands are files: a test waits for a file or for lines of the log with `wait_for`, and
//! lets a command go on by writing a file.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use pero_acceptance::{STEP_PATH, Sandbox, launcher, t0, wait_for, wait_wrapper};
use pero_contracts::state::{StateFile, StepKey, StepResult};
use pero_contracts::step_log::{LogEntry, LogHeader, LogStream, MAX_HEADER_LEN};
use pero_contracts::{Duration, RunId, StepId, Timestamp};
use pero_wrapper::{Launcher, StartedStep, StepStart};

// The commands of `test-cases.md`, byte for byte. Each ends by itself within 30 seconds, also
// when the wrapper reads nothing: none writes more to one stream than an empty pipe takes
// without a reader, unless the test has seen everything written before in the log (XL3).
// None signals anything.

/// One line to each stream. Writes 6 bytes to a stream. Ends at once.
pub const BOTH: &str = "echo hello; echo oops >&2";

/// 200 lines to each stream, in turns. Writes 1 690 bytes to a stream. Ends at once.
pub const COUNT: &str =
    "i=0; while [ $i -lt 200 ]; do echo line-$i; echo e-$i >&2; i=$((i+1)); done";

/// Three lines with two gates between them, `go1.txt` and `go2.txt`. Writes 10 bytes to a
/// stream. Ends by itself after 23 s: two gates of 100 rounds of a tenth of a second.
pub const STEPS: &str = "echo one; i=0; while [ ! -f go1.txt ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done; echo two >&2; i=0; while [ ! -f go2.txt ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done; echo three";

/// A line without its line feed. Writes 10 bytes. Ends at once.
pub const NOEND: &str = "printf 'no newline'";

/// One line of 20 000 zeros. Writes 20 001 bytes, in one piece. Ends at once.
pub const LONG: &str = r"printf '%020000d\n' 0";

/// A byte that is not UTF-8 between two letters. Writes 4 bytes. Ends at once.
pub const BYTES: &str = r"printf 'a\377b\n'";

/// 16 rounds of 200 lines: the rounds 0 to 7 to standard error and the rounds 8 to 15 to
/// standard output. A round has at most 11 490 bytes, and after every round the command waits
/// for the file `go-<round>.txt`. All its gates share one budget of 200 rounds of a tenth of
/// a second: a command whose file does not come within that budget, 23 s, writes nothing more
/// and leaves with the code 9. About 2 s when the test answers.
pub const BIG: &str = r#"n=0; r=0; while [ $r -lt 16 ]; do i=0; while [ $i -lt 200 ]; do if [ $r -lt 8 ]; then echo "e $r $i ................................................" >&2; else echo "o $r $i ................................................"; fi; i=$((i+1)); done; while [ ! -f go-$r.txt ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; if [ ! -f go-$r.txt ]; then exit 9; fi; r=$((r+1)); done"#;

/// Tells whether a read from its standard input found data or the end. Writes nothing to its
/// output. Ends at once.
pub const STDIN: &str = "if read line; then echo data > stdin.txt; else echo eof > stdin.txt; fi";

/// One line to standard error, then the exit code 3. Writes 11 bytes. Ends at once.
pub const LASTWORDS: &str = "echo last words >&2; exit 3";

/// Writes the value of the variable `TOKEN` to both streams. Writes 29 bytes to a stream.
/// Ends at once.
pub const TOKEN: &str = r#"echo "token=$TOKEN"; echo "again $TOKEN" >&2; echo plain"#;

/// Writes a value in two parts, with the gate `go.txt` between them. Writes 21 bytes. Ends
/// by itself after 23 s.
pub const PARTS: &str = r"printf 'A tok-121-'; echo ready > ready.txt; i=0; while [ ! -f go.txt ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; printf 'not-real B\n'";

/// SLEEP of 120 with one line of output: one process, the shell replaced by `sleep`, which
/// dies of the termination signal. Writes 7 bytes. Ends by itself after 25 s.
pub const SLEEPLOG: &str = "echo before; echo ready > ready.txt; exec sleep 25";

/// TRAP of 120 with one line of output, written during the stop: its trap waits until the
/// `sleep` is gone, writes the line and exits with 7. Writes 9 bytes. Ends by itself after
/// 25 s.
pub const TRAPLOG: &str =
    "trap 'wait; echo stopping; exit 7' TERM; sleep 25 & echo ready > ready.txt; wait";

/// STUBBORN of 120 with one line of output: it notes the termination signal in `term.txt`
/// and goes on, and its child ignores it, so only a kill ends it. Writes 6 bytes. Ends by
/// itself after 25 s.
pub const STUBBORNLOG: &str = "trap 'echo term > term.txt' TERM; echo begin; (trap '' TERM; echo ready > ready.txt; exec sleep 25) & wait; wait; wait";

/// EARLY of 120: a file that says that the command was started, then `sleep`. Writes nothing
/// to its output. Ends by itself after 25 s.
pub const EARLY: &str = "echo started > started.txt; exec sleep 25";

/// Ends at once and leaves a process behind that holds the two pipes and writes one line a
/// second later. Writes 11 bytes. Everything of it has ended after 1 s.
pub const SOON: &str = "echo first; (sleep 1; echo late) & exit 0";

/// Ends at once and leaves a process behind that holds the two pipes for 20 s and then
/// writes 5 bytes. Writes 12 bytes itself. Everything of it has ended after 20 s: nothing
/// signals the process that is left behind.
pub const HOLDER: &str = "echo before; (sleep 20; echo late) & echo done";

/// Writes a file and nothing to its output. Ends at once.
pub const RAN: &str = "echo ran > ran.txt";

/// Tries the descriptors 3 to 9 and adds a line `open-<n>` to `fds.txt` for each one that is
/// open; then opens descriptor 7 itself and adds `probe-ok` when the same look finds it.
/// Writes nothing to its output. Ends at once.
pub const FDS: &str = "for fd in 3 4 5 6 7 8 9; do ( : >&$fd ) 2>/dev/null && echo open-$fd >> fds.txt; done; exec 7</dev/null; ( : >&7 ) 2>/dev/null && echo probe-ok >> fds.txt";

/// The header of a log file: the 11 bytes `pero-log 1` and a line feed.
pub const HEADER: &[u8] = b"pero-log 1\n";

/// `Out` of the test cases.
pub const OUT: LogStream = LogStream::Out;
/// `Err` of the test cases.
pub const ERR: LogStream = LogStream::Err;

/// This many seconds.
pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// T0 and this many seconds.
pub fn t0_plus(seconds: u64) -> Timestamp {
    t0().checked_add(secs(seconds)).unwrap()
}

/// The path as text; the sandbox keeps its paths valid UTF-8.
pub fn text_of(path: &Path) -> &str {
    match path.to_str() {
        Some(text) => text,
        None => panic!("the path {} is not valid UTF-8", path.display()),
    }
}

/// All the bytes of a file.
pub fn read_bytes(path: &Path) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

/// Creates one folder.
pub fn create_folder(path: &Path) {
    if let Err(error) = std::fs::create_dir(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

/// The names of the entries of a folder, sorted.
pub fn names_in(folder: &Path) -> Vec<String> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
    };
    let mut names: Vec<String> = entries
        .map(|entry| match entry {
            Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
            Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
        })
        .collect();
    names.sort();
    names
}

/// Whether `bytes` holds `part` somewhere.
pub fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

// The log.

/// A line of a log as the test cases write it: (time, stream, continued, text).
pub type Line = (Timestamp, LogStream, bool, String);

/// A line with this text.
pub fn line(at: Timestamp, stream: LogStream, continued: bool, text: &str) -> Line {
    (at, stream, continued, text.to_owned())
}

/// The texts of the lines of one stream, in the order of the file. Every one of them must be
/// a whole line: none is continued.
pub fn texts_of(lines: &[Line], stream: LogStream) -> Vec<&str> {
    lines
        .iter()
        .filter(|line| line.1 == stream)
        .map(|line| {
            assert!(!line.2, "a line is continued: {line:?}");
            line.3.as_str()
        })
        .collect()
}

/// The bytes of a log file, read as section 8.3 of the specification says.
pub struct LogRead {
    /// The entries: every piece that ends with a line feed.
    pub lines: Vec<Line>,
    /// How many bytes follow the last line feed: an entry that is being written. They are
    /// left out of `lines`.
    pub unfinished: usize,
}

/// Reads the bytes of a log file: the first 11 bytes must be the header, and
/// `LogHeader::decode` of the first bytes must give a header without a note and the length
/// 11; the rest is cut at line feeds, and every piece that ends with a line feed must be a
/// `LogEntry::Line` under `LogEntry::decode`.
pub fn read_log(bytes: &[u8]) -> LogRead {
    assert!(
        bytes.starts_with(HEADER),
        "the log file does not begin with the header: its first bytes are {:?}",
        String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_HEADER_LEN)])
    );
    match LogHeader::decode(&bytes[..bytes.len().min(MAX_HEADER_LEN)]) {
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

/// The run id of every step.
pub fn run_id() -> RunId {
    RunId::new(t0(), 7)
}

/// The step key of every step.
pub fn step_key() -> StepKey {
    StepKey::Step(StepId::new("s").unwrap())
}

/// The start of a case: a sandbox, its launcher, and the folders `work` and `attempt` below
/// the apps root, both created. The result file is `attempt/attempt-1.result.json` and the
/// log file is `attempt/attempt-1.log`.
pub struct Case {
    pub sb: Rc<Sandbox>,
    launcher: Launcher,
    pub work: PathBuf,
    pub attempt: PathBuf,
    pub result_file: PathBuf,
    pub log_file: PathBuf,
}

impl Case {
    pub fn new() -> Case {
        Case::in_folders(Rc::new(Sandbox::new()), "work", "attempt")
    }

    /// The second round of case 134: the same sandbox, with the folders `work2` and
    /// `attempt2`.
    pub fn second_round(&self) -> Case {
        Case::in_folders(Rc::clone(&self.sb), "work2", "attempt2")
    }

    fn in_folders(sb: Rc<Sandbox>, work: &str, attempt: &str) -> Case {
        let launcher = launcher(&sb);
        let work = sb.apps_root().join(work);
        let attempt = sb.apps_root().join(attempt);
        create_folder(&work);
        create_folder(&attempt);
        Case {
            result_file: attempt.join("attempt-1.result.json"),
            log_file: attempt.join("attempt-1.log"),
            sb,
            launcher,
            work,
            attempt,
        }
    }

    /// A step of this command without a log file, in this working directory, with `PATH` and
    /// these further variables in its environment.
    fn step_of(&self, command: &str, workdir: &Path, more_env: &[(&str, &str)]) -> StepStart {
        let mut env = BTreeMap::from([("PATH".to_owned(), STEP_PATH.to_owned())]);
        for (name, value) in more_env {
            env.insert((*name).to_owned(), (*value).to_owned());
        }
        StepStart::new(
            run_id(),
            step_key(),
            1,
            command,
            text_of(workdir),
            text_of(&self.result_file),
        )
        .env(env)
    }

    /// “The step of COMMAND”: a case adds `.mask(…)`, `.timeout(…)` and `.grace(…)` where it
    /// names them.
    pub fn step(&self, command: &str) -> StepStart {
        self.step_of(command, &self.work, &[])
            .log_file(text_of(&self.log_file))
    }

    /// “The step of COMMAND” with more variables in its environment.
    pub fn step_with_env(&self, command: &str, more_env: &[(&str, &str)]) -> StepStart {
        self.step_of(command, &self.work, more_env)
            .log_file(text_of(&self.log_file))
    }

    /// “The step of COMMAND” with another working directory.
    pub fn step_in(&self, command: &str, workdir: &Path) -> StepStart {
        self.step_of(command, workdir, &[])
            .log_file(text_of(&self.log_file))
    }

    /// The step of this command built without `.log_file`.
    pub fn step_without_log(&self, command: &str) -> StepStart {
        self.step_of(command, &self.work, &[])
    }

    /// “Start”: `launcher.start(step).await`, which must be `Ok`.
    pub async fn start(&self, step: StepStart) -> StartedStep {
        match self.launcher.start(step).await {
            Ok(started) => started,
            Err(error) => panic!("the launcher did not start the step: {error:?}"),
        }
    }

    /// “Wait for `x.txt`” in the working directory of the command.
    pub fn wait_for_file(&self, name: &str) {
        let path = self.work.join(name);
        wait_for(&format!("the file {}", path.display()), || {
            path.exists().then_some(())
        });
    }

    /// “Write `go.txt`”, “write `go-<r>.txt`”: puts a file of this name into the working
    /// directory of the command.
    pub fn write_file(&self, name: &str) {
        let path = self.work.join(name);
        if let Err(error) = std::fs::write(&path, b"") {
            panic!("cannot write {}: {error}", path.display());
        }
    }

    /// “Move the clock by d”, with d in seconds.
    pub fn move_clock(&self, seconds: u64) {
        self.sb.clock().advance(secs(seconds));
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

    /// The bytes of the log file, which must exist.
    pub fn log_bytes(&self) -> Vec<u8> {
        read_bytes(&self.log_file)
    }

    /// One look at the log while the step may still run: the lines of the file as it is at
    /// this moment. A log file that does not exist yet counts as no lines: the wrapper
    /// creates it only after its listeners are installed (G6). Bytes after the last line feed
    /// are an entry that is being written and are left out.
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

    /// “The final log”: the log read after the wrapper has ended. The file then ends with a
    /// line feed or is the header alone.
    pub fn final_log(&self) -> Vec<Line> {
        let read = read_log(&self.log_bytes());
        assert_eq!(
            read.unfinished, 0,
            "the final log does not end with a line feed: {} bytes follow the last one",
            read.unfinished
        );
        read.lines
    }
}

/// “The wrapper ends with 0”: `wait_wrapper` gives a status with the code 0.
pub async fn wrapper_ends_with_0(started: StartedStep) {
    let status = wait_wrapper(started).await;
    assert_eq!(status.code(), Some(0), "{status:?}");
}
