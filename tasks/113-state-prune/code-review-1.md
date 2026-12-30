Verdict: changes requested

# Code review 1 of 113-state-prune

Reviewed: the local diff `git diff origin/main...HEAD` of the branch `task/113-state-prune` at bf244cd (merge base 5fd30e1), against `spec.md` of design iteration 2, `test-cases.md`, both design reviews and `notes.md`. Everything ran on macOS (Apple silicon, APFS), toolchain 1.101.0. Nothing ran on Linux.

One finding blocks, and it is a matter of documentation: F1, P2. No P0 and no P1 was found. The code removes what the specification says and nothing else that I could find; section 1 says so plainly and shows how I looked. Seven findings of level P3 follow for the backlog; three of them are test gaps with an exact way to close each, so a developer who opens the crate for F1 can close them in the same round.

What I read in full: all product code of the diff (`prune.rs`, `prune_store.rs`, the changes of `io.rs`, `layout.rs`, `error.rs`, `lib.rs`, `file.rs`, `blocking.rs`, `history.rs`), all 2 224 lines of `prune/tests.rs`, and of the frozen acceptance target `support.rs` and the guard of case 36. Of the other acceptance files I read how every data root and every link is made (section 5, case 76) and not every test body: they are frozen, and their freeze was checked.

## Findings

### Blocking

**F1. P2. The documentation of `PruneStore` states the bound of the owner rule as a fact and does not name its two premises.**
`crates/pero-state/src/prune_store.rs:168-182`. References: specification section 4, last sentence ("The documentation of `PruneStore` … says for whom the store removes (PG7) and names the limit of PK5"); PK5, third case; D21; A16; design review 2, finding N1 and the section "For the developer and the code reviewer", second reading: "The documentation of `PruneStore` names, beside the owner rule and the limit of PK5, the two premises of N1: the owner of the data root is the user the daemon runs as, and the folders of the layout keep the modes the daemon gave them", which "the code reviewer checks".

The text says: "The rule on the owner bounds what is left: whoever can make such a swap has the rights of the owner of the data root already, and the cleanup removes nothing that this user could not remove with a call of its own." That holds only under the two premises. Where another user made the top folder of the data root (a mount point, a folder made with `sudo`), the three methods refuse the daemon's user and pass for that other user, root in the usual case, and a process with the daemon's rights can then lead a removal that runs with root's rights (design review 2, N1). This is the public contract of the only interface that removes, it is what 230 and an operator read to decide who runs the cleanup, and the approved design asked for exactly this sentence. `notes.md`, "Development 1", does not mention the instruction.

Closes it: in the section "Links, and the one limit" of that documentation, the bound is worded as resting on two premises that the store does not check, and both are named: the owner of the data root is the user the daemon runs as; the folders of the layout keep the modes the daemon gave them, so nobody else can write below the data root. One sentence says what follows where one of them fails: the bound does not hold, and with a top folder that another user made the methods refuse the daemon's user and pass for that other user. Documentation only: no behaviour, no test and no count of operations changes.

### Not blocking, for the backlog

**F2. P3. Tests: the count of refusals of a sweep is held at two of its six places, and "the first" by no test.**
`crates/pero-state/src/file/prune.rs:463-468` (`went_past`), `:541`, `:545`, `:569`, `:573`. Reference: PW5. The unit cases 64 (a), (b), (d) and 90 go through the two places in `sweep_workflow` (`:512`, `:516`). Three seeded faults pass both test sets: the last refusal kept in place of the first (g1), the refusals of the `ACTIVE` half not counted (g4), a refused listing of `RUNS` or of a space folder not counted (g5).
Closes it, on the start state of case 64 (20 operations: 1 the owner, 2 and 3 the looks, 4 the listing of `RUNS`, 5 of the space folder, 6 and 12 of the two workflow folders, 7 and 13 the weights, 8 to 10 and 14 to 16 the looks, 11 and 17 the tree removals, 18 the listing of `ACTIVE`, 19 the look at the temporary marker file, 20 its removal): operation 4 fails, then 5: `parked` 0, `temporary` 1, `failed` 1, `first_failure` `Storage(ListFolder)` with that folder; operation 18, 19, 20 fails: `parked` 2, `temporary` 0, `failed` 1, with `ListFolder { ACTIVE }`, `Inspect` and `Remove` of the file, which is still there; and every operation from 11 on fails: `failed` 3 and `first_failure` is `RemoveFolder` of the first parked folder, not the last refusal.

**F3. P3. Tests: the look that stands before the removal of a file decides in no test.**
`crates/pero-state/src/file/prune.rs:406-411` (`remove_regular_file`). References: PL3 ("an entry that the look does not show as a regular file is left"), PW3, PK1, S4. A link or a folder under a log name or a temporary marker name (cases 43, 48) is already left out by the kind that the listing gives (`:447`, `:554`), so the look is a second line that nothing exercises: with the look made to decide nothing (g3), both test sets pass. In that fault the product unlinks a link that took the place of a listed file; what the link leads to is not touched.
Closes it: two unit tests with an action directly before the look, after the listing has the name: for a log (the operation after the listing of the step folder) and for a temporary marker file (operation 19 of the start of case 64). The action moves the file aside and puts a link to a file of `OUT`, or a folder, at its name. Expected: the entry is as the action left it, it is not counted in `freed` or `temporary`, there is no failure, `OUT` is unchanged.

