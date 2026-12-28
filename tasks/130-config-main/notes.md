# 130-config-main: notes

## Design, iteration 2

Revised after `design-review-1.md`: `spec.md`, `test-cases.md`, and the section `## 130-config-main` of `docs/open-questions.md`. All ten findings are closed; none is left for the backlog. The points of the review that it found sound (2, 3, 4, 5, 8 and 9 of its answers) were not reopened.

### Changed statements and cases

No decision, statement, assumption or case of iteration 1 was removed or changed its number.

| What | Change | Finding |
| --- | --- | --- |
| O4 | New: the socket against the three roots | 1 |
| O2 | Changed: the socket may lie anywhere that O4 does not refuse | 1 |
| O3 | Changed: the client makes neither check | 1 |
| G1 | Changed: step 7 is the roots and then the socket; step 2 says that of several faults of the reader it is not fixed which one is reported | 1, 4 |
| V2 | Changed: a `..` component is refused | 3 |
| R2 | Changed: a `HOME` with `..` gives no home folder; every root and socket of a load is a path of V2 | 3 |
| O1 | Changed: the sentence about `..` is replaced; the comparison is exact up to links | 3 |
| F3 | Changed: the message of an unknown key starts with `unknown field`, in place of “contains” | 5 |
| G5 | Changed: the one line holds for every input, without the condition of iteration 1 | 6 |
| P5 | Changed: a folder is no longer `Read`; the order of the failures of reading | 7 |
| P6, P7 | New: the main file is a regular file, and at most `MAX_FILE_BYTES` bytes | 7 |
| G2, G4 | Changed: the one question about the kind of the file; no path makes a load wait or read without a bound | 7 |
| I2 | Changed: one clause, “as long as it keeps to the bound of P7” | 7 |
| R1 | Changed: one more sentence, the known limit that a variable cannot take a value away | 8 |
| Section 5.4 | New constant `MAX_FILE_BYTES` | 7 |
| Section 5.5 | New variants `ConfigError::NotAFile`, `FileTooLarge`, `SocketOverlap` and `ValueError::ParentComponent`; the rule for control characters in `{file}`, `{path}` and `{variable}` | 1, 3, 6, 7 |
| Decisions | New D23 to D26; D8, D9, D10, D13, D15, D19 and D20 got a sentence | 1, 2, 3, 6, 7, 8, and the decisions of the review |
| Assumptions | New A14 to A18; A7, A8 and A9 reworded | 1, 2, 3, 7, 8 |
| Section 3, section 10 | The start order is decided, not asked; the notes for other tasks are rewritten | 9, and the decisions of the review |
| Case 1 | Changed: the eighth constant | 7 |
| Case 3 | Changed: the texts of the four new variants, and three values with a control character | 1, 3, 6, 7 |
| Cases 6, 7 | Changed: `HOME=/h/./x y` in place of `/h/../x y`; `HOME=/h/../x` gives `NoHome` | 3 |
| Case 19 | Changed: the folder is `NotAFile` | 7 |
| Cases 21, 22, 25 | Changed: “starts with” in place of “contains” | 5 |
| Case 28 | Changed: values without `..` in a root, and a socket that is not `/` | 1, 3 |
| Case 41 | Changed: the socket `/s`, which is the spaces root, is gone; six sockets that are accepted | 1 |
| Case 42 | Changed: the two loads with `..` are `Value` errors; a fourth load with a socket behind a link | 1, 3 |
| Case 64 | Changed: the one question about the kind of the main file is allowed | 7 |
| Cases 68, 69 | New: the socket that is refused; the order with O1 and the client | 1 |
| Case 70 | New: `..` in a path and in `HOME` | 3 |
| Cases 71, 72, 73, 75 | New: not a regular file; a named pipe; the size bound; the review of the reading code | 7 |
| Case 74 | New: control characters in the path of the main file and in the name of a variable | 6 |
| Conventions | New: one fault of the reader in a file; paths that never end; `with` | 4, 7, 1 |

### Findings

