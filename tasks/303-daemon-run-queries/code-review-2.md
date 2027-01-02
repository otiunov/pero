Verdict: changes requested

# 303-daemon-run-queries: code review 2

Reviewed: the local diff of the branch `task/303-daemon-run-queries` at e84cf50 against main at e30dee5, and first what changed since review 1 (3e6471c): the merge of main (be85ac2), the tests of development 2 (3eec13a) and its notes (e84cf50). Nothing is pushed and no pull request exists. This is iteration 2 of at most 5.

The product code is unchanged, and no finding is on it. The findings of review 1 are closed as they were written: each of my seven seeds now fails a unit test of development 2. The main session asked for the neighbours of those seeds as well: 46 were seeded, 24 are caught and 22 survive. Two findings are open, both on the tests and both closed by a few rows in the tests that development 2 added: one P1, the check of the caller is held in one direction only, and one P2, five plain one-line changes of an answer of the store that no test catches. The other survivors are P3.

The conditions of review 1 were mine, and development 2 met them to the letter. What follows is a wider net, not a fault of that work. Each finding says where it ends, so that the next round can close it. The product code and the frozen acceptance tests are not to be changed.

## 1. The findings of review 1

| Finding | State | By what |
| --- | --- | --- |
| P1-1 | closed | the four tests `p1_1_…` (`crates/pero-api/src/tests/queries.rs`, lines 767 to 878); my seeds 174, 175 and 177 each fail |
| P2-1 | closed | the four tests `p2_1_…` (lines 887 to 1014); my seeds 119, 172, 170 and 183 each fail |
| P3-1 | closed | `module_source` (lines 345 to 363) reads `src/queries.rs` and every `.rs` file below `src/queries/`, and the test of case 58 uses it |
| P3-2 | closed | `p3_2_the_module_names_nothing_that_keeps_a_value_between_two_calls` (lines 365 to 382) |
| P3-3 | open, for the designer | four case texts; nothing for development. To add to it: case 12 asks no command again after a refusal or after a new admission, and has no caller above `reader`; cases 15 and 34 have none of the rows of P2-2 |
| P3-4 | stands as it was accepted | the four helpers are `pub(crate)`, and no other module names them |

My own seeds, taken from the scratch of review 1 and not from the developer's reading of them, each alone: the frozen target passes 66 of 66, and exactly these unit tests fail.

| Seed | What it does | The unit tests that fail |
| --- | --- | --- |
| 174 | `run_show` and `run_log` skip the check for a caller and a space admitted before | `p1_1_run_show_checks_the_caller_again_at_every_call`, `p1_1_run_log_checks_the_caller_again_at_every_call` |
| 175 | the same for `run_list` with a named space | `p1_1_run_list_of_a_space_checks_the_caller_again_at_every_call` |
| 177 | `run_list` without a space keeps the spaces of the first call | `p1_1_run_list_without_a_space_takes_the_spaces_of_each_call` |
| 119 | `run_log` cuts the entries to the limit of the request | `p2_1_a_log_answer_above_its_limit_is_sent_as_it_is` |
| 172 | `run_log` drops an entry at the position of the entry before | `p2_1_two_entries_at_one_position_are_sent_as_they_are` |
| 170 | `run_list` cuts the runs to the limit of the query | `p2_1_a_page_above_its_limit_is_sent_as_it_is` |
| 183 | `run_list` with a named space asks for every space the authorizer answered | `p2_1_a_named_space_is_the_scope_whatever_the_authorizer_answers` |

## 2. Findings

### P1-2. The check of the caller is held in one direction only

Where: `crates/pero-api/src/tests/queries.rs`: `admitted_then_refused` (lines 734 to 740) and `assert_refused_at_the_second_call` (lines 744 to 754), which the three tests of a named space use (lines 767 to 839); the scopes of the list without a space (lines 847 to 851); `readers` (lines 718 to 725), which builds every staged admission.

Reference: specification C1 (“one command asks `authenticate` once and `check` once”), G2 (“the value keeps nothing between two calls”), C4 (“the value has no other source of spaces”); `CLAUDE.md`, design rules: “Identity and permission checks go through the authentication and authorization interfaces”.

