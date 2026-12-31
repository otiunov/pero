Verdict: approved

# 034-platform-open-macos-26: code review 1

Reviewed: the local diff between main 76c2cb5 and the head of the task branch, commit 01b24f2 (development 1), on the freeze ebbf824 of the acceptance tests. Fourteen files: the three frozen files of `tests/acceptance/tests/platform_open/`, `crates/pero-platform/src/open.rs`, the four amended documents of 135 and 026, the task folder, and the section of the task in `docs/open-questions.md`.

No finding of the levels P0, P1 or P2 is open. Nine findings of the level P3 are listed for the backlog; none blocks. Three of them are the findings 4, 5 and 6 of design review 1, ruled on as they stand in the applied texts; one concerns what the publish session is told (finding 9).

`scripts/check.sh` is green in the worktree: exit 0, 3 930 tests passed, 0 failed. Nothing ran on macOS 26: no machine of the loop has it. The Mac of this review has macOS 27.3.1, where the answer (d) never came.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. Three applied texts name a release that a later run can prove wrong** (finding 4 of design review 1, as applied). `tasks/135-config-secrets-open/spec.md`, lines 185 and 343 (“on a runner with macOS 26 and never on macOS 27”), and `tasks/135-config-secrets-open/test-cases.md`, line 164 (“was seen on macOS 26 and not on macOS 27”); against D9 of `spec.md` (“No text names a release that a later run could prove wrong”) and P4, which expects such a run. The three sentences are true today: in this review alone the answer came 0 times in 520 000 calls of each of the two cases on macOS 27.3.1. They are applied as section 9 gives them, character for character, which is what M1 and M2 ask of the developer. The first count of (d) above 0 on macOS 27 makes them stale and needs a designer; the comment of `open_regular` has the wording that names no release.

2. **P3. The promise “a correct function cannot fail these cases, on any machine and under any load” is repeated** (finding 5 of design review 1, as applied). `tasks/135-config-secrets-open/spec.md`, line 249, and `tasks/135-config-secrets-open/test-cases.md`, line 111; against 3.3 of `spec.md` (whether that system gives other answers is unknown) and the fifth row of V5, which plans for one. Two runs have shown earlier forms of the sentence wrong. The rule it carries, that a failure which names an answer is a finding and is never run again, does not need the promise.

3. **P3. The row of case 44 still speaks of “the third answer” only** (finding 6 of design review 1, as applied). `tasks/135-config-secrets-open/test-cases.md`, line 118; against S3 and the change swapped-6 of section 7. The row is not wrong: “Every answer is one of two, on both systems … No error” excludes (d) as well, and the frozen comment of the case names both answers. Its last clause is incomplete beside the amended convention and the amended row of K5.

4. **P3. Two sentences say that the unit tests of 028 ask the system about a replaced link above the last part.** `tasks/034-platform-open-macos-26/spec.md`, line 98 (D8: “The layout is asked of the system on every machine by the unit tests of 028”), and `docs/open-questions.md`, line 1207 (A6: “The unit tests and the target of 028 ask that layout”); `CLAUDE.md`, “Source of truth”: a recorded assumption says what holds. By the note of the design review of 028 that the main session passed on, those unit tests do not ask that layout. Nothing that this task builds or freezes rests on the sentence (ruling 5 below). What it leaves is a statement about coverage: no test on any machine gives `open_regular` a path with a replaced link above its last part, which section 14 already names as a limit of this task.

5. **P3. Section 7 and `frozen-change.diff` word the documentation comment of `invalid_on_macos` differently.** `tasks/034-platform-open-macos-26/spec.md`, lines 191 to 193, against `tests/acceptance/tests/platform_open/swapped.rs`, lines 60 to 62; section 7, “What binds”. The tree holds the text of the diff, which is the text that binds and that the runs were made with; the constant, the signature and the behaviour are the same in both. The acceptance step recorded it. One of the two texts of the specification should be the other.

6. **P3. No test holds how the judges of the swap cases are wired** (finding 3 of design review 1, confirmed by three mutants of the tests). `tests/acceptance/tests/platform_open/swapped.rs`, lines 116 and 163 (the index 3), 204 to 220 and 254 to 262 (the judges of the cases 43 and 44, which have no branch for (d)); S4, and case 63 of `test-cases.md` (“Reading is all that holds the index”). In a scratch copy, a judge that gives (d) the index 2 passes the whole target and prints the count under “(c) on Linux only”; a judge of case 43 or of case 44 that allows (d) passes its case against a function that gives it there. At this head all three are right, by reading and by the seeded runs of this review. Nothing is owed now; whoever changes these frozen files again repeats the seeded run.

