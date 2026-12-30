# 123-wrapper-log-cap: notes

## Design 1

Designer, iteration 1, on the branch `task/123-wrapper-log-cap` created from main b48bcf7. Written: `spec.md`, `test-cases.md`, this section, and the section `## 123-wrapper-log-cap` of `docs/open-questions.md`. No file under `crates/` or `tests/` was changed.

### What was decided

The numbers are those of `spec.md`, section 2.

- **The cap** is a constant of `pero-wrapper`, `DEFAULT_LOG_CAP` = 52 428 800 bytes, and no setting (130 D21). It counts every byte of the file. `StepStart::log_cap(bytes)` gives one step another cap; the value travels in the private document on the standard input of the wrapper, in a member that is written only when the call was made. A cap is taken into the range 65 536 to 67 108 864 (`MIN_LOG_CAP`, `MAX_LOG_CAP`, the second being the scan bound of 112, N13) inside `LogFile::with_cap`; a value outside is not an error.
- **Head and tail.** With C the cap and Q a quarter of it: an entry that fits is appended. An entry that would take the file past C causes a drop: the new file is the header that names the note, the head (the first entries up to Q bytes, fixed at the first drop), the note of 015 with the bytes and lines dropped since the log began, the tail (the entries of the replaced file that begin at C − Q or later), and then the entry. The cut falls on entries. The file never has more than C bytes and moves between about half the cap and the cap.
- **The mark** is the note of 015 at the place that the header names. A step cannot write one: its text always stands behind the marker `out` or `err`.
- **The mask** is in front of the file, as in 121: the file gets entries in which every value is already `***`, and a drop removes whole entries and adds only the note.
- **The replacement** is a new file under the temporary name of 121 and one rename (015 F7.4). The head and the tail are copied from the replaced file through the handle that wrote it, with positioned reads in blocks of at most 65 536 bytes; the file keeps numbers, not entries. No thread, no clock, no flush. The time of the note is the time of the entry that did not fit.
- **A reader** sees a whole version under the name at every moment, also when the wrapper is killed in the middle of a drop; a kill then leaves the temporary file beside the untouched log. A position stays valid across every drop; a follower that is further behind than the tail gets the note.
- **Giving up.** A failed write and a failed replacement both end the log of the attempt (121 J3): nothing more is written, the step goes on, and the result has `log_stop: write_failed`. The member is set exactly when a call of `LogFile::append` that the capture made returned an error, and is absent in every other case, a log with a dropped middle included. A failed replacement is the new variant `LogFileError::Replace`.
- **The daemon** needs to know nothing of the cap: not at a start, not after its restart, not for the liveness check.
- **121** gets six changes in its specification (section 7.1): a pointer paragraph and new texts of one sentence of D15 and of J4, J5, LIM13 and A13. J4 is one more than the board names.
- **No split, no change outside the crate, no contracts task, no frozen test changed, no new dependency.**

### What was prototyped and measured, and how

Everything here is a throwaway Python program under `target/design1-123/proto/` (ignored by git, not committed). Each ran under `perl -e 'alarm shift; exec @ARGV' <seconds>` with its output sent to a file in that folder. None started a `pero` process, and none sent a signal.

