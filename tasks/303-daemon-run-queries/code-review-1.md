Verdict: changes requested

# 303-daemon-run-queries: code review 1

Reviewed: the local diff of the branch `task/303-daemon-run-queries` at 2d9dec5 against main at bffecbd. Nothing is pushed and no pull request exists.

No finding is on the product code: `crates/pero-api/src/queries.rs` is right in every point that was read and run. Two findings are open, both on the tests, and both are closed by unit tests in `crates/pero-api/src/tests/queries.rs`: one P1, an access rule that no test holds, and one P2, four places where a rule of the specification can be broken without a test failing. Four P3 findings are for the backlog. The frozen acceptance tests are not to be changed.

## 1. What was run and what was only read

macOS, in the worktree, on the unchanged source, each command alone and under a time limit:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, first and alone: 1 passed.
- `cargo test -p pero-api --lib --locked`: 152 passed, none failed.
- `cargo test -p pero-acceptance --test daemon_run_queries --locked`: 66 of 66, four times (0.81 to 0.86 s), one of the four with `-- --test-threads=1` (1.33 s). Nothing hung.
- The neighbours, each alone: `api_stub_runs` 40, `api_stub_log` 42, `state_history` 62, `state_logs` 67, `access` 56; all passed.
- `scripts/check.sh`, whole, once: exit 0, last line `==> all checks passed`.

Linux, one container (`ubuntu:26.04`, rustc 1.101.0, aarch64, user id 1001, the source mounted read-only, `--locked --offline`, a build folder of its own):

- The premise `ops_wire_prune case_67`: 1 passed.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: exit 0.
- `cargo test -p pero-api --lib`: 152 passed.
- `daemon_run_queries`: 66 of 66, three times (0.46, 0.46, 0.47 s).
- The build folder was cleared with `cargo clean` and is gone; the home of the user held no `.pero` folder before or after.

A scratch copy (an exported tree under `target/cr1-303/tree`, its own build folder, `--offline --locked`): the module replaced by a copy that holds the seeded faults behind one environment variable, so that one build serves every fault and the copy without the variable is the module under review; nine probe tests appended to the scratch copy of `twin.rs`. Without a fault: 22 + 75 + 152 passed (the 66 frozen tests and the nine probes in the middle number). Then 148 faults, one at a time (section 4). No tracked file of the worktree was changed, and the scratch build folder was cleared with `cargo clean`.

Read: the specification, the test cases, design review 1 with its ruling, the notes; the whole diff; `queries.rs` and its unit tests line by line; in the merged crates, `pero_access::admit`, `AccessError` with its conversion to `ApiError`, `AccessMap::check`, the requests and `LogBudget` of the contracts, the traits and the errors of `pero-state`, and `stub/runs.rs`, `stub/log.rs`, `stub/list.rs`; of the frozen target, `support.rs`, `caller.rs` and `twin.rs`. The frozen `list.rs`, `show.rs`, `log.rs`, `records.rs`, `general.rs` and `runtime.rs` were not read line by line: the faults exercised them. The fault matrix of the acceptance test author was opened only after my own list had been run.

`~/.pero` did not exist at the start and does not exist at the end. No process of this worktree is left.

## 2. Findings

### P1-1. No test holds that a caller is checked again at every call

Where: `crates/pero-api/src/tests/queries.rs`, the whole file: none of its nine tests asks twice, and its two doubles answer the same at every call (`Alice`, lines 152 to 158; `Team`, lines 161 to 172). The frozen tests cannot show it either: `tests/acceptance/tests/daemon_run_queries/caller.rs`, lines 343 to 392 (case 12), makes one call of each command, the list twice but once without a space and once with one; `general.rs`, line 116 (case 3), asks twice and changes only files.

Reference: specification C1 (“one command asks `authenticate` once and `check` once”), G2 (“the value keeps nothing between two calls”), C4; `CLAUDE.md`, design rules: “Identity and permission checks go through the authentication and authorization interfaces … The daemon acts only within the spaces the caller has access to”.

What is wrong: a value that remembers whom it admitted, and answers the next request of that caller without asking the two interfaces, passes all 66 frozen tests and all 152 unit tests. Three seeded faults survive:

- 174: `run_show` and `run_log` skip `admit` for a caller and a space that the same command admitted before.
- 175: the same for `run_list` with a named space.
- 177: `run_list` without a space takes the spaces that the value was given for that caller the first time, and does not ask again.

With fault 174 a caller whose level in the space was withdrawn between two calls still gets the whole view of the run: the probe `probe_cr1_a_caller_is_checked_at_every_call` (an authorizer that admits the first call and answers `NotVisible` for the second) fails with “the second view: a success, and not not_found”, and the same probe passes against the module under review. So the code is right, and nothing but a reading of the code stands between this rule and a later change. Test case 63 gives “nothing kept” to the code review, and the unit search of case 58 does not refuse `thread_local!`, `static` or `RefCell`: the scratch module holds all three and passes it.

