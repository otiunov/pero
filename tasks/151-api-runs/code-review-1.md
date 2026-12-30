Verdict: approved

# 151-api-runs: code review 1

Reviewed: the branch `task/151-api-runs` at `35107be`, as the local diff `git diff main...HEAD` (27 files, +8 541 and −63 lines), and in it the development commit `git diff b2f15f0 35107be`. I read whole: `crates/pero-api/src/stub/list.rs` (new, 154 lines), `stub/runs.rs` (new, 380), `stub/mod.rs` (1 092, of them +193 and −16), the diffs of `lib.rs`, `tests.rs` and `tests/stub.rs`, `tests/stub_runs.rs` (new, 608), `spec.md`, `test-cases.md`, the design reviews 2 and 3, `notes.md`, the section `## 151-api-runs` of `docs/open-questions.md`, and the sections of the concept on the API, the runs, the state and the access. Of the frozen target I read `support.rs`, `scope.rs`, `cut.rs`, `list.rs`, `callers.rs`, `show.rs`, `value.rs`, `seed.rs`, `socket.rs` and `main.rs` whole, `builders.rs` in part, and `seeds.rs` and `values.rs` by search. Of the contracts and of `pero-access` I read what the two commands call.

In short. The code does what the specification says: I found no statement that it breaks, by reading and by a model of my own. No P0, no P1 and no P2 is open. Two P3 go to the backlog, both about tests and none about the product code. Of 128 faults that I put into the product code, one at a time, 120 fail a test, one stops the build of the unit tests and is reported by the linter, three are no faults, and four pass every test: they are the two findings. The developer’s report holds in every point that I checked.

## 1. What ran

All in the task worktree, on macOS (arm64), as the user id 502. The logs are under `target/cr1-151/`. A build of my own went to `target/cr1-151/tgt`, which is cleared again.

| What | Result |
| --- | --- |
| `scripts/check.sh` on the clean tree at `35107be`, before any fault | exit 0, “all checks passed”: 2 916 tests passed, 0 failed, 0 ignored. `api_stub_runs` 40, `api_stub` 59, `api_stub_apply` 38, `api_server` 48, unit tests of `pero-api` 84, `platform_open` 27 (`check-1.txt`) |
| `scripts/check.sh` again, after the last fault was put back | the same: exit 0, 2 916 passed, 0 failed, 0 ignored (`check-2.txt`) |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning (`out/clippy-linux.txt`). A lint for the Linux target: nothing ran on Linux |
| `git diff --exit-code 17479f8 HEAD -- tests/acceptance/` | no difference |
| The built `api_stub_runs` of the check, under an alarm: 5 times in a row, 24 times with three copies at once, 40 times with four copies at once | 69 runs, each 40 passed, each with the same list of tests |
| My model of the two commands, against `Handle::handle` and `Commands::dispatch` (section 3.2) | 6 tests passed: 24 000 single answers, 4 322 walks, 7 469 cursors of other requests, 68 873 answers of `run_show` |
| The same on a Unix socket, through the harness of the acceptance tests (section 3.1) | 513 answers, byte for byte those of the model |
| Nine more tests of my own (sections 3.4 to 3.6) | passed |
| 128 seeded faults, each against the 84 unit tests and the 40 frozen tests (sections 4 and 7) | 120 fail a test, 1 stops the build, 3 are no faults, 4 pass |
| The three wrong stubs of design review 2, finding 6, also with the slack 0 and 5 (section 5) | each fails the unit test that the developer added for it, at 0, 2 and 5 |
| The cases 48 to 56 of `test-cases.md` (section 6) | as the cases say |
| After the last fault: `git status --porcelain`, `git diff --quiet 35107be`, SHA-256 of the three product files against `git show 35107be:<file>` | empty, no difference, the same three sums. No process is left |

No test failed and passed on a rerun: I saw nothing flaky. `platform_open` passed 27 of 27 in both checks.

## 2. Findings

### P3

**1. No test holds the order of the two checks of `set_run`.** `crates/pero-api/src/stub/mod.rs:837` to `840`; `spec.md`, RV2 (“the checks of RS9, steps 6 and 7”) with RS9 (“in this order”, “the first failure”) and RV3; `test-cases.md`, cases 9 and 13. The code asks for the space first and reads the copy second, as the statements say. A stub that reads the copy first, and so answers `RunCopy` or `RunName` for a run in a space that is not defined, passes the 84 unit tests and the 40 frozen tests (fault `setrun-copy-before-space`): case 13 and the unit tests give `set_run` runs with one fault each. For `Stub::new` the order is held: the fault `check7-before-6` fails case 9. One unit test with a run that has both faults would hold it.

