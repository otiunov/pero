Verdict: changes requested

# 140-access: code review 1

Reviewed: the commit b5d07c5 (“Implement pero-access: authentication, the mapping and the one check”) on top of the freeze commit 8af5a85e9bec2097890a5268380aac86bffb815c, as `git diff main...HEAD` and `git diff 8af5a85 HEAD`. Main is 3423232 and the branch holds it.

No finding of level P0 or P1: the code of the crate does what the specification says, in every point that was read, probed and mutated. Two findings of level P2, both on the unit tests and both closed by unit tests of the developer in `crates/pero-access/`, without a change of the product code and without a change of the frozen acceptance tests. Five findings of level P3 for the backlog.

## Findings

### P2

**F1. No test holds the refusals of `admit` for a caller that has the needed level in another space.**
`crates/pero-access/src/command.rs`, lines 86 to 100, which have no unit test; specification D2, D3, D4 and D5, and the rules B2 and B3 of 013 that they pass on; test cases 46 to 50, 52 and 54.
The code is right: `admit` calls the check once and passes its refusal on, and a probe on the unchanged code got the refusals of the first three rows of the table below: `alice` is refused in `system`, `empty` and `nowhere` as not found and in `prod` as forbidden, and an owner in `nowhere` as not found. But two changes of `admit` that widen access pass all 6 unit tests and all 56 acceptance tests. With the first, a `NotVisible` of the check is answered by asking the check again without a space and admitting the caller with that scope when it is not empty (`C19`); with the second the same is done for `Forbidden` (`C21`). Shown directly with `C19` applied: `alice` is admitted for `run_start` in `system`, in `empty` and in a space `nowhere` that the map does not hold, with the scope `{alice-dev: member, team: member}`, and every test still passes. No test sees it, because every refusal of `admit` is tried with `bob`, who has the level `member` in no space, or with a caller without any level, and because the number of calls of the check is counted only where the check answers `Ok` (case 47). Two more changes of the same lines pass every test without widening a level: an owner is admitted without the check, so also to a space that the map does not hold (`C20`, `C22`).

The cases that have to exist, with the map SAMPLE of the test cases and the request `run_start`:

| Authenticator | Request | Expected |
| --- | --- | --- |
| answers `alice` (`Identity::new("alice", ["eng"])`: member of `team` and `alice-dev`, reader of `prod`) | space `system`, `empty`, `nowhere` | `Err(AccessError::NotVisible { space })` with the space of the request |
| answers `alice` | space `prod` | `Err(AccessError::Forbidden { command: "run_start", space: prod, level: reader, needed: member })` |
| answers an owner (`Identity::owner("uid:501", [])`) | space `nowhere` | `Err(AccessError::NotVisible { space: nowhere })` |
| answers `alice`; an authorizer that records its calls and answers `Err(NotVisible)`, then one that answers `Err(Forbidden)` | space `team` | that refusal, and the check was called exactly once, with the identity, the space of the request and the level of the command |

Where they belong: the gap is in the frozen case 48, which sends every request as `bob`. A change there goes through specification review. What closes the finding within this task is unit tests of the developer in `command.rs`, as the loop already did for the level that is inherited through the beginning of a space name. Whether case 48 of `test-cases.md` also gets `alice` is a question for a later design step, and it is not needed to close this finding.

**F2. Three unit tests hang, and do not fail, when the code they test is wrong.**
`crates/pero-access/src/local.rs`, line 225 (`let _ = release.recv();` in `Everybody::user_by_uid`, lines 218 to 232), and the tests at lines 283, 318 and 361; `CLAUDE.md`, “Tests and time” (“with a watchdog that only ends a failing test”); specification, section 9 (“an implementation that runs the lookup on the calling thread fails these tests and does not hang them”), the rule that closed F9 of design review 1 for the frozen tests.
The unit tests bound one of their two waits, the wait of a test for the start of a lookup, and leave the other, the wait of a held lookup for its release, without a bound. The reason the notes give for that, that a failing test lets its lookup through when it unwinds, does not hold for a test that never reaches its failure. Three faults were tried, and with each the unit test binary was ended only by the alarm of the review, after 150, 150 and 300 seconds:

