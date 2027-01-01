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

## Design, iteration 3

This iteration answers `design-review-2.md` (`Verdict: changes requested`: one P2, N1, and three P3, N2 to N4). It is the last design iteration that the process allows. The names N1 to N4 in this section are the findings of that review, not the statements N1 and N2 of the specification.

### What was written

- `test-cases.md`: N1. The value of `BUCKET` in `VARS_TEXT`, the expected pair of case 52, the start of case 60, a paragraph below `VARS_TEXT`, and the conventions of the block “`pero prune --step`”. No case was added or removed: 62 cases, 41 of them acceptance cases.
- `spec.md`: the opening lines; in section 7 one sentence at the second case of the daemon (N2) and one paragraph for 300 (N3); in section 14 one sentence in A3 (N4); section 15, what ran. No decision, no statement and no interface changed. Section 8 has no changed line.
- `docs/open-questions.md`, the section of this task: A3 names one more configuration (N4), A13 says what has run, and the opening paragraph says so.
- `prune.yaml` is unchanged: 566 bytes and the hash of section 4.

### The findings, one by one

**N1 (P2). Case 60 cannot pass: the harness refuses its call before the command starts.** Resolved the first way that the review names. `BUCKET` of `VARS_TEXT` is now the plain word `backups`, and case 52 expects the pair (`BUCKET`, `backups`). One text still serves the cases 12, 13, 52, 60 and the unit case 62, so the pairs that case 52 holds in the test process are the pairs that case 60 hands to the command; a second text for case 60 alone would have been one more thing that can differ. What a value with a `/` showed, that it is passed on unchanged, stays with case 51, which is not changed and keeps `s3://b` in the test process.

A second trap of the same kind showed while reading. Case 60 said that its main file lies below the temporary folder of `S`. `PruneSandbox::write_config` refuses lines that hold a `/`, and `VARS_TEXT` has two on purpose, the values `/bin/false` and `/` that must not win. So the case now says how the file is made: the test writes it with `std::fs::write` into a `TempDir` of its own, which is not the folder of `S`, and gives the path to `Config::load` alone. A file that the test itself writes below the folder of `S` would have passed the checks too: the check `link` accepts a regular file with one name, and the check `config` looks only at the files that a call names (the frozen case 63 of `ops_wire_prune` holds the refusal of a named one). Outside the folder no check of the sandbox looks at the file at all, and that is the form that ran.

The conventions of the block now say once that every value handed to `PruneCall::env` is a plain word or a path of the sandbox, list the values of the three cases, and say what a call of these cases is made of.

**The seven checks, value by value.** The checks are those of `PruneCall::checked` in `tests/acceptance/src/prune.rs` as the file is on this branch; it is the same as on main, as are `tests/acceptance/src/clock.rs`, the target `ops_wire_prune`, `crates/pero-ops` and `crates/pero-config` (`git diff --stat` between the branch and main is empty for them). The cases that hand anything to `PruneSandbox` or to `PruneCall::env` are 30, 31 and 60 and no other: the cases 25 to 29 use `pero_acceptance::Sandbox` with the launcher and a script, and the other acceptance cases start nothing. Each check was read, and then the three cases ran.

1. `link`, every entry below the folder of `S` is a folder or a regular file with one name. The entries are the ones that `PruneSandbox::new()` makes (`spaces`, `apps`, `output`, `home` with `keep`, and `clock`) and the empty folder `data`, which the test creates. Nothing is at `bin`: `S.below("bin/pero")` builds a path and creates nothing. The main file of case 60 is not below the folder. Passes.
2. `front`, what stands in front of the word `prune`. Nothing does. Passes.
3. `text`, every argument and every value of a variable is a plain word or a path of the sandbox. The one argument is `--step`, a plain word. The values: `S.below("bin/pero")` for `PERO_VAR_PERO_EXE` and the text of `S.data_root()` for `PERO_VAR_PRUNE_DATA_ROOT`, both paths of the sandbox; `30d`, `90d` and `100` in case 30; `backups`, `m`, `kept` and `eu` in case 60; and the path of the clock file, which the sandbox sets itself as `PERO_TEST_CLOCK`. Passes for the three cases. With `s3://b` this is the check that refused case 60.
4. `name`, the name of every pair is made of `A` to `Z`, `0` to `9` and `_`, does not begin with a digit and is not `PERO_TEST_CLOCK`. The names are `PERO_VAR_PERO_EXE`, `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_LOGS`, `PERO_VAR_PRUNE_KEEP_RUNS`, `PERO_VAR_PRUNE_MAX_SIZE_MB`, `PERO_VAR_BUCKET`, `PERO_VAR_MY_PRUNE_X`, `PERO_VAR_PRUNES` and `PERO_VAR_REGION`. Passes.
5. `home`, `HOME` is a path of the sandbox, or absent through `without_home` alone. The calls use `.without_home()` and hand over no pair named `HOME`. Passes.
6. `root`, a call with `--step` has `PERO_VAR_PRUNE_DATA_ROOT` with a path of the sandbox. It has: `step_vars` writes `Config::data_root()`, and `Config::load` keeps the text of a root as it was given, so the value is the text of `S.data_root()` byte for byte. Passes.
7. `config`, every configuration file that the call names was written by `write_config` of this sandbox. The calls name none: no `--config` and no `PERO_CONFIG`. Passes.

The other panics of the helper were looked at as well: `PruneSandbox::new()` refuses the user id 0, and the loop never runs as root; `S.below("bin/pero")` is a path of the sandbox without a quote, a backslash or a control character; `write_config` is not called; and every result is looked at, with `.unchanged()`.

