Verdict: approved

# 154-api-stub: integration tests, iteration 1

Tested at head eeb23bf (code review 1), on the local branch `task/154-api-stub` as it is. The branch holds main b0d8281 (merge b21486f); main is at ba6a6c4 now, and the branch was not merged with it. The tree was clean at the start. Everything ran in the task worktree on this Mac (Darwin 27.3.0, the pinned toolchain), as the user id 502. Logs are under `target/it1-154/`.

Nothing failed. No finding of any level. Nothing was flaky.

## What ran

| # | Command | Exit | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` | 0 | `all checks passed`; 50 test results, 1 921 passed, 0 failed, 0 ignored (`check.log`) |
| 2 | `api_stub` test binary, under `perl -e 'alarm shift; exec @ARGV' 300`, five times | 0 ×5 | 59 passed, 0 failed each time; the sorted list of 59 passed tests is the same in all five runs (`api_stub-1.log` to `-5.log`) |
| 2 | `api_server`, `skeleton`, `access` test binaries under the same alarm | 0 | 48, 43 and 56 passed, 0 failed |
| 2 | `cargo test -p pero-acceptance --locked --test api_stub` / `api_server` / `skeleton` / `access` | 0 | 59 / 48 / 43 / 56 passed, 0 failed (`cargo-*.log`) |
| 3 | `cargo test -p pero-api --locked` | 0 | 59 passed, 0 failed (doc tests: 0) |
| 3 | `cargo test -p pero-api --locked -- --nocapture` | 0 | 59 passed; no `skipped` line: as the user id 502 the four root-skippable cases (three of `tests/socket.rs`, one of `tests/server.rs`) ran in full |
| 4 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | 0 | no warning |
| 4 | `cargo build --workspace --locked` | 0 | |

## Kind C cases (67 to 73), with the corrections of design review 1

- **67** (with `origin/main...HEAD`, finding 6): `git diff --stat origin/main...HEAD -- tests/acceptance` names only the 10 files of `tests/acceptance/tests/api_stub/`. The diff over `crates/pero crates/pero-contracts crates/pero-access crates/pero-workflow crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs Cargo.toml tests/acceptance/Cargo.toml` prints nothing.
- **68** (extended, finding 3): `crates/pero-api/src/lib.rs:13` is `pub mod stub;`, the line above is `pub mod server;`, no `cfg`. `crates/pero-api/Cargo.toml` has the tables `[package]`, `[lints]`, `[dependencies]`, `[dev-dependencies]` and no `[features]`. `grep -rn "stub::"` and `grep -rn "pero_access\|pero_workflow"` over `crates/pero-api/src/server`, `client.rs` and `cli.rs` find nothing (exit 1); `grep -rn "stub::"` over `crates/pero/src` finds nothing.
- **69** (debug and release, finding 1): `cargo build -p pero --locked` and `cargo build -p pero --release --locked`, exit 0 both.

  | Binary | `nm` lines | `8pero_api4stub` | `pero_api6server` (control) | items `11pero_access<digit>` | text `stub engine does not serve` (`strings`) |
  | --- | --- | --- | --- | --- | --- |
  | `target/debug/pero` | 40 330 | 0 | 816 | 0 | 0 |
  | `target/release/pero` | 12 072 | 0 | 161 | 0 | 0 |

- **70**: `grep -c "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub.rs` prints 0. There is no `crates/pero-api/src/stub/` folder.
- **71**: in `stub.rs` no `spawn`, `std::thread`, `std::process`, `std::fs`, `env::var`, `SystemTime` or `Instant`. The only `.await` are the eight calls of `self.admit` and the one inside `admit` (lines 594, 680 to 817); the lock is taken by `state()` after them (line 586, `unwrap_or_else(PoisonError::into_inner)`), so no guard lives across an `.await`. The only time read is `self.inner.clock.now()` (line 618). No `unwrap()`, `expect(`, `panic!`, `unsafe` or `target_os`.
- **72** (with `origin/main...HEAD`): `crates/pero-api/Cargo.toml` gains exactly `pero-access = { workspace = true }` and `pero-workflow = { workspace = true }`; `Cargo.lock` gains exactly `"pero-access",` and `"pero-workflow",`, both in the list of `pero-api`, and no package.
- **73**: `MAX_PASSES = 100_000` (`tests.rs:213`), `bounded` (`:218`) and `until` (`:234`) give up with `gave up after {MAX_PASSES} passes waiting for {what}`; `ended`, `send`, `rest`, `exchange` are bounded; the four `should_panic` tests of case 64 pass in the runs above. `tests/server.rs:441` returns early for the user id 0 with a message that names the test.

## Kind I case (74) and the end-to-end skeleton

- `scripts/check.sh` passes; `api_stub` passed five times in a row with the same list; `api_server` passes with its frozen files unchanged (67); `skeleton` passes, 43 of 43 (the daemon, one step, one command).
- The lightness budget: no test of it exists in the workspace yet, on this branch or on main (no file names it), so there was nothing to run.
- The real binary: `target/debug/pero --help` lists `daemon`, `run` and `help`, as before; `git diff --stat origin/main...HEAD -- crates/pero` is empty, so the stub is not wired into the binary, as the task intends.

## Diff and dependencies (point 7)

