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

## Design 2

Designer, iteration 2, asked for by the main session on the head bb90e50: after design review 1 (approved, nine P3), the merge of main 462ada2 and the acceptance tests. It settles one contradiction that the acceptance test author found and corrects the texts that design review 1 marked as inexact. Changed: `spec.md`, `test-cases.md`, this section, and the section `## 123-wrapper-log-cap` of `docs/open-questions.md`. No file under `crates/` or `tests/` was changed. No decision changed, no statement of what the product does, nothing of the interface, and no case of kind A but 22.

### The contradiction of case 22

- **What stood.** Case 22 listed `.timeout(…)` among the builder calls of its step. XC1 of the specification, the first safety rule of `test-cases.md` and review case 58 say that no test of this task sets a timeout. The test author chose neither: the test leaves the call out and keeps the rest (“Acceptance tests” above).
- **Settled: XC1 holds by its letter, and case 22 lost the call.** XC1 and the safety rule now say that a step which a test only builds and never starts is given no timeout either. A rule that a reader has to weigh by its purpose in each test is a weaker rule; this one is checked by a search for one word.
- **Case 22 now says what its test does**: the same constructor and the same calls in the same order, `.grace(Duration::from_secs(10))` with its value, no timeout, the debug texts of the step and of its clone, the traits. `.grace(…)` stays: a grace alone asks for no signal, no rule of section 8 names it, and the step is never started.
- **CK2 next to `timeout`** is held by reading and by no test of this task: review case 55 now also reads `document.rs` for it (`log_cap` sets the one member of the cap and reads or changes no other, and no other call reads or changes the cap), and the table of statements names case 55 for CK2. It needs no test: the two calls set two members of the builder that no code relates, the wrapper reads the cap only where it creates the log (CK6), and the frozen tests of 120 and 122, which set timeouts, run unchanged on a build with the cap (case 63). A unit case of the developer was the other way; it would be a test of this task that sets a timeout, and XC1 would have had to be narrowed for it.

### Whether a frozen test line must change

**No. No frozen test line must change.** The test of case 22 at bb90e50 (`tests/acceptance/tests/wrapper_log_cap_pure/step.rs`, lines 22 to 60) is the case as it now stands, call for call. No other case of kind A changed in what it starts, does or expects: the four changes that touch the acceptance cases at all are the paragraph under case 22, the first safety rule, the convention “Generated” and the explanation of case 10, and each now says what the frozen tests already do (the whole draw modulo m; the bound of case 10 and its message; an entry of the reference kept as its number and its length).

One comment is out of date and asserts nothing: lines 5 to 8 of that file say “The case lists `.timeout(…)` among the calls. This test leaves that one call out … the two texts were not brought together by this test”. That was true of design 1. This design does not ask for its change; the paragraph under case 22 says what the comment speaks of. If the file is ever changed through a review for another reason, the comment can be brought up to date then.

### The findings of design review 1

| Finding | What was done |
| --- | --- |
| F1, the grep of case 66 | The `E` is out, as in case 129 of 121. Run here as the file has it: six lines, all under `src/tests/`; the old form prints nothing |
| F2, `git diff main` in cases 65 and 72 | `main...HEAD` in case 65, which case 72 runs. The same form stood in review case 59, which the finding does not name; it has the three dots too |
| F3, two generators | One sentence of the convention: only the three shifts are those of 121, and a number is the whole draw modulo m. The frozen tests already read it so |
| F4, case 10 | One sentence under the table: what a run that meets its bound means, and that the reference of this case may keep an entry as its number and its length. The frozen test already does both |
| F5, CD10 is an assumption | CA15 in section 13 and in `docs/open-questions.md`, named at the end of CD10 |
| F6, a `+` behind the note | One sentence in the note of section 11 for the clients |
| F7, “extended” | The sentence above the table of 7.2 names the three texts of 121 that are replaced in their letter |
| F8, the reader of the store against this writer | Left to the backlog: it is a new case of kind A, and no case of kind A is added in this iteration |
| F9, two inexact texts | CR2 and CE5 name the kind `UnexpectedEof` for a short read, and review case 52 with them. CU1 says that the review settled the two failures on Linux and that case 31 asserts no kind; the entry of `docs/open-questions.md` says the same |

Also corrected, as the main session asked: the size of the acceptance tests in section 10, 3 163 lines in 14 files against an estimate of about 1 000. The task stays one pull request.

### Every changed sentence

“[…]” stands for text of the same line that did not change. Where a change is one sentence of a longer item or of a table row, the sentence is given and not the whole line; case 22 is given whole.

**`tasks/123-wrapper-log-cap/spec.md`**

