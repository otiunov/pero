Verdict: approved

# Code review 1 of 230-ops-prune

Reviewed: the local diff `origin/main...HEAD` of the branch `task/230-ops-prune` at `546f50b` (main is `462ada2`), against `spec.md` (design pass 1, iteration 2), `test-cases.md`, the concept sections “Cleanup and retention” and “Daemon supervision”, and `CLAUDE.md`. I changed no code, no test and no specification.

No P0, no P1 and no P2 finding is open. Six P3 findings follow for the backlog; none blocks.

## Findings

### P0, P1, P2

None.

### P3

- **F1, P3, tests.** `crates/pero-ops/src/prune/daemon_log.rs:132-134`, `crates/pero-ops/src/prune/tests/daemon_log.rs`; OL5, unit case 83. Of what OL5 asks of the opened file, only the device number and the file number are held by a test (case 83 (c)). The other three conditions, a regular file, one name, of the user, are held by none: the seeded fault T14, which leaves the comparison of the two numbers alone, passes all 58 unit tests and all 93 acceptance tests. A second name made for the file at `Moment::Looked`, inside the `TempDir` of the test, with `Changed` and an unwritten file expected, would hold the one of the three that can be staged without the user 0.
- **F2, P3, wording of the specification; the code is accepted.** `crates/pero-ops/src/prune/cleanup.rs:468-470`; OZ3, OZ6, OB2. When the estimate is within the limit behind the last run of a page, the size pass ends without asking for the next page. OZ3 puts the comparison “before every run”, behind the asking; read by the letter that is one more `old_runs`, a pass over all names whose answer is not used. The result of the pass is the same and OB2 counts the listings as the code makes them, so the code stands; the specification should say it at its next change. Unit case 74 (f) therefore has `met` false, as the developer notes.
- **F3, P3, gap of the specification; the assumption is accepted.** `crates/pero-ops/src/prune/cleanup.rs:274-277`; OE3, OA1, section 5.6. A stop at the first listing of the time rules leaves `by_age` as `Some` with all counts 0. OE3 says when the size pass has begun and not when the time pass has, and no test fixes this point (unit case 74 (b) is a later listing). Assumption 3 of “Development 1” in `docs/open-questions.md` stands; the specification should state it.
- **F4, P3, a limit of the design that the code keeps as specified.** `crates/pero-ops/src/prune/daemon_log.rs:96-139`; ON7, OL5, D21. ON7 says that a link at `LOGFILE` is never opened. That holds for a link that the look of line 96 sees. Something put at the path between that look and the open of lines 126 to 130 is opened for reading and writing, through a link too, and is then refused as `Changed` with nothing written (lines 132 to 139), which is what OL5 asks. An open that follows no link needs a flag whose value differs between the two systems, so a function of `pero-platform`, which D21 excluded. It takes a writer below the data root, against the second premise. For the backlog, beside 117 and 235.
- **F5, P3, confirmation of F22 of design review 2; no change asked.** `tests/acceptance/tests/ops_prune/support.rs:706-730`, cases 106 and 107; D26, OT4. Run on both systems: on this Mac both cases ran with the first form of `ALIAS` (`/System/Volumes/Data` in front), on Linux with the link form in all 6 runs of the target. So in the one required check, which runs on Linux, a build that compares canonical paths (the seeded fault R1) is caught by unit case 114 alone and not by the frozen target. Unit case 114 uses looks of its own and is the same on both systems.
- **F6, P3, an edge of the specification, by reading and not run.** `crates/pero-ops/src/prune/root.rs:259-275`; OR10. The path of a look of OR10 is the data root, a `/` and up to the whole canonical path of the home folder. For a deep data root and a deep home folder it can pass the longest path of the system; the look is then refused with another kind than `NotFound` and `NotADirectory`, and a cleanup by hand is refused with `Inspect`. The refusal is on the safe side. For the backlog of the specification.

## What the main session asked in particular

### A removal or a trim outside the checked data root, of an active run, or behind a check that should have refused

I found no such path.

