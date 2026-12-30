# 135-config-secrets-open: notes

## Design, iteration 1

This section is as iteration 1 wrote it, but for this paragraph. Iteration 2 moved section 10 of the specification and the cases 101 to 116 into `draft-136.md`; where this section names them, read that file. What holds now is under “Design 2” below.

Written: `spec.md`, `test-cases.md`, this file, and the section `## 135-config-secrets-open` of `docs/open-questions.md`. Nothing else was changed, and no production code and no test was written.

### The split

The task is split in two (specification, section 2). This folder specifies part 1 in full, and part 2 as section 10 of the specification with the cases 101 to 116.

| Part | Id | Crate | Depends on |
| --- | --- | --- | --- |
| 1 | `135-config-secrets-open`, this task, with its id, folder and branch | `pero-platform` | Nothing that is not merged |
| 2 | `136-config-open`, proposed | `pero-config` | 135 |

`300-assembly` then depends on 136. `115-state-log-open` depends on 135 alone. `018-platform-mode-nofollow` shares no code with 135 and runs after it.

### What was read

`docs/concept.md` (“Layout on disk and configuration”, “Spaces and sources”, “Platforms”, “Access to spaces”, “Secrets”), `CLAUDE.md`, the task folders of 132, 134, 014 and 017 in full, code review 1 of 133, section 12 of 112, the board as `git show board:tasks/board.md`, the code of `crates/pero-platform` and of `crates/pero-config` (`secrets.rs`, `sources.rs`, `file.rs`, `error.rs`), and the frozen targets `config_secrets`, `config_sources` and `platform`.

Three things that the reading settled and that are easy to get wrong:

- `libc` is already a dependency of `pero-platform`, and the frozen case 76 of 014 fixes the manifest of the crate. Part 1 adds nothing to it.
- No frozen test holds the manifest or the dependency tree of `pero-config`. The cases that do are commands of the integration tester (132 case 69, 133 case 50, 134 case 65). So the new dependency of part 2 breaks no frozen file.
- Eleven frozen cases of 134 call `WorkflowFile::read`, not the seven that the notes of 134 name: 24, 28, 33, 34, 35, 37, 39, 40, 41, 42 and 60. None changes what it expects (specification, 10.4).

### The prototype

A scratch package under `target/design1-135/proto/`, not a member of the workspace and not committed. It holds the function of the specification, `open_regular`, as section 8 binds its shape, and a wrong variant that looks at the path and then opens it, as 132 and 134 do today. It worked only in temporary folders that it made and removed itself; outside them it opened `/dev/null` and `/bin/sh` for reading and read no byte of them. Every run was started under `perl -e 'alarm shift; exec @ARGV'`. It ran on macOS only (Darwin 27.3, arm64, an ordinary user, the machine under load) and was compiled, not run, for `x86_64-unknown-linux-gnu` with `cargo check --target`.

What it showed, all on macOS:

| Question | Answer |
| --- | --- |
| The numbers of the flags | `O_NONBLOCK` `0x4`, `O_NOCTTY` `0x20000`, `O_NOFOLLOW` `0x100`. In `libc` for Linux: `0x800`, `0x100`, and `0x20000` on x86-64 or `0x8000` on ARM |
| A named pipe without a writer | The open returns at once (65 µs); the handle is a named pipe |
| A named pipe and a folder with the mode `0o000` | The open fails with `PermissionDenied`; the question about the path names the kind |
| A folder, `/dev/null`, a link to `/dev/null` | They can be opened for reading; the handle says folder and device |
| A Unix socket | The open fails with the error number 102, which `std` calls `Unsupported`; the question about the path names the socket |
| A link at the last component with `O_NOFOLLOW` | The open fails with the error number 62, also for a link that leads nowhere and for a circle; the question that follows no link names the link |
| A link in a folder above, with `O_NOFOLLOW` | Followed; the file is opened |
| A link in a circle, links followed | The error number 62 |
| A path through a regular file | `NotADirectory` |
| A file with the mode `0o000`, `0o200` or `0o044` | `PermissionDenied` |
| The modes `0o4600` and `0o1600` | Kept by the volume and reported with all twelve bits |
| The path given to another file, or removed, after the open | The values and the bytes stay those of the opened file |
| The file grown, cut or given another mode after the open | `size()` and `mode()` stay; a read gets what the file holds then |
| `/bin/sh` | A regular file of the user 0 with the mode `0755` |
| The cost of one read of 100 bytes | 14.9 µs with the new open, 15.7 µs with the look and the open |
| Two files swapped under one name, by a symbolic link and a rename, 50 000 calls | The new open: 0 mixed answers, against 6 252 swaps. The look and the open: 901 mixed answers, the first at call 51, against 7 110 swaps |
| A file and a named pipe swapped under one name, 50 000 calls | The new open: every call returned, against 6 172 swaps. The look and the open: the reader hung in `open` after 1 476 calls |
| The same two swaps by a hard link and a rename | 0 mixed against 196 mixed (the first at call 704); every call returned against a reader that hung after 1 066 calls |

