//! “The swap” of the test cases 23, 24 and 50: a name that a thread gives to a socket and to
//! another entry in turn, while another thread calls the function under test again and again
//! and looks at the file `v` after every call (T9 to T12).
//!
//! One round, as the convention of `test-cases.md` has it:
//!
//! - The round has a temporary folder `t` of its own, with the file `t/v`, which holds
//!   `victim` and has the mode `0o644`. In the cases 23 and 24 it has the socket `t/s`, bound
//!   once and kept for the round, with the mode `0o755`, and at the start `t/p` is that socket
//!   itself, by a hard link. In case 50 there is no `t/s`: at the start `t/p` is a socket file
//!   of its own, whose listener is dropped at once.
//! - The swapper makes `t/n` and renames it over `t/p`, first for the other entry and then
//!   for the socket, until a flag tells it to stop, and counts its moves. The other entry is a
//!   symbolic link to `v` (case 23) or a hard link of `v`, which is the file itself (cases 24
//!   and 50). The socket is a new hard link of `t/s` (cases 23 and 24) or a socket that is
//!   bound anew for the turn (case 50), so that there every move for the other entry takes
//!   the only name of a socket away. A rename puts the new entry in the place of the old one
//!   in one step, so the name is one of the two at every moment. When a step fails, the
//!   swapper ends and keeps the error, and the text of the failing round names it.
//! - The reader calls `set_socket_mode(t/p, 0o600)` and decides for every answer at once
//!   whether the case allows it: (a) `Ok(())`; (b) the refusal of the other entry, with the
//!   path `t/p`; and, on macOS only, (c) `Io` with the kind `NotFound` and the path `t/p`.
//!   After every call, whatever the answer, it reads the mode of `v`. It ends at the first
//!   of: (1) an answer that is not allowed; (2) a mode of `v` other than `0o644`; (3) the
//!   swapper has ended; (4) at least [`CALLS_FLOOR`] calls, at least [`MOVES_FLOOR`] moves and
//!   each of the answers (a) and (b) seen at least once, and in case 50 on macOS the answer
//!   (c) seen at least once as well.
//! - The test waits for the reader with `wait_for`, whose watchdog ends a round that never
//!   ends, then sets the flag and joins the swapper. The reader is never joined: a call that
//!   never returns would hold the join, and the thread ends with the test process.
//! - When the reader ended by (4) in the cases 23 and 24, the test reads the mode of `t/s`,
//!   which must be `0o600`: the answer (a) was seen. Case 50 keeps no socket that could be
//!   read then.
//!
//! The round fails when the reader reports (1) or (2), when the swapper ended with an error
//! or before the reader, when the socket does not have the mode at the end, and, by the
//! watchdog, when the reader does not end. Whenever it fails, the guard of the round writes
//! the numbers of the reader directly to standard error, says when an answer never came, and
//! says which failure of T11 this is: only a watchdog with a floor that was not reached and
//! with no count at zero may be rerun once.
//!
//! A case is [`rounds_of_a_case`] rounds, one after the other, each in a folder of its own
//! and with a wait of its own. When the case ends and at least one round has passed, it
//! writes one line with the sums of the rounds that passed directly to standard error, with
//! one write. Every number of that line is a number of answers that the case allowed and
//! checked (T12).
//!
//! Nothing here sleeps or reads the time, nothing asserts how long a round takes, and nothing
//! asks which kind of volume the folder of a round is on. A move is the two steps of the
//! convention and nothing more: on a slow machine the floor of the moves is what takes the
//! time.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{TryRecvError, channel};
use std::thread::JoinHandle;

use pero_acceptance::wait_for;
use pero_platform::{EntryKind, Platform, SocketModeError, set_socket_mode};
use tempfile::TempDir;

use super::{Answer, at, file, hard, mode_of, same_path, set, sock, temp};

/// The floor of calls of every round.
pub const CALLS_FLOOR: u64 = 20_000;

/// The floor of moves of every round.
pub const MOVES_FLOOR: u64 = 1_000;

/// The rounds of a case on Linux.
pub const ROUNDS_ON_LINUX: u64 = 20;

