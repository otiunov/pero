Verdict: approved

# 017-platform-group-members: integration 1

Tested: the local branch `task/017-platform-group-members` at dc5f841 (code review 1 approved; it holds main 76ec104, which is also `origin/main`), in the task worktree, on the committed tree. `git status --porcelain` was empty before the first run and after the last. Machine: macOS 27.3, arm64, the pinned toolchain 1.101.0, under load from other sessions. Outputs are under `target/it1-017/`.

No finding. Nothing failed, no test was flaky, and no failure comes from merged code.

## Runs

Every test binary and the probe were started under `perl -e 'alarm shift; exec @ARGV' <seconds>`; no alarm fired.

| # | Command | Exit | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` (case 41; `check-1.txt`) | 0 | “all checks passed”: 56 test binaries, 2 242 passed, 0 failed, 0 ignored, 38.8 s. Its two lines “did not run” are of 134-config-sources (a file name that is not UTF-8 on macOS), none of this task |
| 2 | `platform_group_members`, the built binary, 10 runs (case 43; `acc-run-1.txt` to `-10.txt`) | 0 each | 15 passed each time; `finished in` 1.43, 1.47, 1.47, 1.49, 1.51, 1.58, 1.61, 1.66, 1.68, 1.70 s (information only). Standard error empty each time. `pgrep` for the patterns of Y11 empty after each run |
| 3 | The same with `/bin/dash` as `sh`: `PATH` = `target/it1-017/bin-dash/` holding only `sh` → `/bin/dash`, `ps` → `/bin/ps`, `python3` → the real interpreter of pyenv 3.12.9 (the developer's setup in `notes.md`), 2 runs (`acc-dash-1.txt`, `-2.txt`) | 0 each | 15 passed, 0.88 and 0.90 s; standard error empty, so no case reported “did not run” |
| 4 | `cargo test -p pero-acceptance --test platform_group_members --locked 2> target/it1-017/017-stderr.txt`, then `grep "did not run"` (case 44) | 0; grep 1 | 15 passed. `grep` printed nothing: no line “did not run” |
| 5 | Case 10 alone with `--nocapture` (`case10.txt`) | 0 | `Ok(true)` 22 600 times, `Unsettled` 0 times, `Ok(false)` 101 times |
| 6 | Unit tests of `pero-platform`, the built binary (`t-unit.txt`) | 0 | 70 passed (31 of 014, 39 new); standard error empty, so unit case 25 (d) ran |
| 7 | The frozen target `platform` of 014 (`t-platform.txt`) | 0 | 64 passed |
| 8 | `--test wrapper_run` (`t-wrapper_run.txt`) | 0 | 22 passed |
| 9 | `--test wrapper_logs` (`t-wrapper_logs.txt`) | 0 | 25 passed |
| 10 | `--test skeleton` (`t-skeleton.txt`) | 0 | 43 passed |
| 11 | `--test api_server` (case 47; `t-api_server.txt`) | 0 | 48 passed |
| 12 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (case 42; `clippy-linux.txt`) | 0 | No warning. It was served from the cache of earlier sessions, so in addition: |
| 13 | The same lint for `-p pero-platform -p pero-acceptance --all-targets`, Linux target, in a fresh target folder `target/it1-017/clippy-target` (`clippy-linux-fresh.txt`) | 0 | Both crates checked anew for Linux, no warning |
| 14 | `cargo build --workspace --locked` (`build.txt`) | 0 | |
| 15 | `cargo build --workspace --locked --release` (`build-release.txt`) | 0 | The release profile compiles the new `unsafe` code of `src/sys/macos.rs` |
| 16 | `git diff --exit-code a8573764d837d6c3902ba03e297b67e5891f3949 HEAD -- tests/acceptance/tests/platform_group_members` | 0 | Empty: the frozen tests are unchanged |
| 17 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | 0 | Exactly the 8 files of that folder, all added: `chain.rs`, `groups.rs`, `interface.rs`, `leaver.rs`, `main.rs`, `source.rs`, `support.rs`, `threads.rs`. No other change under `tests/acceptance/` |

Also confirmed from the diff against `origin/main`: `src/signal.rs`, `src/process.rs`, `src/sys/procfs.rs`, every `Cargo.toml` and `Cargo.lock` are unchanged; the added lines under `crates/` and `tests/` that name `kill`, `raise`, `SIGSTOP` or `SIGCONT` are all text in the frozen `source.rs` (the strings that case 14 searches for) and its comments, and no call.

## The cases of kind C and I

| Case | How it ran | Result |
| --- | --- | --- |
| 41 `scripts/check.sh` | Run 1 | Exit 0 |
| 42 lint for the other system | Runs 12 and 13 | Exit 0 |
| 43 ten runs of the target, `pgrep -fl pero-017` after each | Run 2 (the binary that `cargo test` builds, started directly under an alarm) | 15 passed each time; `pgrep` empty after each run |
| 44 the lines “did not run” | Run 4 | None, as expected on this machine (`python3` is there, the join of case 12 is accepted) |
| 45 the three looks of Y11 after everything | After the last run: `pgrep -fl pero-017`, `pgrep -fl platform_group_members`, `pgrep -fl "/out/pero_platform-"`, and `it1-017`, `pero wrapper`, `pero daemon` | Each exited with 1 and printed nothing |
| 46 the pull request check on Linux | Cannot run here: it is the first run of the Linux reading against a real `/proc`, and it runs when the task is published. The developer session that publishes reads the job log for `platform_group_members` and the unit tests of `pero-platform`, as the case says | Not run |
| 47 the end-to-end targets | Runs 8 to 11: `skeleton`, `wrapper_run`, `wrapper_logs`, `api_server` | All pass, as on main |

## Probe

A scratch cargo project of its own, `target/it1-017/probe/` (empty `[workspace]`, a copy of the workspace `Cargo.lock`, `pero-platform` by path, `libc` for `getpgrp` and `tempfile` for the chain script), built with `--release` into `target/it1-017/probe-target/`. Nothing of it is in the source tree or committed. Every process it starts is `sh -c 'read line' pero-017-it1-<role>` on a pipe whose only writing end the probe holds (the members of one group share one pipe, the member kept alive has its own), or a link of a bounded chain that ends by itself; the probe calls `Child::wait` only after `process_start` showed the child ended (or, in the churn, from a thread after the pipe was closed). It looks only at groups of its children, its own group, the id of a child it started, and 2 147 483 647. It sends no signal. Outputs: `probe-1.txt`, `probe-2.txt`, `probe-3-1.txt`, `probe-3-2.txt`. Every answer was the expected one; no `Unsettled` and no other error appeared in any look.

| Scenario | Answers |
| --- | --- |
| Id 2 147 483 647 | `Ok(false)`, `Ok(false)`; 200 looks all `Ok(false)` |
| The probe's own group (from `getpgrp`) | `Ok(true)`; 200 looks all `Ok(true)` |
| A running child in the probe's group, its id as group | `Ok(false)`; after it was collected `Ok(false)` |
| Leader alone | running `Ok(true)`; ended and held `Ok(false)` twice (200 looks all `Ok(false)`); collected `Ok(false)` |
| Leader ended while a member lives | both run `Ok(true)`; leader ended and held `Ok(true)`; leader collected, member runs `Ok(true)` (200 looks all `Ok(true)`); member ended and held `Ok(false)`; the look directly after the member was reaped `Ok(false)`, and again `Ok(false)` |
| Leader with 1, 100 and 1 000 members: (a) all run, (b) all but the last member ended and held, (c) all ended and held, (d) all collected | `Ok(true)`, `Ok(true)`, `Ok(false)`, `Ok(false)` for every size, and all 200 timed looks of each step agreed. With 1 000 members the macOS list buffer grows from 64 through 128, 256 and 512 to 1 024 entries |
| 300 members end and are reaped by a second thread while the probe looks in a loop; one held member stays alive (2 runs) | 10 245 and 10 099 looks, every one `Ok(true)`: no wrong “no” while a held member lived. Then the kept member ends: 1 and 3 `Ok(true)`, then 2 000 `Ok(false)`; no `Ok(true)` after the first `Ok(false)`. After collecting `Ok(false)` |
| A chain of 1 000 short processes, case 10 with more links (2 runs, 3.9 and 4.2 s) | 174 125 and 185 449 times `Ok(true)`, then 2 000 times `Ok(false)`; no `Ok(true)` after the first `Ok(false)`, no `Unsettled`. After collecting `Ok(false)` |

The time of one look, release build, 200 looks each, median (min to max), as information:

| Group | 1 member | 100 members | 1 000 members |
| --- | --- | --- | --- |
| (a) all run, `Ok(true)` | 26 µs (18 to 127) | 37 µs (30 to 173) | 106 µs (73 µs to 2.3 ms) |
| (b) one runs, the rest ended and held, `Ok(true)` | 33 µs (19 to 53) | 44 µs (39 to 98) | 119 µs (97 to 429) |
| (c) all ended and held, `Ok(false)`, two lists | 38 µs (32 to 52) | 101 µs (88 to 177) | 513 µs (431 to 855) |
| (d) collected, no group, `Ok(false)` | 18 µs | 18 µs | 18 µs |

Other looks: id 2 147 483 647, 68 µs median; the own group, 54 µs; a leader that runs, 43 µs; the ended, held leader alone, 37 µs. They agree with C1 (21 to 42 µs) for the small groups; the cost grows with the size of the group, not with the number of processes of the machine.

What the probe could not show: the cut-list path with a member that only a cut list would lose. As the acceptance author measured, macOS lists running processes before ended ones, so in (b) the one running member is found early whatever the buffer; the growth itself and the answer above 64 entries are what the probe shows.

## Flaky

None.

## Failure in merged code

None.

## Not run

- Everything of Linux against a real `/proc` (case 46): `src/sys/linux.rs`, the real folder and files behind acceptance cases 3 to 13, and the Linux witness of case 11. The Linux branch was linted for `x86_64-unknown-linux-gnu` (runs 12 and 13); its first real run is the pull request check.
- A stopped member as a real process (it needs a signal, Y9), a process of another user in a group, a sandbox, and group 1.

## Signals, processes and what is left

- No signal was sent by any means: no `send_signal`, no `libc::kill`, `killpg` or `raise`, no `Child::kill`, no `kill`, `pkill` or `killall` in a command, not with signal 0. The prototype of the design was not built or run. The targets of earlier tasks that signal their own children (014 `platform`, `wrapper_run`, `wrapper_logs`, and those inside `scripts/check.sh`) ran only on the committed tree, as they are.
- After every run of a target or of the probe that starts children, `pgrep -fl 'pero-017|platform_group_members|/out/pero_platform-|it1-017'` printed nothing; at the end each pattern of Y11, `it1-017`, `pero wrapper` and `pero daemon` printed nothing. No process was left.
- Left under the worktree, ignored by git, removable with `cargo clean`: `target/it1-017/` (449 MB: the outputs named above, `bin-dash/` with three symbolic links, the probe project, its build folder `probe-target/` and the lint folder `clippy-target/`), and the release build in `target/release/`. Nothing in the source tree, nothing in the system temp directory (the chain script lived in a `tempfile::tempdir()` that removed itself), and nothing that only `rm` can delete.