| Fault | What the unit tests do | The acceptance tests |
| --- | --- | --- |
| The lookup runs on the thread that called `authenticate` (`L24`) | 3 pass, then the first poll of a test never returns | 10 cases fail, in 120 s, through their watchdog |
| Two lookups for one call (`L36`) | 2 pass, 1 fails, then a test awaits a call that waits for a second release | 12 cases fail, in 61 s |
| After 5 seconds of the clock the call starts a second lookup and waits for it without a limit (`L45`) | 3 pass, the F17 test fails, then two tests hang | All 56 pass |

The third row is the one that counts most: only the unit tests can see a fault of this kind, which is why F17 of design review 2 asked for a unit test, and for it `cargo test -p pero-access` and so `scripts/check.sh` do not end by themselves. On GitHub the job would run into its limit of 30 minutes, with the line `FAILED` of the F17 test and without the text of its failure, which the test runner prints only at its end. Closed when `cargo test -p pero-access` ends red by itself for each of the three faults, within the time of the watchdog: for example by giving the held lookup the same watchdog as the other wait.

### P3, for the backlog

**F3. An older lookup that returns late takes the place of a newer kept answer.**
`crates/pero-access/src/local.rs`, lines 101 to 106 (`keep`); specification N10 (“which of their answers stays kept is not fixed”) and section 7 (“A user is removed from a group”).
`keep` inserts without looking at the start time of the answer that is already kept. Tried with a probe: a lookup A is held from T0; at T0+10 s a call B makes its own lookup and is answered without the group, and so is a call at T0+11 s from the kept answer; then A returns with the group, and the calls from then until T0+59 s get the group again; at T0+60 s a new lookup is made. The answer of A is used only until 60 seconds after its own start, so the bound of section 7 holds and nothing contradicts the specification. One comparison of the two start times in `keep` would keep a level from coming back at all. The fault in the other direction, a kept answer that is still usable and is not replaced (`L41`), passes every test, as N10 allows.

**F4. The watchdog of the unit tests waits on real time in a place that `CLAUDE.md` does not name.**
`crates/pero-access/src/local.rs`, line 177 and the `recv_timeout(WATCHDOG)` at lines 293, 328 and 371; `CLAUDE.md`, “Clock” (“The only places that allow them … are the clocks in `pero-platform`, the watchdog of the acceptance test harness and the lightness budget tests”).
`recv_timeout` is not in the list of `clippy.toml`, a passing test never waits for it, no result depends on it, and “Tests and time” allows a watchdog that only ends a failing test; the developer recorded the choice. So this is a note and no broken rule, and F2 asks for one more wait of the same kind. For the main session: whether `CLAUDE.md` names the watchdog of a unit test that waits for a real thread as a fourth place.

**F5. That every user id below the daemon’s is an owner would be seen by one test only, a test of the real system.**
`crates/pero-access/src/local.rs`, line 133; specification N1; test cases 7 and 25.
The change `uid <= self.daemon_uid` (`L17`) passes the unit tests and 55 of the 56 acceptance tests. Only case 25 fails, because its daemon has a user id near 4 000 000 000; run as the user id 0, that case would not see it either. No case of kind A has a caller that is no owner and whose user id is below the daemon’s.

**F6. The failed lookup of an owner leaves no trace.**
`crates/pero-access/src/local.rs`, lines 151 to 153; specification N8, G3 and D22.
For an owner the error of the lookup is dropped, as N8 asks, and the crate writes no log, as G3 asks. So when the user database fails for the daemon’s user, the history holds `uid:<n>` and nothing says why. This is the design and no defect of the code: a note for 300 or for the proposed 141.

**F7. That `keep` reads the clock once more has no test.**
`crates/pero-access/src/local.rs`, line 102; specification N12; test case 56.
With the old answers measured at the start of the lookup and not at its end (`L42`) every test passes. An answer that became too old while the lookup ran then stays kept until the next lookup returns; it is never used, because every use measures it, and the number of kept answers stays bounded.

## What was checked, by the points of the main session