- **`model.py check`** (output `check.out`). Two writers of the model of section 5.2: a reference that keeps every entry in a list and builds the file anew, and a writer that works as CR1 to CR3 say, with counts and one offset, positioned reads through its own handle, a temporary file and one rename. For 48 runs (caps 65 536, 100 000, 262 144 and 1 048 576; four seeds; 1, 7 and 64 entries in a call) the two files were equal byte for byte after every call, the file was never above the cap, a reading by the procedure of 015, section 5.9, gave every kept entry at its position and the note with the right numbers, a handle opened before a drop went on showing the old bytes, and the result did not depend on how the entries were divided among the calls. For example, cap 65 536 with seed 1: 189 drops, largest file 65 534 bytes.
- **`model.py timing`** (output `timing.out`). The same writer at the default cap with 200 MiB of entries of 120, 1 000 and 16 414 bytes: six drops in a run, each 5.8 to 8.6 milliseconds, about 26.2 MB copied per drop, on macOS with APFS on a local solid state disk and the file in the cache. This is the number behind decision CD10.
- **`numbers.py`** (output `numbers.out`). The model by sizes alone, for the numbers of the examples and of the cases: X1 (first drop at entry 65: head 16 entries, note 34 000 bytes and 34 lines, 32 071 bytes with the entry; second drop at entry 99: 68 000 and 68); X2 (head and tail empty, note 49 242 and 3, 16 480 bytes); X3 at the default cap (drop at entry 3 194: head 798 entries of 13 098 372 bytes, note 26 229 572 and 1 598, file 26 213 237 bytes with the entry, largest file 52 426 327); BIG with the cap 65 536 (seven drops, final log 45 046 bytes, head 191 entries of 16 316 bytes); GIVEUP with the cap 65 536 (without a failure one drop at entry 767, note 32 890 and 385, final log 52 632 bytes; given up, the log stops at 65 533 bytes with 767 entries).
- **`generated.py`** (output `generated.out`). The generated runs of cases 10 and 17 to 19 by sizes, for the counts that the cases assert: case 17 makes 96, 81 and 62 drops (asserted: at least 50); case 18 with the cap 1 048 576 makes 19 drops with a head of 259 738 bytes and tails of 230 674 to 260 560 bytes (asserted: at least 8 drops, head and tail above 65 536); case 19 makes 148 drops; case 10 makes 967 drops in 20 000 entries (asserted: more than 400).
- **`errno_probe.py`** (output `errno.out`), on macOS. Opening a folder for writing, and for reading and writing: `EISDIR`. Renaming a file onto a folder: `EISDIR`. A handle opened before a rename over the name goes on reading the old bytes. The folder stays as it was, empty. These are the two failures that cases 13, 14 and 31 provoke.
- **The command GIVEUP** (file `giveup.txt`), run as a plain shell command in `target/design1-123/proto/work/`, with no wrapper and no pipe reader other than files. With all its gate files present, under `/bin/sh` and under `/bin/dash`: exit 0, 11 290 bytes on standard output, 45 160 on standard error, `done.txt` holds `finished`. With no gate file, under `/bin/sh`: exit 9 after 24 seconds, 11 290 bytes on standard error and nothing on standard output. A look with `pgrep -fl "sleep 0.1"` afterwards found nothing.
- **`verify.py`** (output `verify.out`). A check of the two files against the merged texts: every “Old” text of section 7.1 stands exactly once in `tasks/121-wrapper-logs/spec.md` at main b48bcf7, at the lines 55, 370, 371, 635 and 657, and no new text stands there; line 3 is the line `Design iteration 2.` with an empty line on either side; the text `Text of 123` is in five of the six new texts and not in the file today; every one of the 67 statements of section 5 has a row in the table of `test-cases.md`, and every row equals the “Checks” columns of the cases. The first run found two rows of the table that lacked an integration case. A recount of the numbers of the cases beside it found the length of a note in case 16 wrong by one byte (45, not 46), and a number in CW4 that was cited from 121 without its derivation. All were corrected, and the second run of the script found no difference.

Read, not run: every use of `LogFile`, `LogFileError`, `StepResult` and `log_stop` under `tests/acceptance/` at main b48bcf7, for section 9.4 of the specification; no frozen line needs to change.

### What was not run

- **Nothing on Linux.** No Linux machine, virtual machine or container was used. The error kind `IsADirectory` for the two provoked failures is taken from `open(2)` and `rename(2)` there (specification, CU1). A probe of a minute on a Linux host would settle it before the acceptance tests are frozen.
- **No `cargo` command**: no build, no test, no `scripts/check.sh`. The design changes no code.
- **No `pero` process**: no wrapper, no daemon. Nothing was signalled.
- **No Rust code of the product or of a test** was written, so the cost of case 20 in a debug build and the time of case 10 are not measured (CU3).
- **No slow disk** and no memory pressure for the time of a drop (CU2).

### Leftovers

- Processes: none. Looks with `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_log`, `model.py`, `numbers.py`, `generated.py` and `sleep 0.1` at the end of the session found nothing.
- Files: the scratch folder `target/design1-123/` in this worktree, 1.5 MB, ignored by git. It holds the programs and outputs named above, a copy of the board (`board.md`), `grep-123.txt`, a `__pycache__` folder, and under `proto/work/` the files of the runs (`attempt-1.log`, `timing.log`, and the folders `errno`, `giveup-sh`, `giveup-dash` and `giveup-none`). It can only be removed with `rm`, which this session does not run, so it stays in place for the main session to list.

## Acceptance tests

Acceptance test author, step 2a, from the specification approved in design review 1. The branch was first updated with main 462ada2 (merge commit 573430c, no conflict). Written: the two new targets below and this section. No existing file under `tests/acceptance/` was changed, and neither `tests/acceptance/Cargo.toml` nor `Cargo.lock`: the new targets use only what the manifest already has. No product code and no stub was added, so the two targets do not compile until the developer has built section 4 of the specification.