**F4. P3. Tests: a name with a dot directly in `RUNS` and in a space folder is in no test of `old_runs`.**
`crates/pero-state/src/file/prune.rs:138-140`, `:150-152`. Reference: PO2 ("such an entry is passed over in every folder, is not counted"). Case 14 has its dot names in the workflow folder alone. With either check removed (g2, g2b) both test sets pass; the entry would be counted as foreign.
Closes it: a folder `.hidden` and a file `.x` in `RUNS` and in `RUNS/team`, in a unit test or beside the dot names of an existing one, with a clean answer expected.

**F5. P3. Code: the weighing looks at the run folder and at a parked folder, and the kind that this look shows is not used.**
`crates/pero-state/src/file/prune.rs:377-397` (`remove_run`), `:480-488` (`remove_parked`); `crates/pero-state/src/file/io.rs:532-555` (`weigh` answers for any kind). References: S3 ("by `sweep_leftovers` after a look showed a real folder"), PK4, PW4, PR4, PK5 third case. While the tree lies still the listing or the examination has shown a folder and the look agrees, so S3 holds. When the entry was swapped after that (the last part of the path, which PK5 covers): a link is renamed and unlinked as a link, inside the data root, and nothing it leads to is touched; a regular file that took the place of a run folder is renamed to the parked name, `remove_dir_all` refuses it, the call ends with `RemoveFolder`, and the file then lies under a hidden name that no sweep removes (the sweep takes folders only) and no listing shows. Nothing outside the data root is reached this way.
Would resolve: `weigh` also says whether its look showed a folder; `remove_parked` passes over what is no folder, and `remove_run` answers without a rename. The second needs one sentence in PR4 (what the answer is when the look of the weighing shows no folder; `Kept(Blocked { DIR(r), NotAFolder })` is the simplest), so it is a note for the designer too. No count of operations moves.

**F6. P3. Tests: three statements are held by reading alone, and a seeded fault in each passes.**
- Section 7, "Sums saturate" (case 84): `crates/pero-state/src/prune_store.rs:104-108`. With `wrapping_add` for `entries` (g9) everything passes. Closes it: a unit test of `TreeSize::add` at `u64::MAX`, three lines.
- PZ3 and the weighing, "an entry that is gone in the middle of the walk is passed over" (case 81): `crates/pero-state/src/file/io.rs:157`. With that arm removed (g7) everything passes. The specification says why (the action of L4 cannot stand inside a walk); it stays by reading, and I read it: `:117`, `:157`, `:543`.
- Section 7, `on_disk` of folders and links: with the blocks of regular files alone (g6) everything passes on APFS. See section 6, the eleventh gap: the first Linux run is the verdict.
Also by reading alone, as the test cases say: PT3 and PT4 (case 80), and PG7 "following links at it" (N6 of design review 2; the unit case 65, `tests.rs:1636`, asks the owner through a link, but the link and the folder have the same owner there, so it does not tell the two looks apart).

**F7. P3. Record: two sentences of the specification no longer describe the code, and one of `notes.md` is wrong.**
References: section 3, item 3, and section 4 ("113 adds five", "one private function of the same module"); case 95. `crates/pero-state/src/file/io.rs:328` is a sixth function, `remove_file_found`, and `:598` `Io::user` is `pub(crate)`. Both are judged in section 3 below and accepted as built; the sentences are for the designer when the specification is next touched. `notes.md`, "Departures", point 1, says that `remove_file` has nine callers; it has eight (three in `src/file.rs`, five in `src/file/workflows.rs`).

**F8. P3. Small.**
- `crates/pero-state/src/file/prune/tests.rs:1873-1874`: the comment of `a_damaged_run_with_a_marker_is_marked_and_kept` says "a run state of a newer format included"; the test stages two damaged run states and none of a newer format.
- `tests.rs:2034`, `a_temporary_marker_file_goes_exactly_when_its_run_id_is_old`, repeats the frozen case 47 almost word for word.
- PK5, third case, "When the entry is the last part of the path of the operation, nothing outside is touched": exact for the rename and the three removals. The read of `run.json` (`io.rs:371`) and every listing (`io.rs:428`, `:115`) follow a link that takes the place of their last part after the look; they then read or list outside and remove nothing there. That is N2 of design review 2 seen from the code; a note for the designer.
- On a file system that does not tell upper case from lower case (APFS as shipped), a folder made by hand whose name differs from a run id in case alone is foreign to `old_runs` and would still be found by `remove_run` with that run id. 230 takes its addresses from `old_runs`, so nothing reaches it; a note.

## 1. Removal safety

**Plainly:** I found no input, no state of the disk that lies still, and no timing other than the one limit that PK5 names, that lets this code rename or remove anything outside the data root of its store. I found no way at all to remove a run that the specification protects: one with a marker, one that is not finished, a leftover or a damaged run younger than the grace period, a blocked one, or anything for a user that does not own the data root. The limit of PK5 is real in the code exactly as the specification says it, and no wider: a process that can write below the data root and swaps a folder above the last part of a path, between the last look and the operation, leads that one operation into the folder its link leads to.

