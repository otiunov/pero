Verdict: changes requested

# 166-cli-wire: design review 1

Reviewed: `tasks/166-cli-wire/spec.md` and `tasks/166-cli-wire/test-cases.md` of design iteration 1 (commit `7c20069`), with `tasks/166-cli-wire/notes.md` and the section `## 166-cli-wire` of `docs/open-questions.md` (A1 to A8). Read against `CLAUDE.md` (“Commands”, “Output and log”, “One binary and the wrapper”, “Tests and time”, “Tests”), the concept (“Architecture”, “Configuration”, “API and MCP”, “Secrets”), the task folders of 152, 233 and 027, the merged code of `crates/pero/src/` and `crates/pero-api/src/` (`cli/`, `client.rs`), the harness in `tests/acceptance/src/`, the frozen targets that look at an error line, and the rows of the board that the design names.

One P2 finding is open, in one acceptance case; it is resolved by one sentence of `test-cases.md`. Nothing else blocks: the product design, the harness addition, the answer on the frozen tests and the eight assumptions hold. Eight P3 findings go to the backlog.

## Findings

**P2-1. Case 14 depends on which of two events comes first, and nothing but a pause orders them.** `test-cases.md`, case 14 (“closes its writing side at once, reads it to its end”), and the rule of the file for every acceptance case (“no case sleeps and none measures time”); `CLAUDE.md`, “Tests and time” (“A test never sleeps to let time pass and never depends on how long something takes”).

The case expects that the thread read a request that starts with `POST /v1/daemon_status HTTP/1.1`. That holds only when `pero` has written its request before it sees that the other side closed. The client of `hyper` reads before it writes: the first poll of a new connection looks for the end of the connection before the head of the request is written (`proto/h1/conn.rs`, `require_empty_read`, reached from `poll_read` in `poll_loop` of `dispatch.rs`, in front of `poll_write`). When the end is already there, the connection is given up, the request that was not started is handed back as cancelled, and nothing is written. The thread then reads nothing, and the line of `pero` ends with `operation was canceled: connection closed before message completed`. The code 1, the empty standard output and the start of the line, which `STARTS` compares, are the same in both orders; the assertion on what the thread read is the one that fails.

What orders the two events in the case is the 5 ms pause of `wait_for` between two calls of `accept`. I ran the case as it is written, in a scratch copy, against the binary with the product change: in 6 300 rounds the thread read no request in 3. With a blocking `accept`, which removes the pause, it read no request in 244 of 300 rounds. So the order is open, and the rate of the written form is low on this machine and not zero; I expect no better of a runner with two cores under the load of the other test programs, and did not measure it. The case is frozen once it is written, so the cure then costs a specification review.

Resolve: the thread reads the request to its end before it closes, the head up to the empty line and the body of the length that the head names, then closes the connection without an answer and returns what it read. That is how `Upstream` and `UpConn` of the frozen target `dashboard_ui` take a request. In this form the client has always written its request when it meets the end, every one of 300 rounds read the request, and the cause was the same text in all of them. The expected column of the case needs no change.

**P3-1. PH4 has no case, and half of PH5 has none.** `spec.md`, PH4 and PH5; `test-cases.md`, cases 28 to 30 and 42. No case reaches the watchdog path of PH4, and none can without waiting for it. Nothing shows that the functions send no signal but that one and sleep only through `wait_for`; case 28 shows the argument and the variable, and not the working folder. Resolve: one reading case for the code reviewer, `tests/acceptance/src/piped.rs` against PH1 to PH6, which also reads that the command is dropped after the start (PH1, last sentence: without it no reader meets the end).

**P3-2. AD10 does not say that a row of the daemon case must be answered the same twice.** `spec.md`, AD10 and D12; `test-cases.md`, `SHOWS`. `SHOWS` sends a request with `http_request`, then lets `pero` send it again, and compares. The four rows of this task are reads or changes of a space that is not there, so they are safe. 172 wires `rerun`, `resume`, `cancel`, `pause`, `unpause`, `apply` and `delete`: a row of them that a daemon carries out would change something twice and answer twice differently, and it would break on the day 300 serves the command, in a frozen case. Resolve: one sentence in AD10, that a row names a request which any daemon answers the same twice, a read or a change of something that is not there. A smaller thing in the same place: the side of RD2 in `SHOWS` expects the code 0 for every status 200, and RD2 itself excepts a reload with a rejected entry; no row of this task meets the difference.