One thing that the prototype taught for the tests: a rename between two names that are hard links of one file does nothing and leaves the first name in place. The swap of the test cases uses a new symbolic link for every step, where this cannot happen.

What it did not show: anything on Linux, and anything as the user 0.

### For the roles that follow

- **Design review.** The four entries “For the person” of `docs/open-questions.md` are the decisions that a person may want to take differently; each is built so that striking it touches little: the owner check (CD3), the open of an entry that is no regular file (A1), `LastLink::Refuse` (D8), the split.
- **Acceptance test author of 135.** The target is `tests/acceptance/tests/platform_open/`; nothing changes in `tests/acceptance/Cargo.toml`. The helpers of the frozen targets `config_secrets` (`named_pipe`, the thread of case 24) and `config_sources` (`on_a_thread`, `mode_until_dropped`) show the forms that the conventions of `test-cases.md` ask for; they cannot be shared, so the new target writes its own.
- **Developer of 135.** Section 8 of the specification binds the private shape. The word `unsafe` may not stand in `src/open.rs`, in a comment either (R2, case 26).

### Left under `target/`

All of it is ignored by git. Nothing of it can be removed with the commands that `CLAUDE.md` lists without removing the build output of the whole worktree, so it stays for the person:

- `target/design1-135/board.md`: a copy of the board, read with `git show`.
- `target/design1-135/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/bin/more.rs`. Its build output was removed with `cargo clean` in that folder.
- `target/design1-135/proto-out.txt`, `proto-out-symlink.txt`, `proto-out-more.txt`: the answers of the three runs.
- `target/design1-135/proto-build.txt`, `proto-build-more.txt`, `proto-check-linux.txt`, `proto-run.txt`, `proto-run-symlink.txt`, `proto-run-more.txt`: the output of the builds and of the runs.

No temporary folder of the prototype is left in the system temp directory: each run removed its own, and a search for them found none.

## Design 2

Design iteration 2, on `design-review-1.md` (changes requested: 0 P0, 0 P1, 2 P2, 9 P3). Written: `spec.md`, `test-cases.md`, the new file `draft-136.md`, this section, and the section `## 135-config-secrets-open` of `docs/open-questions.md`. Nothing else was changed, and no production code and no test was written. No decision of the design changed: the interface of section 4 is the same, but for two documentation comments.

### The findings

