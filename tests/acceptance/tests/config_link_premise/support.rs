//! The swap of the three cases: a name that one thread gives to two symbolic links in turn, by
//! renames, while another thread asks the system about it again and again (specification, Q4
//! and Q5, and T4).
//!
//! It has the form that 137 settled for a swap case, in a module of its own, because test
//! targets share no code. Against the swap of `config_links` it differs in four things: the
//! rounds are 4 on both systems, the floors are the same for every case, no swapper is paced,
//! and the line of a case has the sums over the rounds that ran, the failed one among them.
//!
//! - *The cases take turns.* [`rounds`] takes the one lock of the target before the first
//!   round of a case and holds it until its last round has ended, so at most one case runs at
//!   a time, with its reader and its swapper, also while the test runner starts the cases side
//!   by side. A lock that a failed case left poisoned is taken all the same.
//! - *A round* has a temporary folder, entries, threads and a wait of its own. The first
//!   round that fails fails the case.
//! - *The name* is the entry that is replaced. At the start of a round it is a link with the
//!   first text of the case, which the case has made itself.
//! - *A move* puts a link with the other text under the name: the swapper makes it under the
//!   spare name `<name>.next`, in the same folder, and renames that over the name, so the name
//!   is a symbolic link at every moment. The moves take the second text and the first in turn.
//!   After the rename the swapper adds 1 to the moves. It is not paced: it makes its moves as
//!   fast as the system lets it, until it is told to stop.
//! - *The reader* makes the call of the case again and again. A call judges every answer of
//!   the system at once, counts it, and says what it was: the first or the second of the two
//!   answers that tell that the swap was seen, neither, or an answer that fails the case. The
//!   reader ends at the first of: an answer that fails the case, which it keeps as a text with
//!   the number of the call; the swapper has ended; or [`CALLS`] calls, [`MOVES`] moves and
//!   each of the two answers seen at least once. It is never joined: a call that never
//!   returned would hold the join, and the thread ends with the test process.
//! - The test waits for the reader with `wait_for`, then sets the stop flag, waits with
//!   `wait_for` for the mark that the swapper thread leaves when it ends, and only then joins
//!   it. So the watchdog covers the end of the swapper too, and no join can hold a test. A
//!   guard does the same also when the test fails, and only then is the temporary folder
//!   removed.
//!
//! **No case passes by counting.** A round ends only on its two floors and when both answers
//! were seen; a round that does not get there is ended by the watchdog of `wait_for` and
//! fails. A case that cannot make its entries fails with a message that names what it could
//! not make. There is no way through this module by which a case passes without having asked
//! the system under a swap that it saw.
//!
//! What is written, always directly to `std::io::stderr()`, which the test runner does not
//! hold back for a passing test:
//!
//! - once in a run of the target, before the first round of the case that runs first, the
//!   line of the system (Q6);
//! - one line for a case when it ends, by passing or by a round that fails, with one write:
//!   `config_link_premise: case N: P of 4 rounds passed; C calls, M moves, ` and the numbers
//!   of the case (Q5), as sums over the rounds that ran. The largest count of questions
//!   without a text in one call is the largest of those rounds, and the first answer of the
//!   class “anything else” is the first of the first round that had one;
//! - when a round fails, and only then, one line more with the numbers of that round alone
//!   and, when one of the two answers never came, that the swap was not seen. A run that
//!   passes has the line of the system and the three lines of the cases, and no other.
//!
//! **A failure that names an answer is never flaky and is never run again.** Only the
//! watchdog ending a round without an answer may be a machine too slow for the floors, and
//! the line of that round says so.
//!
//! Nothing here sleeps or reads the time, and nothing asserts how long a round takes. Outside
//! the temporary folders the module reads one file, for the line of the system: on macOS the
//! one that [`MACOS_VERSION`] names, on Linux the one that [`KERNEL_RELEASE`] names.

use std::fs;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use pero_acceptance::wait_for;
use pero_platform::Platform;
use tempfile::TempDir;

/// The rounds of a case, on both systems (Q4).
pub const ROUNDS: u64 = 4;

/// The floor of calls of a round (Q4).
pub const CALLS: u64 = 200_000;

/// The floor of moves of a round (Q4).
pub const MOVES: u64 = 2_000;

/// How many kinds of answer a case can count.
pub const KINDS: usize = 5;

/// The file of macOS with the version and the build of the system, read as text (Q6).
const MACOS_VERSION: &str = "/System/Library/CoreServices/SystemVersion.plist";

