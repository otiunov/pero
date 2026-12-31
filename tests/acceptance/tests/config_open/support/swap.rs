//! “The swap” of the test cases 20 to 23 and 30 to 38: a name that one thread gives to two
//! entries in turn, by renames, while another thread makes the call of the case again and
//! again.
//!
//! A case is rounds of one kind, one after the other: 20 on Linux and 2 on macOS, as
//! `pero_platform::Platform::current()` says. Each round has a temporary folder, entries,
//! threads and a wait of its own, and the first round that fails fails the case.
//!
//! - *The swap cases take turns.* [`rounds`] takes the one lock of the target before the first
//!   round of a case and holds it until its last round has ended, so at most one swap case
//!   runs at a time, with its reader and its swapper, also while the test runner starts the
//!   cases side by side: the fault of Linux that four of the cases look for shows only when
//!   the two threads have a processor each (specification, T4 and T6). A lock that a failed
//!   case left poisoned is taken all the same.
//! - *The name* is the entry that is replaced. At the start of a round it is the first entry
//!   of the case, which the case has brought there itself, by `link` or by `hard`.
//! - *A move* puts the other entry under the name: the swapper makes it under the spare name
//!   `<name>.next` and renames that over the name, so the name is at every moment one of the
//!   two. The moves take the second entry and the first in turn. A move of the cases 32 and
//!   37 has a rename in front and one behind ([`Side::with`]). After a move the swapper adds 1
//!   to the moves.
//! - *A paced swapper* reads, after a move, the count of calls that have returned, and makes
//!   the next move only when two calls more have returned; it waits with
//!   `std::thread::yield_now`. So no call of the reader sees more than one move.
//! - *The reader* makes the call of the case again and again and decides for every answer at
//!   once whether it is the first or the second allowed answer. It ends at the first of: an
//!   answer that is not allowed, which it keeps as a text with the number of the call; the
//!   swapper has ended; or the floor of calls, the floor of moves and each of the two answers
//!   seen at least once. It is never joined: a call that waited in the open of a named pipe
//!   would hold it for ever, and it ends with the test process.
//! - The test waits for the reader with `wait_for`, then sets the stop flag and joins the
//!   swapper. A guard does both also when the test fails, and only then is the temporary
//!   folder removed. The swapper looks at the flag while it waits for the reader, so the join
//!   cannot hold a test.
//!
//! What a case writes, always directly to `std::io::stderr()`, which the test runner does not
//! hold back for a passing test:
//!
//! - one line when it ends, by passing or by a round that fails, with one write:
//!   `config_open: case N: P of R rounds passed; the numbers of the reader: C calls returned,
//!   M moves, K times <first answer>, K times <second answer>`, with the sums over the rounds
//!   that passed;
//! - when a round fails, the numbers of the reader at that moment, and, when one of the two
//!   answers never came, that the swap was not seen;
//! - on Linux, once in a run of the target and before the first round of the swap case that
//!   runs first: `config_open: the system: kernel …; processors …; the folder of a round …;
//!   its mount …`. It is the line that tells whether a run was on ext4, and with how many
//!   processors. What cannot be read is written as its error, and no verdict depends on it.
//!
//! **A failure that names an answer is never flaky and is never run again** (T4). Only the
//! watchdog ending a round without an answer may be a machine too slow for the floors, and
//! the numbers that the round then writes say so.
//!
//! Nothing here sleeps or reads the time, and nothing asserts how long a round takes.

use std::fs;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use pero_acceptance::wait_for;
use pero_platform::Platform;

use super::Folder;

/// The rounds of a case on Linux: the fault that the rounds look for is one of Linux.
pub const ROUNDS_ON_LINUX: u64 = 20;

/// The rounds of a case on macOS.
pub const ROUNDS_ON_MACOS: u64 = 2;

/// The text of Linux with the release of the kernel.
const KERNEL_RELEASE: &str = "/proc/sys/kernel/osrelease";

/// The text of Linux with the mounts that this process sees (proc(5), `mountinfo`).
const MOUNTS: &str = "/proc/self/mountinfo";