### The three calls and every path that reaches them

The product code of the crate has one `fs::rename` (`io.rs:503`), one `fs::remove_dir_all` (`io.rs:522`) and one `fs::remove_file` (`io.rs:337`); case 74 confirms it. Their callers:

| Call | Caller | Path | Built from |
| --- | --- | --- | --- |
| `Io::rename` | `prune.rs:392`, `remove_run`, the only caller | from `layout.run_dir(run)`, to `layout.parked_dir(run)` | the root of the store, `runs`, and the three names of the `RunRef` argument; the parked name is `.` + run id + `.removed` (`layout.rs:95`, `:272`) |
| `Io::remove_tree` | `prune.rs:397`, `remove_run` | `layout.parked_dir(run)`, the same text the rename just used | as above |
| `Io::remove_tree` | `prune.rs:488`, `remove_parked`, called from `sweep_workflow` alone | `listed_entry(workflow_dir, name)` | `workflow_dir` from the root and two names that `SpaceName` and `WorkflowName` took from listings; `name` from the listing of that folder, only when `run_of_parked_name` takes it (`prune.rs:502`) |
| `Io::remove_file_found` | `prune.rs:408`, `remove_regular_file`, from `:454` | `listed_entry(step_dir, name)` | `step_dir` from the address and a `StepKey` that took a listed name; `name` listed, a log name or a temporary log name (`:448`) |
| `Io::remove_file_found` | the same, from `:563` | `listed_entry(active, name)` | `name` listed in `active`, only when `run_of_temporary_marker_name` takes it and its run id is old (`:557-560`) |
| `Io::remove_file_found` | `Io::remove_file` (`io.rs:323`) | the eight callers that main has: markers, and files below `workflows` | unchanged by this task |

No path comes from the content of a file: of `run.json` the code uses the status, the two times and the three names, and the names only in a comparison (`prune.rs:265-267`). No path is made absolute, joined with `..` or normalised: every name in a path is the text of `SpaceName`, `WorkflowName`, `RunId` or `StepKey`, whose patterns hold no slash and no dot at the start (`pero-contracts`, `ids.rs`, `state/step_key.rs`; parsing and writing a `StepKey` gives the same text), or a fixed name, or a listed name that one of the functions of `layout.rs:272-316` took. A listed name that is not UTF-8 reaches these functions with U+FFFD in it, which none of them takes, so nothing is ever removed under a rewritten name. The store takes its data root as it is given (110): which folder that is, is the matter of the configuration and not of this task.

### A link at each part of a path, while the tree lies still

Every look is `fs::symlink_metadata` (`io.rs:354`, `:541`, `:571`, and `:155` inside a walk) and every kind of a listing is that of the entry itself (`io.rs:435`); neither follows a link.

| A link stands at | What the code does | Held by |
| --- | --- | --- |
| `RUNS` | `old_runs`, the sweep and the size end with `NotAFolder`; a standing is `Blocked`, so nothing is removed | A 15, A 22 (a), A 32 (a), A 53; unit `a_sweep_goes_through_no_link_at_runs` |
| a space folder | foreign for `old_runs`; `Blocked`; passed over by the sweep; one entry for the size | A 14, A 22 (b), A 32 (b); unit `a_sweep_goes_through_no_link_in_the_place_of_a_space_folder` |
| a workflow folder | the same | A 14, A 22 (c), A 32 (c), A 49; the same unit test |
| a run folder | foreign; `Blocked` | A 14, A 22 (d), A 32 (d) |
| the parked name | passed over by `old_runs`; the rename onto it is refused by the system (`Park`); the sweep leaves it | A 49 and the seeded fault p4 for the sweep; the rename onto a link by reading and by the measurement of design review 1 (A 35 has a file and two folders there) |
| `ACTIVE` | `Blocked` for the three methods of one run; `NotAFolder` for the sweep | A 23 (b); the sweep by reading (`prune.rs:593`, the same look as for the regular file of A 50 (d)) |
| the marker | `Marked`: anything there is a marker, and it is never read | A 19 |
| `run.json` | `Blocked { NotAFile }`; not read | A 24 |
| `STEPS(r)` | `Kept(Blocked)` | A 44 (a) |
| a step folder | passed over with what it leads to | A 45 |
| a log name, a temporary log name | left | A 43 |
| a temporary marker name | left | A 48 |
| inside a run folder or a parked folder | weighed as one entry and not opened; removed as a link | A 33, A 51, unit 65 |
| the data root itself | allowed (110, F2); the owner is asked with `fs::metadata`, which follows it (`io.rs:590`) | by reading |

### A part that is swapped between the look and the act

This is the probe of design review 1. What the code does about it:

- **The rename.** `look_above` (`prune.rs:333-351`) looks at `RUNS`, the space folder and the workflow folder, and the next file operation is the rename (`:380-392`; between them only the text of the parked path is built). The weighing, the long part, comes before the looks. Unit case 89 swaps each of the three folders for a link into the second `TempDir` during the weighing and finds the run whole, nothing parked and the second folder untouched; with the looks made to pass a link (seeded fault p3) case 89 fails.
- **The tree removal of `remove_run`** follows the rename directly (`:392-397`).
- **The tree removal of the sweep.** The same three looks, then the removal (`:483-488`). Unit case 90, the same fault.
- **A file.** One look at the file, then the removal (`:407-408`). There are no repeated looks at the folders above it; the specification asks for none (design review 2, point (v), and N3).

