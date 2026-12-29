# 140-access: code review 1, unfinished

This file has no verdict. The review was paused at the request of the person, before it was finished. It records what is done, what was found so far and what is still open, so that the same session, or another one, can go on. `code-review-1.md` does not exist yet, and the main session must not move the task by this file.

Nothing below is final. A finding marked “candidate” is not yet confirmed by the run that would confirm it.

## State at the pause

- Branch `task/140-access`, head b5d07c5 (“Implement pero-access: authentication, the mapping and the one check”), which is the commit under review. Main is 3423232 and the branch holds it.
- The tree was clean when this file was written: `git status --porcelain` printed nothing, and `git diff --stat HEAD -- crates tests` printed nothing. No mutant and no probe is applied.
- No process is left. `pgrep -fl "deps/access-|deps/pero_access-"` found nothing, and neither did `pgrep -fl "access-[0-9a-f]{16}|pero_access-[0-9a-f]{16}"`. The second pattern is the one that fits this toolchain: Cargo puts the test binaries under `target/debug/build/<package>/<hash>/out/`, not under `deps/`, so the first pattern can never match here. The two unit test runs that reached their limit (see “The mutation pass”) were ended by their own alarm, and nothing of them remained.
- No signal was sent, no `rm` was run, nothing was pushed, no file outside `target/cr1-140/` and this file was written.

## What is finished, by the points of the main session

| Point | State | Result so far |
| --- | --- | --- |
| 1. The check, `Authorizer::check` and `admit` | Read in full; mutants run; one probe written and not run | No finding in the code of `check`. See “The check” below. One candidate P2 on the tests of `admit` |
| 2. `LocalUsers`: the kept answers | Read in full; mutants run; four probes written and not run | No finding in the code so far. Two candidate P3 |
| 3. The lookup on the blocking thread | Read in full; mutants run, the one for F17 among them | No finding in the code. The F17 unit test does fail for a limit on the wait |
| 4. Errors and what they show | Read in full; the text searches run | No finding |
| 5. `AccessMap` | Read in full; mutants run | No finding. What the code does for F20 is stated below, by reading |
| 6. The contracts | Read | No finding |
| 7. Tests | First round of the mutation pass done (118 mutants); second round of 8 not run. Kind C: 57 to 61 run, 62, 63 and 66 not run | One candidate P2, candidates P3 |
| 8. Linux | `pero_platform::user_by_uid` and the three cases read | View so far: low risk. Not written out in full yet |
| 9. The frozen acceptance tests | Done | Both checks hold |
| 10. The runs | `scripts/check.sh` once. The repeated runs and the linter for Linux are not run | Green; details below |

### 9. The frozen acceptance tests (finished)

- `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/`: no output, exit code 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: `M tests/acceptance/Cargo.toml` and thirteen added files under `tests/acceptance/tests/access/`. Nothing else.
- The developer’s commit changes `crates/pero-access/**`, six lines of `Cargo.lock` and `tasks/140-access/notes.md`, and nothing else (`git diff --stat 8af5a85 HEAD`). `docs/open-questions.md` is unchanged by it.

### 10. The runs (partly finished)

- `scripts/check.sh`, under an alarm of 3000 s: exit code 0, “all checks passed”, 45 result lines, 1 551 tests passed, none failed, none ignored (`target/cr1-140/check.log`). Among them `access` with 56 and the unit tests of `pero-access` with 6. The linter and the build of this run were answered from the cache of the developer’s build (“Finished … in 0.22s”), so this run does not show that the linter compiled `pero-access`. To be shown by the runs that are still open: every mutant changed the modification time of the sources, so the next linter run compiles the crate again.
- The baseline of the mutation script, built and run on the unchanged tree: 6 of 6 unit tests and 56 of 56 acceptance tests, twice.
- Not run yet: `cargo test -p pero-access` and `cargo test -p pero-acceptance --test access` through Cargo and several times in a row; `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`; `cargo check -p pero-access --lib`, to see that the crate builds with the Tokio feature `rt` alone.

### Kind C cases

| Case | State | Result |
| --- | --- | --- |
| 57 | Run | Exit code 0, as above |
| 58 | Run | `pero-contracts`, `pero-platform`, `thiserror`, `tokio` (`target/cr1-140/case-58.log`) |
| 59 | Run | `crates/pero-access/Cargo.toml` and `tests/acceptance/Cargo.toml` (`case-59.log`) |
| 60 | Run | `git diff --stat main...HEAD` names only paths of section 13 of the specification. `Cargo.lock`: the line `"pero-access",` between `"jsonschema",` and `"pero-api",`, and the list of four dependencies of `pero-access`; no `[[package]]` line, no other line |
| 61 | Run | No line. Also none for `target_os` and `unsafe_code`, the words of the frozen case 81 of 010 |
| 62, 66 | Not run | |
| 63 | Not run | |

