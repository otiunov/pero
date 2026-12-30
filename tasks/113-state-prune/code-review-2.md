Verdict: approved

# Code review 2 of 113-state-prune

Reviewed: `git diff 39fb29d 51ce65d` on the branch `task/113-state-prune` (5f47e6e, the documentation and the unit tests; 51ce65d, the notes), against `code-review-1.md`, the specification and design review 2. Everything ran on macOS (Apple silicon, APFS), toolchain 1.101.0. Nothing ran on Linux.

The one blocking finding of review 1, F1 (P2), is closed. No P0, P1 or P2 is open. What remains is five points of level P3, listed under "What remains".

No product code changed between the two reviews: outside `crates/pero-state/src/file/prune/tests.rs` the diff of the crate holds only lines of documentation in `crates/pero-state/src/prune_store.rs` (checked line by line). So section 1 of review 1, on what is renamed and removed, stands as written, and I did not repeat it.

## The findings of review 1

| Finding | Level | Ruling |
| --- | --- | --- |
| F1, the documentation of `PruneStore` and the two premises | P2 | **Closed.** See below |
| F2, the count of refusals of a sweep (PW5) | P3 | **Closed.** Three unit tests; the faults g1, g4 and g5 and four variants of them fail now |
| F3, the look before the removal of a file (PL3, PW3, PK1, S4) | P3 | **Closed.** Two unit tests; the fault g3 and two variants fail now |
| F4, dot names in `RUNS` and in a space folder (PO2) | P3 | **Closed.** One unit test; g2 and g2b fail now |
| F5, the kind that the look of the weighing shows is not used (S3, PR4) | P3 | **Open, P3, backlog.** Left for the reason the developer gives, and the reason is right. See "What remains", 1 |
| F6, statements held by reading alone | P3 | Saturation: **closed**, one unit test, g9 and two variants fail now. An entry gone in the middle of a walk, PG7 "following links", PT3 and PT4: **open, P3, by reading**, and `on_disk` of folders waits for Linux. See "What remains", 2 and 3 |
| F7, two sentences of the specification and one of the notes | P3 | The notes are corrected (eight callers). The sentences of the specification are recorded for the designer in `notes.md`, "For the designer, when the specification is next touched". **Open as a note for the designer, P3**; nothing is left for the developer |
| F8, small | P3 | The comment at `tests.rs:1873` is corrected; the near copy of the frozen case 47 is removed, and its statement is still held (fault t1 below). The two notes on the specification are in the developer's list for the designer. **Closed** for the code |

### F1: the new text, read against what design review 2 asked to be named

`crates/pero-state/src/prune_store.rs:168-197`. Design review 2, "For the developer and the code reviewer": "The documentation of `PruneStore` names, beside the owner rule and the limit of PK5, the two premises of N1: the owner of the data root is the user the daemon runs as, and the folders of the layout keep the modes the daemon gave them."

- Both premises are named, in the words of design review 2 (`:186-188`), and the text says that the store does not check them (`:183-184`).
- The bound is no longer stated as a fact. It is stated under both premises (`:190-192`), and the sentence after it says that it does not hold where one fails (`:192`).
- The case that N1 describes for the first premise is there and is right (`:192-196`): with a top folder that another user made, the three methods refuse the daemon's user and pass for that other user, and a process with the daemon's rights can lead a removal that runs with that other user's rights.
- It says who has to keep the premises (`:196-197`): whoever sets up the data root and whoever decides as which user the cleanup runs.
- One sentence was added that review 1 did not ask for and that is right (`:180-181`): for a file there are no repeated looks, and the time runs from the look or the listing that last showed the folder above it.

It is right and complete for what was asked. One half sentence says a little more than N1 does; it errs to the safe side and is point 5 under "What remains". The rest of the documentation is unchanged, and the owner rule itself (`:154-160`) was and is stated without a condition, which is correct: the process has exactly the rights of the owner.

## The new tests

Seven tests were added and one was removed: 49 unit tests in `prune/tests.rs`, 138 in the crate.

### The safety rules, read before anything ran

None of the new tests breaks a rule of section 6 of the specification.

