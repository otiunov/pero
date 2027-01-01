# 014-platform: specification

Design pass 1, iteration 2. What changed after design review 1 is listed in `notes.md`.

Task 037-platform-mode-slash-macos-26 changed one statement of this specification, AW6, after a runner with macOS 26 had answered questions about a path that ends in `/` behind a symbolic link to a regular file as if the path named that file (run 53061345296 of the workflow `check-macos`). `write_atomic` gave such a path to the rename as it was; nothing of it was seen for the rename, and the callers of the function build their paths from names. The function changed: a path that asks for a folder is refused before anything is created. No type and no signature changed. The old and the new text stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

## 1. Scope

Board line: “Proposed by the 010 design; design review 1 found the split sound. Owns also the `pero-platform` row in the crate table of `CLAUDE.md` and its entries in the root `Cargo.toml`: the system clock, the test clock read from a file, signals, process liveness, user lookup, atomic file write; the only place `unsafe` is allowed.”

`tasks/010-contracts-foundation/spec.md`, section 9, defines the task: a new crate, `crates/pero-platform`, which is the platform module of `CLAUDE.md`. This task delivers:

1. The two clocks behind `pero_contracts::Clock` that a real process uses: the system clock, and the test clock that reads its time from the file named by `PERO_TEST_CLOCK`; and `clock_from_env()`, which chooses between them.
2. Which system the process runs on, as a value.
3. The identity of a process, which is its id and its start as the system records it, and whether that process is still alive.
4. The termination signal and the kill signal, for one process or for a whole process group.
5. The user and the groups behind a user id, and the user id of the calling process.
6. The host name.
7. Writing a file through a temporary file and a rename.
8. The row for the crate in `CLAUDE.md` and its two entries in the root `Cargo.toml`.

Out of scope, because the first version does not need it from this crate:

- Measuring the memory or the CPU time of a process or a process tree. That is the second wave (concept, “Resources and concurrency”, “Platforms”). The lightness budget tests of 301 read the memory of the daemon with `ps -o rss=`, which works on both systems.
- The credentials of the peer of a Unix socket. Tokio gives them: `tokio::net::UnixStream::peer_cred()` returns the user id, the group id and the process id. Tasks 140 and 150 call it directly.
- Starting a process in its own process group. `std` and Tokio give it: `process_group(0)` on `std::process::Command` and on `tokio::process::Command`.
- Receiving signals in the daemon and in the wrapper, and learning that a child has finished. Tokio gives both (`tokio::signal::unix`, `tokio::process::Child::wait`).
- A new session (`setsid`), the file mode mask (`umask`), file locks, and any other system call that no first-version task is known to need. A task that finds it needs one records it as a task for this crate.
- The harness side of the test clock (writing and replacing the file), the watchdog helper and the warning in the daemon’s log: task 020, as section 9 of the 010 specification says.
- The service setup for systemd and launchd: task 232. This crate only tells it which system it runs on.
- Any change to `pero-contracts`.

## 2. Decisions

Checked on 2026-12-27 with the pinned toolchain 1.101.0, in a throwaway prototype of this interface and of the test cases, on macOS 27 on Apple silicon. For Linux the prototype was type-checked and linted on the same machine, for the target `x86_64-unknown-linux-gnu`; nothing ran on Linux. What the text says about the behaviour of Linux comes from the documentation of the kernel and of the C library and is marked where a test first meets it on the CI runner (section 8).

| Measured on macOS, release build, three runs | Result |
| --- | --- |
| `write_atomic` of 1 KiB to one name, 200 times | 0.2 to 0.3 ms a write |
| `write_atomic` of 100 new files of 2 KiB, as the accepted copies of 100 workflows | 15 to 18 ms for all of them |
| The same two with a flush to disk (`File::sync_all`) before the rename, which D12 leaves out | 4 to 4.5 ms a write; 0.44 to 0.47 s for the 100 new files. Design review 1 measured 0.41 to 0.45 s |
| `process_start` of the own process | 1.4 to 2.5 µs a call |
| `user_by_uid` of a user in 13 groups | About 0.1 ms a call |
| Crates added to a build that already has Tokio | None: `libc` is already in `Cargo.lock`, as a dependency of `sha2`, and Tokio depends on it too |

