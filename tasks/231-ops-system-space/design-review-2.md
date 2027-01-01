Verdict: changes requested

# Design review 2 of 231-ops-system-space

Reviewed: `tasks/231-ops-system-space/spec.md`, `test-cases.md`, `prune.yaml` and `notes.md` at the commit `80ca37e`, and the section `## 231-ops-system-space` of `docs/open-questions.md`. Main was read by ref at `2535fd8`; the crates this design rests on (`pero-contracts`, `pero-state`, `pero-config`, `pero-ops`, `pero-preflight`, `pero-engine`) and the harness file `tests/acceptance/src/prune.rs` are the same there as on the task branch.

Every finding of design review 1 is closed. One new P2 finding is open: one acceptance case cannot pass as it is written. The change it needs is one value of a test text. Nothing else has to change for an approval in iteration 3; the three new P3 findings are for the backlog.

## The findings of design review 1

| Finding | Level | State | Where |
| --- | --- | --- | --- |
| F1, the definition was accepted without the check | P1 | Closed | D8, D19, D4; section 5.4 (`check`, `EnsureError::Refused`); E11 to E13, E2, E7, E9; section 7, steps 6 and 7; cases 56 to 59 and 61, and 14, 21, 23, 28 |
| F2, the default notifications in the system space | P2 | Closed | D12, D18, D14; sections 5.2 and 5.3; V2, V5, V7, N1, N2, W10, W11; R1, R4, R7, R8; cases 51 to 55, 58, 62, and 12, 13. Closed by the second way that the finding named: the configurations on which the definition still does not pass are listed in section 3, with what the person sees |
| F3, the write behind the bind | P3 | Closed | Section 7 in two parts, E10 |
| F4, T6 and case 29 | P3 | Closed | T6, case 29 |
| F5, 02:30 | P3 | Closed | 04:30 in D9, section 4, W2, `prune.yaml` (one line changed, 566 bytes, the hash of section 4), cases 1, 2 and 17 |
| F6, E9 without an acceptance case | P3 | Closed | Case 59 |
| F7, the id 141 | P3 | Closed | `142-config-system-space` everywhere; no `141` is left in the two files |
| F8, “written once” | P3 | Closed | Case 27 |

The change beyond the findings, the two boxed error sources, is sound: `pero-engine` already boxes `ReadWorkflowError` in its error for the same lint, and a typed box is no `Box<dyn Error>`.

## New findings

### N1 (P2). Case 60 cannot pass: the harness refuses its call before the command starts

- Test cases: case 60, the text `VARS_TEXT` of the conventions, and the sentence “The acceptance cases are written from section 5 of the specification, the public interface of the merged crates and the harness”. Specification: V6, T2, and section 1 (“No harness file changes”).
- Rule: `CLAUDE.md`, “Tests” (acceptance tests are written from the approved specification and are frozen). Merged work: 233, the checks of `PruneSandbox` (`tests/acceptance/src/prune.rs`, check 3, `text`).

What is wrong. Case 60 hands every pair of `PREFIXED(VARS)` to `PruneCall::env`. With the main file `VARS_TEXT` one of these pairs is `PERO_VAR_BUCKET` with the value `s3://b`. The sandbox refuses a call in which the value of a variable is neither a plain word, which is a text without `/`, nor a path of the sandbox, and it panics before the process is started. The frozen case `case_37_a_text_that_is_no_plain_word_and_no_path_of_the_sandbox_is_refused` of the target `ops_wire_prune` holds exactly this refusal. So case 60 fails for every implementation, and the harness may not change. The designer’s notes say that nobody ran the case; it is the one unrun case that rests on a behaviour of the harness that was not looked at.

What resolves it. The variable that case 60 passes through the sandbox gets a value without `/`: either `BUCKET` of `VARS_TEXT` becomes a plain word, with the expected pair of case 52 changed to match, or case 60 gets a main file text of its own. The conventions should say once that every value handed to `PruneCall::env` is a plain word or a path of the sandbox. The other pairs of the cases 30, 31 and 60 already are: the path of the executable and the data root are paths of the sandbox, and the rules and `eu`, `m` and `kept` are plain words.

### N2 (P3). Section 7 does not say which of the daemon’s cases holds the gate

- Specification: section 7, the list “Cases that only a daemon can hold”; D19.

`ensure_built_in` takes any function as its check, and the tests of this task pass checks of their own, so only a case under a daemon can show that 300 passes the real one. The second case of the list does (no apps root, no `system/prune`; the folder is made, and the next start writes it). Section 7 should name it as the case that holds the wiring of the gate, so that 300 cannot drop it as one example among others. A second case of the same kind would close the third configuration: a default command without a secret whose program is not found, and no `system/prune` after the start.

### N3 (P3). A refused definition is visible only in the log of the start

- Specification: D8, D15, section 7 step 7, the list of configurations in section 3.
- Concept: “Preflight check”, the gate on reload (“does not accept the new version, keeps the last valid one and sends a notification”); “Notifications” (“When a workflow fails the check on reload, the daemon sends the space’s default failed notification”).

