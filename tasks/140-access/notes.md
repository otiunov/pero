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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 2, approved in `design-review-2.md`, before any code of the task exists. `crates/pero-access/src/lib.rs` is the empty stub of the workspace setup and there was nothing else to read. Not read: the designer’s probes (`target/design-probe-140/`, `target/design2-140/`) and the reviewers’ probes (`target/dr1-140/`, `target/dr2-140/`), their written-out cases included. The tests come from the two documents alone, so that they pass on the designer’s implementation would be a second reading of the cases and not a copy.

### The branch

- `git merge origin/main` at 3423232 (111 merged), with the default message: clean, commit fa0a123.
- The tests of kind A, the manifest line, the lock line and this section are the commit after it, 89779a0.
- The three tests of kind I (the cases 24 to 26), the one `mod` line and the changed sentences of the header of `main.rs`, and the update of this section are one more commit on top of it. The main session decided, after the first report of this step, that these three cases are written here, as `test-cases.md` places them.

### Files to freeze

Changed under `tests/acceptance/`, one line:

- `tests/acceptance/Cargo.toml`: `pero-access = { workspace = true }` under `[dev-dependencies]`, between `jsonschema` and `pero-config`.

Added under `tests/acceptance/`, thirteen files of one test target, `access`:

- `tests/acceptance/tests/access/main.rs`: the module list and the rules of the tests.
- `tests/acceptance/tests/access/support.rs`: the conventions of `test-cases.md` as helpers; no tests. `Users` with `set`, `remove`, `fault`, `calls`, `asked`, `threads`, `close_gate`, `open_gate`; `Started::next`, which is `started()`; `Fixed` and `Recording`; `world`, `auth_of`, `clock`, `after`, `local`, `none`, `now`, `chain`; the identities; `u`, `g`, `map`, `try_map`, `sample`; `scope`, `levels`, `hidden`, `forbidden`; `start`, `list`, `list_in`, `reload`, `reload_in`, `status`.
- `tests/acceptance/tests/access/surface.rs`
- `tests/acceptance/tests/access/identity.rs`
- `tests/acceptance/tests/access/who.rs`
- `tests/acceptance/tests/access/kept.rs`
- `tests/acceptance/tests/access/waiting.rs`
- `tests/acceptance/tests/access/mapping.rs`
- `tests/acceptance/tests/access/check_space.rs`
- `tests/acceptance/tests/access/check_all.rs`
- `tests/acceptance/tests/access/command.rs`
- `tests/acceptance/tests/access/answers.rs`
- `tests/acceptance/tests/access/real_system.rs`: the three cases of kind I, the only tests that ask the user database of the machine.

Outside `tests/acceptance/`: `Cargo.lock` has the one line `"pero-access",` in the entry of `pero-acceptance`, between `"jsonschema",` and `"pero-api",`, written by `cargo metadata --offline --format-version 1`; `git diff -- Cargo.lock` showed that line and no other.

Nothing else changed: `tests/acceptance/src/` and the targets of the other tasks are byte for byte as on main. No further dependency was needed. The specification names none for the tests: `tokio` with `macros` and `rt`, `pero-contracts`, `pero-platform` and the harness are in the manifest of the acceptance crate already. No `log`.

The helpers are in `support.rs` of the target and not in `tests/acceptance/src/`: the main session asked for it, `spec.md`, section 13, keeps the harness out of this task, and nothing in them is of use to a task that does not test `pero-access` (they are the user database, the two stubs and the values of this task’s cases). The one wait they need is `pero_acceptance::wait_for`, used as it is.

### Tests and the cases they cover

56 tests: one for every case of kind A, the cases 1 to 23, 27 to 52, 54, 55, 64 and 65, which are 53, and one for every case of kind I, the cases 24 to 26. The number in a test name is the number of its case. Where a case is a table or a loop over faults, the test goes through the rows and names the row in the message of a failure.

#### `tests/acceptance/tests/access/surface.rs`

- `case_01_every_item_of_the_interface_is_at_the_crate_root_and_the_constants_have_their_values`: case 1
- `case_02_the_traits_of_the_types_and_the_signatures_of_the_methods`: case 2
- `case_03_both_interfaces_are_implemented_outside_the_crate_and_admit_does_not_wait`: case 3

#### `tests/acceptance/tests/access/identity.rs`

- `case_04_an_identity_is_a_name_a_set_of_groups_and_the_owner_mark`: case 4
- `case_05_the_actor_of_an_identity_is_a_user_with_its_name`: case 5

#### `tests/acceptance/tests/access/who.rs`

- `case_06_a_user_has_its_name_and_groups_and_the_lookup_is_on_another_thread`: case 6
- `case_07_the_user_of_the_daemon_and_the_user_id_0_are_owners`: case 7
- `case_08_a_user_id_without_a_user_is_an_unknown_user`: case 8
- `case_09_a_lookup_that_fails_is_returned_with_its_cause`: case 9
- `case_10_a_lookup_that_panics_did_not_finish_and_the_value_works_afterwards`: case 10
- `case_11_an_owner_without_a_user_is_let_in_under_its_user_id`: case 11
- `case_12_an_owner_is_never_refused_whatever_the_lookup_does`: case 12
- `case_55_outside_a_runtime_no_lookup_is_made_and_an_owner_is_let_in`: case 55

