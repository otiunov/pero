# 231-ops-system-space: notes

## Design, iteration 1

### What was written

- `spec.md`: the specification.
- `test-cases.md`: 50 cases. 31 acceptance cases in one target, `ops_system_space` (24 in the test process, 5 with a real `pero wrapper`, 2 with `pero prune --step` through `PruneSandbox`), 7 unit cases, 6 reading cases and 6 command cases.
- `prune.yaml`: the bytes of the built-in definition, 566 bytes, `sha256:94ef84fee4e500fc4b5f48bb0680f1e412b347f9fea5a63dc0615f2a24015b27`. The developer copies it to `crates/pero-ops/src/system/prune.yaml`; command case 46 compares the two.
- `docs/open-questions.md`, section `## 231-ops-system-space`: A1 to A13, nine of them for the person.
- No `frozen-change.diff`: no file of the acceptance harness changes.

### What was read

The concept (“Cleanup and retention”, “Layout on disk and configuration”, “Spaces and sources”, “Workflow version”, “Pausing a workflow”, “Environments”, “Access to spaces”, “Notifications”, the YAML draft, the build plan); `crates/pero-ops`; the specifications of 230, 233, 113, 111, 130, 131, 132, 133, 134, 140, 016, 020, 200, 220 and 221 where they name 231 or the system space; `crates/pero-state` (the workflow store), `crates/pero-config` (`Spaces`, `Space`, `resolve_workdir`), `crates/pero-engine` (the environment of a step), `crates/pero-preflight` (layer 2 and the program word), `crates/pero-workflow`; the acceptance library and the targets `engine_core_real` and `ops_wire_prune`; design review 1 of 027 on its branch; the board.

### The prototype

In a scratch copy of the worktree, `target/design1-231/copy/`, with its own build folder `target/design1-231/copy/target/`. Only `pero-ops` and what it needs were built, with `cargo test --offline -p pero-ops --test proto`; no binary was built, so no `pero` process exists that could have been started. The prototype added to the copy: `crates/pero-ops/src/system.rs`, `crates/pero-ops/src/system/prune.yaml`, the exports in `lib.rs`, two dev-dependencies (`pero-workflow`, `pero-preflight`, for the prototype only: the specification adds none) and `crates/pero-ops/tests/proto.rs` with seven tests. All seven passed. The outputs are `target/design1-231/proto-1.txt` to `proto-3.txt`.

What it showed, by statement:

- W1: 566 bytes; the hash, which `shasum -a 256` of `tasks/231-ops-system-space/prune.yaml` confirms.
- W2: `check_bytes` returns the workflow with the members of W2.
- W3: `check_file` has no finding with the two variables and an apps root, with the `path` `/nonexistent-231`: the program of `exec "$PERO_VAR_PERO_EXE" …` is not looked up. The one command has the apps root as its working directory.
- W4: without `PERO_EXE` the one finding is `the space system has no variable PERO_EXE`.
- W5: without an apps root the one finding is at the step `prune`: `the working directory of a command that names none is not found: nothing is at …`.
- V2 to V5: the pairs and their order, the three refusals, and `from_step` of the prefixed pairs equal to `from_config`, with and without rules and with a space and a `$` in the path of the executable.
- E2, E3: on a new data root the record is

  ```json
  {
    "format": 1,
    "space": "system",
    "workflow": "prune",
    "version": 1,
    "hash": "sha256:94ef84fee4e500fc4b5f48bb0680f1e412b347f9fea5a63dc0615f2a24015b27",
    "accepted_at": "2026-12-25T03:00:00.000Z",
    "accepted_by": {
      "kind": "daemon"
    },
    "through": "built_in"
  }
  ```

  and the store created `workflows/system/prune/accepted.json`, `v1.yaml` and `audit/0000000001.json`, nothing else.
- E4: the three kinds of a kept version, with the tree of the data root equal before and after.
- E5: `Document` for an empty record and for the format 2; `Misplaced` for another workflow name; `CopyMissing`; `CopyHash` for other bytes, also for bytes that are not UTF-8; `Storage` for a plain file at `workflows`. The tree was equal each time.
- E6: `NotAccepted` with `Document` for a tombstone of the format 2, and with `Storage` for a plain file at `audit`. The tree was equal each time.
- E7: the version 2 after a removal at 1, the version 3 after a removal at 2, and `damaged` with the path of `removed.json` for a damaged tombstone.
- E8: a paused state written before a removal is still read after the definition was written again.

