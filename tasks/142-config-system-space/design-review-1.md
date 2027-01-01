Verdict: approved

# 142-config-system-space: design review 1

Reviewed: `tasks/142-config-system-space/spec.md` and `test-cases.md` at 0474616 (design iteration 1), the section `## 142-config-system-space` of `docs/open-questions.md`, and `notes.md`. Read against: the concept (“Layout on disk and configuration”, “Spaces and sources”, “Space inheritance”, “Cleanup and retention”, “Notifications”, “Time zones”, “Access”, “Access to spaces”, “Secrets”), `CLAUDE.md`, section 8 of `tasks/231-ops-system-space/spec.md` (R1 to R8) with its sections 5 and 7, the specifications of 131, 132, 133, 140, 221, 016 and 027, the specification of 202 on its branch, and the merged code of `pero-config`, `pero-access`, `pero-preflight`, `pero-engine`, `pero-ops`, the contracts and the acceptance harness.

No P0, P1 or P2 finding is open. Nine P3 findings follow; none blocks. One row of the board must gain a line (300); three more texts are offered.

## 1. Findings

### P0, P1, P2

None.

### P3 (backlog)

- **F1 (P3). Case 30 names the wrong line of the snippet of 133.** `test-cases.md`, case 30: `MAP(x)` is “the conversion of 133, section 10, without its last line”. The last line of that snippet is `AccessMap::new(administrators, grants)`; the line that is meant is the one in front of it, `grants.insert(system, Grants::new())`. Reference: specification X2 (“with nothing added by hand”), which has it right, and case 32, which only holds with that reading; `CLAUDE.md`, “Tests” (the tests are written from the approved specification). Resolved by the reading of section 4 of this review; a later edit of the document may say “without the line that inserts the system space”.
- **F2 (P3). One case starts a process, not two.** Specification T4 and section 11, and the table of kinds of `test-cases.md`, speak of two cases with a real `pero wrapper`. Case 36 expects `StartRunError::UnknownSpace` and that nothing was started; only case 37 starts a wrapper. Reference: X5, T4; `CLAUDE.md`, “Tests and time”. Wording only; command case 50 stays as it is.
- **F3 (P3). The search of 027 is not named for the new target.** T4 and reading case 46 say that no file of the target builds a `Command` or names a path of the binary, but not that it holds none of the four texts `pero_exe`, `get_program`, `get_envs` and `current_exe`, as 231 says of its target (its T3). The new target uses the launcher of the harness and carries the variable `PERO_EXE`, which is no hit because the search tells upper case from lower case. Reference: `tasks/027-harness-exe-callers/spec.md` (the freeze check); `CLAUDE.md`, “Tests” (“The freeze is checked, not assumed”). Resolved by the reading of section 4 and the text offered for row 142.
- **F4 (P3). The log line for a refused addition should say what follows from it.** Specification, section 6, step 5: “one log line at the level error with the chain”. After an `Err` the daemon has no system space at all: no caller sees the space, administrators included, the engine answers `UnknownSpace` for it (X5), `ensure_built_in` is skipped, and a `system/prune` that an earlier start wrote cannot be started. 231 words its own error lines with the consequence (“no cleanup runs until …”, its section 7, step 7). Reference: 231, D15; concept, “Cleanup and retention”. A requirement on 300, not on this task: it is in the text for row 300.
- **F5 (P3). Two merged comments of `Config` will no longer be exact, in a file that L3 does not open.** `crates/pero-config/src/load.rs`: the comment of `Config::vars` says “the variables that every space has”, and the one of `Config::schedules_on` “in a space that does not say”. For the system space neither holds (V2, V6). L3 limits the task to three files and L5 lists three comments and the crate documentation, so these two stay. Reference: L3, L5; section 5.2 (the paragraph on Q2, Q7, Q8 and Q10 of 131). Acceptable as designed, because the new paragraph of the crate documentation says where each value of the system space comes from; the code reviewer decides under reading case 44 whether a comment-only change of `src/load.rs` is worth a line in the notes as a follow-up. 138 does not touch that file.
- **F6 (P3). The list of a refused command has a wider type than its values.** Section 4: `SystemSpaceError::Command.list` is a `pero_contracts::state::CommandList`, which also has `OnSuccess`, `OnFailure` and `Always`; only the two notification lists can come. Reference: D18; `CLAUDE.md`, “Contracts” and “Dependencies”. Accepted: the field comment names the two values, the text form (`notify_failed`, `notify_recovered`) is the one of the contracts, and the other way is one more enum for two values. No change asked.
- **F7 (P3). The letter A numbers two lists.** Section 5.1 has the statements A1 to A7 and section 12 the assumptions A1 to A7; `REFUSED` of `test-cases.md` cites “A5” (the statement), the open questions cite “A5” (the assumption on a reload). Reference: specification, sections 5.1 and 12. A document that cites one of them says which list it means, as this review does.
- **F8 (P3). The section of the open questions stands in the middle of the file.** `docs/open-questions.md`: the section of 142 was placed behind the one of 231 and not at the end; the section says so and why. Reference: `CLAUDE.md`, “Source of truth”; the role rule (“append”). The design commit adds 19 lines and removes none, the file merges by union, and the trial merge with main is clean. No change asked.
- **F9 (P3). The elliptical end of case 34.** “The report of `TargetSpace::of(&FC, space).environment(names.as_ref(), None)` is equal” means: `check_file` of the same text with that environment returns a report equal to the first. Reference: X3, X4. Resolved by the reading of section 4.