7. **P3. The cases 24 and 25 put no bound on the share of (d).** `tests/acceptance/tests/platform_open/support/swap.rs`, lines 566 to 571: the floor of calls counts every call that returned; S5 and the second point of section 14 of `spec.md`. A seeded function that refuses six of seven followed links passes both cases on macOS, with (d) in 125 960 of 146 862 calls and in 127 398 of 148 723; only the cases 15 to 18, which follow a link that nobody replaces, catch it. So the limit of section 14 is wider than “now and then”, the words of the notes of the acceptance step: on macOS the two cases catch such a function only when it never gives (a) or never gives (b). A floor counted over (a) and (b) would bound it; that is a change of a frozen file and a decision of a designer.

8. **P3. A number of the notes cannot be reproduced.** `tasks/034-platform-open-macos-26/notes.md`, lines 147 and 221: “93 `test result` lines”. The outputs of the check of the acceptance step, of the development and of this review each hold 78 lines that begin `test result:`. The number that counts, 3 930 tests passed and none failed, is the same in all three.

9. **P3. The hours in which no run is started rest on a delay of GitHub, not on the schedule.** `tasks/034-platform-open-macos-26/spec.md`, line 469 (V2, point 2: not between 10:30 and 12:00 UTC); `.github/workflows/check-macos.yml`, line 8: the schedule is `17 3 * * *`, so 03:17 UTC. The three nightly runs on record were created at 11:18, 10:55 and 11:15 UTC (read for this review, see “What was run”), more than seven hours behind that line. A night on which GitHub is on time starts the nightly run near 03:17 UTC, and all runs share one group that cancels the run in progress. V2, point 5, already says what follows a run that was cut off, so nothing breaks; the publish session should also start nothing between 03:00 and 04:30 UTC.

## Rulings on the seven points

### 1. The changed tests, read as code

**The widening is exactly as narrow as the specification says.**

- *On macOS only.* `invalid_on_macos` returns `None` before it looks at the answer unless `pero_platform::Platform::current()` is `Platform::Macos`. The three changed files hold no `cfg`, no `unsafe`, no sleep and no reading of the time; the only added line with the words `cfg(target_os)` is the sentence of `main.rs` that says the crate has none.
- *Only `Io`, only the kind `InvalidInput`, only with a number, only with the path as given.* One match arm: `OpenError::Io` whose path equals the name by `same_path`, which compares the bytes, whose source has the kind `io::ErrorKind::InvalidInput` and a `raw_os_error()`. No number and no text of the system is compared. In the sources of the pinned toolchain the kind `InvalidInput` is given to one number of the system on a Unix, so “the kind and a number” is the answer that was seen and no other.
- *Only in the cases 24 and 25.* Only their two judges call the function, each in its last branch, behind `folder_on_linux` with the index 2 and itself with the index 3. The judges of the cases 43 and 44 are unchanged and have no such branch.
- *Counted.* `INVALID_ON_MACOS` is the fourth text of `answers` in both plans, the counts of a round are a list as long as `answers`, and the line of a case ends with the count of (d). With a seeded function the count stands in the fourth place (5 705 and 5 811) and the count of (c) stays 0.

**What can pass now that failed on main.** On Linux, nothing: the judge of each case gives the same answer as on main for every value, because the new function answers `None` there before it looks. A seeded function that gives (d) fails both cases on real Linux at the calls 6 and 7. On macOS, exactly one thing: an `Io` of that one shape in the cases 24 and 25, which is the widening. The near shapes fail: a folder (the answer of Linux), a numbered error of another kind, and by the runs of the acceptance step an `InvalidInput` without a number and another path. (d) with `Refuse` fails case 43 and (d) for a name that is the file itself fails case 44, on both systems.

**The floors.** A function that answers (d) for every followed link fails both cases by the watchdog after 60 seconds: 11.4 million calls, all of them (d), the floors of calls and moves met and end condition 3 not met, since (d) counts for neither (a) nor (b). A function that answers (d) most of the time passes; that is finding 7 and the limit of section 14.

