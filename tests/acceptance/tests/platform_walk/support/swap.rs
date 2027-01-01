//! “The swap” of the test cases 20 to 28: a name that one thread gives to two entries in turn,
//! by renames, while another thread makes the call of the case again and again.
//!
//! It is the swap of `config_links` (137, `test-cases.md`, “The swap”), as a copy, with three
//! things of this task: an entry of a case may be a regular file (case 26), every case has two
//! allowed answers, and the line of the system is written on both systems.
//!
//! A case is rounds of one kind, one after the other: 20 on Linux and 5 on macOS, as
//! `pero_platform::Platform::current()` says (T4). Each round has a temporary folder, entries,
//! threads and a wait of its own, and the first round that fails fails the case.
//!
//! - *The swap cases take turns.* [`rounds`] takes the one lock of the target before the first
//!   round of a case and holds it until its last round has ended, so at most one swap case
//!   runs at a time, with its reader and its swapper, also while the test runner starts the
//!   cases side by side: the fault of Linux that some of the cases look for shows only when
//!   the two threads have a processor each. A lock that a failed case left poisoned is taken
//!   all the same. The fixed cases do not take the lock.
//! - *The name* is the entry that is replaced. At the start of a round it is the first entry
//!   of the case, which the case has made itself.
//! - *A move* puts the other entry under the name: the swapper makes it under the spare name
//!   `<name>.next`, a symbolic link with the text of the case or a regular file with its
//!   bytes, and renames that over the name, so the name is at every moment one of the two.
//!   The moves take the second entry and the first in turn. A move of case 27 has a step in
//!   front of the rename and one behind it ([`Side::with`]). When the last step of a move is
//!   done, the swapper adds 1 to the moves.
//! - *A paced swapper* (the cases 26 and 27) reads, after a move, the count of calls that have
//!   returned, and makes the next move only when two calls more have returned; it waits with
//!   `std::thread::yield_now`. So no call of the reader sees more than one move. While it
//!   waits it looks at the stop flag as well, so a reader that has ended never leaves the
//!   swapper waiting.
//! - *A swapper with a limit* ([`Pace::Limited`]) moves as fast as it can, but makes at most
//!   [`MOVES_A_CALL`] moves while the count of calls that have returned stands; then it waits,
//!   as a paced swapper waits, until that count has changed. So a call of the reader sees at
//!   most that many moves and the one that was on its way when the call before it returned:
//!   nine. On macOS every case whose swapper is not paced has this swapper, and on Linux none
//!   has ([`Pace::not_paced_on`]; T5, as 036 has it). The reason is a macOS that was seen to
//!   give a hold of a link no text whenever the link is replaced during that hold: the walk
//!   holds a link at most sixteen times in one step, so sixteen replacements during one
//!   attempt, and the same during the second, are `Changed` there, and a swapper that never
//!   waits can make them whenever the reader is slow. Nine moves cannot. The swapper counts
//!   how often it waited, and case 29 holds the rule without a reader.
//! - *The reader* makes the call of the case again and again and decides for every answer at
//!   once which of the allowed answers of the case it is: the first, the second, or `Changed`
//!   where the case allows it. It ends at the first of: an answer that is not allowed, which
//!   it keeps as a text with the number of the call; the swapper has ended; or the floor of
//!   calls, the floor of moves and each of the first and the second answer seen at least once.
//!   `Changed` need not be seen. The reader is never joined: a call that never returned would
//!   hold the join, and the thread ends with the test process.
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
//!   `platform_walk: case N: P of R rounds passed; the numbers of the reader: C calls returned,
//!   M moves, K times <first answer>, K times <second answer>, K times Changed`, with the sums
//!   over the rounds that passed. The part about `Changed` is left out where the case does not
//!   allow it. Where the swapper has a limit, the line goes on with `; the swapper waited W
//!   times for a call to return`;
//! - when a round fails, the numbers of the reader at that moment, and, when the first or the
//!   second answer never came, that the swap was not seen;
//! - once in a run of the target and before the first round of the swap case that runs first,
//!   on both systems, the line of the system. On Linux: `platform_walk: the system: linux,
//!   kernel …; processors …; the folder of a round …; its mount …`. On macOS:
//!   `platform_walk: the system: macos, version …, build …; processors …; the folder of a
//!   round …`. It says which system a log is about (V3). What cannot be read is written as its
//!   error, and no verdict depends on the line.
//!
//! **A failure that names an answer is never flaky and is never run again** (T4). Only the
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
use super::mounts;

