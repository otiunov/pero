//! The swap of the test cases 20 to 26 (specification, T4 to T7): one thread replaces links by
//! renames, in a cycle of moves over one or two names, while another thread makes the call of
//! the case again and again. A call is one attempt.
//!
//! It is written for this target alone (specification, D13). The round, its guard and its
//! waits are those of the swap of `platform_walk`, as a copy; the plan of moves, the two
//! swappers, the verdicts and the lines are of this task.
//!
//! A case is rounds of one kind, one after the other: 20 on Linux and 5 on macOS, as
//! `pero_platform::Platform::current()` says (T7). Each round has a temporary folder, entries,
//! threads and a wait of its own, and the first round that fails fails the case.
//!
//! - *The swap cases take turns.* [`rounds`] takes the one lock of the target before the first
//!   round of a case and holds it until its last round has ended, so at most one swap case
//!   runs at a time, with its reader and its swapper, also while the test runner starts the
//!   cases side by side. A lock that a failed case left poisoned is taken all the same. The
//!   fixed cases do not take the lock.
//! - *The plan* gives the moves of one cycle as a list of `put(name, text)`. The swapper makes
//!   them in their order, again and again, each through the spare name `<name>.next`: it
//!   makes a symbolic link with the text there and renames it over the name, so a name holds
//!   a link at every moment. When a `put` is done, the swapper adds 1 to the moves. At the
//!   start of a round every name of the plan is a link that the case has made itself.
//! - *The swapper in bursts* ([`Pace::Bursts`]) makes [`BURST`] moves as fast as it can and
//!   waits for nothing between them. After every 1 001st move it reads the count of calls that
//!   have returned and rests until two calls more have returned; then the next burst follows.
//!   The count of its moves goes on over the bursts, and so does its place in the cycle. 1 001
//!   is no multiple of the two and of the four moves of a cycle, so two rests that follow each
//!   other show two states with different answers, and in every rest one call is made on a
//!   tree at rest.
//! - *The paced swapper* ([`Pace::Paced`]) rests in the same way after every move: when a move
//!   has returned, it reads the count of calls that have returned and makes the next move
//!   only when two calls more have returned. So no call has more than one move made during
//!   it. Case 24 alone has it, and every link of its call is held.
//! - A swapper rests with `std::thread::yield_now` and looks at the stop flag of its round
//!   while it rests, and before every move, so a reader that has ended never leaves it
//!   waiting.
//! - *The reader* makes the call of the case again and again. A call says what its attempt
//!   gave ([`Said`]), and the reader decides at once: an answer that the case lists, which it
//!   counts; the mix, which it counts only where the case counts it; out of date, which it
//!   counts, and which in case 24 is not allowed right after a call that was out of date; and
//!   everything else, which is not allowed. It ends at the first of: an answer that is not
//!   allowed, which it keeps as a text with the number of the call; the swapper has ended; or
//!   the floor of calls, the floor of moves and as many different listed answers seen as the
//!   case asks for. Out of date need not be seen, and the mix does not count as a listed
//!   answer. The reader is never joined (T7): a call that never returned would hold the join,
//!   and the thread ends with the test process. On every other path it has handed over its
//!   result, which is the last thing it does, before the round ends.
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
//!   `platform_attempt: case N: P of R rounds passed; the numbers of the reader: C calls
//!   returned, M moves, K times <answer>` for each listed answer in the order of its row,
//!   then `, K times the mix` where the case counts the mix, then `, K times out of date`,
//!   with the sums over the rounds that passed;
//! - when a round fails, the numbers of the reader at that moment, and which listed answers
//!   never came;
//! - once in a run of the target and before the first round of the swap case that runs first,
//!   the line of the system. On Linux: `platform_attempt: the system: linux, kernel <release>;
//!   processors <n>; the folder of a round <path>; its mount <mount point>, type <file system
//!   type>, options <options>`. On macOS: `platform_attempt: the system: macos, version
//!   <version>, build <build>; processors <n>; the folder of a round <path>`. The path is the
//!   folder without its links. What cannot be read is written as its error, and no verdict
//!   depends on the line.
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

/// The rounds of a case on Linux.
pub const ROUNDS_ON_LINUX: u64 = 20;

/// The rounds of a case on macOS.
pub const ROUNDS_ON_MACOS: u64 = 5;

/// The floor of calls of a round of the cases 20 to 24.
pub const CALLS: u64 = 10_000;

/// The floor of calls of a round of the cases 25 and 26, whose call is some fifteen times
/// longer.
pub const LONG_CALLS: u64 = 2_000;

/// The floor of moves of a round, in every case.
pub const MOVES: u64 = 1_000;

/// The moves of one burst.
pub const BURST: u64 = 1_001;