**The rest of the change** is as section 7 lists it: ten changes at the lines of its table, 141 lines added and 15 removed, and `git apply -R --check` of `frozen-change.diff` passes on the tree. The developer changed nothing under `tests/acceptance/`: `git diff --exit-code ebbf824 HEAD -- tests/acceptance` exits with 0, and no other file under it differs from main.

**Case 61** does what S6 says: two numbers learned from the system in its temporary folder, the six groups of built answers, the name `/t/p` and the index 3, `folder_on_linux` for the answer (d). It does not call `open_regular` and gives no path outside its temporary folder to the system. On Linux its groups (2) to (6) cannot fail, because the judge answers before it looks; that loses nothing, since on Linux the judge lets nothing through either. What it holds on each system is shown by the mutants below.

### 2. No line of code changed, and the comment

A program of this review (`target/cr1-034/nocode.py`, which takes the comments out with a lexer of Rust that tells line comments, nested block comments, string literals, raw strings, character literals and lifetimes apart, and was tested against seven changes of a copy in memory) compared all 241 tracked files under `crates/` at main and at the head. One file differs in its bytes, `crates/pero-platform/src/open.rs`, and its text without comments is the same at both commits. Two comments left and thirteen came, all of them `///` lines. The developer’s method was another one (lines that begin with `//`); both agree.

A second program (`target/cr1-034/texts.py`) took the five code blocks of section 6 from `spec.md`, applied them to the file of main and compared the result with the file of the head: equal, byte for byte. Lines 175 to 187 of main, the third limit, stand unchanged as lines 176 to 188. The file holds none of `unsafe`, `target_os`, `libc::`, `Not seen, and`, `replacing or removing no link on its path`. The longest new line has 94 characters. All thirteen new lines lie inside the documentation comment of `open_regular`, lines 147 to 198, directly above the function.

**The comment says nothing untrue about the function.** It names four limits and the list has four. The first two hold on both systems, the third on Linux and the fourth on macOS, and the sentence of the second paragraph says the same. The fourth limit keeps apart what was seen (a followed link at the last part that is replaced, `Io` with `InvalidInput`, nothing handed out, on one release and not on the next), what was read and not tested (a link above the last part, with either mode), and what was not seen (a path without a link, a link at the last part that is not followed). “The function opens once and does not open again, and it cannot tell this error from another of that kind” is what the code does: one open, and the error of the open is passed on unread. A caller is told what to do: it may call again. `cargo doc -p pero-platform --no-deps` with warnings as errors is clean, so the link to `LastLink` resolves; the frozen case 25 of `platform_mode` and case 26 of `platform_open` pass against the file.

### 3. The 24 amendments

The same program took every old text, every anchor and every new text from section 9 of `spec.md`, applied them in memory to the four documents of main and compared the result with the head: all four are equal, byte for byte.

| Document | Amendments | Lines added and removed |
| --- | --- | --- |
| `tasks/135-config-secrets-open/spec.md` | 8: a paragraph, 6 texts, a point | 9 and 6 |
| `tasks/135-config-secrets-open/test-cases.md` | 9: a paragraph, 8 texts | 10 and 8 |
| `tasks/026-platform-open-swap-answer/spec.md` | 4: a paragraph, 3 texts | 5 and 3 |
| `tasks/026-platform-open-swap-answer/test-cases.md` | 3: a paragraph, 2 texts | 4 and 2 |

Each old text stands exactly once in its file of main, each new text exactly once in the head, and each names 034. Nothing else in the four documents differs from main. No applied text says that the answer was seen for `Refuse`, for a path without a link or for a link above the last part.

The findings 4, 5 and 6 of design review 1 stand as P3, as the findings 1, 2 and 3 above. The developer was right to apply the texts as approved: M1 to M4 ask for them character for character, and a change of wording is a designer’s.

### 4. Seeded faults

All in a scratch copy of the head, `target/cr1-034/ws/`, made with `git archive`. Three files of it were changed, each change chosen by an environment variable and without effect when the variable is not set: a block at the head of `open_regular` (`CR1_SEED`, a faulty function), `invalid_on_macos` and the judges (`CR1_MUT`, a weakened test), and `Platform::current()` (`CR1_PLATFORM`).

**The stand-in for the other system.** The acceptance crate asks only `Platform::current()`, so the scratch copy makes that function answer `Linux` on the Mac when `CR1_PLATFORM=linux` is set. For this the function is no `const fn` there; no `cfg` was added. With the stand-in the tests believe that they run on Linux (20 rounds, (c) allowed, (d) refused) while the system stays macOS. Without a seed the stand-in passes with 31 tests. The same faults then ran on real Linux, in one container.

