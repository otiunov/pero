Verdict: approved

# 140-access: design review 2

Reviewed: `spec.md`, `test-cases.md` and `notes.md` at f05cce0, with the section `140-access` of `docs/open-questions.md`, against `design-review-1.md`; what changed since review 1 is `git diff dee6cfa HEAD -- tasks/140-access docs/open-questions.md`. The branch holds main 3ec8fac; main is 3423232. Read for it: the concept (“Daemon supervision”, “Layout on disk and configuration”, “Space inheritance”, “API and MCP”, “Access” with its three subsections), `CLAUDE.md`, the specification of 150 as it is merged (A3, D12, D14, F1 to F5, I1 to I5, N3, N6, T3, Z3, Z4, section 12) and its code review 1 (finding 3), the entries of 130 on the socket in `docs/open-questions.md`, the contracts (`Caller`, `Command`, `AccessLevel`, `Actor`, the clock), `pero-platform` (`User`, `UserError`), the harness (`wait_for`), the manifest of the acceptance tests, `Cargo.lock`, and the sources of Tokio 1.55.1 (`LocalRuntime::shutdown_background`, `JoinError`).

No finding of level P0, P1 or P2 is open. F1 to F4 of review 1 are closed in the specification and in the test cases, consistently, and so are the twelve P3 findings. Seven new findings, F17 to F23, are all P3 and go to the backlog. Nothing that review 1 accepted was broken by the changes.

What was run for this review is in “What was run”; what is left behind is in “Left behind”.

## The findings of design review 1

| Finding | Level | State | Checked against |
| --- | --- | --- | --- |
| F1 | P1 | Closed | `AuthorizationError` in 5.5, 5.7, D20, D27, Z1, Z2, D3, D4, in the conventions and in the cases 1 and 2. `Denied` stands only in the one sentence of the specification that says what was renamed. The four error enums of the crate end in `Error` |
| F2 | P2 | Closed | N11, the two rows of section 7, the cases 64 and 65. Run again here: the mutant of review 1 (a failed or panicked lookup falls back to the kept answer) fails exactly 64 and 65; the same fallback for owners only fails 65 alone, and for the other callers only 64 alone. So each of the two cases is needed, and both are enough |
| F3 | P2 | Closed | Section 12, the four numbered consequences; A6, with the same four; section 14, “300, the end of the process” and the line for 301; the row of 300 in section 8. `LocalRuntime::shutdown_background(self)` exists in the Tokio of `Cargo.lock` |
| F4 | P2 | Closed | Section 14, “300, the mode of the socket”, with the four conditions; the notes for 133, 150 and 232; the rows of 300 and 018 in section 8; D26, M3, A17; the cases 2, 29 and 54. `names_someone` stands only in the sentence that says what took its place. Rated in full under “The four conditions” below |
| F5 | P3 | Closed | D5, section 12, A1 in section 15 and in `docs/open-questions.md`, marked as a departure from the letter of the concept |
| F6 | P3 | Closed | D6, the row “A step that calls the API” of section 7, section 12, A2 |
| F7 | P3 | Closed | 5.2, N7, D22, E3, the cases 2, 10, 46, 55 and 64. Rated under “`LookupStopped` and `JoinError`” below |
| F8 | P3 | Closed | N12 and the row “A user is removed from a group” of section 7. One half sentence of the new N12 again says more than N9: F23 |
| F9 | P3 | Closed | Conventions, “The user database of a test” and “The two waits”; section 9. The designer’s run of the mutant with the lookup on the calling thread (`target/design2-140/mutant-m2.log`: ten cases fail, the run ends after 120 s) was read and not repeated |
| F10 | P3 | Closed | The cases 61, 62 and 66, and the last developer note of section 11 |
| F11 | P3 | Closed | Case 53 is withdrawn and its number stays empty; section 2, “The levels” |
| F12 | P3 | Closed | W1, section 13 and case 60 against the files of the branch; see “The lines of the manifest and of the lock file” |
| F13 | P3 | Closed | Section 14, “The contracts owner”; A4 |
| F14 | P3 | Closed, as the main session decided | Section 14, “141-access-lookup-bound, in full”; D11; A6. See F17 and F18 |
| F15 | P3 | Closed | Section 12, “No such user is kept like a user”; the row of section 7; A5 |
| F16 | P3 | Closed | The row of 133 in section 8 and the note for 133 in section 14 |