- `git diff --stat origin/main...HEAD`: 24 files, all under `crates/pero-api/` (`Cargo.toml`, `src/lib.rs`, `src/stub.rs`, `src/tests.rs`, `src/tests/limits.rs`, `src/tests/server.rs`, `src/tests/stub.rs`), `Cargo.lock` (+2), `docs/open-questions.md` (+31), `tasks/154-api-stub/` and `tests/acceptance/tests/api_stub/`. Nothing else.
- `cargo tree -p pero-api`: no cycle; only `pero` and `pero-acceptance` depend on `pero-api`. Compared with the same tree pruned of `pero-access` and `pero-workflow` (which is main's `pero-api`, since the manifest only added those two), the tree of `pero-api` gains `pero-access`, `pero-workflow` and, through `pero-workflow`, the ten outside packages of `serde-saphyr` (`annotate-snippets`, `encoding_rs`, `encoding_rs_io`, `granit-parser`, `multiversion_no_op`, `num-traits`, `scopeguard`, `serde-saphyr`, `simdutf8`, `unicode-width`). That is what `spec.md`, section 9 states ("It brings `serde-saphyr` into the build of `pero-api`"). Every one of them is already in the tree of the binary `pero` and in the lock; no package is new to the workspace. Not a finding.

## Probe from the outside (point 8)

A scratch crate `target/it1-154/probe/` (its own `[workspace]`, never a member; built offline into `target/it1-154/probe-target/` against a copy of the workspace lock), with path dependencies on `pero-api`, `pero-access`, `pero-contracts`, `pero-workflow` and `pero-platform`, and only public items. The binary ran under `perl -e 'alarm shift; exec @ARGV' 300`: exit 0, 49 checks passed (`probe-run.log`).

- Seed: two spaces (`ops`, folder-managed; `lab`, API-managed, parent `ops`), an administrator `adm`, `mem` (member in `ops`, reader in `lab`), `rdr` (reader in `ops`), `nobody` (no level), a version text and a load of its own, a daemon variable and pool, own variables, secrets and pools, three workflows of which one is paused.
- For each of the four identities the stub was served on a Unix socket in a new folder of the system temp directory through `Listener::bind` and `pero_api::server::serve` on a `LocalRuntime`, with the user id of the probe seeded under that identity's name, and called through `pero_api::client::Client::call`:
  - every answer of the eight commands agrees with the seed: the list holds exactly the workflows of the caller's spaces with the seeded versions, hashes and pauses; `workflow_show` gives the seeded text byte for byte, its hash and what `pero_workflow::parse` reads; `workflow_schema` is `workflow_schema_response()`; `daemon_status` has the seeded version and load and exactly the caller's spaces with their levels, zone, inherited pools and the parent only where the caller sees it; `secret_names` and `space_vars` inherit from the parent and the nearer value wins;
  - as `adm` and `mem`: resume at a set clock time is recorded with that time and the caller's name, the list and `snapshot()` show it, a second resume records nothing, a pause records again, `snapshot()` equals the seed with that one paused state, and a stub made from the snapshot answers `workflow_list` with the same status and bytes;
  - as `rdr`: pause and resume are `forbidden` with the text of 140, and nothing changes; a level in the parent gives none in the child;
  - as `nobody`: a hidden space and a space that does not exist get the same `not_found` answer, but for the name, for `workflow_show`, `workflow_list`, `secret_names`, `space_vars` and `workflow_pause`; nothing changes;
  - `run_list` answers `unavailable`, `the stub engine does not serve the command run_list`; in the process, an unknown user id is `unauthenticated` and `workflow_delete` is 503 for it too;
  - after the stop the socket file and the folder are gone (checked by the probe each time).
- Secrets: the seed has no function that takes a secret value, so no value can be anywhere. `format!("{stub:?}")` is `Stub { .. }`; the text and `Debug` of a `SeedError` name no secret; of 21 answer bodies, secret names appear only in `secret_names` and where the workflow text names `DB_PASSWORD` as a step secret.

## Look ahead and freeze (points 9 and 10)

- `git merge-tree --write-tree --name-only origin/main HEAD`: exit 0, tree a276dbbd39f2aa702edb0b4c23bd8345b48165f8, no conflict listed. Not merged.
- `git diff --exit-code b4a1b5e8b0ce3080cf8c7f943156d9a8e1b58eca HEAD -- tests/acceptance/tests/api_stub`: exit 0, empty.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: the 10 files of `tests/acceptance/tests/api_stub/`, all `A`, nothing else.

## Flaky

None.

## Failure in merged code

None.

## Not run

- Linux, other than the linter for the Linux target. The check on GitHub runs at the publish.
- A run as the user id 0.
- The lightness budget tests: none exists yet.

## Left behind

- `target/it1-154/` in this worktree, 528 MB: the logs, the symbol lists, the probe sources, its build output `probe-target/` and its copy of the lock. Untracked; `cargo clean` removes it with the rest of `target/`.
- `target/release/` from the release build of case 69 (it existed before, from code review 1).
- No process: `pgrep -fl 'pero_api-|api_stub-|it1-154'` shows none with this worktree's path. No folder `it1-154-*` is left in the system temp directory. `rm` was not run, nothing was deleted, no process was signalled, and no `pero daemon` was started.
