# 132-config-secrets: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 132-config-secrets` of `docs/open-questions.md` (sixteen assumptions, A1 to A16, and seven entries for the person).

### What to know first

- The task adds one key of a space file, `secrets_file`, and a trait with two operations, `names` and `fetch`. Nothing is read when the configuration is loaded, and nothing is kept between two calls: a secrets file is read at every use (spec D4, D5).
- No dependency is new, and `crates/pero-config/Cargo.toml` does not change. The trait uses `async fn` and needs no runtime; the env-file provider is ready at the first poll.
- No contract change is needed. No frozen test of 130 or 131 has to change (spec, section 3).
- The task is not split.
- The acceptance test author adds one line to `tests/acceptance/Cargo.toml`, `log = { workspace = true }` under `[dev-dependencies]`, for case 62, which installs a logger for its test process. `Cargo.lock` then gets `log` in the dependency list of `pero-acceptance`. The helper `ready` of the cases is the one that `tests/acceptance/tests/state_runs/support.rs` already has; the new target has its own copy, because test targets share no code.
- Case 29 is the only case that depends on the user who runs the tests. As the user id 0 it ends without a check, after it has seen that it can read a file of the mode `0000` itself.

### What was checked with a prototype

A throwaway implementation of the specification, with the cases of `test-cases.md` written out as tests, in a scratch package that is no member of the workspace. It ran on macOS only; nothing ran on Linux.

- The scratch package is a copy of `crates/pero-config/src` with the changes of this task (two new files of 130 and 374 lines, and 78 lines in `spaces.rs`, `error.rs` and `lib.rs`), and copies of the frozen tests of 130 and 131.
- `cargo build` and `cargo clippy --lib -- -D warnings` pass on it. So the error enums keep to the size that `result_large_err` allows: `SecretsError` 88 bytes, `SecretLineError` 32, `ValueError` 64, `ConfigError` 120.
- The 34 scratch tests of this task pass. They cover every case of kind A, so every expected value of `test-cases.md` came out of a run. Two things differ from the cases as written: the scratch package has no `serde`, so case 5 ran with a trait of the test in the place of `serde::Serialize`; and the scratch tests print where the cases compare.
- The frozen tests against the changed copy: `config_spaces` 72 passed; `config_main` 61 passed and 1 failed. The one failure is case 55, which reads `crates/pero-config/src` by a path relative to the acceptance crate and cannot find it from the place of the copy; it says nothing about the design. The unit tests of the crate: 31 passed.
- A search of the scratch sources for the texts of 130 W4 and for `unsafe_code` and `target_os`: no hit.
- `cargo tree -e normal` of the scratch package names none of `log`, `tokio` and `pero-platform`.
- The compile-time check of case 5 was tried both ways in a second scratch package: it compiles for a type that implements none of the traits and fails with E0283 for one that does.
- The scratch logger of case 62 received no record, as expected of a crate without `log`.

Not checked by a run: anything on Linux; a secrets file on a file system without modes; the user id 0.

The acceptance test author does not read the scratch implementation: the tests are written from the specification. The developer may read it, and is free to ignore it.

### Leftovers

Nothing was removed with `rm`. The build output of the two scratch packages was removed with `cargo clean`, run inside each of them. What is left is scratch under `target/`, which git ignores:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/design-132/pero-config/`: the scratch package (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `src/`, `tests/`) and the logs of its runs (`build.log`, `clippy.log`, `clippy-2.log`, `frozen.log`, `patch.log`, `secrets-test.log`, `secrets-test-2.log`, `secrets-test-3.log`, `examples-test.log`, `all-tests.log`, `tree.log`).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/design-132/negative/`: the scratch package of the check of case 5 (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `check-passes.log`, `check-fails.log`).

`cargo clean` in the task worktree removes both, with the rest of `target/`. Nothing was written to the system temp directory except the temporary folders of the test runs, which the tests removed themselves.
