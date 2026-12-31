# 117-state-probe-files: a place in the data root for a command without a run

Design pass 1, iteration 1. Crate: `pero-state`.

## 1. Scope

The board line: “Asked for by the 220 design (it answers finding 12 of 110 design review 1): a place in the data root for a command that has no run, for the probe (223) and for the default failed notification of the gate (222), following the link rule of 113 from the start. Not after 116, which waits for the person.”

Every command that Pero starts runs through the wrapper, and the wrapper writes two files, the step result and the log, into a folder that the daemon names. For a command of a run that folder is in the run folder (110, `attempt_files`). Two later tasks start a command that belongs to no run: the probe of `pero check` (223; 220, section 8) and the default failed notification of the reload gate (222). This task gives the state store one place for such a command.

In scope:

- The layout of that place below the data root (section 7).
- One new trait of the state store, `CommandStore`, with five methods, implemented by `FileStore`: make a place, read the step result in it, read the end of the log in it, remove it, and sweep what an earlier daemon process left (section 5).
- The rule of the crate on links (113, D11 and PK1 to PK5) for all five, from their first version.
- The rules that 222, 223 and 300 follow when they use the interface (section 12).

Out of scope:

- Starting a command. This task starts no process and does not depend on `pero-wrapper`; 222 and 223 start the wrapper.
- The probe itself, its environment, its time limit and its finding (223; 220, section 8), and the notification of the gate (222).
- Any change of `pero prune` or of `pero-ops` (section 10 says why none is needed).
- Any change of `pero-contracts` (decision D1).
- Bringing the methods of 110, 111 and 112 to the rule on links (`116-state-links`), the open of a log with `pero_platform::open_regular` (`115-state-log-open`), and the file that marks a data root (`118-state-root-marker`; the specification of 230 names that task `117-state-root-marker`, which is the same task under an id that the board gave to this one).
- Keeping the output of such a command for later reading (assumption CA1).

The decision of the person of 2026-12-30, that a secrets file or a workflow source may sit behind a symbolic link that is replaced while the daemon runs, does not touch this task: it withdraws a condition for the spaces root and the apps root, and says that for the data root the condition stands. Every path of this task lies below the data root.

## 2. Decisions

Each decision names the text it follows from. A decision that the concept does not cover is an assumption: it is listed in section 14 and in `docs/open-questions.md` under `## 117-state-probe-files`.

- **D1. One new trait in `pero-state`, and no contract change.** The interface of the state store is a small number of traits, one per subject, that live in `pero-state` and are implemented by the one value `FileStore` (110, D1). `CommandStore` is the sixth. It uses only types that exist: `pero_contracts::RunId`, `pero_contracts::state::StepResult`, `pero_contracts::state::ReadError`, and `LogRead` and `ReadLogError` of this crate. `pero-ops` is bounded by `S: PruneStore` alone (230, L2), so the second process, `pero prune`, cannot reach the new methods.
- **D2. The place is a folder of its own at the top of the data root: `commands/<command id>/`.** Concept, “Layout on disk and configuration”: the daemon writes only into the data root; `CLAUDE.md`, design rules: only the daemon knows the file layout, and all state access goes through the state store interface. The folder is not below `runs`: a listing of the runs, the cleanup and its size rule look at everything below `runs` (114; 113, PO1 and PZ1), and a space may have any name. `PruneStore` looks at no entry of the data root but `runs` and `active` (113, PN5), so a new name at the top is invisible to it. The names taken at the top are `runs`, `active` (110), `workflows` (111), `daemon.log` (230, D21) and the default socket `pero.sock` (130); `commands` is none of them.
- **D3. One folder per command, named by an id that the caller makes.** The wrapper names every command by a run id, a step key and an attempt, and writes them into the step result (120). So the id of a place is a `pero_contracts::RunId`, which the caller makes with `RunId::new(now, entropy)` and also hands to the wrapper. `CLAUDE.md`, “Randomness” and “Clock”: the caller passes the random value and the time in; the store reads no clock and uses no randomness. The step key and the attempt are in no path. Assumption CA5.
- **D4. A place holds the two files of the wrapper under fixed names, `result.json` and `output.log`, and the store writes nothing into it.** `CLAUDE.md`: every state file has exactly one writer; the wrapper writes the step result. The wrapper also uses its two temporary names beside them, `.result.json.tmp` and `.output.log.tmp` (124). A place has no document of its own, so this task adds no format version: the result is the `StepResult` of 012 and the log is the format of 015. A probe gets none of the variables of a run (220, L4), so a place has no output folder. Assumption CA6.
- **D5. `commands` and every place are made with the mode `0o700`.** A probe runs with the secrets of its step (concept, “Preflight check”, layer 3); the wrapper masks them in the log (`CLAUDE.md`), and a mask does not catch a value that the command prints in another form. Nobody but the daemon and its wrapper reads a place. The files inside are made by the wrapper with the mode of a new file and are held by the folder. The store changes the mode of nothing that exists. Assumption CA4.
- **D6. The rule of the crate on links, from the first version** (113, D11, PK1 to PK5; the board line). No method goes through a link below the data root: every folder is looked at without following before anything is listed, read or removed in it, a place is made by a creation that fails when anything has its name, a file is read only after a look of the same call showed a regular file, and a tree is removed with a removal that follows no link. The limit of PK5 holds here too and is stated in section 8.8.
- **D7. A store value owns a place in memory, from `create_command` until `remove_command` succeeds.** As a value owns a run (110, N and W), with one difference: there is no marker on disk, because nothing ever takes a place over. A value that was just built owns nothing, which is what makes the sweep of D9 safe without a clock. Assumption CA7.
- **D8. A place is removed as a run folder is: one rename to a parked name in the same folder, then the removal of that tree** (113, D8). After the rename the name of the place is free and no path of the place exists any more, so a wrapper that still runs can create nothing in it (measured, section 11).
- **D9. What an earlier daemon process left is removed by one sweep at the start of the daemon, without a clock and without an age.** The sweep removes every parked folder and every place that the calling value does not own. `CLAUDE.md`: after a restart the daemon reads only the active run markers, never the whole history. The sweep reads no file at all: it looks at one folder, lists it once and removes. That folder never holds history, only what the commands in flight at the death of a daemon left. An age was rejected: the store would need the time, a leftover would outlive the restart that follows a crash by the length of the grace, and the daemon would need a second sweep later. Assumptions CA2 and CA3.
- **D10. The output of such a command is not kept.** The caller reads the result and the end of the log once, when the wrapper has ended, and removes the place (220, L8: “the daemon reads them once through the state store when the wrapper has ended, and the state store removes them”). What a person sees of a probe is the finding (220, L9); what a person sees of the notification of the gate is for 222 to say. So there is no retention, no rule by age, and nothing for `pero prune` to do (section 10). Assumption CA1.
- **D11. The log is read by the reader of 112.** `command_log` answers what `LogStore::read_log` answers for the log of an attempt that has ended, asked for its last entries: the same private function reads the file, so every rule of 112 on a header, a note, a damaged line, the limits and the scan holds without being written twice. There is no `after` and no `search`: nobody follows or searches the log of a probe in the first version.
- **D12. Four methods work in place, and the read of the log goes to a blocking thread.** `CLAUDE.md`, “Async runtime”: work that blocks for long, such as reading a large log, goes to `spawn_blocking`; reading and writing small state files is done in place. A place holds a handful of files, and the sweep meets only what one daemon life left. So the four futures are ready at their first poll, which is what a caller that must not yield relies on (221, notes for 300).
- **D13. One new error enum, `CommandError`; no existing enum gets a variant.** The frozen acceptance tests of 110 to 114 match the existing enums of the crate without a wildcard (113, D19), so a new variant there would break a frozen test.
- **D14. No check of the owner of the data root.** The check of 113 (PG7) guards a command that a person may start as another user. These five methods are the daemon's, like `create_run` and the removal of a marker.
- **D15. No method lists the places or reads a place of an earlier daemon.** Nobody needs such a place for anything but its removal (D10).
- **D16. No new dependency.** `Cargo.toml` of the crate and `Cargo.lock` do not change. The mode of a folder is set with `std::os::unix::fs::DirBuilderExt`, which is part of `std`.