Faulty functions. “(d)” is `Io` with the path as given and the numbered error that the system gives for the text of a link asked of a folder.

| Seed | What the function does wrong | Where | Result | Cases 24 and 25 | Other |
| --- | --- | --- | --- | --- | --- |
| none | Nothing | macOS | 31 passed | (c) 0, (d) 0 | |
| none | Nothing | Stand-in for Linux | 31 passed | 400 000 calls each, (c) 0, (d) 0 | |
| none | Nothing | Linux, ext4 | 31 passed | 400 000 calls each, (c) 1 and 1, (d) 0 | |
| `link7` | (d) for a followed link at the last part, one call in seven | macOS | 31 passed | **Pass**, (d) 5 705 and 5 811 in the fourth place, (c) 0 | |
| `link7` | The same | Stand-in for Linux | 29 passed, 2 failed | Fail at the calls 3 and 4, each naming the answer | |
| `link7` | The same | Linux, ext4 | 28 passed, 3 failed | Fail at the calls 6 and 7, each naming the answer | Case 6, met by a seventh call |
| `link6of7` | (d) for six such calls in seven | macOS | 27 passed, 4 failed | **Pass**, (d) in 125 960 of 146 862 and 127 398 of 148 723 calls | The cases 15 to 18 fail |
| `linkall` | (d) for every followed link | macOS | 25 passed, 6 failed, 60 s | Fail by the watchdog: every call is (d), end condition 3 not met | The cases 15 to 18 fail |
| `refuselink7` | (d) with `Refuse` for a link at the last part, one call in seven | macOS | 30 passed, 1 failed | Pass, (d) 0 | Case 43 fails at call 3 |
| `refuselink7` | The same | Linux, ext4 | 29 passed, 2 failed | Pass, (d) 0 | Case 43 fails at call 18; case 16 |
| `refusefile7` | (d) with `Refuse` for a name that is the file itself, one call in seven | macOS | 30 passed, 1 failed | Pass, (d) 0 | Case 43 fails at call 249 |
| `hard7` | (d) with `Follow` for a name that is the file itself, one call in seven | macOS | 28 passed, 3 failed | Pass, (d) 0 | Case 44 fails at call 3; the cases 4 and 22 |
| `hard7` | The same | Linux, ext4 | 28 passed, 3 failed | Pass, (d) 0 | Case 44 fails at call 1; the cases 4 and 22 |
| `folder7` | The answer (c) of Linux for a followed link, one call in seven | macOS | 29 passed, 2 failed | Fail at the calls 3 and 4 | |
| `link7denied` | A numbered error of the kind `PermissionDenied` for a followed link, one call in seven | macOS | 29 passed, 2 failed | Fail at the calls 3 and 7 | |

Weakened tests. A mutant that survives here is a weakness of the tests, not a wrong answer of the function.

| Mutant | What the test does wrong | Where | Result |
| --- | --- | --- | --- |
| `noplatform` | `invalid_on_macos` does not ask the system | macOS, case 61 | Passes: on macOS the mutant and the judge are the same |
| `noplatform` | The same | Stand-in for Linux and Linux, case 61 | **Fails** on both: `Some(3)` against `None` for the answer (d) |
| `noplatform` with `link7` | The same, against a function that gives (d) | Stand-in for Linux and Linux, the whole target | The cases 24 and 25 pass with (d) counted about 57 000 times each; **case 61 fails**, and nothing else holds the mutant (on Linux case 17 fails as well, met by a seventh call of the seed) |
| `inverted` | The judge allows (d) where the system is not macOS | macOS and Linux, case 61 | **Fails** on both |
| `nonumber` | The judge does not ask for a number | macOS, case 61 | **Fails**: “the kind InvalidInput without a number of the system” |
| `nokind` | The judge does not ask for the kind | macOS, case 61 | **Fails**: “an error of the system of the kind NotFound” |
| `nopath` | The judge does not compare the path | macOS, case 61 | **Fails**: “the error with the path /t” |
| `anyrefusal` | The judge allows every refusal | macOS, case 61 | **Fails** |
| `anyrefusal` | The same | Linux, case 61 | Passes: the judge answers `None` before it looks, so the mutant lets nothing through there |
| `index2` with `link7` | The judges of the cases 24 and 25 give (d) the index 2 | macOS | **Survives**: 31 passed, (d) counted as (c), 5 803 and 5 626 times |
| `in43` with `refuselink7` | The judge of case 43 allows (d) | macOS | **Survives**: 31 passed |
| `in44` with `hard7` | The judge of case 44 allows (d) | macOS | **Survives**: case 44 passes; the cases 4 and 8 fail by the seed |