#### `tests/acceptance/tests/access/kept.rs`

- `case_13_an_answer_is_used_for_less_than_60_seconds_after_its_own_lookup`: case 13
- `case_14_an_answer_from_the_future_of_the_clock_is_not_used`: case 14
- `case_15_no_such_user_is_an_answer_and_is_kept_too`: case 15
- `case_16_a_failure_is_not_kept`: case 16
- `case_17_a_user_that_is_removed_is_known_for_less_than_60_seconds_more`: case 17
- `case_18_a_level_that_a_group_gave_ends_less_than_60_seconds_after_the_user_left_it`: case 18
- `case_19_the_age_of_an_answer_counts_from_the_start_of_its_lookup`: case 19
- `case_23_nothing_waits_on_the_clock_while_no_call_is_in_flight`: case 23
- `case_64_a_kept_answer_that_ran_out_never_stands_in_for_a_failed_lookup`: case 64
- `case_65_an_owner_whose_lookup_fails_is_let_in_without_the_answer_that_ran_out`: case 65

#### `tests/acceptance/tests/access/waiting.rs`

- `case_20_the_thread_of_the_runtime_is_free_while_a_lookup_waits`: case 20
- `case_21_the_lookups_of_two_user_ids_run_at_the_same_time`: case 21
- `case_22_a_call_that_is_dropped_while_its_lookup_runs_leaves_the_value_usable`: case 22

#### `tests/acceptance/tests/access/mapping.rs`

- `case_27_a_map_holds_what_it_was_given`: case 27
- `case_28_a_map_with_an_empty_name_or_an_administrator_grant_is_refused`: case 28
- `case_29_whether_a_map_names_somebody_other_than_one_user`: case 29
- `case_30_a_subject_is_a_user_or_a_group_by_name`: case 30

#### `tests/acceptance/tests/access/check_space.rs`

- `case_31_the_scope_holds_the_level_of_the_caller_and_not_the_level_that_was_asked`: case 31
- `case_32_of_several_grants_the_highest_counts`: case 32
- `case_33_a_subject_matches_by_its_kind_and_names_are_compared_exactly`: case 33
- `case_34_a_space_that_is_not_there_and_one_without_a_level_give_one_value`: case 34
- `case_35_a_space_without_grants_is_for_administrators_only`: case 35
- `case_36_an_administrator_has_that_level_in_every_space_of_the_map_and_in_no_other`: case 36
- `case_37_with_no_mapping_at_all_an_owner_is_an_administrator_and_nobody_else_has_a_level`: case 37
- `case_38_a_level_is_not_inherited_and_the_name_of_a_space_gives_nothing`: case 38
- `case_39_a_level_below_the_one_that_is_needed_is_forbidden`: case 39

#### `tests/acceptance/tests/access/check_all.rs`

- `case_40_without_a_space_the_scope_holds_the_spaces_with_at_least_the_level`: case 40
- `case_41_a_caller_with_a_level_nowhere_is_not_refused`: case 41
- `case_42_an_administrator_has_every_space_of_the_map`: case 42
- `case_43_a_member_of_every_other_space_does_not_get_the_system_space`: case 43
- `case_44_a_scope_holds_its_entries`: case 44

#### `tests/acceptance/tests/access/command.rs`

- `case_45_a_caller_with_the_level_is_admitted_with_its_identity_and_its_scope`: case 45
- `case_46_a_caller_without_an_identity_is_refused_before_the_check`: case 46
- `case_47_the_check_gets_the_identity_the_space_of_the_request_and_the_level_of_the_command`: case 47
- `case_48_the_refusals_of_the_check_become_the_refusals_of_the_command`: case 48
- `case_49_a_request_without_a_space_is_admitted_with_the_spaces_of_the_caller`: case 49

#### `tests/acceptance/tests/access/answers.rs`

- `case_50_every_refusal_has_its_error_kind_its_status_and_its_text`: case 50
- `case_51_the_cause_of_a_failed_lookup_is_in_the_chain_and_not_in_the_answer`: case 51
- `case_52_the_answer_does_not_tell_a_space_that_is_not_there_from_one_that_is_hidden`: case 52
- `case_54_a_daemon_without_any_configuration_of_access_serves_its_owners_only`: case 54

#### `tests/acceptance/tests/access/real_system.rs`

- `case_24_the_user_of_the_test_and_the_user_id_0_are_owners_of_its_daemon`: case 24
- `case_25_the_daemon_of_a_user_id_that_nobody_has`: case 25
- `case_26_the_user_database_of_the_system_is_the_one_of_the_platform_module`: case 26

### What the three tests of kind I assume about the machine

