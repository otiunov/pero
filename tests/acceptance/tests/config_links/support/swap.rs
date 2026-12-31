//! “The swap” of the test cases 20 to 30: a name that one thread gives to two symbolic links
//! in turn, by renames, while another thread makes the call of the case again and again.
//!
//! It is the swap of `config_open` with three things more: an answer may be the refusal of a
//! call whose two attempts were both out of date (specification, E4), a move may take a spare
//! name that the case gives, and a case may have one allowed answer only.
//!
//! A case is rounds of one kind, one after the other: 20 on Linux and 2 on macOS, as
//! `pero_platform::Platform::current()` says. Each round has a temporary folder, entries,
//! threads and a wait of its own, and the first round that fails fails the case.
//!
//! - *The swap cases take turns.* [`rounds`] takes the one lock of the target before the first
//!   round of a case and holds it until its last round has ended, so at most one swap case
//!   runs at a time, with its reader and its swapper, also while the test runner starts the
//!   cases side by side: the fault of Linux that some of the cases look for shows only when
//!   the two threads have a processor each (specification, T7 and T8). A lock that a failed
//!   case left poisoned is taken all the same. The fixed cases do not take the lock.
//! - *The name* is the entry that is replaced. At the start of a round it is a link with the
//!   first text of the case, which the case has made itself.
//! - *A move* puts a link with the other text under the name: the swapper makes it under the
//!   spare name, which is `<name>.next` unless the case gives another, and renames that over
//!   the name, so the name is at every moment one of the two. The moves take the second text
//!   and the first in turn. A move of the cases 25, 26 and 29 has steps in front of the
//!   rename and behind it ([`Side::with`]). When the last step of a move is done, the swapper
//!   adds 1 to the moves.
//! - *A paced swapper* reads, after a move, the count of calls that have returned, and makes
//!   the next move only when two calls more have returned; it waits with
//!   `std::thread::yield_now`. So no call of the reader sees more than one move. While it
//!   waits it looks at the stop flag as well, so a reader that has ended cannot hold it
//!   (design review 1, finding 8).
//! - *The reader* makes the call of the case again and again and decides for every answer at
//!   once which of the allowed answers of the case it is: the first, the second, or the
//!   refusal where the case allows it. It ends at the first of: an answer that is not
//!   allowed, which it keeps as a text with the number of the call; the swapper has ended; or
//!   the floor of calls, the floor of moves and each of the first and the second answer seen
//!   at least once. The refusal need not be seen. In a case with one allowed answer the last
//!   end is the two floors alone; there the pacing ties the moves to the calls. The reader is
//!   never joined: a call that never returned would hold the join, and the thread ends with
//!   the test process.
//! - The test waits for the reader with `wait_for`, then sets the stop flag, waits with
//!   `wait_for` for the mark that the swapper thread leaves when it ends, and only then joins
//!   it. So the watchdog covers the end of the swapper too, and no join can hold a test. A
//!   guard does the same also when the test fails, and only then is the temporary folder
//!   removed.
//!
//! What a case writes, always directly to `std::io::stderr()`, which the test runner does not
//! hold back for a passing test:
//!
//! - one line when it ends, by passing or by a round that fails, with one write:
//!   `config_links: case N: P of R rounds passed; the numbers of the reader: C calls returned,
//!   M moves, K times <first answer>, K times <second answer>, K times the refusal`, with the
//!   sums over the rounds that passed. The part about the refusal is left out where the case
//!   does not allow it, and a case with one allowed answer has one;
//! - when a round fails, the numbers of the reader at that moment, and, when the first or the
//!   second answer never came, that the swap was not seen;
//! - on Linux, once in a run of the target and before the first round of the swap case that
//!   runs first: `config_links: the system: kernel …; processors …; the folder of a round …;
//!   its mount …`. It is the line that tells whether a run was on ext4, and with how many
//!   processors. What cannot be read is written as its error, and no verdict depends on it.
//!
//! **A failure that names an answer is never flaky and is never run again** (T3). Only the
//! watchdog ending a round without an answer may be a machine too slow for the floors, and
//! the numbers that the round then writes say so.
//!
//! Nothing here sleeps or reads the time, and nothing asserts how long a round takes.

