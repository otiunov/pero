Verdict: approved

# 204-engine-cancel: integration tests, iteration 1

Tested head: `64db29f` on the local branch `task/204-engine-cancel` (code `c89e3a2`, development notes `c6e8c91`, code review 1 approved). The branch is one commit behind main (`18b3f04`, task 153), and main was not merged in: the publish step does that.

## Findings

None. Every command below passed on macOS and on Linux, each at its first run. No test failed, so nothing was rerun and nothing is flaky. No failure comes from merged code.

One observation, not a finding: inside the whole check on Linux, the `engine_cancel` program took 11.52 s, where its other eleven Linux runs took 0.02 to 0.04 s and its Mac runs took 0.23 to 0.26 s. All 109 tests passed in that run too, well inside the 60 s watchdog of the harness. During that part of the run, the Mac's own whole check was running on the same host, so the container's virtual machine had CPU contention. The output has no time for each test, so the slow test cannot be named.

## Order of the runs

On both systems:

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67` ran alone, before any other test program.
2. `cargo test -p pero-engine --lib` ran next, then the seven in-process engine targets, one command each.
3. Only after those were green did the six real-wrapper targets run, each as its own command under a limit of 600 s. None was interrupted, and after each one `pgrep -fl "pero wrapper"` found nothing.
4. Then the ten rounds of `engine_cancel` and the whole check ran.

Every cargo command ran with `--locked`, under `timeout`, and wrote its output to a file. In the container the commands also had `--offline` and `CARGO_NET_OFFLINE=true`.

## macOS (the worktree)

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-engine --lib` | 146 passed |
| `engine_cancel`, `engine_adopt`, `engine_core`, `engine_retries`, `engine_hooks`, `engine_check`, `engine_notice` | 109, 116, 72, 27, 64, 48, 56 passed |
| `engine_cancel_real`, `engine_core_real`, `engine_retries_real`, `engine_hooks_real`, `engine_adopt_real`, `engine_notice_real`, one command each | 3, 8, 2, 3, 3, 2 passed |
| `engine_cancel`, ten more rounds, one cargo command per round | 109 passed in every round |
| `scripts/check.sh` (limit 2700 s) | exit 0, `all checks passed`; 103 test programs, 5052 passed, 0 failed, 0 ignored; no `FAILED`, no `panicked at` |

## Linux (container)

The container was `pero-linux-int1-204`, running `ubuntu:26.04` on kernel `7.0.12-linuxkit` aarch64 with 12 processors, `rustc 1.101.0` and Bun 1.5.0.

Setup:

- It was started with `docker run --rm --init --memory 12g` under an outer `timeout`.
- The volumes were `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (not used), and `pero-linux-target-137` at `/tgt`. The build went to `/tgt/u204i/t`.
- `--tmpfs /t:exec,mode=1777` held the temporary folders.
- The worktree was mounted read-only at `/src`. `scripts/check.sh` writes the dashboard build into the tree, so the tree was copied to `/t/src`, leaving out `target`, `node_modules` and the dashboard `dist`.
- Root installed `build-essential curl tzdata python3 unzip procps` and created the user `tester` (1001). Everything else ran as that user.

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-engine --lib` | 146 passed |
| the seven in-process engine targets, one command each | 109, 116, 72, 27, 64, 48, 56 passed |
| the six real-wrapper targets, one command each, limit 600 s | 3, 8, 2, 3, 3, 2 passed; after each, no `pero wrapper`, `pero` or `sleep` process |
| `engine_cancel`, ten more rounds, one command per round | 109 passed in every round |
| `scripts/check.sh` (limit 3600 s): dashboard install and `bun run check`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, build, `cargo test --workspace --locked --no-fail-fast` | exit 0, `all checks passed`; 103 test programs, 5049 passed, 0 failed, 0 ignored |

This is the first run of the tests of the whole workspace on Linux with this change. With `tzdata`, `curl` and `python3` installed, the six targets that lacked a package during code review 1 ran and passed: `workflow_cron`, `config_system_space`, `config_spaces`, the unit tests of `pero-workflow`, `api_server` and `platform_group_members`.

The Linux check has 3 tests fewer than the Mac check. The only difference is the unit tests of `pero-platform` (154 on Linux, 157 on the Mac), which have tests for one operating system only. That crate is not part of this task.