Rejected:

| Alternative | Why not |
| --- | --- |
| A place below `runs`, such as `runs/.commands/` | The cleanup, its size rule and the run list look at what is below `runs`; a hidden folder there is a foreign entry to them, and a rule for it would change 113 and 114 |
| A folder in the system temporary directory | The daemon writes only into the data root |
| One place for all probes of one check, with a file pair per step key | A step key in a path, a second level of names and a listing, for nothing: 223 runs its probes one after another (220, L6) and reads each once |
| A document in the place that names the process of the wrapper, so that a new daemon can wait for it or stop it | A document, a format version, a liveness check and a signal for a command whose result nobody waits for any more (CA2) |
| A sweep by age | D9 |
| Keep the places and let `pero prune` remove them by age | D10; it needs a `PruneStore` method, a change of `pero-ops` and a command to read them |
| A method without an owner in memory: the sweep removes every place | One call of the sweep while a probe runs would take its files away; with D7 the sweep is safe at any moment |

## 3. Changes outside the crate

None. No file outside `crates/pero-state`, the task folder, `docs/open-questions.md` and the new acceptance target changes. No task is proposed. Section 12 holds the rules for the tasks that use the interface.

## 4. The crate

The rules of the crate stand as 110 (L1 to L5) and 113 left them, and the new code follows them:

- KL1. No public module: the new items are exported from the crate root.
- KL2. Every path and every name of the layout is built in `src/file/layout.rs`. The new code adds its paths and its name functions there, and reuses `parked_name`, `run_of_parked_name` and `run_of_folder_name` for a parked name and a place name.
- KL3. Every file operation goes through a helper of `src/file/io.rs`, so that a unit test can make the n-th operation fail, count the operations and run an action before one of them. The creation of a folder with a mode is a new helper there. The helpers `rename` and `remove_tree` report their failure as `PruneError` today; the developer either maps that error into `CommandError` or gives the two helpers a neutral error that both callers map. Either way no operation, no order and no answer of `PruneStore` changes.
- KL4. No public signature holds a `Path` or a `PathBuf`: a path is a `String`.
- KL5. The crate reads no clock, uses no randomness, starts no process, sends no signal, logs nothing and prints nothing. It names Tokio only in `blocking::off_thread` and in the cause of a `Worker` error.
- KL6. The texts `unsafe_code` and `target_os` appear nowhere below `crates/pero-state/src` (frozen case 81 of 010).
- KL7. `src/file/logs.rs` changes only in the visibility of the items that the new module calls (`read`, `Ask`, `Search`): no behaviour of `LogStore` changes.

The crate documentation in `src/lib.rs` gets a paragraph for `CommandStore`, and its paragraph on threads names the read of the log of a command as one more piece of work that leaves the calling thread.