They ask the user database of the machine, read-only: `pero_platform::user_by_uid` and `SystemUsers` for the user that runs the test (`pero_platform::current_uid()`), for the user id 0, and for at most sixteen user ids from 4 000 000 000 down in steps of 7919. They create nothing, change nothing, send no signal and wait for no time; the clock is a `ManualClock`. Every expected value is read at run time, so no name and no group of a machine is written into a test.

- **Case 24** assumes nothing: `expected(uid, true)` is an identity whatever the user database answers, a user, no user or a failure.
- **Case 25** needs one of the sixteen user ids, other than the user of the test, to have no user, and a second one for `absent(a)`; `absent` fails the test with a message that says so when there is none. As the user id 0 the first call is an owner, `expected(0, true)`, as the case says. When the system has no user for the user of the test (a user id without an entry, as in some containers), the first call is `UnknownUser`, as the case says. The case does not say what holds when the user database fails for the user of the test: the test then expects `AuthenticationError::Lookup` with that user id, which is N6, and does not fail for the machine.
- **Case 26** needs `pero_platform::user_by_uid` to return `Ok` for the user of the test, for the user id 0 and for the absent user id, as the case says (“Both are `Ok`”): a user database that fails for one of them fails this test, by the case.
- A user database that answers differently at two calls a moment apart (a directory service that comes and goes) can fail any of the three: the expected value and the value of the crate are two lookups. The tests do not try to hide that.
- Run on macOS as an ordinary user (user id 502). Not run on Linux, as the user `runner` of GitHub Actions or as the user id 0: worked out by reading. `runner` and `root` have entries there, and that `pero_platform::user_by_uid` returns `Ok(None)` for a user id near 4 000 000 000 on Linux is the assumption that the designer recorded under “What was only worked out by hand”; the check of the pull request is the first run on Linux.

### Cases without a test here

- Case 53: withdrawn in design iteration 2; its number stays empty.
- No case of kind A or of kind I is left out, and no two statements of the specification were found to disagree.
- The cases 56 (kind U) and 57 to 63 and 66 (kind C) are the developer’s and the integration tester’s.

### Unit tests that the developer owes

- **Case 56** (N12), as `test-cases.md` has it: the number of kept answers. No seeded fault of that kind is caught by a test of this target, because nothing public shows the kept answers.
- **A level is not inherited through the name of a space** (M6, D16). Not a case of `test-cases.md`, and so not a frozen test: the main session decided that the gap found by the seeded faults is closed by a unit test of the developer. What it must show: a map with two spaces of which one name begins with the other, for example `team` and `team-dev`, with a grant in one only (`team` gives `u(alice)` = member, `team-dev` gives nothing); `alice` is `NotVisible` in `team-dev`, and `check(alice, None, reader)` holds `team` alone; and the same with the grant in `team-dev` only, where `alice` is `NotVisible` in `team`.

### Where a test says more than the words of its case

Each of these follows from a statement that the case names in its column “Checks”, or from one that the specification gives for the same call; none is a guess.

- Where a case says “an error” for a caller that is no owner, the test names the variant that the statement gives: `UnknownUser` in case 15 (a) (N5), `Lookup { uid: 1001, .. }` in case 16 (a) (N6), `LookupStopped` with a panic as its cause for the third call of case 10 (N7, N11), and the failure of its fault in case 64 (d) (N11).
- Case 34 (b) compares the two results with each other, as the case says, and with `hidden(ghost)` (Z1).
- Case 46 compares the source of the `AccessError` with the source of the inner error, besides the text (E4).
- Case 47 compares each admitted value with `Admitted { identity: alice, scope: {} }` (D2).
- Case 7 compares the owner of the second daemon with `Identity::owner("root", ["wheel"])` (N4); case 49 compares the identity of the user id 1006 (N3).
- The text `cannot look up the user with id 1003` of the cases 9 and 51 is read from a `UserError::Lookup` that the test builds, as the conventions allow, so the tests do not freeze a text of `pero-platform`.
- `Fixed` gives its answer once and fails the test at a second call: an error of authentication cannot be copied, and `admit` calls its authenticator once (D1).

### What was checked against a stand-in

The tests cannot compile in the workspace before development: `cargo check -p pero-acceptance --test access` fails with the unresolved imports of `pero_access` and with nothing else (`target/at-140/real-check-access.log`), and the other targets build as before (`config_main` was checked). To try the tests, a stand-in of the public interface was written from the specification, 494 lines, under `target/at-140/ws/pero-access/`, and the target `access` was built against it in a scratch workspace, `target/at-140/ws/`: a copy of the manifest of the acceptance crate whose `[lib]` and `[[test]]` point at the files of the worktree and whose `pero-access` is the stand-in, with a copy of `Cargo.lock`. The source tree was never changed for it. All of it on macOS, offline, each command with a time limit.

