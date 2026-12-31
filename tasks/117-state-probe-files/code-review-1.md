Verdict: approved

# Code review 1 of 117-state-probe-files

Reviewed: the branch `task/117-state-probe-files` at `da8fa6e` (development 1), as the local diff against main at `666bd27` (`git diff origin/main...HEAD`). Nothing is pushed.

No P0, P1 or P2 finding. Four P3 findings for the backlog, two of them against the wording of the specification.

## The check

`scripts/check.sh` on the worktree as it stands, macOS: exit 0, “all checks passed”, 3 856 tests passed, 0 failed. Before it, `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone: passed. The tree was clean before and after. `git diff --exit-code 17c176e HEAD -- tests/acceptance/` exits 0: the freeze holds.

The branch changes only files that section 13 of the specification names: ten files of `crates/pero-state/src`, the task folder, the section `## 117-state-probe-files` of `docs/open-questions.md`, and the ten frozen files of `tests/acceptance/tests/state_commands/`. No manifest, no lock file, no new dependency. `file/prune.rs` and its tests have no diff.

## Findings

1. **P3. Each of the two helpers of KL3 has two names.** `crates/pero-state/src/file/io.rs`, lines 523 to 569. Reference: spec KL3; section 13 (“`io.rs`: the creation of a folder with a mode, and KL3”). KL3 names two ways, to map `PruneError` into `CommandError` or to give `rename` and `remove_tree` one neutral error that both callers map. The code does a third thing: `rename` and `remove_tree` keep `PruneError`, and `rename_folder` and `remove_folder_tree` are added with `std::io::Error`. It is an acceptable reading and needs no change now: the old name is a wrapper of a few lines around the new one, so there is one body, one counted operation and one answer per operation, and the closing sentence of KL3 holds (“no operation, no order and no answer of `PruneStore` changes”; `prune.rs` and its tests are untouched and pass). To resolve: when 116 next opens `prune.rs`, let it map the neutral error itself and drop the two wrappers.

2. **P3. Four answers for an entry that is gone between a look and the operation after it have no test.** `crates/pero-state/src/file/commands.rs`, line 161 (step 1 of CD2: the parked folder is gone at its removal), line 173 (step 3: nothing at the place at the rename), line 183 (step 4: the tree is gone at the removal) and line 261 (step 4 of CS1: “Gone already: nothing”); no test of `crates/pero-state/src/file/commands/tests.rs` and no frozen test stages them. Reference: spec CD2 (steps 1, 3 and 4), CD1 (step 4), CS1 (step 4); design review 1, finding 7; the developer's assumption in `docs/open-questions.md`; `tasks/117-state-probe-files/test-cases.md`, case 43 (e), which removes the place before the look at it and not before the rename. A fault seeded at each of the four survives all 151 unit tests and all acceptance tests, on macOS and on Linux (see “Seeded faults”). I rate it P3 and not P2 for three reasons: only another process that removes an entry between two operations of one call reaches these branches; each wrong answer would be a `bool`, a counter, or an error that the same call made again clears, and none decides what is removed (every fault on the removal safety of section 6 was caught); and the approved test plan stages none of them, so the developer built what the plan asks. To resolve: four small unit cases with `io.before(n, mover(..))`, which the tests of the cases 34, 35 and 43 already use; they fit the test plan of 116, which reworks exactly these pairs of a look and an operation. Until then the answer that the developer took for finding 7 (`Ok(false)` when the tree is gone after the call's own rename) is pinned by nothing.

3. **P3, against the specification. CS4, CD4 and the comment of `CommandSweep::removed` invite a second reading of what a sweep does with the parked folder of an owned id.** `tasks/117-state-probe-files/spec.md`, lines 105 and 106 (the comment), line 316 (CD4) and line 335 (CS4); the code is `crates/pero-state/src/file/commands.rs`, lines 238 to 240, and the comment is repeated in `crates/pero-state/src/command_store.rs`, lines 26 to 28. Reference: spec CS2, CS4, CD4, D9, CO1, section 7. The code follows CS2, which is the statement that decides (ruling 2 below). CS4 says “never removes or changes a place that the value owns”, which a reader takes to cover what the value's own failed removal parked; the comment “parked folders, and places that the value does not own” can be read with the clause on both; and the last sentence of CD4 (“finds the parked folder in step 1, removes it and answers `Ok(true)`”) holds only when no sweep came between. To resolve, in a specification amendment and not in this task: one clause each in CS4 and in the comment (“a parked folder is removed whoever owns its id”), and “unless a sweep removed it first, then `Ok(false)`” in CD4. No behaviour changes.

