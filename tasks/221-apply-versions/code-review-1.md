Verdict: approved

# 221-apply-versions: code review 1

Reviewed at 23b3290: the local diff `origin/main...HEAD` (main is 040a26c, merged into the branch at 2a44496). The developer's commit changes `crates/pero-preflight/src/apply.rs`, `src/apply/tests.rs`, `src/lib.rs`, `Cargo.toml`, `Cargo.lock` and the section “Development 1” of `notes.md`. They were read against `spec.md` and `test-cases.md` of design iteration 2, `design-review-2.md`, `CLAUDE.md` of this worktree, the concept (“Workflow version”, “Preflight check”, “Access to spaces”, “Agents working at the same time”) and the merged code that the two functions call: the file store of 111 (`crates/pero-state/src/file/workflows.rs`), `pero-access`, the API types of `pero-contracts`, `check_file` of 220 and `check_bytes` of `pero-workflow`.

Open: 0 P0, 0 P1, 0 P2, 2 P3.

The code does what the specification says, statement by statement, and I found no departure in behaviour or in the interface. `scripts/check.sh` is green. The frozen tests are unchanged (`git diff --exit-code 5b2d116 HEAD -- tests/acceptance` answers 0), and the branch changes nothing outside the files of section 11. The code ran on Linux for the first time in this review, with 12 and with 2 processors: 29 of 29 and 98 of 98. I seeded 74 faults in a scratch copy; 68 are caught and 6 survive. The six are of two kinds: an await after the last store call, which design review 2 and the acceptance author had already named, and log records that the listeners of the tests cannot see or that no case looks for. Each kind is held by a reading case, and I read both: they are the two P3 findings.

## Findings

1. **P3. An await after the last store call of an apply is seen by no test.** `crates/pero-preflight/src/apply.rs:432` to `471`; `crates/pero-preflight/src/apply/tests.rs` (no case for it). Specification ST4 and D11, section 13, notes 2 and 6; design review 2, new finding 1; reading case 68. The code is right: the call of `accept_workflow` at line 432 is the last `.await` of `apply_workflow`, and I read every path from it to a return (below, “Reading case 68”). But with one `tokio::task::yield_now().await` seeded after that line, and with one seeded only on the path where the store answers an error, all 98 frozen tests and all 29 unit tests pass (faults e01 and e07). Note 2 for 300 (“hand `applied` to the scheduler before anything else is awaited”) and note 6 (a dropped command is safe at every point) rest on this property, and from this task on only two comments in capitals and the next reviewer's reading keep it. It is P3 and not P2 for these reasons: the code is correct; the property is no statement of section 6 for an apply (ST4 speaks of “between the first and the last”), and design review 2 rated the gap P3 and gave it to this reading; no unit case of `test-cases.md` (104 to 109) asks for it, and the developer wrote all of them; the fault needs an await where nothing needs one, and its effect needs two commands for one name in the same instant or a command dropped in that gap. What closes it: one unit test in the crate that counts the polls of the future of an apply with a store double and compares the poll in which the future is complete with the poll in which `accept_workflow` was called, for an answer `Ok` and for an answer `Err`; or the clause in ST4 and the one comparison in case 65 that design review 2 wrote. 222 writes into this crate next and is bound by the same rule, so the unit test is best in place before it.
2. **P3. LG2 and D16 are held by tests only for a record written on the thread of the test, and only for some answers.** `crates/pero-preflight/src/apply/tests.rs:358` (`heard` keeps the records of the thread of the test); `tests/acceptance/tests/apply_versions/support.rs:1192` (frozen: the thread of the case, or a text that holds `TMP`). Specification LG2 and D16; reading case 100. Four seeded faults survive every test: a record with the names of the secrets written inside the closure of the check, which runs on a thread of the blocking pool (f02); a record with the whole text of the workflow written there (f03); a second record with the source root beside the line of LG1 when the request has one, because no case and no unit test applies over a damaged file with a source root (f07); and a record for an apply that answers `Store(VersionOverflow)`, because the cases 79 and 80 do not look at the log (f11). The code has none of them: it has one call of a `log` macro, the one of LG1 (below, “Reading case 100”). Rated P3 because the test plan gives this to reading case 100 and the reading holds; the faults that a developer meets by accident are caught (a record on the calling thread, a record for every accepted version, another level, a record for a store error in general: f01, f08, f09, f10). What would hold more: in the unit tests a listener that also keeps the records of other threads whose text holds a mark of the test, such as a workflow name that only one test uses; one unit case with `damaged` and a source root; and “no log record” in the cases 79 and 80 when the frozen tests are next opened.