1. **P2, the socket in the roots. Closed, with one thing more than the review asked.** New statement O4, decision D23, assumption A14 (in `docs/open-questions.md` too), variant `ConfigError::SocketOverlap`, G1 step 7, and O2 and O3 reworded. `Config::load` refuses a socket that is one of the three roots, lies inside the spaces root or the apps root, or holds a root; a socket inside the data root is accepted, and a default socket is never refused. Case 41 lost its socket `/s`; cases 68 and 69 are new, and case 42 got a load. The addition to the reviewer’s way out is “holds a root”, for example the socket `/srv/pero` with the data root `/srv/pero/data`. The reason: it is the same mistake as a socket that is a root, seen from the other side; it can never work, because one path would be a socket file and a folder; and the comparison of O1 finds it for nothing. No setting that can work is refused by it.
2. **P3, the departure from “Errors”. Closed.** Assumption A17, in section 11 of the specification and in `docs/open-questions.md`, worded as 013 worded its exception for `ApiError`; one sentence in D15.
3. **P3, `..` and links. Closed; the refusal was taken.** A root and the socket with a `..` component are refused (`ValueError::ParentComponent`, V2), and a `HOME` with one gives no home folder (R2): decision D24, assumption A15, A7 and A8 reworded. The texts cannot be normalized, because with a link `x/..` does not lead where it seems to; without `..` the comparison of O1 and O4 is exact for every overlap that no link hides. Links are passed on: the note for 300 asks for the comparison of the canonical paths when the daemon starts, and the note for 131 says that the rules of “The roots” hold for a space with an explicit path and for an apps root of a space. Cases 6, 7, 28 and 42 changed, and case 70 is new. The `PATH` of steps may hold `..`: it is not compared with anything.
4. **P3, which of several faults. Closed.** One sentence in step 2 of G1, and a convention of the test cases.
5. **P3, “contains” or “starts with”. Closed.** “Starts with” in F3 and in cases 21, 22 and 25; section 7 already said so. The prototype confirmed it for all nine keys of these cases, the table `[tokens]` and the key in quotes included.
6. **P3, the one-line rule. Closed by the replacement, not by `{:?}`.** In a message, `{file}`, the `{path}` of `FilePathNotUtf8` and the `{variable}` of `UnknownVariable` are written with every control character replaced by U+FFFD; the fields keep the texts as they were given (section 5.5). G5 lost its condition. `{:?}` would have put every path of every message into quotes and changed the frozen texts of the 020 kind (`cannot read the configuration file <path>`); U+FFFD is the character that these fields already use for a sequence that is not UTF-8. Cases 3 and 74.
7. **P3, the main file has no bound. Closed, for both halves of the finding.** P6: the main file is a regular file, and a load asks for its kind before it opens it, because the open itself waits on a named pipe; a folder, a device, a pipe and a socket are `ConfigError::NotAFile`. P7: a load reads at most `MAX_FILE_BYTES + 1` bytes, and a larger file is `ConfigError::FileTooLarge`. Decision D25, assumption A16, P5, G2, G4 and I2 changed. The price is recorded in A16: `--config /dev/null` and a process substitution of the shell are refused. Cases 1, 3, 19 and 64 changed; cases 71, 72, 73 and 75 are new. The tests are safe against a load that does not keep the rule: none names `/dev/zero`, the device is `/dev/null`, and the pipe of case 72 is waited for with the watchdog of `wait_for`.
8. **P3, the retention settings. Closed by two sentences, with no change of behaviour.** A variable cannot remove a rule that the main file sets: stated as a known limit in R1, D13 and A9. A value that means “none” was not introduced: it would be a new text to freeze for a case that taking the key out of the file covers. The log file of the daemon on macOS: assumption A18 says that no setting of this task bounds it, and the note for 230 and 231 and the note for 232 give the bound to 230 and the name to 232.
9. **P3, the notes. Closed, all five sentences.** The names that the frozen tests use as unknown are now in a note for every later task of this crate, with the keys and variable names with control characters added. The note for 300 defines `--config` as a global option, accepted before and after the command, and the note for 232 writes it before the command. The note for 300 says what a client does with `ClientConfig::log_level()` and how 020 M5 reads at `debug`. It says that `pero wrapper` loads nothing. And it says that the test with a `HOME` in a temporary folder takes the folder from `/tmp` when the socket path would pass 100 bytes, and that the mode of the folder of the data root is fixed by 110 and 300.
10. **P3, the strict choices for the person. Closed.** A fourth note for the person in `docs/open-questions.md` (A5, A6), and a fifth for the roots without `HOME` (A2), which the review lists under “For the person”.