4. **P3, against the specification. “No error and no report holds a byte of a result file” does not hold for the cause of `CommandError::Document`.** `tasks/117-state-probe-files/spec.md`, line 204, against lines 165 to 171 of the same section; `crates/pero-state/src/error.rs`, lines 643 to 651; `crates/pero-state/src/file/commands.rs`, lines 114 to 117. Reference: spec section 5, CR1; `CLAUDE.md`, “Errors” (“never holds a secret value”) and “Secret values never appear in … logs”. The text of the variant holds the path only, as the specification writes it. Its `#[source]` is `pero_contracts::ReadError`, whose `Invalid` variant carries the `serde_json::Error` of the strict read, and the message of serde for a field it does not know or for a value of the wrong type names that field or quotes that value as the file spelled it. So a caller that logs the whole chain of causes can put bytes of a broken result file into the daemon log. The code is what section 5 prescribes, and `step_result` of 110 has the same chain; the wrapper is the only writer of the file, so only a result file that another process of the daemon's user replaced gives such a message. To resolve: a note for 222 and 223 (log the text of `Document` and the kind of its cause, not the message of the cause), and one sentence of the specification; a message of `ReadError` that quotes nothing of the file would be a contracts task.

## Rulings on the eight points

1. **KL3: an acceptable reading, P3 (finding 1).** The reason the developer gives is true: the unit test of 113 `a_failure_of_the_switch_is_reported_as_the_one_of_the_system` in `prune/tests.rs` calls `io.rename` and `io.remove_tree` and expects `PruneError`, and that file is outside section 13. The two forms of each helper are one operation: `rename` only calls `rename_folder` and maps the error, `remove_tree` only calls `remove_folder_tree` and maps the error; the failure switch is asked once, in the inner form, so the count of operations is the same for both callers. A later fix to the body reaches both.

2. **CS2 and CS4: the specification holds the developer's reading; no contradiction, a wording finding against the specification, P3 (finding 3); it does not hold the task.** CS2 says it in so many words: “a folder with a parked name: a parked folder, whoever owns its id, because a parked folder is no place any more”. D9 (“removes every parked folder and every place that the calling value does not own”) and the comment of `sweep_commands` name the parked folders without a condition, and section 7 defines a place as `DIR(c)`. CS4, the documentation of the trait and `in_use` speak of places. So a parked folder of an owned id is removed and counted in `removed`, the ownership stays (CO1), and the caller's repeated `remove_command` answers `Ok(false)` and ends the ownership. Nothing is lost by it: such a folder exists only because the value's own removal renamed the place and failed at the tree. In the daemon the state cannot arise, because the one sweep runs at the start, by a value that owns nothing (U8). **No frozen acceptance test fixes either reading:** the cases 37 and 46 sweep `PARKED(c(3))`, an id that nobody owns. The developer's unit test `a_sweep_removes_the_parked_folder_of_an_id_that_its_value_owns` fixes the reading of CS2; a specification amendment that chose the other reading would have to change that test and the code, but I see no reason for one.

3. **Design review findings 1 and 7: taken as asked.** Finding 1: the documentation of the trait says that the caller calls `remove_command` once more after `RemoveFolder` (`command_store.rs`, lines 52 to 55), and the test of case 34 makes that second call, also after each failure of the second call itself. Finding 7: `remove_command` answers `true` only when a tree removal of the call removed a tree, and a removal that fails in step 1 of CD2 is `RemoveFolder`; both are recorded in `docs/open-questions.md`. The second half is tested (case 34), the answer for a tree that is gone is not (finding 2).

4. **One writer, rename, roots, events, clock, threads: all hold.** The module writes no file at all. It creates folders (the data root through `create_folders`, then `commands` and a place, each alone and with `0o700`) and removes exactly one kind of entry, the tree at a parked name that the layout built from an id (`remove_parked` is the only removal and is called only with `layout.command_parked`). The wrapper stays the one writer of the two files. No lock, no path outside the data root, no file system event subscription, no clock and no time in `commands.rs` and `command_store.rs`. The four methods of CT1 hold no `await` point; `command_log` checks the ownership in place and hands the two looks and the read to `blocking::off_thread` in one piece of work that owns what it uses; no borrow of the set lives across an `await` (CT3). The test `on_a_runtime_the_read_of_the_log_leaves_the_file_operations_of_the_value_alone` is a real guard of CT2: both faults that move file operations of the log back onto the value's own `Io` are caught by it and by nothing else.

5. **Links: covered by the specification (CK1 to CK6), and this task makes nothing worse.** A link at `commands`: every method answers `NotAFolder { path: COMMANDS }` and nothing is created, listed, read, renamed or removed where it leads (cases 9, 19, 40). A link at `<id>`: `IdTaken` at a creation, because the creation fails on any taken name; `NotAFolder { path: DIR }` for the two reads and the removal of an owned id; foreign in a sweep (cases 8, 18, 38). A link at a parked name is never followed and never removed (cases 31, 38); a link at the result or the log is `NotAFile` (cases 17, 24); a link inside a place goes with it as a link (cases 28, 35, 39). Every call looks anew, so a link that replaces `commands` or a place between two calls is met by the look of the next call. A replacement between a look and the operation after it, inside one call, is the stated limit CK6, which belongs to 116 with the walk of 028. The decision of the person of 2026-12-30 withdraws a condition for the spaces root and the apps root only; section 1 says that for the data root it stands. Two notes for 116 are below.

