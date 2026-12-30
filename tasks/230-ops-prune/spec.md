# 230-ops-prune: specification

Design pass 1, iteration 2. Board line: “`pero prune` with the retention rules, never touching active runs, visible in history, trimming the macOS daemon log.” Part: Operations, crate `pero-ops`. Depends on 112, 113 and 130, all merged. `231-ops-system-space` and `232-ops-install` come after it; section 12 says what they get.

Iteration 2 answers design review 1; `notes.md`, section “Design 2”, says for each finding F1 to F16 what changed. No decision, statement, assumption or case of iteration 1 lost or changed its number. Changed in their text: D3, D11, D16, D18, D19, D20, D21 and D24; OG3, OR3 to OR6, OL1, OL8, OL9, OL14, OZ2, OZ3, OZ5, OE3, OP1, OB2, OS2, OT1, OT2, OT4, L3 and L5; A4, A8, A10 and A13; the message of `RootError::Inspect` and the texts of `Incomplete`. New: D26 to D28; OR10, OR11, OZ7, OZ8, OL16, OT8 and L6; `DaemonLog::NotReached`, `BySize::yielded` and the line `yielded:`; A15 and A16; in section 12 the tasks 233, 117 and 235 in the form of the board. A statement whose behaviour changed is marked “(Changed.)”.

This task removes files. Section 6, “Removal safety”, holds for the code, for every test and for everything a reviewer or the integration tester runs. `notes.md` asks the reviewers to treat any way for the command to remove a file outside the data root, or anything of a run that is active, as P0.

## 1. Scope

In scope, all in `crates/pero-ops/`:

- The command `pero prune` as a library function: its `clap` arguments type and the async function that runs it (`CLAUDE.md`, “Commands”).
- Where the command takes its settings from in its two uses: from the configuration when a person starts it, from the variables of its step when the built-in workflow starts it.
- The three retention rules of the concept, `keep_logs`, `keep_runs` and `max_size_mb`: what each deletes, which time of a run a rule compares, and in which order the rules work.
- What is never removed, stated against the active run markers.
- The checks that keep the command inside the data root, before anything is touched, with the root of the file system and the home folder compared by what the folders are and not by their names (D26).
- The report: the lines the command writes and the value it returns, and the exit codes.
- The log file of the daemon on macOS: its name, how much is kept, and how it is trimmed while the daemon writes it.

Out of scope:

- **231-ops-system-space**: the system space, the embedded workflow that runs `pero prune --step`, its schedule, and how the daemon gives that space the variables of section 5.3.
- **232-ops-install**: the service setup. It sends the standard error of the daemon to the file that this task names and keeps the premises of section 12.
- **233-ops-wire-prune**: the command in the binary. This task does not touch the crate `pero`; section 5.10 is what the binary calls, and section 12 gives 233 in the form of the board. 300 takes the result over.
- **117-state-root-marker** and **235-ops-prune-root-marker**: the file that marks a data root and the check of it in this command (D28, section 12). Nothing of them is built here.
- Any removal below `workflows`, a change of the layout, a change of the state store, of the configuration, of the platform module or of the contracts: none is needed.
- A dry run, a rule by a number of runs, a rule per space or per workflow, a default rule: the concept names none of them (D7).
- The Parquet archive, backup and other storages (`docs/later.md`): nothing is built; D24 says why the design does not stand in their way.
- A record of a cleanup that a person started by hand (D17, assumption A1).

## 2. What exists

- `pero_state::PruneStore` (113): `old_runs`, `run_standing`, `remove_run`, `remove_run_logs`, `sweep_leftovers`, `runs_size`, with `FileStore` as its implementation. The store decides what is safe to remove and never what is old; it removes only for the owner of the data root; it never removes a run with a marker. Section 12 of the specification of 113 lists what 230 gets.
- `pero_config::Config` (130): `data_root()`, `keep_logs()`, `keep_runs()`, `max_size_bytes()`. Retention is three settings of the whole daemon, each without a default; a rule that is not set deletes nothing. 131 gives a space no retention of its own.
- `pero_platform::Platform`, a value, and `pero_platform::current_uid()`.
- Decisions of the person of 2026-12-30, which this design builds on and does not reopen: only the owner of the data root may run the cleanup, the user root included in the refusal (113, A16); a run that is not finished and has no marker is never removed (113, A2); A3, A4, A5 and A10 of 113 stand; retention has no index (114, A1).

## 3. Decisions

Each names what it follows from. “Concept” is `docs/concept.md`; a rule in quotes is from `CLAUDE.md`.