What is left is the limit of PK5. A swap of the last part of a path does no harm outside: `rename` moves a link as a link, `unlink` removes a link and not what it leads to, and `remove_dir_all` unlinks a link at its path. A swap of a folder above the last part, after the last look, is followed by the system: the rename and the tree removal then act on a folder with the name of the run id or the parked name inside the folder the link leads to, and a file removal on a file with a log name or a temporary marker name there. The window is a few system calls for a run and a parked folder. For a file it is longer: it opens at the look or the listing that last showed the folder above it, which for a temporary marker file is the look at `active` at the start of the sweep (N3 of design review 2). Whoever can do this can write in the folder above the swapped one, inside the data root. No test can show that window safe; the owner rule is what bounds it (section 2), under the premises that F1 asks the documentation to name.

### What `remove_dir_all` does, by its source

Read in the pinned toolchain: `library/std/src/sys/fs/unix.rs`, lines 2505 to 2668 of 1.101.0. Linux and macOS take the same code (`remove_dir_all_modern`).

- It looks at its path with `lstat`. A link there is removed with `unlink`: the link goes, what it leads to stays.
- Otherwise it opens the path with `openat` and `O_NOFOLLOW | O_DIRECTORY`. A regular file at the top is refused and not removed.
- Below the top everything is done relative to the open folder: a child that is a folder is opened with `openat(fd, name, O_NOFOLLOW | O_DIRECTORY)`, anything else is removed with `unlinkat(fd, name, 0)`. A link inside the tree is unlinked and never entered, also when it is swapped in while the removal runs. A child that is gone when its turn comes is passed over.
- At the end the folder is removed with `unlinkat(…, AT_REMOVEDIR)`, and a folder that is gone by then is no error.
- "Not found" comes back only from the `lstat` or the first `openat`, that is, before anything was removed. So `Io::remove_tree` (`io.rs:522-526`) answers `false` only when this call removed nothing, as PR6 and PW5 need.
- The top path is resolved by the system at each of these calls, through links in the folders above its last part. That is the limit of PK5 and nothing more.

The documentation of `std::fs::remove_dir_all` says the same: it does not follow symbolic links and removes the link itself, and on these platforms it protects against races on links below its path.

### The runs that must not go

`remove_run` removes nothing before `examine` has answered `Finished`, or `Leftover` or `Damaged` with a run id that is old at `now` (`prune.rs:361-373`). `Absent`, `Marked`, `Unfinished` and `Blocked` end the call there. `examine` looks at the marker before the read and once more after it for all four standings that come from the run state (`:235`, `:298`); the second look is made also when nothing was at `active` before. `remove_run_logs` goes on for `Finished` alone (`:418`). The sweep never looks into a run folder: it takes parked names in workflow folders and temporary marker names in `active`, and a marker name is not a temporary marker name (unit 66, A 48). Held by A 27 to A 32 and A 86, the unit cases 59, 60, 87 and 88, and by the seeded faults s1 (grace) and p2 (second look), which the tests catch.

## 2. The owner rule (D21, PG7)

- `check_owner` (`prune.rs:306-319`) is the first statement of `remove_run` (`:361`), `remove_run_logs` (`:416`) and `sweep_leftovers` (`:590`), inside the piece of work that runs on the blocking thread. Nothing below the data root is looked at before it. `old_runs`, `run_standing` and `runs_size` do not call it.
- The owner is that of the folder (`fs::metadata`, `io.rs:590`). The user is `pero_platform::current_uid()`, the effective user (`io.rs:603`). The user id that a test can tell an `Io` is a field and a function under `cfg(test)` (`io.rs:216-218`, `:243`, `:599`); a build without `cfg(test)` has neither. Root gets no special case: it passes exactly when it owns the folder.
- With no data root there is nothing to compare and the call goes on to the answers of PG6 (`:307-309`).
- **What holds it, since nothing here can run as another user:** unit case 91. (a) and (b) tell the `Io` another user id, the owner plus one and 0, and assert `NotOwner` with the root, the owner and the user for each of the three methods, after exactly one file operation, with the data root unchanged, and that the three reading methods answer as before. (c) asserts that the answer without the told id is `pero_platform::current_uid()` and that the owner removes. With the comparison made to refuse nobody (seeded fault p1), (a) and (b) fail. A real second user is for 230 and the end-to-end tests.

## 3. The rules of `CLAUDE.md`, and the four departures of form

The rules hold: all state access of the cleanup is the trait `PruneStore`; the errors are the enum of section 5.3 with the path and the cause as `#[source]`, texts in lower case without a full stop (`error.rs`, compared line by line); the only time is the `now` argument and `RunId::start` (`prune.rs:63-68`), and no file date is read; the five long methods hand one piece of work to `blocking::off_thread`, which uses `spawn_blocking` of the current runtime and needs no multi-thread runtime, and `run_standing` works in place; no `unwrap`, `expect` or `panic` outside tests (clippy is clean with `-D warnings`); no `unsafe`, no `cfg(target_os)`, no printing, no new dependency; Tokio is named in `blocking.rs` and in the three `Worker` fields alone. Only files of section 11 changed.

