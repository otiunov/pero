Verdict: approved

# 206-engine-notify-without-run: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section of this task in `docs/open-questions.md`, at the commit 8185c87. Read against them: `docs/concept.md` (“Daemon supervision”, “Environments”, “Workflow hooks”, “Notifications”, “Resources and concurrency”, “Preflight check”), `CLAUDE.md`, section 9 of the 202 specification, the 117 specification, section 7 of the 231 specification, the 027 and 200 specifications, the merged engine, `crates/pero-state/src/file/commands.rs`, the contract types and the frozen engine targets.

No P0, P1 or P2 finding is open. Nine P3 findings go to the backlog. Two of them change words for the board: the row of 222 gets a bound (F2) and the row of 203 is no longer “nothing concerns it” (F1). The texts are in “Words for the board”.

## Findings

**F1. P3. Section 7 and the proposed row of 203 rest on 203 adding no member to `Engine`.** Spec: section 7 (“203 merged first. The block reads as above”), XD6, the row of 203 in section 8. Rule: `CLAUDE.md`, “Roles and the loop” (a task works in its crate and records what another task must do). The main session says that 203 keeps a held list in the engine. The pattern of XD6 has no `..`, so it fails to compile (E0027) for every new member, also one without a type parameter, and unit case 36 builds an `Engine` by a struct literal, which is a second place. What resolves it: section 7 says that the pattern and the literal of case 36 name every member whichever task added it, and the row of 203 reads as below.

**F2. P3. Nothing says that the calls of one caller follow one another.** Spec: XB3, XT5, the row of 222 in section 8 (“one call for every rejected file … it runs in a task of its own”). Concept: “Resources and concurrency” (the global limit on concurrent steps), and the lightness budget of `CLAUDE.md`. The engine asks no gate (202 NR9, fixed) and keeps the order only inside one call, so a reload that rejects many files would start one wrapper for each at once, outside every limit. What resolves it: XB3 says that a caller with several notices sends them one after another, and the row of 222 carries the bound; it does so below.

**F3. P3. What is left after `Gone` is not said.** Spec: XC5, XR3, XB6. Rule: 117 U5 and U6. XR3 speaks of `Ok` only. My probe showed that after a panic in the task the place is still a folder and the store value still owns its id, so the sweep of that value leaves it and it stays until the next start of the daemon. What resolves it: one sentence in XC5 or XR3, and in XB6: after `Gone` a place may stay until the next start, bounded as XO7 says.

**F4. P3. Section 12 names only the wrapper of an earlier daemon as the one that can write into a place that is used again.** Spec: section 12 (last limit), XE5, XP1, D10. The same can happen inside one daemon: after a wait that failed without a result the place is removed (XE5), and a later call that makes the same id in the same second, for the same index, gets the same path; a late result of the first wrapper then has the id, the key and the attempt that XE3 accepts. My probe reproduced it with equal entropy values. With random entropy it needs a failed wait and one chance in about 1.7 million inside one second. What resolves it: name it in section 12 as an accepted limit.

**F5. P3. No case tells the order of the second and the third check of XA2.** Spec: XA2; cases 16, 17 and 18. A command with a reserved secret name and a working directory that is not found must end with the detail of the reserved name; every case has one of the two faults only. What resolves it: one more form in case 16 or 18 with both faults.

**F6. P3. A removal that fails is a unit case only.** Spec: XR2; case 31. It can be staged on the real `FileStore` from the specifications alone: a regular file at the parked name of 117 (`COMMANDS/.<id>.removed`) makes the removal of that place fail. My probe ran it: the report is unchanged, the next command gets the next id, and the place stays. What resolves it: an acceptance case in `engine_notice`, if the designer wants XR2 frozen; the unit case alone is acceptable.

**F7. P3. The search of 027 is not named for the two new targets.** Spec: TN2, TN3, reading case 44; 027 specification (the search for `pero_exe`, `get_program`, `get_envs` and `current_exe` under `tests/acceptance/tests`). The cases 27 and 28 need none of the four texts, because their engine is `real.engine()` of the frozen file, and no frozen engine target holds one. What resolves it: one clause in TN2 and in case 44 that no file of the two new folders holds one of the four texts.