## 5. Interface

All items are exported from the root of `pero_state`.

```rust
use std::num::NonZeroU32;

use pero_contracts::RunId;
use pero_contracts::state::{ReadError, StepResult};

/// The paths of the place of one command without a run. They are what the caller hands to
/// the wrapper; no other code builds a path of a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandFiles {
    /// The folder of the place: `<data root>/commands/<command id>`.
    pub dir: String,
    /// `<dir>/result.json`: the result file for `pero_wrapper::StepStart::new`.
    pub result_file: String,
    /// `<dir>/output.log`: the log file for `pero_wrapper::StepStart::log_file`.
    pub log_file: String,
}

/// What one sweep did.
#[derive(Debug)]
pub struct CommandSweep {
    /// The folders that the sweep removed: parked folders, and places that the value does
    /// not own. It stops at `u32::MAX`, as the other three counters do.
    pub removed: u32,
    /// The places that the value owns, which the sweep left.
    pub in_use: u32,
    /// The entries of `commands` that are neither: left, and counted.
    pub foreign: u32,
    /// The removals that failed. The sweep went on after each.
    pub failed: u32,
    /// The first of those failures. `None` exactly when `failed` is 0.
    pub first_failure: Option<CommandError>,
}

/// The interface for a command that belongs to no run: the probe of a check and the
/// notification of the reload gate. Only the daemon calls it.
pub trait CommandStore {
    /// Makes the place of the command `command` and gives its paths.
    async fn create_command(&self, command: &RunId) -> Result<CommandFiles, CommandError>;

    /// The step result that the wrapper wrote into the place, or `None` when there is none.
    async fn command_result(&self, command: &RunId) -> Result<Option<StepResult>, CommandError>;

    /// The last entries of the log that the wrapper wrote into the place.
    async fn command_log(
        &self,
        command: &RunId,
        limit: Option<NonZeroU32>,
        max_bytes: Option<NonZeroU32>,
    ) -> Result<LogRead, CommandError>;

    /// Removes the place with everything in it. `true` when this call removed a folder.
    async fn remove_command(&self, command: &RunId) -> Result<bool, CommandError>;

    /// Removes what an earlier daemon process left: every parked folder and every place
    /// that this value does not own.
    async fn sweep_commands(&self) -> Result<CommandSweep, CommandError>;
}

impl CommandStore for FileStore { /* … */ }

/// A method of `CommandStore` failed.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// The value made no place for this command, or has removed it.
    #[error("this store value has no place for the command {command}")]
    NotOwned { command: RunId },

    /// `create_command`: the value owns the place already, or something has its name.
    #[error("the place {path} of the command {command} exists already")]
    IdTaken { command: RunId, path: String },

    /// `commands`, a place or a parked name is something that is no folder: a symbolic
    /// link, whatever it leads to, a file, or anything else.
    #[error("the entry {path} is not a folder")]
    NotAFolder { path: String },

    /// The entry at the name of the result file is no regular file.
    #[error("the entry {path} is not a regular file")]
    NotAFile { path: String },

    /// The result file is no step result that this version reads.
    #[error("the file {path} cannot be used")]
    Document {
        path: String,
        #[source]
        source: ReadError,
    },

    /// The step result in the place names another command.
    #[error("the step result in the file {path} names {found}, and not the command of its place")]
    Misplaced { path: String, found: RunId },

    /// The rename of a place to its parked name failed.
    #[error("cannot move the folder {from} to {to}")]
    Park {
        from: String,
        to: String,
        #[source]
        source: std::io::Error,
    },

    /// The removal of a parked folder failed.
    #[error("cannot remove the folder {path}")]
    RemoveFolder {
        path: String,
        #[source]
        source: std::io::Error,
    },

    /// What the read of the log reports, as `LogStore::read_log` reports it.
    #[error(transparent)]
    Log(#[from] ReadLogError),

    /// Any other file operation failed.
    #[error(transparent)]
    Storage(#[from] StorageError),
}
```

`LogRead`, `ReadLogError`, `StorageError` and `FileStore` are the items that the crate exports today, unchanged. `CommandError` has exactly these ten variants and is not `#[non_exhaustive]`. No error and no report holds a byte of a result file or of a log.

`FileStore::new`, `FileStore::data_root` and the five existing traits keep their signatures. `FileStore` gets one private field, the set of the command ids that the value owns.

## 6. Removal safety

Two methods remove. The rules for the code:

- RS1. The crate calls the removal of a tree (`std::fs::remove_dir_all`, through `Io::remove_tree`) in the new module with one kind of path only: a parked name directly in `COMMANDS`, built by the layout module from the data root of the value and a command id. Never the name of a place, never `COMMANDS`, never the data root, never a path that came from a listing without passing a name function of the layout.
- RS2. The new module removes no single file and no empty folder: it has no call of `remove_file` and none of `remove_dir`.
- RS3. A rename has a place as its source and the parked name of the same id as its target, both directly in `COMMANDS`.
- RS4. Before a rename or a tree removal, the same call has looked at `COMMANDS` and found a folder (CD1, CS1).
- RS5. A name that a listing gave is used only when it is a place name or a parked name (section 7). Every other name is counted and never built into a path.
- RS6. A removal follows no link: a link inside a parked folder is removed as a link, and a link at a parked name is never handed to the removal, because the look before it shows no folder (measured for the removal itself, section 11, points 4 and 5).

The rules for the tests:

- RT1. Every store is built over `ROOT` of the test's own `tempfile::TempDir` or over the data root of the test's own `pero_acceptance::Sandbox`, and nowhere else.
- RT2. No path comes from an argument, an environment variable or the working directory.
- RT3. Before a test builds a store it checks that the canonical path of the parent of `ROOT` is the canonical path of the temporary folder it holds, and fails otherwise. In the one case that reaches the data root through a link (case 10), the check is that this canonical path is that of a folder directly in the temporary folder.
- RT4. A link that leads beside the data root leads into `OUT`, a second temporary folder of the same test, and the case asserts at its end that `OUT` is unchanged.
- RT5. No test sends a signal, and none runs `rm`. The cases 44 and 45 start a wrapper through the launcher of the harness, with a command that ends by itself at once; no other case starts a process.
- RT6. No test sleeps, reads a clock or uses the network.

## 7. Layout and terms

```
<data root>/
  commands/                       made by the first create_command, mode 0o700
    <command id>/                 the place of one command, made by create_command, mode 0o700
      result.json                 the step result, written by the wrapper (012, 124)
      .result.json.tmp            the temporary name of the wrapper for it
      output.log                  the log, written by the wrapper (015, 121, 123, 124)
      .output.log.tmp             the temporary name of the wrapper for it
    .<command id>.removed/        a place on its way out (remove_command, sweep_commands)
```

- `ROOT` is the data root of the store value: the text given to `FileStore::new` without the slashes that end it.
- `COMMANDS` is `ROOT/commands`.
- A **command id** is a value of `pero_contracts::RunId`. Its text has 25 bytes, such as `2026-12-10T03-00-00Z_0000`, with no slash, no dot and no colon.
- `DIR(c)` is `COMMANDS/` followed by the text of the command id `c`: the **place** of the command. `RESULT(c)` is `DIR(c)/result.json` and `LOG(c)` is `DIR(c)/output.log`.
- `PARKED(c)` is `COMMANDS/.` followed by the text of `c` and `.removed`.
- A **place name** is a name that is the text of a `RunId`: `name.parse::<RunId>()` succeeds. A **parked name** is a dot, a place name and `.removed`.
- A **look** is `std::fs::symlink_metadata` on a path: it follows no link at the last part. A **folder** is an entry that a look shows as a directory; a symbolic link is no folder, whatever it leads to. A **regular file** is an entry that a look shows as a regular file.
- A value **owns** a place from the moment its `create_command` succeeded until its `remove_command` returned `Ok`. Ownership is kept in memory, per `FileStore` value, and nowhere else.

The data root itself may be reached through a link (113, PK1; 110, F2): the rule on links is about what lies below it.

## 8. Behaviour

### 8.1 General

- CG1. `pero_state` exports `CommandStore`, `CommandFiles`, `CommandSweep` and `CommandError` as section 5 gives them, and `FileStore` implements `CommandStore`. A function bounded by `S: CommandStore` can call the five methods, and no method asks for a `Send` future.
- CG2. No method reads a clock, uses randomness, starts a process, sends a signal, logs or prints.
- CG3. A method looks at, lists, reads, creates, changes and removes nothing outside `COMMANDS`, with one exception: `create_command` creates `ROOT` and the folders above it when they are missing (CC1, step 3). Every other entry of `ROOT` is left as it is and is not looked at.
- CG4. `command_result` and `command_log` change nothing on disk. With no data root, `sweep_commands` answers a sweep of zeros and creates nothing.
- CG5. Every value has its own ownership: what one `FileStore` value made is not owned by another value over the same data root.
- CG6. A method that returns an error has changed nothing but what its statement says it has done up to that point.

### 8.2 `create_command`

- CC1. The order of the work:
  1. When the value owns `c`: `Err(CommandError::IdTaken { command: c, path: DIR(c) })`, with no file operation.
  2. A look at `COMMANDS`. A folder: step 4. Something that is no folder: `Err(CommandError::NotAFolder { path: COMMANDS })`. Nothing: step 3.
  3. `ROOT` is created with every folder above it that is missing, as every creating method of the store does it, with the mode that the system gives a new folder. Then `COMMANDS` is created alone, with the mode `0o700`; the answer that the name exists is no failure. Then a second look at `COMMANDS`: when it shows no folder, `Err(CommandError::NotAFolder { path: COMMANDS })`.
  4. `DIR(c)` is created alone, never with a folder above it, with the mode `0o700`, by a creation that fails when anything has the name. The answer that the name exists is `Err(CommandError::IdTaken { command: c, path: DIR(c) })`: what has the name is not looked at, not followed and not changed, whether it is a folder, a file, or a link to a folder, to a file or to nothing.
  5. The value owns `c`. The answer is `Ok(CommandFiles { dir: DIR(c), result_file: RESULT(c), log_file: LOG(c) })`.
- CC2. After `Ok`, `DIR(c)` is a folder with nothing in it. The store writes no file into a place, here or later.
- CC3. A file operation that fails in another way gives `Err(CommandError::Storage(_))` with the path of that operation; the value does not own `c` then, and what the call created stays.
- CC4. The three paths are texts built from `ROOT`: `dir` is `ROOT`, `/commands/` and the text of `c`; `result_file` is `dir` and `/result.json`; `log_file` is `dir` and `/output.log`. For the data root `/` the path starts with one slash.
- CC5. The mode. A folder that the call creates at `COMMANDS` or at `DIR(c)` has the permission bits `0o700` with the bits of the mode mask of the process taken away: it has no bit of `0o077`. A folder that exists keeps its mode: the store changes no mode.
- CC6. An id is free again after its place was removed: `create_command(c)` succeeds after `remove_command(c)` returned `Ok`, and after a sweep of another value removed `DIR(c)` and the owner called `remove_command(c)`.