## The specification, statement by statement

Each line was read in the code and, where a case of kind A or U holds it, seen to pass and to fail under a seeded fault.

| Statements | Where | Result |
| --- | --- | --- |
| GN1, the surface of 5.2 | `lib.rs:55`, `lib.rs:67`; `apply.rs:21` to `39`, `77` to `86`, `89` to `171`, `199` to `269` | The six names are re-exported from the crate root; the module is private. Signatures, derives and public members are those of 5.2. The items of 220 are unchanged: the diff of `lib.rs` adds the module, the re-export and one paragraph |
| GN2 to GN6 | `apply.rs:330` to `341`, `478` to `487` | Only the two trait bounds. No `Send`, no lock, nothing kept. One `clock.now()` (line 402) |
| TS1, TS2, TS3 | `apply.rs:43` to `73` | Member by member as written |
| FR1 to FR5, DL1 | `apply.rs:315` to `320`, `346` to `364`, `490` to `507`; the actor at `408` and `510` | The order admission, space, request rule, mode; nothing of the store, the provider or the clock before all have passed |
| CK1 to CK6 | `apply.rs:368` to `397` | `names` once on the calling thread; one `check_file` inside `spawn_blocking`; a `JoinError` becomes `Worker` before the clock and the store; a report with a finding becomes `Refused` with the report as it is |
| ST1 to ST7, AN1 to AN3, PS1 to PS3 | `apply.rs:402` to `470` | The calls and their conditions are exactly those of ST3. `NewVersion` is that of ST2: the text and the source root go through the closure and come back by value, unchanged |
| DL2 to DL6, PS4 | `apply.rs:509` to `544` | `remove_workflow`, then both removals also when the first fails; `Leftover` before `Damaged`; nothing awaited but the three calls |
| DM1 to DM5 | by the store, through `apply.rs:417` to `450` and `513` to `518` | The function adds nothing: `accepted_record` answers an error for a damaged record, so its leftovers stay, and `Ok(None)` for a damaged or unusable tombstone, so they go |
| ER1 to ER7 | `apply.rs:175` to `196`, `273` to `303` | Every code of the table of 5.3; every text compared by the cases 7 to 27; sources as ER5 says; both types smaller than 128 bytes (case 28, on both systems) |
| LG1, LG2 | `apply.rs:457` to `465` | One record, `Warn`, the text of LG1 |
| WS1 to WS3 | `Cargo.toml`, `Cargo.lock` | The five dependencies and the one for tests of section 10, each with `workspace = true`; `tokio` with `rt`, for tests with `macros` and `rt`; five new edges and no new package; no lint attribute in the crate |

The design rules of `CLAUDE.md` that the task touches:

- **The version goes up only for a new content hash; a copy of every accepted workflow is stored.** Both are the store's (111 AC3 to AC7), and the function gives it the bytes of the request untouched. Seeded both ways: a text changed on its way to the store, an empty text (c01, c02), and in a scratch copy of the store a new version for the accepted hash and a copy that is not written (c03, c04). Each is caught by 14 to 33 tests of this task, first of all the cases 29 to 34, 39 and 63.
- **A version that fails the preflight check is never accepted; the last valid version stays.** `Refused` returns before the clock is read and before any store call (`apply.rs:386` to `397`); the cases 46, 47 and 72 hold “changes nothing”.
- **All state access goes through the state store interface.** No `std::fs` in the code of the task; the only questions to the file system are those of `check_file`.
- **Identity and permission through the access interfaces.** The caller is named by `admitted.identity.actor()` alone, and the admission is read through `Scope::level` with `Command::LEVEL`. Three seeded faults of `admits` are caught by 54, 57, 92, 93 and the two unit tests of case 104.
- **No secret value in an error, a log record or an answer.** `fetch` is never called. The names of the secrets go into the check by value and into no message of this task and no log record.
- **Errors.** `thiserror`, typed, not `#[non_exhaustive]`, the cause as `#[source]` or through `transparent`; every message starts in lower case, has no full stop and names the space, the workflow or the path it is about. No `unwrap`, `expect`, `panic!`, print, `anyhow` or `Box<dyn Error>` outside the tests.
- **Async runtime, interfaces that wait.** Generics over the two traits, no `Send` asked of a caller, `spawn_blocking` for the one piece of work that can block for long, `#[tokio::test(flavor = "local")]` in the unit tests.

