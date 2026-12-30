# 019-contracts-step-log-state: notes

## Design 1

Designer, step 1, iteration 1, on the branch `task/019-contracts-step-log-state`, cut from main 29ab853. The design wrote `spec.md`, `test-cases.md`, these notes and the section `## 019-contracts-step-log-state` of `docs/open-questions.md`, and changed no file under `crates/` or `tests/`.

### What was decided, and why

The reasons are in `spec.md`, section 2; this is the short form.

1. **The member.** `pero_contracts::state::StepResult::log_stop: Option<LogStopCause>`, left out when empty, declared last; the new enum `LogStopCause` has one variant, `WriteFailed`, written `write_failed`. It is the form of `stop: Option<StopCause>` beside it. A flag would be a second form for an absent member, a number of bytes is something the wrapper does not know after a failed write, and the text of the system’s error is already in the daemon’s log.
2. **When it is set.** Exactly when the wrapper gave the log up: it stopped writing the log before the end of the capture, after a write failed (121, J3). Absent otherwise, also for an attempt without a log and for a log that could not be created.
3. **The cap of 123** is no value of the member and needs no member: a capped log goes on to the end of the output and names its dropped middle itself. 019 fixes the one value and its meaning; 123 decides which of its own failures end the log.
4. **The format version does not change.** `StepResult::FORMAT` stays version 1. By the letter of S2 of 012 a new member raises the version; the design adds one marked sentence to S2: version 1 is the format of the first release of Pero, and until then a contracts task may add to it. The reasons and the cost of the other choice are in section 7 of the specification. **For the person** (A2).
5. **Nobody shows the member to a client yet.** No API answer carries `StepResult`: `run_show` is built from step states, whose attempts are `state::Attempt`, and `run_log` has no place for it. So the purpose of the board line needs one more contracts step, a member of `Attempt` that the daemon copies. Proposed: `024-contracts-attempt-log-stop` (specification, section 12). It is not done here, because 123 waits only for the member of `StepResult`, the questions are about the step state and 013, and a member of `Attempt` would change at least nine more frozen lines and one frozen file of 113, which is in development. **For the person and the main session** (A4).
6. **No word of 013 changes.** B13 to B20, as 021 left them, are statements about the log file and stay true.
7. **Seven frozen lines of other tasks change, and none can be avoided** for a member of `StepResult`: six complete struct literals and one list of member names (specification, section 9). No expected value of a frozen case changes.
8. **The task is small**: about twenty lines of product code in one file of the contracts crate, four single lines in `pero-wrapper` and `pero`, eleven places of the specification of 012, one new acceptance target, seven frozen lines.

### What was run

All of it in the task worktree; nothing as root, no signal, no network (`cargo build --offline`).

**The searches for sites and frozen cases**, at main 29ab853:

- `grep -rn "StepResult {" tests crates --include="*.rs"`: 14 hits, of which 11 are complete struct literals. One in `crates/pero-contracts/src/state/step.rs` (442, a unit test), three in `crates/pero-wrapper/` (`src/command.rs` 206, `src/tests/real.rs` 43, `src/tests/listeners.rs` 49), one in `crates/pero/src/engine.rs` (279), and six in frozen files: `tests/acceptance/tests/contracts_state/examples.rs` 406, 651, 665 and 681, `tests/acceptance/tests/skeleton/harness.rs` 243, `tests/acceptance/tests/state_runs/support.rs` 250. The other three hits are a function signature (`command.rs` 205) and two literals with `..` (`step.rs` 456, `contracts_state/strictness.rs` 185).
- The same search with `git grep -n "StepResult {" <branch> -- tests crates` on every local task branch: `task/113-state-prune` (bf244cd), `task/122-wrapper-grace-group` (79c514e), `task/135-config-secrets-open` (ace0882), `task/156-api-stub-apply` (dd23827), `task/160-dashboard-ui-command` (a56a0c9). Each has the same 14 hits and no new one.
- `grep -rln "StepResult" tests/acceptance --include="*.rs"`: ten files under `tests/acceptance/tests/` and `tests/acceptance/src/state.rs`. Each was read where it uses the type.
- `grep -rn "OPTIONAL\|REQUIRED" tests/acceptance/tests/contracts_state/`: the list of optional members is used once, by case 44 (`schemas.rs` 71); the list of required members by case 18 (`strictness.rs` 71).
- `grep -rn "StepView\|RunDetail\|StepResult\|RunLogResponse" crates/pero-api/src`, and the same with `git grep` on `task/156-api-stub-apply`: the stub holds no step of a run and answers the run commands with `unavailable` (154, N1).
- For the proposed task 024, counted by the `process` member, which every complete `Attempt` literal names: six in `contracts_state/examples.rs`, one in `state_logs/support.rs`, one in `state_runs/step_state.rs`; and `git grep -n "Attempt {" task/113-state-prune -- tests/acceptance/tests/state_prune` finds one literal, `support.rs` 862. These numbers are a lower bound, for the cost only.