1. The line under the title (the iteration). Old:

   ```text
   Design iteration 1. Crate: `pero-wrapper`. […]
   ```

   New:

   ```text
   Design iteration 2. Crate: `pero-wrapper`. […]

   Iteration 2 changed no decision, no statement of what the product does and nothing of the interface. It settled one contradiction between case 22 and XC1 that the acceptance test author found, by taking the call `.timeout(…)` out of case 22, and it corrected texts that design review 1 marked as inexact. `notes.md`, “Design 2”, lists every changed sentence. No frozen test line changes with it.
   ```

2. CD10, its end (design review 1, F5). Old:

   ```text
   The price is in limit CL2.
   ```

   New:

   ```text
   The price is in limit CL2. Assumption CA15.
   ```

3. CR2, its last sentence (design review 1, F9). Old:

   ```text
   A read that gives fewer bytes than the file must still hold fails the drop (CE5); it is never repeated without an end.
   ```

   New:

   ```text
   A read that gives fewer bytes than the file must still hold fails the drop (CE5) with an error of the kind `std::io::ErrorKind::UnexpectedEof`, which the code makes because the system reports none for it; it is never repeated without an end.
   ```

4. CE5, its first sentence (design review 1, F9). Old:

   ```text
   A failure of step 2, 3 or 4 of CR1 gives `LogFileError::Replace { path, source }` with the first error of the system.
   ```

   New:

   ```text
   A failure of step 2, 3 or 4 of CR1 gives `LogFileError::Replace { path, source }` with the first error: the error of the system, or the error of CR2 for a read that gave too few bytes.
   ```

5. XC1, one sentence added at its end (the contradiction with case 22). Old:

   ```text
   No test of this task sets a timeout, makes a stop request or calls `Stopper::request_stop` or `request_stop`: no case asks the product for a signal at all.
   ```

   New:

   ```text
   No test of this task sets a timeout, makes a stop request or calls `Stopper::request_stop` or `request_stop`: no case asks the product for a signal at all. The rule holds by its letter: a step that a test only builds and never starts is given no timeout either (case 22).
   ```

6. Section 7.2, the sentence above the table (design review 1, F7). Old:

   ```text
   A text marked **Interim (123)** says itself that it ends here; the others are extended by statements of this specification.
   ```

   New:

   ```text
   A text marked **Interim (123)** says itself that it ends here; the others are extended by statements of this specification, and three are replaced in their letter: the sentence of 121 G1 on the file that the value appends to, 121 Y5, and the list of 121, section 3, with O8. The table says for each what holds now.
   ```

7. Section 10, the size (the tests as they were written). Old:

   ```text
   Size: about 300 changed lines of product code, most of them in `logfile.rs`; about 350 lines of unit tests; about 1 000 lines of acceptance tests in two targets. One pull request that a reviewer reads in one session; the part to read with most care is the replacement and its counts.
   ```

   New:

   ```text
   Size: about 300 changed lines of product code, most of them in `logfile.rs`; about 350 lines of unit tests; 3 163 lines of acceptance tests in the 14 files of the two targets, as they were written at bb90e50, of which 1 465 are the two `support.rs` (design 1 estimated about 1 000). The task stays one pull request (CD18): what grew against the estimate is the frozen tests and not the code; the part to read with most care is the replacement and its counts.
   ```

8. Section 11, the note for 151, 152, 153, 158 and 161, one sentence added (design review 1, F6). Old:

   ```text
   The time of the note is the time of the latest drop, so it is later than the lines that follow it.
   ```

   New:

   ```text
   The time of the note is the time of the latest drop, so it is later than the lines that follow it. An entry with `+` directly behind the note continues an entry that was dropped: it is shown on its own and never joined to the entry in front of the note (CL7).
   ```

9. Section 13, one assumption added (design review 1, F5). Old:

   ```text
   (nothing: the list ended with CA14)
   ```

   New:

   ```text
   - CA15. A drop runs in place, in the one future of the wrapper, and is not given to a blocking thread: a reading of “work that blocks for long” in `CLAUDE.md`, “Async runtime” (CD10, limit CL2). Measured with the file in the cache: 6 to 9 milliseconds for a drop on macOS by the design, 8 to 13 on Linux by design review 1. Not measured: a cold cache, a slow disk (CU2).
   ```

10. CU1 (design review 1, F9 and its point 7). Old:

   ```text
   - CU1. **Everything on Linux.** No Linux machine was used. That a rename replaces an open file while a handle keeps the replaced one, and positioned reads, are POSIX and are what 121 G2 already rests on. That opening a folder for writing and renaming a file onto a folder fail with `EISDIR` on Linux is taken from `open(2)` and `rename(2)`; on macOS both were run. A different error there would fail cases 13, 14 and 31 in the pull request check, by their kind alone.
   ```

   New:

   ```text
   - CU1. **Linux: the two provoked failures are settled by design review 1** (its point 7). The design used no Linux machine and took from `open(2)` and `rename(2)` that opening a folder for writing and renaming a file onto a folder fail with `EISDIR` there. The review ran both in a Linux container, on overlayfs and on tmpfs: both fail with `EISDIR`, the folder at the temporary name stays empty, and a handle that was opened before a rename over its name keeps the replaced file. Cases 13 and 14 assert the kind `IsADirectory`; case 31 asserts no kind and needs only that the drop fails. Still not run on Linux: any Rust code of this task.
   ```