- **D1. `pero prune` is a short process of the same binary that works on the data root through `PruneStore`. It is no client of the API.** Reason: concept, “Cleanup and retention”: “Cleanup is done by a system workflow, not by the daemon itself and not by a separate service”, and “a system workflow runs the pero prune command from the same binary. The process is short and exits when done”; 016, A44; 113 was built as the interface for exactly this second process. It agrees with “Only the daemon knows the file layout” in the way the store was designed for: the layout is known to one crate, `pero-state`, and `pero-ops` builds no path below the data root except the one of D21, which is no state. The rule speaks of the thin clients, the CLI, the dashboard and MCP; `pero prune` is none of them: it is the daemon’s own binary, started by the daemon as a step, as the daemon’s user. Rejected: a client of the API (the daemon would then remove the files itself, which the concept excludes, on its one thread, and the contracts would need new commands); file handling in `pero-ops` (two crates would know the layout).
- **D2. The cleanup writes no state file.** “Every state file has exactly one writer” holds unchanged: the cleanup creates nothing and writes nothing below the data root. A removal is the protocol of the store, one rename and then the removal of the renamed folder, which every reader of the daemon was shown to tolerate (113, D8 and section 9). The one file the command writes is the log of the daemon, which is no state file and which the concept gives to `pero prune` in so many words.
- **D3. Nothing in the command stops two cleanups at once; the size rule notices a second one and leaves the rule to it.** “No locks.” For the sweep and the time rules, two cleanups keep what one alone would keep: what each decides for a run does not depend on the other; one may find a run gone that the other removed first, and both may count the same removal (113, D20 and A13). The size rule is different, because it works on a measurement: a second cleanup that removes at the same time makes that measurement stale, and a pass that did not notice would remove its own share again, together up to twice the excess (design review 1, F2). So the size pass lists the oldest runs before it measures, and it ends at the first run of its listing that is gone when it asks for its removal (OZ2, OZ7): somebody else removes, and the rule is left to that cleanup. The cleanup that left it says so and ends with the exit code 1. What two cleanups can still remove beyond what one alone would is bounded in section 9 and is, outside two rare cases named there, the weight of one run. What keeps cleanups apart in the first place is outside the command: a workflow runs one run at a time by default, and an extra run waits or is skipped (concept, “Resources and concurrency”), so a scheduled cleanup and one started with `pero run system prune` never overlap. Only a `pero prune` typed by a person beside a run of the workflow can. Two trims of the log of the daemon at once can damage that log, and nothing else (section 9). Assumption A10. Rejected: a lock file or a file with a process id: after a death of the cleanup it would have to be told from a live one, which is a liveness check that the cleanup deliberately does not have (113, D5); a second measurement after every removal: `runs_size` is the one slow call.
- **D4. Two uses, one function.** Started by a person, the command reads the configuration as the daemon does, with `Config::load`. Started as a step, it has no `PERO_CONFIG`, no `PERO_DAEMON_` variable and no `HOME` (concept, “Layout on disk and configuration”: “Steps do not inherit the daemon’s environment”), so the daemon gives it the data root and the rules that it resolved, as variables of the step (130, design review 1, point 6). The flag `--step` says which: it is explicit, so a variable left in a shell never changes what a person’s command does. Rejected: an option that names the data root (a path typed by hand in front of a command that removes; the configuration stays the one source); telling the two uses apart by the presence of a variable.
- **D5. The variables of the step are variables of the system space**, with the keys `PRUNE_DATA_ROOT`, `PRUNE_KEEP_LOGS`, `PRUNE_KEEP_RUNS` and `PRUNE_MAX_SIZE_MB`; the step reads them as `PERO_VAR_` plus the key (concept, “Parameters, context and variables”). That needs no new feature of the run engine, the values are no secrets, and because the variables of a space are written into the run context, every run of the cleanup records the rules it ran under. 231 makes the daemon supply them; `step_vars` (section 5.3) gives it the pairs. Assumption A2. Rejected: a second kind of variable that the engine gives only to this workflow; values written into the embedded YAML, which is fixed text.
- **D6. The variables are read strictly.** A variable that is set must be valid; an empty value is a fault and not “no rule” (130: “Leave its variable out, and invent no text for none”); a name that begins with `PERO_VAR_PRUNE_` and is none of the four is a fault. Reason: 230 and 231 are written by different sessions, and a rule that is silently not read is a disk that fills. The cleanup fails loudly instead.
- **D7. The retention rules are exactly the three of the concept, for the whole daemon.** “how many days to keep logs, how many days to keep run folders, and a maximum size on disk.” The order of the settings gives each its value before the command sees it: built-in default (none), main file, `PERO_DAEMON_` variable (130, D13 and A9). There is no rule of a space or of a workflow, no rule by a count of runs and no dry run, because the concept names none; with no rule set the command removes no run.
- **D8. A time rule compares the end of a run.** A finished run falls under a rule of the length `K` when the creation time in its run id and its end time both lie at least `K` before `now`; the end time is `ended_at`, and `started_at` where a finished run state has none. A run folder without a usable run state has only its run id. Reason: a run that worked for two days keeps its logs for `keep_logs` after it ended, not after it began; the run id is asked too because the walk is in the order of the run ids and stops by them (D10), so a run state with a wrong time can never make a run go earlier than its id allows. No date of a file is read: “Time never comes straight from the system”, and a copy or a restore changes dates. Rejected: the start time alone.
- **D9. `keep_runs` removes the run folder, `keep_logs` removes the step logs, in one walk.** A run under `keep_runs` goes whole, with `remove_run`. A run under `keep_logs` alone loses its logs, with `remove_run_logs`: the files `attempt-N.log` and nothing else (112, N12; 113, D10). `keep_logs` may be as long as `keep_runs` or longer; then it never acts by itself, and that is no error (130).
- **D10. Every cleanup walks the run folders from the oldest and stops at the first run whose id is too young for the shortest time rule. It remembers nothing.** Reason: retention has no index (decision of the person; 114, A1), and the cleanup has no place to keep a cursor: it writes no state (D2). So the runs that have lost their logs and still wait for `keep_runs` are examined again every night. Measured by the prototype: 30 000 such runs cost 4.2 s, 0.14 ms a run (section 10). Rejected: starting the walk at `now` minus the rule, which the cursor of `old_runs` allows: it misses every run of the nights on which no cleanup ran.
- **D11. The size rule works after the time rules, removes whole runs from the oldest whatever their age, and measures once.** The size is `runs_size().on_disk`: what everything below `runs` takes on disk (113, D16 and A9). While the estimate, that size minus `on_disk` of what was freed, is above the rule, the oldest run that may go is removed. The first listing of the pass is made before the measurement, so that a run that somebody else removes during the measurement is still in the listing and is met as gone (D3). The size is not taken a second time: it is the one slow call (11 s for 588 000 entries in 113; 2.9 s for 210 000 here). There is no floor: a rule that cannot be met removes every finished run (assumption A4).
- **D12. A run folder without a usable run state goes by `keep_runs` and by the size rule, never by `keep_logs`.** A leftover of an interrupted creation and a damaged run state have no logs that `remove_run_logs` takes, and 110, section 12, asks that they go “by the same rules as runs”. The store adds its own condition, that the run id is older than `PRUNE_GRACE` (113, D7 and A3). With no `keep_runs` and no size rule they stay, as every run folder does (assumption A5).
- **D13. A run that is not finished and has no marker, and a run that is blocked, are kept, counted and named in the report; they are no failure.** A2 and A3 of 113, which stand. The command ends with success beside them; a person reads of them in every report.
- **D14. A cleanup begins with `sweep_leftovers`, whatever the rules.** What an earlier cleanup renamed and did not finish removing is already gone for every reader; removing it is no retention. It comes before the size is taken (113, section 12).
- **D15. A failure at one run is counted and the walk goes on; the cleanup stops only where going on is useless or unsafe.** It stops when the store cannot list, sweep or measure, when the store answers `NotOwner` or `Worker`, and when the report cannot be written. Everything else, a run that cannot be examined or removed, is one failure, and the next run is tried: one folder with a wrong mode (113, A4) must not keep the rest of the disk from being freed.
- **D16. Exit codes 0, 1 and 2, and no more.** 0: the cleanup reached its end, nothing failed, and the size rule is met or not set. 1: everything else: a refusal before the start, a stop, a failure that was counted, or a size rule that is not met although everything that may go has gone. 2: wrong usage. A size rule that is not met is a failure because the disk is then not bounded, and a failed run of the workflow is what reaches a person, through the notification of the space. That notification fires on a state change (concept, “Notifications”: “on the first failure, then stays quiet, then fires once on recovery”): a rule that stays unmet tells a person once, not every night, and while it lasts another failure of the cleanup changes no state and tells nobody; the failed runs stand in the run list (assumption A4).
- **D17. “Visible in history” is the run of the workflow and its step log.** The command writes its report as lines to the writer it is given; as a step that is the step log of a run of `system/prune`, and the run list of that workflow says when each cleanup ran and how it ended. The last line of every report is the space that was freed. The store leaves no trace of a removed run (113, D15 and A11), and this task adds none. A cleanup that a person starts by hand is a run of no workflow: its report goes to the terminal and nowhere else. Who wants a cleanup in the history starts the workflow. Assumption A1, for the person.
- **D18. Nothing is touched before the data root has passed five checks, and the command builds its own store over the root it checked.** The text is an absolute path without `..` and without a control character; it is not the root of the file system; it exists and is a folder; it is not the home folder of the caller, a folder above it or a folder below which the home folder lies under its own names; it belongs to the user of the process. The function that runs the command takes the settings and no store, so the checks and the store can never name two roots. The home folder is what the binary read from `HOME`, and nothing else: with no `HOME`, as in a step, with an empty one or with one that is no absolute path there is no home check, and with `sudo -u`, the way an administrator runs the cleanup as the user of the daemon (113, A16), `HOME` can be the home folder of the caller and not of the user the process runs as; the check then guards the folder that `HOME` names. The exact source would be the entry of the effective user in the user database, which is a function of `pero-platform` with `unsafe`; it is not asked for, because the file that marks a data root (D28) answers the question behind the check, “is this a data root”, for every caller. The home check is the weakest of the five and is a guard against a slip of the hand, not a proof. Assumption A8. Rejected: a marker file written by this task: it would be a new file of the layout, which is the store’s (D28).
- **D19. The owner is asked first.** The store refuses a user that is not the owner at every removing call (113, PG7), but its three reading methods do not ask, and the log of the daemon is not the store’s. So the command compares the owner of the data root with the user of the process before anything else and refuses with a text that says as whom to run it. The user is a field of the context, and it must be the effective user of the process: the binary, which fills it with `pero_platform::current_uid()`, is the only caller outside tests. A value that is not the real user makes the command refuse wherever the data root belongs to the real user, which is all a test uses it for. It is not harmless in general: for a data root that belongs to the user that the field names, the checks of the root and of the log pass; the store then still refuses every removal, because it asks the system itself (113, PG7), but the trim is not the store’s and runs before the first call of the store, so it would cut a log file of that user where the modes let the process write it (design review 1, F10).
- **D20. The modes of the data root are not checked.** The bound of the store on what a swapped folder can do rests on two premises (113, code review 1, finding 1): the owner of the data root is the user of the daemon, and nobody else can write below it. The first is D19 for a cleanup by hand and is true of a step. The second stays with whoever sets the data root up, 232 and 300, as design review 2 of 113 assigned it. A third premise joins them (design review 1, F16): nobody else can write a folder above the data root. Who can write there can put a link to another folder of the daemon’s user in the place of the data root after the checks, and the owner check of the store passes there. The checks of D18 are a look at one moment (OR11), and nothing holds the folder between that look and the calls of the store. Assumption A8, for the person.
- **D21. The log of the daemon on macOS is `daemon.log` at the top of the data root; above 16 MiB it is cut to its last 4 MiB, in place.** Concept, “Daemon supervision”: launchd sends the standard error of the daemon “to a file in the data root, and pero prune trims that file”. The daemon holds the file open and never reopens it, so the file cannot be replaced: a renamed or a new file would leave the daemon writing to the old one. The trim copies the tail of the file to its head and cuts the file there. With a writer in append mode, which is what 232 has to set up, every later line lands at the new end. Lines written in the instant between the last look and the cut are lost: 5 of 6.4 million in the prototype with a writer at full speed, none with a slower one. The numbers are constants and no settings (130, A18). 130 left the name of the file to 232 (its note for 230 and 231); it is fixed here, because this command is built first and must find the file, and 232 takes the path from `daemon_log_path`. `daemon.log` is thereby a name at the top of the data root that is taken; the layout there belongs to `pero-state`, whose owner is told in section 12 (design review 1, F15). On Linux systemd keeps the log, and the command looks at nothing. The command learns the system from a value, `Platform`, so both branches run in the tests of both systems, and the trim is `std` alone: **no function of `pero-platform` is needed.** Assumptions A6 and A7. Rejected: cutting the file to nothing (the lines of the last hour are the ones wanted after a crash); a hole punched into the head of the file (platform code with `unsafe` on both systems, and a file whose length grows for ever).
- **D22. The time is one value.** The binary reads the clock once and passes `now` in the context; the command reads no clock and no file date (“A function that only needs the current time takes a `Timestamp` argument”). A step never gets `PERO_TEST_CLOCK`, so a cleanup that runs as a step runs by the real clock; section 12 says what that means for the end-to-end tests.
- **D23. The command is a library function, and the binary is not touched.** As 160 did for `pero ui`. The arguments type has one flag, which says where the settings come from; reading them needs the environment and the main file, which only the binary reads. So the binary turns the arguments into `PruneSettings` and calls `prune` with them. That is how this task reads “exposes the `clap` arguments type of that command and an async function that runs it”.
- **D24. Compatible with the later waves.** The archive compacts a run before it is deleted: there is one place in the walk where a finished run is handed to `remove_run`, and one where it is handed to `remove_run_logs`; the archive step comes directly before whichever of the two a run meets first. It must stand before `remove_run_logs` as well, because the archive keeps the last 200 lines of the log of a failed step (`docs/later.md`, “Archive and backup”), and with `keep_logs` shorter than `keep_runs` those lines are gone when the run reaches `remove_run`. Backup copies finished runs, which do not change until they go whole. Another storage implements `PruneStore`; the walk names runs and sizes and no path.
- **D25. The command handles no signal.** A cleanup that is stopped or killed, by the timeout of its step for example, ends where it is. What it leaves is what 113, section 9, describes: at most one renamed folder, which the next sweep removes; section 9 here adds the log of the daemon.
- **D26. A check that compares the data root with another folder compares what the folders are, not how they are spelled.** One folder can have several names that no resolution of links brings together: on macOS every folder of the data volume is also reached with `/System/Volumes/Data` in front, and `std::fs::canonicalize` returns that text unchanged; a bind mount gives the same on Linux (design review 1, F1, measured there and again here, section 10). So the root of the file system and the home folder are compared with the data root by the device number and the file number that `std::fs::metadata` reports, which is `std` alone. The comparisons of texts stay in front of them (OR2, OR3), because they refuse without a look at the file system. For the home folder the comparison goes both ways: upward, the home folder and every folder above it by its canonical path (OR6); and downward, the data root joined with every tail of that canonical path (OR10), because a folder can stand above the home folder under a second name without being on the chain that the system reports: `/System/Volumes/Data` is no parent of `/Users` by `..`, and the home folder is still `/System/Volumes/Data/Users/<user>` (measured). What the two do not find is stated in OR10. A look that fails refuses the cleanup, with one exception: a home folder that does not exist is no folder that could be harmed. Rejected: the comparison of canonical paths of iteration 1 (passed by the second name); the chain of `..` instead of the canonical path (it needs the permission to search the home folder, which a cleanup started with `sudo -u` need not have).
- **D27. With no root configured the command works on the default data root, and no test ever starts it bare.** By hand, without `--config` and without `PERO_DAEMON_DATA_ROOT`, `Config::load` gives the default of 130, the folder `.pero/data` in the home folder; without `HOME` as well the load fails with `NoHome` and the command ends with the exit code 1 before `prune` is called. With `--step` there is no default: the variable must be set (OV4). `prune` gives the default root no treatment of its own. When nothing is there, the answer is `Missing` and nothing is created. When a folder is there, it is acted on like any data root: it is swept, on macOS its `daemon.log` is trimmed, and with no rule set no run is removed. That is right for a person who types `pero prune` in an account that runs Pero: the name `.pero/data` is Pero’s own, and nothing but a daemon of that account puts a folder there. It is not proven: nothing in the layout says “this is a data root” (D28). And it is wrong for everything that is not that person’s wish: a test, a probe or a session that starts a bare `pero prune` works on the real data root of the account it runs in. Hence OT8, which binds 233, 300 and 301: a process test of the command runs in the sandbox, with all three roots inside its temporary folder.
- **D28. A file that marks a data root is a task of the state store, and this command checks it once it exists.** It is the only check that turns “a folder of mine” into “a data root”: it closes the wrong folder of the same user (A8), the dependence of the home check on `HOME` (D18) and the plain name `daemon.log`, at once. The layout belongs to `pero-state`, and every state file has one writer, the daemon; so the marker is not written by a cleanup and not designed here. Section 12 gives the task in the form of the board, `117-state-root-marker`, and says exactly which check `235-ops-prune-root-marker` then adds to this command, so that it needs no new design. 230 does not wait for either; 232 does, so that no installation exists whose data root has no marker (design review 1, on A8).

## 4. The crate

The task owns `crates/pero-ops/`, which is empty today. New, all private but the names of section 5:

- `src/lib.rs`: the crate documentation, the module and the exports.
- `src/prune.rs`: `PruneArgs`, `prune`.
- `src/prune/settings.rs`: `PruneSettings`, the variables of the step.
- `src/prune/root.rs`: the checks of the data root.
- `src/prune/cleanup.rs`: the sweep and the two walks, generic over `S: PruneStore`.
- `src/prune/daemon_log.rs`: the trim.
- `src/prune/report.rs`: the report and its lines.
- `src/prune/error.rs`: the errors.
- Unit tests beside each, or in `src/prune/tests.rs`.

Rules of the crate, which 231 and 232 inherit:

- L1. Every name of section 5 is exported from the crate root; the crate has no public module.
- L2. The walks are written against `S: PruneStore` alone, in one private function, and name no method of another trait of the store. The only place that names `FileStore` is `prune`, which builds one.
- L3. The crate calls `std::fs` only in two places: the checks of the data root, which only look (`metadata`, `canonicalize`), and the trim of the log of the daemon. It calls no removal, no rename and no creation of a file or a folder anywhere (section 6).
- L4. No `cfg(target_os)`, no `unsafe`, no clock, no process, no signal, no randomness, no `log` record, nothing printed. `std::os::unix::fs::MetadataExt` and `FileExt` are the standard library’s reading and writing of what `std::fs` returned, as in `pero-state` (113, section 3).
- L5. The crate documentation says what a cleanup removes and for whom, names the two premises of 113 and the third of D20, and the limit of the trim (OL12).
- L6. The comparisons of OR5, OR6 and OR10 are one private function that takes its two kinds of looks, `metadata` and `canonicalize`, from what it is given: a path in, the answer of the system out. `prune` gives it `std::fs`; a unit test gives it answers of its own, so that two texts can have the same device and file number on every system (case 114).

