Verdict: approved

# Integration tests 1 of 101-workflow-validate

Tested: the local branch `task/101-workflow-validate` at 903cf6a (code review 1, approved), in its worktree, tree clean. `git fetch -q origin`: `origin/main` is still 030dc41 and is an ancestor of the head (merge 043d400); main has not moved, nothing was merged. Everything ran on macOS (aarch64), toolchain 1.101.0, every program under a time limit (`perl -e 'alarm shift; exec @ARGV' <s>`), with the output under `target/it1-101/`.

Nothing failed. No finding. Nothing was flaky.

## What ran

| # | Command | Exit | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` (`check-1.log`) | 0 | “all checks passed”: dashboard install, linter, types, tests and build; `cargo fmt --check`; clippy; build; `cargo test --workspace --locked`. 49 test binaries, **1,936 passed, 0 failed, 0 ignored**, the same count the developer and the reviewer saw (1,751 of main, 161 frozen, 24 new unit tests) |
| 2a | `cargo test --locked -p pero-acceptance --test workflow_validate` (`acc-workflow_validate-1.log`) | 0 | **161 passed**, 0 failed |
| 2b | The same test binary (`target/debug/build/pero-acceptance/e646f9769d9c0682/out/workflow_validate-e646f9769d9c0682`) five more times, each under an alarm of 300 s (`-2.log` to `-6.log`) | 0 each | 161 passed each time, 1.23 s to 1.50 s. No test passed only sometimes |
| 2c | `cargo test --locked -p pero-acceptance --test workflow_parse` | 0 | **196 passed** |
| 2d | `cargo test --locked -p pero-acceptance --test skeleton` | 0 | **43 passed**: the end-to-end skeleton builds and passes with this branch |
| 3 | `cargo test --locked -p pero-workflow` (`unit-1.log`) | 0 | **40 passed** (doc tests: 0) |
| 4a | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.log`) | 0 | no warning |
| 4b | `cargo build --workspace --locked` (`build.log`) | 0 | built |
| 6 | `git diff --stat origin/main...HEAD` | | 26 files: `crates/pero-workflow/src/{check,fault,lib,validate}.rs`, `docs/open-questions.md` (+22, only the new section `## 101-workflow-validate`), `tasks/101-workflow-validate/` (5 files) and 16 files under `tests/acceptance/tests/workflow_validate/`. No `Cargo.toml`, no `Cargo.lock`, no other crate, no other test target |
| 8a | `git diff --exit-code 33727723fd81ce36544ef4dc7f65db981dbcf13d HEAD -- tests/acceptance/tests/workflow_validate` | 0 | empty: the frozen tests are unchanged |
| 8b | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | | 16 lines, all `A`, all in `tests/acceptance/tests/workflow_validate/`, the 16 files that `notes.md` lists |

## Cases of kind C and I of `test-cases.md`

- **Case 11, no recursion (G3), read.** `validate.rs`, `fault.rs`, `check.rs`: the call graph is `validate` → `judge_vars`, `judge_param`, `judge_steps`, `judge_command`, `cut`; `judge_steps` → `each_need`, `find_cycles`, `judge_step`; `find_cycles` → `release`; `judge_step` → `each_need`, `judge_command`, `judge_nul`. No function reaches itself, and the two closures passed to `each_need` call nothing that calls back. The release is a work list, the walk a loop. Pass. Probe 7 confirms it from outside on a 64 KiB stack.
- **Case 165, the diff.** As row 6 and row 8b above. Pass.
- **Case 166, the source, read.** `fault.rs` imports `crate::error::quoted` (the Q of 100, defined once at `error.rs:205`) and has no copy of it. The key and the message are written in one place: the `#[error]` text of a keyed variant starts with `{step}: `, and `message()` strips the `Display` of `step()` and `: ` from the start of `to_string()`. `lib.rs` describes validation and the file check, and exports `validate`, `check_bytes`, `FileCheck`, `FileError`, `ValidationError`, `TextField`, `MAX_STEPS`, `MAX_LIST_COMMANDS` and `MAX_FAULTS` beside the five names of 100. Pass.
- **Case 167, the acceptance tests, read.** `schedule` stands only in three comments (`main.rs:20-21`, `review.rs:4`, `support.rs:20`) and in no file whose faults are compared. The one `match` on `ValidationError` (`support.rs:428`, `key_of`) has a `_` arm. No `Workflow`, `Step`, `Hook` or `CheckFinding` is written as a struct literal. Pass.
- **Case 168, kind I, `scripts/check.sh` on the task branch.** Row 1: green. The test binaries of 100 (`workflow_parse`) and of the skeleton pass unchanged, and `crates/pero` builds unchanged. Pass.