## The reading cases

- **Reading case 51.** `check_file` is called at one place in the code of this task, `apply.rs:377`, inside the closure that line 376 gives to `tokio::task::spawn_blocking`. The closure is `move` and captures four owned values: the text (`String`), a clone of the `TargetSpace`, the answer of `names` (`Result<BTreeSet<SecretName>, SecretsError>`) and the source root (`Option<String>`). Nothing in the crate builds a runtime or a thread, so nothing lowers the stack.
- **Reading case 52.** `apply.rs:383` to `385`: the `JoinError` is returned as `Worker { source }` by `?`, before `clock.now()` (402) and before the first store call (417). Also run, not only read: “The check on the blocking pool”.
- **Reading case 68, an apply.** The awaits of `apply_workflow` are, in order: `secrets.names` (368), the handle of the check (384), `accepted_record` (417), `remove_paused_state` (419), `remove_last_interval` (420), `accept_workflow` (432). Between 417 and 432 there is nothing but these calls, one `matches!` and the building of the `Leftover` error. After line 432 there are four ways out and no `.await` on any of them: the `DamagedRecord` return (443), the `Store` return (449), and the `Ok` at 466, with or without the `log::warn!` of 458. What runs after 432 is a `match`, `WorkflowApplyResponse::new`, `AcceptedVersion::new`, one call of the `log` macro, which is a plain function call into the logger, and the moves into `Applied`. No store call, no yield, no spawn, no value whose drop waits. So the future of an apply is complete in the poll in which `accept_workflow` answers, which is what note 2 and note 6 of section 13 need. No test holds this (finding 1).
- **Reading case 68, a delete.** The awaits of `delete_workflow` are `remove_workflow` (513), `remove_paused_state` (521) and `remove_last_interval` (522), and nothing else: the three checks in front are comparisons, and after 522 the function only builds its answer. Case 89 holds this with a count, and the three seeded yields (before the first call, after the first, after the last) each fail it.
- **Reading case 100.** `grep` finds one call of a `log` macro in the product code of the crate, `apply.rs:458`. It is given `response.workflow`, `response.space`, `response.accepted.version` and the path that the store answered in `acceptance.damaged`: no text of the request, no source root, no user name, no name of a secret. It is reached only on the `Ok` path with `damaged` set. A delete has no log call at all, so a delete that answers `Damaged` or `Leftover` writes none; an apply that answers `Leftover` returns at line 424, before the one call. What the two functions call writes no log either: `pero-state`, `pero-workflow` and the code of 220 have no call of a `log` macro.
- **The unit test for the LG2 gap** (`a_call_that_fails_after_it_changed_something_writes_no_log_record`, `tests.rs:724`) holds what it names. I seeded one `log::warn!` at each of its three places: a delete that answers `Damaged`, a delete that answers `Leftover`, an apply that answers `Leftover` (f04, f05, f06). Each makes this test fail and no other test of the 127. It reads the records of its own thread from a listener of the unit tests; case 107 in the same program is the proof that the listener hears. It also holds the calls of a delete whose two removals both fail, the error that is reported and `removed()`, so it fails for other faults of mine as well, among them a delete that stops at the first removal that failed and one that reports the second error (g01, g02).
- **Reading cases 101, 102, 103.** No `std::fs`, no process, no randomness, no `static` outside the tests (`&'static str` is the type of the member `command`), one `clock.now()`. The manifest and the lock file are as section 10 and WS1 say. `scripts/check.sh` is green, and `git diff --stat origin/main...HEAD` names only files of section 11.

## The store calls: order, count, and a failure between two calls

Read against the file store, whose every method does its work in place, and seeded.