**The prototype.** A scratch crate under `target/design1-019/proto/`, with a workspace of its own, a path dependency on the real `crates/pero-contracts`, and a copy of the workspace lock file. It defines `LogStopCause` and a copy of `StepResult` with the new member, declared as section 4 of the specification gives it, and implements `StateFile` for the copy with the kind `step result` and version 1. Its output is `target/design1-019/proto/run.out`. What it showed:

- Bytes: `to_json` and `serde_json::to_string` of X1 and X2 are the texts of section 6. Without the member, the copy writes E4, C10, C11 and C12 of 012 byte for byte, and the same bytes as the type of main.
- Reading: every result of test cases 5 and 10 to 17, input by input. Among them: `null` reads as `None`; the member twice is `Invalid`, also with `null` first; format 2 gives `Unsupported` before the member is looked at; 288 prefixes of X1 give 288 errors; 100 000 brackets give `Invalid` without a stack overflow.
- The type of main reads X1 and X2 as `Invalid`, “unknown field `log_stop`, expected one of `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit`, `stop`”, reads E4, and answers `Unsupported` for X1 with format 2. That is statement F3.
- Schemas: `properties.log_stop` and `$defs.LogStopCause` as section 10 of the specification shows them. With those two removed and the title set, the schema of the copy equals the schema that main generates for `StepResult`, as a JSON value. Validation with `jsonschema::validator_for`: the eight valid and twenty-one refused documents of test case 19, and the four of case 20.
- Outside the contract, seen and kept out of the tests: `serde` reads the object `{"write_failed":null}` in the place of the string as `WriteFailed` (012, F15), while the schema refuses it.

**The edits of 012 on a copy.** `python3 -I target/design1-019/apply_012.py` reads `tasks/012-contracts-state/spec.md`, checks that each old text and each anchor occurs exactly once, applies the eleven edits of section 8 and writes `target/design1-019/012-spec-after-019.md`. `diff -U0` of the two files: 11 hunks, 6 removed lines, 28 added lines of which 5 are empty; with the default context 10 hunks.

**The commands of test cases 35 to 38** were run on the branch as it is, where the diffs are empty, to see that the shell accepts them. The filter of case 35 was tried on sample lines: it lets through a removed line and an added line that is not `log_stop: None,`.

### What was not run

- Nothing was built in the workspace, and `scripts/check.sh` was not run: the design changes nothing that it checks.
- The macros `state_file!` and `enum_text!` are private to the crate, so the prototype implements `StateFile` by hand and has no `as_str` and no `Display` for the new enum. Those two are what the macro gives the seven enums of 012; test cases 3, 4 and 21 check them.
- The seven frozen lines of section 9.1 were not applied, and the acceptance crate was not compiled with them. That they are enough follows from the search above: six complete literals, and one list that case 44 reads.
- No real wrapper was started. The wrapper does not set the member in this task.

### For the acceptance test author

- Repeat `grep -rn "StepResult {" tests crates --include="*.rs"` on the head of the branch before the freeze, and again whenever the branch is updated with main. A complete literal that is not in section 9.1 or section 11 of the specification gets the line by section 9.4.
- The texts of X1 and X2 are in section 6 of the specification; `target/design1-019/proto/src/main.rs` holds them as constants beside E4 and C10 to C12, if the scratch folder is still there.
- After the acceptance step the whole acceptance crate does not compile until the developer has added the member (specification, section 9.5).

### For the main session

- **A task to add:** `024-contracts-attempt-log-stop` (specification, section 12). Without it, 019 and 123 do not reach a client of the API.
- **The freeze list of 019** holds three files of closed tasks beside the new folder: `tests/acceptance/tests/contracts_state/examples.rs` (012), `tests/acceptance/tests/skeleton/harness.rs` (020), `tests/acceptance/tests/state_runs/support.rs` (110).
- **Sessions in flight:** a new complete `StepResult` literal written before 019 is merged needs `log_stop: None,` once it meets 019. Today no branch has one.
- **For the person:** A2 (the format version) and A4 (where a client sees the member), in `docs/open-questions.md`, section `019-contracts-step-log-state`.

### Left under `target/`

All of it is scratch, ignored by git, inside the task worktree. Nothing was written elsewhere, and nothing was deleted.

- `target/design1-019/board.md`: a copy of the board, from `git show board:tasks/board.md`.
- `target/design1-019/apply_012.py`, `012-spec-after-019.md`, `012-spec.diff0`, `012-spec.diff3`: the script, the edited copy of the specification of 012, and the two diffs.
- `target/design1-019/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `build.out`, `run.out`, `clean.out`. Its build output, `target/design1-019/proto/target/`, was cleared with `cargo clean` in that folder at the end of the step (1 914 files, 628 MiB).

They go with the worktree when the main session removes it. If one is to go before that, it needs `rm`, which no session runs.