| # | Decision | Choice | Reason | Follows from |
| --- | --- | --- | --- | --- |
| D1 | The crate that calls the operating system | `libc` 0.2, and nothing else | It is in the dependency tree already, so it costs nothing. `rustix` and `nix` wrap part of what is needed in safe functions, but neither has the group list on macOS nor the process information of macOS, so `libc` would be needed next to them anyway. Seven foreign functions are called in all. | `CLAUDE.md` “Design rules”, lightness budget; “Technical decisions”, “Dependencies” |
| D2 | Where `unsafe` and `cfg(target_os)` live | Only in the folder `src/sys/` of the crate. What it exports is safe. Every `unsafe` block makes one foreign call, sits under `#[allow(unsafe_code)]` and has a `// SAFETY:` comment; the lint `clippy::undocumented_unsafe_blocks` is denied for the crate | The part a reviewer must read with most care is one small folder, and the linter refuses a block without its reason. | `CLAUDE.md` “Code rules” (`unsafe` only in the platform module, with a written reason); “Technical decisions”, “Platform module”; “Design rules” (one small module) |
| D3 | The start of a process | An opaque text, `ProcessStart`, compared only for equality. On Linux it holds the boot id and the start time in clock ticks since boot, exactly as `/proc` shows them; on macOS the start time in microseconds since 1970 as the kernel recorded it | The check must give the same answer whenever it is made. A UTC time computed on Linux from “boot time plus ticks” changes when the system clock is stepped, and a live step would then look dead. Ticks alone repeat after a reboot, so the boot id is part of the value. | Concept “Process tracking” (the daemon records the process start time next to the PID and compares both); `CLAUDE.md` “Design rules” (the liveness check compares the PID and the process start time). Assumption B1 |
| D4 | What “alive” means | A process that has ended and only waits to be collected by its parent is not alive. A process that this user may not inspect is not the recorded one, so it is not alive either | Such a process will never write a result file. Steps run as the daemon’s user, so a process the daemon may not inspect cannot be its step; macOS refuses to show the start of another user’s process. | Concept “Process tracking” (no file and the process is dead: the step is lost). Assumptions B2, B3 |
| D5 | Signals | Two signals, terminate and kill; two targets, one process or one process group; “there is no such process” is an outcome, not an error; process 1 and group 1 are never signalled | The concept names exactly these two steps of stopping. A wrong id must not reach `kill` with 0, -1 or 1, which mean “my own group” and “everything”. | Concept “Reliability” (termination signal, then the whole group is killed), “Resources and concurrency” (process group per step). Assumption B4 |
| D6 | Users | One lookup by user id, which gives the name and the names of all groups of the user; and the effective user id of the calling process | The mapping in the daemon configuration names identities and groups. The socket gives a user id; the system’s user database turns it into names. | Concept “Authentication and authorization providers” (an identity: name, spaces, groups), “Access to spaces” (identities or groups). Assumption B5 |
| D7 | The system clock | The time is the system’s UTC wall clock. A sleep waits with the Tokio timer and reads the system time again at least every 30 seconds | There is one time source (010, assumption A4). The Tokio timer counts the time the machine is awake, so one long timer would fire late after a suspended laptop wakes, and would not notice a step of the system clock at all. Cutting the wait bounds both to 30 seconds, for one timer wake-up a sleep in half a minute, which is the rhythm of the file date check the daemon has anyway. | `CLAUDE.md` “Technical decisions”, “Clock”, “Async runtime”; concept “How the daemon learns about changes” (every half a minute). Assumption B6 |
| D8 | The test clock | The time is what the file says at the moment of the call. A sleep looks at the file every 10 milliseconds of real time. A file that cannot be read keeps the last time | The clock interface cannot fail, and a test replaces the file with a rename, so a reader normally sees a whole file. Looking again costs nothing that matters in a test. No file system events (design rule). | `CLAUDE.md` “Technical decisions”, “Tests and time”; “Design rules” (no file system event subscriptions). Assumption B7 |
| D9 | `clock_from_env()` can fail | It returns an error when the variable is set and the file cannot be read as a timestamp. It never falls back to the system clock | A test that names a wrong file must fail at once, and must not run on real time without anyone noticing. The 010 specification left this decision to this task. | 010 specification, section 9; `CLAUDE.md` “Code rules” (tests never wait for real time). Assumption B7 |
| D10 | Both clocks need the binary’s runtime | A sleep that has to wait uses `tokio::time`, so it must be polled on a Tokio runtime with the timer enabled. A sleep that is due completes anywhere | The daemon waits for sockets, children and timers on one thread (010, decision D1); a timer thread of our own would be a second thread and a second mechanism. Tokio offers no call that reports a missing timer without a panic, so the crate documents the precondition and does not check it. | `CLAUDE.md` “Technical decisions”, “Async runtime” (every mode of the binary runs on the one `LocalRuntime`) |
| D11 | The temporary file of an atomic write | In the same folder, named `.` + the file name + `.tmp` | The same folder means the same file system, which is what makes the rename atomic. A fixed name needs no randomness, and a file that is written again and again leaves at most one stale temporary file after a crash. It relies on the design rule that a file has one writer. The leading dot and the ending let a reader of a folder skip such files. | Concept “State files” (writes go through a temporary file and a rename; every file has exactly one writer). Assumption B8 |
| D12 | What an atomic write promises | That the death of the writing process never leaves a part of a file, and no more: nothing is flushed to disk, neither the file before the rename nor the folder | The concept asks for a temporary file and a rename and names the failure they cover: the daemon dies mid-write. The rename alone covers it, because what a process has written stays with the system when the process dies. A flush before the rename would add protection against a crash of the whole machine, and only a part of it while the folder is not flushed too. The concept does not ask for that, and it is not cheap. By the table above a write takes 4 to 4.5 ms with the flush and 0.2 to 0.3 ms without, and it holds the one thread of the daemon for that time. A first start with 100 workflows stores 100 accepted copies (section 7): 0.41 to 0.47 s with the flush, which is almost half of the one second the daemon has to start in, before it has done anything else, against under 0.02 s without. What a crash of the machine can leave is statement AW11. | Concept “State files” (a temporary file and a rename; a half-written file never exists, even if the daemon dies mid-write), “Goal” (starts in under one second); `CLAUDE.md` “Source of truth” (the simplest decision that does not contradict the concept), “Design rules” (the lightness budget), “Technical decisions”, “Async runtime” (small state files are written in place). Assumption B8 |
| D13 | The host name | What `gethostname` reports, unchanged | The step state records the machine; the name the system gives itself is the simplest answer. | Concept “Investigation commands” (the daemon records the machine). Assumption B9 |
| D14 | Other systems | The crate does not compile for a system other than Linux and macOS | A clear build error is better than a daemon that cannot tell whether a step is alive. | Concept “Platforms”; `CLAUDE.md` “Design rules” (Linux and macOS only) |
| D15 | One flat interface | Every public item is at the crate root; the modules are private | Some thirty names need no hierarchy, and the files can be rearranged without touching the users. | `CLAUDE.md` “Design rules” (one small module) |

Not decided here: how the wrapper and the daemon use these functions (120, 212), whether the user lookup is cached or moved to a blocking thread (140), which paths the service files have (232).

## 3. Changes outside the crate

Three shared files get the smallest change that works. Nothing else in them changes.

### 3.1 Root `Cargo.toml`

Two lines are added to `[workspace.dependencies]`, each in its alphabetical place:

```toml
pero-platform = { path = "crates/pero-platform" }
```

after the line of `pero-ops`, and

```toml
libc = { version = "0.2.192", default-features = false }
```

after the line of `jsonschema`. The `members` list needs no change: `crates/*` covers the new folder. `Cargo.lock` is updated by Cargo; it gains the new crate, Tokio and `pin-project-lite`, and, for tests, `tokio-macros`, `tempfile` and what `tempfile` needs. All of them belong to the set decided in task 010.

### 3.2 `CLAUDE.md`

One row is added to the crate table of “Repository layout”, directly after the row of `pero-contracts`, with the same indentation as the other rows:

```markdown
  | `pero-platform` | Platform module, which is not a part of the build plan: the differences between Linux and macOS, and the clocks |
```

### 3.3 `tests/acceptance/Cargo.toml`

The acceptance test author adds three lines under `[dev-dependencies]`, each in its alphabetical place:

```toml
pero-platform = { workspace = true }
tempfile = { workspace = true }
tokio = { workspace = true, features = ["macros", "rt", "test-util"] }
```

The feature `test-util` gives Tokio’s paused timer, with which the tests of the clocks run without waiting (section 8). It also turns on `time`.

Between step 2a and development the workspace does not load on the task branch: the acceptance crate then names `pero-platform`, and the crate and its line in the root `Cargo.toml` come only with development. So `cargo` commands, `cargo fmt` included, fail there until the developer has added both. That is expected and is no finding. The acceptance test author can still type-check, lint and format the tests before that: against a stub of section 5, whose functions return fixed values, in a scratch workspace under `target/` of the worktree. The lint there is run for both systems, with `--target` as in W5 for the other one, because the frozen tests are part of what W5 lints later.

## 4. The crate

Task 014 owns `crates/pero-platform`. Its manifest:

```toml
[package]
name = "pero-platform"
description = "Pero platform module: the differences between Linux and macOS, and the clocks"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
libc = { workspace = true }
pero-contracts = { workspace = true }
thiserror = { workspace = true }
tokio = { workspace = true, features = ["time"] }

[dev-dependencies]
tempfile = { workspace = true }
tokio = { workspace = true, features = ["macros", "rt", "test-util"] }
```

Files. The four files of `src/sys/` and the place of the clocks, `src/clock.rs` (L4), are binding, as are rules L1 to L6; the rest of the split is a suggestion.

| File | Holds |
| --- | --- |
| `src/lib.rs` | The crate documentation, the lint attribute of L3, the private modules, the re-exports of section 5 |
| `src/os.rs` | `Platform` |
| `src/clock.rs` | `SystemClock`, `FileClock`, `clock_from_env`, `ClockError`, `TEST_CLOCK_ENV` |
| `src/process.rs` | `Pid`, `ProcessStart`, `process_start`, `process_is_alive` and their errors |
| `src/signal.rs` | `Signal`, `SignalTarget`, `SignalOutcome`, `send_signal`, `SignalError` |
| `src/user.rs` | `User`, `user_by_uid`, `current_uid`, `UserError` |
| `src/host.rs` | `host_name`, `HostNameError` |
| `src/fs.rs` | `write_atomic`, `AtomicWriteError` |
| `src/sys/mod.rs` | The foreign calls that are the same on both systems, as safe private functions; the choice of the system module; the build error of D14 |
| `src/sys/linux.rs`, `src/sys/macos.rs` | What differs: the value of `Platform::current()` and the start of a process |
| `src/sys/procfs.rs` | The Linux way to read the start of a process, written against a folder that is given to it, so that it is plain `std` code |