- **The stand-in:** 56 of 56 tests pass (`run-final-56.log`); before the three cases of kind I were added, 53 of 53 (`run-final.log`). The test binary ran 20 times in a row without a failure, with 53 tests (`repeat.log`) and again with 56 (`repeat-56.log`), each run in about 0.02 s.
- **The linter**, `cargo clippy -p pero-acceptance --test access -- -D warnings` in the scratch workspace, with the `clippy.toml` of the worktree: clean for the host and for `--target x86_64-unknown-linux-gnu`, with 53 tests (`clippy-2.log`, `clippy-linux-2.log`) and with 56 (`clippy-3.log`, `clippy-linux-3.log`). `cargo fmt --all -- --check` in the worktree: clean.
- **Seeded faults for the cases of kind I:** three new ones and five of the 95 run again, with 56 tests (`mutants-kind-i.tsv`); all eight are caught. `SystemUsers` that knows nobody, and one that asks another user id: 24, 25 and 26. `LocalUsers::new` that ignores its `daemon_uid`: 24 and 25. Of the five older ones, each is now caught by 24 or 25 besides the cases that caught it before.
- **Seeded faults, with the 53 tests of kind A:** 95, one at a time, written into the stand-in by `mutate.py` and run by `run-mutants.sh`; the table is `mutants-53.tsv` and every run has its log in `mutants/`. **93 are caught, 2 are not.**
  - The lookup on the thread that called `authenticate`: the cases 6, 10, 12, 50, 64 and 65 fail at once, and the cases 19, 20, 21 and 22 fail through the watchdog of the gate; the run ended after 120 s and did not hang (`mutants/lookup_on_the_calling_thread.log`).
  - A failed or panicked lookup that falls back to the kept answer: 64 and 65; for owners only: 65; for the other callers only: 64. The age of an answer counted from the end of its lookup: 19 alone. An answer used for 60 seconds, for 59 or for 61: 13, 15, 17, 18, 19, 64, 65. An answer from the future of the clock: 14 alone. A sleep left on the clock: 23 alone. Lookups one after the other: 21 alone, through the watchdog of `started()` after 60 s. A dropped call that breaks the value: 22 alone. The faults of `names_other_than` (five): 29 alone. The faults of `AccessMap::new` (six): 28 alone.
  - Not caught, `run_out_answers_never_dropped` (N12: an answer that ran out is never dropped): outside kind A. It is case 56, kind U, the developer’s, which counts the kept answers; nothing public shows them.
  - Not caught, `child_inherits_by_name_prefix`: a level that counts also in every space whose name begins with the name of the space of the grant, or the reverse. No case of kind A has two spaces of which one name begins with the other and whose grants differ for one identity (case 38 has `team`, `alice-dev` and `bob-dev`), and the tests add no value that the cases do not name. The plain form of the same fault, the grants of every space count, is caught by eight cases (34, 35, 38, 40, 43, 48, 49, 50), and the map knows no parent, so such a rule could only be invented from names. Closing it in case 38 would change `test-cases.md`, which is not this step’s; the main session decided that it stays as it is and that the developer owes a unit test for it (“Unit tests that the developer owes”, above).

### Commands for the developer

- `cargo test -p pero-acceptance --test access`: the 56 tests. One test: `cargo test -p pero-acceptance --test access case_19`.
- `cargo clippy -p pero-acceptance --test access -- -D warnings`, and the same with `--target x86_64-unknown-linux-gnu` (case 66).
- Case 63: the test binary twenty times in a row.
- With an implementation that holds a lookup on the calling thread the cases 19 to 22 take 60 s for every held lookup before they fail; that is the watchdog and no hang.
- `scripts/check.sh` is red on this branch until the crate exists, because the target `access` does not compile; formatting is clean.

### Leftovers of step 2a