| Path | Calls | A failure in the middle leaves |
| --- | --- | --- |
| Apply, no base version, no workflow of the name (A1) | `accepted_record`, `remove_paused_state`, `remove_last_interval`, `accept_workflow` | The first removal fails: nothing changed, `Leftover`. The second fails: the paused state gone, no workflow, `Leftover` (ST5). The accept fails: both leftovers gone, no workflow, `Store(e)` with the code `internal` (ER3, D12). In no case a new workflow with an old pause, which is what D10 is for |
| Apply, no base version, a workflow exists | `accepted_record`, `accept_workflow` | Whatever the store's one call leaves (111 AC8); leftovers untouched |
| Apply, no base version, the look fails (a damaged or unusable record, a read error) | `accepted_record`, `accept_workflow` | Leftovers untouched; the accept gives the answer (ST3, last paragraph; case 67) |
| Apply with a base version | `accept_workflow` | Nothing but what the store's one call leaves. A conflict changes nothing, and no removal can come before it, because the removals are made only without a base version |
| Delete, the workflow exists or its record is damaged (A3) | `remove_workflow`, `remove_paused_state`, `remove_last_interval` | The removal of the workflow fails: all as it was, `Store(e)`, `removed()` false. A removal of a leftover fails: the workflow is gone, the other leftover is still removed, `Leftover`, `removed()` true |
| Delete, no workflow | `remove_workflow` | Nothing; the leftovers of the name stay (013 B6) |

No path loses a workflow, and none leaves a state that the specification does not name. The only error with another code than `internal` that can follow a write is none: `Conflict` needs a base version, and a call with a base version makes one store call. Seeded for an apply: the two removals swapped, the accept before the removals, either leftover not removed, the removals made when the look failed, with a base version or for a workflow that exists, a removal error ignored, the second removal made after the first failed, a look with a base version, the base version dropped. Seeded for a delete: the two removals swapped, either leftover kept, a stop at the first removal that failed, the second error reported, `Damaged` before `Leftover`, the removals for a workflow that does not exist, the leftovers of a damaged record kept, and `Ok` after a removal failed. All 20 are caught, most by the lists of calls of the cases 60, 73, 74, 83, 88, 95 and 96.

## The check on the blocking pool

- **A check that panics.** Run in the scratch copy with a `panic!` seeded at the top of the closure: the call answers `Err(Worker { source })` with `source.is_panic()`, the code `internal` and the message `the check of the workflow file did not finish`; `names` was called once, and the data root does not exist afterwards. The text of the source is `task 1 panicked with message "…"`: the chain that 300 logs for an `internal` error carries the panic message, which is one more text for note 7 of section 13 and nothing this task has to change.
- **A check that is cancelled.** The function never aborts the handle, and a blocking task that has started cannot be cancelled: it runs to its end and its answer is dropped. A task that has not started is cancelled only when the runtime shuts down, and then the answer is the same `Worker`, before any store call; with `shutdown_background()` the future of the apply is dropped with the runtime anyway. A call that is dropped while it waits lets go of the handle; the closure only checks, so nothing is written later (CK3; case 45).
- **No `Send` bound** is asked of `S` or `P`: the closure captures concrete owned values, and the cases 2 and 3 compile and pass with an `Rc<FileStore>` and stores that hold a `RefCell`.
- **The one thread.** Before the check it does three comparisons, `validate()`, which looks at the first character of the source root, and one clone of the `TargetSpace`. After it, the store calls run in place, as “Async runtime” allows for small state files: the copy is at most 262,144 bytes, because layer 1 refuses a larger text first. The text of the request is moved into the closure and back and is never copied on the thread of the runtime.
- One thing a caller should know and the doc comment does not say: `apply_workflow` must be polled inside a Tokio runtime, because `tokio::task::spawn_blocking` panics outside one; `delete_workflow` needs none (case 89 polls it by hand). GN5 speaks of arguments and holds. 300 calls both in a task of the runtime, so this is no finding.

## The errors

