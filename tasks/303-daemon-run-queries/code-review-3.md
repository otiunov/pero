Verdict: approved

# 303-daemon-run-queries: code review 3

Reviewed: the local diff of the branch `task/303-daemon-run-queries` at 051c394 against main at e30dee5, and first what changed since review 2 (7aa5d1e): the tests of development 3 (a580b01) and its notes (051c394). Nothing is pushed and no pull request exists. This is iteration 3 of at most 5.

No P0, P1 or P2 finding is open. The product code is unchanged since review 1 and no finding is on it. Both blocking findings of review 2 are closed as they were written: each of my 22 surviving seeds of review 2 now fails a unit test, and each fails at the call or the row that was meant for it. Nothing that reviews 1 and 2 saw held is unheld: the gross fault, the seven seeds of review 1 and the 24 neighbours that review 2 saw caught are caught again. Two new neighbours were seeded: one is caught, one survives and is P3 by the end of P1-2 as review 2 wrote it. Three P3 findings stay for the backlog.

## 1. The findings of review 2

| Finding | State | By what |
| --- | --- | --- |
| P1-2 | closed | the three changes it asked for are in the four `p1_1_…` tests (`crates/pero-api/src/tests/queries.rs`, lines 745 to 946); seeds 200, 204, 260, 215, 216 and 211 each fail |
| P2-2 | closed | the five rows it asked for are in the three tests of lines 1013 to 1205; seeds 221, 225, 232, 240 and 244 each fail, each at its row |
| P3-5 | closed | five more rows in the same tests; seeds 220, 226, 227, 233, 241, 243 and 249 each fail, each at its row |
| P3-6 | closed | `p2_1_a_named_space_is_the_scope_whatever_the_authorizer_answers` (lines 1213 to 1247) now has three answers of the authorizer, each without and with a workflow; seeds 252, 254, 255 and 256 each fail |
| P3-7 | left, for the backlog | the developer left it and says why in the notes; see section 2 |
| P3-8 | closed | the head comment of the test file (lines 1 to 20) names the tests of all iterations; the notes say nine tests where they said eleven |
| P3-3 (review 1) | open, for the designer | case texts; nothing for development. One more line for it is in P3-9 |
| P3-4 (review 1) | stands as it was accepted | |

### The three changes of P1-2, as they were asked

1. The three tests of a named space go admitted, refused, admitted again (`admitted_refused_admitted`, lines 745 to 755). The third call is answered from the store with its reads staged: a run with the status `failed` after one with `success` in `run_show`, a second line in `run_log`, a page of three runs after an empty one in the list. `assert_asked_at_each_of_three_calls` (lines 773 to 780) holds that both interfaces were asked three times and that nothing staged is left.
2. The list without a space has a fourth scope, `team` after none, and the fourth query has exactly that scope (line 931).
3. The first admission is that of an administrator in `run_show` and of a member in `run_log`. The list keeps `reader`. The finding asked for at least one.

### The 22 seeds, each alone

The seeds are mine, from the scratch of review 2, not the developer's reading of them. With each, the frozen target passes 66 of 66 and the unit tests named here fail. A test stops at its first failing row, so the row named is the first that fails; in every case it is the row written for that seed, and the rows before it pass.