**2. Three builders that change what they are given pass every test.** `crates/pero-api/src/stub/runs.rs:170`, `259` and `275`; `spec.md`, 5.2 (“none compares what it is given with anything”), D1, RS2, RS5 and the list that ends RS10; `test-cases.md`, cases 2, 5, 44 and 53; `crates/pero-api/src/tests/stub_runs.rs:239`. The code records what it is given and derives nothing. But these three pass the unit tests and the frozen tests: `rerun` that raises a run attempt below 2 to 2 (`b-rerun-attempt-min-2`: every test gives 2 or 3), `ended_at` of a run that sets the status `success` on a running run (`b-ended-sets-status`), and a step state that is `failed` when its last attempt has an exit code other than 0 (`b-step-status-derived`). Unit case 44 names such runs (“an unfinished run with one”) and compares the answer with `RunDetail::new` of what the same builders return, so a builder that changes a member changes both sides of the comparison. Today the reading of case 53 is the only hold; case 44 would hold it if it also read the members that it stated from the JSON of the answer.

### Earlier P3 findings of the design reviews

Design review 2, finding 6 (three narrower wrong stubs pass the 40 cases) is closed by the three unit tests of the developer and by the sentence at the head of `stub/list.rs`: section 5. Design review 2, finding 7 and design review 3, finding 8 are about the documents of the designer and stay in the backlog.

## 3. What the main session asked for, point by point

### 3.1 Access

The two commands decide nothing of the access themselves: each has one `self.admit(caller, &request).await?` before the state is taken (`list.rs:101` and `134`), and `in_scope` (`list.rs:32`) takes an address only when `admitted.scope` has a level for its space. I found no leak of a run id, of a workflow name or of a cursor across spaces.

How I tried it, with seeds and callers of my own (`target/cr1-151/scratch/tests/`):

- **Random worlds.** Four spaces, three workflows, 24 run ids that many addresses share across spaces and workflows, up to 90 addresses of which up to 90 % are unusable (120 and 95 % in the walks), runs in the six statuses. Seven callers: an administrator, four users with random levels (reader or member) in random spaces, a user without a level, and a user id that the seed does not have. For every answer of `run_list` a check that does not use the model: every run and every `next` is in a space in which the caller has a level, in the scope of the request and after `after`. And the property of RL10 itself: the answer equals the answer of a stub whose seed has only the addresses of the scope. 24 000 requests, of them 13 868 answered with a list: no difference.
- **`run_show` in a space that the caller does not see.** 34 500 answers: each is 404 with the text of 140, holds neither the run id nor the workflow name, and is byte for byte the answer for a space that the seed does not define, whatever stands at the address: a run, an unusable address or nothing.
- **By hand.** A reader of the space `open`; a space `shut` that it does not see, with a later run, with the same workflow name and run ids as `open`, and with `RUN_LIST_SLACK + 3` unusable addresses between the two runs of `open`. With the limit 1 the reader gets a full answer and an end, never a cut and never a `next` in `shut`. With the cursor of the administrator, which is an unusable address of `shut`, the reader is answered by the list order alone. `run_list` with the space `shut`, with a space without a run and with a space that is not defined gives one message of one form.
- **On the socket.** The stub behind `Served` on a socket of a `Sandbox`, as the acceptance tests do. The peer is my own user id, seeded in turn not at all, as a user without a level, as a reader of one space and a member of another, and as an administrator, each over three worlds: 513 answers of the two commands, 336 of them errors and 19 cut, each byte for byte `encode_response` of the model.
- **On the `Backend` directly**, a request that `validate` refuses and that the server never passes on, a `workflow` without a `space`: 700 requests, no run and no `next` of a space that the caller does not see, and no panic.

The faults that would leak are caught by frozen tests: `scope-level` (8 frozen tests fail), `show-no-admit` (5), `show-any-space` (1, case 36), `scope-marks-all` (1, case 58), `list-admit-without-space` (2).

### 3.2 The list model

My model is written from RC1 to RC3, RL1 to RL10 and RH1 to RH3 and from nothing of the code: it walks the candidates one by one with a counter, where the code collects, sorts and takes. Requests: with and without a space (also one that is not defined), with and without a workflow (also one that no address has), `active` true, false and absent, the limits absent, 1, 2, 3, 5, 500 and 4 294 967 295, and `after` absent, a random address, an address in a space that is not defined, an address before every address and one behind every address.

| Slack | Single answers | Errors | Full | Cut | Cut without a run | Walks | Answers of the walks | Cursors of other requests |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 24 000 | 10 132 | 1 046 | 902 | 543 | 4 322 | 11 462 | 8 337 |
| 1 | 24 000 | 10 132 | 1 123 | 684 | 400 | 4 322 | 10 363 | 7 294 |
| 2, the head | 24 000 | 10 132 | 1 183 | 533 | 307 | 4 322 | 9 861 | 7 469 |
| 3 | 24 000 | 10 132 | 1 225 | 439 | 246 | 4 322 | 9 568 | 7 483 |
| 5 | 24 000 | 10 132 | 1 269 | 302 | 170 | 4 322 | 9 261 | 6 874 |
| 32 | 24 000 | 10 132 | 1 376 | 9 | 4 | 4 322 | 8 774 | 5 173 |

Every answer is the one of the model, through `Handle::handle` and, as bytes, through `Commands::dispatch`. The rows other than the head are the product code with one line changed, the constant, and put back.