**1. The check and `admit`.** No finding in the code.
- `AccessMap::check` reads the space with `self.spaces.get(space)`, an exact lookup. No `starts_with`, no `range` and no other comparison of space names exists in the crate.
- What makes an owner is a private field of `Identity` that only `Identity::owner` sets, and `LocalUsers` sets it from the user id alone (`uid == self.daemon_uid || uid == ROOT_UID`, line 133). No name is compared: an identity that is no owner and is named `uid:501` or `uid:0`, or is in a group of that name, has what the map gives to that name and nothing else (case 37, and the probe below).
- `Subject::matches` compares a user subject with the name and a group subject with the set of groups, byte for byte, each kind apart: `Subject::user("eng")` does not match a member of the group `eng`, and the reverse. `AccessMap::new` refuses an empty name, so an identity with an empty name matches nothing.
- The levels are compared in the order of `AccessLevel` of the contracts: `level < needed` refuses, and `*level >= needed` keeps a space in the scope of a request without a space. The highest of several grants counts (`.max()`), within the one space.
- A space that the map does not hold and one in which the caller has no level end in the same arm with the same value and the same text, for an administrator and an owner too. `admit` authenticates first, so a caller without a user learns nothing of a space.
- A probe wrote M4 to M6 and Z1 to Z4 a second time, with plain sets, and compared it with `check` for 1 769 472 combinations of an identity (owners, administrators by user and by group, members, readers, users without a grant, users in several groups, names that are group names, names of other case), a space (granted, not granted, absent, none; with names that begin with one another) and a level: no difference. The probe is not empty: it fails for the mutants `M02`, `M28` and `M31`.
- The 49 mutants of `map.rs` and the 4 of `authorization.rs` are all caught.

**2. `LocalUsers`, the kept answers.** No finding in the code; F3 and F7 are notes.
- One reading of the clock before the lookup is the `now` of N9 and the `t` of the answer, so the 60 seconds count from the start of the lookup. An age below zero is not usable.
- The key is the user id that the kernel reported; nothing else of a caller reaches it.
- No borrow of the `RefCell` is held across the wait: `kept_answer` and `keep` borrow and return. A mutant that holds the borrow across the wait fails the cases 20 and 21.
- A failure, a panic and a stopped lookup are returned and nothing is kept for them; “no such user” is kept, as N9 says. No path leads from a failed lookup to an older answer: the three fallback mutants fail the cases 64 and 65.
- Bound of the kept answers, by a probe: 3 000 user ids without a user are 3 000 kept answers, an hour later still 3 000, and 1 after the next answer (N12).
- Two calls for one user id at the same time each make their own lookup, and the answer that returns last stays kept (F3).
- A call that is dropped while its lookup is held keeps nothing, and the next call makes a new lookup. A call outside a runtime makes no lookup: `LookupStopped` without a source for another caller, the identity `uid:<n>` for an owner.

**3. The lookup on the blocking thread.** No finding in the code.
- `Handle::try_current()` and `Handle::spawn_blocking`; only the `Arc` of the lookup and the user id cross to the thread; the join error becomes `LookupStopped` with the error as its source. Tried on a runtime that has shut down, which no test case covers: `LookupStopped` with a source that is cancelled and no panic for the user id 1001, and the owner identities for 501 and 0.
- The workspace sets no `panic = "abort"`, so a lookup that panics ends its own closure only.
- No sleep and no limit. F17: with a limit of 5 seconds of the clock on the wait (`L27`) three unit tests fail, the F17 test among them, and all 56 acceptance tests pass; with a sleep that is held only while a call waits (`L28`) two unit tests fail and all 56 acceptance tests pass. The unit test does what design review 2 asked of it. A third form of the fault is F2.

