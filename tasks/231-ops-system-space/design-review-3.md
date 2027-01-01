Verdict: approved

# Design review 3 of 231-ops-system-space

Reviewed: `tasks/231-ops-system-space/spec.md`, `test-cases.md`, `prune.yaml`, `notes.md` and the section `## 231-ops-system-space` of `docs/open-questions.md` at the head `8a442a0` (“Resolve design review 2 of 231-ops-system-space”), which lies on top of `design-review-2.md` at `5e2ce43`. Main is `e354354`; the branch is 6 commits behind it (159, 035, 037, 036, 201 and 027).

This is the third and last design review that the process allows. No P0, P1 or P2 finding is open. Four P3 points are listed for the backlog; none of them asks for a change before step 2a.

## 1. The findings of design review 2

- **N1 (P2), closed.** Case 60 could not pass, because its call handed `PERO_VAR_BUCKET=s3://b` to `PruneSandbox`, whose check `text` refuses a value with a `/` that is no path of the sandbox. Read again against `PruneCall::checked` of `tests/acceptance/src/prune.rs` (the function begins at line 757 on the branch; on main the file differs by a module comment of 027 alone, and no check changed):
  - `link`: below the folder of the sandbox lie only what `PruneSandbox::new()` makes and the empty folder `data` of the test. `S.below("bin/pero")` builds a path and creates nothing. The main file of case 60 lies in a `TempDir` of the test, outside that folder. Passes.
  - `front`: nothing stands in front of the word `prune`. Passes.
  - `text`: the one argument is `--step`. The values are `S.below("bin/pero")` and the text of `S.data_root()`, both paths of the sandbox, and the plain words `30d`, `90d`, `100` (case 30) and `backups`, `m`, `kept`, `eu` (case 60). `BUCKET` of `VARS_TEXT` is now `backups`. Passes.
  - `name`: the nine names are `PERO_VAR_` in front of `PERO_EXE`, `PRUNE_DATA_ROOT`, `PRUNE_KEEP_LOGS`, `PRUNE_KEEP_RUNS`, `PRUNE_MAX_SIZE_MB`, `BUCKET`, `MY_PRUNE_X`, `PRUNES` and `REGION`: upper-case letters, digits and `_`, none begins with a digit, none is `PERO_TEST_CLOCK`. Passes.
  - `home`: the calls use `.without_home()` and set no pair named `HOME`. Passes.
  - `root`: a call with `--step` has `PERO_VAR_PRUNE_DATA_ROOT` with a path of the sandbox; the value is the text of `S.data_root()`, which `Config::load` keeps as given. Passes.
  - `config`: the calls name no configuration file, neither with `--config` nor with `PERO_CONFIG`. Passes.
  - Case 52 expects the pair (`BUCKET`, `backups`), from the same text. Case 51 is unchanged and keeps `s3://b` in the test process, where no sandbox sees it, so “a value with a `/` is passed on unchanged” is still held.
  - **The second trap.** `PruneSandbox::write_config` panics when its lines hold a `/` or a `\` (lines 472 to 477), and `VARS_TEXT` has two such lines on purpose (`/bin/false` and `/`). Case 60 now says how its main file is made: with `std::fs::write` into a `tempfile::TempDir` of the test, given to `Config::load` alone. No call names the file, so no check looks at it, and T1 of the specification holds (a temporary folder of the test). The case still can fail: a `PRUNE_KEEP_RUNS` of the main file that reached the step shows in the `rules:` line, a `PRUNE_EXTRA` that reached it makes the command refuse, and a `/bin/false` or `/` that won is refused by the sandbox before any start.
- **N2 (P3), closed.** Section 7 says at its second daemon case (no apps root, no `system/prune`) that this is the case that holds the wiring of the gate and that 300 does not drop it; a second case of the same form is left to the design of 300.
- **N3 (P3), closed.** Section 7 has a note for 300, marked as no statement of this task: the default failed notification of the system space on `Refused`, once 202 offers a notification without a run, with its two limits.
- **N4 (P3), closed.** A3 names the default command without a secret whose `workdir` starts with `./`, in section 14 of the specification and in `docs/open-questions.md`, with the consequence in plain words.

The findings F1 to F8 of design review 1 were closed in iteration 2, and nothing of this revision reopens one.

## 2. Whether anything else changed

`git diff --stat 5e2ce43 8a442a0` names four files: `docs/open-questions.md` (6 lines), `tasks/231-ops-system-space/notes.md` (96 added), `spec.md` (20) and `test-cases.md` (22). `prune.yaml` is unchanged: 566 bytes, SHA-256 `70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba`, the hash of section 4.

The whole diff was read. Beyond N1 to N4 it changes two things, both as the designer reports: section 15 of the specification and A13 now say what ran in iteration 3, and the opening lines name the iteration. No decision, no statement, no interface of section 5 and no line of section 8 changed. No case was added or removed: 62 cases, 41 of them acceptance cases.

## 3. The statement on the prototype

The statement is that the eight acceptance cases with a real process (25 to 29, 30, 31 and 60) passed as they are written. It is true to the outputs, within the limits below.

- `target/design3-231/proto-3.txt`: the whole target `ops_system_space`, 9 passed and 0 failed: the eight cases and one test that shows the refusal of `s3://b`.
- `target/design3-231/proto-1.txt`: the cases 30, 31 and 60 with the call that the sandbox started and its output. The exit code is 0, standard error is empty, the first line names the data root and the moment `2027-03-20T03:00:00.000Z`, and the `rules:` lines are those of the cases. The refusal reads `text: the value "s3://b" of the variable "PERO_VAR_BUCKET" is neither a plain word nor a path of the sandbox`, as design review 2 said it would.
- `target/design3-231/proto-2.txt`: the cases 25 to 29 with the step states. Case 27 has one attempt with the exit code 1; case 28 has two findings, for `PERO_EXE` and `PRUNE_DATA_ROOT`, and one attempt with the exit code 127; case 29 has one attempt with the reason `Timeout` that ended one second after 3 hours.
- The two test files of the prototype were read against the cases (`target/design3-231/copy/tests/acceptance/tests/ops_system_space/`). They do what the cases say: the main file of case 60 is written with `std::fs::write` in a `TempDir` of its own, the three calls use `.without_home()` and `.unchanged()`, case 28 looks at the call with the real check first, and case 29 moves the clock file alone.
- The copy differs from the worktree in the prototype of `pero-ops` and in the new target, and in nothing else (`diff -rq` over `crates` and over `tests/acceptance`). The manifest of the acceptance crate is the same, and the embedded definition of the prototype has the hash of section 4.