- **Walks.** Every walk ends within the bound of RL8, one answer more than the scope has addresses, gives every run of the request once in the list order, and every `next` follows the `after` of its request. The longest walk has 80 answers.
- **Cursors.** Every `next` that any caller got for any request, sent as `after` by every caller under another request: the answer is the one of the model, and the error, when there is one, is the error of the same request without the cursor (RL4). A cursor behind every address gives a list without a run and without a `next`. No request made the stub panic, and none looped: no test of my own and no run of a fault reached its alarm.
- **The values of the slack.** The 40 frozen tests pass at 0, 1, 3, 5 and 32 (the faults `slack-*`), as 5.7 promises. Of the unit tests exactly one fails there, case 46, which names the value 2 and says so.

To see that my tests tell a fault from the code, I ran them against 16 of the faults of section 7, and against the three that are no faults: they fail for 15 of the 16 and pass for the three. The sixteenth, `setrun-keeps-old-copy`, they cannot see, because my worlds give one text to every run of a workflow; frozen case 12 fails for it.

### 3.3 Seeded faults

Section 7 has the 128 faults one by one. In sum:

| Result | Faults |
| --- | --- |
| A frozen test fails, and no unit test | 64 |
| A frozen test and a unit test fail | 40 |
| A unit test fails, and no frozen test | 16 |
| The unit tests do not build, and the linter reports (`d19-unboxed`, section 3.4) | 1 |
| No fault: the behaviour is the same (`scope-space`, `window-slack-const`, `setrun-space-of-any-run`) | 3 |
| Every test passes: findings 1 and 2 | 4 |

Each of the 40 frozen tests fails for at least one fault, and so does each of the eight tests of `stub_runs.rs`. The 16 faults that only a unit test sees are these: the five values of the slack (unit case 46 names the value); three statements tagged *shown*, which no acceptance case may check (the message of 5.5, RV5, and RG1 for a command that is not served); the large variant of `SeedError` (case 59); and seven wrong stubs of the kinds of design review 2, finding 6.

Every fault was applied by exact replacement of a text that stands once, built into `target/cr1-151/tgt`, run under an alarm and put back from the bytes read before; the harness compared the file with its bytes after each. No test was changed.

### 3.4 D19 and RU5

- **The sizes.** `size_of::<SeedError>()` is 112 on the host, printed by a test. For `x86_64-unknown-linux-gnu` a `const` assertion holds 112 in a `cargo check` of my scratch crate, and beside it 128 for an enum of the same nine shapes with the cause of `RunCopy` unboxed, 56 for `ParseError` and 8 for its `Box`. The control: the same check with one more assertion, that the size is 120, fails with E0080, so the constants are evaluated for the target.
- **Case 59 fails at 128 bytes.** With a tenth variant that holds 120 bytes unboxed (`d19-large-variant`) the type has 128 bytes, and case 59 fails alone, with the message “SeedError has 128 bytes, and at 128 bytes clippy::result_large_err reports every function that returns it: put the large member of the new variant behind a Box, as RunCopy does with its source”.
- **The cause unboxed** (`d19-unboxed`). The unit tests do not build: `tests/stub.rs:325` builds the variant with `Box::new(copy)` (E0308), so case 42 stops the check before case 59 can run. `cargo clippy -p pero-api --lib -- -D warnings` reports `result_large_err` for five functions. The three frozen targets build and pass (40, 59 and 38), since their patterns read the same with the `Box` and without it, as 5.4 says.
- **What a reader of the error gets.** For a `RunCopy`: `Error::source()` is present; its text and the text of the member are those of `pero_workflow::parse` of the same copy; the member gives the `ParseError` through a dereference; a downcast of the source names `Box<ParseError>` and not `ParseError`; and the chain is the message, a colon and the cause, with no level twice: “the copy seeded for the run 2026-11-01T00-00-01Z_0000 of the workflow wf-a of the space aa does not read: line 3, column 8: invalid YAML: unclosed bracket '['”. `RunName` has no source. This is what the cases 9 and 42 expect.

### 3.5 The two notes of the developer

- **The JSON value of a parameter.** `json_of` (`runs.rs:374`) matches the three variants. For 87 values I compared what `default_param` and `given_param` record with `serde_json::to_value(&value)`, as values and as bytes, since `Value` takes `-0.0` and `0.0` as equal: texts (empty, non-ASCII, outside the basic plane, quotes and backslashes, control characters, NUL, U+2028, a text of 70 000 bytes, texts that look like other JSON), numbers read from text and built (`0`, `-0`, `2.5`, `3.0`, `0.1`, `1e5`, `1e-7`, `u64::MAX`, `i64::MIN`, 2^53 + 1, one above `u64::MAX`, one below `i64::MIN`, a number of thirty digits, `1e308`, `5e-324`, `f64::MAX`, `f64::EPSILON`, 1/3) and both booleans. No difference. It cannot differ: the `Serialize` of `ParamValue` writes exactly these three forms, and the workspace builds `serde_json` without `arbitrary_precision`.
- **The comparison of `request.space` in `in_scope`.** It can never disagree with `admit`. `admit` passes the space of the request to `Authorizer::check`, whose contract (`pero-access/src/authorization.rs:66`) says that with a space `Ok` holds exactly that space; so `admitted.scope.level(space)` is present only for the space of the request. Without the comparison the code passes the 84 unit tests, the 40 frozen tests and my model (`scope-space`). It is redundant and harmless, and it makes the function read as RL2. Not a finding.

