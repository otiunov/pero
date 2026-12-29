# 134-config-sources: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 134-config-sources` of `docs/open-questions.md` (twenty-one assumptions, A1 to A21, and nine entries for the person).

### What to know first

- The task adds two functions to `pero-config`: `scan_space`, which reads the sources and the workflow files of a space folder, and `resolve_workdir`, which finds the folder of a working directory. With them come `WorkflowFile::read`, `SpaceScan::hides` and `SpaceScan::same_as`, three types and four error enums.
- No dependency is new. `crates/pero-config/Cargo.toml`, `Cargo.lock` and `tests/acceptance/Cargo.toml` do not change. The crate gets no Tokio and nothing of `pero-platform`: the functions are synchronous and use `std` only, and the caller chooses the thread (spec D3, D4).
- The task does not wait for 101 and does not depend on `pero-workflow`: it reads no YAML, and the size limit of a workflow file is passed in by the caller (spec D2).
- No contract change is needed, and no frozen test of 130, 131 or 132 has to change.
- The task is not split. One proposal goes to the board: widen 135-config-secrets-open so that the open that does not wait, which needs `pero-platform`, also serves `WorkflowFile::read` (spec D19 and section 10).
- The two findings of 131, design review 1, that the board passed on: finding 5 (space folders that hold one another) is spec D22 and case 58; finding 3 (a volume that ignores case) is spec D21 and case 59. In both the scan adds no rule of its own, and the report at the start is passed on to 300.
- One decision goes beyond the advice of 131: a working directory is found only when it is a folder that the user of the daemon may enter (spec D26, `WorkdirError::CannotEnter`). It costs one more question for the folder that is found and lets the check see a clone with a wrong mode before a step fails on it.
- The cases that depend on where the tests run say so on standard error and pass: case 26 does not run on macOS (a name that is not UTF-8 cannot be created there), and the cases 20, 21, 57 and the second part of 28 do not run as the user id 0. Case 59 runs everywhere and asks the volume which of its two expectations holds.

### What was checked with a prototype

A throwaway implementation of the specification in a scratch package that is no member of the workspace, with the acceptance cases written out as tests and a second test file of probes and timings. It ran on macOS only (APFS, a volume that ignores case); nothing ran on Linux.

- `cargo build --offline` and `cargo clippy --offline --lib -- -D warnings`, with the lints against `unwrap`, `expect`, `panic` and printing denied on the command line: both pass. The library has 550 lines without documentation comments.
- The 45 scratch tests of the cases pass (`cases-run-5.log`). They cover every case of kind A, so every expected value of `test-cases.md` came out of a run, including every message of the cases 3 to 6. What differs from the cases as written: the scratch tests wait for the two pipe cases with `recv_timeout` in the place of `wait_for`, print where a case writes to standard error, and group the cases differently.
- The probes (`probe-run-2.log`) gave the facts that the design rests on, on this machine: a folder `Pero` answers for the text `pero`; a name that is not UTF-8 cannot be created (error 92); a link that leads nowhere gives `NotFound`, one that leads in a circle gives error 62, a path through a file `NotADirectory`; a folder of mode `0o000` can be asked about and not listed, one of mode `0o400` can be listed while every question about an entry is refused; a question about the entry `.` of a folder is refused exactly when the folder cannot be searched (modes `0o000`, `0o400`, `0o600`) and answered for mode `0o100`; `set_modified` takes dates from before 1970 to 2100 and moves the change date; a rewrite in place with the same size and the same modification date gave another stamp here, through the change date, which the specification does not promise (T4); a replacement by rename with the same size and date gives another stamp; a read leaves the stamp alone; two Unicode forms of one name are one file here, listed with the bytes it was created with.
- Timings, a release build, the files in the cache of the system, the best of 20 scans: 100 files in one source 0.16 to 0.18 ms; 1 000 files 1.6 ms; 10 000 files 20 ms; 50 sources with 2 files each 1.2 ms. Reading every file once: 3.6 ms, 20 ms and 250 ms. A `WorkflowFile` is 104 bytes and a `FileStamp` 56; with the two texts of a path of about 95 bytes, a scan of 100 files holds about 25 KB. The error enums are 32 to 64 bytes.

Not checked by a run: anything on Linux; a volume that keeps case; a name that is not UTF-8; the user id 0; a file system that keeps whole seconds only; a network drive; a listing that fails at an entry, which no test can provoke (case 68 leaves it to the reviewer).

The acceptance test author does not read the scratch implementation: the tests are written from the specification. The developer may read it, and is free to ignore it.

### What ran, in order

All inside `target/design-134/proto` of the task worktree, each under `perl -e 'alarm shift; exec @ARGV'` with a limit, the output in a file. No run hit its limit, and no process of mine was left behind.

| Command | Result | Output |
| --- | --- | --- |
| `cargo build --offline` | passed | `build-1.log` |
| `cargo test --offline --release --test probe --no-run`, then the built binary | 2 passed | `probe-build.log`, `probe-run-1.log` |
| `cargo test --offline --release --test cases --no-run`, then the built binary | 42 passed, 1 failed: an expected size that I had written as 31 for a text of 30 bytes | `cases-build-1.log`, `cases-run-1.log` |
| The same after the correction, with the cases for letters and nested folders added | 45 passed | `cases-build-2.log`, `cases-run-2.log` |
| The same after `CannotEnter` was added | 45 passed | `cases-build-3.log`, `cases-run-3.log` |
| `cargo clippy --offline --lib -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::print_stdout -D clippy::print_stderr` | passed | `clippy-1.log` |
| `cargo test --offline --release --tests --no-run`, after the bound of `read` became a `usize` | failed to build: the probe file still had the old name of a type | `cases-build-4.log` |
| The same after the correction, then both built binaries | 45 passed; 2 passed | `cases-build-5.log`, `cases-run-5.log`, `probe-run-2.log` |

Not run: `scripts/check.sh` and the tests of the workspace. This step changes no code and no test, only the three files of the task folder and `docs/open-questions.md`.

### Leftovers

Nothing was removed with `rm` or in any other way. The build output of the scratch package was removed with `cargo clean`, run inside it. What is left is scratch under `target/`, which git ignores:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/design-134/proto/`: the scratch package (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `tests/cases.rs`, `tests/probe.rs`).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/design-134/`: the logs named above with `clean.log`, and two copies made for reading, `board.md` (the board, from `git show board:tasks/board.md`) and `spec-101.md` (the specification of 101, from its task branch).

`cargo clean` in the task worktree removes all of it, with the rest of `target/`. Nothing was written to the system temp directory except the temporary folders of the test runs, which the tests removed themselves.