## The findings so far

None of level P0 or P1. One candidate of level P2. The levels can still change.

### P2, candidate

**W1. The refusals of `admit` are held by the tests only for a caller that has the needed level nowhere.**
`crates/pero-access/src/command.rs`, lines 86 to 100; specification D2, D3, D4 and D5 (“`admit` does nothing else”); test cases 46 to 50, 52 and 54; the rule of the main session for this review: a mutant that widens access and passes every test is at least a P2 for the tests.
The code itself is right: `admit` calls the check once and passes its refusal on. But this mutant passes all 6 unit tests and all 56 acceptance tests: when the check answers `NotVisible` for the space of the request, `admit` asks the check again without a space and, when that scope is not empty, returns `Ok(Admitted)` with it (`C19_not_visible_admitted_with_the_other_spaces`). With it `alice`, a member of `team`, would be admitted for `run_start` in `system`, in the personal space of another developer, or in a space that does not exist; whoever calls `admit` acts in the space of the request after an `Ok`. No test sees it, because every refusal of `admit` is tried with `bob`, who has the level `member` in no space, or with a caller without any level, and because the number of calls of the check is counted only where the check answers `Ok` (case 47).
A second mutant of the same place also passes everything, without widening anything: an owner is admitted without the check, so also to a space that the map does not hold (`C20_owner_skips_the_check`).
Still to do before this is a finding and not a candidate: show the first mutant directly, with one throwaway test in which `alice` asks for `system`; and run the second round (`C21` to `C25`), which tries the same for `Forbidden` and for the scope. What would close it, as the acceptance tests are frozen: unit tests in `command.rs`, with a caller that has the needed level in another space and is refused in the one it names, with an owner and a space outside the map, and with a recording authorizer that answers `NotVisible` and `Forbidden` and is called exactly once.

### P3, candidates (backlog; none would block)

**W2. Three unit tests hang, and do not fail, for two faults.**
`crates/pero-access/src/local.rs`, lines 217 to 233 (`Everybody::user_by_uid`) and the tests at lines 283, 318 and 361; `CLAUDE.md`, “Tests and time” (“with a watchdog that only ends a failing test”); specification, section 9.
A held lookup waits with `release.recv()`, which has no watchdog, and the sending end is a local of the test body. With the lookup on the thread that called `authenticate` (`L24`), the first `poll` of the test never returns; with two lookups for one call (`L36`), the test awaits a call that waits for a message only the test could send. Both runs of the unit test binary were ended by the alarm of 150 s and by nothing else. The frozen acceptance tests fail for both faults (10 and 12 cases, in 120 s and 61 s), and in `cargo test --workspace` the target `access` runs before the unit tests of `pero-access`, so `scripts/check.sh` stops there first. Whoever runs `cargo test -p pero-access` alone gets a hang.

**W3. An older lookup that returns late takes the place of a newer kept answer.** By reading; the probe is written and not run.
`crates/pero-access/src/local.rs`, lines 101 to 106 (`keep`); specification N10 (“which of their answers stays kept is not fixed”), section 7 (“A user is removed from a group”).
`keep` inserts without looking at the start time of the answer that is already kept. So when two lookups for one user id overlap and the older one returns last, its answer, read before the user left a group, is used again after callers were already answered without the group. It is used only until 60 seconds after its own start, so the bound of section 7 holds and nothing here contradicts the specification; the group does not come back “for another 60 seconds”. One comparison of the two start times in `keep` would keep the level from coming back at all. A mutant that goes the other way (a kept answer that is still usable is not replaced, `L41`) passes every test, as N10 allows.

**W4. The watchdog of the unit tests is real time outside the three places that `CLAUDE.md` names.**
`crates/pero-access/src/local.rs`, line 177 and the three `recv_timeout(WATCHDOG)`; `CLAUDE.md`, “Clock” (“The only places that allow them … are the clocks in `pero-platform`, the watchdog of the acceptance test harness and the lightness budget tests”) and “Tests and time”.
`recv_timeout` is not in the list of `clippy.toml`, a passing test never waits for it, and no result depends on it; the developer recorded the choice in the notes. It is still a fourth place that waits on real time. Rated as a note, not as a broken rule; for the main session to decide whether `CLAUDE.md` wants a sentence.

**W5. That every user id below the daemon’s is an owner would be seen by one test only, a test of the real system.**
`crates/pero-access/src/local.rs`, line 133; specification N1; test cases 7 and 25.
The mutant `uid <= self.daemon_uid` (`L17`) passes the unit tests and 55 of the 56 acceptance tests; only case 25 fails, because the daemon there has a user id near 4 000 000 000. As the user id 0 that case would not see it. No case of kind A has a caller that is no owner and whose user id is below the daemon’s.

