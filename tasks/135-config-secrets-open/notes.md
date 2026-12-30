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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 2 (b50647d), before the code exists and without reading the code of `pero-platform`. `draft-136.md` was not read. No product code, no change of the specification, no change of an existing file under `tests/acceptance/`, and nothing new in `docs/open-questions.md`: no question came up that the specification does not answer.

### Files

All new, all in the new target `tests/acceptance/tests/platform_open/`. `tests/acceptance/Cargo.toml` is unchanged: Cargo finds the target by its folder and its `main.rs`, and the target uses only what the manifest already lists (`pero-platform`, `tempfile`, and the library of the crate for `wait_for`).

| File | Holds |
| --- | --- |
| `main.rs` | The rules of the target and the list of its modules |
| `support.rs` | The conventions of `test-cases.md`: `temp`, `at`, `file`, `folder`, `link`, `pipe`, the guard of a mode, `open`, `threaded`, `me`, `as_user_0`, `expect_ok`, `expect_not_regular`, `expect_io`, `bytes`, the number of a link in a circle |
| `support/swap.rs` | The convention “The swap”: the swapper, the reader, the round and its guard |
| `interface.rs` | Cases 1 and 2 |
| `regular.rs` | Cases 3 to 9 |
| `kinds.rs` | Cases 10 to 14 |
| `links.rs` | Cases 15 to 19 |
| `refused.rs` | Cases 20 to 23 |
| `swapped.rs` | Cases 24, 25 and 43 |
| `source.rs` | Case 26 |

### The tests

27 tests, one for each case of kind A. The number in a test name is the number of its case. No case is left out, and no case was found to disagree with the specification.

| Case | Test |
| --- | --- |
| 1 | `interface::case_01_the_interface_is_reached_from_the_crate_root_with_its_signatures_and_bounds` |
| 2 | `interface::case_02_the_texts_of_the_kinds_and_of_the_two_errors` |
| 3 | `regular::case_03_a_regular_file_is_opened_with_its_mode_its_owner_its_size_and_its_bytes` |
| 4 | `regular::case_04_the_mode_is_the_twelve_permission_bits_of_the_file` |
| 5 | `regular::case_05_the_size_and_the_bytes_of_files_of_0_of_1_and_of_65537_bytes` |
| 6 | `regular::case_06_the_owner_is_the_owner_of_the_file_and_not_the_user_of_the_process` |
| 7 | `regular::case_07_the_values_and_the_bytes_stay_those_of_the_opened_file_when_the_path_changes` |
| 8 | `regular::case_08_the_values_are_of_the_open_and_a_read_gets_what_the_file_holds_then` |
| 9 | `regular::case_09_the_path_is_given_to_the_system_as_it_is` |
| 10 | `kinds::case_10_a_named_pipe_without_a_writer_does_not_hold_the_call` |
| 11 | `kinds::case_11_a_named_pipe_that_may_not_be_read_is_named_as_a_named_pipe` |
| 12 | `kinds::case_12_a_folder_is_a_folder_whether_it_may_be_read_or_not` |
| 13 | `kinds::case_13_dev_null_is_a_device` |
| 14 | `kinds::case_14_a_socket_is_a_socket` |
| 15 | `links::case_15_a_link_to_a_regular_file_is_followed_or_refused` |
| 16 | `links::case_16_links_to_what_is_not_a_regular_file` |
| 17 | `links::case_17_a_link_that_leads_nowhere` |
| 18 | `links::case_18_a_link_in_a_circle` |
| 19 | `links::case_19_links_in_the_folders_above_the_last_component_are_followed` |
| 20 | `refused::case_20_nothing_the_empty_path_and_a_path_with_a_nul_byte` |
| 21 | `refused::case_21_a_path_through_a_regular_file` |
| 22 | `refused::case_22_a_regular_file_that_the_user_may_not_read` |
| 23 | `refused::case_23_a_file_in_a_folder_that_the_user_may_not_enter` |
| 24 | `swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file` |
| 25 | `swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call` |
| 26 | `source::case_26_the_source_of_the_open_has_no_unsafe_no_choice_by_system_and_no_flag_number` |
| 43 | `swapped::case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link` |

