Verdict: changes requested

# Design review 1 of 231-ops-system-space

Reviewed: `tasks/231-ops-system-space/spec.md`, `test-cases.md`, `prune.yaml` and `notes.md` at the commit `89da1bb`, and the section `## 231-ops-system-space` of `docs/open-questions.md`. Main was read by ref at `07828a7`. The crates this design rests on (`pero-contracts`, `pero-state`, `pero-config`, `pero-ops`, `pero-preflight`, `pero-engine`) are the same on main as on the task branch.

One P1 and one P2 finding are open. Both are about what the design leaves to the installation. The two functions of `pero-ops`, their interface and their cases are sound, and nothing in the contracts or in the state store is missing.

## Findings

### F1 (P1). The built-in definition is accepted without the check where it fails layer 2

- Specification: D8, section 7 step 5, W3, A9.
- Rule: `CLAUDE.md`, design rules: “A workflow version that fails the preflight check is never accepted”. Concept, “Preflight check”: layer 2, and “pero apply runs the same layers 1 and 2 before it writes”. `CLAUDE.md`, “Source of truth”: an assumption is the simplest decision that does not contradict the concept.

What is wrong. A proof by tests is as strong as a check at the write for layer 1 only: layer 1 depends on the bytes alone, and case 2 runs `check_bytes` on the embedded bytes in every build. Layer 2 is a statement about one installation, and W3 holds it in an environment that the test builds by hand: an apps root that exists, both variables, no default notification. The environment that a daemon really gives the system space differs in three ways, and the design writes the definition in all three:

1. Nothing is at the apps root (D13, A8). That is the state of a daemon started by hand with the default roots, because nothing but `pero install` creates that folder.
2. The system space has no variables, because `system_vars` refused the path of the executable (section 7, step 2).
3. A default notification of the daemon names a secret, a program or a working directory that is not found in the system space (finding F2).

In each of them the store then holds a `workflow_accepted` record for a version on which `pero check` in that space reports findings, and which `pero apply` of the same bytes to the same space refuses. The sentence of D8, “the tests of every build prove that it passes layer 1 and, in the environment that the daemon gives the system space, layer 2”, is not what W3 proves. The entry in `docs/open-questions.md` says it more exactly, and names the cost of both choices fairly; the flaw is that the choice taken as the default is the one that breaks the rule.

What resolves it. One of two, and the specification says which:

- **The gate.** The definition is written only after layers 1 and 2 passed in the environment of the system space; with a finding nothing is written, the daemon logs the findings, and the next start tries again. The check is the caller’s (300, with `pero_preflight::check_file`, merged with 220), so `pero-ops` keeps the dependencies of the build plan. Section 5.3 then has to let the caller check only when the workflow is missing (a check that is passed in, or the read and the write as two calls), with a case that a refused check writes nothing. This is choice (b) of A9.
- **The complete proof.** No condition of layer 2 is left to the installation: the working directory of the step exists on every daemon that runs (choice (b) or (c) of A8), a default notification cannot add a finding (F2), and the definition is not written when the variables were refused. A case then holds exactly the environment that section 8 gives, and D8 is true as written.

Writing without the check while conditions stay open (choice (a)) bounds a design rule. Only the person can do that, so it can stay in `docs/open-questions.md` as the alternative for the person, but it cannot be the default of the design.

### F2 (P2). The default notifications of the daemon do not work in the system space, and they fail layer 2 for every workflow there

- Specification: R4, R7, R8; D14; section 4, “No `notify`”; A3, A7, A8.
- Concept: “Notifications” (“Default notifications are set at the space level”); “Preflight check”, layer 2; “Cleanup and retention” (“an administrator applies a new version with pero apply”). Merged work: 132, D20 and its note for 200 (“A default notification is fetched the same way, with the space of the workflow”); 220, `check_environment`, which takes the default commands of the space as commands of every workflow whose `notify` mode is `extend`, the default.

What is wrong. A `[[notify.failed]]` entry of the main file may name secrets and a working directory, and its command may read the `[vars]` of the main file. The system space takes these commands (R7), but has no secret (R8), does not get the `[vars]` of the main file (R4) and never has a space file. On a daemon whose default notification names a secret, which is the usual way to post to a chat:

- Layer 2 reports `the secret … is not defined in the space system` for the built-in definition and for every workflow of the system space that does not replace the list. So `pero apply` of a changed schedule is refused there unless the administrator also writes a `notify` block with `mode: replace`. The frozen case `case_10_a_workflow_without_a_notify_block_extends` of the target `preflight_layers` shows the same finding for an ordinary space.
- The notification of a failed cleanup is never started, because the fetch of its secret fails. D14 and A8 rest on exactly this notification (“the failure is loud”, “notified once”).
- A command that reads a variable of the main file runs without it, and no check says so.