What the command makes of these values is held by frozen cases of 233: a `PERO_VAR_` name that does not begin with `PERO_VAR_PRUNE_` is ignored (case 19), a step without a rule removes nothing (case 20), a step without `HOME` works (case 66 (a)), and an empty data root stays unchanged with the exit code 0 (case 10).

An implementation that let the `/bin/false` or the `/` of the main file win would hand that value to the sandbox, which takes the last value of a name and refuses it by the check `text`, and for the data root also by the check `root`, before anything is started. So the wrong form of case 60 fails without a cleanup of `/`.

**N2 (P3). Section 7 does not say which of the daemon’s cases holds the gate.** Section 7 now says at its second case (no apps root, no `system/prune`; the folder is made, and the next start writes it) that this is the case that holds the wiring of the gate, why only a case under a daemon can, and that 300 does not drop it. The second case that the review offers, a default command without a secret whose program is not found, is named as possible and left to the design of 300: it is no new obligation of this specification.

**N3 (P3). A refused definition is visible only in the log of the start.** Section 7 has a paragraph for 300, marked as a note and not a statement of this task: once the engine offers a notification without a run (202, which 222 needs for the same purpose), 300 could send the default failed notification of the system space when the answer is `Refused`. It says the two limits: it helps only where a command without a secret is configured, and not where that command is itself the finding. D8, D15 and step 7 are unchanged.

**N4 (P3). A default command without a secret whose working directory starts with `./`.** A3 names the configuration for the person, in `docs/open-questions.md` and in one sentence of section 14: the system space takes such a command, the built-in workflow has no source, so the check finds it at every start, and that daemon has no cleanup workflow until the command is changed. `system_notify` and D18 are unchanged. To leave the command out as well would reopen a decision that the review confirmed, and it would take the command from a workflow that an administrator applies to the system space with a source; A3 says that this is the other way.

### Changed beyond the four findings

- Section 15 of the specification and A13 said that no `pero` binary was built and that the cases which need it were not run. Both are no longer true, so both now say what ran. No statement rests on them.
- Nothing else. The decisions, the statements, the interface of section 5, sections 7 (but for the two additions) and 8, the board rows of section 13 and the 62 cases with their numbers are as design review 2 read them.

### The prototype of iteration 3

In `target/design3-231/copy/`, a copy of the scratch copy of iteration 2, with its own build folder. No file of the worktree’s own sources was changed. The copy differs from the worktree in the prototype of `pero-ops` of iteration 2 and in one new target, `tests/acceptance/tests/ops_system_space/`, with two files: the cases 30, 31 and 60 and a test for the value of iteration 2, and the cases 25 to 29 with a copy of what they need of the fixture of `engine_core_real`.

What ran, each with the pinned toolchain, offline, with its output in a file below `target/design3-231/`:

- `df -h /System/Volumes/Data` before the build: 82 GiB free.
- `cargo build --workspace --bin pero`: exit code 0 (`build-pero.txt`).
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed (`case-67.txt`).
- `cargo test -p pero-acceptance --test ops_system_space -- --nocapture --test-threads 1` with the first file: 4 passed (`proto-1.txt`). With the second file and the filter `wrapper::`: 5 passed (`proto-2.txt`). The whole target: 9 passed, 0 failed, in 0.56 s (`proto-3.txt`).

What it showed is section 15 of the specification. In short: the eight cases with a real process pass as they are written, on macOS, and the value `s3://b` is refused by the sandbox with the message that design review 2 predicted.

Its limits:

- macOS alone. The `sh` of the cases 25 to 29 was the one of macOS; in case 28 it ended with 127, and the case asks only for a code that is not 0.
- The tests of the prototype are shorter than the acceptance tests will be and use `unwrap`. They assert what the cases say, not more.
- The space file of the fixture was written from the pairs as TOML basic strings, which holds for the paths of a temporary folder, also for the folder `a b$c` of case 26. An empty space file was accepted in case 28.

### Not run

- Nothing on Linux. No daemon. No whole check: a design changes no source of the worktree.
- Sections 7 and 8: they are requirements on 300 and on `142-config-system-space`, and no `Space` named `system` exists yet.
- The acceptance cases in the test process that iteration 2 did not run as written (case 58 (c) as one call, and `MY_PRUNE_X` outside case 60) were not run as such in this iteration either, apart from `MY_PRUNE_X`, which case 60 of the prototype passed on.

### For the design reviewer

- N1 is answered in `test-cases.md` alone, and the answer ran. N2 to N4 are each one addition at the place that the review named.
- `git diff 5e2ce43 -- tasks/231-ops-system-space/spec.md` shows every changed line of the specification: the opening, two places of section 7, one line of section 14 and section 15. Section 8 is not among them.

### For the acceptance test author

This adds to the list of iteration 2, which stands.

- Every value that a case hands to `PruneCall::env` is a plain word or a path of the sandbox; the block “`pero prune --step`” of the test cases lists them. The sandbox panics before it starts anything when one is not.
- The main file of case 60 is written by the test into a `TempDir` of its own, not with `PruneSandbox::write_config` and not below the folder of the sandbox, and no call names it.
- The calls of the cases 30, 31 and 60 use `.without_home()` and `.unchanged()`, and `S.below("bin/pero")` only builds the path.
- In the fixture of the cases 25 to 29 the space file is TOML text that the test writes from the pairs of `system_vars`; `Spaces::load` comes after the file is written.

### Safety