**`tasks/123-wrapper-log-cap/test-cases.md`**

11. The line under the title (the iteration). Old:

   ```text
   Design iteration 1. The statements are those of `spec.md`
   ```

   New:

   ```text
   Design iteration 2: case 22 no longer sets a timeout; the commands of cases 59, 65 and 66 are corrected; the review cases 52 and 55, the first safety rule, the convention “Generated” and the explanation of case 10 are made exact (`notes.md`, “Design 2”). No other case changed. The statements are those of `spec.md`
   ```

12. The safety rules, the first point (the contradiction with case 22). Old:

   ```text
   No case sets a timeout, makes a stop request or calls a `Stopper`: no case asks the product for a signal (XC1).
   ```

   New:

   ```text
   No case sets a timeout, also not on a step that it only builds and never starts, makes a stop request or calls a `Stopper`: no case asks the product for a signal (XC1).
   ```

13. The conventions of cases 1 to 22, the point “Generated”, its first sentence (design review 1, F3). Old:

   ```text
   - **Generated** entries come from the generator of 121: xorshift on 64 bits (`x ^= x << 13; x ^= x >> 7; x ^= x << 17`), started with the seed that the case names, with its draws in a fixed order.
   ```

   New:

   ```text
   - **Generated** entries come from xorshift on 64 bits with the three shifts of the generator of 121 (`x ^= x << 13; x ^= x >> 7; x ^= x << 17`) and nothing else of that generator: it is started with the seed that the case names, its draws are taken in a fixed order, and “the next draw modulo m” is the whole draw modulo m.
   ```

14. The paragraph on case 10 under the table of the replacement, one sentence added (design review 1, F4). Old:

   ```text
   A read may end inside an entry that is being written; the bytes behind the last line feed are left out, as `read_after` does.
   ```

   New:

   ```text
   A read may end inside an entry that is being written; the bytes behind the last line feed are left out, as `read_after` does. A run that reaches the 400 000 entries with fewer than 2 000 reads has met the bound of the case, which is one of the scheduling of its two threads and not of the product, and the test says so; for this case the reference may keep a generated entry as its number and its length and make the bytes when it compares.
   ```

15. Case 22 (the contradiction with XC1). Old:

   ```text
   | 22 | `step` is `StepStart::new(RunId::new(T0, 7), StepKey::Step(StepId::new("s").unwrap()), 1, "true", "/w", "/x/attempt-1.result.json")` with `.env` of `PATH` = `/usr/bin:/bin` and `TOKEN` = `tok-123-not-real`, then `.log_cap(65_536)`, `.log_file("/x/attempt-1.log")`, `.mask(["tok-123-not-real"])`, `.log_cap(1_048_576)`, `.timeout(…)` and `.grace(…)` | `format!("{:?}")` and `format!("{:#?}")` of `step`; and `step.clone()` | It compiles: `log_cap` takes a `u64`, returns a `StepStart` and stands at any place among the other calls. Neither text holds `tok-123` or `/usr/bin`. `StepStart` is `Debug`, `Clone`, `Send` and `Sync` | CK2, CK7 | A |
   ```

   New:

   ```text
   | 22 | `step` is `StepStart::new(RunId::new(T0, 7), StepKey::Step(StepId::new("s").unwrap()), 1, "true", "/w", "/x/attempt-1.result.json")` with `.env` of `PATH` = `/usr/bin:/bin` and `TOKEN` = `tok-123-not-real`, then `.log_cap(65_536)`, `.log_file("/x/attempt-1.log")`, `.mask(["tok-123-not-real"])`, `.log_cap(1_048_576)` and `.grace(Duration::from_secs(10))`. The step is given no timeout (XC1), and it is given to nothing that could start it | `format!("{:?}")` and `format!("{:#?}")` of `step` and of `step.clone()` | It compiles: `log_cap` takes a `u64`, returns a `StepStart` and stands at any place among the other calls. None of the four texts holds `tok-123` or `/usr/bin`. `StepStart` is `Debug`, `Clone`, `Send` and `Sync` | CK2, CK7 | A |

   Case 22 gives its step no timeout. Design 1 listed `.timeout(…)` among the calls of this step, against XC1, which lets no test of this task set a timeout; design 2 took the call out, and the test of the case (`wrapper_log_cap_pure/step.rs`, written between the two) is the case as it stands here. The comment at the head of that file speaks of the text of design 1. `.grace(…)` stays: a grace alone asks for no signal, no rule of section 8 names it, and the step is never started. That `log_cap` stands next to `timeout` as next to the other calls (CK2) is held by reading, in case 55, and by no test, and it needs none: the two calls set two members of the builder that no code relates, the wrapper reads the cap only where it creates the log (CK6), and the frozen tests of 120 and 122 that set a timeout run unchanged on a build with the cap (case 63).
   ```