/// The rounds of a case on macOS.
pub const ROUNDS_ON_MACOS: u64 = 2;

/// The mode that the reader asks for.
const ASKED: u32 = 0o600;

/// The mode of the socket `t/s` at the start of a round.
const SOCKET_MODE_AT_THE_START: u32 = 0o755;

/// The mode of the file `v`, which no call may change.
const VICTIM_MODE: u32 = 0o644;

/// The index of the answer (a), `Ok(())`, in the counts of a round.
const OK: usize = 0;
/// The index of the answer (b), the refusal of the other entry.
const REFUSAL: usize = 1;
/// The index of the answer (c), `Io` with the kind `NotFound`, which only macOS may give.
const NOT_FOUND: usize = 2;

/// The answer (a), as a text.
const OK_TEXT: &str = "(a) Ok(())";
/// The answer (c), as a text.
const NOT_FOUND_TEXT: &str = "(c) on macOS only: Io with the kind NotFound and the path t/p";

/// The other entry of a case: what takes turns with the socket under the name `t/p`. It
/// decides the refusal that the case allows.
#[derive(Clone, Copy)]
pub enum Other {
    /// A symbolic link to the file `v` (case 23). The refusal is `NotASocket` with
    /// `EntryKind::Link`.
    LinkToV,
    /// The file `v` itself, by a hard link (cases 24 and 50). The refusal is `RegularFile`.
    VItself,
}

impl Other {
    /// The answer (b) of the case, as a text.
    fn refusal_text(self) -> &'static str {
        match self {
            Other::LinkToV => "(b) NotASocket with the kind Link and the path t/p",
            Other::VItself => "(b) RegularFile with the path t/p",
        }
    }
}

/// How the socket comes under the name `t/p`.
#[derive(Clone, Copy)]
pub enum Socket {
    /// The socket `t/s` is bound once and kept for the round, and the name is a hard link of
    /// it: the socket keeps a second name for the whole round (cases 23 and 24).
    SecondName,
    /// There is no `t/s`: a new socket is bound for every turn and its listener is dropped at
    /// once, so the socket has no name but the one in motion (case 50).
    OnlyName,
}

/// What a case asks of its rounds.
#[derive(Clone, Copy)]
pub struct Swap {
    /// The number of the test case, for the messages and for the line of the case.
    pub case: u32,
    pub socket: Socket,
    pub other: Other,
}

impl Swap {
    /// Whether a round ends only when the answer (c) was seen: case 50 on macOS, where a
    /// socket whose only name was taken between the look and the change is not found (E6).
    fn waits_for_not_found(self, macos: bool) -> bool {
        macos && matches!(self.socket, Socket::OnlyName)
    }

    /// The allowed answers, as one text.
    fn allowed_text(self, macos: bool) -> String {
        let mut text = format!("{OK_TEXT}; {}", self.other.refusal_text());
        if macos {
            text.push_str("; ");
            text.push_str(NOT_FOUND_TEXT);
        }
        text
    }
}

/// Decides for one answer whether the case allows it: the index of the allowed answer, or
/// `None`. `name` is `t/p`, the path that the reader gives to the function under test, and
/// the path of an error must be that path byte for byte.
fn allowed(swap: Swap, macos: bool, answer: &Answer, name: &Path) -> Option<usize> {
    match (answer, swap.other) {
        (Ok(()), _) => Some(OK),
        (
            Err(SocketModeError::NotASocket {
                path,
                kind: EntryKind::Link,
            }),
            Other::LinkToV,
        ) if same_path(path, name) => Some(REFUSAL),
        (Err(SocketModeError::RegularFile { path }), Other::VItself) if same_path(path, name) => {
            Some(REFUSAL)
        }
        (Err(SocketModeError::Io { path, source }), _)
            if macos && source.kind() == io::ErrorKind::NotFound && same_path(path, name) =>
        {
            Some(NOT_FOUND)
        }
        _ => None,
    }
}

/// An answer as a text, for the message of a failing round.
fn text_of(answer: &Answer) -> String {
    match answer {
        Ok(()) => "Ok(())".to_owned(),
        Err(error) => format!("{error:?}"),
    }
}