Rules:

- L1. Outside the folder `src/sys/` no file of the crate contains the text `unsafe_code` or the text `target_os`. So every `unsafe` block and every choice by system is in that folder.
- L2. Every `unsafe` block makes one foreign call, or reads what one foreign call has just filled in. It sits directly under `#[allow(unsafe_code)]` and has a `// SAFETY:` comment that says why the call is sound. For the seven foreign calls that reason is given: the comment names the conditions of the call’s row in the table “What makes each foreign call sound” of section 9, and the code keeps them. Every function that `src/sys/` gives to the rest of the crate is a safe function.
- L3. `src/lib.rs` holds the line `#![deny(clippy::undocumented_unsafe_blocks)]`. The manifest keeps `[lints] workspace = true`, so `unsafe_code` stays denied wherever it is not allowed by name. Checked on the pinned toolchain: a block without the comment fails with “unsafe block missing a safety comment”, and a block without the `allow` fails with “usage of an `unsafe` block”.
- L4. The system time is read and the Tokio timer is used only in `src/clock.rs`, in functions that carry `#[allow(clippy::disallowed_methods, reason = "…")]` with the reason written out. These are “the clocks in `pero-platform`” that `CLAUDE.md` names. Nothing else in the crate, tests included, reads the system time or sleeps.
- L5. Three pieces of logic are written so that tests can drive them on both systems. The waiting loop of the clocks takes its time source as an argument, so a unit test gives it a time that the test moves, together with Tokio’s paused timer. The conversion of a system time to a `Timestamp` (SC1) is a function that takes the `std::time::SystemTime` as an argument, so a unit test gives it times outside the range. The Linux reading of a process start takes the folder to read as an argument and is compiled under `cfg(any(target_os = "linux", test))`, so its unit tests run on macOS too, against a folder that the test fills.
- L6. No file under `src/` contains the text `sync_all` or the text `sync_data`, which are the two ways `std` has to flush a file to disk: the crate flushes nothing (AW2, decision D12). The documentation of `write_atomic` says so in words, without these two names. A flush through a foreign call is excluded by the list of section 9.

## 5. Interface

Everything below is public and is reached from the crate root, for example `pero_platform::write_atomic`. The crate has no public module. Derives are listed in full. Every type is `Send + Sync + 'static`.

### 5.1 The system

```rust
/// A system that Pero runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Linux,
    Macos,
}

impl Platform {
    /// The system this process runs on.
    pub const fn current() -> Platform;
}
```

### 5.2 Clocks

```rust
/// The name of the environment variable that names the test clock file.
pub const TEST_CLOCK_ENV: &str = "PERO_TEST_CLOCK";

/// The clock of the operating system.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl SystemClock {
    /// The longest time a sleep waits before it reads the system time again.
    pub const MAX_TIMER_WAIT: std::time::Duration = std::time::Duration::from_secs(30);
    pub const fn new() -> SystemClock;
}

impl pero_contracts::Clock for SystemClock;

/// The test clock: the time is what the file says.
#[derive(Debug, Clone)]
pub struct FileClock { /* private */ }

impl FileClock {
    /// How long a pending sleep waits, in real time, before it reads the file again.
    pub const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(10);
    /// Reads the file once and fails if it does not hold a timestamp.
    pub fn open(path: impl Into<std::path::PathBuf>) -> Result<FileClock, ClockError>;
}

impl pero_contracts::Clock for FileClock;

/// The clock of this process: the test clock when `PERO_TEST_CLOCK` is set, else the system clock.
pub fn clock_from_env() -> Result<pero_contracts::SharedClock, ClockError>;

#[derive(Debug, thiserror::Error)]
pub enum ClockError {
    #[error("cannot read the test clock file {}", path.display())]
    Read { path: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("the test clock file {} does not hold a timestamp", path.display())]
    Malformed { path: std::path::PathBuf, #[source] source: pero_contracts::TimestampError },
}
```

Neither clock overrides `sleep`: both use the default method of the trait.

### 5.3 Processes

```rust
/// The id of a process, or of the process group that this process leads: 1 to 2 147 483 647.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pid(/* private */);

impl Pid {
    pub const fn new(raw: u32) -> Result<Pid, PidError>;
    pub const fn get(self) -> u32;
    /// The id of the calling process.
    pub fn current() -> Pid;
}

impl std::fmt::Display for Pid;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PidError {
    #[error("process id {raw} is not valid: a process id is a number from 1 to 2147483647")]
    OutOfRange { raw: u32 },
}

/// The start of a process as the system records it. Opaque: it is compared for equality and
/// stored as text, nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProcessStart(/* private */);

impl ProcessStart {
    /// The longest text, in characters.
    pub const MAX_LEN: usize = 80;
    pub fn as_str(&self) -> &str;
}

impl std::fmt::Display for ProcessStart;
impl std::str::FromStr for ProcessStart { type Err = ProcessStartError; }

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProcessStartError {
    #[error("process start {value:?} is malformed: expected 1 to 80 characters from a to z, 0 to 9, ':' and '-'")]
    Malformed { value: String },
}

/// The start of the process with this id; `None` when no such process is running.
pub fn process_start(pid: Pid) -> Result<Option<ProcessStart>, ProcessError>;

/// Whether the process that had this id and this start is still running.
pub fn process_is_alive(pid: Pid, start: &ProcessStart) -> Result<bool, ProcessError>;

#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    #[error("not permitted to look at process {pid}")]
    NotPermitted { pid: Pid },
    #[error("cannot read {} to look at process {pid}", path.display())]
    Read { pid: Pid, path: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("cannot parse {} to look at process {pid}", path.display())]
    Malformed { pid: Pid, path: std::path::PathBuf },
    #[error("the system cannot describe process {pid}")]
    Os { pid: Pid, #[source] source: std::io::Error },
}
```