| Seed | Finding | The unit tests that fail | Where |
| --- | --- | --- | --- |
| 200 | P1-2 | the three `p1_1` tests of a named space | the third call is refused as not found where the staged answer admits (the `unwrap` of lines 827, 864 and 896) |
| 204 | P1-2 | the same three | the same |
| 260 | P1-2 | the same three | the same |
| 215 | P1-2 | the same three | the same: the third call takes the refusal of the second |
| 216 | P1-2 | `p1_1_run_show_…` and `p1_1_run_log_…` | the second call goes on to the store, for which nothing is staged (line 73). The list test does not fail, as meant: its first admission is `reader` |
| 211 | P1-2 | `p1_1_run_list_without_a_space_takes_the_spaces_of_each_call` | line 931: the fourth query has an empty scope where `team` is staged |
| 221 | P2-2 | `p2_1_a_log_answer_above_its_limit_is_sent_as_it_is` | row “1001 entries without a limit, from the end”: 1000 for 1001 |
| 225 | P2-2 | the same | row “three entries for max_bytes 1”: 1 for 3 |
| 232 | P2-2 | `p2_1_two_entries_at_one_position_are_sent_as_they_are` | row “an entry below after”: 1 for 2 |
| 240 | P2-2 | `p2_1_a_page_above_its_limit_is_sent_as_it_is` | row “501 runs without a limit”: 500 for 501 |
| 244 | P2-2 | the same | row “one run twice”: 2 for 3 |
| 220 | P3-5 | the log test | row “1001 entries without a limit, from the end”: 200 for 1001 |
| 226 | P3-5 | the log test | row “three entries for the limit 2 with more true” |
| 227 | P3-5 | the log test | row “a cut read of three entries for the limit 2, from a position” |
| 233 | P3-5 | the log test | row “three entries for the limit 2 with a search text” |
| 241 | P3-5 | the page test | row “501 runs without a limit”: 50 for 501 |
| 243 | P3-5 | the page test | row “three runs for the limit 2, without a space” |
| 249 | P3-5 | the page test | row “three runs for the limit 2, of a workflow” |
| 252 | P3-6 | `p2_1_a_named_space_is_the_scope_…` | the answer `team`, `ops`, `alpha`, with a workflow: the space of the scope is `alpha` |
| 254 | P3-6 | the same | the answer `alpha`, `team`, `zeta`, without a workflow: the scope is `zeta` |
| 255 | P3-6 | the same | the answer `ops`, without a workflow: the scope is empty |
| 256 | P3-6 | the same | the answer `alpha`, `team`, `zeta`, with a workflow: the space of the scope is `zeta` |

## 2. Findings

No P0, no P1, no P2. Three P3 findings stay for the backlog. None holds the task.

### P3-9. A refused authentication that is remembered (new)

Where: `crates/pero-api/src/tests/queries.rs`, `Counting` (lines 683 to 692), the one authenticator of the `p1_1` tests: it answers `alice` to every call. The frozen target has one caller that cannot be authenticated, in case 7 (`tests/acceptance/tests/daemon_run_queries/caller.rs`, lines 134 to 147): each of the three commands is refused for it, and it is never admitted later.

Reference: specification C1 (“one command asks `authenticate` once and `check` once”), G2 (“the value keeps nothing between two calls”); `CLAUDE.md`, design rules: “Identity and permission checks go through the authentication and authorization interfaces”.

What is wrong: seed 300, new in this review. A caller that `authenticate` refused once is refused again by the value, and neither interface is asked. All three suites pass: 22, 66 and 161. No test has an authenticator whose answer changes between two calls, so the tests hold “asked at every call” for a caller that is authenticated and not for one that was refused.

Could a plain implementation have it. In kind it is the sibling of seed 200 for the other interface, so it is as plain as 200 was. It is P3 and does not hold the task, for three reasons:

- It is what the end of P1-2 names: a memory under a condition that no test stages. Review 2 wrote that such a memory is no finding in a later review, and the developer closed P1-2 against that sentence. I hold to it. It is recorded because the main session asked for every new survivor.
- Written in the module it fails `p3_2_…` whatever it remembers, because a field or a static that keeps a value holds one of the eight words. The seed survives only with its memory in a scratch file outside the module, which is the gap of P3-7.
- It fails closed. With it nobody reads a run or a log they may not read. The local authenticator refuses a user id that has no account (`crates/pero-access/src/local.rs`, line 154); with the fault a user whose account is created after its first call stays shut out until the daemon restarts.

The module under review has none of it: `admit` (`crates/pero-api/src/queries.rs`, lines 72 to 82) is one call of `pero_access::admit`, and the type holds three `Rc` and nothing else.