- `ls -d ~/.pero` at the start and at the end of the session: the folder does not exist.
- The `pero` binary of the scratch copy was built. It was started only by tests: as `pero wrapper` through the launcher of the harness, and as `pero prune --step` through `PruneSandbox` alone, in its own temporary folders. It was never started by hand. The program of the step in the cases 25 to 29 was a script, so no step of a test ran `pero`.
- No `rm` was run, nothing was pushed, no pull request was opened, no process was stopped by hand, and none is left.

### Leftovers

- `target/design3-231/` in the worktree, ignored by git: the scratch copy of the sources (`copy/`) and five output files (`build-pero.txt`, `case-67.txt`, `proto-1.txt`, `proto-2.txt`, `proto-3.txt`). Its build output, 1.8 GiB, was cleared with `cargo clean`; the sources and the outputs can only be removed with `rm`, so they stay. They go with the worktree.
- `target/design2-231/` and `target/design1-231/`, as before.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 3 and from section 6 of `design-review-3.md`, before development. No implementation code of the task was read: there is none. Before the tests were written, main (`e354354`) was merged into the task branch, locally and without a conflict (merge commit `75255ee`), so that the tests are built against the harness of 027 and the engine of 201.

### The files

One new target, `tests/acceptance/tests/ops_system_space/`, with nine files. No existing file below `tests/acceptance/` is changed, `tests/acceptance/Cargo.toml` and `tests/acceptance/src/` included.

| File | What it holds |
| --- | --- |
| `tests/acceptance/tests/ops_system_space/main.rs` | The description of the target, the rules T1, T2, T6 and T7 as the target keeps them, and the modules |
| `tests/acceptance/tests/ops_system_space/support.rs` | The conventions of `test-cases.md`: the texts, the names, `TMP`, `ROOT`, `STORE`, `TREE`, the checks `PASS`, `NEVER`, `REPORT` and `REAL`, `ENV`, `ENVN`, `CFG`, `MAIN`, `NEW`, and the helpers that take an answer apart |
| `tests/acceptance/tests/ops_system_space/definition.rs` | The cases 1 to 6, 54 and 55 |
| `tests/acceptance/tests/ops_system_space/vars.rs` | The cases 7 to 13 and 51 to 53 |
| `tests/acceptance/tests/ops_system_space/store.rs` | The cases 14 to 24 |
| `tests/acceptance/tests/ops_system_space/refused.rs` | The cases 56 to 59 |
| `tests/acceptance/tests/ops_system_space/fixture.rs` | `FIX(program)`: the copy of what the cases 25 to 29 need of the fixture of `engine_core_real`, the programs `RECORD(code)` and `HOLD`, and a secret provider without secrets |
| `tests/acceptance/tests/ops_system_space/wrapper.rs` | The cases 25 to 29 |
| `tests/acceptance/tests/ops_system_space/step.rs` | The cases 30, 31 and 60 |

### The tests

41 tests, one for each of the 41 acceptance cases. The number in a name is the number of the case. A case with variants is one test that makes a new temporary folder for each variant.

| Case | Test | Statement |
| --- | --- | --- |
| 1 | `definition::case_01_the_text_is_the_text_of_the_specification` | W1 |
| 2 | `definition::case_02_layer_1_reads_the_workflow_of_the_specification` | W2 |
| 3 | `definition::case_03_layer_2_passes_in_a_space_with_the_two_variables` | W3 |
| 4 | `definition::case_04_layer_2_passes_with_the_variables_of_the_rules_beside_the_two` | W3 |
| 5 | `definition::case_05_layer_2_names_a_variable_that_the_space_lacks` | W4 |
| 6 | `definition::case_06_layer_2_finds_an_apps_root_at_which_nothing_is` | W5 |
| 7 | `vars::case_07_the_key_of_the_executable` | V1 |
| 8 | `vars::case_08_without_rules_the_pairs_are_the_executable_and_the_data_root` | V2, V7 |
| 9 | `vars::case_09_with_rules_the_pairs_of_step_vars_follow_the_executable` | V2 |
| 10 | `vars::case_10_a_text_that_is_no_path_of_an_executable_is_refused` | V3 |
| 11 | `vars::case_11_a_path_is_taken_as_it_is_written` | V3 |
| 12 | `vars::case_12_every_pair_is_a_variable_that_a_space_may_have` | V2, V4 |
| 13 | `vars::case_13_the_step_reads_the_pairs_as_the_settings_of_the_configuration` | V5 |
| 14 | `store::case_14_a_workflow_that_is_missing_is_checked_and_written` | E1, E2, E3, E11 |
| 15 | `store::case_15_the_definition_that_is_there_is_kept` | E4, E13, D4 |
| 16 | `store::case_16_an_earlier_built_in_definition_is_not_replaced` | E4, E13, D5 |
| 17 | `store::case_17_a_definition_that_somebody_changed_is_kept` | E4, E13, D5 |
| 18 | `store::case_18_the_hash_decides_before_the_way_the_definition_came` | E4 |
| 19 | `store::case_19_a_workflow_that_cannot_be_read_is_an_error_and_nothing_is_written` | E5, E13, D6 |
| 20 | `store::case_20_a_store_that_cannot_be_read_is_an_error` | E5, E13 |
| 21 | `store::case_21_a_definition_that_the_store_refuses_is_an_error` | E6, E11 |
| 22 | `store::case_22_a_store_that_cannot_be_written_is_an_error` | E6 |
| 23 | `store::case_23_a_workflow_that_was_removed_is_checked_and_written_again` | E7, E11, D4 |
| 24 | `store::case_24_nothing_beside_the_definition_is_touched` | E7, E8, D16 |
| 25 | `wrapper::case_25_the_step_starts_the_executable_of_the_space_with_prune_and_step` | W6, W7, W8, W3 |
| 26 | `wrapper::case_26_a_path_with_a_space_and_a_dollar_sign_is_started_as_it_is` | W6 |
| 27 | `wrapper::case_27_a_cleanup_that_fails_is_a_failed_run_with_one_attempt` | W8, D14 |
| 28 | `wrapper::case_28_without_the_variables_the_check_refuses_and_the_step_starts_nothing` | W8, W4, D8, D15 |
| 29 | `wrapper::case_29_the_step_is_stopped_after_three_hours` | W9, T6 |
| 30 | `step::case_30_the_step_reads_the_rules_of_the_configuration_from_its_variables` | V6 |
| 31 | `step::case_31_the_step_without_rules_reads_none` | V6 |
| 51 | `vars::case_51_the_variables_of_the_main_file_follow_in_the_order_of_their_keys` | V2, V7 |
| 52 | `vars::case_52_the_names_of_the_daemon_are_not_taken_from_the_main_file` | V2, V7, D12 |
| 53 | `vars::case_53_the_system_space_takes_the_commands_that_name_no_secret` | N1, N2 |
| 54 | `definition::case_54_the_definition_extends_the_default_notifications_of_its_space` | W10 |
| 55 | `definition::case_55_a_default_notification_that_the_space_cannot_run_is_a_finding` | W11, D18 |
| 56 | `refused::case_56_a_report_with_a_finding_refuses_the_definition` | E11, E12, D8 |
| 57 | `refused::case_57_only_a_report_of_both_layers_passes` | E11, E12, D19 |
| 58 | `refused::case_58_the_real_check_decides_whether_the_definition_is_written` | E11, E12, D4, D8, D13, D18 |
| 59 | `refused::case_59_the_function_does_not_read_the_text_itself` | E9, E12, D16 |
| 60 | `step::case_60_no_prune_key_of_the_main_file_reaches_the_step` | V6, V7, D12 |