**F8. P3. `char::is_control` leaves U+2028, U+2029 and the bidirectional format characters in `PERO_MESSAGE`.** Spec: XV1, D7, XB2; the message form of the 220 specification replaces them. The value is one line for `sh` all the same, and the texts of 222 come from findings that 220 already cleaned. What resolves it: XB2 says that the text of a caller is of the form of 220, or XV1 replaces the same set.

**F9. P3. Section 7 names “the update before the publishing” as a moment at which the developer of 206 writes the six-parameter block.** Spec: section 7 (“205 merged first”). Rule: `CLAUDE.md`, “Push once per task”: a red local check at the publishing sends the task back to development and code review. What resolves it: the developer updates from main before the development and before every code review; the words for the start of the development are below.

## The ten points

1. **Section 9 of 202.** NR1 to NR10 are all met: NR1 by `Notice` and XS6; NR2 by XC2 and XC3; NR3 by 5.4 and XL3; NR4 by XA2 and XA3; NR5 by XV1 to XV3; NR6 by XL1 and XL2; NR7 by XE2, XR1 and XT1 to XT2; NR8 by XN1 to XN3, XI2 and D3; NR9 by XN1 and XN4; NR10 by XC1 and XA6. `Gone` is a reading that 202 allows and needs no answer of the person: NR7 puts the work into a task, a task can end without an answer, the code rules forbid a panic to carry that on, and 200 Z5 gives a run the same error; the second sentence of NR10 (“everything that goes wrong with one command is in the answer”) is kept. It is recorded as A1.
2. **The pattern without `..`.** A sound guard. It protects against one real hazard: with a defaulted type parameter the old first line of the block still compiles and then means the engine with the default collaborator only, so the engine of the daemon loses the method, and that shows only when another crate is compiled. The designer's logs show E0027 for the forgotten member and E0599 for the narrowed block. It never makes main red: it fails at the local update of whichever task comes second. Its price is one line for every new member, also one without a type parameter (F1). What the second task does is in the words for the rows of 205 and 203.
3. **The place.** Two calls at the same moment whose entropy values lie close together do not collide: the store refuses a taken id and the call takes its next one (probe: the entropies 7 and 8 with two commands each gave the ids 7, 8, 9 and 10, four different result files, two good reports and an empty `commands`). Sixteen tries are ample; when they are used up the command is `start_failed` with `no free command id after 16 tries`, the list goes on and the count goes on (case 21). Nothing secret is written into the place: the engine writes nothing there, the result has no environment, the wrapper masks the log, and the launcher of `pero-wrapper` hands the environment and the mask to the wrapper through its standard input. The removal is exactly once on every path that the code can take; after a panic the place stays owned until the next start (F3), after a dropped runtime it stays for the sweep (probe, as unit case 37 expects), and a failed removal is one line and no second try (probe, F6).
4. **The environment.** `PERO_MESSAGE` is safe as bound: the caller makes the text without a secret value (XS6, XB2), the engine puts it into no mask and no line of the log (XI5), and 222 and 300 are bound by XB2, XB7 and XB8. A path in the text is no breach: a step of a run is told `PERO_RUN_DIR` too. The concept says nothing on what such a command receives: “Environments” asks for an explicit environment, and the table under “Example workflow (format draft)” with the sentence after it (“Hooks also receive the workflow name, the failed step and the path to the run folder”) is about a step and a hook of a run. So absent variables contradict nothing, and 202 NR5 left the choice to this design. The cut is at a character boundary and is measured after the replacement: the rows of case 7 are right by the arithmetic, and the probe of the designer ran them.
5. **Time.** One call takes at most the sum of the timeouts and graces of its list; the engine has no timer, as for a hook of a run (202 CD2). Calls do not wait for one another, so many rejected files at one reload would mean as many wrappers at once. The bound belongs to 222: its notices follow one another (F2, the row below). Nothing is needed in the engine.
6. **A command left running, and a rejection told twice.** The default is the simplest and agrees with the concept: “Hooks and notifications are run by the daemon. If the daemon itself dies they do not fire”. It is true that the sweep removes the place: 117 D9, CS4 and section 9, confirmed in `crates/pero-state/src/file/commands.rs`. It is true that `pero prune` does nothing with `commands`: 117 section 10 and CA10, and `pero-ops` names the folder nowhere.
7. **The test cases.** They can be written from the specification and the frozen support files alone; the frozen fixtures have every function that the cases name (`watch`, `seen_times`, `gate_at_once`, `without_process`, `data_tree`, `Real::with_space_file`, `real.engine()`, `set`, `fetches`, `pero_acceptance::tree`). No case waits for real time, every wait goes through `within`, and every statement of section 5 has a case, with the gaps of F5 and F6. The cases 27 and 28 are writable against the frozen harness without a change and need none of the four texts of 027 (F7). Nobody has run them.
8. **The rows.** Below.
9. **A2 to A6.** Each default is the simplest that does not contradict the concept. Worth an answer before the freeze: A3 first, then A2. “For the person” below.
10. **Size.** One pull request: about 300 lines of product code in one new file, no dependency, nothing outside `crates/pero-engine` and the two new test folders.

