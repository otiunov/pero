Verdict: approved

# 166-cli-wire: design review 2

Reviewed: design 2 at `b0b6cb0`, the one commit on design review 1 (`24adcc4`). It changes `spec.md`, `test-cases.md`, `notes.md` (the section “Design 2”) and the section `## 166-cli-wire` of `docs/open-questions.md`. The decisions, the interface, the numbers of the statements and the numbers of the cases are those of design 1; one reading case was added, 51. No text of the product and no text of the harness changed.

No P0, P1 or P2 finding is open. P2-1 of review 1 is closed. Four P3 findings are new (P3-9 to P3-12, numbered on from review 1); they go to the backlog and block nothing.

## 1. The findings of review 1

### P2-1, case 14: closed

What changed. The thread of case 14 now reads one whole request, the head up to the empty line and then the body of the length that the head names, and only then closes, without having written a byte. The expected column is unchanged. A rule under “Rules for every acceptance case” says it for every case, and AD10 carries it to the later wiring tasks.

Why that closes it. In design 1 the thread closed as soon as it had the connection, and the client of `hyper` looks for the end of a connection before it writes its request. Which of the two came first decided whether the thread was given a request: 3 of 6 300 rounds without one with a polled `accept`, 244 of 300 with a blocking one (review 1). In design 2 the close follows the read of the last byte of the request, and the client wrote that byte before. So the write comes before the close by cause and not by a pause. The client then meets the end where it waits for its answer, which is the failure that CM4 and EL2 name. Nothing in the expected column rests on an order that only a pause gives.

The questions of the main session, each with a plain answer:

- **Can it still race?** No. The only two events whose order mattered are now ordered by cause. The last assertion, that no second connection waits, is made after the process has ended, and a connection to a Unix socket is in the queue of the listener when `connect` returns.
- **A request without `content-length`.** The client of `pero-api` always names it (`crates/pero-api/src/client.rs` sets the header from the length of the body; every request read in the runs below has `content-length: 2`). So a right binary never meets the question. For a wrong binary that named none, the thread returns at the empty line and closes: it cannot block. The words of the case leave that reading to the author, which is P3-9.
- **A client that never writes, or writes a part and keeps its connection.** The thread waits in its read, and the read has no limit of its own. The limit is the one of `Sandbox::run`: its watchdog ends and collects the child before the panic goes on (`tests/acceptance/src/sandbox.rs`), the connection ends with the child, and the thread returns what it read, as the case says. So the wait is bounded by the watchdog and is met by a failing binary only, which is what “Tests and time” of `CLAUDE.md` allows. A client that ends without a byte, or in the middle of the head, gives the thread the end at once.
- **A process that never connects.** The `wait_for` of the thread ends by its own watchdog, the join gives the panic, and the case fails. Bounded, and a failing binary only.
- **A second connection.** The product makes one: 0 of 12 000 rounds, 6 000 of the designer and 6 000 of mine. A wrong binary that tried again would wait at its second connection for an answer that nobody gives and be ended by the watchdog of `Sandbox::run`. The case then fails, on the watchdog and not on its own assertion, and slowly. That is acceptable for a path that only a wrong binary reaches.
- **A thread written less exactly than the case says**, for example one that finds no length and closes behind the head: the head was read, so the client had written. The text of the cause could differ, and the case compares only the start of the line. Still no pause decides.
- **Linux.** Not run. The argument does not rest on the system: on both the close follows the read of the whole request, and after a whole read nothing unread is left in the socket, so the client meets a plain end. Should the text of the cause differ there, `STARTS` does not compare it.

The rule in general is accurate. `Served` is the server of `pero-api`, which hands a `Dispatch` the body as a whole (`Shared::start_command` of `crates/pero-api/src/server/serving.rs` takes the bytes of the body), and a `pero daemon` process is that server too. The designer's walk through the other cases (`notes.md`, “The other cases, checked for the pattern of P2-1”) agrees with what I read in review 1: case 14 is the only case with a thread that stands in for the daemon.

What I ran for it, in a scratch copy and with a probe of my own written from the words of the case: four copies side by side, two with a polled `accept` and two with a blocking one, 1 500 rounds each. In all 6 000 rounds the thread read `POST /v1/daemon_status HTTP/1.1` with its three header lines and the body `{}`, the code was 1, the standard output was empty, the line was `pero: the daemon on the socket <socket> did not answer the request /v1/daemon_status: connection closed before message completed`, and no second connection waited. The same thread against four stand-in clients of the test: a head without a length whose client waits for an answer (the thread returned at the empty line and wrote nothing), a client that ends without a byte, one that ends in the middle of the head, and one whose body is shorter than the length it names. Each returned what had been read, and none blocked.