### The files and the tests

`tests/acceptance/tests/wrapper_log_cap_pure/`, cases 1 to 22, no process:

| File | Lines | Tests |
| --- | --- | --- |
| `main.rs` | 49 | The rules of the target |
| `support.rs` | 803 | `entry`, `note`, `header`, the reference (`Reference`), `read_after`, “the version is right”, “the version reads right”, the generator |
| `creation.rs` | 97 | `case_01_the_constants_of_the_cap` (1), `case_02_a_log_is_created_with_its_header_and_its_cap` (2), `case_03_a_cap_outside_the_bounds_is_taken_as_the_nearest_bound` (3), `case_04_a_folder_that_does_not_exist_gives_the_create_error` (4) |
| `under_a_cap.rs` | 274 | `case_05_an_entry_that_fills_the_cap_fits_and_one_byte_more_drops` (5), `case_06_the_first_drop_keeps_the_head_and_the_tail_around_one_note` (6), `case_07_the_second_drop_keeps_the_head_and_counts_into_the_same_note` (7), `case_08_the_longest_entries_leave_no_head_and_no_tail` (8), `case_21_an_entry_that_continued_a_dropped_one_stays_as_it_is` (21) |
| `replacement.rs` | 202 | `case_09_a_handle_that_was_opened_before_a_drop_keeps_the_replaced_file` (9), `case_10_the_name_of_the_log_leads_to_a_whole_version_at_every_moment` (10), `case_11_between_two_drops_the_file_only_grows_at_its_end` (11), `case_12_a_file_that_was_left_at_the_temporary_name_is_used_and_gone` (12) |
| `failures.rs` | 205 | `case_13_a_folder_at_the_temporary_name_fails_the_drop_and_ends_the_log` (13), `case_14_a_folder_at_the_name_of_the_log_fails_the_rename_and_the_new_file_is_removed` (14), `case_15_bytes_that_are_no_whole_entries_are_refused_before_anything_is_written` (15), `case_16_the_entry_that_causes_a_drop_must_be_a_line_of_output` (16) |
| `generated.rs` | 228 | `case_17_generated_entries_one_in_a_call` (17), `case_18_generated_entries_many_in_a_call` (18), `case_20_the_default_cap_at_its_real_size` (20) |
| `followers.rs` | 174 | `case_19_followers_keep_their_place_across_every_drop` (19) |
| `step.rs` | 60 | `case_22_the_cap_stands_among_the_other_calls_and_debug_shows_no_value` (22) |

`tests/acceptance/tests/wrapper_log_cap/`, cases 30 to 36, a real wrapper through `pero_acceptance::launcher`:

| File | Lines | Tests |
| --- | --- | --- |
| `main.rs` | 68 | The rules of the target |
| `support.rs` | 662 | The commands BOTH, BIG and GIVEUP and the two one-line commands of cases 34 and 35, `round`, the reference and `read_after` written anew, “a look at the log”, “wait until the end of the log is p”, `Case` |
| `capped.rs` | 135 | `case_30_a_large_output_keeps_its_head_and_its_tail_and_every_look_is_whole` (30), `case_32_the_same_step_without_the_failure_has_no_log_stop` (32), `case_36_a_cap_below_the_smallest_is_the_smallest` (36) |
| `given_up.rs` | 112 | `case_31_a_drop_that_fails_gives_the_log_up_and_the_result_says_so` (31) |
| `uncapped.rs` | 94 | `case_33_a_step_without_a_cap_and_one_with_the_largest_have_no_log_stop` (33), `case_34_a_cap_without_a_log_file_has_no_effect` (34), `case_35_a_log_that_cannot_be_created_is_not_a_log_that_was_given_up` (35) |

29 tests for the 29 cases of kind A, one each; the number in the name of a test is the number of its case. 3 163 lines in 14 files, of which 1 465 are the two `support.rs`: more than the 1 000 lines that section 10 of the specification estimates, because each target carries its own reference, its own `read_after` and the written rules of its target.

### One case that is not written as specified: case 22, the call `.timeout(…)`

**For the designer.** Two sentences of the approved texts do not agree, and this session did not decide between them:

- `test-cases.md`, case 22, the column “Start”: “… then `.log_cap(65_536)`, `.log_file("/x/attempt-1.log")`, `.mask(["tok-123-not-real"])`, `.log_cap(1_048_576)`, `.timeout(…)` and `.grace(…)`”.
- `spec.md`, XC1: “No test of this task sets a timeout, makes a stop request or calls `Stopper::request_stop` or `request_stop`: no case asks the product for a signal at all.” The same in `test-cases.md`, “Safety rules for every test”: “No case sets a timeout, makes a stop request or calls a `Stopper`”. Review case 58 reads the tests for “no timeout”, and the main session gave this session the same rule in the same words.

The step of case 22 is only built, printed and cloned in the target that names no launcher, so the call could reach no wrapper; XC1 read by its purpose allows it, XC1 read by its letter does not. The test **leaves `.timeout(…)` out** and keeps everything else of the case, `.grace(…)` included, which no sentence excludes (the value is 10 seconds; the case gives none). So CK2 is checked for `log_cap` among `env`, `log_file`, `mask` and `grace`, at three places, and not next to `timeout`; unit case 40 of the developer is the nearest other check. To close it either way is one sentence of the designer: XC1 says “no test starts a step with a timeout”, and the call is added to the test by a `test-change-N.md`; or case 22 drops the call.

### Readings that the texts left to the test

None of them changes what a case asserts.

- **A look before the log exists** (cases 30 to 32, 36). The conventions say that a look “reads the bytes of the log file anew”; the wrapper creates the file only after its listeners are installed (121 G6). As in the conventions of 121, which these follow, a look that finds no file is no look: the wait goes on. A file that exists must be a whole version at once.
- **“The end of the look before it”** is kept over all waits of one case, not per wait: the end of the log never moves back (CF12).
- **`stopped`** of case 31, “the longest beginning of the entries … that has at most 65 525 bytes”, is taken as whole entries, as the expectation of the case says (“whole entries, and a line feed at its end”). Before anything is started the test also checks that these bytes are the file of the reference in front of its first drop, and that this drop is due in round 3.
- **Case 33 (b), “in folders of its own”**, is a second sandbox.
- **The numbers of the texts** that a test does take: those that a case states as its expectation (cases 5 to 9, 20, 21), and as checks of the test’s own inputs before a process is started, the sizes of the rounds and `S(15)` = 274 640. The numbers that CU4 names (767 entries, 65 533 bytes, seven drops, 45 046 bytes) are computed by the reference and stand in no test.
- **Checks beyond the words of a case**, each one a statement of the specification for the same call: the exact length of the file after every call of case 20 (CF3, X3); `tmp` and the folder after cases 13 to 16 (CE1, CE2, CE5); the growth by 1 000 bytes per entry in case 11 (CF3); in case 19 that a version with a note is never followed by one without (CF11); the end of the final log in cases 30, 32 and 36 (CF12).

### What was done with the findings of design review 1

- **F3, two generators.** The test takes the text of the conventions by its letter, as the finding resolves it: a number below `n` is **the whole draw modulo `n`**, and only the three shifts are those of 121. `support.rs` says so at the generator. Recounted with the reference of the target: 96, 81 and 62 drops for case 17; 19 drops, a head of 259 738 bytes and tails of 230 674 to 260 560 bytes for the cap 1 048 576 of case 18; 148 drops for case 19; 967 drops and 37 090 564 bytes in the first 20 000 entries of case 10. These are the numbers of the designer’s model (“Design 1” above), so the two agree on the reading.
- **F4, the memory and the scheduling of case 10.** An entry of the reference is kept as its number and its length when it is an `entry(i, n)`, and its bytes are made when they are needed; so 400 000 entries take a few megabytes, and the reference still keeps every entry in a list and builds the file from it. The bound of the case is kept as written: a run that ends at 400 000 entries with fewer than 2 000 reads fails, and its message says that the case met its own bound by the scheduling of its two threads and not by a fault of the product. A reader that fails ends the appending at once and its failure is the one reported.
- **F6, an entry with `+` behind the note.** It concerns the note of section 11 for the clients. Nothing of a test: case 21 already holds that such an entry stays as it is.
- **F8, the reader of the store against this writer.** Not written. `test-cases.md` has no such case, and a new case of kind A is the designer’s to add; the finding itself says that it does not block. The pure target uses `pero_state` for the constant of case 1 only.
- **F9.** Case 31 asserts no kind of error, as the finding says; cases 13 and 14 assert `ErrorKind::IsADirectory`, which the review settled for Linux in its point 7. The first half, `UnexpectedEof` for a short read, has no test.
- **F1, F2** (kind C), **F5, F7** (texts of the specification): not for this step.