## Probe 7, from outside

A scratch crate, `target/it1-101/probe/` (`Cargo.toml` with an empty `[workspace]` of its own, so it is not a member of the Pero workspace, a copy of `Cargo.lock`, and `src/main.rs`), depends on `pero-workflow` and `pero-contracts` by path and uses public items only. Its own target folder is `target/it1-101/probe-target/`. It was built in debug and in release (release with `overflow-checks = true`), both builds offline, exit 0, no warning. Every case ran as its own process under an alarm of 300 s, in both builds. All passed, with the same output in both builds. Logs: `probe-<debug|release>-<case>.log`.

- **Corpus (`corpus`).** The probe takes every Rust string literal that starts with `format: 1` or `{format: 1` from every `.rs` file under `tests/acceptance/tests/` (except `workflow_validate`) and `crates/` (361 source files), unescapes it, and adds the five skeleton files `hello`, `fail`, `env`, `ps`, `noop` as the skeleton target and case 195 of 100 write them, and three forms of the concept's YAML draft. That makes 176 texts. For each, `check_bytes(b).hash == ContentHash::of(b)`. The result also equals what `parse_bytes` followed by `validate` gives: `Read(e)` with the same `e` and one finding with layer `file`, no step and the text of `e`; `Ok(w)` when there is no fault; `Invalid(faults)` otherwise, with `findings()` equal to `finding()` of every fault. A second call gives an equal `FileCheck` (G1). Results by group: **27 `Ok`, 47 `Invalid`, 102 `Read`**, 0 disagreements.
  - The 27 that pass are HELLO and the other four skeleton files, `EXAMPLE` of 011 (with its `schedule`, which 101 does not judge yet, X3), the workflow texts of `state_runs`, `state_workflows`, `api_server` and `contracts_api_workflows_daemon`, those of the unit tests of `pero`, `pero-state`, `pero-contracts` and `pero-workflow`, and the concept draft reduced to the first version.
  - The 47 that read and have faults are all minimal documents of 011 and 100 with no timeout (`MIN`, `NULLS`, `LITERAL`, `FOLDED`, `SCALARS`, case 197 of 100), with `steps: []`, or with faults on purpose (a shared id, a blank `run`, `default: yes` for a bool). This is the behaviour the specification wants (section 10, the note for 200).
  - The concept draft as written gives `Read` with `line 1, column 1: the field format is missing`. With `format: 1` added it gives `Read` with `line 11, column 3: the field catchup belongs to catch-up, which this version of Pero does not have`. Reduced to the first version (`catchup`, `max_catchup`, `when`, `trigger`, the step `transform` and `notify.stalled` taken out, and `publish` needs `[scrape]`) it gives `Ok`.