## Words for the board

Each row is one line between the marks.

Row 222:

“206 gives `Engine::notify_failed(Notice)` (206 spec, sections 4, 5 and 8): one call for every rejected file, with the space of the file, one line of text without a secret value (the engine replaces control characters, cuts the text at 4096 bytes and hands it to the commands as `PERO_MESSAGE`), a fresh `getrandom` value as the entropy, the workflow name where the file gave a valid one, and the root of the rejected file as the source root; a call answers only when every default command has ended, which can take the sum of the timeouts and graces of the list, so the answer of a reload never awaits it; the engine asks no gate and no limit for these commands and keeps the order only inside one call, so 222 sends its notices one after another from one task of its own, never two calls at once, and its design says what bounds the notices that wait when many files are rejected at one check; the engine keeps nothing, silences nothing and remembers nothing across a restart, so 222 decides what is told once and what is told again after a restart; the place of a command is gone when the call answers, so 222 reads no output of a command and has the report alone, which it writes with the rejection to the daemon log and into no answer of the API, because a detail may name a path of the data root; `Err(UnknownSpace)` means that nothing ran and `Err(Gone)` that the task ended without an answer, and both go to the daemon log.”

Row 300, which stands as the designer wrote it:

“206: the engine is built over the one `FileStore` of the daemon, which is what gives it `Engine::notify_failed` (206 spec, section 8); for a refused built-in definition (231, section 7) call it once with the system space, one line of text, a fresh `getrandom` value and no source root, in a task of its own so that the start does not wait for the commands, and write the report to the daemon log; the sweep of 117 U8 stays as it is and is what removes the place of a command that a stopped daemon left running; the gate of 222 gets the same engine.”

Row 205:

“206: `notify_failed` in `crates/pero-engine/src/notice.rs` takes the engine apart with a pattern that names every member of `Engine`, so that a type parameter with a default cannot leave the method on the engine with the default alone; if that file is on main when 205 is updated from main, the engine crate does not compile (error E0027 at the pattern) until the developer of 205 has added the parameter `C`, without a bound, to the `impl` block of `notify_failed`, which then reads `impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>` with its three bounds unchanged, the new member to the pattern, the same member to the unit test that builds an `Engine` by a struct literal, and `with_checker` to the unit test that calls `notify_failed` on an engine with every collaborator replaced (206 spec, section 7; unit cases 33 and 36 of its test cases); no file under `tests/acceptance/` changes for it; if 205 reaches main first, the developer of 206 writes the block so and 205 does nothing.”

Row 203:

“206: no adoption concerns 206, because a command without a run has no marker and is never adopted, and what becomes of one that a daemon left running is section 6 of the 206 spec; but `notify_failed` in `crates/pero-engine/src/notice.rs` takes the engine apart with a pattern that names every member of `Engine` and has no `..`, so every member that 203 adds to the struct, such as its held list, is named there, as `name: _` when the method does not use it, and in the unit test that builds an `Engine` by a struct literal (206 spec, section 7; unit case 36 of its test cases); whichever of 203 and 206 reaches main second does that at its update from main, where the engine crate does not compile until then (error E0027); 203 adds no type parameter, so the first line of the `impl` block stays as it is.”

For the start of the development of 206, as a note to its row:

“For the developer of 206: update the task branch from main before the first line of code and again before every code review; the `impl` block of `notify_failed` names every type parameter and its pattern every member that `Engine` has on main at that moment (with 205 the parameter `C` and its member, with 203 its held list), and the unit cases 33 and 36 follow; an update that first happens at the publishing would not compile and would cost a round.”

## For the person