### 3.6 What must not have changed

- The six commands that are not served answer 503 with “the stub engine does not serve the command <name>”, for an administrator, a reader and a user id that the seed does not have, on a seed with runs (my test, and unit case 40). A fault that serves `run_start` fails two unit tests.
- The frozen targets of 154 and 156 pass: 59 and 38, in both checks and in the build of my own.
- `git diff --stat main...HEAD` names nothing under `server/`, no manifest and not `Cargo.lock` (case 49).
- No clock, no randomness, no thread and no task: sections 6 (case 53) and 3.2. With a clock whose three functions panic, `Stub::new`, `snapshot`, `set_run` (accepted and refused), `run_list` and `run_show` complete over 30 random worlds. With a clock that a test moves ten years ahead, every answer of `run_list` and the snapshot are as before: a run does not change by itself.
- `set_run` and the snapshot, with 2 400 random calls over 60 worlds (1 612 accepted, 788 refused with the right variant): after each accepted call the snapshot is the one before with `.run(run)`, after each refused call it is unchanged, and a stub made from the snapshot answers as the stub does (RV1 to RV3).
- `set_run` on a second thread while the first reads (RV4): 60 000 answers of `run_show`, of `run_list` and of `snapshot` against 4 310 831 calls of `set_run` that put two runs in turn; every answer is one of the two runs, never a mix (37 570 and 22 430).

### 3.7 Code rules

- No `unwrap`, `expect`, `panic!`, printing, `unsafe` or `allow` in the code of the task; the linter is green for both targets.
- The two new variants of `SeedError` have the failing values in their fields, the cause of `RunCopy` as `#[source]`, and messages in lower case, without a full stop, that name the run, the workflow and the space. The one new message of an answer (`list.rs:46`) has the text of 5.5.
- A key is `(SpaceName, WorkflowName, RunId)`, the maps are `BTreeMap`, and the builders take `Timestamp`, `Interval`, `RunId`, `StepId` and `StepKey`, never a bare text where a base type exists.
- The signatures of 5.2 to 5.4 are those of the specification, and nothing else of the task is public.
- No dependency was added.

## 4. The four faults that pass

| Fault | What a stub with it does | Finding |
| --- | --- | --- |
| `setrun-copy-before-space` | `set_run` of a run whose space is not defined and whose copy does not read returns `RunCopy`, not `NoSpace` | 1 |
| `b-rerun-attempt-min-2` | `rerun(…, 1)` records the run attempt 2 | 2 |
| `b-ended-sets-status` | `ended_at` on a running run records the status `success` | 2 |
| `b-step-status-derived` | A step whose last attempt has the exit code 3 is `failed`, whatever status was stated | 2 |

## 5. The three wrong stubs of design review 2, finding 6

The developer’s word holds. I wrote each stub from the table of the finding, in `stub/list.rs`.

| Stub | Frozen tests | Unit tests that fail |
| --- | --- | --- |
| 1: for a request that names a workflow, the unusable addresses of that workflow name in another space count (`dr2-1`) | 40 pass | `unusable_addresses_of_the_named_workflow_in_another_space_have_no_part`, and `with_active_the_unusable_addresses_of_the_other_spaces_of_the_caller_have_no_part` |
| 2: the runs of another workflow of the named space count toward the window and give nothing (`dr2-2`) | case 58 fails, as the finding says for the slack 2 | `the_addresses_of_another_workflow_of_the_named_space_do_not_count_toward_the_window` |
| 2, only with `active` true (`dr2-2a`) | 40 pass | the same |
| 3: only with `active` and a space named, the unusable addresses of the other spaces of the caller count (`dr2-3`) | 40 pass | the two of stub 1 |

Six narrower forms (stub 1 only with `active` and only without it; stub 2 only without `active`; stub 3 only with a workflow, only without one, and without `active` in place of with it) each fail at least one of the three tests. With the constant set to 0 and to 5 each of the four stubs of the table still fails its unit test; stub 2 then passes the 40 frozen tests at 5, as the finding foresaw, so the unit test is what holds it when the value changes. The three tests build their seeds from the constant and pass at 0, 1, 3, 5 and 32 on the code of the head.

## 6. The cases of kind C and R

