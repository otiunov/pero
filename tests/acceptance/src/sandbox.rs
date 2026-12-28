//! A temporary folder with everything one daemon needs (H4 to H6, H10).

use std::fs::{self, File};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use pero_contracts::RunId;
use pero_contracts::state::RunState;
use pero_platform::TEST_CLOCK_ENV;
use tempfile::TempDir;

use crate::child::HeldChild;
use crate::clock::{TestClock, t0};
use crate::daemon::{Daemon, Sender, system_sender};
use crate::exe::pero_exe;
use crate::state::StateDocs;
use crate::wait::wait_for;

/// The `PATH` that a step gets in a sandbox.
pub const STEP_PATH: &str = "/usr/bin:/bin";
/// A variable that every `pero` process of a sandbox gets, with the value `1`, and that no
/// step may see.
pub const CANARY_ENV: &str = "PERO_ACCEPTANCE_CANARY";

/// The longest socket path that a sandbox uses, in bytes. The limits of the systems are 104
/// on macOS and 108 on Linux.
const MAX_SOCKET_PATH_BYTES: usize = 100;

/// What a `pero` process left behind.
#[derive(Debug, Clone)]
pub struct Output {
    /// The exit code; `None` when a signal ended the process.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// The two files of a sandbox that take the standard output and the standard error of one
/// process.
pub(crate) struct Capture {
    stdout: PathBuf,
    stderr: PathBuf,
}

impl Capture {
    /// Gives the command its standard input from `/dev/null` and its standard output and
    /// standard error into the two files.
    pub(crate) fn attach(&self, command: &mut Command) {
        command
            .stdin(Stdio::null())
            .stdout(create(&self.stdout))
            .stderr(create(&self.stderr));
    }

    /// The standard error so far.
    pub(crate) fn stderr(&self) -> String {
        read_text(&self.stderr)
    }

    /// What the process left behind, with this exit code.
    pub(crate) fn output(&self, code: Option<i32>) -> Output {
        Output {
            code,
            stdout: read_text(&self.stdout),
            stderr: read_text(&self.stderr),
        }
    }
}

fn create(path: &Path) -> File {
    match File::create(path) {
        Ok(file) => file,
        Err(error) => panic!("cannot create the output file {}: {error}", path.display()),
    }
}

fn read_text(path: &Path) -> String {
    match fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => panic!("cannot read the output file {}: {error}", path.display()),
    }
}

fn create_dir(path: &Path) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

/// A temporary folder with everything one daemon needs.
pub struct Sandbox {
    spaces_root: PathBuf,
    apps_root: PathBuf,
    data_root: PathBuf,
    socket: PathBuf,
    clock: TestClock,
    /// Where the output files of the processes go.
    outputs: PathBuf,
    /// The number of the next pair of output files.
    next_output: AtomicU32,
    // Dropping these removes the folders, so they come last.
    _socket_folder: Option<TempDir>,
    _folder: TempDir,
}

/// `Sandbox::new()`.
impl Default for Sandbox {
    fn default() -> Sandbox {
        Sandbox::new()
    }
}

impl Sandbox {
    pub fn new() -> Sandbox {
        let folder = match tempfile::tempdir() {
            Ok(folder) => folder,
            Err(error) => panic!("cannot create the temporary folder of a sandbox: {error}"),
        };
        let root = match folder.path().canonicalize() {
            Ok(root) => root,
            Err(error) => panic!(
                "cannot resolve the temporary folder {}: {error}",
                folder.path().display()
            ),
        };

        let spaces_root = root.join("spaces");
        let apps_root = root.join("apps");
        let outputs = root.join("output");
        create_dir(&spaces_root);
        create_dir(&apps_root);
        create_dir(&outputs);
        let clock = TestClock::create(root.join("clock"), t0());

        // A socket path has a short limit, and a temporary folder can have a long path.
        let mut socket = root.join("pero.sock");
        let mut socket_folder = None;
        if socket.as_os_str().len() > MAX_SOCKET_PATH_BYTES {
            let short = match tempfile::tempdir_in("/tmp") {
                Ok(short) => short,
                Err(error) => panic!("cannot create a temporary folder in /tmp: {error}"),
            };
            socket = short.path().join("pero.sock");
            socket_folder = Some(short);
        }

        Sandbox {
            spaces_root,
            apps_root,
            data_root: root.join("data"),
            socket,
            clock,
            outputs,
            next_output: AtomicU32::new(0),
            _socket_folder: socket_folder,
            _folder: folder,
        }
    }