**P3-3. AD4 and AD5 name the client commands of the 152 table, and `ui` and `mcp` are clients outside it.** `spec.md`, AD3, AD4, AD5 and CM7; `CLAUDE.md`, design rule “thin clients of one API”. `pero_dashboard::ui` takes a `&Client`, and `pero mcp` is a client by the concept. AD3 puts both among “the commands that are no client commands of that table”, so “a client command answers what `Run` answers” and “the client from the one function of CM7” do not reach them by their wording. A wiring task that built its client in a second place would leave 300 two places to change, which A8 was written to prevent. Resolve: say in AD4 and AD5 “a command that builds a `Client`”.

**P3-4. AD3 leaves the order of `install`, `ui` and `mcp` to the order of the merges, and its promise does not hold for the list of case 37.** `spec.md`, AD3, AD9 and A1; `test-cases.md`, case 37. “Each later one behind the last of them” makes the help depend on which task merges first; naming the order now costs one clause. “Tasks that add variants in different places of this order do not meet in one line” holds for the enum and the two `match`es, where each command has lines of its own. It does not hold for the three commands above, which all add behind the same line, nor for the list of names that case 37 compares whole: `rustfmt` packs an array of short texts several to a line, so every wiring task edits the same line. Resolve: name the order of the three in AD3, and say in AD9 that the list stands one name to a line (as the lines of one text, for example). The rest is for the main session, as P3-8 of the 152 review was: see the board changes.

**P3-5. The first line of `pero run --help` is held by a unit case only.** `spec.md`, HP3; `test-cases.md`, cases 1 and 35. Case 1 holds the line of `run` in `pero --help`. The help of `pero run` itself, which is where 152 integration 1 (P3-1) found the untrue line, is compared only in unit case 35. One more row in case 2 holds it at the level at which it was found.

**P3-6. A help into a closed pipe is not named.** `spec.md`, SO3, EL5 and A4. SO3 speaks of “a command that has something to write”. My run shows that `pero --help` into a pipe that nobody reads exits with 0 and writes nothing: `clap` drops the error of the write. So the binary already ends quietly in one place, and the person who decides the entry “a closed pipe” should know it. Resolve: one sentence in SO3 or EL5, and nothing in a case, because it is an answer of `clap`.

**P3-7. Two conventions describe the helpers of 152 other than they are.** `test-cases.md`, “Conventions”. `unread::<C>(status, body)` is described as the text of the error; the helper of `tests/acceptance/tests/cli/support.rs` returns two texts, the error and its `serde_json` cause. `SAME` and `TAIL` are named as values of that file and are the functions `same()` and `tail()`, and `ME` and `TEAM` are `me_seed()` and `team_seed()`. The target has its own copy, so nothing fails; the acceptance test author should not be sent looking for names that are not there.

**P3-8. On macOS the closed pipe has a window that no test can close.** `spec.md`, PH1 and PH3; `CLAUDE.md`, “Tests and time”. The standard library makes a pipe on macOS with `pipe` and sets close-on-exec on its two ends afterwards (`library/std/src/sys/pipe/unix.rs`; Linux uses `pipe2` and has no such window). A child that another thread of the same test program starts between those calls inherits the reading end, and for as long as that child lives the pipe of `run_closed_stdout` has a reader: a short output is then written with success, and case 26 or unit case 29 (b) fails. The window is a few system calls wide, I did not see it happen, and `PruneCall::closed_stdout` of 233 has had it since it was frozen. No change is asked of this task. If it ever shows as a flaky test, the cure is a harness task: one lock around the making of a pipe and the start of a child.

## Rulings on the ten points

### 1. The frozen tests

**True: no frozen test changes, also not in `ops_system_space` or in a target that the design does not name.**

By reading, on main `d9a292e`: the only frozen targets that compare an error line of a `pero` process are the four of section 3 (`skeleton`, `ops_wire_prune`, `api_server`, `cli`). `ops_system_space` starts `pero prune --step` through `PruneSandbox` and expects an empty standard error of a cleanup that succeeds (`step.rs`). `wrapper_run/groups.rs` only asserts that two marks are absent from the output of a daemon. The three lines `/nonexistent/pero: no such program` of `engine_core` and `engine_retries` are texts of an engine in the test process and no line of the binary. Every compared text holds paths below the temporary folder of its test and printable characters only.