- **The order, and the one text.** `prune.rs:70-81`: the rules of zero, then `root::check` over `settings.data_root`, then `FileStore::new` over the same `settings.data_root`, then the cleanup. The path of the log is `daemon_log_path(&settings.data_root)` (`cleanup.rs:230`). No other text is built anywhere: the crate has no join of a path below the data root (case 98, read). Nothing is written to `out` and nothing below the data root is looked at before the checks return (`cleanup.rs:189` is the first write).
- **The checks, statement by statement** (`root.rs`). OR1 at 68-88, in the order of the configuration. OR2 at 140-147, by `Path::components`. OR3 at 92-94 and 150-159: the home text counts only when it begins with `/`, and is compared with `Path::starts_with`. OR4 at 167-180: one `metadata`, `NotFound` is `Missing`, every other refusal `Inspect`, no folder `NotAFolder`; the identity and the owner are those of this answer. OR5 at 183-189, by device and file number. OR6 at 228-248: `canonicalize` of the home text, `NotFound` passes, every other refusal is `Inspect`; then the canonical path and every folder above it, by identity. OR10 at 250-276: the tails from the shortest, `NotFound` and `NotADirectory` pass, every other refusal is `Inspect`, the identity of the canonical home folder refuses. OR7 at 199-205, last. The order is OR1, OR2, OR3, OR4, OR5, OR6, OR10, OR7. No canonical path of the data root is taken (case 116).
- **Every path looked at once.** `Looked` (`root.rs:98-112`) keeps every answer, so a path that comes up again is not asked twice; `canonicalize` is called once. The unit test `a_path_is_looked_at_once_…` and case 114 hold it; the seeded fault R10 fails five unit tests. The store and the trim reach the data root by the text again, which is OR11 and the third premise, stated in the crate documentation (`lib.rs:41-48`).
- **An active run.** The time pass asks for no removal of a run that stood as `Marked`, `Unfinished` or `Blocked` (`cleanup.rs:342-344`); the size pass hands every run to `remove_run`, which examines it again (OZ4). The seeded faults C3 and C3b, which hand such a run to the removal, pass the whole acceptance target, because the store keeps the run by itself; the unit tests catch both. That is the second line that the design counts on, seen at work.
- **`/`.** Refused by its text before any look, and by its identity for every other spelling. In every seeded run of the acceptance target OR1, OR2 and OR5 were intact, and the cases 14, 15 and 16 never failed.

### Direct file changes

Confirmed. Outside tests the crate calls `std::fs` in two files: `root.rs` (`metadata` at 52, `canonicalize` at 62) and `daemon_log.rs` (`symlink_metadata` at 96, `OpenOptions` at 126, `set_len` at 175, `write_all_at` at 236, reads at 250). Command 93 has no match of its first list outside test code. Everything that goes below the data root goes through the six methods of `S: PruneStore` in `cleanup.rs`; `FileStore` is named in `prune.rs` alone (command 96).

### The trim against a file that is replaced or grows

- **Replaced between the look and the open:** the device and file number of what was opened are compared with the look, then the kind, the names and the owner, all on the opened file; anything else is `Changed` before a byte is written (`daemon_log.rs:131-139`). Unit case 83 (c) holds the two numbers; the rest is F1. A file number that the system gives again to a new file is harmless: kind, names, owner and length are all read from the opened file.
- **Replaced after the open:** the trim works on what it opened; the new file at the path is not touched.
- **Grown:** the second look (163) and the copy of what was added behind the kept part (167-171), then the cut to `L2 - start`. Unit case 83 (a); the seeded faults T4 and T18 fail it.
- **Shorter:** `Changed` at the second look (164), and at once at a read that gives no byte, in the copy and in the search (152, 157, 168). Unit cases 83 (b), (f), (g); the seeded faults T5, T6 and T15 fail them.
- The cut is to less than the length read last: `start` is above 0 because `L` is above `max_bytes` and `keep` is at most `max_bytes`. The open has no `create`, `truncate` or `append` (case 99).

### Two cleanups at once

OZ2, OZ7 and OZ8 are built as specified: the first listing stands before the one measurement (`cleanup.rs:406-413`), and at the first `Kept(Absent)` the pass sets `yielded`, writes its line and returns without another call of the store (453-459); `met` is false there, because the walk returns before a removal once the rule is met. The seeded faults C1 (no yield), C1b (the line is written and the pass goes on) and C2 (measured before the listing) are each caught: C1 and C1b by unit case 115 and acceptance case 111, C2 by unit cases 73, 74 (g), 79 and 115.

### The code rules

