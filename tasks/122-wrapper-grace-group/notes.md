# 122-wrapper-grace-group: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 122-wrapper-grace-group` of `docs/open-questions.md`. No product code and no test code was written or committed.

### What the design is, in short

After the termination signal the wrapper looks: first at the shell (`process_start`), and only when the shell has ended at its group (`process_group_has_members` of 017). The wait ends when the group is empty or the grace has passed. While the shell runs it waits for the notification of its end and for the end of the grace, as in 120; once the shell has ended and the group is not known to be empty it also wakes every `GROUP_POLL`, one second, on the clock. Every stop ends with one kill of the group right before the shell is collected. “Cannot tell” is no answer: the wrapper asks again at its next look, and the grace bounds the wait. After the kill at the end of the grace nothing looks at the group and nothing waits on the clock.

### What came from reading

- The concept (Reliability and Stopping, Process tracking, Process group per step, the lightness budget), `CLAUDE.md`, the sections of `docs/later.md` on containers.
- The specifications, the reviews and the test cases of 120, 121 and 017 where they touch the stop sequence, and the note of 132 for the wrapper (it asks nothing of this task).
- The merged code of `crates/pero-wrapper`: `sequence.rs`, `shell.rs`, `command.rs`, `capture.rs`, `signals.rs`, `lib.rs`, and the unit tests in `src/tests/sequence.rs`, `support.rs`, `stopping.rs` and `capture.rs`. Each unit test of the stop sequence was traced by hand against the new statements; section 9.4 of the specification says which change.
- The frozen acceptance targets `wrapper_run` and `wrapper_logs` and the harness (`wrapper.rs`, `wait.rs`, `clock.rs`). Each case that stops a step was traced by hand against the new statements; section 7.5 of the specification is the result.
- Everything about Linux. Nothing of this design was run on Linux.

### What came from a run

All runs were on macOS (Darwin 27.3), on the machine of the loop, under load from other sessions.

**The prototype.** A throwaway program, `target/design1-122/proto/` (one file, 294 lines, with a path dependency on `crates/pero-platform`; not part of the workspace and not committed). It is not a wrapper: it has no clock, no `sequence.rs` and no capture. It starts `/bin/sh -c` or `/bin/dash -c` with `process_group(0)`, holds the child in one value, and carries out by hand the steps that the design puts in a row: the termination signal for the group, looks with `process_start` and `process_group_has_members`, the kill of the group, and the collection. The value that holds the child is the only thing that can signal, it signals only its own child’s id, and collecting consumes it, so nothing can be sent afterwards. Every command of the prototype ends by itself within 5 seconds.

It was run three times: a build, three rounds, and 100 rounds for each shape and each of the two shells (`target/design1-122/run-2.txt`). What the 100 rounds showed:

| Shape | What was looked at | `/bin/sh` | `/bin/dash` |
| --- | --- | --- | --- |
| `exec sleep`, one process | The first look after the shell had ended said “no member” | 100 of 100 | 100 of 100 |
| TRAP of 120 (the trap waits for its child, exits with 7) | The same | 100 of 100 | 100 of 100 |
| Both of the above | The kill of the group whose only process is the ended, held leader is answered “no such process”, and a look after it says “no member” | 100 of 100 | 100 of 100 |
| `sleep 5 \| sleep 5`, stopped right after the start | The first look after the shell had ended said “a member” | 34 of 100 | 32 of 100 |
| The same | The longest time from the end of the shell to an empty group | 5.0 s | 5.0 s |
| `cd . && sleep 5; true` | The first look said “a member” | 7 of 100 | 50 of 100 |
| LINGER (the child ignores the signal) | The first look said “a member”, and so did the looks after `pong1.txt` and `pong2.txt` | 100 of 100 | 100 of 100 |
| LINGER | A look directly after the kill of the group still said “a member” | 12 of 100 | 49 of 100 |
| LINGER | The longest time from that kill to an empty group | 106 ms | 117 ms |
| LINGER | `survived.txt` was written | never | never |
| FINISH (the child ends when `go.txt` is there) | The first look said “a member”, and so did the look after `term.txt` | 100 of 100 | 100 of 100 |
| FINISH | After `saved.txt` the group was empty within | 1 ms | 13 ms |
| STUBBORN of 120, after the kill of the group and of the shell | The first look after the killed shell had ended said “a member” | 0 of 100 | 1 of 100 |

