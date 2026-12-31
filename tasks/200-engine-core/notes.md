# 200-engine-core: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 200-engine-core` of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed.

### What the design started from

- The branch was created from main `666bd27`. 024 and 137 were merged into main while the design was written (`3499369`, `12fe303`); the worktree was not updated. Their documents were read in the main checkout, read-only. The next role merges main first.
- `Attempt::log_stop` is not in the contracts of this branch. The specification is written against the type as 024 states it.

### The prototype

A scratch copy of the workspace was made under `target/design1-200/ws/` (`crates/`, `tests/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`). In it, only `crates/pero-engine` was changed: its `Cargo.toml`, `src/lib.rs` (the interface of section 4 with a simple run loop) and `tests/proto.rs` (one test). The crate `pero` of the copy was not changed, and no `pero` binary was built or started.

| Command, in the scratch copy | Result |
| --- | --- |
| `df -h /System/Volumes/Data` | 146 GiB free |
| `cargo test -p pero-engine`, twice | 1 test passed each time, in 0.01 s after the build |
| `cargo clippy -p pero-engine --all-targets -- -D warnings`, first | Failed: `result_large_err` for two error types of 192 and 136 bytes, and `clone_on_copy` |
| The same, after every cause was boxed | The library is clean; what is left are `unwrap` and `assert_eq!` with a literal in the scratch test file |
| `cargo clean` | 4 318 files, 708.6 MiB removed |

What the test showed: a run of four steps is driven on one thread, under `#[tokio::test(flavor = "local")]`, with `spawn_local`, `spawn_blocking` for the lookup, a `ManualClock`, a stand-in launcher, a real `FileStore`, a configuration and spaces built from an `Environment`, and a test `SecretProvider`. The run id is `2026-12-25T03-00-00Z_0007` for the entropy 7; two ready steps start in the order of the file; the secret is in the launch and not in the step state nor in the `Debug` text; a failed step gives two `not_run` steps and the run `failed`; the marker is gone. `impl StepLauncher for pero_wrapper::Launcher` compiles.

The first linter run is the reason for decision D20: the causes in the error types are boxed.

### Not run

- No `cargo test --workspace`, no acceptance target, no `scripts/check.sh`.
- No `pero` binary and no wrapper; nothing was signalled.
- Nothing on Linux; no container was started.
- Not prototyped: a gate with pending requests, a store that fails a write, the harness functions `within` and `poll_until`, the engine with a real wrapper, `base_environment`, `param_text`, `StartRunError::ParamNul`, `RunError::Stuck`, the two `DETAIL_` constants, and `Attempt::log_stop`. `spec.md`, section 15 lists them as unverified.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: it does not exist.
- `pgrep -fl "pero wrapper"` at the end: nothing.

### For the design reviewer

- `spec.md`, Q1: in `engine_core_real` the product code of the engine awaits `StartedStep::wait` in the test process, under the watchdog `within`. 120 X10 names `wait_wrapper` as the one place that awaits it.
- `spec.md`, H1: `within` and `poll_until` are a second place of the harness that uses real time, as a watchdog and as the pause between two polls.
- The split: cancel becomes `204-engine-cancel`, after 203.

## Leftovers

Cannot be removed without `rm`; ignored by git:

- `target/design1-200/` in the worktree, 9.0 MiB: the scratch copy `ws/` without build output, and the logs `proto-1.log`, `proto-2.log` and `proto-clippy.log`.