The refusal at the start is the same gate, and it sends nothing. Section 7 could ask 300 to send the default failed notification of the system space when the answer is `Refused`, once the engine offers a notification without a run (202, which 222 needs for the same purpose). It helps only where a command without a secret is configured; the ruling on point 3 below says what is left.

### N4 (P3). A default command without a secret whose working directory starts with `./`

- Specification: D18, the third configuration of section 3.

Such a command works for every workflow that has a source and can never start for the built-in one. On a daemon that configures it, the definition is never written. The reasoning of D18 for a command with a secret (“could never be started there”) applies to it for the built-in workflow, though not for a workflow that an administrator applies with a source. Whether `system_notify` leaves it out as well is a choice; the entry A3 in `docs/open-questions.md` should at least name this configuration for the person next to the one with a token.

## Rulings on the six points

**1. Does the gate hold the rule on every path?** Yes. `ensure_built_in` is the only place that writes a built-in version, and it reaches `accept_workflow` only behind a report that has no finding and names both layers (E11, E2). A refusal writes nothing, not a folder (E12, case 56), so the next start finds the workflow missing and checks again (D4, case 58 (a)). After a removal the check runs again (E7, case 23). A version that is there is not checked again, which is how every accepted version is treated. A check of layer 1 alone does not pass (case 57 (b)).

Can a caller pass a check that is not the real one without a test noticing? Within this task, yes: the function cannot tell, and this task has no caller but tests. That is the price of keeping `pero-ops` free of the preflight part, which design review 1 asked for. What holds it is 300: section 7 gives the call as code, with `pero_preflight::check_file`, `CheckEnvironment::of` for the system space, the names of its secrets and no source root, and the signatures on main fit that code. The case that only a daemon can hold is the one of N2. Two more cases of the list hold the rest of the wiring: the first start writes `system/prune` only if the environment of the check has the two variables, which only the system space has; and the daemon with a default notification that names a secret gets its workflow only if the check sees the lists of `system_notify` and not those of the main file. That the check runs in place, at a moment when the daemon serves nobody, is acceptable: it is one parse of 566 bytes and a few questions to the file system.

**2. The default notifications and the variables of the main file.** Both decisions stand, and both are within the concept, which says nothing about the settings of the built-in space.

- Leaving out a default command that names a secret: the system space cannot have a secret (132, D1; 131, S4), so such a command could never start there and would refuse every workflow of the space at the check. The warning names the list, the place and the names of the secrets, never a value, so the rule on secret values is not touched.
- Leaving `PERO_EXE` and the keys that begin with `PRUNE_` out of the `[vars]` that reach the system space: this does not contradict the order of the settings. The order decides the value of a setting; here two kinds of names of one space belong to the daemon, whose values come from its own settings (`keep_runs` and the others), and those follow the order. The reason is a strong one: case 13 (c) shows that a `PRUNE_KEEP_RUNS` of the main file would otherwise become a rule and delete runs.

What a person must know of it: on an installation whose default notification needs a token, a failed cleanup is not reported by that command; it shows as a failed run in the history of the system space. A key of the main file named `PERO_EXE` or beginning with `PRUNE_` reaches every space but the system space. The daemon says both at the level warn at every start. A3 lists the other choices: a secrets file for the system space (a task of `pero-config` that changes frozen tests of 131 and 133), no default notification there at all, or a built-in definition that replaces the list.

**3. The three configurations without a cleanup workflow.** Each is visible in two places and nowhere else: one line of the log at the level error at every start, with every finding, and the system space, which an administrator sees without a workflow. Nothing repeats while the daemon runs, no run fails, and nothing is notified. So yes: a daemon that is not restarted and whose log nobody reads can run for months without a cleanup. How likely each is:

- Nothing at the apps root. A daemon started by hand shows the line on its terminal. `pero install` creates the folder (232), so an installed daemon is not in this state unless the folder is removed later, and then the written workflow fails as a run, which is visible.
- No variables. The path of the executable of the daemon is not UTF-8 or holds a control character. Such a daemon can hardly start its wrapper either, and its log has a second error line, the one of `system_vars`.
- A default command that the system space takes and that does not pass. If its program is not in the `PATH` of steps, every space that has the same list refuses every new workflow version, so the operator meets it at the first apply or reload. The quiet form is the one of N4.

With no retention rule, which is the default, a cleanup removes no run in any case; what is lost then is the sweep and, on macOS, the trim of the log of the daemon. The design states this cost and puts it before the person (A8, A9). N3 names the one improvement that the concept itself suggests. None of it blocks.

**4. The rows.** See “For the board”.

**5. The unrun cases.** All of them can be written from the specification, the public interface of the merged crates and the harness, and none needs the implementation. What each rests on:

- Cases 25 to 29: on the environment that `pero-engine` builds for a step, which is read and not run here, on the fixture and the cases of `engine_core_real`, which are green on main, and on `sh`. The statements about the shell are weak on purpose (“a code that is not 0” in case 28), so both `dash` and `bash` satisfy them. Case 29 follows case 72 of 200 step for step. Nothing here rests on a behaviour that nobody has seen, apart from the run itself.
- Cases 30 and 31: on the cases of 233, which are green on main; their pairs pass the seven checks of `PruneSandbox`.
- Case 60: N1. It is the one case that cannot pass.
- Case 58 (c), which ran in two halves: it is the composition of two calls that each ran, and it holds by reading.