- Every one builds its store with `Tmp::store()`, the one place of the file that calls `FileStore::new` (`tests.rs:123-131`), behind the check of T3, over `<own TempDir>/data`.
- No path comes from an argument, an environment variable or the working directory, and no fixed path is named (searched for in the whole file: no match).
- One new place makes a link: `replacer` (`tests.rs:2041-2049`). Its two callers (`:2072`, `:2113`) give it `out.at("file")` as the target, a file in `OUT`, the second `TempDir` of the same test, whose picture is compared afterwards. The file that the action moves aside goes to `tmp.aside(..)`, a path in the test's own temporary folder outside the data root.
- No test changes a mode, sends a signal, starts a process or removes anything itself.
- With the fault g3 seeded the product unlinks the link that the test put inside its own data root; the system removes the link and not the file in `OUT`. With the variant that takes a folder for a file the system refuses the removal. Nothing outside the two temporary folders of a test can be reached by any of the faults below.

### Do they hold the statement, or only the fault that was seeded?

They hold the statements. I judged that by reading each and by seeding variants of the faults that they were written against.

| Test | Statement | Judgement |
| --- | --- | --- |
| `a_log_that_is_no_regular_file_at_its_look_is_left` (`:2055`) | PL3, PL5, PK1, S4 | The action runs directly before operation 14, the look, after the listing of the step folder has the name as a regular file; the count 1 to 14 is right for a finished run by hand with an empty `ACTIVE`. For a link and for a folder at the name: `Removed` with a weight of zero, exactly 14 operations, so no removal follows the look; the entry is as the action left it; the file moved aside is whole; `OUT` is unchanged. That the fault g3 fails it shows that the action really falls between the listing and the look: before the listing, the kind of the listing would hide the fault |
| `a_temporary_marker_file_that_is_no_regular_file_at_its_look_is_left` (`:2101`) | PW3, PW5, PK1, S4 | The same at operation 19 of the start of case 64: `parked` 2, `temporary` 0, `failed` 0, no `first_failure`, `freed` of the two parked folders alone (6 entries, 8 bytes, which is right for that start), exactly 19 operations |
| `a_refused_listing_of_runs_or_of_a_space_folder_is_counted_and_the_sweep_goes_on` (`:2155`) | PW5 | Operations 4 and 5, each alone: `failed` 1, `first_failure` is `Storage(ListFolder)` with that folder, both parked folders are still there, and the sweep went on with `ACTIVE` (`temporary` 1, the file gone, 1 entry and 3 bytes freed) |
| `a_refusal_in_active_is_counted` (`:2185`) | PW5 | Operations 18, 19 and 20, each alone, with `ListFolder { ACTIVE }`, `Inspect` and `Remove` of the file: `parked` 2, `temporary` 0, `failed` 1, the file still there with its bytes, and the call ends at that operation |
| `the_first_of_several_refusals_is_kept_and_all_are_counted` (`:2215`) | PW5 | Every operation from 11 on fails: three refusals of three kinds (`RemoveFolder`, the listing of the second workflow folder, the listing of `ACTIVE`), `failed` 3, `first_failure` is `RemoveFolder` of the parked folder in the workflow folder that is listed first, the tree is unchanged. It tells the first from the last and from the second, and a count of one from a count of three |
| `a_name_with_a_dot_in_runs_and_in_a_space_folder_is_passed_over` (`:2245`) | PO2 | A file `.x` and a folder `.hidden` at all three levels, the folders holding what would be runs: one run, no `next`, a clean answer, and exactly 4 operations (one look, three listings), so no dot folder was opened. Then an entry without a dot at two levels is foreign, so the clean answer is not that of a count that never counts |
| `the_sums_of_a_weight_saturate` (`:2278`) | Section 7, "Sums saturate" | Each of the three fields at the largest `u64` stays there while the other two still add; then all three at once |

The removed test, `a_temporary_marker_file_goes_exactly_when_its_run_id_is_old`, lost nothing: with a temporary marker file made to go whatever its age (t1), the frozen cases 46 and 47 fail.

None of the new tests depends on the order of a listing in a way that can differ between two systems: where the first workflow folder matters, the test asks `std::fs::read_dir` for the first name of the same unchanged folder, as the tests of case 64 already do. Both test sets passed on every repeat (below).