### The eight P3 findings

| Finding of review 1 | Design 2 | My check |
| --- | --- | --- |
| P3-1: PH4 and half of PH5 have no case | Reading case 51; PH1 says that the function drops the command; section 5.4 says what the module comment holds | Agrees with the prototype that ran in review 1. Two things stay held by a reading only, which the design says itself |
| P3-2: a row of the daemon case must be answered the same twice | AD10 and `SHOWS` say it; `SHOWS` has a guard for a reload with a rejected entry | Section 2 below |
| P3-3: `ui` and `mcp` are clients outside the table of 152 | AD4, AD5, CM7 and A8 speak of every command that builds a `Client` | Section 2 below, and P3-10 |
| P3-4: the order of `install`, `ui`, `mcp`; the list of case 37 | AD3 names the order; AD9 and case 37 put the list one name to a line | Section 2 below, and P3-12 |
| P3-5: the first line of `pero run --help` | Three rows more in case 2 | Ran as case 2 starts them; P3-11 |
| P3-6: a help into a closed pipe | EL5 and SO3 name it; the entry for the person has it | Agrees with what the prototype showed in review 1 |
| P3-7: two conventions | Rewritten | Each name checked against `tests/acceptance/tests/cli/support.rs` and `secrets_vars.rs`: `ONE`, `NONE`, `OTHER` and `E1` are constants, `same()`, `tail()`, `me_seed()` and `team_seed()` functions, `unread` returns two texts, `UNSAFE_VARS` is private to `secrets_vars.rs` |
| P3-8: the window of the closed pipe on macOS | No change was asked; section 13 records the window and its cure | Stays a known window in the backlog: a harness task only if it ever shows as a flaky test |

Rulings 1 and 8 of review 1 are taken as well: section 3 cites the run on main `d9a292e`, case 44 names the 41 tests of `ops_system_space`, and section 8 has the two things beyond its list.

## 2. The changes, reviewed

**AD3, a fixed order for `install`, `ui` and `mcp`.** Nothing new is wrong with it.

- No merged design names a place for one of the three. 233 names `daemon`, `run` and `prune` in the help and no order for a later command, and section 5.7 of the 160 specification names the variant of `ui` and not its place.
- This task does not freeze the order of the three. Frozen case 1 holds the order of the seven names of today, and HP1 lets a later task put names between them. The whole list is unit case 37, a test of the developer that every wiring task extends.
- The order does not depend on which task merges first: a command that is not there leaves no gap.
- It is recorded as A1 in `docs/open-questions.md`, and the concept names no order.
- The sentences on two wiring tasks at a time agree with the row of 172 on the board. The three other rows do not have the rule: P3-12.

**The wider CM7, with AD4 and AD5.** True of the binary as this task leaves it: on the branch only `crates/pero/src/main.rs` builds a `Client`, in the arm of `Run`, and the prototype has the one function. Reading case 39 holds it for the five commands. It stays inside WK1. For the later tasks it is a rule of section 7, and the rows of 162 and 153 on the board read it so already. Two merged texts differ from it in their letter and not in their intent: P3-10.

**The guard of `SHOWS` for a reload.** It agrees with RD2, which excepts an answer with a rejected entry, and with CM5, by which such a reload ends with 1. The guard adds a way to fail and no way to pass: the case says that it cannot judge. No row of the cases 21 and 22 meets it today: the one row of a reload names a space that is not there, which has no file to reject. If a daemon of 300 ever answered so, the frozen case would fail with that sentence and the row would change through the specification review of 300, which is the right way. The sentence on rows (“answers the same twice”) holds for the four rows of this task: three reads and a reload of a space that is not there.

**The rest.** The three rows of `run` in case 2 pass as the case starts them, with a clock file that is not there and no request sent. EL5 and SO3 say what review 1 saw. Case 51 reads `piped.rs` against PH1 to PH6 and names the check of the two lines of `lib.rs`. The text literal of AD9 is the right cure for a list that the formatter would pack. Section 13 is accurate. I found no statement that contradicts the concept or a rule of `CLAUDE.md`, nothing of a later wave, no new dependency and no change outside the crate and the harness files that review 1 allowed.

## 3. Findings