## 5. Interface

All names are exported from the crate root of `pero_ops`. `Timestamp` and `Duration` are those of `pero_contracts`; `RunRef` is `pero_contracts::api::RunRef`; `Platform` is `pero_platform::Platform`; `Config` is `pero_config::Config`; `TreeSize`, `RunStanding`, `ForeignEntries`, `PruneError`, `ListRunsError` and `StorageError` are those of `pero_state`.

### 5.1 Constants

```rust
/// What the name of a variable of a space begins with in the environment of a step.
pub const STEP_VAR_PREFIX: &str = "PERO_VAR_";
/// The key of the variable of the system space that holds the data root.
pub const DATA_ROOT_VAR: &str = "PRUNE_DATA_ROOT";
/// The key of the variable that holds `keep_logs`.
pub const KEEP_LOGS_VAR: &str = "PRUNE_KEEP_LOGS";
/// The key of the variable that holds `keep_runs`.
pub const KEEP_RUNS_VAR: &str = "PRUNE_KEEP_RUNS";
/// The key of the variable that holds `max_size_mb`.
pub const MAX_SIZE_MB_VAR: &str = "PRUNE_MAX_SIZE_MB";

/// The name of the log file of the daemon on macOS, directly in the data root.
pub const DAEMON_LOG_FILE: &str = "daemon.log";
/// The log of the daemon is trimmed when it is longer than this: 16 MiB.
pub const DAEMON_LOG_MAX_BYTES: u64 = 16_777_216;
/// The most that a trim keeps of the log of the daemon: 4 MiB.
pub const DAEMON_LOG_KEEP_BYTES: u64 = 4_194_304;

/// The most runs that a report names, and the most failures that it holds.
pub const REPORT_NOTES_MAX: usize = 20;
```

### 5.2 The arguments

```rust
/// Removes what the retention rules no longer keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::Args)]
pub struct PruneArgs {
    /// Take the data root and the retention rules from the variables of the step, as the
    /// built-in cleanup workflow does, and not from the configuration.
    #[arg(long)]
    pub step: bool,
}
```

The command has no other option and no positional argument.

### 5.3 The settings

```rust
/// What a cleanup works on and by which rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PruneSettings {
    /// The data root, as the configuration or the variable gives it.
    pub data_root: String,
    /// How long the step logs of a finished run are kept; `None` is no rule.
    pub keep_logs: Option<Duration>,
    /// How long the folder of a finished run is kept; `None` is no rule.
    pub keep_runs: Option<Duration>,
    /// The most that everything below `runs` may take on disk, in bytes; `None` is no rule.
    pub max_size_bytes: Option<u64>,
}

impl PruneSettings {
    /// The settings of a cleanup that a person starts: those of the configuration.
    pub fn from_config(config: &Config) -> PruneSettings;

    /// The settings of a cleanup that runs as a step, from the variables of the process.
    /// The binary calls it with `std::env::vars_os()`.
    pub fn from_step<I, K, V>(vars: I) -> Result<PruneSettings, StepVarsError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<std::ffi::OsString>,
        V: Into<std::ffi::OsString>;
}

/// The variables that the daemon gives the system space for `pero prune --step`: the key
/// of each, without `PERO_VAR_`, and its value. A rule that is not set has no pair.
pub fn step_vars(config: &Config) -> Vec<(&'static str, String)>;

/// Why the variables of a step do not give the settings of a cleanup.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StepVarsError {
    #[error(
        "the step variable {variable} is not set: pero prune --step runs only as a step of the built-in cleanup workflow"
    )]
    Missing { variable: &'static str },
    #[error("the step variable {variable:?} is none of the variables of pero prune")]
    Unknown { variable: String },
    #[error("the value of the step variable {variable} is not valid UTF-8")]
    NotUtf8 { variable: &'static str },
    #[error("the step variable {variable} is set and empty: a rule that is not set has no variable")]
    Empty { variable: &'static str },
    #[error("the value of the step variable {variable} is not a duration")]
    NotADuration {
        variable: &'static str,
        #[source]
        source: pero_contracts::DurationError,
    },
    #[error(
        "the value {value:?} of the step variable {variable} is a duration of zero: a rule that is not set has no variable"
    )]
    ZeroDuration { variable: &'static str, value: String },
    #[error(
        "the value {value:?} of the step variable {variable} is not a whole number from 1 to 4294967295"
    )]
    NotASize { variable: &'static str, value: String },
}
```

`variable` is the whole name in the environment, for example `PERO_VAR_PRUNE_KEEP_LOGS`; in `Unknown` it is the name as it was found, with bytes that are not UTF-8 written as U+FFFD.

### 5.4 The context

```rust
/// What the binary knows and the command must not read itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PruneContext {
    /// The time of the cleanup, read once from the clock.
    pub now: Timestamp,
    /// The system the process runs on: `Platform::current()`.
    pub platform: Platform,
    /// The effective user of the process: `pero_platform::current_uid()`. It must be that
    /// user; only a test gives another value, to be refused (D19).
    pub user: u32,
    /// The home folder of the caller, when the environment names one: the value of `HOME`.
    /// `None`, an empty text and a text that does not begin with `/` are no home folder.
    pub home: Option<String>,
    /// The bounds of the log of the daemon.
    pub daemon_log: DaemonLogLimits,
}

/// When the log of the daemon is trimmed, and to what.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DaemonLogLimits {
    /// The log is trimmed when it is longer than this.
    pub max_bytes: u64,
    /// The most that a trim keeps. More than `max_bytes` is taken as `max_bytes`.
    pub keep_bytes: u64,
}

/// `DAEMON_LOG_MAX_BYTES` and `DAEMON_LOG_KEEP_BYTES`.
impl Default for DaemonLogLimits { /* … */ }

/// The path of the log file of the daemon on macOS for a data root: the data root without
/// the `/` characters at its end, then `/daemon.log`. 232 writes this path into the service
/// setup. The function asks nothing of the file system.
pub fn daemon_log_path(data_root: &str) -> String;
```

### 5.5 The command

```rust
/// The command `pero prune`: removes what the retention rules no longer keep, trims the
/// log of the daemon on macOS, and writes its report to `out`.
pub async fn prune(
    settings: &PruneSettings,
    context: &PruneContext,
    out: &mut dyn std::io::Write,
) -> Result<PruneReport, CleanupError>;
```

`Ok` is returned exactly when the command ends with the exit code 0 (OE1).

### 5.6 The report

```rust
/// What a cleanup did.
#[derive(Debug)]
pub struct PruneReport {
    /// What became of the log of the daemon. `NotKept` on Linux, always. On macOS
    /// `NotReached` until the trim has answered.
    pub daemon_log: DaemonLog,
    /// What the sweep removed.
    pub swept: Swept,
    /// What the time rules did; `None` when neither is set or the cleanup stopped before.
    pub by_age: Option<ByAge>,
    /// What the size rule did; `None` when it is not set or the cleanup stopped before the
    /// size was measured.
    pub by_size: Option<BySize>,
    /// What lies below `runs` and is not of the layout, as the first listing saw it.
    pub foreign: ForeignEntries,
    /// The first runs that were kept although a rule reached them and that a person
    /// should know of: at most `REPORT_NOTES_MAX`, each run once.
    pub noted: Vec<KeptRun>,
    /// The first failures that the cleanup went past: at most `REPORT_NOTES_MAX`.
    pub failures: Vec<FailureError>,
    /// How many failures the cleanup went past.
    pub failed: u64,
}

impl PruneReport {
    /// The weight of everything that was removed below the data root: by the sweep, by the
    /// time rules and by the size rule. The sums stop at the largest `u64`.
    pub fn freed(&self) -> TreeSize;
    /// The space that the cleanup freed, in bytes: `freed().on_disk`, and for a log of the
    /// daemon that was trimmed, the bytes it lost.
    pub fn freed_bytes(&self) -> u64;
    /// Whether nothing failed and the size rule is met or not set.
    pub fn is_complete(&self) -> bool;
}

/// What became of the log of the daemon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaemonLog {
    /// The system keeps the log of the daemon (Linux): nothing was looked at.
    NotKept,
    /// Nothing is at the path.
    Absent,
    /// The file has `bytes` bytes, which is no more than the bound: nothing was changed.
    Within { bytes: u64 },
    /// The head of the file was cut off: it had `before` bytes and has `after`.
    Trimmed { before: u64, after: u64 },
    /// The file was not trimmed; the failure is in `failures`.
    Refused,
    /// On macOS, the cleanup stopped before it looked at the file.
    NotReached,
}

/// What a sweep removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Swept {
    pub parked: u32,
    pub temporary: u32,
    pub freed: TreeSize,
    pub failed: u32,
}

/// The runs that a pass met and kept, by the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeptCounts {
    /// Runs with a marker.
    pub active: u64,
    /// Runs that are not finished and have no marker.
    pub unfinished: u64,
    /// Runs that are blocked.
    pub blocked: u64,
    /// Run folders without a usable run state that no rule may remove yet.
    pub unusable: u64,
}

/// What the time rules did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ByAge {
    /// Runs that were examined.
    pub visited: u64,
    /// Run folders that were removed.
    pub runs: u64,
    /// Runs that lost at least one log.
    pub logs: u64,
    /// The weight of the run folders that were removed.
    pub freed_runs: TreeSize,
    /// The weight of the logs that were removed.
    pub freed_logs: TreeSize,
    pub kept: KeptCounts,
}

/// What the size rule did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BySize {
    /// The rule, in bytes.
    pub limit: u64,
    /// The size of everything below `runs` when the pass began.
    pub before: TreeSize,
    /// Runs that were offered to the removal.
    pub visited: u64,
    /// Run folders that were removed.
    pub runs: u64,
    /// Their weight.
    pub freed: TreeSize,
    /// The estimate at the end: `before.on_disk` minus `freed.on_disk`.
    pub after: u64,
    /// Whether `after` is no more than `limit`.
    pub met: bool,
    /// Whether the pass ended because a run of its listing was gone: somebody else removes
    /// at the same time, and the rule is left to that cleanup. `met` is then false.
    pub yielded: bool,
    pub kept: KeptCounts,
}

/// A run that was kept, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptRun {
    pub run: RunRef,
    pub standing: RunStanding,
}
```

### 5.7 Errors

```rust
/// Why `pero prune` did not end with success.
#[derive(Debug, thiserror::Error)]
pub enum CleanupError {
    /// A rule of the settings is zero. Nothing was touched.
    #[error(transparent)]
    Settings(#[from] SettingsError),
    /// The data root is refused. Nothing was touched.
    #[error(transparent)]
    Root(#[from] RootError),
    /// The cleanup could not go on. `report` holds what it had done.
    #[error("the cleanup stopped before its end")]
    Stopped {
        #[source]
        source: StopError,
        report: Box<PruneReport>,
    },
    /// The cleanup reached its end, and something failed or the size rule is not met.
    #[error("the cleanup is not complete: {}", shortfall(.report))]
    Incomplete { report: Box<PruneReport> },
}
```

`shortfall` is private. It gives `<n> of its steps failed` when `failed` is `n` above 0; for a size rule that is not met, `the size rule was left to another cleanup` when the pass yielded (OZ7) and `the size rule is not met` otherwise; and both parts, joined by `, and `, when both hold.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    /// `rule` is `keep_logs`, `keep_runs` or `max_size_bytes`.
    #[error("the retention rule {rule} is zero: a rule that is not set is left out")]
    ZeroRule { rule: &'static str },
}