/// The calls that must return before a swapper ends a rest.
const CALLS_OF_A_REST: u64 = 2;

/// The most listed answers of a case.
const MOST_ANSWERS: usize = 3;

/// The text of Linux with the release of the kernel.
const KERNEL_RELEASE: &str = "/proc/sys/kernel/osrelease";

/// The text of macOS with the version and the build of the system.
const SYSTEM_VERSION: &str = "/System/Library/CoreServices/SystemVersion.plist";

/// The one lock of the target: the swap case that holds it is the one that runs.
static TURN: Mutex<()> = Mutex::new(());

/// Whether this run of the target has written the line of the system.
static SYSTEM_WRITTEN: AtomicBool = AtomicBool::new(false);

/// One move of a cycle: `put(name, text)`.
pub struct Put {
    /// The name that gets the new link.
    pub name: String,
    /// The text of the new link, exactly as the case writes it.
    pub text: String,
}

impl Put {
    pub fn new(name: &str, text: &str) -> Put {
        Put {
            name: name.to_owned(),
            text: text.to_owned(),
        }
    }
}

/// How the swapper of a round spaces its moves (T5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// [`BURST`] moves as fast as it can, then a rest until two calls more have returned.
    Bursts,
    /// A rest after every move (case 24).
    Paced,
}

/// What one call of the reader gave (T6).
pub enum Said {
    /// The attempt held, and this is its answer, as a text.
    Answer(String),
    /// A question answered `OutOfDate`, or `holds` was false, whatever came before.
    OutOfDate,
    /// The attempt held and a step was not what it must be, or a question gave another error.
    NotAllowed(String),
}

/// The call of the reader: it makes the call of the case once, one attempt from its `new` to
/// its `holds`, and says what that gave.
pub type Call = Box<dyn FnMut() -> Said + Send>;

/// What a case allows, as texts for its lines and its messages.
#[derive(Clone, Copy)]
pub struct Allowed {
    /// The number of the test case.
    pub case: u32,
    /// The listed answers, in the order of the row. At most three.
    pub answers: &'static [&'static str],
    /// The answers that are a mix: an answer that no state of the tree gives.
    pub mixes: &'static [&'static str],
    /// Whether the mix is counted as an allowed answer: in the cases 25 and 26, on a volume
    /// that gives a file number again, and nowhere else.
    pub mix_counts: bool,
    /// How many different listed answers a round must see.
    pub to_see: usize,
    /// Whether a call that is out of date may follow one that was: in every case but 24.
    pub twice_out_of_date: bool,
}

impl Allowed {
    /// The allowed answers, as one text.
    fn text(&self) -> String {
        let mut text = self.answers.join("; ");
        if self.mix_counts {
            text.push_str("; the mix, which is counted");
        }
        text.push_str(if self.twice_out_of_date {
            "; out of date"
        } else {
            "; out of date, but not in two calls in a row"
        });
        text
    }
}

/// What a case asks of a round.
pub struct Plan {
    /// The temporary folder of the round, in which the case has made its entries.
    pub folder: Folder,
    /// The moves of one cycle, in their order.
    pub cycle: Vec<Put>,
    /// How the swapper spaces its moves.
    pub pace: Pace,
    /// The floor of calls.
    pub calls_floor: u64,
    pub call: Call,
}

/// The counts of the answers of a round, or their sums over rounds.
#[derive(Clone, Copy, Default)]
struct Times {
    /// How often each listed answer came, in the order of the row.
    answers: [u64; MOST_ANSWERS],
    /// How often the mix came where it is counted.
    mix: u64,
    /// How often a call was out of date.
    out_of_date: u64,
}