/// The rounds of a case on Linux: the fault of the kernel that some rounds look for is one of
/// Linux.
pub const ROUNDS_ON_LINUX: u64 = 20;

/// The rounds of a case on macOS.
pub const ROUNDS_ON_MACOS: u64 = 5;

/// The floor of calls of a round, in every case.
pub const CALLS: u64 = 20_000;

/// The floor of moves of a round, in every case.
pub const MOVES: u64 = 2_000;

/// The most moves that a swapper with a limit makes while no call of the reader returns.
pub const MOVES_A_CALL: u64 = 8;

/// The text of Linux with the release of the kernel.
const KERNEL_RELEASE: &str = "/proc/sys/kernel/osrelease";

/// The text of macOS with the version and the build of the system.
const SYSTEM_VERSION: &str = "/System/Library/CoreServices/SystemVersion.plist";

/// The one lock of the target: the swap case that holds it is the one that runs.
static TURN: Mutex<()> = Mutex::new(());

/// Whether this run of the target has written the line of the system.
static SYSTEM_WRITTEN: AtomicBool = AtomicBool::new(false);

/// The index of the first allowed answer in the counts of a round.
const FIRST: usize = 0;
/// The index of the second allowed answer.
const SECOND: usize = 1;
/// The index of `Changed`.
const CHANGED: usize = 2;

/// One step of a move beside the rename of the name: `std::fs::rename(from, to)`.
pub struct Step {
    pub from: String,
    pub to: String,
}

impl Step {
    /// Makes the step. An error names the step that failed and the error of the system.
    fn make(&self) -> Result<(), String> {
        rename(&self.from, &self.to)
    }
}

/// What stands under the name.
enum Entry {
    /// A symbolic link with this text, exactly as the case writes it.
    Link(String),
    /// A regular file with these bytes.
    File(Vec<u8>),
}

/// One of the two entries of a case, with what a move to it does beside the rename of the
/// name.
pub struct Side {
    entry: Entry,
    /// The steps in front of the rename, in their order.
    before: Vec<Step>,
    /// The steps behind the rename, in their order.
    after: Vec<Step>,
}

impl Side {
    /// A link with this text, whose move is `put`: the one rename of the name.
    pub fn link(text: &str) -> Side {
        Side {
            entry: Entry::Link(text.to_owned()),
            before: Vec::new(),
            after: Vec::new(),
        }
    }

    /// A regular file with these bytes, whose move writes it under the spare name and renames
    /// that over the name (case 26).
    pub fn file(bytes: &[u8]) -> Side {
        Side {
            entry: Entry::File(bytes.to_vec()),
            before: Vec::new(),
            after: Vec::new(),
        }
    }

    /// A link with this text, whose move has a step in front of the rename of the name and
    /// one behind it (case 27).
    pub fn with(text: &str, before: Step, after: Step) -> Side {
        Side {
            entry: Entry::Link(text.to_owned()),
            before: vec![before],
            after: vec![after],
        }
    }
}

/// How the swapper of a round spaces its moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// As fast as it can, whatever the reader does.
    Free,
    /// As fast as it can, but at most [`MOVES_A_CALL`] moves while no call of the reader
    /// returns.
    Limited,
    /// One move, and the next only when two calls more have returned (the cases 26 and 27).
    Paced,
}

impl Pace {
    /// The pace of a case whose swapper is not paced, on this system: free on Linux, and with
    /// a limit on macOS.
    pub fn not_paced_on(platform: Platform) -> Pace {
        match platform {
            Platform::Linux => Pace::Free,
            Platform::Macos => Pace::Limited,
        }
    }
}

