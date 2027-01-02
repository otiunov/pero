# 175-mcp-wire: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md` and this file. `docs/open-questions.md` was not edited: the main session records the assumptions of section 12 of the specification.

### Where the questions of the task are answered

| Question | Place in `spec.md` |
| --- | --- |
| The variant, its place, its help line, its usage, and `pero --help` after the change | Section 5.1, MW1, MW2, MH1 to MH4 |
| The frozen help tests and whether one must change | Section 3: none changes |
| What the arm passes; the client; the clock | Section 5.3, D4, D6, D7, MW3 |
| The socket not there, and a daemon that does not answer, at the start and in the middle | MD1 to MD5, each with its place in 153 |
| The exit codes | D10, ME1 to ME6 |
| That standard output stays clean, and how a test proves it | D11, D12, MO1 to MO6, section 8 |
| The acceptance cases | `test-cases.md`, cases 1 to 18 |
| What the task does not do; `pero-api` | Section 1, D17: nothing changes in `pero-api` |
| Notes for 300 and for later wiring tasks | Section 11, “Rows for the board” |
| Assumptions, and what the person should see | Sections 12 and 13 |

### For the design reviewer

Four things are put to the reviewer plainly, because each is a choice and not a consequence:

1. `tests/acceptance/src/lib.rs` is a frozen file of earlier tasks and gains two lines (section 3, CV12). The same was ruled for 166 (its design review 1, ruling 2).
2. The comment of `Daemon::signal` in the frozen `tests/acceptance/src/daemon.rs` calls it “the one function that passes a signal to the sender”. `Conversation::terminate` becomes a second one. The file is not touched (section 3).
3. Case 17, the log level `trace`, is frozen before the binary reads the setting, so today it repeats case 11 (D12, A1).
4. CV11, the lock around the making of the pipes and the start, narrows the window of 166 (design review 1, P3-8) inside the new file and does not close it.

### What was run

Everything below ran in a scratch copy of the tree of the task branch, never in the crates of the worktree and never in the main checkout. `<scratch>` is `target/design1-175` in the worktree, which git ignores. Every cargo command had `CARGO_TARGET_DIR=<scratch>/build` and `CARGO_NET_OFFLINE=true` in front and ran in `<scratch>/tree` with `--offline --locked`. The machine: macOS 27.3 (arm64), the pinned toolchain. Nothing ran on Linux.

The copy:

- `git archive --format=tar --output=<scratch>/tree.tar HEAD`, unpacked with `tar -xf` into `<scratch>/tree`.
- In the copy: the product change of sections 5.1 to 5.3 of the specification in `crates/pero/src/main.rs`; the line `mcp` in the list of unit case 37 and one test that prints the texts of the parser in `crates/pero/src/tests.rs`; a draft `tests/acceptance/src/conversation.rs` with five unit tests and the two lines in `tests/acceptance/src/lib.rs`; a target `tests/acceptance/tests/mcp_wire_probe/main.rs` with twelve tests that start a real `pero mcp` process through the draft, using the frozen `tests/acceptance/tests/mcp/support.rs` by its path.

The runs, in this order, with the file of `<scratch>/out` that holds the output:

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed (`01-case67.txt`).
2. `cargo test -p pero probe_175 -- --nocapture`: the helps, the wrong usages and the two error lines of section 5 (`02-unit-probe.txt`).
3. `cargo test -p pero`: 41 passed, the 40 of main with only the list of unit case 37 edited, and the printing test (`03-unit-all.txt`).
4. `cargo test -p pero-acceptance --lib conversation -- --nocapture`: the unit tests of the draft (`04-harness-probe.txt`).
5. `cargo test -p pero-acceptance --test mcp_wire_probe -- --nocapture --test-threads=1`: nine process tests, eight passed; the one that failed named a tool that does not exist, `secret_list`, a mistake of the probe (`05-process-probe.txt`, 1.3 MB because the failed comparison printed a long value).
6. The same target for the corrected test and for a test against a `pero daemon` process (`06-process-probe-2.txt`).
7. `cargo test -p pero-acceptance --no-fail-fast --lib --test skeleton --test api_server --test cli --test cli_wire --test mcp --test ops_wire_prune --test ops_system_space --test mcp_wire_probe`: the unit tests of the harness 17 passed; `api_server` 48, `cli` 54, `cli_wire` 27, `mcp` 93, `ops_system_space` 41, `ops_wire_prune` 47, `skeleton` 42, and the ten process tests, all passed (`07-frozen-with-change.txt`).
8. The draft changed so that `start_unread` closes the reading end before the start, and two more process tests (the stub engine with `workflow_apply`; a test clock file that is not there with the input left open): all passed (`08-process-probe-3.txt`).
9. One more unit test of the draft for the expectations of the cases 20, 21 (c), 24, 26 and 27, then the unit tests of the harness (18 passed) and the twelve process tests (12 passed) once more, with the tests of each program in parallel (`09-probes-parallel.txt`).
10. `cargo clean` with `CARGO_TARGET_DIR=<scratch>/build`: removed 18 287 files, 2.9 GiB (`10-clean.txt`).

What the runs showed is listed in section 14 of the specification.

The `pero` binary was never started by hand: every process of it was started by a test through `Sandbox` of the harness, in a temporary folder of that test. `ls -d ~/.pero` was run at the start and at the end: the folder does not exist.

### What was only read

- On main `18b3f04`: `CLAUDE.md`, `.claude/agents/designer.md`, the sections of `docs/concept.md` on the architecture, the supervision of the daemon, the API and MCP, and the build plan; `tasks/153-mcp/` (the specification whole, the test cases, the design review 1, the code review 1, the integration report); `tasks/166-cli-wire/` (the specification whole, the test cases, the two design reviews); the rows of 175 and of 300 on the board.
- The code: `crates/pero/src/` (`main.rs`, `tests.rs`, `logger.rs`, `settings.rs`), `crates/pero-api/src/mcp.rs` with its modules, `client.rs` and `lib.rs`, the level of the log in `crates/pero-config/src/`, the manifests.
- The harness: every file of `tests/acceptance/src/`.
- The frozen targets: `skeleton` (the help case), `cli_wire` (whole), `mcp` (`support.rs`, `stub.rs`, `no_answer.rs`), the source guard of `ops_wire_prune`.
- `docs/later.md` was not read: no decision of this task depends on a later feature.

While this design was written, main moved by one commit, `a2f0d1e` (204-engine-cancel). It changes `crates/pero-engine`, two acceptance targets of the engine and the folder of its task, and nothing in `crates/pero`, in `crates/pero-api` or in `tests/acceptance/src/`. The branch was not updated with it, and nothing of this design rests on a file it touches.

Not verified: see section 14 of the specification.

### What is left on disk

In the worktree, below `target/`, which git ignores. Nothing of it can be removed without `rm`, so it stays:

- `target/design1-175/tree/`: the scratch copy of the tree with the prototype, about 33 MB.
- `target/design1-175/tree.tar`: the archive it was unpacked from, 33 MB.
- `target/design1-175/out/`: eleven files, the outputs above and `board-175.txt`, the rows of the board that were read with `git grep`.

The build folder `target/design1-175/build/` is gone: `cargo clean` removed it whole. Nothing was written outside the worktree but the temporary folders of the tests, which the tests removed.

### Refused commands, and slips

- No command was refused.
- One command was wrong and did nothing: `cargo test … p07 p10 -- …` gave two test names in front of `--`, which cargo does not take; it was run again with the names behind `--`.
- No `rm`, no `kill`, no push, no switch of a branch, and nothing as root.