By running: a scratch copy of main `d9a292e` with the product change of the design (the prototype `main.rs` of the designer), case 67 of `ops_wire_prune` alone and first, then the unit tests of `pero` and the whole acceptance crate without a stop at the first failure. All 65 results are `ok`: 33 unit tests of `pero`, 10 unit tests of the harness, 62 targets and the documentation tests; among them `skeleton` 42, `api_server` 48, `cli` 54, `ops_wire_prune` 47 and `ops_system_space` 41. The designer may cite this for the entry “not run” of section 13.

### 2. The harness addition

**Allowed inside this task; no task of its own.** `tests/acceptance/src/lib.rs` says it itself: “A later task puts its helpers into a file of its own in this folder and touches this file only by the lines that declare and export that file.” The design does exactly that: one new file and the two lines. 120 (`wrapper.rs`), 150 (`served.rs`), 160 (`ui.rs`), 200 (`within.rs`) and 233 (`prune.rs`) did the same inside their own tasks, each through its design review, and this review is that specification review. 027 and 173 are tasks of their own for reasons that do not apply here: 027 had no product change and rewrote files that other tasks had frozen, and 173 serves a cut of another task. 233 had a read of its own between step 2a and development (`test-change-1.md`) because it changed `child.rs` and added the safety device of `pero prune`; 166 changes no existing line and starts nothing that deletes, so the read of the code reviewer is enough (P3-1). For the freeze record: `tests/acceptance/src/piped.rs`, `tests/acceptance/src/lib.rs` and everything below `tests/acceptance/tests/cli_wire/`, and `git diff main -- tests/acceptance/src/lib.rs` must show two added lines and nothing else.

**The closed-pipe test is safe, with one reservation on macOS.** No sleep but the poll of `wait_for`. The reading end is closed before the start, so nothing is raced: the first write of the child meets no reader. No signal is left to chance: `std::process::Command` resets SIGPIPE to its default in every child, whatever the test process does with it; `pero` is a Rust program and sets it to ignored at its start, so the write fails with an error, the line is written and the code is 1; `/bin/sh` keeps the default and is ended by the signal, which is what unit case 29 (b) expects. No process is left: the function waits for the end of the child, and the watchdog path ends and collects it (PH4). I ran the prototype of the harness file and of the pipe cases in my scratch copy: the code 1 with `pero: cannot write the output: Broken pipe (os error 32)` for a long and a short output, for `status` and for a rejected reload; the code 0 and no line for a command with nothing to write; no code for the shell. The reservation is P3-8. None of this ran on Linux; the reasoning for Linux is that of the standard library, which treats SIGPIPE the same there.

### 3. The closed pipe, frozen until 300 decides

**Right to freeze, and it agrees with case 33 of 233 and with “Commands”.** The code 1 with one line is a failure in the sense of the decision (0, 1, 2), and it is the form that case 33 of 233 holds for `pero prune`: the code 1 and one line that says that the output could not be written. The board line asks this task to show “a closed pipe”, and the case guards a real regression: a write that panics (the code 101) or a process that a signal ends. The difference to D9 is sound: the refusal of `--config` is certain to go with 300, while the quiet end is a question for the person that may never be decided; and 300 already has to take case 33 of 233 through a specification review if it decides, so case 26 is one more row of the same review. The design keeps what survives any decision apart, in case 27. See P3-6 for the one place where the binary ends quietly today.

### 4. `--config` with the four, held by unit cases only

**Agrees with 233 and does not contradict the concept; a unit case is enough.** The concept gives the path of the file to `--config` and `PERO_CONFIG` and puts the environment over the file. A client that took `--config` and ignored it would break that; a refusal does not, and it is the state that 020 left for `run` and that 233 wrote down as WC5, with the same reason for having no acceptance case. The refusal is an answer of `parse`, a function of the arguments alone, so unit case 33 holds its text, its code and its stream. The way from an answer of `parse` to the process is held at the process level by cases 3 and 5 of this task, and command case 49 shows the split. What stays open until 300, and is in its list: `PERO_CONFIG` in the environment of a client command is ignored without a word, for `run` since 020.

