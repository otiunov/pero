Verdict: approved

# 175-mcp-wire: design review 1

Reviewed: `spec.md`, `test-cases.md` and `notes.md` at `8c5e728` (design iteration 1, one commit on main `18b3f04`). Main is `6495c0f` now, two commits further (204 and 207, both in `pero-engine`); of what this design rests on they change only `docs/open-questions.md`, by added lines. Nothing was merged.

No P0, no P1 and no P2 finding. Six P3 findings, which do not block. One of them, P3-1, is a piece of work that is still to be done on this branch before the task is published; it is named again in “Rows for the board”.

How the review was made: the specification was read against the concept (“API and clients”, “Access to spaces”, the log of the daemon), `CLAUDE.md`, section 5.6 of `tasks/153-mcp/spec.md` and section 7 of `tasks/166-cli-wire/spec.md`. Then a second prototype was written from the specification alone, without reading the designer's scratch: the product change of sections 5.1 to 5.3, a `Conversation` from CV1 to CV12 with the unit cases 19 to 27, the unit cases 28 to 33, and the acceptance cases 1 to 18. It ran on macOS and on Linux. Everything passed on both; the details are in “What I ran and what I only read”.

## Findings

### P3-1. The section `## 175-mcp-wire` of `docs/open-questions.md` is not written