### 8.3 `command_result`

- CR1. The order of the work:
  1. When the value does not own `c`: `Err(CommandError::NotOwned { command: c })`, with no file operation.
  2. A look at `COMMANDS`. Nothing: `Ok(None)`. No folder: `Err(CommandError::NotAFolder { path: COMMANDS })`.
  3. A look at `DIR(c)`. Nothing: `Ok(None)`. No folder: `Err(CommandError::NotAFolder { path: DIR(c) })`.
  4. A look at `RESULT(c)`. Nothing: `Ok(None)`. No regular file: `Err(CommandError::NotAFile { path: RESULT(c) })`; nothing is opened.
  5. The file is read whole. Gone since the look: `Ok(None)`. A failure: `Err(CommandError::Storage(_))`.
  6. The bytes are read as a `StepResult` (`StateFile::from_json`). A failure, a newer format included: `Err(CommandError::Document { path: RESULT(c), source })`.
  7. When `run_id` of the result is not `c`: `Err(CommandError::Misplaced { path: RESULT(c), found })` with `found` the `run_id` of the result.
  8. `Ok(Some(result))`.
- CR2. The store does not compare the step key or the attempt of the result with anything: it was never told them. The caller compares them with what it gave the wrapper.
- CR3. The temporary name `.result.json.tmp` is never read: a place that holds only that name has no result.

### 8.4 `command_log`

- CL1. The order of the work:
  1. When the value does not own `c`: `Err(CommandError::NotOwned { command: c })`, with no file operation.
  2. A look at `COMMANDS`. Nothing: `Err(CommandError::Log(ReadLogError::NoLog { path: LOG(c) }))`. No folder: `Err(CommandError::NotAFolder { path: COMMANDS })`.
  3. A look at `DIR(c)`. Nothing: the same `NoLog`. No folder: `Err(CommandError::NotAFolder { path: DIR(c) })`.
  4. The file at `LOG(c)` is read by the function of the crate that reads a step log (112, section 6, operations 2 and later: the look at the log path, the one open, the header, the note, the scan from the end), for the attempt number 1, as the log of an attempt that has ended, without `after`, without `search`, with `limit` and `max_bytes` as given, and with `LOG_SCAN_LIMIT`.
  5. An error `e` of that read is `Err(CommandError::Log(e))`; every path in it is `LOG(c)`.
- CL2. The answer is the `LogRead` that `LogStore::read_log` gives for a file with the same bytes that is the log of the attempt 1 of a command of a run, when that attempt has an end time and the request has no `attempt`, no `after`, no `search` and the same `limit` and `max_bytes`. So `answer.attempt` is 1 and `answer.ended` is `true`; the entries are the last entries of the log, the oldest first; a missing `limit` is 200 entries and a missing `max_bytes` is 262 144 bytes (013).
- CL3. From CL2: a log that is missing is `ReadLogError::NoLog`; a file without bytes is the log without entries; an entry at `LOG(c)` that is no regular file, a link to a log included, is `ReadLogError::NotAFile`, and nothing is opened; a file that does not begin with the header of a step log is `ReadLogError::NotALog`; a header of a newer format is `ReadLogError::Unsupported`; a line that is no entry is counted in `damaged` and is no error.
- CL4. The temporary name `.output.log.tmp` is never read.

### 8.5 `remove_command`

- CD1. The order of the work:
  1. When the value does not own `c`: `Err(CommandError::NotOwned { command: c })`, with no file operation.
  2. A look at `COMMANDS`. Nothing: the value stops owning `c`, and the answer is `Ok(false)`. No folder: `Err(CommandError::NotAFolder { path: COMMANDS })`.
  3. The place is taken away (CD2).
  4. The value stops owning `c`. The answer is `Ok(true)` when step 3 removed a tree, and `Ok(false)` when it found nothing to remove.
- CD2. **Taking a place away**, for a command id `c`:
  1. A look at `PARKED(c)`. A folder: its tree is removed, which finishes a removal that an earlier call began. Nothing: go on. Anything else: `Err(CommandError::NotAFolder { path: PARKED(c) })`, before `DIR(c)` is touched.
  2. A look at `DIR(c)`. Nothing: done. Something that is no folder: `Err(CommandError::NotAFolder { path: DIR(c) })`; the entry stays.
  3. `DIR(c)` is renamed to `PARKED(c)`. Nothing at `DIR(c)` any more: done. A failure: `Err(CommandError::Park { from: DIR(c), to: PARKED(c), source })`.
  4. The tree at `PARKED(c)` is removed. A failure: `Err(CommandError::RemoveFolder { path: PARKED(c), source })`. A tree that is gone already is no failure.
- CD3. Everything in the place goes with it, whatever it is: the two files of the wrapper, their temporary names, and anything else, a folder with files or a link included. A link is removed as a link: what it leads to is not touched.
- CD4. Every `Err` leaves the value owning `c`, so the same call can be made again; what the call did before the failure stays done. A second call after a failure of step 4 of CD2 finds the parked folder in step 1, removes it and answers `Ok(true)`.
- CD5. The call removes nothing but `PARKED(c)` and what is below it. `COMMANDS` stays, also when it is empty afterwards, and so does every other place.
- CD6. After `Ok`, nothing is at `DIR(c)` and nothing at `PARKED(c)`, unless another process put something there since.