The departures, as `notes.md` lists them:

1. **A sixth function, `remove_file_found`, beside `remove_file`.** Accepted. PL5 and PW5 need to know whether a file was there at its removal, and the old function could not say; changing its answer would have meant editing `src/file/workflows.rs`, which returns it as it is (lines 535, 645, 666) and is not in section 11. There is still one `fs::remove_file` in the crate, one place for the failure switch and one count; `remove_file` is now one line that drops the answer, and its eight callers are untouched. Two functions that remove a file is a cost in reading, not in behaviour. The module comment of `io.rs` ("five operations of its own") is still true. See F7.
2. **`weigh` answers the entry and what is below it separately.** Accepted, and better than the test cases expected: the size is one look and one walk from `RUNS` (`prune.rs:611-621`), so an entry of `RUNS` whose name is not UTF-8 is counted, which a listing through `each_entry` would have rewritten, and `RUNS` itself is left out by taking the second part. The walk takes the kind of every entry from its own look and lists a folder directly after it (`io.rs:155-170`), as design review 2 asked (N2).
3. **A refusal inside a walk names the path that failed.** Accepted: PL6 and PZ3 ask for `PruneError::Storage` and leave the path open, and the path that failed is the useful one. A failure of the switch is `Inspect` with the path of the call, as section 4 says.
4. **`Io::user` is `pub(crate)`.** Accepted: `check_owner` lives in `prune.rs` and compares it; `pero_platform::current_uid` is still named in `io.rs` alone (case 94).

The other two readings that design review 2 gave the code reviewer: the walk of `weigh` (held, point 2 above); the premises in the documentation (not held: F1).

## 4. The size

The crate diff is 3 491 added lines against an estimate of 1 200 to 1 400: about 1 270 of product code, a good part of it documentation, and 2 224 of unit tests. It can be reviewed in one session, and it was: the product code is small and reads top to bottom. The estimate was low because it did not count the 20 cases of kind U, which need a failure switch, operation numbers and pictures of two folders each. No finding with a level.

Do the tests repeat each other? Little. The first 545 lines of `tests.rs` are helpers that mirror `support.rs` of the acceptance target, which a unit test cannot import. Of the 43 tests, one is a near copy of a frozen case (F8). Two overlap an acceptance case for a reason: the whole sweep of case 64 is the base for its operation numbers, and the size test asserts two operations and a dot name directly in `RUNS`.

## 5. The cases of kind C and R

| Case | Result |
| --- | --- |
| 69 | `scripts/check.sh`: green, exit 0, 2 718 tests passed, none failed, none ignored |
| 70 | `state_prune`: 73 passed. Every case from 1 to 55, 85 and 86 has its test (by the names: 57 cases, 73 tests) |
| 71 | In the same run: `state_runs` 76, `state_workflows` 95, `state_history` 62, `state_logs` 67, all passed |
| 72 | No difference, against the merge base and against the tip of main |
| 73 | `Cargo.lock` and `crates/pero-state/Cargo.toml`: no difference. Against the merge base the crate diff names only files of section 11. Run as written against today's main, the second command also names `crates/pero-contracts/src/api/requests.rs`, because main moved after the branch last took it; that is not a change of this branch, and the publish step merges main first |
| 74 | Three matches outside `tests.rs`, all in `src/file/io.rs`: lines 337, 503 and 522 |
| 75 | No match |
| 94 | `current_uid` and `MetadataExt` outside `tests.rs` only in `src/file/io.rs` |
| 76 | Held. Each test set has one `FileStore::new`, in `Tmp::store`, behind the check of T3 (`tests.rs:123-131`, `support.rs` about line 193 to 210). No path comes from an argument, an environment variable or the working directory. Every link of both sets leads into the data root or into `OUT`, a second `TempDir` of the same test. No test removes anything itself; the only mode change is the guard of case 36 |
| 77 | Held: the table of section 1. Nothing is written and no folder is created |
| 78 | Held. `run.json` is read after a look showed a regular file (`prune.rs:250`); every listing follows a look (`:117`, `:423`, `top_folder`) or a listing that showed a folder (`:142`, `:154`, `:437`, `:525`, `:533`); no method of the other four store traits is called |
| 79 | Held by reading; unit case 92 is its test and has not run anywhere yet (section 8) |
| 80 | Held: one `spawn_blocking` for a call with the examination inside it; a task that does not finish gives `Worker`; a dropped future leaves the task to end |
| 81 | Held by reading: `io.rs:117`, `:157`, `:430`, `:437`, `:543`. See F6 |
| 82 | Held: `lib.rs` and the head of `blocking.rs` read as section 3 says |
| 83 | Held: `history.rs` changed in the visibility of `Foreign`, its field and `add` alone |
| 84 | Held: every sum is `saturating_add` or `saturating_mul`; the grace is `checked_add`. See F6 |
| 95 | Held but for its last sentence: the owner, the user and the three looks stand as it says; `Io::user` is `pub(crate)` and not private (accepted); the documentation says for whom the store removes and names the limit, without the two premises (F1) |

