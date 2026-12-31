# 034-platform-open-macos-26: notes

## Design 1

Design, iteration 1. The result is `spec.md`, `test-cases.md`, `frozen-change.diff` and the section `## 034-platform-open-macos-26` of `docs/open-questions.md`. No file under `crates/` or `tests/` and no file of another task’s folder was changed by the design.

### What was read

- The log of the failed step of run 52986044610 of `check-macos` (the copy that the main session saved; only lines of test output are quoted in the specification).
- `crates/pero-platform/src/`: `open.rs`, `sys/mod.rs`, `sys/macos.rs`, `mode.rs`, `fs.rs`, `lib.rs`, `clock.rs`; the callers of `open_regular` in the workspace, of which `crates/pero-config/src/links.rs` holds the only product caller.
- The frozen target `tests/acceptance/tests/platform_open/` (`main.rs`, `swapped.rs`, `support/swap.rs`, `support.rs`) and `tests/acceptance/tests/platform_mode/source.rs`, whose case 25 holds ten lines of the comment of `open_regular`.
- `tasks/135-config-secrets-open/` and `tasks/026-platform-open-swap-answer/`: both specifications and both lists of test cases.
- In the worktree of 139, read only: its specification and its design review 2. In the worktree of 028, read only: the parts of its draft specification that name `open_regular`, `open.rs` and `platform_open`.
- `.github/workflows/check-macos.yml`, `clippy.toml`, the manifest of the acceptance crate, the build script of the dashboard crate, and the headings of `docs/concept.md` with its section “Platforms”.

### What was run

Everything ran in a scratch copy of the tracked files at main 76c2cb5, `target/design1-034/ws/` in the worktree, made with `git checkout-index -a --prefix=…`. In it the three frozen files were changed as `frozen-change.diff` says, and the comment of `open_regular` as section 6 of the specification says. `frozen-change.diff` is `diff -u` between the files of the tree and the changed files, with the paths of the repository in its headers.

macOS 27.3 (Darwin 27.3.0, arm64), an ordinary user, rustc 1.101.0:

- `cargo fmt --all -- --check`: exit 0, after one line of a judge had been put as `rustfmt` wants it.
- `cargo test --locked --offline -p pero-acceptance --test platform_open -- --nocapture`: `test result: ok. 31 passed; 0 failed`, in 4.07 s. The lines of the swap cases:
  - case 24: `2 of 2 rounds passed; … 40000 calls returned, 6632 moves, 19760 times (a) …, 20240 times (b) …, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p, 0 times (d) on macOS only: Io with the path t/p whose source is an error of the system of the kind InvalidInput`
  - case 25: `2 of 2 rounds passed; … 40000 calls returned, 6288 moves, 18930 times (a) …, 21070 times (b) …, 0 times (c) …, 0 times (d) …`
  - case 43: `2 of 2 rounds passed; … 248169 calls returned, 4004 moves, 6162 times (a) …, 241288 times (b) …, 719 times (c) …`
  - case 44: `2 of 2 rounds passed; … 40000 calls returned, 3283 moves, 20095 times (a) …, 19905 times (b) …`