/// Why a path is not the data root of a cleanup. `path` is the text of the settings; in
/// `Inspect` it is the path that could not be looked at, which is that text, `/`, the home
/// folder, a folder above it or a path below the data root (OR4 to OR6, OR10).
#[derive(Debug, thiserror::Error)]
pub enum RootError {
    #[error("the data root is empty")]
    Empty,
    #[error("the data root {path:?} holds a control character")]
    ControlCharacter { path: String },
    #[error("the data root {path:?} is not an absolute path")]
    NotAbsolute { path: String },
    #[error("the data root {path:?} holds the path component \"..\"")]
    ParentComponent { path: String },
    #[error("the data root {path:?} is the root of the file system")]
    FileSystemRoot { path: String },
    /// The data root is the home folder, a folder above it, or a folder below which the home
    /// folder lies under its own names. `home` is the text of the context.
    #[error("the data root {path:?} is the home folder {home:?} or a folder above it")]
    HomeFolder { path: String, home: String },
    #[error("the data root {path} does not exist")]
    Missing { path: String },
    #[error("the data root {path} is not a folder")]
    NotAFolder { path: String },
    #[error("cannot look at {path}, which the checks of the data root need")]
    Inspect {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error(
        "the data root {path} belongs to the user {owner}, and the cleanup runs as the user {user}: run it as the user of the daemon"
    )]
    NotOwner { path: String, owner: u32, user: u32 },
}