No `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!` or `dbg!` outside tests; no `unsafe`; no `cfg(target_os)` (the only `cfg` is `cfg(test)`); no printing and no `log` record; no clock and no date of a file (command 94 matches one doc comment, `settings.rs:60`); every time is `context.now`, a run id or a time of `RunStanding::Finished`. The errors are `thiserror` enums with the failing value and the cause as `#[source]`, their texts are those of section 5.7 (acceptance case 1), and no message holds a secret: the values in them are paths, addresses of runs and the values of the four variables of the cleanup. The dependencies are those of OX1, and `Cargo.lock` gains no package. The diff names only files of section 11. `git diff --exit-code 84b8cd3 HEAD -- tests/acceptance/` is empty.

### The four open points of “Development 1”

1. **A read of no byte in the search of OL7 ends the trim with `Changed`.** Accepted. It is the answer of OL16 for the same event, nothing was written at that point, and design review 2 proposed it (F18).
2. **The cause of the store stays when the line `stopped:` then cannot be written.** Accepted. Both are `Stopped`; the first cause is the one a person needs. The unit test `a_writer_that_fails_at_the_line_of_a_stop_…` fixes it.
3. **`by_age` is `Some` with counts of 0 after a first listing that fails.** Accepted, with F3.
4. **A removal that answers `Kept(Finished)` is counted nowhere.** Accepted. Section 7 names no count for it and the merged store gives no such answer.

The size pass that asks no further page once its rule is met: accepted, with F2.

## The check and the commands of the test cases

- Case 90, `scripts/check.sh`: green on macOS, exit code 0, `==> all checks passed`, 65 lines `test result: ok.`, 3 283 tests passed, 0 failed, 0 ignored.
- Cases 91 and 92: 93 acceptance tests, with the cases 1 to 72 and 106 to 113; 58 unit tests, with the cases 73 to 89, 114 and 115.
- Cases 93 to 96: as expected, see above.
- Cases 97 to 105 and 116, by reading: as expected. Every data root that a test lets the product clean lies in the `TempDir` of the test, after the proof of `prune_into`; `/` is named by the cases 15 and 16 alone; every link leads into the `TempDir` or into `OUT`; the cases 52, 110 and 113 hold the guard of OT6; case 111 removes through a `FileStore` over its own data root. The one unit test that runs the cleanup for `Platform::Macos` (case 81) takes a folder of its own `TempDir` as the data root; the fixed text of the scripted store is used with `Platform::Linux` alone, where nothing is looked at.

## Seeded faults

94 faults, one at a time, each put into one product file, built, run and put back with `git checkout -- <file>`; `git status --porcelain` was empty before each and after each, and all 94 built. **92 were caught, 2 survived.** T14 is F1. R22 is no gap: for a text that begins with `/`, which is all that reaches that line, the two ways of finding `..` give the same answer.

How they were kept safe: a fault was run only against tests that keep every root in their own `TempDir`. The faults of OR1, OR2 and OR5 (R8, R9, R16b, R19 to R22) were run against the unit tests alone, which only look and build no store, so no run of the acceptance target ever handed `/` or a text of case 14 to a product whose refusal of it was switched off. T11, the trim on Linux, was run against the acceptance target alone. Not seeded at all, and reasoned instead: a trim or a store call in front of the checks. The cases 22, 106 and 110 would show it for a root in a `TempDir`, but the cases 15 and 16 would then lead a faulty product to `/`, so it was not run.

After the last fault the tree was clean, and the unit tests (58) and the target `ops_prune` (93) passed again on the committed code. No temporary folder of a failed test was left in the temporary folder of the system.

The numbers are case numbers of `test-cases.md`; a name in code form is the first 38 characters of the name of a unit test that has no case number. “not run” is a fault that was kept from that side, as said above. The diff and the output of every fault are under `target/cr1-230/mut/<id>/` while the worktree lasts.

