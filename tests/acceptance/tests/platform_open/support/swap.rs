//! “The swap” of the test cases 24, 25, 43 and 44: a name that a thread gives to one of two
//! entries in turn, while another thread calls the function under test again and again.
//!
//! One round, as the convention of `test-cases.md` has it:
//!
//! - At the start `t/p` is `other`, brought under the name as the case says: by a symbolic
//!   link, or by a hard link, so that the name is the entry itself.
//! - The swapper makes `t/next` and renames it over `t/p`, first for `one` and then for
//!   `other`, until a flag tells it to stop, and counts its moves. A rename puts the new entry
//!   in the place of the old one in one step, so the name is one of the two at every moment.
//!   The entries themselves are never changed. What the system opens through a symbolic link
//!   that is being replaced is another matter: on Linux such a call was seen to be answered
//!   as a folder (task 026), and on macOS to be refused with an error of the system of the
//!   kind `InvalidInput` (task 034). So the cases 24 and 25, which move two links, allow the
//!   one answer on Linux and the other on macOS, and case 44 moves two hard links and allows
//!   no answer more anywhere.
//! - The reader calls `open_regular(t/p, …)` and decides for every answer at once whether the
//!   case allows it; for an `Ok` it reads the file through `take(64)` first. It ends at the
//!   first of: an answer that is not allowed; the swapper has ended; or all three of at least
//!   [`CALLS_FLOOR`] calls, at least the floor of moves of the case, and each of the answers
//!   (a) and (b) seen at least once.
//! - The test waits for the reader with `wait_for`, whose watchdog ends a round that never
//!   ends, with a message of its own. The reader is never joined: a function that waits in the
//!   open of a named pipe holds it for ever, and it ends with the test process.
//!
//! Two things are written on the word of design review 2 (its findings 1 and 2), beyond the
//! convention:
//!
//! - When a round fails, its output names for each of the three end conditions whether it was
//!   met, beside the numbers of the reader. “The swap was not seen” is still written when the
//!   count of (a) or of (b) is 0, and it says in the same line when the calls or the moves are
//!   below their floors, because then the count can be 0 for another reason: a call that did
//!   not return, or a machine too slow for the floors.
//! - The guard of a round sets the stop flag and joins the swapper, and only then is the
//!   temporary folder removed: [`Round`] owns the folder, and its `Drop` runs before its
//!   fields are dropped. The swapper never waits on anything, so the join cannot hold a test.
//!
//! A case is several rounds, one after the other, each in a temporary folder of its own and
//! with a wait of its own (task 026): [`rounds`] runs them and writes the numbers of the case
//! directly to standard error, so that the output of every run says how often each answer
//! came. On Linux, where one answer more is allowed, the first round of a run also writes one
//! line with what those numbers are read against: the kernel, the processors and the mount
//! that holds the folder of the round ([`system_line`]).
//!
//! Nothing here sleeps or reads the time, and nothing asserts how long a round takes.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{TryRecvError, channel};
use std::thread::JoinHandle;

use pero_acceptance::wait_for;
use pero_platform::{LastLink, OpenError, Platform, open_regular};
use tempfile::TempDir;

use super::{Answer, at};

/// The floor of calls of every round.
pub const CALLS_FLOOR: u64 = 20_000;

/// The rounds of a case on Linux, where an answer that comes once in many thousand calls was
/// seen and one run of the check has to show it.
pub const ROUNDS_ON_LINUX: u64 = 20;

/// The rounds of a case on macOS: more than one, so that every run walks from one round to
/// the next.
pub const ROUNDS_ON_MACOS: u64 = 2;

/// The text of Linux with the release of the kernel.
const KERNEL_RELEASE: &str = "/proc/sys/kernel/osrelease";

/// The text of Linux with the mounts that this process sees (proc(5), `mountinfo`).
const MOUNTS: &str = "/proc/self/mountinfo";

/// Whether this run of the target has written the line of the system.
static SYSTEM_WRITTEN: AtomicBool = AtomicBool::new(false);

/// How an entry comes under the name `t/p`.
pub enum Entry {
    /// `t/next` is a new symbolic link to the entry.
    Link(PathBuf),
    /// `t/next` is a new hard link of the entry, so that the name is the file itself: `one`
    /// of case 43 and both entries of case 44.
    HardLink(PathBuf),
}