## New findings

### P3 (backlog; none blocks)

**F17. Since case 19 holds its lookup for one second, no frozen case notices a limit on the wait, or a sleep that a call holds while it waits.**
Specification D11, N2 (“While it runs, `authenticate` is pending”), N13 (“It starts no sleep and no timer”); test cases 19, 20 and 23; `.claude/agents/design-reviewer.md` (the test cases cover every behaviour statement).
Tried: an implementation that gives up after 5 seconds of the clock, and holds one sleep of the clock for as long as a call waits, passes all 56 written-out cases and the unit case. That is the price of keeping 141 free of a test change, which the main session chose, and “a limit alone” is the variant that review 1 rated worse than none. Resolved without touching the frozen set by one more case of kind U, which the developer owns and 141 may rewrite: while a lookup is held, `pending_sleeps()` is 0; the clock moves by an hour; the call is still pending; it returns its answer when the lookup is let through. Until then the code reviewer reads `LocalUsers` for a sleep.

**F18. The sentence that 141 changes no frozen case names two conditions and needs a third.**
Specification section 14 (“nothing, as long as its bound is longer than one second and a call that has ended leaves no sleep behind”); the last sentence of A6 in `docs/open-questions.md`; test cases 2, 9, 10 and 64.
The cases name the types of the two causes: `Lookup.source` is matched as a `UserError` (case 9), and `LookupStopped.source` has the type `Option<tokio::task::JoinError>` (cases 2, 10 and 64). Neither can be cloned, so “an error that several callers share” must reach the first caller as it is and may not change the type of a field; an `Arc` around a cause would change the frozen cases 2 and 9. Tried: a sketch of 141 on those terms (one lookup for a user id in a task of its own, a bound of 5 seconds by the clock, the failure handed to the first caller) passes all 56 cases and the unit case, 20 runs in a row. So the sentence holds with the third condition added. The design of 141 also owes the counterpart of the cases 64 and 65 for a wait that runs out: no older answer then either.

**F19. Condition 4 looks at the folder of the socket and not at the folders above it.**
Specification section 14 (“300, the mode of the socket”, condition 4, and the note for 232), A17; concept, “API and MCP” (“File system permissions control access”).
Who can write a folder above it that has no sticky bit renames the folder of the socket and puts another in its place. The link of condition 3 is harmless then, because the mode is changed without following it; the socket of its own, which is the second reason that condition 4 gives, is not. This holds with `Owner` as well, so it is a rule for where a socket may lie and no fifth condition of `Everyone`: one sentence for 300 and 232. The same sentence can say that the check reads the mode and the owner, and sees no access control list.

**F20. Condition 1 counts the user id 0 as somebody else.**
Specification D26, M3, A3, section 14 (condition 1), A17; 150, I4.
A mapping that names only `root`, or `root` and the daemon’s own user, opens the socket to every user, although the user id 0 is an owner without being named (A3) and is let in with `Owner` (150, I4). That is the opening “for no gain” which iteration 2 removed for the daemon’s user. `names_other_than` takes one name, and case 2 freezes its signature. Accepting this is sound, since the guard holds either way; it then belongs into A17 as one sentence. The other way is a method that takes the names of both owners.

**F21. The note for 300 asks the user database at the start of every daemon, also where the answer cannot matter.**
Specification section 14 (condition 1: “the only call of the start that can wait for a directory service”), M3, D11, section 12 (consequence 4).
The name of the daemon’s user decides only for a mapping that names users and no group: by M3 a map that names nobody is false for every name, and a map that names a group is true for every name. As the note stands, a daemon without any mapping also waits at its start, without a bound (D11), for a lookup whose answer is not used. One sentence for 300: ask for the name only when the map names somebody (`names_other_than("")` is false exactly then, because no subject has an empty name), and do not hold the start of the scheduler for it.