| Id | Fault | Unit tests that failed | Acceptance tests that failed | Result |
| --- | --- | --- | --- | --- |
| R1 | OR6 compares canonical paths, not identities (the fault of design review 1, F1) | 114, `what_is_no_home_folder_what_is_no_fold` | 106 | caught |
| R2 | OR10 never refuses | 114, `the_looks_of_the_system_compare_folder` | 108 | caught |
| R3 | OR7 dropped: the owner is not asked | `the_looks_of_the_system_compare_folder`, `what_is_no_home_folder_what_is_no_fold` | 22 | caught |
| R4 | OR7 before OR6 and OR10 | `what_is_no_home_folder_what_is_no_fold` | 20, 108 | caught |
| R5 | OR4: every refusal of the look is Missing | `the_looks_of_the_system_compare_folder`, `what_is_no_home_folder_what_is_no_fold` | 109 | caught |
| R6 | OR6: a home folder that cannot be resolved is passed over | 114 | 110 | caught |
| R7 | OR3 dropped: the home folder is not compared as a text | `the_checks_of_the_text_look_at_nothing` | 19, 25 | caught |
| R8 | OR5 dropped: the root of the file system is not compared by what it is | 114 | not run | caught |
| R9 | OR2 dropped: the root of the file system is not refused as a text | `the_checks_of_the_text_look_at_nothing` | not run | caught |
| R10 | OR11: a path that comes up twice is looked at twice | 114, `a_path_is_looked_at_once_also_when_the`, `what_is_no_home_folder_what_is_no_fold` | none | caught |
| R11 | OR10: a tail that cannot be looked at is taken as not there | 114 | none | caught |
| R12 | OR10: a tail behind something that is no folder refuses the cleanup | 114 | none | caught |
| R14 | OR3: a home text that is no absolute path is taken as a home folder | `what_is_no_home_folder_what_is_no_fold` | none | caught |
| R15 | OR6: only the home folder itself is compared, not the folders above it | 114, `what_is_no_home_folder_what_is_no_fold` | none | caught |
| R16a | the identity is the file number alone | 114 | none | caught |
| R16b | the identity is the device number alone | 114, `a_path_is_looked_at_once_also_when_the`, `the_looks_of_the_system_compare_folder`, `what_is_no_home_folder_what_is_no_fold` | not run | caught |
| T1 | OL5: what was opened is not compared with the look by device and file number | 83 | none | caught |
| T2 | OL3: the names are not counted at the look | none | 68 | caught |
| T2b | OL3 and OL5: the names are counted nowhere | none | 68 | caught |
| T3 | OL3: the owner is not asked at the look | 83 | none | caught |
| T3b | OL3 and OL5: the owner is asked nowhere | 83 | none | caught |
| T4 | OL9: what the writer added during the copy is not copied | 83 | none | caught |
| T5 | OL9: a file that became shorter is cut all the same | 83 | none | caught |
| T6 | OL16: a read that gives no byte counts as the end of the copy | 83, `a_read_that_gives_no_byte_ends_the_cop` | none | caught |
| T7 | OL7: a line feed that is the last byte begins the kept part | none | 66 | caught |
| T8 | OL6: keep_bytes above max_bytes is not taken as max_bytes | none | 67 | caught |
| T9 | OL3: the look follows a link | none | 68 | caught |
| T10 | OL4 and OL6: a file of exactly the bound is trimmed | `a_log_that_is_absent_or_within_its_bou` | 63, 69 | caught |
| T11 | OL1: the trim runs on Linux as well | not run | 2, 24, 26, 41, 42, 44, 53, 58 and 1 more | caught |
| T12 | OL10: the file is cut by the bound and not by the beginning of the kept part | 83 | 24, 64, 67, 69, 70, 112 | caught |
| T13 | OL6: the length of the opened file is not compared with the bound | `a_log_that_is_absent_or_within_its_bou` | none | caught |
| T14 | OL5: of what was opened only the device and file number are compared | none | none | **survived** |
| T15 | the search of OL7 goes on to the copy after a read that gave no byte | 83 | none | caught |
| P2 | daemon_log_path keeps the slashes at the end of the data root | none | 3 | caught |
| C1 | OZ7 dropped: a run that is gone does not end the size pass | 115 | 111 | caught |
| C2 | OZ2: the size is measured before the first listing | 73, 74, 79, 115 | none | caught |
| C3 | ON1: the time rules ask for the removal of a run that stood as Marked | 86, 87, 115, `the_walk_ends_by_the_shorter_of_the_tw` | none | caught |
| C3b | ON2: the time rules ask for the removal of a run that stood as Unfinished | 81, 82 | none | caught |
| C5 | OA3: the walk does not end at a young run | 87 | none | caught |
| C6 | OA5 and OA6: keep_logs is asked before keep_runs | 73, 74, 76, 77, 81, `the_time_rules_hand_a_run_to_the_remov` | 2, 21, 23, 24, 26, 30, 34, 35 and 7 more | caught |
| C7 | D8: the end of a run is not asked | 89, `the_time_rules_hand_a_run_to_the_remov` | 2, 26, 27, 28, 29, 37, 40, 43 and 2 more | caught |
| C7b | D8: the run id is not asked, only the end | none | 31 | caught |
| C8 | past: a moment exactly the rule before now is not past it | `the_time_rules_hand_a_run_to_the_remov`, `the_walk_ends_by_the_shorter_of_the_tw` | 2, 26, 27, 28, 30, 40, 43, 70 | caught |
| C9 | OA8: a run folder without a usable run state goes by keep_logs too | `the_time_rules_hand_a_run_to_the_remov` | 32 | caught |
| C10 | OA11: a run that had no log left is counted in logs | `the_time_rules_hand_a_run_to_the_remov` | 27, 40 | caught |
| C11 | OW1: the sweep comes after the rules | 73, 74, 75, 76, 77, 79, 81, 82 and 3 more | 2, 26, 44, 52, 53, 54, 55, 58 and 1 more | caught |
| C12 | OW2: the failures of the sweep are not counted | 78 | none | caught |
| C13 | OP3: more than twenty failures are named | 80 | none | caught |
| C14 | OE3: NotOwner of a removal is a failure and no stop | 74 | none | caught |
| C15 | OE3: Worker of a removal is a failure and no stop | 74 | none | caught |
| C16a | OZ2: a size equal to the rule is not met | 79 | 45 | caught |
| C16b | OZ5: an estimate equal to the rule is not met | 79, 115, `the_sums_of_what_was_freed_stop_at_the` | none | caught |
| C17 | OZ3: the size pass does not end when the rule is met within a page | 79, 115 | 44, 45, 46, 48, 51 | caught |
| C18 | OP3: a run is noted by both passes | 81, 82 | 49 | caught |
| C42 | OP3: more than twenty runs are noted | 82 | 59 | caught |
| C19 | OP5: the writer is not flushed | 81 | none | caught |
| C20 | OP2: foreign is that of the last listing | 86 | none | caught |
| C21 | OG3: the sweep comes before the trim | 81 | 62, 63, 64, 68, 70 | caught |
| C22 | OG3: the trim comes before the first line | 81 | 24, 57, 62, 63, 64, 68, 70 | caught |
| C24 | section 7: a run with a marker is noted | 77, 86 | 35, 36 | caught |
| C25 | OE1: a cleanup with failures is complete | 75, 78, 80, 88 | 1, 52, 68, 113 | caught |
| C26 | OE1: a cleanup whose size rule is not met is complete | 73, 79, 81, 88, 115 | 1, 36, 43, 47, 49, 111 | caught |
| C28 | OA10: a run that remove_run kept is not counted by the time rules | 77, `the_time_rules_hand_a_run_to_the_remov` | 37 | caught |
| C28b | OA11: a run that remove_run_logs kept is not counted | 77 | 60 | caught |
| C28c | OZ5: a run that the size pass kept is not counted | 82 | 36, 43, 47, 49, 111 | caught |
| C29 | OE3: the lines of a stop are not written | 74, `a_writer_that_fails_at_the_line_of_a_s` | 53 | caught |
| C30 | section 5.8: the line of the time rules is written although the pass stopped | 74, 81 | none | caught |
| C30b | section 5.8: the line of the size rule is written although the pass stopped | 74 | none | caught |
| C33a | ON3: the time rules give the store another now than that of the context | 73, 74, 75, 76 | 37 | caught |
| C33b | ON3: the size rule gives the store another now than that of the context | 73, 74, 75, 79, 115 | 43, 49 | caught |
| C34 | the sweep gets another now than that of the context | 73, 74, 87, 115 | 42 | caught |
| C35 | section 5.8: a control character is written as it is | 88 | 58 | caught |
| C36 | OZ5: the estimate does not fall | 73, 74, 75, 79, 115, `the_sums_of_what_was_freed_stop_at_the` | 44, 46, 50, 51 | caught |
| C39 | OP4: the bytes that the log lost are not in freed_bytes | `the_sums_of_what_was_freed_stop_at_the` | 64, 69, 70 | caught |
| C43 | OE3: a time pass that stopped is not in the report | 74, 81 | none | caught |
| C43b | OE3: a size pass that stopped is not in the report | 74 | none | caught |
| C45 | OA3: the walk ends by the longer of the two time rules | 73, 75, 76, 77, 81, `the_walk_ends_by_the_shorter_of_the_tw` | 2, 26, 30, 31, 34, 40, 60, 70 and 1 more | caught |
| C47 | section 5.8: no line failures: | 75, 78, 80 | 52, 68 | caught |
| S1 | OV3: an unknown variable is passed over | `an_unknown_name_that_is_not_utf_8_is_w` | 10, 11 | caught |
| S2 | OV6: a duration of zero is accepted from a variable | none | 8, 11 | caught |
| S4 | OV10: the rules of zero are checked behind the data root | none | 13, 25 | caught |
| S5 | OV10: the rules of zero are not checked | none | 13, 25 | caught |
| S6 | OV2: of a name that comes twice the first pair counts | none | 5, 7 | caught |
| S7 | OV2: the prefix is PERO_VAR_PRUNE without the last underscore | none | 5 | caught |
| C1b | OZ7: the line yielded: is written and the pass goes on | 115 | 111 | caught |
| T16 | OL7: the kept part begins with the line feed and not behind it | 83 | 24, 64, 67, 69, 70, 112 | caught |
| T18 | OL9: what the writer added is copied behind the bound and not behind the kept part | 83 | none | caught |
| S8 | OV5: an empty value of a variable is no rule | none | 7 | caught |
| R17 | OR4: something that is no folder passes | `the_looks_of_the_system_compare_folder`, `what_is_no_home_folder_what_is_no_fold` | 18, 25 | caught |
| R18 | OR3: the home folder is compared as a string and not by its parts | `the_checks_of_the_text_look_at_nothing` | none | caught |
| R19 | OR1: a text with the part .. passes | 84, `the_checks_of_the_text_look_at_nothing` | not run | caught |
| R20 | OR1: a text that is no absolute path passes | 84, `the_checks_of_the_text_look_at_nothing` | not run | caught |
| R21 | OR1: a text with a control character passes | 84 | not run | caught |
| R22 | OR1: the part .. is searched with Path::components and not between the / characters | none | not run | **survived** |