/// The numbers of a round, which the test and the swapper can read at any time.
struct Numbers {
    /// The calls of the reader that have returned.
    calls: AtomicU64,
    /// The moves of the swapper.
    moves: AtomicU64,
    /// How often each listed answer came.
    answers: [AtomicU64; MOST_ANSWERS],
    /// How often the mix came where it is counted.
    mix: AtomicU64,
    /// How often a call was out of date.
    out_of_date: AtomicU64,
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
            answers: [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)],
            mix: AtomicU64::new(0),
            out_of_date: AtomicU64::new(0),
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

    fn times(&self) -> Times {
        let mut times = Times::default();
        for (count, answer) in times.answers.iter_mut().zip(&self.answers) {
            *count = answer.load(Ordering::SeqCst);
        }
        times.mix = self.mix.load(Ordering::SeqCst);
        times.out_of_date = self.out_of_date.load(Ordering::SeqCst);
        times
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn swapper_ended(&self) -> bool {
        self.swapper_ended.load(Ordering::SeqCst)
    }

    /// How many different listed answers came at least once. The mix and out of date are not
    /// among them.
    fn seen(&self) -> usize {
        self.answers
            .iter()
            .filter(|answer| answer.load(Ordering::SeqCst) > 0)
            .count()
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
    /// The floors of calls and of moves were reached and the answers were seen.
    Floors,
}

/// The numbers of one round that passed.
struct Counts {
    calls: u64,
    moves: u64,
    times: Times,
}

/// The rounds of a case on the system that runs the tests.
pub fn rounds_of_a_case() -> u64 {
    match Platform::current() {
        Platform::Linux => ROUNDS_ON_LINUX,
        Platform::Macos => ROUNDS_ON_MACOS,
    }
}

/// The numbers of the reader as the lines of a case write them: the calls, the moves, the
/// count of each listed answer in the order of its row, the count of the mix where the case
/// counts it, and the count of out of date.
fn numbers_text(allowed: &Allowed, calls: u64, moves: u64, times: &Times) -> String {
    let mut text = format!("{calls} calls returned, {moves} moves");
    for (answer, count) in allowed.answers.iter().zip(times.answers) {
        text.push_str(&format!(", {count} times {answer}"));
    }
    if allowed.mix_counts {
        text.push_str(&format!(", {} times the mix", times.mix));
    }
    text.push_str(&format!(", {} times out of date", times.out_of_date));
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
    times: Times,
}

impl Drop for Passed {
    fn drop(&mut self) {
        let line = format!(
            "platform_attempt: case {}: {} of {} rounds passed; the numbers of the reader: {}\n",
            self.allowed.case,
            self.rounds,
            self.of,
            numbers_text(&self.allowed, self.calls, self.moves, &self.times)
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
    assert!(
        allowed.answers.len() <= MOST_ANSWERS && allowed.to_see <= allowed.answers.len(),
        "case {}: a fault of the test: {} listed answers, of which a round must see {}",
        allowed.case,
        allowed.answers.len(),
        allowed.to_see
    );
    // Taken before the first round and held until the last one has ended. A case that failed
    // while it held the lock has poisoned it, and the next case takes it all the same.
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut passed = Passed {
        allowed,
        of: rounds_of_a_case(),
        rounds: 0,
        calls: 0,
        moves: 0,
        times: Times::default(),
    };
    for number in 1..=passed.of {
        let counts = round(allowed, number, one_round(number));
        passed.rounds += 1;
        passed.calls += counts.calls;
        passed.moves += counts.moves;
        for (sum, count) in passed.times.answers.iter_mut().zip(counts.times.answers) {
            *sum += count;
        }
        passed.times.mix += counts.times.mix;
        passed.times.out_of_date += counts.times.out_of_date;
    }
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
/// mount point, its file system type and its options.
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
                    "{}, type {}, options {}",
                    mount.point, mount.kind, mount.options
                )
            },
        )
    });
    format!(
        "platform_attempt: the system: linux, kernel {}; processors {}; the folder of a round \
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
        "platform_attempt: the system: macos, version {version}, build {build}; processors {}; \
         the folder of a round {folder}\n",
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
            "platform_attempt: case {case}: round {number} failed; the numbers of the reader: \
             {}; the floors of the round are {} calls, {MOVES} moves and {} different answers",
            numbers_text(
                &self.allowed,
                self.numbers.calls(),
                self.numbers.moves(),
                &times
            ),
            self.calls_floor,
            self.allowed.to_see
        )];
        if self.numbers.seen() < self.allowed.to_see {
            for (answer, count) in self.allowed.answers.iter().zip(times.answers) {
                if count == 0 {
                    lines.push(format!(
                        "platform_attempt: case {case}: the answer {answer} never came"
                    ));
                }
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
                    "platform_attempt: case {}: the swapper did not end after it was told to \
                     stop; it is not joined and ends with the test process",
                    self.allowed.case
                );
            }
        }
    }
}

/// One `put` of the swapper: a new link under the spare name, renamed over the name.
fn make(put: &Put, spare: &str) -> Result<(), String> {
    std::os::unix::fs::symlink(&put.text, spare).map_err(|error| {
        format!(
            "cannot make the symbolic link {spare:?} with the text {:?}: {error}",
            put.text
        )
    })?;
    fs::rename(spare, &put.name)
        .map_err(|error| format!("cannot rename {spare:?} to {:?}: {error}", put.name))
}