None of these blocks the task: each default stands until an answer comes. An answer before the acceptance tests are frozen is worth the most for A3 and then for A2, because both are in the exact maps that the frozen cases compare.

- **A3. The variables of a run in such a command.** Default: they are absent, and `PERO_WORKFLOW` is always set, empty without a name. The price: a script under `set -u` that was written for the notification of a run and reads `$PERO_RUN_ID` without a default stops on a rejected file. The other answer, the empty text for each, changes one function and the expected maps of the cases 1, 5, 6, 14 and 27; after the freeze that is a reviewed change of frozen tests.
- **A2. The name `PERO_MESSAGE`.** Default: that name, only in a notification without a run. Another name changes one table, the cases 1, 5, 6, 7, 14 and 27, and the row of 222; after the first release it breaks the scripts of users.
- **A4. The text is made one line and cut at 4096 bytes.** Default: as written. “No cut” would make a text that is too long an error of the call, which is a third variant of `NoticeError` and work for both callers; it changes the cases 5 and 7. It can wait.
- **A5. Nobody reads what such a command printed.** Default: the daemon log has the reason and the detail, not the output. Quoting the last line would add a member to `NoticeCommand`, which is `#[non_exhaustive]`, so no frozen test breaks, and one call of `command_log`, which changes unit case 30 and reading case 41. It can be answered at any time.
- **A6. A command cut off by a stop of the daemon is not repeated, and a rejection can be told twice across a restart.** Default: as written; it is the same question as 117 CA2, and one answer serves both. A marker for a notice under way would be a new state file and a task of its own. No case of 206 changes.

## What was run

On macOS only, in a scratch copy of the tree at 8185c87 under `target/dr1-206/tree`, with the prototype of the designer copied in from `target/design1-206/tree` (its `notice.rs`, `lib.rs` and `engine.rs`, and its probe target), built offline and locked into a build folder of my own:

- `cargo test -p pero-acceptance --test engine_notice`, under a time limit: 25 passed, 0 failed. That is the 20 probe tests of the designer and 5 of mine: a task that panics gives `Gone` and leaves its place owned; a dropped runtime leaves the place and stops nothing; two calls with the entropies 7 and 8 share no place; an id that is used again in the same second after a failed wait takes a late result of the first wrapper (F4); a removal that fails on the real `FileStore` changes neither the report nor the list (F6).
- The prototype in that copy is the form with a simulated sixth type parameter, as the designer left it. The five-parameter form of section 4.2 was compiled by the designer and not by me; I read the logs of that run, which show E0027, E0599 and the frozen targets passing (72, 64 and 27 tests).

Not run by me: anything on Linux; any real wrapper; the three frozen `_real` targets; the unit cases 29 to 33, 35 and 36; `scripts/check.sh`; the whole acceptance crate.

Verified by nobody: that the cases 27 and 28 pass with a real wrapper; the texts of the log lines (case 35); how the block meets the real branches of 203 and 205, which I was told of and did not read; anything on Linux. Nothing in the design is platform code.

## Left on disk

- `target/dr1-206/tree` and `target/dr1-206/logs`: my scratch copy and two logs, ignored by git. They can only be removed with `rm` and stay. The build folder `target/dr1-206/build` was cleared with `cargo clean`.
- `target/design1-206/tree` and `target/design1-206/logs` of the designer are as they were; I wrote nothing there.

## Ruling on the acceptance tests of step 2a
Ruling: changes requested

Ruled on: the commit d36f88a, which adds nine files of `tests/acceptance/tests/engine_notice/` and two of `tests/acceptance/tests/engine_notice_real/`, and the section “Acceptance tests” of `notes.md`. The verdict of design review 1 stands. I read all eleven files. No assertion has to go. The change asked is two added tests in one file, for two statements that an acceptance case can reach and that no case pins; nothing is removed.

### A. The assertions beyond the words of the cases

Every one is given by a statement, so a correct engine passes. Beside the reading there is a run: all 54 tests of `engine_notice` and both of `engine_notice_real` pass against the prototype of the designer, which the author did not read and which was written before the tests (“What was run for this ruling”).

Through the kit:

1. **The keys of the report in the order of the list.** Given by XC4 for every `Ok`. Stands.
2. **`COMMANDS` is a folder.** Given by XN3 and by 117 CC1 and CD5: the store makes the folder with the first place and a removal leaves it. In every case that asks it, a place was made first. Stands.
3. **Exactly one launch of a key.** Given by XL3 and XA4. Case 22, which has several launches of one key, does not use that function. Stands.
4. **Attempts compared as whole values.** Given by the fixture text of `test-cases.md` (“A member that a case does not name is absent”), XA6 (“and nothing else”), XE3 and XE4. Stands.

In single tests:

- Case 1, two launches: the events of the case. Stands.
- Case 3, first form, 32 turns before the comparison: XC1 (“no task”) and TN6. Stands.
- Case 4, version 1 and a tree that is not empty: they check the start of the case, not the engine. Stand.
- Cases 5 and 6, the map has 6 and 7 entries: they check the map of the test against the table of the case. Stand.
- Case 7, the byte lengths of the inputs: they check the input. Stand.
- Cases 9 and 26, the key `notify_failed.0`: XC4. Stand.
- Cases 10 and 12, the launches are exactly `K0`, `K1`: XL3 and XA4. Stand.
- Case 15, exactly one fetch: the events of the case. Stands.
- Case 22, two and then three launches, and the key of each answer: XL3, XN4 and XC4. Stands.
- Case 24. A clone equals its notice, and two more pairs of notices that are built alike are equal: 4.2 derives `Clone`, `PartialEq` and `Eq` for `Notice`. The `Debug` text is not empty: 4.2 derives `Debug`, and a derived text names the type; the assertion can fail only for a `Debug` that writes nothing, which the interface does not allow. An attempt with nothing but its start answers `succeeded()` with `true`: XE6 says “exactly when `attempt.reason` is `None`”. All stand.
- Case 25, the events after the end: XT3 and XL3. Stands.
- Case 27, no variable twice and the two checks by name: XV3, the environment is a map and nothing else is in it. Stand.

What the author decided where a case leaves it open: the ends of the commands in the forms 2 to 4 of case 5 and the second form of case 11 (as in the first form; only `Ok` with both keys rests on them, XC4); row b of case 12 (only the id differs, so the refusal is the one of the store, 117 CR2); `started_at` of a result of TN5 (no statement reads it); the arguments of the two further calls of case 6; the values of `PERO_X` and `PERO_Y`; the members of the failing `WaitError::Wait` and the exit status 0 of a wait that ends (XE1: the result decides); “beside `APPS`” in case 28 as the folder that holds the apps root, which is the temporary folder of the sandbox. Each is a reading that the specification allows, and none has to change.

What I found beyond the list of the author, all given:

- `kit::call` takes an engine with any gate and any history, bounded by `'static` alone. So the target compiles only when the `impl` block of `notify_failed` has no bound on the gate and the history: 4.2, “The bounds are exactly these three”.
- `EndLauncher::finish` fails when the launcher holds no open command with that id and key. A test calls it only after it has awaited the launch (TN5), and the frozen launcher records the launch and returns without a further await, so the entry is there whatever the engine does between the start and the wait. An end that comes before the engine awaits the wait is kept and not lost.
- Case 14 compares the whole list of fetches, so it asks for exactly one: the events of the case.
- Case 4 asks the fixture for the active runs and case 23 that the aborted handle answers “cancelled”: both are words of the cases.
- Case 27 reads `seen.txt` line by line: no value has a line feed, because XV1 makes the text one line.

`engine_notice_real/main.rs` takes `../engine_notice/told.rs` in with `#[path]`. That is inside TN2: the file is in one of the two new folders, and it keeps the two defaults of A2 and A3 in one place.

### B. The four surviving faults

My ruling below is the specification review for the two forms that it adds. `test-cases.md` is not changed; for these two forms and for the two additions to unit cases, this section is their text.

1. **A secret value in a line of the log. To the developer, as a unit test.** No acceptance target has a logger, and a logger is one for the whole test program. Unit case 35 gets this in its start: one of its two commands names a secret, and the provider gives it a value that holds `not-real`. Its expectation “no line holds a secret value” then compares every captured line with that value. Statements: XS5, XI5. Reading case 42 stays.