/// The file of Linux with the release of the kernel (Q6).
const KERNEL_RELEASE: &str = "/proc/sys/kernel/osrelease";

/// What the line of the system writes for a thing that cannot be read (Q6).
const UNKNOWN: &str = "unknown";

/// The one lock of the target: the case that holds it is the one that runs.
static TURN: Mutex<()> = Mutex::new(());

/// Whether this run of the target has written the line of the system.
static SYSTEM_WRITTEN: AtomicBool = AtomicBool::new(false);

// ---------------------------------------------------------------------------------------------
// What a case gives
// ---------------------------------------------------------------------------------------------

/// A case, as the texts of its lines and its messages.
#[derive(Clone, Copy)]
pub struct Case {
    /// The number of the test case.
    pub number: u32,
    /// The two answers that tell that the swap was seen, in words.
    pub both: [&'static str; 2],
    /// The numbers of the case as its line writes them behind the calls and the moves.
    pub numbers: fn(&Sums) -> String,
}

/// What a call of the reader says about itself, after it has judged and counted every answer
/// that the system gave it.
pub enum Answer {
    /// The first of the two answers that tell that the swap was seen.
    First,
    /// The second of them.
    Second,
    /// An answer that the case counts and does not wait for.
    Neither,
    /// An answer that fails the case, in words that name it.
    Fails(String),
}

/// The call of the reader: it asks the system what the case asks, judges every answer when it
/// comes and counts it.
pub type Call = Box<dyn FnMut(&Counts) -> Answer + Send>;

/// What a case asks of a round.
pub struct Plan {
    /// The temporary folder of the round, in which the case has made its entries.
    pub folder: TempDir,
    /// The entry that is replaced. The case has made the link with the first text there.
    pub name: PathBuf,
    /// The two texts of the link: the one that it has at the start of the round, and the
    /// other.
    pub texts: [&'static str; 2],
    pub call: Call,
}

/// What the calls of one round counted, beside the calls themselves. What a kind is, is the
/// matter of the case.
pub struct Counts {
    /// How often each kind of answer came.
    times: [AtomicU64; KINDS],
    /// The largest number that a call gave to [`Counts::at_most`].
    most: AtomicU64,
    /// The first text that a call gave to [`Counts::keep_the_first`].
    first: Mutex<Option<String>>,
}

impl Counts {
    fn new() -> Counts {
        Counts {
            times: [const { AtomicU64::new(0) }; KINDS],
            most: AtomicU64::new(0),
            first: Mutex::new(None),
        }
    }

    /// One answer more of this kind.
    pub fn add(&self, kind: usize) {
        self.times[kind].fetch_add(1, Ordering::SeqCst);
    }

    /// Keeps the number when it is larger than every one before it.
    pub fn at_most(&self, number: u64) {
        self.most.fetch_max(number, Ordering::SeqCst);
    }