### 8.6 `sweep_commands`

- CS1. The order of the work:
  1. A look at `COMMANDS`. Nothing: `Ok` with four zeros and no `first_failure`; nothing is created. No folder: `Err(CommandError::NotAFolder { path: COMMANDS })`.
  2. One listing of `COMMANDS`, with the name and the kind of every entry itself: a link is not followed. A failure: `Err(CommandError::Storage(_))`.
  3. Every entry is sorted into one of four groups (CS2).
  4. Every parked folder, in the byte order of the names: its tree is removed. Removed: `removed` is one more. Gone already: nothing. A failure: `failed` is one more.
  5. Every leftover place, in the byte order of the names: it is taken away (CD2). A tree was removed: `removed` is one more. Nothing was there any more: nothing. An `Err`: `failed` is one more.
  6. `Ok(sweep)`.
- CS2. The four groups, by the kind and the name that the listing gave:
  - a folder with a parked name: a **parked folder**, whoever owns its id, because a parked folder is no place any more;
  - a folder with a place name whose id the value owns: counted in `in_use` and left with everything in it;
  - a folder with a place name whose id the value does not own: a **leftover place**;
  - everything else: counted in `foreign` and left. That is every entry that is no folder, a link with a place name or a parked name included, and every folder with another name.
- CS3. After step 2 nothing ends the call: a failure of a removal is counted, the first one is kept in `first_failure`, and the sweep goes on with the next entry.
- CS4. A value that owns nothing removes every place: that is the sweep of a daemon at its start (section 9). The sweep of a value never removes or changes a place that the value owns.
- CS5. The sweep reads no file and opens none. It keeps nothing after the call.
- CS6. A second sweep directly after a sweep without failures answers `removed` 0.

### 8.7 Ownership and threads

- CO1. Ownership changes at three points only: `create_command` that returns `Ok` adds the id; `remove_command` that returns `Ok` takes it away; nothing else does. A sweep changes no ownership, and neither does a read.
- CO2. A place that another value, or a hand, removed stays owned until the owner calls `remove_command`, which then answers `Ok(false)`.
- CT1. `create_command`, `command_result`, `remove_command` and `sweep_commands` do all their work on the calling thread: their futures are ready at the first poll, on a Tokio runtime and outside one.
- CT2. `command_log` checks the ownership in place and does all its file operations, the two looks of CL1 included, in one piece of work that it hands to `blocking::off_thread`: on a Tokio runtime that is a blocking thread, and a failure of that work to finish is `Err(CommandError::Log(ReadLogError::Worker { source }))`. Outside a runtime it runs in place and the future is ready at its first poll. A future that is dropped leaves the work to end on its thread; it only reads.
- CT3. No borrow of the ownership set is held across an `await`.

### 8.8 Links

- CK1. A symbolic link at `COMMANDS` is never followed: `create_command`, `command_result`, `command_log`, `remove_command` and `sweep_commands` answer `CommandError::NotAFolder { path: COMMANDS }`, and nothing is created, read, listed, renamed or removed where the link leads.
- CK2. A symbolic link at `DIR(c)` is never followed. At creation it is `IdTaken` (CC1, step 4). For an owned id, the two reads and the removal answer `NotAFolder { path: DIR(c) }`, and the link stays. A sweep counts it as foreign and leaves it.
- CK3. A symbolic link at `PARKED(c)` is never followed and never removed: a removal answers `NotAFolder { path: PARKED(c) }` and a sweep counts it as foreign.
- CK4. A symbolic link at `RESULT(c)` or at `LOG(c)` is never read: `NotAFile`, as CR1 and CL3 say.
- CK5. A symbolic link inside a place is removed with the place, as a link.
- CK6. **The limit**, as 113 states it in PK5. A look and the operation that follows it are two steps. When a folder above the last part of a path (`ROOT`, `COMMANDS`, or `DIR(c)` for a file) is replaced by a link between the two, the system follows that link: a place is then made, a file read, or an entry with a place name renamed and removed, where the link leads. An entry at the last part that is replaced between the look and a read is opened as what it has become. Only a process of the user of the daemon, or of the administrator, can do that, and a command that Pero runs is such a process (concept, “Access to spaces”, known limitation). Closing it needs the walk of `028-platform-link-walk` and belongs to `116-state-links`, with the rest of the crate.

### 8.9 The neighbours

- CN1. No method of `RunStore`, `WorkflowStore`, `HistoryStore`, `LogStore` or `PruneStore` changes its behaviour, its file operations or their order.
- CN2. None of those methods looks at `COMMANDS`: the answers of `list_active`, of a run list, of `old_runs`, `run_standing`, `sweep_leftovers` and `runs_size` are the same with and without places, and none of them changes anything below `COMMANDS`.
- CN3. No method of `CommandStore` changes anything below `runs`, `active` or `workflows`, or any other entry at the top of the data root.

## 9. A death, a restart, and a wrapper that still runs

What a daemon process leaves when it ends, by a stop or by a death, and what the sweep of the next process does with it. The next process builds a new `FileStore`, which owns nothing (CS4).

| The process ends | On disk | The sweep at the next start |
| --- | --- | --- |
| Before `create_command` made the place | At most `COMMANDS` | Nothing to do |
| After `create_command`, before the wrapper started | An empty place | Removes it |
| While the wrapper runs | A place with the log, perhaps a temporary name | Removes it; see below |
| After the wrapper ended, before the place was removed | A place with the result and the log | Removes it; nobody reads them |
| In `remove_command`, between the rename and the end of the tree removal | A parked folder, whole or in part | Removes it |
| In a sweep | Any of the above | Removes it |