/// The rest of a swapper: it reads the count of calls that have returned and waits until two
/// calls more have returned, or until it is told to stop. `false` when it was told to stop.
fn rest(numbers: &Numbers) -> bool {
    let returned = numbers.calls();
    while numbers.calls() < returned + CALLS_OF_A_REST {
        if numbers.stopped() {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

/// The swapper: the moves of the cycle in their order, again and again, until the flag tells
/// it to stop. In bursts it rests after every 1 001st move, and paced after every move. When
/// a step fails, it ends and keeps the error with the step.
fn swap_until_stopped(cycle: &[Put], pace: Pace, numbers: &Numbers) -> Result<(), String> {
    let spares: Vec<String> = cycle
        .iter()
        .map(|put| format!("{}.next", put.name))
        .collect();
    let mut since_the_rest = 0;
    for (put, spare) in cycle.iter().zip(&spares).cycle() {
        if numbers.stopped() {
            return Ok(());
        }
        make(put, spare)?;
        numbers.moves.fetch_add(1, Ordering::SeqCst);
        since_the_rest += 1;
        let rests = match pace {
            Pace::Bursts => since_the_rest == BURST,
            Pace::Paced => true,
        };
        if rests {
            since_the_rest = 0;
            if !rest(numbers) {
                return Ok(());
            }
        }
    }
    Err("the plan of the round has no move".to_owned())
}

/// The reader: the call of the case again and again, until one of its three ends.
fn read_until_done(
    mut call: Call,
    allowed: Allowed,
    calls_floor: u64,
    numbers: &Numbers,
) -> Outcome {
    let mut the_last_was_out_of_date = false;
    loop {
        let said = call();
        let returned = numbers.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let out_of_date = matches!(said, Said::OutOfDate);
        match said {
            Said::Answer(answer) => {
                if let Some(index) = allowed.answers.iter().position(|listed| *listed == answer) {
                    numbers.answers[index].fetch_add(1, Ordering::SeqCst);
                } else if allowed.mixes.contains(&answer.as_str()) {
                    if !allowed.mix_counts {
                        return Outcome::NotAllowed {
                            call: returned,
                            answer: format!(
                                "the mix {answer}, of an attempt that held: an answer that no \
                                 state of the tree gives"
                            ),
                        };
                    }
                    numbers.mix.fetch_add(1, Ordering::SeqCst);
                } else {
                    return Outcome::NotAllowed {
                        call: returned,
                        answer: format!("{answer}, of an attempt that held"),
                    };
                }
            }
            Said::OutOfDate => {
                if the_last_was_out_of_date && !allowed.twice_out_of_date {
                    return Outcome::NotAllowed {
                        call: returned,
                        answer: format!(
                            "two calls in a row that were out of date, the calls {} and \
                             {returned}: one move cost more than one attempt",
                            returned - 1
                        ),
                    };
                }
                numbers.out_of_date.fetch_add(1, Ordering::SeqCst);
            }
            Said::NotAllowed(answer) => {
                return Outcome::NotAllowed {
                    call: returned,
                    answer,
                };
            }
        }
        the_last_was_out_of_date = out_of_date;
        if numbers.swapper_ended() {
            return Outcome::SwapperEnded;
        }
        if returned >= calls_floor && numbers.moves() >= MOVES && numbers.seen() >= allowed.to_see {
            return Outcome::Floors;
        }
    }
}

/// Fails the test unless every name of the plan is a symbolic link, which the case makes
/// itself before the round starts.
fn expect_the_links(case: u32, number: u64, cycle: &[Put]) {
    assert!(
        !cycle.is_empty(),
        "case {case}, round {number}: a fault of the test: the plan of the round has no move"
    );
    for put in cycle {
        let name = &put.name;
        match fs::symlink_metadata(name) {
            Ok(about) if about.file_type().is_symlink() => {}
            Ok(_) => panic!(
                "case {case}, round {number}: the start of the round: the name {name:?} is no \
                 symbolic link, and the case makes a link there before the round starts"
            ),
            Err(error) => panic!(
                "case {case}, round {number}: the start of the round: the name {name:?} is not \
                 there, and the case makes a link there before the round starts: {error}"
            ),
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
        cycle,
        pace,
        calls_floor,
        call,
    } = plan;
    write_the_system(&folder);
    expect_the_links(case, number, &cycle);

    let numbers = Arc::new(Numbers::new());

    let swapper = {
        let numbers = Arc::clone(&numbers);
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&cycle, pace, &numbers)
        })
    };
    // From here on the guard stops the swapper before the folder is removed, whatever fails.
    let mut round = Round {
        allowed,
        number,
        calls_floor,
        numbers: Arc::clone(&numbers),
        swapper: Some(swapper),
        _folder: folder,
    };

    let (sender, receiver) = channel::<Outcome>();
    std::thread::spawn(move || {
        let outcome = read_until_done(call, allowed, calls_floor, &numbers);
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(outcome);
    });

    let what = format!(
        "case {case}, round {number}: the reader of the swap to end; it does not end when a call \
         never returns, and when it never sees the answers that the round waits for"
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
