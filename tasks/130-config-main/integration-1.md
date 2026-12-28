Verdict: approved

# 130-config-main: integration tests, iteration 1

Run on the local branch `task/130-config-main` in its worktree, at head 1f2c7e6 (code review 1 approved), on macOS (Darwin 27.3.0). Every command ran with `timeout 900`, and its output is in `target/integration-130-1/`.

## Findings

None. No command failed, so there is no failure output to list. No test was flaky.

## What ran

1. **Update with main.** `git fetch origin`, then `git merge origin/main`: `Already up to date`. origin/main is still 6bc7175 (6bc71758332ea72400e7a783dc5060c674ceeb79), which the branch already holds through the merge commit fd301da. Head unchanged: 1f2c7e6.
2. **`scripts/check.sh`**: exit 0, `all checks passed`. Dashboard install and check, `cargo fmt --check`, clippy, build and `cargo test --workspace --locked`: 39 test result lines, 932 passed, 0 failed, 0 ignored. That includes `config_main` (62 passed), `skeleton` (43 passed), `state_runs` (76 passed) and the harness unit tests (3 passed).
3. **`cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`**: exit 0, no warnings.
4. **`cargo build --workspace --locked`**: exit 0.
5. **`cargo test -p pero-acceptance --locked --test config_main`**, five times:

   | Run | How | Result | Test binary | Whole command |
   | --- | --- | --- | --- | --- |
   | 1 | alone | 62 passed, 0 failed | 0.06 s | 0.18 s |
   | 2 | alone | 62 passed, 0 failed | 0.06 s | 0.16 s |
   | 3 | side by side with run 4 | 62 passed, 0 failed | 0.06 s | 0.26 s for both |
   | 4 | side by side with run 3 | 62 passed, 0 failed | 0.06 s | 0.26 s for both |
   | 5 | `-- --test-threads=1` | 62 passed, 0 failed | 0.15 s | 0.25 s |

   No run came near the 60 second watchdog of case 72 (the named pipe).
6. **Once each:**
   - `cargo test -p pero-config --locked`: unit tests 19 passed, doc tests 0; exit 0.
   - `cargo test -p pero-acceptance --locked --test state_runs`: 76 passed, 0 failed, 0.10 s.
   - `cargo test -p pero-acceptance --locked --lib --test skeleton`: harness unit tests 3 passed (0.35 s), `skeleton` 43 passed (0.61 s).
7. **Freeze and lock file** (output in `07-freeze.txt`):
   - `git diff --exit-code 95ad9f95a4260fb577b2d3b33a4f12580b8cf188 HEAD -- tests/acceptance/tests/config_main/`: empty, exit 0.
   - `git diff 95ad9f9 HEAD -- tests/acceptance/Cargo.toml`: exactly one added line, `pero-state = { workspace = true }`, the change that came from main.
   - `git diff --name-status origin/main...HEAD -- tests/acceptance/`: `M tests/acceptance/Cargo.toml` and the 14 added files of `tests/acceptance/tests/config_main/` (client, defaults, file_faults, file_values, general, iteration2, main, main_file, order, roots, support, surface, variables, which_file), which matches the list in `notes.md`. Nothing else under `tests/acceptance/`.
   - `git diff origin/main HEAD -- tests/acceptance/Cargo.toml`: exactly one added line, `pero-config = { workspace = true }`.
   - `git diff origin/main HEAD -- Cargo.lock`: one added line `"pero-config"` in the dependencies of `pero-acceptance`, and the new dependency list of `pero-config` (`pero-contracts`, `serde`, `tempfile`, `thiserror`, `toml`). No new package. `tempfile` is only a dev-dependency in `crates/pero-config/Cargo.toml`.
8. **Leftovers.** Entries starting with `.tmp` in the system temp directory: 1 before the first command of this session, 1 before and 1 after a separate run of `config_main`, and still 1 after all the runs above. The count did not grow. Named pipes in the temp directory: 6 before and 6 after. All six are `clr-debug-pipe-*` pipes of .NET processes, not from case 72. `pgrep -fl mkfifo` found nothing.
   - The one `.tmp` entry, `$TMPDIR/.tmppL9uig` (with `apps/`, `spaces/`, `f` and a socket `pero.sock`), is dated 16:50, before this session started at about 20:20. It looks like a daemon folder made by the harness of another session. This task did not make it, and it was left untouched.
9. **Environment of the process.** `env PERO_DAEMON_BOGUS=1 PERO_CONFIG=/nonexistent/pero.toml HOME=/nonexistent/home timeout 900 cargo test …` stopped before any test started, because rustup needs `HOME`: `error: could not create home directory: '/nonexistent/home/.rustup': Read-only file system (os error 30)`. So I used the other form: I ran the test binary `target/debug/build/pero-acceptance/139d73d5582426cc/out/config_main-139d73d5582426cc` directly, from `tests/acceptance/` (the folder cargo uses as the working directory), with the same three variables. Result: 62 passed, 0 failed, 0.05 s.

## Processes at the end

`pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"` and `pgrep -fl mkfifo` found nothing.
