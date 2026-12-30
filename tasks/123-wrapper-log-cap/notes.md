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
