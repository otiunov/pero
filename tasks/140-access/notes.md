# 140-access: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 140-access` of `docs/open-questions.md`. No product code and no test in the source tree.

### What was built and run

Everything below lies under `target/design-probe-140/` in the task worktree, which git ignores: one package of its own, with an empty `[workspace]` table in its manifest so that it is no member of the workspace, a copy of the workspace’s `Cargo.lock`, `clippy.toml` and `rust-toolchain.toml`, and the lints of the workspace in its manifest. It depends on `pero-contracts` and `pero-platform` of the worktree by path, and on `thiserror` and `tokio` (`rt`). All of it ran on macOS with `--offline`; nothing ran on Linux.

1. **A throwaway implementation of the whole interface**, `src/lib.rs`, 490 lines almost without comments: section 5 of the specification as it stands, with `LocalUsers` on `Handle::try_current()` and `spawn_blocking`, and the kept answers in a `RefCell<HashMap<u32, …>>`.
2. **The cases of the kinds A and I written out**, `tests/access.rs`, 1 760 lines, 55 test functions named `case_01` to `case_55`, against the public items only, as the acceptance tests will be. All 55 pass. Every expected value of the kinds A and I in `test-cases.md` comes from this run: the identities, the scopes, every text of an error and every `ApiError`. The unit test of case 56 is in `src/lib.rs` and passes.
3. **Repeated runs.** The whole test target ran 60 times, in two batches of 40 and 20, without a failure. This matters for the four cases that hold a lookup on its thread (19 to 22).
4. **The linter**, `cargo clippy --all-targets -- -D warnings` with the lints of the workspace: clean, for the host and for `--target x86_64-unknown-linux-gnu`. So the implementation needs no `unwrap`, no `expect` and no panic, and the same sources pass the linter for Linux.
5. **`cargo tree --edges normal --depth 1`** of the probe: `pero-contracts`, `pero-platform`, `thiserror`, `tokio`. No package was added to the copy of `Cargo.lock`.
6. **The cost**, `examples/cost.rs`, built with `--release`, with the real user database and the user of the session, who is in 13 groups: the first call of a process 3.3 ms (Tokio starts a thread of its pool); a call that asks the system 53 µs, of which `pero_platform::user_by_uid` alone is 38 µs; a call that uses a kept answer 0.3 µs.

Two things the runs taught, both about the test support and not about the design; `test-cases.md` has them under “Conventions for the tests”:

- The first version of the gate of the replaced lookup held a lock while a lookup waited. Case 21 then never saw its second lookup start, and case 22 could not open the gate: the test target hung until the limit of the command ended it (400 seconds; `pgrep` showed no process afterwards). The gate now keeps the receiving end of its channel under a lock of its own.
- A replaced lookup that panics while it holds the lock of its table poisons the lock for every later lookup. The panic now happens outside every lock.

### What was only worked out by hand

- Everything about Linux beyond the linter: that the three cases of kind I hold there, among them that `pero_platform::user_by_uid` returns `Ok(None)` for one of the sixteen user ids near 4 000 000 000, as it does on macOS.
- That Tokio ends an idle thread of its blocking pool after 10 seconds and allows 512 of them: read from its documentation, not measured.
- The known limit of section 12 of the specification, a user database that hangs: argued from N2 and from the 64 connections of 150, never reproduced.
- A runtime that shuts down while a lookup is queued (N7): no case covers it.
- The cases of kind C: the workspace was never built with the change. That `Cargo.lock` gets no new package follows from reading it: the four dependencies are packages of the lock file already.
- That 150 and 131 stay as their approved designs say. Both are unmerged; their specifications were read in their worktrees and nothing of their code was used.

### Decisions that a reader should know first

- **No split.** One crate, one pull request.
- **The user of the daemon and the user id 0 are administrators by rule**, with and without a mapping (D6, A2, A3). This is what makes a daemon without any access configuration usable, and what the frozen tests of 020 need. It is the first thing for the person to look at.
- **An owner is never refused**, also when the user database has no name for it or cannot be asked; the audit then records `uid:<n>` (D7, A4). Every other caller without a user is `unauthenticated`, as today.
- **The lookup runs on a blocking thread, and its answer is kept for 60 seconds** (D9, D10, A5). A failure is never covered by an older answer (A13).
- **No limit on the wait for the user database and no shared lookup** (D11, A6). The first plan had both. Either one alone does not close the problem: a limit that gives up loses the answer, so a directory that is slower than the limit would never get anyone in; and a shared lookup without a limit still holds a connection for every waiting request. Together they are a second small machine inside the crate. The specification names the limit that remains and proposes no task.
- **Access is not inherited from a parent space**, and a space cannot give the level `administrator` (D15, D16, A9, A10). The concept decides neither in so many words.
- **The system space is a space without grants** (D17): the crate knows no name of a space.
- **The check returns one shape, a `Scope`**, with a space and without one (D19), so `daemon_status`, `run_list` and `daemon_reload` without a space read the same value as a command of one space.
- **Nothing is wired into the binary.** The skeleton backend keeps answering as it does until 300.

### Leftovers

No `rm` was run. What is left:

- `target/design-probe-140/` in the task worktree: the sources of the probe, 7 files and about 100 kB (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `src/lib.rs`, `tests/access.rs`, `examples/cost.rs`). Its build output, 691 MiB, was removed with `cargo clean` in that folder. To run it again: `CARGO_TARGET_DIR="$PWD/target" cargo test --offline` there. `cargo clean` at the root of the worktree removes the folder with the rest of `target/`.
- No process is left: the one run that hit its limit was ended by the limit, and `pgrep` found nothing after it.