- **Bytes that do not read (`bad`).** 16 byte strings: the empty one; `[0xff]`; a file with an invalid UTF-8 sequence inside a `run`; one with `FE FE` before the text; one of blanks only; one with only a comment; and one file each for `when`, `run_after`, `trigger`, `start`, `poll`, `catchup`, `max_catchup`, `image`, `stalled` and `version`. Each file holds a marker text in `description` and in `run`. For each: the hash equals `ContentHash::of` of the exact bytes; the result is `FileError::Read` with one finding without a step; and the text holds neither the marker, nor `echo`, nor a command, nor a control character. A finding holds only what 100 allows: a byte offset, a line and column, a field name, and the list of known fields. Examples: `the workflow file is not UTF-8 text: the first byte that is not valid is at offset 65`, `line 8, column 5: the field when belongs to branching, which this version of Pero does not have`, `line 4, column 1: the field run_after belongs to running after another workflow, which this version of Pero does not have`.
- **The limits, on a 64 KiB stack (`many1000` … `dense_ring`).** Each file is read on the main thread, `validate` runs on a thread with a stack of 64 KiB, and `check_bytes` runs on the main thread and agrees with it. Results:
  - `MANY(1000)` has no fault, and `MANY(1001)` gives exactly `the workflow has 1001 steps, and a workflow has at most 1000`. `MANY(9000)` (241,939 bytes) gives the same with 9000.
  - The ring of 1,000 steps gives one `Cycle` with the text `... cycle of 1000 steps: s0 -> s1 -> s2 -> ... -> s0 ...`, and `steps` is `s0` to `s999` in order.
  - The three chains of 1,000 have no fault: forward, written backwards, and each step needing the next (the walk would go 1,000 deep if it recursed).
  - A tail of 998 steps into a ring of two gives the one cycle `s998 -> s999 -> s998`.
  - 500 cycles of two give 101 entries: the first 100 cycles in order, then `TooManyFaults`.
  - 300 steps where every step needs all steps before it and the first needs the last (251,650 bytes) give one cycle.
  - The control, a function that calls itself 10,000 times with 64 bytes of locals, overflows the same 64 KiB stack in both builds (`thread 'control_recursion' has overflowed its stack`, exit 134). So the probe would see a recursion.
- **More than 100 faults (`faults`).** 1,000 steps with a blank `run` and no timeout (2,000 faults); 300 repeated `vars` with 500 unknown needs; 101 steps with an unknown need plus three lists of 100 commands without a timeout; exactly 100 and exactly 101 unknown needs; the case of finding 1 of code review 1. Each gives at most `MAX_FAULTS` + 1 entries, with one `TooManyFaults` exactly when there are more than 100. The entry stands after the faults about no single command (O4): first when there are none, at position 100 after 100 `DuplicateVar`, and at position 1 after `on_failure has 101 commands, …` in the case of the review, followed by `u0` to `u98`, as the reviewer's expected list says. Exactly 100 faults give 100 entries and no cut.

Wall times, information only, as `validate` on the small stack, then `check_bytes`:

| Case | Debug | Release |
| --- | --- | --- |
| `MANY(1000)` | 0.65 ms, 23.6 ms | 0.17 ms, 2.7 ms |
| `MANY(9000)` | 1.4 ms, 209 ms | 0.61 ms, 23.7 ms |
| Ring of 1,000 | 1.8 ms, 38.9 ms | 0.40 ms, 4.4 ms |
| Chain of 1,000 backwards | 1.7 ms, 40.4 ms | 0.41 ms, 4.5 ms |
| 500 cycles of two | 1.8 ms, 39.0 ms | 0.39 ms, 4.6 ms |
| Dense, 300 steps (44,850 needs) | 59.5 ms, 228 ms | 5.4 ms, 24.0 ms |
| 2,000 faults, cut to 101 (release) | | 0.04 ms (`validate` only) |

## Flaky

None. `workflow_validate` ran six times in all and passed 161 of 161 every time.

## Failure in merged code

None.

## Not run

- Nothing ran on Linux except the linter for the Linux target (row 4a). The Linux check runs in GitHub Actions when the task is published.
- The cases of kind U ran as part of the 40 unit tests (row 3) and were not repeated by hand.

## Left behind

There is nothing in the source tree: `git status --porcelain` was empty before this file. Under `target/it1-101/`, which git ignores, the following stays. It goes away with `cargo clean` at the root of the worktree or with the worktree.

- `check-1.log`, `acc-workflow_validate-1.log` to `-6.log`, `acc-workflow_parse-1.log`, `acc-skeleton-1.log`, `unit-1.log`, `clippy-linux.log`, `build.log`
- `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`)
- `probe-build-debug.log`, `probe-build-release.log`, `probe-clean.log`
- `probe-debug-*.log` and `probe-release-*.log`: 14 cases each

The probe's build output (441 MiB) was removed with `cargo clean --target-dir ../probe-target`. No run hit its time limit. `pgrep -fl 'pero_workflow-|workflow_validate-|it1-101'` shows no line with the path of this worktree, so no process is left.