6. **Secrets and text: nothing of this task carries a secret; one wording finding (finding 4).** An id is a validated `RunId`, so no id holds a control character. Every path in an error is built by the layout from the data root, fixed names and an id: a name that a listing gave never reaches a path or an error text (the sweep keeps only the id that a name function of the layout read from it, RS5), so a folder with a strange name in `commands` is counted and never quoted; case 43 (f) on Linux confirms that a name of the one byte `0xff` is foreign and stays. A control character can reach an error text only through the data root itself, which the configuration owns, as in every other error of the crate. The store keeps nothing of a command's output: it writes nothing into a place, reads the result and the log only on request, and after `remove_command` nothing is at the place or at the parked name. The comment of `CommandError` says that its texts belong in the daemon log and in no answer that a client reads (design review, finding 10).

7. **The tests as a product: 41 faults seeded, 37 caught, 4 survivors of one family, P3 (finding 2).** Details below. Both neighbours of the two faults that survived the acceptance tests are caught by the developer's unit tests.

8. **The process slip: the three files hold what the diff should hold.** I read the whole diff of every changed source file. `git diff --check` is clean, no changed source file holds a byte outside ASCII, the summary of the diff shows only new files with mode 100644 and no mode change, and `logs.rs` changes visibility only (KL7), with one line that the formatter broke. No stray edit.

## The code against the specification

Read statement by statement: CC1 to CC6 (`create`, lines 69 to 97, and the ownership check before it), CR1 to CR3 (`result`), CL1 to CL4 (`log`, with the reader of 112 as it is), CD1 to CD6 (`remove`, `take_away`), CS1 to CS6 (`sweep`), CO1 and CO2, CT1 to CT3, CK1 to CK5, CN1 to CN3, KL1 to KL7 and RS1 to RS6. `CommandError` has exactly the ten variants and the texts of section 5 and is not `#[non_exhaustive]`; no existing enum, signature or export changed. I found no behaviour that the specification does not ask for. Outside tests there is no `unwrap`, `expect`, panic macro, print macro or `unsafe`; errors are typed, with the failing value in the fields and the cause as `#[source]`. The unit tests work in their own temporary folders with the check of RT3 before a store is built, use no network, no clock and no sleep, and remove nothing themselves.

## Seeded faults

In a scratch copy of the branch (`git archive` of `da8fa6e` under `target/cr1-117/ws`), never in the worktree's own files. Each fault is one changed decision in `file/commands.rs` (40) or `file/layout.rs` (1), switched on by a variable of the environment, one per run. With no fault the copy passes all 151 unit tests and the 64 acceptance tests that I ran there. Per fault: the unit tests of `pero-state` on macOS and on Linux (ext4), and `state_commands` on macOS without the cases 44 and 45 (rule X7 of 120: no test that starts the binary on a tree that holds a fault).

| Part | Seeded | Caught | Survivors |
| --- | --- | --- | --- |
| `create_command` | 7 | 7 | 0 |
| `command_result` | 4 | 4 | 0 |
| `command_log` | 4 | 4 | 0 |
| `remove_command` and CD2 | 11 | 8 | 3 |
| `sweep_commands` | 14 | 13 | 1 |
| The parked name of the layout | 1 | 1 | 0 |
| All | 41 | 37 | 4 |

- **The four survivors**, on both systems: the rename that finds nothing at the place answers `Err(Park)` and not “done” (CD2, step 3); a tree that is gone after the call's own rename counts as removed (CD2, step 4; the answer of finding 7); a parked folder that is gone at the removal of step 1 counts as removed (CD2, step 1); a parked folder that is gone at its removal in a sweep is counted in `removed` (CS1, step 4). Finding 2.
- **The neighbours of the two acceptance survivors, six faults, all caught.** A creation that skips the ownership check, and one that makes the folder again for an owned id whose place was removed by hand: caught by case 48 of the unit tests and by nothing else. A sweep that keeps the parked folder of an owned id and counts it in `in_use`, one that keeps it as foreign, one that removes it and still counts it in `in_use`, and one that ends the ownership of an id whose place is gone: caught by `a_sweep_removes_the_parked_folder_of_an_id_that_its_value_owns` and by nothing else.
- **Caught on one side only.** Of the 37, 15 are caught by both suites, 18 by unit tests alone and 4 by acceptance tests alone. By unit tests alone, beside the six above: three on the order of the ownership check and the looks of a creation, a result file that is gone at the read, the two that move the file operations of the log back onto the value's `Io`, five on the order and the counters of a sweep, and a listing that takes only names in UTF-8, which survives on macOS, where case 43 (f) cannot run, and is caught on Linux by `case_43_f_a_folder_whose_name_is_not_utf_8_is_foreign_and_stays`. By acceptance tests alone: an entry at the name of the result that is neither a file nor a folder read as no result, the two limits of the log swapped, an entry at a parked name that is no folder removed by a removal, and such an entry taken as a parked folder by a sweep.
- Every fault on the removal safety was caught: a removal without the rename, without the look at the parked name first, without the look at the place, without the look at `commands`, a parked name beside `commands`, a sweep that goes on in the wrong order or stops at a failure.

