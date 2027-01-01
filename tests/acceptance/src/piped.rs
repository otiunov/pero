//! A process whose standard output is a pipe (task 166-cli-wire: its specification, section
//! 5.4 and the statements PH1 to PH6).
//!
//! `Sandbox::run` takes the standard output of a process into a file. What a command does
//! when its output goes into a pipe cannot be seen that way: whether an output that is longer
//! than a pipe holds arrives whole, and what the command does when nobody reads the pipe.
//! [`run_piped`] gives a command the writing end of a pipe and reads the other end to its end
//! while the process runs. [`run_closed_stdout`] gives it the writing end of a pipe whose
//! reading end is closed before the start, so the first write of the process meets no reader.
//!
//! How the rule of the library, “start `pero` only through `Sandbox`”, is kept: the two
//! functions build no command. A test gives them one that `Sandbox::command` built, as in
//! `run_piped(sb.command(&["vars", "team"]))`, so the program, the arguments and the cleared
//! environment of the process are those of the sandbox. The functions set the three standard
//! streams and nothing else: they add, change and remove no argument, no variable and not
//! the working folder of the command (PH5). They start it through `HeldChild::spawn`, as
//! `Sandbox::run` does, so a command of `pero prune` is refused before a process is started
//! (233, WG1): the cleanup stays with `PruneSandbox`.
//!
//! The rules H11 and H15 hold as for `Sandbox::run`: the only signal is the `Child::kill` of a
//! child that is still held when the watchdog of `wait_for` ends the wait for it, and the only
//! pauses are those of `wait_for`.
//!
//! A failure of a function of this file is a panic that names what failed.

use std::fs::File;
use std::io::{PipeReader, PipeWriter, Read, Seek, SeekFrom};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::process::{Command, Stdio};
use std::thread::JoinHandle;

use crate::child::HeldChild;
use crate::sandbox::Output;
use crate::wait::wait_for;

/// A new pipe: its reading end and its writing end.
fn pipe() -> (PipeReader, PipeWriter) {
    match std::io::pipe() {
        Ok(ends) => ends,
        Err(error) => panic!("cannot make a pipe for a standard output: {error}"),
    }
}

/// The temporary file of the harness that takes the standard error of one process. It has no
/// name in a folder, so nothing is left of it when its handles are closed.
struct Errors {
    file: File,
}

impl Errors {
    fn new() -> Errors {
        match tempfile::tempfile() {
            Ok(file) => Errors { file },
            Err(error) => panic!("cannot create the file for a standard error: {error}"),
        }
    }

    /// A second handle on the file, for the process.
    fn for_process(&self) -> File {
        match self.file.try_clone() {
            Ok(file) => file,
            Err(error) => panic!("cannot hand the file for a standard error on: {error}"),
        }
    }