What the design takes from it:

- The frozen cases whose step is one process or TRAP find their group empty at the first look, so they need no move of the clock (specification, 7.5).
- A look right after a kill cannot tell a missed process from a dying one, which is one of the reasons for GD7.
- The 5 seconds of the pipeline are a process that the termination signal missed while it was being created (014 SG4 on macOS). The look sees it as a member; with this design such a stop waits for it and kills it at the end of the grace (GL4).
- A first look that still finds a dying member is common for commands of several processes; such a stop ends one poll later (GL2).
- The cost of a look under load (GN5): the longest of 100 looks at a group with a member and its ended leader took 105 microseconds under `/bin/sh` and 6.4 milliseconds under `/bin/dash`; the longest look at a group whose only process is the ended leader took 1.9 and 24.6 milliseconds. Only the longest look of each series was recorded here; 017 measured 21 to 42 microseconds on a quiet machine.
- In the list `cd . && sleep 5; true` under `/bin/dash` the longest time from the end of the shell to an empty group was 5.0 seconds too, which is taken to have the same cause as in the pipeline; under `/bin/sh` it was under a millisecond.

**The three new commands, to their own end.** LINGER, FINISH and LINGERLOG, with the exact texts of `test-cases.md`, were run once each under `/bin/sh` and under `/bin/dash` with no signal at all, in folders under `target/design1-122/len/`: each ended by itself after 22.8 to 23.0 seconds, wrote `survived.txt` or `saved.txt` at its end, answered its ping, and wrote two different ids to `shell.txt` and `child.txt`; the output of LINGERLOG was `before`, `alive`, `survived`.

### What did not run

- **Linux, entirely** (specification, GU1, GU4, GU5).
- **A real `pero wrapper` with the new sequence**: there is no such code yet. The file clock, the capture next to the wait, and the acceptance cases are first run by the acceptance tests of the developer (GU2).
- **The function `checked` of the new acceptance target** (TR2, GU3).

### Signals

The prototype sent the termination signal and the kill through `pero_platform::send_signal`, only to the process group and the process of a child that it had started itself with `process_group(0)` and still held (120 X8). No signal was sent from a shell, by any command, and none with the signal number 0. No command ran as root. No process of another session was touched.

### Leftover looks

After every run: `pgrep -fl 'design1-122-proto|pero wrapper'`. It found nothing at any time; the last look, after everything was written, found nothing.

### What is left under `target/`

`target/design1-122/`, about 13 MB, ignored by git and not committed:

- `proto/Cargo.toml`, `proto/Cargo.lock`, `proto/src/main.rs`: the prototype. Its build output was removed with `cargo clean --manifest-path target/design1-122/proto/Cargo.toml`.
- `build.txt`, `run-1.txt`, `run-2.txt`: the output of the build and of the two runs.
- `run/`: 1 442 small folders, one for each round, with the files that the commands wrote.
- `len/`: the six runs of the three commands to their own end, and the texts of the commands.

Nothing was deleted with `rm` or in any other way than the one `cargo clean` above. The folder can be removed by a person, or by `cargo clean` of the worktree.

### For the design reviewer

- Section 7.5 of the specification is the argument that no frozen test changes. It rests on reading for the paths and on the prototype for the one fact that reading cannot give: that the group of a one-process step and of TRAP is empty at the first look.
- Three assumptions are marked for the person (GA1 to GA3). None of them has to be answered before development.
- The task proposes no split and needs no task in another crate.