16. Case 52, one sentence (design review 1, F9). Old:

   ```text
   A read that gives fewer bytes than the range still has fails the drop and is not repeated without an end.
   ```

   New:

   ```text
   A read that gives fewer bytes than the range still has fails the drop with an error of the kind `UnexpectedEof` and is not repeated without an end.
   ```

17. Case 55, what is read (CK2 next to `timeout`, held by reading). Old:

   ```text
   | 55 | `command.rs` | `LogFile::with_cap` stands where
   ```

   New:

   ```text
   | 55 | `command.rs` and, for its last sentence, `document.rs` | `LogFile::with_cap` stands where
   ```

18. Case 55, one sentence added and CK2 in its checks (CK2 next to `timeout`, held by reading). Old:

   ```text
   Nothing of the cap or of a drop is written to any file but the log and its temporary file | CK6, CS1, CS4, CS5, CW5, CW7, CY7 | R |
   ```

   New:

   ```text
   Nothing of the cap or of a drop is written to any file but the log and its temporary file. In `document.rs`, `log_cap` sets the one member of the cap and reads or changes no other, and no other call of the builder reads or changes the cap: so it stands next to `timeout` as next to every other call, in any order | CK2, CK6, CS1, CS4, CS5, CW5, CW7, CY7 | R |
   ```

19. Case 59, the command (design review 1, F2, the same form). Old:

   ```text
   | 59 | `git diff main -- tasks/121-wrapper-logs/` |
   ```

   New:

   ```text
   | 59 | `git diff main...HEAD -- tasks/121-wrapper-logs/` |
   ```

20. Case 65, the command (case 72 runs it) (design review 1, F2). Old:

   ```text
   | 65 | `git diff --exit-code main -- crates/pero-wrapper/src/sequence.rs
   ```

   New:

   ```text
   | 65 | `git diff --exit-code main...HEAD -- crates/pero-wrapper/src/sequence.rs
   ```

21. Case 65, what is expected (design review 1, F2). Old:

   ```text
   No difference
   ```

   New:

   ```text
   No difference. The three dots compare with the commit at which the branch last took main, so a change that main got since then is not reported as one of this task
   ```

22. Case 66, the command (design review 1, F1). Old:

   ```text
   | 66 | `grep -rnE "std::thread\|spawn_blocking
   ```

   New:

   ```text
   | 66 | `grep -rn "std::thread\|spawn_blocking
   ```

23. Case 66, what is expected (design review 1, F1). Old:

   ```text
   Nothing outside `src/tests/`
   ```

   New:

   ```text
   Nothing outside `src/tests/`; on the tree at bb90e50 it prints six lines, all of them there. The command is run as this file has it, without `-E` and with a backslash in front of every bar, the form of case 129 of 121: with `-E` such a bar is a text to be found, and the command prints nothing on any tree
   ```

24. The table of statements, the row of CK2 (case 55 holds CK2 too). Old:

   ```text
   | CK2 | 22, 40 |
   ```

   New:

   ```text
   | CK2 | 22, 40, 55 |
   ```


**`docs/open-questions.md`**

25. The section `## 123-wrapper-log-cap`, its first paragraph (CA15). Old:

   ```text
   the numbers CA1 to CA14 are those of its section 13.
   ```

   New:

   ```text
   the numbers CA1 to CA15 are those of its section 13.
   ```

26. The same section, the last entry (design review 1, F5, F9 and its point 7; the contradiction of case 22). Old:

   ```text
   - **Not verified, for the main session:** nothing of the design was run on Linux. Two acceptance cases without a process and one with a real wrapper rest on the system refusing to open a folder for writing, and to rename a file onto a folder, with the error kind `IsADirectory`; on macOS both were run, for Linux both are taken from `open(2)` and `rename(2)` (specification, CU1).
   ```

   New:

   ```text
   Three entries in its place: the assumption CA15 (a drop runs in place and not on a blocking thread, with what was measured and what was not); the same point about Linux, now headed “Settled by design review 1 (its point 7)”, which names cases 13 and 14 and says that case 31 asserts no kind; and the question of the acceptance test author about case 22 with the decision of this iteration. Their full text is in the file.
   ```

### What was run, and what was not

Everything under `target/design2-123/` (ignored by git), each command under a time limit, output to files there.

