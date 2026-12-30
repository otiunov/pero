Verdict: approved

# 156-api-stub-apply: integration 1

Branch `task/156-api-stub-apply` at `a0e111c` (code review 2, approved), cut from main `5fd30e1`, which is still the head of main and of `origin/main`. Main was not merged. All runs were in the task worktree, on this Mac (macOS, arm64), as the user id 502. Logs and scratch are under `target/it1-156/`.

No test failed, and no run gave a result different from another. No finding of level P0, P1 or P2. Nothing flaky. No failure in merged code.

## 1. What ran

| What | Result |
| --- | --- |
| `scripts/check.sh`, once, on the clean tree, from the build folder as it was | exit 0, “all checks passed”, 48.8 s (the build was cached). 60 lines `test result`, 2 655 passed, 0 failed, 0 ignored. `pero-api` unit tests 74, `api_stub_apply` 38, `api_stub` 59, `api_server` 48, `skeleton` 43. The same counts as code review 2 (`check-1.log`) |
| `api_stub_apply`, ten runs with the default threads and ten with `--test-threads=1` | 20 of 20 passed, 38 each, the same list of names in every run |
| `api_stub`, the same | 20 of 20 passed, 59 each, the same list |
| `api_server`, the same | 20 of 20 passed, 48 each, the same list |
| `skeleton`, the same | 20 of 20 passed, 43 each, the same list |
| `pero-api` unit tests, the same | 20 of 20 passed, 74 each, the same list |
| Case 62: `cargo test -p pero-acceptance --locked --test api_stub_apply`, three times in a row | 38 passed each time, the same list of names (`c62-apply-1.log` to `-3.log`) |
| Case 62: `--test api_stub`, `--test api_server`, `--test skeleton` through `cargo` | 59, 48 and 43 passed. Their files are unchanged against main (`git diff --exit-code main...HEAD -- tests/acceptance/tests/api_stub tests/acceptance/tests/api_server tests/acceptance/tests/skeleton`: exit 0) |
| `cargo build --workspace --locked` | exit 0 |
| GE6: `api_stub_apply` and the `pero-api` unit tests, each with the default threads and with one thread, under `TZ=Pacific/Kiritimati`, `TZ=America/St_Johns`, `TZ=Asia/Kathmandu`, `TZDIR=<a folder that does not exist>`, `TZDIR=<an empty folder that exists>`, and `TZ=Asia/Kathmandu` together with each of the two `TZDIR` | 28 of 28 runs passed (seven settings, two targets, two modes), 38 and 74 each, the same lists of names as without the variables. No test failed under any `TZDIR`. One more setting, built by mistake, gave `TZ` the invalid value `Asia/Kathmandu TZDIR=…` (the two variables passed as one argument, folder `loop-ge6-*-TZ_Asia_Kathmandu_TZDIR__…`): its four runs passed too, and are not counted |
| Case 55 on the built binary | `nm target/debug/pero`: `pero_api4stub` 0 times, `pero_api6server` 816 times. `pub mod stub;` has no `cfg` above it, `crates/pero-api/Cargo.toml` has no `[features]`, and the `grep` for `stub::` in `crates/pero/src` and the server, client and CLI of `pero-api` finds nothing |
| Cases 54, 56 and 57 (the `git diff` and the `grep` commands as written) | As the cases say: no manifest, lock file or other crate changed; the texts of the caller checks do not stand in `stub/`; no `eprintln!`, `println!` or `dbg!` in the tests of `pero-api`; `stderr()` stands once in `tests.rs` and in no file of `tests/` |
| The freeze: `git diff --exit-code 707361d HEAD -- tests/acceptance/tests/api_stub_apply` | exit 0, no difference |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | the nine added files of `tests/acceptance/tests/api_stub_apply/` (`apply.rs`, `callers.rs`, `check.rs`, `delete.rs`, `main.rs`, `socket.rs`, `support.rs`, `value.rs`, `values.rs`), all `A`, and nothing else. These are the files that `notes.md`, “Acceptance tests”, lists |