## What I ran

**macOS (APFS, this Mac), the worktree as it stands:** `ops_wire_prune case_67` alone, then `scripts/check.sh` (green, 3 856 tests). Lines `did not run`: case 43 (f) of this task, as the test plan says for macOS, and two existing ones of `pero-config`.

**macOS, the scratch copy:** unchanged, `case_67` passed; with the fault switches and no fault, 151 unit tests and 64 of `state_commands` passed; then the 41 faults as above.

**Linux** (one container `pero-linux-cr1-117-1`, `ubuntu:26.04`, kernel 7.0.12-linuxkit, `rustc` 1.101.0, tests as the user 1001, exit 0):

- The branch as it stands, built into `/tgt/acc`: the 151 unit tests of `pero-state` and the 66 tests of `state_commands` passed on each of ext4, tmpfs and overlayfs, once each. Case 43 (f) gave its verdict in all three unit runs, the cases 44 and 45 passed with a real wrapper in all three acceptance runs, no line `did not run`, no wrapper left, nothing left in the places of the tests.
- The scratch copy with the fault switches, built into `/tgt/cr1`, unit tests of `pero-state` only, on ext4: no fault 151 passed; the 41 faults gave the same picture as on macOS, plus the catch of case 43 (f).

`pgrep -fl "pero wrapper"` found nothing at the start, after the check, after the seeded runs and at the end. `~/.pero` did not exist at the start and does not exist at the end.

## What I did not run

- The cases 44 and 45 on the tree with the fault switches, on either system (rule X7 of 120), and the acceptance target on that tree on Linux.
- `scripts/check.sh` on Linux: only the unit tests of `pero-state` and `state_commands` ran there. The check on Linux runs in GitHub Actions when the task is published.
- No test as root, and no `pero` binary by hand.
- Case 43 (f) did not run on macOS, which is its design: APFS refuses the name. It ran on Linux.

## Notes for other tasks

**116-state-links.**

- CS1 fixes one look at `COMMANDS` for the whole sweep, and case 43 fixes its 15 operations. So for `COMMANDS` the window of CK6 is as long as the sweep, not the few operations of one removal: a `COMMANDS` that is replaced by a link in the middle of a sweep leads every later look, rename and removal of that sweep where the link leads, for the ids that the listing gave. It is inside the stated limit and no finding here; the walk of 028 should hold `COMMANDS` for the whole sweep.
- A place of an owned id that is replaced by a link stays owned for the life of the value (`remove_command` answers `NotAFolder` and the id stays in the set), and at every later start the link is foreign and stays. That is CK2 and by design; 116 may want to say who clears it.
- The four cases of finding 2 belong in the test plan of 116, and the two wrappers of finding 1 can go there.

**222 and 223.** Finding 4: do not log the message of the cause of `CommandError::Document`. Ruling 2: after `RemoveFolder` the second `remove_command` may answer `Ok(false)`; a caller must not read `false` there as “nothing was ever there”. The notes of design review 1 for 222, 223 and 300 stand unchanged (the bound on the retry after `IdTaken`, the text of a `CommandError` that stays out of an answer of the API, the cost of the sweep at start).

**115 or 116.** The result file is still read whole and in place, with no bound on its size (design review 1, finding 8); the code is what CR1 asks.

## Leftovers

Nothing of mine is in the source tree. What I could not remove without `rm`, all git-ignored:

- `target/cr1-117/` in the worktree, 46 MB after `cargo clean` of the scratch copy: `out/` (the outputs of the runs), `src.tar`, `ws/` (the scratch copy with the fault switches, without build output), `lin.sh` and `lin/run.log`.
- In the Docker volume `pero-linux-target-117`: the folder `/tgt/cr1` (444 MB, the build of the scratch copy and its logs) and the files `/tgt/acc/logs/cr1-*`.
- In the Docker volume `pero-linux-ext4`: the empty folder `/e/cr1-117/`.

The container ran with `--rm` and is gone. No image and no volume was created or removed.