- **`patch2.py`** and **`patch3.py`** made the changes: each old text had to stand exactly once in its file, or nothing was written. `notes2.py` appended this section.
- **`verify.py` of design 1**, again (output `verify.out`): the old texts of section 7.1 still stand once each in the specification of 121; all 67 statements of section 5 have a row in the table, and every row equals the “Checks” columns, with case 55 now among the cases of CK2.
- **The commands of cases 65 and 66**, taken out of `test-cases.md` as the file has them (`run_cases.py`, `case65.sh`, `case66.sh`): case 65 ends with 0 and prints nothing; case 66 prints six lines, all under `crates/pero-wrapper/src/tests/`. The command of case 66 as design 1 had it prints nothing (`grep-old.out`).
- **`wc -l`** over the two new test targets (`wc.out`): 3 163 lines in 14 files, 1 465 of them in the two `support.rs`.
- Read, not run: `tests/acceptance/tests/wrapper_log_cap_pure/step.rs` against the new text of case 22, and every line of the two targets that holds `timeout` or `grace`.
- Not run: any `cargo` command, any test, any `pero` process. Nothing was signalled, and nothing ran on Linux.

### Leftovers

- Processes: none; this iteration started only `python3`, `grep`, `git`, `wc` and `sh` for the two commands above, each of which ended by itself.
- Files: the scratch folder `target/design2-123/` in this worktree, ignored by git, with the scripts and outputs named above and `changes.md`. It can only be removed with `rm`, which this session does not run.

## Development 1

Developer, iteration 1, on the head 334cb1b. Two commits of code and text, cc692a0 and d31158f, and the commit of this section. Changed: five product files and six test files of `crates/pero-wrapper/src/`, `tasks/121-wrapper-logs/spec.md` (the six amendments) and this file. No file under `tests/acceptance/`, no manifest, no `Cargo.lock`, none of the files of CY1 and nothing of another crate was changed. No dependency was added. `docs/open-questions.md` was not changed: no assumption is new.

### What was built, and where

- **`logfile.rs`** (the whole of the cap). The three constants, `with_cap`, `cap`, the variant `LogFileError::Replace`; `create` is `with_cap` with the default. The handle is opened for reading and writing. `LogFile` holds its handle, the path, the temporary name and numbers: the cap, the length of the file, of its header and of its note, the bytes of the head and whether it is still open, the bytes and lines dropped so far, the number of entries behind the head that begin in front of `C − Q` and of those that begin at it or later, and the offset of the first of the latter. `append` checks all of its bytes first (CE1), then walks the entries: the ones that fit are written with one write, at the latest in front of a drop and at the end of the call; an entry that does not fit has its time read with `LogEntry::decode` (CE2) and causes the drop, in the order of CR1: open or empty the temporary file, write the header, copy the head, write the note, copy the tail, rename; then the handle of the replaced file is closed by the assignment of the new one. The copy is `FileExt::read_exact_at` through the handle of the value, in blocks of 65 536 bytes, so a short read is `UnexpectedEof` and nothing is sought. After a failure of the steps 2 to 4 the temporary file is removed when this call opened it; a name that could not be opened (a folder) is left. After any `Err` a flag makes every later call return `Append` without touching a file.
- **`document.rs`**: the member `log_cap: Option<u64>`, written only when it is set, and `StepStart::log_cap`, which sets this member and nothing else. The `Debug` text of the document shows the cap.
- **`capture.rs`**: `run` returns `Captured { shell, log_given_up }`. The capture already dropped its sink at the first failed append; `log_given_up` is exactly that. The log line of a failed append takes the source out of the third variant too; its words are unchanged. No new loop and no new wait.
- **`command.rs`**: `LogFile::with_cap` with the cap of the document or `DEFAULT_LOG_CAP`, at the place where `LogFile::create` stood. `supervise` now returns a private `Outcome` (the two times, `exit`, `stop`) and no longer a `StepResult`: the result can only be built once the capture has ended, because an append can fail after the shell was collected. `result(document, outcome, log_given_up)` is the one function that builds a `StepResult` and the one place that sets `log_stop`; every path on which no capture ran passes `false`. On the path of 121 H8 the error of the wait returns before any result is built (CS5).
- **`lib.rs`**: the exports of the three constants and the paragraph of CY9 in the place of the sentence on the interim.
- **`tasks/121-wrapper-logs/spec.md`**: the six amendments of section 7.1, made by a script (`target/dev1-123/amend.py`) that takes the pointer paragraph and the five pairs of old and new text out of the code blocks of section 7.1 itself, asks that every old text stands exactly once and no new text stands yet, and replaces. So the texts are word for word those of the specification. `grep -c "Text of 123"` gives 5.

### Unit cases