/// What a swapper with a limit keeps: the count of returned calls that it saw last, and the
/// moves that it has made since it first saw that count.
#[derive(Debug, Default)]
pub struct Limit {
    calls: u64,
    moves: u64,
}

impl Limit {
    /// Whether the swapper may make a move, now that `calls` calls have returned: always when
    /// that is another count than the one it saw last, and otherwise while it has made fewer
    /// than [`MOVES_A_CALL`] moves since it first saw the count.
    pub fn allows(&mut self, calls: u64) -> bool {
        if calls != self.calls {
            self.calls = calls;
            self.moves = 0;
        }
        self.moves < MOVES_A_CALL
    }

    /// The swapper has made a move.
    pub fn moved(&mut self) {
        self.moves += 1;
    }
}

/// What the reader decides for one answer.
pub enum Verdict {
    /// The first allowed answer of the case.
    First,
    /// The second allowed answer of the case.
    Second,
    /// `WalkError::Changed` with the path as given, in a case that allows it.
    Changed,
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
    /// The second allowed answer.
    pub second: &'static str,
    /// Whether `Changed` is allowed: in the cases 23 and 24, and in no other (T5).
    pub changed: bool,
}

impl Allowed {
    /// The allowed answers, as one text.
    fn text(&self) -> String {
        let mut text = format!("{}; {}", self.first, self.second);
        if self.changed {
            text.push_str("; Changed");
        }
        text
    }
}

/// What a case asks of a round.
pub struct Plan {
    /// The temporary folder of the round, in which the case has made its entries.
    pub folder: Folder,
    /// The entry that is replaced. The case has made the first entry there.
    pub name: String,
    pub first: Side,
    pub second: Side,
    /// How the swapper spaces its moves.
    pub pace: Pace,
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
    /// How often a swapper with a limit waited for a call to return.
    waits: AtomicU64,
    /// How often each allowed answer came: [`FIRST`], [`SECOND`], [`CHANGED`].
    answers: [AtomicU64; 3],
    /// Tells the swapper to stop.
    stop: AtomicBool,
    /// Set when the swapper thread ends, in whatever way.
    swapper_ended: AtomicBool,
}