| Case | Result |
| --- | --- |
| 48 | `scripts/check.sh` passes, twice |
| 49 | `git diff --stat main...HEAD -- tests/acceptance` names the 13 files of `api_stub_runs` and no other; the long list of paths prints nothing; `tests.rs` gains the one line `mod stub_runs;` |
| 50 | `pub mod stub;` without a `cfg`; no `[features]`; `stub::` stands nowhere in `crates/pero/src`, `server/`, `client.rs` and `cli.rs`; `pero_api4stub` 0 times and `pero_api6server` 816 times in `target/debug/pero` |
| 51 | The three texts of the access crate are not in `crates/pero-api/src/stub/` (status 1); the control over `crates/pero-access/src/` prints 5 lines |
| 52 | `validate(` stands in no file of the stub; the control names `list.rs` and `mod.rs`; the message of 5.5 is no literal in the frozen target, and the control finds it three times in `crates/pero-api/src/`; `RUN_LIST_SLACK` is named in six files of the target; the folder has the five files that the search of the source reads |
| 53 | By reading and by search: no `spawn`, thread, process, file, environment variable or socket; `list.rs` and `runs.rs` do not name the clock, and `set_run` does not; the two `.await` of `list.rs` are those on `admit`, before the state is taken, and no guard lives across one; each command builds its answer under one lock; `set_run` makes both checks before its first change; `pero_workflow::parse` stands twice, in `Seed::check` for a workflow and in `read_copy` for a copy, which `Stub::new` and `set_run` share; `run_show` reads the definition kept beside the run (`list.rs:143`); nothing derives a status, an end time or an attempt |
| 54 | The text of 5.5 stands nowhere in the target; the slack is always `slack()`, which reads the constant, and the target passes at five other values; no `#[path]`; `set_run` is called in `value.rs` and `socket.rs` only, never between two answers of a walk; the `started_at` of every run of `seeds.rs` is in the second of its run id, and my search of the seeds found no other run of the list that ends RS10. Where I compared a test with its case line by line (the cases 7 to 39 and 58) the test checks what the case says, and none is weaker than its case; the cases 1 to 6 I held by the 43 faults of the builders: 40 fail one of these six cases, and the three others are finding 2 |
| 55 | The two lists hold 6 and 13 commands; the tests of `stub_runs.rs` poll `Handle::handle` and `Commands::dispatch` once and open no socket; `until`, `rest` and `exchange` are not called by them; the search of the source compares the two numbers of `.await` with the list and writes neither |
| 56 | Each of the six documents is built in one place of `runs.rs`; `StepResult` is not named; the fields of the three builders are private; `RUN_LIST_SLACK` is a `pub const`; the doc comment of the module names the thirteen commands; the doc comment of `Stub::snapshot` names `set_run` |

## 7. The seeded faults, one by one

L is `stub/list.rs`, M is `stub/mod.rs` and R is `stub/runs.rs`. The two columns on the right count the tests that fail, of the 84 unit tests of `pero-api` and of the 40 frozen tests of `api_stub_runs`. A row with two bold zeros passes every test: three such rows are no faults, and the four others are the findings 1 and 2. The harness and its logs name five faults otherwise than this table: `served-run-log`, `b-new-interval-end-start`, `copy-refuses-other-hash`, `copy-name-before-read` and `runseed-returns-nothing-for-replaced` are here `unserved-run-start`, `b-new-started-by`, `copy-refuses-three-steps`, `copy-name-found-wrong` and `runseed-finds-nothing`.