The survivors, named:

- **`link7` and `link6of7`, on macOS only.** A function that would itself make a numbered `InvalidInput` for a followed link at the last part passes the cases 24 and 25 there. It is the limit that section 14 names, and finding 7 says how wide it is. On Linux, on the stand-in and on the real system, it does not survive.
- **`index2`, `in43` and `in44`,** three mutants of the tests. Nothing in the target tests how the judges are wired; reading and the freeze hold it (finding 6). The head is right in all three places.
- **No survivor lets a wrong answer through on Linux.** (d) is refused there by the cases 24 and 25 against a faulty function, and by case 61 against a judge that forgot the system. The acceptance step showed the first by reading; this review showed it by a run on real Linux.

The asked points, one by one: (d) allowed on Linux: caught, on the stand-in and on Linux. (d) in a case other than 24 and 25: caught by the cases 43 and 44 and by cases without a swap. (d) with `Refuse`: caught by case 43, for a link and for the file itself. The count in the wrong place of the line: not caught by a test; at this head the count is in the fourth place. Case 61 weakened: its assertions (1) to (4) each killed a mutant of their own on the system where the mutant differs from the judge; the mutant that allows every refusal was caught at (2), before (5) was reached, and no mutant was made for (6). Its first assertion is the only thing that holds the judge to macOS in a run on Linux.

### 5. The cases that are the developer’s or the reviewer’s

- **Unit.** None is new (D6). The four unit tests that hold the function, cases 27 to 29 of 135 in `src/open.rs` and `src/sys/mod.rs`, are unchanged and passed in the check.
- **Case 62.** Only the three files of section 7 changed under `tests/acceptance/`; every changed or removed line is one of the ten changes; 15 lines are removed; the floors, the rounds, the ends of the reader, the report of a failing round, `folder_on_linux`, the cases 43, 44, 58 and 59 and `support.rs` are unchanged. The author did not depart from the diff.
- **Case 63.** Holds, as ruling 1 says.
- **Case 64.** Holds, as ruling 2 says.
- **Case 65.** Holds, as ruling 3 says. No applied text names a release as the only one that gives the answer; three name the release on which it was not seen (finding 1).
- **Case 67.** `scripts/check.sh`: exit 0. `platform_mode` passed with its case 25 and `platform_open` with its case 26.
- **Case 68.** The lint for the Linux target: exit 0.
- **Case 69.** `git diff --stat` between main and the head: the fourteen files of W1 and no other. No manifest, no lock file, `clippy.toml`, `CLAUDE.md`, nothing under `scripts/` or `.github/`.
- **The cases 66 and 70** are the integration tester’s and were not done here: the target ran twice in the worktree on macOS, not 20 times, and the run on Linux was of the scratch copy.

**The note on D8.** Nothing in this task depends on the sentence that the unit tests of 028 ask the system about a replaced link above the last part. The decision D8, no new swap case, stands on its first reason alone: a frozen case written blind would be a second wrong expectation in waiting. The comment of `open_regular` says of that layout “not asked of this function by a test”, and the applied texts of 135 say “no case here stages that” and “not staged by a case of this function”; all three are true whatever 028 tests. Two sentences of record are affected and are finding 4.

### 6. The callers

Searched: every Rust file of the tree outside the build output for `open_regular` and `LastLink::`.

- **One product caller:** `open_step` in `crates/pero-config/src/links.rs`, line 500, with `LastLink::Refuse` on the path that the walk made. An `Io` becomes `Stop::Io`; `twice` makes a second attempt only for an error of the kind `NotFound` after at least one link, so an `InvalidInput` goes on as `Refused::Io` and ends as `SecretsError::Read` (`crates/pero-config/src/secrets.rs`, line 287) or `WorkflowFileError::Read` (`crates/pero-config/src/sources.rs`, line 323), a typed error that names the file and carries the error of the system. No second attempt.
- **`LastLink::Follow` has no product caller.** It is used by one unit test of `pero-config` (`links.rs`, line 950, inside the test module, on a path that nobody changes), by the support of the frozen target `config_open` (`support/pipe.rs`, line 183, on two named pipes that nobody replaces), by the target `platform_open` itself, and by the two probe programs under `tasks/136-config-open/probe/` and `tasks/137-config-scan-links/probe/`, which are no members of the workspace.