use std::fs;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use pero_acceptance::wait_for;
use pero_platform::Platform;

use super::Folder;

/// The rounds of a case on Linux: the fault of the kernel that the rounds look for is one of
/// Linux.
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

/// The index of the first allowed answer in the counts of a round.
const FIRST: usize = 0;
/// The index of the second allowed answer.
const SECOND: usize = 1;
/// The index of the refusal.
const REFUSAL: usize = 2;

/// One step of a move beside the rename of the name.
pub enum Step {
    /// `std::fs::rename(from, to)`.
    Rename { from: String, to: String },
    /// `std::fs::write(path, bytes)`.
    Write { path: String, bytes: Vec<u8> },
    /// `std::fs::remove_file(path)`.
    Remove { path: String },
}

impl Step {
    /// Makes the step. An error names the step that failed and the error of the system.
    fn make(&self) -> Result<(), String> {
        match self {
            Step::Rename { from, to } => rename(from, to),
            Step::Write { path, bytes } => fs::write(path, bytes)
                .map_err(|error| format!("cannot write the file {path:?}: {error}")),
            Step::Remove { path } => fs::remove_file(path)
                .map_err(|error| format!("cannot remove the file {path:?}: {error}")),
        }
    }
}

/// One of the two entries of a case: the text of the link, with what a move to it does beside
/// the rename of the name.
pub struct Side {
    /// The text of the symbolic link, exactly as the case writes it.
    text: String,
    /// The steps in front of the rename, in their order.
    before: Vec<Step>,
    /// The steps behind the rename, in their order.
    after: Vec<Step>,
}

impl Side {
    /// A link with this text, whose move is the one rename of the name.
    pub fn link(text: &str) -> Side {
        Side {
            text: text.to_owned(),
            before: Vec::new(),
            after: Vec::new(),
        }
    }

    /// A link with this text, whose move has steps in front of the rename of the name and
    /// behind it, as the cases 25, 26 and 29 have them.
    pub fn with(text: &str, before: Vec<Step>, after: Vec<Step>) -> Side {
        Side {
            text: text.to_owned(),
            before,
            after,
        }
    }
}

/// What the reader decides for one answer.
pub enum Verdict {
    /// The first allowed answer of the case.
    First,
    /// The second allowed answer of the case.
    Second,
    /// The refusal of E4, in a case that allows it.
    Refusal,
    /// Anything else, as a text written with `{:?}`.
    NotAllowed(String),
}

/// The call of the reader: it makes the call of the case once and decides for its answer.
pub type Call = Box<dyn FnMut() -> Verdict + Send>;

/// What a case allows, as texts for its lines and its messages.
#[derive(Clone, Copy)]
pub struct Allowed {
    /// The number of the test case.
    pub case: u32,
    /// The first allowed answer.
    pub first: &'static str,
    /// The second allowed answer. Case 29 has none.
    pub second: Option<&'static str>,
    /// Whether the refusal of E4 is allowed: not in a paced case (T6), and not in case 30.
    pub refusal: bool,
}

impl Allowed {
    /// The allowed answers, as one text.
    fn text(&self) -> String {
        let mut text = self.first.to_owned();
        if let Some(second) = self.second {
            text.push_str("; ");
            text.push_str(second);
        }
        if self.refusal {
            text.push_str("; the refusal of a call whose two attempts were both out of date");
        }
        text
    }
}

/// What a case asks of a round.
pub struct Plan {
    /// The temporary folder of the round, in which the case has made its entries.
    pub folder: Folder,
    /// The entry that is replaced. The case has made the link with the first text there.
    pub name: String,
    /// The spare name of a move: `None` for `put`, which takes `<name>.next`, and the spare
    /// name of `put_via` where the case gives one.
    pub spare: Option<String>,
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
    /// How often each allowed answer came: [`FIRST`], [`SECOND`], [`REFUSAL`].
    answers: [AtomicU64; 3],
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