Two sentences of the first draft were wrong and are corrected in the specification: a copy that is not UTF-8 is reported as `CopyHash`, because the store compares the hash first; and a plain file at the place of `workflows` fails the read (`Unreadable`), not the write.

### Not run

- W6 to W9 (cases 25 to 29) and V6 (cases 30 and 31): they need the `pero` binary, which needs the dashboard build. They rest on reading: `base_environment` of `pero-engine` gives a step `PATH` and `PERO_VAR_<KEY>` for every variable of the run context and nothing of the daemon; case 72 of 200 (`engine_core_real/timeout.rs`) is the model of case 29; the cases 18 to 22 of 233 (`ops_wire_prune/step.rs`) are the model of the cases 30 and 31, and the head of a report is `cleanup of <root> at <time>` and `rules: keep_logs=… keep_runs=… max_size_bytes=…` there.
- Nothing on Linux. No daemon. No whole check, so `case_67` of `ops_wire_prune` was not needed and was not run.

### For the design reviewer

- The points the brief asked for: the space (D1 to D3, section 8); created and never overwritten (D4 to D7, section 6.3); the bytes (section 4, W1 to W5); the step, the binary, the data root and the rules (D10 to D14, V1 to V6, W6 to W9); the interface for 300 and what the daemon does on a failure (sections 5 and 7, D15); the cost at a start (section 10); what is not in the task (section 1).
- The notes of earlier tasks and where each is answered: 130 design review 1, point 6 (D12, V2, section 7 step 3, R4); 134 design review 1, findings 6 and 12 (D13, W5, A8); the `PATH` note of 230 (D11, W3, W6); 233 (T2, T4, cases 30 and 31); 027 (T3, section 12: no harness method is needed); 113 design review 2 (D14, section 7 step 4, section 12 for 232).
- Two decisions lean on a reading of the rules and are marked for the person: A9 (no preflight check at the write) and A4 (an upgrade keeps an earlier built-in definition).
- `E10` has no case: it is a condition on the caller.

### For the acceptance test author

- The target is `tests/acceptance/tests/ops_system_space/`. `tests/acceptance/Cargo.toml` needs no change: `pero-ops`, `pero-preflight`, `pero-workflow`, `pero-state`, `pero-config` and `pero-engine` are dev-dependencies already.
- Do not use the identifier `pero_exe` or the text `current_exe` anywhere in the target (T3, case 49): the search of 027 matches them. The constant is `PERO_EXE_VAR`, in upper case, which the search does not match.
- The fixture of the cases 25 to 29 follows `engine_core_real/support.rs`; the program of the step is a script of the test (T4).
- The cases 30 and 31 create the data root of the `PruneSandbox` themselves, as an empty folder: the sandbox does not.
- `EXPECTED` of case 1 is the text of `tasks/231-ops-system-space/prune.yaml`, copied into the test.

### Safety

- `ls -d ~/.pero` at the start and at the end of the session: the folder does not exist.
- No `pero` binary was built or started. No `rm` was run. Nothing was pushed.

### Leftovers

- `target/design1-231/` in the worktree, ignored by git: the scratch copy of the sources (`copy/`) and the three output files. Its build output was cleared with `cargo clean`; the sources of the copy and the outputs can only be removed with `rm`, so they stay. They go with the worktree.

## Design, iteration 2

Design review 1 (`design-review-1.md`, `Verdict: changes requested`) has one P1 finding, one P2 finding and six P3 findings. The section above is the record of iteration 1. Where it names the hash of the definition, the counts of the cases, the task id `141`, the hour 02:30 or the choice of A9, this section replaces it.

### What was written

- `spec.md`, rewritten. Its first paragraph lists the statements that changed their meaning and those that are new. No number was removed.
- `test-cases.md`: 62 cases. The cases 1 to 50 keep their numbers, 51 to 62 are new. 41 acceptance cases in the one target `ops_system_space` (33 in the test process, 5 with a real `pero wrapper`, 3 with `pero prune --step` through `PruneSandbox`), 9 unit cases, 6 reading cases and 6 command cases.
- `prune.yaml`: one line changed, the hour. 566 bytes as before; the hash is now `sha256:70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba`.
- `docs/open-questions.md`, section `## 231-ops-system-space`: rewritten for iteration 2.
- No `frozen-change.diff`: no file of the acceptance harness changes.