What is wrong: each of the four tests goes from more access to less: admitted and then refused; the scopes `team` and `ops`, then `ops`, then none. And every staged admission has the level `reader`. So a value that remembers less access, or that remembers only a caller above `reader`, passes all 66 frozen tests and all 161 unit tests. Six seeds survive:

- 200: the value remembers a refusal. A command, a caller and a space that were refused once are refused again, and neither interface is asked.
- 204: the same, remembered for the whole thread and not by the value.
- 260: the same, with the memory in a channel that the module itself holds. It passes both searches of the source too.
- 211: `run_list` without a space leaves out, from then on, every space that an earlier answer of the authorizer did not hold.
- 215: from the third call of a command by a caller for a named space on, the value takes the outcome of the call before and asks nobody.
- 216: a caller that was admitted with a level above `reader` is not checked again for that command and space.

With 200, 204, 260 or 211 a caller that is given a level while the daemon runs stays shut out for as long as the memory lives: the value for 200, 260 and 211, the daemon for 204. With 216 a member or an administrator whose level is withdrawn keeps reading runs and logs, and with 215 so does every caller whose first two calls were admitted.

The module under review has none of the six: `admit` (`crates/pero-api/src/queries.rs`, lines 72 to 82) is one call of `pero_access::admit`, and the type holds three `Rc` and nothing else. The usual way to write the first one is refused as well: seed 200 with its memory written in the module, in a field of the type `Rc<RefCell<…>>`, fails `p3_2_…` alone. What no test holds is the behaviour: no test asks for a caller again after it was refused, and no test admits a caller above `reader` first.

The level is P1 by the scale the main session set for this review: a seeded fault on an access rule that survives both suites. By the words of `CLAUDE.md` alone it is a flaw of the tests, a P2. Both block.

What closes it: three changes in the four tests that are there. No new double is needed.

1. In the three tests of a named space (`run_show`, `run_log`, `run_list` of `team`): a third staged answer that admits the caller again, and a third call that is answered from the store, with its reads staged. Both interfaces were asked three times. Seeds 200, 204, 260 and 215 must fail.
2. In the test of the list without a space: a fourth scope that holds a space that the third did not hold, `team` after none, and the fourth query has exactly that scope. Seed 211 must fail.
3. In at least one of the three tests of a named space the first staged admission has a level above `reader`. Seed 216 must fail.

Where it ends: these three changes are the whole of P1-2. A memory that starts at a later call than the third, or under a condition that no test happens to stage, can always be written. It is no finding, now or in a later review.

### P2-2. Five plain changes of an answer of the store that no test catches

Where: `crates/pero-api/src/tests/queries.rs`, lines 887 to 921 (a log answer above its limit), 925 to 954 (two entries at one position) and 959 to 989 (a page above its limit).