| Case | Test | File |
| --- | --- | --- |
| 40 | `the_cap_is_written_only_when_it_is_given_and_changes_nothing_else`. As design review 2, G2, proposed, it compares the whole document of a step with `.log_cap(65_536)` with the document without it and the one member more, and the same for the last of three calls among the other calls. No step of it has a timeout | `tests/document.rs` |
| 41 | `a_document_of_the_121_form_and_one_with_a_cap_are_steps`; also 18 446 744 073 709 551 616 and a list are rejected | `tests/document.rs` |
| 42 | `a_cap_is_taken_into_its_bounds`, `generated_entries_give_the_file_of_the_model_after_every_call` (caps 65 536 and 100 000, one and nine entries in a call, 1 500 entries each, against a model that keeps every entry in a list), `a_head_and_a_tail_of_several_blocks_are_copied_whole` (cap 1 048 576: head and tail above three blocks), `a_drop_replaces_the_file_and_leaves_the_replaced_one_as_it_was`, `bytes_that_are_no_entries_are_refused_with_invalid_input`; the test of 121 with `one` + line feed is unchanged | `tests/logfile.rs` |
| 43 | `a_drop_that_fails_is_a_replace_error_and_every_later_call_an_append_error` | `tests/logfile.rs` |
| 44 | The test of case 87 of 121 now also asserts that the capture reported the log as given up; `a_capture_whose_appends_all_succeed_reports_a_log_that_was_not_given_up` is the other half | `tests/capture.rs` |
| 45 | `the_result_names_a_log_that_was_given_up_and_nothing_else_changes` | `tests/document.rs` |
| 46 | The test of case 96 of 121 in `real` now also asserts `log_stop == None` | `tests/real.rs` |
| 47 | The test of case 99 of 121 (`the_types_of_the_log_keep_their_traits`) already asks for both; its comment names the case | `tests/types.rs` |
| 48 | `a_failed_drop_is_logged_once_with_the_path_and_the_step_and_no_output`, with the logger of `trace` | `tests/capture.rs` |

Unit tests of 120 to 122 that were adapted, none removed: the helpers `start` and `stopping` of `tests/capture.rs` and `Script::start` of `tests/sequence.rs` take the new return values of `capture::run` and of `supervise` and build the `StepResult` with `command::result`, as `run_with` does, so every assertion of those tests stands as it was. The scripted sink `Kept` gained two members (what the capture reported; whether its failure is a `Replace`).

### Departures from the specification

None in what the product does or in the interface. Three things a reviewer should know:

- **The error of a call after an error** (CE6) has a source of the kind `Other` with the text “the log was given up after an earlier error”. The specification leaves the kind open.
- **The path of 121 J2** (a listener cannot be installed) still calls `LogFile::create`, not `with_cap`: the file is created with its header and dropped at once, so the cap has no effect there. CK6 names the place of 121 G6, which is the other call.
- **A note that cannot be encoded** (`LogEncodeError::EmptyGap`, which CF7 rules out) would fail the drop as `Replace` with a source of the kind `InvalidData`, before the temporary file is touched. No panic stands in its place.

### Acceptance test defects

None. No frozen line was changed: `git diff --exit-code bb90e50 HEAD -- tests/acceptance/` prints nothing.

### What ran

Everything with a time limit, output in files under `target/dev1-123/`. The order of XC3 was kept: nothing that starts a wrapper ran before the three pure commands were green.

| What | Result | Times |
| --- | --- | --- |
| `cargo test -p pero-wrapper --lib -- --skip real::` (case 60) | 122 passed, 11 filtered out | 1, first of all |
| `cargo test -p pero-acceptance --test wrapper_logs_pure` (case 60) | 49 passed | 2 |
| `cargo test -p pero-acceptance --test wrapper_log_cap_pure` (case 60) | 22 passed, at the first run | 6, and once more inside the check |
| `cargo clippy -p pero-wrapper --all-targets -- -D warnings`, `cargo fmt --all -- --check` | clean | 1 |
| The 11 tests of `real::`, each alone under `perl -e 'alarm shift; exec @ARGV' 600 <test binary> --exact <name>` | 10 passed; one failed for a reason of the way it was run, below | 1 |
| `cargo test -p pero-wrapper` (case 61) | 133 passed | 1, and once more inside the check |
| The 7 tests of `wrapper_log_cap`, each alone under the same alarm, the looks of XC7 after each | 7 passed, nothing left | 1 |
| `cargo test -p pero-acceptance --test wrapper_log_cap` (case 62) | 7 passed | 5 in a row, and once more inside the check |
| `--test wrapper_logs`, `wrapper_run`, `wrapper_grace_group`, `state_logs`, `skeleton` (case 63) | 25, 22, 5, 67 and 43 passed | 1, and once more inside the check |
| Case 65, after the commits | ends with 0, prints nothing | 2 |
| Case 66, without `-E` | six lines, all under `src/tests/` | 1 |
| Case 67 | 5 | 1 |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | clean | 1 |
| `scripts/check.sh` (case 68) | green: 3 172 tests passed, the sum of 66 lines `test result: ok. N passed`, no line `FAILED`. Main has 3 132: the 29 frozen tests and 11 new unit tests | 1 |

So each of the 29 frozen tests passed at least seven times (the pure ones) or seven times (those with a wrapper: once alone, five times in a row, once in the check).

