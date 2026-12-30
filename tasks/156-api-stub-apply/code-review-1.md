Verdict: changes requested

# 156-api-stub-apply: code review 1

Reviewed: the branch `task/156-api-stub-apply` at `b5e000e`, as the local diff `git diff main...HEAD` (main is `5fd30e1`). I read the three product files of the stub whole (`crates/pero-api/src/stub/mod.rs`, `check.rs`, `change.rs`), the diff of `lib.rs` and of the four test files of `pero-api`, the unit tests of the stub whole, and `spec.md`, `test-cases.md`, both design reviews and `notes.md`. Of the acceptance target I read every place where an answer is compared with another answer or with a text, and every comparison of a snapshot, and searched the rest (section 5, case 59); I did not read its 2 785 lines one by one.

In short. No P0 and no P1: the code does what every statement of section 6 says, in the order of 5.5, and I found no behaviour that the specification does not ask for. `scripts/check.sh` is green. Three P2 findings, all in the unit tests and none in the product code: 65 faults were seeded one at a time, and 8 of the 12 that no test caught break a statement that is tagged *frozen* or *shown*. Eight P3 findings go to the backlog.

What closes the review is in section 7: three additions to `crates/pero-api/src/tests/stub.rs`, no change of product code, no change under `tests/acceptance/`.

## 1. What ran

All in the task worktree, on macOS (arm64), as the user id 502. Logs are under `target/cr1-156/`.