## 2. The ten points of the main session

1. **Concept and design rules: followed.**
   - Settings order. The system space has no parent and no file of its own, so its values are fixed ones, values of the `Config` (apps root, zone, pools) and the three values that the daemon passes. Where it departs from “the main file gives every space its default” (`schedules_on` fixed to `true`; `[vars]` without the names of the daemon; no default command that names a secret), the departure is a decision of the approved design of 231 (R4, R6, R7; its D12, D18, A2, A3), which this task carries out and does not reopen. Section 5.2 names the four statements of 131 (Q2, Q7, Q8, Q10) that do not describe this space. The merged readers that I read, the engine, the preflight check with apply, the secret provider and the access map, call the methods of `Space` and do not build a value of a space from the `Config` themselves, except `path`, which is no value of a space.
   - API-managed space. `managed_by()` is `Api`, `folder()` is `None`, and `add_system` writes nothing and reads no file (L2). Only the daemon writes workflow files of the space, in the data root, through the store (231).
   - Hooks and notifications. `SystemValues` carries the two notification lists and no hook; nothing of a hook becomes a space default.
   - Secrets. The space has no secrets file and no parent. The error texts hold keys, values of variables and working directories, never a secret value; a secret appears as a name only.
   - The data root. The task writes nowhere.
   - Code rules. Typed errors with `thiserror`, not `#[non_exhaustive]`, causes as `#[source]`, texts in lower case without a full stop (my probe compared every text of case 2); no panic path (C10, L2); no new dependency; one crate.
   - Nothing of the second or third wave is built. The backup of `docs/later.md` would be one more workflow of the same space and needs nothing here.
2. **R1 to R8: all met, nothing decided otherwise.** R1: D1, D3, D6, C5 to C7, N1. R2: A2. R3: V1, N2. R4: V2. R5: V3 to V5. R6: V6. R7: V7. R8: X1. More than R1 asks, in four places, each harmless with the values of 231: the check of the form of a command (D7, C8), the question about the zone (D8, C4), the refusal of every other name (D2, C2) and of a second call (D9, C3). The command check is no rule about which commands the space is given, which 231 keeps for itself: it is the form that `Config::load` gives every command of the configuration (131, K6; I compared C8 with `hook` in `crates/pero-config/src/tables.rs`: the same four refusals in the same order, and secrets that come twice pass in both). No value of the system space is decided here that 231 or the concept decided otherwise.
3. **Access: true, with no change in `pero-access`.** Read in `crates/pero-access/src/map.rs`: a space with empty `Grants` gives the level `administrator` to a subject of `[administrators]` and to an owner (`Identity::owner`); every other identity has no level there, so a check that names the space answers `AuthorizationError::NotVisible`, at the level `reader` too, and a check that names no space does not list it. A member or a reader of another space can neither see nor name `system` (cases 30 to 32 hold it; the map built from `all()` equals the map of 133 with the hand insertion). One limit is not new and is not of this task: every step runs as the user of the daemon, who is an owner on the socket (140, section 12), so a step of any space can reach `system` through the API. It is in section 5.
4. **“An `Err` is logged and the start goes on”: the right rule.** With a configuration that `Config::load` and `Spaces::load` accepted, and the values of 231, no variant can come back:
   - `NotSystem`: the name is built from the constant.
   - `AlreadyAdded`: the value of `Spaces::load` never holds the name (131, D11), and 300 calls once.
   - `UnknownTimeZone`: `Spaces::load` asked the same question of the same text a moment earlier, with the same private function.
   - `VarKey`, `VarTwice`, `VarValue`: the pairs of `system_vars` pass (231, V2 and V4; read in `crates/pero-ops/src/system.rs`); when `system_vars` refuses, the daemon passes no pair.
   - `Command`: `system_notify` returns commands of a loaded configuration unchanged (131, K6).
   So an `Err` is a fault of the program, never of a configuration. Refusing the start would contradict 231, D15, and would turn a fault of the cleanup into an outage of every workflow. The daemon is not silent, it writes an error line at every start, but nothing else shows it: the space does not exist for anybody. That is F4, and the line for row 300 asks for the consequence in the log line. The branch cannot be reached by a test of 300, so its code reviewer reads it (section 11 of the specification says the same).
