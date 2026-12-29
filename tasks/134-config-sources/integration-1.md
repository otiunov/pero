Verdict: approved

# Integration tests 1 of 134-config-sources

Tested: the local branch `task/134-config-sources` at 339d74f (code review 1), as it is: main ba6a6c4 merged in at 5c1d5d3, not updated with the current main 2ffd336. Machine: macOS (Darwin 27.3), arm64, APFS on a volume that ignores case, the user id 502. Every command had a time limit; long output went to files under `target/it1-134/`. No run hit its limit.

No finding. Nothing failed, so no failure output follows. Nothing was flaky.

## What ran

| # | Command | Exit | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` (whole: dashboard install and check, `cargo fmt --check`, clippy, build, `cargo test --workspace --locked`) | 0 | `all checks passed`; 54 Rust test binaries, 2 114 passed, 0 failed, 0 ignored (`check.log`) |
| 2 | `cargo test -p pero-acceptance --locked --test config_sources` | 0 | 60 passed, 0 failed |
| 2 | the built binary `target/debug/build/pero-acceptance/2cc760528bc3b023/out/config_sources-2cc760528bc3b023`, four more times under `perl -e 'alarm shift; exec @ARGV' 300` | 0, 0, 0, 0 | 60 passed each time, 1.31 to 1.50 s; five runs in all, no failure in any (`cs-run-2..5.*`) |
| 2 | `cargo test -p pero-acceptance --locked --test config_main` | 0 | 62 passed |
| 2 | `cargo test -p pero-acceptance --locked --test config_spaces` | 0 | 72 passed |
| 2 | `cargo test -p pero-acceptance --locked --test config_secrets` | 0 | 64 passed |
| 2 | `cargo test -p pero-acceptance --locked --test skeleton` | 0 | 43 passed: the end-to-end skeleton builds and passes |
| 3 | `cargo test -p pero-config --locked` | 0 | 72 passed (unit), 0 doc tests |
| 3 | `cargo test -p pero-config --locked -- --nocapture` | 0 | 72 passed |
| 4 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | 0 | no warning |
| 4 | `cargo build --workspace --locked` | 0 | built |
| 7 | the probe of section “Probe” | 0 | 49 checks passed, 0 failed |
| 8 | `git merge-tree --write-tree --name-only origin/main HEAD` (origin/main = main = 2ffd336) | 0 | tree 87316bf, no conflicting path |
| 9 | `git diff --exit-code b16e4e9a287d9c1c02430cf20e66246c83250303 HEAD -- tests/acceptance/tests/config_sources` | 0 | empty: the freeze holds |
| 9 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | 0 | exactly the 12 added files of `tests/acceptance/tests/config_sources/` (`files.rs`, `folder.rs`, `limit.rs`, `main.rs`, `reading.rs`, `result.rs`, `sources.rs`, `stamps.rs`, `support.rs`, `surface.rs`, `volumes.rs`, `workdir.rs`), all `A`; no other file under `tests/acceptance/` |

### Standard error

- `config_sources`, every one of the five runs, exactly one line: `config_sources: case 26 did not run: the file system refuses a name that is not UTF-8 (part a, on Macos): Illegal byte sequence (os error 92)`. No line for the cases 20, 21, 28 and 57 (they ran: not the user id 0) and no line of case 38 (the date before 1970 was taken).
- `config_main`, `config_spaces`, `config_secrets`, `skeleton`: nothing beyond the lines of cargo.
- `cargo test -p pero-config`, with and without `--nocapture`, exactly one “did not run” line: `pero-config: a unit test of the scan did not run with a real name: the file system refuses a name that is not UTF-8: Illegal byte sequence (os error 92)`. No line of the access date test (it ran: macOS).
- `scripts/check.sh`: the same two lines, nothing else.

## Kind C cases 63 to 67

- **63** (W1): `scripts/check.sh` exits 0. Passed.
- **64** (W2, W5): `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/tests/config_secrets` prints nothing, exit 0; the three targets pass (62, 72, 64), among them the tests of 130 and 132 that read every file below `crates/pero-config/src`. Passed.
- **65** (W3, D2 to D4): `git diff --exit-code main...HEAD -- crates/pero-config/Cargo.toml Cargo.lock tests/acceptance/Cargo.toml` and the same against the branch point ba6a6c4 print nothing, exit 0. The two-dot form against the current main (2ffd336) shows `Cargo.lock | 2 --`: those are the two lines that 154-api-stub added to main after the branch point, not a change of this branch; the merge of main in the publish step brings them in. `cargo tree -p pero-config -e normal --locked` names none of `tokio`, `pero-platform`, `pero-workflow`, `log`, `clap` (0 matches). Passed.
- **66** (W4): `git diff --name-only main...HEAD` lists 21 paths, all in `crates/pero-config/src/`, `docs/open-questions.md`, `tasks/134-config-sources/` and `tests/acceptance/tests/config_sources/`; none outside section 9. Passed.
- **67**: the target passes, five times; the one line of case 26 is above. Passed.
- The forbidden texts (W5, and the code rules): no file below `crates/pero-config/src` holds `unsafe_code` or `target_os`; no line names `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var` or `env::remove_var`; outside the test modules `sources.rs` and `workdir.rs` hold no `unwrap(`, `expect(`, `panic!`, print macro, `static`, `canonicalize`, `symlink_metadata`, clock, thread or Tokio.

## Probe

A scratch crate `target/it1-134/probe/` (an empty `[workspace]` table of its own, so no member of the workspace; its own target folder; a copy of the workspace `Cargo.lock`), depending on `pero-config` by path and using public items only. Built with `cargo build --release --offline` (exit 0, no warning) and run under `perl -e 'alarm shift; exec @ARGV' 300` (exit 0, `probe-run-1.log`). It made its tree in `$TMPDIR/it1-134-probe-<pid>/` and removed it at the end (checked: gone). Every call that could hang ran on a thread with a 60 s `recv_timeout`; none came near it.

