Verdict: approved

# Integration 1 of 160-dashboard-ui-command

Step 5, iteration 1. Branch `task/160-dashboard-ui-command` at `0a9c822` (code review 2, approved), in its worktree, on the clean tree. The branch holds main `5fd30e1`; main is now `973fcbd`. All runs were on this Mac (Darwin), nothing on Linux. Logs are under `target/it1-160/`.

No test failed in any run. No finding of level P0, P1 or P2, and no new P3. Nothing is flaky in this iteration: frozen case 41 passed in every run. Nothing failed in merged code.

## What ran

| What | Runs | Result |
| --- | --- | --- |
| `scripts/check.sh` on the clean tree | 1 | Exit 0, 48 s. 60 `test result` lines, **2 689 passed**, 0 failed, 0 ignored (`check1.log`). In it: `dashboard_ui` 49, the unit tests of `pero-dashboard` 38, `api_server` 48, `api_stub` 59, `skeleton` 43 |
| `dashboard_ui`, the test binary of the check, one run after another, under `perl -e 'alarm shift; exec @ARGV' 300`, from `tests/acceptance` | 10 (7 default, 3 with `--test-threads=1`) | 49 passed in every run |
| The unit tests of `pero-dashboard`, the same way, from `crates/pero-dashboard` | 10 (7 default, 3 with `--test-threads=1`) | 38 passed in every run |
| `dashboard_ui`, four copies at once, 16 rounds in two batches (`par.sh`) | 64 | 49 passed in every run |
| The unit tests of `pero-dashboard`, four copies at once, 6 rounds | 24 | 38 passed in every run |
| `cargo test -p pero-acceptance --test dashboard_ui --locked`, then the same with `-- --test-threads=1` (case 99 with the runs above) | 2 | 49 passed both times |
| `api_server`, `api_stub`, `skeleton`, the test binaries of the check, one after another | 3 each | 48, 59 and 43 passed in every run |
| `cargo build --workspace --locked` | 1 | Exit 0 |
| `cargo build -p pero-dashboard --release --locked` | 1 | Exit 0, 12.5 s. The generated table in the release `OUT_DIR` (`pages.rs`) has `BUILT = true` and the two files of `pages/dist`; `libpero_dashboard.rlib` is 907 680 bytes and holds the name of the built script `index-oqDv7z3f.js` |
| `cargo tree -p pero-dashboard -e normal --depth 1` and `-e build` (case 84) | 1 | The ten crates of section 8 (`bytes`, `clap`, `http-body-util`, `hyper`, `hyper-util`, `log`, `pero-api`, `pero-contracts`, `thiserror`, `tokio`) and no other; no build dependency |

In all: `dashboard_ui` 77 runs of the whole target, every one 49 passed; the unit tests 35 runs, every one 38 passed.

Copies at once were never more than four at any moment. No log holds `os error 49` or any other `os error`. The loopback `TIME_WAIT` count of the machine was 9 261 before the second batch of four-copy runs and 17 374 right after it, against an ephemeral range of 16 384 ports (49152 to 65535), so I ran no more copies at once after that batch and waited until the count was below 3 000 before the next runs. No `Can't assign requested address` was seen.

A slip of mine, without effect: the first call of `par.sh` had its arguments in the wrong order and tried to start a program named `4`, which does not exist; nothing of the task ran in it, and its logs were overwritten by the correct call that followed.

## The commands of test cases 80, 81, 82, 83 and 86

- **80**, `git diff main...HEAD -- Cargo.lock`: no new `[[package]]`. One line `"pero-dashboard",` in the dependency list of `pero-acceptance`, and a new dependency list of `pero-dashboard` with the ten crates of section 8 and `tempfile`.
- **81**, `git diff --stat main...HEAD`: 42 files, all of section 9: `crates/pero-dashboard/{Cargo.toml,build.rs,pages/not-built.html,src/**,ui/vite.config.ts}`, `scripts/check.sh`, `Cargo.lock`, `docs/open-questions.md` (26 added lines, none removed), the task folder, and the acceptance files below. `git diff --stat main...HEAD -- .github .gitignore crates/pero crates/pero-api crates/pero-contracts` is empty.
- **82**, after the check: `pages/dist` holds 2 files, 218 641 bytes (`index.html` 316, `assets/index-oqDv7z3f.js` 218 325), within 256 files and 2 097 152 bytes. `git status --short` is empty.
- **83**, the `grep` over `src` (without the unit tests) and `build.rs`: only `'unsafe-inline'` in the policy text of `answer.rs:32` and the four `println!` of `cargo::` lines in `build.rs:21-26`, both readings accepted by the reviews. One `bind(`, `serving.rs:86`, to `Ipv4Addr::LOCALHOST`.
- **86**, `git diff main...HEAD -- scripts/check.sh` adds exactly the line of section 9 as line 23 and removes none; no workflow file changed. `(cd target && bash -c "$(sed -n '23p' ../scripts/check.sh)"; echo "exit $?")` printed the message of SC1 and `exit 1`.
- **87** is done at publish, not here.