| # | Level | What was done | Where |
| --- | --- | --- | --- |
| 1 | P2 | Taken as (a): `LastLink::Refuse` stays, and one case of kind A, 43, holds L2 under a swap against “a look that follows no link, then an open that follows”. The name is in turn the file `y` itself, by a hard link, and a symbolic link to `x`; three answers are allowed, the third is the `Io` with the number of a link in a circle; a floor of its own, 2 000 moves. No reason against (a) was found. Its probe is below | `spec.md`: K5, L2, D8, section 7 (point 3, the paragraph after it, the table), section 14. `test-cases.md`: case 43, the convention “The swap”, the coverage rows of L2, K5, O2, O3, O7 and V4, the count |
| 2 | P2 | `spec.md` and `test-cases.md` hold the task 135 alone. Section 10, the cases 101 to 116 with their conventions, coverage rows and count, and the assumptions A7 to A12 are in `draft-136.md`, moved byte for byte and headed as a draft that is no specification. The notes of the review for 136 are a list at its top. Nothing of 136 was designed again | `draft-136.md`. `spec.md`: the head, section 1, section 2 (table and last bullet), section 10 (now ten lines on what 135 gives the callers), section 11, section 13, section 15. `test-cases.md`: the head, kind A, the rule on T5, the count |
| 3 | P3 | Taken. W1 names the section of `docs/open-questions.md`. The cases 34 and 35 search only the lines that the task adds below `crates/pero-platform/src`, and the third text is `cfg(target_os`. W2 and R1 say the same to the developer | W1, W2, R1; cases 34, 35 |
| 4 | P3 | Taken, and settled by a probe. Floors of 3 000 moves (24, 25) and 2 000 (43). The reader must have seen both entries before it ends; a round ends at the first answer that is not allowed; a failing round names the numbers of the reader. Section 7 says what one processor and what a load do to a round. See “The swap rule” below | Section 7 (“What the count shows”); the convention “The swap”; case 39 |
| 5 | P3 | Taken, in the accepted form. As the user id 0 the cases 6, 22 and 23 write a line directly to `std::io::stderr()` that names what was not checked, and then check what their row names. The cases 11 and 12 (b) do the same: as that user they get their answer from the handle and not from the question of O7, which the review did not list. K4 is reworded. T5 says where the verdict is given: by a run of an ordinary user, which every run of this loop is, on both systems | K4, T5, section 14; the convention `as_user_0`, the cases 6, 11, 12, 22, 23, the head, “What only one system can check” |
| 6 | P3 | Taken. (a) N1 says what is asked of the system and what the tests show; D4 and D12 no longer promise more. (b) H5 is new, beside H4: the mode is of the moment of the question, and it means something only together with the owner. C1, D7 and the documentation of `mode()` say so | N1, D4, D12, H4, H5, C1, D7, section 4, W5; cases 30 and 36 |
| 7 | P3 | Taken, and with cases, though the review asked for none: three rows in K1, a sentence in L2, a clause in E2. The cases 15, 16, 20 and 21 make the calls, so every row of K1 has a case. The answers are those of the probe of the review on macOS; for Linux they are in section 14 | K1, L2, E2; cases 15, 16, 20, 21; the convention on comparing a path by its bytes |
| 8 | P3 | Taken. N2, O4 and O8 name case 30; O3 names the three swap cases by number and case 30 by reading; the row of K1 names case 3 too | “Coverage” |
| 9 | P3 | Taken. The note for 115 says that a folder or a named pipe at the place of a log is opened for a moment, which changes the words of 112 D12 and FI1 and meets a frozen test name of `state_logs`, and that only `NotFound` may be taken as “missing” | Section 11 |
| 10 | P3 | Taken. The first known limit names the writer of a named pipe that is ended by a broken pipe, the serial line, the rewinding tape and the watchdog device. The entry for the person has the same | Section 12; `docs/open-questions.md` |
| 11 | P3 | Taken. Section 14 has the table of the review, the rows that iteration 2 adds, and a second table of what no run has shown on either system: the user 0, N1 beyond the named pipe, H5, `Other` | Section 14 |

No finding was left. Two remarks of the review that are no findings were taken as well: a failed open of an entry that is not a regular file hides its cause (section 12), and `owner()` stays whatever the person decides (section 10).

### The swap rule (finding 4)

The rule is in the convention “The swap” of `test-cases.md`. Three choices in it are mine and not the words of the review:

- **“Seen both” ends a round; it is not a check after the round.** The review asked that a round in which the reader never saw one of the two answers fails. As a check after the round that can fail a correct function: on a machine where the two threads do not run at the same time, the reader sees the name only as the swapper left it when it lost the processor, and in case 43 the name is the file itself for a small part of the time. So the reader goes on until it has seen both. A round that never does is ended by the watchdog, and the output then says that the swap was not seen. For a correct function this cannot make a round fail, and in the probe it made none longer: of 180 rounds of the function of the specification with this rule, alone and under load, none went on after the floors.
- **The floor of calls stays at 20 000.** A floor of 10 000 was measured, because it halves a round under load (at most 5.1 s against 8.9 s). It is not taken: the shape that only case 25 fails, the read of 134 as it is today, was then held as late as call 10 546 under load, at the edge of a round.
- **No lock keeps the three cases apart.** In one process at the same time a round took 1.0 to 1.1 s, against 0.5 to 0.7 s one after the other. A lock would add code to a frozen target for no measured gain.

### The probe

A scratch package under `target/design2-135/probe/`, not a member of the workspace and not committed. It holds the function of the specification as section 8 binds it, six wrong shapes, and the round of the convention with its floors as arguments. It started from the probe of the review (`target/dr1-135/probe/`). macOS (Darwin 27.3, arm64, 12 processors), an ordinary user, the development profile, the machine under other load as well. Every temporary folder was made by the run below `target/design2-135/tmp/` and removed by its own `TempDir`. Nothing outside them was created or opened: no device, no socket, no signal, no path from an argument. Every run was started under `perl -e 'alarm shift; exec @ARGV'`; none reached its limit, and `pgrep` found no process afterwards. A round whose reader made no call for 5 seconds was taken as held in `open`. The probe counted through a whole round; a test ends at the first answer that is not allowed. Nothing ran on Linux or as the user 0.

With the rule of the test cases (20 000 calls; 3 000 moves, in case 43 2 000; both entries seen):

| Function | Case | Alone | Under load |
| --- | --- | --- | --- |
| The specification | 24 | 20 rounds, 0 answers that are not allowed; slowest round 0.46 s; 3 364 to 3 520 moves | 30 rounds, 0; slowest 8.9 s; 5 542 to 6 294 moves |
| The specification | 25 | 20 rounds, 0; 0.46 s; 3 466 to 3 532 moves | 30 rounds, 0; 8.8 s |
| The specification, `Refuse` | 43 | 20 rounds, 0; 0.69 s; up to 254 151 calls in a round; the file seen at least 2 312 times in a round; the third answer 7 393 times in 4.96 million calls | 30 rounds, 0; 4.7 s |
| A look, then an open that waits (132 today) | 24 | Failed in 20 of 20; at least 357 not allowed in a round | – |
| The same | 25 | Held in 8 of 8, after 3 to 1 137 calls | – |
| A look, an open that waits, then the handle (134 today) | 24 | Passed in 20 of 20, as expected | – |
| The same | 25 | Held in 8 of 8, after 74 to 1 646 calls | Held in 30 of 30, after 60 to 11 865 calls |
| A look, then an open that does not wait | 24 | 20 of 20; at least 383 | – |
| The same | 25 | 20 of 20; at least 143 | 36 of 36; at least 37 |
| An open that does not wait, then the path is asked | 24 | 20 of 20; at least 2 757 | – |
| The same | 25 | 20 of 20; at least 1 364 | – |
| `Refuse`: a look that follows no link, then an open that follows (112 today) | 43 | 20 of 20; at least 41; every one an `Ok` with the bytes of `x` | 36 of 36; at least 21 |
| `Refuse`: an open that follows, then a look that follows no link | 43 | 20 of 20; at least 715 | – |

“Under load” is 18 copies at once (36 busy threads, load average 20 to 32): for the function of the specification six copies of each case, five rounds each; for the wrong shapes six copies of each of three shapes.

Other runs: with a floor of 10 000 calls the function of the specification took at most 5.1 s a round under load (216 rounds, 156 of them under load, 0 not allowed), and under load the read of 134 today was held in 18 of 18 rounds, after 4 to 10 546 calls. The three cases at once in one process, 10 rounds each with the rule of the test cases: at most 1.1 s a round, 0 not allowed.

### What is changed and what is byte for byte as at 551668c

The three moved blocks and the two moved lines. Each command prints nothing:

```sh
T=tasks/135-config-secrets-open
diff <(git show 551668c:$T/spec.md | sed -n '277,406p') <(sed -n '44,173p' $T/draft-136.md)
diff <(git show 551668c:$T/spec.md | sed -n '437,442p') <(sed -n '179,184p' $T/draft-136.md)
diff <(git show 551668c:$T/test-cases.md | sed -n '149,168p') <(sed -n '190,209p' $T/draft-136.md)
diff <(git show 551668c:$T/test-cases.md | sed -n '213,227p') <(sed -n '217,231p' $T/draft-136.md)
diff <(git show 551668c:$T/test-cases.md | sed -n '233p') <(sed -n '235p' $T/draft-136.md)
```

Everything else is shown by `git diff 551668c HEAD -- $T/spec.md $T/test-cases.md $T/notes.md docs/open-questions.md`. Block by block:

`draft-136.md`, new:

| Lines | What |
| --- | --- |
| 1 to 43 | New: the head, how to read the moved text, the notes of the review for the designer of 136, what 135 gives the callers |
| 44 to 173 | `spec.md` at 551668c, lines 277 to 406: 10.1 to 10.8 |
| 174 to 178, 185 to 189, 210 to 216, 232 to 234 | New: four headings, each with a sentence that names its source |
| 179 to 184 | `spec.md` at 551668c, lines 437 to 442: A7 to A12 |
| 190 to 209 | `test-cases.md` at 551668c, lines 149 to 168: the conventions and the cases 101 to 116 |
| 217 to 231 | `test-cases.md` at 551668c, lines 213 to 227: the coverage rows of CS, CW and CD |
| 235 | `test-cases.md` at 551668c, line 233: the count |

Not moved, and gone: the heading of section 10 and its first sentence (`spec.md`, lines 273 and 275), and the heading “Part 2: the cases of 136-config-open” (`test-cases.md`, line 147).

`spec.md`:

| Block | Changed | As at 551668c |
| --- | --- | --- |
| Head | Both paragraphs | The title |
| 1. Scope | Three lines: “(part 1)” is gone; the callers are the task 136; 115 is a waiting task | The rest |
| 2. Split | The first paragraph (its last sentence), the row of 136, the bullets on 115, on the id and on the draft | The row of 135, the bullets on 300 and on 018 |
| 3. Decisions | D2 (one sentence added), D4 (the title), D7, D8 (three sentences added), D12, D13 (“the callers in `pero-config`”) | D1, D3, D5, D6, D9, D10, D11, D14, D15 |
| 4. Interface | The documentation comments of `mode()` and of `size()` | Every signature, every type, every other comment, the sentence after the code |
| 5. Behaviour | K1 (three rows added, one widened), K4, K5, L2, H4, H5 (new), N1, E2, W1, W2, W5 | O1 to O9, the other rows of K1, K2, K3, L1, L3, V1 to V5, H1 to H3, N2, N3, E1, E3, E4, W3, W4 |
| 6. What a caller may rely on | C1 | C2, C3, C4 |
| 7. How it is tested | Point 3, the paragraph after it, “What the count shows” (new, with its table and three bullets), T5 | The first two paragraphs, the points 1 and 2, T1 to T4, T6, T7 |
| 8. The crate | R1 (one sentence added) | The table, R2 to R5 |
| 9. Dependencies | Nothing | All of it |
| 10 | Replaced: what 135 gives the callers, in ten lines. The old section is in the draft | – |
| 11. Notes for other tasks | 136, 115, 232 and 302, 300 | 018, “open beneath”, the backlog of `pero-config` |
| 12. Known limits | The first limit, a new one on a failed open, the limit on the kind in an error, “the callers in `pero-config`” in the last | The volume that hangs, the lease, `Other` |
| 13. Assumptions | The first paragraph, A1 (“the function asks nothing”), A7 to A12 moved | A2 to A6, A13 |
| 14. Unverified | The first paragraph, five rows changed and four added, the second table (new) | The rows on the socket, on the set-user-id bit and on `/bin/sh` |
| 15. Files and size | The one paragraph | – |