### What is written beyond the words of the test cases

On the word of design review 2 (its findings 1 and 2), as the main session asked:

- **The three end conditions.** When a round of a swap fails, the guard writes directly to `std::io::stderr()`: the numbers of the reader (the calls that returned, the moves, the count of each allowed answer), and one line for each end condition that says whether it was met: at least 20 000 calls, the floor of moves, both answers (a) and (b) seen. “The swap was not seen” is still written when the count of (a) or of (b) is 0, as the convention asks, and the same line says when the calls or the moves are below their floors, because then the count can be 0 for another reason.
- **The guard joins the swapper.** `support::swap::Round` owns the temporary folder. Its `Drop` sets the stop flag and joins the swapper, and only then are its fields dropped, the folder last. The swapper never waits on anything, so the join cannot hold a test. The reader is never joined.

Where a row leaves a choice, the one taken:

- Case 18: the path of the `Io` is compared too (E1, T7); the row writes `{ .. }`.
- Case 7 (b) works in a temporary folder of its own, with the same file.
- Case 22 creates the file with `0o600` and then sets the mode through the guard, which reads it back. The line of `as_user_0` is written once for the case, not once for each mode. So it is in case 23.
- The guard of a mode gives back the mode that the entry had before, and every mode that a test sets is read back with `std::fs::metadata` (T5), also on a named pipe and on a folder.
- The swapper looks at the stop flag in front of every step, not once in two. The reader counts the calls that have returned. A step of the swapper that fails names its path and its error in the message of the case, which is how a hard link that cannot be made fails case 43 (T5).
- `t/<rest>` is built from the bytes of the path of the temporary folder, a `/` and the rest, so that `/`, `/.`, `..` and a NUL byte reach the function as they are written.
- A named pipe is made with the command `mkfifo`, as T2 says: the acceptance crate forbids `unsafe`, and the workspace has no safe way to make one.
- The messages of the cases 22 and 23 for the user id 0 name K4: a user 0 without the right to pass over permissions fails them.

One thing a run can meet that is no fault of the function: case 14 binds a Unix socket at `t/s`, and the system bounds the length of such a path (104 bytes on macOS, 108 on Linux). With a `TMPDIR` that is long the bind fails, and the case fails with a message that names the bind. The usual temporary folders of both systems are short enough.

### First to look at if the pull request check fails on Linux

Nothing here ran on Linux. The answers are written as the specification has them, and section 14 of the specification lists them as unverified. By case:

| Case | What it expects of Linux |
| --- | --- |
| 10, 11, 16, 25 | The open of a named pipe without a writer returns at once; with the mode `0o000` it fails and the question of O7 names the pipe |
| 12 | A folder can be opened for reading with these flags; with the mode `0o000` the question of O7 names it |
| 14 | The open of a socket by its path fails, and the question of O7 names the socket |
| 15, 16, 17, 18 | `O_NOFOLLOW` fails on a link at the last component, also on one that leads nowhere or in a circle, and the question that follows no link names the link |
| 15, 16 | A path that ends in `/` or `/.` is resolved through a link in spite of `O_NOFOLLOW`: `NotADirectory` behind a link to a file, `Folder` behind a link to a folder |
| 18, 43 | The open and `std::fs::metadata` get the same number for a link in a circle, and an open with `O_NOFOLLOW` that meets a link gets that number too: the answer (c) of case 43 is known by it |
| 21 | `t/f/x` and `t/f/` are `NotADirectory` |
| 4 | The owner may set the set-user-id bit of a file in the temporary folder, and it is read back |
| 6 | `/bin/sh` leads to a regular file of the user 0 that an ordinary user may open for reading |
| 24, 25, 43 | A symbolic link and a hard link are renamed over another entry in one step, and a lookup of the name never fails meanwhile; the test may make a hard link of its own file in the temporary folder |

A failure of case 24, 25 or 43 that names an answer is a fault of the function or a wrong expectation of the case for that system, never a flaky test (design review 2, finding 4). Only a failure by the watchdog whose output shows all numbers still rising may be rerun.