## What ran

**macOS** (this Mac, the user 502, the committed code at `546f50b`):

- `scripts/check.sh`, once: green, 3 283 tests.
- The unit tests of `pero-ops` (58) and the target `ops_prune` (93), as built test programs under an alarm: before the seeded faults, once for each of the 94 faults in the mode of the fault, and once more on the committed code afterwards. Both `ALIAS` cases ran with the first form.
- The commands of the cases 93 to 96, and `git diff --exit-code 84b8cd3 HEAD -- tests/acceptance/`.

**Linux** (a container of `ubuntu:26.04` under Docker, kernel 7.0.12-linuxkit, `rustc` 1.101.0, as the ordinary user 1001, the worktree mounted read-only):

- The unit tests of `pero-ops`, 58 passed, and the target `ops_prune`, 93 passed: each twice with the temporary folders on ext4, twice on tmpfs and twice on the overlay of the container. 12 runs, all green, nothing left behind in the three folders.
- `cargo clippy -p pero-ops --all-targets --locked -- -D warnings` and `cargo clippy -p pero-acceptance --test ops_prune --locked -- -D warnings`: clean.

## What did not run

- `scripts/check.sh` as a whole on Linux; it runs there first in the check of the pull request. No seeded fault on Linux.
- Nothing as the user 0 and nothing as a second user, so `RootError::NotOwner` and the refusals of the store for another user are held by tests that name a user id that is not the real one.
- No `pero prune` as a process: the binary does not have the command (233). No cleanup over a path outside a `TempDir` of a test, and none over the default data root.
- Two cleanups as two processes, two trims at once, a trim under a writing daemon, anything under launchd: section 9 of the specification is by reading here too, and the cases are handed to 301.
- The faults named above as reasoned and not run.

## Leftovers

Recorded in `notes.md`, section “Code review 1”: the scratch folder `target/cr1-230/` of this worktree, which is ignored by git and goes with `cargo clean`; the Docker volume `pero-linux-target-230`, the build output of the Linux runs; and the empty folder `cr1-230` in the volume `pero-linux-ext4`. Nothing was removed with `rm`, no container is left, and nothing that I started still runs.