### The points of design review 3, section 6

- No file of the target holds the texts `pero_exe`, `get_program`, `get_envs` or `current_exe`; a search for them, and for `Command::` and `process::`, finds nothing. The target builds no command and takes no path of the real executable.
- Cases 25 to 29: the fixture is a copy in `fixture.rs`; the folder of the sandbox is the parent of `apps_root()`; the space file `conf/spaces.d/ops.toml` is written before `Spaces::load`; the program is a shell script in the folder of the sandbox. Case 28 looks at the call with the real check first and then writes with `PASS`; its exit code is only “not 0”. Case 29 moves the clock file of the sandbox alone. With the retries of 201 on main, the cases 27 to 29 still find exactly one attempt.
- Cases 30, 31 and 60: the data root is made empty by the test, and the test writes nothing else below the folder of the sandbox; every value handed to `PruneCall::env` is a pair of `system_vars`, so a plain word or a path of the sandbox; the calls are `.behind(&["--step"])`, `.without_home()`, `.run().unchanged()`; the main file of case 60 lies in a `TempDir` of its own and is given to `Config::load` alone; only the named lines are compared; no marker is written.
- Case 51 keeps `s3://b` in the test process.
- Case 58 (c) is written as one call, as the case says, and holds: the write behind the real check is refused with the list `TELL`, `CHAT` and done with the `commands` of `system_notify`.

### What ran, and against what

The target cannot be built on the branch until the developer adds the code of the task to `pero-ops`. So it ran against a stand-in: a scratch copy of the worktree at the merge commit `75255ee` (so with main `e354354`), in `target/acc-231/copy/`, with its own build folder `target/acc-231/build/`. The copy differs from the worktree in three files of `crates/pero-ops/src/`: `system.rs`, a model of section 5 that was written from the specification alone; `system/prune.yaml`, a copy of `tasks/231-ops-system-space/prune.yaml`; and the export lines in `lib.rs`. The product code of the prototype in `target/design3-231/` was not copied and not read for it. The stand-in never entered the source tree or a commit.

All on macOS, with the pinned toolchain, each with its output in a file below `target/acc-231/out/`:

- `df -h /System/Volumes/Data` before the builds: 78 GiB free at the start, 71 GiB at the last reading.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before every other test run on the tree: 1 passed.
- The 33 cases in the test process alone (`definition::`, `vars::`, `store::`, `refused::`): 33 passed at the first run.
- The whole target, `cargo test -p pero-acceptance --test ops_system_space`: 41 passed and 0 failed at the first run, before `cargo fmt` and one change for the linter (a comparison with a slice in case 29). With the files as they are committed: 7 more runs, 41 passed and 0 failed each time. Four of them came before the deliberate faults, one of these with `--test-threads=1`; one was with the stand-in that holds the faults and none turned on; and two came after the clean stand-in was put back. A run takes under 2 seconds.
- `cargo fmt --all -- --check` in the copy: no difference. `cargo clippy -p pero-acceptance --all-targets -- -D warnings`: no finding.
- `cargo test -p pero-acceptance --no-run`: every target of the acceptance crate builds with the new target in place.
- `diff -r` between `tests/acceptance` of the copy and of the worktree: no difference, so the committed files are the files that ran.

### The deliberate faults

Each fault was put into the stand-in, alone, and the whole target ran. 56 faults ran: 51 were caught and 5 survived. One more fault was prepared and did not run (see “Refused”). The faults in the text of the definition and in the constants were each a change of the stand-in and a new build; the others were branches of one stand-in, one of which a variable of the test process turned on.

Caught, 51, each with the cases that failed:

- The text of the definition (6): another `cron` (1, 2, 14, 17); `timeout: 4h` (1, 2, 14 and 29, the last after the 25 seconds of `HOLD`); the variable without its quotes (1, 2, 14, 26); a `notify` block with `mode: replace` (1, 2, 14, 54, 55, 58); `vars` with `PERO_EXE` alone (1, 2, 5, 14, 28, 58); the command without `--step` (1, 2, 14, 25, 26, 27).
- The constants (2): `PERO_EXE_VAR` equal to `PRUNE_EXE` (2, 7, 8, 9, 11, 13, 25 to 27, 29 to 31, 51, 52, 60); `PRUNE_WORKFLOW_NAME` equal to `cleanup` (1).
- `system_vars` (17): the executable last (8, 9, 11, 25, 51, 52); no refusal of the empty text (10); `NotAbsolute` before `ControlCharacter` (10); U+007F not taken as a control character (10); the text of the error escaped (10); `./pero` accepted (10); a trailing `*` cut off (11); a path that must exist (8, 9, 11 to 13, 30, 31, 51, 52, 60); the rules not passed on (9, 13, 25, 30); the variables of the main file not passed on (51, 52, 60); in the reverse order (51, 52); a value with a `/` dropped (51); `PERO_EXE` of the main file wins (52, and 60 by the refusal of the sandbox before anything started); only the five known names reserved, so `PRUNE_EXTRA` is passed on (13, 52, 60); the prefix `PRUNE` without `_` (52); every key that holds `PRUNE_` reserved (52, 60); `reserved` empty (52).
- `system_notify` (5): the places counted among the commands left out (53); a command with a `workdir` dropped (53); the commands kept with their secrets cut off (53); a command with one secret taken (53, 58); `with_secrets` empty (53).
- `ensure_built_in` (21): `through` decides before the hash (18); an earlier built-in definition replaced (16); `EarlierBuiltIn` and `Changed` exchanged (16, 17); every other text with `through` `BuiltIn` reported as `Current` (16); an unreadable workflow written over (19, 20); no check (14 to 17, 19, 21, 23, 24, 28, 56 to 59); a report passes without a finding, whatever its layers (57); with the layer `file` alone (57); only with exactly the two layers in the order `file`, `environment` (57); not with the layer `probe` (57); findings for no step ignored (28, 56, 58); the check called before the read (15 to 20, 23, 24); the check given other bytes (14 to 17, 19, 21 to 24, 28, 56, 59); `through` `Reload` (14, 16, 23); `accepted_by` a user (14); a source root (14); `damaged` always `None` (24); the report of `Refused` without its findings (28, 56, 58, 59); the fixed names `system` and `prune` for the read and the write (25 to 29, 59); the fixed names in the errors (28, 59); `accepted_at` of a kept record replaced by `now` (15, 16, 18, 24).

Survived, 5, each with a proposal:

- U+0085 and the other control characters above U+007F are not refused (`char::is_ascii_control` in place of `char::is_control`). Case 10 has a line feed, a tab and U+007F, which both functions refuse. Proposal: one more text in unit case 33, `/a` followed by U+0085, with the answer `ControlCharacter`.
- A finding of the layer `probe` does not refuse the definition. No acceptance case has a report whose only finding is of that layer: `check_file` runs no probe, and the reports of `REPORT` in the cases 56 and 57 have a finding of the layer `environment` or none. Proposal: a third report in unit case 61, with the layers `file`, `environment` and `probe` and one finding of the layer `probe`, with the answer `Refused`.
- A record with `through` `Reload` is reported as `EarlierBuiltIn`. Case 17 has `Apply` alone. Proposal: nothing new; unit case 35 has the copy with `Reload` and expects `Changed`.
- The message of `EnsureError::Unreadable` is another text. Proposal: nothing new; unit case 36 holds the message.
- The message of `EnsureError::NotAccepted` is another text. Proposal: nothing new; unit case 37 holds the message.

### Departures from `test-cases.md`

No case was bent and none is missing. Where a case leaves a value open, or where a test asserts something that the case does not say, it is listed here.

- Case 2 also asserts what the members mean (`max_runs()`, `on_overlap()`, `notify_mode()`, and the `step_settings` with one attempt of 10 800 seconds), and that the command is `STEP_VAR_PREFIX` and `PERO_EXE_VAR` between `exec "$` and `" prune --step` (W6).
- Case 8 also asserts that the data root of `C` is the text that the test gave.
- Case 12 also asserts that there is a pair at all. Case 13 also asserts that `from_config` has no rule in (a) and the three rules in (b) and (d).
- Cases 14 and 57 also assert that the check was called once in each variant that calls it. Case 22 asserts nothing about the calls of `PASS`: the case names none.
- Cases 17, 18 and 24: every `accept_workflow` of the test is by the user `alice`, through `Apply`, with the source root `TMP/clone`, a text below the temporary folder at which nothing is; the case names a source root in 17 alone. Case 18 accepts at `T1`.
- Case 24: the paused state is changed at `T1` by `alice`, the last interval is `T1` to `T2`, the two other workflows hold one comment line each, and the removal of (b) is by the daemon at `T2`. The comparison of the tree covers the names of before and of after the call, so a new entry outside `DIR` fails the test too. The test also reads the two other workflows back (D16).
- Case 25 also asserts `VARS` itself: the three pairs `PERO_EXE`, `PRUNE_DATA_ROOT` and `PRUNE_KEEP_RUNS`.
- Case 28: the space file of `ops` is an empty file. “Name” is read as: exactly one of the two findings holds the text `PERO_EXE` in its message, and exactly one holds `PRUNE_DATA_ROOT`.
- Case 29: before the clock moves, `active_runs()` is exactly the one run.
- Case 58: the second call of (c) is at `T1`; the case names no time.
- Case 60: “the first line names the data root” is read as: the line holds the text of the data root. Case 30 compares the whole first line.
- T1 and reading case 43 ask for no path outside a temporary folder of the test. The target holds such texts where the cases themselves name them, and no test opens one: `/nonexistent-231`; the executables that `system_vars` is given, such as `/opt/pero`; and the values `/bin/false` and `/` of `VARS_TEXT`, which belong to keys that the system space does not take. `main.rs` says so under T1.