`test-cases.md`:

| Block | Changed | As at 551668c |
| --- | --- | --- |
| Head and kinds | The first two paragraphs, kind A, the paragraph on what ran | The kinds U, R, C and I |
| Rules | The rule on T5 | The four others |
| Conventions | The heading; three new lines (a path with `/`, `/.` or NUL; `as_user_0`; a path is compared by its bytes); the swap | `t`, `file`, `pipe`, `F` and `R`, `me`, `Ok`, `NotRegular`, `Io`, `threaded`, the guard; in the swap its first line of the start and the line on the wait |
| Cases of kind A | 6, 11, 12, 15, 16, 20, 21, 22, 23, 24, 25; 43 is new; the sentence over the swap cases | 1 to 5, 7 to 10, 13, 14, 17, 18, 19, 26 |
| Cases of kind U | Nothing | 27, 28, 29 |
| Cases of kind R | 30, 34, 35, 36 | 31, 32, 33 |
| Cases of kind C and I | 39 | 37, 38, 40, 41, 42 |
| Part 2 | Moved to the draft | – |
| What only one system can check | The paragraph | – |
| Coverage | The rows of O2, O3, O4 and O8, O7, K1, K4, K5, L2, V4, N1, N2, E1 and E2; new rows for H5 and T5; the rows of CS, CW and CD moved | Every other row |
| Count | One line for 135 | – |

`docs/open-questions.md`, the section of this task only: the first paragraph, A1, A13 and the four entries for the person are changed; A2 to A12 are as at 551668c. `notes.md`: one paragraph added at the head of “Design, iteration 1”, and this section; the rest is as at 551668c.

### Counts

43 cases: 27 of kind A (1 to 26 and 43), 3 of kind U (27 to 29), 7 of kind R (30 to 36), 5 of kind C (37 to 41), 1 of kind I (42). The acceptance target is `tests/acceptance/tests/platform_open/`. The cases of the draft for 136 are not counted: they are no cases of this task.

### For the roles that follow

- **Design review 2.** The four questions for the person are in `docs/open-questions.md`, each with the leaning of review 1 beside it and none decided. The interface of 135 is the same for every answer (specification, section 10).
- **Acceptance test author of 135.** The cases are 1 to 26 and 43 of `test-cases.md`. `draft-136.md` is no source of tests. New against iteration 1: the helper `as_user_0`, paths compared by their bytes, the calls with `/`, `/.` and a NUL byte in the cases 15, 16, 20 and 21, and the swap with its floors, its three ends and the numbers of the reader in the output of a failing test.
- **Developer of 135.** No line that the task adds below `crates/pero-platform/src` may hold the text `unsafe`, `allow(unsafe_code)`, `cfg(target_os` or `fcntl`, in a comment either (W2, R1, case 35). `#[cfg(test)]` is not meant.
- **Designer of 136.** Start from `draft-136.md` and the list at its top.

### For the person

Nothing new. The four questions stay open, with what review 1 leans to: a look at the path in front of the open (review: yes, in the callers, so in 136), the owner check of a secrets file (review: keep), `LastLink::Refuse` (review: keep, with case 43), and the folders on the path of a secrets file (as written, for 232 and 302). None of them holds 135.

### Left under `target/`

All of it is ignored by git and stays for the person, for the reason given under iteration 1:

- `target/design2-135/probe/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`. Its build output was removed with `cargo clean` in that folder.
- `target/design2-135/out-*.txt`, `final-*.txt`, `all-*.txt` and `load1-*.txt` to `load5-*.txt`: the output of the runs. `out-*` and `load1`, `load5` are the rule of the test cases; `final-*` and `load2` to `load4` are the floor of 10 000 calls; `all-*` are the three cases in one process.
- `target/design2-135/probe-build.txt`, `probe-clean.txt`, `section10.md` (the text of the new section 10 before it went into `spec.md`), and `tmp/`, which is empty.
- What iteration 1 left under `target/design1-135/` and what the review left under `target/dr1-135/` are still there.

Nothing is left in the system temp directory, and no process.