### Decisions of the review that were taken over

- The default of the socket stays `<data root>/pero.sock`. Section 3 and the notes for 150 and 300: the daemon creates the folder of the data root, with nothing in it, and then binds; the unit cases 71 and 82 of 020 move with 300.
- The access keys go to 133-config-access. Decision D26: this task keeps no place free; until 133 such a key is unknown and refused, because a name that is accepted and ignored would let a person write an access rule that nothing enforces. The note for 133 says what it changes, and the note for 140 that it takes the mapping as a value.
- `pero prune` as a step goes to 230 with 231. Nothing changed in 130. The note for 230 and 231 names the values and their form: `Config::data_root()` as written, `keep_logs()` and `keep_runs()` as `Option<Duration>` with `to_string()` and `from_str` as the text form, `max_size_bytes()` or `max_size_mb()` in decimal digits, and no variable for a rule that is `None`.

### What was checked, and how

The prototype of iteration 1, `target/design-probe-130/`, was brought up to this specification: the three new `ConfigError` variants, `ParentComponent`, the question about the kind of the file, the bounded read, the check of O4, and the replacement of control characters in messages. Its tests of iteration 1 were changed where a case changed (6, 7, 19, 28, 41, 42), and a file `tests/iter2.rs` with 12 tests holds the new cases. On 2026-12-28, on macOS 27.3 with the toolchain 1.101.0, all 34 tests passed: 14, 6, 12 and 2. Every expected value of the changed and the new cases of kind A comes from these runs.

- The run that reads `/dev/zero` and the run with the named pipe had a time limit of 30 seconds for the whole test binary. The read of `/dev/zero` goes through the bound and stops after 1 048 577 bytes; the test of the pipe waits at most 3 seconds for the thread that loads. Both ended at once.
- 016 is on main now. Its specification was read there: `StepLoad::limit` is a `u32`, so decision D12 stands, and the open point of iteration 1 is closed.
- Seen in these runs: the question about the kind does not wait on a named pipe; a text of exactly 1 048 576 bytes with one comment line of a megabyte is read; a path with a NUL gives `Read` with a cause of one line; of two faults of the reader, `zzz = 1` before `socket = 5` and `zzz = 1` before `aaa = 1`, the reader reports the second line, which is why G1 fixes nothing there.

### What was not checked

- Nothing ran on Linux. `mkfifo` and `/dev/null` exist there, and the crate still has no code that differs by system; case 72 first runs on Linux in GitHub Actions.
- Case 72 was run with `recv_timeout` in place of `wait_for`: the prototype does not depend on the acceptance crate.
- `scripts/check.sh` was not run: this step changes no code.
- Cases of kind U, C and R were not run.

### Scratch files and leftovers

- `target/design-probe-130/` in the task worktree: the prototype, 132 KB of sources after `cargo clean` there. `target/review-probe-130/` is the scratch crate of design review 1 and was not touched. Both are under `target/`, ignored by git, and go with the next `cargo clean` in the worktree.
- Only `rm` can remove these two, so they stay: `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/probe130/` with its two small files, left by iteration 1 and listed below; and six small Python scripts of this iteration, with which the three documents were edited, in the scratch folder of the session, `/private/tmp/claude-502/s/192299795534/scratchpad/` (`spec_edit_1.py`, `spec_edit_2.py`, `spec_edit_3.py`, `oq_edit.py`, `tc_edit.py`, `notes_edit.py`). They hold text of the specification only. The system clears both folders by itself.
- The tests of the prototype wrote into temporary folders of `tempfile` and removed them; nothing else was left outside the worktree.