## The freeze

- `git diff --exit-code 88c0196b3bdb00e30945f25013338d4b2a2a28b2 HEAD -- tests/acceptance`: empty, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/ Cargo.lock`: `M Cargo.lock`, `M tests/acceptance/Cargo.toml`, `M tests/acceptance/src/lib.rs`, `A tests/acceptance/src/ui.rs`, and the eleven `A` files of `tests/acceptance/tests/dashboard_ui/` (`added.rs`, `forward.rs`, `gate_host_origin.rs`, `gate_key.rs`, `main.rs`, `no_request.rs`, `pages.rs`, `start.rs`, `stop_and_log.rs`, `support.rs`, `time_limits.rs`). Exactly the files that `notes.md` lists; nothing else under `tests/acceptance/`.

## The two states of the pages

- **Built**: every run above. The check left `pages/dist` with the two files of the Vite build; cases 19, 20 and 47 ran against the built pages.
- **Unbuilt: not run.** The only way into it in this worktree is to remove `crates/pero-dashboard/pages/dist`, which lies in the source tree; the specification names no way to build without it that needs no deletion (E5 only says that a checkout in which the dashboard was never built works), and a fresh `CARGO_TARGET_DIR` does not change what `build.rs` reads. Cases 19, 20 and 47 pass in that state by the developer's word (`notes.md`, "Development 1", case 85), on the code of iteration 1; the product lines of iteration 2 do not touch the unbuilt branch of the embedding.

## By hand

Nothing. The command is not wired into the `pero` binary before task 162, so there is no `pero ui` to start; the behaviour of `test-cases.md` was exercised through the tests only. No server was started by hand and no browser was opened.

## Against the newer main

Not run: the branch was not merged with `973fcbd`, as the launch asks. `git merge-tree --write-tree HEAD 973fcbd` ends with exit 0 (no conflict). Between `5fd30e1` and `973fcbd` main changed `crates/pero-api` (the stub), `crates/pero-contracts/src/api/{log,requests}.rs`, `crates/pero-platform` and `crates/pero-wrapper`. This crate uses `pero_api::client::Client` and the routes of `pero-contracts`, so the check of the publish step, on the updated branch, is the first run against them.

## Not run

- **Linux.** Nothing ran there. At the first Linux run (case 87) the cases most at risk are **case 41** (it needs a loopback connection without a reader to take less than 16 MiB, measured only on macOS), then **case 3** (the bind error of a held port) and **case 7** (the answer although the body is beyond the limit).
- The unbuilt state of the pages, above.
- Nothing ran as root.

## Flaky

None in this iteration. Frozen case 41 (`time_limits::case_41_…`), known to have failed 2 of 463 runs with copies at once in code review 2 (finding 10 there, recorded as a task of its own), passed in all 77 runs of the target here, 64 of them with four copies at once. The harness race on starting `target/debug/pero` did not occur.

## After the runs

- `pgrep -fl "dashboard_ui|pero_dashboard-|pero "`: no process. `lsof -nP -iTCP -sTCP:LISTEN` filtered for `dashboard` and `pero`: nothing.
- Entries of `$TMPDIR`: 344 before the first run and 344 after the last.
- `git status --short`: empty before this report; no tracked file differs from `0a9c822` except this file.

## Leftovers

`target/it1-160/`: the logs of every run named above (`check1.log`, `build-ws.log`, `build-release.log`, `cargo-dui*.log`, `par-*.out`, `tree-*.txt`, `runs/*.log`) and the two scripts `seq.sh` and `par.sh`. They can only be removed with `rm`, so they stay. The release build output under `target/release/` goes with `cargo clean`.