impl Entry {
    /// Makes `next` for this entry.
    fn put(&self, next: &Path) -> Result<(), String> {
        match self {
            Entry::Link(entry) => std::os::unix::fs::symlink(entry, next).map_err(|error| {
                format!(
                    "cannot make the symbolic link {} to {}: {error}",
                    next.display(),
                    entry.display()
                )
            }),
            Entry::HardLink(entry) => fs::hard_link(entry, next).map_err(|error| {
                format!(
                    "cannot make the hard link {} of {}: {error}",
                    next.display(),
                    entry.display()
                )
            }),
        }
    }
}

/// What one call of the reader gave, with the file read.
pub enum Seen {
    /// `Ok`: the three values, and what `take(64)` read from the file.
    File {
        mode: u32,
        owner: u32,
        size: u64,
        bytes: io::Result<Vec<u8>>,
    },
    /// `Err`.
    Refused(OpenError),
}

impl Seen {
    fn of(answer: Answer) -> Seen {
        match answer {
            Ok(opened) => {
                let (mode, owner, size) = (opened.mode(), opened.owner(), opened.size());
                let mut read = Vec::new();
                let bytes = opened
                    .into_file()
                    .take(64)
                    .read_to_end(&mut read)
                    .map(|_| read);
                Seen::File {
                    mode,
                    owner,
                    size,
                    bytes,
                }
            }
            Err(error) => Seen::Refused(error),
        }
    }

    /// `Ok(m, o, s)` whose file gives exactly these bytes.
    pub fn is_file(&self, mode: u32, owner: u32, size: u64, content: &[u8]) -> bool {
        match self {
            Seen::File {
                mode: seen_mode,
                owner: seen_owner,
                size: seen_size,
                bytes: Ok(bytes),
            } => {
                (*seen_mode, *seen_owner, *seen_size) == (mode, owner, size)
                    && bytes.as_slice() == content
            }
            Seen::File { bytes: Err(_), .. } | Seen::Refused(_) => false,
        }
    }

    /// The error of an answer that is no `Ok`.
    pub fn refused(&self) -> Option<&OpenError> {
        match self {
            Seen::Refused(error) => Some(error),
            Seen::File { .. } => None,
        }
    }

    /// The answer as a text, for the message of a failing round.
    fn text(&self) -> String {
        match self {
            Seen::File {
                mode,
                owner,
                size,
                bytes: Ok(bytes),
            } => format!(
                "Ok with the mode {mode:04o}, the owner {owner} and the size {size}, whose file \
                 gives {} bytes: {:?}",
                bytes.len(),
                String::from_utf8_lossy(bytes)
            ),
            Seen::File {
                mode,
                owner,
                size,
                bytes: Err(error),
            } => format!(
                "Ok with the mode {mode:04o}, the owner {owner} and the size {size}, whose file \
                 cannot be read: {error:?}"
            ),
            Seen::Refused(error) => format!("{error:?}"),
        }
    }
}

/// Decides for one answer whether the case allows it: the index of the allowed answer in
/// `Plan::answers`, or `None`. The second argument is the name `t/p`, the path that the reader
/// gives to the function under test.
pub type Judge = Box<dyn Fn(&Seen, &Path) -> Option<usize> + Send>;

/// What a case asks of a round.
pub struct Plan {
    /// The number of the test case, for the messages.
    pub case: u32,
    /// What the reader calls with.
    pub last_link: LastLink,
    pub one: Entry,
    pub other: Entry,
    /// The floor of moves: 3 000 in the cases 24 and 25, 2 000 in case 43, 1 000 in case 44.
    pub moves_floor: u64,
    /// The allowed answers, as texts. The first two are the answers (a) and (b), which the
    /// reader must both have seen before it ends by its floors.
    pub answers: &'static [&'static str],
    pub judge: Judge,
}

/// The numbers of a round, which the test can read at any time.
struct Numbers {
    /// The calls of the reader that have returned.
    calls: AtomicU64,
    /// The renames of the swapper that have succeeded.
    moves: AtomicU64,
    /// How often each allowed answer came, in the order of `Plan::answers`.
    answers: Vec<AtomicU64>,
    /// Tells the swapper to stop.
    stop: AtomicBool,
    /// Set when the swapper thread ends, in whatever way.
    swapper_ended: AtomicBool,
}

impl Numbers {
    fn count(&self, index: usize) -> u64 {
        self.answers[index].load(Ordering::Relaxed)
    }