What resolves it. The specification says what a default notification command of the daemon is given in the system space, and chooses a behaviour under which the built-in definition passes layer 2 on every configuration that loads; or it names the configurations on which it does not, and what the person then sees. The choices that I see: the system space takes no default notification; the `[vars]` of the main file and a way to secrets reach it (choices (b) and (c) of A3); or the definition replaces the list. A case with a default notification that names a secret in `ENV` holds the choice, and the entry A3 in `docs/open-questions.md` carries it to the person.

The same place should say one thing more plainly: the built-in default is no notification at all, so on a daemon that configures none a failed cleanup shows as a failed run in the history and nowhere else.

### F3 (P3). The write is not placed behind the bind of the socket

- Specification: E10; section 7, “before it accepts a connection”, and its step 4.
- Rule: `CLAUDE.md`, “Every state file has exactly one writer”; 020, D14 (a second daemon on the same socket fails before it touches the data root).

“Before it accepts a connection” alone does not keep a daemon that was started a second time by mistake from writing the definition while the first one serves. Section 7 should say that `ensure_built_in` runs after the daemon has bound its socket and before the first connection is accepted. If 300 ever builds `Spaces` again after the start, section 7 should also say that the system space is added again with the same pairs.

### F4 (P3). T6 and case 29 name different clocks

- Specification: T6 (“the case of W9 moves both by 3 hours”); test case 29, which moves only the clock file of the sandbox, as case 72 of 200 does.

Case 29 is right: the wrapper enforces the limit and reads the clock file. T6 should say the same.

### F5 (P3). 02:30 lies in the hour that a change of the clocks skips or repeats

- Specification: D9, A7. Concept, the schedule: “Switch to summer time: if the scheduled time does not exist, the run fires at the next valid moment, once”.

With the default zone, UTC, nothing happens. In a zone with summer time 02:30 does not exist on one night of the year in central Europe and in North America, and comes twice on another night in central Europe. The rules of the scheduler cover both, so this is no fault; a time before 01:00 or after 04:00 would keep the cleanup away from those rules in both regions. The timeout of 3 hours is held exactly by the cases 1 and 2; case 29 alone would also pass with a shorter limit.

### F6 (P3). E9 has no acceptance case

- Specification: E9 (“does not read the text as a workflow”); cases 34 and 40.

Only a unit case of the developer and a reading case hold it. One acceptance case that passes a text that is no workflow for the space `ops` and expects `Created` would freeze it.

### F7 (P3). The id of the proposed task, and what it waits for

- Specification: section 13; `docs/open-questions.md`, the entry for the main session.

`141` already has a meaning in merged documents: `141-access-lookup-bound` in `tasks/140-access/spec.md` and in `docs/open-questions.md`. A free id, `142`, avoids two meanings of one number. “It does not wait for 231” should read that it does not wait for the merge of 231 but for its approved design: section 8 is its input, and F2 changes it.

### F8 (P3). “Written once” in case 27 cannot be seen from the file

- Test case 27.

The program overwrites `P.args` at every start, so the file looks the same after one start and after two. The one attempt in the state of the step is what holds the statement; the words can go, or the program can append.

## Rulings on the assumptions

| Assumption | Ruling | For the person |
| --- | --- | --- |
| A1, an ordinary API-managed space | Stands. The concept says “API-managed space named system” and nothing more, and the engine, the scheduler and the preflight check all look a space up in `Spaces`. It needs the task of `pero-config` (see “For the board”) | For information |
| A2, schedules always on in the system space | Stands. The concept gives the setting its reason (“otherwise every copy of the same workflows would fire in every space”), which does not apply to the system space, and says “Once a day” and “Nothing has to be set up by hand” | Yes: a daemon with schedules off still cleans every night |
| A3, the variables are exactly the pairs of the daemon, no secrets, no space file | Stands with a change: F2. The exclusion of the `[vars]` of the main file is a fair answer to the strict reading of 230, but together with R7 and R8 it leaves the default notifications broken | Yes, with F2 |
| A4, a version that is there is never replaced, also after an upgrade | Stands. It is the letter of “only when the workflow is missing”. The cost is written down in section 12: later binaries must keep `prune --step` and the variable names | Yes |
| A5, what cannot be read is not replaced | Stands. 111 left the decision to this task, and a file that cannot be read is not known to be unchanged | For information |
| A6, a deleted workflow comes back at the next start, not paused | Stands. “Not paused” is a property of the delete of 221, which removes the paused state; a bare `remove_workflow` keeps it, as case 24 shows, and section 7 says which one the administrator uses | For information |
| A7, 02:30, 3 hours, no retry, `safe_to_restart`, one run at a time | Stands. See F5 for the hour and F2 for “no notification of its own” | For information |
| A8, the step runs in the apps root, which must exist | Stands as a decision, but it is one of the three conditions of F1, and it weighs more with the gate: the apps root then decides whether the cleanup workflow exists at all | Yes, together with A9 |
| A9, no preflight check at the write | Contradicts the design rule for layer 2: F1. For layer 1 the proof by tests is as strong as a check | Yes: it is the one decision here that only the person can take the other way |

