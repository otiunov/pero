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

## Leftovers

Under `target/design1-024/` of the worktree, about 42 MB after `cargo clean` in `ws/` and in `probe-old/`. Nothing of it is tracked, and it goes with the worktree:

- `ws.tar` and `ws/`, the scratch copy of the workspace with the prototype and the probe;
- `probe-old/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`);
- `out/`, the texts and the schemas that the probes wrote;
- `221-spec.md`, the specification of 221 as its branch had it;
- the output files `check-1.out` to `check-4.out`, `case67.out`, `test-1.out`, `case45.out`, `fmt.out`, `clippy.out`, `diff-crates.out`, `diff-tests.out`, `probe-old-1.out`, `probe-old-2.out`, `probe-new-1.out` to `probe-new-3.out`.

Nothing was written outside that folder and the four tracked files named at the top.