impl Numbers {
    /// The numbers at the start of a round.
    fn new() -> Numbers {
        Numbers {
            calls: AtomicU64::new(0),
            moves: AtomicU64::new(0),
            waits: AtomicU64::new(0),
            answers: [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)],
            stop: AtomicBool::new(false),
            swapper_ended: AtomicBool::new(false),
        }
    }

    fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }

    fn moves(&self) -> u64 {
        self.moves.load(Ordering::SeqCst)
    }

    fn waits(&self) -> u64 {
        self.waits.load(Ordering::SeqCst)
    }

    fn count(&self, index: usize) -> u64 {
        self.answers[index].load(Ordering::SeqCst)
    }

    fn times(&self) -> [u64; 3] {
        [self.count(FIRST), self.count(SECOND), self.count(CHANGED)]
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn swapper_ended(&self) -> bool {
        self.swapper_ended.load(Ordering::SeqCst)
    }

    /// Whether the swap was seen: the first and the second answer came at least once each.
    /// `Changed` need not come.
    fn seen(&self) -> bool {
        self.count(FIRST) > 0 && self.count(SECOND) > 0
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
    waits: u64,
    times: [u64; 3],
}

/// The end of a line for a swapper with a limit: how often it waited. Nothing for another
/// swapper.
fn waits_text(pace: Pace, waits: u64) -> String {
    match pace {
        Pace::Limited => format!("; the swapper waited {waits} times for a call to return"),
        Pace::Free | Pace::Paced => String::new(),
    }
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
        "{calls} calls returned, {moves} moves, {} times {}, {} times {}",
        times[FIRST], allowed.first, times[SECOND], allowed.second
    );
    if allowed.changed {
        text.push_str(&format!(", {} times Changed", times[CHANGED]));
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
    /// The pace of the swapper of the round that was planned last.
    pace: Pace,
    waits: u64,
    times: [u64; 3],
}

impl Drop for Passed {
    fn drop(&mut self) {
        let line = format!(
            "platform_walk: case {}: {} of {} rounds passed; the numbers of the reader: {}{}\n",
            self.allowed.case,
            self.rounds,
            self.of,
            numbers_text(&self.allowed, self.calls, self.moves, self.times),
            waits_text(self.pace, self.waits)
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
        pace: Pace::Free,
        waits: 0,
        times: [0, 0, 0],
    };
    for number in 1..=passed.of {
        let plan = one_round(number);
        passed.pace = plan.pace;
        let counts = round(allowed, number, plan);
        passed.rounds += 1;
        passed.calls += counts.calls;
        passed.moves += counts.moves;
        passed.waits += counts.waits;
        for (sum, times) in passed.times.iter_mut().zip(counts.times) {
            *sum += times;
        }
    }
}

/// Whether a round of this number has the relative texts of its links: “by rounds”, the
/// relative texts in the rounds 1, 3, 5 and so on and the absolute ones in the rounds 2, 4, 6
/// and so on.
pub fn relative_round(number: u64) -> bool {
    number % 2 == 1
}

/// Once in a run of the target, writes the line of the system for the folder of a round
/// directly to `std::io::stderr()`, with one write.
fn write_the_system(folder: &Folder) {
    if SYSTEM_WRITTEN.swap(true, Ordering::SeqCst) {
        return;
    }
    let processors = std::thread::available_parallelism().map(|processors| processors.get());
    let line = match Platform::current() {
        Platform::Linux => linux_line(
            fs::read_to_string(KERNEL_RELEASE),
            processors,
            folder.c(),
            mounts::read(),
        ),
        Platform::Macos => macos_line(fs::read_to_string(SYSTEM_VERSION), processors, folder.c()),
    };
    let _ = io::stderr().write_all(line.as_bytes());
}

/// A part of the line that could not be read, written as its error.
fn not_read(error: io::Error) -> String {
    format!("not read: {error}")
}

/// The line of the system on Linux, from what was read: the release of the kernel, the
/// processors, the folder of a round without its links, and the mount that holds it, with its
/// file system type and its source.
fn linux_line(
    release: io::Result<String>,
    processors: io::Result<usize>,
    folder: &str,
    mounts: io::Result<Vec<mounts::Mount>>,
) -> String {
    let mount = mounts.map_or_else(not_read, |mounts| {
        mounts::mount_of(&mounts, folder).map_or_else(
            || "not found".to_owned(),
            |mount| {
                format!(
                    "{}, type {}, source {}, options {}",
                    mount.point, mount.kind, mount.source, mount.options
                )
            },
        )
    });
    format!(
        "platform_walk: the system: linux, kernel {}; processors {}; the folder of a round \
         {folder}; its mount {mount}\n",
        release.map_or_else(not_read, |release| release.trim().to_owned()),
        processors.map_or_else(not_read, |processors| processors.to_string()),
    )
}

/// The line of the system on macOS, from what was read: the version and the build, the
/// processors, and the folder of a round without its links.
fn macos_line(plist: io::Result<String>, processors: io::Result<usize>, folder: &str) -> String {
    let (version, build) = match plist {
        Ok(plist) => (
            string_after_key(&plist, "ProductVersion"),
            string_after_key(&plist, "ProductBuildVersion"),
        ),
        Err(error) => {
            let error = not_read(error);
            (error.clone(), error)
        }
    };
    format!(
        "platform_walk: the system: macos, version {version}, build {build}; processors {}; the \
         folder of a round {folder}\n",
        processors.map_or_else(not_read, |processors| processors.to_string()),
    )
}

/// The text of the `<string>` element that follows the key of this name in a property list
/// that is read as text.
fn string_after_key(plist: &str, key: &str) -> String {
    let found = plist
        .split_once(&format!("<key>{key}</key>"))
        .and_then(|(_, behind)| behind.split_once("<string>"))
        .and_then(|(_, behind)| behind.split_once("</string>"))
        .map(|(text, _)| text.trim().to_owned());
    found.unwrap_or_else(|| format!("not read: no string behind the key {key}"))
}

/// The guard of a round. Dropping it stops the swapper as [`Round::stop_swapper`] does; when
/// the test is failing, it then writes the numbers of the reader to standard error. The
/// temporary folder is a field, so it is removed only after that.
struct Round {
    allowed: Allowed,
    number: u64,
    calls_floor: u64,
    moves_floor: u64,
    pace: Pace,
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
            "platform_walk: case {case}: round {number} failed; the numbers of the reader: {}{}; \
             the floors of the round are {} calls and {} moves",
            numbers_text(
                &self.allowed,
                self.numbers.calls(),
                self.numbers.moves(),
                times
            ),
            waits_text(self.pace, self.numbers.waits()),
            self.calls_floor,
            self.moves_floor
        )];
        let waited_for = [self.allowed.first, self.allowed.second];
        for (index, answer) in waited_for.into_iter().enumerate() {
            if times[index] == 0 {
                lines.push(format!(
                    "platform_walk: case {case}: the swap was not seen: the answer {answer} never \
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
                    "platform_walk: case {}: the swapper did not end after it was told to stop; \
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

/// Makes an entry of a case under the spare name.
fn make_spare(entry: &Entry, spare: &str) -> Result<(), String> {
    match entry {
        Entry::Link(text) => std::os::unix::fs::symlink(text, spare).map_err(|error| {
            format!("cannot make the symbolic link {spare:?} with the text {text:?}: {error}")
        }),
        Entry::File(bytes) => fs::write(spare, bytes)
            .map_err(|error| format!("cannot write the file {spare:?}: {error}")),
    }
}

/// The swapper: moves, for the second entry and for the first in turn, until the flag tells
/// it to stop. When a step fails, it ends and keeps the error with the step.
fn swap_until_stopped(
    name: &str,
    first: &Side,
    second: &Side,
    pace: Pace,
    numbers: &Numbers,
) -> Result<(), String> {
    let spare = format!("{name}.next");
    let mut limit = Limit::default();
    loop {
        for side in [second, first] {
            if numbers.stopped() {
                return Ok(());
            }
            if pace == Pace::Limited && !limit.allows(numbers.calls()) {
                // The limit is reached: no move more until a call of the reader has returned.
                // The wait ends on the stop flag too, as the wait of a paced swapper does.
                numbers.waits.fetch_add(1, Ordering::SeqCst);
                while !limit.allows(numbers.calls()) {
                    if numbers.stopped() {
                        return Ok(());
                    }
                    std::thread::yield_now();
                }
            }
            for step in &side.before {
                step.make()?;
            }
            make_spare(&side.entry, &spare)?;
            rename(&spare, name)?;
            for step in &side.after {
                step.make()?;
            }
            numbers.moves.fetch_add(1, Ordering::SeqCst);
            limit.moved();
            if pace == Pace::Paced {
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
            Verdict::Second => SECOND,
            Verdict::Changed if allowed.changed => CHANGED,
            Verdict::Changed => {
                return Outcome::NotAllowed {
                    call: returned,
                    answer: "Changed, with the path as given, which this case does not allow"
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
        if returned >= calls_floor && numbers.moves() >= moves_floor && numbers.seen() {
            return Outcome::Floors;
        }
    }
}

/// Fails the test unless the name is the first entry of the case, which the case makes itself
/// before the round starts.
fn expect_the_first_entry(case: u32, number: u64, name: &str, first: &Entry) {
    let about = match fs::symlink_metadata(name) {
        Ok(about) => about,
        Err(error) => panic!(
            "case {case}, round {number}: the start of the round: the name {name:?} is not \
             there, and the case makes its first entry there before the round starts: {error}"
        ),
    };
    let (is, expected) = match first {
        Entry::Link(_) => (about.file_type().is_symlink(), "a symbolic link"),
        Entry::File(_) => (about.file_type().is_file(), "a regular file"),
    };
    assert!(
        is,
        "case {case}, round {number}: the start of the round: the name {name:?} is not \
         {expected}, and the case makes its first entry there before the round starts"
    );
}

/// Runs one round and fails the test unless the reader ended by its floors and the swapper
/// ran to its end without an error. The temporary folder is removed when the round is over,
/// after the swapper has ended.
fn round(allowed: Allowed, number: u64, plan: Plan) -> Counts {
    let case = allowed.case;
    let Plan {
        folder,
        name,
        first,
        second,
        pace,
        calls_floor,
        moves_floor,
        call,
    } = plan;
    write_the_system(&folder);
    expect_the_first_entry(case, number, &name, &first.entry);

    let numbers = Arc::new(Numbers::new());

    let swapper = {
        let numbers = Arc::clone(&numbers);
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&name, &first, &second, pace, &numbers)
        })
    };
    // From here on the guard stops the swapper before the folder is removed, whatever fails.
    let mut round = Round {
        allowed,
        number,
        calls_floor,
        moves_floor,
        pace,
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
         never returns, and when it never sees one of the two answers that the round waits for, \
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
            waits: round.numbers.waits(),
            times: round.numbers.times(),
        },
    }
}

/// Sets the stop flag of a swapper when it is dropped, also while a failed test unwinds.
struct StopOnDrop(Arc<Numbers>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.stop.store(true, Ordering::SeqCst);
    }
}

/// For case 29: a swapper with a limit and no reader. The name `name` is a link with the text
/// `first`, which the caller has made and keeps, and the swapper gives it links with the
/// texts `second` and `first` in turn. The function waits until the swapper waits, notes the
/// moves that it has made, and adds 1 to the count of returned calls, as a reader does when a
/// call returns; and that `times` times. Then it stops the swapper. It gives the moves that
/// it noted.
///
/// The swapper counts a wait only after its limit has refused a move, and it makes no move
/// more until the count of returned calls has changed, which only this function changes. So
/// every number that is noted is exact, and nothing here depends on how long anything takes.
/// A swapper that makes more moves than its limit allows before it waits fails the test at
/// once, with the number of its moves.
pub fn moves_at_each_wait(name: &str, first: &str, second: &str, times: u64) -> Vec<u64> {
    let numbers = Arc::new(Numbers::new());
    let _stop = StopOnDrop(Arc::clone(&numbers));
    let swapper = {
        let numbers = Arc::clone(&numbers);
        let (name, first, second) = (name.to_owned(), Side::link(first), Side::link(second));
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&name, &first, &second, Pace::Limited, &numbers)
        })
    };
    let mut noted = Vec::new();
    for wait in 1..=times {
        let what = format!("case 29: the swapper with a limit to wait for a call, time {wait}");
        wait_for(&what, || {
            assert!(
                !numbers.swapper_ended(),
                "case 29: the swapper ended before it waited for a call, time {wait}"
            );
            let (moves, most) = (numbers.moves(), wait * MOVES_A_CALL);
            assert!(
                moves <= most,
                "case 29: the swapper has made {moves} moves before its wait number {wait}, \
                 and its limit allows {most}"
            );
            (numbers.waits() >= wait).then_some(())
        });
        noted.push(numbers.moves());
        numbers.calls.fetch_add(1, Ordering::SeqCst);
    }
    numbers.stop.store(true, Ordering::SeqCst);
    wait_for(
        "case 29: the swapper to end after it was told to stop",
        || numbers.swapper_ended().then_some(()),
    );
    match swapper.join() {
        Ok(Ok(())) => noted,
        Ok(Err(error)) => panic!("case 29: the swapper ended with an error: {error}"),
        Err(_) => panic!("case 29: the swapper thread panicked"),
    }
}