### 5. The one function `error_line`

**Each of the three raw texts has a case that fails without `safe_text`.** The version text: case 16, through `status` and through `run`. The member name: case 17. The message of an `ApiError`: case 18, through `vars` and through `run`. Each compares a line in which the unsafe characters stand as their escapes, and `ONE LINE` besides, so none can pass on a raw text. Case 19 adds a text that is not of the daemon, for `daemon`, `run` and `status`; unit case 36 holds the function itself, with an error of the cleanup; case 20 holds that a safe text is not touched; command case 47 seeds the fault.

**“Answers of `clap` and log records are not touched” is sound.** An answer of `clap` is made in `parse`, before a request is sent, and holds static texts and arguments of the caller; no text of the daemon can be in it. My run confirms the entry for the person: `pero secrets` with U+001B in the name writes that character raw inside `invalid value '…'`, and the message of the contracts behind it is escaped. Escaping the answers of `clap` is a decision of its own. The records of the log are the daemon's, and EL6 leaves them to 300; see the text for row 300.

**No way is left open for a text of the daemon to reach the terminal of a client command.** Standard output of the four and of `run` goes through `S` and `J` of 152, which escape every unsafe character, also in JSON. Standard error of a failed command is `error_line`, in one place of `main`. The client code writes no log record (`crates/pero-api/src/client.rs` and `cli/` hold no call of the log). The report of `pero prune` replaces control characters on its own (`crates/pero-ops/src/prune/report.rs`). A secret value has no way either: the API gives names of secrets and never a value. Inherited and not of this task: the unsafe set of 152 leaves some invisible format characters (its code review 1, P3-2).

### 6. Case 21

**It can fail for a wrong binary; it does not compare a thing with itself.** The two sides are made by different code: the harness sends the request with `http_request`, and `pero` sends it with its own client, decodes the answer and writes the line. The case fails when a command of the binary calls the wrong function (the message of the skeleton names the command, so `pero status` that asked for `secret_names` shows another text), when it writes anything to standard output, when the code is not 1, when the line is not the message, and when the command cannot reach the socket. My run of the prototype shows each of the four rows on the side of RD1 against the skeleton and both sides against the stub. What the case does not judge is the daemon, which is what D12 wants; case 11 holds the bodies of the requests, which the skeleton does not tell apart. After 300 the text of a row with `ghost` may no longer name the command, and the check of the right command then rests on case 11 and on the row of `status`; that is enough. P3-2 is the condition under which the form stays safe for 172.

### 7. Section 7

**Enough for 172 and for the wiring of `ui`, `mcp` and `install`, with three sentences missing** (P3-2, P3-3, P3-4). With them a wiring task decides nothing about the place of a variant, `reads_config`, the arm, the exit codes, the error line or the kinds of its cases. What it still takes from elsewhere is said in AD2: the help line and the usage come from the specification of the task that built the command.

**Compatible with the rows.** 167 to 171 are in `pero-api` and share no file with 166; they owe 172 the help line and the usage of each command. 172 depends on 166 already. 153 is in `pero-api`; the task that wires `pero mcp` has no row yet. 300 is not bound by anything but its own list. 303 and 304 build the daemon's side of commands that 166 does not wire, and no case of 166 holds a text or an answer of the skeleton for them: no change.

The sentences for the board are in “Board changes” below.

### 8. The second list of section 8

**Each of the eight entries is really not showable now.** The skeleton answers the four with `unavailable`, so entries 1 to 4 have no daemon to ask. No client reads a configuration, so entry 5 has nothing to read. The skeleton makes no access check and the sandbox has one user, so entry 6 has nothing to refuse. The level of the logger is fixed at `info` in `crates/pero/src/logger.rs`, so entry 7 cannot be set. Entry 8 is a decision and not a fact.

**The list misses two things.** The records of the daemon's log are written raw (EL6, A3), and nobody is told to decide whether they go through `safe_text`: a name that a request carries can reach the terminal of the person who reads the log. And the first half of entry 6, a caller that is not the user of the daemon, needs a second account of the system, which the loop cannot make; 300 cannot show it either, and it stays with the person. Both are in the text for row 300.

