//! “A writer on a pipe” of the test cases 8 and 15: how a test sees a read that opens a named
//! pipe, although the answer of such a read is the same as that of a right one (specification,
//! T5).
//!
//! The case has two named pipes of the same age in one folder: the *tested* pipe, which the
//! read under test is given, and the *witness*, which it is never given.
//!
//! 1. For each pipe a thread, never joined, waits in the open of the pipe for writing, which
//!    returns as soon as anything opens the pipe for reading.
//! 2. One thread makes the calls of the case, and an answer that is not the expected one
//!    fails the case.
//! 3. A writer of the tested pipe that came through says that something opened the pipe. The
//!    witness tells a read that opens from another program that opens every new entry of the
//!    folder: when its writer comes through as well, the case cannot tell and says that it did
//!    not run; when it never does, the case has failed.
//! 4. The control: the test opens both pipes itself, without waiting, until both writers have
//!    come through. That shows that both were waiting and that an open lets a writer through,
//!    and it ends the two threads.
//!
//! A read that opens the pipe is caught by number and not for certain: its writer must have
//! been waiting during one of the calls and must have set its flag before step 3. A correct
//! read cannot fail the case.
//!
//! One thing is written beyond the convention: a writer whose open fails keeps the error, and
//! the case then fails as one that could not run. A flag `through` that an error had set
//! would stand for an open by a reader.
//!
//! These two cases are the only ones in which a test opens a named pipe itself (T2). Nothing
//! here sleeps or reads the time.

use std::fs::OpenOptions;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use pero_acceptance::wait_for;
use pero_platform::{EntryKind, LastLink, OpenError, open_regular};

use super::{say, threaded};

/// The calls on the tested pipe, and then the calls on a regular file.
pub const CALLS: u32 = 2_000;

/// Where the writer of a pipe is.
#[derive(Clone)]
enum State {
    /// The thread has not run yet.
    New,
    /// The flag `started`: the thread is about to wait in the open, or waits there.
    Started,
    /// The flag `through`: the open returned with a handle, so something opened the pipe for
    /// reading.
    Through,
    /// The open failed.
    Failed(String),
}

/// The thread that waits in the open of one pipe for writing.
struct Writer {
    pipe: String,
    state: Arc<Mutex<State>>,
}

impl Writer {
    /// Starts the thread. It is never joined: when nothing ever opens the pipe, it waits
    /// until the test process ends.
    fn start(pipe: &str) -> Writer {
        let state = Arc::new(Mutex::new(State::New));
        let (path, shared) = (pipe.to_owned(), Arc::clone(&state));
        std::thread::spawn(move || {
            let set = |state: State| {
                *shared.lock().unwrap_or_else(PoisonError::into_inner) = state;
            };
            set(State::Started);
            // Waits until something opens the pipe for reading.
            match OpenOptions::new().write(true).open(&path) {
                Ok(handle) => {
                    set(State::Through);
                    drop(handle);
                }
                Err(error) => set(State::Failed(error.to_string())),
            }
        });
        Writer {
            pipe: pipe.to_owned(),
            state,
        }
    }

    /// The state of the writer; a writer whose open failed fails the case.
    fn state(&self, case: u32) -> State {
        let state = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let State::Failed(error) = &state {
            panic!(
                "case {case} could not run: the open of the named pipe {:?} for writing failed: \
                 {error}",
                self.pipe
            );
        }
        state
    }

    /// The flag `started`.
    fn started(&self, case: u32) -> bool {
        !matches!(self.state(case), State::New)
    }

    /// The flag `through`.
    fn through(&self, case: u32) -> bool {
        matches!(self.state(case), State::Through)
    }
}

/// Makes the same call `CALLS` times and returns the first answer that is not the expected
/// one as a text, with the number of the call. `call` returns the answer as a text when it is
/// not the expected one.
pub fn every_call(what: &str, mut call: impl FnMut() -> Result<(), String>) -> Result<(), String> {
    for number in 1..=CALLS {
        if let Err(answer) = call() {
            return Err(format!(
                "call {number} of {CALLS} on {what} gave an answer that is not the expected one: \
                 {answer}"
            ));
        }
    }
    Ok(())
}

/// “A writer on a pipe” of the test cases. `calls` makes the calls of the case on the tested
/// pipe and then on a regular file, on a thread of its own, and returns the first answer that
/// is not the expected one, or that all were as expected.
pub fn a_writer_on_a_pipe(
    case: u32,
    tested: &str,
    witness: &str,
    calls: impl FnOnce() -> Result<(), String> + Send + 'static,
) {
    // 1. A writer for each pipe. The test goes on when both `started` flags are set.
    let tested_writer = Writer::start(tested);
    let witness_writer = Writer::start(witness);
    while !(tested_writer.started(case) && witness_writer.started(case)) {
        std::thread::yield_now();
    }

    // 2. The calls of the case, on a thread that is never joined.
    let answers = threaded(
        &format!(
            "case {case}: the calls on the named pipe and on the regular file to return; a call \
             that waits in the open of the pipe never does"
        ),
        calls,
    );
    if let Err(answer) = answers {
        panic!("case {case}: {answer}");
    }

    // 3. Did something open the tested pipe?
    if tested_writer.through(case) {
        wait_for(
            "the writer of the witness pipe to come through; if it never does, the read under \
             test opened the named pipe, and nothing else did",
            || witness_writer.through(case).then_some(()),
        );
        say(&format!(
            "config_open: case {case} did not run: another program opened the witness pipe, so \
             an open of the tested pipe proves nothing"
        ));
        return;
    }

    // 4. The control: one open of each pipe in every poll, until both writers are through.
    wait_for(
        &format!(
            "case {case}, the control: both writers to come through while the test itself opens \
             the two named pipes; if they never do, the case could not run: no writer was \
             waiting, or an open does not let a writer through"
        ),
        || {
            for pipe in [tested, witness] {
                match open_regular(Path::new(pipe), LastLink::Follow) {
                    Err(OpenError::NotRegular {
                        kind: EntryKind::NamedPipe,
                        ..
                    }) => {}
                    other => panic!(
                        "case {case}, the control: pero_platform::open_regular of the named pipe \
                         {pipe:?} must be NotRegular with NamedPipe, got {other:?}"
                    ),
                }
            }
            (tested_writer.through(case) && witness_writer.through(case)).then_some(())
        },
    );
}