Every variant was compared with 5.2 and 5.3: the text, `code()`, the source, `removed()` and `ApiError::from`. The frozen cases 7 to 28 compare every text exactly and pass on both systems. `Request` and `Store` are `transparent`, so their text and their source are those of the inner error; `Worker`, `Leftover` and `DamagedRecord` keep the cause as `#[source]` and do not repeat its text; the others have no source. No message holds a secret, a user name or the text of a request. Twelve seeded faults of the codes, of `removed()`, of the `DamagedRecord` mapping, of the conversion and of a text that repeats its source are all caught; `code()` of `Store(Encode)` and `Store(Misplaced)` only by the unit test of case 105, as the acceptance author expected.

## The choice: a passing report without a workflow answers `Refused`

`apply.rs:393` to `397`. It is within the specification, and it cannot hide a fault that exists today.

- The branch is dead with the merged code. `check_file` leaves `workflow` empty only when layer 1 failed (`lib.rs:175`), and layer 1 fails with one finding for a text that does not read or with the list of `validate`, which `check_bytes` returns as an error only when it is not empty (`crates/pero-workflow/src/check.rs:21`). So a report without a finding always comes with a workflow, and the sentence of 5.2, that the function never puts a report without findings into `Refused`, holds.
- If a later change of layer 1 made it live, the call would fail closed: no clock read, no store call, the answer `invalid` with the text that 5.2 gives for this value. The file would then be one that layer 1 did not accept, so `invalid` is the right kind. What would be lost is the reason: the answer names no finding, and 300 logs nothing for `invalid`. That is a weak signal of a fault in layer 1, not a wrong acceptance.
- The other ways are worse or closed: a panic and `unreachable!` are forbidden, and an `internal` answer needs a variant that 5.2 does not have. No test can reach the branch without a seam in `check_file`. No finding.

## The unit tests and the seeded faults

The eight unit tests are the cases 104 (twice), 105 to 109 and the one for LG2. Each tests what it names: 104 for no level, `Reader`, `Member` and `Administrator`, with a level in another space that must not admit; 105 for all seven variants of `ChangeWorkflowError` in both error types; 106 for one, three and no findings; 107 with `previous` and `damaged` both set, the line of LG1 and the `NewVersion` that the store was given; 108 with removals that fail the test when called; 109 for `Invalid` and for `Unsupported`. They use a store double, a `ManualClock`, temporary folders, no network and no waiting.

The faults were seeded one at a time in a scratch workspace under `target/cr1-221/ws/`: a copy of `crates/pero-preflight`, a copy of `crates/pero-state` for two faults of the store, and a stand-in package that builds the committed test target `apply_versions` by its path, with every other crate taken from the worktree unchanged. Without a fault the scratch gives 98 of 98 and 29 of 29. Each fault ran against all 127 tests.

| Group | Seeded | Caught | By, among others |
| --- | --- | --- | --- |
| The admission and the checks in front | 7 | 7 | 54, 55, 56, 57, 91, 92, 93; unit 104 |
| The check: in place, the time before it, the time twice, no source root, the error of `names` swallowed, the findings of layer 2 ignored | 6 | 6 | 42, 43, 44, 45, 46, 47, 48, 49, 59, 65 (a) |
| The text, the hash, the copy, the record: a text changed so that every apply is a new hash, an empty text, the store giving a new version to the accepted hash, the store not writing the copy, the source root not recorded, another `through` | 6 | 6 | 29 to 34, 36, 38, 39, 42, 63, 82; unit 107 |
| The store calls of an apply | 11 | 11 | 60, 65, 66, 67, 69, 71, 72, 73, 74, 77, 80, 110; unit 104, 109 and the LG2 test |
| An await: before `accept_workflow`, after the look at the record, three places in a delete, after `accept_workflow`, after `accept_workflow` on its error path | 7 | 5 | 65 (a), 65 (b), 89. **Not caught: the two after `accept_workflow`** (finding 1) |
| A log record | 11 | 7 | 50, 75 to 78, 99; unit 107 and the LG2 test. **Not caught: four** (finding 2) |
| The store calls of a delete | 9 | 9 | 83 to 86, 88, 89, 94 to 97, 110; unit 104, 108 and the LG2 test |
| The codes, `removed()`, the mapping of ST6, the conversion, a text that repeats its source | 12 | 12 | 9 to 14, 16, 17, 24, 25, 73, 76, 78, 79, 80, 95, 97, 98; unit 105, 106, 109 and the LG2 test |
| The answer and the surface: `damaged` dropped, no `previous`, the actor, the two lists of commands swapped, the `path` left out | 5 | 5 | 4, 5, 29 to 34, 49, 58, 75, 77; unit 107 |
| All | 74 | 68 | |