**The one failure, not of the product.** `tests::real::start_runs_the_executable_as_the_wrapper_and_hands_the_step_over` (case 65 of 120) asserts `std::env::var_os("CARGO_PKG_NAME").is_some()`, to show that the launcher does not pass the variable on. Started as a bare test binary, outside `cargo test`, the variable is not set and the assertion at `tests/real.rs:179` fails, after the wrapper stand-in of the test had ended with its code 7. Under `cargo test -p pero-wrapper` it passes, twice here. Nothing was left by it.

### What did not run

- **Nothing on Linux**, and no container. The Linux linter above compiles for Linux and runs nothing. The first run of the code on Linux is the pull request check.
- No measurement of the time of a drop in Rust (CU2, CU3 stay open); case 20 takes about a second in the debug build, inside the 7.5 seconds of the pure target.
- No mutant of the product.

### Leftovers

- **Processes: none.** The looks `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_log_cap`, `wrapper_logs-`, `wrapper_run-` and `wrapper_grace_group-` found nothing: after each test that ran alone, after the five runs, 30 seconds after the frozen targets, and 20 seconds after the check. Nothing was signalled by this session.
- **Files:** the scratch folder `target/dev1-123/` in this worktree, 448 KB, ignored by git: the logs of the runs above and the three scripts `amend.py`, `alone.sh` and `repeat.sh`. It can only be removed with `rm`, which this session does not run. The build output is in `target/` of the worktree.

## Development 2

Developer, iteration 2, on the head 64c9f6e, after code review 1 (changes requested; no fault found in the product code). **No product file was changed in this iteration**: the commit 2b3a95b changes `crates/pero-wrapper/src/tests/capture.rs`, `tests/document.rs` and `tests/logfile.rs` only, and the commit of this section changes this file. No `cfg(test)` switch was needed: every new failure is staged through the file system, in the temporary folder of one test.

### The findings

| Finding | What was done |
| --- | --- |
| F1 (a link at the temporary name is followed by a drop) | **Left to task 124-wrapper-links**, as the main session decided: the behaviour is specified (CL9, CR7) and merged (121 G1), and the product was not changed for it. CL9 and CR7 stand as written |
| F2 (P2), no test makes a drop fail while it copies | Closed by two tests, below. The test the review proposed is the one written: the file is cut through a second handle, the drop then reads short |
| F3 (P2), the exact bounds of the head and of the tail | Closed by two tests, below |
| F4 (P3), two cases of CS2 without an assertion | One line in each of the four tests of `tests/capture.rs` that the review names (cases 84, 85, 88 and 135 of 121): the capture reported a log that was not given up, for a stream cut off at the bound of 121 H3 and for one cut off after a read that failed |
| F5 (P3), frozen case 12 | Not changed: the test is frozen. For the acceptance test author if the target is opened again, as the review says |
| F6 (P3), `"log_cap": null` | The member is an `Option<u64>` with `serde(default)`, so `null` reads as an absent cap, which is then `DEFAULT_LOG_CAP`. That is the rule of `CLAUDE.md`, “Contracts”, for a field that may be absent (“`null` is an error in both forms [of a list], while for an `Option` it reads as absent”), and the members `timeout` and `log_file` of the same document read `null` the same way. Nothing writes such a document: the builder leaves the member out. Unit case 41 now asserts it. CK5 says “not a whole number in the range of 4.4 … fails the reading”; a word there for `null` is for the backlog of the designer, P3 |

### The new tests, and the fault each catches

The names of the faults are those of the table of code review 1. Each was seeded again here, one at a time, in `logfile.rs` only, by `target/dev2-123/mutate.py`, and run against `cargo test -p pero-wrapper --lib -- --skip real::` and nothing else; the source was put back with `git checkout -- crates/pero-wrapper/src/logfile.rs` after each, and `git status --short` and `git diff` were empty before anything else ran. The outputs are `target/dev2-123/fault-<name>.log`, each with the diff of its fault at its head.

| Test | Holds | Fails on |
| --- | --- | --- |
| `logfile::the_head_ends_exactly_at_a_quarter_of_the_cap` | CF4, point 2. Cap 65 536, entries of 1 024 bytes: a head of exactly 16 384 bytes (`gap=16384`); a first entry of 1 023 (head 16 383, 16 entries); a first entry of 1 025 (the 16th would end at 16 385: head of 15 entries, 15 361). Each file also equals the model | **L02** (`<` for `≤ Q`): 1 failed, 125 passed |
| `logfile::the_tail_begins_exactly_at_three_quarters_of_the_cap` | CF4, point 4. A first entry of 1 013 bytes and then 1 024 each puts the entry i at the offset 1 024·i: the entry 48 begins at 49 152 and is kept (note 32 768 bytes, 32 lines, and the bytes behind the note are the entries 48 and 49). With 1 012 it begins at 49 151 and is dropped (33 792 and 33; the tail begins with the entry 49). With 1 014 it begins at 49 153 and is kept | **L03** (`>` for `≥ T`): 1 failed, 125 passed |
| `logfile::a_copy_that_reads_short_fails_the_drop_and_leaves_the_log_and_no_temporary_file` | CR2, CE5, CE6, CR6, CY4. A log of 65 011 bytes is cut through a second handle to 60 000 bytes (inside the tail), 30 000 (between head and tail) and 5 000 (inside the head). The next entry does not fit: `Replace` with the kind `UnexpectedEof` and the path of the log; the bytes at the name of the log are those from before the call; no file has the temporary name and the folder holds only the log; the two later calls are `Append` and change nothing | **L26** (a short read is no error) and **L08** (rename before the copy of the tail) |
| `capture::a_drop_that_fails_in_its_copy_gives_the_log_up_and_the_result_says_so` | CS1, CS2, CS6, CE5 on the result path. The capture of 121 over a scripted source and a real `LogFile` with the cap 65 536; the source cuts the file to 30 000 bytes just before the read whose entry does not fit. The capture reports the log as given up, `command::result` built from that report has `log_stop: Some(WriteFailed)` with `exit`, `stop` and the times unchanged, the source is read to its end (71 reads), the log is the 30 000 bytes without a note, and its folder holds nothing else. No process, no sender, a `ManualClock` | **L26** and **L08** |