### Where the two board rows find their input

- `142-config-system-space`: section 8 of the specification (R1 to R8), with the note in section 12.
- 300: section 7 of the specification, with the note in section 12. The cases that only a daemon can hold are listed at the end of section 7.

### The findings, one by one

**F1 (P1): the definition was accepted without the check where it fails layer 2.** Chosen: the gate. The definition is written only when layers 1 and 2 have passed for its bytes in the environment of the space at that start; with a finding nothing is written, not a byte, and the next start tries again.

- Why the gate and not the complete proof (section 3, below the table): the gate holds the rule for whatever layer 2 checks, now and after later tasks, while a proof is a list that somebody must go through again at every change; a proof needs a working directory that exists on every daemon, which only the data root is, and that stretches the rule for the working directory of a step; a proof needs a gate anyway for the start at which the variables were refused; the cost of the gate is small and named; and a start at which the workflow is there pays nothing, because the check is not called.
- In the specification: D8 (the write is behind the check), D19 (the check is the caller’s, passed in as a function, so `pero-ops` gets no dependency on the preflight part; a report passes only with no finding and with both layers `file` and `environment`), D4 (a refused start is a “missing” of the next start), D13 and D15; the list “What layer 2 can find for the built-in definition on an installation” in section 3; section 5.4 (the argument `check`, the error `Refused` with the report); E11, E12 and E13, and E2, E7 and E9 as changed; C2 (the module names nothing of `pero_preflight`); section 7, step 6 (the check that the daemon passes, built from `pero_preflight::check_file`, and why it runs in place) and step 7 (the log line of a refusal); section 10 (what the check costs, and that a start with the workflow in place does not pay it).
- In the cases: 56 (a refused check writes nothing, not even a folder; the message), 57 (which reports pass: a check of layer 1 alone does not), 58 (the real check through the write: no apps root, then the folder exists and the next call writes; no variables; a default command with a secret), 59, 61 (unit: the order read, check, and no accept), 14, 21 and 23 (the check is called once, and again after a removal), 15 to 20 and 35, 36 (a check that fails the test when it is called), 28 (the real check refuses the definition in a space without the variables), and the fixture of 25 to 29, which now writes the definition with the real check against a space that `pero-config` built.
- A9 is no longer a choice of the design. It stays in `docs/open-questions.md` and in section 14 as a question for the person, with what would change if the person wanted the workflow written also where the check finds something: a sentence in `CLAUDE.md`, and then, through specification review, the argument `check`, the error `Refused` and the cases 56 to 59 and 61 go. Nothing in the design waits for the answer or depends on it.

**F2 (P2): the default notifications of the daemon in the system space.** Decided: the system space has no space file and no secrets. It gets the `[vars]` of the main file, without the key `PERO_EXE` and the keys that begin with `PRUNE_`, and it takes the default notification commands of the main file that name no secret; a command that names a secret is left out there, and the daemon says so in its log at every start. The built-in definition has no `notify` block and so extends that list.

