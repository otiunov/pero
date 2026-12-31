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
