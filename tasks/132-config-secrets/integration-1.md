Verdict: approved

# 132-config-secrets: integration tests, iteration 1

Run on the local branch `task/132-config-secrets` at c584bd2, in the task worktree, on macOS as an ordinary user. `git fetch -q origin` then `git merge-base --is-ancestor origin/main HEAD` succeeded: origin/main is 3423232 and is already in the branch, so nothing was merged. The tree was clean before the runs.

## Findings

No P0, no P1, no P2 and no P3 finding. No test failed, no test was flaky, and no failure comes from merged code.

## What was run

Every command ran under a time limit, and its output went to a file under `target/it1-132/`. No run reached its limit.

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` | exit 0, `all checks passed`. 45 result lines: 1 572 passed, 0 failed, 0 ignored. `pero-config` unit tests 50, `config_secrets` 64, `config_main` 62, `config_spaces` 72, `skeleton` 43. No line `SKIPPED WITHOUT A CHECK` appeared, so case 29 ran with its check |
| 2 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning |
| 2 | `cargo build --workspace --locked` | exit 0 |
| 3 | Case 67: `scripts/check.sh` | passes (row 1) |
| 3 | Case 68: `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces`, also as `main...HEAD`; `cargo test -p pero-acceptance --test config_main --test config_spaces` | both diffs empty (exit 0); 62 and 72 passed |
| 3 | Case 69: `git diff --exit-code main...HEAD -- crates/pero-config/Cargo.toml`; `git diff main...HEAD -- Cargo.lock tests/acceptance/Cargo.toml`; `cargo tree -p pero-config -e normal --locked` | The first is empty. The second shows exactly one added line in each file: `+log = { workspace = true }` under `[dev-dependencies]` in `tests/acceptance/Cargo.toml`, and `+ "log",` in the dependency list of `pero-acceptance` in `Cargo.lock`. The tree names none of `log`, `tokio` and `pero-platform` (W3, V4, D23) |
| 3 | Case 70: `git diff --name-only main...HEAD` | 22 files, all listed in section 9 of the spec: `Cargo.lock`; `crates/pero-config/src/{error,lib,secret_text,secrets,spaces}.rs`; `docs/open-questions.md`; `tasks/132-config-secrets/{code-review-1,code-review-2,design-review-1,notes,spec,test-cases}.md`; `tests/acceptance/Cargo.toml`; the 8 files of `tests/acceptance/tests/config_secrets/` (W4) |
| 3 | Case 71: search of `crates/pero-config/src` for `unsafe_code` and `target_os`, and for `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var` and `env::remove_var` on lines that are not comments | no hit (W5) |
| 4 | `cargo test -p pero-acceptance --locked --test skeleton` | 43 passed |
| 4 | Probe of my own against the merged configuration code (below) | 43 checks, 0 failures |
| 5 | `cargo test -p pero-acceptance --locked --test config_secrets`, `--test config_main` and `--test config_spaces`, three rounds | each round: 64, 62 and 72 passed. No failure, so no flaky test |
| 5 | `cargo test -p pero-config --locked` | 50 passed |
| 6 | `git diff --exit-code 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6 HEAD -- tests/acceptance/ Cargo.lock` | empty, exit 0 |
| 6 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | `M tests/acceptance/Cargo.toml` and `A` for the 8 files `key.rs`, `leaks.rs`, `main.rs`, `provider.rs`, `reading.rs`, `support.rs`, `surface.rs` and `text.rs` in `tests/acceptance/tests/config_secrets/`. Nothing else under `tests/acceptance/` changes, which matches the files `notes.md` lists |

## The probe

A separate package, `target/it1-132/probe/`, with its own empty `[workspace]`. It depends on `pero-config` and `pero-contracts` by path and on `log`, and was built offline against a copy of the workspace `Cargo.lock`. It uses only public items: `Config::load`, `Spaces::load`, `Space::secrets_file`, `EnvFileSecrets::new`, `names` and `fetch`. Each future is polled once with a waker that does nothing. All values are made up and contain the marker `it1secret`. The probe starts no daemon and no wrapper and sends no signal. It ran in `target/it1-132/probe-run-1/`, and its output is in `target/it1-132/probe-run-1.log`.

The layout: a main file `pero.toml` that sets the four roots in TOML, with no variables. Next to it, `spaces.d/` holds `prod` (with a secrets file), `dev` (with `parent = "prod"` and its own secrets file, using CRLF line ends), `bare` (with `parent = "prod"` and no file) and `lone` (no file). The secrets files are in `secrets/` with the mode 0600 and the content of spec 5.2. Every check passed:

- **Loading:** `Spaces::load` gives the four spaces, and `secrets_file()` gives the paths as written for `prod` and `dev` and `None` for `bare` and `lone` (K5).
- **`names`:** `prod` gives its three names. `dev` gives its own plus the inherited ones, four names. `bare` gives the three names of `prod`. `lone` gives an empty set. `system` gives `UnknownSpace` (P3, D19, section 10 note for 231).
- **`fetch`, success cases:**
  - `fetch(dev, [S3_KEY])` gives the value of `dev` (P5).
  - `[S3_KEY, PORTAL_TOKEN, S3_KEY]` gives two entries (P4.6).
  - The single-quoted and double-quoted values of `prod` come out as spec 5.2 says.
  - `bare` gets `PORTAL_TOKEN` from `prod`.
- **`fetch`, failure cases:**
  - `fetch(prod, [DEV_ONLY])` is `NotDefined`: what a child defines does not reach the parent (P6).
  - `fetch(dev, [ZED, DB_PASSWORD, S3_KEY])` is `NotDefined` with `[DB_PASSWORD, ZED]` and nothing given. The message is `the secrets DB_PASSWORD, ZED are not defined in the space dev` (P4.5).
  - `fetch(system, [])` is an empty map (D20), and `fetch(system, [A])` is `UnknownSpace`.
- **Rotation:** the `dev` file was replaced by a rename, and the same provider then gave the new value (D5, F1).
- **A faulty parent file:**
  - `fetch(dev, [S3_KEY])` still succeeds (A15).
  - `names(dev)` is `Line` with the space `prod` and line 1.
  - `fetch(dev, [PORTAL_TOKEN])` fails.
- **Faulty files:** 15 faulty files, each refused by both `names` and `fetch` with the variant and message of section 5.4. The faults: a space in a bare value, a comment after a value, no `=`, a pasted key line, a lower-case name, a space in front of `=`, an unclosed quote, text after the quote, a `\n` escape, a control character, an empty value, a value of 36 000 bytes, a duplicate, bytes that are not UTF-8, and a file over 1 MiB. Also checked:
  - the mode 0644 gives `OpenToOthers` with the mode `0644`;
  - a missing file gives `Read` with `NotFound`;
  - a folder gives `NotAFile`.
- **The key, together with 130 and 131:**
  - A secrets file inside the spaces root is refused by `Spaces::load` with exactly the first chain of spec section 7, line 1, column 16.
  - `secrets_file` in the main file is refused by `Config::load` as an unknown field.
- **No leaks:** 240 texts were collected. They are `Display`, `{:?}`, `{:#?}`, the chain, and `Display` and `{:?}` of every source, for every error above. They also include the two `Debug` forms of `Config`, `Spaces`, every provider and every successful answer. A search found none of `it1secret`, `portal`, `rotated`, `quoted`, `padding` or `BEGIN` in any of them (V3, D14). `SecretValue` prints `SecretValue(..)` in both forms (V1).
- **No log records:** the probe's logger got only the probe's own record and none from `pero-config` (V4).

## Flaky

None. Each of the three targets passed in all three rounds, besides its run inside `scripts/check.sh`.

## Failure in merged code

None.

## Not run

- Linux, beyond the clippy run for the Linux target. The pull request check will be the first run there, which is known.
- Running as the user id 0, and a volume that does not keep modes.
- The window between the look at the file and its open, which is task 135.

## Left behind

There were no leftover processes: `pgrep -fl 'pero_config-|config_secrets-|config_main-|config_spaces-|it1-132-probe'` showed nothing of this worktree. Nothing was removed. All scratch is under `target/it1-132/`, which git ignores and `cargo clean` removes:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/it1-132/probe/`: the probe (`Cargo.toml`, `Cargo.lock`, `src/main.rs`).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/it1-132/probe-target/`: the build output of the probe.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/it1-132/probe-run-1/`: the folder the probe ran in, with made-up secrets files.
- The logs in `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/it1-132/`: `check.log`, `clippy-linux.log`, `build.log`, `tree.log`, `run{1,2,3}-config_{secrets,main,spaces}.log`, `skeleton.log`, `unit.log`, `probe-build.log` and `probe-run-1.log`.