### What was run

macOS only (Darwin 27.3, arm64, 12 processors), as the ordinary user 502. **Nothing ran on Linux, nothing as the user id 0, and nothing as root.** The lines of `as_user_0` and what the cases 6, 11, 12 (b), 22 and 23 expect of the user 0 are written from the specification and have never run.

**The target itself does not build yet, as expected.** `cargo test -p pero-acceptance --test platform_open --no-run --locked` fails with six errors `E0432`, one in each of `interface.rs`, `kinds.rs`, `links.rs`, `support.rs`, `support/swap.rs` and `swapped.rs`: the unresolved imports of `pero_platform::{EntryKind, LastLink, OpenError, OpenedFile, open_regular}`, the five names that the developer adds. There is no other error and no warning. So `scripts/check.sh` is red at its linter step (`--all-targets`) until development. `cargo build --workspace --locked` passes and prints no `unused`; `cargo fmt --all -- --check` passes; `cargo test -p pero-acceptance --test platform --test platform_group_members --no-run --locked` builds the two merged targets of the crate, which were not run.

**The stand-in.** A scratch workspace under `target/acc-135/`, not committed and no product code: a crate with the library name `pero_platform` that holds `open_regular` as section 8 of the specification binds it (`src/open.rs`, `src/sys/mod.rs`, `src/lib.rs`, which takes `current_uid` from the real crate), a library `pero_acceptance` that is the real `tests/acceptance/src/wait.rs` and nothing else, and a test target whose root is the real `tests/acceptance/tests/platform_open/main.rs`. So the committed files are what was compiled and run. The variable `ACC135_FAULT` chooses a wrong shape of the function. `cargo clippy --all-targets -- -D warnings` in that workspace, under the `clippy.toml` of the worktree, found nothing in the tests.

Every run of a test binary was started under `perl -e 'alarm shift; exec @ARGV'`; none reached its limit. The tests worked in the temporary folders that `tempfile` made in the system temp directory and removed themselves; nothing else was created outside `target/acc-135/`. No signal was sent.

Against the function of the specification:

| Run | Result | Slowest |
| --- | --- | --- |
| The whole target, 22 times | 27 of 27 passed every time | 1.09 s for the whole target |
| Each swap case alone, 20 times each | 60 of 60 rounds passed | 0.49 s (24), 0.49 s (25), 1.15 s (43) |
| The three swap cases at once in one process, 20 times | 60 of 60 rounds passed | 1.11 s |
| 12 such processes at once (36 rounds at once), 8 times | 288 of 288 rounds passed | 12.38 s; load average up to 63 |
| 18 such processes at once (54 rounds at once), twice | 108 of 108 rounds passed | 19.16 s; load average 92 |

582 rounds of a swap in all, none failed, and no round came near the watchdog of 60 seconds.

Against the wrong shapes, the fixed cases (1 to 23 and 26). The table is the run on the final test binary, which is the committed text; all of them but the one that panics ran before the last `cargo fmt` as well, with the same result:

| Wrong shape | Cases that fail |
| --- | --- |
| The text of a kind is wrong | 2 |
| `mode()` and `size()` ask the path when they are asked | 7, 8 |
| `into_file()` opens the path again | 7 |
| `size()` asks the handle when it is asked | 8 |
| The mode is cut to nine bits | 4 |
| The size is capped at 65 535 | 5, 6 |
| `owner()` is the user of the process | 6 |
| A byte is read from the handle before it is handed out | 3, 5, 7, 8, 15 |
| The path is made shorter by its text | 9, 15, 16, 21 |
| The path in an error is cleaned | 15, 16, 21 |
| No question after a failed open (always `Io`) | 11, 12, 14, 15, 16, 17, 18 |
| The question of O7 always follows links | 15, 16, 17, 18 |
| `Refuse` is not asked of the system | 15, 16, 17, 18 |
| `Follow` refuses a link too | 15, 17 |
| A named pipe is `Other` | 10, 11, 16 |
| A device is `Other` | 13, 16 |
| What is not a regular file is handed out | 10, 12, 13, 16 |
| `PermissionDenied` is reported as `NotFound` | 11, 12, 22, 23 |
| A link in a folder above is refused | 19 |
| The path is cut at a NUL byte | 20 |
| The empty path is taken as the current folder | 20 |
| The open may wait (no `O_NONBLOCK`) | 10, 16, both by the watchdog after 60 s, with its own message; the process ended by itself |
| The call panics | Every case that calls; a threaded call fails at once with “the thread ended without a result” |
| The six shapes that look at the path and open it, below | None: no fixed case can show them, which is what the swap cases are for |