**W6. The failed lookup of an owner leaves no trace.** By reading.
`crates/pero-access/src/local.rs`, lines 151 to 153; specification N8, G3, D22.
For an owner the error of the lookup is dropped, as N8 asks, and the crate writes no log (G3). So when the user database fails for the daemon’s user, the history records `uid:<n>` and nothing says why. This is the design, and a note for 300 or 141, not a defect of the code.

## The check (point 1), what was looked at

- `AccessMap::check` reads the space with `self.spaces.get(space)`, an exact lookup. There is no `starts_with`, no `range` and no other comparison of space names in the crate.
- An identity is an administrator through the owner mark or through a subject of the administrators that matches. The owner mark is a private field that only `Identity::owner` sets, and `LocalUsers` sets it from the user id alone (`uid == self.daemon_uid || uid == ROOT_UID`). No name is compared anywhere to make an owner: `Identity::new("uid:501", …)` has no level (case 37).
- `Subject::matches` compares a user subject with the name and a group subject with the set of groups, byte for byte, each kind apart.
- The levels are compared with the order of `AccessLevel` (`Reader < Member < Administrator`, derived in the contracts): `level < needed` refuses, `*level >= needed` keeps a space in the scope without a space.
- A space that the map does not hold and one in which the caller has no level end in the same arm and give the same value, for an administrator too.
- `admit` authenticates first, so a caller without a user or with a failed lookup learns nothing of a space.
- 49 mutants of `map.rs` were all caught. Three of them, the three that inherit a level through the beginning of a space name, are caught by the developer’s unit test alone, as the notes of step 2a foresaw.
- Not run yet: the probe that writes M4 to M6 and Z1 to Z4 a second time, with set lookups, and compares it with `check` for about 1.7 million combinations of an identity, a space and a level (`target/cr1-140/probe-map.rs`).

## `LocalUsers` (points 2 and 3), what was looked at

- One reading of the clock before the lookup is both the `now` of N9 and the `t` of the answer; `keep` reads the clock once more, drops what is not usable and then inserts, so the new answer is not measured (N12).
- The key of the kept answers is the user id, which the kernel reported. Nothing else of a caller reaches it.
- No borrow of the `RefCell` is held across the wait: `kept_answer` and `keep` are plain functions that borrow and return. A mutant that holds the borrow across the wait fails the cases 20 and 21.
- A failure is returned as it is and nothing is kept for it; there is no path from a failed lookup to a kept answer. The three fallback mutants fail the cases 64 and 65, each as design review 2 found.
- The lookup goes through `Handle::try_current()` and `Handle::spawn_blocking`; only the `Arc` of the lookup and the user id cross to the thread; the join error becomes `LookupStopped` with the error as its source. There is no sleep and no limit.
- F17: with a limit of 5 seconds of the clock on the wait (`L27`), three unit tests fail, the F17 test among them, and all 56 acceptance tests pass. With a sleep that is only held while a call waits (`L28`), two unit tests fail and all 56 acceptance tests pass. So the unit test does what design review 2 asked of it.
- The workspace sets no `panic = "abort"`, so a lookup that panics ends only its own closure; Tokio hands the panic over as the join error.
- Not run yet, all in `target/cr1-140/probe-local.rs`: two overlapping lookups for one user id with the older one returning last (W3); a call that is dropped while its lookup is held; a call on a runtime that has shut down, for the `source` that is no panic, which no test case covers; and the number of kept answers after many user ids without a user.

## `AccessMap` (point 5), what was looked at

- `new` reports an empty administrator first, then walks the spaces in the order of their names and the grants in the order of `Subject`, and reports the first fault. M1 leaves the order open.
- `names_other_than(user)` is true for any group and for any user subject of another name. So for a map that names only `root` it is true when asked with the name of the daemon’s user: the user id 0 counts as somebody else, as F20 of design review 2 says. By reading; the probe for it is written and not run.
- The fields are private. `Default` gives the empty map, which the specification asks for. There is no `From`, no deserialization and no other way to a map that `new` has not checked; `administrators()` and `spaces()` give shared references.

## Errors (point 4) and the contracts (point 6), what was looked at

