//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Nothing here sends a signal, and nothing here may ever do so (specification, Y1). A process
//! that a test started ends because the test lets go of a pipe, never because of a call.

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Mutex, PoisonError};

use pero_acceptance::wait_for;
use pero_platform::{Pid, ProcessGroupError, process_group_has_members, process_start};

/// `HUGE` of the test cases: an id that neither system gives to a process or to a group.
pub const HUGE: u32 = 2_147_483_647;

/// `pid(raw)` of the test cases: `Pid::new(raw)`, which must succeed.
pub fn pid(raw: u32) -> Pid {
    match Pid::new(raw) {
        Ok(pid) => pid,
        Err(error) => panic!("{error}"),
    }
}

/// The id of a child that was started, which is also the id of its group when the child was
/// started in a group of its own.
pub fn pid_of(child: &Child) -> Pid {
    pid(child.id())
}

/// “Into the group G”: the number that `Command::process_group` takes for the group.
pub fn group_number(group: Pid) -> i32 {
    match i32::try_from(group.get()) {
        Ok(number) => number,
        Err(error) => panic!("the group {group} is no number that a command takes: {error}"),
    }
}

/// The one lock of the target, held for the time of every start (Y5). On macOS `std` makes a
/// pipe and marks it close-on-exec in two steps, so a process that another thread started in
/// between would inherit the writing end of a foreign pipe and could keep a child of another
/// test waiting for ever.
static START: Mutex<()> = Mutex::new(());

/// `start(command)` of the test cases. No test starts a process in any other way, except
/// through [`output`], which calls this.
pub fn start(command: &mut Command) -> io::Result<Child> {
    let _held = START.lock().unwrap_or_else(PoisonError::into_inner);
    command.spawn()
}

/// [`start`] for a process that every machine can start: a failure fails the test.
pub fn must_start(command: &mut Command) -> Child {
    match start(command) {
        Ok(child) => child,
        Err(error) => panic!("cannot start {:?}: {error}", command.get_program()),
    }
}

/// `output(command)` of the test cases: runs a program to its end, with its standard input on
/// `/dev/null`, and gives its standard output. It is only for a program that waits for nothing
/// and ends at once by itself, which is `ps`: this is the one place that reads an output and
/// collects a process without the watchdog.
pub fn output(command: &mut Command) -> io::Result<String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let child = start(command)?;
    let output = child.wait_with_output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// `script(text, name)` of the test cases: `sh -c <text> <name>`, with its standard input and