**F22. The one line of `pero-api` that task 018 is for has no owner.**
Specification section 14 (condition 3: “comes with 018 or with you, as the main session places it”), the row of 018 in section 8; `CLAUDE.md`, “Roles and the loop” (“Work inside the crate your task owns. If you need a change elsewhere, record it as a task”).
018 owns `pero-platform` and 300 owns `crates/pero`; `Listener::bind` lies in `crates/pero-api`. For the main session: name the task that changes that line when 018 is written, so that condition 3 is not met in the platform module and missed in the server.

**F23. Two sentences say more than N9 gives.**
Specification N12 (“no call uses it (N9)”) and N11 (“the next call for that user id makes a lookup again”).
An answer whose own lookup took a minute or longer is used after all when the clock is set back, by N9 and by the row of section 7 on a clock that is set back. And the next call makes no lookup when an overlapping lookup of N10 has kept a usable answer meanwhile. N9 says “exactly when” and governs both; no case depends on either sentence. Word them with the next change of the file.

## What the main session asked

### `names_other_than(user)` against what used the old function

Nothing is left of `names_someone`. The new method is used in section 1, D26, 5.4, M3, the first two rows of section 7, section 12, section 14 and A17, and in the cases 2, 29 and 54; every place agrees with M3. The 17 values of case 29 were derived by hand from M3 and agree with the case. Three mutants of the method fail case 29 and no other case: the old `names_someone` under the new name, a method that looks at the administrators only, and one that takes a group with the name of the user for the user. Section 7 agrees with 150: a map that names nobody is false for every name, so a daemon without access configuration binds with `Owner`, which case 1 of 150 freezes.

### `LookupStopped` and `JoinError`

It agrees with the “Errors” decision: the cause is a concrete, typed value under `#[source]`, and the signature has no `anyhow`, no boxed error and no text as an error. It is also not the first type of another crate in a public error of the workspace: `ClientError` of `pero-api` keeps `hyper::Error`, `hyper::http::Error` and `serde_json::Error`, and the contracts keep `serde_json::Error`. It is the first cause that is an `Option`; `thiserror` 2.0.24 takes it, as the designer’s probe and its copy here show. Tokio is the one runtime of the workspace by decision, `pero-access` is not the contracts crate, and every crate that will call it runs on Tokio already.

For the callers that match on the error it is acceptable. They match on the variant, or read `code()`; nobody matches on the cause. A caller that builds the variant writes `source: None`, which needs no name of Tokio. The costs are three, and all are small. A `JoinError` cannot be built by hand, so a stub can only say “no cause”. The meaning “there was no runtime” is carried by the absence of a cause and by the doc text of the field. And a cause that cannot be cloned binds 141 (F18). The other shape, an enumeration of causes of this crate, would lose the text of a panic for the log of 300, which is the reason F7 asked for the cause. The conventions keep the tests from the one unstable part, the text with the number of a task. Rated: no finding.

### The withdrawn case 53

No statement lost its case. Case 53 checked no statement of section 6, only the paragraph “The levels” of section 2, which now says that the levels of today’s commands are a fact of the contracts. What the check does for the level `administrator` is held by the cases 36, 39, 40 and 42 (M5, Z2, Z4). Every statement of section 6 still has a case; N12 has only the unit case 56, as before.

### Case 19 at one second, and case 23

Case 19 still proves that the age of an answer counts from the start of its lookup. The lookup starts at `T0` and ends at `T0` + 1 s; at `T0` + 60 s the answer is 60 s old by its start and 59 s old by its end, so the count of lookups tells the two rules apart at that one moment. Run here: a mutant that counts from the end fails case 19 and no other case.

It can be written without real waiting and without depending on the speed of the machine. The clock is manual. `started()` returns only when the lookup has reached the gate, which is after the call has read the time; the test moves the clock before it sends to `release`; and the task is awaited, not timed. The two waits of the test support wait for an event, and their watchdog ends only a failing test. 30 runs of the test binary in a row passed.

Case 23 is unchanged in what it does. Its new wording says honestly that it reads the sleeps when no call is in flight; what follows from that is F17.

### The cases 64, 65 and 66

64 and 65 are exact enough to write and are what F2 asked for; the mutants are in the row of F2. Two more mutants show that 64 is not passed by a wrong treatment of a failure: a failure that is kept as “no such user” fails 10, 16, 64 and 65, and a panicked lookup that loses its cause fails 10 and 64. Case 66 is a command of kind C that the designer ran for the target `config_main`; it was not run here.