So the remedy exposes no caller: it changes no behaviour, and the mode whose expectation it widens is called by no product code. What `open_step` can meet with `Refuse`, a replaced link above the last part that the walk left in its path, is as on main, is the subject of 139 and of 028, and is neither closed nor made worse here.

### 7. What must still run, and what the publish session must know

Before the push:

- **The integration tester:** the cases 66 (the target 20 times in a row on macOS, with the count of (d) of every run and the release) and 70 (the target on Linux on ext4 in a container, with the count of (c) and the line of the system), and the check. For case 70, the build folder `u034/t` on the volume `pero-linux-target-137` was used by this review for the seeded copy; see “Leftovers”.
- **The freeze**, by the main session: `git diff --exit-code ebbf824 HEAD` on the three files, and no other file under `tests/acceptance/` against main. Both hold at 01b24f2.
- **The publish session:** the branch updated with main and `scripts/check.sh` green. `docs/open-questions.md` has the merge rule `union`, so the sections of two tasks do not conflict there.

On the runner, by section 11 of `spec.md`:

- **The condition of merge** is the Linux check green and one run of `check-macos` on the pushed branch that ran, with `platform_open` at `ok. 31 passed; 0 failed`. Until 139 is merged, `config_links` and `config_open` are red on that run, so the step ends with `failure`: the session reads the `test result` line of `platform_open`, not the conclusion of the step or of the run. That holds nothing and opens no task.
- **The rule for a run that was cut off** reads “a failure of `platform_open`, or its `test result` line” (finding 1 of design review 1). Cargo runs `config_links` and `config_open` in front of `platform_open`, so a run cut off between them shows a failure that says nothing about this task; it is started again within the three starts.
- **A failure of another test of the target** on the runner, one of the cases 1 to 23, 26, 58, 59 or 61, is a finding with its message and no merge (finding 2 of design review 1).
- **A count of (d) of 0 in both cases** passes: the task is merged and closed, and the board says that the fix was not shown against the fault.
- **Another answer in case 24 or 25, or any answer in case 43 or 44,** is a finding and no merge; nothing is run again to make it pass. When a run of the branch of 139 exists, the main session reads line 3 of its premise target first (finding 8 of design review 1): a count above 0 for `NotFound` or for anything else there predicts that outcome before the one push is spent.
- **The two publishes follow one another.** All runs of the workflow share one group that cancels the run in progress, so no run is started between a push and its publish report. The session starts no run between 10:30 and 12:00 UTC, and by finding 9 none between 03:00 and 04:30 UTC.
- **The report** holds, for a run that ran: the release of macOS, the four lines of the swap cases word for word, the counts of (d), the `test result` line of `platform_open`, and the targets that failed. The count of (d) of case 25 is a lower bound.

## What was run