### What was checked, and how

Each command ran with a time limit and with its output in a file under `target/acc-123/`.

- **Formatting.** `cargo fmt --all -- --check`: clean (the first run named five of the new files; `cargo fmt -p pero-acceptance` changed those and no other file).
- **What is missing in the product, and nothing else.** `cargo check --offline -p pero-acceptance --test wrapper_log_cap_pure --test wrapper_log_cap` on this tree (`check-real.log`): 18 errors, all of them for the items of section 4 of the specification that do not exist yet: the three constants, `LogFile::with_cap`, `LogFile::cap`, `LogFileError::Replace` and `StepStart::log_cap`. No other name is unknown, in either target. `Cargo.lock` is unchanged by it.
- **The pure target against a model.** To find faults of the tests before they are frozen, the 22 tests were compiled and run in a scratch workspace (`target/acc-123/proto/`, not committed) against a throwaway model of `LogFile` under a cap, written from the specification alone, with stand-ins for `pero-wrapper` and `pero-state`; the target’s own files are compiled from where they are, through the `path` of the test target. It is a prototype in the sense of XC9: files under `target/` and temporary folders, no process, no signal. All 22 pass (7.5 s in a debug build; case 17 takes 7 s, case 18 5 s, case 10 4 s, case 20 1 s). Ten faults were then put into the model, one at a time, and each one fails at least one test (`mutate-1.log`): the border of the tail, the time of the note, going on after an error (13), the temporary file left behind (14), the cap off by one (5), a head one entry too long, the count of the lines, no check of the last line feed (15), a drop for an entry that is no line (16), a cap that is not bounded below (3). The model is not the product: these runs say that the tests are consistent with the specification as one reader took it, and nothing about the code to come.
- **The linter.** `cargo clippy … -- -D warnings` with the `clippy.toml` of the workspace, in the scratch: clean for the pure target, and clean for a copy of the wrapper target in which `StepStart::log_cap` is a stand-in trait (`target/acc-123/proto2/`, only ever checked, never run).
- **The numbers of the wrapper target**, by its own reference and nothing else (`run-numbers-final.log`; pure functions, no `Case`, no process): BIG with the cap 65 536 makes seven drops and a final log of 45 046 bytes with the header `pero-log 1 gap=16316`; GIVEUP makes one drop, with the note for 32 890 bytes and 385 lines, and a final log of 52 632 bytes; `stopped` has 65 533 bytes and 767 entries, and the entry that follows is the line 167 of round 3. These are the numbers of the specification and of the review.
- **Every case of kind A has its test:** the list above, 22 and 7.
- **The grep of XC2:** `grep -rnE "Launcher|launcher|Sandbox::start_daemon|pero_exe" tests/acceptance/tests/wrapper_log_cap_pure` prints nothing. The pure target uses nothing of the harness.
- **Safety by reading.** No file of either target calls anything that signals. The words `kill`, `send_signal`, `request_stop` and `ProcessRef` stand in no line of code; `Stopper` and `timeout` stand only in comments that say they are not used, and `.grace(` only in case 22, on a step that is never started. The wrapper target starts a process only through `Case::start`, which is `pero_acceptance::launcher`, and waits only with `wait_for` and `wait_wrapper`. BIG is the constant of the frozen target `wrapper_logs` byte for byte, and BIG and GIVEUP were taken from `test-cases.md` by a script, not typed. No target includes a file of another one.

### What was not run

- **No wrapper, no daemon, no `pero` process**, and so none of the seven tests of `wrapper_log_cap`: they were compiled against a stand-in and never run. Their waits, their looks and the times of their entries are checked by reading only.
- **Nothing against the product**, which does not exist yet: no test of either target was run in this workspace.
- **Nothing on Linux.**
- `scripts/check.sh`: it cannot pass before development, because the two targets do not compile.

### Leftovers

- Processes: none. The looks `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"` and `pgrep -fl wrapper_log_cap` at the end of the session are in the final message of this session.
- Files: the scratch folder `target/acc-123/` in this worktree, ignored by git: the two scratch workspaces `proto/` and `proto2/` with their sources (their build output was removed with `cargo clean`), the logs of the runs named above, and the helper files `big.txt`, `giveup.txt`, `mutate.py`, `shim-good.rs`, `merge.log` and `fetch.log`. It can only be removed with `rm`, which this session does not run. The build output of the `cargo check` above is in `target/debug/` of the worktree, where the developer builds anyway.
