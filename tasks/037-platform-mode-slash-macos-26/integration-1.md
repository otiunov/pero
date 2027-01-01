Verdict: approved

Integration 1 of `037-platform-mode-slash-macos-26`, step 5. Tested commit `7af360b`, the task branch as code review 1 approved it. The branch stands on main `07828a7`, which is the current main, so no update with main was made.

No finding. Nothing failed, so nothing was rerun: there is nothing under "Flaky" and nothing under "Failure in merged code". Nothing ran on macOS 26: that run is the publish session's (`spec.md`, section 13, V2 to V5).

## Safety checks

- `ls -d ~/.pero` at the start and at the end: `No such file or directory` both times.
- Free space on `/System/Volumes/Data`: 91 GiB at the start, before the whole check; 74 GiB before the container run.
- `ops_wire_prune case_67` ran alone and first. The `pero` binary was never started by hand.
- `pgrep -fl "pero wrapper|pero daemon"` after all the Mac runs: nothing (exit 1). Inside the container after its runs, as the test user and as its root: nothing (exit 1).
- `docker ps -a` after the run: no container. Only one container ran, `pero-linux-it1-037`, with `docker run --rm`.
- Nothing was pushed, no pull request was opened, and no workflow was started.

## The Mac

macOS 27 (Darwin 27.3.0), arm64, an ordinary user, in the worktree. Every output went to a file under `target/it1-037/out/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | `ok. 1 passed; 0 failed` |
| 2 | `scripts/check.sh`, whole, once (case 21) | Exit 0, `==> all checks passed`. 114 lines `test result:` (doc tests included); 4261 passed, 0 failed, summed over those lines. No line with `FAILED` or `panicked` |
| 3 | `cargo test -p pero-acceptance --test platform_mode_slash`, 20 times in a row, one call each (case 20) | 20 of 20 `test result: ok. 6 passed; 0 failed`, in 0.96 to 2.67 seconds. Every run printed the six lines of Q11. The 120 lines have 6 distinct texts, each seen 20 times: no later run differs from the first |
| 4 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (case 21; case 38 of 135) | Exit 0, no line that starts with `warning` or `error` |
| 5 | `git diff --exit-code main -- tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_mode tests/acceptance/tests/platform_open tests/acceptance/tests/platform_open_slash tests/acceptance/tests/platform_walk` (case 22) | Exit 0, nothing printed |
| 6 | `cargo test -p pero-acceptance --no-fail-fast --test platform --test platform_mode --test platform_open --test platform_open_slash --test platform_walk` (case 22) | 64, 27, 31, 6 and 24 passed, 0 failed: the numbers of main |
| 7 | `cargo test -p pero-platform -p pero-state -p pero-wrapper -p pero --no-fail-fast` (case 23) | 128, 151, 146 and 33 passed, 0 failed. The unit cases `mode::tests::case_7_…` to `mode::tests::case_11_…` and `fs::tests::case_12_…` passed |
| 8 | `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps` (case 23) | Exit 0 |

The six lines of `platform_mode_slash` from run 1 of row 3, in the order printed. Every other Mac run, and the run inside the check, printed the same six texts:

```text
platform_mode_slash: case 5, staging plain: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
platform_mode_slash: case 5, staging mode: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
platform_mode_slash: case 1, staging plain: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 1, staging mode: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 5, staging name: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
platform_mode_slash: case 1, staging name: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
```

So the system of the Mac refuses every such path by itself, the rename included, and the function refused nothing that the system had not refused already. That is what `test-cases.md` expects on a system without the fault (the note under the table of the new target) and what section 16 of `spec.md` names as a known limit.

Lines in the check log that say a case did not run, all from merged code and none in a target of this task: `config_sources: case 26 did not run` (the file system refuses a name that is not UTF-8), `platform_walk: case 13` and `case 14 did not run` (environment variables not set), `pero-config: a unit test of the scan did not run with a real name`, and `case 43 (f) did not run` (a unit test of `pero-state`, a name that is not UTF-8).

## Linux, in a container

`docker run --rm --name pero-linux-it1-037`, image `ubuntu:26.04`; kernel `7.0.12-linuxkit aarch64`, 12 processors, rustc 1.101.0. The container's root installed `build-essential curl tzdata python3 procps ca-certificates` and created the user `tester` (uid 1001); every cargo command ran as that user, under `timeout`, with `--locked --offline`. Volumes: `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (ext4; `TMPDIR=/e/it1-037/tmp`), `pero-linux-target-137` at `/tgt` (`CARGO_TARGET_DIR=/tgt/u037/t`, cleared with `cargo clean` before and after; the last clean removed 3640 files, 7.2 GiB). `--tmpfs /t:exec,mode=1777`, with `TMPDIR=/t/tmp` for the tmpfs run. The worktree was mounted read-only at `/src`; the dashboard pages were those that the Mac check of row 2 had built in `crates/pero-dashboard/pages/dist/` (`assets`, `index.html`), which the build script only reads. The two scripts are in `target/it1-037/linux/`.