- In the specification: D12 (the variables; why the two kinds of keys are left out: a `PRUNE_KEEP_RUNS` of the main file would otherwise become a rule and delete runs), D18 (what a default notification gets in the system space), D14 and section 4, “No `notify`” (the plain sentence: the built-in default is no notification at all, and then a failed cleanup shows as a failed run in the history and nowhere else); section 5.2 (`SystemVars` with `pairs` and `reserved`), section 5.3 (`SystemNotify`, `system_notify`); V2, V5, V7, N1, N2; W10 (the definition passes with default commands that are taken, and extends the list), W11 (the finding for a command with a secret, and for a taken command whose program is not found); section 7, steps 2 to 4 (the calls, the warnings, the system space built from the results); R1, R4, R7 and R8.
- Does the definition now pass layer 2 on every configuration that loads? For secrets, yes: no command with a secret reaches the space. Three configurations are left on which it does not, and section 3 names them: nothing at the apps root; no variables because the path of the executable was refused; and a default command that is taken whose program or working directory is not found. There the gate of F1 writes nothing and the daemon logs every finding at the level error.
- In the cases: 55 (the case that the review asked for: a default notification that names a secret is a finding of the definition in the system space), 54 (W10), 53 (`system_notify`, also with the lists of a loaded main file), 51 and 52 (which variables of the main file are taken, and that a `PERO_EXE` and a `PRUNE_DATA_ROOT` of the main file do not win), 12 and 13 (no key of the main file becomes a rule), 58 (c) (the write is refused with the whole list and done with the list of `system_notify`), 60 (the real command with a main file that holds `PRUNE_` keys), 62 (unit).
- The policy is code of `pero-ops` and is tested here; `142-config-system-space` only takes the pairs and the two lists that the daemon passes (R1, R4, R7), so that task holds no rule of its own about what the system space is given.
- For the person, with A3: the decision, the sentence on a notification that needs a token, and three other choices: a secrets file for the system space (a task of `pero-config` that changes frozen tests of 131 and 133), no default notification at all, or a definition that replaces the list.

**F3 (P3): the write was not placed behind the bind.** Section 7 now has two parts: before the bind the daemon only reads (the path of the executable, `system_vars`, `system_notify`, the spaces); after the bind and before the first connection is accepted it opens the store and calls `ensure_built_in`. E10 says the same and that a second daemon fails at the bind. Section 7 also says that the system space is added again in the same way if the daemon ever builds its `Spaces` again, and that `ensure_built_in` runs at the start only.

**F4 (P3): T6 and case 29 named different clocks.** Case 29 is right. T6 now says that the wrapper enforces the limit and that the case moves the clock file of the sandbox alone; case 29 says that the `ManualClock` of the engine is not moved.

**F5 (P3): 02:30 and the change of the clocks.** The hour is now 04:30 (D9, section 4, W2, `prune.yaml`, the cases 1, 2 and 17, A7). What F5 applies to: only a daemon whose setting `timezone` names a zone with summer time, because the definition names no zone and the system space has none of its own (R5); with the default, UTC, nothing. The rules of the scheduler cover a skipped and a repeated time, so 02:30 was no fault; it was moved because the hour is free before the first release and cannot be changed for an installation afterwards (D5). On the timeout: case 29 now says that a shorter limit is not seen there and that the cases 1 and 2 hold the 3 hours exactly.

**F6 (P3): E9 had no acceptance case.** Case 59, in the space `ops`: the real check refuses the text `not a workflow` with the layer `file` alone and nothing is written; with a check that passes, the function writes the text as it is. E9 is reworded: whether a text is a workflow is the answer of the check, and the function itself does not read it.

**F7 (P3): the id of the proposed task.** `142-config-system-space` everywhere: sections 1, 8, 12 and 13 of the specification, the last line of the test cases and `docs/open-questions.md`. Sections 12 and 13 say that it waits for the approved design of 231 and not for its merge.

**F8 (P3): “written once” in case 27.** The words are gone. The one attempt in the state of the step holds the statement.

### The rulings on the assumptions

- For the person: A2 and A4, unchanged; A3, changed by F2; A8, the same decision with another consequence (with the gate a daemon without its apps root has no cleanup workflow, where before it had one that failed every night); and A9, now a question.
- For information: A1 (with the id `142`), A5, A6 (“at the next start at which the check passes”) and A7 (04:30).
- A10 names the refused check among the errors that do not stop the start. A12 names the check among the arguments. A13 says what ran in iteration 2.

### Changed beyond the findings

- The sources of `EnsureError::Unreadable` and `EnsureError::NotAccepted` are boxed. The linter of the workspace refuses a function whose error is 128 bytes or larger (`clippy::result_large_err`), and each of the two variants was 136 bytes. That was a flaw of the interface of iteration 1 which nobody saw, because the linter had not been run on the first prototype. The cases 19 to 22, 36 and 37 and the conventions say that the source is in a box.
- `system_vars` returns a struct, so the cases that looked at the pairs name `pairs`.
- Case 49 is one `git grep` with four `-e` texts, the ones that the search of 027 uses, and has no `|` in its table cell.
- The size: about 200 lines of product code, where iteration 1 said 150, and 41 acceptance cases, where it had 31. Still one pull request.

### The prototype of iteration 2