    fn times(&self) -> [u64; 3] {
        [self.count(FIRST), self.count(SECOND), self.count(REFUSAL)]
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn swapper_ended(&self) -> bool {
        self.swapper_ended.load(Ordering::SeqCst)
    }

    /// Whether the swap was seen: the first answer came, and the second where the case has
    /// one. The refusal need not come.
    fn seen(&self, allowed: &Allowed) -> bool {
        self.count(FIRST) > 0 && (allowed.second.is_none() || self.count(SECOND) > 0)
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
    /// The floors of calls and of moves were reached and the swap was seen.
    Floors,
}

/// The numbers of one round that passed.
struct Counts {
    calls: u64,
    moves: u64,
    times: [u64; 3],
}

/// The rounds of a case on the system that runs the tests.
pub fn rounds_of_a_case() -> u64 {
    match Platform::current() {
        Platform::Linux => ROUNDS_ON_LINUX,
        Platform::Macos => ROUNDS_ON_MACOS,
    }
}

/// The numbers of the reader as the lines of a case write them: the calls, the moves and the
/// count of each allowed answer of the case.
fn numbers_text(allowed: &Allowed, calls: u64, moves: u64, times: [u64; 3]) -> String {
    let mut text = format!(
        "{calls} calls returned, {moves} moves, {} times {}",
        times[FIRST], allowed.first
    );
    if let Some(second) = allowed.second {
        text.push_str(&format!(", {} times {second}", times[SECOND]));
    }
    if allowed.refusal {
        text.push_str(&format!(", {} times the refusal", times[REFUSAL]));
    }
    text
}

/// The sums over the rounds of a case that have passed so far. Dropping it writes the one
/// line of the case: when the case has passed, and also while a round fails.
struct Passed {
    allowed: Allowed,
    of: u64,
    rounds: u64,
    calls: u64,
    moves: u64,
    times: [u64; 3],
}

impl Drop for Passed {
    fn drop(&mut self) {
        let line = format!(
            "config_links: case {}: {} of {} rounds passed; the numbers of the reader: {}\n",
            self.allowed.case,
            self.rounds,
            self.of,
            numbers_text(&self.allowed, self.calls, self.moves, self.times)
        );
        // One write, so that no other output lands inside the line. No panic here: the value
        // may be dropped while a failed test unwinds.
        let _ = io::stderr().write_all(line.as_bytes());
    }
}

/// A swap case: its rounds, one after the other, under the lock of the target. `one_round` is
/// given the number of the round, from 1, makes the temporary folder and the entries of the
/// round and returns what the round is to do.
pub fn rounds(allowed: Allowed, mut one_round: impl FnMut(u64) -> Plan) {
    // Taken before the first round and held until the last one has ended. A case that failed
    // while it held the lock has poisoned it, and the next case takes it all the same.
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut passed = Passed {
        allowed,
        of: rounds_of_a_case(),
        rounds: 0,
        calls: 0,
        moves: 0,
        times: [0, 0, 0],
    };
    for number in 1..=passed.of {
        let counts = round(allowed, number, one_round(number));
        passed.rounds += 1;
        passed.calls += counts.calls;
        passed.moves += counts.moves;
        for (sum, times) in passed.times.iter_mut().zip(counts.times) {
            *sum += times;
        }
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
        "config_links: the system: kernel {}; processors {}; the folder of a round {folder}; \
         its mount {}\n",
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

/// The guard of a round. Dropping it stops the swapper as [`Round::stop_swapper`] does; when
/// the test is failing, it then writes the numbers of the reader to standard error. The
/// temporary folder is a field, so it is removed only after that.
struct Round {
    allowed: Allowed,
    number: u64,
    calls_floor: u64,
    moves_floor: u64,
    numbers: Arc<Numbers>,
    swapper: Option<JoinHandle<Result<(), String>>>,
    /// Dropped after `Drop::drop` of the round has stopped the swapper.
    _folder: Folder,
}

impl Round {
    /// Sets the stop flag, waits for the swapper thread to end and joins it. `None` when
    /// this was done before.
    ///
    /// The wait is `wait_for` on the mark that the thread leaves when it ends, so the
    /// watchdog covers it: a swapper that does not end fails the test and is not joined.
    /// The join itself comes when the thread has left its mark and returns at once.
    fn stop_swapper(&mut self) -> Option<Result<(), String>> {
        self.numbers.stop.store(true, Ordering::SeqCst);
        let swapper = self.swapper.take()?;
        let what = format!(
            "case {}, round {}: the swapper to end after it was told to stop",
            self.allowed.case, self.number
        );
        wait_for(&what, || self.numbers.swapper_ended().then_some(()));
        Some(match swapper.join() {
            Ok(result) => result,
            Err(_) => Err("the swapper thread panicked".to_owned()),
        })
    }

    /// The numbers of the reader at this moment, written directly to `std::io::stderr()`.
    fn report(&self) {
        let (case, number) = (self.allowed.case, self.number);
        let times = self.numbers.times();
        let mut lines = vec![format!(
            "config_links: case {case}: round {number} failed; the numbers of the reader: {}; \
             the floors of the round are {} calls and {} moves",
            numbers_text(
                &self.allowed,
                self.numbers.calls(),
                self.numbers.moves(),
                times
            ),
            self.calls_floor,
            self.moves_floor
        )];
        let waited_for = [Some(self.allowed.first), self.allowed.second];
        for (index, answer) in waited_for.into_iter().enumerate() {
            if let Some(answer) = answer
                && times[index] == 0
            {
                lines.push(format!(
                    "config_links: case {case}: the swap was not seen: the answer {answer} never \
                     came"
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
        // No panic leaves this function: the round may be dropped while a failed test
        // unwinds, and the watchdog of the wait for the swapper is a panic.
        let stopped = catch_unwind(AssertUnwindSafe(|| self.stop_swapper()));
        if std::thread::panicking() {
            self.report();
            if stopped.is_err() {
                let _ = writeln!(
                    io::stderr(),
                    "config_links: case {}: the swapper did not end after it was told to stop; \
                     it is not joined and ends with the test process",
                    self.allowed.case
                );
            }
        }
    }
}

/// `std::fs::rename` as a step of the swapper.
fn rename(from: &str, to: &str) -> Result<(), String> {
    fs::rename(from, to).map_err(|error| format!("cannot rename {from:?} to {to:?}: {error}"))
}

/// The swapper: moves, for the second text and for the first in turn, until the flag tells
/// it to stop. When a step fails, it ends and keeps the error with the step.
fn swap_until_stopped(
    name: &str,
    spare: &str,
    first: &Side,
    second: &Side,
    paced: bool,
    numbers: &Numbers,
) -> Result<(), String> {
    loop {
        for side in [second, first] {
            if numbers.stopped() {
                return Ok(());
            }
            for step in &side.before {
                step.make()?;
            }
            std::os::unix::fs::symlink(&side.text, spare).map_err(|error| {
                format!(
                    "cannot make the symbolic link {spare:?} with the text {:?}: {error}",
                    side.text
                )
            })?;
            rename(spare, name)?;
            for step in &side.after {
                step.make()?;
            }
            numbers.moves.fetch_add(1, Ordering::SeqCst);
            if paced {
                // The next move only when two calls more have returned: the one that was on
                // its way during this move, and one that started after it. The wait ends on
                // the stop flag too: the reader makes no call after it has ended.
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
    allowed: Allowed,
    calls_floor: u64,
    moves_floor: u64,
    numbers: &Numbers,
) -> Outcome {
    loop {
        let verdict = call();
        let returned = numbers.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let index = match verdict {
            Verdict::First => FIRST,
            Verdict::Second if allowed.second.is_some() => SECOND,
            Verdict::Refusal if allowed.refusal => REFUSAL,
            Verdict::Second => {
                return Outcome::NotAllowed {
                    call: returned,
                    answer: "an answer that the test took for a second allowed answer, and the \
                             case has one allowed answer: a fault of the test"
                        .to_owned(),
                };
            }
            Verdict::Refusal => {
                return Outcome::NotAllowed {
                    call: returned,
                    answer: "the refusal of a call whose two attempts were both out of date, \
                             which this case does not allow"
                        .to_owned(),
                };
            }
            Verdict::NotAllowed(answer) => {
                return Outcome::NotAllowed {
                    call: returned,
                    answer,
                };
            }
        };
        numbers.answers[index].fetch_add(1, Ordering::SeqCst);
        if numbers.swapper_ended() {
            return Outcome::SwapperEnded;
        }
        if returned >= calls_floor && numbers.moves() >= moves_floor && numbers.seen(&allowed) {
            return Outcome::Floors;
        }
    }
}

/// Runs one round and fails the test unless the reader ended by its floors and the swapper
/// ran to its end without an error. The temporary folder is removed when the round is over,
/// after the swapper has ended.
fn round(allowed: Allowed, number: u64, plan: Plan) -> Counts {
    let case = allowed.case;
    let Plan {
        folder,
        name,
        spare,
        first,
        second,
        paced,
        calls_floor,
        moves_floor,
        call,
    } = plan;
    write_the_system(&folder);
    match fs::symlink_metadata(&name) {
        Ok(about) if about.file_type().is_symlink() => {}
        Ok(_) => panic!(
            "case {case}, round {number}: the start of the round: the name {name:?} is no \
             symbolic link, and the case makes the link with the first text there before the \
             round starts"
        ),
        Err(error) => panic!(
            "case {case}, round {number}: the start of the round: the name {name:?} is not \
             there, and the case makes the link with the first text there before the round \
             starts: {error}"
        ),
    }
    let spare = spare.unwrap_or_else(|| format!("{name}.next"));

    let numbers = Arc::new(Numbers {
        calls: AtomicU64::new(0),
        moves: AtomicU64::new(0),
        answers: [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)],
        stop: AtomicBool::new(false),
        swapper_ended: AtomicBool::new(false),
    });

    let swapper = {
        let numbers = Arc::clone(&numbers);
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&name, &spare, &first, &second, paced, &numbers)
        })
    };
    // From here on the guard stops the swapper before the folder is removed, whatever fails.
    let mut round = Round {
        allowed,
        number,
        calls_floor,
        moves_floor,
        numbers: Arc::clone(&numbers),
        swapper: Some(swapper),
        _folder: folder,
    };

    let (sender, receiver) = channel::<Outcome>();
    std::thread::spawn(move || {
        let outcome = read_until_done(call, allowed, calls_floor, moves_floor, &numbers);
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(outcome);
    });

    let what = format!(
        "case {case}, round {number}: the reader of the swap to end; it does not end when a call \
         never returns, and when it never sees one of the answers that the round waits for, \
         which means that the swap was not seen"
    );
    let outcome = wait_for(&what, || match receiver.try_recv() {
        Ok(outcome) => Some(outcome),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            panic!(
                "case {case}, round {number}: the reader thread ended without a result: it panicked"
            )
        }
    });
    let swapped = round.stop_swapper();

    match (outcome, swapped) {
        (Outcome::NotAllowed { call, answer }, _) => panic!(
            "case {case}, round {number}: call {call} of the reader gave an answer that is not \
             allowed: {answer}. Allowed are: {}. This failure names an answer: it is never flaky \
             and is never run again",
            allowed.text()
        ),
        (_, Some(Err(error))) => {
            panic!("case {case}, round {number}: the swapper ended with an error: {error}")
        }
        (Outcome::SwapperEnded, _) => {
            panic!("case {case}, round {number}: the swapper ended before the reader")
        }
        (Outcome::Floors, None) => {
            panic!("case {case}, round {number}: the swapper was stopped twice")
        }
        (Outcome::Floors, Some(Ok(()))) => Counts {
            calls: round.numbers.calls(),
            moves: round.numbers.moves(),
            times: round.numbers.times(),
        },
    }
}