- The four error enums end in `Error`, none is `#[non_exhaustive]`, the causes are `#[source]`, and the texts are those of section 5.7, in lower case and without a full stop.
- `ApiError::from` takes `code()` and `to_string()`. The text of an `AccessError` holds the user id of the caller, the space of the request, the name of the command and two levels, and nothing of a user name, a group or the map. A mutant that puts the chain of causes into the answer fails the cases 50, 51 and 64.
- Outside the unit tests there is no `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, no printing and no reading of the time but through the clock that `LocalUsers` is given.
- `Caller`, `AccessLevel`, `SpaceName`, `Command`, `ApiError`, `ErrorCode` and `Actor` come from `pero-contracts` and are not defined again. `Authenticator` is an `async fn` trait used through generics, `Authorizer` a plain one; nothing asks for `Send`. `let Caller::Local { uid } = *caller;` has no wildcard, so a second kind of caller stops the build here and changes no caller of `admit`.
- The messages agree with 013 (B1 to B3, B5) and with the table of 020: `no user has the user id <uid>` and `no space <space> is visible to the caller`.

## Linux (point 8), the view so far

Low risk for the cases 24 to 26; to be written out in full.

- `absent` needs `getpwuid_r` to answer “not found” for a user id near 4 000 000 000. The platform module reads a return of 0 without an entry, `ENOENT` and `ESRCH` as “not found”. The merged case 57 of 014 already asks `user_by_uid(2147483000)` for `None` on the same GitHub machine, and main is green there. The user ids of this task differ from that one in being above 2^31; nothing in the sources read here treats such an id differently.
- `runner` and `root` have entries, so case 26 gets `Ok` for both, and the cases 24 and 25 compare two lookups a moment apart.
- The pull request check has a limit of 30 minutes (`.github/workflows/check.yml`), so a hang there is bounded.
- What stays open by nature: no run on Linux before the check of the pull request.

## The mutation pass

Run by `target/cr1-140/mutate.py`: for each mutant it writes the changed file, builds the unit tests of `pero-access` and the acceptance target `access`, runs each built test binary directly under an alarm (150 s and 400 s), and puts the file back with `git checkout --`. It checks before each mutant that the tree is clean. The table is `target/cr1-140/mutants.tsv`, with one row for each mutant, and every build and run has its log in `target/cr1-140/mutants/`.

**First round, finished: 118 mutants.** 42 of `local.rs`, 49 of `map.rs`, 4 of `authorization.rs`, 20 of `command.rs`, and 3 of `identity.rs` on the owner mark.

| Outcome | Number | Which |
| --- | --- | --- |
| Caught by the unit tests and by the acceptance tests | 27 | |
| Caught by the unit tests only | 7 | `L07`, `L08` (N12, case 56); `L27`, `L28` (F17); `M28`, `M29`, `M30` (a level through the beginning of a space name) |
| Caught by the acceptance tests only | 81 | Two of them with the unit tests ended by the time limit, next row |
| Unit tests ended only by the time limit | 2 | `L24` the lookup on the calling thread, `L36` two lookups for one call; the acceptance tests fail for both (W2) |
| Not caught | 3 | `C19` widens access (W1); `C20` an owner without the check, no widening (W1); `L41` a kept answer that is not replaced, which N10 allows (W3) |

Five acceptance runs took 60 s or more, because a case ended through the watchdog of the test support and not at once: `L06`, `L29` and `L37` (60 s), `L36` (61 s), `L24` (120 s). None hung.

**Second round, not run: 8 mutants.** `C21` to `C25` (what `admit` does around `Forbidden`, with an owner, with the scope, and without a space) and `L42` to `L44` (the kept answers). Their text is in `target/cr1-140/round2-plan.py`, with the command that runs them.

## What is still open

1. Confirm W1 directly, and run the second round of mutants.
2. Run the probes of `target/cr1-140/probe-local.rs` and `probe-map.rs`: each is appended to its source file for one run of `cargo test -p pero-access probe -- --nocapture` under an alarm, and the file is put back with `git checkout --`.
3. The kind C cases 62, 66 and 63.
4. The runs of point 10 that are left, and whether the linter for Linux compiled `pero-access`.
5. One more `scripts/check.sh` at the end, on the tree as it is put back.
6. Write the Linux view in full.
7. Rate the candidates, write `code-review-1.md` with its verdict line, and commit it.

## Scratch, left in place

All under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/`, which git ignores. Nothing was deleted.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/check.log`: the run of `scripts/check.sh`.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/case-58.log`, `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/case-59.log`.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutate.py`: the script of the mutation pass. It overwrites tracked files of `crates/pero-access/src/` and puts them back; it deletes nothing and sends no signal.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutants.tsv`: the table of the first round, 119 rows with the baseline. `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutants-trial.tsv`: three rows of a trial of the script. `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutate.out`: what the script printed.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutants/`: 476 logs, four for the baseline and for each mutant (the two builds and the two runs).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/round2-plan.py`: the second round, not run.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/probe-local.rs`, `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/probe-map.rs`: the probes, not run.

`target/debug/` holds the build output of these runs. The last build there is of the last mutant (`I03`, in `identity.rs`), and its source file was put back afterwards: the test binaries that lie there now are those of a mutant and must not be run directly. Any `cargo` command builds `pero-access` again first, because the source is newer than the build. `cargo clean` at the root of the worktree removes all of it, the scratch included; until the review is finished it should stay.