### 9. Size

**One pull request, readable in one session; no cut.** The product change is one file and about sixty lines. The unit cases are additions to one file. The acceptance target has 27 cases, most of them a server, one process and one comparison, on helpers that are copies of frozen ones; the harness file is about a hundred lines. That is smaller than the target of 231 (41 tests) or of 152 (54).

### 10. The twelve processes started by hand

**They touched nothing outside the scratch folder. It is a note on the process and not a finding on the design.** A help and a wrong usage end in `parse`, which is the first thing `main` does after it has taken the arguments: `error.exit()` writes the answer and ends the process before the clock is created, before a setting is read and before a socket is opened. `clap` is built without its features `wrap_help`, `color` and `env`, so it reads no variable and asks no terminal for its width; my run gives the same bytes for `pero --help` with `COLUMNS`, `NO_COLOR` and `CLICOLOR_FORCE` set. So each of the twelve read its arguments and wrote to its two streams, and nothing else. `~/.pero` does not exist. The rule that was slipped stands, and `notes.md` records the slip. It shows nothing against the design; it agrees with HP5 and WU2.

## Board changes

Each is one line for the cell of its row.

Row 172-cli-wire-rest, add:

> From 166 design review 1: section 7 of `tasks/166-cli-wire/spec.md` (AD1 to AD12) is its recipe, and it decides nothing of its own about the place of a variant, `reads_config`, the arm, the exit codes or the error line. Its design adds three things: every row of its case against a `pero daemon` process names a request that any daemon answers the same twice, a read or a change of something that is not there, because the case sends it twice and compares; its cases live in a target of its own with a copied `support.rs`; its names go into the list of unit case 37 of 166. It is developed while no other task that changes `crates/pero/src/main.rs` is in development (162, the wiring of `pero mcp`, 232 if it wires `install`), or it takes main in before its code review: they all edit `Commands`, `reads_config`, `command` and that list.

Rows 167-cli-run-changes, 168-cli-runs, 169-cli-logs, 170-cli-workflows and 171-cli-check-apply, add to each:

> From 166 design review 1: its specification names for each command the help line, one sentence, and the full usage, which 172 wires as they stand (166, AD2), as section 5.9 of the 152 specification did for the four.

Row 153-mcp, add:

> From 166 design review 1: the task that wires `pero mcp` into the binary depends on 166 and repeats section 7 of `tasks/166-cli-wire/spec.md`: the variant stands behind `prune` and in front of the hidden wrapper (AD3), its `Client` comes from the one private function of `main.rs` (CM7), `reads_config` answers what `run` answers, the binary writes nothing of its own to standard output, and a failure is the one line of `error_line` on standard error with the code 1. 153 itself needs nothing of 166.

Row 162-dashboard-wire-ui, add, and add 166 to its dependencies:

> From 166 design review 1: it depends on 166, because both change `Commands`, `reads_config` and `command` in `crates/pero/src/main.rs`. It repeats section 7 of `tasks/166-cli-wire/spec.md`: the place of `ui` (AD3), its `Client` from the one private function of `main.rs` (CM7), `reads_config` as `run` answers until 300, its exit codes as AD6 says, and its name in the list of unit case 37 of 166.

Row 232-ops-install, add:

> From 166 design review 1: whoever wires `install` into the binary repeats section 7 of `tasks/166-cli-wire/spec.md`: the place of the variant (AD3), an arm of `reads_config`, an arm of `command`, and its name in the list of unit case 37 of 166.

Row 300-assembly, add:

> From 166 design review 1: what only 300 can show of the client commands is the list of section 8 of `tasks/166-cli-wire/spec.md`: the daemon names `pero_api::cli::VERSION`; the real `status`, `reload`, `secrets` and `vars`, with an administrator's reload that changes nothing; `--config`, `PERO_CONFIG`, the socket from the file and the default socket for the client commands; access through the real check; standard error at the log levels `debug` and `trace`; and whether the binary ends quietly when the reader of its pipe has gone. 300 turns `reads_config` to true for the client commands, replaces `settings::client` at the one place that names it (CM7) and changes unit case 33 of 166. Two things beyond that list: the records of the daemon's log are written raw (166, EL6 and A3), and 300 decides whether they go through `safe_text`; and a caller that is not the user of the daemon needs a second account, which the loop cannot make, so that half of the access entry stays with the person. If 300 decides the quiet end, case 26 of 166 and case 33 of 233 change through its specification review, and a help into a closed pipe already ends with 0 and no line; cases 21 and 27 of 166 need no change.