### Not verified

- Nothing on Linux. The `sh` of the cases 25 to 29 was the one of macOS.
- The tests ran against the stand-in, not against the code of the task: a difference between the stand-in and the code that the developer writes shows at the first run of the target on the branch.
- The other targets of the acceptance crate were built and not run, except `case_67` of `ops_wire_prune`. `scripts/check.sh` was not run: on the branch the new target does not build yet.
- The unit, reading and command cases (32 to 50, 61, 62) are not acceptance tests and were not written or run.

### Refused

- One fault run was refused by the permission check of the session and was not run in another form: the fault that passes the `PRUNE_` keys of the main file on. With it, case 60 hands `PERO_VAR_PRUNE_DATA_ROOT=/` to `PruneSandbox`, which refuses the value before it starts anything; the check of the session does not rest on that. By reading, the cases 12 (the key comes twice), 13 (c) and (d) and 52 fail for it in the test process. A neighbour of it ran and was caught: `PRUNE_EXTRA` passed on.
- One fault was not seeded on purpose: a command that names the program `pero` itself. A step of the cases 25 to 29 must never be able to run the cleanup (T4).

### Safety

- `ls -d ~/.pero` at the start and at the end of the session: the folder does not exist.
- The `pero` binary of the scratch copy was built by the harness. It was started only by tests: as `pero wrapper` through the launcher of the harness, and as `pero prune --step` through `PruneSandbox` alone, over an empty data root in its own temporary folder. It was never started by hand. The program of the step in the cases 25 to 29 was a script.
- No `rm` was run, nothing was pushed, no pull request was opened, no process was stopped by hand.

### Leftovers

- `target/acc-231/` in the worktree, ignored by git: `src.tar` (the archive of the merge commit), `copy/` (the scratch copy with the stand-in), `out/` (the output files) and `faults/` (the clean stand-in, the stand-in with the faults and the text of the definition). The build folder `target/acc-231/build/` was cleared with `cargo clean`. The rest can only be removed with `rm`, so it stays. It goes with the worktree.

## Development 1

Development, iteration 1, from `spec.md` of design iteration 3. The stand-in of the acceptance test author and the prototypes of the designer were not read.

### What was built

- `crates/pero-ops/src/system/prune.yaml`: a copy of `tasks/231-ops-system-space/prune.yaml`, made with `cp`. `cmp` of the two files finds no difference, and `shasum -a 256` gives `70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba`, the hash of section 4.
- `crates/pero-ops/src/system.rs`, the private module `system`, about 180 lines of code without comments: the three constants of section 5.1; `SystemVars`, `SystemVarsError` and `system_vars` (V2, V3, V7); `SystemNotify` and `system_notify` (N1, N2); `Ensured`, `Kept`, `EnsureError` with the two boxed sources, and `ensure_built_in` (E1 to E13). The function calls `accepted_workflow` once, then the check once when the answer is `Ok(None)`, then `accept_workflow` once when the report has no finding and both layers `file` and `environment`. The module names nothing of `std::fs`, of `pero_preflight` and of `pero_workflow`, reads no clock and logs nothing (C2).
- `crates/pero-ops/src/system/tests.rs`: the unit cases 32 to 38, 61 and 62, one test each, with `FAKE`, a `WorkflowStore` that keeps the list of calls and fails the test in every method but the two.
- `crates/pero-ops/src/lib.rs`: the module, the exports of every name of section 5 from the crate root, and the crate documentation: the section “The system space” with the points of C4, and the sentence on what the crate creates with the words on the built-in definition.
- `crates/pero-ops/Cargo.toml` and `Cargo.lock` are unchanged (C3).

### Departures from the specification

None in the product code. In the unit tests, beyond what the cases name:

- Case 33 has two more texts, `/a` followed by U+0085 and `/a`, U+009F, `b`, with the answer `ControlCharacter`. V3 makes the statement (`char::is_control`), so nothing was invented.
- Case 61 has three more reports: the three layers with one finding of the layer `probe`, the layer `environment` alone, and no layer, each with the answer `Refused`. E11 makes the statement (“its `findings` are empty”).
- Case 35 has five copies and not three: the hash of the text with `Apply` and with `BuiltIn` (`Current`), another hash with `BuiltIn` (`EarlierBuiltIn`), with `Reload` and with `Apply` (`Changed`).
- Case 62 also holds that with `VARS_TEXT` and the three rules every key of `pairs` comes once and `PRUNE_KEEP_RUNS` is the `90d` of the daemon.

The five faults that survived the acceptance tests are each held by one of these tests: U+0085 by case 33, the finding of the layer `probe` by case 61, `Reload` by case 35, and the two messages by the cases 36 and 37. The faults themselves were not seeded into the code: that the tests fail for them is by reading.

### What ran