The level is P1 by the scale the main session set for this review: a seeded fault on an access rule that survives both suites. The module under review does not have the fault.

What closes it: a unit test in `crates/pero-api/src/tests/queries.rs`, for each of the three commands, with an authorizer whose answer changes between two calls of the same caller for the same space (admitted, then `NotVisible`): the second answer is `not_found` with `no space team is visible to the caller`, the store is not called for it, and the authenticator was asked once for each call. For `run_list` without a space: two scopes in turn, and the second query has the spaces of the second. Each of the three seeds above must fail it.

### P2-1. “Unchanged” and the scope of a named space are held only for answers that keep the contract of the part that gave them

Where: `crates/pero-api/src/tests/queries.rs`, lines 470 to 535 (the tests of L1 and of R5.6 that are there), and no test for the four cases below. In the code the rules hold by reading: `queries.rs` line 116 (`Ok(page.answer)`), line 398 (`Ok(answer)`), line 103 (the scope of the one space).

Reference: specification L3 (“the answer is `page.answer`, unchanged”), R5.6 (“the answer is `answer`, unchanged: the entries with their positions …”), L1 (“`Spaces` of the one space when it has `space` alone”), section 9 (“the value does not decode, mask, cut or escape”), assumption A8; design review 1, P3-9 and the ruling (P3-16 to P3-19).

What is wrong: four seeded faults survive the frozen tests and the unit tests.

- 119: `run_log` cuts the entries of the answer to the limit of the request. No staged answer has more entries than its limit on a clean read.
- 172: `run_log` drops an entry that has the position of the entry before it.
- 170: `run_list` cuts the runs of the page to the limit of the query.
- 183: `run_list` with a named space asks the store for every space that the authorizer answered and not for the one that the request names. Every authorizer of the tests answers exactly that space for such a request.

None changes an answer over the file store or the local map, which keep their contracts; they are of the same kind as the four rules of the ruling, which the developer now holds with unit tests. A cut of the entries would lose lines for a caller that follows a log, because `next` stays. Three probes (`probe_cr1_an_answer_above_its_limit_is_sent_as_it_is`, `probe_cr1_two_entries_at_one_position_are_sent_as_they_are`, `probe_cr1_a_page_above_its_limit_is_sent_as_it_is`) pass against the module under review and each fails with its fault; 183 was shown by reading of the seed and has no probe.

The level is P2 by the same scale: a surviving fault on a rule of the specification that is not an access or a secret rule.

What closes it: unit tests beside the four of the ruling. A clean read whose answer has three entries for the limit 2, and one with two entries at one position, are sent as they are; a page with three runs for the limit 2 is sent as it is; with an authorizer that answers two spaces for a request that names one, the query has the scope of the one that was named. Each of the four seeds must fail one of them.

### P3-1. The search of unit case 58 reads the file or the folder, never both

`crates/pero-api/src/tests/queries.rs`, lines 348 to 357. Test cases, case 58; specification G4. The test follows the words of the case (“`src/queries.rs`, or every `.rs` file below `src/queries/`”). A module that is split into `src/queries.rs` with files below `src/queries/` would leave those files unsearched. 304 adds code beside this module: search both.

### P3-2. “Nothing kept” is held by a reading alone

`crates/pero-api/src/tests/queries.rs`, lines 358 to 384. Test cases, cases 58 and 63; specification G2, section 8, D11. The list of case 58 has no `static`, `thread_local!`, `Cell`, `RefCell`, `Mutex`, `OnceLock` or `Atomic`. Adding them to the search would hold case 63 mechanically, beside the test that closes P1-1. A change of the case text is the designer's.

### P3-3. Four case texts cannot show the rule they name

Test cases, cases 12, 13, 15 and 34; specification C1, L1, L3, R5.6. For the backlog of the design, in the manner of P3-16 to P3-19 of the ruling: case 12 repeats no command for the same space; no row of case 13 has an authorizer that answers more than the named space; no page of case 15 has more runs than its limit; no answer of case 34 has more entries than its limit or two entries at one position.

### P3-4. Four helpers are `pub(crate)` for the tests alone

`crates/pero-api/src/queries.rs`, lines 311, 319, 419 and 427 (`cut_page`, `damaged_lines`, `at`, `chain`). Specification G1, D14; test cases, cases 60 and 62. The public surface is still the one type, and nothing else in the crate names the four (searched). It is acceptable for case 60. If another module comes to need `chain` or `at`, they belong in a private module of their own and not in a second copy.

## 3. The points the main session asked about