/// its standard output in pipes and its standard error on `/dev/null`. The name is `$0` of the
/// script; it only marks the process for `pgrep`.
pub fn script(text: &str, name: &str) -> Command {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(text)
        .arg(name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    command
}

/// `waiter(name)` of the test cases: `sh -c 'read line' <name>`, with its standard input in a
/// pipe and its output on `/dev/null`. It runs until its standard input ends.
pub fn waiter(name: &str) -> Command {
    let mut command = script("read line", name);
    command.stdout(Stdio::null());
    command
}

/// `let_go(child)` of the test cases: drops the standard input handle of the child, which ends
/// the pipe.
pub fn let_go(child: &mut Child) {
    drop(child.stdin.take());
}

/// `ended(id)` of the test cases: waits until `process_start(id)` is `Ok(None)`. An error
/// fails the test.
pub fn ended(id: Pid) {
    wait_for(
        &format!("the end of process {id}"),
        || match process_start(id) {
            Ok(None) => Some(()),
            Ok(Some(_)) => None,
            Err(error) => panic!("process_start({id}) failed: {error}"),
        },
    );
}

/// Collects a child. Called only after [`ended`] has returned for that child, so the call
/// waits for nothing that may not come.
pub fn collect(child: &mut Child) -> ExitStatus {
    match child.wait() {
        Ok(status) => status,
        Err(error) => panic!("cannot collect process {}: {error}", child.id()),
    }
}

/// `look(group)` of the test cases: `process_group_has_members(group)`. An answer `Unsettled`
/// is asked again, at most 20 times; the 20th such answer in a row fails the test. Every other
/// answer is given back as it is.
pub fn look(group: Pid) -> Result<bool, ProcessGroupError> {
    for _ in 0..20 {
        match process_group_has_members(group) {
            Err(ProcessGroupError::Unsettled { .. }) => {}
            answer => return answer,
        }
    }
    panic!("process_group_has_members({group}) answered Unsettled 20 times in a row");
}

/// One [`look`] that must give `Ok(expected)`. `what` says which look of which case it is.
pub fn expect_look(group: Pid, expected: bool, what: &str) {
    match look(group) {
        Ok(answer) if answer == expected => {}
        answer => panic!(
            "{what}: process_group_has_members({group}) gave {answer:?}, expected Ok({expected})"
        ),
    }
}

/// `empty(group)` of the test cases: waits until `look(group)` is `Ok(false)`. An error fails
/// the test.
pub fn empty(group: Pid) {
    wait_for(
        &format!("process group {group} to have no member"),
        || match look(group) {
            Ok(false) => Some(()),
            Ok(true) => None,
            Err(error) => panic!("process_group_has_members({group}) failed: {error:?}"),
        },
    );
}

/// The lines of the standard output of a child, read by a thread. See [`lines`].
pub struct Lines {
    receiver: Receiver<String>,
    waiting: VecDeque<String>,
    over: bool,
}

impl Lines {
    /// Takes in what the thread has sent so far, without waiting.
    fn take_in(&mut self) {
        loop {
            match self.receiver.try_recv() {
                Ok(line) => self.waiting.push_back(line),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.over = true;
                    return;
                }
            }
        }
    }
}

/// `lines(child)` of the test cases: takes the standard output of the child and starts a thread
/// that reads it line by line, sends every line through a channel and ends when the output
/// ends. No test reads the output of a running child in any other way: a blocking read has no
/// watchdog. A test that fails drops its handles, which ends the pipes, the children and with
/// them the thread.
pub fn lines(child: &mut Child) -> Lines {
    let Some(output) = child.stdout.take() else {
        panic!(
            "the standard output of process {} is no pipe, or was taken before",
            child.id()
        );
    };
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(output);
        loop {
            let mut line = Vec::new();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&line);
                    let text = text.trim_end_matches(['\n', '\r']).to_owned();
                    if sender.send(text).is_err() {
                        break;
                    }
                }
            }
        }
    });
    Lines {
        receiver,
        waiting: VecDeque::new(),
        over: false,
    }
}

/// `next_line(lines, part)` of the test cases: waits for the first line that contains `part`;
/// every line contains the empty `part`. `None` when the output has ended without such a line.
pub fn next_line(lines: &mut Lines, part: &str) -> Option<String> {
    wait_for(
        &format!("a line of a child that contains {part:?}, or the end of its output"),
        || {
            lines.take_in();
            while let Some(line) = lines.waiting.pop_front() {
                if line.contains(part) {
                    return Some(Some(line));
                }
            }
            lines.over.then_some(None)
        },
    )
}

/// `over(lines)` of the test cases: whether the output has ended, without waiting. The output
/// ends when the last process that holds its writing end has ended.
pub fn over(lines: &mut Lines) -> bool {
    lines.take_in();
    lines.over
}

/// `report(case, reason)` of the test cases: the line of a case that did not run and passes.
/// It is for three places only: case 12 on both systems, and twice in case 11 where
/// `Platform::current()` is macOS. The line goes to standard error directly and not through a
/// print macro, because the test harness shows what the print macros write only for a failing
/// test. A line that cannot be written fails the test: a case must not pass unseen.
pub fn report(case: u32, reason: &str) {
    let line = format!("platform_group_members: case {case} did not run: {reason}\n");
    let mut error = io::stderr().lock();
    let written = error
        .write_all(line.as_bytes())
        .and_then(|()| error.flush());
    if let Err(failure) = written {
        panic!("case {case} did not run ({reason}), and its line cannot be written: {failure}");
    }
}

/// The root of the workspace: two folders up from the acceptance crate.
pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}