A10 to A13 stand. A10 (nothing of the system space refuses the start) fits the concept. A11 is ruled under point 7 below.

## Rulings on the points

**3. A9.** See F1. The embedded text is checked as strongly as at the write for layer 1, and not for layer 2. What this task may depend on: `pero_workflow::check_bytes`, and `pero_preflight::check_file` with `CheckEnvironment`, in the acceptance target only; both are merged (220, 221). `pero-ops` itself takes no dependency on `pero-preflight`. Nothing of 222, 223 or 225 is needed.

**4. The contracts.** Every type, variant and field that the design relies on exists on main as written: `AcceptedThrough::BuiltIn` (text `built_in`), `Actor::Daemon` (`{"kind": "daemon"}`), `AcceptedWorkflow` with `source_root` and `source_file` as options, `AuditEvent::WorkflowAccepted`, and the members of `Workflow` and `Step` that W2 lists. A unit test of the contracts already holds the record of `system/prune`. No contracts task is needed, and 231 waits for none.

**5. The state store.** `WorkflowStore` offers what `ensure_built_in` needs: `accepted_workflow` for the read, `accept_workflow` with a `NewVersion` and no base version for the write, and the `Acceptance` with `damaged`. The store has no “create only if absent”, and the design says so (E10). The errors that E5 and E6 name exist with those names, and the order of the steps in the file store gives the “nothing is written” of the cases 19 to 22.

- Who calls and when: the daemon (300), at every start, before it accepts a connection (F3 asks for “after the bind”). Not at a reload.
- A changed version is kept (`Kept::Changed`), a paused workflow stays paused (E8, case 24), and a deleted one is written again at the next start with the next version number.
- One writer: the call is the daemon’s own and goes through the store, so the rule holds.

**6. The proposed task of `pero-config`.** It is needed: `Spaces` refuses the name `system` today, a `Space` has no public constructor, the engine answers `UnknownSpace` for a space that `Spaces` does not hold, and `TargetSpace::of` takes a `Space`. 131 foresaw it. It holds section 8 of the approved specification of 231, so its design starts when this design is approved. It depends on 131 and 133, both merged; 300 depends on it; 231 does not need it for its own development, because its cases run in a space named `ops` (T5). For the id see F7.

**7. The step.**

- The variable reaches the step through the mechanism that the concept has, a variable of the space as `PERO_VAR_<KEY>`. That the daemon computes it and no file holds it is recorded (A3, A11), and 230 already approved the same route for the data root and the rules. `"$PERO_VAR_PERO_EXE"` is expanded by the shell, as in the concept’s own examples; it is no template of Pero.
- The path is the value with which the daemon also starts the wrapper, read once at the start. After an upgrade and a restart it is right, and nothing stale is in the YAML. Between an upgrade in place and the restart the step runs the new binary under the variables of the old daemon, which is the same skew that the wrapper has. On Linux `current_exe()` resolves links, so an upgrade that removes a versioned folder breaks the step and the wrapper until the restart; on macOS the text can be relative, which section 7 makes absolute. The note for 232 (“a path that stays valid for steps”) covers it. Nothing was run on either system (see below).
- `prune --step` exists on main as the design assumes (230, 233): it reads the four variables strictly, ignores `PERO_VAR_PERO_EXE` because the name does not begin with `PERO_VAR_PRUNE_`, and refuses `--config`.
- Its own run folder: the run has a marker while its step works, and a cleanup never removes a run with a marker. Afterwards it is a finished run like any other and goes by the rules. W9 holds the marker with a program of the test; the case with the real cleanup is owed by 300, and section 7 lists it.

**8. Access and the audit record.** Administrators and the owners of the daemon (140, D17) see the space and may start, pause, resume, apply, delete and rerun there; everybody else is answered `not_found`, so a reader of an ordinary space does not see it. The write by the daemon is one audit record: `workflow_accepted`, version 1, the hash, `built_in`, by `{"kind": "daemon"}` (E3, case 14). That a step runs as the user of the daemon and is therefore an owner is the known limitation of 140, not new here.

**9. Lightness and scope.** Nothing of the second or third wave: the YAML uses fields of the first version only, and the Parquet archive is not prepared. No new dependency (C3). The binary grows by 566 bytes; a start costs one read of two small files; nothing runs at idle.

**10. The test cases.** The 50 cover every behaviour statement except E10, which is a condition on the caller. Each can fail. None waits for real time: case 29 moves the clock file, and the `sleep 25` of `HOLD` only ends a failing test. None uses the network. The gaps are the ones of F1, F2 and F6.