**1. Access.** Right, by reading and by 28 seeded faults that are caught (10 to 35, 176, and 141 for a kept answer). Each of the three `handle` functions is `request.validate()?`, then `self.admit(caller, &request).await?`, then the store: lines 96 to 97, 140 to 141, 181 to 182. Nothing is before `validate`, `validate` reads only the request, and between the two lines and the first store call there is no record and no other exit. `admit` (lines 72 to 82) calls `pero_access::admit` once with the request itself, returns `ApiError::from(error)` and writes W1 only when the code is `internal`. A caller without a level, a caller of another space and a space that does not exist get the same words, because all three are `NotVisible` of `AccessMap::check` and the value adds nothing: `no space <space> is visible to the caller`, never M1 (case 8; faults 16, 17, 18 and 33 are caught). A list without a space takes exactly the keys of `admitted.scope.levels()` (line 104; faults 30, 31 and 35 are caught) and sends an empty set to the store. `run_show` and `run_log` read only the address of the request. I found no way to read a run or a log of another space. What is open is P1-1: the tests do not hold that the check is made again at the next call.

**2. Secrets and paths.** Right. Every message of an answer is built from members of the request and from two numbers of the store (`after` of `NotAPosition`, `attempt` of the answer), to the letter of section 6; no message takes a path or the text of an error (faults 71 and 94, a chain in M2 and in M9, are caught, and so is every reworded message). A log read does nothing to the entries: `checked_read` takes the answer apart, reads `next`, `more`, `attempt`, the positions and the count, and returns the same value (line 398). The search text is in no record and no message (fault 95 is caught). The records are the nine of section 7, with their texts, levels and order; a path of the data root reaches only the daemon's log, at `warn` (W3, W4) and `error` (W2, W6, W7), through `chain` or `foreign.first`, which is what W12 and section 7 say. Design review P3-6 stands as it was: the chain of a state file that does not read can end with a piece of that document, in the daemon's own log; the value builds no record from such a value itself.

**3. The four rules of the ruling.** Each is right by reading, and for each the 66 frozen tests pass with the fault and exactly one unit test of the developer fails:

| Rule | Code | Fault | The unit test that fails |
| --- | --- | --- | --- |
| L1, a limit above 500 | line 100, `request.effective_limit()` | 40 | `a_limit_above_the_largest_asks_the_store_for_the_largest` (`[501, 4294967295, 500, 499]` beside `[500, 500, 500, 499]`) |
| R5.6, never sorted | line 398 | 118 | `the_entries_of_a_log_answer_are_never_sorted` |
| R5.3 before R5.4 | lines 359 to 379 | 105 | `the_largest_number_is_checked_before_progress` |
| S4, the first run state | lines 148 to 163 | 66 | `the_view_of_a_run_has_the_run_state_of_the_first_read` |

**4. The same answers as the stub.** Alike, beyond the grids. By reading `stub/runs.rs`, `stub/log.rs` and `stub/list.rs` beside the module I found one difference: the stub does not call `validate` itself, because the server does (D3), which shows only for a typed request that `validate` would have refused. By five probes over the scene of case 49, in the scratch copy, about 235 000 further requests: a log read from every byte position of three logs with limits, searches and byte bounds; the ends of the logs; lists from 22 addresses, runs or not, with limits up to 4294967295, by four callers; walks of the list with the limits 1 to 16 by three callers, each of which ends and counts every run of its caller; the views of the fifteen runs by five callers. Every pair was alike. Where they differ is what 11.4 and design review P3-2 name: the stub has no `internal` answer and writes no record, and M10 has no counterpart.