Case 1 is a matter of compiling: with `size()` returning `u32` the target does not compile at the line of `OpenedFile::size`, and with an `OpenedFile` that is not `Send` at the line of its bound. Case 26 was run against changed source texts of the stand-in, which were restored afterwards: `unsafe`, `target_os` or `libc::` in a comment of `src/open.rs`; `libc::` in `src/lib.rs`; `pub mod open;` in the place of `mod open;`; each of the three constants replaced by a number; `src/open.rs` missing. Each failed with a message that names the text.

Against the wrong shapes, the swap cases. 20 runs each, in two batches of 10, the second on the final test binary; the last two rows ran once:

| Wrong shape | Case | Result |
| --- | --- | --- |
| A look, then an open that waits; the values of the look (the read of 132 today) | 24 | Failed in 20 of 20, by an answer; the first at call 7 to 441 |
| The same | 25 | Held in the open of the pipe in 20 of 20, after 1 to 1 028 calls; failed by the watchdog |
| A look, an open that waits, then the handle (the read of 134 today) | 24 | Passed in 20 of 20, as it must: its values are of the handle |
| The same | 25 | Held in 20 of 20, after 0 to 1 361 calls; by the watchdog |
| A look, then an open that does not wait | 24 | 20 of 20, by an answer; call 7 to 268 |
| The same | 25 | 20 of 20, by an answer; call 4 to 2 640 |
| An open that does not wait, then the path is asked | 24 | 20 of 20, by an answer; call 3 to 24 |
| The same | 25 | 20 of 20, by an answer; call 12 to 82 |
| `Refuse`: a look that follows no link, then an open that follows (the log read of 112 today) | 43 | 20 of 20, by an answer, each an `Ok` with the bytes of `x`; call 339 to 10 904 |
| `Refuse`: an open that follows, then a look that follows no link | 43 | 20 of 20, by an answer; call 27 to 73 |
| `Refuse` is not asked of the system | 43 | 20 of 20, at call 1 |
| `Follow` refuses a link too | 24 | 20 of 20, at call 1 |
| The open may wait | 25 | Held in 20 of 20, after 0 to 15 calls; by the watchdog |
| A folder is put in the way of the swapper | 24, 25, 43 | Each fails with “the swapper ended with an error” and the path of the step |
| The call panics | 24, 25, 43 | Each fails at once with “the reader thread ended without a result” |

These cases catch a fault by number, so 20 of 20 is what was seen here and no promise for every round: the latest first wrong answer was at call 10 904 of at least 20 000. A round that failed by an answer named the answer and the number of its call; a round that the watchdog ended failed with `the watchdog of 60 seconds has passed while waiting for case N: the reader of the swap to end`. Both printed the numbers of the reader and the three end conditions. In every round that the watchdog ended, the process ended by itself although its reader was still held in the open.

**After every batch:** `pgrep -fl platform_open` found no process, and the system temp directory held no folder of `tempfile` (it held none before the first run either), also after the rounds that failed with a reader held in a call.

**Not run:** anything on Linux; anything as the user id 0; a machine with one processor; the target against the real crate, which has no `open_regular` yet; `scripts/check.sh`, which cannot pass before development; the tests of the two merged targets `platform` and `platform_group_members`, which start processes of their own and are unchanged (they were compiled).

### Left under `target/`

All below `target/acc-135/` of the worktree, ignored by git, left for the person; none of it can be removed with the commands that `CLAUDE.md` lists:

- `Cargo.toml`, `Cargo.lock`, `crates/pero-platform/` (the stand-in: `Cargo.toml`, `src/lib.rs`, `src/open.rs`, `src/sys/mod.rs`) and `tests/acceptance/` (`Cargo.toml`, `src/lib.rs`). Its build output was removed with `cargo clean` in that folder.
- `run-fixed.sh`, `run-swap.sh`, `run-final-faults.sh`: the three scripts that started the runs. They remove nothing and signal nothing.
- `out/`: about 560 small files with the output of the builds and of the runs, and `out/src-backup/`, the copies from which the source texts of the stand-in were restored after case 26.
- `next/`: an empty folder. The wrong shape that puts a folder in the way of the swapper made it in the folder the run was started from, when case 20 gave it the empty path. It is a fault of the stand-in, not of a test: no test creates anything outside its temporary folder.

What the design and the reviews left under `target/design1-135/`, `target/design2-135/`, `target/dr1-135/` and `target/dr2-135/` is still there. Nothing is left in the system temp directory, and no process.

## Development 1

Development, iteration 1. On top of 6bd35df, the commit of the frozen acceptance tests.

### Files

| File | Lines | What |
| --- | --- | --- |
| `crates/pero-platform/src/open.rs` | 303, new: about 230 of code and documentation, 70 of unit tests | `LastLink`, `EntryKind` with its `Display`, `OpenedFile`, `OpenError`, `open_regular`, the private `look`, and two private helpers: `EntryKind::of` (K2, from a `std::fs::FileType`) and `not_regular` (`None` for a regular file, else the kind), used by `look` and by the question of O7 |
| `crates/pero-platform/src/lib.rs` | +5 −2 | `mod open;`, the re-exports, the sentence of the crate documentation |
| `crates/pero-platform/src/sys/mod.rs` | +31 | `open_flags` (R1) and its unit test |

No other file is changed. `crates/pero-platform/Cargo.toml`, the root `Cargo.toml`, `Cargo.lock`, `tests/acceptance/Cargo.toml` and `CLAUDE.md` are as on main. `signal.rs`, the gate and everything about signals are untouched; no test sends a signal.

### Departures from the specification

None in the interface or in the behaviour. Three things a reviewer may want to know:

- **Size.** `open.rs` is 303 lines where section 15 estimates 170. The difference is documentation (W5, case 36) and the two helpers.
- **The shape of R4 and R5.** `open_regular` is the open with `OpenOptions::new().read(true).custom_flags(sys::open_flags(refuse))`, then `look` for a file, and for an error `std::fs::symlink_metadata` (`Refuse`) or `std::fs::metadata` (`Follow`). That question is the only one about a path, and its answer only chooses between `NotRegular` and `Io` with the error of the open. `look` asks `file.metadata()` once and is the only place that builds an `OpenedFile`.
- **One unit test beyond the cases 27 to 29**: `the_kind_of_a_folder_and_of_a_link_is_named`, on `not_regular` (a folder through a link, the link itself, a regular file). `Other` and the device and socket branches of `EntryKind::of` are covered by the acceptance cases 13 and 14 or by reading only (case 33).

### Unit tests (kind U)

- Case 27: `open::tests::look_answers_for_the_handle_when_the_path_names_another_file`.
- Case 28: `open::tests::look_refuses_a_folder_handle_when_the_path_names_a_regular_file`. It removes the folder `d` with `std::fs::remove_dir` inside its own `TempDir`, as the case asks.
- Case 29: `sys::tests::the_open_flags_ask_not_to_wait_and_follow_no_link_only_when_asked`. It also asserts that `libc::O_NOFOLLOW` is not 0.

Every test works in a `tempfile::TempDir` it created; none makes a pipe, a socket or a thread, and none opens a device.

### What was run

macOS only (Darwin 27.3, arm64), as an ordinary user. Output under `target/dev1-135/`.