| What | Result |
| --- | --- |
| `scripts/check.sh` on the clean tree at `b5e000e` | exit 0, “all checks passed”. 60 lines `test result`, 2 652 tests passed, 0 failed, 0 ignored. `pero-api` unit tests 71; `api_stub_apply` 38; `api_stub` 59; `api_server` 48 (`check.log`) |
| `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 (`clippy-linux.log`). A lint for the Linux target only: nothing ran on Linux |
| Cases 54 to 57 of `test-cases.md` | all as the cases say (section 5) |
| 65 seeded faults, one at a time (section 3) | 53 caught, 12 not caught. Every fault applied and built |
| After the last fault: `git status --porcelain`, `git diff --stat b5e000e` | both empty: the tree is `b5e000e` |
| After the last fault: the unit tests of `pero-api`, and `api_stub_apply`, `api_stub`, `api_server` | 71, 38, 59 and 48 passed (`final-unit.log`, `final-acc.log`) |

The freeze: `git diff --exit-code 707361d HEAD -- tests/acceptance` gives no difference, and the branch adds the nine files of `tests/acceptance/tests/api_stub_apply/` and changes nothing else under `tests/acceptance/`.

Not run, and so not counted as passed: anything on Linux; anything as the user id 0, so the four skips of UT2 were not seen to print; the measurement of the passes of case 52 (the number 258 is the developer’s); case 62, which is the integration tester’s.

## 2. Findings

### P2

**1. P2. No test holds the definition of a workflow that an apply replaces.**
`crates/pero-api/src/stub/mod.rs:547` (`State::put`); `crates/pero-api/src/tests/stub.rs:1352` (unit case 49, the apply of case 17). Statements: GE7 (*shown*: “the record, the text and the definition of a workflow are added, replaced and removed together”), AP9 (*frozen*: “`workflow_show` gives the text byte for byte with the definition that `pero_workflow::parse` reads from it”), GE5 (*frozen*: the stub made from a snapshot “answers every request as `stub` does”); decision D11.
Fault m61 makes `put` keep the definition that the name had (`entry(key).or_insert(definition)` in the place of `insert`). All 71 unit tests and all 38 acceptance tests pass with it. With that fault, by reading `State::summary` and the handler of `workflow_show` (`mod.rs:575`, `778`), `workflow_show` of a replaced workflow answers the new `yaml` with the `definition` of the old text, `workflow_list` shows the schedule of the old text, and a stub made from the snapshot, which reads the definition from the new text, answers otherwise than the stub. The code is right today; nothing would notice when it stops being right. D11 was written because of finding 4 of code review 1 of 154, and unit case 49, which carries GE7, checks only that the list holds the names of the snapshot. AP9 is held by case 16 for a workflow that was created, and no case of kind A or U shows a workflow after it was replaced.
Closes it: in unit case 49 after the apply of case 17, or in a unit case of its own: `workflow_show` of `adhoc-report` in `sandbox` has `yaml` equal to `YM2B` and `definition` equal to the JSON of `pero_workflow::parse(YM2B)`, and the same request to `Stub::new(stub.snapshot(), …)` has the same bytes. Fault m61 must then fail.

**2. P2. Of the commands of hooks and notifications only the keys and the secrets of `on_failure` are held.**
`crates/pero-api/src/stub/check.rs:51` to `65` (`commands`); the texts of `crates/pero-api/src/tests/stub.rs:522`, `528`, `546` and `LISTS` of the acceptance target. Statements: CK2 (*frozen*: 016, B27; 012, K6: one entry for every command, the five lists in their order, each by position, under the key `StepKey::Entry { list, index }`), CK3 (“the `workdir` of an entry is the folder of its command”; a `./` directory without a source root is a finding “with the key of that command”, *frozen*: 016, B27).
Three faults pass every test:

- m02: the working directory of a hook or a notification is never read (`workdir: None` at line 61), so every entry is reported in the apps root;
- m03: the entries of `always` are reported under `on_success.N`, and those of `on_success` under `always.N`;
- m04: the same for `notify.failed` and `notify.recovered`.

The reason is in the texts: no hook and no notification of `NIGHTLY`, `LISTS`, `FAULTS` or `DIRS` names a working directory, and in `LISTS` four of the five lists have one entry each, all alike, so only `on_failure` (two entries; and the secret `OTHER_KEY` in `FAULTS`) is tied to its key. Case 8 is frozen and stays as it is; the gap is closed by a unit case.
Closes it: one unit case with a text that passes layer 1 and in which (a) no two of the five lists have the same number of entries, or every list has an entry that no other list has, and (b) at least one hook and one notification name a plain working directory, and at least one of each a directory that starts with `./`. It compares the whole `commands` of the report with a source root, and `commands` and `findings` without one: the findings of the `./` entries carry the keys of their lists. Faults m02, m03 and m04 must then fail.

**3. P2. Two sentences of the shown model have no unit case.**
`crates/pero-api/src/stub/check.rs:74` to `96` and `176` to `181`; `crates/pero-api/src/tests/stub.rs:546` (`DIRS`), `805` (unit case 39), `848` (unit case 40). Statements: CK3 (2), CK4 (3), both *shown*. F2 forbids an acceptance case to look at either, D2 says “unit cases hold the model”, and `test-cases.md` says of the unit cases “these hold the statements tagged *shown*”: what a unit case does not hold, nothing holds.

- (a) CK3 (2): “refused … when the first of these holds”. Every refused directory of `DIRS` has one fault only. Fault m07 (an absolute path is refused before a control character) and fault m08 (a part `..` before an absolute path) pass every test.
- (b) CK4 (3): “one finding for every such name”, and for one command “the secrets in the order of the file”. No command of a test text names two secrets that the space does not have. Fault m24 (only the first such secret of a command is a finding) and fault m81 (the secrets of a command in the falling order of their names, not in the order of the file) pass every test.

Closes it: (a) three more directories in unit case 40, each with two faults: a control character with a leading `/` (the text for a control character), a leading `/` with a part `..` (the text for an absolute path), a control character with a part `..` (the text for a control character); (b) in unit case 39 or beside it, a command with three secrets that the space does not have, written in the file in an order that is neither the rising nor the falling order of their names, so that no sorting gives it: three findings, in the order of the file. Faults m07, m08, m24 and m81 must then fail.

### P3, for the backlog

**4. P3. The fallback of the apply has no comment at its place.**
`crates/pero-api/src/stub/change.rs:90` to `95`. Statement: 5.4 (“the error of an apply that fails the check is `CheckReport::refusal()` of the contract: the contract words its frame”); CLAUDE.md, code rules.
The branch cannot be reached (section 6, point 3a), and its shape is the best one inside this crate. Two small things: nothing at the line says why it is out of reach (the reason is one file away, in the doc comment of `State::check`), and its text is the first words of the frame that the contract words, written a second time. A comment at the place is enough.

**5. P3. `folder` returns `Result<String, String>`.**
`crates/pero-api/src/stub/check.rs:72`. Rule: CLAUDE.md, “Errors” (“public signatures have … no `String` as an error”).
The function is private, so the rule is not broken, and the `Err` is the message of a finding, not an error that travels. A reader still meets a `String` in the place of an error. `Result<String, CheckFinding>`, or an enum of two values, would say what it is.

**6. P3. `source_file` of a new version, when the record that it replaces has one.**
`crates/pero-api/src/stub/change.rs:139`. Statement: AP5 (*frozen*: the record of a new version has `source_file: None`).
Fault m51 (the new record keeps the `source_file` of the record that it replaces) passes every test: only unit case 44 seeds such a record (`AXF`), and it applies the accepted bytes. Such a record in an API-managed space comes from a seed only. One more apply in unit case 44, of `YM2B` over `AXF`, would hold it.

**7. P3. “In the place of an earlier one”, when the earlier removed version is the greater.**
`crates/pero-api/src/stub/mod.rs:561`. Statement: DL5 (*shown*).
Fault m79 (the removed version is the greatest, not the last) passes every test. The state is reached only through `Seed::removed` with a number above the version of the record. One delete after `full().removed(sandbox, adhoc-report, 9)` in unit case 45, with the removed version 3 afterwards, would hold it.

**8. P3. Which characters are control characters.**
`crates/pero-api/src/stub/check.rs:81`. Statement: CK3 (2) (*shown*: “it holds a control character (`char::is_control`)”).
Fault m14 (`is_ascii_control`) passes every test: the one control character of `DIRS` is a tab. A directory with U+0085 would tell the two apart, if layer 1 lets such a text through.

**9. P3. One text three times, and two seeds, in the unit tests of the stub.**
`crates/pero-api/src/tests/stub.rs:44`, `55`, `504`; `121`, `674`. Rule: section 6, point 3b.
`ADHOC`, `YM2` and the text inside `FILE` are the same file, and `PORTAL` is a second, smaller `portal-export` beside `YML`. `base()` of 154 and `full()` of this task seed the same roles. The six older tests could move to `full()`; nothing is wrong meanwhile.

**10. P3. For the frozen target, through a specification review, not for the developer.**
`tests/acceptance/tests/api_stub_apply/`: `apply.rs:117` (case 17), `check.rs:211` (case 8), `values.rs:42` (`LISTS`). Statements: AP9, CK2, CK3, all with a *frozen* sentence.
Findings 1 and 2 show three things that the frozen cases cannot tell: no case shows a workflow after it was replaced (AP9 is held for a created one only); `LISTS` cannot tell four of its five lists apart; no text has a hook or a notification with a working directory. The unit cases of findings 1 and 2 close the gap for the stub. A later review of the specification may add a `workflow_show` to case 17 and make the lists of `LISTS` differ. The two gaps that the acceptance test author names stand as written: case 6 and the `/` characters at the end of a source root (unit case 40 holds it: section 6, point 4), and case 2, which nothing that a stub does can fail. Findings 13 to 15 of design review 2 stand too; of finding 14, fault m56 confirms that unit case 45 alone holds “those of the deleted workflow included”.

**11. P3. The sizes that the specification expected.**
`spec.md`, D14 and A13. Rule: CLAUDE.md, “a task fits one pull request that a reviewer can read in one session”.
Expected: about 450 lines of product code, 450 of unit tests, 1 500 of acceptance tests. Built: 540 added lines of product code, 957 of unit tests of the stub, 2 785 of acceptance tests. The change was read in this one session (section 6, point 3b), so nothing is asked of this task; the estimates of the next stub tasks (151, 155) should count on the double for tests.

## 3. The seeded faults

One fault at a time, in place, by the script `target/cr1-156/mutate.py` (not tracked). For each: the tree is clean before; the file is changed; the unit tests of `pero-api` (all 71) and the targets `api_stub_apply` and `api_stub` are built and run, each test binary under an alarm of 300 seconds; the file is put back with `git checkout -- <file>`; `git status --porcelain` is empty before the next. The table is `target/cr1-156/mutants.tsv`, and the logs of every fault are in `target/cr1-156/mut/`. No fault made a test of `api_stub` (154) fail, which is right: none touches what 154 serves.

At the end the tree is clean and equals `b5e000e`.

Caught, 53. “U39” is unit case 39; a number alone is an acceptance case.

| Fault | What it breaks | Caught by |
| --- | --- | --- |
| m01 | CK2: `on_failure` listed before `on_success` | 8 |
| m05 | CK2: the position of an entry counted from 1 | 6, 8, 9, 10, 13; U39 |
| m06 | CK4: the secrets of a hook are not looked at | 10; U39 |
| m09 | CK3 (2): the `/` characters at the end of a root are kept | U40 |
| m10 | CK3 (2): `.` is not relative to the source | U40 |
| m11 | CK3 (2): the parts `.` are kept | U39, U40 |
| m12 | CK3 (2): the empty parts are kept | U40 |
| m13 | CK3 (2): a root of nothing but `/` gives an empty folder | U40 |
| m74 | CK3 (2): a plain directory is looked for under the source root | U39, U40 |
| m75 | CK3 (2): a command without a working directory is relative to the source | 15 cases; 10 unit cases |
| m15 | CK1: the findings of layer 1 in the opposite order | 4, 21 |
| m16 | CK1: a report of layer 1 names two layers | 3, 4, 5, 12, 15 |
| m17, m18, m19 | CK4: only the own variables, secrets, pools of the space count | 11 and at least nine more; U39 and six more |
| m20 | CK4 (2): the findings without a step come last | 10, 12; U39 |
| m21 | CK4 (3): the pool of a command before its secrets | U39 |
| m22 | CK4 (3): the working directory of a command after its secrets | U39 |
| m23 | CK4 (3): only the first missing variable is a finding | U39 |
| m77 | CK4 (3): the findings without a step in the order of the names | U39 |
| m25 | CK6: a file with findings of layer 2 goes on | 9, 10, 11, 12, 15, 22; U39, U40 |
| m26 | CK7: a code is read for a step without a probe | U41 |
| m27 | CK7: the code 0 is a finding | 14 |
| m28 | CK7: only the first probe that fails is a finding | 14; U41 |
| m29, m31 | CK7: a code under another space, under another workflow name | U41 |
| m30 | CK7: the layer `probe` only for a workflow with a probe | 7, 11, 12; U41, U42 |
| m40 | AP1: the text is checked before the space is refused | 20; U43 |
| m58 | AP2: the fallback text in the place of `refusal()` | 9, 21, 22, 38; U39, U48 |
| m82 | AP2: a probe refuses an apply | 13 |
| m42 | AP4: `base_version` not looked at for a workflow that does not exist | 23, 35; U43, U49 |
| m43 | AP4: `base_version` not looked at for the accepted bytes | 23 |
| m57 | AP5: the record of a new version has no source root | 16; U49 |
| m48 | AP5: the removed version is not counted on from | U44, U45 |
| m49 | AP5: the removed version is read while the workflow exists | U45 |
| m50 | AP5: the version after the last one wraps | U44 |
| m62 | AP5: an apply forgets the removed version of its name | U45 |
| m44 | AP6: the accepted bytes are a new version | 18, 19, 24, 27; U44, U49 |
| m45 | AP6: the same file records no new source root | 18, 19; U44, U49 |
| m46 | AP6, AP7: the same file answers with the old source root | 18, 19 |
| m47 | AP6: the source root stays when the request has none | 19 |
| m83 | AP8: an apply that replaces forgets the paused state | 27; U46 |
| m53 | AP8, A16 turned: an apply that creates clears a paused state that was left | U46 |
| m52 | GE4: every apply reads the clock | U49 |
| m67 | GE7: a new workflow gets no definition | 16, 35, 36; U46, U49 |
| m55 | DL1: a delete looks for the workflow before the space is refused | 30; U43 |
| m80 | DL2, GE3: a delete that is `not_found` forgets a paused state without a record | 31 |
| m60 | DL5: a removal records no removed version | U45, U49 |
| m54 | DL6, A6 turned: a delete keeps the paused state | U46 |
| m56 | DL7: a delete forgets the probe codes of its workflow | U45 |
| m63, m66 | SE3, SE4: a code, a removed version, makes its space a space that the seed names | U47 |
| m65 | SE1: a later `probe_exit` does not take the place of the earlier one | 14; U47 |

Not caught, 12.

| Fault | What it breaks | Statement, tag | Ruling |
| --- | --- | --- | --- |
| m61 | A replaced workflow keeps the definition of its old text | GE7 *shown*, AP9 and GE5 *frozen* | P2, finding 1 |
| m02 | The working directory of a hook or a notification is not read | CK3, with a *frozen* sentence | P2, finding 2 |
| m03 | The entries of `on_success` and of `always` under each other’s key | CK2 *frozen* | P2, finding 2 |
| m04 | The entries of `notify.failed` and of `notify.recovered` under each other’s key | CK2 *frozen* | P2, finding 2 |
| m07 | An absolute path is refused before a control character | CK3 (2) *shown* | P2, finding 3 (a) |
| m08 | A part `..` is refused before an absolute path | CK3 (2) *shown* | P2, finding 3 (a) |
| m24 | Only the first missing secret of a command is a finding | CK4 (3) *shown* | P2, finding 3 (b) |
| m81 | The secrets of a command in the falling order of their names, not in the order of the file | CK4 (3) *shown* | P2, finding 3 (b) |
| m51 | A new version keeps the `source_file` of the record that it replaces | AP5 *frozen* | Backlog, finding 6: reached through a seed only |
| m79 | The removed version is the greatest, not the last | DL5 *shown* | Backlog, finding 7: reached through `Seed::removed` only |
| m14 | Only ASCII control characters are refused | CK3 (2) *shown* | Backlog, finding 8 |
| m64 | A removal leaves the definition | GE7 *shown* | No finding: no command can see it, because a list, a show and a pause need the record too, and the next apply of the name puts a new definition in its place. Held by reading |

## 4. Statement by statement

For every statement of section 6 of the specification: the acceptance cases and the unit cases that hold it, the seeded faults that showed it, and what is left open. “U39” is unit case 39; “R58” is case 58, a reading.

### The seed

| Statement | Acceptance | Unit | Faults | Open |
| --- | --- | --- | --- | --- |
| SE1 *frozen* | 14 | U47 | m65 | none |
| SE2 *shown* | | U47 | | none |
| SE3 *shown* | | U47 | m63, m66 | none |
| SE4: the seven checks, *frozen* | the 59 cases of `api_stub` | | | none |
| SE4: a code for a workflow without a record, *frozen* | 13, 14, 15, 32 | U41 | | none |
| SE4: no other check; a file that `check_bytes` refuses, *shown* | | U47, U48 | m63, m66 | none |

### Every command

| Statement | Acceptance | Unit | Faults | Open |
| --- | --- | --- | --- | --- |
| GE1 | 37 | U50 (three tests) | | none |
| GE2 | 1, 2 | | | none. Case 2 cannot fail by anything the stub does (the acceptance test author’s note) |
| GE3 | 1, 2, 20 to 23, 30, 31, 38 | U39, U43, U44, U48 | m80 | none |
| GE4: complete at the first poll | every case 1 to 36 | every unit case of the stub | | none |
| GE4: the clock, read once and for a new version only | 16, 17, 24 (the time that is recorded) | U49 | m52 | none |
| GE5 | 36 | U49 | m67 | finding 1: no test asks a stub and its copy about a replaced workflow |
| GE6 | | R58 (section 5) | | none |
| GE7 | 16, 35, 36 | U46, U49 | m67 caught; m61 not; m64 cannot be seen | finding 1 |

### `workflow_check`

| Statement | Acceptance | Unit | Faults | Open |
| --- | --- | --- | --- | --- |
| CK1 | 3, 4, 5, 12, 15, 21 | U48 | m15, m16 | none |
| CK2: the commands, their order, their keys | 6, 8 | U39 | m01, m05 caught; m03, m04 not | finding 2 |
| CK2: no default notifications, *default* | 8 | | | none |
| CK3 (1): a folder or none, and the finding of `./` without a source root | 6, 8, 9, 10, 13 | U39, U40 | m75 caught; m02 not | finding 2, for the entries |
| CK3 (2): the rules of the text, *shown* | | U39, U40 | m09 to m13, m74 caught; m07, m08, m14 not | finding 3 (a); finding 8 |
| CK4 (1) | 9, 10, 11, 12 | U39 | m06, m17, m18, m19 | none |
| CK4 (2) | 10, 12 | U39 | m20 | none |
| CK4 (3), *shown* | | U39, U40 | m21, m22, m23, m77 caught; m24, m81 not | finding 3 (b) |
| CK5 | 7 (a name that another workflow has) | U42; U39 (a pool that is full) | | none |
| CK6 | 9, 10, 12, 15 | U39 | m25 | none |
| CK7 | 6, 7, 13, 14, 32 | U41 | m26 to m31 | none |
| CK8 | 7, 10 | | | none |
| CK9 | 3 to 15 | U39 to U41 | | none |
| CK10 | 3, 4, 5, 7, 12 | | | none |

### `workflow_apply`

| Statement | Acceptance | Unit | Faults | Open |
| --- | --- | --- | --- | --- |
| AP1 | 20, 38 | U43 (the text) | m40 | none |
| AP2 | 9, 13, 21, 22, 38 | U39, U48 | m25, m58, m82 | none |
| AP3 | 16, 25 | | | none |
| AP4 | 23, 24, 35 | U43 (the texts), U49 | m42, m43 | none |
| AP5: the record and its version, *frozen* | 16, 17, 24, 25, 26 | U49 | m57 caught; m51 not | finding 6 |
| AP5: the removed version, and no successor, *shown* | | U44, U45 | m48, m49, m50, m62 | none |
| AP6 | 18, 19, 24, 27 | U44 (`source_file`), U49 | m44 to m47 | none |
| AP7 | 16 to 19, 24, 26, 35 | U45 | m46 | none |
| AP8: nothing else changes, *frozen* | 25, 27 | U46 | m83 | none |
| AP8: a paused state that was left, *shown* | | U46 | m53 | none |
| AP9 | 16, for a workflow that was created | | m67 caught; m61 not | finding 1 |
| AP10 | 16, 25 | by reading: no audit trail | | none |

### `workflow_delete`

| Statement | Acceptance | Unit | Faults | Open |
| --- | --- | --- | --- | --- |
| DL1 | 30 | U43 (the text) | m55 | none |
| DL2 | 29, 31, 38 | U43 (the text) | m80 | none |
| DL3 | 28, 32, 34, 37 | U49 | | none |
| DL4 | 29, 35 | U45 | | none |
| DL5 *shown* | | U45, U49 | m60 caught; m79 not | finding 7 |
| DL6 *shown* | | U46 | m54 | none |
| DL7 | 28, 32 | U45 (the codes of the deleted workflow) | m56, by U45 alone | none here: design review 2, finding 14 |
| DL8 | 33 | U48 | | none |

### Section 8

| Statement | Held by | Open |
| --- | --- | --- |
| UT1 | R60: the 17 waits on `Client::post`, `Client::call` and `cli::run` (10 in `tests.rs`, 7 in `tests/server.rs`) are all inside `bounded`, each with its text; `tests/limits.rs` and `tests/socket.rs` have none. `bounded` and `MAX_PASSES` are unchanged | none |
| UT2 | U51 and R60: the four tests call `skipped_for_root` before anything else; the helper writes with `writeln!` to `std::io::stderr()` and panics when the write fails | the skip itself was not seen: nothing ran as the user id 0 |
| UT3 | Case 57 | none |
| UT4 | R60: the unit cases of the task call `Commands::dispatch`, polled once, and open no socket | none |

## 5. The cases of kind C and R

- **53 (C).** `scripts/check.sh`: passes (section 1).
- **54 (C).** `git diff --stat main...HEAD -- tests/acceptance` names the nine files of `tests/acceptance/tests/api_stub_apply/` and no other. The second command, over the manifests, the lock file and the other crates, prints nothing.
- **55 (C).** `crates/pero-api/src/lib.rs:15` is `pub mod stub;` with no `cfg` above it; `crates/pero-api/Cargo.toml` has no `[features]`; the `grep` for `stub::` finds nothing; `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`, and the count for `pero_api6server` is 816.
- **56 (C).** The `grep` for the three texts of `pero_access` in the stub finds nothing.
- **57 (C).** The `grep` for `eprintln!`, `println!` and `dbg!` finds nothing; `grep -c "stderr()" crates/pero-api/src/tests.rs` prints `1`; the `grep` over `tests/*.rs` finds nothing.
- **58 (R).** Read, and it holds. The module names no `spawn`, `std::thread`, `std::process`, `std::fs`, `std::env`, `std::net` and no socket. The time is read in two places, both `self.inner.clock.now()`: the pause of 154 and the apply that records a new version (`change.rs:135`). Every `.await` of the module is the one on `admit`, before the lock is taken, so no guard lives across one. The apply builds the record and the answer before `put` or `follow`, and the delete builds the answer before `remove`. `State::put` adds or replaces the three together and `State::remove` removes them. `pero_workflow::check_bytes` is called in one place (`check.rs:132`), on the text of a request; `Stub::new` calls `parse` (`mod.rs:414`); the module calls nothing else of `pero-workflow`.
- **59 (R).** Read as said at the top. No text of 5.4 is a literal in the target, except its fifth row inside `support::no_workflow`, which is used for `workflow_show`, `workflow_pause` and `workflow_resume` (cases 6, 16, 29) and never for a delete. Two answers of the stub are compared in cases 7 and 10 (016, B26), 9, 21 and 22 (016, B29), 28 (commands of 154 before and after a delete) and 36 (154, V4), and nowhere else; case 11 relates a report to three answers of commands of 154 under 016, B37, B42 and B43, which design review 2, finding 13 names as a wording matter and which is no finding against the code. No test asserts a version after a delete, and a whole snapshot is compared only after an error, after a check and after an apply that changed nothing. No text that a test expects to pass layer 1 has a `timezone`. No `#[path]`. `APPS_ROOT` and `Seed::removed` are `pub(crate)`, and `removed` is compiled for tests only, as 5.2 allows.
- **60 (R).** Holds: the row of UT1, UT2 and UT4 above.
- **61 (R).** Holds. Every text of 5.4 is written once in the module. The five texts of a working directory are, character for character, those of `pero_config::WorkdirError` today, and the texts of a base version and of the last version those of `pero_state::ChangeWorkflowError`; I compared them by a script.

## 6. The points that the main session asked about

1. **Frozen, shown, default.** The code does what the frozen statements and the shown model say. The acceptance target holds no shown statement (case 59). What the unit tests leave of the model is findings 1 to 3 and 6 to 8.
2. **Cases C and R.** Section 5: all hold.
3. **The three things that the developer names.**
   - (a) The fallback `invalid` message (`change.rs:90`). It is out of reach: `State::check` returns `Err` in two places. In layer 1 the report has `FileError::findings()`, which is one finding for `Read` and one for every fault of `Invalid`, and `check_bytes` builds `Invalid` only when the list of faults is not empty (`crates/pero-workflow/src/check.rs:21`). In layer 2 it returns `Err` only when `report.passed()` is false, which is “`findings` is not empty”. So `refusal()` is `Some` each time. Fault m58, which puts the fallback in the place of every refusal, fails six tests (cases 9, 21, 22 and 38, unit cases 39 and 48), so the real refusal is what the tests see. Its text, `the workflow file fails the preflight check`, is no text of 5.4, and it differs from every frame that `refusal()` writes, which goes on with `, finding 1 of N: …`; its code is the one of 5.5 for the row. A cleaner shape does not exist inside this crate: the type of `pero_workflow` allows an empty `Invalid`, so one branch for “an error with no finding” stays wherever the match is put, and `expect` and `unreachable!` are not allowed. Finding 4 asks for a comment only.
   - (b) The size. The pull request still fits one review: this session read it. The unit tests do not repeat the acceptance tests without need: unit case 49 goes over the commands of cases 16, 17, 18 and 28 because it compares the whole snapshot, which F4 forbids to a case of kind A, and unit case 43 goes over cases 20 and 30 because it holds the text. The 14 values are written a second time because a unit test cannot name a file of the acceptance crate. What does repeat is finding 9.
   - (c) `tests/limits.rs` has no call of `Client::post`, `Client::call` or `cli::run`. Leaving it alone is right, and section 10 does not list it.
4. **The two gaps of the acceptance test author.** Unit case 40 really holds the first: fault m09 (the `/` characters at the end of a root are kept) fails unit case 40 and no other test, of 71 and 38. The second, case 2, stands as a note.
5. **The paused state.** The code does what the specification says today, and each half costs what the design claims. A6: one line, `change.rs:175` (`state.seed.paused.remove(&key);`); without it (fault m54) exactly one test fails, unit case 46. A16: one statement under one condition before `change.rs:143`; with it (fault m53) exactly one test fails, the same unit case 46. No acceptance case fails for either. Both halves are in one unit test, so turning either changes that one test.
6. **Seeded faults.** Section 3, and the table of section 4.
7. **What closes each blocking finding.** In each finding, and together in section 7.

## 7. What closes this review

Iteration 1 of at most 5. Everything is in `crates/pero-api/src/tests/stub.rs`; the product code and `tests/acceptance/` stay as they are.

| Finding | What to add | Faults that must then fail |
| --- | --- | --- |
| 1 | After an apply that replaces a workflow: `workflow_show` gives the new `yaml` with the `definition` that `parse` reads from it, and the stub made from the snapshot gives the same bytes | m61 |
| 2 | One unit case with a text whose five lists can be told apart and whose hooks and notifications name working directories, plain and under the source: the whole `commands` with a source root, `commands` and `findings` without one | m02, m03, m04 |
| 3 (a) | Three directories with two faults each in unit case 40 | m07, m08 |
| 3 (b) | A command with three secrets that the space does not have, in an order that is neither the rising nor the falling order of their names | m24, m81 |

The reviewer of iteration 2 runs these eight faults again with `python3 target/cr1-156/mutate.py m61 m02 m03 m04 m07 m08 m24 m81`, if `target/` is still there; the script holds every fault as a pair of texts. Findings 4 to 11 do not block.

## 8. Leftovers

Scratch of this review, under `target/cr1-156/` in the worktree, 2.4 MB, ignored by git and not removed, because no session runs `rm`; `cargo clean` in the worktree removes it with the rest of `target/`: `check.log`, `clippy-linux.log`, `base-unit.log`, `base-acc.log`, `final-unit.log`, `final-acc.log`, `diff-mod.txt`, `diff-tests-small.txt`, `mutate.py`, `mutants.tsv`, `mutants-run-1.txt` to `mutants-run-3.txt`, and `mut/` with the logs of every fault.

No process was signalled and none is left (`pgrep` for the test binaries finds none). Nothing was pushed, main was not merged, and no file but this one differs from `b5e000e`.