macOS 27.3.1 (Darwin 27.3.0, arm64), an ordinary user, rustc 1.101.0. In the worktree, in this order:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole: exit 0, `==> all checks passed`. 78 `test result:` lines, 3 930 tests passed, 0 failed, 0 ignored. In it `platform_open`: 31 passed. Case 24: 40 000 calls, 6 394 moves, (a) 20 178, (b) 19 822, (c) 0, (d) 0. Case 25: 40 000 calls, 6 389 moves, (a) 19 820, (b) 20 180, (c) 0, (d) 0. Case 43: 425 201 calls, 4 009 moves. Case 44: 40 000 calls, 2 585 moves.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked -p pero-platform --no-deps`: exit 0.
- `cargo test --locked -p pero-acceptance --test platform_open -- --nocapture`, once more alone: 31 passed, four lines with `2 of 2 rounds passed`. Case 24: 40 000 calls, 6 398 moves, (c) 0, (d) 0. Case 25: 40 000 calls, 6 543 moves, (c) 0, (d) 0.
- The two programs of the rulings 2 and 3, and `git apply -R --check` of `frozen-change.diff`.

In the scratch copy on the Mac: one build, then the 22 runs of the two tables that are not on Linux, every one `cargo test --locked --offline -p pero-acceptance --test platform_open -- --nocapture`, the runs of a mutant alone with the filter `case_61`. One run, `linkall`, ended by the watchdog after 60 seconds, as it must.

On macOS 27.3.1 the answer (d) came 0 times from the system: in 520 000 calls of case 24 and 520 000 of case 25 with the function as it is (twice in the worktree, once in the scratch copy, once with the stand-in, where it would have failed the case).

Linux: one container that ended by itself (`docker run --rm --name pero-linux-cr1-034-run1`, image `ubuntu:26.04` on arm64, the scratch copy mounted read-only as `/src`, the volumes `pero-linux-cargo`, `pero-linux-ext4` and `pero-linux-target-137`, a tmpfs at `/t`, under `timeout`): kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0. The setup ran as the root of the container; the build, in `/tgt/u034/t`, and the tests ran as an ordinary user with the id 1001, with the temporary folders in `/e/cr1-034` on ext4. `cargo clean -p pero-platform -p pero-acceptance` before the build (546 files) and after the last run (553 files). Eight runs, all of them in the tables above: four of faulty functions and four of mutants.

- Without a seed: `test result: ok. 31 passed; 0 failed`, in 1.69 s. `platform_open: the system: kernel 7.0.12-linuxkit; processors 12; the folder of a round <t>; its mount /e, type ext4, source /dev/vda1, options rw,relatime and rw,discard`. Case 24: `20 of 20 rounds passed`, 400 000 calls, 119 358 moves, (c) 1, (d) 0. Case 25: `20 of 20 rounds passed`, 400 000 calls, 106 331 moves, (c) 1, (d) 0. Case 43: 400 000 calls, 94 491 moves. Case 44: 400 000 calls, 208 861 moves.
- With `link7`: `case 24: call 6 of the reader gave an answer that is not allowed: Io { path: "<t>/p", source: Os { code: 22, kind: InvalidInput, message: "Invalid argument" } }`, and the same at call 7 of case 25.

GitHub, read only: `gh run list --workflow check-macos.yml --limit 12`, once, for finding 9. It shows four runs, all completed: the run 52986044610 of F1, started on request on 76c2cb5, and three nightly runs, created at 11:18 UTC on 2026-12-29, at 10:55 on 2026-12-30 and at 11:15 on 2026-12-31. No workflow was started, run again or cancelled.

## Not run

- Nothing on macOS 26. Whether the widened cases pass there, how often (d) comes, and whether another answer comes behind it, is first known from the run of section 11.
- The target 20 times in a row (case 66), and the unseeded worktree on Linux (case 70): the integration tester’s. On Linux this review ran the scratch copy, whose three changed files do nothing without their variables.
- The mutants of the shape (`nonumber`, `nokind`, `nopath`) on Linux: there the judge answers before it looks, which the run of `anyrefusal` shows for the widest of them.
- The sources of macOS were not read; the reading of 139 is taken as the specification gives it. The worktrees of 139 and of 028 were not opened: what finding 4 says of the unit tests of 028 is the note that the main session passed on.

## Leftovers

Nothing of these can be removed without `rm`. The build output of the scratch copy was cleared with `cargo clean` (5 966 files, 1.1 GiB). All of it in the worktree is ignored by git and goes with the worktree:

- `target/cr1-034/` in the worktree, 47 MiB: `ws.tar` (the head as `git archive` wrote it), the scratch copy `ws/` (those files, with the seed in `crates/pero-platform/src/open.rs`, the stand-in in `crates/pero-platform/src/os.rs`, the mutants in `tests/acceptance/tests/platform_open/swapped.rs`, and the two scripts of the container run in `cr1/`), the three programs `nocode.py`, `nocode_selftest.py` and `texts.py`, and the output files of the runs.
- The build output of the worktree in `target/` was left for the steps that follow; `cargo clean` clears it.
- On the volume `pero-linux-target-137`: the build folder `u034/t` (1.1 GiB), as the acceptance step left it for this task, without the two packages that were built from the seeded copy. The crates that depend on `pero-platform` were compiled against the seeded build and are still there; Cargo builds them again when `pero-platform` is built again, which the next build in that folder does. A session that wants no doubt runs `cargo clean` with `CARGO_TARGET_DIR=/tgt/u034/t` first. The two output files of the acceptance step in `u034/` were not touched.
- On the volume `pero-linux-ext4`: the empty folder `cr1-034`.

No container is left: the one that ran was started with `--rm` and ended by itself. No image, no volume and no other container was touched, and no output was written to a volume.

`ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.