What would show it: an authenticator that gives staged answers in turn, as `Turns` does for the authorizer: refused first, `alice` second. The second call is answered from the store, and the authenticator was asked twice. One row, in any of the three tests of a named space. For the designer (P3-3): no case text has a caller that is refused by authentication and admitted later.

### P3-7. What the search for kept values cannot see (left from review 2)

`crates/pero-api/src/tests/queries.rs`, lines 375 to 392. Specification G2, D11; test cases, case 63. As review 2 wrote it: a channel held by the module, and a memory in another module of the crate, are outside the search. The developer left it, with the reason in the notes: a search of the source cannot name them, and the tests of behaviour are what holds the rule. I agree, and after development 3 those tests hold it in both directions. It stays a note for the task that adds a second module beside this one, which is 304 (review 2, notes for 304).

### P3-3. The case texts (left from review 1, for the designer)

As reviews 1 and 2 wrote it, with the line of P3-9 added. Nothing for development.

## 3. The points the main session asked about

**1. The 22 seeds.** Section 1. All 22 fail, each at the call or the row meant for it.

**2. Against the end of each finding, and the new neighbours.** P1-2 ended with its three changes and P2-2 with its five rows; all eight are there as they were asked, and the seeds named for each fail. Nothing more is asked of either. Two new neighbours:

- 300, a refused authentication remembered by the value: survives. P3-9 above says whether a plain implementation could have it.
- 320, the store is asked for 50 runs at least, whatever limit the request names: caught, by eight frozen tests (cases 13, 14, 17, 22 over files, 24, 49 and both tests of 57) and by no unit test. It was seeded to test the one assertion that development 3 took away; see the next point.

**3. The edited tests as code.** I read the whole diff of the test file (431 lines added, 133 removed, no test added: 18 in the module, 161 in the crate). Each assertion that was removed has a successor that is as strong or stronger, with one exception:

- `admitted_then_refused` became `admitted_refused_admitted(first)`. `assert_refused_at_the_second_call` now expects one staged answer left where it expected none, which is the same statement for three staged answers.
- The loops of the log tests and the single page of the page test became rows of two helpers, `assert_read_is_sent_as_it_is` (lines 986 to 994) and `assert_page_is_sent_as_it_is` (lines 997 to 1007). Each row compares the count and then the whole answer with the staged one, as before, and now also holds that the staged read was taken. Each assertion carries the name of its row, which is what made the readings of section 1 possible. The comparison of the whole answer is `assert!(answer == staged)`, so a failure that keeps the count prints no difference; the row name and the seed are enough to find it.
- The exception: `assert_eq!(store.queries.borrow()[0].limit, 2)` of the page test is gone. The unit tests alone no longer hold the limit of the query for a small limit that the request names; `a_limit_above_the_largest_asks_the_store_for_the_largest` holds the two large ones. The frozen tests hold the rule (seed 320, eight of them fail), so nothing is unheld. No finding.
- The test of the named space makes six calls, each with a value of its own, and asserts after each that the authorizer was asked once for `team`.

What reviews 1 and 2 saw held, run again on the new tests:

| Fault | Fails, as before | What is different now |
| --- | --- | --- |
| Gross (every command answers `internal`) | 65 of the 66 frozen tests and 13 unit tests | nothing |
| 174 | `p1_1_run_show_…`, `p1_1_run_log_…`, at the second call | nothing |
| 175 | `p1_1_run_list_of_a_space_…`, at the second call | also `p2_1_a_named_space_is_the_scope_…` (line 1236), which now calls six times on one thread |
| 177 | `p1_1_run_list_without_a_space_…` | nothing |
| 119 | the log test, row “three entries for the limit 2, from the end” | nothing |
| 172 | the position test, row “three entries at one position, from the end” | nothing |
| 170 | the page test, row “three runs for the limit 2, of a space” | nothing |
| 183 | `p2_1_a_named_space_is_the_scope_…`, at the answer `team`, `ops`, `alpha` | nothing |
| 201, 202 | frozen tests (cases 12, 49, 50, 51 and 54 for 201; cases 12, 49, 50, 54 and 57 for 202) and the three `p1_1` tests of a named space | nothing |
| 203, 261 | the four `p1_1` tests | nothing |
| 205 | `p1_1_run_list_without_a_space_…` | now all four `p1_1` tests, each of which has a third call |
| 206 | six frozen tests (cases 16, 24, 49, 50, 51, 54); no unit test | nothing |
| 208 | seven frozen tests; the four `p1_1` tests | nothing |
| 209 | frozen case 12; the four `p1_1` tests | nothing |
| 210 | the three `p1_1` tests of a named space | nothing |
| 212 | `p1_1_run_list_without_a_space_…` | nothing |
| 214 | frozen case 12 | nothing |
| 222, 223, 224 | the log test, at its first or second row | nothing |
| 228 | the position test, at its first row | nothing |
| 230 | `the_entries_of_a_log_answer_are_never_sorted` | nothing |
| 231 | eleven frozen tests (cases 5, 36, 40, 43, 46, 47, 48, 51, 52 and both of 57) | nothing |
| 242 | the page test, at its first row | nothing |
| 245, 248 | frozen case 15 | nothing |
| 246 | the page test | also `p1_1_run_list_of_a_space_…`, whose third call is answered with a page of three runs |
| 247 | frozen cases 15 and 22 | nothing |
| 250, 251 | `p2_1_a_named_space_is_the_scope_…` | nothing |

**4. The product code, and the rulings of review 1.** `git diff --exit-code 2d9dec5 HEAD` over `crates/pero-api/src/queries.rs`, `src/lib.rs`, `src/tests.rs`, `Cargo.toml`, the root `Cargo.toml`, `Cargo.lock`, `spec.md`, `test-cases.md` and `design-review-1.md` is empty. Since review 2 two files changed: `crates/pero-api/src/tests/queries.rs` and `notes.md`. The freeze holds: `git diff --exit-code c5c72f1 HEAD -- tests/acceptance/tests/daemon_run_queries` is empty, and against main the branch changes under `tests/acceptance/` only the 10 files of that folder.

I read lines 40 to 200 of the module again. The ruling on access stands as written: `request.validate()?`, then `self.admit(caller, &request).await?`, then the store, at lines 96 to 97, 140 to 141 and 181 to 182; the list without a space takes the keys of `admitted.scope.levels()` at line 104; I know no way to read a run or a log of another space. The ruling on secrets and paths stands as written: the messages are built from members of the request and two numbers of the store, a log read returns the answer of the store untouched, and design review P3-6 is as it was.

**5. The runs.** Section 5. Everything is green on both systems.

## 4. The seeded faults of this review

56 faults, each alone, in a scratch copy (an exported tree under `target/cr3-303/tree`, its own build folder, `--offline --locked`), against the library tests of `pero-api` and of the acceptance crate and the frozen target: the 54 of review 2 and two new ones. The faults sit behind one environment variable; their switch and their memories are in a scratch file outside the module. Without a fault: 22 + 66 + 161 passed. The gross fault first: 65 of the 66 frozen tests and 13 unit tests fail.

| Group | Seeded | Caught | Survive |
| --- | --- | --- | --- |
| Gross | 1 | 1 | |
| The seven seeds of review 1 | 7 | 7 | |
| The neighbours that review 2 saw caught | 24 | 24 | |
| The survivors of review 2 (P1-2, P2-2, P3-5, P3-6) | 22 | 22 | |
| New: 300, a refused authentication remembered | 1 | | 300 |
| New: 320, the store is asked for 50 runs at least | 1 | 1 | |

## 5. What was run

macOS, in the worktree, on the unchanged source, each command alone and under a time limit:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, first and alone: 1 passed.
- `cargo test -p pero-api --lib --locked`: 161 passed, none failed.
- `cargo test -p pero-acceptance --test daemon_run_queries --locked`: 66 of 66, twice, the second time with `-- --test-threads=1` (1.20 s). Nothing hung.
- `scripts/check.sh`, whole, once: exit 0, last line `==> all checks passed`.