- `cargo test --locked --offline -p pero-acceptance --test platform_mode case_25`: 1 passed, against the changed comment.
- `cargo clippy --locked --offline -p pero-acceptance -p pero-platform --all-targets -- -D warnings`, for this host and with `--target x86_64-unknown-linux-gnu`: exit 0 both.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --offline -p pero-platform --no-deps`: exit 0.

Linux, one container that ended by itself (`docker run --rm --name pero-linux-design1-034-run1`, image `ubuntu:26.04` on arm64, the scratch copy mounted read-only as `/src`, the volumes `pero-linux-cargo`, `pero-linux-ext4` and `pero-linux-target-137`, under `timeout`): kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0. The setup ran as the root of the container; the build, in `/tgt/034`, and the tests ran as an ordinary user with the id 1001, with the temporary folders in `/e/design1-034` on ext4.

- `cargo test --locked --offline -p pero-acceptance --test platform_open -- --nocapture`: `test result: ok. 31 passed; 0 failed`, in 1.88 s.
- `platform_open: the system: kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/design1-034/.tmpRWQZ2B; its mount /e, type ext4, source /dev/vda1, options rw,relatime and rw,discard`
- case 24: `20 of 20 rounds passed; … 403886 calls returned, 118965 moves, 203286 times (a) …, 200592 times (b) …, 8 times (c) on Linux only: NotRegular(Folder) with the path t/p, 0 times (d) on macOS only: …`
- case 25: `20 of 20 rounds passed; … 403549 calls returned, 111216 moves, 193512 times (a) …, 210032 times (b) …, 5 times (c) …, 0 times (d) …`
- case 43: `20 of 20 rounds passed; … 400000 calls returned, 94623 moves, … 16419 times (c) …`; case 44: `20 of 20 rounds passed; … 400000 calls returned, 233649 moves, …`
- `cargo clean` in the container removed `/tgt/034`; the listing at the end shows `/e/design1-034` empty.

Checks of the texts, in the worktree:

- `git apply --check tasks/034-platform-open-macos-26/frozen-change.diff`: exit 0, nothing applied. `git apply --numstat`: `main.rs` 8 added and 4 removed, `support/swap.rs` 4 and 2, `swapped.rs` 129 and 9; 141 and 15 in all.
- `target/design1-034/check9.py` counted every old text and every anchor of section 9 in its file at 76c2cb5: 8 in the specification of 135, 9 in its test cases, 4 in the specification of 026 and 3 in its test cases, each exactly once, and every new text names 034. The three old texts of section 6 stand once each in `open.rs` of main; the new texts hold none of the five forbidden texts, their longest line has 94 characters, and each stands once in the `open.rs` of the scratch copy that was built.

Not run: nothing on macOS 26; no test of another target; `scripts/check.sh` as a whole.

### For the roles that follow

- **The acceptance test author** changes the three files of section 7 and no other. `git apply tasks/034-platform-open-macos-26/frozen-change.diff` from the root of the worktree gives exactly the text that was run; a departure in an added line is recorded here. The target then has 31 tests.
- **The developer** changes the comment of `open_regular` in the three places of section 6 and applies the amendments of section 9 to the four documents; no line of code changes.
- **The integration tester** runs the cases 66 to 70 and writes the counts of (c) and (d) to `integration-N.md`.
- **The publish session** gets the run of section 11 as its extra job, in words, from the main session.

### Leftovers

Nothing of these can be removed without `rm`; the build output was cleared with `cargo clean` (10 330 files, 2.0 GiB):

- `target/design1-034/` in the worktree: the scratch copy `ws/` (the tracked files at 76c2cb5 with the changes, and `linux-run.sh`), the four diffs `d-*.diff`, `check9.py`, and the output files of the runs. It is ignored by git and goes with the worktree when the main session removes it.
- The empty folder `design1-034` on the volume `pero-linux-ext4`.

`ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.

## Design review 1

The result is `design-review-1.md`: approved, with eight findings of the level P3. What the review ran and what it did not run is in that file.

### Leftovers

Nothing of these can be removed without `rm`; the build output of the scratch copy was cleared with `cargo clean` (10 826 files, 1.4 GiB):

- `target/dr1-034/` in the worktree: `ws.tar` (the head 74fac49 as `git archive` wrote it), the scratch copy `ws/` (those files with `frozen-change.diff` and the comment of section 6 applied; the seeded faults of the review are removed from it again), `check9.py`, and eleven output files of the runs. It is ignored by git and goes with the worktree when the main session removes it.