5. **A2 and A3: both sound.** A2: see point 2; a command that names a secret is stored as passed and then leads to a finding of the preflight check, not to a crash, and the rule about such commands stays in 231 alone. The check is what lets 202 keep its sentence that no loaded space gives a command without a timeout. A3: at most one question to `jiff` about a text that the load just asked about; `UTC` is never looked up; the texts `Mars/Olympus` and `Etc/Unknown` are already pinned for the same function by the frozen target `config_spaces`, which is green on Linux.
6. **A half-added space is told from none.** `Spaces` and `Space` derive their equality over every member, `Spaces` gains no member (section 8, L3), and every refusal of the test cases goes through `REFUSED`, which compares the whole clone with the original. I checked it with a seeded fault in my scratch copy: the space inserted in front of the checks of the variables and the commands, and filled in afterwards. Two of my seven probe tests then fail at that comparison, the ones of the cases 20, 22, 23 and 25; with the prototype as designed all seven pass. A replacement on a second call is caught by case 16, a space under another name by case 17.
7. **The test cases can be written without the implementation.** Every acceptance case names its values; I checked the expectations that lean on other crates against their merged code (the order of the names in case 28, the `TargetSpace` of case 33, the three commands of case 34, the two findings and the one command of case 35, `UnknownSpace` in front of everything else in case 36). Only case 37 starts a process (F2). It is bounded: `RECORD` ends by itself with the code 0, as the program of the frozen target `ops_system_space` does, so no wrapper is left under the stopped clock, and the wait goes through `pero_acceptance::within`. It stays stable when 202 is merged: a run that ends `success` notifies nothing. Nothing that is only a reading case should be a test: L2 is also held by every case of `BASE`, whose apps root and data root do not exist, and by case 13 with an apps root elsewhere; the rest are diffs and comments.
8. **The board.** Section 3 has the texts. Row 300 must gain one line: it has the notes of 231 but nothing of section 6 and section 11 of this specification, and nothing says that the two notes of 133 and 221 are superseded. Rows 232, 235, 222, 202, 206, 211 and 212 need nothing: the specification asks nothing of them, and I found nothing that it should. Rows 210, 138 and 142 get an optional line each.
9. **Lightness: nothing else of weight.** One `Space` more in the `Spaces`, and through it one entry more in the secret provider and in the access map. At the start one binary search, at most one question to `jiff` that its own cache answers, and a few copies. No thread, task, timer, file handle or dependency.
10. **Size: one pull request.** About 230 lines of product code in three files of one crate, about 150 lines of unit tests, the documentation of L5 and one acceptance target of 37 cases. No split.

Also checked, beside the ten points:

- **The merged parts and the tasks in work.** Nothing of 131 and 133 changes: `Spaces::load`, the reserved name and every error type stay, and the frozen cases that pin the refusal pin the load. 138 meets this task in `src/lib.rs` alone. 202, in publish, reads the two lists as for every space.
- **Assumptions.** A1 to A7 are in `docs/open-questions.md`; none contradicts the concept, and none is for the person.
- **Linux.** I agree with the designer that no Linux fact decides anything: the new code asks nothing of the operating system, the one question to `jiff` is the one of `Spaces::load`, and the shape of the one real-process case is that of 231, which is green on Linux. I started no container.

## 3. For the board

Rows change on this word. Each text is one line.

**Row 300 (must be added).**