### 5.4 Signals

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signal {
    /// Asks the process to end; it may catch the signal and finish its work (SIGTERM).
    Terminate,
    /// Ends the process at once (SIGKILL).
    Kill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalTarget {
    /// The one process with this id.
    Process(Pid),
    /// Every process of the process group with this id.
    Group(Pid),
}

impl SignalTarget {
    pub const fn pid(self) -> Pid;
}

/// Writes `process 4242` or `process group 4242`.
impl std::fmt::Display for SignalTarget;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalOutcome {
    /// The system took the signal for at least one process.
    Sent,
    /// There is no such process or process group.
    NoSuchProcess,
}

pub fn send_signal(target: SignalTarget, signal: Signal) -> Result<SignalOutcome, SignalError>;

#[derive(Debug, thiserror::Error)]
pub enum SignalError {
    #[error("refusing to signal {target}: process 1 and its group are never signalled")]
    Protected { target: SignalTarget },
    #[error("not permitted to signal {target}")]
    NotPermitted { target: SignalTarget },
    #[error("cannot signal {target}")]
    Os { target: SignalTarget, #[source] source: std::io::Error },
}
```

### 5.5 Users

```rust
/// A user of the operating system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub uid: u32,
    pub name: String,
    /// The names of the user's groups, the primary one included: sorted, each once.
    pub groups: Vec<String>,
}

/// The effective user id of the calling process.
pub fn current_uid() -> u32;

/// The user with this id; `None` when the system knows no such user.
pub fn user_by_uid(uid: u32) -> Result<Option<User>, UserError>;

#[derive(Debug, thiserror::Error)]
pub enum UserError {
    #[error("cannot look up the user with id {uid}")]
    Lookup { uid: u32, #[source] source: std::io::Error },
    #[error("the name {name:?} of the user with id {uid} is not valid UTF-8")]
    NameNotUtf8 { uid: u32, name: String },
    #[error("cannot look up the groups of the user {name:?}")]
    Groups { name: String, #[source] source: std::io::Error },
}
```

### 5.6 Host name

```rust
/// The name of this machine, as the system reports it.
pub fn host_name() -> Result<String, HostNameError>;

#[derive(Debug, thiserror::Error)]
pub enum HostNameError {
    #[error("cannot read the host name")]
    Os { #[source] source: std::io::Error },
    #[error("the host name {name:?} is not valid UTF-8")]
    NotUtf8 { name: String },
}
```

In both `NotUtf8` variants `name` is the name with every invalid sequence replaced by U+FFFD.

### 5.7 Atomic write

```rust
/// Writes `bytes` to `path` so that a reader sees the old content or the new one, never a part,
/// also when the writing process dies in the middle. Nothing is flushed to disk: after a crash
/// of the whole machine a file that was written shortly before can be damaged or missing.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), AtomicWriteError>;

#[derive(Debug, thiserror::Error)]
pub enum AtomicWriteError {
    #[error("cannot write to {}: the path has no file name", path.display())]
    NoFileName { path: std::path::PathBuf },
    #[error("cannot create the temporary file {}", temp.display())]
    Create { temp: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("cannot write the temporary file {}", temp.display())]
    Write { temp: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("cannot rename {} to {}", temp.display(), path.display())]
    Rename { temp: std::path::PathBuf, path: std::path::PathBuf, #[source] source: std::io::Error },
}
```

## 6. Behaviour

### General

- G1. Every public item of section 5 is reached from the crate root. The crate has no public module.
- G2. No function of the crate panics, whatever its arguments and whatever the system answers: a failure is a typed error. One precondition is not checked, because Tokio offers no way to check it: a sleep that has to wait is polled on a Tokio runtime with the timer enabled (SC4, FC6).
- G3. Every error type implements `std::error::Error`, `Send`, `Sync` and `'static`. Its `Display` text is the one in section 5, with a path written by `Path::display()`. Where a variant has a `source` field, `Error::source()` returns it, and the message does not repeat it.
- G4. Nothing is remembered between calls, except the last time of a `FileClock` (FC3): every call asks the system again.

### The system

- O1. `Platform::current()` is `Platform::Linux` on Linux and `Platform::Macos` on macOS.
- O2. For any other target system the crate does not compile. The error text is `Pero supports Linux and macOS only`.

### System clock

- SC1. `now()` is the UTC time of the operating system’s wall clock, in whole milliseconds since 1970, with what is below a millisecond cut off. A system time before 1970 gives `Timestamp::UNIX_EPOCH`; one after `Timestamp::MAX` gives `Timestamp::MAX`.
- SC2. A sleep completes at the first poll at which `now() >= deadline`. The comparison is made at every poll and never when the sleep is created. A poll that completes uses no timer, so a sleep that is due completes at its first poll on any thread, with or without a runtime.
- SC3. A poll at which `now() < deadline` returns `Pending`. If no timer of this sleep is pending, the poll first sets a Tokio timer for the time that is left, `deadline - now`, but for no more than `MAX_TIMER_WAIT`; a timer that is still pending is kept as it is. When the timer fires, the waker of the latest poll is woken, once, and the next poll starts again at SC2. Between two firings nothing wakes the sleep.
- SC4. Such a poll must run on a Tokio runtime with the timer enabled; elsewhere Tokio panics (“there is no reactor running”, or “timers are disabled”). The binary’s one runtime is built with the timer.
- SC5. What follows from SC2 and SC3. A sleep never completes while the system time is before its deadline, also when the system clock is set back after the sleep was created: it then keeps waiting. When the system clock jumps forward past the deadline, or the machine was suspended past it, the sleep completes after at most `MAX_TIMER_WAIT` of timer time. A sleep with a deadline 10 seconds ahead and a clock that runs evenly completes after 10 seconds, not after 30.
- SC6. `sleep(duration)` is the default method of the trait: the deadline is `now().saturating_add(duration)`, read when `sleep` is called. No duration, the largest included, makes it panic or overflow.
- SC7. A sleep that is dropped leaves nothing behind: no task and no thread.

### Test clock

- FC1. The file holds one timestamp: its content, with ASCII whitespace removed at both ends, is the text of a `pero_contracts::Timestamp` in either of its two shapes, `2026-12-25T03:00:00Z` or `2026-12-25T03:00:00.000Z`.
- FC2. `FileClock::open(path)` reads the file once. A file that cannot be read, for example because it does not exist, is a folder or is not UTF-8, gives `ClockError::Read { path, source }`. Content that is not a timestamp by FC1 gives `ClockError::Malformed { path, source }`, where `source` is the error of the `Timestamp` parser for the content without the surrounding whitespace. `path` is the path that was given.
- FC3. `now()` reads the file at every call and returns its timestamp. The time may be earlier than the one read before. When the file cannot be read at that moment, or does not hold a timestamp, `now()` returns the time of the last read that succeeded, by this clock or by a clone of it; the first such time is the one `open` read.
- FC4. Clones of a `FileClock` read the same file and share that last time.
- FC5. A sleep completes at the first poll at which `now() >= deadline`, with `now()` read from the file at that poll, never when the sleep is created. Such a poll uses no timer, so a sleep that is due completes at its first poll with or without a runtime.
- FC6. A poll at which `now() < deadline` returns `Pending`. If no timer of this sleep is pending, the poll first sets a Tokio timer for `POLL_INTERVAL` of real time; a timer that is still pending is kept. When the timer fires, the waker of the latest poll is woken and the next poll starts again at FC5. So real time alone never completes a sleep, and once the file shows a time at or after the deadline, a sleep that is polled when it is woken completes within two poll intervals of timer time. Such a poll must run on a Tokio runtime with the timer enabled, as in SC4.
- FC7. `sleep(duration)` is the default method of the trait: the deadline is the time in the file when `sleep` is called, plus `duration`.

### The clock of a process

- CE1. `TEST_CLOCK_ENV` is `"PERO_TEST_CLOCK"`.
- CE2. When the environment of the process has no variable of that name, `clock_from_env()` returns `Ok` with a clock that behaves as `SystemClock` does.
- CE3. When the variable is set, to any value, the empty one included, `clock_from_env()` returns what `FileClock::open(value)` returns: the clock, or its error. It never falls back to the system clock. An empty value therefore gives `ClockError::Read` with an empty path.
- CE4. The function reads the environment at every call and keeps nothing.

### Process ids

- PI1. `Pid::new(raw)` is `Ok` for `raw` from 1 to 2 147 483 647 and `Err(PidError::OutOfRange { raw })` for 0 and for every larger number. `get()` returns the number.
- PI2. `Display` writes the number in decimal. Ids order as their numbers do.
- PI3. `Pid::current()` is the id of the calling process, equal to `std::process::id()`.

### The start of a process

- PS1. The text of a `ProcessStart` is 1 to 80 characters, each one of `a` to `z`, `0` to `9`, `:` and `-`; as a regular expression, `^[a-z0-9:-]{1,80}$`. `FromStr` accepts exactly such text and keeps it as it is; any other text gives `ProcessStartError::Malformed { value }`, with `value` the whole input. `Display` and `as_str()` give the text back. Two values are equal exactly when their texts are equal.
- PS2. `process_start(pid)` returns `Ok(Some(start))` when a process with this id exists, has not ended, and may be inspected by the calling user. A process of the calling user may always be inspected, and so may any process when the caller is root.
- PS3. The value is the same at every call for as long as the process lives. It does not depend on the moment of the call or on the system clock.
- PS4. On Linux the text is `linux:` + the boot id + `:` + the start time: the boot id is the content of `/proc/sys/kernel/random/boot_id` without surrounding whitespace, and the start time is field 22 of `/proc/<pid>/stat`, in the digits written there. Example: `linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345`. On macOS the text is `macos:` + the start time of the process in microseconds since 1970, in decimal, as the kernel recorded it (`pbi_start_tvsec` × 1 000 000 + `pbi_start_tvusec` of `proc_pidinfo` with `PROC_PIDTBSDINFO`). Example: `macos:1798167600123456`.
- PS5. `process_start(pid)` returns `Ok(None)` when no process has this id, and when the process with this id has ended and only waits to be collected by its parent.
- PS6. When the system refuses to show the process to the calling user, the result is `Err(ProcessError::NotPermitted { pid })`. macOS refuses for every process of another user unless the caller is root. Linux refuses only where `/proc` is mounted so that it hides other users’ processes; otherwise it shows the start of any process.
- PS7. Any other failure is an error and never `Ok(None)`, so that a system that cannot answer is not taken for a dead process. On Linux: `ProcessError::Read { pid, path, source }` when a file cannot be read, and `ProcessError::Malformed { pid, path }` when its content is not what PS8 expects. On macOS: `ProcessError::Os { pid, source }`.
- PS8. The Linux reading, in this order. (a) The boot id file is read first; it must hold, without surrounding whitespace, 1 to 40 characters from `0` to `9`, `a` to `f` and `-`. If it cannot be read the result is `Read`, also when the process does not exist; other content is `Malformed`. (b) `/proc/<pid>/stat` is read; when it does not exist, or the read reports that there is no such process, the result is `Ok(None)`; when permission is denied, `NotPermitted`; any other failure is `Read`. (c) The fields are counted after the last `)` of the content, because the second field is the command name in parentheses and may itself hold spaces and parentheses; the first field after it is the state, field 3. The state `Z`, `X` or `x` gives `Ok(None)`. (d) Field 22 must be 1 to 20 ASCII digits. A missing `)`, a missing field or other characters give `Malformed`.
- PS9. `process_is_alive(pid, start)` is `Ok(true)` exactly when `process_start(pid)` is `Ok(Some(s))` with `s == *start`. It is `Ok(false)` when `process_start(pid)` is `Ok(None)`, is `Ok(Some(s))` with another value, or is `Err(ProcessError::NotPermitted { .. })`. Every other error is returned as it is.

### Signals

- SG1. `Signal::Terminate` is SIGTERM and `Signal::Kill` is SIGKILL.
- SG2. `SignalTarget::Process(pid)` means the one process with this id and no other member of its group. `SignalTarget::Group(pid)` means every process of the process group whose id is `pid`. `pid()` returns the id of either. `Display` writes `process <id>` or `process group <id>`.
- SG3. When the id is 1, `send_signal` returns `Err(SignalError::Protected { target })` for both targets and both signals, and does not call the system.
- SG4. `Ok(SignalOutcome::Sent)` means that the system took the signal for at least one process. It is not proof that a process was running: a process that has ended and waits to be collected takes a signal too. A signal for a group reaches the processes that are in the group at the moment the system handles the call. On macOS a process that a member of the group is creating at that very moment can miss it: measured in the prototype, 1 time in 300, with a shell that had just begun to start a child. The Linux kernel starts such a creation again when a signal for the group comes in, so there the gap does not exist; that is taken from its source and was not measured here.
- SG5. `Ok(SignalOutcome::NoSuchProcess)` means that the system knows no process, or no process group, with this id.
- SG6. When the system answers “not permitted”, the result is `Err(SignalError::NotPermitted { target })`, with one exception, on macOS only. macOS gives that answer also for a group in which no process took the signal because each has ended and waits to be collected; Linux does not. So on macOS, for `SignalTarget::Group(pid)`, if `process_start(pid)` is `Ok(None)`, the result is `Ok(SignalOutcome::NoSuchProcess)`. The code takes the system from `Platform::current()`, so both branches are compiled on both systems. A known limit: macOS answers the same when the leader has ended and the processes left in the group belong to another user. The two cannot be told apart without listing the group, which the first version does not do, so that case gives `NoSuchProcess` on macOS and `NotPermitted` on Linux.
- SG7. So for a process or a group whose processes have all ended and are not collected yet, the result is `Ok` on both systems, with `Sent` or `NoSuchProcess` as the system has it, and never an error.
- SG8. Any other answer of the system is `Err(SignalError::Os { target, source })`.

### Users

- US1. `current_uid()` is the effective user id of the calling process. It cannot fail.
- US2. `user_by_uid(uid)` asks the user database of the system, with whatever sources the system is set up to use. For a user that exists it returns `Ok(Some(user))` with `user.uid == uid` and `user.name` the user’s name.
- US3. `user.groups` holds the name of the user’s primary group and of every other group the user is a member of, as the system’s group list for that user gives them. The list is sorted by the bytes of the names and holds each name once. A group id that has no name, or whose name is not UTF-8, is left out.
- US4. For a user id that no user has, the result is `Ok(None)`.
- US5. A name that is not UTF-8 gives `UserError::NameNotUtf8`. A failure of the user lookup gives `UserError::Lookup`, and a failure of the group list or of a group’s lookup gives `UserError::Groups`.
- US6. Nothing is cached: a change of a user’s groups is seen by the next call. A call may wait for the system’s directory service, so it can be slow on a machine that takes its users from the network.

### Host name

- HN1. `host_name()` returns the name that `gethostname` reports, which is what `uname -n` prints, unchanged: it is not shortened and not looked up.
- HN2. A failure of the call gives `HostNameError::Os`; a name that is not UTF-8 gives `HostNameError::NotUtf8`.

### Atomic write

- AW1. On success the file at `path` holds exactly `bytes`, for any length, zero included, and for any byte values.
- AW2. The data is first written to a temporary file in the same folder, named `.` + the file name of `path` + `.tmp`: for `runs/state.json` it is `runs/.state.json.tmp`. A `path` that is only a file name is written in the current folder. When all bytes are written, the temporary file is renamed to `path`. Nothing is flushed to disk, neither the file before the rename nor the folder: the function never asks the system to write its buffers out.
- AW3. So a reader of `path` sees, at any moment while the system runs, the whole old content or the whole new content, and the old content stays in every other name of the old file: a hard link to it keeps the old bytes. The rename replaces the entry `path` itself: when `path` is a symbolic link, the link is replaced by a regular file and the file it pointed to is not changed.
- AW4. On success no temporary file is left. A temporary file of that name left by an earlier, interrupted write is overwritten and does not stand in the way.
- AW5. The written file has the permissions of a newly created file (0o666 without the bits of the mode mask), also when it replaces a file with other permissions.
- AW6. A `path` without a file name, such as `/`, `..` or the empty path, gives `AtomicWriteError::NoFileName { path }`, and nothing is written. So does a `path` that asks for a folder: one whose bytes end with `/`, or whose last part is `.` or `..`, such as `a/`, `a//` and `a/.` (135, O10: the same rule and the same private function). The system is not asked for such a path and no temporary file is created, so the rename is never given it. (Text of 037: the last two sentences.)
- AW7. When the temporary file cannot be created, for example because the folder does not exist or the temporary name is taken by a folder, the result is `AtomicWriteError::Create { temp, source }` with `temp` the path of the temporary file. No folder is created. The temporary name is five bytes longer than the file name, so where a name may have 255 bytes, a file name of more than 250 cannot be written and gives this error.
- AW8. When writing fails, the result is `AtomicWriteError::Write { temp, source }`. When the rename fails, for example because `path` is a folder, the result is `AtomicWriteError::Rename { temp, path, source }`.
- AW9. After any error, what was at `path` before is unchanged, and a temporary file that this call created or overwrote is removed again. If that removal fails too, the first error is the one returned. What the call could not open is left alone: a folder that holds the temporary name stays, with what is in it.
- AW10. The function relies on the design rule that a file has one writer: two calls for the same `path` at the same time are not supported. It creates no folders and takes no lock.
- AW11. What a crash leaves. When the calling process dies at any moment of a call, by the kill signal included, `path` is as it was before the call or holds the whole new content, and all that the call can leave behind is its temporary file, which the next call for the same `path` overwrites (AW4). This is the failure the concept names. Nothing is promised after a crash of the whole machine, which is a power failure or a failure of the kernel. A file that was written shortly before such a crash, before the system had written its buffers out by itself, can then hold the old content, the new content or, on some file systems, nothing or only a part; a file that was new can be missing. Whoever reads a file that this function wrote expects that it can be damaged after such a crash (section 11).

### Workspace

- W1. The root `Cargo.toml` and `CLAUDE.md` hold the lines of sections 3.1 and 3.2, and change in nothing else.
- W2. The manifest of the crate is the one of section 4.
- W3. The source of the crate follows rules L1 to L6.
- W4. `scripts/check.sh` passes on Linux and on macOS, and Cargo prints no warning about an unused dependency.
- W5. The lint of the whole workspace passes for the other system too, on the machine where the task is developed. On a Mac the command is `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`; on a Linux machine it is the same command with `--target aarch64-apple-darwin`. It exits with 0. This is the lint that `scripts/check.sh` runs on the runner of the other system, so a warning counts as an error. Who runs it, when, and what happens on a machine without the target is in section 8, “The other system, before the push”.

## 7. Who uses what

| Item | Used by |
| --- | --- |
| `clock_from_env`, `TEST_CLOCK_ENV` | 020: the binary creates its one clock at start, and warns in the log when the variable is set. 120: the daemon passes the variable to the wrapper and never to a step |
| `SystemClock`, `FileClock` | 020: the acceptance test harness; through `clock_from_env`, every mode of the binary |
| `Platform` | 232: a systemd unit or a launchd setup. 230: the daemon’s log file exists only on macOS |
| `Pid`, `ProcessStart`, `process_start` | 120: the id and the start of the wrapper process go into the step state |
| `process_is_alive` | 212: after a restart, is a step without a result file still running. 203: a lost step |
| `send_signal` | 120: on a timeout or a cancel, the termination signal, the wait, then the kill of the whole group. 200: a cancel reaches the wrapper |
| `user_by_uid` | 140: the name and the groups of the user on the socket. 150: the identity of every request |
| `current_uid` | 232: the user the service is set up for. 140: the daemon’s own user |
| `host_name` | 200: the machine in the step state |
| `write_atomic` | 110, 111: every state file. 120: the result file of the wrapper. 221: workflow files of an API-managed space and the accepted copy. 020: the harness may write the test clock file with it |

## 8. How it is tested on both systems

CI runs `scripts/check.sh` on Linux and on macOS, so every test below runs on both. The rules: no network, temporary folders, no real time.

- **No real time.** A test never sleeps and never measures. Where a clock has to wait, the test runs under `#[tokio::test(flavor = "local", start_paused = true)]`: Tokio’s timer then moves only when the test calls `tokio::time::advance`, and the test polls the sleep by hand. A test never awaits a sleep or a task that the implementation would have to wake: it advances the timer and then checks a count of wake-ups or a flag, so a wrong implementation fails an assertion and does not hang. The integration tester also runs the acceptance tests of this task ten times in a row and looks at how long each run takes (test case 82).
- **Real processes.** The tests of processes and signals start `sleep 30`, `true` and `sh -c …`, which exist on both systems. A test signals a group only when no process of the group is still about to start another one (SG4): each script prints its line after its last `&`, and the test reads that line first. The first script of the prototype did not keep to this, and one run in some hundreds then waited for a `sleep 30` that the signal had missed. A test waits only for an event: the exit of its child, the end of its output, or a state that it polls for in a loop of at most ten million rounds with `std::thread::yield_now()` between them. The helper `sleep 30` ends by itself, so a wrong implementation makes a test fail after at most 30 seconds, and a test that fails early leaves no process behind for longer than that. The watchdog helper of task 020 does not exist yet and is not needed.
- **The system as the witness.** Where the crate reports what the system knows, the test asks the system another way and compares: `uname -s` for the platform, `uname -n` for the host name, `id` for the user and the groups, the date of a file that the test has just written for the system clock, `/proc` read by the test itself for the Linux form of a process start.
- **Run-time branches.** A test that expects different things on the two systems branches on `Platform::current()`, so both branches compile everywhere. The acceptance crate uses no `cfg(target_os)`.
- **The environment variable.** A test cannot set a variable of its own process without `unsafe`. The test of `clock_from_env` therefore starts a child process with the variable set, or removed, and reads what the child prints. The child can be the test executable itself, started again with the name of one helper test that prints `clock_from_env()` and does nothing unless a marker variable is set.
- **A writer that dies.** The failure that `write_atomic` is there for, the death of the writing process (AW11), has a test of its own. A child, again the test executable itself, writes one file over and over; the test kills it with the kill signal at a moment it does not choose, and then finds the whole content of one of the two writes, and at most the temporary file next to it. In the prototype the kill left the temporary file behind in 13 to 23 of 40 rounds, so it does land inside a write, and the same check caught a writer that writes in place, without the rename, in 15 to 23 of 40 rounds. The 40 rounds took about half a second. The child ends by itself after a fixed number of writes, about 20 seconds in the prototype, so nothing is left behind when the test dies first. What a crash of the whole machine leaves cannot be tested.

| Item | Tested on both systems by | Only on Linux | Only on macOS | Left to the reviewer |
| --- | --- | --- | --- | --- |
| `Platform` | Comparing with `uname -s` | | | O2, the build error |
| `SystemClock` | The date of a new file lies between two readings; due sleeps complete without a runtime; under the paused timer a sleep for the year 9998 stays pending and its waker is woken once in 30 seconds, and the waker of a sleep of 10 seconds is woken within 11. Unit tests drive the waiting loop with a time of their own, and the conversion with times outside the range (L5) | | | SC7 |
| `FileClock` | Files in a temporary folder; the paused timer for sleeps, with a waker that counts its wake-ups | | | |
| `clock_from_env` | A child process with and without the variable | | | CE4 |
| `Pid`, `ProcessStart` text | Plain values | | | |
| `process_start`, `process_is_alive` | The own process, a child, a child that ended and is not collected, an id that cannot exist. Unit tests of the Linux reading against a folder (L5) | The text equals what the test reads from `/proc` itself; the real `/proc` | The text is `macos:` and a plausible time; process 1 gives `NotPermitted` | `Os` |
| `send_signal` | Children in their own groups; an id that cannot exist; id 1; a process of root, when the test is not root | | The group of ended processes answers “not permitted” there, and the result is still `Ok` | `Os` |
| `user_by_uid`, `current_uid` | Comparing with `id` for the current user and for root; a user id that `id` does not know | | | US5, the errors |
| `host_name` | Comparing with `uname -n` | | | HN2, the errors |
| `write_atomic` | Files, hard links, symbolic links and permissions in a temporary folder; a second thread that reads while the file is replaced; a writer that is killed in the middle. That nothing is flushed, by the text search of L6 | | | `Write`; what AW11 says about a crash of the machine |

**The other system, before the push.** The sessions that develop, review and test run on one machine, a Mac in this loop, and a task is pushed once, when it is ready. So no test of the Linux branch runs before the push, and a red Linux job on GitHub sends the task back to development and through code review again, as “Push once per task” says. What can be done before the push is done: the Linux branch is type-checked and linted on the Mac, with the command of W5. It is the lint of `scripts/check.sh` with `--target` added, for the whole workspace, the acceptance tests included, and with warnings as errors. `cargo check` does not replace it: it exits with 0 on a warning, for example on an import or a helper function that only the macOS branch uses, and the lint on the runner then fails, as a probe of design review 1 showed. Checked on the task branch on 2026-12-27: the command passes for the workspace as it is before development, and the same lint passes for the prototype of this crate with its unit tests. The command for a Linux machine was not tried: no session of this loop runs on Linux.

The step is required of three roles, and each writes one line with the result into its file:

- The developer runs it before every hand-over to code review, after `scripts/check.sh`, and writes the result in `notes.md`. A failure is fixed before the hand-over.
- The code reviewer runs it at every iteration and writes the result in `code-review-N.md`. A failure is a P1 finding against W5, with the output.
- The integration tester runs it as test case 83 and writes the result in `integration-N.md`. A failure is a failed integration test.

A machine may lack the target of the other system. Cargo then stops with ``error[E0463]: can't find crate for `core` `` and the note that the target may not be installed. No session installs a target: `rustup` is not in the allowlist. The session then writes `Lint for <target>: not checked, the target is not installed` in place of the result. That line is not a finding against the code, and the other system is in that case first linted by GitHub Actions. The machine of this loop has the Linux target, so there the step is always run.

Only the run of the Linux branch then waits for the runner. The design keeps small what can fail only there: the Linux reading of a process start is plain `std` code with unit tests that run on both systems (L5); every foreign function that both systems have is called through one piece of code; and the two type differences between the systems are named in section 9.

## 9. Dependencies

| Dependency | Used for | Reason |
| --- | --- | --- |
| `libc`, new in `[workspace.dependencies]` | The seven foreign functions below | Decision D1. Already in `Cargo.lock`; nothing is added to the build |
| `pero-contracts` | `Clock`, `SharedClock`, `Sleep`, `Timestamp`, `TimestampError`, `Duration` | The clocks implement its interface |
| `thiserror` | The error enums | 010, decision D15 |
| `tokio` with `time` | The timer of the two clocks | 010, decisions D1 and D12. The feature `time` adds no crate |
| `tempfile` (tests only) | Temporary folders | `CLAUDE.md`: tests work in temporary folders |
| `tokio` with `macros`, `rt`, `test-util` (tests only) | The paused timer | Tests never wait for real time |

The foreign functions, all from `libc`: `kill`, `geteuid`, `gethostname`, `getpwuid_r`, `getgrouplist`, `getgrgid_r`, and on macOS `proc_pidinfo`. Linux needs no foreign call for the start of a process: it reads `/proc`.

### What makes each foreign call sound

The code rule asks for a written reason next to every `unsafe`. For the seven calls the reason is this table: the `// SAFETY:` comment of a block names the conditions of its row, and the code keeps them (L2). The code reviewer checks both against the table (test case 78).

Three conditions hold for all seven calls:

- Every pointer that a call is given points into a local value that lives until the call has returned. No such pointer, and no pointer that a call has given back, is kept after the function that made the call returns.
- A buffer of bytes or of group ids that a call fills is initialised before the call, with zeros. So it is read afterwards as an ordinary slice, without `unsafe`, and a length that the system reports can never make the code read beyond the buffer.
- Every call may be made from any thread. The two lookups are the forms with `_r`, which write only into the memory of the caller. `getpwuid` and `getgrgid`, which give back memory that later calls change, are not used.

| Call | What holds when the call is made | What holds when its result is read |
| --- | --- | --- |
| `kill` | It takes two integers and no pointer, so no value makes it unsound. Which numbers reach it is a matter of behaviour: SG3 and the range of `Pid` | Only the return value is read |
| `geteuid` | It takes nothing and cannot fail | Only the return value is read |
| `gethostname` | The pointer and the length describe one initialised buffer, and the length is not larger than the buffer | The name is taken from the buffer as a slice: it ends at the first zero byte or, when there is none, at the end of the buffer. The system may leave no zero byte when it cuts a name that does not fit, so the buffer is never read as a C string through its pointer |
| `getpwuid_r` | One pointer points to memory for one `passwd` that the call may write; the buffer pointer and the length describe one initialised buffer; the last pointer points to a pointer that the call may write | The `passwd` is read only when that last pointer is not null: the system sets it only when it has filled the structure. `pw_name` then points to a zero-terminated string inside the buffer, not to memory of its own. The name is copied into an owned value before the buffer is grown or dropped and before the buffer is given to another call. No other pointer of the structure is followed |
| `getgrgid_r` | The same, with memory for one `group` | The same, with `gr_name`. `gr_mem` is not followed |
| `getgrouplist` | The name is a zero-terminated string made from the name of the user. The list pointer describes one initialised buffer of entries of the system’s type, which has 32 bits on both systems. The count that is passed in is the number of entries of that buffer | The return value is looked at first. After -1 the count is not used to read anything: on Linux it then holds the number of groups the user has, which is larger than the buffer. After any other return value no more entries are read than the buffer has, whatever the count says, and a negative count is read as none |
| `proc_pidinfo` with `PROC_PIDTBSDINFO`, on macOS | The pointer and the size describe memory for one `proc_bsdinfo` that the call may write | The structure is read only when the return value equals its size: only then has the system written all of it |

### Notes for the developer

They are not behaviour; the reviewer checks them by reading.

- `c_char` is signed on x86-64 and on macOS, and unsigned on Linux on ARM. Convert a buffer pointer with `.cast()`, never with a named integer type.
- `getgrouplist` takes the groups as `gid_t` on Linux and as `c_int` on macOS; both are 32 bits. On both systems a buffer that is too small makes it return -1. Linux then writes the number of groups the user has into the count; what macOS leaves there is not relied on. Double the buffer and call again, up to 65 536 groups, then fail with `UserError::Groups`.
- `getpwuid_r` and `getgrgid_r` give their error as the return value and not in `errno`. They report “not found” as a null result with the return value 0, and some sources of the C library report it with the return value `ENOENT` or `ESRCH`; treat all three as “not found”. `ERANGE` means that the buffer is too small: double it, up to 1 MiB. For `kill`, `gethostname` and `proc_pidinfo` the error is in `errno`: take it with `std::io::Error::last_os_error()` directly after the call.
- On macOS `proc_pidinfo` returns the number of bytes it wrote, which is the size of `proc_bsdinfo` on success; otherwise the error is in `errno`: `ESRCH` for no such process, `EPERM` for a process of another user. A process that has ended and is not collected is reported with `pbi_status == SZOMB`.
- The size of a `Pid` guarantees that the conversion to `pid_t` cannot fail and that the negation for a group cannot overflow.
- A sleep is a future written by hand, with `poll`: it reads the time, and only then looks at its timer. An `async` block that awaits `tokio::time::sleep` in a loop reads the time only after a timer has fired; that is not SC2 and FC5, and the acceptance tests tell the two apart. Keeping the timer as `Pin<Box<tokio::time::Sleep>>` needs no `unsafe`.

## 10. Files this task may touch

- `crates/pero-platform/**`, new
- The root `Cargo.toml`, only the two lines of section 3.1; `Cargo.lock`
- `CLAUDE.md`, only the row of section 3.2
- `docs/open-questions.md`, `tasks/014-platform/**`

The acceptance test author touches `tests/acceptance/Cargo.toml`, only as section 3.3 says, and adds the test files of this task in a folder of their own, `tests/acceptance/tests/platform/`.

Tasks 011 and 012 run at the same time and work inside `crates/pero-contracts`. They do not touch the root `Cargo.toml` or `CLAUDE.md`. If one of them adds a line to `tests/acceptance/Cargo.toml` next to a line of this task, the merge with main at publish time shows a conflict; the lines of both sides are then kept.

## 11. Split and notes for other tasks

This task stays one pull request: about seven hundred lines of code in one new crate, of which the folder `src/sys/` is the part to read with most care. No task is split off.

Notes for existing tasks:

- **012-contracts-state.** Settled: nothing is asked of it, and this task needs no change for it. Its design, approved in its iteration 2, records a process as `ProcessRef { pid: u32, start: String }`: the text of a `ProcessStart` as a plain string that the contract neither checks nor interprets, next to the number of the process id. The pattern `^[a-z0-9:-]{1,80}$` and the range of the id are rules of this crate alone. The task that fills the member writes `Pid::get()` and `ProcessStart::to_string()`; the task that reads it converts back with `Pid::new` and `parse()`, and both conversions can fail, because the file admits more than the two types do.
- **020-skeleton.** The binary’s runtime is built with the timer enabled (`enable_time`), or no sleep of either clock can wait (SC4). `clock_from_env()` returns an error to report and exit with; `std::env::var_os(pero_platform::TEST_CLOCK_ENV)` tells whether the process runs on the test clock, for the warning in the log. The harness replaces the clock file with a rename; `write_atomic` does that. A pending sleep of the test clock reads the file a hundred times a second.
- **110, 111, 221.** A folder that is written with `write_atomic` can hold a stale file named `.` + name + `.tmp` after a crash. Whoever lists such a folder skips names that start with a dot. The function creates no folders. It has no argument for permissions: a file that others must not read is protected by the permissions of its folder, and a task that needs more records a task for this crate.
- **110, 111, 120, 212, 221: a file that cannot be read.** `write_atomic` flushes nothing to disk (D12, AW11). After the death of the daemon or of the wrapper every file it wrote is whole. After a crash of the whole machine a state file, a result file, an active run marker or an accepted copy that was written shortly before can be empty, cut short or missing. Such a file is to be expected then and is not a defect of the state store: reading it gives a typed error, and the task that reads it decides what the run or the workflow becomes. An empty or shortened file is not a missing one. If one of these files is worth a flush to disk, that is a task for this crate and a decision of the person (assumption B8).
- **120-wrapper-run.** `process_group(0)` of `std` or Tokio starts the step in its own group; its group id is the id of the started process. `SignalOutcome::Sent` does not prove that anything was running (SG4): wait for the exit of the child, not for the outcome. `NoSuchProcess` for a group does not prove on macOS that no process of another user is left in it (SG6). On macOS one signal for a group can miss a process that is being created at that moment (SG4): whether the kill of the group is repeated until the answer is `NoSuchProcess` is this task’s decision. A `ProcessStart` stays the same when the process replaces its program with `exec`.
- **140, 150.** The user id of the peer comes from `tokio::net::UnixStream::peer_cred()`. `user_by_uid` can wait for a directory service (US6); whether to cache it or to call it on a blocking thread is their decision. A user id without a name gives `None`.
- **210-scheduler-schedule.** Every pending sleep of the system clock wakes once in 30 seconds (SC3). Keep the number of long sleeps small: one sleep for the next moment something is due, not one for each workflow.
- **212-scheduler-recovery.** An `Err` of `process_is_alive` means “unknown”, not “dead”: do not mark a step as lost on it. A daemon that is restarted as another user sees the steps of the old user as not alive (D4). A restart after a crash of the whole machine can meet a marker or a state file that cannot be read, as the note above says; after such a crash no step is alive either.
- **232-ops-install.** `Platform::current()` and `current_uid()` are what this crate gives; the paths of the service files are the task’s own.
- **301.** The memory of the daemon is read with `ps -o rss= -p <pid>` on both systems; this crate measures nothing.
- **A later task that changes `crates/pero-platform`** takes statement W5 and test case 83 over as they are: the lint for the other system is not part of `scripts/check.sh`. Whether that script should run it is a question for the main session, which owns the setup files; this task does not need it.

## 12. Assumptions

Each is recorded in `docs/open-questions.md` under `## 014-platform`. The same section holds one question that this task leaves to 120-wrapper-run, whether the kill of a group is repeated (SG4), and two notes for the person. The first is the flush to disk that B8 leaves out: the person had not decided when this iteration was written, so the note says what is lost without the flush and what the flush would cost, for the person to overrule the assumption. The second, the Linux target of the development machine, is answered: the target is installed (section 8).

- B1. The start of a process is recorded as an opaque text: on Linux the boot id and the start time in clock ticks, on macOS the start time in microseconds. It is not a UTC timestamp.
- B2. A process that has ended and waits to be collected is not alive.
- B3. A process that the daemon’s user may not inspect is not alive.
- B4. Only the termination signal and the kill signal are sent; process 1 and group 1 are never signalled; a missing process is an outcome and not an error; on macOS a group that answers “not permitted” and whose leader has ended counts as gone.
- B5. The groups of an identity are the groups of the operating system user, by name; a group without a name is left out; the user id of a process is its effective one.
- B6. A sleep of the system clock reads the system time again at least every 30 seconds.
- B7. The test clock file holds one timestamp, with whitespace around it allowed; an unreadable file keeps the last time; a pending sleep reads the file every 10 milliseconds; a set variable with an unreadable file is an error at start.
- B8. An atomic write uses the fixed temporary name `.` + name + `.tmp` and flushes nothing to disk, neither the file before the rename nor the folder. It protects against the death of the writing process, which is what the concept asks for, and not against a crash of the whole machine, after which a file that was written shortly before can be empty, cut short or missing (AW11). The new file has default permissions.
- B9. The machine in the step state is the host name as `gethostname` reports it.
- B10. The first version needs no new session, no mode mask, no peer credentials and no measurement from this crate.