No container was started, so nothing was left on a volume. `ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.

## Acceptance tests

Step 2a, on the head b31fc0e of the task branch, on main 76c2cb5. The change of the frozen tests of 135 and 026 that section 7 of `spec.md` gives was made by `git apply tasks/034-platform-open-macos-26/frozen-change.diff` from the root of the worktree, and nothing else under `tests/acceptance/` was changed.

### The cases and their tests

All three are tests of the target `platform_open`, in `tests/acceptance/tests/platform_open/swapped.rs`. The target has 31 tests.

| Case | Test | What changed |
| --- | --- | --- |
| 24 (changed) | `swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file` | `answers` has the fourth text `INVALID_ON_MACOS`; the last branch of the judge is `folder_on_linux(seen, name, 2).or_else(\|\| invalid_on_macos(seen, name, 3))` |
| 25 (changed) | `swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call` | The same two changes |
| 61 (new) | `swapped::case_61_the_fourth_answer_is_one_shape_and_is_allowed_on_macos_only` | New: built answers for `invalid_on_macos`, and the answer (d) for `folder_on_linux` |

The cases 43, 44, 58 and 59 and every other test of the target are unchanged.

### The files

| File | Added | Removed |
| --- | --- | --- |
| `tests/acceptance/tests/platform_open/main.rs` | 8 | 4 |
| `tests/acceptance/tests/platform_open/support/swap.rs` | 4 | 2 |
| `tests/acceptance/tests/platform_open/swapped.rs` | 129 | 9 |

141 lines added and 15 removed, as section 7 says. No other file under `tests/acceptance/` differs from main.

**The applied change is the diff, with no departure in any line.** `git diff` of the three files against 76c2cb5 was compared with `frozen-change.diff`: the two differ only in what git writes around a change (the lines `diff --git` and `index`, the name of a function behind `@@`) and in where the last hunk of `swapped.rs` is cut, two lines earlier or later around the same added lines. `git apply -R --check` of the diff passes on the changed tree.

Every changed line was then read against section 7 and the statements S1 to S8:

- The ten changes main-1, main-2, swap-1 and swapped-1 to swapped-7 are at the lines that the table names, and no other line is changed or removed.
- `invalid_on_macos` answers `Some(index)` only where `Platform::current()` is `Platform::Macos`, only for `OpenError::Io`, only when the path is the name by `same_path` (the bytes of both), the kind is `InvalidInput` and `raw_os_error()` is not `None`. It compares no number and no text of the system. Only the judges of the cases 24 and 25 call it, each in the last branch, behind `folder_on_linux` with the index 2 and itself with the index 3, and `INVALID_ON_MACOS` is the fourth text of `answers` in both plans. The judges of the cases 43 and 44 have no such branch.
- Case 61 does not call `open_regular`. It asks `std::fs::read_link` twice in its temporary folder and builds the six groups of answers of S6, with the name `Path::new("/t/p")` and the index 3.
- No added line sleeps, reads the time, asserts a duration, or holds `cfg(target_os` or `unsafe`.

One thing differs between the two texts and was not chosen between, because section 7 says which binds: the documentation comment of `invalid_on_macos`. The code block “The interface of what is added” of section 7 words it as a statement of what the function returns; `frozen-change.diff`, “the text with which the runs of section 10 were made”, words it as a description of the fourth answer. The constant, its comment, the signature and the behaviour are the same in both. The tree holds the comment of the diff. A reader who wants the two texts to be one changes the code block of section 7, not the test.

### What the cases 24 and 25 printed

macOS 27.3.1 (Darwin 27.3.0, arm64), an ordinary user, rustc 1.101.0, in the worktree. `cargo test -p pero-acceptance --test platform_open -- --nocapture`, five times, and once more inside `scripts/check.sh`. Every run: `test result: ok. 31 passed; 0 failed`, and four lines of the swap cases with `2 of 2 rounds passed`. The lines of the cases 24 and 25 end `…, N times (c) on Linux only: NotRegular(Folder) with the path t/p, M times (d) on macOS only: Io with the path t/p whose source is an error of the system of the kind InvalidInput`.

| Run | Case 24: calls, moves, (a), (b), (c), (d) | Case 25: calls, moves, (a), (b), (c), (d) |
| --- | --- | --- |
| 1 | 40 000, 7 301, 19 549, 20 451, 0, 0 | 40 000, 7 106, 18 768, 21 232, 0, 0 |
| 2 | 40 000, 7 457, 20 137, 19 863, 0, 0 | 40 000, 6 960, 20 309, 19 691, 0, 0 |
| 3 | 40 726, 6 289, 20 667, 20 059, 0, 0 | 41 766, 6 463, 19 822, 21 944, 0, 0 |
| 4 | 40 000, 7 155, 19 353, 20 647, 0, 0 | 40 000, 6 589, 18 532, 21 468, 0, 0 |
| 5 | 40 000, 6 711, 20 300, 19 700, 0, 0 | 40 000, 6 449, 18 831, 21 169, 0, 0 |
| In the check | 40 000, 8 060, 20 003, 19 997, 0, 0 | 40 000, 7 719, 19 430, 20 570, 0, 0 |

On macOS 27 the answer (d) came 0 times in 240 726 calls of case 24 and 0 times in 241 766 calls of case 25. The cases 43 and 44 passed in every run with their lines unchanged (case 43 between 382 738 and 515 748 calls, case 44 40 000 calls).

Linux, one container that ended by itself (`docker run --rm --name pero-linux-acc-034-run1`, image `ubuntu:26.04` on arm64, the worktree mounted read-only as `/src`, the volumes `pero-linux-cargo`, `pero-linux-ext4` and `pero-linux-target-137`, a tmpfs at `/t`, under `timeout`): kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0. The setup ran as the root of the container; the build, in `/tgt/u034/t`, and the tests ran as an ordinary user with the id 1001. One build, then `cargo test --locked --offline -p pero-acceptance --test platform_open -- --nocapture` twice.

- With the temporary folders in `/e/acc-034` on ext4: `test result: ok. 31 passed; 0 failed`, in 1.86 s.
  - `platform_open: the system: kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/acc-034/.tmpjh43mH; its mount /e, type ext4, source /dev/vda1, options rw,relatime and rw,discard`
  - case 24: `20 of 20 rounds passed; … 400000 calls returned, 123609 moves, 205662 times (a) …, 194337 times (b) …, 1 times (c) on Linux only: NotRegular(Folder) with the path t/p, 0 times (d) on macOS only: …`
  - case 25: `20 of 20 rounds passed; … 400000 calls returned, 113360 moves, 194077 times (a) …, 205917 times (b) …, 6 times (c) …, 0 times (d) …`
  - case 43: `20 of 20 rounds passed; … 400000 calls returned, 79188 moves, … 14125 times (c) …`; case 44: `20 of 20 rounds passed; … 400000 calls returned, 193395 moves, …`
- With the temporary folders in `/t` on tmpfs: `test result: ok. 31 passed; 0 failed`, in 1.70 s.
  - `platform_open: the system: kernel 7.0.12-linuxkit; processors 12; the folder of a round /t/.tmp5CSCIO; its mount /t, type tmpfs, source tmpfs, options rw,nosuid,nodev,relatime and rw`
  - case 24: `20 of 20 rounds passed; … 400000 calls returned, 347483 moves, 203965 times (a) …, 196035 times (b) …, 0 times (c) …, 0 times (d) …`
  - case 25: `20 of 20 rounds passed; … 400000 calls returned, 313169 moves, 200529 times (a) …, 199471 times (b) …, 0 times (c) …, 0 times (d) …`
  - case 43: `20 of 20 rounds passed; … 400000 calls returned, 245510 moves, … 38473 times (c) …`; case 44: `20 of 20 rounds passed; … 400000 calls returned, 384299 moves, …`

So on Linux the answer (c) of 026 is still allowed and came on ext4 (1 and 6 times), and case 61 passed in both passes, where it expects `None` of `invalid_on_macos` for the answer (d).

### What else was run, in the worktree on macOS

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-acceptance --test platform_mode`: 27 passed, case 25 among them.
- `scripts/check.sh`, once, whole, on the commit of the frozen change: exit 0, `==> all checks passed`. 93 `test result` lines, 3 930 tests passed, 0 failed, 0 ignored: the 3 929 of main and case 61.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.

### Deliberate faults

In a scratch copy of the head with the frozen change, `target/acc-034/ws/` in the worktree, made with `git archive`. Its `open_regular` got, at its head, a block that the environment variable `ACC034_SEED` chooses and that returns an `OpenError::Io` before the function does anything; without the variable the copy passes with 31 tests and (d) 0 and 0. No file of the worktree was changed for this. Every run is `cargo test --locked --offline -p pero-acceptance --test platform_open -- --nocapture` on macOS 27.3.1. “A followed link” is a call with `Follow` on a name that is a symbolic link; the number is 22, written in the seed only.

| Seed | What the function does wrong | Result | Cases 24 and 25 | Other |
| --- | --- | --- | --- | --- |
| `link7` | `Io` with the path as given and a numbered error of the kind `InvalidInput`, for a followed link, one call in seven | 31 passed | **Pass**, with (d) 5 811 and 5 618 times in the fourth place of the line, (c) 0 | The cases 43 and 44 pass |
| `link7made` | The same, the error made with `io::Error::new`, so without a number | 29 passed, 2 failed | Fail at the calls 3 and 7; each message names the answer, `Io { path: "<t>/p", source: Custom { kind: InvalidInput, … } }` | |
| `link7missing` | The same, with the number of a missing entry, so another kind | 29 passed, 2 failed | Fail at the calls 3 and 7, naming `Os { code: 2, kind: NotFound, … }` | |
| `link7path` | The same as `link7`, with the path `t/p/` | 29 passed, 2 failed | Fail at the calls 3 and 4, naming the path `<t>/p/` | |
| `follow7` | A numbered error of the kind `InvalidInput` for every seventh call with `Follow`, whatever the entry | 24 passed, 7 failed | Pass, with (d) 5 817 and 5 610 times | Case 44 fails at call 5, naming the answer; the cases 4, 9, 11, 15, 17 and 22 fail |
| `followall` | The same for every call with `Follow` | 7 passed, 24 failed, 60 s | Fail by the watchdog: every call is (d), end condition 3 is not met, the floors of calls and moves are met | Case 44 fails at call 1. Passed: 1, 2, 26, 43, 58, 59, 61 |
| `always` | The same for every call | 6 passed, 25 failed, 60 s | Fail by the watchdog, as above | The cases 43 and 44 fail at call 1, each naming the answer. Passed: 1, 2, 26, 58, 59, 61 |

What this shows, and what it does not:

- **The index wiring (finding 3 of design review 1).** With the diff as applied, an answer (d) goes through the judges of both cases to the index 3, is counted there and is printed in the fourth place of the line of S8; the counts of (a), (b) and (c) are not moved by it. The tree does not depart from the diff, so no further case is owed.
- **Caught:** an `InvalidInput` without a number, an `Io` of another kind, and (d) with another path fail both cases within seven calls and name the answer. A function that gives (d) for a path that is the file itself fails case 44, and one that gives it always fails the cases 24 and 25 by their floors, which need (a) and (b).
- **Survives, on macOS only:** `link7`. A function that would itself make a numbered `InvalidInput`, now and then, for a followed link at the last part passes the whole target. Section 14 of `spec.md` names this limit. On Linux it does not survive: `invalid_on_macos` returns `None` there before it looks at the answer (read), and case 61 holds that in every run on Linux (passed twice above).
- **Not shown by a run:** (d) refused on Linux by a seeded function. No seeded copy was built in the container; the statement rests on the reading and on case 61.

### Not run

- Nothing on macOS 26. No machine of the loop has it.
- The target 20 times in a row (case 66): that is the integration tester’s. It ran 5 times here, once in the check and once in the scratch copy without a seed.
- No GitHub workflow was started, run again or cancelled.
- `cargo doc`, and the comment of `open_regular`: the developer changes that file, and it is unchanged here.

### Leftovers

Nothing of these can be removed without `rm`. The build output of the scratch copy was cleared with `cargo clean` (5 958 files, 1.1 GiB). All of it in the worktree is ignored by git and goes with the worktree:

- `target/acc-034/` in the worktree: `ws.tar` (the commit of the frozen change as `git archive` wrote it), the scratch copy `ws/` (those files, with the seed in `crates/pero-platform/src/open.rs`), the two scripts of the container run `linux-run.sh` and `linux-user.sh`, the output files of the runs, and `out/` with the two output files of the container.
- `target/acc-034-applied.diff` in the worktree: the output of `git diff` that was compared with `frozen-change.diff`.
- On the volume `pero-linux-target-137`: the folder `u034`, with the build folder `u034/t` that cargo made (1.3 GiB), kept on purpose for the later steps of this task, and the two output files `linux-ext4.txt` and `linux-tmpfs.txt`. `cargo clean` with `CARGO_TARGET_DIR=/tgt/u034/t` clears the build folder.
- On the volume `pero-linux-ext4`: the empty folder `acc-034`.

No container is left: the one that ran was started with `--rm` and ended by itself. No image, volume or other container was touched.

`ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.

## Development 1

Development, iteration 1, on the freeze ebbf824 of the acceptance tests, on main 76c2cb5. Remedy (a) of the specification: no line of code changed.

### What was done

- **The comment of `open_regular`** in `crates/pero-platform/src/open.rs`, in the three places of section 6: the sentence of the second paragraph now ends “and the fourth on macOS, to the error.”, “Three limits:” reads “Four limits:”, and the fourth limit, ten lines, stands below the third and above `pub fn open_regular(`. The thirteen lines of the third limit are unchanged. 13 lines added and 2 removed.
- **The 24 amendments of section 9**, each with the file tools, one old text by one new text: 8 in `tasks/135-config-secrets-open/spec.md` (9 lines added, 6 removed), 9 in `tasks/135-config-secrets-open/test-cases.md` (10 and 8), 4 in `tasks/026-platform-open-swap-answer/spec.md` (5 and 3) and 3 in `tasks/026-platform-open-swap-answer/test-cases.md` (4 and 2). Each of the four pointer paragraphs is a paragraph of its own, with one empty line before it, directly after the paragraph of 136 that its anchor ends. The new point of 9.1 (g) is a list item on a line of its own, directly behind the point on Linux with its two marks and before the point on `Other`. In 9.1 (b) the old sentence stays behind the new ones, as the new text gives it.
- Nothing under `tests/acceptance/`, no manifest, no lock file, no other file of the crate and no other document was changed. No unit test is new (D6 of the specification).

### How it was checked

`target/dev1-034/check.py`, a program that only reads, run as `python3 -I target/dev1-034/check.py . ebbf824683b17f84b34a6201ed980b07858d7e69`:

- **The amendments, byte for byte.** For each of the four documents it takes the file of the freeze from git, takes every old text or anchor and every new text from the quotes of section 9 of `spec.md`, applies them in memory (an old text must stand exactly once and is replaced; a pointer paragraph goes behind the line that ends with its anchor, after an empty line; the point of 9.1 (g) goes on the line behind the line that holds its anchor), and compares the result with the bytes of the file in the worktree. All four are equal: 8, 9, 4 and 3 amendments, 24 in all, and every new text stands exactly once. So each document holds exactly the new texts and no other line of it differs from the freeze (M1 to M4).
- **The comment, byte for byte.** The same for `open.rs` with the five code blocks of section 6: the file of the worktree equals the file of the freeze with the three places applied. The file holds none of `unsafe`, `target_os`, `libc::`, `Not seen, and`, `replacing or removing no link on its path`; the longest new line has 94 characters.
- **No line of code changed.** The crate has the same 19 tracked files as at the freeze; one of them, `src/open.rs`, differs, and with every line whose first characters after the indentation are `//` taken out, the file of the freeze and the file of the worktree are equal. The diff of the file is 13 added and 2 removed lines, each of which starts with `///`.
- `git diff --exit-code ebbf824 -- tests/acceptance/ Cargo.toml Cargo.lock crates/*/Cargo.toml tests/acceptance/Cargo.toml`: exit 0.

### What was run

macOS 27.3.1 (Darwin 27.3.0, arm64), an ordinary user, in the worktree, in this order:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-acceptance --test platform_open -- --nocapture`, once: `test result: ok. 31 passed; 0 failed`. Four lines of the swap cases with `2 of 2 rounds passed`.
  - case 24: `40000 calls returned, 7138 moves, 19848 times (a) …, 20152 times (b) …, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p, 0 times (d) on macOS only: Io with the path t/p whose source is an error of the system of the kind InvalidInput`
  - case 25: `40000 calls returned, 7191 moves, 19743 times (a) …, 20257 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) …, 0 times (d) …`
  - case 43: 381 987 calls, 4 026 moves; case 44: 40 000 calls, 2 548 moves.
- `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps`: exit 0, no warning; the link to `LastLink` in the fourth limit resolves.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `scripts/check.sh`, once, whole, on the final state of every file but this one: exit 0, `==> all checks passed`. 93 `test result` lines, 3 930 tests passed, 0 failed, 0 ignored. In it `platform_open` case 24: 40 000 calls, 7 083 moves, (a) 19 913, (b) 20 087, (c) 0, (d) 0; case 25: 40 000 calls, 7 174 moves, (a) 19 926, (b) 20 074, (c) 0, (d) 0. `platform_mode` passed with its case 25, and `platform_open` with its case 26.

On macOS 27 the answer (d) came 0 times in the two runs of this step.

### Departures from the specification

None. The comment and the 24 texts are those of the sections 6 and 9, character for character, as the program above shows.

### For the reviewer

- The findings 4, 5 and 6 of design review 1 (P3) are about the wording of amended texts: “and never on macOS 27” in 9.1 (b) and (g), “not on macOS 27” in 9.2 (g), “a correct function cannot fail these cases, on any machine and under any load” in 9.1 (d), and the row of case 44 in the test cases of 135, which is not amended. The texts were applied as the approved specification gives them; a change of wording is the designer’s.
- The cases of kind R (62 to 65) are the reviewer’s, and the cases 66 and 70 (the target 20 times on macOS, and on Linux in a container) are the integration tester’s. Neither was done here.

### Not run

- Nothing on macOS 26. No machine of the loop has it, so the answer (d) never came, and whether the widened cases pass on the runner is first known from the run of section 11.
- Nothing on Linux: no container was started. The change of this step is a comment and texts; the acceptance step ran the target there on ext4 and on tmpfs.
- The target 20 times in a row (case 66). It ran once alone and once in the check.
- No GitHub workflow was started, run again or cancelled; nothing was pushed.

### Leftovers

Nothing of these can be removed without `rm`. All of it is ignored by git and goes with the worktree:

- `target/dev1-034/` in the worktree: `check.py` and the five output files `case67.txt`, `platform_open.txt`, `doc.txt`, `clippy-linux.txt` and `check.txt`.
- The build output of the worktree in `target/` (the check, the lint for the Linux target and `target/doc/`) was left for the steps that follow; `cargo clean` clears it.

No container, image or volume was touched. `ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.

## Code review 1

The result is `code-review-1.md`: approved, with nine findings of the level P3. What the review ran, the faults it seeded and what it did not run are in that file.

### Leftovers

Nothing of these can be removed without `rm`; the build output of the scratch copy was cleared with `cargo clean` (5 966 files, 1.1 GiB). All of it in the worktree is ignored by git and goes with the worktree:

- `target/cr1-034/` in the worktree, 47 MiB: `ws.tar` (the head 01b24f2 as `git archive` wrote it), the scratch copy `ws/` (those files, with the seeded faults in `crates/pero-platform/src/open.rs`, `crates/pero-platform/src/os.rs` and `tests/acceptance/tests/platform_open/swapped.rs`, and the two scripts of the container run in `cr1/`), the programs `nocode.py`, `nocode_selftest.py` and `texts.py`, and the output files of the runs.
- On the volume `pero-linux-target-137`: the build folder `u034/t` (1.1 GiB), kept for the integration step. The review built the seeded scratch copy into it and ran `cargo clean -p pero-platform -p pero-acceptance` before and after, so those two packages are not in it. The crates that depend on `pero-platform` were compiled against the seeded build; Cargo builds them again when `pero-platform` is built again. `cargo clean` with `CARGO_TARGET_DIR=/tgt/u034/t` clears the whole folder.
- On the volume `pero-linux-ext4`: the empty folder `cr1-034`.

No container is left: the one that ran was started with `--rm` and ended by itself. No image, volume or other container was touched.

`ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.

## Publish

Publish, attempt 1, on the head 438cceb of the task branch (integration 1, approved). No code and no test was changed. This section is the last commit of the branch before the push; what happened after the push (the pull request, the check on Linux and the run of `check-macos` of section 11 of `spec.md`) is in the report of the publish session to the main session, not here, because nothing is committed after the push.

### What was run before the push

macOS 27.3.1 (Darwin 27.3.0, arm64), an ordinary user, in the worktree, in this order:

- `ls -d ~/.pero`: no such folder. `df -h /System/Volumes/Data`: 85 GiB free.
- `git fetch origin`: `origin/main` is still 76c2cb5, and `git merge-base --is-ancestor origin/main HEAD` exits 0. Nothing was merged and no merge commit was made.
- `scripts/check.sh` holds `cargo test --workspace --locked --no-fail-fast`.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out`.
- `scripts/check.sh`, once, whole: exit 0, `==> all checks passed`. 93 lines that begin `test result:`, together 3 930 passed, 0 failed, 0 ignored; 16 of them are targets with no test. `platform_open`: `test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`, the cases 26 and 61 among them. Its swap cases, each with `2 of 2 rounds passed`:
  - case 24: 40 000 calls, 7 583 moves, (a) 19 795, (b) 20 205, (c) 0, (d) 0.
  - case 25: 40 000 calls, 7 752 moves, (a) 19 407, (b) 20 593, (c) 0, (d) 0.
  - case 43: 377 940 calls, 4 011 moves; case 44: 40 000 calls, 2 343 moves.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.

### The tree

- Machine paths: among the lines that `git diff origin/main...HEAD` adds (16 files, 1 861 lines added), none holds an absolute path of this machine, a user name, an account name, a host name or an email address.
- Freeze: `git diff --exit-code ebbf824683b17f84b34a6201ed980b07858d7e69 HEAD -- tests/acceptance/`: exit 0. `git diff --name-only origin/main HEAD -- tests/acceptance/`: exactly `tests/acceptance/tests/platform_open/main.rs`, `tests/acceptance/tests/platform_open/support/swap.rs` and `tests/acceptance/tests/platform_open/swapped.rs`.

### Leftovers

Nothing of these can be removed without `rm`; all of it is ignored by git and goes with the worktree:

- `target/publish-034/` in the worktree: `case_67.log`, `check.log`, `clippy-linux.log`, `branch.diff`, the body of the pull request `pr-body.txt`, and the log of the run of `check-macos` when one ran.
- The build output of the worktree in `target/`; `cargo clean` clears it.

No container, image or volume was touched.
