Verdict: approved

# Integration tests 1 of 205-engine-result-check

On the local task branch at `a68ecc1` (code `860b55d`, main `5f5a608` merged in `41a0955`). `git fetch origin` found `origin/main` still at `5f5a608`, so nothing was merged in this step.

## Findings

No P0, P1 or P2 finding. Nothing failed, on macOS or on Linux, and no test had to be rerun.

| # | Level | Finding | Reference |
| --- | --- | --- | --- |
| I1 | P3 | Command case 63 expects “nothing is found”, but the search finds three lines. None of them was added by this task. `std::process::ExitStatus` in `crates/pero-engine/src/run.rs:23` and `crates/pero-engine/src/launch.rs:5`, and `tokio::task::spawn_blocking` in `crates/pero-engine/src/run.rs:845`, all come from `630e6e6` (200-engine-core, #61), which is on main. The same names searched in the lines that the task added (the diff `origin/main...HEAD` of `crates/pero-engine/src` without its tests) find nothing. This is the same point as finding 1 of `code-review-1.md`: the text of the case needs fixing in the designer's file | `test-cases.md`, case 63; `code-review-1.md`, finding 1 |

No failure in merged code. Nothing was flaky.

## What was run

### macOS (arm64, rustc 1.101.0), in the task worktree, every command under `timeout`, with `--locked`

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed, 46 filtered out |
| 2 | `scripts/check.sh` (command case 64) | `all checks passed`: dashboard, fmt, clippy, build, then 99 test programs (85 test binaries, 14 doc-test programs), 4 850 tests, 0 failed. `engine_check` passed 48 of 48 in it. The `did not run` lines are the ones main already has on macOS: a name that is not UTF-8 (three times) and `platform_walk` cases 13 and 14 |
| 3 | `cargo test -p pero-acceptance --test engine_check`, five more times (command case 59) | 48 passed, 0 failed, each time; no `did not run` line |
| 4 | `cargo test -p pero-engine --lib`, twice (command case 61) | 113 passed, each time |
| 5 | Command case 60, in-process: `--test engine_core --test engine_retries --test engine_hooks --test engine_adopt` in one command | 72, 27, 64 and 117 passed |
| 6 | Command case 60, real wrapper, started only after 5 was green, under a ten-minute limit and not interrupted: `--test engine_core_real --test engine_retries_real --test engine_hooks_real --test engine_adopt_real` | 8, 2, 3 and 3 passed; afterwards `pgrep -fl "pero wrapper"` found nothing |

On the Mac `engine_check` ran six times, once inside `scripts/check.sh` and five times alone, all green.

### Linux, in a container

`ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, rustc 1.101.0, Bun 1.5.0 (the version in `crates/pero-dashboard/ui/.bun-version`). Started with `docker run --rm --init` under an outer time limit and `--memory 10g`. The worktree was mounted read-only at `/src` and copied into a tmpfs at `/t`, because `scripts/check.sh` writes the dashboard build into the tree. `pero-linux-cargo` was mounted at `/cargo`, and the build went to `/tgt/u205i/t` in `pero-linux-target-137`. The root of the container ran `apt-get install` of `build-essential curl tzdata python3 unzip procps`, then everything else ran as the ordinary user 1001, each command under `timeout`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh`, whole: dashboard install, `bun run check`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, build, `cargo test --workspace --locked --no-fail-fast` | `all checks passed`: fmt and clippy clean, 99 test programs (85 test binaries, 14 doc-test programs), 4 847 tests, 0 failed. `engine_check` passed 48 of 48 in it, the eight older engine targets passed as on the Mac, and `pero-engine --lib` passed 113. The `did not run` lines are those of `platform_attempt`, `platform_walk` and `pero-config` that depend on the file system of the container |
| 2 | `cargo test --locked -p pero-acceptance --test engine_check`, three more times | 48 passed, 0 failed, each time |
| 3 | `ls -d ~/.pero` at start and at end; `pgrep -fl "pero wrapper"` at the end | No such folder either time; no process |
| 4 | `cargo clean` of `/tgt/u205i/t` | Removed 24 877 files, 13.9 GiB |

On Linux `engine_check` ran four times, all green. The difference of three tests from the Mac total comes from tests that exist only on one of the two systems; both runs have 0 failed.

## Command cases of `test-cases.md`

| Case | Result |
| --- | --- |
| 59 | Green on macOS (6 runs) and on Linux (4 runs); no `did not run` line |
| 60 | `ls -d tests/acceptance/tests/engine_*` lists `engine_adopt`, `engine_adopt_real`, `engine_check`, `engine_core`, `engine_core_real`, `engine_hooks`, `engine_hooks_real`, `engine_retries` and `engine_retries_real`. The eight that are not `engine_check` passed (table above). `git diff --exit-code origin/main...HEAD -- tests/acceptance ':(exclude)tests/acceptance/tests/engine_check'` is empty. `grep -rn 'check:'` over all eight folders, `engine_adopt` and `engine_adopt_real` of 203 included, finds one line: `tests/acceptance/tests/engine_core/support.rs:111`, `Err(error) => panic!("the workflow text of the case does not pass the check: {error}")`, which is the text of a panic and not the key `check` of a step. No workflow text in those targets has a `check` |
| 61 | 113 passed, twice on the Mac and once inside each whole check |
| 62 | `cargo tree --workspace -e features -i jsonschema --locked` lists `pero-engine` as the user of `jsonschema v0.67.0`, with `pero-acceptance` as a dev-dependency through it, and no `jsonschema feature` line, so no feature of the library is on. `cargo tree -p pero-engine -e features` was saved whole. It has no `hyper`, `reqwest`, TLS or `resolve-*` line. Its only `mio "net"` feature comes from `tokio` `process` and `signal` under `pero-wrapper`, which is merged code. The root `Cargo.toml` has `jsonschema = { version = "0.67", default-features = false }`, `crates/pero-engine/Cargo.toml` has `jsonschema = { workspace = true }` with no features, and the root `Cargo.toml` has no diff. `Cargo.lock` has no package named `reqwest`, `rustls*`, `native-tls`, `openssl*`, `aws-lc-*`, `ureq`, `hyper-tls`, `hyper-rustls`, `webpki*`, `ring`, `curl*`, `isahc`, `attohttpc` or `surf`. Its diff is the two names `jsonschema` and `pero-platform` in the entry of `pero-engine`, and nothing else |
| 63 | See I1: three hits, all from `630e6e6` on main; none in what this task added. The added non-test lines also hold no `OnceLock`, `static` item, `unwrap`, `expect`, `panic!` or `unreachable!`; the only matches are the lifetimes `&'static str` of `CheckField::name` and `CheckField::what` |
| 64 | `ops_wire_prune case_67` passed alone, then `scripts/check.sh` was green |
| 65 | `git diff --stat origin/main...HEAD` names only paths below `crates/pero-engine/`, `tests/acceptance/tests/engine_check/` and `tasks/205-engine-result-check/`, plus `Cargo.lock` and `docs/open-questions.md` |
| 66 | `~/.pero` did not exist at the start or at the end, on the Mac and in the container |

## The freeze

- `git diff --exit-code 837cdd5 HEAD -- tests/acceptance/tests/engine_check` exits 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` names exactly the six added files of `tests/acceptance/tests/engine_check/` (`function.rs`, `judging.rs`, `kit.rs`, `main.rs`, `scripted.rs`, `small.rs`), which are the files listed in `notes.md`.

## Not run

- The lightness budget was not measured. The check is not wired into the binary until task 213, so no `pero` binary links the schema library yet. The budget tests inside `scripts/check.sh` ran and passed as part of the whole check.
- No command case was run by hand through the built binary: this task adds no command and no binary path. Its behaviour is only reachable through the engine's interface, which the tests drive.
- Nothing ran on x86-64, and there was no release build.

## Rules

- Nothing was pushed, nothing was deleted with `rm`, nothing was killed, and the `pero` binary was never started by hand. No command was refused.
- The container's setup (`apt-get`, the Bun installer and `bun install`) used the network, as in earlier container runs. The Rust build and the tests ran with `--locked`.
- One slip: a `git diff` with `--output` placed after `--` printed the non-test diff of the engine (about 38 KB) into the session instead of a file. A second command wrote it to the scratch file.

## Left on disk

- The scratch folder `target/it1-205/` in the worktree, which git ignores. It holds the logs of the Mac runs, `cargo-tree-engine-features.txt`, `engine-src-diff.txt`, the scripts `mac-repeat.sh` and `mac-case60.sh`, and `linux/` with `root.sh`, `inner.sh` and `run.log`.
- The build folder `target/` of the worktree itself was not cleaned.
- In the volume `pero-linux-target-137`, the folder `/tgt/u205i`, empty apart from what `cargo clean` left. No container is left, and no volume or image was made.