The freeze: `git diff --exit-code 38dd93b HEAD -- tests/acceptance/` gives no difference, and the branch adds only the ten files of `tests/acceptance/tests/state_prune/`.

## 6. The eleven gaps of the acceptance tests

| Gap | Ruling |
| --- | --- |
| The order as run id, workflow, space | Held: `the_oldest_first_order_compares_the_space_before_the_workflow` has two addresses that tell the orders apart, in the comparison, in a page, at a page boundary and as a cursor |
| `started_at` from the run id | Held: `the_times_of_a_finished_run_are_taken_from_the_run_state`, with a start 12 345 s after that of the id |
| `Damaged` although there is a marker | Held: `a_damaged_run_with_a_marker_is_marked_and_kept` for a marker that lies still, and case 87 (c) for one written during the call |
| No second look at the marker | Held for all four standings and with nothing at `ACTIVE`: cases 59, 87, 88. Seeded fault p2: caught by 87 and 88 |
| The sweep through a link at `RUNS` | Held: `a_sweep_goes_through_no_link_at_runs` |
| The sweep through a link at a space folder | Held: `a_sweep_goes_through_no_link_in_the_place_of_a_space_folder`, also for a workflow folder and for a link and a file under a parked name. Seeded fault p4: caught |
| A temporary file inside a run folder swept | Held: `a_sweep_leaves_the_temporary_files_inside_a_run_folder` |
| The work in place on a runtime | Held, and by the statement: on a runtime the switch of the store value fails every operation, the five methods succeed and the store value counts no call, and `run_standing` meets the switch |
| The size passing over dot names on a runtime | Held: the same test, and `the_size_counts_names_with_a_dot_and_not_runs_itself` outside a runtime |
| No owner check | Held: case 91, section 2 |
| `on_disk` counting the blocks of files alone | **Not shown here, and accepted so.** On APFS a folder and a link report no blocks; the seeded fault g6 passes both test sets. By reading the code is right: `weight_of` (`io.rs:100-106`) takes `blocks()` of every entry. The verdict is the first Linux run: unit case 65 compares all three fields of the weight with a sum over every entry (`tests.rs:1595`), and the frozen case 85 does on a synced file; both tell the fault apart where folders report blocks, as on ext4. No finding |

## 7. Seeded faults

Before the first fault I confirmed by reading what case 76 says. Fifteen faults, one at a time, each in `src/file/prune.rs`, `src/prune_store.rs` or the new part of `src/file/io.rs`; on a tree with a fault only the unit tests of `pero-state` and the target `state_prune` ran; after each the file was restored with `git checkout` and `git status --porcelain` was empty. No fault made a path absolute, empty or a parent, and none dropped a check together with a path that leaves the root. The one fault that follows a link (p3) follows it only where the unit cases 89 and 90 put one, into the second `TempDir` of the same test.

| Fault | Result |
| --- | --- |
| s1: a leftover and a damaged run go whatever their age | Caught: A 29, A 30 |
| p1: the owner is compared with nothing | Caught: unit 91 (a), (b) |
| p2: the second look at the marker does not keep a finished run | Caught: unit 87, 88 |
| p3: the repeated looks pass a link above the run | Caught: unit 89, 90 |
| p4: a link with a parked name is handed to the removal | Caught: A 49 and the unit test of the space folder |
| g10: the logs of `on_failure.0` are not removed | Caught: A 40 |
| g1: the last refusal of a sweep is kept, not the first | Passes: F2 |
| g4: refusals in the `ACTIVE` half are not counted | Passes: F2 |
| g5: a refused listing of `RUNS` or of a space folder is not counted | Passes: F2 |
| g3: the look before the removal of a file decides nothing | Passes: F3 |
| g2, g2b: a dot name in `RUNS`, in a space folder, counted as foreign | Pass: F4 |
| g9: `entries` wraps | Passes: F6 |
| g7: an entry gone in the middle of a walk ends it | Passes: F6 |
| g6: `on_disk` of regular files alone | Passes on APFS: section 6 |

Every fault in a rule that protects a run or the world outside the data root was caught. What passes is in the counting and reporting of a sweep, in a second line behind a check that is tested, and in statements the test cases leave to reading.

## 8. Statement by statement

A n is case n of `test-cases.md` in the frozen target `state_prune`; U n is unit case n in `prune/tests.rs`, and "unit" with a name a unit test without a case number; R is by reading, in this review or in the case named; a fault is one of section 7. "Open" names the finding that says how to close it.

### `old_runs`

| Statement | Held by | Open |
| --- | --- | --- |
| PO1 `RUNS` first; nothing; not a folder | A 3, A 15 | |
| PO2 the candidates; foreign entries at each level; dot names passed over | A 12, A 14 for the three levels and for dot names in the workflow folder | Dot names in `RUNS` and in a space folder: F4 |
| PO3 the order, the limit, `after` | A 6 to A 10; unit `the_oldest_first_order…` | |
| PO4 `next`, a walk without gap or repeat | A 6, A 8, A 10, A 11, A 16 | |
| PO5 reads no file, looks at nothing outside `RUNS` | A 12, A 13 | |
| PO6 the count and the first of the foreign entries; names that are not UTF-8 | A 14; U 92 on Linux alone | U 92 has not run yet |
| PO7 a folder gone at its listing; an entry gone when its kind is asked | U 93 (a); R 81 for the entry (`io.rs:437`) | |
| PO8 runs removed between two pages | A 16 | |
| PB1 what the pass holds | U 68; R (`prune.rs:136`, `:148`, `:162`) | |