    /// Keeps the text of an answer when no call of the round kept one before.
    pub fn keep_the_first(&self, answer: impl FnOnce() -> String) {
        let mut first = self.first.lock().unwrap_or_else(PoisonError::into_inner);
        if first.is_none() {
            *first = Some(answer());
        }
    }
}

/// The numbers of a case over the rounds that ran, or of one round alone.
#[derive(Default)]
pub struct Sums {
    /// The rounds that passed.
    pub rounds: u64,
    /// The calls of the reader.
    pub calls: u64,
    /// The moves of the swapper.
    pub moves: u64,
    /// How often each kind of answer came.
    pub times: [u64; KINDS],
    /// The largest number that a call gave to [`Counts::at_most`].
    pub most: u64,
    /// The first text that a call gave to [`Counts::keep_the_first`].
    pub first: Option<String>,
}

impl Sums {
    /// Adds the numbers of one round.
    fn add(&mut self, round: Sums) {
        self.rounds += round.rounds;
        self.calls += round.calls;
        self.moves += round.moves;
        for (sum, times) in self.times.iter_mut().zip(round.times) {
            *sum += times;
        }
        self.most = self.most.max(round.most);
        if self.first.is_none() {
            self.first = round.first;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Entries
// ---------------------------------------------------------------------------------------------

/// A new temporary folder of a round. It is removed, with everything in it, when the value is
/// dropped.
pub fn folder() -> TempDir {
    match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    }
}

/// Creates the folder `path`.
pub fn dir(path: &Path) {
    if let Err(error) = fs::create_dir(path) {
        panic!("cannot create the folder {path:?}: {error}");
    }
}

/// Creates the file `path` with these bytes.
pub fn file(path: &Path, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path:?}: {error}");
    }
}

/// `link(a, t)` of the test cases: a symbolic link at `path` with the text `text`, used
/// exactly as the case writes it.
pub fn link(path: &Path, text: &str) {
    if let Err(error) = std::os::unix::fs::symlink(text, path) {
        panic!("cannot make the symbolic link {path:?} with the text {text:?}: {error}");
    }
}

// ---------------------------------------------------------------------------------------------
// The line of the system
// ---------------------------------------------------------------------------------------------

/// Once in a run of the target, writes [`system_line`] directly to `std::io::stderr()`. It is
/// called under the lock of the target, before the first round of a case, so it is written
/// before the first line of a case.
fn write_the_system() {
    if SYSTEM_WRITTEN.swap(true, Ordering::SeqCst) {
        return;
    }
    let (name, version, build) = match Platform::current() {
        Platform::Macos => {
            let text = fs::read_to_string(MACOS_VERSION).ok();
            let of = |key: &str| {
                text.as_deref()
                    .and_then(|text| string_after_key(text, key))
                    .and_then(one_line)
                    .map_or_else(|| UNKNOWN.to_owned(), str::to_owned)
            };
            ("macos", of("ProductVersion"), of("ProductBuildVersion"))
        }
        Platform::Linux => {
            let text = fs::read_to_string(KERNEL_RELEASE).ok();
            let release = text
                .as_deref()
                .map(|text| text.strip_suffix('\n').unwrap_or(text))
                .and_then(one_line)
                .map_or_else(|| UNKNOWN.to_owned(), str::to_owned);
            ("linux", release, "-".to_owned())
        }
    };
    let processors = std::thread::available_parallelism()
        .map_or_else(|_| UNKNOWN.to_owned(), |number| number.get().to_string());
    let line = system_line(name, &version, &build, &processors);
    let _ = io::stderr().write_all(line.as_bytes());
}

/// The line of the system (Q6). No verdict depends on it.
fn system_line(name: &str, version: &str, build: &str, processors: &str) -> String {
    format!(
        "config_link_premise: system {name}, version {version}, build {build}, {processors} \
         processors\n"
    )
}

/// The text of the `<string>` element that follows the key `key` in the text of a property
/// list: what stands between `<string>` and `</string>`, when nothing but white space stands
/// between the end of the key and that element.
fn string_after_key<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let (_, behind) = text.split_once(&format!("<key>{key}</key>"))?;
    let behind = behind.trim_start().strip_prefix("<string>")?;
    let (value, _) = behind.split_once("</string>")?;
    Some(value)
}

/// A text that can stand in a line: not empty and without a control character. Anything else
/// counts as not read.
fn one_line(text: &str) -> Option<&str> {
    (!text.is_empty() && !text.chars().any(char::is_control)).then_some(text)
}

// ---------------------------------------------------------------------------------------------
// The rounds
// ---------------------------------------------------------------------------------------------

/// The numbers of a round, which the test and the two threads can read at any time.
struct Numbers {
    /// The calls of the reader that have returned.
    calls: AtomicU64,
    /// The moves of the swapper.
    moves: AtomicU64,
    /// What the calls counted.
    counts: Counts,
    /// Whether the first and the second answer of [`Case::both`] came.
    seen: [AtomicBool; 2],
    /// Tells the swapper to stop.
    stop: AtomicBool,
    /// Set when the swapper thread ends, in whatever way.
    swapper_ended: AtomicBool,
}

impl Numbers {
    fn new() -> Numbers {
        Numbers {
            calls: AtomicU64::new(0),
            moves: AtomicU64::new(0),
            counts: Counts::new(),
            seen: [AtomicBool::new(false), AtomicBool::new(false)],
            stop: AtomicBool::new(false),
            swapper_ended: AtomicBool::new(false),
        }
    }