## Seeded faults, on the committed tree

Twenty-five faults, one at a time, each in `src/file/prune.rs`, `src/prune_store.rs` or the new part of `src/file/io.rs`. On a tree with a fault only the unit tests of `pero-state` and the target `state_prune` ran. After each, the file was restored with `git checkout` and `git status --porcelain` was empty. Every log shows that the crate was compiled with the fault. No fault made a path absolute, empty or a parent, and none dropped a check together with a path that leaves the root; p3 follows a link only where the unit cases 89 and 90 put one, into the second `TempDir` of the same test.

The nine that passed both test sets in review 1:

| Fault | Now | Fails |
| --- | --- | --- |
| g1, the last refusal of a sweep kept | Caught | `the_first_of_several_refusals_is_kept_and_all_are_counted` |
| g2, a dot name in `RUNS` counted as foreign | Caught | `a_name_with_a_dot_in_runs_and_in_a_space_folder_is_passed_over` |
| g2b, the same in a space folder | Caught | the same test |
| g3, the look before the removal of a file decides nothing | Caught | `a_log_that_is_no_regular_file_at_its_look_is_left`, `a_temporary_marker_file_that_is_no_regular_file_at_its_look_is_left` |
| g4, refusals in the `ACTIVE` half not counted | Caught | `a_refusal_in_active_is_counted`, `the_first_of_several_refusals_…` |
| g5, a refused listing of `RUNS` or of a space folder not counted | Caught | `a_refused_listing_of_runs_or_of_a_space_folder_is_counted_and_the_sweep_goes_on` |
| g9, `entries` wraps | Caught | `the_sums_of_a_weight_saturate` |
| g6, `on_disk` of regular files alone | Passes on APFS | "What remains", 3 |
| g7, an entry gone in the middle of a walk ends it | Passes | "What remains", 2 |

Variants, to see that a test holds more than one fault:

| Fault | Result |
| --- | --- |
| Only the first refusal of a sweep is counted | Caught: `the_first_of_several_refusals_…` |
| The look takes a link for a file | Caught: both tests of the look |
| The look takes a folder for a file | Caught: both tests of the look |
| A refused listing of `ACTIVE` alone not counted | Caught: `a_refusal_in_active_is_counted`, `the_first_of_several_refusals_…` |
| A refused look or removal of a temporary marker file alone not counted | Caught: `a_refusal_in_active_is_counted` |
| A refused listing of `RUNS` alone not counted | Caught: `a_refused_listing_of_runs_or_of_a_space_folder_…` |
| A refused listing of a space folder alone not counted | Caught: the same test |
| `bytes` wraps; `on_disk` wraps | Caught, each: `the_sums_of_a_weight_saturate` |
| t1, a temporary marker file goes whatever its age | Caught: the frozen cases 46 and 47 |

The six that review 1 saw caught are still caught, by the same tests: the grace (A 29, A 30), the owner (unit 91 (a), (b)), the second look at the marker (unit 87, 88), the repeated looks (unit 89, 90), a link with a parked name (A 49 and the unit test of the space folder), the logs of `on_failure.0` (A 40).

Twenty-three of the twenty-five fail. The two that pass are the two that were expected to.

## What remains

All of it is P3 and none of it blocks.

