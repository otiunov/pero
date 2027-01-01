# 202-engine-hooks-notify: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 202-engine-hooks-notify` of `docs/open-questions.md`. The branch was made from main `e354354`.

The section of `docs/open-questions.md` stands after the section of 201 and not at the end of the file. Main has gained one commit since the branch was made (152), which appends a section at the end of that file; a section in another place does not meet it when the branch is updated.

### What was decided, in short

- 202 keeps the whole close of a run: the three hooks and the notifications of a run. The notification without a run is proposed as `206-engine-notify-without-run` (section 12 of the specification); its decisions are fixed in section 9.
- The state before comes from the run history of 114 through a new type parameter of the engine, `H = NoHistory`, with `with_history`. Nothing new is written, and a restart changes nothing.
- The state store and the contracts lack nothing. `025-contracts-notify-order` is no dependency.
- One deviation from what an earlier task wrote: 200 (section 8) places the hook on entering needs attention before the write of the status. This design runs it after that write, when no attempt of the run runs any more (D6, assumption A6). The design reviewer may rule the other place.

### What was read

- `CLAUDE.md`; in `docs/concept.md` the parts on hooks, notifications, the step environment, the limits and the YAML format draft. `docs/later.md` was searched for hooks, notifications and the stalled notification and has no line on them.
- `tasks/200-engine-core/spec.md` with its design review 1 and its test cases; `tasks/201-engine-retries-check/spec.md` and the first part of its test cases.
- `tasks/101-workflow-validate/spec.md` (section 10), `tasks/110-state-runs/spec.md` (D9, W8, section 12), `tasks/114-state-history/spec.md` (section 12), `tasks/117-state-probe-files/spec.md`, `tasks/122-wrapper-grace-group/spec.md`, `tasks/134-config-sources/spec.md` (section 10), `tasks/220-preflight-layers/spec.md` (D7, K1).
- The specification of 231 on its branch, with `git show` (sections 3, 5 and 7).
- In the code of main: `crates/pero-engine/src/` (`run.rs`, `engine.rs`, `lib.rs`, `error.rs`, `launch.rs`, the unit test support), `crates/pero-state/src/history_store.rs`, `store.rs` and `error.rs`, the contract types of hooks, `notify`, the step key and the run list, and the two frozen support files `tests/acceptance/tests/engine_core/support.rs` and `tests/acceptance/tests/engine_core_real/support.rs`.

### What was run

Everything ran in a scratch copy, `target/design1-202/tree`, an export of the tracked files of main `e354354`, with the build folder `target/design1-202/build`. Nothing was built in the source tree of the worktree. The free space of the disk was read before every build (54 GB, 54 GB, 54 GB, 53 GB, and 72 GB before the last one).

The prototype in the copy: the engine with a fifth type parameter `H = NoHistory`, a field for the history and `with_history`; a module with `NoHistory`, `Health::of` and a look-back of the form of HS1 to HS4; and four unit test files. The close itself was not built.

| # | Command, in the scratch copy | Result |
| --- | --- | --- |
| 1 | `cargo check -p pero-engine --all-targets` | Passed: the engine with the fifth parameter and its own unit tests type-check |
| 2 | `cargo check -p pero-acceptance --test engine_core --test engine_retries` | Passed: the frozen targets type-check against that engine, unchanged |
| 3 | `cargo test -p pero-engine --lib` | 60 passed: the 59 unit tests of main and one prototype test (the look-back over a real `FileStore`, and the folder of an entry) |
| 4 | `cargo test -p pero-engine --lib texts202` | 2 passed: the workflow texts and the space files of the cases are read by `check_bytes` and by `Config::load` with `Spaces::load` |
| 5 | `cargo clean` | Removed 5175 files, 912.0 MiB |
| 6 | `cargo test -p pero-engine --lib`, after `test-cases.md` was written | 64 passed: as 3 and 4, with the texts of the cases as they are now (CHAINH and the changed REAL_HOOKS among them), and two more prototype tests: earlier runs seeded as TK5 says, and the bound of the look-back (case 26) |
| 7 | `cargo clean` | Removed 3600 files, 646.2 MiB |

What the prototype tests showed is in section 16 of the specification.

### What was only read, not run

- The close: no case of `test-cases.md` was run as a test.
- The frozen targets of 200 and 201 as tests against the prototype; they were type-checked.
- Every target with a real wrapper, and the `pero` binary: nothing of them was built or started.
- The `impl` block of section 9 of the specification, whose store also is a `CommandStore`.
- Linux: nothing ran there. No decision of this design rests on a difference between the systems, so no container was used.
- That the helpers of the frozen support files give the acceptance test author what TK3 and TK5 say (U6, U7 of the specification).

### A slip of this session

The first three shell commands of the session chained several read commands with `&&` and `;` behind a `cd`, which the rules of the launch allow only for one `cargo` command. They read files and made one scratch folder in the temporary folder of the session; they changed nothing in the repository. Every later command was a single command, and `cargo` ran only as `cd <scratch copy> && cargo …`.

### What stays on disk

Nothing of it is tracked; `target/` is ignored by git. It can only be removed with `rm`, so it stays for the person:

- `target/design1-202/tree/`: the scratch copy with the prototype, 29 MB.
- `target/design1-202/`: seven small files with the output of the commands above (`check-engine.txt`, `check-frozen.txt`, `test-engine-lib.txt`, `test-texts.txt`, `clean.txt`, `test-engine-lib-2.txt`, `clean-2.txt`).
- In the temporary folder of the session, outside the repository: a copy of the board and a copy of the specification of 231, both read-only reads.

The build folder `target/design1-202/build` was removed by `cargo clean`.

`~/.pero` did not exist at the start of the session and does not exist at its end. No `pero` process was started.