A command that still runs when the daemon ends goes on: it has its own process group, and the wrapper enforces the time limit that the caller gave it. Nobody waits for its result any more: the call that asked for a probe is gone, and the gate will look at the workflow again. So the next start removes its place under it. Measured with a plain file handle, not with a wrapper (section 11, point 6): after the rename, the wrapper goes on writing into the log file that it holds open, which has no name any more and is freed when the wrapper ends; a file that the wrapper then tries to create or to rename at a path of the place, which is the next drop of the log (123) and the step result, fails with “not found”, and the wrapper gives the log up or ends with a failure (124, NG5; 120). Nothing is created at the old path or anywhere else. Assumption CA2.

Two limits follow from D7 and are accepted:

- A command id that is made again while a wrapper of an earlier daemon still runs for the same id would let that wrapper write its result into the new place. An id is a second and one of 1 679 616 suffixes.
- Two daemons over one data root are not supported (`CLAUDE.md`: the daemon does not know about other daemons): the sweep of the second would remove the places of the first, and the probes of the first would then report that they have no result. Section 12 puts the sweep after the bind of the socket, which a second daemon on the same socket does not pass (150, F1).

The memory of a value grows by one command id per place that it owns. A caller that never removes a place leaves that id and that folder until the process ends.

## 10. What `pero prune` does with the place

Nothing, today and after this task. `PruneStore` looks at no entry of the data root but `runs` and `active` (113, PN5), the command never removes any other entry at the top of the data root (230, ON6), and its code can reach only `S: PruneStore` (230, L2). So `commands` is neither listed nor removed by `pero prune`, and the size rule does not count it (`runs_size` weighs what is below `runs`).

No follow-up task in `pero-ops` is needed: a place lives as long as its command, the daemon removes it, and the daemon removes what an earlier process left at its start. What can stay is bounded: the places of the commands in flight at one death, each with a log under the cap of 123, until the next start of the daemon. If the person decides that these must be removable without a start of the daemon, that is a method of `PruneStore` and a task of `pero-ops` (assumption CA1, choice b).

## 11. How this was measured

A prototype of the calls of the standard library that the statements rest on, not product code: `target/design1-117/proto.rs`, built with `rustc` 1.101.0 and run once on macOS (APFS) and once in a container on Linux, there on tmpfs, on ext4 and on overlayfs, as an ordinary user. All four runs gave the same answers:

1. A folder made with `DirBuilder::mode(0o700)` has the permission bits 700 under a mask that leaves a folder made with `0o777` at 755 (macOS) or 775 (Linux).
2. A folder made at a name that a folder, a file, a link to a folder or a link to nothing has: `AlreadyExists` each time; the link stays a link, and nothing is created where it leads.
3. A rename of a folder to a name that is free or an empty folder succeeds; onto a folder with a file it fails with `DirectoryNotEmpty`; onto a file, a link to a folder or a link to nothing it fails with `NotADirectory`, and both entries stay. CD2 looks at the parked name first, so its answers do not rest on these kinds.
4. `remove_dir_all` of a folder that holds a file, a folder, a link to a folder outside and a link to nothing removes all of it and leaves the folder outside with its file.
5. `remove_dir_all` at a name that is a link to a folder removes the link and leaves the folder.
6. With a file of a folder held open for writing: the rename of the folder succeeds; a write through the handle succeeds before and after the removal of the parked tree; a new file at the old path and a rename of a file to the old path fail with `NotFound`; afterwards nothing is at the old path or at the parked name.
7. A rename of a name that is a link moves the link.
8. A folder made below a name that is a link is made where the link leads: the limit of CK6.

Not run by the design: no product code and no test of the product; no wrapper was started, so the two cases with a real wrapper (44 and 45) rest on the specifications of 120 to 124 and on reading `pero-wrapper`.

## 12. Rules for the tasks that use the interface

This task starts no command. The rules below are what the callers owe; the documentation of `CommandStore` repeats the ones that concern every caller.

For every caller (222 and 223):

- U1. One place per command. The caller makes the id at the moment it is about to start the command: `RunId::new(clock.now(), entropy)` with `entropy` from `getrandom`. On `IdTaken` it makes a new id with new entropy and tries again.
- U2. It hands the wrapper the same id, the step key of the command and the attempt 1, with the two paths of the answer: `StepStart::new(id, key, 1, command, workdir, files.result_file).log_file(files.log_file)`. The paths go to the wrapper and to nobody else: not into the environment of the command, not into an answer of the API and not into a finding or a log line that a client reads. Only the daemon knows the file layout.
- U3. Every such command gets a time limit (`StepStart::timeout`): without one the wrapper enforces none, and after a restart of the daemon nothing else ends the command (section 9).
- U4. When `StartedStep::wait` has returned, the caller calls `command_result`, then `command_log` when it wants to quote the output, then `remove_command`, on every path: also when the start failed, when a read failed, and when the result is `None`. `None` means that the wrapper wrote no result. An `Err` of `command_log` is not a failure of the caller's work: nothing is quoted. The caller compares the step key and the attempt of the result with what it gave the wrapper (CR2).
- U5. An `Err` of `remove_command` goes to the daemon log at `warn`. The place then stays until the next start of the daemon.
- U6. The piece of work that made a place ends with its removal, also when the call that asked for the command is dropped. A guard cannot wait in `drop`, so the command runs in a task of its own that the call waits for, or the guard hands the removal to such a task. What the stop of the daemon cuts off is left to the sweep.
- U7. The methods are called on the thread of the daemon's one `FileStore`, like every other method of the store (220, T1 to T4; 221, notes for 300). The four of CT1 never yield.