1. **P3, backlog, with a sentence of the specification first. The kind that the look of the weighing shows is not used** (F5 of review 1). `crates/pero-state/src/file/prune.rs:377-397`, `:480-488`. References: S3, PR4, PK4, PW4, PK5 third case. The developer left it because both halves of the closer change an answer and PR4 names none for a run folder that is no folder when it is weighed. That is the right reading of the roles: the sentence is the designer's. Is it more than backlog? No. It needs a process that can write in a workflow folder and swaps the last part of a path during a call; a link is then moved and unlinked as a link, and a regular file ends under a hidden name with a `RemoveFolder` answer. Nothing outside the data root is reached and no run that the specification protects is removed. It closes with one sentence in PR4 (and S3 for the sweep), then a few lines in `weigh`, `remove_run` and `remove_parked` and two unit tests of the kind of `a_log_that_is_no_regular_file_at_its_look_is_left`, with the action before the weighing.
2. **P3, by reading. Three statements have no test and can have none here.** An entry that is gone in the middle of a walk is passed over (PZ3, PW5, case 81; `io.rs:117`, `:157`): the fault g7 passes, because the action of a test runs before a file operation and a walk is one; a second thread that races the walk would be a test that depends on timing, and a hook inside the walk would be product code for a test. PG7 "following links at it" (N6 of design review 2; `io.rs:590`): a link and its folder have the same owner for the user of a test. PT3 and PT4 (case 80). I read all three in review 1 and they hold.
3. **P3, the first Linux run. `on_disk` of folders and links** (section 7, D16): g6 passes on APFS, where a folder and a link report no blocks. By reading the code is right (`io.rs:100-106`). Unit case 65 (`tests.rs:1595`) and the frozen case 85 compare the sum where folders report blocks. When the pull request check is green on Linux, this point is closed; when case 65 or 85 is red there, look here first.
4. **P3, for the designer.** The list in `notes.md`, "For the designer, when the specification is next touched", is complete for what review 1 recorded: "five" helpers and "one private function" in sections 3 and 4 and in case 95; the answer of PR4 for point 1; PK5, third case, for a read and a listing; a file system that does not tell upper case from lower case; the coverage row of PZ3.
5. **P3, a note. One half sentence of the new documentation says more than the premise it explains.** `crates/pero-state/src/prune_store.rs:187-188`: "so that nobody but that user can write below the data root". That follows from the second premise only when the daemon's mode mask leaves its folders writable by their owner alone, which is what design review 2 asks of 300 and 232. With a mask that lets a group write, the premise as N1 states it still holds and the argument of D21 still gives the bound, while this half sentence does not. It errs to the safe side: a reader who keeps to it keeps the bound. The wording came from the closer of review 1, so it is mine and not the developer's. It belongs with the rewording of PK5 and D21 that N1 asks of the designer; nothing has to change now.

The statement table of review 1, section 8, reads now: PO2, PL3, PW3 and PW5 have no open entry; "Saturation" under section 7 is held by a unit test; the open entries are PR4 (point 1), PZ3, PT3 and PT4 and PG7 "following links" (point 2), `on_disk` of folders and unit case 92 (the first Linux run), and the window of PK5 after the last look, which no test can hold.

For the first Linux run, section 9 of review 1 stands unchanged; the new tests add nothing to it that I can see.

## What ran, what did not, and what is left

Ran, on the clean tree unless it says otherwise:

- `scripts/check.sh`, once: green, exit 0, 2 724 passed, 0 failed, 0 ignored. In it: unit tests of `pero-state` 138 (49 of them in `file::prune::tests`), `state_prune` 73, `state_history` 62, `state_logs` 67, `state_runs` 76, `state_workflows` 95.
- The unit tests of `pero-state` five times more and once with `--test-threads=1`: 138 passed each time. `state_prune` three times more: 73 passed each time. No flaky test.
- `cargo clippy -p pero-state -p pero-acceptance --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- The freeze: `git diff --exit-code 38dd93b HEAD -- tests/acceptance/` gives no difference, and against origin/main the branch still adds only the ten files of `state_prune`. `Cargo.lock` and `crates/pero-state/Cargo.toml`: no difference. The greps of the cases 74 and 75: the three matches in `src/file/io.rs` (337, 503, 522), and none.
- Twenty-five seeded faults, each with the two test sets of this task (above).

Not run:

- Anything on Linux. Unit case 92 gave no verdict again: APFS refuses its names.
- Anything as root or as another user. The owner rule is held by unit case 91, which the fault p1 still fails.
- No probe of mine called a removal function. No signal was sent, and no process was started by hand except `cargo` and the test binaries it starts, each under an alarm. No alarm fired.
- No merge of main.

Left:

- The tree is clean at the end and differs from 51ce65d by this file alone.
- The system temp directory held 342 entries before my first run and 342 after my last, the same names. No temporary folder of a test is left, and no test process.
- `target/cr2-113/` in the worktree, ignored by git: the logs, the lists of the temp directory and `seed.py`. It goes with `cargo clean` or with the worktree, as `target/cr1-113/` of review 1 does. `rm` was not run.