The limits, which the notes name but for the first:

- The copy is a copy of the branch, so it has neither 201 (retries) nor 027. By reading this changes no case. On main a failed attempt is retried only while the step has an attempt left, the built-in definition has no `retries` and no `defaults`, and `Workflow::step_settings` gives such a step one attempt (`crates/pero-contracts/src/workflow/definition.rs`, lines 118 to 121). So “exactly one attempt” of the cases 27, 28 and 29 holds on main, and the cases 1 and 2 fail first if the definition ever gets `retries`. `crates/pero-engine/src/lib.rs` exports one function more on main and nothing less, and `tests/acceptance/tests/engine_core_real/` is the same on main, where it is green, so the fixture that the cases 25 to 29 copy builds and runs against the engine of main.
- macOS alone. Nothing ran on Linux.
- The tests of the prototype are shorter than the acceptance tests will be and use `unwrap`.
- The acceptance cases in the test process rest on the prototype of iteration 2 and on reading; case 58 (c) never ran as one call.

## 4. New findings

All are P3 and go to the backlog.

- **R1 (P3).** `spec.md`, opening, the sentence on the row of the board: it says that 027 is “in design”. 027 is merged (`e354354`). `CLAUDE.md`, “Tests”, has the acceptance tests written from the approved specification, and section 12 of `tasks/027-harness-exe-callers/spec.md` says that the tests of 231 are written after that merge; the stale word could make the author wait. Section 6 below says it in its place.
- **R2 (P3).** `docs/open-questions.md`, A9: for the third kind of finding it names a program that is not in the `PATH` of steps and a working directory that is not found. It does not name the working directory that starts with `./`, which A3 now names and sends to A9, and which section 3 of the specification has under the third configuration. One clause would make the two entries agree.
- **R3 (P3).** `docs/open-questions.md` files the hour of the cleanup (A7) under “for information”, while its own text says that the hour is free to choose only until the first release, because an upgrade never replaces the definition (A4). The report to the person should carry it as a choice with that date, and not as a note.
- **R4 (P3).** Section 15 of the specification and A13 do not say on which base the prototype ran. It was the branch, before 201 and 027. Section 3 above settles it by reading; the integration run of this task is the first run of the eight cases against the engine with retries.

## 5. The wording for the person