Linux, one container (`pero-linux-cr3-303`, `ubuntu:26.04`, rustc 1.101.0, aarch64, the user id 1001, the source mounted read-only, `--locked --offline`, a build folder of its own):

- The premise `ops_wire_prune case_67`: 1 passed.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: exit 0.
- `cargo test -p pero-api --lib`: 161 passed.
- `daemon_run_queries`: 66 of 66, once.
- The build folder was cleared with `cargo clean` and is gone; the home of the user held no `.pero` folder.

The scratch copy, on macOS: the premise, 1 passed; the run without a fault; the 56 runs of section 4.

`~/.pero` did not exist at the start and does not exist at the end. No process of this worktree and no container of this session is left. No tracked file of the worktree was changed apart from this review.

## 6. What nobody has verified

For the integration tester and the main session:

- No command of this task has run through the socket of a daemon. The value is not wired into the binary; that is 300. It was exercised in the process of the tests alone: over the file store and the local access map in the frozen target, over scripted doubles in the unit tests.
- `scripts/check.sh` as a whole has not run on Linux for this head. On Linux this review ran the lint, the unit tests of `pero-api` and the new target, once each. Development 3 ran nothing on Linux.
- The neighbour targets (`api_stub_runs`, `api_stub_log`, `state_history`, `state_logs`, `access`, `cli`, `cli_run_changes`) were not run alone in this iteration. They ran inside `scripts/check.sh` on macOS. The tests of that log were not counted: its exit code and its last line were read.
- The new target ran twice on macOS and once on Linux on the unchanged source in this review. In the scratch copy it passed 66 of 66 in each of the 45 runs without a fault or with a fault that the frozen tests do not see. No run was flaky.
- What seed 300 would break is held by a reading of the module alone (P3-9). I did not run 300 with its memory written in the module; that it would fail `p3_2_…` follows from the words of that search and from the run of review 2 with seed 200 in that form.
- A memory kept in another module of the crate or in a channel, or started later than the third call, is held by nothing (P3-7, and the end of P1-2).
- For the neighbours that were caught before, I read the names of the failing tests and not every row. For the 22 seeds of section 1 and the seven seeds of review 1 I read the row or the line.
- The times of K2 are not measured here (301).
- The developer's seeds of development 3 were not read; mine were run in their place.

## 7. Notes for other tasks

Only what is new since review 2.

For 304:

- Stage the authenticator in turn as well as the authorizer: refused at the first call and admitted at the second, with the second call answered from the store. No test of 303 has it (P3-9).
- Give every row of a table test its name in the assertion, as `assert_read_is_sent_as_it_is` and `assert_page_is_sent_as_it_is` do. A seeded fault can then be read at the row it fails, and not only at the test.
- A unit test that takes the query of the store should compare all of its members. The unit tests of 303 compare the scope and the two largest limits; the small limit of a request is held by the frozen tests alone.

For 300:

- The local authenticator refuses a user id that has no account. By reading, the value asks it again at every call, so an account created while the daemon runs is admitted at its next call. No test holds that (P3-9), and the assembly has nothing to wire for it.

## 8. Leftovers

In the worktree, ignored by git, and removable only with `rm`:

- `target/cr3-303/tree/`: the exported tree with the scratch module and `crates/pero-api/src/cr_fault.rs`.
- `target/cr3-303/`: the logs of the runs (`*.log`), `linux.sh` and `tests.diff`.
- `target/cr2-303/` and `target/cr1-303/`: the scratch of reviews 2 and 1, as their reviews list it.

The scratch build folder `target/cr3-303/build` was cleared with `cargo clean` and is gone. In the Docker volume `pero-linux-target-137` the folder `u303c` was cleared with `cargo clean` and is gone.

## 9. Refused commands and departures

No command was refused. I know of no departure from the rules of the session in this review: every log was read with the Read tool, and `grep` was used on source files, on a diff of a source file and on documents alone.