    fn seen_both(&self) -> bool {
        self.count(0) > 0 && self.count(1) > 0
    }
}

/// Sets `swapper_ended` when the swapper thread ends, also when it panics.
struct SwapperEnd(Arc<Numbers>);

impl Drop for SwapperEnd {
    fn drop(&mut self) {
        self.0.swapper_ended.store(true, Ordering::Relaxed);
    }
}

/// How the reader ended.
enum Outcome {
    /// An answer that the case does not allow, with the number of the call.
    NotAllowed { call: u64, answer: String },
    /// The swapper had ended.
    SwapperEnded,
    /// The floors of calls and of moves were reached and both entries were seen.
    Floors,
}

/// The numbers of the rounds of a case that passed.
pub struct Counts {
    case: u32,
    answers: &'static [&'static str],
    rounds: u64,
    calls: u64,
    moves: u64,
    /// How often each allowed answer came, in the order of `answers`.
    times: Vec<u64>,
}

impl Counts {
    fn add(&mut self, more: &Counts) {
        self.rounds += more.rounds;
        self.calls += more.calls;
        self.moves += more.moves;
        for (sum, times) in self.times.iter_mut().zip(&more.times) {
            *sum += times;
        }
    }
}

/// The rounds of a case on the system that runs the tests.
pub fn rounds_of_a_case() -> u64 {
    match Platform::current() {
        Platform::Linux => ROUNDS_ON_LINUX,
        Platform::Macos => ROUNDS_ON_MACOS,
    }
}

/// The numbers of the rounds of a case that have passed so far. Dropping it writes them in
/// one line directly to `std::io::stderr()`, which the test runner does not hold back for a
/// passing test: when the case has ended, and also while a later round fails.
struct Passed {
    of: u64,
    sum: Option<Counts>,
}

impl Drop for Passed {
    fn drop(&mut self) {
        let Some(sum) = &self.sum else {
            return;
        };
        let counts: Vec<String> = sum
            .answers
            .iter()
            .zip(&sum.times)
            .map(|(answer, times)| format!("{times} times {answer}"))
            .collect();
        let line = format!(
            "platform_open: case {}: {} of {} rounds passed; the numbers of the reader: {} calls \
             returned, {} moves, {}\n",
            sum.case,
            sum.rounds,
            self.of,
            sum.calls,
            sum.moves,
            counts.join(", ")
        );
        // One write, so that no other output lands inside the line. No panic here: the value
        // may be dropped while a failed test unwinds.
        let _ = io::stderr().write_all(line.as_bytes());
    }
}

/// A case: [`rounds_of_a_case`] rounds, one after the other. `one_round` makes the temporary
/// folder and the entries of the case and runs one [`round`] in them.
pub fn rounds(mut one_round: impl FnMut() -> Counts) {
    let mut passed = Passed {
        of: rounds_of_a_case(),
        sum: None,
    };
    for _ in 0..passed.of {
        let counts = one_round();
        match &mut passed.sum {
            Some(sum) => sum.add(&counts),
            None => passed.sum = Some(counts),
        }
    }
}

/// On Linux, and once in a run of the target, writes [`system_line`] for the folder of a
/// round directly to `std::io::stderr()` (task 026). The numbers of a swap case are read
/// against it: the answer that only Linux gives was seen on one runner, and its logs said
/// nothing of the kernel, of the processors or of the file system of the folder. No verdict
/// depends on the line: what cannot be read is written as its error, and nothing fails.
fn write_the_system(folder: &Path) {
    if Platform::current() != Platform::Linux || SYSTEM_WRITTEN.swap(true, Ordering::Relaxed) {
        return;
    }
    let line = system_line(
        fs::read_to_string(KERNEL_RELEASE),
        std::thread::available_parallelism().map(|processors| processors.get()),
        folder.canonicalize(),
        fs::read_to_string(MOUNTS),
    );
    let _ = io::stderr().write_all(line.as_bytes());
}