- `cargo test -p pero-platform --locked`: 74 unit tests passed (4 new).
- The acceptance target `platform_open`, built with `cargo test --no-run` and started ten times under `perl -e 'alarm shift; exec @ARGV' 300`: 27 passed, 0 failed, in every run. The slowest run took 1.42 s (the first), the others 1.11 to 1.14 s.
- The three swap cases 24, 25 and 43 (filter `swapped`), a further twenty times under the same alarm: 3 passed in every run; the slowest took 1.13 s. No run named an answer that is not allowed, none met the watchdog, none reached the alarm.
- `scripts/check.sh`: exit 0, “all checks passed”; 57 test results, 2633 tests passed, 0 failed, 0 ignored. Its output holds no line with `unused` (case 41).
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0 (case 38). The target is installed. This compiles the Linux side and runs nothing.
- The freeze: `git diff --exit-code 6bd35df HEAD -- tests/acceptance/tests/platform_open` prints nothing; `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the ten added files of the target and nothing else. `git diff --exit-code origin/main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members` prints nothing (case 40).
- W2: the lines added below `crates/pero-platform/src` hold none of `unsafe`, `allow(unsafe_code)`, `cfg(target_os` and `fcntl`; `open.rs` holds none of `unsafe`, `target_os` and `libc::`.
- After the runs `pgrep -fl "platform_open|pero-acceptance"` found no process, and the system temp directory held no folder of `tempfile`.

### What was not run

Nothing ran on Linux, nothing as the user id 0, nothing on a machine with one processor, and no run under a staged heavy load (the machine was in use by other sessions, no more). `aarch64-unknown-linux-gnu` is not installed and was not checked. The first Linux run is the check of the pull request (case 42). What that run proves first is the table “First to look at if the pull request check fails on Linux” above and section 14 of the specification; in short: the open of a named pipe without a writer returns at once (10, 11, 16, 25); a folder can be opened with these flags (12); the open of a socket fails and the question of O7 names it (14); `O_NOFOLLOW` fails on a link, also one that leads nowhere or in a circle, with the number that `std::fs::metadata` gets for a circle (15 to 18, 43); a path that ends in `/` is resolved through a link (15, 16); `NotADirectory` for a path through a file (21); the set-user-id bit is kept (4); `/bin/sh` is a regular file of the user 0 (6); renames in one step (24, 25, 43); and the unit test 29 with the constants of that system.

### Left under `target/`

`target/dev1-135/` in the worktree, ignored by git: about 35 small text files with the output of the builds and runs. `cargo clean` removes it with the build output. Nothing is left elsewhere, and no process.

## Publish

Publish, attempt 1. No code and no test was changed.

- **Merge.** `git fetch origin`, then `git merge origin/main` (main at 5259200, three merges after 5fd30e1: 021, 122 and 156) on top of ace0882. Clean, no conflict; the merge commit is 11a6cbd.
- **`scripts/check.sh`** on the merged tree, macOS (Darwin, arm64), as an ordinary user: exit 0, “all checks passed”; 62 test results, 2 723 tests passed, 0 failed, 0 ignored (2 633 before the merge; the difference came with main). The acceptance target `platform_open`: 27 passed, 0 failed, in 1.19 s, the swap cases 24, 25 and 43 among them, each `ok`, none by the watchdog. The unit tests of `pero-platform`: 74 passed. The output holds no line with `unused`.
- **`cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`**: exit 0. It compiles the Linux side and runs nothing.
- **`cargo build --workspace --locked`**: exit 0.
- **The freeze.** `git diff --exit-code 6bd35dfaffbc3f918146c9aba5ea2812a443dba6 HEAD -- tests/acceptance/tests/platform_open` prints nothing. `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the ten added files of `tests/acceptance/tests/platform_open/` (`main.rs`, `support.rs`, `support/swap.rs`, `interface.rs`, `regular.rs`, `kinds.rs`, `links.rs`, `refused.rs`, `swapped.rs`, `source.rs`) and nothing else.
- **Not run:** anything on Linux. The first Linux run of `open_regular` is the check of the pull request.

### Left under `target/`

`target/publish-135/` in the worktree, ignored by git: the output of the fetch, the merge, the check, the linter and the build, and the body of the pull request. `cargo clean` removes it with the build output. No process is left.
