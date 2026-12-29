//! Helpers shared by the test modules of this task: the commands and the conventions of
//! `test-cases.md`.
//!
//! Nothing here sends a signal, and nothing here builds a `ProcessRef`. A process id that is
//! read from a file becomes a [`Seen`], which can only be looked up.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pero_acceptance::{STEP_PATH, Sandbox, launcher, t0, wait_for, wait_wrapper};
use pero_contracts::state::{StateFile, StepKey, StepResult};
use pero_contracts::{Duration, RunId, StepId, Timestamp};
use pero_platform::{Pid, ProcessStart, process_is_alive, process_start};
use pero_wrapper::{Launcher, StartedStep, StepStart};

// The commands of `test-cases.md`, byte for byte. Each ends by itself within 30 seconds.

/// One process, the shell replaced by `sleep`, which dies of the termination signal.
/// Ends by itself after 25 s.
pub const SLEEP: &str = "echo ready > ready.txt; exec sleep 25";

/// Handles the termination signal: its trap waits until the `sleep`, which dies of the same
/// signal, is gone, and then exits with 7. Ends by itself after 25 s.
pub const TRAP: &str = "trap 'wait; exit 7' TERM; sleep 25 & echo ready > ready.txt; wait";

/// Notes the termination signal in `term.txt` and goes on, and its child ignores it, so only
/// a kill ends it. Ends by itself after 25 s.
pub const STUBBORN: &str = "trap 'echo term > term.txt' TERM; (trap '' TERM; echo ready > ready.txt; exec sleep 25) & wait; wait; wait";

/// A shell, whose process id is in `shell.txt`, that dies of the termination signal, and a
/// child, whose process id is in `child.txt`, that ignores it. Ends by itself after 25 s.
pub const LEFTOVER: &str = "echo $$ > shell.txt; (trap '' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; sleep 25; echo survived > survived.txt) & wait";

/// Ends at once and leaves a process that writes a file a second later.
pub const BACKGROUND: &str = "(sleep 1; echo survived > survived.txt) & exit 0";

/// Tells whether a read from its standard input found data or the end. Ends at once.
pub const STDIN: &str = "if read line; then echo data > stdin.txt; else echo eof > stdin.txt; fi";

/// Writes its process group, the process id of its parent, and the process group and the
/// parent of that parent. Ends at once.
pub const WHO: &str = "ps -o pgid= -p $$ > pgid.txt; echo $PPID > wpid.txt; ps -o pgid= -p $PPID > wpgid.txt; ps -o ppid= -p $PPID > wppid.txt";

/// Writes one line to its standard output and one to its standard error. Ends at once.
pub const NOISY: &str = "echo OUT-120-MARK; echo ERR-120-MARK >&2; echo done > done.txt";

/// As SLEEP, with a file that says that the command was started. Ends by itself after 25 s.
pub const EARLY: &str = "echo started > started.txt; exec sleep 25";

/// GATE(c): waits until the test writes `go.txt` and then exits with `code`. It gives up
/// after 200 rounds of a tenth of a second, which is 23 s as measured.
pub fn gate(code: i32) -> String {
    format!(
        "echo ready > ready.txt; i=0; while [ ! -f go.txt ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; exit {code}"
    )
}

/// The text of the workflow file of a daemon case: one step with this command, on one line.
pub fn workflow_text(name: &str, step: &str, command: &str) -> String {
    assert!(!command.contains('\n'), "{command:?}");
    format!(
        "format: 1\nname: {name}\nsteps:\n  - id: {step}\n    timeout: 1m\n    run: |\n      {command}\n"
    )
}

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