### `run_standing`

| Statement | Held by | Open |
| --- | --- | --- |
| PS1 the four folders: nothing, not a folder | A 18, A 22; U 57 | |
| PS2 `ACTIVE`: not a folder; nothing | A 20, A 23; U 88 | |
| PS3 anything at the marker; never read | A 19; U 60 | |
| PS4 `run.json`: nothing; not a file | A 17, A 24 | |
| PS5 the file gone at the read | U 61 (a), (b) | |
| PS6 damaged; newer format; misplaced | A 17, A 21, A 86 | |
| PS7 finished and unfinished | A 17, A 20 | |
| PS8 the marker once more; the times as written | U 59, U 87, U 88; unit `a_damaged_run_with_a_marker…`, `the_times_of_a_finished_run…`; A 19, A 20; fault p2 | |
| PS9 a refused look or read | U 57 | |
| PS10, PB2 exactly 8 looks and 1 read, in order; 7 without `ACTIVE` | U 56 (both tests), U 57 by the paths, U 61 | |
| PT1 in place, ready at the first poll | A 2; every unit call through `ready`; unit `on_a_runtime_only_run_standing…` | |

### `remove_run`

| Statement | Held by | Open |
| --- | --- | --- |
| PG7 the owner first | U 91, U 56, U 57 (operation 1); R 95; fault p1 | "Following links": R only (F6) |
| PR1 the examination, its errors | U 56, U 57 | |
| PR2 what goes and what is kept | A 25, A 27 to A 32, A 34, A 86; U 67; fault s1 | |
| PR3 the six operations in order; the answer | A 25; U 56, U 58, U 89; R 95; fault p3 | |
| PR4 no weight; nothing at the weight; the three looks | U 58 (11 to 14), U 62 (a), U 89 | The look of the weighing showing no folder: F5 |
| PR5 nothing at the rename; a refused rename; an entry at the parked name | U 62 (b), U 58 (15), A 35 | |
| PR6 a tree that cannot be removed; nothing at the parked name | U 58 (16), A 36, U 62 (c), A 35 | |
| PR7 no link followed; every name goes; no mode changed | A 33, A 38; U 65; U 92 on Linux; R, section 1 | |
| PR8 exactly the run folder is gone | A 25, A 37, A 38 | |
| PR9 exactly 16 operations | U 56 | |
| PN2, PN3 marked, unfinished, blocked never go | A 27, A 28, A 31, A 86; U 60, U 87, U 88 | |

### `remove_run_logs`

| Statement | Held by | Open |
| --- | --- | --- |
| PG7 | U 91 | |
| PL1 only a finished run | A 23, A 27, A 31, A 42, A 86; U 87 | |
| PL2 `STEPS(r)`: nothing; not a folder | A 44 | |
| PL3 which files go, which stay | A 40, A 43, A 45; fault g10 | The look before the removal: F3 |
| PL4 what is no step folder is passed over | A 45 | |
| PL5 the sum; a file gone at its look or its removal | A 40; U 63 (c); unit `a_log_that_is_gone_at_its_removal_is_not_counted` | |
| PL6 a refusal ends the call, which can be repeated | U 63 (a), (b) | A refused look at a log and a refused listing of a step folder: R, the same `?` (`prune.rs:446-454`) |
| PL7 no order | R; no test depends on one | |
| PB3 the operations | R (`prune.rs:423-457`) | |

### `sweep_leftovers`

| Statement | Held by | Open |
| --- | --- | --- |
| PG7 | U 91 | |
| PW1 the two looks first; not a folder; a refusal | A 50; U 64 (c); unit `a_sweep_goes_through_no_link_at_runs` | |
| PW2 every parked folder; the three looks; gone above; not a folder above | A 35, A 46, A 49, A 51; U 64, U 64 (d), U 90, U 93 (b), (c); U 92 on Linux; fault p3 | |
| PW3 old temporary marker files | A 46, A 47, A 48; unit `a_temporary_marker_file_goes…` | The look before the removal: F3 |
| PW4 nothing else | A 48, A 49; unit `a_sweep_leaves_the_temporary_files…`, `…in_the_place_of_a_space_folder`; fault p4 | |
| PW5 nothing ends the call; the count; the first; what is gone is no failure | U 64 (a), (b), (d), U 90, U 93 (b), (c) | Four of the six places and "the first": F2 |
| PW6 a parked folder has no age | A 46 (a sweep at the start of time) | |
| PB4 what the sweep holds | R (`prune.rs:493-575`) | |

### `runs_size`

| Statement | Held by | Open |
| --- | --- | --- |
| PZ1 nothing; not a folder | A 3, A 53, A 54 | |
| PZ2 everything below `RUNS`, `RUNS` not | A 39, A 52, A 54; unit `the_size_counts_names_with_a_dot…`; U 92 on Linux | |
| PZ3 gone in the walk; another refusal | R 81; unit `a_failure_of_the_switch…` for the refusal | F6 |
| PZ4 the size before and after a removal | A 39, A 85 | `on_disk` of folders: Linux (section 6) |