L26 and L08 each fail both tests: 2 failed, 124 passed. **L08 fails every time and not by chance**: the copy of the head succeeds and the copy of the tail then meets the end of the file, so with the rename in front of it the name of the log leads to the new file without its tail, and the comparison of the bytes fails. Nothing in it depends on a thread or on timing. Run five more times against the two tests alone (`fault-L08-repeat.log`): five times “0 passed; 2 failed”.

### What ran

Everything with a time limit, output in files under `target/dev2-123/`. The order of XC3 was kept: with a fault in the tree only the pure unit command ran; on the restored tree the three pure commands were green before anything started a wrapper.

| What | Result | Times |
| --- | --- | --- |
| `cargo test -p pero-wrapper --lib -- --skip real::` | 126 passed, 11 filtered out (122 before, 4 new) | 1 on the clean tree |
| The same with L02, L03, L26, L08 | fails as in the table | 1 each; L08 five times more on its two tests |
| `cargo clippy -p pero-wrapper --all-targets -- -D warnings`, `cargo fmt --all -- --check` | clean | 1 |
| `--test wrapper_logs_pure`, `--test wrapper_log_cap_pure` | 49 and 22 passed | 1, and once more inside the check |
| `cargo test -p pero-wrapper` | 137 passed | 1, and once more inside the check |
| `--test wrapper_log_cap` | 7 passed | 3 in a row, and once more inside the check |
| `--test wrapper_logs`, `wrapper_run`, `wrapper_grace_group`, `state_logs`, `skeleton` | 25, 22, 5, 67 and 43 passed | 1, and once more inside the check |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | clean | 1 |
| `scripts/check.sh` | green: 3 176 tests passed, the sum of 66 lines `test result: ok. N passed`, no line `FAILED` (3 172 in 66 before; 4 new unit tests) | 1 |
| `git diff --exit-code bb90e50 HEAD -- tests/acceptance/`, and case 65 | print nothing | after the commit |

No test that starts a wrapper is new, and the product is unchanged, so no wrapper test ran “for the first time”; each run above was under an alarm of at least ten minutes, with the looks of XC7 after it.

### What did not run

- Nothing on Linux by this session, and no container. The Linux linter compiles and runs nothing.
- No fault other than the four that survived review 1, and none outside `logfile.rs`.
- No fault against a target that starts a process.

### Leftovers

- **Processes: none.** The looks `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_log_cap`, `wrapper_logs-`, `wrapper_run-` and `wrapper_grace_group-` found nothing after the wrapper unit tests, after each of the three runs of `wrapper_log_cap`, after the frozen targets, and 30 seconds after the check. Nothing was signalled.
- **Files:** the scratch folder `target/dev2-123/` in this worktree, ignored by git: the logs above and the two scripts `mutate.py` and `wrappers.sh`. It can only be removed with `rm`, which this session does not run. `target/dev1-123/` is as it was.

## Publish

Attempt 1, on the head `cd31478`. No product code and no test was changed.

- `git fetch origin`, then `git merge origin/main` (`462ada2`): “Already up to date”, no merge commit.
- `scripts/check.sh`: green, “all checks passed”. 3 176 tests passed, the sum of 66 lines `test result: ok. N passed`; no line `FAILED`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `cargo build --workspace --locked`: clean.
- The freeze: `git diff --exit-code bb90e50 HEAD -- tests/acceptance/` prints nothing, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the 14 added files of `wrapper_log_cap/` and `wrapper_log_cap_pure/` and nothing else.
- Not run: nothing on x86_64 Linux; the Linux linter compiles and runs nothing. The first Linux run is the GitHub Actions check of the pull request.
- Leftovers: the scratch folder `target/publish-123/` in this worktree, ignored by git, with the outputs of the commands above and the body of the pull request. It can only be removed with `rm`, which this session does not run.