## Design review 2: scratch files and leftovers

Written by the design reviewer; the review itself is `design-review-2.md`.

- `target/review2-probe-130/` in the task worktree: the scratch crate of design review 2, 40 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. The build output of `target/design-probe-130/`, which the review built again to run its 34 tests, was removed with `cargo clean` in that folder; its sources were not touched.
- Only `rm` can remove these three, so they stay: `/private/tmp/claude-502/s/192299795534/scratchpad/spec1.md` and `/private/tmp/claude-502/s/192299795534/scratchpad/tc1.md`, the specification and the test cases of iteration 1 as `git show` wrote them, and `/private/tmp/claude-502/s/192299795534/scratchpad/t0.txt`, one number. The system clears that folder by itself.
- The tests of the scratch crate wrote into temporary folders of `tempfile` and removed them, the named pipe of the run of case 72 included; nothing else was left outside the worktree.

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 130-config-main` of `docs/open-questions.md`, with the assumptions A1 to A13, two questions that are passed on (the access keys, and how `pero prune` finds its settings as a step) and three notes for the person (no usual place for the main file, no retention by default, the default place of the socket).

No split. Nothing is needed from a contracts task.

### What was checked, and where

Everything below ran on 2026-12-28 on macOS 27.3 on Apple silicon, with the pinned toolchain 1.101.0, in a throwaway crate: a prototype of the interface of section 5 of the specification, and the test cases of kind A written out as tests. The prototype depends on `pero-contracts`, `serde`, `thiserror` and `toml` with the features of the workspace list, and on `tempfile` for its tests.

- 22 tests, all passed on the last run: 14 that hold the cases 5 to 54, 2 for the bounds and the exact texts of every error (cases 2 and 3), and 6 added while the test cases were written (the one-line chains of case 52, the name that is not UTF-8 of case 33, the lines of case 54, the link of case 42, both loads with the same arguments for case 46, and a print of what the TOML reader says about a byte order mark, a key in quotes and a setting written as a table).
- The scan of case 55 was run with `grep` over the source of the prototype and found nothing.
- Every expected value of kind A in `test-cases.md` comes from these runs. The cases of kind U, C and R were not run: they are about private functions, the manifest and the diff of the developer.

What the prototype taught, which is now in the specification:

- `toml::de::Error` prints a drawing of several lines; its `message()` is one line, and `span()` gives the place. So `ConfigError::File` keeps a line, a column and the message, and has no `#[source]` (decision D15).
- `toml::Spanned<T>` works together with `#[serde(deny_unknown_fields)]`, so a value that this crate refuses can be reported with its place, by the same `ValueError` as a value of a variable.
- An unknown key, a value of the wrong type and a key that comes twice all carry a place. A setting that is written as a table is reported at line 1, column 1, so statement F3 fixes no place for it.
- A byte order mark is accepted by the reader, and the column of a later fault then counts it; statement F1 fixes nothing for such a file.
- An integer beyond 64 bits is refused by the reader, as a wrong type. Statement F4 leaves the variant open.
- The first default of the socket, `pero.sock` in `<home>/.pero`, would have asked the daemon to create a folder outside the data root. The default is now in the data root; what that asks of the start of the daemon is in section 3 of the specification and is reported to the main session as a finding against statement D2 of 020.

### What was not checked

- Nothing ran on Linux. The design has no code that differs by system, and the acceptance tests compare no text that the system writes.
- `scripts/check.sh` was not run: this step changes no code.
- The specification of 016, which is not on main yet, was read in its worktree. `StepLoad::limit` is a `u32` there; if that changes in its code review, decision D12 is to be looked at again.

### Scratch files

- `target/design-probe-130/` in the task worktree: the throwaway crate, 108 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. It is not the implementation: the developer writes the crate from `spec.md`.

### Leftover that only `rm` can remove

- `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/probe130/`, in the system temp directory, with the two files `pero.toml` (55 bytes) and `bad.toml` (3 bytes). The first run of the prototype wrote them there by a fixed name and not through `tempfile`. They hold test settings only. The system clears that directory by itself in time; until then the folder stays.