- **A3** is right. It says which keys and which commands the system space leaves out and why, what a failed cleanup then looks like, and since this iteration the command with a `./` working directory: taken, never passing for the built-in workflow, and the daemon without a cleanup workflow until the command is changed. The four choices and their costs are stated.
- **A8** is right. It says where the step runs, that the folder has to exist, that `pero install` creates it, and what a daemon started by hand without the folder does and says.
- **A9** is right as a question and not as an assumption: the design needs no exception to the rule “a workflow version that fails the preflight check is never accepted”, and the entry says what the other answer would cost, a sentence in `CLAUDE.md` and a change through specification review. R2 is the one gap.
- **The hour (A7)** is right in its text: 04:30 in the zone of the daemon, UTC by default, outside the hours in which clocks change. R3 is about where it is filed.
- The section marks five entries for the person: A2, A3, A4, A8 and the question A9. None has to be answered before development.

## 6. For the acceptance test author

What the specification does not say in one place.

**The state of main.**

- 027 is merged: `pero_exe` is private to the harness library. The opening of the specification still says “in design”. The branch is behind main and has neither 027 nor 201; the target is the same on both, because it names nothing that they changed.
- No file of the target holds the texts `pero_exe`, `get_program`, `get_envs` or `current_exe`, also not in the name of a test, a local or a comment. The search tells upper case from lower case, so `PERO_EXE` and `pero_ops::PERO_EXE_VAR` pass. No case needs the path of the real executable, and no file of the target builds a `Command`.
- With 201 a failed attempt can be retried. The built-in definition has one attempt, so the cases 27, 28 and 29 see exactly one; no case waits for a retry.

**The target.**

- `tests/acceptance/tests/ops_system_space/`. `tests/acceptance/Cargo.toml` needs no change: the prototype built the target with the manifest as it is. No existing file below `tests/acceptance/` changes, and no file of the harness.
- `EXPECTED` of case 1 is the text of `tasks/231-ops-system-space/prune.yaml`, copied into the test as a constant.
- The checks `PASS`, `NEVER`, `REPORT` and `REAL` are closures of the test; `ensure_built_in` takes an `FnOnce`, so a check that counts its calls borrows a counter.
- In `EnsureError::Unreadable` and `EnsureError::NotAccepted` the member `source` is a box.
- Case 51 keeps `s3://b` in the test process. That value is never handed to a `PruneCall`.
- Case 58 (c) was run in two halves by the prototype of iteration 2 and never as one call. It is written as the case says. If it cannot be written against the public interface, that is a question for specification review and not a reason to bend the case.

**The cases 25 to 29.**

- The fixture of `engine_core_real` is private to its target: the new target brings a copy of what it needs.
- `Sandbox` has no function for its temporary folder. The existing fixture takes the parent of `apps_root()`, and the new one does the same. The fixture creates the apps root and the folder `ops` in the spaces root.
- The main file is empty. The space file `spaces.d/ops.toml` next to it holds the pairs of `system_vars` as its `[vars]`, as TOML text that the test writes; it is written before `Spaces::load`. For case 28 the space file is empty.
- The program is a script of the test, never the `pero` binary.
- Case 28: the call with the real check is looked at first (`Refused`, two findings, no accepted workflow), then the definition is written with `PASS`, then the run starts. The exit code of the attempt is only “not 0”: it was 127 with the `sh` of macOS, and the case does not pin it.
- Case 29: only the clock file of the sandbox moves, to `t0()` plus 3 hours and then by `pero_wrapper::GROUP_POLL` at every poll; the `ManualClock` of the engine stands still. The `sleep 25` of `HOLD` is no wait of the test: it bounds a process that a failing test leaves behind.

**The cases 30, 31 and 60.**

- `PruneSandbox::new()`, its clock set to `2027-03-20T03:00:00.000Z`, and its data root created by the test as an empty folder. The test writes nothing else below the folder of the sandbox.
- Every value handed to `PruneCall::env` is a plain word or a path of the sandbox; the sandbox panics before any start when one is not. The executable of these cases is `S.below("bin/pero")`, at which nothing is.
- The call is `.behind(&["--step"])`, the pairs, `.without_home()`, `.run().unchanged()`, and `S.started()` is 1 afterwards.
- The main file of case 60 is written with `std::fs::write` into a `TempDir` of the test and given to `Config::load` alone. `write_config` is not used: it panics on a line with a `/`.
- A wrong implementation fails case 60 by a panic of the sandbox (`refuses this call: text: …`), not by a wrong output. That is the intended failure.
- Only the lines that a case names are compared. The other lines of the output differ between the systems.
- These three cases use a data root without a marker. 235 will change them through specification review; no marker is written now.

**The rules.**

