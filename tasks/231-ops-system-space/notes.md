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