    fn moves(&self) -> u64 {
        self.moves.load(Ordering::SeqCst)
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn swapper_ended(&self) -> bool {
        self.swapper_ended.load(Ordering::SeqCst)
    }

    fn seen(&self, index: usize) -> bool {
        self.seen[index].load(Ordering::SeqCst)
    }

    /// The numbers of the round at this moment.
    fn sums(&self, passed: bool) -> Sums {
        let counts = &self.counts;
        Sums {
            rounds: u64::from(passed),
            calls: self.calls.load(Ordering::SeqCst),
            moves: self.moves(),
            times: std::array::from_fn(|kind| counts.times[kind].load(Ordering::SeqCst)),
            most: counts.most.load(Ordering::SeqCst),
            first: counts
                .first
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
        }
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
    /// An answer that fails the case, with the number of the call.
    Fails { call: u64, answer: String },
    /// The swapper had ended.
    SwapperEnded,
    /// The floors of calls and of moves were reached and the swap was seen.
    Floors,
}

/// The sums of a case over the rounds that ran. Dropping it writes the one line of the case:
/// when the case has passed, and also while a round fails.
struct Line {
    case: Case,
    sums: Sums,
}

impl Drop for Line {
    fn drop(&mut self) {
        let line = format!(
            "config_link_premise: case {}: {} of {ROUNDS} rounds passed; {} calls, {} moves, {}\n",
            self.case.number,
            self.sums.rounds,
            self.sums.calls,
            self.sums.moves,
            (self.case.numbers)(&self.sums)
        );
        // One write, so that no other output lands inside the line. No panic here: the value
        // may be dropped while a failed test unwinds.
        let _ = io::stderr().write_all(line.as_bytes());
    }
}

/// A case: its rounds, one after the other, under the lock of the target. `one_round` makes
/// the temporary folder and the entries of a round and returns what the round is to do.
pub fn rounds(case: Case, mut one_round: impl FnMut() -> Plan) {
    // Taken before the first round and held until the last one has ended. A case that failed
    // while it held the lock has poisoned it, and the next case takes it all the same.
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    write_the_system();
    // Dropped before the lock is given back, so the line of a case is written in its turn.
    let mut line = Line {
        case,
        sums: Sums::default(),
    };
    for number in 1..=ROUNDS {
        round(case, number, one_round(), &mut line.sums);
    }
}

/// The guard of a round. Dropping it stops the swapper as [`Round::stop_swapper`] does and
/// adds the numbers of the round to the sums of the case, whether the round passed or not;
/// for a round that did not pass it then writes the numbers of the round to standard error.
/// The temporary folder is a field, so it is removed only after that.
struct Round<'a> {
    case: Case,
    number: u64,
    numbers: Arc<Numbers>,
    swapper: Option<JoinHandle<Result<(), String>>>,
    /// The sums of the case.
    sums: &'a mut Sums,
    /// Set when the round has passed.
    passed: bool,
    /// Dropped after `Drop::drop` of the round has stopped the swapper.
    _folder: TempDir,
}

impl Round<'_> {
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
            self.case.number, self.number
        );
        wait_for(&what, || self.numbers.swapper_ended().then_some(()));
        Some(match swapper.join() {
            Ok(result) => result,
            Err(_) => Err("the swapper thread panicked".to_owned()),
        })
    }

    /// The line of a round that did not pass: its own numbers, its floors, and what of the
    /// swap was not seen.
    fn failed_line(&self, of_the_round: &Sums) -> String {
        let mut line = format!(
            "config_link_premise: case {}: round {} failed; the numbers of this round alone: {} \
             calls, {} moves, {}; a round ends at {CALLS} calls and {MOVES} moves when the reader \
             has seen both {} and {}",
            self.case.number,
            self.number,
            of_the_round.calls,
            of_the_round.moves,
            (self.case.numbers)(of_the_round),
            self.case.both[0],
            self.case.both[1],
        );
        for (index, answer) in self.case.both.into_iter().enumerate() {
            if !self.numbers.seen(index) {
                line.push_str(&format!("; the swap was not seen: no call got {answer}"));
            }
        }
        line.push('\n');
        line
    }
}

impl Drop for Round<'_> {
    fn drop(&mut self) {
        // No panic leaves this function: the round may be dropped while a failed test
        // unwinds, and the watchdog of the wait for the swapper is a panic.
        let stopped = catch_unwind(AssertUnwindSafe(|| self.stop_swapper()));
        // The reader of a round that passed, or that failed by an answer, has ended. The
        // reader of a round that the watchdog ended may be in a call still: its numbers are
        // those of this moment.
        let of_the_round = self.numbers.sums(self.passed);
        if !self.passed {
            let mut lines = self.failed_line(&of_the_round);
            if stopped.is_err() {
                lines.push_str(&format!(
                    "config_link_premise: case {}: the swapper did not end after it was told to \
                     stop; it is not joined and ends with the test process\n",
                    self.case.number
                ));
            }
            let _ = io::stderr().write_all(lines.as_bytes());
        }
        self.sums.add(of_the_round);
    }
}

/// The spare name of a move: `<name>.next`, in the folder of the name.
fn spare_of(name: &Path) -> PathBuf {
    let mut spare = name.as_os_str().to_owned();
    spare.push(".next");
    PathBuf::from(spare)
}