/// Why the cleanup could not go on.
#[derive(Debug, thiserror::Error)]
pub enum StopError {
    #[error(transparent)]
    List(#[from] ListRunsError),
    #[error(transparent)]
    Store(#[from] PruneError),
    #[error("cannot write the report")]
    Output(#[source] std::io::Error),
}

/// One thing that failed and that the cleanup went past. In the messages, `<run>` is the
/// space, the workflow and the run id, joined by `/`.
#[derive(Debug, thiserror::Error)]
pub enum FailureError {
    #[error("cannot examine the run {}", address(.run))]
    Standing {
        run: RunRef,
        #[source]
        source: StorageError,
    },
    #[error("cannot remove the run {}", address(.run))]
    Run {
        run: RunRef,
        #[source]
        source: PruneError,
    },
    #[error("cannot remove the logs of the run {}", address(.run))]
    Logs {
        run: RunRef,
        #[source]
        source: PruneError,
    },
    /// The sweep went past `failed` entries; `source` is the first of its failures.
    #[error("the sweep went past {failed} entries that it could not remove")]
    Sweep {
        failed: u32,
        #[source]
        source: PruneError,
    },
    #[error(transparent)]
    DaemonLog(#[from] DaemonLogError),
}

/// Why the log of the daemon was not trimmed. `path` is the path of the file.
#[derive(Debug, thiserror::Error)]
pub enum DaemonLogError {
    #[error("the log of the daemon {path} is not a regular file")]
    NotAFile { path: String },
    #[error("the log of the daemon {path} has {names} names")]
    SeveralNames { path: String, names: u64 },
    #[error(
        "the log of the daemon {path} belongs to the user {owner}, and the cleanup runs as the user {user}"
    )]
    NotOwner { path: String, owner: u32, user: u32 },
    #[error("the log of the daemon {path} changed while it was trimmed")]
    Changed { path: String },
    #[error("cannot trim the log of the daemon {path}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}
```

### 5.8 The report as text

The command writes lines to `out`. Every line ends with one line feed and is handed to the writer whole, with one call of `write_all`. A line holds no control character but that line feed: every control character in a path and in the text of an error is written as U+FFFD. Numbers are decimal digits without separators. A duration is written with `Duration::to_string`, a time in the text form of `Timestamp`.

The lines, in the order in which they are written. `<run>` is the space, the workflow and the run id of a run, joined by `/`.

| # | Line | Written |
| --- | --- | --- |
| 1 | `cleanup of <data root> at <now>` | Always; `<data root>` is the text of the settings |
| 2 | `rules: keep_logs=<d> keep_runs=<d> max_size_bytes=<n>` | Always; a rule that is not set is `none` |
| 3 | `daemon log: none` | macOS, nothing at the path |
|  | `daemon log: <bytes> bytes, not trimmed` | macOS, within the bound |
|  | `daemon log: trimmed from <before> to <after> bytes` | macOS, trimmed |
|  | `daemon log: not trimmed` | macOS, refused, after the `failure:` line that says why |
| 4 | `swept: parked=<n> temporary=<n> freed=<bytes> failed=<n>` | Always; `freed` is `on_disk` |
| 5 | `by age: visited=<n> runs=<n> logs=<n> freed=<bytes> active=<n> unfinished=<n> blocked=<n> unusable=<n>` | When a time rule is set; `freed` is `on_disk` of the run folders and of the logs together |
| 6 | `by size: limit=<bytes> before=<bytes> visited=<n> runs=<n> freed=<bytes> after=<bytes> met=<yes or no> active=<n> unfinished=<n> blocked=<n> unusable=<n>` | When the size rule is set; `before` and `freed` are `on_disk` |
| 7 | `foreign: entries=<n> first=<path>` | When `foreign.count` is above 0: what lies below `runs` and is not of the layout |
| 8 | `failures: <n>` | When `failed` is above 0 |
| 9 | `freed: <n> bytes` | Always the last line; `<n>` is `freed_bytes()` |

Three kinds of lines are written at the moment they arise, so before the line of the part they belong to:

- `kept: <run>: <reason>`, for a run that enters `noted`. The reason is `not finished (<status>) and without a marker` for `Unfinished`, with the status in the text of the contract, such as `running`; `blocked by <path>: <what>` for `Blocked`, where `<what>` is `not a folder`, `not a regular file`, `a format that this version of Pero does not read` or `the run state of another run`; `no run state` for `Leftover`; `a run state that cannot be read` for `Damaged`.
- `failure: <text>`, for a failure that enters `failures`. The text is the message of the `FailureError` and after it the message of every cause down its chain of sources, each joined to the one before by `: `.
- `yielded: <run>: gone since it was listed; the size rule is left to the cleanup that removes at the same time`, once, when the size pass ends as OZ7 says. It stands before line 6.

When the cleanup stops (OE3), it writes `stopped: <text>`, with the message of the `StopError` and of its causes in the same form, and then line 9. The line of the part in which it stopped is not written, and neither is any of the lines 4 to 8 that would have followed it; the lines `kept:` and `failure:` that were written before the stop stay.

### 5.9 Exit codes

| Code | When |
| --- | --- |
| 0 | `prune` returned `Ok` |
| 1 | `prune` returned an error; the settings could not be read (`StepVarsError`, `ConfigError`); the clock failed |
| 2 | Wrong usage, as `clap` finds it |

### 5.10 What 300 calls

The variant of the top-level command and the call that the binary makes; `cli.config` is the global option `--config` (130, note for 300), `env` the `Environment` of the process, `clock` the clock, `out` standard output:

```rust
/// Removes what the retention rules no longer keep.
Prune(pero_ops::PruneArgs),
```

```rust
let settings = if args.step {
    pero_ops::PruneSettings::from_step(std::env::vars_os())?
} else {
    let config = pero_config::Config::load(cli.config.as_deref(), &env)?;
    pero_ops::PruneSettings::from_config(&config)
};
let context = pero_ops::PruneContext {
    now: clock.now(),
    platform: pero_platform::Platform::current(),
    user: pero_platform::current_uid(),
    home: std::env::var("HOME").ok().filter(|home| !home.is_empty()),
    daemon_log: pero_ops::DaemonLogLimits::default(),
};
pero_ops::prune(&settings, &context, &mut out).await?;
```

With `--step` the binary loads no configuration: in the environment of a step the load fails with `NoHome`, as for `pero wrapper`. An error is written to standard error by the binary, as for every command, with its chain of causes; the report is on standard output already. The exit codes are those of section 5.9.

`HOME` reaches the context when it is set, valid UTF-8 and not empty; what `prune` makes of the text is OR3, and what the check is worth is D18. Without `--step` the choice of the source does not look at the environment: a `PERO_VAR_PRUNE_DATA_ROOT` left in a shell changes nothing (D4). With no root configured the data root is the default of 130 (D27). These lines hold inputs that the checks rest on, the user, the home folder and the choice of the source, so they get cases of their own in `233-ops-wire-prune` (section 12).

## 6. Removal safety

### The code

- OS1. `pero-ops` removes nothing itself. Outside tests the crate has no call of `remove_file`, `remove_dir`, `remove_dir_all` or `rename`. Everything below the data root that goes, goes through `remove_run`, `remove_run_logs` or `sweep_leftovers` of the one `FileStore` that `prune` built.
- OS2. That store is built over `settings.data_root`, as given, after the checks OR1 to OR11 passed for the same text, and over nothing else. Before the checks have passed, nothing is opened, listed, written or removed, and nothing is written to `out`.
- OS3. The crate writes one file: the log of the daemon, at the path `daemon_log_path(settings.data_root)`. It opens it without creating and without truncating, and changes it only as OL8 to OL10 say. It creates no file and no folder, and changes no mode, no owner and no date.
- OS4. No path comes from an argument or from the content of a file. The command has no argument that is a path. The data root comes from the settings; the addresses of runs come from `old_runs`.
- OS5. The command sends no signal, starts no process and reads no clock and no file date.
- OS6. What the cleanup can be led to remove outside the data root is bounded by the store alone: its rule on links, with the one limit of a folder swapped during a call, and its rule on the owner (113, PK1 to PK5 and PG7).

### Every test, and everything anybody runs for this task

- OT1. A test lets the product remove and trim only inside a temporary folder that the same test created with `tempfile::TempDir`. The data root of a test is `<that folder>/data` or another folder below that folder; in the cases of OR8 it is a path below that folder that leads to such a folder through a link that lies below that folder too; in the cases of D26 it is a second spelling of a folder of the `TempDir`, which the case proves as OT4 says. Where a test itself removes something below its data root, it does so through `pero_state::FileStore` over that data root and in no other way (case 111).
- OT2. No path of a test comes from an argument, an environment variable or the working directory. No test builds a path from `$HOME`, from the repository or from `target/`. A home folder in a test is a folder of the test’s own `TempDir`, never the real one. The one text that is put in front of a path of the `TempDir` is the constant `/System/Volumes/Data`, on macOS, for a second spelling (the conventions of `test-cases.md`).
- OT3. One real path is named as a data root, `/`, and only in the cases that expect its refusal (cases 15 and 16). Each of them fails at its start, before it calls the product, when the effective user is 0. In them the product, were it wrong, would still be refused twice: by its own owner check and by that of the store, because `/` belongs to the user 0.
- OT4. Before a test calls `prune` for a data root that is to be cleaned, its helper checks that the canonical path of the data root lies below the canonical path of the `TempDir` it holds and is not that path itself, and fails the test otherwise. A case that names a folder of its `TempDir` by a second spelling expects a refusal; because a wrong product would clean there, the case proves before the call, with `std::fs::metadata`, that the path has the device number and the file number of the folder of the `TempDir` it stands for, and fails otherwise.
- OT5. A case with a link that leads beside the data root leads into `OUT`, a second `TempDir` of the same test. The case takes a picture of `OUT` before the call, every name with its kind and its bytes, and asserts after the call that the picture is the same.
- OT6. No test sends a signal, and none starts a process. A test that changes a mode changes it only inside its own `TempDir` and holds a guard that sets it back when it is dropped, also when the test fails.
- OT7. Nobody runs `rm` for this task, and nothing is deleted by a script. A temporary folder is removed by the `TempDir` that made it. What a failed test leaves stays and is recorded in `notes.md`. No command of this task is run as the user root.
- OT8. **Binding for 233, 300 and 301, and for everybody at a keyboard.** No test of this task starts a process. A test of a later task that starts `pero prune` as a process uses the sandbox of the acceptance crate: the environment is cleared, and all three roots are set inside the test’s own `TempDir`; `HOME`, when the case needs one, is a folder of that `TempDir`. A bare `pero prune` takes `.pero/data` in the home folder of the account as its data root (D27) and, also with no rule set, sweeps there and on macOS trims `daemon.log` there. Nobody runs it by hand on a machine of this loop outside such a sandbox.

## 7. The terms

- `ROOT` is the data root. `RUNS` is `ROOT/runs` and `ACTIVE` is `ROOT/active`; `DIR(r)`, `MARKER(r)` and the *parked name* are those of 113, section 7. `LOGFILE` is `daemon_log_path(ROOT)`.
- The **standing** of a run is what `run_standing` answers (113, PS1 to PS8): `Absent`, `Marked`, `Finished`, `Unfinished`, `Leftover`, `Damaged` or `Blocked`.
- A moment `t` is **past `K` at `now`** when `t.checked_add(K)` is `Some(e)` and `e <= now`.
- The **end** of a finished run is its `ended_at`, and its `started_at` when it has none.
- A run **falls under** a time rule of the length `K` when `run_id.start()` is past `K` at `now` and, for a run that stands as `Finished`, its end is past `K` at `now` too. For a run that stands as `Leftover` or `Damaged` the run id alone decides.
- `K_min` is the shorter of the time rules that are set.
- A run is **counted as kept** by its standing: `Marked` adds 1 to `active`, `Unfinished` to `unfinished`, `Blocked` to `blocked`, `Leftover` and `Damaged` to `unusable`. A run that stands as `Unfinished`, `Blocked`, `Leftover` or `Damaged` when it is counted as kept is also **noted**: it enters `noted` with that standing, unless `noted` holds `REPORT_NOTES_MAX` runs or holds this run already. `Absent` is counted nowhere.
- A **failure** adds 1 to `failed` and enters `failures` unless that list holds `REPORT_NOTES_MAX`.
- A **look** asks the system what is at a path without following a link there.
- The **identity** of a path is the pair of the device number and the file number that `std::fs::metadata` reports for it, which follows links (`std::os::unix::fs::MetadataExt`). Two paths with one identity are one folder, however they are spelled.
- The **tails** of a canonical path are, for every `k` from 1 to the number of its parts behind the root, its last `k` parts joined by `/`.

## 8. Behaviour

Statements are numbered; `test-cases.md` names them.

### General

- OG1. Every name of section 5 can be imported from the crate root of `pero_ops`, and the crate has no public module. The constants have the values of section 5.1.
- OG2. `prune` takes its time from `context.now` alone. It reads no clock and no date of a file, starts no process, sends no signal, opens no network connection, uses no randomness, writes no `log` record and prints nothing: all its output goes to `out`.
- OG3. `prune` works in this order: the rules of the settings (OV10); the checks of the data root (OR1 to OR11); lines 1 and 2; the log of the daemon (OL); the sweep (OW); the time rules (OA); the size rule (OZ); the closing lines (OP). A part that a setting switches off is passed over.
- OG4. Outside a Tokio runtime the future of `prune` is ready at its first poll. On a runtime it gives the same result for the same data root.
- OG5. `prune` keeps nothing between two calls, and leaves nothing below the data root that says that it ran.

### The settings

- OV1. `from_config` gives `data_root` as `config.data_root()`, `keep_logs` as `config.keep_logs()`, `keep_runs` as `config.keep_runs()` and `max_size_bytes` as `config.max_size_bytes()`.
- OV2. `from_step` looks only at pairs whose name begins with `PERO_VAR_PRUNE_`, byte for byte. Every other pair is passed over. When a name comes more than once, the last pair counts.
- OV3. A name that begins with `PERO_VAR_PRUNE_` and is none of `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_LOGS`, `PERO_VAR_PRUNE_KEEP_RUNS` and `PERO_VAR_PRUNE_MAX_SIZE_MB` gives `Unknown`.
- OV4. `PERO_VAR_PRUNE_DATA_ROOT` must be set: `Missing` otherwise. Its value becomes `data_root` as it is; nothing but OV5 is asked of it here, because `prune` checks the text (OR1).
- OV5. For each of the four: a value that is not UTF-8 gives `NotUtf8`, and an empty value gives `Empty`.
- OV6. `PERO_VAR_PRUNE_KEEP_LOGS` and `PERO_VAR_PRUNE_KEEP_RUNS`, when set, are read with `Duration::from_str`: a refusal gives `NotADuration` with that error, a duration of zero gives `ZeroDuration` with the text (the rule of 130, V5). A variable that is not set is `None`.
- OV7. `PERO_VAR_PRUNE_MAX_SIZE_MB`, when set, must be one or more of the digits `0` to `9` and nothing else, with a value from 1 to 4 294 967 295; leading zeros are allowed (the rule of 130, V4, for a variable). `max_size_bytes` is that value times 1 048 576. Anything else gives `NotASize` with the text. A variable that is not set is `None`.
- OV8. When several faults are present, the one reported is the first in this order: an unknown name, the least in the order of its bytes; the data root; `keep_logs`; `keep_runs`; the size.
- OV9. `step_vars(config)` gives, in this order: `(DATA_ROOT_VAR, config.data_root())`; `(KEEP_LOGS_VAR, d.to_string())` when `keep_logs` is set; `(KEEP_RUNS_VAR, d.to_string())` when `keep_runs` is set; `(MAX_SIZE_MB_VAR, n.to_string())` for `config.max_size_mb()` when it is set. Every key is a text that `pero_contracts::workflow::VarName` accepts. For every `Config`, `from_step` of these pairs, each key with `PERO_VAR_` in front, is `Ok(from_config(config))`.
- OV10. `prune` refuses settings in which a rule is zero, `keep_logs` or `keep_runs` of zero seconds or `max_size_bytes` of 0, with `CleanupError::Settings(ZeroRule { rule })`, the first of the three in this order. Nothing was looked at.

### The data root

The checks are made in this order, and the first that fails ends the call with `CleanupError::Root`: OR1, OR2, OR3, OR4, OR5, OR6, OR10, OR7. `P` is `settings.data_root`. Nothing was changed, and nothing was written to `out`. Statements changed in iteration 2 are marked; OR10 and OR11 are new and stand where they belong in the order.

- OR1. The text: empty gives `Empty`; a control character gives `ControlCharacter`; a text that does not begin with `/` gives `NotAbsolute`; a `..` among the parts that the `/` characters separate gives `ParentComponent`. These are the rules of the configuration for a path (130, V2), in its order.
- OR2. A text whose `std::path::Path::components` are the root alone, which is `/`, `//`, `/.` and the like, gives `FileSystemRoot`. Nothing was looked at.
- OR3. (Changed.) `H` is `context.home` when it holds a text that is not empty and begins with `/`; otherwise there is no home folder, and OR3, OR6 and OR10 are passed over. When `Path::new(H).starts_with(Path::new(P))`, the answer is `HomeFolder { path: P, home: H }`: the data root is the home folder or a folder above it, as texts. Nothing was looked at.
- OR4. (Changed.) `std::fs::metadata(P)`, which follows links: a refusal of the kind `std::io::ErrorKind::NotFound` gives `Missing`; every other refusal of the system, a path through a regular file among them, gives `Inspect { path: P, .. }`; something that is no folder gives `NotAFolder`. The identity and the owner of the data root are those of this one answer.
- OR5. (Changed.) `std::fs::metadata("/")`: a refusal gives `Inspect { path: "/", .. }`. When the identity of `/` is the identity of the data root, the answer is `FileSystemRoot { path: P }`, whatever the text of `P` is: a link to `/` and a second name of `/` are found alike.
- OR6. (Changed.) The home folder, upward. `std::fs::canonicalize(H)`: a refusal of the kind `NotFound` means that there is no home folder, and OR6 and OR10 are passed over; every other refusal gives `Inspect { path: H, .. }`. Then, for the canonical path and for every folder above it that `Path::ancestors` gives, as far as `/`, in this order: `std::fs::metadata` of it; a refusal gives `Inspect` with that path; an identity that is the identity of the data root gives `HomeFolder { path: P, home: H }`. So a link to the home folder, the home folder under a second name, and a folder above it under a link or a second name are all refused.
- OR10. (New.) The home folder, downward. For every tail `t` of the canonical path of OR6, from the shortest: `std::fs::metadata` of `P`, a `/` and `t`. A refusal of the kind `NotFound` or `NotADirectory` means that nothing is there, and the next tail is tried; every other refusal gives `Inspect` with that path; an identity that is the identity of the canonical home folder gives `HomeFolder { path: P, home: H }`: the home folder lies below the data root under its own names. What OR6 and OR10 together do not find: a folder that stands above the home folder only under a name that the system does not report, neither as a part of the canonical path nor as the place of the same names below it, such as `/System/Volumes` on macOS; a home folder that is mounted or linked below the data root under other names; and a folder that the system itself reports as two, with two device numbers, such as one network export that is mounted twice. The cleanup works below `P/runs` and `P/active` and on `P/daemon.log` alone, and the store goes through no link there (113, A5).
- OR7. The owner of the folder of OR4, when it is not `context.user`, gives `NotOwner { path: P, owner, user: context.user }`.
- OR8. A data root that is a link to a folder, or that lies behind a link, passes when what it leads to passes: the data root is taken as given (110, F2), and the cleanup then works in the folder the link leads to.
- OR9. After the checks `prune` builds `FileStore::new(P)`. A refusal of that constructor is `RootError::NotAbsolute`.
- OR11. (New.) Every look of OR4 to OR10 is made once, in the order of the checks, before the store is built and before the first line is written. The checks say what the folders were at that moment. Nothing holds the data root afterwards: the store and the trim reach it by the text `P` again. What can put another folder at that text in between is a user who can write a folder above the data root (the third premise, D20).

### The log of the daemon

- OL1. When `context.platform` is `Platform::Linux`, nothing at `LOGFILE` is looked at, opened or changed, `daemon_log` is `NotKept`, and no line 3 is written. Everything below is for `Platform::Macos`, on whichever system the code runs; there `daemon_log` is `NotReached` in a report of a cleanup that stopped before the trim answered, which only a failure of the output at line 1 or 2 brings about.
- OL2. `LOGFILE` is looked at. Nothing there gives `Absent`. Nothing is created.
- OL3. Something that is not a regular file, a link included, is refused with `NotAFile`; a regular file with more than one name with `SeveralNames`; a regular file whose owner is not `context.user` with `NotOwner`; in this order. The file is not opened.
- OL4. A file whose length is at most `max_bytes` gives `Within { bytes }` with that length. The file is not opened.
- OL5. Otherwise the file is opened for reading and writing, without creating and without truncating. What was opened must be a regular file with one name, of the user, with the device number and the file number that the look saw: otherwise the answer is `Changed`, and nothing is written.
- OL6. `L` is the length of the opened file. When `L` is at most `max_bytes`, the answer is `Within { bytes: L }`. `keep` is `keep_bytes`, and `max_bytes` when that is less. `from` is `L` minus `keep`.
- OL7. `start`: when a line feed lies at a position `p` with `from <= p` and `p + 1 < L`, `start` is `p + 1` for the first such `p`. Otherwise `start` is `from`. So the part that is kept begins with a whole line wherever the tail holds the end of one.
- OL8. (Changed.) The bytes from `start` to `L` are copied to the positions from 0 on, in rising order: a position is written only after every position before it, so a kept part that overlaps its target is copied whole. A read that gives no byte is OL16.
- OL9. Then the length is read once more, as `L2`. When it is less than `L`, the answer is `Changed`, and the file is not cut. When it is more, the bytes from `L` to `L2` are copied behind those of OL8. (Changed.) A read that gives no byte is OL16.
- OL10. The file is cut to `L2 - start` bytes. The answer is `Trimmed { before: L2, after: L2 - start }`.
- OL11. So when nobody writes the file during the trim, its content afterwards is exactly its former bytes from `start` on. The file is the same file: its file number, its mode and its owner are unchanged, no other entry was created, and nothing was renamed.
- OL12. With a writer that holds the file open in append mode: what it wrote before the look of OL9 is kept, in order; what it writes between that look and the cut is lost; everything later lands at the new end. A line that the writer hands to the system in one write, as the logger of the binary does (`crates/pero/src/logger.rs`), is kept whole or lost whole. With a writer that is not in append mode the trim bounds nothing: such a writer goes on at its old position. 232 sets the writer up (section 12).
- OL13. A refusal of the system at the look, the open, a read, a write or the cut gives `Io { path, source }`. After a refusal during OL8 or OL9, the head of the file can hold bytes of its tail; its end is as the writer left it.
- OL14. Every answer of OL3, OL5, OL9, OL13 and OL16 is a failure, `FailureError::DaemonLog`, with `daemon_log` as `Refused`. The cleanup goes on.
- OL15. The trim runs on the thread that polls `prune` and holds one buffer of 65 536 bytes.
- OL16. (New.) A read of OL8 or OL9 that returns no byte before the end of the part it copies means that the file became shorter under the trim: by a second trim, or by a hand that emptied the file. The trim ends with `Changed`; the file is not cut, and no read is tried again, so the copy ends in every case. The head of the file can then hold bytes of its tail, as after OL13.

### The sweep

- OW1. `sweep_leftovers(context.now)` is called exactly once in every cleanup that passed the checks, whatever the rules are, after the log of the daemon and before any other call of the store.
- OW2. `swept` gets its `parked`, `temporary`, `freed` and `failed`. `failed` of the report grows by `failed` of the sweep, and when that is above 0 and the sweep names its first failure, `failures` gets one entry `Sweep { failed, source }`.
- OW3. An error of the call stops the cleanup (OE3).

### The time rules

- OA1. The pass is made when `keep_logs` or `keep_runs` is set; `by_age` is then `Some`. Otherwise `by_age` is `None`, and no call of the store is made for it.
- OA2. The pass asks `old_runs` with the limit `OLD_RUNS_MAX`, first without `after` and then with the `next` of the answer before, and takes the runs in the order of the answers.
- OA3. The pass ends at the first run whose `run_id.start()` is not past `K_min` at `now`, and when an answer has no `next`. The run that ended it and every run after it are not examined, and no further page is asked.
- OA4. For every run before that, `run_standing` is called once, and `visited` grows by 1.
- OA5. A run that stands as `Finished` and falls under `keep_runs` is handed to `remove_run(run, now)`.
- OA6. A run that stands as `Finished`, does not fall under `keep_runs` or has no such rule, and falls under `keep_logs`, is handed to `remove_run_logs(run)`.
- OA7. A run that stands as `Finished` and falls under no rule is left: no call, no count.
- OA8. A run that stands as `Leftover` or `Damaged` is handed to `remove_run(run, now)` when it falls under `keep_runs`. Otherwise it is counted as kept. `keep_logs` never touches it.
- OA9. A run that stands as `Marked`, `Unfinished` or `Blocked` is counted as kept; no removal is called for it. `Absent` is passed over.
- OA10. `remove_run` answers `Removed { freed, .. }`: `runs` grows by 1 and `freed_runs` by `freed`. It answers `Kept(standing)`: the run is counted as kept by that standing.
- OA11. `remove_run_logs` answers `Removed { freed }`: when `freed.entries` is above 0, `logs` grows by 1 and `freed_logs` by `freed`; a run that had no log left changes no count. It answers `Kept(standing)`: the run is counted as kept by that standing.
- OA12. When `run_standing` answers an error, that is a failure `Standing`; when `remove_run` or `remove_run_logs` answers an error other than `NotOwner` and `Worker`, that is a failure `Run` or `Logs`. The pass goes on with the next run.
- OA13. `keep_logs` that is as long as `keep_runs` or longer is no error: every run that falls under `keep_logs` then falls under `keep_runs` or is too young for both, and `logs` stays 0.

### The size rule

- OZ1. The pass is made when `max_size_bytes` is set, after the time rules; `by_size` is then `Some`. Otherwise `by_size` is `None`. `runs_size` is called exactly once in a cleanup with the rule and never in one without.
- OZ2. (Changed.) The pass first asks `old_runs` for its first answer, from the oldest, as OA2 says, and only then calls `runs_size`: a run that somebody else removes while the size is measured is then still in the listing (D3). `before` is the answer of `runs_size`, `limit` the rule. The estimate begins as `before.on_disk`. When it is at most `limit`, the pass ends: `visited` and `runs` are 0, and no removal is asked.
- OZ3. (Changed.) Otherwise the pass takes the runs of that first answer in their order and then asks on with the `next` of each answer, as OA2 says. Before every run it compares: when the estimate is at most `limit`, the pass ends.
- OZ4. Every run is handed to `remove_run(run, now)` without a call of `run_standing`, and `visited` grows by 1. So a finished run goes whatever its age, and a run folder without a usable run state goes when the store lets it (113, PR2).
- OZ5. (Changed.) `Removed { freed, .. }`: `runs` grows by 1, `freed` by `freed`, and the estimate falls by `freed.on_disk`, not below 0. `Kept(standing)` with a standing other than `Absent`: the run is counted as kept. `Kept(Absent)` is OZ7. An error other than `NotOwner` and `Worker` is a failure `Run`, and the pass goes on.
- OZ6. The pass ends when an answer has no `next`. `after` is the estimate at the end, and `met` is whether it is at most `limit`. The size is not taken again.
- OZ7. (New.) `Kept(Absent)`: a run that the listing of this pass named is gone. The time rules and the sweep of this cleanup ended before the pass began, so somebody else removes below `runs` at this time, and what the pass measured no longer holds. The pass ends at once: after that answer the size pass calls no method of the store, neither a removal nor a listing.
- OZ8. (New.) A pass that ended by OZ7 has `yielded` true, `after` as the estimate at that moment and `met` false; in every other pass `yielded` is false. The line `yielded:` of section 5.8 is written at that moment, with the run that was gone. The cleanup then goes on to its closing lines and returns `Incomplete` (OE2), whose text names the reason (section 5.7).

### The report and the output

- OP1. The lines are those of section 5.8, in its order, each written when its part is over; a `kept:` line and a `failure:` line are written when the run is noted and when the failure is counted, before the next call of the store; the `yielded:` line likewise (OZ8).
- OP2. `foreign` is the `foreign` of the first answer of `old_runs` that the cleanup got, and `ForeignEntries::default()` when it asked none.
- OP3. A run is noted at most once in a cleanup, also when both passes meet it. After `REPORT_NOTES_MAX` runs no `kept:` line is written; after `REPORT_NOTES_MAX` failures no `failure:` line. The counts go on.
- OP4. `freed()` is the sum of `swept.freed`, of `freed_runs` and `freed_logs` of the time rules and of `freed` of the size rule. `freed_bytes()` is its `on_disk`, plus `before - after` when `daemon_log` is `Trimmed`.
- OP5. After line 9 the writer is flushed.

### The end

- OE1. `prune` returns `Ok(report)` exactly when the cleanup reached its end, `failed` is 0, and the size rule is met or not set: when `is_complete()` holds.
- OE2. When the cleanup reached its end and `is_complete()` does not hold, it returns `Incomplete { report }`. All lines were written.
- OE3. The cleanup stops, with `Stopped { source, report }`, when `sweep_leftovers`, `old_runs` or `runs_size` answers an error; when `remove_run` or `remove_run_logs` answers `NotOwner` or `Worker`; and when a write to `out` or its flush fails (`StopError::Output`). After the stop no method of the store is called. Unless the output failed, the lines `stopped:` and 9 are written. `report` holds what was done until then: a pass that had begun is in it with the counts it had, and for the size rule `after` is the estimate at the stop and `met` says whether that is at most the limit; a pass that had not begun is `None`. (Changed.) The size pass has begun when `runs_size` has answered: a stop at its first listing or at the measurement leaves `by_size` as `None`. `daemon_log` is as OL1 says.
- OE4. `Settings` and `Root` are returned before anything was looked at below the data root, and nothing was written to `out`.

### What is never removed

- ON1. Nothing of a run that has a marker: not its folder and not its logs, by no rule and whatever its run state says. The command asks for no removal of a run that stood as `Marked`, and the store looks at the marker again in every removal (113, PS8, PN2).
- ON2. A run that is not finished and has no marker, and a run that is blocked, however old (113, PN3).
- ON3. A run folder without a usable run state whose run id is younger than `PRUNE_GRACE`, by no rule and whatever the length of `keep_runs` (113, PR2).
- ON4. A run that is created while the cleanup works. A time rule never reaches it: a rule is at least one second long, and its run id is of that moment (113, D7). The size rule meets it as a young leftover or with its marker, and keeps it.
- ON5. The run of the workflow that runs the cleanup: it has its marker while its step works.
- ON6. A marker, `ACTIVE`, the folders of the spaces and of the workflows below `RUNS`, anything below `ROOT/workflows`, a foreign entry, and every other entry at the top of the data root, the socket included. Of the top of the data root the command changes `LOGFILE` alone.
- ON7. Anything outside the data root, as far as the store promises it (OS6), and for the log of the daemon as OL3 and OL5 say: a link at `LOGFILE` is never opened.
- ON8. With no rule set, no run folder and no log.

### Bounds and cost

- OB1. Beside its counters the command holds one answer of `old_runs`, at most `OLD_RUNS_MAX` addresses, at most `REPORT_NOTES_MAX` noted runs and as many failures, and the buffer of OL15. Nothing grows with the number of runs.
- OB2. The time rules cost one `run_standing` for every run older than `K_min` and at most one removal for each, and one `old_runs` for every 1 000 of them and one more. The size rule costs one `old_runs`, one `runs_size`, and then one `remove_run` for every run it meets until the rule is met, with one `old_runs` for every 1 000 of them. Every `old_runs` is one pass over all names below `runs` (113, A14), so the cost of a cleanup does not grow in a line with the history: the listing grows with its square (section 10).
- OB3. Nothing bounds the time of a cleanup. Section 10 has the measurements.

### Workspace

- OX1. `crates/pero-ops/Cargo.toml` names these dependencies and no other: `clap`, `pero-config`, `pero-contracts`, `pero-platform`, `pero-state`, `thiserror`; and for its tests `tempfile` and `tokio` with `macros` and `rt`. Each is in the list of the workspace already; `Cargo.lock` gains no package.
- OX2. No public item of another crate changes, and no file of another crate. The frozen acceptance targets of the other tasks pass unchanged.
- OX3. The acceptance tests are a new target, `tests/acceptance/tests/ops_prune/`. `tests/acceptance/Cargo.toml` gains one line, `pero-ops = { workspace = true }`, under `[dev-dependencies]`.

## 9. The daemon, and a second cleanup, beside it

**The daemon and the runs.** What the daemon can do between two looks of a removal, and what the cleanup then finds, is the table of 113, section 9, “The daemon acts while the cleanup looks”. This task adds nothing to it: every removal is one call of the store, which examines the run again by itself, so nothing that the walk learned earlier can make a removal unsafe. A standing that changed between `run_standing` and the removal shows as `Kept` with the new standing (OA10, OA11).

**A death of the cleanup.** At any point of a removal: what 113, section 9, “What the readers see”, says; the next cleanup begins with the sweep. Between two runs: nothing is half done. During the trim: before OL8 nothing changed; inside OL8 or OL9 the head of the log holds a copy of lines of its tail and the length is unchanged, so no line of the tail is lost and the next trim cuts the head off; after OL10 the trim is done.

**The writer of the log of the daemon**, in append mode:

| The writer writes a line | What becomes of it |
| --- | --- |
| Before the open of OL5 | Kept when it lies behind `start` |
| Between the open and the look of OL9 | Kept: OL9 copies it |
| Between the look of OL9 and the cut of OL10 | Lost, whole |
| After the cut | At the new end of the file |

**A second cleanup.** Not prevented (D3). Three parts, each with what holds.

*The sweep and the time rules.* Neither cleanup removes what one alone would keep: what each decides for a run does not depend on the other (113, D20). One may find a run gone, which is passed over (OA9), and both may count the same removal.

*The size rule.* Each pass lists the oldest runs, then measures, then asks for removals from the oldest, and ends at the first run of its listing that is gone (OZ2, OZ7). Both cleanups walk in the same order. So a run that one of them removes after the other has listed is, in the usual case, the first run that the other asks for and may remove: the other finds it gone and ends its pass before its size rule has removed anything. From then on one cleanup works alone, on a measurement of its own, and the two together remove what that one would remove alone. What can go beyond that is, exactly, the weight of runs that the other cleanup removed after this pass made its first listing and that this pass did not meet as gone before it ended. That takes one of these:

- The run that the other cleanup was removing while this pass measured: its folder had its parked name already, so it is in no listing, and what was left of it is in the measurement. At most the weight of one run.
- A removal of this pass that fails with an error, and not with `Kept(Absent)`, because the other cleanup takes the run while this one weighs it (113, A13). It is a failure, the pass goes on without the credit, and the next run that both ask for ends one of the two passes. At most the weight of that run, each time.
- A listing whose first 1 000 run folders are all runs that no rule may remove, so that the runs that the other cleanup takes during the measurement are on no page that this pass listed before it. And a time rule of the other cleanup that removes a run with a later run id before an older one, because the older one ended later, while this pass measures. In both, at most the weight of what the other cleanup removed during the one measurement of this pass.

A person who removes run folders by hand during a size pass is met in the same way. Closing the rest takes a lock or a measurement before every removal, and the design has neither (D3, A10).

*The log of the daemon.* Two trims at once each copy and cut by their own view of the file. A trim whose read meets the end early answers `Changed` and does not cut (OL16), and so does one that finds the file shorter at its second look (OL9). Between that look and the cut nothing is checked. So the cut of the trim with the older view can remove more than the lines of one instant: everything that the other trim had kept behind that length. And when the other trim has cut the file to less in between, the cut sets a length above the present one, which extends the file with zero bytes (`set_len`; measured in design review 1); the daemon then appends behind them. After two trims at once the log can have lost lines, hold lines twice or out of place, and hold a stretch of zero bytes. Nothing but that file is affected.

**The clock.** A `now` that lies in the past makes the rules reach fewer runs. A `now` that lies far in the future makes them reach every finished run: retention by time trusts the clock of the machine, as the schedule does.

## 10. How it is tested, and what was measured

`test-cases.md` lists the cases. The acceptance tests are the new target `tests/acceptance/tests/ops_prune/`, in process, written from this specification through the public interface, with its own `support.rs`. They build a data root in a temporary folder through `pero_state::FileStore` and by hand, call `prune` with a `now` of their choice and a writer that keeps the lines, and follow section 6. What cannot be staged from outside, an answer of the store that the file system does not give on demand, is a unit test with a scripted `PruneStore`. Nothing of this task is reachable through the binary, so no case starts a process.

No test sleeps, reads a clock or uses the network: every time is a value of the context.

Measured by the prototype of the design, which is not the product: the walks of D8 to D12 over the merged `FileStore`, and the trim of OL5 to OL10. macOS, Apple silicon, APFS, release build, toolchain 1.101.0, one run each, on a machine under load. **Nothing was measured on Linux.** The numbers say the order of size on one system and are no bound.

| What, on a data root of 30 000 finished runs in 100 workflows, each with one log, plus one active run and one that is not finished | Result |
| --- | --- |
| `sweep_leftovers` with nothing to sweep | 14 ms |
| `keep_logs`, first night: 30 002 runs examined, 30 000 logs removed | 7.3 s |
| `keep_logs`, the night after: 30 002 runs examined, nothing to remove (D10) | 4.2 s, 0.14 ms a run |
| `runs_size`: 210 111 entries, 491.5 MB on disk for 33.6 MB of file lengths | 2.9 s |
| Size rule at 90 % of that: 3 001 runs removed | 5.0 s |
| `keep_runs`: 26 999 runs removed | 40.8 s, 1.5 ms a run |
| `keep_runs`, the night after: 2 runs examined | 4 ms |
| Most memory of the process, all of the above in one process | 3.4 MB |

For a larger history, from these numbers and those of 113 (A14), and not measured: the cost does not grow in a line. Every answer of `old_runs` is one pass over all names below `runs`, 55 to 57 ms for 100 000 names, and a walk asks one for every 1 000 runs it examines, so the listing grows with the square of the history while the examinations grow with the history. 144 000 kept runs, one run every ten minutes for a thousand days: about 17 s of examinations and about 12 s of listing, half a minute a night. 525 000, one run a minute for a year: about a minute of examinations and about two and a half minutes of listing. 231 reads its timeout from this paragraph.

| The trim, bounds of 4 MiB and 1 MiB, lines of 100 bytes | Result |
| --- | --- |
| A writer in append mode at full speed, 200 trims, 6 406 084 lines written | Longest trim 5.5 ms. In the file at the end: 10 524 whole lines, none broken, none out of order, the last line written is the last line of the file. 5 lines lost, in one place |
| A writer in append mode with a pause of 100 µs a line, 6 trims | No line lost |
| A writer that is not in append mode, 20 trims | The file was 4.6 MB at the end and each later trim kept about 20 KB: the bound does not hold (OL12) |

Looked at once, on macOS: `Path::components` of `/`, `//`, `/.` and `/./` is the root alone; `canonicalize` of a link to `/` is `/`; a file with two names reports 2; a named pipe is no regular file for a look, and an open of it for reading and writing returns at once.

Iteration 2, for D26, on macOS, with a program that only looks (`metadata`, `canonicalize`) at folders made for it below `target/design2-230/scratch/`, and with `stat` on the folders above:

| What | Result |
| --- | --- |
| A scratch folder, and the same path with `/System/Volumes/Data` in front | One device number and one file number. `canonicalize`, `/bin/realpath` and the `realpath` of Python return the second spelling unchanged |
| `/Users/..` and `/System/Volumes/Data/Users/..` | Both are `/`. `/System/Volumes/Data` has a file number of its own: it is on no chain of `..` above a home folder, and a home folder lies below it all the same |
| `/private/var/folders` and `/System/Volumes/Data/private/var/folders` | One folder: the temporary folder of a test can be named by a second spelling |
| OR6 for a home folder `S/home/u`, with the data root given as the home folder, as its second spelling, as the second spelling of `S/home` and of `S`, and as a link to it | Refused, each by the identity of a folder on the canonical chain |
| OR10 for the data root `S/b`, where `S/b/home` is a link to `S/home`; and for `/System/Volumes/Data`, looked at only | Refused: the data root joined with a tail of the canonical home path is the home folder |
| The data root `/System/Volumes`, looked at only | Not found by OR6 or OR10: the limit that OR10 states |
| The data root `S/home/u/data`, and a folder beside the home folder | Pass |
| A data root given as a path through a regular file | `metadata` refuses with `NotADirectory` |
| A home folder that does not exist; a home folder behind a folder of the mode 0 | `canonicalize` refuses with `NotFound`; with `PermissionDenied` |

Read in the merged store for D3 (`crates/pero-state/src/file/prune.rs`): a removal that loses the run to somebody else answers `Kept(Absent)` at each of its four steps, the examination, the weighing, the looks above and the rename; `runs_size` counts everything below `runs`, a parked folder included. Not run: two cleanups as two processes, and two trims at once; what section 9 says of them is by reading.

## 11. Files this task may touch

The developer:

- `crates/pero-ops/Cargo.toml`
- `crates/pero-ops/src/lib.rs`
- `crates/pero-ops/src/prune.rs` (new) and files below `crates/pero-ops/src/prune/` (new)
- `Cargo.lock`, as Cargo writes it for the new dependencies of `pero-ops`
- `tasks/230-ops-prune/notes.md`, and its own entries under `## 230-ops-prune` in `docs/open-questions.md`

Not edited: the root `Cargo.toml`, every other crate, `crates/pero/`, `scripts/`, the workflows of CI.

The acceptance test author: new files under `tests/acceptance/tests/ops_prune/`, the one line of OX3 in `tests/acceptance/Cargo.toml`, and `Cargo.lock` as Cargo writes it for that line.

Dependencies, each in the list of the workspace already, with the reason: `clap`, for the arguments type (“Commands”); `thiserror`, for the errors (“Errors”); `pero-contracts`, for `Timestamp`, `Duration` and `RunRef`; `pero-state`, for `PruneStore` and `FileStore`; `pero-config`, for `Config` in `from_config` and `step_vars`; `pero-platform`, for the type `Platform`. No crate is added to the workspace. Tokio is no dependency of the product code: the command awaits the store and starts nothing.

## 12. Split, proposed tasks and notes for other tasks

### Split

No split. The estimate is about 1 100 lines of product code and 800 of unit tests, in one crate that is empty today, around one function; the acceptance target is 80 cases with one support file. One reviewer reads it in one session, and no part of it is useful without the others: the checks, the walks and the report are one command.

### Tasks, in the form of the board

This design needs **no task in another crate** to be built, and 230 waits for nothing. Three tasks follow from it; the first is on the board by the ruling of design review 1.

| Id | Part, crate | Scope | Depends on | Who waits for it |
| --- | --- | --- | --- | --- |
| `233-ops-wire-prune` | Assembly, `pero` | The command `prune` in the top-level command of the binary, with exactly the lines of section 5.10; `--config` as a global option if it is not one yet. Its cases, each in the sandbox of OT8: the exit codes 0, 1 and 2; `--step` without the variables ends with 1 and the text of `StepVarsError::Missing`; a `PERO_VAR_PRUNE_DATA_ROOT` in the environment changes nothing without `--step`; the report is on standard output and an error on standard error; `PERO_TEST_CLOCK` gives the time of the first line; a `HOME` of the sandbox reaches the home check; no configuration and no `HOME` ends with 1 and `NoHome` | 230 | 231, whose cases start `pero prune --step` from the binary; 301 |
| `117-state-root-marker` | State store, `pero-state` | A file at the top of the data root that says that the folder is a data root of Pero, with a format version. The daemon writes it when it opens its store, through a temporary file and a rename, and is its one writer; a cleanup never writes it. A function that answers for a data root whether the marker is there, for `pero-ops`. Whether the removing methods of `PruneStore` refuse without it as well is for its design; if they do, statements of 113 change and the task goes through specification review. It also records the name `daemon.log` at the top of the data root as taken (D21) | 113, merged | `235-ops-prune-root-marker`; 232 at the latest, so that no installation exists whose data root has no marker. 230 does not wait |
| `235-ops-prune-root-marker` | Operations, `pero-ops` | The sixth check of the data root, as the paragraph below gives it | 230 and 117 | 232 at the latest |

**What this command checks once the marker exists** (`235`; nothing of it is built in 230). After OR7 and before OR9, `prune` asks the function of 117 for `P`. A data root without the marker is refused with a new variant, `RootError::NotADataRoot { path }`, with the text `the folder {path} is not marked as a data root of Pero: no daemon has started on it`; a refusal of the look is `Inspect`. The check stands before the first line is written, so before the trim and before the first call of the store, and it has no exception for the default root and none for `--step`. Its cases: a folder with the whole layout and a log above the bound but no marker is refused and unchanged; the same with the marker is cleaned; the order behind `NotOwner`. Case 1 of this task matches every variant of `RootError`, so 235 changes that frozen case through specification review, as the process asks. The other four checks stay; the home check is then a second guard, and choice (d) of A8 can be taken up again.

Proposed **only if** the person answers the question that names it (`docs/open-questions.md`):

- A1, a record of a cleanup by hand: a contracts task for the record and a state task that writes and lists it, or a change of this command into a client that starts the workflow.
- A4, a floor for the size rule: a new setting, so a task of `pero-config`, and a small change here.
- A6, the bounds of the log of the daemon as settings: two rows of the table of 130, a task of `pero-config`, and two variables more in section 5.3.
- A7, a daemon that writes or reopens its log file itself: a task of the assembly, which owns the logger, with the trim of this task removed afterwards.
- A8, a check of the modes: a change of this task’s crate alone, `234-ops-prune-root-modes`. A8, the home folder from the user database and not from `HOME`: a function of `pero-platform` and one line of the binary; not needed once 235 is done.

### Notes for 231

- The command of the step is `pero prune --step`, with the path of the daemon’s own executable in front (“One binary”): the `PATH` of steps need not hold `pero`. How the embedded workflow names that path is yours.
- Give the system space the pairs of `pero_ops::step_vars(&config)` as its variables, with the values that the daemon resolved. A step then sees them as `PERO_VAR_PRUNE_DATA_ROOT` and so on. A rule that is not set has no variable; an empty one fails the cleanup (D6).
- The daemon’s values must win, and that is not enough. The main file gives variables to every space (131). A `[vars]` key `PRUNE_KEEP_RUNS` of an administrator must not replace the rule of the daemon. And a key that begins with `PRUNE_` and is none of the four, such as one that an administrator sets for workflows of their own, loads without complaint and then fails every nightly cleanup through OV3. So keep the variables of the main file out of the system space altogether, or refuse a `[vars]` key that begins with `PRUNE_` when the configuration is loaded: the prefix is reserved.
- The step must run as the user that owns the data root, which is the user of the daemon. Never make it run as another user (113, A16; D19).
- Keep the limit of parallel runs of the workflow at one, so that two cleanups never overlap through the workflow (D3). A `pero prune` typed beside it is not prevented.
- The step needs a timeout: the concept requires one for every step (“Reliability”). Take it from the largest history the installation is meant to hold, and not in a line with it: section 10 says why the listing grows with the square of the history, and gives about four minutes for 525 000 kept runs; 27 000 removals took 41 s here, and the first cleanup of an old installation removes everything at once. A cleanup that the timeout kills leaves nothing wrong (D25), and the next one goes on where it ended.
- The exit code 1 makes the run fail, and the notification of the space then tells a person: once, at the first failed run, and once more on recovery (concept, “Notifications”). A size rule that stays unmet for weeks therefore tells a person once, and while it lasts no other failure of the cleanup is announced; the failed runs stand in the run list (D16, A4). A cleanup whose size pass yielded to a cleanup by hand fails in the same way, for one night.
- Your cases that start `pero prune --step` need the command in the binary, which is `233-ops-wire-prune`, and follow OT8.
- The runs of `system/prune` are runs like any other: the same rules remove their logs and their folders, so the history of the cleanups is as long as `keep_runs`, and “how much space it freed” as long as `keep_logs`.
- A step never gets `PERO_TEST_CLOCK`. A test that needs a cleanup at a chosen time through the workflow sets the variable in the command of a test version of the workflow, or calls `pero prune` by hand with the variable set.

### Notes for 232

- The log file of the daemon on macOS is `pero_ops::daemon_log_path(config.data_root())`: `daemon.log` at the top of the data root. Use that function; the name is fixed here because the command must find the file (130, A18, read with the note of 130 for 230).
- **Append mode.** The trim needs a writer that appends (OL12), and A7 stands on the condition that you verify it under launchd before you rely on it. `man launchd.plist` says of `StandardErrorPath` that the file is opened for reading and writing and created when missing; it does not say that it is opened for appending. Verify it on a machine, with a trim under a running daemon. If launchd does not append, start the daemon through a shell that does: `/bin/sh -c 'exec <pero> --config <file> daemon 2>>"<log>"'`.
- **The owner.** The file must belong to the user of the daemon, be a regular file and have one name; otherwise the trim refuses and every cleanup fails (OL3). launchd creates a missing file as the user of the job, so name that user in the setup, or create the file yourself as that user.
- The data root belongs to the user of the daemon, and nobody else can write below it: these are the two premises of 113 (D20). Create it with a mode that gives the group and others no write permission.
- A third premise, which is yours as well: nobody but the user of the daemon and an administrator can write a folder above the data root. Who can write there can put a link to another folder of the daemon’s user in the place of the data root after the checks of the cleanup (D20, OR11). Say so in what the installation prints, and do not place the data root in a folder that others can write, such as a shared temporary folder.
- `117-state-root-marker` comes before you at the latest: an installation whose data root has no marker would be refused by every cleanup once `235-ops-prune-root-marker` is in.
- Do not make the data root the home folder of the user of the daemon, or a folder above it: a cleanup by hand refuses such a root (OR3, OR6, OR10), while the step of the workflow, which has no `HOME`, does not know of it. The default, `.pero/data` in the home folder, is below it and passes.
- On Linux nothing is written to that path, and the command looks at nothing there.

### Notes for 300 and 233

- **Binding: OT8.** Every test that starts `pero prune` as a process uses the sandbox of the acceptance crate, with the environment cleared and all three roots inside the test’s `TempDir`. A bare `pero prune` works on `.pero/data` in the home folder of the account (D27). The same holds for 301.
- Section 5.10 is the whole wiring. `--config` is a global option; with `--step` no configuration is loaded. The report goes to standard output, an error to standard error. Exit codes: section 5.9.
- `HOME` is read by the binary and passed in the context; an empty value is no home. The user of the context is `pero_platform::current_uid()` and nothing else (D19).
- The command runs on the one runtime of the binary like every other. It needs no shutdown future (D25).
- The logger of the binary writes every line with one write of the whole line. Keep that: the trim keeps or loses whole writes (OL12), so a line that is written in parts could be cut in the log file on macOS.

### Notes for 301 and the end-to-end tests

Cases that this task cannot run and hands on. OT8 binds every one of them that starts the command.

- A cleanup beside a real daemon that creates and finishes runs: nothing of an active run goes, and a run list never shows a run in parts for longer than one call (113, section 9).
- `pero prune` as a second real user: refused with the text of `RootError::NotOwner`; and as the user root over a data root of another user: refused (113, A16). Neither can be run by a session of this loop.
- `pero prune --step` in a run of `system/prune`: the report is the step log, the run fails when the cleanup returns 1.
- On macOS, under launchd: the log of the daemon is trimmed while the daemon writes, and the daemon’s next line is at the end of the file (the append premise of 232).
- The exit codes 0, 1 and 2 of the real process, if 233 has not held them already.
- Two cleanups as two processes with a size rule: one of them yields (OZ7), and together they remove no more than section 9 allows.

### Notes for the owner of the state store

- `daemon.log` at the top of the data root is a name that `pero-ops` has taken (D21): on macOS the standard error of the daemon is written there, and the cleanup trims it. No task of `pero-state` uses that name for anything else; `117-state-root-marker` records it with the layout.
- The marker of 117 is asked for here in section 12.

### Notes for 203 and 200

- 203: A10 of 113 stands. A time rule or the size rule removes a run whose output a rerun under way reuses; expect the absence and fail the step with a reason that says so. A size rule that cannot be met does this every night, to every finished run (A4).
- 200: the two rules that 113 asked of you hold this design up as well: a run id is made from the clock when `create_run` is called (ON4), and a finished run state is written only when no wrapper of the run is alive.

## 13. Assumptions

Each is an entry of `docs/open-questions.md`, section `## 230-ops-prune`. Six are for the person: A1, A3, A4, A6, A7 and A8. Design review 1 advises to accept each as assumed, A4 with the correction of F7, A7 on the condition that 232 verifies append mode, and A8 with the checks by identity and the marker as a task. A15 and A16 are new in iteration 2.

- A1. **For the person.** A cleanup that a person starts by hand leaves no record: its report goes to the terminal. “Visible in history” is the run of `system/prune` and its step log (D17).
- A2. The variables of the step are variables of the system space with the keys `PRUNE_DATA_ROOT`, `PRUNE_KEEP_LOGS`, `PRUNE_KEEP_RUNS` and `PRUNE_MAX_SIZE_MB`, read strictly; the prefix `PRUNE_` is reserved in that space (D5, D6).
- A3. **For the person.** A time rule compares the end of a run, and its run id; `keep_logs` removes the log files of the attempts and nothing else (D8, D9).
- A4. **For the person.** The size rule has no floor: it removes finished runs of any age, the oldest first, and when it cannot be met every finished run goes and the cleanup ends with the exit code 1. The notification tells a person once, at the first failed run, not every night; while the rule stays unmet no other failure of the cleanup is announced, and every night removes the runs that a rerun under way reuses (D11, D16; 113, A10).
- A5. A run folder without a usable run state goes by `keep_runs` and by the size rule; with neither it stays (D12). A run that is not finished and has no marker is reported in every cleanup and is no failure (D13).
- A6. **For the person.** The log of the daemon on macOS is `daemon.log` at the top of the data root, trimmed above 16 MiB to its last 4 MiB; both numbers are constants (D21).
- A7. **For the person.** The trim works in place and can lose the lines of one instant; it needs a writer in append mode, which launchd is assumed to give and which 232 verifies (D21, OL12).
- A8. **For the person.** The command refuses a data root that is `/`; that is the home folder of the caller, a folder above it or a folder below which the home folder lies under its own names; that is missing; or that is not owned by the user of the process. `/` and the home folder are compared by device and file number, not by name. The home folder is what `HOME` names, so there is no home check for a step, and with `sudo -u` it can be the caller’s. The command checks no mode, and it has no proof that a folder is a data root until the marker of A16 exists (D18, D20, D26).
- A9. No dry run, no rule by a count, no rule of a space or of a workflow, no default rule (D7).
- A10. Two cleanups at once are not prevented by the command. For the sweep and the time rules they keep what one alone would keep. For the size rule, a pass ends when a run of its listing is gone and leaves the rule to the other cleanup, with the exit code 1; what the two can still remove beyond what one alone would is bounded in section 9, by the weight of one run outside two rare cases. Two trims at once can damage the log of the daemon and nothing else (D3).
- A11. A failure at one run is counted and passed; the exit codes are 0, 1 and 2 (D15, D16).
- A12. The arguments type has the one flag `--step`, and `prune` takes the settings and not the arguments (D4, D23).
- A13. Every cleanup walks from the oldest run and remembers nothing; the size is measured once and the rest is an estimate; the cost of a night does not grow in a line with the history, because every listing passes over all names (D10, D11, section 10).
- A14. Nothing of this design was run on Linux, as the user root, as a second user, with two real processes or under launchd (section 10).
- A15. With no root configured the command works on the default data root of 130 like on any other, and a missing one is refused, never created. No test and no session starts the command bare: OT8 binds 233, 300 and 301 (D27).
- A16. The file that marks a data root is `117-state-root-marker`, a task of `pero-state`, and the check of it here is `235-ops-prune-root-marker`; 230 waits for neither, and 232 waits for both (D28).
