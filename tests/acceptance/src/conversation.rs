//! A process that a test talks to over its standard input and its standard output (task
//! 175-mcp-wire: its specification, section 5.4 and the statements CV1 to CV12).
//!
//! `Sandbox::run`, `run_piped` and `run_closed_stdout` give a process `/dev/null` as its
//! standard input and look at its output only after its end. A command that answers what it
//! reads, line by line, cannot be driven that way. A [`Conversation`] gives a command a pipe
//! as its standard input and a pipe as its standard output: a test writes the input with
//! [`Conversation::send`], reads the output line by line with [`Conversation::line`] while
//! the process runs, closes the input with [`Conversation::close_input`], and takes what the
//! process left behind with [`Conversation::end`]. [`Conversation::start_unread`] gives the
//! process a standard output that nobody reads.
//!
//! How the rule of the library, “start `pero` only through `Sandbox`”, is kept: this file
//! builds no command. A test gives it one that `Sandbox::command` built, as in
//! `Conversation::start(sb.command(&["mcp"]))`, so the program, the arguments and the cleared
//! environment of the process are those of the sandbox. The file sets the three standard
//! streams and nothing else: it adds, changes and removes no argument, no variable and not
//! the working folder of the command (CV10). It starts the command through
//! `HeldChild::spawn`, as `Sandbox::run` does, so a command of `pero prune` is refused before
//! a process is started (233, WG1): the cleanup stays with `PruneSandbox`.
//!
//! How the rules H11 and H15 are kept. [`Conversation::terminate`] is the second function of
//! the harness that passes a signal to the sender of `daemon.rs`; the first is
//! `Daemon::signal`. It hands the sender the termination signal for the one process that
//! this conversation started, built from the id that `std` gave at the start, and only while
//! the harness holds that child. The only other signal of this file is the kill that
//! `HeldChild::kill_and_collect` makes for a child that is still held when the conversation
//! is dropped. This file does not name the function of the platform that sends a signal:
//! `system_sender` of `daemon.rs` stays the only place of the harness that does. The only
//! pauses are those of `wait_for`.
//!
//! Where the child is collected, in the form of the table of H15 (020): what each function
//! calls on the child, and the state of the child when the function returns.
//!
//! | Function | Call on the child | State on return |
//! | --- | --- | --- |
//! | `start`, `start_unread` | none | held |
//! | `send`, `send_bytes`, `close_input`, `line` | none | as it was |
//! | `terminate` | the signal through the sender, if the child is held | as it was |
//! | `end` | `try_wait` in every poll, through `HeldChild::collect_if_ended` | collected |
//! | the drop | none if the child is collected; else the kill and the `wait` of `HeldChild::kill_and_collect` | collected |
//!
//! Only `end` and the drop collect the child, and `end` takes the conversation. So every call
//! of `terminate` that a test can write finds the child held, and a process id that the
//! system may have given to another process is never signalled. The threads of this file
//! hold ends of pipes and of channels, never the child.
//!
//! The two pipes are made and the child is started under one lock of this file (CV11). On
//! macOS a pipe is made and marked close-on-exec in two steps, and a child that is started
//! between them inherits its ends. The lock keeps the start of one conversation out of that
//! window of another. It does not close the window: a child that another function of the
//! harness starts in that moment can still inherit an end.
//!
//! A failure of a function of this file is a panic that names what failed.

use std::fs::File;
use std::io::{self, ErrorKind, PipeReader, PipeWriter, Read, Write};
use std::os::unix::fs::FileExt;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Mutex, PoisonError};

use pero_platform::{Pid, Signal, SignalTarget};

use crate::child::HeldChild;
use crate::daemon::{Sender, system_sender};
use crate::sandbox::Output;
use crate::wait::wait_for;

/// The one lock of CV11: it is held from the making of the pipes of a conversation to the
/// start of its child. A panic under it, such as the refusal of a command of the cleanup,
/// does not close it for later starts: a poisoned lock is taken as it is.
static STARTING: Mutex<()> = Mutex::new(());