    pub fn spaces_root(&self) -> &Path {
        &self.spaces_root
    }

    pub fn apps_root(&self) -> &Path {
        &self.apps_root
    }

    pub fn data_root(&self) -> &Path {
        &self.data_root
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    pub fn clock(&self) -> &TestClock {
        &self.clock
    }

    /// Writes `<spaces root>/<space>/pero/<name>.yaml` with this text and returns its path.
    pub fn write_workflow(&self, space: &str, name: &str, yaml: &str) -> PathBuf {
        let folder = self.spaces_root.join(space).join("pero");
        create_dir(&folder);
        let path = folder.join(format!("{name}.yaml"));
        if let Err(error) = fs::write(&path, yaml) {
            panic!("cannot write the workflow file {}: {error}", path.display());
        }
        path
    }

    /// `pero` with these arguments and the environment of the sandbox, not started.
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(pero_exe());
        command
            .args(args)
            .env_clear()
            .env("PERO_DAEMON_SPACES_ROOT", &self.spaces_root)
            .env("PERO_DAEMON_APPS_ROOT", &self.apps_root)
            .env("PERO_DAEMON_DATA_ROOT", &self.data_root)
            .env("PERO_DAEMON_SOCKET", &self.socket)
            .env("PERO_DAEMON_PATH", STEP_PATH)
            .env(TEST_CLOCK_ENV, self.clock.path())
            .env(CANARY_ENV, "1");
        command
    }

    /// Runs the command to its end.
    pub fn run(&self, mut command: Command) -> Output {
        let capture = self.capture();
        capture.attach(&mut command);
        let what = format!("{command:?} to end");
        let mut child = HeldChild::spawn(&mut command);

        // Each poll is one `try_wait`. The watchdog of `wait_for` is a panic: it is caught
        // here only to end the child, which is still held, and then goes on.
        let waited = catch_unwind(AssertUnwindSafe(|| {
            wait_for(&what, || child.collect_if_ended())
        }));
        match waited {
            Ok(code) => capture.output(code),
            Err(panic) => {
                child.kill_and_collect();
                resume_unwind(panic)
            }
        }
    }

    /// `run(command(args))`.
    pub fn pero(&self, args: &[&str]) -> Output {
        self.run(self.command(args))
    }

    /// Starts the command as a daemon and does not wait for it.
    pub fn spawn_daemon_with(&self, command: Command) -> Daemon {
        self.spawn_daemon_with_sender(command, system_sender())
    }

    /// The private constructor of H15: a daemon whose signals go to this sender. Only
    /// `spawn_daemon_with` and the unit tests of the harness call it.
    pub(crate) fn spawn_daemon_with_sender(&self, command: Command, sender: Sender) -> Daemon {
        Daemon::start(command, self.capture(), self.socket.clone(), sender)
    }

    /// `spawn_daemon_with(command(&["daemon"]))`.
    pub fn spawn_daemon(&self) -> Daemon {
        self.spawn_daemon_with(self.command(&["daemon"]))
    }

    /// `spawn_daemon()` and `wait_ready()`.
    pub fn start_daemon(&self) -> Daemon {
        let mut daemon = self.spawn_daemon();
        daemon.wait_ready();
        daemon
    }

    /// `pero run <space> <workflow>`: checks the exit code 0 and returns the run id it printed.
    pub fn run_start(&self, space: &str, workflow: &str) -> RunId {
        let output = self.pero(&["run", space, workflow]);
        let run_id = output
            .stdout
            .strip_suffix('\n')
            .and_then(|line| line.parse::<RunId>().ok());
        match (output.code, run_id) {
            (Some(0), Some(run_id)) => run_id,
            _ => panic!(
                "pero run {space} {workflow} did not exit with 0 and print one run id: {output:?}"
            ),
        }
    }

    /// Waits until the run state of this run has a finished status, and returns it.
    pub fn wait_finished(&self, run_id: &RunId) -> RunState {
        wait_for(&format!("the run {run_id} to finish"), || {
            self.state()
                .run(run_id)
                .filter(|run| run.status.is_finished())
                .cloned()
        })
    }

    /// `StateDocs::read(data_root())`.
    pub fn state(&self) -> StateDocs {
        StateDocs::read(&self.data_root)
    }

    /// The files for the output of the next process.
    fn capture(&self) -> Capture {
        let number = self.next_output.fetch_add(1, Ordering::Relaxed);
        Capture {
            stdout: self.outputs.join(format!("{number}.stdout")),
            stderr: self.outputs.join(format!("{number}.stderr")),
        }
    }
}