Reference: specification A8 (“it does not count the entries against the budget again and does not compare the runs of a page with the scope”), L3 (“the answer is `page.answer`, unchanged”), R5.6 (“the answer is `answer`, unchanged: the entries with their positions …”), R7 (“because it is the store's”), section 9.

What is wrong: the tests of development 2 hold “unchanged” for an answer above a limit that the request names, 3 for 2, and for two entries at one position. Five seeds survive. Each is one line that a careful hand could add to be safe, and each is what A8 and R5.6 say the value does not do:

- 221: `run_log` cuts the entries of the answer to 1000, the largest limit of the contract.
- 225: `run_log` counts the bytes of the entries against `max_bytes` of the request again and cuts the answer there.
- 232: `run_log` with `after` drops the entries whose position is below `after`.
- 240: `run_list` cuts the runs of the page to 500, the largest limit of the contract.
- 244: `run_list` drops a run that is equal to the run before it.

As with P2-1, none changes an answer over the file store, which keeps its contract. Over a store that does not, each loses lines or runs without a word, because `next` stays as it was. The standard is that of review 1: a plain change of an answer that a rule of the specification names and that no test catches.

What closes it: five rows in those tests. In each the answer of the value is equal to the staged one.

1. A clean read of 1001 entries for a request that names no limit. Seed 221 must fail. (Seed 220 of P3-5 fails with it.)
2. A clean read of three entries for a request with `max_bytes` 1. Seed 225 must fail.
3. A read with `after` 45, and with the `attempt` that `after` needs, whose answer holds an entry at the position 0 and one at 45, with `next` 90 and `more` false. Seed 232 must fail.
4. A page of 501 runs for a request that names no limit. Seed 240 must fail. (Seed 241 of P3-5 fails with it.)
5. A page that holds the same run twice, one after the other. Seed 244 must fail.

All five pass on the module under review by reading: `checked_read` (lines 337 to 399) makes the checks of R5.3 to R5.5 and no other, and the list returns `page.answer` (line 116).

Where it ends: these five rows are the whole of P2-2. The other survivors are P3-5 and P3-6 and stay P3.

### P3-5. The same cuts under a condition

`crates/pero-api/src/tests/queries.rs`, the same three tests. Specification A8, L3, R5.6. Seven seeds survive that cut an answer only when something else is true. No plain implementation has such a condition, so they are for the backlog. Each needs one more row of the same kind:

| Seed | The cut is made | The row that shows it |
| --- | --- | --- |
| 220 | when the request of a log names no limit (to 200) | row 1 of P2-2 |
| 241 | when the request of a list names no limit (to 50) | row 4 of P2-2 |
| 226 | when the answer of the store has `more` true | an answer above its limit with `more` true |
| 227 | when the read of the store was cut | a cut read with `after` and three entries for the limit 2 (R5.6, last sentence) |
| 233 | when the request has a search text | an answer above its limit for a request with `search` |
| 243 | when the list names no space | a page above its limit for a request without `space` |
| 249 | when the list names a workflow | a page above its limit for a request with `space` and `workflow` |

### P3-6. The scope of a named space, where only an authorizer that breaks its promise shows a difference

`crates/pero-api/src/tests/queries.rs`, lines 993 to 1014. Specification L1. The interface promises exactly the named space for a request that names one (`crates/pero-access/src/authorization.rs`, lines 64 to 71), so none of these four changes an answer with an authorizer that keeps its word, and the specification says nothing of one that does not. The test of development 2 holds the plain form, the whole answer taken as the scope (seeds 183, 250 and 251 fail it). Four forms survive:

- 254: the scope is the last space that the authorizer answered. The names of the test, `team`, `ops` and `alpha`, put the named space last in the order of the set.
- 255: the scope is the named space only when the answer of the authorizer holds it, and is empty otherwise.
- 252 and 256: with a workflow, the space of the scope is the first or the last space that the authorizer answered. The test has no request with a workflow.

One row would show all four: an authorizer that answers `alpha`, `team` and `zeta`, and one that answers `ops` alone, each for a request that names `team`, once without a workflow and once with one.

### P3-7. What the search for kept values cannot see

`crates/pero-api/src/tests/queries.rs`, lines 365 to 382. Specification G2, D11; test cases, case 63. The search is sound for what it names, and the module passes it. Two things are outside it:

- A channel: the pair of `std::sync::mpsc` in a field keeps a value between two calls and holds none of the eight words (seeds 260 and 261 pass the search; 261, an admission kept so, is caught by the four `p1_1` tests).
- Another module: a memory in a helper outside `src/queries.rs` and `src/queries/` is not read at all. This is how the surviving seeds 200, 204, 211, 215 and 216 keep theirs, and how 304 could come to keep one.

So the search is a second line. The tests that change the answer of the authorizer between two calls are the first, which is why P1-2 asks for the other direction there and not for more words here.

### P3-8. The head of the test file and a count in the notes

- `crates/pero-api/src/tests/queries.rs`, lines 1 to 10: the head comment names the tests of development 1 alone. The notes of development 2 say so themselves.
- `tasks/303-daemon-run-queries/notes.md`, line 270, says that the file changed “by eleven tests”; line 321 and the run say nine new tests, 152 and 9 being 161.

## 3. The points the main session asked about

**1. The seeds and their neighbours.** Section 1 for the seven seeds and section 4 for all 54 faults. The four neighbours that the main session named:

- A value that remembers a refusal: survives in three forms (200, 204, 260). P1-2.
- One that remembers per space or per level: a space admitted once and open to every caller (201) and a caller admitted once for every space (202) are caught, by frozen case 12 among others. A memory for callers above `reader` alone (216) survives. P1-2.
- One that checks again only every second call: caught (203), by the four `p1_1` tests and by no frozen test. From the third call on: caught for every command (205) by the list without a space alone, which is the one test with three calls, and not caught for the commands that name a space (215). P1-2.
- One that checks the caller of the first call: caught (206), by six frozen tests and by no unit test, because every unit test calls with one and the same caller; the identity kept per value (208) or per caller (209) is caught by both suites.

The same cuts at other boundaries: section 4, P2-2 and P3-5.

**2. The new tests as code.**

- `Counting` (lines 671 to 682) answers `alice` for every caller and records the callers. It makes no test pass for a wrong reason: the tests compare the whole list of its calls. Every unit test calls with one and the same caller, so the unit tests cannot tell the caller of this call from the caller of the first (fault 206); six frozen tests can.
- `Turns` (lines 684 to 711) gives its staged answers in turn and records the space of each call. It ignores the identity and the level it is asked for, so the unit tests do not hold that `check` gets the identity of `authenticate` and the level `reader`; frozen case 12 does (`tests/acceptance/tests/daemon_run_queries/caller.rs`, lines 343 to 392). A call that nothing is staged for fails the test, and the tests assert that nothing staged is left, so “asked once for each call” is held from both sides. In the test of the named space it answers three spaces for a request that names one, which its interface forbids; that is the point of that test.
- The scripted store fails the test on a call that nothing is staged for (lines 59 to 65), so “the store is not called” for the refused call is really held.
- `p3_2_…`: not wrong now. Notes for a later change: the word `static` also refuses the lifetime of that name, as in `&'static str` or a `'static` bound, in any line of the module that is not a comment; `Cell` also refuses `RefCell`, `OnceCell` and every name that holds those four letters; `Atomic` refuses every atomic type. The module needs none of them today. What the list does not see is P3-7. `holds_none` (lines 326 to 343) leaves out only the lines that start with `//`; a word in a string or at the end of a code line counts, which errs on the strict side. A grouped import such as `use std::{fs, path}` holds neither `std::fs` nor `std::path` and so passes the search of case 58; that search has the words it had at review 1 and is no change of development 2.
- `module_source` (lines 345 to 363) takes the folder of the crate from `CARGO_MANIFEST_DIR` at compile time, an absolute path. It finds the file whatever the working directory is and however the test is started: from the root, from the crate, with `-p`, or as the test program itself. In the container, where the source is mounted at another path and built there, the three source tests passed. A test program that is run without the source tree it was built from fails them loudly, on the read. When neither the file nor the folder is there the test fails, and it fails too for a folder `src/queries/` without a `.rs` file.

**3. The product code, and the rulings of review 1.** `git diff --exit-code 2d9dec5 HEAD` over `crates/pero-api/src/queries.rs`, `src/lib.rs`, `src/tests.rs`, `Cargo.toml`, `spec.md`, `test-cases.md` and `design-review-1.md` is empty. In `crates/pero-api` the one file that differs is `src/tests/queries.rs`, by 389 lines added and 10 removed. Nothing differs in `pero-access`, `pero-state`, `pero-contracts`, `pero-workflow`, the Cargo files or `scripts/`. The merge brought `crates/pero-scheduler`, `tasks/211-scheduler-limits`, `tests/acceptance/tests/scheduler_limits` and 20 lines of `docs/open-questions.md`, and nothing else. The freeze holds: `git diff --exit-code c5c72f1 HEAD -- tests/acceptance/tests/daemon_run_queries` is empty, and against main the branch changes under `tests/acceptance/` only the 10 files of that folder.

I read lines 24 to 245 of the module again. The ruling on access of review 1 (section 3, point 1) stands as written: `request.validate()?`, then `self.admit(caller, &request).await?`, then the store, at lines 96 to 97, 140 to 141 and 181 to 182; the list without a space takes the keys of `admitted.scope.levels()` at line 104; I know no way to read a run or a log of another space. The ruling on secrets and paths (point 2) stands as written: the messages are built from members of the request and two numbers of the store, a log read returns the answer of the store untouched, and design review P3-6 is as it was.

**4. The runs.** Section 5. Everything is green on both systems.

## 4. The seeded faults of this review

54 faults, each alone, in a scratch copy (an exported tree under `target/cr2-303/tree`, its own build folder, `--offline --locked`), against the library tests of `pero-api` and of the acceptance crate and the frozen target. The faults sit behind one environment variable; their switch and their memories are in a scratch file outside the module, so that the copy without the variable passes the two searches of the source. Without a fault: 22 + 66 + 161 passed, twice. The gross fault first: every command answers `internal`; 65 of the 66 frozen tests and 13 unit tests fail.

| Group | Seeded | Caught | Survive |
| --- | --- | --- | --- |
| Gross | 1 | 1 | |
| The seven seeds of review 1 | 7 | 7 | |
| Access: something remembered between two calls | 17 | 11 | 200, 204, 260, 211, 215, 216 |
| `run_log`: the entries of the answer cut or dropped | 13 | 6 | 220, 221, 225, 226, 227, 232, 233 |
| `run_list`: the runs of the page cut, dropped, sorted, or `next` changed | 10 | 5 | 240, 241, 243, 244, 249 |
| `run_list`: the scope of a named space | 6 | 2 | 252, 254, 255, 256 |

The neighbours that are caught, and by what:

| Fault | What it does | Caught by |
| --- | --- | --- |
| 201 | a space admitted once is open to every caller and command | frozen cases 12, 49, 50, 51 and 54; the three `p1_1` tests of a named space |
| 202 | a caller admitted once is admitted for every space | frozen cases 12, 49, 50, 54 and 57; the three `p1_1` tests of a named space |
| 203 | every second call takes the outcome of the call before | the four `p1_1` tests alone |
| 205 | every call from the third on takes the outcome of the call before | `p1_1_run_list_without_a_space_…` alone |
| 206 | the caller of the first call is the caller of every call | six frozen tests (cases 16, 24, 49, 50, 51, 54); no unit test |
| 208 | the identity of the first call is that of every call | seven frozen tests; the four `p1_1` tests |
| 209 | the identity is remembered for each caller | frozen case 12; the four `p1_1` tests |
| 210 | a refusal of a caller that was admitted before is not believed | the three `p1_1` tests of a named space |
| 212 | a space that a caller once saw stays in its lists | `p1_1_run_list_without_a_space_…` |
| 214 | the scope of a list without a space admits a later command that names one of its spaces | frozen case 12 |
| 261 | an admission is remembered in a channel that the module holds | the four `p1_1` tests |
| 222, 223 | the cut of 119 only on a read from the end, only with `after` | `p2_1_a_log_answer_above_its_limit_…` |
| 224 | the last entries are kept, not the first | the same |
| 228 | an entry equal to the entry before is dropped | `p2_1_two_entries_at_one_position_…` |
| 230 | an entry below the position of the entry before is dropped | `the_entries_of_a_log_answer_are_never_sorted` |
| 231 | an entry at `after` is dropped | frozen cases 5, 36, 40, 43, 46, 47 and others |
| 242 | the last runs of a page are kept, not the first | `p2_1_a_page_above_its_limit_…` |
| 245 | the runs outside the scope are dropped | frozen case 15 (d) |
| 246 | the runs are sorted | `p2_1_a_page_above_its_limit_…` alone |
| 247 | `next` is taken away when the page is not full | frozen cases 15 and 22 |
| 248 | `next` is made the last run of the page | frozen case 15 (c) |
| 250, 251 | the scope is the named space and every answered one; the first answered one | `p2_1_a_named_space_is_the_scope_…` |

One run beside the 54: seed 200 with its memory named in the module itself fails `p3_2_…` and nothing else.

## 5. What was run

macOS, in the worktree, on the merged tree and the unchanged source, each command alone and under a time limit:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, first and alone: 1 passed.
- `cargo test -p pero-api --lib --locked`: 161 passed, none failed.
- `cargo test -p pero-acceptance --test daemon_run_queries --locked`: 66 of 66, twice, the second time with `-- --test-threads=1` (1.22 s). Nothing hung.
- `scripts/check.sh`, whole, once: exit 0, last line `==> all checks passed`.

Linux, one container (`ubuntu:26.04`, rustc 1.101.0, aarch64, the user id 1001, the source mounted read-only, `--locked --offline`, a build folder of its own):

- The premise `ops_wire_prune case_67`: 1 passed.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: exit 0.
- `cargo test -p pero-api --lib`: 161 passed.
- `daemon_run_queries`: 66 of 66, once.
- The build folder was cleared with `cargo clean` and is gone; the home of the user held no `.pero` folder.

The scratch copy: the premise, 1 passed; then the runs of section 4, on macOS.

`~/.pero` did not exist at the start and does not exist at the end. No process of this worktree and no container of this session is left. No tracked file of the worktree was changed apart from this review.

## 6. What nobody has verified

For the integration tester and the main session:

- No command of this task has run through the socket of a daemon. The value is not wired into the binary; that is 300. It was exercised in the process of the tests alone: over the file store and the local access map in the frozen target, over scripted doubles in the unit tests.
- `scripts/check.sh` as a whole has not run on Linux for this head. On Linux this review ran the lint, the unit tests of `pero-api` and the new target, once each.
- The neighbour targets (`api_stub_runs`, `api_stub_log`, `state_history`, `state_logs`, `access`, `cli`, `cli_run_changes`) were not run alone in this iteration, by the developer or by me. They ran inside `scripts/check.sh` on macOS. The tests of that log were not counted: its exit code and its last line were read.
- The new target ran twice on macOS and once on Linux on the unchanged source in this review, and once by the developer. In the scratch copy it passed 66 of 66 in each of the 46 runs without a fault or with a fault that the frozen tests do not see. No run was flaky.
- The rows that close P1-2 and P2-2 are reasoned from the seeds and the module; I wrote and ran none of them.
- What the 22 surviving seeds would break is held by a reading of the module alone until tests hold it.
- A memory kept in another module of the crate, or started later than the third call, is held by nothing (P3-7, and the end of P1-2).
- The times of K2 are not measured here (301).
- The developer's seeds of development 2 were not read; mine were run in their place.

## 7. Notes for other tasks

For 304:

- Take the access tests of this module as the pattern: an authorizer that gives staged answers in turn and an authenticator that records its calls (`Turns` and `Counting` in `crates/pero-api/src/tests/queries.rs`). Stage three calls from the start, admitted, refused and admitted again, and let one first admission have a level above reader (P1-2).
- The two searches of the source read `src/queries.rs` and `src/queries/` and nothing else. A module of the run commands, or a helper shared with this module, is outside both. Give it searches of its own. A memory in a shared helper passes the searches of 303 and is caught only by tests that change the answer of the authorizer between two calls (P3-7).
- The search for kept values refuses the word static, and with it the lifetime of that name. Code below `src/queries/` that needs such a lifetime needs a narrower word in that test, which is a change of a test of 303.
- A part that breaks its contract is passed through and never repaired. Say in the test cases which staged answers show that, with the rows of P2-2 and P3-5 as the list to start from.

For 300:

- Nothing of the product changed since review 1, and its notes for 300 stand.
- The value asks both interfaces at every call and remembers neither an admission nor a refusal. A caller that is given a level while the daemon runs is admitted at its next call, and one that loses it is refused at its next call, whichever way the assembly brings a changed access map to the value.
- Three unit tests of `pero-api` read the source of the crate at the path it was built from. They fail when the test program runs without that tree.

## 8. Leftovers

In the worktree, ignored by git, and removable only with `rm`:

- `target/cr2-303/tree/`: the exported tree with the scratch module and `crates/pero-api/src/cr_fault.rs`.
- `target/cr2-303/`: the logs of the runs (`*.log`) and `linux.sh`.
- `target/cr1-303/`: the scratch of review 1, as its review lists it.

The scratch build folder `target/cr2-303/build` was cleared with `cargo clean` and is gone. In the Docker volume `pero-linux-target-137` the folder `u303c` was cleared with `cargo clean` and is gone.

## 9. Refused commands and departures

No command was refused. I know of no departure from the rules of the session in this review: every log was read with the Read tool, and `grep` was used on source files and documents alone.