### P3-9. Case 14 does not say what a head without a length means

`test-cases.md`, case 14 and the rule under “Rules for every acceptance case”; `CLAUDE.md`, “Tests” (the acceptance tests are written from the approved specification). The case says “as many bytes of body as the `content-length` of the head names”. It does not say what is read when the head names none, nor that the name of the header is compared without regard to case. The binary as designed always names it, in lower case, so no right binary meets the gap, and no reading of it can block the thread for ever. To resolve: the acceptance test author reads no body when no length is named and compares the name in lower case; one sentence in the case would make that exact when the file is next touched.

### P3-10. AD4 and AD5 read differently from two merged texts

`spec.md`, AD4, AD5 and CM7; `tasks/160-dashboard-ui-command/spec.md`, section 5.7; `tasks/233-ops-wire-prune/spec.md`, its note for the task that wires `pero ui`; `CLAUDE.md`, “Commands”. Section 5.7 of 160 shows the call that 162 writes as `let client = Client::new(socket);`, with the socket of the client settings “as for `run`”, and 233 leaves the answer of `reads_config` for `ui` to the design of `ui`. AD5 says that the client comes from the one function of CM7 and from nowhere else, and AD4 gives the answer of `reads_config`. The client that is built is the same and the intent is the same; only the letter differs. To resolve: the design of 162 says in one sentence that AD4 and AD5 of 166 stand in the place of those two texts. Nothing changes in 166, and the row of 162 on the board carries both already.

### P3-11. HP3 is narrower than case 2