2. **Fifteen tries in place of sixteen. Added to the frozen tests now.** An acceptance case reaches it, and 9.3 leaves to unit tests only what the acceptance tests cannot reach.

   **Case 21, second form.** *Start:* S_PAIR. The test calls `fixture.files.create_command` for `ID(0, 0)` to `ID(0, 14)`, fifteen ids. *Action:* the call with `NOTE`; `K0` ends with code 0 at T0 + 5 s; `K1` ends with code 0 at T0 + 6 s. *Expect:* `Ok` with the two commands in the order of the list, and both succeeded. The events are exactly `start notify_failed.0`, `start notify_failed.1`. The launch of `K0` has the id `ID(0, 15)` and the files of `PLACE(ID(0, 15))`: the sixteenth id of the command is tried and is free. The launch of `K1` has the id `ID(5, 16)`. After the answer `COMMANDS` holds exactly the fifteen entries of the test. *Catches:* an engine that gives a command up after fifteen ids. *Checks:* XP1, XP2.

3. **The entropy added without wrapping. Added to the frozen tests now.** XP1 says wrapping, in words: the id number n is `RunId::new(now, entropy.wrapping_add(n))`. It is not a saturating sum and not an error.

   **Case 20, second form.** *Start:* S_PAIR. *Action:* the call with `Notice::new(demo(), TEXT, u32::MAX).workflow(w())`; `K0` ends with code 0 at T0 + 5 s; `K1` ends with code 0 at T0 + 6 s. *Expect:* `Ok` with the two commands in the order of the list, and both succeeded. The launch of `K0` has the id `RunId::new(T0, u32::MAX)` and the files of its place. The launch of `K1` has the id `RunId::new(T0 + 5 s, 0)` and the files of its place. After the answer `COMMANDS` holds nothing. *Catches:* a sum that saturates, which gives `K1` the entropy of `K0` again, and a sum that overflows. *Checks:* XP1.

4. **The same id number again after an error of the store that is not `IdTaken`. To the developer, as a unit test.** The author is right that no acceptance case can see it: by 117 CC1 anything at the name of a place is `IdTaken`, and the other errors of `create_command` come from `COMMANDS` itself or from a permission, so they meet every command of the call or need what TN7 forbids. The first form of unit case 32 also expects that the second command asks `create_command` for the id number 1. Statements: XP1 (an id that was made is counted, whatever the store answered) and XP3.

Both added forms ran as probes of mine against the prototype: they pass; with fifteen tries seeded, the form of case 21 fails and the 54 tests of the author pass; with a saturating sum seeded, the form of case 20 fails and the 54 pass.

### C. The real wrapper and TN9

It was against the letter of the specification, twice. TN9 lets a tree with unfinished code of the crate run the unit tests and `engine_notice` only, and 200 Q6 adds that the real target waits until those are green. The first run of `engine_notice_real` came before `engine_notice` had run on that tree. And a tree with a seeded fault is a tree whose in-process target is red on purpose, so the eleven fault runs against the real target were runs that TN9 keeps away from a wrapper. The author says both itself, and the first was on the word of the main session.

Neither did harm and neither touches the tests. TN8 holds for both cases: every command ends at once, the product sends no signal, and each command has a timeout of 30 s under its wrapper. Every run had its time limit, none was interrupted, and no wrapper was left. The results stand as evidence and nothing has to be repeated.

What follows:

- **For the developer.** TN9 and 200 Q6 hold as written. First `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_notice`, until both are green. Only then `engine_notice_real`, with the three frozen `_real` targets as command case 48 says: a time limit of ten minutes at least, no interruption, `pgrep -fl "pero wrapper"` afterwards. Then `scripts/check.sh`.
- **For the code reviewer.** No fault is seeded against the real target. A fault is tried against the unit tests and `engine_notice` only. The real target runs on the tree as the developer left it, after the in-process targets are green on it. What the two real cases catch is known from the table of the author, nine of eleven, and the other two are caught in the test process.
- **For the next step 2a of an engine task.** A stand-in runs the in-process target first, and the real target after it is green.

Case 28 cannot tell a `PERO_WORKFLOW` that is not set from an empty one, and that is enough. XV1 and XV3 are statements about `StepLaunch::env`, and the first form of case 5 and case 6 compare that map exactly, with the key and the empty text. That a variable of the launch reaches the process is what case 27 shows for a set one; how an empty one reaches it is the part of the launcher and the wrapper and no statement of this specification. `R_SRC` stays as it is.

### D. The approval, the freeze, and task 203