The acceptance cases are 1 to 31. They can be written from section 5, the public interface of the merged crates and the harness, without the implementation. For the acceptance test author:

- No case needs the path of the real executable. In the cases 25 to 29 the value of `PERO_EXE` is a script of the test, and the wrapper comes from `pero_acceptance::launcher`. In the cases 30 and 31 the value is a path of the sandbox at which nothing is, and `pero prune` is started only through `PruneSandbox`.
- So by section 12 of the specification of 027 nothing of the harness is needed, `pero_exe` is not used, and no `Command` is built. The target must not hold the texts `pero_exe`, `get_program`, `get_envs` or `current_exe` (T3, case 49). The search is case-sensitive: `PERO_EXE` and `PERO_EXE_VAR` pass, a test function or a local named with the lower-case `pero_exe` does not.
- The fixture of `engine_core_real` is private to that target, so the cases 25 to 29 bring a copy of what they need; no existing file below `tests/acceptance/` changes.
- The acceptance tests are written after 027 is merged, as the row says.

**11. Size.** One pull request: about 150 lines of product code, one YAML file, and one acceptance target. No split.

## For the board

No contracts task. Rows:

| Id | Part | Crate | Scope | Depends on | State |
| --- | --- | --- | --- | --- | --- |
| `142-config-system-space` (new) | Config and spaces | `pero-config` | The built-in system space as a `Space` of `Spaces`: a way for the daemon to add it after `Spaces::load`, with the variables that the daemon passes, and the values of section 8 of `tasks/231-ops-system-space/spec.md` as the approved design of 231 has them | 131, 133 (merged) | Waiting: its design starts when the design of 231 is approved. It does not wait for the merge of 231 |
| `300` (changed) | as it is | as it is | as it is, and section 7 of `tasks/231-ops-system-space/spec.md` | its present list, and `142-config-system-space` | as it is |
| `231-ops-system-space` (unchanged) | Operations | `pero-ops` | as it is | 230, 131, 027 (before step 2a only). It does not wait for `142-config-system-space` | Design, iteration 2, with F1 and F2 |

The number `141` is not reused here because merged documents name `141-access-lookup-bound` (F7). If the main session prefers `141`, the text of the row is the same.

## For the person

The design is careful, and the code it asks for is small and right. It goes back once, for two reasons.

First, the rule “a version that fails the preflight check is never accepted”. The design writes the built-in cleanup workflow without running the check and says that tests prove the text. That is true for the file itself. It is not true for the environment: on a daemon without its apps folder, for example one started by hand with the default folders, the workflow is written and then fails every night. The designer saw this and asked you about it (A9). My ruling is that a design cannot take the exception by itself. The default must keep the rule: check first, and write nothing when the check fails, or make the definition independent of the installation. If you prefer the workflow to be always there and fail visibly, that is a fair choice, but it is yours, and it wants a sentence in `CLAUDE.md`.

Second, notifications. The system space gets the daemon’s default notifications but no secrets and not the variables of the main file. If your default notification posts to a chat with a token, it cannot run for a failed cleanup, and an administrator who applies a changed schedule is refused by the check. The design has to choose what the system space gets.

Decisions that you should see, none of which blocks the work: the cleanup runs every night also when schedules are off for the daemon (A2); an upgrade never replaces a built-in definition that is already there (A4); the step needs the apps folder to exist, which `pero install` creates (A8).

One new small task is proposed, so that the system space exists for the engine and the scheduler: `142-config-system-space`.

## What I ran and what I did not

Ran:

- `shasum -a 256 tasks/231-ops-system-space/prune.yaml`: the hash of section 4. The file has 566 bytes and no carriage return.
- `git diff --stat` between the task branch and main for the crates, the tests and the documents: the crates this design rests on are the same on both.
- `ls -d ~/.pero` at the start and at the end: the folder does not exist.

Read, and not run: the contracts, the store interface and the file store, `pero-ops`, `pero-config`, `pero-preflight`, the environment of a step in `pero-engine`, the start of the daemon and `prune` in the binary, the acceptance harness with the targets `engine_core_real`, `ops_wire_prune` and `preflight_layers`, section 12 of the specification of 027 on its branch, and the notes for 231 in the specifications of 016, 111, 131, 132, 133, 140, 221 and 230.

Not run: no build, no `cargo` command, no test, no prototype, no container, no `pero` process. Nothing was verified on Linux. F2 and the three conditions of F1 rest on reading the code and on the frozen case named in F2, not on a run. W6 to W9 and V6 have been run by nobody yet; by reading they are sound.

## Leftovers

None of mine: I created no scratch folder and no build output. The designer’s `target/design1-231/` is untouched.