“From 142 design review 1: 300 does what section 6 of `tasks/142-config-system-space/spec.md` says; it fills in step 4 of section 7 of the 231 specification. Before the bind, reading only, in this order: `Config::load`; the name of the system space, built once; the values of 231 (`system_vars`, `system_notify`); `Spaces::load`; `Spaces::add_system` on the loaded value; and only then `EnvFileSecrets::new`, the access map by the conversion of 133 over `spaces.all()`, and the value that the engine, the scheduler and the API share. A provider or a map built in front of the addition does not know the space (142, X1 and X2). An `Err` of `add_system` does not refuse the start (231, D15): one log line at the level error with the chain of sources, which says that the daemon runs without its system space, that no caller sees the space and that no cleanup runs; `ensure_built_in` is then skipped. No configuration reaches that branch, so the code reviewer of 300 holds it by reading. Two earlier notes are superseded: the line that inserts the system space into the grants by hand (133, section 10) and the `TargetSpace` of the system space built by hand (221, its note for 231). It owes the cases of section 11 of the 142 specification, each under a daemon of a sandbox: `daemon_status` lists `system` for an administrator and for the owner, with `managed_by` equal to `api`, no parent, the zone and the pools of the daemon and `schedules_on` equal to `true`, and does not list it for a member of another space, whose command that names the space is answered `not_found`; with `PERO_DAEMON_SCHEDULES_ON=false` the workflow `system/prune` is due and a workflow of another space is not; an administrator applies, deletes, pauses and starts in `system` through the API, and a caller without a level there cannot; after a restart from another path of the executable the variable `PERO_EXE` of the space has the new value. 142 adds no dependency to this row.”

**Row 210 (optional, P3).**

“From 142 design review 1: the scheduler takes the schedule default and the zone of a space from `Space::schedules_on()` and `Space::timezone()` of every space of `Spaces::all()`, never from the `Config`: the built-in system space answers `true` also on a daemon whose setting `schedules_on` is `false` (142, V6; 231, R6), and it is one more space of `all()` with no special case.”

**Row 138 (optional, P3).**

“From 142 design review 1: 142 changes `src/spaces.rs`, `src/lib.rs` and the new `src/system.rs` of `pero-config` and none of the files of the link reading; the two tasks meet in `src/lib.rs` alone, where each has a module line and one paragraph at the end of the crate documentation. Whichever merges second takes main in and keeps both paragraphs (142, section 10).”

**Row 142 (optional, P3; F3).**

“From design review 1 (F3): the freeze check of this task also runs the search of 027 over `tests/acceptance/tests/config_system_space` for the four texts `pero_exe`, `get_program`, `get_envs` and `current_exe`, and it finds nothing; the search tells upper case from lower case, so the variable `PERO_EXE` is no hit. Only case 37 starts a process, through `pero_acceptance::launcher`.”

No row is added, and no row loses or gains a dependency.

## 4. Readings for step 2a

The acceptance test author writes from the specification as approved, with these four readings. None changes a statement.

1. Case 30 (F1): `MAP(x)` is the conversion of 133, section 10, without the line `grants.insert(system, Grants::new())`. It ends with `AccessMap::new(administrators, grants)`, which must be `Ok`.
2. Cases 36 and 37 (F2): case 36 starts no process and asserts that `P.args` does not exist; case 37 is the one case with a real `pero wrapper`.
3. The target (F3): no file of `tests/acceptance/tests/config_system_space/` holds the texts `pero_exe`, `get_program`, `get_envs` or `current_exe`. The program of the step is named as the cases name it (`P`, `program`).
4. Case 34 (F9): the last sentence asks for `check_file` of the same text with the environment `TargetSpace::of(&FC, space).environment(names.as_ref(), None)`, and for a report equal to the first.

## 5. For the person

No new decision is asked. Three things are worth an eye:

- **Carried from 231, already before the person.** Schedules are on in the system space also when the daemon's setting `schedules_on` is `false` (231, A2). The system space has no secrets and no space file, so a default notification command of the main file that names a secret does not reach it (231, A3). This task builds both as 231 has them (its A6); another answer changes a value of section 5.2 of the specification and not the shape of the call.
- **Who reaches the system space.** The concept says “Only an administrator can see and change the system space”. By the merged rule of 140 the owners of the daemon, its own user and the user with the id 0, have the level `administrator` everywhere, so they reach it too; and because every step runs as the user of the daemon, a step of any space can reach `system` through the API (140, section 12, a known limit of the first version). Nothing of this task changes that, and nothing of it could.
- **A daemon without its system space.** If `add_system` ever answers with an error, which no configuration can cause, the daemon starts and runs every other workflow, but it has no system space and no cleanup, and says so only in its log at every start (231, D15). The line for row 300 asks that the log line says it plainly.

## 6. What was run and what was not