Rows 303-daemon-run-queries, 304-daemon-run-changes and 173-harness-log-follow-process: no change.

The sentences hold whatever iteration 2 of the design changes; design review 2 confirms or replaces them.

## For the roles that follow

- **Designer, iteration 2.** P2-1 is one sentence in the start of case 14. The P3 findings may be taken along and are not asked for: P3-2, P3-3 and P3-4 are a sentence each in section 7, P3-1 and P3-5 a row each in `test-cases.md`, P3-6 and P3-7 a sentence each. Section 13 may drop its last entry (ruling 1).
- **Acceptance test author, after approval.** In case 14 the thread reads the whole request before it closes. `piped.rs` drops the command after the start, and its module comment says, as `prune.rs` does, how the rule of `lib.rs` (“Start `pero` only through `Sandbox`”) is kept: the command is one that `Sandbox::command` built.
- **Developer.** The list of case 37 one name to a line (P3-4).
- **Main session.** The board changes above. The freeze record of ruling 2. Nothing of the design and nothing of this review ran on Linux; the first run there is the check of the published task.

## What I ran

All of it on macOS 27.3 (arm64) with the pinned toolchain, in a scratch copy of main `d9a292e` under `target/dr1-166/copy/`, with a build folder of its own. `ls -d ~/.pero` at the start and at the end: it does not exist. The disk had 97 GB free.

1. The product change alone (the prototype `crates/pero/src/main.rs` of the designer over the tree of main): case 67 of `ops_wire_prune` alone and first, passed; then `cargo test -p pero-acceptance -p pero --locked --offline --no-fail-fast`: 65 results, all `ok` (ruling 1). Output in `target/dr1-166/out/case67.txt` and `target/dr1-166/out/frozen-with-change.txt`.
2. A probe target of my own, `tests/acceptance/tests/probe_dr1/` of the scratch copy, every process through `Sandbox`: case 14 as written, 300 and 6 000 rounds (0 and 3 without a request); with a blocking `accept`, 300 rounds (244 without a request); reading the request first, 300 rounds (0 without a request, one text of the cause); and `pero --help`, four helps of commands and seven wrong usages, with their bytes. Output in `target/dr1-166/out/probe-1.txt` and `target/dr1-166/out/probe-2.txt`.
3. The prototype of the designer, the harness file with the two lines of `lib.rs` and the prototype target, copied into the same scratch copy: 10 of 10 passed on main `d9a292e`. Output in `target/dr1-166/out/proto-cli-wire.txt`.

No `pero` process was started by hand, and none with `prune` outside case 67 and the frozen targets.

## What I did not verify

- Nothing on Linux. What a closed pipe answers there, and the rate of P2-1 on a runner of GitHub, are reasoned and not seen.
- The seeded faults of the command cases 47 to 50. That cases 16 to 19 fail without `safe_text` follows from their expected texts; I did not seed it.
- The unit cases 31 to 35, which are not written, and the 27 acceptance cases as the author will write them; I ran the prototype checks of the designer, which cover each kind.
- P3-8 is read from the source of the standard library and was not seen to happen.
- How many rounds case 14 needs to fail on another machine; 3 in 6 300 is this machine under the load of one other test run.

## Left under `target/`

Only `rm` removes these, so they stay; all are in the task worktree and ignored by git.

- `target/dr1-166/copy/`: the scratch copy of main `d9a292e`. Changed against main: `crates/pero/src/main.rs`, `tests/acceptance/src/lib.rs`; added: `tests/acceptance/src/piped.rs`, `tests/acceptance/tests/cli_wire/`, `tests/acceptance/tests/probe_dr1/`.
- `target/dr1-166/main-d9a292e.tar`: the archive the copy was made from.
- `target/dr1-166/out/`: the five output files named above.

My build folder, `target/dr1-166/build/`, is gone: `cargo clean` removed it whole.

`target/design1-166/` of the designer was read and not written.