### The four conditions for `Everyone` (A17)

Complete for what `Everyone` adds. Condition 4 keeps every user but the daemon’s own and root from putting anything in the place of the socket file inside its folder, and condition 3 makes the change of the mode harmless wherever the path leads by then. With condition 2 every caller that the open socket lets in meets the guard, and condition 1 keeps the socket closed where nobody else has a level. What is left are notes and no holes that `Everyone` opens: F19 (the folders above, which concern `Owner` just as much), F20 (the user id 0), F21 (when to ask for the name).

Checkable by 300. Condition 1 is a function with a case (29). Condition 2 is the walk of `COMMANDS` with two callers that 013 asks of 300. Condition 3 is a fact of the code, a dependency on 018 and one line of `pero-api`, which needs an owner (F22). Condition 4 is the owner and the mode of a folder, which `std` gives.

Consistent with 150 as merged. A3: condition 1 is its proposed rule (“unless the configuration gives a level to an identity other than the user of the daemon”), with a group counted as such an identity. D12 and F2: the two modes are used as they are, and no third is asked for. F3: with `Owner` nothing changes. I4: the two user ids that `Owner` admits are the two owners of N1, and both tasks read the user of the daemon from `pero_platform::current_uid()`. Section 12: a daemon without access configuration binds with `Owner`, and “`Everyone` only when every command goes through the access guard” is condition 2. Code review 1, finding 3, is condition 3, with the same remedy, a function of `pero-platform`. The note for 232 agrees with the entry of 130 for the person on a socket outside the data root.

### The section in `docs/open-questions.md`

Every assumption that needs the person’s word is there and marked as an assumption for the person: A1 (as a departure from the letter of the concept), A2 (with what it means for steps and for the history), A3, A5 (with the two exceptions, and with “no such user”), A6 (with the four consequences and with 141), A8, A9, A10, A13 and A17. That is ten, the number the section names and the list of section 15. A4, A7, A11, A12, A14, A15 and A16 are recorded without the mark, rightly. Nothing in the section contradicts the specification. Its last sentence on A6 is the one that F18 completes.

### Kind A from the specification alone

Yes. All 53 cases of kind A go through public items of `pero-access`, the contracts, `pero-platform` and the harness. The other users are values of a replaced lookup, and the user ids 0, 501, 1001 and the others are plain numbers that are never looked up. No case depends on the user that runs the tests, on its groups, on the user id 0 of the machine, on a directory service or on real time. What a test needs is there: `Waker::noop` with the pinned Rust 1.101, `tokio` with `macros` and `rt` in the manifest of the acceptance tests, `pero-platform` and `pero-contracts` as its dependencies, and `pero_acceptance::wait_for`. The three cases of kind I read their expected values at run time.

### The lines of the manifest and of the lock file

In one line: `pero-access = { workspace = true }` goes under `[dev-dependencies]` of `tests/acceptance/Cargo.toml` between `jsonschema` and `pero-config`, and Cargo writes `"pero-access",` into the entry of `pero-acceptance` of `Cargo.lock` between `"jsonschema",` and `"pero-api",`; the entry of `pero-access` gets its four dependencies when the developer writes the manifest of the crate.

Both places were checked against the files of the branch, where `pero-api` stands under `[dependencies]` and `pero-workflow` further down under `[dev-dependencies]`. Main 3423232 changes neither file.

### Size

One pull request that a reviewer can read in one session. The throwaway implementation is one file of 546 lines with its unit test, and the written-out cases are 1 951 lines, most of them tables of values. Iteration 2 added two cases and about 15 lines of code. No split is needed.

## For the person

Nothing new comes from this review. The decisions that wait are those the section marks: A1, A2 with the steps, A3, A5, A6 with task 141, A8, A9, A10, A13 and A17 with task 018. On A6: if the person wants the bound, 141 can follow 140 without a change of a frozen case (F18, tried); it need not go into this task.

## What changed on main since the design