No `rm` was run and no script deleted anything. No signal was sent. Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/at-140/`, which git ignores:

- `ws/Cargo.toml`, `ws/Cargo.lock`, `ws/pero-access/Cargo.toml`, `ws/pero-access/src/lib.rs`: the scratch workspace and the stand-in, which is the baseline again. Its build output, `build/`, 1.2 GiB after the first round and 814 MiB after the second, was removed with `cargo clean` there each time (`cargo-clean.log`, `cargo-clean-2.log`). To run it again: `CARGO_TARGET_DIR="$PWD/../build" cargo test --offline --test access` in `ws/`.
- `lib.baseline.rs`: a copy of the stand-in. `mutate.py`, `run-mutants.sh`: the two scripts of the seeded faults; they overwrite `ws/pero-access/src/lib.rs` and delete nothing.
- `mutants-53.tsv`, `mutants-kind-i.tsv`, `run-mutants.out` and `run-mutants-i.out` (both empty) and `mutants/`, 98 logs, one for every fault; the logs of the five faults that ran twice are those of the second run.
- The outputs: `merge.log`, `metadata.err` (empty), `build-1.log`, `build-2.log`, `run-1.log`, `run-final.log`, `repeat.log`, `exe.txt`, `fmt.log`, `fmt-check.log`, `clippy-1.log`, `clippy-2.log`, `clippy-3.log`, `clippy-linux.log`, `clippy-linux-2.log`, `clippy-linux-3.log`, `real-check-access.log`, `real-check-config-main.log`, `cargo-clean.log`, `cargo-clean-2.log`, `run-56.log`, `run-final-56.log`, `repeat-56.log`.

`target/debug/` of the worktree holds the output of the two `cargo check` runs named above. `cargo clean` at the root of the worktree removes all of it with the rest of `target/`. No process is left: `pgrep` found no test binary after the runs, also after the one fault whose run took 120 s.

## Development, iteration 1

The crate `pero-access` is built as `spec.md`, sections 5 and 6, have it. Nothing outside `crates/pero-access/`, `Cargo.lock` and this file changed; nothing under `tests/acceptance/` was touched, and nothing is wired into the binary.

### What was built, file by file

- `crates/pero-access/Cargo.toml`: the dependencies of section 11, as written there: `pero-contracts`, `pero-platform`, `thiserror`, `tokio` with `rt`; for tests `tokio` with `macros` and `rt`.
- `crates/pero-access/src/lib.rs`: the crate documentation, the six private modules and the public items at the crate root (G1).
- `src/identity.rs`: `Identity` (5.1; I1 to I3).
- `src/authentication.rs`: `Authenticator` and `AuthenticationError` (5.2).
- `src/local.rs`: `IDENTITY_TTL`, `ROOT_UID`, `UserLookup`, `SystemUsers`, `LocalUsers` and its `Authenticator` (5.3; N1 to N16). The lookup goes through `tokio::runtime::Handle::try_current()` and `Handle::spawn_blocking`; the kept answers are a `RefCell<BTreeMap<u32, Kept>>` that is never borrowed across the wait. Four unit tests and one more of N7.
- `src/map.rs`: `Subject`, `Grants`, `AccessMap`, `AccessMapError`, and `Authorizer for AccessMap` (5.4; M1 to M6, Z1 to Z5). One unit test.
- `src/authorization.rs`: `Scope`, `AuthorizationError`, `Authorizer` (5.5; Z6).
- `src/command.rs`: `Admitted`, `AccessError` with `code()`, `From<AccessError> for ApiError`, `admit` (5.6; D1 to D5, E1 to E4).
- `Cargo.lock`: the entry of `pero-access` got its list, `"pero-contracts"`, `"pero-platform"`, `"thiserror"`, `"tokio"`, written by Cargo; `git diff 8af5a85 HEAD -- Cargo.lock` shows these six lines (the list with its brackets) and no other. No package is new.

1 034 lines in `src`, of which about 330 are unit tests.

### Unit tests, and the cases of kind U and C

Unit tests, six, all in the crate:

| Test | What it holds |
| --- | --- |
| `local::tests::case_56_the_number_of_kept_answers` | Case 56 (N12), as `test-cases.md` has it: 10, then 11, still 11 before the last call, then 2; and the two that are left are used without a lookup |
| `local::tests::case_56_an_answer_that_is_old_when_it_is_kept_is_kept_and_not_used` | The second half of N12: a lookup that is held for `IDENTITY_TTL` of the clock; its answer is kept, the next call asks again, and one answer stays |
| `local::tests::a_call_waits_for_its_lookup_without_a_limit_and_without_a_sleep_of_the_clock` | Design review 2, F17 (D11, N2, N13): while a lookup is held, `pending_sleeps()` is 0 and `next_deadline()` is `None`; the clock moves by an hour; the call is still pending and the clock still holds nothing; let through, the call returns its answer, and nothing is left on the clock. 141 may rewrite it |
| `local::tests::an_owner_waits_for_its_lookup_too` | The same for the user of the daemon (section 12, consequence 1) |
| `local::tests::outside_a_runtime_a_call_is_ready_at_once` | N7 without a runtime: ready at the first poll, `LookupStopped` with no source, nothing kept |
| `map::tests::a_level_is_not_inherited_through_the_name_of_a_space` | The test owed from step 2a (M6, D16): `team` and `team-dev`, a grant for `alice` in one only, in both directions and for a group grant; `NotVisible` in the other space at every level, and the scope without a space holds the one space alone |

The cases of kind C are commands and stay commands: case 61 forbids the words a test would need to read the sources or to start a command from inside the crate. Each was run here, on macOS; the outputs are under `target/dev-140/`.

| Case | Command | Result |
| --- | --- | --- |
| 57 | `scripts/check.sh` | Exit code 0; 1 551 Rust tests passed, none failed, none ignored (`check.log`) |
| 58 | `cargo tree -p pero-access --edges normal --depth 1` | The four lines `pero-contracts`, `pero-platform`, `thiserror`, `tokio` (`tree.log`) |
| 59 | `grep -l 'pero-access' crates/*/Cargo.toml tests/acceptance/Cargo.toml` | The two files `crates/pero-access/Cargo.toml` and `tests/acceptance/Cargo.toml` |
| 60 | The diff of `Cargo.lock` | Against the frozen commit: only the list of `pero-access`. Against main it also has the line of `pero-acceptance` from step 2a. The branch was not updated with main in this step |
| 61 | The search for the words in `crates/pero-access/src` | No line, also with `target_os` added to the words |
| 62 | `cargo clippy -p pero-access --all-targets --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0 (`case-62.log`) |
| 66 | `cargo clippy -p pero-acceptance --test access --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0 (`case-66.log`) |
| 63 | The test binary of the target `access`, twenty times in a row, each under an alarm of 300 s | 20 of 20 runs with 56 passed (`repeat-20.log`) |

### The other runs

- `cargo test -p pero-access`: 6 passed (`unit-final.log`).
- `cargo test -p pero-acceptance --test access`: 56 passed, and five times in a row through Cargo, 5 of 5 (`access-1.log`, `access-5x.log`). Each run takes about 0.02 s; no wait of the test support reached its watchdog.
- `cargo test -p pero-acceptance --test skeleton`: 43 passed. `--test contracts_foundation`: 92 passed, case 81 among them.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0 (`clippy-linux.log`). `cargo build --workspace --locked`: exit code 0.
- The freeze: `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c -- tests/acceptance/` shows nothing.
- No run reached a time limit. No process of a test was left.

### Departures and choices

No departure from the specification. No acceptance test defect was found. Choices where the specification leaves the code open; none is an assumption about behaviour, so `docs/open-questions.md` is unchanged:

- **One reading of the clock per call before the lookup.** The time `now` of N9 and the time `t` of the lookup that follows are the same reading. `keep` reads the clock once more (N12). So a call that makes a lookup reads the clock twice, and one that uses a kept answer once.
- **`LocalUsers` is not `Sync`.** The kept answers are in a `RefCell`; section 5.3 promises neither `Send` nor `Sync`. The lookup itself is held in an `Arc`, which is what goes to the blocking thread.
- **Which fault `AccessMap::new` reports** (M1 leaves it open): an empty administrator first; then the spaces in the order of their names, and within a space the grants in the order of `Subject`, the first fault found.
- **The age of an answer** is compared in milliseconds as an unsigned number: a negative age (the clock was set back behind the start of the lookup) is not usable, as N9 has it.
- **The watchdog of the unit tests.** Three unit tests hold a lookup on its thread. They wait for its start with `recv_timeout` of the standard channel, 60 seconds, and panic with a message that names the lookup; that is a watchdog that only ends a failing test, as the harness has one, and no result depends on it. The harness itself cannot be used here: the crate must not depend on the acceptance crate. The held lookup waits on a channel whose sending end is a local of the test body, so a test that fails lets its lookup through when it unwinds. The tests poll the call by hand with a waker that does nothing and then await it; no test sleeps or reads the time.

### What is unverified

- **Linux.** Nothing ran on Linux; the linter passes for the Linux target. The cases 24 to 26 and `pero_platform::user_by_uid` were read once more for the user `runner` of GitHub Actions:
  - `absent` takes only a user id for which the system answers `Ok(None)`. On Linux `getpwuid_r` answers “not found” as 0 with no entry, or as `ENOENT` or `ESRCH`, and the platform module reads all three as `Ok(None)`. Another error code of a name service module (`EIO`, `EBADF`, `EPERM` and others, which some modules return for an id they do not know or when their service is down) is `Err`; `absent` skips such an id, and the cases 25 and 26 fail with the message of `absent` only if all sixteen ids answer so. With the plain files of a runner image this is not expected.
  - `runner` and `root` have entries in the image, so case 26 gets `Ok` for both. In a container whose user id has no entry, the cases 24 and 25 hold by their own branches, and case 26 holds because `Ok(None)` is `Ok`.
  - If the check runs as the user id 0: in case 24 the two calls are for one user id, and the second is answered from the kept answer; in case 25 the user of the test is an owner through `ROOT_UID`, which the test expects.
  - The groups: every expected value and every value of the crate comes from two lookups a moment apart, so they differ only when the user database changes between them. The group list on Linux comes from `getgrouplist`, which asks every configured source; a group id without a name is left out by the platform module on both sides alike.
- **The runtime that shuts down while a lookup is queued** (N7, the `source` that is no panic): no test, as `test-cases.md` says; the code passes the join error on whatever it is.
- **A user database that is slow in the real system**: the gate of the tests stands for it.

### Leftovers of this step

No `rm` was run, no script deleted anything, no signal was sent, nothing was pushed. Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/dev-140/`, which git ignores, the outputs of the runs: `unit-1.log`, `unit-final.log`, `access-1.log`, `access-5x.log`, `repeat-20.log`, `skeleton.log`, `contracts_foundation.log`, `check.log`, `clippy-linux.log`, `build.log`, `tree.log`, `case-62.log`, `case-66.log`. `target/` also holds the build output of these runs, for the host and for `x86_64-unknown-linux-gnu`; `cargo clean` removes it.

## Development, iteration 2

After code review 1 (`code-review-1.md`: no P0, no P1, two P2 on tests). Only tests changed: `crates/pero-access/src/command.rs` got a test module, and the test module of `crates/pero-access/src/local.rs` got a watchdog and two tests. No line of product code changed, nothing under `tests/acceptance/`, no other crate, no dependency; `Cargo.lock` is unchanged.

### F1 (P2), closed: the refusals of `admit`

Four unit tests in `command.rs`, with the map SAMPLE of the test cases built in the test module, the request `run_start` for the workflow `nightly`, a `Fixed` authenticator and a `Recording` authorizer:

| Test | Row of the table in F1 |
| --- | --- |
| `command::tests::the_needed_level_in_another_space_does_not_show_a_space` | `alice` in `system`, `empty`, `nowhere`: `NotVisible` with the space of the request |
| `command::tests::the_needed_level_in_another_space_does_not_raise_a_level` | `alice` in `prod`: `Forbidden { command: "run_start", space: prod, level: reader, needed: member }` |
| `command::tests::an_owner_is_refused_a_space_that_does_not_exist` | `Identity::owner("uid:501", [])` in `nowhere`: `NotVisible { space: nowhere }` |
| `command::tests::a_refusal_of_the_check_is_passed_on_after_one_call` | `alice` in `team` with an authorizer that answers `Err(NotVisible)`, then one that answers `Err(Forbidden)`: that refusal, and exactly one recorded call, `(alice, Some(team), member)`. The refusals of the stub name the space `elsewhere`, so the test also sees that the refusal returned is the one of the check |

Each mutant was applied by hand to `admit`, one at a time, the unit test binary was built and run, and the file was put back with `git checkout --`. Equivalents of the mutants of the review, written by me:

| Mutant | What was changed | Tests that failed |
| --- | --- | --- |
| C19 | After `NotVisible` the check is asked again without a space, and a scope that is not empty admits | `the_needed_level_in_another_space_does_not_show_a_space`, `a_refusal_of_the_check_is_passed_on_after_one_call`, `an_owner_is_refused_a_space_that_does_not_exist` (9 passed, 3 failed) |
| C21 | The same after `Forbidden` | `the_needed_level_in_another_space_does_not_raise_a_level`, `a_refusal_of_the_check_is_passed_on_after_one_call` (10 passed, 2 failed) |
| C20 | An owner is admitted before the check, with an empty scope | `an_owner_is_refused_a_space_that_does_not_exist` (11 passed, 1 failed) |
| C22 | An owner is admitted before the check, with the scope of a check without a space | `an_owner_is_refused_a_space_that_does_not_exist` (11 passed, 1 failed) |

### F2 (P2), closed: the held lookup has the watchdog

`Everybody::user_by_uid` of the unit tests waits for its release with `recv_timeout(WATCHDOG)`, 60 seconds, the constant of the other wait. Let through, or with the sending end gone, it goes on as before. When the time runs out it panics with a message that names the user id; the call that waits for it then gets `LookupStopped` (or, for an owner, the identity `uid:<n>`), and its test fails on that. A lookup that just went on after the time would let `an_owner_waits_for_its_lookup_too` pass after 60 seconds for the fault L36, so that a result would depend on the watchdog; the panic prevents that.

This is one more wait on real time of the kind the unit tests already had (F4 of the review): a watchdog that only ends a failing test. A passing test lets its lookup through or drops the sending end at once, never waits for it, and no result depends on it. The comment next to it says so. The 12 unit tests pass in 0.00 s.

Each fault was applied by hand, one at a time; the built unit test binary was started directly under `perl -e 'alarm shift; exec @ARGV' 300`, and the file was put back with `git checkout --`. Each run ended red by itself, with exit code 101, long before the alarm:

| Fault | What was changed | Ended after | Result |
| --- | --- | --- | --- |
| L24 | `look_up` calls `lookup.user_by_uid(uid)` on the calling thread | 60 s | 8 passed, 4 failed: the four tests that hold a lookup |
| L36 | `authenticate` makes two lookups, one after the other | 61 s | 7 passed, 5 failed: the four tests that hold a lookup and `case_56_the_number_of_kept_answers` |
| L45 | The first lookup is raced against a sleep of 5 seconds of the clock; when the sleep ends first, a second lookup is started and awaited without a limit | 60 s | 8 passed, 4 failed: the F17 test at once, on `pending_sleeps()`, and the three other tests that hold a lookup through the watchdog |

No run reached its alarm, and `pgrep -fl 'pero_access-'` narrowed to this worktree found nothing after them.

### The P3 findings

- **F3, left as it is.** N10 leaves open which of two overlapping answers stays kept, and the task said to leave the product code alone when in doubt. No change.
- **F5, closed by a unit test**, `local::tests::a_user_id_below_the_one_of_the_daemon_is_no_owner`: with the daemon's user id 501, the user ids 1, 500 and 502 are no owners, and 0 and 501 are. The mutant L17 (`uid <= self.daemon_uid`) fails it (11 passed, 1 failed).
- **F7, closed by a unit test**, `local::tests::an_answer_that_ran_out_during_a_lookup_is_dropped_when_that_lookup_is_kept`: an answer of T0, a lookup for another user id that starts at T0 + 30 s and is held until T0 + 60 s; when it is kept, one answer is left. The mutant L42 (the old answers measured at the start of the lookup) fails it (11 passed, 1 failed).
- **F4 and F6** are not the developer's. For F4: iteration 2 adds the second `recv_timeout(WATCHDOG)` described above, in the same test module.

### The runs

All on macOS, on the committed source, each under a time limit; the outputs are under `target/dev2-140/`.

- `cargo test -p pero-access --locked`: 12 passed, none failed (`unit-final.log`). Before: 6.
- `cargo test -p pero-acceptance --test access --locked`: 56 passed (`access.log`).
- `scripts/check.sh`: exit code 0, "all checks passed", 45 result lines, 1 557 tests passed, none failed, none ignored (`check.log`). Before: 1 551.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0 (`clippy-linux.log`).
- The freeze: `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/` shows nothing. `git diff --stat caea138 HEAD` names `crates/pero-access/src/command.rs`, `crates/pero-access/src/local.rs` and this file only; `Cargo.lock` and `tests/acceptance/Cargo.toml` are unchanged.
- The words `unsafe_code` and `target_os` do not appear under `crates/pero-access/src`.

### Leftovers of iteration 2

No `rm` was run, nothing was deleted in another way, no signal was sent, nothing was pushed. No process is left. No leftover of a mutant: `git status --porcelain` was empty after the last one, before the final runs. Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/dev2-140/`, which git ignores and `cargo clean` removes: `mutate.py` and `run-mutant.sh` (they change one tracked file of `crates/pero-access/src/` and put it back with `git checkout --`; they delete nothing and send no signal), the logs `<mutant>.build.log` and `<mutant>.test.log` for C19, C20, C21, C22, L17, L24, L36, L42 and L45, and `unit-1.log`, `unit-final.log`, `access.log`, `check.log`, `clippy-linux.log`.

## Development, iteration 3

One job: update the branch with main after 132-config-secrets was merged (main `ffcec34`), and resolve the conflict. No source file and no test was changed.

### The merge

`git merge origin/main` on head `b3c45ce` gave the merge commit `94f100f` (parents `b3c45ce` and `ffcec34`). It conflicted in exactly two files, as expected, because both tasks add a line right after `jsonschema`. Both lines were kept, each in its alphabetical place:

- `tests/acceptance/Cargo.toml`, `[dev-dependencies]`: `log = { workspace = true }` (from 132), then `pero-access = { workspace = true }` (from 140).
- `Cargo.lock`, the `dependencies` of the package `pero-acceptance`: `"log",` then `"pero-access",`. Nothing else in the lock was written by hand. `cargo metadata --locked --format-version 1` exits 0, and `cargo build --workspace --locked` exits 0, so the lock is whole and matches the manifests.

The result is main plus the lines of 140: `git diff origin/main -- tests/acceptance/Cargo.toml` shows one added line, `pero-access`; `git diff origin/main -- Cargo.lock` shows the `pero-access` line in `pero-acceptance` and the four dependency lines of the package `pero-access` (`pero-contracts`, `pero-platform`, `thiserror`, `tokio`) and nothing else.

### The runs

All on macOS, on the merge commit, each under a time limit; the outputs are under `target/dev3-140/`.

- `cargo test -p pero-access --locked`: 12 passed, none failed.
- `cargo test -p pero-acceptance --test access --locked`: 56 passed.
- `cargo test -p pero-acceptance --test config_secrets --locked`: 64 passed.
- `scripts/check.sh`: exit code 0, "all checks passed", 1 640 tests passed, none failed, none ignored (`check.txt`). That is the 1 572 of main plus the 12 and the 56 of this task.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning (`clippy-linux.txt`).
- The freeze: `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/tests/access/` shows nothing. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists `tests/acceptance/Cargo.toml` and the 13 files of `tests/acceptance/tests/access/` only.

### Leftovers of iteration 3

No `rm` was run, nothing was deleted in another way, no signal was sent, nothing was pushed. No run hit its time limit and no process is left. Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/dev3-140/`, which git ignores and `cargo clean` removes: `merge.txt`, `metadata.json`, `metadata.err`, `build.txt`, three `test_*.txt` files, `check.txt` and `clippy-linux.txt`.

## Publish

Attempt 1, on macOS. No code and no test was changed.

- The head that was checked is `ad2ea77`. `origin/main` is `ffcec34` and is already an ancestor of it (merge commit `94f100f`), so no new merge was needed. The published head is the commit that adds this section on top of `ad2ea77`.
- `scripts/check.sh`: exit code 0, "all checks passed", 1 640 tests passed, none failed, none ignored.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0.
- `cargo build --workspace --locked`: exit code 0.
- The freeze: `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/tests/access/` shows nothing. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists `tests/acceptance/Cargo.toml` and the 13 files of `tests/acceptance/tests/access/` only. `git diff origin/main -- tests/acceptance/Cargo.toml` shows the one added line `pero-access = { workspace = true }`.
- No run hit its time limit and no process is left. No `rm` was run and no signal was sent. The outputs are under `target/publish-140/`, which git ignores and `cargo clean` removes: `check.log`, `clippy-linux.log`, `build.log`.