**5. The budget and the runtime.** The type has three `Rc` and nothing else; the module has no `static`, no `thread_local!`, no cell, no lock, no timer and starts nothing (searched and read). It starts no blocking work of its own: `list_runs` and `read_log` send theirs to a blocking thread inside the store, and a task that panicked or was cancelled comes back as `ListRunsError::Worker` or `ReadLogError::Worker`, is logged (W2, W7) and answered `internal`; there is no `unwrap` on a join (cases 23 and 39 on a runtime). `run_show` reads small files in place and parses the copy once (K2; the time is 301's to measure). A list is one call with `effective_limit()`, at most 500, and `next` is the store's, unchanged (faults 45 and 46 are caught; the walks above cross every page boundary).

**6. The three points of the developer.** The helpers: P3-4. The size: 480 lines where section 12 expected about 350; much of the difference is the match over the errors of a log read with its messages written out in place (lines 189 to 243) and the documentation comments. Nothing is in the module that the specification puts elsewhere, and it reads in one sitting. “No record” without a unit test: held by the frozen tests, whose listener hears `trace`. Fault 34, a `trace` record for every admitted call, fails 38 frozen tests and no unit test; faults 25 and 126 (`debug`) and 146 and 147 (`error` on a `not_found`) are caught as well.

**7. The new edge.** `pero-state = { workspace = true }`, no feature; `Cargo.lock` differs by the one line. `pero-state` depends on the contracts, the platform crate, `thiserror` and Tokio, so there is no cycle. No file of `cli`, `client`, `mcp` or `stub` names the store or the module in code. The one place outside the module is a documentation comment in `stub/change.rs`, line 6, which is on main already; unit case 59 leaves comment lines out, as its case text says, so it stands to that line by not reading it.

**8. The tests as a product.** Section 4.

**9. The code rules.** Hold, by reading and by a search: no `unwrap`, `expect`, panic or `unsafe`, no `allow`, no print, no clock and no timer; the errors of the store are matched by name with no arm for the rest (case 61); the bounds of the three `impl` blocks are those of section 4 and carry no `Send`; the messages start in lower case, or with the number of the request in M8, and end without a full stop; the set of spaces is a `BTreeSet`; comments are in English. The diff touches only the files of 4.1.

**10. Linux.** Section 1.

## 4. The seeded faults

148 faults, each run alone against the frozen target and the unit tests of `pero-api` (the probes left out). 141 are caught, 7 survive.

| Group | Seeded | Caught | Survive |
| --- | --- | --- | --- |
| Gross: every command answers `internal` | 1 | 1 (65 frozen tests and 5 unit tests fail) | |
| Access: the check skipped, ignored, made after a store call, made for another request or twice; another code or other words for a space that is not seen; a level compared wrongly; the records of a refusal | 26 | 26 | |
| Access: something remembered between two calls | 4 | 1 (176, the scope kept for the whole thread) | 174, 175, 177 |
| `run_list`: the query, the calls, the page, the records, the message | 28 | 26 | 170, 183 |
| `run_show`: the reads and their order, the two reads of the run state, the records, the messages | 20 | 20 | |
| `run_log`: the request, the errors of the store one by one, the five checks of R5 and their neighbours, the records, the messages | 64 | 62 | 119, 172 |
| General: `Debug`, the chain, the address, W1 | 5 | 5 | |

The messages of section 6 and the records of section 7 were each reworded by one word, and each record was moved to another level: all caught. The neighbours of the limits (`>=`, `<=`, 200 in the place of the limit, the largest number less one, `next <= after`) are caught. The survivors are P1-1 and P2-1.

The acceptance test author's matrix has 101 faults with three survivors, the rules of the ruling; it has a kept answer of a list, which is caught here too (141), and no kept access decision.

## 5. Notes for other tasks

For 304:

- The run commands inherit the pattern of this module: `validate`, then one call of the private `admit`, then the store, with W1 written by the value. Carry a unit test in which the answer of the authorizer changes between two calls of the same caller; this task shipped without one (P1-1).
- The unit listener of `pero-api` hears `debug` and above. A rule that says no record at any level needs the acceptance target, whose listener hears `trace`.
- `chain` and `at` are `pub(crate)` in `queries`. If the commands need them, move them to a private module; do not copy them. The search of case 58 reads `src/queries.rs` alone, so a new module needs a search of its own (P3-1, P3-2).
- A part that breaks its contract is passed through and never repaired: say in the test cases which staged answers show that (P3-3).

For 300:

- `RunQueries` calls `validate` and `admit` itself. The guard of the assembly must not call `admit` a second time for these three commands (C1, case 12), and the walk of `COMMANDS` stays.
- The value holds three `Rc` and remembers nothing. How a changed access map reaches it, a new value or an authorizer that changes inside, is for the assembly to decide; either works with this code.
- The stub and the value answered alike on about 235 000 requests beyond the grids of cases 49 to 52. They differ only where 11.4 and design review P3-2 say.
- On a runtime `run_list` and `run_log` wait for the blocking task of the store. Case 57 has no watchdog: run the target under a time limit.

For 301:

- The times of K2 are not measured here: `parse_bytes` of a large copy and a view of a run with many steps run on the thread of the daemon.

## 6. Leftovers

In the worktree, ignored by git, and removable only with `rm`:

- `target/cr1-303/tree/`: the exported tree with the scratch module and the probe tests.
- `target/cr1-303/`: the logs of the runs (`*.log`) and `linux.sh`.

The scratch build folder `target/cr1-303/build` was cleared with `cargo clean` and is gone. In the Docker volume `pero-linux-target-137` the folder `u303c` was cleared with `cargo clean` and is gone. No container of this session is left.

## 7. Refused commands and departures

No command was refused. One departure from the rules of the session: I searched one log of my own (`target/cr1-303/f-176.log`) with `grep` where the rule asks for the Read tool; every other log was read with the Read tool.