On macOS, in a scratch copy of the tracked tree under `target/dr1-142/copy/`, with the three prototype files of the designer copied in and a build folder of my own:

- A probe of seven tests of my own against the public interface, `crates/pero-config/tests/dr1_probe.rs` of the scratch copy: the surface and the bounds of case 1; every text and chain of case 2, compared with the words of `test-cases.md`; the place of the space among the names of case 4; the second configuration of case 13; the order of the checks of the cases 16 to 18, with `Mars/Olympus` and `Etc/Unknown`; the keys, the six control characters and the order of the cases 20, 22 and 23; the six parts of case 25. Seven passed. The cases 1 and 2 are the two that the prototype of the designer had no twin for.
- The same probe against the seeded fault of point 6: two failed at the comparison of `REFUSED`, five passed, as expected.
- 55 GiB were free before the first build. Both runs built the crate `pero-config` alone, the second one only the changed file. The build folder is cleared with `cargo clean` (332.8 MiB).

Read and not run again: the two logs of the designer's prototype (seven and three tests passed).

Not run: the acceptance crate; `cargo test -p pero-acceptance --test ops_wire_prune case_67`; `scripts/check.sh`; anything on Linux, and no container; no daemon and no `pero` process of any kind. The folder `.pero` in the home folder did not exist at the start and does not exist at the end.

Not verified by anybody: the design on Linux; case 37 with a real wrapper on Linux; what 300 builds from section 6.

## 7. Left on disk

`target/dr1-142/` in the worktree, about 32 MB, ignored by git: the scratch copy `copy/` (the tree at 0474616, the three prototype files of the designer, of which `src/spaces.rs` holds my seeded fault under a comment that says so, and my probe), two copies of the board, two lists of lines and two logs. It can only be removed with `rm`, so it stays. I did not record it in `notes.md`, because this session changes no file but this one. Nothing of `target/design1-142/` was changed.

## Ruling on the acceptance tests (step 2a)

Ruling: the tests stand

Asked by the main session before the freeze. Read: the eleven files of `tests/acceptance/tests/config_system_space/` at 2a5b459 (37 tests, one for each acceptance case) and the section “Acceptance tests” of `notes.md`. The sections above are unchanged. No change is asked of the acceptance test author.

### 1. The assertions that go beyond the words of a case

For each one: does a statement of the approved specification require exactly this result, so that every correct implementation passes?

| Case | What the test asserts beyond the words of the case | The statement that requires exactly this | Ruling |
| --- | --- | --- | --- |
| 24 | One call more for each of `E1` to `E5`: two valid commands in `notify_failed`, `HOOK("ok")` and `Ei` in `notify_recovered`; expected `Command` with `NotifyRecovered`, the place 1 and the source of `Ei` | C1 (the commands of `notify_failed` in their order, then those of `notify_recovered` in their order, and the first failure is returned); C8 (“with its list and its place in that list”, and the source); section 4 (“A place is counted from 0”, and the comment of the member: “The place of the command in its list”) | Stands |
| 2 | The chain of every `Command` value is its text, a colon, a space and the text of its source; a value without a source, and each `SystemCommandError`, has a chain equal to its text | Section 4: the members marked `#[source]` are those of `VarKey` and `Command` and no other, and the texts are given there; L1 (“The types have the derives of section 4”); C9; `CHAIN` of the conventions | Stands |
| 10 | The one recovered command member by member | V7 (“each equal in its four members”) | Stands |
| 12 | `db` of `team` is `Pool { owner: Space(team), limit: 2 }` | The case names that value itself; A3 (the spaces of the load are unchanged); 131, Q9. It is a fact of the fixture and does not pass through the new code | Stands |
| 14 | The pair that `d` lacks is `A` | An assertion about `VALUES` of the test itself (“`VALUES` without its last pair”); it asks nothing of the code | Stands |
| 17 | After each refusal `system` is absent and the spaces are three | A5; C2 (“No space of that name is added or changed”) | Stands |
| 18 | `timezone()` of the configuration is the zone of the case | C4 (the error carries the text `config.timezone()`, and the case expects `z`); 131, K2 (the text is taken exactly as it is written, and `Config::load` does not ask whether the zone exists). A fact of the fixture, independent of the new code | Stands |
| 23 (c), 25 (f) | The whole `VarKey` value, with the error of `VarName::new("bad")` | C5 (“with the place of the pair and the error of `VarName::new` for that key”); C1 | Stands |
| 33 | `path` is the `bin` folder of the fixture, a colon and the step path of the harness | X3 (`path` equal to `config.path()`); the definition of `FC` (`PERO_DAEMON_PATH`); 130, V3 (a text is taken as it is). Independent of the new code | Stands |
| 34 | `notify_failed()` of the space is the one command `tell failed`, and `PRUNE_EXTRA` is no variable of it | V7 and V2 with `DVALUES`; the last sentences of X4; the sentence of the case that begins with “So”; 231, W10 and V7 | Stands |
| 35 | Only the step keys of the commands are compared | Not more than the case but the same: “One command, the step `prune`” (X4). The case names no working directory | Stands |