    /// Everything that was written to the file.
    fn text(mut self) -> String {
        let mut bytes = Vec::new();
        // The two handles share one position, which stands behind what the process wrote.
        if let Err(error) = self.file.seek(SeekFrom::Start(0)) {
            panic!("cannot go to the start of the file of a standard error: {error}");
        }
        if let Err(error) = self.file.read_to_end(&mut bytes) {
            panic!("cannot read the file of a standard error: {error}");
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Starts the command and waits for the end of the process, as `Sandbox::run` does. Returns
/// the exit code, `None` for a process that a signal ended.
fn run_to_end(mut command: Command) -> Option<i32> {
    let what = format!("{command:?} to end");
    let mut child = HeldChild::spawn(&mut command);
    // The command holds the writing end of the pipe. It is dropped here, before the first
    // wait, so that the process alone holds a writing end: otherwise the pipe of `run_piped`
    // never ends for its reader, and the pipe of `run_closed_stdout` is none that nobody
    // holds but the process (PH1).
    drop(command);

    // Each poll is one `try_wait`. The watchdog of `wait_for` is a panic: it is caught here
    // only to end the child, which is still held, and then goes on (PH4).
    let waited = catch_unwind(AssertUnwindSafe(|| {
        wait_for(&what, || child.collect_if_ended())
    }));
    match waited {
        Ok(code) => code,
        Err(panic) => {
            child.kill_and_collect();
            resume_unwind(panic)
        }
    }
}

/// Starts the thread that reads the reading end of a pipe to its end.
fn read_to_end(mut reader: PipeReader) -> JoinHandle<std::io::Result<Vec<u8>>> {
    let spawned = std::thread::Builder::new()
        .name("piped".to_owned())
        .spawn(move || {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes).map(|_| bytes)
        });
    match spawned {
        Ok(thread) => thread,
        Err(error) => panic!("cannot start the thread that reads a standard output: {error}"),
    }
}

/// Runs the command to its end with its standard output in a pipe, which the harness
/// reads to its end while the process runs.
///
/// The standard input is `/dev/null` and the standard error a temporary file of the harness.
/// `Output::stdout` is every byte that was read from the pipe. A command of `pero prune` is
/// refused before a process is started.
pub fn run_piped(mut command: Command) -> Output {
    let (reader, writer) = pipe();
    let errors = Errors::new();
    command
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(errors.for_process());
    let what = format!("the standard output of {command:?} to end");

    // The reader runs from before the start, so a process that writes more than a pipe holds
    // is never kept waiting. Nothing is held yet when the start of this thread can fail, and
    // on every way out of `run_to_end` the command is dropped and the child has ended or was
    // never started, so the thread meets the end of the pipe.
    let taken = read_to_end(reader);
    let code = run_to_end(command);

    // The child is collected: the end of the pipe is there unless a process that the child
    // started still holds the writing end.
    wait_for(&what, || taken.is_finished().then_some(()));
    let stdout = match taken.join() {
        Ok(Ok(bytes)) => String::from_utf8_lossy(&bytes).into_owned(),
        Ok(Err(error)) => panic!("cannot read the standard output of a process: {error}"),
        Err(_) => panic!("the thread that reads a standard output has ended with a panic"),
    };
    Output {
        code,
        stdout,
        stderr: errors.text(),
    }
}

/// Runs the command to its end with a standard output that nobody reads: the writing end
/// of a pipe whose reading end was closed before the start.
///
/// The standard input is `/dev/null` and the standard error a temporary file of the harness.
/// Nothing is read, and `Output::stdout` is empty. A command of `pero prune` is refused
/// before a process is started.
pub fn run_closed_stdout(mut command: Command) -> Output {
    let (reader, writer) = pipe();
    // Closed before the start: whatever the process does first, its first write to the
    // standard output meets no reader.
    drop(reader);
    let errors = Errors::new();
    command
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(errors.for_process());

    let code = run_to_end(command);
    Output {
        code,
        stdout: String::new(),
        stderr: errors.text(),
    }
}

#[cfg(test)]
mod tests {
    //! Test cases 28 to 30 of task 166-cli-wire. They start `/bin/sh` and never `pero`: the
    //! one command of this file that is built on the name `pero` is the command of case 30,
    //! which `HeldChild::spawn` refuses before anything is started.

    use std::any::Any;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::process::Command;

    use super::{run_closed_stdout, run_piped};

    /// How the refusal of the harness begins (233, WG1). Written out here, so that a changed
    /// text in `child.rs` is noticed.
    const HARNESS_REFUSES: &str = "the harness starts pero prune only through PruneSandbox: ";

    /// `/bin/sh -c <script>`, not started.
    fn sh(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }

    /// The message of a panic that was caught.
    fn message(panic: Box<dyn Any + Send>) -> String {
        if let Some(text) = panic.downcast_ref::<String>() {
            text.clone()
        } else if let Some(text) = panic.downcast_ref::<&str>() {
            (*text).to_owned()
        } else {
            panic!("the panic carries no text")
        }
    }

    /// Runs the work, which must panic, and gives the message of its panic.
    fn panics(what: &str, work: impl FnOnce()) -> String {
        match catch_unwind(AssertUnwindSafe(work)) {
            Ok(()) => panic!("{what} did not panic"),
            Err(panic) => message(panic),
        }
    }

    #[test]
    fn case_28_run_piped_reads_a_long_output_whole_and_leaves_the_command_as_it_is() {
        // The script uses only what the shell has built in. It writes 3 000 times 100 letters,
        // more than a pipe holds, then the variable and the first argument, then one line to
        // its standard error.
        let script = format!(
            "block={}; i=0; while [ \"$i\" -lt 3000 ]; do printf %s \"$block\"; i=$((i + 1)); \
             done; printf %s \"$MARK$1\"; echo e >&2; exit 3",
            "x".repeat(100)
        );
        let mut command = sh(&script);
        // The name of the script, and the argument `a` as its first argument.
        command.args(["sh", "a"]).env("MARK", "m");

        let out = run_piped(command);

        assert_eq!(out.code, Some(3), "the standard error: {:?}", out.stderr);
        assert_eq!(out.stdout.len(), 300_002);
        assert_eq!(out.stdout, format!("{}ma", "x".repeat(300_000)));
        assert_eq!(out.stderr, "e\n");
    }

    #[test]
    fn case_29_run_closed_stdout_gives_an_output_that_nobody_reads() {
        // (a) A process that writes nothing to its standard output is not touched by it.
        let out = run_closed_stdout(sh("echo e >&2; exit 4"));
        assert_eq!(out.code, Some(4), "{out:?}");
        assert_eq!(out.stdout, "", "{out:?}");
        assert_eq!(out.stderr, "e\n", "{out:?}");

        // (b) The write met no reader, and the signal of the broken pipe ended the shell
        // before its second command.
        let out = run_closed_stdout(sh("echo x; echo after >&2"));
        assert_eq!(out.code, None, "{out:?}");
        assert_eq!(out.stdout, "", "{out:?}");
        assert_eq!(out.stderr, "", "{out:?}");
    }

    #[test]
    fn case_30_both_functions_refuse_a_command_of_the_cleanup_before_a_start() {
        // A folder in which nothing is, as the only place where a program is looked for: a
        // harness that had lost the refusal would find no `pero` to start, whatever the
        // machine of the test has installed, and the case would fail on the other panic.
        let nowhere = tempfile::tempdir().unwrap();
        let cleanup = || {
            let mut command = Command::new("pero");
            command.arg("prune").env_clear().env("PATH", nowhere.path());
            command
        };

        let text = panics("run_piped", || {
            let _output = run_piped(cleanup());
        });
        assert!(text.starts_with(HARNESS_REFUSES), "{text}");

        let text = panics("run_closed_stdout", || {
            let _output = run_closed_stdout(cleanup());
        });
        assert!(text.starts_with(HARNESS_REFUSES), "{text}");
    }
}