/// The file `name` of a folder as text.
pub fn read(folder: &Path, name: &str) -> String {
    let path = folder.join(name);
    match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

/// The number that a file of a folder holds: the trimmed text parsed as `u32`.
pub fn number_in(folder: &Path, name: &str) -> u32 {
    let text = read(folder, name);
    match text.trim().parse() {
        Ok(number) => number,
        Err(error) => panic!("{name} holds {text:?}, which is no number: {error}"),
    }
}

/// “Wait for `x.txt`”: until the file exists in this folder.
pub fn wait_for_file(folder: &Path, name: &str) {
    let path = folder.join(name);
    wait_for(&format!("the file {}", path.display()), || {
        path.exists().then_some(())
    });
}

/// “Write `go.txt`”: creates the file in this folder.
pub fn write_go(folder: &Path) {
    let path = folder.join("go.txt");
    if let Err(error) = std::fs::write(&path, b"") {
        panic!("cannot write {}: {error}", path.display());
    }
}

/// A process whose id a command wrote into a file, together with its start. It is only
/// looked up: nothing can be signalled through this value.
pub struct Seen {
    name: String,
    pid: Pid,
    start: ProcessStart,
}

/// “The process of `x.txt`”: the number of the file made a `Pid`, together with its start,
/// which the system must be able to tell at this moment.
pub fn process_of(folder: &Path, name: &str) -> Seen {
    let number = number_in(folder, name);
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

impl Seen {
    /// “Wait until it has ended”: until the system says that no process with this id and
    /// this start is alive. Only looks.
    pub fn wait_ended(&self) {
        let what = format!("the process {} of {} to end", self.pid, self.name);
        wait_for(&what, || {
            matches!(process_is_alive(self.pid, &self.start), Ok(false)).then_some(())
        });
    }
}

/// The run id of every step that a test starts through the launcher.
pub fn run_id() -> RunId {
    RunId::new(t0(), 7)
}

/// The step key of every step that a test starts through the launcher.
pub fn step_key() -> StepKey {
    StepKey::Step(StepId::new("s").unwrap())
}

/// What every result is checked for, whatever the case: the format, and the time of the
/// start, which is T0 because no case moves the clock before its step is started.
fn check_result(result: &StepResult) {
    assert_eq!(result.format, StepResult::FORMAT, "{result:?}");
    assert_eq!(result.attempt, 1, "{result:?}");
    assert_eq!(result.started_at, t0(), "{result:?}");
}

/// The start of a case “through the launcher”: a sandbox, its launcher, the folder `work`
/// below the apps root, and the path of the result file, `result.json` in the apps root.
pub struct LauncherCase {
    pub sb: Sandbox,
    pub launcher: Launcher,
    pub work: PathBuf,
    pub result_file: PathBuf,
}

impl LauncherCase {
    pub fn new() -> LauncherCase {
        let sb = Sandbox::new();
        let launcher = launcher(&sb);
        let work = sb.apps_root().join("work");
        if let Err(error) = std::fs::create_dir(&work) {
            panic!("cannot create the folder {}: {error}", work.display());
        }
        let result_file = sb.apps_root().join("result.json");
        LauncherCase {
            sb,
            launcher,
            work,
            result_file,
        }
    }

    /// “The step of COMMAND”, without a timeout and without a grace: a case adds
    /// `.timeout(…)` and `.grace(…)` where it names them.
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

    /// “Start”: `launcher.start(step).await`, which must be `Ok`.
    pub async fn start(&self, step: StepStart) -> StartedStep {
        match self.launcher.start(step).await {
            Ok(started) => started,
            Err(error) => panic!("the launcher did not start the step: {error:?}"),
        }
    }

    /// “Wait for `x.txt`” in the working directory of the command.
    pub fn wait_for_file(&self, name: &str) {
        wait_for_file(&self.work, name);
    }

    /// “Write `go.txt`” in the working directory of the command.
    pub fn write_go(&self) {
        write_go(&self.work);
    }

    /// “Move the clock by d”, with d in seconds.
    pub fn move_clock(&self, seconds: u64) {
        self.sb.clock().advance(secs(seconds));
    }

    /// “The result”: waits until the result file exists and reads it. The wrapper writes the
    /// file through a temporary file and a rename, so a file that exists is whole.
    pub fn result(&self) -> StepResult {
        let what = format!("the result file {}", self.result_file.display());
        wait_for(&what, || self.result_file.exists().then_some(()));
        let bytes = match std::fs::read(&self.result_file) {
            Ok(bytes) => bytes,
            Err(error) => panic!("cannot read {}: {error}", self.result_file.display()),
        };
        let result = match StepResult::from_json(&bytes) {
            Ok(result) => result,
            Err(error) => panic!(
                "the result file holds no step result: {error:?}: {:?}",
                String::from_utf8_lossy(&bytes)
            ),
        };
        check_result(&result);
        assert_eq!(result.run_id, run_id(), "{result:?}");
        assert_eq!(result.step, step_key(), "{result:?}");
        result
    }
}

/// “The wrapper ends with 0”: `wait_wrapper` gives a status with the code 0.
pub async fn wrapper_ends_with_0(started: StartedStep) {
    let status = wait_wrapper(started).await;
    assert_eq!(status.code(), Some(0), "{status:?}");
}

/// “The result” through a daemon: waits until the state below the data root holds the result
/// of the attempt 1 of this step of this run.
pub fn daemon_result(sb: &Sandbox, run_id: &RunId, step: &str) -> StepResult {
    let what = format!("the result of the step {step} of the run {run_id}");
    let result = wait_for(&what, || sb.state().result(run_id, step, 1).cloned());
    check_result(&result);
    assert_eq!(result.run_id, *run_id, "{result:?}");
    assert_eq!(result.step.to_string(), step, "{result:?}");
    result
}
