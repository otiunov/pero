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

## Design, iteration 2

Read first: `design-review-1.md` in full (verdict “changes requested”: one P1, three P2, twelve P3). Changed: `spec.md`, `test-cases.md`, this file, and the section `## 140-access` of `docs/open-questions.md`. No product code, no test in the source tree, no contract, and `design-review-1.md` is untouched.

### The branch

- `git merge origin/main` at 3c43189, as the main session asked: clean (42961d1).
- While this step worked, main moved to 3ec8fac: 150 (#18) and 100 (#19) were merged. Both add their section of `docs/open-questions.md` in front of the section of 131, which is where git had put the section of 140. So the section of 140 was moved to the end of the file first, in a commit of its own (7a16990), and then main was merged again: clean (3e7da02). The branch now holds main 3ec8fac, and the lock line of 150 is in the tree, which settles F12.
- The design changes are the commit after that.

### The findings, one by one

| Finding | Level | What changed | Where |
| --- | --- | --- | --- |
| F1 | P1 | `Denied` is renamed `AuthorizationError`, everywhere. No exception is recorded. The variants, the fields and the texts are unchanged | Specification: intro, D20, D27 (new row), section 3, 5.5, 5.7, Z1, Z2, D3, D4. Test cases: conventions (“Scopes and refusals”), cases 1 and 2 |
| F2 | P2 | Two kind A cases for a lookup that fails after a kept answer has run out: case 64 for a caller that is no owner (`Lookup` and `Panic`: the kept answer at 59 s without a lookup, the failure at 60 s and again at the next call, `Internal` through `admit`, still the failure an hour later, and the new answer when the user database is back), case 65 for an owner (`uid:501` without the old name and groups). The statement they check is spelled out in N11, and the two rows of section 7 for a user database that fails say the same. The mutant of design review 1 (a failed or panicked lookup falls back to the kept answer) now fails exactly these two cases | Specification: N11, section 7, a developer note in section 11. Test cases: 64 and 65, in the table “Kept answers” |
| F3 | P2 | The known limit “A slow user database” has four numbered consequences: the API stops answering at 64 waiting requests, an owner included; a client that gave up still holds its connection (150, N3, N6, T3), so a few callers who try again reach the 64, and on macOS a second daemon then takes the socket file (150, F5); the end of the runtime waits for a hung lookup, so the daemon does not exit after its termination signal, with the two numbers that the review measured; a restart does not help. The note for 300 says what the assembly must do: `shutdown_background()` when `block_on` has returned, nothing that must finish on the blocking pool then, and who owns the test (300 or 301, with a replaced `UserLookup`) | Specification: section 12 (first entry), section 14 (“300, the end of the process”, and the line for 301), the row of 300 in section 8, D11. `docs/open-questions.md`: A6. Test cases: “What no case covers” |
| F4 | P2 | The note for 300 has four conditions for `SocketAccess::Everyone`, and `Owner` holds otherwise: (1) the mapping names somebody other than the user of the daemon; (2) every command goes through the guard; (3) the mode of the socket file is changed without following a link, which is task 018-platform-mode-nofollow (named as such, and as not being 017), with the one line of `Listener::bind` that must use it; (4) the folder of the socket can be written by the daemon’s user only. For (1), `names_someone()` is settled against A3 of 150 in favour of the narrower rule: the method is replaced by `AccessMap::names_other_than(user)`, so that a map which names only the daemon’s own user opens nothing. A group counts as somebody else. The notes for 133, 150 and 232 point to the same conditions | Specification: D26 (new row), section 1, 5.4, M3, section 7 (rows 1 and 2), section 8 (rows of 300 and 018), section 12 (last entry), section 14 (“300, the mode of the socket”, the notes for 133, 150 and 232, the table of proposed tasks), A17. Test cases: 2, 29 (rewritten for the new method, same number), 54. `docs/open-questions.md`: A17 |
| F5 | P3 | Closed. A1 is marked for the person as a departure from the letter of the concept, with the other reading next to it | Specification: D5, section 12 (“An identity names no spaces”), section 15. `docs/open-questions.md`: A1 |
| F6 | P3 | Closed. What A2 means for steps is written down: a step that calls `pero` is the daemon’s user, so an administrator, and the audit names the daemon’s user; and what the other choice of A2 would do to a step | Specification: D6, section 7 (new row), section 12 (second entry), section 15. `docs/open-questions.md`: A2 |
| F7 | P3 | Closed, by keeping the cause and not by an exception. `AuthenticationError::LookupStopped` has a field `source: Option<tokio::task::JoinError>` under `#[source]`: `Some` for a panic and for a runtime that shut down, `None` when there is no runtime and so no lookup. The text of the error is unchanged and holds nothing of the cause (E3). Tried: `thiserror` 2.0.24 takes an `Option` as a source, and the error is still `Send + Sync + 'static` | Specification: 5.2, N7, D22, E3, section 11 (the reason of `tokio` and a developer note). Test cases: conventions (“Errors”), cases 2, 10, 46, 55, 64 |
| F8 | P3 | Closed. N12 says that the answer that is being kept is not measured and can itself have run out. The sentence of section 7 about a user who leaves a group is exact, with the two things outside the bound: a request that was already waiting for an older lookup, and a clock that is set back | Specification: N12, section 7 (“A user is removed from a group”), section 12. `docs/open-questions.md`: A5 |
| F9 | P3 | Closed. Both waits of the test support go through `pero_acceptance::wait_for` (60 seconds): a lookup at the gate waits with it, and is also let through when the sending end of `release` is gone; `started()` runs it on a blocking thread and is awaited, so no wait counts looks. Tried with the throwaway implementation: with the lookup on the calling thread the cases 19 to 22 fail through the watchdog and do not hang; a test that fails while a lookup waits ends in 0.01 s, because `release` is a local of the body | Test cases: conventions (“The user database of a test”, “The two waits”), case 63. Specification: section 9 |
| F10 | P3 | Closed. Case 61 says that it matches text and so comments too; a developer note keeps the words of case 61 and of the frozen case 81 of 010 out of the sources. Case 62 says that it lints the crate and its unit tests only, and the new case 66 lints the acceptance target `access` for Linux | Test cases: 61, 62, 66. Specification: section 11, the last developer note |
| F11 | P3 | Closed. Case 53 is withdrawn; its number stays empty. The specification says that a command with the level `administrator` is served as it is and that no test of this task holds the contracts to today’s levels | Test cases: 53, “What no case covers”. Specification: section 2, “The levels” |
| F12 | P3 | Closed. Main is merged (see “The branch”), with 150 in it. The specification says where the lines go: in `Cargo.lock`, `"pero-access",` between `"jsonschema",` and `"pero-api",`; in the manifest of the acceptance tests under `[dev-dependencies]`, between `jsonschema` and `pero-config`. And it asks the acceptance test author to merge main once more right before the freeze and to let Cargo write the lock line. Tried: with the manifest line added, `cargo metadata --offline` changed `Cargo.lock` by exactly that one line; both files were restored with `git restore` | Specification: W1, section 13 with its new subsection. Test cases: 60 |
| F13 | P3 | Closed, as a note: A4 is an exception to the letter of 013, B1, with the wording the contract could take. No contract is changed | Specification: section 14 (“The contracts owner”), section 15. `docs/open-questions.md`: A4 |
| F14 | P3 | Closed as the main session decided: the wait stays without a bound in this task, and the remedy is proposed as a task, 141-access-lookup-bound, with its scope, its size as the review measured it (about 100 lines, 8 cases), what it changes of this specification, and that it changes no frozen case of this task (see “Addition before the review”). A6 is recorded as an assumption for the person, with the full price. Nothing of it is built into this design | Specification: section 14 (“Proposed tasks”), D11, section 15. `docs/open-questions.md`: A6 |
| F15 | P3 | Closed. That “no such user” is kept is a known limit, with its two effects | Specification: section 12 (“No such user is kept like a user”), section 7 (new row). `docs/open-questions.md`: A5 |
| F16 | P3 | Closed, as a note: 133 returns plain data of its own and `pero-config` does not depend on `pero-access`; 300 builds the `Subject`s and the `AccessMap`; 133 refuses first what `AccessMap::new` refuses. Nothing of `pero-config` is changed | Specification: section 8 (row of 133), section 14 (the note for 133) |

No P3 finding stays in the backlog.

### Three things a reviewer should look at first

- **Two changes of the interface beyond the rename.** `AccessMap::names_someone()` became `names_other_than(user: &str)` (F4), and `LookupStopped` got its `source` (F7). Both are small, both were built and run, and both change cases where they stand: 2, 10, 29, 46, 54, 55.
- **Case 19 was changed after the first report of this iteration**, at the request of the main session, so that the proposed task 141 does not break a frozen case: see “Addition before the review”.
- **The second merge of main** was not in the order of the main session; it follows its intent (“the latest main”).

### Addition before the review

- Case 19 holds its lookup across 1 second of the clock, not 30, and the two later moments moved with it (58 s, then 1 s more): `calls()` is still 1 at 59 s after the start of the lookup and 2 at 60 s, so the case shows what it showed, and no bound of 141 above one second ends the held lookup. Case 23 was checked and keeps what it does: it holds no lookup and moves the clock only between two calls, so there is nothing to shorten; it reads the sleeps of the clock when every call has returned, which 141 leaves at none, and its wording now says so. The sentence of section 14 of the specification about the frozen cases, and the one of A6 in `docs/open-questions.md` that said the same, now say that 141 changes no frozen case.
- Rerun with the throwaway implementation, each command with a time limit: all 56 cases and the unit case pass (`target/design2-140/rerun-case19.log`), 20 runs in a row pass (`repeat-case19.log`), and a mutant that counts the age of an answer from the end of its lookup fails case 19 and no other (`mutant-m3-case19.log`). The build output, 320 MiB, was removed with `cargo clean` in the folder of the probe; `exe.txt`, the path of the test binary, is one more file there.

### What was built and run

Under `target/design2-140/` in the task worktree, which git ignores; on macOS, offline, every command with a time limit. Nothing ran on Linux, nothing ran as root, no user and no group was created, and no signal was sent.

1. **The throwaway implementation, brought to this text**: `probe/src/lib.rs` (506 lines of code and one unit test) and `probe/tests/access.rs` (1 940 lines, 56 test functions: the 53 cases of kind A and the 3 of kind I), copied from `target/design-probe-140/` and changed: the rename, the source of `LookupStopped`, `names_other_than`, the support of the tests rewritten to the new conventions with a copy of `wait_for` of the harness, the cases 64 and 65 added, case 53 removed, the cases 2, 10, 29, 46, 54 and 55 changed. All 56 pass, and the unit case 56 too. The linter with the lints of the workspace is clean for the host and for `x86_64-unknown-linux-gnu`.
2. **Repeated runs**: the test target ran 40 times in a row without a failure (`repeat.log`).
3. **Mutant M1**, that of design review 1 (a failed or panicked lookup falls back to the kept answer): the cases 64 and 65 fail, the other 54 pass (`mutant-m1.log`).
4. **Mutant M2**, the lookup on the calling thread: the cases 6, 10, 12, 50, 64 and 65 fail at once, and the cases 19 to 22 fail when the watchdog of the gate has passed; the whole run took 120 seconds and did not hang (`mutant-m2.log`). Case 21 holds two lookups one after the other on the one thread and so takes two watchdogs.
5. **A test that fails while a lookup waits at the gate**: 0.01 s when `release` is a local of the body, 60.00 s when the sending end is leaked (`failing-test-hold.log`). Both throwaway tests were taken out of the probe again.
6. **The linter for Linux over an acceptance target**, for case 66: `cargo clippy --offline -p pero-acceptance --test config_main --target x86_64-unknown-linux-gnu -- -D warnings` in the worktree exits with 0 (`cross-clippy-acceptance.log`).
7. **The lock line**, for F12: see the row of F12 (`lock-trial.diff`).

### What was only worked out by hand

- Everything that the iteration 1 list names, which still holds: Linux beyond the linter, the numbers of Tokio’s blocking pool, a runtime that shuts down while a lookup is queued.
- The four consequences of a hung user database. The two numbers of the third are those of design review 1 (`target/dr1-140/probe-shutdown.log`); nothing of it was measured again. That `LocalRuntime` has `shutdown_background` was read in the sources of Tokio 1.55.1.
- The size of the proposed task 141: the numbers are the reviewer’s.
- The four conditions for `Everyone`: none can be tried before 300 and 018 exist. That `Listener::bind` still changes the mode with a call that follows a link was read in `crates/pero-api/src/server/socket.rs` of the merged 150.
- The cases of kind C other than what points 6 and 7 tried: the workspace was not built with the change.

### For the person, new or changed in this iteration

- A1, an identity without spaces, is marked as a departure from the letter of the concept.
- A2 now says what it means for steps: a step that calls `pero` is an administrator, and the history names the daemon’s user.
- A6 has its full price, and the task that would remove it is proposed: 141-access-lookup-bound. It is not built unless the person asks.
- A17 is new: the four conditions under which the socket is opened to every user, of which the third waits for task 018.

### Leftovers of iteration 2

No `rm` was run, and no script deleted anything. What is left, all under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/`, which git ignores and which goes with the worktree:

- `design2-140/probe/`: the sources of the probe of this iteration (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `src/lib.rs`, `tests/access.rs`). Its build output, 557 MiB, was removed with `cargo clean` in that folder. To run it again: `CARGO_TARGET_DIR="$PWD/target" cargo test --offline` there.
- `design2-140/lib.baseline.rs` and `design2-140/access.baseline.rs`: copies of the two sources, from which the probe was restored after each mutant.
- `design2-140/baseline-build.log`, `mutant-m1.log`, `mutant-m2.log`, `failing-test-hold.log`, `repeat.log`, `cross-clippy-acceptance.log`, `lock-trial.diff`, `lock-trial.err` (empty): the outputs.
- `design2-140/150-spec.md`, `150-code-review-1.md`, `150-notes.md`: read-only copies of three documents of 150, taken from its branch with `git show` before 150 was merged.
- `debug/` and `x86_64-unknown-linux-gnu/`: the build output of the workspace that the linter of point 6 and `cargo metadata` wrote, 257 MiB. `cargo clean` at the root of the worktree removes them, and with them every folder named here and the leftovers of iteration 1 and of design review 1.
- The leftovers of iteration 1 (`design-probe-140/`) and of design review 1 (`dr1-140/`, `dr1-140-board.md`) are as they were; nothing of them was changed.

No process is left.