111 (3423232) is merged. It touches `crates/pero-state`, its acceptance tests and its task folder, and puts its section of `docs/open-questions.md` between those of 110 and 150. It changes neither `Cargo.lock` nor the manifest of the acceptance tests, and no statement of this design. `git merge-tree --write-tree HEAD main` gives a clean merge, so the acceptance test author’s merge before the freeze meets no conflict today.

## What was run

All of it under `target/dr2-140/` in this worktree, on macOS, offline, each command with a time limit. No signal was sent, no user or group was created, nothing ran as root, and the user database was asked only by the three cases of kind I: for the user of the session, for the user id 0 and for user ids near 4 000 000 000 that nobody has.

1. The designer’s probe of iteration 2, copied and unchanged: 56 cases of the kinds A and I and the unit case pass (`baseline.log`); 30 runs of the test binary in a row pass (`repeat.log`).
2. Eleven mutants of its implementation, written by `mutate.py` (`mutants.log`, and one `mutant-<name>.full.log` each). The cases that fail:

   | Mutant | Fails |
   | --- | --- |
   | A failed or panicked lookup falls back to the kept answer (M1 of review 1) | 64, 65 |
   | The same, for owners only | 65 |
   | The same, for the other callers only | 64 |
   | The age counts from the end of the lookup | 19 |
   | An answer that is used counts from that use | 13, 15, 17, 18, 19, 64, 65 |
   | An answer is used for 60 seconds, not for less than 60 | 13, 15, 17, 18, 19, 64, 65, and the unit case |
   | A panicked lookup loses its cause | 10, 64 |
   | A failure is kept as “no such user” | 10, 16, 64, 65 |
   | `names_other_than` ignores its argument | 29 |
   | `names_other_than` looks at the administrators only | 29 |
   | `names_other_than` takes a group of the user’s name for the user | 29 |

3. For F17: a limit of 5 seconds of the clock on the wait, with a sleep held meanwhile. All 56 cases and the unit case pass (`mutant-bound-5s.full.log`).
4. For F18: a sketch of 141, `lib.sketch-141.rs`. All 56 cases and the unit case pass (`sketch-141.full.log`), and 20 runs in a row (`sketch-141-repeat.log`).
5. `git merge-tree --write-tree --name-only HEAD main`: exit code 0 (`merge-tree.txt`). It wrote one tree object that nothing refers to into the object store, and changed no branch, no index and no file.

Not run: anything on Linux; the cases of kind C; the designer’s mutant with the lookup on the calling thread; a daemon, which does not call the crate before 300.

## Left behind

No `rm` was run and no script deleted anything. Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/dr2-140/`, which git ignores:

- `probe/`: a copy of the sources of the designer’s probe (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `src/lib.rs` as the baseline, `tests/access.rs`). Its build output, 440 MiB, was removed with `cargo clean` in that folder.
- `lib.baseline.rs`, `access.baseline.rs`: copies of the two sources. `lib.sketch-141.rs`: the sketch of point 4. `mutate.py`: the script that writes a mutant into `probe/src/lib.rs`.
- The outputs: `baseline.log`, `build-baseline.log`, `repeat.log`, `repeat-run.log`, `mutants.log`, twelve files `mutant-<name>.full.log`, `sketch-141.full.log`, `sketch-141-build.log`, `sketch-141-run.log`, `sketch-141-repeat.log`, `cargo-clean.log`, `merge-tree.txt`.
- `repeat-fail-1.log` to `repeat-fail-30.log`: thirty files of 43 bytes, written by mistake by a loop that ran once with an empty path of the test binary. Each holds the error line of `timeout`; none is the output of a failed test.
- Read-only copies made to read them: `spec.diff`, `test-cases.diff`, `open-questions.diff`, `diffstat.txt`, `spec.iter1.md` and `test-cases.iter1.md` (the two files at dee6cfa), `open-questions.main.md` (the file on main).

`cargo clean` at the root of the worktree removes all of it with the rest of `target/`. Outside `target/`, one thing: the tree object of point 5 of “What was run” lies in the object store of the repository without a reference, and git collects it in time. The folders of the designer (`target/design-probe-140/`, `target/design2-140/`) and of review 1 (`target/dr1-140/`, `target/dr1-140-board.md`) were read and not changed. No process is left.