/// The line of the system, from what was read: the release of the kernel, the processors,
/// the folder of a round with its links resolved, and the text of `mountinfo`. A part that
/// could not be read is written as `not read:` and its error.
pub fn system_line(
    release: io::Result<String>,
    processors: io::Result<usize>,
    folder: io::Result<PathBuf>,
    mounts: io::Result<String>,
) -> String {
    let not_read = |error: io::Error| format!("not read: {error}");
    let mount = match (&folder, mounts) {
        (Ok(folder), Ok(mounts)) => mount_of(&mounts, folder),
        (Ok(_), Err(error)) => not_read(error),
        (Err(_), _) => "not looked for".to_owned(),
    };
    format!(
        "platform_open: the system: kernel {}; processors {}; the folder of a round {}; its \
         mount {mount}\n",
        release.map_or_else(not_read, |release| release.trim().to_owned()),
        processors.map_or_else(not_read, |processors| processors.to_string()),
        folder.map_or_else(not_read, |folder| folder.display().to_string()),
    )
}

/// The mount that holds `folder`, from the text of `mountinfo`: of the lines whose mount
/// point is the folder or a folder above it, the one with the longest mount point, and of
/// several such the last, which lies over the others. A mount point with a space or a
/// backslash in its name, which the text writes as a number, is not matched.
fn mount_of(mounts: &str, folder: &Path) -> String {
    let mut found: Option<(usize, String)> = None;
    for line in mounts.lines() {
        // A line: two ids, the device, the root, the mount point, the options, optional
        // fields up to a `-`, the type, the source, the options of the file system.
        let mut fields = line.split(' ');
        let (Some(point), Some(options)) = (fields.nth(4), fields.next()) else {
            continue;
        };
        let mut rest = fields.skip_while(|field| *field != "-").skip(1);
        let (Some(kind), Some(source), Some(more)) = (rest.next(), rest.next(), rest.next()) else {
            continue;
        };
        let longest = found.as_ref().map_or(0, |(length, _)| *length);
        if folder.starts_with(point) && point.len() >= longest {
            found = Some((
                point.len(),
                format!("{point}, type {kind}, source {source}, options {options} and {more}"),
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
    answers: &'static [&'static str],
    moves_floor: u64,
    numbers: Arc<Numbers>,
    swapper: Option<JoinHandle<Result<(), String>>>,
    /// Dropped after `Drop::drop` of the round has joined the swapper.
    _folder: TempDir,
}

impl Round {
    /// Sets the stop flag and joins the swapper. `None` when it was joined before.
    fn stop_swapper(&mut self) -> Option<Result<(), String>> {
        self.numbers.stop.store(true, Ordering::Relaxed);
        let swapper = self.swapper.take()?;
        Some(match swapper.join() {
            Ok(result) => result,
            Err(_) => Err("the swapper thread panicked".to_owned()),
        })
    }

    /// The numbers of the reader and the three end conditions, written directly to
    /// `std::io::stderr()`.
    fn report(&self) {
        let case = self.case;
        let calls = self.numbers.calls.load(Ordering::Relaxed);
        let moves = self.numbers.moves.load(Ordering::Relaxed);
        let counts: Vec<String> = self
            .answers
            .iter()
            .enumerate()
            .map(|(index, answer)| format!("{} times {answer}", self.numbers.count(index)))
            .collect();
        let calls_met = calls >= CALLS_FLOOR;
        let moves_met = moves >= self.moves_floor;
        let met = |met: bool| if met { "met" } else { "not met" };

        let mut lines = vec![
            format!(
                "platform_open: case {case}: the round failed; the numbers of the reader: \
                 {calls} calls returned, {moves} moves, {}",
                counts.join(", ")
            ),
            format!(
                "platform_open: case {case}: end condition 1, at least {CALLS_FLOOR} calls: {} \
                 ({calls})",
                met(calls_met)
            ),
            format!(
                "platform_open: case {case}: end condition 2, at least {} moves: {} ({moves})",
                self.moves_floor,
                met(moves_met)
            ),
            format!(
                "platform_open: case {case}: end condition 3, each of the answers (a) and (b) \
                 seen at least once: {}",
                met(self.numbers.seen_both())
            ),
        ];
        for index in [0, 1] {
            if self.numbers.count(index) > 0 {
                continue;
            }
            let answer = self.answers[index];
            lines.push(if calls_met && moves_met {
                format!(
                    "platform_open: case {case}: the swap was not seen: the calls and the moves \
                     are at their floors, and the answer {answer} never came"
                )
            } else {
                format!(
                    "platform_open: case {case}: the swap was not seen: the answer {answer} never \
                     came; the calls or the moves are below their floors as well, so the count \
                     can be 0 because the round stopped early, by an answer that is not allowed \
                     or a call that did not return, or because the machine was too slow for the \
                     floors, and not because the name did not change"
                )
            });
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

/// The swapper: the two steps in turn, first for `one` and then for `other`, until the flag
/// tells it to stop. When a step fails, it ends and keeps the error.
fn swap_until_stopped(
    name: &Path,
    next: &Path,
    one: &Entry,
    other: &Entry,
    numbers: &Numbers,
) -> Result<(), String> {
    loop {
        for entry in [one, other] {
            if numbers.stop.load(Ordering::Relaxed) {
                return Ok(());
            }
            entry.put(next)?;
            fs::rename(next, name).map_err(|error| {
                format!(
                    "cannot rename {} to {}: {error}",
                    next.display(),
                    name.display()
                )
            })?;
            numbers.moves.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// The reader: the call of the case again and again, until one of its three ends.
fn read_until_done(
    name: &Path,
    last_link: LastLink,
    judge: &Judge,
    moves_floor: u64,
    numbers: &Numbers,
) -> Outcome {
    loop {
        let answer = open_regular(name, last_link);
        let call = numbers.calls.fetch_add(1, Ordering::Relaxed) + 1;
        let seen = Seen::of(answer);
        match judge(&seen, name) {
            Some(index) => {
                numbers.answers[index].fetch_add(1, Ordering::Relaxed);
            }
            None => {
                return Outcome::NotAllowed {
                    call,
                    answer: seen.text(),
                };
            }
        }
        if numbers.swapper_ended.load(Ordering::Relaxed) {
            return Outcome::SwapperEnded;
        }
        if call >= CALLS_FLOOR
            && numbers.moves.load(Ordering::Relaxed) >= moves_floor
            && numbers.seen_both()
        {
            return Outcome::Floors;
        }
    }
}

/// Runs one round in the temporary folder `t`, in which the case has made its entries, and
/// fails the test unless the reader ended by its floors and the swapper ran to the end
/// without an error. The folder is removed when the round is over, after the swapper has been
/// joined. A round that passed returns its numbers.
pub fn round(t: TempDir, plan: Plan) -> Counts {
    let Plan {
        case,
        last_link,
        one,
        other,
        moves_floor,
        answers,
        judge,
    } = plan;
    assert!(
        answers.len() >= 2,
        "case {case}: a round needs the answers (a) and (b)"
    );
    let name = at(&t, "p");
    let next = at(&t, "next");
    write_the_system(t.path());
    // At the start the name is `other`, brought under it as the case says.
    if let Err(error) = other.put(&name) {
        panic!("case {case}: the start of the round: {error}");
    }

    let numbers = Arc::new(Numbers {
        calls: AtomicU64::new(0),
        moves: AtomicU64::new(0),
        answers: answers.iter().map(|_| AtomicU64::new(0)).collect(),
        stop: AtomicBool::new(false),
        swapper_ended: AtomicBool::new(false),
    });

    let swapper = {
        let (name, numbers) = (name.clone(), Arc::clone(&numbers));
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&name, &next, &one, &other, &numbers)
        })
    };
    // From here on the guard stops and joins the swapper before the folder is removed,
    // whatever fails.
    let mut round = Round {
        case,
        answers,
        moves_floor,
        numbers: Arc::clone(&numbers),
        swapper: Some(swapper),
        _folder: t,
    };

    let (sender, receiver) = channel::<Outcome>();
    std::thread::spawn(move || {
        let outcome = read_until_done(&name, last_link, &judge, moves_floor, &numbers);
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(outcome);
    });

    let what = format!("case {case}: the reader of the swap to end");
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
            "case {case}: call {call} of the reader gave an answer that is not allowed: \
             {answer}. Allowed are: {}",
            answers.join("; ")
        ),
        (_, Some(Err(error))) => panic!("case {case}: the swapper ended with an error: {error}"),
        (Outcome::SwapperEnded, _) => panic!("case {case}: the swapper ended before the reader"),
        (Outcome::Floors, None) => panic!("case {case}: the swapper was joined twice"),
        (Outcome::Floors, Some(Ok(()))) => Counts {
            case,
            answers,
            rounds: 1,
            calls: round.numbers.calls.load(Ordering::Relaxed),
            moves: round.numbers.moves.load(Ordering::Relaxed),
            times: (0..answers.len())
                .map(|index| round.numbers.count(index))
                .collect(),
        },
    }
}