All on macOS, with the output in files below `target/dev1-231/`.

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `df -h /System/Volumes/Data`: 67 GiB free at the start, 65 GiB before the whole check.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before the acceptance target and before the whole check: 1 passed.
- `cargo test -p pero-ops system`: the 9 unit tests of the task passed (11 with the two tests of `prune` whose names hold the word).
- `cargo test -p pero-acceptance --test ops_system_space`: three runs, 41 passed and 0 failed each time.
- `scripts/check.sh`: the first run was red at the linter, for two `clone` of a `ContentHash`, which is `Copy`, in the unit tests; they were removed. The second run is green: 90 test programs, 4360 tests passed, 0 failed, 0 ignored. In `platform_walk` the swap case 23 answered `Changed` 6 times and case 24 not at all; both passed, and no other case named `Changed`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: no finding.
- The `pero` binary was started only by the tests, as `pero wrapper` through the launcher of the harness and as `pero prune --step` through `PruneSandbox`. Never by hand.

One command of this session was a chain with `;` against the rule of the session: `cargo fmt --all`, the unit tests and a `tail` in one line. Nothing else was chained afterwards.

### Not verified

- Nothing ran on Linux itself: the Linux run is the lint for the Linux target alone.
- No daemon was started; sections 7 and 8 of the specification are the tasks 300 and `142-config-system-space` and were not built.
- The five surviving faults were not seeded (see above).

### Refused

Nothing was refused.

### Leftovers

- `target/dev1-231/` in the worktree, ignored by git: the output files `fmt.txt`, `unit-1.txt`, `case67.txt`, `acc-1.txt` to `acc-3.txt`, `check-1.txt`, `check-2.txt`, `clippy-ops.txt` and `clippy-linux.txt`. They can only be removed with `rm`, so they stay and go with the worktree.
- The build output of the worktree in `target/debug/` and `target/x86_64-unknown-linux-gnu/`.

## Code review 1

The findings, the seeded faults and what ran are in `code-review-1.md`. Verdict: changes requested, for four P2 findings on the unit tests (F1 to F4), each a seeded fault that breaks a statement and passes every test; three P3 findings for the backlog. The product code has no finding above P3.

### Leftovers

- `target/cr1-231/` in the worktree, ignored by git, 58 MB: `src.tar` (the archive of the head commit), `copy/` (the scratch copy, whose `crates/pero-ops/src/system.rs` holds the 18 faults as branches that a variable turns on), `out/` (the output of the check, of the test runs, of each fault and of the Linux run) and `linux/` (the two scripts of the container). The build folder `target/cr1-231/build/` was cleared with `cargo clean` and is gone. The rest can only be removed with `rm`, so it stays and goes with the worktree.
- The build output of the worktree itself, in `target/debug/` and `target/x86_64-unknown-linux-gnu/`, as `scripts/check.sh` and the lint for the Linux target write it.
- The empty folder `u231` at the top of the Docker volume `pero-linux-target-137`: the build folder of the Linux run, cleared with `cargo clean` inside the container. The volume `pero-linux-cargo` was used with `--offline`: nothing was downloaded into it.

No source file of the worktree was changed: the faults lived in the scratch copy alone. Nothing was removed with `rm`, nothing was refused, no container is left, and nothing that I started still runs. `ls -d ~/.pero` at the start and at the end: the folder does not exist.

## Development 2

Development, iteration 2, for `code-review-1.md`. The four P2 findings are on the tests and are closed in `crates/pero-ops/src/system/tests.rs`. No new assertion showed a fault in the product code, and no behaviour of the product code changed.

### The findings, fault by fault

Each fault was seeded once into `crates/pero-ops/src/system.rs` of the worktree, in the form the review gives, alone; `cargo test -p pero-ops system` ran; the line was put back, and `git diff --exit-code` showed an empty unstaged diff before the next one. The new assertions were staged before the first fault, so the unstaged diff was the fault alone.

| Finding | Statement | The new assertion | The fault that was seeded | What failed |
| --- | --- | --- | --- | --- |
| F1 | V7 | Unit case 62: a main file with the keys `PERO_EX`, `PERO_EXE`, `PERO_EXE_DIR` and `PERO_EXECUTABLE`. The three other keys are pairs, in the order of the keys, and `reserved` is `PERO_EXE` alone | `starts_with(PERO_EXE_VAR)` in place of the comparison for equality. The `PRUNE_` part of the line was not touched | Case 62, at the comparison of the pairs |
| F2 | N1, A3 | Unit case 62: a list of a command with a secret and the `workdir` `./tools` and a command without a secret and the same `workdir`. The second is the one command that is taken, and `with_secrets` is `[0]` | A command without a secret whose `workdir` starts with `./` is not taken and is counted in `with_secrets` | Case 62, at the comparison of the commands |
| F3 | E11 | Unit case 61: one more report, with the layers `file` and `environment` and one finding of the layer `file`. The answer is `Refused`, and the list holds the read and the check alone | `passes` takes a report whose findings are all of the layer `file` as one without a finding | Case 61: the fake store fails the test, because `accept_workflow` was called |
| F4 | V3, V2 | Unit case 33: two paths with characters outside ASCII (a Latin letter with an accent; Chinese and Cyrillic letters, a space and a character outside the basic plane). Each gives the two pairs of the daemon with the text unchanged, and no reserved key | Every character outside ASCII is refused as a control character | Case 33, at the `unwrap` of the answer for the first of the two paths |

Each assertion rests on the statement the review names; none needed a statement that the specification does not make. The forbidden fault was not seeded in any form.

### The P3 findings