`spec.md`, HP3; `test-cases.md`, case 2. HP3 names the first line of `pero run --help`. Case 2 holds that line for `pero run -h` and `pero help run` as well and cites HP3 for it. The three give the same text (the designer's probe, and mine with a clock file that is not there). To resolve: HP3 says “the three helps of `run`”, as HP2 does for the four. The case is right as it stands.

### P3-12. The rule on two wiring tasks at a time is on the board for 172 only

`spec.md`, the last sentences of AD3 and section 11, “Every wiring task”; `CLAUDE.md`, “Main session and the board” and “Push once per task” (a conflict at the publish sends a task back to development). AD3 now says that `install`, `ui` and `mcp` are added behind the same line, so two of those three developed side by side are sure to meet in `Commands`, in both `match`es and in the list of unit case 37. The row of 172 has the rule; the rows of 162, 153 and 232 do not, and the main session plans by the board. To resolve: the sentences of section 4 below. Nothing changes in the design.

### Backlog carried over

P3-8 of review 1, the window of the closed pipe on macOS: known, unchanged, recorded in section 13 of the specification with its cure. PH4 and the half of PH5 that no test can reach are held by reading case 51 alone.

## 4. The board

**The six texts of review 1 stand**, word for word, for the rows 172, 167 to 171, 153, 162, 232 and 300. I read them on the board beside design 2:

- Row 172: stands. AD9 and AD10 now say themselves what the row asks of its design, and the row stays true.
- Rows 167 to 171: stand. AD2 is unchanged.
- Row 153: stands. “Behind `prune` and in front of the hidden wrapper” is true of the new AD3, in which `mcp` is the last before the wrapper, and the row names AD3 for the exact place.
- Row 162: stands. “The place of `ui` (AD3)” now has a fixed answer.
- Row 232: stands.
- Row 300: stands. Section 8 has the same eight entries, and its new paragraph holds the two things that the row calls “beyond that list”.
- Rows 303, 304 and 173: no change, as in review 1.

**One sentence more for three rows** (P3-12). It is recommended and is no condition of the approval. Each is one line and is put behind what the row has:

- Row 162: From 166 design review 2: it is not in development at the same time as another task that adds a command to `crates/pero/src/main.rs` (172, the wiring of `pero mcp`, the wiring of `install`), or it takes main in before its code review: `install`, `ui` and `mcp` are added behind the same line (166, AD3).
- Row 153: From 166 design review 2: the task that wires `pero mcp` is not in development at the same time as another task that adds a command to `crates/pero/src/main.rs` (172, 162, the wiring of `install`), or it takes main in before its code review: `install`, `ui` and `mcp` are added behind the same line (166, AD3).
- Row 232: From 166 design review 2: the task that wires `install` is not in development at the same time as another task that adds a command to `crates/pero/src/main.rs` (172, 162, the wiring of `pero mcp`), or it takes main in before its code review: `install`, `ui` and `mcp` are added behind the same line (166, AD3).

## 5. The freeze record

Ruling 2 of review 1 stands, and section 9 of the specification now repeats it. The files that the main session records after step 2a:

- `tests/acceptance/src/piped.rs`, new;
- `tests/acceptance/src/lib.rs`, with exactly two added lines, `mod piped;` and `pub use piped::{run_closed_stdout, run_piped};`: `git diff main -- tests/acceptance/src/lib.rs` shows two added lines and nothing else, on a branch that holds the main it is compared with;
- everything below `tests/acceptance/tests/cli_wire/`, new.

Nothing else below `tests/acceptance/` changes, `tests/acceptance/Cargo.toml` included.

## 6. For the roles that follow

- **Acceptance test author.** Case 14: the listener stays non-blocking for `wait_for`, the connection is set to blocking; the thread reads to the empty line, takes the length from the header whose name is `content-length` in any case of letters, reads no body when none is named, returns what it read when the connection ends early, writes nothing and closes by dropping the connection; the case joins the thread and only then looks for a second connection with an `accept` that does not block. Case 67 of `ops_wire_prune` runs alone and first, as case 44 says.
- **The designers of 162, of the task that wires `pero mcp`, of 232 and of 172.** Section 7 is the recipe. For 162, P3-10: AD4 and AD5 stand in the place of the letter of section 5.7 of the 160 specification and of the note of 233.
- **Main session.** The freeze record of section 5; the three sentences of section 4 if it takes them; P3-9 to P3-12 and P3-8 for the backlog.

## 7. What was run, what was not verified, what is left

Run, on macOS 27.3 (arm64) with the pinned toolchain, in a scratch copy below `target/dr2-166/`: the designer's scratch copy of the tree of the branch (main `d19ed58` and the files of the design) with the prototype `crates/pero/src/main.rs`, copied, with a probe target of my own added and a build folder of my own. Nothing ran in the tracked tree, every `pero` process was started through `Sandbox`, none by hand and none with `prune`. The disk had 95 GiB free.

| What | Result |
| --- | --- |
| The default folder of Pero in the home directory, looked for at the start and at the end | Not there, both times |
| `cargo test -p pero-acceptance --locked --offline --test ops_wire_prune case_67`, alone and first, before each of the two builds | Passed |
| Case 14 in the form of design 2: four copies side by side, two with a polled `accept` and two with a blocking one, 1 500 rounds each | 6 000 of 6 000: the whole request, the code 1, an empty standard output, one text of the line, no second connection |
| The thread of case 14 against four stand-in clients of the test | Each returned what had been read; none blocked; nothing was written |
| `pero run --help`, `pero run -h`, `pero help run` with `PERO_TEST_CLOCK` naming a path at which nothing is, and a listener at the socket | Code 0, an empty standard error, the first line is the help line of `run` of section 5.3, no `wrapper`, no line ends with `and prints its run id`, no connection |

Read and not run: the diff `24adcc4..b0b6cb0`; the designer's probe and its two logs; `Sandbox::run` and the child of the harness, for the path of the watchdog; the server of `pero-api`, for “reads a request whole”; the crate `pero`, for every place that builds a `Client`; section 5.7 of the 160 specification and the notes of 233 for the later wiring; the rows of the board, which I did not change.

Not verified:

- Nothing ran on Linux, and no container was started. No ruling above rests on a fact of Linux that I could not argue from the text of the case.
- The whole acceptance crate was not run again. Design 2 changes no text of the product and none of the harness, and the run of review 1 on main `d9a292e` with the product change stands: 65 results, all `ok`.
- A client that holds its connection without writing was read in the harness and not run: it ends by a watchdog of 60 seconds of real time.
- The seeded faults of the cases 47 to 50 and the unit cases 31 to 35 are not written, as the design says. The prototype `main.rs` is the designer's and not the code of the developer.

Left under `target/`, because nothing of it can be removed without `rm`:

- `target/dr2-166/copy/`: the scratch copy with my probe target `tests/acceptance/tests/probe_dr2/`.
- `target/dr2-166/out/`: `case67.txt`, `case67-2.txt`, `probe-edge.txt`, `probe-load.txt` and `probe-help.txt`. They hold paths of the machine and are not for a commit.
- `target/dr1-166/` of review 1, as it was.

The build folder `target/dr2-166/build/` is gone: `cargo clean` removed it, 1.8 GiB each of the two times. `target/design1-166/` and `target/design2-166/` were read and not written. No process of the scratch copy is left.