/// The one lock of the target: the swap case that holds it is the one that runs.
static TURN: Mutex<()> = Mutex::new(());

/// Whether this run of the target has written the line of the system.
static SYSTEM_WRITTEN: AtomicBool = AtomicBool::new(false);

/// How an entry comes under the name.
pub enum Entry {
    /// A new symbolic link with this text.
    Link(String),
    /// A new hard link of this entry, so that the name is the entry itself.
    Hard(String),
}

impl Entry {
    /// Makes the entry at `path`.
    fn put(&self, path: &str) -> Result<(), String> {
        match self {
            Entry::Link(text) => std::os::unix::fs::symlink(text, path).map_err(|error| {
                format!("cannot make the symbolic link {path:?} with the text {text:?}: {error}")
            }),
            Entry::Hard(entry) => fs::hard_link(entry, path).map_err(|error| {
                format!("cannot make the hard link {path:?} of {entry:?}: {error}")
            }),
        }
    }
}

/// One of the two entries of a case, with what a move to it does beside the rename of the
/// name.
pub struct Side {
    entry: Entry,
    /// A rename in front of the move: from, to.
    before: Option<(String, String)>,
    /// A rename behind the move: from, to.
    after: Option<(String, String)>,
}

impl Side {
    /// An entry whose move is the one rename of the name.
    pub fn of(entry: Entry) -> Side {
        Side {
            entry,
            before: None,
            after: None,
        }
    }

    /// An entry whose move has three steps, as the cases 32 and 37 have it: `before` is
    /// renamed, from its first path to its second; the name is given the entry; `after` is
    /// renamed.
    pub fn with(entry: Entry, before: (String, String), after: (String, String)) -> Side {
        Side {
            entry,
            before: Some(before),
            after: Some(after),
        }
    }
}

/// What the reader decides for one answer.
pub enum Verdict {
    /// The first allowed answer of the case.
    First,
    /// The second allowed answer of the case.
    Second,
    /// Anything else, as a text written with `{:?}`.
    NotAllowed(String),
}

/// The call of the reader: it makes the call of the case once, with the one provider or the
/// one kept `WorkflowFile` of the round, and decides for its answer.
pub type Call = Box<dyn FnMut() -> Verdict + Send>;

/// What a case asks of a round.
pub struct Plan {
    /// The temporary folder of the round, in which the case has made its entries.
    pub folder: Folder,
    /// The entry that is replaced. The case has brought the first entry there.
    pub name: String,
    pub first: Side,
    pub second: Side,
    /// Whether the swapper waits for two calls of the reader after every move.
    pub paced: bool,
    /// The floor of calls.
    pub calls_floor: u64,
    /// The floor of moves.
    pub moves_floor: u64,
    pub call: Call,
}

/// The numbers of a round, which the test and the swapper can read at any time.
struct Numbers {
    /// The calls of the reader that have returned.
    calls: AtomicU64,
    /// The moves of the swapper.
    moves: AtomicU64,
    /// How often each of the two allowed answers came.
    answers: [AtomicU64; 2],
    /// Tells the swapper to stop.
    stop: AtomicBool,
    /// Set when the swapper thread ends, in whatever way.
    swapper_ended: AtomicBool,
}