- Before the first whole check on a tree, `cargo test -p pero-acceptance --test ops_wire_prune case_67` runs alone. Nobody starts a `pero` binary by hand with the word `prune`. `ls -d ~/.pero` before and after. No `rm`.
- The unit cases (32 to 38, 61, 62), the reading cases (39 to 44) and the command cases (45 to 50) are not the author’s.

## 7. For the board

No row is added. The rulings of design review 2 stand.

- **`231-ops-system-space`:** the design is approved in iteration 3, by this file. The next step is 2a. Its dependency on 027 for step 2a is met: 027 is merged as `e354354`. The task is not split.
- **`142-config-system-space`:** its condition, the approved design of 231, is met. Its input is section 8 of `tasks/231-ops-system-space/spec.md` at `8a442a0`, which has no changed line since design review 2. Dependencies as they are: 131 and 133.
- **`300-assembly`:** dependencies as ruled in design review 2 (142 and 232 among them). Its input, section 7 of the specification, has two notes more: the daemon case “no apps root, no `system/prune`” holds the wiring of the gate and is not dropped; and the default failed notification of the system space on a refused definition is possible once 202 offers a notification without a run. Neither is a new dependency.
- **`232-ops-install`** and **`235-ops-prune-root-marker`:** as ruled in design review 2. 235 depends on 231, because the cases 30, 31 and 60 use a data root without a marker.
- **A note for step 2a, and no row:** a trial merge of main into the branch is clean. Bringing main in before step 2a lets the author build against the harness without `pero_exe` and the engine with retries. It is not a condition: the target is the same either way.

## 8. For the person

The design of the built-in cleanup is approved. The daemon writes one workflow, `system/prune`, into its own data root when that workflow is missing, and never over a version that is there. It writes it only when the preflight check passes, so the rule of `CLAUDE.md` holds without an exception.

Nothing waits for you. These points are yours to decide when convenient; each is in `docs/open-questions.md`, section `231-ops-system-space`, with the choices:

- **A9.** Where the check finds something, the cleanup workflow is not written, and only the log of the daemon says so, at every start. That happens in three kinds of installations: nothing is at the apps root; the path of the daemon’s executable was refused; a default notification command cannot pass in the system space. If you want the workflow to be there always, and a broken environment to show as a failed run, that takes a sentence in `CLAUDE.md` and a change of this design.
- **A8.** The step runs in the apps root. `pero install` creates that folder. A daemon started by hand without it has no cleanup until the folder exists.
- **A3.** A default notification that needs a secret, the usual form of a message to a chat, does not report a failed cleanup: the system space has no secrets. A default notification whose working directory starts with `./` keeps the cleanup workflow from being written at all.
- **A2 and A4.** The cleanup runs also where schedules are off for the daemon; and an upgrade never replaces the built-in definition.
- **The hour (A7).** 04:30 in the zone of the daemon. It is free to choose only until the first release; later a new hour reaches new installations alone.

What is not shown yet: nothing of this ran on Linux, and no daemon ran it. The daemon side is built by 300 and by `142-config-system-space`.

## 9. What I ran and did not

Ran, all of it reading:

- `git log`, `git status`, `git diff` and `git diff --stat` between `5e2ce43`, `8a442a0` and `origin/main`; `git show` and `git grep` of files of `origin/main`.
- Read `tests/acceptance/src/prune.rs` (the seven checks and `write_config`), `crates/pero-contracts/src/workflow/definition.rs` (`step_settings`), the three outputs `proto-1.txt` to `proto-3.txt` and `case-67.txt` under `target/design3-231/`, and the two test files of the prototype.
- `diff -rq` between the worktree and the copy of the prototype, `shasum -a 256` of the two copies of `prune.yaml`, `du -sh` of the scratch folders of the designer.
- `ls -d ~/.pero` at the start and at the end: the folder does not exist.

Did not run: no build, no `cargo` command, no test, no prototype of my own, no `pero` process, no Docker. The nine tests of the prototype were not rerun: their outputs and sources gave no reason to doubt them.

Not verified:

- Anything on Linux.
- The eight cases against main with 201 and 027: by reading alone (section 3).
- The acceptance cases in the test process as written, case 58 (c) as one call among them.
- Sections 7 and 8, which 300 and `142-config-system-space` build.

## 10. Leftovers

- Nothing of mine. `target/dr3-231/` was not created.
- The scratch folders of the designer stay in the worktree, ignored by git: `target/design1-231/`, `target/design2-231/` and `target/design3-231/`, 27 MB each, their build output cleared. They go with the worktree.
