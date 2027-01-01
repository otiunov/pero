# 206-engine-notify-without-run: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 206-engine-notify-without-run` of `docs/open-questions.md`. The branch started from main at `2cc2ba2`.

### The decisions in short

- **The method.** `Engine::notify_failed(&self, notice: Notice) -> Result<NoticeReport, NoticeError>`, an `async fn` in an `impl` block of its own in the new file `crates/pero-engine/src/notice.rs`, with the bounds `S: CommandStore + 'static`, `P: SecretProvider + 'static`, `L: StepLauncher + 'static` and none for the gate and the history. `Notice::new(space, text, entropy)` with `.workflow(name)` and `.source_root(root)`. The caller passes no time: the engine reads its clock. The answer has one `NoticeCommand { key, attempt }` for every command of the list, and the attempt is the value a run would have written; it is written nowhere. The errors of the call are `UnknownSpace` and `Gone`.
- **The variable.** The text arrives as `PERO_MESSAGE`, one line, cut at 4096 bytes. Beside the base environment a command gets `PERO_SPACE`, `PERO_WORKFLOW` (the empty text when there is none), `PERO_EVENT` = `notify_failed` and `PERO_MESSAGE`. The variables of a run are absent, not empty.
- **The places.** One place of `CommandStore` for every command. A call counts the ids it makes over all its commands: the id number n is `RunId::new(now, entropy + n)`. A taken id gives the next, at most 16 for one command. The place is made after the working directory is found and before the secrets are fetched, and is removed exactly once on every path. Of the store the engine calls `create_command`, `command_result` and `remove_command` only.
- **Failure and time.** One command at a time; whatever its end, the next one starts. A command that cannot be started is `start_failed` with a detail, one without a usable result is `lost`; a result of another key or attempt is no usable result. The work runs in one task, so a dropped call changes nothing. The engine sets no timer and stops nothing: the wrapper enforces the timeout and the grace. A caller that must not wait starts the call in a task of its own.
- **A command that a daemon left running.** Nothing is built. It ends under its wrapper; the rest of the list never starts; no marker names it, so nothing adopts it and nobody reads its result; the sweep of 117 U8 at the next start removes its place; `pero prune` does nothing with `commands`. The engine sends nothing again, so whether a rejection is told again after a restart is 222's.
- **The shape beside 203 and 205.** The `impl` block names every type parameter of `Engine`, and the method takes the engine apart with a pattern that names every member without `..`. With 203 merged first nothing changes. With 205 merged first the block reads `impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>` with the same three bounds. With 206 merged first, the engine crate does not compile under 205 until its developer has added the member to the pattern, and the comment there says to add `C` to the block.
- **Split.** None. One pull request.

### The probe

Everything below lives in a scratch copy of the tracked tree, `target/design1-206/tree`, made with `git checkout-index -a --prefix=target/design1-206/tree/`. No tracked file holds any of it.

What was built there:

- `crates/pero-engine/src/notice.rs`: a prototype of the whole design, about 420 lines: the types, the text and the environment, the `impl` block with the pattern, and the task that runs the list. `crates/pero-engine/src/lib.rs` got the `mod` line and the exports.
- `tests/acceptance/tests/engine_notice/`: a probe target of three files. `main.rs` takes the frozen `tests/acceptance/tests/engine_core/support.rs` in with `#[path]`; `kit.rs` has the engine over the `FileStore` of the fixture and a launcher around the frozen one whose waits end by the id of the command, with `Ok` or with an error; `more.rs` has the tests that carry the expectations of `test-cases.md`.
- A simulation of 205 in `crates/pero-engine/src/engine.rs`: a sixth type parameter `C = NoChecker` with a member and `with_checker`. It is what the design was told of 205, not the code of 205.

What was run, every command as `cd target/design1-206/tree && cargo … --locked --offline --target-dir target/design1-206/build`, with the output in `target/design1-206/logs/`:

| Command | Result |
| --- | --- |
| `cargo check -p pero-engine` with the prototype | finished without an error |
| `cargo test -p pero-acceptance --test engine_core --test engine_retries --test engine_hooks --test engine_core_real --test engine_retries_real --test engine_hooks_real --test engine_notice --no-run` | all seven targets compiled, the six frozen ones unchanged |
| `cargo test -p pero-acceptance --test engine_core --test engine_retries --test engine_hooks` | 72, 27 and 64 passed |
| `cargo test -p pero-acceptance --test engine_notice -- --test-threads=1`, first part | 4 passed |
| the simulation of 205, step a: the new member, the block with five parameters | `error[E0027]: pattern does not mention field checker` in `notice.rs`, the only error |
| step b: the pattern repaired, five parameters | the engine crate compiles; a call on an engine with another checker fails with `E0599`, “the method was found for `Engine<S, P, L, G, H>`” |
| step c: six parameters | all seven targets compile; `engine_core` 72, `engine_retries` 27, `engine_hooks` 64, `engine_notice` 5 passed |
| `cargo clippy -p pero-engine -- -D warnings` | passed |
| `cargo test -p pero-acceptance --test engine_notice -- --test-threads=1`, with the second part | 20 passed |
| `cargo clean --target-dir target/design1-206/build`, twice | 1.9 GiB and 1.2 GiB removed |

The second part ran on the scratch tree as the simulation left it, with six parameters. It carries the expectations of the cases 1 to 4, 7, 10, 12 to 23, 25 and 26 and parts of the cases 5, 9 and 11. Three texts that the cases only anchor at their beginning were printed by it: `cannot make the place of the command: the entry <data root>/commands is not a folder`; `cannot start the wrapper: cannot start the wrapper /nonexistent/pero: no such program`; `cannot fetch the secrets: there is no space demo`.

Free space was read with `df -h /System/Volumes/Data` before every build: 65, 61 and 49 GiB.

### For the main session

The words for the rows are in section 8 of `spec.md` and again in `docs/open-questions.md`: one line each for 222 and 300, and two proposed lines for 205 and 203. No new row, and the row of 206 needs no change.

### Questions for the person

They are A2 to A6 in `docs/open-questions.md`, each with its choices:

- A2. The name `PERO_MESSAGE`, and that only a notification without a run has it.
- A3. The variables of a run are absent, and `PERO_WORKFLOW` is empty without a workflow. The other answer, the empty text for all, changes one function and the cases and no interface.
- A4. The text is made one line and cut at 4096 bytes.
- A5. Nobody reads what such a command printed. The other answer adds one member to the report.
- A6. A command that a stopped daemon left running is not repeated by the engine, and a rejection can be told twice across a restart. The other answer is a marker and a task of its own.

### Left on disk

Neither can be removed without `rm`, so both stay:

- `target/design1-206/tree`: the scratch copy, with the prototype, the probe target and the simulation of 205.
- `target/design1-206/logs`: eleven log files of the runs above.

Both are below the `target` folder of the worktree, which git ignores. The build folder of the probe, `target/design1-206/build`, is gone: `cargo clean` removed it.

### Rules

- The build folder was given with `--target-dir` and not with the variable `CARGO_TARGET_DIR`; it is the same folder, `target/design1-206/build`.
- `ls -d ~/.pero` at the start and at the end: no such folder.
- No command was refused. Nothing was pushed, no pull request was opened and no workflow was started. No `rm`, no `kill`, no container, no clone, no switch of a branch. The `pero` binary was never started.

### What I ran, what I did not run, what nobody has verified

**Ran**, on macOS, in the scratch copy only: the commands of the table above.

**Did not run:**

- Anything on Linux. No container was started.
- Any target with a real wrapper. The three frozen `_real` targets were compiled beside the prototype and not run, and the cases 27 and 28 were not written as tests: a tree with unfinished code of the engine starts no real wrapper (200 Q6).
- The cases 6, 8 and 24, the rows a to c and g of case 9, the second form of the cases 3 and 11, the second to fourth form of case 5 through the engine, and the recording history of case 4.
- The unit cases 29 to 37. No line of the log was captured.
- The whole acceptance crate and `scripts/check.sh`. Only the engine crate and the engine targets were built.

**Nobody has verified:**

- That the two cases with a real wrapper pass: that a wrapper started by the engine works in a place of `CommandStore`, that `env > seen.txt` shows only the names the case allows, and that the place is gone when the call answers. They rest on 117, whose own cases run a wrapper in such a place, and on the frozen case of 200 that reads the environment of a step in the same way.
- That a task which panics gives `NoticeError::Gone` on the runtime of the binary, and that a dropped runtime leaves the place (the unit cases 34 and 37).
- How the `impl` block meets the real branches of 203 and 205. They were not read; section 7 of `spec.md` rests on what the main session said of them, and the simulation of 205 is mine.
- That the texts of other crates that the cases compare exactly stay as they are: the message of `WorkdirError::NoSourceRoot` in case 17 and of `StepStartError::ReservedSecret` in case 16. Both are on main today and passed in the probe.
