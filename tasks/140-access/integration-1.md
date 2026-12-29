Verdict: approved

# 140-access: integration tests, iteration 1

Run on macOS (Darwin, user id 502), in the task worktree, on the local branch `task/140-access` at 25d878e. Every command ran under a time limit, long output went to `target/it1-140/`, and no run reached its limit.

## Findings

None. No test failed, and nothing was flaky.

## The branch and main

- `git fetch -q origin`, then `git merge-base --is-ancestor origin/main HEAD`: exit code 0. `origin/main` is 3423232, the commit the branch already holds. Main had not moved, so no merge was made and nothing conflicted.

## What was run

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` | Exit code 0, “all checks passed”. 45 result lines: 1 557 passed, 0 failed, 0 ignored. `access`: 56 passed. `pero-access` unit tests: 12 passed (`check.log`) |
| 2 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0 (`clippy-linux.log`) |
| 2 | `cargo build --workspace --locked` | Exit code 0 (`build.log`) |
| C 57 | `scripts/check.sh` | Exit code 0 (row 1) |
| C 58 | `cargo tree -p pero-access --edges normal --depth 1 --locked` | Four lines: `pero-contracts`, `pero-platform`, `thiserror v2.0.24`, `tokio v1.55.1` |
| C 59 | `grep -l 'pero-access' crates/*/Cargo.toml tests/acceptance/Cargo.toml` | `crates/pero-access/Cargo.toml` and `tests/acceptance/Cargo.toml` only. No crate of the binary names it (W3) |
| C 60 | `git diff --stat origin/main...HEAD`, `git diff origin/main...HEAD -- Cargo.lock` | 31 files, all paths of spec section 13: `crates/pero-access/**`, `Cargo.lock`, `docs/open-questions.md`, `tasks/140-access/**`, `tests/acceptance/Cargo.toml`, `tests/acceptance/tests/access/**`. `Cargo.lock`: `"pero-access",` between `"jsonschema",` and `"pero-api",` in `pero-acceptance`, and the list `pero-contracts`, `pero-platform`, `thiserror`, `tokio` in `pero-access`. No `[[package]]` added, no other line changed |
| C 61 | `grep -rnE 'unsafe\|cfg\(target_os\|libc::\|log::\|println!\|eprintln!\|dbg!\|thread::spawn\|tokio::time\|SystemTime\|Instant\|std::fs\|std::env\|std::net\|std::process' crates/pero-access/src` | No line (grep exit code 1). `unsafe_code` and `target_os` are not there either (case 81 of 010) |
| C 62 | `cargo clippy -p pero-access --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0 (`case-62.log`) |
| C 66 | `cargo clippy -p pero-acceptance --test access --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0 (`case-66.log`) |
| C 63 | The built binary of `access` run twenty times in a row, each under `perl -e 'alarm shift; exec @ARGV' 300` | 20 of 20 passed, 56 tests each, 0.01 to 0.02 s a run (`case-63.log`) |
| I 24–26 | `cargo test -p pero-acceptance --locked --test access real_system -- --nocapture` | 3 passed: `case_24_…`, `case_25_…`, `case_26_…` (`kind-i.log`). They also ran in rows 1 and C 63 |
| 4 | `cargo test -p pero-acceptance --locked --test skeleton` | 43 passed (`skeleton.log`) |
| 5 | The built binary of `access` five times, and the built unit test binary of `pero-access` twenty times, each under an alarm of 300 s | `access`: 5 of 5 passed, 56 tests each. Unit tests: 20 of 20 passed, 12 tests each, 0.00 s a run (`repeat-access.log`, `repeat-unit.log`). The tests that hold a lookup never reached their watchdog |
| 6 | `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/` | Empty, exit code 0 |
| 6 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | `M tests/acceptance/Cargo.toml`, and `A` for the 13 files in `tests/acceptance/tests/access/` (`answers.rs`, `check_all.rs`, `check_space.rs`, `command.rs`, `identity.rs`, `kept.rs`, `main.rs`, `mapping.rs`, `real_system.rs`, `support.rs`, `surface.rs`, `waiting.rs`, `who.rs`). Nothing else. These are exactly the files that `notes.md` lists |

After every run, `pgrep -fl 'pero_access-|access-d2a9c0ad'` showed no process of this worktree.

## Integration probe with the merged code

`pero-access` has no caller in the binary yet: 153 and 300 will wire it, as spec section 8 says. So I wrote a probe under `target/it1-140/probe/`. It is a package outside the workspace (it has an empty `[workspace]` table) that depends by path on `pero-access`, `pero-contracts` and `pero-platform`. It uses only their public items and was built with `--offline` against a copy of the workspace `Cargo.lock`. It starts no daemon and no wrapper, opens no network connection and sends no signal. It looks up only the user that runs it, plus user ids near 4 000 000 000 that nobody has. The output is in `probe-run.log`: **30 passed, 0 failed**.

- **The caller.** The probe binds a Unix socket in a `tempfile` folder that removes itself, connects to it, and reads the peer with `UnixStream::peer_cred()`. That is how the merged server of 150 reads it (`crates/pero-api/src/server/serving.rs:30`): `pero_platform` itself has no peer function. The peer user id is 502, which equals `pero_platform::current_uid()`, and becomes `Caller::Local { uid: 502 }`.
- **The authenticator** is `LocalUsers::new(Arc::new(pero_platform::SystemClock::new()), daemon_uid)`, the real clock and the user database of the system.
  - With a daemon whose user id nobody has, the caller is `Identity::new(name, groups)` with the 13 groups that `pero_platform::user_by_uid` gives. It is no owner, and `actor()` is `Actor::User { name }` (N3, I3).
  - With `daemon_uid` set to 502, the caller is `Identity::owner(name, groups)` (N4).
  - An absent user id is `unauthenticated`, 401, `no user has the user id <n>`, also for a request without a space (N5, D1, A14).
- **The mapping**, built with `AccessMap::new` as spec section 5.4 gives it. It has no administrator and these spaces: `team` gives the probe user `member`; `ro` gives the probe user's first group `reader`; `other` gives another user `member`; `system` has no grant. `names_other_than(name)` is true (M3).
- **`admit`** was asked for a command of each level. For the reader level I used `run_list` and for member `run_start`. No contract command asks for `administrator` (016, D27), so the probe has a command of its own with `LEVEL = Administrator` (`probe_admin`).
  - Granted space `team`: the reader and member commands are admitted with `{team: member}`. The administrator command is `forbidden`, 403: `probe_admin needs the level administrator in the space team, and the caller has the level member` (Z2, Z3, D4, 5.7).
  - Space `ro`, granted by a group: reader is admitted with `{ro: reader}`. Member is `forbidden`: `run_start needs the level member in the space ro, and the caller has the level reader`.
  - Not granted (`other`, `system`) and not existing (`nowhere`): at all three levels the answer is `ApiError::new(NotFound, "no space <x> is visible to the caller")`, 404. It is never `forbidden`, and a space that is there and one that is not give the same answer apart from the name the request carries (Z1, D20, E3).
  - Without a space: `daemon_status` is admitted with `{ro: reader, team: member}`, and `probe_admin` with `{}` (Z4, B21).
  - Probe user named as an administrator: `administrator` in `team`, `other` and `system`. In `nowhere` the answer is `not_found` (M5, M6).
  - As the user of the daemon, with a map that has the one space `demo` and no grant: `names_other_than` is false, and all three levels are admitted with `{demo: administrator}`. In `other` the probe is an administrator. In `nowhere` the answer is `not_found` (D6, M5, section 7, rows 1 and 2).
  - A second `authenticate` within the minute gives the same identity (N9).

## Flaky

None.

## Failure in merged code

None.

## Not run

- Linux: nothing of this task has run there yet. The linter passes for `x86_64-unknown-linux-gnu` (rows 2, C 62, C 66). The check of the pull request will be the first Linux run.
- As the user id 0, and with a directory service: neither is possible on this machine.

## Left behind

No `rm` was run and nothing was deleted in any other way. No signal was sent, and no process is left. Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/it1-140/`, which git ignores:

- The logs: `check.log`, `clippy-linux.log`, `build.log`, `case-62.log`, `case-66.log`, `case-63.log`, `kind-i.log`, `skeleton.log`, `repeat-access.log`, `repeat-unit.log`, `probe-build.log`, `probe-run.log`.
- `probe/`: `Cargo.toml`, `src/main.rs`, plus copies of `Cargo.lock` and `rust-toolchain.toml`.
- `probe-build/`: the build output of the probe.

`cargo clean` at the root of the worktree removes all of it along with the rest of `target/`.