Specification, section 12 (“`docs/open-questions.md` is not edited by this session: the main session records the entries”), section 9 (the file is in nobody's list) and `notes.md` (“Written”). `CLAUDE.md`, “Source of truth” (“Write the question to `docs/open-questions.md` … and record it there as an assumption”); the designer role (“append the question … under a `## <task id>` heading”).

Every other design on main wrote its own section; this is the first that leaves it to another session, and by section 9 and WK1 neither the acceptance test author nor the developer may touch the file. So as the branch stands, the assumptions A1 to A7 would reach main in `spec.md` alone.

Why P3 and not more: nothing is decided silently. All seven are in section 12, what a person has to know is in section 13, and four of them repeat what main already records: A2 is A4 of 166, A4 is A5 of 166, A6 is A7 of 166, and A3 is a sentence of section 5.6 of 153. The remedy changes no statement and no case.

To resolve: before the task is published, the section stands on this branch, behind the last section of the file. It holds A1 to A7 as questions with their assumptions, the entries for the person of section 13 with the rulings of this review (A1, A2 and A3 are for the person), and the list “not verified” as this review leaves it (Linux is no longer on it). The specification names the main session as the writer. If the task returns to design for any other reason, the designer writes it.

### P3-2. Case 17 cannot fail today, and 300 alone does not make it able to fail

Specification D12, MO6, section 8 (“case 17 of this task then becomes the proof”), A1; test case 17; the row for 300 in section 11. `CLAUDE.md`, “Output and log”.

Today the logger has the fixed level `info`, so the variable is not read: the case repeats case 11, as the design says. Seen in both runs: the standard error of the process of case 17 is empty.

The design expects the case to become a proof on the day 300 reads the setting. That holds only if a `pero mcp` process then writes a record at that level, and nothing says it will. Read on main: only the crates `pero`, `pero-api` and `pero-wrapper` depend on `log`; in `pero-api` only the module `server` writes records; the bridge and the client write none (153, D19 and B1); the one record a test sees with the test clock, the warning about the clock file, is written by the daemon alone. A process that writes no record passes case 17 whatever its logger is built on.

To resolve: keep the case. The board row asks for it, it costs one conversation, and it holds the day a record appears. The condition goes to 300, in the row below: a case of 300 in which a `pero mcp` process at `trace` is seen to write at least one record to standard error while its standard output holds protocol lines only, or a sentence in the specification of 300 that no such record exists. Until then MO1 and MO4 rest on the whole-output check of every case at `info` and on reading case 36, which section 13 already tells the person.

### P3-3. Two sentences of the frozen `daemon.rs` become inexact, not one

Specification, section 3 (“One sentence of a frozen file becomes inexact”), CV6, CV10. `tests/acceptance/src/daemon.rs`: the comment of `Daemon::signal` (“The one function that passes a signal to the sender”) and the comment of `Sender` (“What a `Daemon` hands a signal to. It gets a target and a signal only for a child that the `Daemon` still holds”). 020, H11 (“at exactly three places”) and the table of H15, which 020 asks every task that changes how the harness stops a process to keep true.

The design names the first sentence only. Both stay as they are: a frozen file is not changed for a comment, and the sentence of `lib.rs` stays true, because `system_sender` is still the one place that names `send_signal`.

To resolve, in step 2a and in no frozen file: the module comment of `conversation.rs` says that `terminate` is the second function of the harness that passes a signal to the sender, and gives the rows that the table of H15 would have for the file. `start` and `start_unread`: nothing, held. `send`, `send_bytes`, `close_input`, `line`: nothing, as it was. `terminate`: the signal if the child is held, as it was. `end`: `try_wait` in every poll, collected on return. The drop: nothing if collected, else `Child::kill` and `wait`, collected. The two comments of `daemon.rs` are reworded by the task that next changes that file for a reason of its own.

### P3-4. The window that CV11 narrows is wider than the two pipes

CV11; 166, design review 1, P3-8; test cases 5 (b), 13, 14 and 15.

On macOS every descriptor is made and marked close-on-exec in two steps, the sockets of a case as well as the pipes, and `Sandbox::run`, `run_piped`, `run_closed_stdout` and `spawn_daemon` start their children outside the lock. What that can do in this target:

- A writing end of a conversation's output that another child inherited delays `end()` until that child has ended. The longest-lived other child is the daemon of case 18, about a second.
- A reading end of the pipe of `start_unread` that another child inherited lets the first write of case 15 (a) succeed for as long as that child lives; the bridge then waits for its input and the case ends by the watchdog. It needs the one start of a daemon in the target to fall between two system calls of another thread.
- A listener that another child inherited changes nothing: the stop of the server in case 13 removes the socket file (seen on both systems: nothing is at the path behind the stop, and the call fails with “No such file or directory”), and case 14 holds its listener anyway.

None was seen: 3 runs of the target with its cases in parallel on macOS. Linux makes these descriptors in one step and has no window. No change is asked in this task: the lock is the part that a new file can do. If a case that gives a process an unread output ever ends by the watchdog on a Mac, the cure is one lock in the harness around every start of a child and every making of a descriptor, which is a harness task through specification review.

### P3-5. Rule 5 of the test cases and the cases 2, 3, 15 and 16

`test-cases.md`, rule 5 (“ends it with `end()` and makes the check `ONLY`, unless it says otherwise”); the cases 2, 3, 15 (a), 15 (b) and 16.

None of the five says “otherwise” in words. Case 2 ends a conversation whose output is the help, so `ONLY` cannot be meant; the cases 3, 15 (a) and 16 name an empty standard output, which is `ONLY` with no line; 15 (b) names no standard output, and CV8 makes it empty. The acceptance test author reads the rule as: the column “Expected” of a row wins. That is how the probe of this review was written, and it needed no other decision.

### P3-6. Three branches that a statement names and no case can run

ME3, ME4, MH4; assumption A7; the sentences under the tables of `test-cases.md`.

- ME3, an input that cannot be read: the harness gives a process a pipe or `/dev/null`, never an input whose read fails. Unit case 32 holds the line, and the way from the error to the code 1 is the `?` and the `error_line` that case 15 (a) runs for `McpError::Output`.
- ME4, a failure of the setting `socket` and of the runtime: `Sandbox::command` always sets the socket, and 300 gives the setting a default, so a frozen case would be wrong on that day. The text of the stub is held by the unit test of `crates/pero/src/settings.rs` that is on main, and the arm asks for the client in its first statement. Only the branch of the clock has a case (16).
- MH4, “the setting `socket` is not read” for a help: by reading of `main`, where a help leaves before `run`.

No change is asked. They are listed so that nobody takes the statements as shown by a run.

## Rulings on the nine points

**1. The two lines in `tests/acceptance/src/lib.rs`.** They may be added. The file states the rule itself (“a later task puts its helpers into a file of its own in this folder and touches this file only by the lines that declare and export that file”), 020 gives it to every later task, and 166 was ruled the same way (its design review 1, ruling 2). This review is the specification review of that change. The acceptance test author adds them in step 2a, with `conversation.rs`: `mod conversation;` between `mod clock;` and `mod daemon;`, and `pub use conversation::Conversation;` between the exports of `clock` and of `daemon`. The freeze record of 175 lists everything below `tests/acceptance/tests/mcp_wire/`, `tests/acceptance/src/conversation.rs` and `tests/acceptance/src/lib.rs`; `git diff main -- tests/acceptance/src/lib.rs` shows those two added lines and nothing else, and no other file below `tests/acceptance/` that is on main changes, `daemon.rs`, `child.rs`, `piped.rs` and `Cargo.toml` included. With exactly these two lines the 22 unit tests of the harness and the seven frozen targets of test case 41 pass on both systems.

**2. The comment in `daemon.rs`, and a second function that signals.** The comment stands, and so does the one of `Sender` (P3-3). A second function is safe, for these reasons, each checked in the files:

- It signals only the child it holds. `terminate` looks at `HeldChild::is_held()` and hands the sender `SignalTarget::Process` of the id that `std` gave at the start, never a group and never an id from anywhere else (CV6; unit case 22 with the recording sender).
- An ended child keeps its process id until its parent collects it, so the id cannot be given to another process while the child is held (020, H11, point 2). What this rests on is 020, H11, point 5: the test process does not ignore the signal of an ended child and waits for a child only through its `Child` value.
- Only `HeldChild` collects, in `child.rs`, and it writes the state in the statement that makes the call. Of the functions of `Conversation` only `end` and the drop call it. `end` takes the conversation, so no call of `terminate` can follow it, and the threads of the file hold ends of pipes and channels, never the child.
- So after the child has ended and was collected there is no `Conversation` left to call `terminate` on; and while it has ended and is not collected, the signal reaches that ended child and nothing else.
- `system_sender` stays the one place that names `send_signal` (CV10), and the drop sends nothing through the sender (unit case 26).

**3. A1, the case at `trace`.** Worth freezing, and also a row for 300. See P3-2: the case is cheap and the row asks for it, but it is a proof only when 300 shows a record to exist.

**4. The lock of CV11.** Right for this task. It costs one static lock in the new file, touches no frozen file, cannot deadlock (one lock, nothing waits under it but the start), and a panic under it holds up no later start (unit case 24, which passed). It closes the window between two conversations, which are the children that live longest with ends of pipes in the target, and leaves the rest as P3-4 says.

**5. A2 and A3.** Both are within 153 and the concept. A2 is the last sentence of section 5.6 of 153 and SO3 of 166; A3 is the sentence before it. The concept names no exit code, no signal and no closed pipe for the bridge. Neither touches the audit record: the daemon records who started or changed something when it takes the request, as the operating system user of the process that connected (153, ID1; case 9 reads that user back from the record of an applied workflow), and the end of the bridge afterwards changes nothing of it. The order also fits how a host ends a server on standard input and output: it closes the input, which gives the code 0, and sends the termination signal only when the process does not end. Seen on both systems: the code 1 and `pero: cannot write the output: Broken pipe (os error 32)` for an unread output with one request; the code 0 when nothing was to be written; no exit code and an empty standard error for the signal, in a held call and while idle. Both are for the person to know; neither blocks.

**6. A4 and A7.** Enough. The refusal of `--config` is an answer of `parse`, which unit case 29 holds whole, and a frozen process case would stand in the way of 300, as 233 and 166 ruled for theirs. A socket that is not set cannot have a frozen case for the same reason (P3-6).

**7. The proof of a clean standard output.** No path of the binary writes to standard output before or after the bridge. Read in `crates/pero/src`: a wrong usage and every other error of `clap` go to standard error and leave before `run`; the error line goes to `std::io::stderr()`; the one logger is built on `std::io::stderr()`; the crate has no `println!` and the lints deny it; a panic, which the code rules keep out of the product, would go to standard error; `std::io::stdout()` is named only in the arms of `command` and in `prune.rs`; the bridge writes whole lines and flushes, so nothing is left in the buffer of `std` at the exit. Seen: every conversation of the probe compares the whole standard output with the lines heard, on both systems. `pero mcp --help` writes its help to standard output by design, and so does `pero --version`; MH4 says so for the help (“the one thing that a `pero mcp …` process writes to standard output that is no message of the protocol, and the bridge is not started for it”). It needs no more than that word: a host that starts the bridge passes no help flag.

**8. Linux.** Run, in one container of `ubuntu:26.04` on aarch64 with Rust 1.101.0, as an ordinary user, twice. Everything that passed on macOS passed there, the signal and pipe cases included, with the cases one at a time and 9 times in parallel. No difference between the systems showed: the same cause text for the broken pipe, no exit code for the signal on both, the same answers of the skeleton. `/bin/sh` there is `dash` and `/bin/cat` is the `coreutils` of that release; the scripts of the unit cases 20, 21 and 25 pass with both. The three waits that only the watchdog ends were run too, on both systems, 60 seconds each: each ends with the panic of the watchdog, and the child is gone behind the drop.

**9. Size and the cases.** The task fits one pull request. The target of 18 cases is 20 tests that take under 2 seconds one at a time and under 1 second in parallel; no case sleeps, reads a clock or uses the network, and every process carries the test clock. Every behaviour statement has a case that fails when it is broken, with these exceptions, all stated by the design or in the findings above:

| Statement | Held by | What no run holds |
| --- | --- | --- |
| MW3, MW4, MO4 | Cases 9, 10 and 16; reading cases 35 and 36 | The negatives: no file, no thread, no task, no buffer, one client function, the logger on standard error |
| MC2 | Unit case 29 | A process case, by D3 |
| ME3 | Unit case 32 | A process whose input cannot be read (P3-6) |
| ME4 | Case 16 | The branches of the socket and of the runtime (P3-6) |
| ME5, MD5 | Cases 8, 13 and 14 (a) | “After a time” and “with no limit of time”: no test may wait to see it |
| MO6 | Case 17 | Cannot fail before 300 (P3-2) |
| MD4 | Case 62 of 153 | Not repeated through the process, by design |
| CV3, CV9 | Unit cases 19, 26 and 27; reading case 40 | The waits that only the watchdog ends have no frozen case, rightly: 60 seconds each. Run once in this review |

## Rulings on the assumptions

| | Ruling | For the person |
| --- | --- | --- |
| A1 | Accepted, with P3-2: the case stays, and the row for 300 carries the condition | Yes: the proof that the board row asks for is not complete before 300, and only with a record that exists |
| A2 | Accepted. It is 153, section 5.6, and A4 of 166 carried on | Yes: a host that stops reading ends the bridge with the code 1 and one line; one that closes the input ends it with 0 |
| A3 | Accepted. It is 153, section 5.6 | Yes: a termination signal ends the bridge at once, in a call too, and the daemon keeps what it has done |
| A4 | Accepted. As A5 of 166 and 233 | No |
| A5 | Accepted. The board row puts the helper into this task, as `piped.rs` was part of 166 | No |
| A6 | Accepted. As A7 of 166; seen against the skeleton on both systems | No |
| A7 | Accepted. It ends with 300 | No |

None contradicts the concept, which says of the bridge only the one sentence that section 12 quotes. None is recorded in `docs/open-questions.md` yet (P3-1).

Also for the person, from section 13 of the specification, unchanged by this review: no real agent host was tried by anybody; one long line can make the bridge hold about 72 MiB; an unknown tool name comes back with some control characters unescaped. The last two are findings of 153.

## Rows for the board

For the row of 300-assembly, in the place of the first text of section 11:

“From 175 design review 1: 300 keeps the `Mcp` arm as 175 wrote it. Its change of the one client function (166, CM7) and of `reads_config` reaches `pero mcp` with the other client commands, and it turns unit case 29 of 175, the refusal of `--config` with `mcp`, as it turns unit case 33 of 166. Case 17 of 175, a conversation with `PERO_DAEMON_LOG_LEVEL=trace`, passes unchanged once the binary reads the setting `log_level`. It proves that no record of the log reaches the standard output of `pero mcp` only if such a process writes a record at that level, and on main it writes none at any level: the bridge and the client write no record (153, D19 and B1), and only the crates `pero`, `pero-api` and `pero-wrapper` depend on `log`. So 300 either has a case of its own in which a `pero mcp` process at the level `trace` is seen to write at least one record to standard error while its standard output holds protocol lines only, or it says in its specification that no such record exists and that the proof stays reading case 36 of 175. At the levels `error`, `warn` and `info` the standard error of a running `pero mcp` stays empty (153, D19; MO5 of 175): nearly every case of 175 checks that with the test clock set, so a record that 300 adds for every command at those levels changes those cases through specification review. If 300 lets a command end quietly on a closed pipe (166, D10), case 15 (a) of 175 changes through specification review. No frozen case of 175 rests on a socket that is not set. Case 18 of 175 compares with what the daemon of 300 answers to `daemon_status` and to the start of a workflow in a space that is not there, and needs no change.”

For the rows of 172-cli-wire-rest, 162-dashboard-wire-ui and 232-ops-install (the wiring of `install`), the same text on each; it is the second text of section 11, confirmed:

“From 175 design review 1: `mcp` is wired by 175. The variant of `install` and the variant of `ui`, with their arms and their lines in the list of unit case 37 of 166, go between `prune` and `mcp`; a command of 172 goes in front of `prune`; nothing goes between `mcp` and the hidden wrapper (166, AD3). Case 1 of 175 fixes only that `prune`, `mcp` and `help` are the first words of lines of `pero --help` in this order, so a name between them changes no frozen case. Such a task is not in development at the same time as 175, or it takes main in before its code review.”

For the row of 173-harness-log-follow-process, and for any later task that has to drive a process over its standard input or read its output while it runs:

“From 175 design review 1: with 175 the harness has `Conversation` in `tests/acceptance/src/conversation.rs`: a process whose standard input a test writes and whose standard output it reads line by line while the process runs, with `close_input`, `terminate` (the termination signal through the sender of the harness, only while the child is held) and `end`. A later task looks first whether it serves its case and builds no second helper for what it does; what it lacks is added to that file through specification review.”

For the row of 175 itself:

“From 175 design review 1 (approved): step 2a adds two lines to the frozen `tests/acceptance/src/lib.rs`, `mod conversation;` and `pub use conversation::Conversation;`, ruled as for 166. The files of the freeze record are everything below `tests/acceptance/tests/mcp_wire/`, `tests/acceptance/src/conversation.rs` and `tests/acceptance/src/lib.rs`, whose difference from main is those two added lines and nothing else. Still to do before the publish: the section `## 175-mcp-wire` of `docs/open-questions.md` is not written, and the specification leaves it to the main session (P3-1). For step 2a: the module comment of `conversation.rs` names `terminate` as the second function that passes a signal to the sender and says where the child is collected (P3-3), and a row of the test cases wins over their rule 5 (P3-5).”

For the backlog of the harness; no row covers it, and 174 is the nearest:

“From 175 design review 1 (P3): on macOS a descriptor is made and marked close-on-exec in two steps, so a child that another thread starts in between inherits it. 175 puts the pipes and the start of a `Conversation` under one lock, which closes the window between two conversations only; `Sandbox::run`, `run_piped`, `run_closed_stdout` and `spawn_daemon` start children outside it (166 design review 1, P3-8). It was not seen in any run. If a case that gives a process an output nobody reads ever ends by the watchdog on a Mac, the cure is one lock in the harness around every start of a child and every making of a descriptor, as a harness task through specification review. The task that next changes `tests/acceptance/src/daemon.rs` rewords the comments of `Sender` and of `Daemon::signal`: since 175 a `Conversation` hands a signal to the sender too.”

The fourth text of section 11, on the freeze record, is replaced by the row of 175 above.

## What I ran and what I only read

Run, in a scratch copy of the tree at `8c5e728` under the ignored `target/dr1-175/`, with its own build folder and `--locked`; no `pero` process was started by hand, only by the tests through the harness. The prototype is mine, from the specification; the designer's scratch was not read.

On macOS 27 (arm64), with the pinned toolchain:

- Case 67 of `ops_wire_prune`, alone and first: passed.
- The unit tests of `pero` with the product change: 45 passed. Five of them are mine for the unit cases 28 to 32, and the list of unit case 37 of 166 has its line `mcp` (unit case 33). The helps, the seven wrong usages and the two refusals of `--config` print as sections 5.1 and 5.2 and MC2 and MC3 give them, and each wrong usage equals the text of `Cli::try_parse_from`.
- The unit tests of the harness with my `conversation.rs` and the two lines in `lib.rs`: 22 passed, the nine of the unit cases 19 to 27 among them.
- The probe of the acceptance cases 1 to 18, 20 tests: all passed, once one at a time and 3 times in parallel. Case 12 heard a first line of 1 800 134 bytes. Case 13 got “No such file or directory” both with nothing at the path and behind the stop. Case 18 got `unavailable` for `daemon_status` and `not_found` for the start from the skeleton, each passed on as `BAD`, and the daemon ended with the code 0.
- The seven frozen targets of test case 41 with the product change: `skeleton` 42, `api_server` 48, `cli` 54, `cli_wire` 27, `mcp` 93, `ops_wire_prune` 47, `ops_system_space` 41, all passed, the numbers of section 3.
- The three waits of a conversation that only the watchdog ends (a send that the process does not take, a line that does not come, an end of a process that waits): each ended after 60 seconds with the panic of `wait_for`, and the child was gone behind the drop.

On Linux (one container of `ubuntu:26.04`, aarch64, Rust 1.101.0, an ordinary user, temporary folders on a memory file system, the source read-only), in two runs of the same container:

- Case 67 alone and first; the unit tests of `pero` (45); the unit tests of the harness (22); the probe one at a time (20) and 9 times in parallel (20 each); the nine unit cases of the conversation 8 times more; the seven frozen targets with the numbers above; the three waits of the watchdog. All passed.
- `cargo clippy -p pero -p pero-acceptance --all-targets -- -D warnings` with the product change and my files: clean.
- In the first run the frozen target `api_server` failed in its case 37, which needs `/usr/bin/curl`, and my container had none; that stopped the step before the other targets. It was my setup. The second run had it, and all seven passed.

Also run: one `cargo tree --locked --offline -p pero -i log` in the worktree itself, which reads the manifests and builds nothing.

Only read, not run: the seeded faults of the test cases 44 to 49; `scripts/check.sh` and the formatting; the specifications and reviews of 153, 166 and 020 where this design cites them; the code of `crates/pero/src` and of `crates/pero-api/src/mcp.rs`; the harness; the frozen targets `mcp` and `cli_wire`.

A note on section 14 of the specification: its two sizes for case 12 differ from mine by 2 and by 4 bytes. No case compares them.

## What nobody has verified

- A real agent host against `pero mcp` (section 13; finding F8 of the design review of 153). That includes a host that gives the process sockets and not pipes as its standard streams, and a terminal as its input.
- The level `trace` in a `pero mcp` process: it cannot be set before 300 (P3-2).
- The window of CV11 happening, with the lock or without it (P3-4).
- An input whose read fails, and a standard stream that is closed and not merely unread (P3-6). For a closed one I expect, from what I know of the standard library and without a run, that the process gets `/dev/null` in its place at the start and ends with the code 0.
- Linux on x86-64 and with the GNU `cat`, which is what the check on GitHub runs: my Linux was aarch64 with the tools of Ubuntu 26.04.
- The designer's own draft of the harness file, and the unit cases and the target as their authors will write them: what passed here is a second reading of the same text.
- The termination signal while the bridge waits in a write to a full pipe. ME6 names two places, and this is neither.
- What the daemon does with a command whose client has gone. “Is not undone” in A3 rests on 150 and 153 and was not run here.

## Left on disk, and refused commands

Left, because only `rm` removes it: `target/dr1-175/` in the worktree, ignored by git, with `tree/` (the scratch copy with the prototype), `tree.tar`, `logs/` (12 files) and `linux/` (four scripts). Its build folder was removed with `cargo clean` (2.9 GiB). In the build volume of the Linux container the folder of this review is empty after `cargo clean` in both runs and stays as an empty folder. Nothing is at `.pero` in the home folder, at the start and at the end.

No command was refused. No tracked file was changed but this one.

Ruling: the tests stand

# 175-mcp-wire: ruling on the acceptance tests of step 2a

Asked by the main session before it records the freeze. Ruled at `940a607` (“Add the acceptance tests of 175-mcp-wire”), which stands on the merge of main `b160ce5` and on this review. Against `b160ce5` the branch changes nine files below `tests/acceptance/` and no other there: `src/conversation.rs` (new), `src/lib.rs` (two added lines) and the seven new files of `tests/mcp_wire/`.

No P0, no P1 and no P2 finding. Two more P3 findings, P3-7 and P3-8, for the documents and the backlog. The author changes nothing, and I need not see the tests again. The freeze record is those nine files as they are at `940a607`; the commit of this ruling changes this file alone.

How the ruling was made: the nine files were read whole, and the section “Acceptance tests” of `notes.md`. Then the committed files were run, unchanged, on macOS and on Linux, against the product change of sections 5.1 to 5.3, written once more from the specification into a scratch copy. The author's stand-in was not read.

## The six items of “Beyond the case texts”

### 1. The support file of 153 is included and not copied: the include stands

**What is there.** `tests/acceptance/tests/mcp_wire/main.rs`, lines 68 to 70, takes the frozen `tests/acceptance/tests/mcp/support.rs` of 153 in as the module `mcp_support`, with `#[path]` and `#[allow(dead_code)]`. `mcp_wire/support.rs` holds what 175 adds, and `HELLO` and `BASE` written anew, because the target `mcp` keeps those two in `stub.rs`, a file of cases.

**What the specification says.** D15: “Its `support.rs` is written anew from the frozen files of the target `mcp`, which are copied and not included.” The first paragraph of “Conventions” of the test cases says the same. The target departs from the letter of both. That is no reading of D15: it is a departure, made on the brief of the main session, and this ruling accepts it. For this target the two sentences are replaced by: the helpers of `tests/acceptance/tests/mcp/support.rs` are taken in unchanged with `#[path]`, and what the target `mcp` keeps in a file of cases is written anew (P3-7).

**Why it stands.**

- The reason behind D15 is met. D15 rests on 166, whose section 5.5 gives the reason for a copy: “the file of 152 is frozen and is not touched”. The include touches nothing: the branch changes no file below `tests/acceptance/tests/mcp/`.
- D15 fixes a means. No statement of section 6 and no row of a case is involved. What the rows ask is that the helpers have “the meaning that `tasks/153-mcp/test-cases.md` gives them”. Included, they are the very code that the 93 tests of 153 run on and that went through the reviews and the seeded faults of 153. A copy would be several hundred new lines in a file that is frozen with this step, which nobody has compared with their original and which can differ from it only by a mistake.
- The rules of the target hold for the included file too. It names none of `pero_exe`, `get_program`, `get_envs` and `current_exe`, builds no `Command`, sends no signal and has no pause (searched). So WK5 holds whether “a file of the target” means a file of its folder or a file that is compiled into it. The search of reading case 38 is over the folder and finds nothing.
- No case uses the helpers of that file that run the bridge inside the test process (`On::bridge`, `talk`, `talk_bytes`, the field `client`): searched in the target, and none is named. Every case talks to a `pero mcp` process.
- The repository does both: the frozen targets `cli`, `mcp` and `cli_wire` say of themselves that they include no file of another target, and the `engine_*` targets and `workflow_parse` take support files in with `#[path]`. `CLAUDE.md` has no rule on it. This ruling binds no other task.
- My own probe of the cases 1 to 18 in the review above took the same file in the same way. What I approved was seen to work in this form and not in the other.

**What it costs.**

- The nine files of the freeze record are not everything the target is compiled from. The tenth is frozen by the record of 153 and by the check that a branch changes no other file below `tests/acceptance/` compared with main, so nothing unreviewed reaches `mcp_wire` through it.
- The module comment of `tests/acceptance/tests/mcp/support.rs` (“Helpers shared by the test modules of this task”) becomes inexact, as two comments of `daemon.rs` did (P3-3). A frozen file is not changed for a comment.
- The helpers of that file that `mcp_wire` does not use are compiled into it unused.

**What each choice means for a later change of `tests/acceptance/tests/mcp/support.rs`.** Such a change comes only through a specification review, whichever holds.

- With the include, as ruled: the change is one review over two targets. A changed text or comparison (the instructions `I`, a form of a tool result, `assert_same`) reaches the 20 tests of `mcp_wire` while no file of 175 changes: the diff of the nine files stays empty, and the target compares with something else. So that review names both targets, runs both and reads the 18 cases of 175 against the change. A comparison that is loosened is loosened for both. An item that is removed or renamed and that `mcp_wire` names stops the target from compiling, which `scripts/check.sh` shows, and the case files of 175 then change in the same review. A helper that only the target `mcp` should get does not go into the shared file. The row below says this for the board.
- With a copy, as D15 was written: the change would not reach `mcp_wire`. Where the bridge itself changed what it says, `mcp_wire` would fail until its own `support.rs` got the same change: two frozen files of two tasks in one review, each time. Nothing is silent either way. The copy pays with a second edit and with two definitions that can drift apart; the include pays with a file that has two users and does not say so itself.

**If the person prefers D15 as written**, the change is small and changes no test. The acceptance test author copies into `tests/acceptance/tests/mcp_wire/support.rs` the 32 items of the file of 153 that the target names (`Canned`, `On`, `nobody`, `canned`, `stub`, `serve`, `refused`, `REFUSED`, `ONE`, `E_PARSE`, `E_METHOD`, `req`, `req_with`, `mreq`, `note`, `note_with`, `call`, `call_with`, `mcall_with`, `res`, `err`, `err0`, `m`, `ack`, `good`, `bad`, `fail`, `listed`, `listed_modern`, `discovered`, `initialized`, `assert_same`), with the private items they rest on and without `On::bridge`, `talk`, `talk_bytes` and the field `client`. The lines 68 to 70 of `main.rs` go, the `use` lines of the five case modules name `crate::support`, and the paragraph “The helpers” of `main.rs` and the module comment of `support.rs` are reworded. That result I would have to see, the copied items against their originals.

### 2. Case 18 also fails when it cannot judge an answer: stands

`assert_judged` in `tests/acceptance/tests/mcp_wire/process.rs`. The row lets the case assert that neither answer of the daemon is an error with the code `unknown_command` or `bad_request`. An answer whose status is not 200 and whose body does not read as an `ErrorBody` has no code to look at, and the expected value of the row is not defined for it: `RESULT(d)` is `BAD(body)` for every status but 200, and the bridge answers `BAD` only for a body that reads as an error (153, TR2); for one that does not it answers `FAIL` and asks the daemon for its version (153, TR3 and DV1). So the test fails closed, with a text that says that the case cannot judge. It can fail so only for a daemon that breaks the contract of the API, and then the failure is right.

### 3. Case 2, “the same standard output”: stands

`tests/acceptance/tests/mcp_wire/help.rs`: the output of the process with the open input is compared with that of `["mcp","--help"]` through `sb.run`, the same arguments in the same case. The three forms are not compared with each other, which the row does not ask.

### 4. Case 1, the order of `prune`, `mcp` and `help`: stands

The test looks for the three as first words of lines in this order and lets other lines stand between them. That is MH1 word for word (“a later task may put other names between them”) and what the row for 172, 162 and 232 above rests on. Unit case 33 holds the exact list.

### 5. The checks of a case's own premises: stand

`BIG` has more than 800 000 bytes (the row of case 12 says so); the text that `say` sends has no line feed (“which is one line” in “Conventions”); nothing is at the path of `NO_CLOCK` (“at which nothing is”). Each looks at what the test itself made, before a process is started with it, and none can fail for the product.

### 6. The thread of case 14 (a): stands

It polls its listener through `wait_for`, sets the connection to blocking, reads one whole request, hands it over and waits on the second channel: rule 3 and the row. It also gives up when the test has let go before a connection came. That is the wait of rule 2 (“which ends when the test lets go or ends”), and it asserts nothing. The join that fails the case for a panic of the thread is rule 5.

## The three faults of the harness that no test caught

Reading is enough for all three, and no unit case is added in this step.

The reason holds for a harness file as for any other frozen file. `conversation.rs` is frozen with this step, so the code that is there stays as it is: a reading that is made now holds until a specification review changes the file, and a unit case would guard only that later change. For the code that is there, each of the three is a few lines, read here at `940a607`:

- Fault 75, `end` closes the input (CV4, CV7). `end` names `self.child`, `self.heard` and `self.errors` and nothing else: not the input, not the sender. The input is let go when the conversation is dropped at the return of `end`, behind both waits.
- Fault 85, a part of a line is returned (CV5). `Heard::next_line` gives a line only from the arm that found a line feed. `line` returns what that function gives and nothing else: without a line it waits, or panics when the output has ended.
- Fault 88, `end` does not wait for the end of the output (CV7). The second wait of `end` returns only when `ended` is set. `take_in` sets it only when the channel is empty and the reading thread has gone, and that thread goes only at the end of the pipe, or behind a read error that it has handed over, at which `take_in` panics.

The notes leave the three to reading case 40, whose text does not name them. The code reviewer reads these three sentences with that case; the row for 175 below says so.

Whether a case could exist at all:

- Fault 75: none without a wait that only the watchdog ends, as the author says: the right `end` waits for ever for a process that waits for its input. I ran that wait once against the committed file, as a probe and not as a test: `end` of a `cat` whose input is open ends by the watchdog after 60 seconds, and the same process ends with the code 0 when the test closes the input first. So the committed `end` closes no input, on both systems. It matters: the cases 2, 3, 14 (b), 15 (a) and 16 prove that a process ends “with the input left open” only because of it.
- Fault 88: none that fails for certain. A test cannot call anything between the collecting of the child and the return of `end`. What the fault could hide is a byte that the product writes behind the last line a case heard. Case 5 (a) holds that without a conversation, for an input that ends at once.
- Fault 85: it cannot make a case of `mcp_wire` pass wrongly: a part of a line is no JSON object, and `ONLY` compares the whole output. A case that fails for certain does exist, without a process and without a pause, through the private `Heard` alone. It is owed by the task that next changes the file (P3-8).

## What else the nine files assert, and `conversation.rs` against CV1 to CV12

Read whole: `tests/acceptance/src/conversation.rs` with its nine unit tests; the diff of `tests/acceptance/src/lib.rs`; `main.rs`, `support.rs`, `help.rs`, `lines.rs`, `talks.rs`, `ends.rs` and `process.rs` of `tests/acceptance/tests/mcp_wire/`. Of `tests/acceptance/tests/mcp/support.rs`, the items that the target names.

**The cases.** Each of the 20 tests was read against its row, the rules and “Conventions”, and each of the nine unit tests of `conversation.rs` against its row of the cases 19 to 27. None asserts more than its row, the conventions and the six items above, and none asserts less. What I looked for in particular and did not find: a comparison of a cause that the system words; a literal text of the stub engine or of the skeleton; a comparison of the three helps of case 2 with each other; a look at the standard error in case 17; a comparison as bytes of a message; a process command that a case builds. The cases 2, 3, 15 and 16 end a conversation without `ONLY`, as P3-5 ruled. `BASE` and `HELLO` are those of `tests/acceptance/tests/mcp/stub.rs`.

**The harness file.**

| Statement | In the file |
| --- | --- |
| CV1 | `begin` makes two pipes and a temporary file without a name, starts through `HeldChild::spawn` and drops the command behind the start |
| CV2 | The reading thread is started before the child |
| CV3 | A thread writes; `send_bytes` waits for it through `wait_for`; a failed write and a `send` behind `close_input` panic |
| CV4 | `close_input` takes the input, lets go of it and waits until the thread has closed the pipe; a second call returns at once; no other function takes the input |
| CV5 | As under fault 85 above; the panic at the end of the output has the bytes behind the last line and the standard error so far |
| CV6 | `terminate` looks at `is_held` first, then builds the target from the id that `std` gave and calls the sender, with no call on the child between them. It is the form of `Daemon::signal` |
| CV7 | `end` waits through `wait_for` for `collect_if_ended`, then for the end of the output; the output is every byte from the first |
| CV8 | `start_unread` drops the reading end before the start, under the lock; `line` panics |
| CV9 | The drop is `kill_and_collect` and nothing else |
| CV10 | The file sets the three streams of the command and nothing else of it. It does not hold the texts `send_signal`, `sleep` and `Child::kill`. `Command::new` stands three times, all in the unit tests: `/bin/cat`, `/bin/sh` and the name `pero` of case 24 |
| CV11 | One static lock is held from before the first pipe to behind the start; it covers the two pipes, the file of the standard error, the two threads and the start. A poisoned lock is taken |
| CV12 | `lib.rs` has the two lines at their places in the alphabet, and nothing else of it changed |

The module comment does what P3-3 asked: it names `terminate` as the second function that passes a signal to the sender, gives the rows that the table of H15 would have, and says what the lock of CV11 does not close. Only `end` and the drop collect the child.

Two things that are no findings. `terminate` does nothing when `Pid::new` refuses the id; that cannot happen for an id that `std` gave, and `Daemon::signal` has the same form. Unit case 21 (c) asserts that `line` panics and not the text of the panic, which is what its row says.

## Two more findings

### P3-7. D15 and “Conventions” say copied, and the target includes

Specification, D15, second sentence; `test-cases.md`, “Conventions”, first paragraph; `tests/acceptance/tests/mcp_wire/main.rs`, lines 17 to 24 and 68 to 70. Item 1 above.

The two sentences are not changed by a role session now: the design is approved. This ruling is the record. If the task returns to design for another reason, the designer rewords both to what item 1 says. The comment of the frozen `tests/acceptance/tests/mcp/support.rs` stays.

How it came about is for the main session: its brief for step 2a carried a general rule that the approved specification of this task contradicts. A brief for step 2a repeats what the specification of the task says about its support files and adds no rule beside it. The next place where the two meet is 172, which 166 tells to copy (its section 11); the row below asks its design to say which holds.

### P3-8. A part of a line is no line: the one of the three faults that a unit case can hold

CV5; `tests/acceptance/src/conversation.rs`, `Heard::next_line` and `line`; `notes.md`, “Survivors”; reading case 40.

The code is right (above). What is missing is a case for the day the file changes. The task that next changes `conversation.rs` adds it, in that file, with no process: `Heard::reading` on a pipe whose writing end the test holds. The test writes `a`, a line feed and `thr`, waits through `wait_for` until five bytes are taken in, and sees that `next_line` gives `a` and then nothing while the output has not ended. It writes `ee` and a line feed, waits for eight bytes and sees `three`. It lets go of the writing end and waits for the end. The faults 75 and 88 can have no such case; they stay with the reading.

## Rows for the board, added by this ruling

For the row of 175 itself, behind the text of the review above:

“From the ruling on the acceptance tests of 175 (the last part of design review 1): the tests stand as they are at `940a607`. The freeze record is nine files: `tests/acceptance/src/conversation.rs`, `tests/acceptance/src/lib.rs` with its two added lines, and `main.rs`, `support.rs`, `help.rs`, `lines.rs`, `talks.rs`, `ends.rs` and `process.rs` below `tests/acceptance/tests/mcp_wire/`. The target also compiles `tests/acceptance/tests/mcp/support.rs` of 153, taken in unchanged with `#[path]`; that file is not in the record of 175 and stays frozen by the record of 153. The code reviewer reads three more sentences with reading case 40: `end` names neither the input nor the sender; `line` returns a line only at a line feed; `end` returns only behind the end of the output. Still to do before the publish: the section `## 175-mcp-wire` of `docs/open-questions.md` (P3-1).”

For every later task that changes `tests/acceptance/tests/mcp/support.rs`; no row covers it today, so it goes to the backlog of the harness and to 300 if it changes what the bridge says:

“From the ruling on the acceptance tests of 175: `tests/acceptance/tests/mcp/support.rs` is compiled into two targets, `mcp` of 153 and `mcp_wire` of 175. A change of it, which only a specification review can make, is reviewed against the cases of both tasks, and both targets are run. A changed text or comparison reaches the 20 tests of `mcp_wire` with no file of 175 changing. A removed or renamed item that `mcp_wire` names needs the case files of 175 changed in the same review. What only the target `mcp` needs goes into a file of its own and not into the shared one.”

For the row of 173-harness-log-follow-process and for the backlog of the harness: the task that next changes `tests/acceptance/src/conversation.rs`:

“From the ruling on the acceptance tests of 175 (P3-8): the task that next changes `tests/acceptance/src/conversation.rs` adds a unit case to that file that no test holds today, a part of a line is no line, with no process: `Heard::reading` on a pipe whose writing end the test holds. The test writes `a`, a line feed and `thr`, waits through `wait_for` until five bytes are taken in, and sees that `next_line` gives `a` and then nothing while the output has not ended; it writes `ee` and a line feed, waits for eight bytes and sees `three`; it lets go of the writing end and waits for the end. That `end` closes no input and that `end` waits for the end of the output can have no case without a pause: they stay with the reading of that file.”

For the row of 172-cli-wire-rest:

“From the ruling on the acceptance tests of 175 (P3-7): 166 tells 172 that `support.rs` of `cli_wire` is copied and not included (its section 11), and the brief of the loop for step 2a said for 175 that a new target takes earlier support files in unchanged with `#[path]`. For 175 the two disagreed and were ruled after the tests were written; the include stood. The design of 172 says in its specification which of the two holds for its target and why, and the brief of its step 2a repeats the specification and no general rule beside it.”

## What I ran for the ruling, and what I only read

Run, in a second scratch copy of the tracked tree at `940a607` under the ignored `target/dr1-175/`, with its own build folder, `--locked` and `--offline`. The nine files are the committed ones, unchanged. `crates/pero/src/main.rs` of the copy got the variant, the error variant, the arm of `reads_config` and the arm of four statements, letter for letter from sections 5.1 to 5.3. No `pero` process was started by hand.

On macOS 27 (arm64), with the pinned toolchain:

- Case 67 of `ops_wire_prune`, alone and first: passed.
- The unit tests of the harness: 22 passed, the nine of `conversation.rs` among them.
- The target `mcp_wire`: 20 passed with its tests in parallel, and 20 one at a time.
- A probe of my own with four tests, the three waits that only the watchdog ends and one counterpart: a `send_bytes` of 4 MiB that the process does not take, a `line` that does not come, and an `end` of a `cat` whose input is open each end after 60 seconds with the panic of the watchdog, and the child is gone behind the drop; the same `cat` ends with the code 0 and its whole output when the test closes the input first.

On Linux (one container of `ubuntu:26.04`, aarch64, Rust 1.101.0, an ordinary user, the source read-only):

- Case 67 alone and first; the unit tests of the harness (22); `mcp_wire` four times with its tests in parallel and once one at a time (20 each); the nine unit cases of `conversation.rs` three times more, one of them one at a time; the probe of the four waits. All passed. `/bin/sh` there is `dash`, and `/bin/cat` is the `coreutils` of that release.

Why a run at all: the notes say that the faults of the harness were seeded in the scratch copy of `conversation.rs` and switched by a variable, and they do not say whether the runs that passed used that file or the committed one. So the committed file was run here as it is.

Only read: the seeded faults of the author and their table; the author's run of the seven frozen targets and of the whole crate before and after; its run of the linter and of the formatter. Not run by me in this step: the unit tests of `pero` (the list of unit case 37 of 166 is the developer's to change), the seven frozen targets, `scripts/check.sh`.

## What nobody has verified, in addition

- The three properties of the faults 75, 85 and 88 by a test that is kept. The first was seen once by the probe; the other two rest on the reading above.
- The committed files on Linux on x86-64, which is what the check on GitHub runs.
- The copy that D15 describes: nobody has written it.

## Left on disk by the ruling, and refused commands

Left in addition, because only `rm` removes it: below the ignored `target/dr1-175/` the folder `tree2/` (the second scratch copy, sources only), six more files in `logs/` (`r2-…`) and two more scripts in `linux/` (`outer3.sh`, `inner3.sh`). The build folder `build2/` was removed with `cargo clean` (1.8 GiB). In the build volume of the Linux container the folder of this review is empty after `cargo clean` and stays as an empty folder. Nothing is at `.pero` in the home folder, at the start and at the end.

No command was refused. No tracked file was changed but this one. Still open from the review above: P3-1, the section `## 175-mcp-wire` of `docs/open-questions.md` is not on the branch.