/// A new pipe: its reading end and its writing end.
fn pipe(stream: &str) -> (PipeReader, PipeWriter) {
    match io::pipe() {
        Ok(ends) => ends,
        Err(error) => panic!("cannot make a pipe for a standard {stream}: {error}"),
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

    /// Everything that was written to the file so far. The two handles share one position,
    /// at which the process writes next; the file is read by offsets, so that position does
    /// not move and the text can be taken while the process runs.
    fn text(&self) -> String {
        let mut bytes = Vec::new();
        let mut chunk = [0_u8; 8192];
        loop {
            match self.file.read_at(&mut chunk, bytes.len() as u64) {
                Ok(0) => break,
                Ok(count) => bytes.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => panic!("cannot read the file of a standard error: {error}"),
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// The writing end of the standard input of the process, which a thread of the harness
/// holds (CV3).
struct Input {
    /// The bytes of one call of `send_bytes`, for the thread.
    jobs: mpsc::Sender<Vec<u8>>,
    /// The result of the write of each, from the thread. The thread lets go of its end after
    /// it has closed the writing end of the pipe.
    written: Receiver<io::Result<()>>,
}

impl Input {
    /// Starts the thread that writes to the writing end.
    fn writing(mut input: PipeWriter) -> Input {
        let (jobs, taken) = mpsc::channel::<Vec<u8>>();
        let (report, written) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("conversation-input".to_owned())
            .spawn(move || {
                // Ends when the conversation lets go of `jobs`: with `close_input`, or when
                // it is dropped.
                for bytes in taken {
                    // A pipe keeps nothing back, so there is nothing to flush.
                    let result = input.write_all(&bytes);
                    if report.send(result).is_err() {
                        break;
                    }
                }
                // The end of the input of the process, and only then the word of it.
                drop(input);
                drop(report);
            });
        if let Err(error) = spawned {
            panic!("cannot start the thread that writes a standard input: {error}");
        }
        Input { jobs, written }
    }
}

/// What the harness has of the standard output of the process (CV2, CV5).
struct Heard {
    /// What the reading thread hands over, in its order; `None` when nobody reads the
    /// output (CV8).
    chunks: Option<Receiver<io::Result<Vec<u8>>>>,
    /// Every byte that was read, from the first on.
    bytes: Vec<u8>,
    /// Where the next line starts.
    next: usize,
    /// Up to where the line feed of the next line was looked for.
    searched: usize,
    /// Whether the output has ended.
    ended: bool,
}

impl Heard {
    /// Starts the thread that reads the reading end to its end.
    fn reading(mut output: PipeReader) -> Heard {
        let (report, chunks) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("conversation-output".to_owned())
            .spawn(move || {
                let mut chunk = vec![0_u8; 65_536];
                loop {
                    match output.read(&mut chunk) {
                        // The end: the thread lets go of its end of the channel.
                        Ok(0) => return,
                        Ok(count) => {
                            if report.send(Ok(chunk[..count].to_vec())).is_err() {
                                return;
                            }
                        }
                        Err(error) if error.kind() == ErrorKind::Interrupted => {}
                        Err(error) => {
                            let _ = report.send(Err(error));
                            return;
                        }
                    }
                }
            });
        if let Err(error) = spawned {
            panic!("cannot start the thread that reads a standard output: {error}");
        }
        Heard {
            chunks: Some(chunks),
            bytes: Vec::new(),
            next: 0,
            searched: 0,
            ended: false,
        }
    }

    /// An output that nobody reads: it has no byte and has ended.
    fn unread() -> Heard {
        Heard {
            chunks: None,
            bytes: Vec::new(),
            next: 0,
            searched: 0,
            ended: true,
        }
    }

    /// Takes in what the reading thread has handed over so far. Never waits.
    fn take_in(&mut self, what: &str) {
        let Some(chunks) = &self.chunks else {
            return;
        };
        while !self.ended {
            match chunks.try_recv() {
                Ok(Ok(chunk)) => self.bytes.extend_from_slice(&chunk),
                Ok(Err(error)) => panic!("cannot read the standard output of {what}: {error}"),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => self.ended = true,
            }
        }
    }

    /// The next whole line of what was taken in, without its line feed.
    fn next_line(&mut self) -> Option<String> {
        let found = self.bytes[self.searched..]
            .iter()
            .position(|byte| *byte == b'\n');
        match found {
            Some(offset) => {
                let end = self.searched + offset;
                let line = String::from_utf8_lossy(&self.bytes[self.next..end]).into_owned();
                self.next = end + 1;
                self.searched = end + 1;
                Some(line)
            }
            None => {
                self.searched = self.bytes.len();
                None
            }
        }
    }

    /// The bytes behind the last line that was returned.
    fn rest(&self) -> String {
        String::from_utf8_lossy(&self.bytes[self.next..]).into_owned()
    }
}

/// A process whose standard input a test writes and whose standard output it reads line by
/// line while the process runs.
pub struct Conversation {
    child: HeldChild,
    /// The command as `Debug` shows it, for the text of a wait and of a failure.
    what: String,
    /// `None` once `close_input` was called.
    input: Option<Input>,
    heard: Heard,
    errors: Errors,
    sender: Sender,
}

impl Conversation {
    /// Starts the command with a pipe as its standard input and a pipe as its standard
    /// output, which the harness reads while the process runs.
    ///
    /// The standard error is a temporary file of the harness. A command of `pero prune` is
    /// refused before a process is started.
    pub fn start(command: Command) -> Conversation {
        Conversation::start_with_sender(command, system_sender())
    }

    /// As `start`, with a standard output that nobody reads: the writing end of a pipe
    /// whose reading end was closed before the start.
    ///
    /// Nothing is read: `Output::stdout` of `end` is empty, and `line` panics.
    pub fn start_unread(command: Command) -> Conversation {
        Conversation::begin(command, system_sender(), false)
    }

    /// `start` with this sender in the place of the sender of the harness. Only `start` and
    /// the unit tests of this file call it.
    pub(crate) fn start_with_sender(command: Command, sender: Sender) -> Conversation {
        Conversation::begin(command, sender, true)
    }

    /// Makes the pipes and starts the command, under the lock of CV11.
    fn begin(mut command: Command, sender: Sender, read: bool) -> Conversation {
        let what = format!("{command:?}");
        let starting = STARTING.lock().unwrap_or_else(PoisonError::into_inner);

        let (for_process, input) = pipe("input");
        let (output, from_process) = pipe("output");
        let errors = Errors::new();
        command
            .stdin(for_process)
            .stdout(from_process)
            .stderr(errors.for_process());

        // The reader runs from before the start, so a process that writes more than a pipe
        // holds is never kept waiting (CV2). An output that nobody reads has lost its reading
        // end before the start: whatever the process does first, its first write to the
        // standard output meets no reader (CV8).
        let heard = if read {
            Heard::reading(output)
        } else {
            drop(output);
            Heard::unread()
        };
        let input = Input::writing(input);

        let child = HeldChild::spawn(&mut command);
        // The command holds the reading end of the input and the writing end of the output.
        // It is dropped behind the start, so that the process alone holds them (CV1):
        // otherwise the output never ends for its reader, and an output that nobody reads
        // is none that nobody holds but the process.
        drop(command);
        drop(starting);

        Conversation {
            child,
            what,
            input: Some(input),
            heard,
            errors,
            sender,
        }
    }

    /// Writes the text and one line feed to the standard input of the process.
    pub fn send(&mut self, line: &str) {
        let mut bytes = Vec::with_capacity(line.len() + 1);
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        self.send_bytes(&bytes);
    }

    /// Writes the bytes to the standard input of the process as they are.
    ///
    /// The write is made by a thread of the harness, and the call waits for it with the
    /// watchdog: it returns when the bytes are written, not when the process has read them.
    /// A write that fails is a panic, and so is a call behind `close_input`.
    pub fn send_bytes(&mut self, bytes: &[u8]) {
        let Some(input) = &self.input else {
            panic!(
                "the standard input of {} is closed: nothing can be sent to it",
                self.what
            );
        };
        if input.jobs.send(bytes.to_vec()).is_err() {
            panic!(
                "the thread that writes the standard input of {} has ended",
                self.what
            );
        }
        let what = format!(
            "{} bytes to be written to the standard input of {}",
            bytes.len(),
            self.what
        );
        let written = wait_for(&what, || match input.written.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err(io::Error::other("the thread that writes has ended")))
            }
        });
        if let Err(error) = written {
            panic!(
                "cannot write to the standard input of {}: {error}",
                self.what
            );
        }
    }

    /// Closes the standard input of the process. A second call does nothing.
    ///
    /// The process meets the end of its input behind everything that was sent. The writing
    /// end is closed when the call returns.
    pub fn close_input(&mut self) {
        let Some(Input { jobs, written }) = self.input.take() else {
            return;
        };
        // The thread that writes ends with this and closes the writing end.
        drop(jobs);
        let what = format!("the standard input of {} to be closed", self.what);
        wait_for(&what, || {
            matches!(written.try_recv(), Err(TryRecvError::Disconnected)).then_some(())
        });
    }

    /// The next line of the standard output of the process, without its line feed.
    ///
    /// The bytes up to the next line feed, read as UTF-8 with replacement. The lines come in
    /// their order, each once. Panics with the bytes behind the last line and the standard
    /// error so far when the output ends before a further whole line.
    pub fn line(&mut self) -> String {
        if self.heard.chunks.is_none() {
            panic!(
                "nobody reads the standard output of {}: it has no line",
                self.what
            );
        }
        let what = format!("a further line of the standard output of {}", self.what);
        let line = wait_for(&what, || {
            self.heard.take_in(&self.what);
            match self.heard.next_line() {
                Some(line) => Some(Some(line)),
                None if self.heard.ended => Some(None),
                None => None,
            }
        });
        match line {
            Some(line) => line,
            None => panic!(
                "the standard output of {} has ended before a further whole line; behind the last line it has {:?}; the standard error so far:\n{}",
                self.what,
                self.heard.rest(),
                self.errors.text()
            ),
        }
    }

    /// Hands the termination signal for the process to the sender of the harness, while
    /// the harness holds the process.
    ///
    /// It does nothing when the child is collected, and it does not wait. The target is
    /// built from the id that `std` gave when the child was started, and from nothing else;
    /// between the look at the state and the sender no call is made that could collect the
    /// child.
    pub fn terminate(&mut self) {
        if !self.child.is_held() {
            return;
        }
        if let Ok(pid) = Pid::new(self.child.pid()) {
            (self.sender)(SignalTarget::Process(pid), Signal::Terminate);
        }
    }

    /// Waits for the end of the process and of its standard output, and returns what it
    /// left behind.
    ///
    /// `Output::stdout` is every byte that was read from the first on, the lines that `line`
    /// has returned among them; `Output::code` is `None` for a process that a signal ended.
    /// The call closes no input and sends no signal: a process that still waits for its
    /// input ends the test by the watchdog.
    pub fn end(mut self) -> Output {
        let what = format!("{} to end", self.what);
        // Each poll is one `try_wait`. When the watchdog ends this wait, its panic drops the
        // conversation, which ends the child and collects it (CV9).
        let code = wait_for(&what, || self.child.collect_if_ended());

        // The child is collected: the end of the output is there unless a process that the
        // child started still holds the writing end.
        let what = format!("the standard output of {} to end", self.what);
        wait_for(&what, || {
            self.heard.take_in(&self.what);
            self.heard.ended.then_some(())
        });
        Output {
            code,
            stdout: String::from_utf8_lossy(&self.heard.bytes).into_owned(),
            stderr: self.errors.text(),
        }
    }
}

/// Ends a child that is still held and collects it; does nothing for one that is collected.
/// Never panics and waits for no thread: the threads of the conversation end by themselves
/// when its ends of their channels go and the process has let go of the pipes.
impl Drop for Conversation {
    fn drop(&mut self) {
        self.child.kill_and_collect();
    }
}

#[cfg(test)]
mod tests {
    //! Test cases 19 to 27 of task 175-mcp-wire. They start `/bin/sh` and `/bin/cat` and
    //! never `pero`: the one command of this file that is built on the name `pero` is the
    //! command of case 24, which `HeldChild::spawn` refuses before anything is started.

    use std::any::Any;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::process::Command;
    use std::sync::{Arc, Mutex};

    use pero_platform::{Pid, Signal, SignalTarget, process_start};

    use super::Conversation;
    use crate::daemon::Sender;

    /// How the refusal of the harness begins (233, WG1). Written out here, so that a changed
    /// text in `child.rs` is noticed.
    const HARNESS_REFUSES: &str = "the harness starts pero prune only through PruneSandbox: ";

    /// `cat` of the test cases: it writes what it reads, and ends with the end of its input.
    fn cat() -> Command {
        Command::new("/bin/cat")
    }

    /// `sh(script)` of the test cases: `/bin/sh -c <script>`, not started. Every script uses
    /// only what the shell has built in.
    fn sh(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }

    /// What the recording sender was given.
    type Record = Arc<Mutex<Vec<(SignalTarget, Signal)>>>;

    /// “The recording sender”: it pushes the pair it is given to the record and sends
    /// nothing.
    fn recording_sender(record: &Record) -> Sender {
        let record = Arc::clone(record);
        Box::new(move |target, signal| record.lock().unwrap().push((target, signal)))
    }

    fn recorded(record: &Record) -> Vec<(SignalTarget, Signal)> {
        record.lock().unwrap().clone()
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
    fn case_19_lines_pass_both_ways_while_the_process_runs_and_the_end_has_every_byte() {
        // `L`: more than a pipe holds, in one line.
        let long = "L".repeat(300_000);
        let mut c = Conversation::start(cat());

        c.send("one");
        assert_eq!(c.line(), "one");
        // A line is returned when it is whole, and not before.
        c.send_bytes(b"two\nthr");
        assert_eq!(c.line(), "two");
        c.send_bytes(b"ee\n");
        assert_eq!(c.line(), "three");
        c.send(&long);
        let line = c.line();
        assert!(
            line == long,
            "the long line came back with {} bytes",
            line.len()
        );
        c.send_bytes(b"tail");
        c.close_input();
        c.close_input();
        let out = c.end();

        assert_eq!(out.code, Some(0), "the standard error: {:?}", out.stderr);
        // Everything from the first byte on, the lines that were returned among them.
        let whole = format!("one\ntwo\nthree\n{long}\ntail");
        assert!(
            out.stdout == whole,
            "the standard output has {} bytes and not {}; it starts with {:?} and ends with {:?}",
            out.stdout.len(),
            whole.len(),
            out.stdout.chars().take(20).collect::<String>(),
            out.stdout
                .chars()
                .skip(out.stdout.chars().count().saturating_sub(20))
                .collect::<String>()
        );
        assert_eq!(out.stderr, "");
    }

    #[test]
    fn case_20_the_command_is_started_as_the_test_gave_it_and_the_end_has_its_code_and_streams() {
        let mut command = sh("read line; printf %s \"$MARK$1$line\"; echo e >&2; exit 3");
        // The name of the script, and the argument `a` as its first argument.
        command.args(["sh", "a"]).env("MARK", "m");
        let mut c = Conversation::start(command);

        c.send("z");
        let out = c.end();

        assert_eq!(out.code, Some(3), "{out:?}");
        assert_eq!(out.stdout, "maz", "{out:?}");
        assert_eq!(out.stderr, "e\n", "{out:?}");
    }

    #[test]
    fn case_21_start_unread_gives_an_output_that_nobody_reads() {
        // (a) The write met no reader, and the signal of the broken pipe ended the shell
        // before its next command.
        let mut c = Conversation::start_unread(sh("read line; echo x; echo after >&2"));
        c.send("go");
        let out = c.end();
        assert_eq!(out.code, None, "{out:?}");
        assert_eq!(out.stdout, "", "{out:?}");
        assert_eq!(out.stderr, "", "{out:?}");

        // (b) A process that writes nothing to its standard output is not touched by it.
        let mut c = Conversation::start_unread(sh("read line; echo \"$line\" >&2; exit 4"));
        c.send("go");
        let out = c.end();
        assert_eq!(out.code, Some(4), "{out:?}");
        assert_eq!(out.stderr, "go\n", "{out:?}");
        assert_eq!(out.stdout, "", "{out:?}");

        // (c) Nothing is read, so there is no line. The drop ends the process, which waits
        // for its input.
        let mut c = Conversation::start_unread(cat());
        let _text = panics("line", || {
            let _line = c.line();
        });
    }

    #[test]
    fn case_22_terminate_hands_the_sender_the_process_and_the_termination_signal_once() {
        let rec = Record::default();
        let mut c = Conversation::start_with_sender(cat(), recording_sender(&rec));
        let pid = Pid::new(c.child.pid()).unwrap();

        c.send("a");
        assert_eq!(c.line(), "a");
        c.terminate();

        let handed = [(SignalTarget::Process(pid), Signal::Terminate)];
        assert_eq!(recorded(&rec), handed);

        // The sender of this test only records: nothing was sent, so the process answers.
        c.send("b");
        assert_eq!(c.line(), "b");
        c.close_input();
        let out = c.end();

        assert_eq!(out.code, Some(0), "{out:?}");
        // Neither `end` nor the drop behind it has handed the sender anything.
        assert_eq!(recorded(&rec), handed);
    }

    #[test]
    fn case_23_terminate_ends_a_process_that_waits_for_its_input() {
        let mut c = Conversation::start(cat());

        c.send("a");
        assert_eq!(c.line(), "a");
        c.terminate();
        // The input is left open: it is the signal that ends the process.
        let out = c.end();

        assert_eq!(out.code, None, "{out:?}");
        assert_eq!(out.stdout, "a\n", "{out:?}");
    }

    #[test]
    fn case_24_a_command_of_the_cleanup_is_refused_before_a_start_and_holds_up_no_later_start() {
        // A folder in which nothing is, as the only place where a program is looked for: a
        // harness that had lost the refusal would find no `pero` to start, whatever the
        // machine of the test has installed, and the case would fail on the other panic.
        let nowhere = tempfile::tempdir().unwrap();
        let cleanup = || {
            let mut command = Command::new("pero");
            command.arg("prune").env_clear().env("PATH", nowhere.path());
            command
        };

        let text = panics("start", || {
            let _conversation = Conversation::start(cleanup());
        });
        assert!(text.starts_with(HARNESS_REFUSES), "{text}");

        let text = panics("start_unread", || {
            let _conversation = Conversation::start_unread(cleanup());
        });
        assert!(text.starts_with(HARNESS_REFUSES), "{text}");

        // The two panics came under the lock of the starts, and it is open for this one.
        let mut c = Conversation::start(cat());
        c.send("a");
        assert_eq!(c.line(), "a");
        c.close_input();
        let out = c.end();
        assert_eq!(out.code, Some(0), "{out:?}");
    }

    #[test]
    fn case_25_line_panics_with_the_rest_when_the_output_ends_before_a_whole_line() {
        // The script writes `a`, a line feed and `b`.
        let mut c = Conversation::start(sh("printf 'a\\nb'"));

        assert_eq!(c.line(), "a");
        let text = panics("the second line", || {
            let _line = c.line();
        });

        // The bytes behind the last line, as `Debug` shows a text.
        assert!(text.contains("\"b\""), "{text}");
    }

    #[test]
    fn case_26_the_drop_ends_a_held_child_and_hands_the_sender_nothing() {
        let rec = Record::default();
        let mut c = Conversation::start_with_sender(cat(), recording_sender(&rec));
        c.send("a");
        assert_eq!(c.line(), "a");
        let pid = Pid::new(c.child.pid()).unwrap();
        let start = process_start(pid).unwrap().unwrap();

        drop(c);

        assert!(recorded(&rec).is_empty(), "{:?}", recorded(&rec));
        // The process is gone, and the drop has waited for it.
        assert!(
            !matches!(process_start(pid), Ok(Some(now)) if now == start),
            "the process {pid} is still running"
        );
    }

    #[test]
    fn case_27_a_send_behind_close_input_is_a_panic() {
        let mut c = Conversation::start(cat());

        c.close_input();
        let _text = panics("send", || c.send("x"));
        let out = c.end();

        assert_eq!(out.code, Some(0), "{out:?}");
        assert_eq!(out.stdout, "", "{out:?}");
    }
}