Nothing in the account of the author changes the approval. One thing that design review 1 listed as verified by nobody is now shown: the cases 27 and 28 pass with a real wrapper, against the stand-in of the author on macOS and on Linux and against the prototype of the designer on macOS.

**The tests may be frozen after this change, and I need not see the result again when the four points below hold.**

The change, made by the acceptance test author:

- In `tests/acceptance/tests/engine_notice/start.rs`, two tests are added: `case_20_form_2_the_entropy_wraps` and `case_21_form_2_fifteen_taken_ids_leave_the_sixteenth`, with the start, the action and the expectations of B.3 and B.2. An id is made with `RunId::new`, not from a text. No existing test changes, and its name stays.
- In `notes.md`: the two tests in the table of the cases 20 and 21, the count of 56, and the result of the author's run.

What the main session checks with git:

1. `git diff --stat d36f88a HEAD -- tests/acceptance` names one file, `tests/acceptance/tests/engine_notice/start.rs`.
2. In that diff no line is removed, except a `use` line at the head of the file that comes back with more names in it.
3. The file holds the two new names, each once, under `#[tokio::test(flavor = "local")]`.
4. `notes.md` says that `engine_notice` has 56 tests, that all 56 passed against the stand-in, and that the faults “15 tries” and “the entropy added without wrapping” now fail the new tests. Those runs are in the test process only.

If the author finds that one of the two forms cannot be written as given, the question comes back to me.

**Task 203.** Nothing in the tests is touched by what 203 added. They name no member of `Engine`, build it with `Engine::new`, `with_gate` and `with_history` only, and their stand-ins implement `StepLauncher` and `HistoryStore` and use the frozen gate; the three trait methods of 203 have default bodies, and main changes no file of the harness and no frozen support file. Shown by a run: on the tree of main at 5f5a608, with the committed test folders copied in unchanged, 54 and 2 tests pass, and the lint and the format check of the acceptance crate are clean.

What 203 touches is the code of the developer, as F1 said. On that tree the engine crate with the pattern of section 7 fails with one error, E0027 “pattern does not mention field `held`”. 203 is on main, so the second of the two tasks is 206: its developer updates the branch from main before the first line of code, names `held` in the pattern of `notify_failed` as `held: _`, and names it in the struct literal of unit case 36. The first line of the `impl` block stays as section 4.2 has it until 205 is on main.

### What was run for this ruling

On macOS only, offline and locked, in two scratch copies, with a build folder of my own that is cleared again.

In a copy of the tracked tree at d36f88a, with the prototype of the designer in its five-parameter form. The prototype lacked three items of 4.2, which I added to my copy from the code block of the specification: `NoticeCommand::new`, `NoticeReport::new`, and `PartialEq` with `Eq` on `Notice`.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone: 1 passed.
- `cargo test -p pero-engine --lib`: 77 passed.
- `cargo test -p pero-acceptance --test engine_notice`: 54 passed, twice, once with one test at a time.
- After those were green: `cargo test -p pero-acceptance --test engine_notice_real`, with a limit of ten minutes and not interrupted: 2 passed. `pgrep -fl "pero wrapper"` before and after: nothing.
- My two probe forms of B, in the test process only: results as B says. The fault run with fifteen tries ended its one failing test on the watchdog of the harness, after 60 s.

In a copy of the tracked tree of main at 5f5a608, with the two committed test folders and the same prototype:

- `cargo check -p pero-engine` with the pattern of section 7: the one error E0027 for `held`.
- With `held: _` in the pattern: `case_67` 1 passed; `cargo test -p pero-engine --lib` 98 passed; `engine_notice` 54 passed; then `engine_notice_real` 2 passed, and no wrapper was left.
- `cargo clippy -p pero-acceptance --all-targets -- -D warnings` and `cargo fmt --all --check`: clean.

Not run by me: anything on Linux, where the author ran both targets; `scripts/check.sh`; the whole acceptance crate; any unit case of the task, because none is written.

Verified by nobody: the two new forms as the author will write them, though my probes show that their rows are right; anything against the product, which does not exist yet.

### Left on disk after the ruling

All below `target/dr1-206/`, ignored by git, removable only with `rm`: the second and the third scratch copy `tree2` and `tree3`, the file `main-5f5a608.tar` from which the third was unpacked, and the logs of the runs above in `logs`. The build folder was cleared with `cargo clean`. I wrote nothing into `target/acc-206/` and `target/design1-206/`.