impl Numbers {
    fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }

    fn moves(&self) -> u64 {
        self.moves.load(Ordering::SeqCst)
    }

    fn count(&self, index: usize) -> u64 {
        self.answers[index].load(Ordering::SeqCst)
    }

    fn seen_both(&self) -> bool {
        self.count(0) > 0 && self.count(1) > 0
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

/// Sets `swapper_ended` when the swapper thread ends, also when it panics.
struct SwapperEnd(Arc<Numbers>);

impl Drop for SwapperEnd {
    fn drop(&mut self) {
        self.0.swapper_ended.store(true, Ordering::SeqCst);
    }
}

/// How the reader ended.
enum Outcome {
    /// An answer that the case does not allow, with the number of the call.
    NotAllowed { call: u64, answer: String },
    /// The swapper had ended.
    SwapperEnded,
    /// The floors of calls and of moves were reached and both answers were seen.
    Floors,
}

/// The numbers of one round that passed.
struct Counts {
    calls: u64,
    moves: u64,
    times: [u64; 2],
}

/// The rounds of a case on the system that runs the tests.
pub fn rounds_of_a_case() -> u64 {
    match Platform::current() {
        Platform::Linux => ROUNDS_ON_LINUX,
        Platform::Macos => ROUNDS_ON_MACOS,
    }
}

/// The sums over the rounds of a case that have passed so far. Dropping it writes the one
/// line of the case: when the case has passed, and also while a round fails.
struct Passed {
    case: u32,
    answers: [&'static str; 2],
    of: u64,
    rounds: u64,
    calls: u64,
    moves: u64,
    times: [u64; 2],
}

impl Drop for Passed {
    fn drop(&mut self) {
        let line = format!(
            "config_open: case {}: {} of {} rounds passed; the numbers of the reader: {} calls \
             returned, {} moves, {} times {}, {} times {}\n",
            self.case,
            self.rounds,
            self.of,
            self.calls,
            self.moves,
            self.times[0],
            self.answers[0],
            self.times[1],
            self.answers[1]
        );
        // One write, so that no other output lands inside the line. No panic here: the value
        // may be dropped while a failed test unwinds.
        let _ = io::stderr().write_all(line.as_bytes());
    }
}

/// A swap case: its rounds, one after the other, under the lock of the target. `answers` are
/// the two allowed answers of the case, as texts. `one_round` is given the number of the
/// round, from 1, makes the temporary folder and the entries of the round and returns what
/// the round is to do.
pub fn rounds(case: u32, answers: [&'static str; 2], mut one_round: impl FnMut(u64) -> Plan) {
    // Taken before the first round and held until the last one has ended. A case that failed
    // while it held the lock has poisoned it, and the next case takes it all the same.
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut passed = Passed {
        case,
        answers,
        of: rounds_of_a_case(),
        rounds: 0,
        calls: 0,
        moves: 0,
        times: [0, 0],
    };
    for number in 1..=passed.of {
        let counts = round(case, answers, one_round(number));
        passed.rounds += 1;
        passed.calls += counts.calls;
        passed.moves += counts.moves;
        passed.times[0] += counts.times[0];
        passed.times[1] += counts.times[1];
    }
}

/// On Linux, and once in a run of the target, writes [`system_line`] for the folder of a
/// round directly to `std::io::stderr()`.
fn write_the_system(folder: &Folder) {
    if Platform::current() != Platform::Linux || SYSTEM_WRITTEN.swap(true, Ordering::SeqCst) {
        return;
    }
    let line = system_line(
        fs::read_to_string(KERNEL_RELEASE),
        std::thread::available_parallelism().map(|processors| processors.get()),
        folder.c(),
        fs::read_to_string(MOUNTS),
    );
    let _ = io::stderr().write_all(line.as_bytes());
}

/// The line of the system, from what was read: the release of the kernel, the processors,
/// the folder of a round without its links, and the text of `mountinfo`. A part that could
/// not be read is written as `not read:` and its error.
fn system_line(
    release: io::Result<String>,
    processors: io::Result<usize>,
    folder: &str,
    mounts: io::Result<String>,
) -> String {
    let not_read = |error: io::Error| format!("not read: {error}");
    format!(
        "config_open: the system: kernel {}; processors {}; the folder of a round {folder}; its \
         mount {}\n",
        release.map_or_else(not_read, |release| release.trim().to_owned()),
        processors.map_or_else(not_read, |processors| processors.to_string()),
        mounts.map_or_else(not_read, |mounts| mount_of(&mounts, folder)),
    )
}

/// The mount that holds `folder`, from the text of `mountinfo`: of the lines whose mount
/// point is the folder or a folder above it, the one with the longest mount point, and of
/// several such the last, which lies over the others; with its file system type and its
/// source. A mount point with a space or a backslash in its name, which the text writes as a
/// number, is not matched.
fn mount_of(mounts: &str, folder: &str) -> String {
    let mut found: Option<(usize, String)> = None;
    for line in mounts.lines() {
        // A line: two ids, the device, the root, the mount point, the options, optional
        // fields up to a `-`, the type, the source, the options of the file system.
        let mut fields = line.split(' ');
        let (Some(point), Some(options)) = (fields.nth(4), fields.next()) else {
            continue;
        };
        let mut rest = fields.skip_while(|field| *field != "-").skip(1);
        let (Some(kind), Some(source)) = (rest.next(), rest.next()) else {
            continue;
        };
        let below = point == "/"
            || folder == point
            || folder
                .strip_prefix(point)
                .is_some_and(|rest| rest.starts_with('/'));
        let longest = found.as_ref().map_or(0, |(length, _)| *length);
        if below && point.len() >= longest {
            found = Some((
                point.len(),
                format!("{point}, type {kind}, source {source}, options {options}"),
            ));
        }
    }
    found.map_or_else(|| "not found".to_owned(), |(_, mount)| mount)
}

/// The guard of a round. Dropping it sets the stop flag and joins the swapper; when the test
/// is failing, it then writes the numbers of the reader to standard error. The temporary
/// folder is a field, so it is removed only after that.
struct Round {
    case: u32,
    answers: [&'static str; 2],
    calls_floor: u64,
    moves_floor: u64,
    numbers: Arc<Numbers>,
    swapper: Option<JoinHandle<Result<(), String>>>,
    /// Dropped after `Drop::drop` of the round has joined the swapper.
    _folder: Folder,
}

impl Round {
    /// Sets the stop flag and joins the swapper. `None` when it was joined before.
    fn stop_swapper(&mut self) -> Option<Result<(), String>> {
        self.numbers.stop.store(true, Ordering::SeqCst);
        let swapper = self.swapper.take()?;
        Some(match swapper.join() {
            Ok(result) => result,
            Err(_) => Err("the swapper thread panicked".to_owned()),
        })
    }

    /// The numbers of the reader at this moment, written directly to `std::io::stderr()`.
    fn report(&self) {
        let case = self.case;
        let (calls, moves) = (self.numbers.calls(), self.numbers.moves());
        let mut lines = vec![format!(
            "config_open: case {case}: the round failed; the numbers of the reader: {calls} calls \
             returned, {moves} moves, {} times {}, {} times {}; the floors of the round are {} \
             calls and {} moves",
            self.numbers.count(0),
            self.answers[0],
            self.numbers.count(1),
            self.answers[1],
            self.calls_floor,
            self.moves_floor
        )];
        for index in [0, 1] {
            if self.numbers.count(index) == 0 {
                lines.push(format!(
                    "config_open: case {case}: the swap was not seen: the answer {} never came",
                    self.answers[index]
                ));
            }
        }
        let mut stderr = io::stderr().lock();
        for line in lines {
            let _ = writeln!(stderr, "{line}");
        }
    }
}

impl Drop for Round {
    fn drop(&mut self) {
        // No panic here: the round may be dropped while a failed test unwinds.
        let _ = self.stop_swapper();
        if std::thread::panicking() {
            self.report();
        }
    }
}

/// `std::fs::rename` as a step of the swapper.
fn rename(from: &str, to: &str) -> Result<(), String> {
    fs::rename(from, to).map_err(|error| format!("cannot rename {from:?} to {to:?}: {error}"))
}

/// The swapper: moves, for the second entry and for the first in turn, until the flag tells
/// it to stop. When a step fails, it ends and keeps the error with the step.
fn swap_until_stopped(
    name: &str,
    first: &Side,
    second: &Side,
    paced: bool,
    numbers: &Numbers,
) -> Result<(), String> {
    let next = format!("{name}.next");
    loop {
        for side in [second, first] {
            if numbers.stopped() {
                return Ok(());
            }
            if let Some((from, to)) = &side.before {
                rename(from, to)?;
            }
            side.entry.put(&next)?;
            rename(&next, name)?;
            if let Some((from, to)) = &side.after {
                rename(from, to)?;
            }
            numbers.moves.fetch_add(1, Ordering::SeqCst);
            if paced {
                // The next move only when two calls more have returned: the one that was on
                // its way during this move, and one that started after it.
                let returned = numbers.calls();
                while numbers.calls() < returned + 2 {
                    if numbers.stopped() {
                        return Ok(());
                    }
                    std::thread::yield_now();
                }
            }
        }
    }
}

/// The reader: the call of the case again and again, until one of its three ends.
fn read_until_done(
    mut call: Call,
    calls_floor: u64,
    moves_floor: u64,
    numbers: &Numbers,
) -> Outcome {
    loop {
        let verdict = call();
        let returned = numbers.calls.fetch_add(1, Ordering::SeqCst) + 1;
        match verdict {
            Verdict::First => numbers.answers[0].fetch_add(1, Ordering::SeqCst),
            Verdict::Second => numbers.answers[1].fetch_add(1, Ordering::SeqCst),
            Verdict::NotAllowed(answer) => {
                return Outcome::NotAllowed {
                    call: returned,
                    answer,
                };
            }
        };
        if numbers.swapper_ended.load(Ordering::SeqCst) {
            return Outcome::SwapperEnded;
        }
        if returned >= calls_floor && numbers.moves() >= moves_floor && numbers.seen_both() {
            return Outcome::Floors;
        }
    }
}

/// Runs one round and fails the test unless the reader ended by its floors and the swapper
/// ran to its end without an error. The temporary folder is removed when the round is over,
/// after the swapper has been joined.
fn round(case: u32, answers: [&'static str; 2], plan: Plan) -> Counts {
    let Plan {
        folder,
        name,
        first,
        second,
        paced,
        calls_floor,
        moves_floor,
        call,
    } = plan;
    write_the_system(&folder);
    if let Err(error) = fs::symlink_metadata(&name) {
        panic!(
            "case {case}: the start of the round: the name {name:?} is not there, and the case \
             brings the first entry under it before the round starts: {error}"
        );
    }

    let numbers = Arc::new(Numbers {
        calls: AtomicU64::new(0),
        moves: AtomicU64::new(0),
        answers: [AtomicU64::new(0), AtomicU64::new(0)],
        stop: AtomicBool::new(false),
        swapper_ended: AtomicBool::new(false),
    });

    let swapper = {
        let numbers = Arc::clone(&numbers);
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&name, &first, &second, paced, &numbers)
        })
    };
    // From here on the guard stops and joins the swapper before the folder is removed,
    // whatever fails.
    let mut round = Round {
        case,
        answers,
        calls_floor,
        moves_floor,
        numbers: Arc::clone(&numbers),
        swapper: Some(swapper),
        _folder: folder,
    };

    let (sender, receiver) = channel::<Outcome>();
    std::thread::spawn(move || {
        let outcome = read_until_done(call, calls_floor, moves_floor, &numbers);
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(outcome);
    });

    let what = format!(
        "case {case}: the reader of the swap to end; it does not end when a call never returns, \
         and when it never sees one of the two answers, which means that the swap was not seen"
    );
    let outcome = wait_for(&what, || match receiver.try_recv() {
        Ok(outcome) => Some(outcome),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            panic!("case {case}: the reader thread ended without a result: it panicked")
        }
    });
    let swapped = round.stop_swapper();

    match (outcome, swapped) {
        (Outcome::NotAllowed { call, answer }, _) => panic!(
            "case {case}: call {call} of the reader gave an answer that is not allowed: {answer}. \
             Allowed are: {}; and {}. This failure names an answer: it is never flaky and is \
             never run again",
            answers[0], answers[1]
        ),
        (_, Some(Err(error))) => panic!("case {case}: the swapper ended with an error: {error}"),
        (Outcome::SwapperEnded, _) => panic!("case {case}: the swapper ended before the reader"),
        (Outcome::Floors, None) => panic!("case {case}: the swapper was joined twice"),
        (Outcome::Floors, Some(Ok(()))) => Counts {
            calls: round.numbers.calls(),
            moves: round.numbers.moves(),
            times: [round.numbers.count(0), round.numbers.count(1)],
        },
    }
}