/// How `t/n` is made for one turn of the swapper.
enum Make {
    /// A new symbolic link to this path.
    LinkTo(PathBuf),
    /// A new hard link of this entry, so that the name is the entry itself.
    HardLinkOf(PathBuf),
    /// A new socket, whose listener is dropped at once: the file stays.
    NewSocket,
}

impl Make {
    /// Makes `next` for this turn. An error names the step that failed and the error of the
    /// system.
    fn make(&self, next: &Path) -> Result<(), String> {
        match self {
            Make::LinkTo(target) => std::os::unix::fs::symlink(target, next).map_err(|error| {
                format!(
                    "cannot make the symbolic link {} to {}: {error}",
                    next.display(),
                    target.display()
                )
            }),
            Make::HardLinkOf(entry) => fs::hard_link(entry, next).map_err(|error| {
                format!(
                    "cannot make the hard link {} of {}: {error}",
                    next.display(),
                    entry.display()
                )
            }),
            Make::NewSocket => match UnixListener::bind(next) {
                Ok(listener) => {
                    drop(listener);
                    Ok(())
                }
                Err(error) => Err(format!(
                    "cannot bind the Unix socket {}: {error}",
                    next.display()
                )),
            },
        }
    }
}

/// The numbers of a round, which the test can read at any time.
struct Numbers {
    /// The calls of the reader that have returned.
    calls: AtomicU64,
    /// The renames of the swapper that have succeeded.
    moves: AtomicU64,
    /// How often each allowed answer came: [`OK`], [`REFUSAL`], [`NOT_FOUND`].
    answers: [AtomicU64; 3],
    /// Tells the swapper to stop.
    stop: AtomicBool,
    /// Set when the swapper thread ends, in whatever way.
    swapper_ended: AtomicBool,
}

impl Numbers {
    fn count(&self, index: usize) -> u64 {
        self.answers[index].load(Ordering::Relaxed)
    }
}

/// Sets `swapper_ended` when the swapper thread ends, also when it panics.
struct SwapperEnd(Arc<Numbers>);

impl Drop for SwapperEnd {
    fn drop(&mut self) {
        self.0.swapper_ended.store(true, Ordering::Relaxed);
    }
}

/// What the reader found when it looked at the file `v` after a call.
enum Victim {
    /// The mode is `0o644`.
    Kept,
    /// Another mode.
    Changed(u32),
    /// `std::fs::metadata(t/v)` failed.
    NotRead(String),
}

impl Victim {
    fn of(victim: &Path) -> Victim {
        match fs::metadata(victim) {
            Ok(metadata) => match metadata.mode() & 0o7777 {
                VICTIM_MODE => Victim::Kept,
                mode => Victim::Changed(mode),
            },
            Err(error) => Victim::NotRead(error.to_string()),
        }
    }
}

/// How the reader ended, with what it kept.
enum Outcome {
    /// (1) An answer that the case does not allow, with the number of the call, and what the
    /// file `v` looked like after that call.
    NotAllowed {
        call: u64,
        answer: String,
        victim: Victim,
    },
    /// (2) The file `v` did not have the mode `0o644` after a call whose answer was allowed.
    VictimChanged {
        call: u64,
        mode: u32,
        answer: String,
        after_ok: bool,
    },
    /// The mode of the file `v` could not be read after a call: the round cannot check what
    /// it must check.
    VictimNotRead {
        call: u64,
        error: String,
        answer: String,
    },
    /// (3) The swapper had ended.
    SwapperEnded,
    /// (4) The floors were reached and every answer that the round waits for was seen.
    Floors,
}