/// The swapper: moves, for the second text and for the first in turn, until the flag tells
/// it to stop. When a step fails, it ends and keeps the error with the step.
fn swap_until_stopped(
    name: &Path,
    spare: &Path,
    texts: [&str; 2],
    numbers: &Numbers,
) -> Result<(), String> {
    loop {
        for text in [texts[1], texts[0]] {
            if numbers.stopped() {
                return Ok(());
            }
            std::os::unix::fs::symlink(text, spare).map_err(|error| {
                format!("cannot make the symbolic link {spare:?} with the text {text:?}: {error}")
            })?;
            fs::rename(spare, name)
                .map_err(|error| format!("cannot rename {spare:?} to {name:?}: {error}"))?;
            numbers.moves.fetch_add(1, Ordering::SeqCst);
        }
    }
}

/// The reader: the call of the case again and again, until one of its three ends.
fn read_until_done(mut call: Call, numbers: &Numbers) -> Outcome {
    loop {
        let answer = call(&numbers.counts);
        let made = numbers.calls.fetch_add(1, Ordering::SeqCst) + 1;
        match answer {
            Answer::First => numbers.seen[0].store(true, Ordering::SeqCst),
            Answer::Second => numbers.seen[1].store(true, Ordering::SeqCst),
            Answer::Neither => {}
            Answer::Fails(answer) => return Outcome::Fails { call: made, answer },
        }
        if numbers.swapper_ended() {
            return Outcome::SwapperEnded;
        }
        if made >= CALLS && numbers.moves() >= MOVES && numbers.seen(0) && numbers.seen(1) {
            return Outcome::Floors;
        }
    }
}

/// Runs one round and fails the test unless the reader ended by its floors and the swapper
/// ran to its end without an error. The numbers of the round go into `sums` in either case.
/// The temporary folder is removed when the round is over, after the swapper has ended.
fn round(case: Case, number: u64, plan: Plan, sums: &mut Sums) {
    let n = case.number;
    let Plan {
        folder,
        name,
        texts,
        call,
    } = plan;
    match fs::symlink_metadata(&name) {
        Ok(about) if about.file_type().is_symlink() => {}
        Ok(_) => panic!(
            "case {n}, round {number}: the start of the round: the name {name:?} is no symbolic \
             link, and the case makes the link with the first text there before the round starts"
        ),
        Err(error) => panic!(
            "case {n}, round {number}: the start of the round: the name {name:?} is not there, \
             and the case makes the link with the first text there before the round starts: \
             {error}"
        ),
    }
    let spare = spare_of(&name);

    let numbers = Arc::new(Numbers::new());
    let swapper = {
        let numbers = Arc::clone(&numbers);
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&name, &spare, texts, &numbers)
        })
    };
    // From here on the guard stops the swapper before the folder is removed, whatever fails,
    // and the numbers of the round reach the line of the case.
    let mut round = Round {
        case,
        number,
        numbers: Arc::clone(&numbers),
        swapper: Some(swapper),
        sums,
        passed: false,
        _folder: folder,
    };

    let (sender, receiver) = channel::<Outcome>();
    std::thread::spawn(move || {
        let outcome = read_until_done(call, &numbers);
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(outcome);
    });

    let what = format!(
        "case {n}, round {number}: the reader of the swap to end, at {CALLS} calls and {MOVES} \
         moves and when it has seen both {} and {}; it does not end when a call never returns, \
         when the machine is too slow for the floors, and when the swap was not seen",
        case.both[0], case.both[1]
    );
    let outcome = wait_for(&what, || match receiver.try_recv() {
        Ok(outcome) => Some(outcome),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            panic!(
                "case {n}, round {number}: the reader thread ended without a result: it panicked"
            )
        }
    });
    let swapped = round.stop_swapper();

    match (outcome, swapped) {
        (Outcome::Fails { call, answer }, _) => panic!(
            "case {n}, round {number}: call {call} of the reader: {answer}. This failure names \
             an answer: it is never flaky and is never run again"
        ),
        (_, Some(Err(error))) => {
            panic!("case {n}, round {number}: the swapper ended with an error: {error}")
        }
        (Outcome::SwapperEnded, _) => {
            panic!("case {n}, round {number}: the swapper ended before the reader")
        }
        (Outcome::Floors, None) => {
            panic!("case {n}, round {number}: the swapper was stopped twice")
        }
        (Outcome::Floors, Some(Ok(()))) => round.passed = true,
    }
}