In `target/design2-231/copy/`, a copy of the scratch copy of iteration 1, with its own build folder `target/design2-231/copy/target/`. No file of the worktree’s own sources was changed. Only `pero-ops` and what it needs were built; no binary was built, so no `pero` process exists that could have been started. The prototype holds the interface of section 5 as it is written (its constant for the text has a shorter name), `prune.yaml` with the new hour, and `crates/pero-ops/tests/proto.rs` with seven tests; `pero-preflight` and `pero-workflow` are dev-dependencies of the prototype only.

What ran, each with the pinned toolchain, offline, with its output in a file:

- `cargo test -p pero-ops --test proto -- --nocapture --test-threads 1`, twice: before and after the two sources were boxed. 7 passed and 0 failed, both times. Output: `target/design2-231/proto-1.txt` and `proto-2.txt`.
- `cargo clippy -p pero-ops --lib -- -D warnings`, twice: the first run failed with `result_large_err`, the second, with the boxes, passed. Output: `target/design2-231/proto-clippy.txt` and `proto-clippy-2.txt`.
- `shasum -a 256` and `wc` of `tasks/231-ops-system-space/prune.yaml` and of the copy in the prototype: the hash of section 4, 19 lines, 566 bytes.

What it showed is section 15 of the specification. Two limits of it:

- Case 58 (c) ran in two halves and not as one: `check_file` for the whole list and for the list of `system_notify`, and the write behind the real check for the apps root and for the variables. The write behind the real check with a command that names a secret was not run as such.
- The key `MY_PRUNE_X` of `VARS_TEXT` was not among the keys of the prototype’s main file. V7 takes it by the rule of the prefix; case 52 holds it.

### Not run

- W6 to W9 (the cases 25 to 29) and V6 (the cases 30, 31 and 60): they need the `pero` binary. They rest on reading, as in iteration 1.
- Sections 7 and 8: they are requirements on 300 and on `142-config-system-space`, and no `Space` named `system` exists yet.
- Nothing on Linux. No daemon. No whole check, so `case_67` of `ops_wire_prune` was not needed and was not run.

### For the design reviewer

- Every P0, P1 and P2 finding is answered in the two files: F1 and F2 above. The six P3 findings are answered too.
- E10 still has no case: it is a condition on the caller, and section 7 holds it for 300.
- D18 leaves one thing to a later task by intent: that a notification command is started at all is the engine’s, which has no notifications yet (section 1, section 12). This task decides which commands the system space has, and the cases hold what the check makes of them.

### For the acceptance test author

This replaces the list of iteration 1.

- The target is `tests/acceptance/tests/ops_system_space/`. `tests/acceptance/Cargo.toml` needs no change. The tests are written after 027 is merged.
- No case needs the path of the real executable. No file of the target holds the texts `pero_exe`, `get_program`, `get_envs` or `current_exe` (T3, case 49). The search tells upper case from lower case: `PERO_EXE` and `PERO_EXE_VAR` pass, a function or a local named with the lower-case text does not.
- The fixture of `engine_core_real` is private to its target. The cases 25 to 29 bring a copy of what they need, and no existing file below `tests/acceptance/` changes.
- The program of the cases 25 to 29 is a script of the test (T4). The cases 30, 31 and 60 create the data root of the `PruneSandbox` themselves, as an empty folder.
- `EXPECTED` of case 1 is the text of `tasks/231-ops-system-space/prune.yaml`, copied into the test.
- In `EnsureError::Unreadable` and `EnsureError::NotAccepted` the member `source` is a box.
- The checks `PASS`, `NEVER`, `REPORT` and `REAL` of the conventions are closures of the test; `ensure_built_in` takes an `FnOnce`, so a check that counts its calls can borrow a counter of the test.

### Safety

- `ls -d ~/.pero` at the start and at the end of the session: the folder does not exist.
- No `pero` binary was built or started. No `rm` was run. Nothing was pushed, and no pull request was opened.

### Leftovers

- `target/design2-231/` in the worktree, ignored by git: the scratch copy of the sources (`copy/`) and the four output files. Its build output was cleared with `cargo clean`; the sources of the copy and the outputs can only be removed with `rm`, so they stay. They go with the worktree.
- `target/design1-231/`, as in iteration 1.
