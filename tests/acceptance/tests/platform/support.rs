//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::ffi::OsStr;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use pero_contracts::Timestamp;
use pero_platform::{Pid, ProcessStart, current_uid, process_start};

/// `ts("…")` of the test cases: the timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `T0` of the test cases.
pub fn t0() -> Timestamp {
    ts("2026-12-25T03:00:00Z")
}

/// A waker that counts its wake-ups: “woken” in the test cases is this count.
pub struct WakeCounter(AtomicUsize);

impl WakeCounter {
    pub fn new() -> Arc<WakeCounter> {
        Arc::new(WakeCounter(AtomicUsize::new(0)))
    }

    pub fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// One call of `poll`, with a waker that reports to `counter`.
pub fn poll_once<F>(future: Pin<&mut F>, counter: &Arc<WakeCounter>) -> Poll<F::Output>
where
    F: Future + ?Sized,
{
    let waker = Waker::from(Arc::clone(counter));
    let mut context = Context::from_waker(&waker);
    future.poll(&mut context)
}

/// `advance(d)` of the test cases: moves Tokio's paused timer, and lets it fire what is due.
pub async fn advance(duration: std::time::Duration) {
    tokio::time::advance(duration).await;
}

/// Replaces a file as the test cases say: the new content is written to another name in the
/// same folder and renamed over the file, with `std` and not with `write_atomic`.
pub fn replace_file(path: &Path, content: impl AsRef<[u8]>) {
    let mut name = path.file_name().unwrap().to_os_string();
    name.push(".next");
    let next = path.with_file_name(name);
    fs::write(&next, content).unwrap();
    fs::rename(&next, path).unwrap();
}

/// “The names in `dir`”: the sorted list of its entries.
pub fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// `HUGE` of the test cases: an id that no process has on either system.
pub const HUGE: u32 = 2_147_483_647;

/// The process id with this number.
pub fn pid(raw: u32) -> Pid {
    match Pid::new(raw) {
        Ok(pid) => pid,
        Err(error) => panic!("{error}"),
    }
}

/// The process id of a child that was started.
pub fn pid_of(child: &Child) -> Pid {
    pid(child.id())
}

/// The start of a process that must be running.
pub fn start_of(pid: Pid) -> ProcessStart {
    match process_start(pid) {
        Ok(Some(start)) => start,
        other => panic!("process_start({pid}) gave {other:?}, expected a start"),
    }
}

/// `other(start)` of the test cases: a valid value that differs from `start`.
pub fn other(start: &ProcessStart) -> ProcessStart {
    format!("{start}0").parse::<ProcessStart>().unwrap()
}

/// `ended(pid)` of the test cases: polls `process_start(pid)` until it is `Ok(None)`, with
/// `yield_now` between the rounds. More than ten million rounds fail the test.
pub fn ended(pid: Pid) {
    let mut last = String::from("nothing");
    for _ in 0..10_000_000_u32 {
        match process_start(pid) {
            Ok(None) => return,
            answer => last = format!("{answer:?}"),
        }
        std::thread::yield_now();
    }
    panic!("process {pid} still counts as running after ten million rounds: {last}");
}

/// `run(program, args)` of the test cases: the standard output of a command without the
/// surrounding whitespace, or nothing when the command cannot be started or does not exit
/// with 0.
pub fn run(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// “Not root” of the test cases: a case that needs it returns at once when this is `true`.
pub fn is_root() -> bool {
    current_uid() == 0
}

/// A helper process that takes nothing from the test and gives nothing back. It ends by itself.
pub fn quiet(program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

/// `sh -c <script>` with its standard output in a pipe.
pub fn shell(script: &str) -> Command {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    command
}

/// The test executable itself, started again to run one helper test and nothing else. The
/// helper does its work only when `marker` is set.
pub fn helper_child(helper: &str, marker: &str, value: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", helper, "--nocapture", "--test-threads=1"])
        .env(marker, value)
        .stdin(Stdio::null());
    command
}

/// A child process that a test started. When the test ends early, the child is killed and
/// collected, so a failing test leaves no process of its own behind.
pub struct Started(pub Child);

impl Drop for Started {
    fn drop(&mut self) {
        // After a `wait` of the test both calls do nothing.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The root of the workspace: two folders up from the acceptance crate.
pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}
