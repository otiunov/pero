# 024-contracts-attempt-log-stop: notes

## Design 1

Design pass 1, iteration 1, on the task branch at main 040a26c. Written: `spec.md`, `test-cases.md`, this file, and the section `## 024-contracts-attempt-log-stop` of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed.

### What was read

The specifications, test cases and design reviews that the task names: 019 (with its design review 1), 123, 012, 113, 151, 158, 013 and 016; the notes of 221, section 12, from the branch of 221 (`git show`, saved to the scratch folder); the concept sections “Investigation commands”, “State files”, “Process tracking”, “Logs” and “Workflow definition”; the contract sources `state/step.rs`, `api/run.rs`, `api/log.rs` and `api/codec.rs`; the stub `crates/pero-api/src/stub/runs.rs`; the stub engine `crates/pero/src/engine.rs`; and every file that names `Attempt`.

### The prototype

All of it is under `target/design1-024/` of the worktree, which git ignores.

1. `git archive HEAD` of the task branch into `ws.tar`, unpacked into `ws/`: the workspace of main 040a26c.
2. In `ws/crates/pero-contracts/src/state/step.rs`: the member of section 4.1 of the specification.
3. `cargo check --workspace --all-targets --locked --keep-going`, repeated until it passed (`check-1.out` to `check-4.out`). The compiler named fifteen sites, and each got the line `log_stop: None,`: the eight of section 11 and the seven of section 9.1 of the specification.
4. In `ws/crates/pero-api/src/stub/runs.rs`: the setter of section 4.2.
5. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone (`case67.out`): 1 passed.
6. `cargo test --workspace --locked --no-fail-fast` (`test-1.out`): 3 576 passed, 1 failed, 0 ignored. The one failure is `contracts_state::schemas::case_45_the_schema_of_a_struct_inside_a_document_is_a_closed_object`.
7. One line in `ws/tests/acceptance/tests/contracts_state/schemas.rs`, line 3 of section 9.1; then `cargo test -p pero-acceptance --test contracts_state` (`case45.out`): 50 passed.
8. `cargo fmt --all --check` (`fmt.out`): it would change only the scratch probe. `cargo clippy --workspace --all-targets --locked -- -D warnings` (`clippy.out`): no warning.
9. `diff -ru` of `crates` and of `tests` between the worktree and `ws/` (`diff-crates.out`, `diff-tests.out`): the lines of the specification and nothing else.

**A departure from the launch rules, for the main session.** The rule says to keep the crate `pero` of a scratch copy unchanged. The copy differs from main in that crate by four added lines, `log_stop: None,`, two in `src/engine.rs` and two in `src/tests.rs`, because the workspace does not compile without them. Nothing else of the crate was touched, no `pero` binary was started by hand, and case 67 of 233 was run alone and passed after the four lines and before the run of the whole workspace.

### The probes

- `ws/tests/acceptance/tests/probe_024/main.rs`: a scratch test target of the acceptance crate of the copy, six tests, all passed (`probe-new-1.out` to `probe-new-3.out`). Every expected value of the cases of kind A is an assertion there or a text that it printed: the texts of A0, A1, A2, Y1, Y2, D0, D1, D2 and L, the readings, the errors, the schemas and the stub. It wrote its texts to `out/`.
- `probe-old/`: a small program with its own workspace and a path dependency on `crates/pero-contracts` of the worktree, so on the types of main. It wrote the schemas of main for `Attempt`, `StepState` and `RunDetail` to `out/`, against which the probe above compared the new ones, and it read the texts of the prototype with the types of main (`probe-old-2.out`):
  - `StepState::from_json` of Y1, of its line, of Y2 and of Y1 with `null`: `the step state is not valid: unknown field `log_stop`, expected one of `number`, `started_at`, `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process``;
  - of E3 and of Y1 without the member: read;
  - `serde_json::from_str::<Attempt>` of A1 and of A0 with `null`: the same error; of A0: read;
  - `decode_response::<RunShowRequest>` of D1: `ResponseError::Malformed { command: "run_show", status: 200, .. }`; of D0: read.

### Searches

- `git grep -n -E "(^|[^A-Za-z])Attempt \{" <commit> -- crates tests`, at 040a26c, at main 5d6634d and 666bd27, and on the branch of 137: 33 hits in 13 files on the three commits of main; the branch of 137 has the same hits outside `crates/pero-config/src/links.rs`.
- `git cat-file -e main:tasks/300-assembly/spec.md`, at 040a26c, 5d6634d and 666bd27: fails, so 300-assembly is not merged.
- `git diff --stat 040a26c main` over the files of sections 9.1 and 11 of the specification and the specifications of 012 and 013: none of them changed. Main changed `docs/open-questions.md` at its end (221, 155), which is why the section of this task stands after the section of 019.
- Each old text of section 8 of the specification, and each line that an edit there names, occurs once in its file (`grep -c`).

### Not run

- `scripts/check.sh` as a whole, because of its dashboard part; its Rust parts were run one by one, as listed above.
- Anything on Linux.
- The prototype on a main newer than 040a26c.