**4. Errors and what they show.** No finding.
- The four error enums end in `Error`, none is `#[non_exhaustive]`, the causes are `#[source]`, and the texts are those of section 5.7, in lower case and without a full stop.
- `ApiError::from` takes `code()` and `to_string()`. The text of a refusal holds the user id of the caller, the space of the request, the name of the command and two levels, and nothing of a user name, a group or the map. The texts agree with 013 (B1 to B3) and with the table of 020. A mutant that puts the chain of causes into the answer fails the cases 50, 51 and 64.
- Outside the unit tests: no `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, no printing, no `unsafe`, no `cfg(target_os)`, none of those words in a comment (case 61 prints no line), and no time but from the clock that `LocalUsers` is given.

**5. `AccessMap`.** No finding.
- `new` reports an empty administrator first, then walks the spaces in the order of their names and the grants in the order of `Subject`, and reports the first fault; M1 leaves the order open.
- `names_other_than(user)` is true for any group and for a user subject of any other name. Tried: for a map that names only `root` it is true when asked with the name of the daemon’s user, so the user id 0 counts as somebody else, as F20 of design review 2 says; that stays in the backlog of that review.
- The fields are private, `Default` gives the empty map that the specification asks for, and there is no `From`, no deserialization and no other way to a map that `new` has not checked.

**6. The contracts.** No finding. `Caller`, `AccessLevel`, `SpaceName`, `Command`, `ApiError`, `ErrorCode` and `Actor` come from `pero-contracts` and are not defined again. `Authenticator` is an `async fn` trait used through generics, `Authorizer` a plain one, and nothing asks for `Send`. `let Caller::Local { uid } = *caller;` has no wildcard, so a second kind of caller stops the build in `LocalUsers` and changes no caller of `admit`, which is generic over the authenticator.

**7. Tests.** F1 and F2. The one case of kind U, case 56, has two unit tests, and each of the two mutants of N12 fails one of them (`L07`, `L08`). The cases of kind C:

| Case | Result |
| --- | --- |
| 57 | `scripts/check.sh`, exit code 0 |
| 58 | `pero-contracts`, `pero-platform`, `thiserror`, `tokio` |
| 59 | `crates/pero-access/Cargo.toml` and `tests/acceptance/Cargo.toml` |
| 60 | `git diff --stat main...HEAD` names only paths of section 13. `Cargo.lock`: the line `"pero-access",` between `"jsonschema",` and `"pero-api",`, and the four dependencies of `pero-access`; no new package |
| 61 | No line |
| 62 | `cargo clippy -p pero-access --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0 |
| 63 | The built target `access` twenty times in a row: 20 of 20 with 56 passed, the longest run 0.02 s. The cases 19 to 22 alone, fifty times: 50 of 50. The machine was under load |
| 66 | `cargo clippy -p pero-acceptance --test access --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0 |

**8. Linux.** Low risk; see “Linux, the cases 24 to 26”.

**9. The frozen acceptance tests.** Unchanged. `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/` prints nothing and ends with 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists `M tests/acceptance/Cargo.toml` and the thirteen added files of `tests/acceptance/tests/access/`. The commit of the developer changes `crates/pero-access/**`, six lines of `Cargo.lock` and `tasks/140-access/notes.md`.

**10. The runs.** All green; see “The runs”.

## The mutation pass

127 mutants: 46 of `local.rs`, 49 of `map.rs`, 4 of `authorization.rs`, 25 of `command.rs` and 3 of `identity.rs` on the owner mark. For each one the script wrote the changed file, built the unit tests of `pero-access` and the acceptance target `access`, ran each built test binary directly under an alarm, and put the file back with `git checkout --`. The baseline on the unchanged tree: 6 of 6 and 56 of 56.

| Outcome | Number | Which |
| --- | --- | --- |
| Caught by the unit tests and by the acceptance tests | 28 | |
| Caught by the unit tests only | 7 | `L07`, `L08` (N12, case 56); `L27`, `L28` (F17); `M28`, `M29`, `M30` (a level through the beginning of a space name) |
| Caught by the acceptance tests only | 85 | In two of them the unit tests did not end by themselves, next row |
| The unit test binary ended only by the time limit | 3 | `L24` and `L36`, which the acceptance tests catch; `L45`, where one unit test fails first and no acceptance test fails (F2) |
| Not caught | 6 | Below |

No acceptance run was ended by the time limit. Six of them took 60 seconds or more, because a case ended through the watchdog of the test support: `L06`, `L29`, `L37`, `L44` (60 s), `L36` (61 s), `L24` (120 s).

Not caught, by what they would let through:

| Mutant | What it lets through | Finding |
| --- | --- | --- |
| `C19` | A caller with the needed level in any space is admitted to a space that is hidden from it or that does not exist | F1 |
| `C21` | A caller whose level in the space of the request is too low is admitted when it has the needed level in another space | F1 |
| `C20`, `C22` | An owner is admitted to a space that the map does not hold. No level is gained: an owner is an administrator everywhere | F1 |
| `L41` | A kept answer that is still usable is not replaced by a newer one. N10 allows it | F3 |
| `L42` | An answer that became too old during a lookup stays kept until the next lookup returns. It is never used | F7 |

Two more are caught by one case only: `L17` by case 25 (F5), and `M31`, a level taken from the neighbour of a space that the map does not hold, by case 36.

## The runs

- `scripts/check.sh`, three times: on the tree as it came, after the second round of mutants, and once more after the last mutant, as the last run of the review. Each time exit code 0, “all checks passed”, 45 result lines, 1 551 tests passed, none failed, none ignored. The first run was answered from the cache of the developer’s build; the two later ones print `Checking pero-access` and `Checking pero-acceptance` in the linter step and `Compiling pero-access` in the build.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0. It compiled the change and was not answered from the cache: the log has `Checking pero-access` and `Checking pero-acceptance`; the other crates came from the cache.
- `cargo check -p pero-access --lib --locked --offline`: exit code 0. The crate builds with the Tokio features that this package alone turns on: `rt` of its own manifest, and `time` through `pero-platform`.
- `cargo test -p pero-access --locked`: 6 passed.
- `cargo test -p pero-acceptance --test access --locked`, five times through Cargo: 56 passed each time. The repeated runs of case 63 are in the table above.

## Linux, the cases 24 to 26

Nothing of this task has run on Linux, and the check of the pull request is the first run there. Read for it: `pero_platform::user_by_uid` with its system calls, the three cases, and the merged tests of 014. My view: the three cases are likely to hold on the GitHub machine, and the risk is low.

- **A user id that nobody has.** `absent` takes the first of the sixteen user ids `4 000 000 000 − 7919·n` for which the platform module answers `Ok(None)`. The platform module reads three answers of `getpwuid_r` as “not found”: a return of 0 without an entry, `ENOENT` and `ESRCH`. The merged case 57 of 014 already asks `user_by_uid(2147483000)` for `None` on the same machine in every check of main, and main is green. The user ids of this task differ in being above 2^31. By what I know of the two sources of the runner image, and not tried here, nothing treats them differently: the files source compares numbers, and the systemd source makes up users only for 0, 65534, the range of dynamic users and the ranges of registered containers, none of which is near; only 65535 and 4 294 967 295 are no valid user ids.
- **The users that exist.** `runner` and `root` have entries in the image, so case 26 gets `Ok` for both, and the cases 24 and 25 compare two lookups a moment apart, which differ only when the user database changes between them. The groups are compared as the platform module returns them on both sides.
- **Other users of the check.** As the user id 0 the cases hold by their own branches: in case 24 the second call is answered from the kept answer, and in case 25 the user of the test is an owner through `ROOT_UID`, which the case expects. In a container whose user has no entry, the cases 24 and 25 hold by their branches for `Ok(None)`.
- **Threads.** The lookups run on threads of the blocking pool while other tests of the target look up too; `getpwuid_r`, `getgrouplist` and `getgrgid_r`, the calls of the platform module, are made for use from several threads.
- **What stays.** A name service module that answers another error code (`EIO` and the like) for all sixteen user ids would fail the cases 25 and 26, with the message of `absent`. With the files and systemd sources of the runner image this is not expected. A hang is bounded by the limit of the job, 30 minutes.

## Left behind

- The tree is clean (`git status --porcelain` prints nothing) apart from this commit. Every source file that a mutant or a probe changed was put back with `git checkout --`; no source file and no test is changed.
- No process is left: `pgrep -fl "access-|pero_access-"`, narrowed to the paths of this worktree, finds nothing. The three runs that reached their limit were ended by their own alarm. No signal was sent by this session, `rm` was not run, nothing was pushed.
- `target/debug/` holds the build of the committed source, from the last `scripts/check.sh`.
- Scratch, all under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/`, which git ignores; `cargo clean` at the root of the worktree removes it with the build output:
  - `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutate.py`, `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/round2-plan.py`, `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/probe.py` and `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/__pycache__/`: the scripts of the mutation pass and of the probes. They overwrite tracked files of `crates/pero-access/src/` and put them back; they delete nothing and send no signal.
  - `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutants.tsv` (the table, 128 rows with the baseline), `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutants-trial.tsv`, `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutate.out`, and `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/mutants/` with 512 logs, four for each row.
  - `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/probe-command.rs`, `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/probe-local.rs`, `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr1-140/probe-map.rs`: the probes, and their logs in the same folder, named `probe-admit-real.*`, `probe-admit-C19.*`, `probe-admit-C20.*`, `probe-local.*`, `probe-map.*`, `probe-map-M02.*`, `probe-map-M28.*` and `probe-map-M31.*`.
  - The logs of the runs, in the same folder: `check.log`, `check-final.log`, `check-final-2.log`, `clippy-linux-workspace.log`, `check-lib-rt-only.log`, `unit.log`, `access-5x.log`, `repeat-20.log`, `repeat-held-50.log`, `exe-access.txt`, `case-58.log`, `case-59.log`, `case-62.log`, `case-66.log`.