The faults that the main session named: a version for an unchanged hash (c01, c03: caught), the copy not stored (c02, c04: caught), a store call out of order (d01, d02, g07: caught), a leftover not cleared (d03, d04, g05, g06, g08: caught), an await after `accept_workflow` (e01, e07: not caught), a log record with the names of the secrets (f01 on the calling thread: caught; f02 inside the closure: not caught), a wrong `code()` (h01 to h06: caught). The list of all 74 with the tests that failed for each is `target/cr1-221/logs/faults-summary.txt`; the faults themselves are in `target/cr1-221/faults/run_faults.py`.

## What was run

macOS, 12 processors, an ordinary user, debug builds, every command under a time limit. Logs in `target/cr1-221/logs/`.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`: `==> all checks passed`, exit 0; 3,683 tests passed, 0 failed, 0 ignored, in 60 test programs and 14 doc-test runs. No warning.
- `cargo test -p pero-preflight --locked`: 29 passed (21 of 220, 8 new).
- `cargo test -p pero-acceptance --test apply_versions --locked`: 98 of 98 in five runs in a row, and 98 of 98 in each of four copies of the test program run at once. The cases 65 and 89 never failed and never named a count.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean, exit 0.
- `cargo doc -p pero-preflight --no-deps --locked`: no warning; the links of the new module documentation resolve.
- The scratch workspace: the baseline twice, the 74 faults, and the probe of a check that panics.

Linux, `ubuntu:26.04` in Docker, arm64, kernel 7.0.12, Rust 1.101.0, the user `pero` (id 1001), the worktree mounted read-only, the build in `/tgt/cr1` of the volume `pero-linux-target-221`. Two runs of `docker run --rm`; the script and the logs are in `target/cr1-221/linux/` and `target/cr1-221/linux-out/`.

| Run | `cargo test -p pero-preflight --locked` | `cargo test -p pero-acceptance --test apply_versions --locked` | The test program 20 times |
| --- | --- | --- | --- |
| 12 processors | 29 passed | 98 passed | 20 of 20 with 98 of 98 |
| `--cpus 2` (`nproc` answers 2) | 29 passed | 98 passed | 20 of 20 with 98 of 98 |

## What did not run

- `scripts/check.sh` on Linux: only the two test commands above ran there; the linter for the Linux target ran on the Mac.
- Nothing as the user id 0; no release build; no `pero` binary was started by hand.
- The seeded faults and the probe ran on macOS only.
- A check that is cancelled was reasoned from the rules of Tokio and not run: a live call cannot observe it.
- A fault in the dead branch of “The choice” cannot be seeded so that a test could see it.

## Leftovers

Nothing in the source tree, no process, no container. Nothing was removed with `rm`.

- `target/cr1-221/` in the task worktree, ignored by git, 3.1 MiB: `ws/` (the scratch workspace: its manifests, the two copied crates, which hold the committed text again, the stand-in package and the probe test `ws/acc/tests/probe.rs`, which passes only with the seeded panic), `faults/run_faults.py`, `rep.sh`, `linux/run.sh`, `logs/` and `linux-out/`. The build output of the scratch workspace, 1.7 GiB, was cleared with `cargo clean` run inside it. The rest goes with `cargo clean` in the worktree or with the worktree.
- The build output of the worktree under `target/` grew by the debug build, the lint build for Linux and `target/doc`.
- Docker: the folder `/tgt/cr1` in the volume `pero-linux-target-221`, the build output of the two test commands on Linux. The volume `pero-linux-cargo` was used and may hold more of the package cache than before.
- `scripts/check.sh` wrote its usual ignored folders, `crates/pero-dashboard/ui/node_modules` and `crates/pero-dashboard/pages/dist`.

## Notes for the board and for the person

- Backlog: the two P3 findings. Both are tests in `crates/pero-preflight`; the first is best in place before 222 writes into the same module.
- For 300, beside section 13: the source chain of `Worker` holds the panic message of a check that panicked.
- For the person: nothing new. A1, A3, A5, A10 and A17 stand as the design left them; the code changes none of them.