/// The numbers of the rounds of a case that passed.
pub struct Counts {
    rounds: u64,
    calls: u64,
    moves: u64,
    /// How often each answer came: [`OK`], [`REFUSAL`], [`NOT_FOUND`].
    times: [u64; 3],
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

/// `rounds_of_a_case()` of the test cases: 20 when the system is Linux and 2 when it is
/// macOS.
pub fn rounds_of_a_case() -> u64 {
    match Platform::current() {
        Platform::Linux => ROUNDS_ON_LINUX,
        Platform::Macos => ROUNDS_ON_MACOS,
    }
}

/// Whether the system is macOS, where a swap allows the answer (c).
fn on_macos() -> bool {
    match Platform::current() {
        Platform::Linux => false,
        Platform::Macos => true,
    }
}

/// The numbers of the rounds of a case that have passed so far. Dropping it writes them in
/// one line directly to `std::io::stderr()`, which the test runner does not hold back for a
/// passing test: when the case has ended, and also while a later round fails. When no round
/// has passed, nothing is written.
struct Passed {
    case: u32,
    of: u64,
    sum: Option<Counts>,
}

impl Drop for Passed {
    fn drop(&mut self) {
        let Some(sum) = &self.sum else {
            return;
        };
        let line = format!(
            "platform_mode: case {}: {} of {} rounds passed; the numbers of the reader: {} calls \
             returned, {} moves, {} times Ok, {} times the refusal, {} times not found\n",
            self.case,
            sum.rounds,
            self.of,
            sum.calls,
            sum.moves,
            sum.times[OK],
            sum.times[REFUSAL],
            sum.times[NOT_FOUND]
        );
        // One write, so that no other output lands inside the line. No panic here: the value
        // may be dropped while a failed test unwinds.
        let _ = io::stderr().write_all(line.as_bytes());
    }
}

/// A case: [`rounds_of_a_case`] rounds, one after the other, each in a temporary folder of
/// its own. The first round that fails fails the case.
pub fn rounds(swap: Swap) {
    let mut passed = Passed {
        case: swap.case,
        of: rounds_of_a_case(),
        sum: None,
    };
    for _ in 0..passed.of {
        let counts = round(swap);
        match &mut passed.sum {
            Some(sum) => sum.add(&counts),
            None => passed.sum = Some(counts),
        }
    }
}

/// The guard of a round. Dropping it sets the stop flag and joins the swapper; when the test
/// is failing, it then writes the numbers of the reader to standard error. The socket of the
/// round and the temporary folder are fields, so the socket is closed and the folder removed
/// only after that.
struct Round {
    swap: Swap,
    macos: bool,
    numbers: Arc<Numbers>,
    swapper: Option<JoinHandle<Result<(), String>>>,
    /// How the swapper ended, once it has been joined.
    swapped: Option<Result<(), String>>,
    /// Whether the test has received what the reader kept. When it has not and the test is
    /// failing, the watchdog ended the wait.
    reader_ended: bool,
    /// The socket `t/s` of the cases 23 and 24, kept for the round.
    _listener: Option<UnixListener>,
    /// Dropped after `Drop::drop` of the round has joined the swapper.
    _folder: TempDir,
}

impl Round {
    /// Sets the stop flag, joins the swapper if it was not joined before, and returns how it
    /// ended. The swapper never waits on anything, so the join cannot hold a test.
    fn stop_swapper(&mut self) -> Result<(), String> {
        self.numbers.stop.store(true, Ordering::Relaxed);
        if let Some(swapper) = self.swapper.take() {
            self.swapped = Some(match swapper.join() {
                Ok(result) => result,
                Err(_) => Err("the swapper thread panicked".to_owned()),
            });
        }
        match &self.swapped {
            Some(result) => result.clone(),
            None => Err("the swapper was never started".to_owned()),
        }
    }