| # | Command | Result |
| --- | --- | --- |
| L1 | `cargo test -p pero-platform`, ext4 (case 24) | `ok. 125 passed; 0 failed` |
| L2 | `cargo test -p pero-acceptance --no-fail-fast --test platform --test platform_mode --test platform_mode_slash`, ext4 (case 24) | 64, 27 and 6 passed, 0 failed |
| L3 | `cargo test -p pero-acceptance --no-fail-fast --test platform_mode_slash --test platform_mode`, tmpfs | 6 and 27 passed, 0 failed; `platform_mode_slash` in 0.04 seconds |
| L4 | `cargo test --workspace --no-fail-fast`, ext4 | Exit 0. 102 lines `test result:`; 4258 passed, 0 failed |
| L5 | `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0, no line that starts with `warning` or `error` |

Linux has 3 tests fewer than the Mac (4258 against 4261). All three are in the unit tests of `pero-platform` (125 against 128), where some tests exist on one system only, as on earlier branches.

On Linux the target printed its six lines three times (L2, L3, L4), 18 lines with 6 distinct texts, each seen 3 times. They are the same six texts as on the Mac, word for word:

```text
platform_mode_slash: case 1, staging plain: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 1, staging mode: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 1, staging name: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 5, staging plain: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
platform_mode_slash: case 5, staging mode: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
platform_mode_slash: case 5, staging name: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
```

(Sorted by text; the printed order differs from run to run because the tests run in threads.)

Lines in the Linux log that say a case did not run, all from merged code: `platform_walk: case 9, 11, 13, 14, 23, 24 did not run` (each names what this system or volume lacks) and `pero-config: a unit test of the stamp did not run`.

How the container differs from the Linux host of the pull request check (GitHub `ubuntu-latest`):

- The processor is aarch64 under the Docker Desktop kernel `linuxkit`; the host is x86_64. For x86_64 only the linter ran, from the Mac (row 4).
- The tests ran one command at a time from a script, not as `scripts/check.sh`. The dashboard build with bun and the formatting check did not run in the container.
- The temporary folders were on a Docker volume with ext4, and once on tmpfs.

## The freeze and the files

- `git diff --exit-code bbe0af4 HEAD -- tests/acceptance/`: exit 0, nothing printed.
- `git diff --name-status main...HEAD -- tests/acceptance/` shows exactly the seven files that `notes.md` lists, each as added: `atomic.rs`, `fixed.rs`, `main.rs`, `premise.rs`, `staged.rs`, `stagings.rs`, `support.rs` in `tests/acceptance/tests/platform_mode_slash/`. No other file under `tests/acceptance/` changes.
- `git diff main...HEAD --stat` lists only what W1 allows: `crates/pero-platform/src/mode.rs`, `open.rs` and `fs.rs`; `docs/open-questions.md`; the five documents of section 11 (`tasks/014-platform/spec.md` and `test-cases.md`, `tasks/018-platform-mode-nofollow/spec.md` and `test-cases.md`, `tasks/135-config-secrets-open/spec.md`); this task folder; and the seven new test files. No manifest, no lock file, nothing under `crates/pero-platform/src/sys/`.

## Not run

- Anything on macOS 26, where the fault was seen. Whether the function meets the fault there is first known from the `check-macos` run at publish (cases 25 and 26).
- Anything on an x86_64 Linux machine or on the GitHub host, other than the cross lint of row 4.
- Anything as the user 0.
- The stand-in for the fault (case 19) and seeded faults: they are the code reviewer's and the developer's, and were done in code review 1 and development 1. This step tests the tree as it is.
- `scripts/check.sh` inside the container: there the whole workspace ran with `cargo test` and `cargo clippy` alone.

## Leftovers

None is tracked by git, and none can be removed with the commands that `CLAUDE.md` lists.

- `target/it1-037/` in the worktree of the task: `out/` (the outputs of the runs) and `linux/` (two scripts).
- `target/doc/` in the worktree, from row 8; it is build output and goes with `cargo clean` of the worktree.
- In the Docker volume `pero-linux-ext4`: the folder `it1-037` with the empty folder `tmp`.
- In the Docker volume `pero-linux-target-137`: the folder `u037`, emptied with `cargo clean`.