## Acceptance tests: work in progress

Step 2a, paused by the person before it was finished. **Nothing here is frozen.** The commit that holds this section is a save of the work, on top of the merge of main 666bd27 (b4bf4d2); the commit that becomes the freeze is made when the step is resumed.

### Files

The new target `tests/acceptance/tests/contracts_attempt_log_stop/`, eleven files, all whole (each was read to its end after the disk of the machine had been full, and the target compiles):

| File | Holds |
| --- | --- |
| `main.rs` | The module list and the rules of the target |
| `values.rs` | The texts of sections 4.3 and 6 of the specification and of “Values and texts” of the test cases |
| `examples.rs` | The values A0, A1, A2, E3, Y1, Y2 and the sixteen values; the one complete `Attempt` literal, in `a1` |
| `support.rs` | The helpers |
| `interface.rs` | Cases 1 and 2 |
| `writing.rs` | Cases 3 to 8 |
| `reading.rs` | Cases 9 to 22 |
| `schemas.rs` | Cases 23 to 26 |
| `old_reader.rs` | Case 27 |
| `show.rs` | Cases 28 to 32 |
| `stub.rs` | Cases 33 to 39 |

One test per acceptance case, 39 tests, named `case_NN_…` by the number of the case. No file is missing.

The eight lines in seven frozen files of merged tasks, exactly as section 9.1 of the specification and section 3 of design review 1 give them: `contracts_state/examples.rs` (two lines), `contracts_state/schemas.rs` (one line: the expected set of optional members of case 45 of 012 for `Attempt` gains `log_stop`), `state_runs/step_state.rs`, `state_logs/support.rs`, `state_prune/support.rs`, `ops_prune/support.rs` and `ops_wire_prune/support.rs` (one line each). `git diff origin/main -- tests/acceptance/` shows, in existing files, these eight added lines and no removed line. Every line number of the design review fitted at 666bd27. The search of section 9.4 has 33 hits in 13 files on the merged tree, and no ninth site.

### Verified

In the scratch copy `target/acc-024/ws/`: `git archive` of b4bf4d2, with a throwaway model of the change in its `crates/` (the member of section 4.1, `log_stop: None,` at the eight literal sites, the setter of section 4.2 with its import) and the acceptance tests of the worktree copied in. The model is not in the worktree's own `crates/`; `diff -ru` of the two `crates` folders shows the model and nothing else, and the crate `pero` differs by four lines `log_stop: None,`.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first, twice: 1 passed.
- `cargo test -p pero-acceptance --test contracts_attempt_log_stop`: 39 passed, 0 failed, no compiler warning.

### Not verified yet

- The whole acceptance crate against the model (that nothing else fails with the eight lines).
- `cargo fmt --check` and `cargo clippy` on the new files. The files are not formatted by `cargo fmt` yet, so `scripts/check.sh` may still ask for a change of layout in them.
- The model faults, one at a time (the member always written as `None`, left out of the schema, `null` read as an error, declared first, and others), and which case catches each.
- Anything on Linux.

On the task branch itself the acceptance crate does not compile until the developer adds the member, and `scripts/check.sh` is red until then; that is the expected state (specification, section 9.5).

### Notes on cases that the design review calls weak

Written as the specification states them, with a comment at the test:

- Case 32 examines the text D1 of the specification and no code; the cases 28, 36 and 37 hold that the code writes D1.
- Case 34 holds that the log is the same with and without the call and has two entries; it does not compare the entries. Case 38 holds them as the answer L.
- Case 27: three of its four parts read a struct of the test, `AttemptBefore`, and no product code.
- Case 39 freezes what the stub does with a seed that no daemon writes (finding 6).

Nothing in the specification was found that cannot be tested as written.

### What happened to the session

The disk of the machine filled while the target was being written; two files could not be written and no command could run. After space was freed, every file was checked and the two were written again.

## Leftovers

Under `target/acc-024/` of the worktree, from the acceptance step, not tracked: `ws.tar` and `ws/` (the scratch copy with the model; its build output, 1.2 GiB, was removed with `cargo clean` at the pause) and `out/` (output files). The resumed step uses the scratch copy again.

Under `target/design1-024/` of the worktree, about 42 MB after `cargo clean` in `ws/` and in `probe-old/`. Nothing of it is tracked, and it goes with the worktree:

- `ws.tar` and `ws/`, the scratch copy of the workspace with the prototype and the probe;
- `probe-old/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`);
- `out/`, the texts and the schemas that the probes wrote;
- `221-spec.md`, the specification of 221 as its branch had it;
- the output files `check-1.out` to `check-4.out`, `case67.out`, `test-1.out`, `case45.out`, `fmt.out`, `clippy.out`, `diff-crates.out`, `diff-tests.out`, `probe-old-1.out`, `probe-old-2.out`, `probe-new-1.out` to `probe-new-3.out`.

Nothing was written outside that folder and the four tracked files named at the top.