- F5: taken, as a rename. The private constant of `crates/pero-ops/src/system.rs` is now `DAEMON_KEY_PREFIX`, with one more sentence in its comment that says how it stands to the prefix of the settings of the cleanup. Its value and its one use are unchanged. The two are not built from one another: that would change `crates/pero-ops/src/prune/settings.rs`, which is more than a line.
- F6: taken, because it cost nothing. The unit cases 36 and 37 compare the text of the cause with the text of an error of the store that the test builds itself, and no longer with a wording of `pero-state`.
- F7: left. The three roots of `config()` stay fixed texts that nothing opens; the expected pairs of four tests name the text of the data root.

### What ran

All on macOS, with the output in files below `target/dev2-231/`.

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `df -h /System/Volumes/Data` before the whole check: 53 GiB free.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-ops`, without a fault: 67 passed, the 9 of the task among them.
- The four runs with a fault: 10 passed and 1 failed each time, the test of the table.
- `cargo test -p pero-acceptance --test ops_system_space`: 41 passed, 0 failed.
- `scripts/check.sh`, once: green, 90 test programs, 4360 tests passed, 0 failed, 0 ignored. In `platform_walk` the swap case 23 answered `Changed` 193 times and case 24 not at all; both passed, and no other case named `Changed`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: no finding.
- `git diff --exit-code 71f92c8 HEAD -- tests/acceptance`: no difference.

### Not verified

- Nothing ran on Linux itself in this iteration: the lint for the Linux target alone.
- The frozen target did not run with the four faults: the review found that it passes for them, and the faults were seeded here only to see the unit tests fail.

### Refused

Nothing was refused.

### Leftovers

- `target/dev2-231/` in the worktree, ignored by git: the output files `case67.txt`, `unit-clean.txt`, `fault-f1.txt` to `fault-f4.txt`, `acc-1.txt`, `check-1.txt` and `clippy-linux.txt`. They can only be removed with `rm`, so they stay and go with the worktree. `target/dev1-231/` is as iteration 1 left it.

## Code review 2

The rulings and what ran are in `code-review-2.md`. Verdict: approved. F1 to F4 are closed: each of the four faults of review 1, seeded again in the same form, fails one unit test. F5 and F6 are closed; F7 stays a P3 for the backlog. No new finding above P3.

### Leftovers

- `target/cr1-231/` in the worktree, ignored by git, 58 MB, as review 1 left it with one change: its scratch copy `copy/` was brought to the new head, so `copy/crates/pero-ops/src/system/tests.rs` is the file of `559eb8e`, and `copy/crates/pero-ops/src/system.rs` is the file of `559eb8e` with the 18 fault switches of review 1.
- `target/cr2-231/` in the worktree, ignored by git, under 1 MB: `out/` (the output of the test runs, of each fault, of the format check, of the lint and of the Linux run) and `faults/` (the product file with the switches as review 1 left it, and the difference between the product file of the new head and the one with the switches). Its build folder `target/cr2-231/build/` was cleared with `cargo clean` and is gone.
- Both folders can only be removed with `rm`, so they stay and go with the worktree.
- The empty folder `u231` at the top of the Docker volume `pero-linux-target-137`, cleared again with `cargo clean` inside the container. The volume `pero-linux-cargo` was used with `--offline`.

No source file of the worktree was changed, and the worktree's own build folders were not written. Nothing was removed with `rm`, nothing was refused, no container is left, and nothing that I started still runs. `ls -d ~/.pero` at the start and at the end: the folder does not exist.

## Publish

Attempt 1. No code and no test was changed.

- **Merge.** `origin/main` at `d19ed58` (task 152, pull request #68) was merged into the task branch at `7da820f` with an ordinary merge commit, `1c0c040`. No conflict; `docs/open-questions.md` merged by itself.
- **Case 67, alone and first.** `cargo test -p pero-acceptance --test ops_wire_prune case_67` on the merged tree: 1 passed, 46 filtered out.
- **`scripts/check.sh`, macOS, merged tree.** Ended with `==> all checks passed`: the dashboard check, formatting, the linter, the build and the tests. 106 `test result` lines, 4426 passed, 0 failed, 0 ignored. The output is `target/publish-231/check.log`.
- **Linux lint, merged tree.** Container `pero-linux-publish-231` (`docker run --rm --init`, `ubuntu:26.04`, rustc 1.101.0, the worktree read-only at `/src`): `cargo clippy --workspace --all-targets --locked -- -D warnings` ended with exit code 0 and no warning. The output is `target/publish-231/clippy-linux.log`, the script `target/publish-231/lint.sh`.
- **Frozen acceptance tests.** `git diff --exit-code 71f92c8 HEAD -- tests/acceptance/tests/ops_system_space` exits 0. Under `tests/acceptance/` the branch differs from `origin/main` only by the nine added files of `tests/acceptance/tests/ops_system_space/`.
- **Added lines.** A search of the added lines of `git diff origin/main...HEAD` for machine paths, account names and email addresses found three lines, none of them a finding: the invented path of test data in `crates/pero-ops/src/system/tests.rs` that F7 of code review 2 describes, the text of F7 itself, and the home folder of the test user inside the containers of integration 1.
- `ls -d ~/.pero` before the check: the folder does not exist.

### Leftovers

- `target/publish-231/` in the worktree, ignored by git: `check.log`, `clippy-linux.log`, `lint.sh`, `branch.diff` and the text of the pull request. It can only be removed with `rm`, so it stays and goes with the worktree.
- In the Docker volume `pero-linux-target-137`: the empty folder `/tgt/u231i`; `cargo clean` inside the container cleared its build folder `/tgt/u231i/t`. The volume `pero-linux-cargo` was used as it was. No container is left.