At the end of the container run:

- The runner ended with `failed 0` and `runner exit 0`.
- The home folder of `tester` had no `.pero` at the start or at the end.
- `cargo clean` of `/tgt/u204i/t` removed 18.5 GiB.

## Repeated runs: cases 16 and 57

`engine_cancel` ran 12 times on each system: once on its own, ten rounds, and once inside the whole check. The five tests below passed in all 24 runs:

- `steps::case_16_a_start_sequence_after_its_open_attempt`
- `hooks::case_57_an_entry_before_its_open_attempt`
- `hooks::case_57_an_entry_whose_lookup_fails`
- `hooks::case_57_an_entry_after_its_open_attempt`
- `hooks::case_57_an_always_entry_before_its_open_attempt`

No test of the target failed in any run.

## Command cases of `test-cases.md` (section M)

| Case | Result |
| --- | --- |
| 83: `--test engine_cancel`, a command of its own, green before 108 | passed: 109 of 109, 12 runs on each system |
| 108: `--test engine_cancel_real`, its own command, limit of at least ten minutes, not interrupted | passed: 3 of 3 on each system, alone and inside both whole checks |
| 84: the frozen targets, in-process first, then the real-wrapper targets; the change of section 9 | passed; details below this table |
| 85: `cargo test -p pero-engine --lib` | passed: 146 on each system |
| 86: `scripts/check.sh` | passed on macOS and on Linux |
| 87: no process of a test is left | `pgrep -fl "pero wrapper"` and `pgrep -fl sleep` found nothing on the Mac after each real-wrapper run and after the check. In the container the same checks, plus `pgrep -fl pero`, found nothing. Nothing was signalled |

Details of case 84:

- All the frozen targets passed, in-process first and then the real-wrapper targets, one command each.
- `git diff --numstat main -- tests/acceptance/tests/engine_adopt/adopting.rs` prints `3 32`.
- `engine_adopt` builds without a warning and runs 116 tests, none of them case 7.
- `git grep CancelRequested -- tests/acceptance crates` finds nothing.
- `git diff --stat main...HEAD -- tests/acceptance/` names `engine_adopt/adopting.rs` and the 17 files of `engine_cancel/` and `engine_cancel_real/`, and nothing else.
- The two-dot form `git diff --stat main -- tests/acceptance/` also lists `tests/acceptance/tests/mcp/`. That is only because main has moved one commit ahead (task 153), and the branch changes no file there.

## The freeze

- `git diff --exit-code 0ba1b90 HEAD -- tests/acceptance/` exits 0.
- `git diff main...HEAD --stat` under `tests/acceptance/` shows exactly the 18 files that `notes.md` lists.
- Outside the task folder and `docs/open-questions.md`, the branch changes only the 14 files under `crates/pero-engine/`. `Cargo.lock` and the root manifest are unchanged.

## Not run, and why

- **No case was tried by hand through the binary.** The binary does not serve `RunCancelRequest` yet (`crates/pero/src/backend.rs`, `not_served!`), so no command reaches `Engine::cancel`; task 304 wires it. The brief also forbids starting `pero` by hand.
- **No seeded faults.** Faults are not the integration tester's job, and the brief forbids seeding one against a real-wrapper target.
- **The lightness budget** was measured only by what the workspace already tests inside both whole checks. This task adds no measurement.

## Secrets

No saved output contains the made-up secret text `not-real`.

## Left on disk

- `target/int1-204/` in the worktree, which git ignores:
  - the logs in `logs/`
  - `mac-repeat.sh`
  - `linux/outer.sh`, `linux/inner.sh` and `linux/run-1.log`
- In the volume `pero-linux-target-137`, the empty folder `/tgt/u204i`. Its build output was removed with `cargo clean`, and only `rm` removes the folder.
- No container is left, and no volume or image was created.
- `~/.pero` did not exist at the start or at the end.

## Rules and slips

- Nothing was pushed. No `rm`, `kill` or docker removal command was run. No command was refused.
- The container used the network for `apt-get`, the Bun installer and `bun install`, as earlier container runs did. Every cargo command was offline.
- No more than four test programs ran at once. Three in-process Mac targets ran in parallel before the container started. After that, the Mac runs and the container overlapped, and this overlap is the likely cause of the slow run described under Findings.