- **A real-looking space folder**: two sources `billing` and `crm`, each with a `.git` folder of 269 entries, `README.md`, `docs/nested/deep/more.yaml`, a hidden `.env.example`, and a `pero` folder with `nightly.yaml`, `hourly.yml`, `Report.YAML`, `.nightly.yaml.swp`, `nightly.yaml~`, `#nightly.yaml#`, `nightly.yaml.bak`, `.DS_Store`, `README.md`, `schemas/result.yaml`; beside them in the space folder `README.md`, `.hidden` and an empty `notes/`. The scan gives exactly the two sources and the six workflow files, byte-sorted (`Report.YAML`, `hourly.yml`, `nightly.yaml` per source), each with its source root, and no fault. A second scan is `same_as` the first in both directions; a scan of the folder with a `/` at its end gives the same paths and is `same_as`.
- **One change at a time** (dates set with `File::set_modified`, never by waiting): content changed with its size: not `same_as`, size 7, the other stamps unchanged; a file added: not `same_as`, 4 files; the file removed: not `same_as` the scan with it, and `same_as` the scan before it was added; a date moved to another moment: not `same_as`, size kept, the next scan `same_as` it; a file replaced by rename with the same size and modification date: another stamp, not `same_as`; a `notes.txt` and a `.c.yml.swp` added: `same_as` (R6); a read of every file: `same_as` (T2).
- **Cost, as information only, no verdict**: system calls were not counted (`dtruss` needs root). Wall time of a release build, files in the system cache, the machine under load from other sessions: 1 000 scans of one source with 100 files 171 ms, so 0.17 ms per scan (the designer: about 0.2 ms); 1 000 scans of 50 sources with 2 files each 1.19 s, so 1.19 ms per scan (the designer: 1.2 ms); reading the 100 files once 2.1 ms (the designer: 4 ms).
- **`read`**: the bytes of a file with a byte order mark and a NUL inside come back unchanged, also with the bound equal to the size; a bound of 10 gives `TooLarge` (`the workflow file <path> has more than 10 bytes`); a file that grew after the scan gives its new bytes while the kept stamp still says 5, and `TooLarge` for a bound below the new size; a removed file gives `Read` with the kind `NotFound` (`cannot read the workflow file <path>: No such file or directory (os error 2)`).
- **`resolve_workdir` as task 200 will call it** (`OWN`, `MAIN` the two apps roots in that order, `SRC` the source root), each text as returned:
  - `only-own`: `Ok(OWN/only-own)`; `only-main`: `Ok(MAIN/only-main)`; `both`: `Ok(OWN/both)`, the first root wins;
  - `nowhere`: `the working directory "nowhere" is not found: nothing is at OWN/nowhere, MAIN/nowhere`;
  - `./x`: `Ok(SRC/x)`; absent: `Ok(OWN)`;
  - `/etc`: `the working directory "/etc" is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./`;
  - `a/../b`: `the working directory "a/../b" holds the path component ".."`;
  - the empty text: `the working directory is empty: leave it out to run in the apps root itself`;
  - `./x` with no source root: `the working directory "./x" is relative to the source of the workflow, and the workflow has no source root`.
- **Things that must not hang**: in one space folder, a named pipe `a/pero/a.yaml`, a link loop as a source (`loopsrc -> loopsrc`), a link loop as a workflow file, a link `a/cycle -> a` and `a/pero/up -> <space>`, a link `ext` to a folder outside the space that holds `pero/out.yaml`, and `a/pero/linked.yaml` linking to a file outside. The scan returns at once: sources `a`, `ext`; files `a/pero/linked.yaml`, `a/pero/ok.yaml`, `ext/pero/out.yaml`; faults `NotAFile` at the pipe (not opened), `Read` at `a/pero/loop.yaml` and at `loopsrc` (`Too many levels of symbolic links (os error 62)`); `hides` is true for the pipe. The cycle links are never followed deeper (C4).
  - D19: a kept `WorkflowFile` whose path became a named pipe after the scan: `read` returns at once with `NotAFile` (`the workflow file <path> is not a regular file`), as B2 step 1 says. The window that D19 names (a regular file at the question, a pipe at the open) was not provoked: it needs a race that a probe cannot set up without waiting; it is the accepted window of the specification, proposed for task 135.
  - A space folder that is a named pipe: `ScanError::NotAFolder`, at once. `resolve_workdir("./loop")` through a link loop: `Read`, `cannot look at SRC/loop, where the working directory "./loop" leads: Too many levels of symbolic links (os error 62)`. `./out/pero` through a link out of the source: `Ok(SRC/out/pero)`, the path through the link (L10, D27).

## What did not run

- **Linux**: no test ran there (only the linter, for the Linux target). Not seen: frozen case 26 and the unit test with real names that are not UTF-8, the Linux branch of the access date unit test. The GitHub check of the pull request is their first run.
- **The user id 0**: the branches of the cases 20, 21, 28 (second part) and 57 that pass over for root did not run.
- **A volume that keeps case**: case 59 ran with `folds` true only.
- A file system with whole-second dates, a network drive, a listing that fails at an entry.

## Processes and leftovers

No run hit its limit. `pgrep -fl 'pero_config-|config_sources-|it1-134'` shows no process of this worktree. Nothing was deleted except by the tests and the probe inside their own temporary folders; no probe folder is left in the system temp directory. Left under `target/`, which git ignores, and removed by `cargo clean`:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/it1-134/`: the logs named above and the probe crate `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`, and its build output in `probe/target/`).