How the repeated runs were made: the test binaries that `scripts/check.sh` had built were started directly, each run under `perl -e 'alarm shift; exec @ARGV' 600`, from the folder of their package (`target/it1-156/loop.sh`; one summary per target and mode in `target/it1-156/loop-*/summary.txt`, one log per run beside it). The first ten runs with the default threads did not start any test: my script, under bash 3.2, failed on an empty argument list (`args[@]: unbound variable`, in `loop-*/run-default-*.log`). That was a fault of my script and not of a test. I corrected the script and ran the ten default-thread runs of each target again (`loop-*-default/`). Those are the runs counted above.

## 2. GE6: the time zone database

- `TZDIR` with a folder that does not exist is not a run without a database. jiff 1.1.1 (`src/tz/db/zoneinfo/enabled.rs`, `Database::from_env`) logs a warning and goes on to the standard folders when `TZDIR` cannot be opened. So that run still read `/usr/share/zoneinfo`. To get a run with no database, I also set `TZDIR` to an empty folder that exists (`target/it1-156/empty-zoneinfo/`). jiff accepts that folder as a database with no zones. Both runs passed with the same results.
- The exception that the instructions name, `pero_workflow::check_bytes` for a text with a zone other than `UTC`, is reached by cases 5 and 21, with `NOZONE` (`Mars/Olympus`). They pass in every setting, because they compare the stub with `check_bytes` in the same process and never with a text, as `test-cases.md`, “Safety and waiting”, says. No test that expects a text to pass layer 1 failed under any setting.

## 3. Not run, and not counted as passed

- **The measurement of case 52.** Counting the passes of a wait needs a counter inside `bounded` and `until` in `crates/pero-api/src/tests.rs`, so the measurement is an edit of the code. I do not edit code, so this was not run. The number that stands is the developer’s, from development 1: at most 258 passes against `MAX_PASSES` 100 000. Code review 2 confirms that no wait was added or changed since then.
- **The lightness budget, named in case 62.** No such test exists in the workspace yet. A search for the budget in `tests/acceptance` and `crates` finds none. The board places these tests in task 301, which is waiting. The `skeleton` target, 43 tests, passed in every run.
- **Anything on Linux.** The first Linux run is the check of the pull request.
- **Anything as the user id 0.** The four tests that skip for the user id 0 ran in full as 502, and their skip was not seen.

## 4. What a person who uses these commands may be surprised by

None of these is a finding. Each is what `spec.md` decides.

- The three commands exist only in the stub engine behind the API server, in tests. The `pero` binary does not hold the stub (case 55), so nothing of this task can be tried from the command line yet.
- A check of a workflow that names a time zone is judged by the zone database of the machine it runs on (GE6). A missing `TZDIR` folder does not mean “no database”, because jiff then falls back to the standard folders.
- The stub runs no probe and looks at no folder. Every working directory exists for it, and a probe ends with the code the seed gives (D1), so a check that passes here says nothing about the real machine.
- A check of a name that the space does not have is a normal check, not `not_found`. An apply or a delete in a folder-managed space is a `conflict`, and a delete also forgets the paused state (DL6).

## 5. Processes and leftovers

- No signal was sent and no process was stopped. After the last run, `pgrep -fl` finds no test binary of the five targets and no `pero` process started from this worktree.
- `git status --porcelain` is empty and `git diff --stat a0e111c` is empty before this report. The only new tracked file is this one.
- Left under `target/it1-156/`, ignored by git and not removed, because no session runs `rm`. `cargo clean` removes them with the rest of `target/`: `loop.sh`, `check-1.log`, `c62-*.log`, `build-locked.log`, `nm-pero.txt`, the folders `loop-*/` (the runs of GE6 are `loop-ge6-*/`), and the empty folder `empty-zoneinfo/`.