**6. Size.** One pull request: about 200 lines of product code, one YAML file and one acceptance target with 41 cases and a copy of a fixture. No split.

## The assumptions

The rulings of design review 1 hold for A1, A2, A4, A5, A6 and A7 (now 04:30). A3 stands as changed (point 2). A8 stands, with the consequence that the gate gives it. A9 is no longer an assumption of the design: the design keeps the rule, and the entry is a fair question to the person, with what a yes would cost. For the person: A2, A3, A4, A8 and A9.

## For the board

No contracts task. Rows:

| Id | Change | Depends on | Text to add or replace |
| --- | --- | --- | --- |
| `142-config-system-space` | Dependencies confirmed. Its input, section 8 (R1 to R8), is confirmed by this review, and the open finding N1 is a value of a test case of 231 that cannot change it. Its design may start now | 131, 133 (merged); 231, section 8 as confirmed by design review 2 | In the scope, after “with the variables that the daemon passes”: “and the two lists of default notification commands that the daemon passes (R1, R7)” |
| `300-assembly` | Dependencies confirmed, with `142-config-system-space` among them; 231 is reached through 232 | as it is | Replace the sentence from 231 design review 1 by: “From 231 design reviews 1 and 2: 300 does what section 7 of `tasks/231-ops-system-space/spec.md` says. Before the bind it only reads: `system_vars`, `system_notify`, and the spaces with the system space. After the bind and before the first connection it calls `ensure_built_in` with the check of `pero_preflight::check_file` against the system space. It owes the cases listed at the end of that section; the daemon without its apps root is the one that holds the gate.” |
| `232-ops-install` | Dependencies confirmed | 231, 014, 235, 006 | “From 231 design review 2: it creates the apps root, without which the cleanup workflow is not written (231, D13 and D8), and the service starts the daemon through a path that stays valid for steps.” |
| `235-ops-prune-root-marker` | One dependency more: 231. Both tasks change `pero-ops`, and the cases of V6 of 231 make their data root as an empty folder without a marker | 230, 118, 231 | “From 231 design review 2: it also changes the cases 30, 31 and 60 of the frozen target `ops_system_space`, which need the marker once the cleanup asks for it, through the same specification review.” |
| `231-ops-system-space` | Unchanged | 230, 131, 027 (before step 2a only) | Design, iteration 3, with N1 alone |

## For the person

The design now keeps the rule. The built-in cleanup workflow is written only after the preflight check passed for it on that installation, and the next start tries again when it did not. The notifications are decided too: the system space uses the default notifications that need no secret and says in the log which ones it leaves out.

It goes back once more for a small reason. One of the 41 acceptance cases hands a value with a slash to the test sandbox of `pero prune`, which refuses such values before it starts anything. The case could never pass. The repair is one value in a test text.

What you should know and may want to decide:

- On a daemon without its apps folder there is no cleanup workflow at all, and the only signs are one error line in the log at every start and an empty system space. `pero install` creates the folder, so this concerns a daemon started by hand. If you would rather have the workflow always there and failing visibly, that needs a sentence in `CLAUDE.md` (A9).
- If your default notification needs a token, a failed cleanup is not reported by it (A3). A secrets file for the system space would change that and costs a task.
- A variable of the main file named `PERO_EXE` or beginning with `PRUNE_` is not given to the system space.
- The cleanup runs at 04:30 in the time zone of the daemon, also when schedules are off for the daemon (A2), and an upgrade never replaces a built-in definition that is there (A4).

## What I ran and what I did not

Ran:

- `shasum -a 256 tasks/231-ops-system-space/prune.yaml`: `70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba`, the hash of section 4. The diff of the file against iteration 1 is the one line of the hour.
- `git diff --stat` of the revision (five files, all documents) and of the branch against main (nothing in the crates this design rests on).
- A search of the two files for `141`, `02:30`, the old cron line and the old hash: only the sentence of D9 that explains the move.
- `ls -d ~/.pero` at the start and at the end: the folder does not exist.

Read, and not run: the contract types of the check report and of `Hook`; `check_file`, `CheckEnvironment::of` and layer 2 in `pero-preflight`; the secret provider and the `[vars]` table in `pero-config`; `tests/acceptance/src/prune.rs` with its seven checks; the fixture of `engine_core_real`; the frozen case 37 of `ops_wire_prune`; the specification of 027 on its branch for `launcher`; the rows 142, 231, 232, 235 and 300 of the board.

Not run and not verified: no build, no `cargo` command, no test, no prototype, no container, no `pero` process; nothing on Linux. N1 rests on reading the harness and on the frozen case named there, not on a run. The designer’s prototype results (the seven tests and the linter) are taken from the notes and were not repeated. The cases 25 to 31 and 60 have been run by nobody.

## Leftovers

None of mine: `target/dr2-231/` was not created. The designer’s `target/design1-231/` and `target/design2-231/` are untouched.