### All six

| Statement | Held by | Open |
| --- | --- | --- |
| PG1, PG2 names, constants, no bounds | A 1, A 2, A 8 | |
| PG3, S7 no clock, process, signal | C 75, R 84; U 67 | |
| PG4, S5 nothing written, no folder made | A 3, A 4, A 34; every "unchanged" | |
| PG5 nothing kept between calls | A 5 | |
| PG6 no data root | A 3; unit `without_a_data_root_nobody_is_refused` | |
| PK1 to PK4 no link gone through | the table of section 1 | |
| PK5 the looks before the rename and each tree removal | U 89, U 90; R 95 | The window after the last look has no test and can have none |
| PN1 to PN7 what is never removed | A 19, A 27, A 28, A 31 to A 33, A 37, A 46, A 48, A 86; R 77; C 74 | |
| PT2 one blocking task for a call | unit `on_a_runtime_only_run_standing…`; R 80 | |
| PT3, PT4 a task that does not finish; a dropped future | R 80 | No test, as in 114 |
| PT5 the same answers on a runtime | A 55 | |
| PX1, PX2 nothing else changed | C 71, C 72, C 73; R 83 | |
| S1 to S4 which paths are renamed and removed | R 77 and section 1; C 74; A 43, A 48, A 49 | |
| S6 nothing outside, with the limit of PK5 | A 32 and every picture of `OUT`; U 89, U 90 | |
| S8 only the owner | U 91; fault p1 | The premises: F1 |
| Section 7, the weight | A 25, A 33, A 39, A 52, A 85; U 65 | Saturation: F6 |

## 9. The first Linux run: what is most at risk

Nothing ran on Linux. `cargo clippy` for the target `x86_64-unknown-linux-gnu` on `pero-state` and `pero-acceptance` is clean, which says that the code compiles there and no more. The required check runs as a plain user on `ubuntu-latest` without a container. In the order in which I would look at a red check:

1. **Unit case 92**, names that are not UTF-8: it has never given a verdict, here it prints that it did not run. By reading its numbers are right: 20 entries below `RUNS`, 12 in the run folder, one foreign entry written `\u{FFFD}run`, the dot name passed over, the parked folder with 2 entries swept. It fails by design where the file system refuses such a name.
2. **`on_disk` where folders report blocks**: unit case 65 (`tests.rs:1595`) and the frozen case 85. By reading they pass; they fail on a file system that reports the blocks of a synced file late, and their messages say so.
3. **The frozen case 36**, a folder without the write bit: it needs a user that is not root and expects `RemoveFolder` at the parked name. The standard library returns the refusal of `unlinkat` there.
4. **Case 35**, a rename onto an entry: an empty folder is replaced and a folder with content or a file refuses, on both systems.
5. **`remove_dir_all` answering "not found" and going through no link** (unit 62 (c), 65, 93 (c); A 33, A 51): the same code on both systems.
6. **The order of a listing** (unit 64 (b), 93): the tests accept both orders or take the first name from `std::fs::read_dir`.
7. A15 of the specification, a listing while entries are removed, is checked nowhere on Linux and is harmless when it fails.

## 10. What ran, what did not, and what is left

Ran, on the clean tree unless it says otherwise:

- `scripts/check.sh`, once: green, 2 718 passed, 0 failed, 0 ignored. In it: unit tests of `pero-state` 132, `state_prune` 73, `state_history` 62, `state_logs` 67, `state_runs` 76, `state_workflows` 95.
- The unit tests of `pero-state` five times more: 132 passed each time. `state_prune` five times more and once with `--test-threads=1`: 73 passed each time. No flaky test.
- `cargo clippy -p pero-state -p pero-acceptance --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- The commands of the cases 72 to 75 and 94, and the freeze check.
- Fifteen seeded faults, each with the two test sets of this task (section 7).

Not run:

- Anything on Linux (section 9).
- Anything as root or as another user. The owner rule is held by unit case 91 and by reading (section 2).
- Unit case 92 gave no verdict: APFS refuses its names.
- PT3 and PT4, and the window of PK5 after the last look: no test exists or can exist.
- No probe of mine called a removal function: they ran only from the unit tests and the acceptance tests, each on a data root in its own `TempDir`. No signal was sent and no process was started by hand except `cargo` and the test binaries it starts, each under an alarm.
- No trial merge of main: main is one merge ahead (29ab853), and the publish step takes it.

Left:

- The tree is clean at the end and differs from bf244cd by this file alone. Every seeded fault was restored with `git checkout`, and `git status --porcelain` was empty after each.
- The system temp directory held 342 entries before my first run and 342 after my last. In between it held up to 12 more for a while: each held `apps`, `clock`, `output`, `pero.sock` and `spaces` and no `data`, so they were the daemon tests of another session, and they are gone. No temporary folder of this task is left, and none of case 36.
- `target/cr1-113/` in the worktree, ignored by git: the logs of every run, the lists of the temp directory and `seed.py`, the script of the seeded faults. It goes with `cargo clean` or with the worktree. `rm` was not run.