For 223 (the probe; 220, section 8): the step key is `StepKey::Step` with the id of the step whose probe runs. The finding of L9 takes how the probe ended from the `StepResult` and the last line that is not blank from the entries of `command_log`; that text was masked by the wrapper.

For 222 (the default failed notification of the gate): the step key is `StepKey::Entry { list: CommandList::NotifyFailed, index }` with the index of the entry in the default list of the space. This answers the question that the board line of 222 passes to this task, where the output of that command goes: into the log of its place while the command runs; when it has ended, the gate reads the result and, when the command failed, the end of the log, writes what it wants to keep to the daemon log, and removes the place. Nothing of the command stays in the data root. Whether the gate must remember across a restart that it has sent a notification is a question of 222 and not of this place, which keeps nothing across a restart by design.

For 300 (the assembly):

- U8. The daemon calls `sweep_commands` once at its start, after the socket is bound and before the server accepts a call and before the gate first runs. It writes `removed` to the daemon log when it is not 0, and `failed`, `foreign` and `first_failure` at `warn` when one of them is not 0. An `Err` of the sweep goes to the log and does not stop the start.
- U9. One `FileStore` value serves the whole daemon, so there is one set of owned places.
- U10. No other process and no command of `pero-ops` calls the sweep.

For 116, 115 and the platform tasks: the five methods follow the look rule of 113 already. When the walk of 028 exists, 116 brings them to it with the rest of the crate. `command_log` shares the reader of 112, so 115 covers it without a line of its own; the read of the result (CR1, steps 4 and 5) is one more read that 115 or 116 can move to `pero_platform::open_regular`.

For 118 (the file that marks a data root): `commands` is one more name at the top of the data root.

## 13. Files this task may touch

- `crates/pero-state/src/lib.rs`: the exports and the crate documentation.
- `crates/pero-state/src/command_store.rs`, new: the trait, `CommandFiles`, `CommandSweep`.
- `crates/pero-state/src/error.rs`: `CommandError`.
- `crates/pero-state/src/file.rs`: the ownership set and the declaration of the new module.
- `crates/pero-state/src/file/commands.rs` and `crates/pero-state/src/file/commands/tests.rs`, new: the implementation and its unit tests.
- `crates/pero-state/src/file/layout.rs`: the paths and names of section 7.
- `crates/pero-state/src/file/io.rs`: the creation of a folder with a mode, and KL3.
- `crates/pero-state/src/file/logs.rs`: visibility only (KL7).
- `crates/pero-state/src/file/blocking.rs`: its comment, which lists who names Tokio.
- `tests/acceptance/tests/state_commands/`, new, written by the acceptance test author: a target of its own with its own `support.rs`. It needs no line in `tests/acceptance/Cargo.toml` and changes no file of another target or of the harness.
- `tasks/117-state-probe-files/` and the section `## 117-state-probe-files` of `docs/open-questions.md`.

`crates/pero-state/Cargo.toml`, `Cargo.lock` and every other crate stay as they are. There is no new dependency.

## Split

None. The task is one trait, one error enum and one private module, and fits one pull request.

## 14. Assumptions

The same entries are in `docs/open-questions.md` under `## 117-state-probe-files`. The first four carry a point for the person; none has to be answered before development.

- CA1. **For the person.** The output of a command without a run is not kept: the caller reads it once and the place is removed (D10). A person sees of a probe what the finding quotes, and of the notification of the gate what 222 writes to the daemon log. The other choice, to keep such output for a time, needs a rule of retention, a method of `PruneStore`, a change of `pero prune` and a command to read it.
- CA2. **For the person.** A probe or a notification of the gate that still runs when the daemon ends goes on to its own end, but the next start removes its place and nobody reads its result (section 9). “Steps survive a daemon restart” is read as a rule for the steps of runs. The other choices are a document with the process of the wrapper, so that the next daemon can stop it or wait for it, which is a task of the engine side.
- CA3. **For the person.** The sweep at the start of the daemon looks at one folder and lists it; it reads no file. That is read as allowed beside “after a restart the daemon reads only the active run markers, never the whole history”: the folder holds what the commands in flight at one death left, and never history (D9).
- CA4. **For the person.** `commands` and every place are private to the user of the daemon (`0o700`), while the run folders and their logs have the mode that the system gives a new folder (D5). Whether the whole data root should be private is a question for the installation (232), not for this task.
- CA5. The id of a place is a `RunId` that the caller makes, and the store compares only that id with the step result; the step key and the attempt are in no path (D3, CR2).
- CA6. The names: `commands`, `result.json`, `output.log`, and the parked name of 113 (D2, D4, D8).
- CA7. Ownership is in memory, with no marker on disk, and the sweep trusts that one daemon uses a data root (D7, section 9).
- CA8. A log that is missing in a place is the error `NoLog`, as for an attempt that has ended: the caller reads the log only after the wrapper has ended (CL2, U4).
- CA9. The five methods do not check the owner of the data root (D14).
- CA10. `pero prune` neither removes nor counts `commands`, and no task of `pero-ops` is opened (section 10).