    /// The numbers of the reader, what never came, how the swapper ended and which failure of
    /// T11 this is, written directly to `std::io::stderr()`. No line of it starts as the line
    /// of a case does.
    fn report(&self, swapped: &Result<(), String>) {
        let start = format!("platform_mode: case {}, a round failed:", self.swap.case);
        let calls = self.numbers.calls.load(Ordering::Relaxed);
        let moves = self.numbers.moves.load(Ordering::Relaxed);
        let times = [
            self.numbers.count(OK),
            self.numbers.count(REFUSAL),
            self.numbers.count(NOT_FOUND),
        ];
        let waits_for_not_found = self.swap.waits_for_not_found(self.macos);
        let calls_met = calls >= CALLS_FLOOR;
        let moves_met = moves >= MOVES_FLOOR;
        let met = |met: bool| if met { "reached" } else { "not reached" };

        let mut lines = vec![
            format!(
                "{start} the numbers of the reader: {calls} calls returned, {moves} moves, {} \
                 times Ok, {} times the refusal, {} times not found",
                times[OK], times[REFUSAL], times[NOT_FOUND]
            ),
            format!(
                "{start} the floor of {CALLS_FLOOR} calls: {} ({calls})",
                met(calls_met)
            ),
            format!(
                "{start} the floor of {MOVES_FLOOR} moves: {} ({moves})",
                met(moves_met)
            ),
        ];
        // Below its floors a round can have a count of 0 for another reason than a name that
        // did not change: it stopped early, or the machine was too slow for the floors.
        let early = if calls_met && moves_met {
            ""
        } else {
            "; the calls or the moves are below their floors as well, so the count can be 0 \
             because the round stopped early or the machine was too slow for the floors"
        };
        for (index, answer) in [(OK, OK_TEXT), (REFUSAL, self.swap.other.refusal_text())] {
            if times[index] == 0 {
                lines.push(format!(
                    "{start} the swap was not seen: the answer {answer} never came{early}"
                ));
            }
        }
        if waits_for_not_found && times[NOT_FOUND] == 0 {
            lines.push(format!(
                "{start} no socket was met without its name: the answer {NOT_FOUND_TEXT} never \
                 came, and on macOS a round of this case waits for it{early}"
            ));
        }
        lines.push(match swapped {
            Ok(()) => format!("{start} the swapper ran without an error until it was told to stop"),
            Err(error) => format!("{start} the swapper ended with the error: {error}"),
        });

        // Which failure of T11 this is. The counts that a round waits for are the calls, the
        // moves, the answers (a) and (b), and in case 50 on macOS the answer (c).
        let a_count_is_zero = calls == 0
            || moves == 0
            || times[OK] == 0
            || times[REFUSAL] == 0
            || (waits_for_not_found && times[NOT_FOUND] == 0);
        lines.push(if self.reader_ended {
            format!(
                "{start} the reader ended, and the message of the test names what it kept: a \
                 finding, never a flaky test, and not rerun (T11)"
            )
        } else if a_count_is_zero {
            format!(
                "{start} the reader did not end, and a count that the round waits for is zero: \
                 an answer that never came, or calls that stopped. A finding, not rerun (T11)"
            )
        } else if calls_met && moves_met {
            format!(
                "{start} the reader did not end although both floors are reached and no count \
                 that the round waits for is zero: a call that did not return. A finding, not \
                 rerun (T11)"
            )
        } else {
            format!(
                "{start} the reader did not end, a floor was not reached and no count that the \
                 round waits for is zero: the machine may have been too slow for the floors, or \
                 a call did not return. This is the one failure that may be rerun once, and it \
                 is recorded (T11)"
            )
        });

        let mut stderr = io::stderr().lock();
        for line in lines {
            let _ = writeln!(stderr, "{line}");
        }
    }
}

impl Drop for Round {
    fn drop(&mut self) {
        // No panic here: the round may be dropped while a failed test unwinds.
        let swapped = self.stop_swapper();
        if std::thread::panicking() {
            self.report(&swapped);
        }
    }
}

/// The swapper: the two steps in turn, first for the other entry and then for the socket,
/// until the flag tells it to stop. When a step fails, it ends and keeps the error.
fn swap_until_stopped(
    name: &Path,
    next: &Path,
    turns: &[Make; 2],
    numbers: &Numbers,
) -> Result<(), String> {
    loop {
        for turn in turns {
            if numbers.stop.load(Ordering::Relaxed) {
                return Ok(());
            }
            turn.make(next)?;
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

/// The reader: the call again and again, each answer judged at once and the file `v` looked
/// at after every call, until one of its ends.
fn read_until_done(
    swap: Swap,
    macos: bool,
    name: &Path,
    victim: &Path,
    numbers: &Numbers,
) -> Outcome {
    let waits_for_not_found = swap.waits_for_not_found(macos);
    loop {
        let answer = set_socket_mode(name, ASKED);
        let call = numbers.calls.fetch_add(1, Ordering::Relaxed) + 1;
        let index = allowed(swap, macos, &answer, name);
        // After every call, whatever the answer.
        let seen = Victim::of(victim);

        let Some(index) = index else {
            return Outcome::NotAllowed {
                call,
                answer: text_of(&answer),
                victim: seen,
            };
        };
        numbers.answers[index].fetch_add(1, Ordering::Relaxed);
        match seen {
            Victim::Kept => {}
            Victim::Changed(mode) => {
                return Outcome::VictimChanged {
                    call,
                    mode,
                    answer: text_of(&answer),
                    after_ok: index == OK,
                };
            }
            Victim::NotRead(error) => {
                return Outcome::VictimNotRead {
                    call,
                    error,
                    answer: text_of(&answer),
                };
            }
        }
        if numbers.swapper_ended.load(Ordering::Relaxed) {
            return Outcome::SwapperEnded;
        }
        if call >= CALLS_FLOOR
            && numbers.moves.load(Ordering::Relaxed) >= MOVES_FLOOR
            && numbers.count(OK) > 0
            && numbers.count(REFUSAL) > 0
            && (!waits_for_not_found || numbers.count(NOT_FOUND) > 0)
        {
            return Outcome::Floors;
        }
    }
}

/// What the message of a failing round says of a swapper that had ended with an error as
/// well: a full volume, for one, shows there and not in the answer of the reader.
fn swapper_note(swapped: &Result<(), String>) -> String {
    match swapped {
        Ok(()) => String::new(),
        Err(error) => format!(" The swapper had ended with the error: {error}."),
    }
}

/// What the message of a failing round says when the file `v` was changed.
fn changed_note(swap: Swap, macos: bool, after_ok: bool) -> &'static str {
    if macos && after_ok && matches!(swap.socket, Socket::OnlyName) {
        // Design review 3, finding K.
        " A call gave the mode to the file and not to a socket. This is the one frozen case in \
         which, on macOS, a socket loses its only name while its mode is changed, so it is where \
         the moment of S4 would show if the system has it. For a function that changes by the \
         number alone and never by the path (R5), this failure is not a fault of the code: it is \
         statement S3 of the specification refuted, and it goes to the person with the note of \
         PM5. For a function that has a second way by the path, it is that fault. Either way it \
         is a finding, never a flaky test, and it is not rerun (T11)."
    } else {
        " A call gave the mode to the file and not to a socket (S1, S2, S3, M4). This is a \
         finding, never a flaky test, and it is not rerun (T11)."
    }
}

/// Runs one round of the case in a new temporary folder and fails the test unless the reader
/// ended by its floors, the swapper ran to its end without an error and, in the cases 23 and
/// 24, the socket has the mode that was asked for. The folder is removed when the round is
/// over, after the swapper has been joined. A round that passed returns its numbers.
fn round(swap: Swap) -> Counts {
    let case = swap.case;
    let macos = on_macos();
    let t = temp();
    let (socket, victim) = (at(&t, "s"), at(&t, "v"));
    let (name, next) = (at(&t, "p"), at(&t, "n"));

    let listener = match swap.socket {
        Socket::SecondName => {
            let listener = sock(&socket);
            set(&socket, SOCKET_MODE_AT_THE_START);
            file(&victim, b"victim", VICTIM_MODE);
            // At the start the name is the socket itself.
            hard(&socket, &name);
            Some(listener)
        }
        Socket::OnlyName => {
            // At the start the name is a socket file of its own: the listener is dropped and
            // the file stays.
            drop(sock(&name));
            file(&victim, b"victim", VICTIM_MODE);
            None
        }
    };
    let turns = [
        match swap.other {
            Other::LinkToV => Make::LinkTo(victim.clone()),
            Other::VItself => Make::HardLinkOf(victim.clone()),
        },
        match swap.socket {
            Socket::SecondName => Make::HardLinkOf(socket.clone()),
            Socket::OnlyName => Make::NewSocket,
        },
    ];

    let numbers = Arc::new(Numbers {
        calls: AtomicU64::new(0),
        moves: AtomicU64::new(0),
        answers: [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)],
        stop: AtomicBool::new(false),
        swapper_ended: AtomicBool::new(false),
    });

    let swapper = {
        let (name, numbers) = (name.clone(), Arc::clone(&numbers));
        std::thread::spawn(move || {
            let _end = SwapperEnd(Arc::clone(&numbers));
            swap_until_stopped(&name, &next, &turns, &numbers)
        })
    };
    // From here on the guard stops and joins the swapper before the folder is removed,
    // whatever fails.
    let mut round = Round {
        swap,
        macos,
        numbers: Arc::clone(&numbers),
        swapper: Some(swapper),
        swapped: None,
        reader_ended: false,
        _listener: listener,
        _folder: t,
    };

    let (sender, receiver) = channel::<Outcome>();
    std::thread::spawn(move || {
        let outcome = read_until_done(swap, macos, &name, &victim, &numbers);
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
    round.reader_ended = true;
    let swapped = round.stop_swapper();

    match outcome {
        Outcome::NotAllowed {
            call,
            answer,
            victim,
        } => {
            let victim = match victim {
                Victim::Kept => String::new(),
                Victim::Changed(mode) => format!(
                    " And call {call}: the file v has the mode {mode:#o} after the answer \
                     {answer}."
                ),
                Victim::NotRead(error) => format!(
                    " And the mode of the file v could not be read after that call: {error}."
                ),
            };
            panic!(
                "case {case}: call {call}: the answer {answer} is not allowed. Allowed are: \
                 {}.{victim}{} This is a finding, never a flaky test, and it is not rerun (T11).",
                swap.allowed_text(macos),
                swapper_note(&swapped)
            )
        }
        Outcome::VictimChanged {
            call,
            mode,
            answer,
            after_ok,
        } => panic!(
            "case {case}: call {call}: the file v has the mode {mode:#o} after the answer \
             {answer}.{}{}",
            changed_note(swap, macos, after_ok),
            swapper_note(&swapped)
        ),
        Outcome::VictimNotRead {
            call,
            error,
            answer,
        } => panic!(
            "case {case}: call {call}: the mode of the file v could not be read after the answer \
             {answer}: {error}. The round cannot check what it must check: a finding against \
             the test support, not rerun (T11).{}",
            swapper_note(&swapped)
        ),
        Outcome::SwapperEnded => match swapped {
            Err(error) => panic!(
                "case {case}: the swapper ended before the reader, with the error: {error}. A \
                 finding against the test support, not rerun to make it pass (T11)."
            ),
            Ok(()) => panic!(
                "case {case}: the swapper ended before the reader, without an error and before \
                 it was told to stop. A finding against the test support (T11)."
            ),
        },
        Outcome::Floors => {
            if let Err(error) = swapped {
                panic!(
                    "case {case}: the swapper ended with the error: {error}. A finding against \
                     the test support, not rerun to make it pass (T11)."
                );
            }
        }
    }

    // The reader ended by its floors and the swapper ran to its end without an error. The
    // answer (a) was seen, so the socket that kept its second name has the mode. Case 50
    // keeps no socket that could be read: the one that got the mode may have no name left.
    if matches!(swap.socket, Socket::SecondName) {
        let mode = mode_of(&socket);
        assert!(
            mode == ASKED,
            "case {case}: the socket has the mode {mode:#o} at the end of the round, and \
             {ASKED:#o} was asked for and answered with Ok(()). This is a finding, never a flaky \
             test, and it is not rerun (T11)."
        );
    }

    Counts {
        rounds: 1,
        calls: round.numbers.calls.load(Ordering::Relaxed),
        moves: round.numbers.moves.load(Ordering::Relaxed),
        times: [
            round.numbers.count(OK),
            round.numbers.count(REFUSAL),
            round.numbers.count(NOT_FOUND),
        ],
    }
}