| Fault | File | What the fault does | Breaks | Unit tests that fail | Frozen tests that fail |
| --- | --- | --- | --- | --- | --- |
| `dr2-1` | L | wrong stub 1 of DR2 finding 6: for a request that names a workflow, the unusable addresses of that workflow name in any space are candidates | RL10, RL2 | 2 | 0 |
| `dr2-2` | L | wrong stub 2 of DR2 finding 6: the runs of another workflow of the named space count toward the window and give nothing (always) | RL10, RL2 | 1 | 1 |
| `dr2-2a` | L | wrong stub 2 of DR2 finding 6, only with active true | RL10, RL2 | 1 | 0 |
| `dr2-3` | L | wrong stub 3 of DR2 finding 6: only with active and a space named, the unusable addresses of the caller's other spaces (of the workflow when one is named) are candidates | RL10, RL2 | 2 | 0 |
| `scope-level` | L | in_scope does not ask for a level of the caller in the space | RC3, RL2, RL10 (a leak across spaces) | 1 | 8 |
| `scope-space` | L | in_scope does not compare the space of the request: no fault, because admit gives exactly that space (section 3.5) | nothing | **0** | **0** |
| `scope-workflow` | L | in_scope does not compare the workflow of the request | RL2 | 1 | 8 |
| `scope-marks-all` | L | an unusable address is a candidate whatever its space and workflow (the stub of design review 1) | RL10 | 3 | 1 |
| `scope-marks-space` | L | an unusable address is a candidate whatever its workflow, in the spaces of the scope | RL10, RL2 | 1 | 1 |
| `after-le` | L | after: the address of the cursor itself is a candidate again (is_le) | RL4 | 0 | 8 |
| `after-gt` | L | after: the candidates before the cursor are taken (is_gt) | RL4 | 2 | 11 |
| `after-ignored` | L | after is ignored | RL4 | 2 | 11 |
| `after-runid-only` | L | after compares the run id alone: an address with the run id of the cursor is never a candidate | RL4 | 0 | 4 |
| `order-reversed` | L | the list order is reversed (oldest first) | RL1 (the list order) | 5 | 19 |
| `order-key` | L | the candidates stay in the order of the key (space, workflow, run id rising) | RL1 (the list order) | 4 | 19 |
| `order-ties-workflow-first` | L | equal run ids go by the workflow and then the space | RL1 (the list order) | 0 | 6 |
| `order-ties-falling` | L | equal run ids go by the space and the workflow, falling | RL1 (the list order) | 0 | 9 |
| `window-minus-1` | L | the window is L + S | RL6 | 2 | 7 |
| `window-plus-1` | L | the window is L + 2 + S | RL6 | 2 | 6 |
| `window-no-slack` | L | the window is L + 1: the slack is not used | RL6, 5.7 | 2 | 7 |
| `window-none` | L | no window: an answer is never cut | RL6, RL7 | 3 | 6 |
| `window-slack-const` | L | the window uses the number 2 and not RUN_LIST_SLACK: the same number today, so no fault at this head | nothing today | **0** | **0** |
| `full-next-further-run` | L | full: next is the run number L + 1, which is then never listed | RL6 (Full), RL8 | 3 | 7 |
| `full-no-next` | L | full: no next | RL6 (Full) | 3 | 7 |
| `full-at-L` | L | an answer ends as full when it has L runs, without looking for a further run: a next after the last run | RL6 (Full needs the run number L + 1) | 5 | 8 |
| `cut-next-past` | L | cut: next is the member number W + 1, which is then skipped | RL6 (Cut) | 2 | 7 |
| `cut-next-before` | L | cut: next is the member number W - 1 | RL6 (Cut) | 2 | 7 |
| `cut-next-last-run` | L | cut: next is the last run of the answer, and none when the answer has no run | RL6 (Cut), RL7 | 3 | 7 |
| `cut-at-W` | L | cut also when exactly W candidates were examined and none is left | RL6 (End when no candidate is left) | 1 | 3 |
| `cut-never-next` | L | cut gives no next: a walk ends early | RL6 (Cut), RL8 | 3 | 7 |
| `active-drops-marks` | L | with active, an unusable address is no candidate | RL6 (an unusable address is a candidate also with `active`) | 1 | 2 |
| `active-ignored` | L | active is ignored | RL3 | 0 | 11 |
| `active-always` | L | finished runs are never candidates, with or without active | RL3 | 3 | 18 |
| `active-counts-finished` | L | with active, a finished run counts toward the window and gives nothing | RL6 (a finished run is no candidate with `active`) | 0 | 3 |
| `active-needs-attention` | L | with active, a run that needs attention is no candidate | RL3 | 0 | 5 |
| `active-queued` | L | with active, a queued run is no candidate | RL3 | 0 | 8 |
| `active-cancelled` | L | with active, a cancelled run is a candidate | RL3 | 0 | 11 |
| `limit-not-clamped` | L | a limit above 500 is taken as it is | RL5 (never more than 500) | 1 | 1 |
| `limit-default-100` | L | the limit of a request without one is 100 | RL5 (50 without a limit) | 0 | 2 |
| `show-accepted-definition` | L | run_show reads the steps from the accepted workflow and not from the copy of the run | RH2 | 4 | 7 |
| `show-no-admit` | L | run_show answers whatever the admission says | RC1, RC2, RH1 (a leak across spaces) | 2 | 5 |
| `show-message-swapped` | L | the message of a run that is not found names the space and the workflow the wrong way round | RH3, 5.5 | 1 | 0 |
| `show-code` | L | a run that is not found is answered as unavailable | RH3 | 3 | 6 |
| `show-steps-reversed` | R | step_states gives the step states in the falling order of the key | RS4 (the order of `StepKey`) | 0 | 1 |
| `seed-run-keeps-first` | M | Seed::run does not replace what the address holds | RS7 | 1 | 4 |
| `seed-mark-keeps-run` | M | Seed::unusable_run does not replace a run of the address | RS7 | 0 | 1 |
| `check6-marks-skipped` | M | step 6 does not look at the space of an unusable address | RS9 (step 6) | 0 | 1 |
| `check6-greatest` | M | step 6 reports the greatest space that is not defined | RS9 (step 6, the least space) | 0 | 1 |
| `check7-reversed` | M | step 7 reads the copies in the falling order of the key | RS9 (step 7, the order) | 0 | 1 |
| `check7-list-order` | M | step 7 reads the copies in the list order (the latest run id first) | RS9 (step 7, the order) | 0 | 1 |
| `check7-before-6` | M | step 7 comes before step 6 | RS9 (the order of the steps) | 0 | 1 |
| `check-runs-first` | M | the steps 6 and 7 come before the steps 1 to 5 of 154 | RS8, RS9 | 0 | 2 |
| `copy-name-not-compared` | M | the name that a copy reads as is not compared with the workflow of the address | RS9 (step 7), RV3 | 1 | 2 |
| `copy-name-found-wrong` | M | RunName reports the workflow of the address as found | RS9 (RunName.found) | 0 | 2 |
| `setrun-no-space-check` | M | set_run does not ask whether the space is defined | RV2, RV3 | 1 | 1 |
| `setrun-changes-then-checks` | M | set_run puts the run into the state before it reads the copy: a refused call changes the state | RV3 | 1 | 1 |
| `setrun-keeps-old-copy` | M | set_run keeps the definition of the run that it replaces | RV2, RH2 | 0 | 1 |
| `setrun-keeps-mark` | M | set_run does not replace a mark of an unusable address | RV2 | 1 | 1 |
| `setrun-copy-before-space` | M | set_run reads the copy before it asks for the space: RunCopy where NoSpace is due | RV2 (step 6 before step 7) | **0** | **0** |
| `setrun-reads-clock` | M | set_run reads the clock | RV5 | 2 | 0 |
| `runseed-finds-nothing` | M | run_seed never finds a run | RS7 (run_seed) | 0 | 8 |
| `unserved-run-start` | M | run_start is taken out of the list of the commands that are not served and answers `not_found` | RG1 | 2 | 0 |
| `b-manual-attempt` | R | manual does not set the run attempt to 1 | RS2 (manual) | 0 | 1 |
| `b-manual-trigger` | R | manual does not set the trigger | RS2 (manual) | 0 | 15 |
| `b-started-state-only` | R | started_at sets the run state alone | RS2 (started_at) | 0 | 3 |
| `b-started-context-only` | R | started_at sets the run context alone | RS2 (started_at) | 0 | 11 |
| `b-default-keeps-overridden` | R | default_param leaves the name in overridden | RS3 | 0 | 1 |
| `b-given-not-overridden` | R | given_param does not put the name into overridden | RS3 | 0 | 5 |
| `b-request-front` | R | request puts the command before those that the run has | RS4 (request) | 0 | 2 |
| `b-attempt-front` | R | attempt puts the attempt before those that the step has | RS5 (attempt) | 0 | 1 |
| `b-env-first-wins` | R | invocation: the first pair of a name wins | RS5 (invocation) | 0 | 1 |
| `b-hash-trimmed` | R | the hash of the context is the one of the trimmed text | RS1 (workflow_hash) | 0 | 13 |
| `b-scheduled-start` | R | scheduled_for is the start of the interval | RS1 (trigger) | 0 | 9 |
| `b-started-from-interval` | R | the start time of a new run is the end of the interval and not the time of the run id | RS1 (started_at) | 0 | 1 |
| `b-version-1` | R | the workflow version of the context is always 1 | RS1 (workflow_version) | 0 | 18 |
| `b-run-attempt-0` | R | the run attempt of a new run is 0 | RS1 (run_attempt) | 0 | 3 |
| `b-step-keeps-first` | R | step does not replace the state of a command that it has | RS4 (step) | 0 | 4 |
| `b-step-retry-dropped` | R | the step state leaves out retry_at | RS4 (what its `StepSeed` holds) | 0 | 3 |
| `b-step-not-run-dropped` | R | the step state leaves out not_run | RS4 (what its `StepSeed` holds) | 0 | 4 |
| `b-step-reused-dropped` | R | the step state leaves out reused_from | RS4 (what its `StepSeed` holds) | 0 | 3 |
| `b-step-invocation-dropped` | R | the step state leaves out the invocation | RS4 (what its `StepSeed` holds) | 0 | 4 |
| `b-step-status-derived` | R | a step with an attempt that has ended is shown as failed when its exit code is not 0 (a derived status) | D1, RS4 (nothing is derived) | **0** | **0** |
| `b-signal-as-exit` | R | signal sets the exit code | RS5 (signal) | 0 | 5 |
| `b-attempt-ended-dropped` | R | ended_at of an attempt records nothing | RS5 (ended_at) | 0 | 9 |
| `b-detail-dropped` | R | detail of an attempt records nothing | RS5 (detail) | 0 | 5 |
| `b-process-dropped` | R | process of an attempt records nothing | RS5 (process) | 0 | 4 |
| `b-rerun-attempt-min-2` | R | rerun raises a run attempt below 2 to 2 (a comparison in a builder) | RS2 (rerun), 5.2 (a builder only records) | **0** | **0** |
| `b-rerun-by-dropped` | R | rerun leaves started_by as it was | RS2 (rerun) | 0 | 8 |
| `b-ended-sets-status` | R | ended_at of a run also sets the status success when the run is running (a derived status) | D1, RS2 (nothing is derived) | **0** | **0** |
| `b-number-as-text` | R | a number parameter is recorded as a text | RS3 | 0 | 1 |
| `b-bool-as-text` | R | a boolean parameter is recorded as a text | RS3 | 0 | 5 |
| `b-var-dropped` | R | var records nothing | RS3 (var) | 0 | 11 |
| `slack-0` | M | RUN_LIST_SLACK is 0 | nothing frozen: 5.7 lets the value change, and unit case 46 names the value 2 | 1 | 0 |
| `slack-1` | M | RUN_LIST_SLACK is 1 | as slack-0 | 1 | 0 |
| `slack-3` | M | RUN_LIST_SLACK is 3 | as slack-0 | 1 | 0 |
| `slack-5` | M | RUN_LIST_SLACK is 5 | as slack-0 | 1 | 0 |
| `slack-32` | M | RUN_LIST_SLACK is 32 | as slack-0 | 1 | 0 |
| `dr2-1-active` | L | wrong stub 1 of DR2 finding 6, only with active true | RL10, RL2 | 2 | 0 |
| `dr2-1-inactive` | L | wrong stub 1 of DR2 finding 6, only without active | RL10, RL2 | 1 | 0 |
| `dr2-2-inactive` | L | wrong stub 2 of DR2 finding 6, only without active | RL10, RL2 | 1 | 1 |
| `dr2-3-with-workflow` | L | wrong stub 3 of DR2 finding 6, only when the request names a workflow | RL10, RL2 | 2 | 0 |
| `dr2-3-without-workflow` | L | wrong stub 3 of DR2 finding 6, only when the request names no workflow | RL10, RL2 | 1 | 0 |
| `dr2-3-inactive` | L | wrong stub 3 of DR2 finding 6, without active in place of with it | RL10, RL2 | 2 | 1 |
| `scope-member-needed` | L | a space is in the scope only when the caller is a member of it or more | RC2, RC3 (both commands need reader) | 2 | 17 |
| `list-admit-without-space` | L | run_list admits the caller for every space and not for the one of the request: a space that the caller does not see gives an empty list | RC2 | 1 | 2 |
| `full-on-any-candidate` | L | an answer with L runs ends as full at the next candidate of any kind, also at an unusable address after which nothing follows | RL6 (it stops at the run number L + 1) | 2 | 5 |
| `setrun-keeps-old-run` | M | set_run does not replace a run that the address holds (its copy is replaced) | RV2 | 0 | 3 |
| `b-status-noop` | R | status records nothing | RS2 (status) | 0 | 4 |
| `b-run-ended-noop` | R | ended_at of a run records nothing | RS2 (ended_at) | 0 | 14 |
| `b-not-run-sets-status` | R | not_run sets the status not_run | RS5 (the status stays) | 0 | 1 |
| `b-reused-sets-status` | R | reused_from sets the status reused | RS5 (the status stays) | 0 | 1 |
| `b-retry-sets-status` | R | retry_at sets the status waiting | RS5 (the status stays) | 0 | 3 |
| `b-invocation-merges-env` | R | a second call of invocation keeps the variables of the first | RS5 (a second call replaces the whole invocation) | 0 | 1 |
| `b-manual-by-dropped` | R | manual leaves started_by as it was | RS2 (manual) | 0 | 15 |
| `b-reason-dropped` | R | reason of an attempt records nothing | RS5 (reason) | 0 | 5 |
| `b-exit-dropped` | R | exit_code of an attempt records nothing | RS5 (exit_code) | 0 | 8 |
| `b-yaml-trimmed` | R | the text of a run is kept without the white space at its ends (the hash is that of the text given) | RS1 (yaml, byte for byte) | 0 | 3 |
| `b-new-started-by` | R | started_by of a new run is a user named daemon | RS1 (started_by) | 0 | 9 |
| `b-step-run-id` | R | the step states of a run carry the run id that reused_from names, when it names one | RS4 (the run id of the run) | 0 | 2 |
| `cut-needs-two-more` | L | an answer is cut only when at least two candidates are left after the window: with exactly one left, it ends and the candidate is lost | RL6 (Cut), RL8 | 1 | 5 |
| `show-any-space` | L | run_show finds a run of the workflow and the run id of the request in any space | RH3 (a leak across spaces) | 0 | 1 |
| `show-any-workflow` | L | run_show finds a run of the space and the run id of the request under any workflow | RH3 | 1 | 2 |
| `b-request-by-daemon` | R | a request is recorded as sent by the daemon | RS4 (request) | 0 | 3 |
| `setrun-space-of-any-run` | M | set_run takes a space as defined when the state holds an address in it: no fault, because every address of the state is in a defined space | nothing | **0** | **0** |
| `new-refuses-run-without-record` | M | Stub::new and nothing else refuses a run of a workflow for which the seed has no record | RS10 (no other check of a run) | 8 | 33 |
| `copy-refuses-three-steps` | M | Stub::new and set_run refuse a run whose copy has more than two steps (a check of a run beyond the two steps) | RS10, RV4 | 0 | 23 |
| `d19-large-variant` | M | a tenth variant with a member of 120 bytes that is not boxed: the type has 128 bytes | RU5, 5.7 | 1 | 0 |
| `d19-unboxed` | M | the cause of RunCopy is not boxed | D19, RU5 | do not build | 0 (section 3.4) |

## 8. Not run

- Nothing ran on Linux. For the Linux target I ran the linter and a `cargo check` that holds the sizes at compile time.
- Nothing ran as another user or as the user id 0: on the socket the peer is always my own user id, seeded under four roles.
- `api_stub` and `api_stub_apply` did not run under each fault: they ran on the clean tree (in both checks and in my own build) and under `d19-unboxed`.
- Case 57 is the integration tester’s.
- My model, the scratch tests and the fault harness are not part of the repository and are not run by the check.

## 9. Left behind

`target/cr1-151/` in the worktree, 5.4 MB, ignored by git: the two logs of the check, the scratch crate (`scratch/`), the fault harness with its results (`faults/run_faults.py`, `faults/results.jsonl`) and the outputs (`out/`). `cargo clean` of the worktree removes it. My build folder `target/cr1-151/tgt` is cleared with `cargo clean --target-dir`. No process of mine is left, and I ran no `rm`, no `kill` and no push.