A few more assertions are not in the list of the notes and are of the same kind; each is required too: case 16 asks that the zone is still `Europe/Berlin` and the spaces still four after each refused call (A5, A6); case 7 asks for `name()` (V1); the cases 20, 22 and 26 ask for the stored value of the longest key, for three entries and for an empty `notify_recovered()` (V2, V7); case 30 asks that the entry of `system` in the map is `Grants::new()` (X2: “with no grant”); the cases 20 and 22 ask of a chain or a text also the lower-case start and no full stop at the end (C9, with the texts of section 4).

### 2. Behaviour that the specification leaves open

None of the 37 tests fixes any. What I read them for:

- The order of the checks: every order that a test relies on is one of C1 (the name in front of the presence, the presence in front of the zone, the zone in front of the variables, key then new then value for each pair in the order of the pairs, the variables in front of the commands, `notify_failed` in front of `notify_recovered`). No test relies on an order that C1 does not give.
- Texts: only the texts of section 4. No `Debug` text is compared, and the findings of case 35 are told by the name they hold, not by their wording.
- Where the code stands and what is visible (section 7, L4): the target names public items only.
- Values of the other spaces: each follows from 131 and the fixture (`ops` with `REGION`, the pools `db` and `net`, the command `tell main`, its folder).
- Working directories: case 34 as X4 says (“each in the apps root”); case 35 none.
- Time: no test waits for time; every wait goes through `pero_acceptance::within`, and the script of case 37 ends by itself.

One dependence on merged code outside this task, which is no choice of the developer: case 2 compares the chain of the `VarKey` value with its text, a colon, a space and `to_string()` of the error of `VarName::new("bad")`. That holds because `EnvNameError` of the contracts has no source. No change is asked.

### 3. Expected values and merged code

No expected value looks taken from implementation code. Each one is written in `test-cases.md` or the specification, or is computed when the test runs by a public call that the case names (`VarName::new(k)`, `FC.path()`, `system_vars`, `system_notify`, `PRUNE_WORKFLOW_YAML`), or is the public shape of a merged type that the case names (`CheckedCommand`, `StepKey::Entry`, `IgnoredFolder`, `Pool`, `Ensured::Created`).

The private lines of `crates/pero-config/src/` that the author read for the stand-in (the members of `Spaces` and of `Space`, the zone function, the pool builder) show in no test. They are merged code of 131 and 133; the code of this task does not exist yet, and a stand-in that builds a `Space` cannot be written without them. The reading was kept to that and is recorded in the notes. I accept it.

### What I ran for this ruling

A stand-in written by the author of the tests shares his reading, so I ran the tests against a second implementation that he did not open: the prototype of the designer, written before the tests.

- A scratch copy of the tree at 2a5b459 under `target/dr1-142/copy2/`, with the three prototype files of the designer copied in. Compared with the tracked `crates/pero-config/src`, it differs by 230 added lines in those three files and by nothing else. 96 GiB were free in front of the build.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-acceptance --test config_system_space`: 37 passed, none failed, twice (11.66 s the first time, 0.43 s the second).
- With one fault seeded into that prototype, the place of a recovered command counted over both lists: 36 passed, and case 24 failed at its added call. So a second correct implementation passes the added call, and without it this fault passes every test.
- The build folder is cleared with `cargo clean` (1.3 GiB). No process of that build folder is left, and the folder `.pero` in the home folder does not exist.

All of it on macOS. Not run: anything on Linux, `scripts/check.sh`, and the tests against the tracked tree, which cannot compile them until development.

### Notes that do not block (P3)

- The words of case 24 in `test-cases.md` do not have the added call. This section is its record; a later edit of that document may add the call, and nothing changes now.
- Left under `target/dr1-142/` by this ruling, ignored by git and removable only with `rm`: the scratch copy `copy2/`, whose `crates/pero-config/src/spaces.rs` holds the seeded fault under a comment that says so, and four logs.
