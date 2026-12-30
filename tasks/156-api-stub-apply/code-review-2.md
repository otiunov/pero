Verdict: approved

# 156-api-stub-apply: code review 2

Reviewed: the branch `task/156-api-stub-apply` at `a62bd1d`, two commits on the `770828d` of review 1: `c6bc27d` (tests, and one comment in the product code) and `a62bd1d` (notes). I read `git diff 770828d a62bd1d` whole: `crates/pero-api/src/tests/stub.rs` (+289, −2), `crates/pero-api/src/stub/change.rs` (+3, a comment), and the section “Development 2” of `notes.md`. I read the new and the changed unit tests in their place, and again `stub/check.rs`, `stub/change.rs` and the parts of `stub/mod.rs` that keep the definitions. The acceptance target is unchanged since `707361d` and was not read again.

In short. The three P2 of review 1 are closed, and each by a test that holds its statement, not only the fault that I had seeded: I ran my eight faults again, then twelve new ones against the new tests. No P0, no P1 and no P2 is open. Six P3 stay for the backlog: four of review 1 that were not taken (5, 9, 10, 11) and two new ones (12, 13). The product code does what it did at `b5e000e`: nothing but a comment changed.

## 1. What ran

All in the task worktree, on macOS (arm64), as the user id 502. Logs are under `target/cr2-156/`.

| What | Result |
| --- | --- |
| `scripts/check.sh` on the clean tree at `a62bd1d` | exit 0, “all checks passed”. 60 lines `test result`, 2 655 tests passed, 0 failed, 0 ignored. `pero-api` unit tests 74; `api_stub_apply` 38; `api_stub` 59; `api_server` 48 (`check.log`) |
| `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 (`clippy-linux.log`). A lint for the Linux target only: nothing ran on Linux |
| The 65 faults of review 1, one at a time, the same texts (section 3) | 64 caught, 1 not caught (m64). Every fault applied and built; none fails a test of `api_stub` (154) |
| 12 new faults against the new tests (section 4) | 9 caught, 2 not caught (v32, v51), and one that is no fault and fails a test (v52) |
| Cases 54 to 57 of `test-cases.md` | as the cases say: the nine files of `api_stub_apply` and no other under `tests/acceptance`; no manifest and no lock file changed; `pub mod stub;` without a `cfg`, no `[features]`, no `stub::` outside; `pero_api4stub` 0 times and `pero_api6server` 816 times in `target/debug/pero`; the greps of 56 and 57 find nothing, and `stderr()` stands once |
| After the last fault: `git status --porcelain`, `git diff --stat a62bd1d` | both empty: the tree is `a62bd1d` |
| After the last fault: the unit tests of `pero-api`, and `api_stub_apply`, `api_stub`, `api_server` | 74, 38, 59 and 48 passed (`final-unit.log`, `final-acc.log`). No test process is left |

The freeze: `git diff --exit-code 707361d HEAD -- tests/acceptance` gives no difference.

What the developer reports, checked: the counts of `scripts/check.sh` are as reported; the lint for the Linux target is green; each of the eight faults is caught by exactly the unit test that the notes name, and by no acceptance test; eleven of my twelve are caught and m64 is not; nothing outside `crates/pero-api/src/tests/stub.rs`, the comment in `stub/change.rs` and `notes.md` changed.

Not run, and so not counted as passed: anything on Linux; anything as the user id 0; the measurement of the passes of case 52 (no wait was added or changed since review 1); case 62, which is the integration tester’s.

## 2. The findings of review 1

| Finding of review 1 | Now | By what |
| --- | --- | --- |
| 1, P2: the definition of a replaced workflow (GE7, AP9, GE5) | Closed | Unit case 49 (`tests/stub.rs:1543`): `workflow_show` after a replacement and after a second one, and the bytes of the list and of every show against the stub made from the snapshot, after each of the four commands |
| 2, P2: the entries of hooks and notifications (CK2, CK3) | Closed | `the_entries_of_the_five_lists_have_their_own_keys_and_their_own_folders` (`tests/stub.rs:1008`) |
| 3 (a), P2: the order of the refusals of a working directory (CK3 (2)) | Closed | Unit case 40 with the text `TWICE` (`tests/stub.rs:962`). One corner beside it is new finding 12, P3 |
| 3 (b), P2: several missing secrets of one command (CK4 (3)) | Closed | `every_missing_secret_of_a_command_is_a_finding_in_the_order_of_the_file` (`tests/stub.rs:1093`) |
| 4, P3: no comment at the fallback of the apply | Closed | `stub/change.rs:89` to `91`. The comment says what is true: `State::check` gives `Err` in two places, both with a finding |
| 5, P3: `folder` returns `Result<String, String>` | Open, P3, backlog | Not taken |
| 6, P3: `source_file` of a new version over a record that has one (AP5) | Closed | Unit case 44 (`tests/stub.rs:1327`); fault m51 fails |
| 7, P3: the removed version is the last, not the greatest (DL5) | Closed | Unit case 45 (`tests/stub.rs:1389`); fault m79 fails |
| 8, P3: `char::is_control`, not the ASCII ones only (CK3 (2)) | Closed | Step `n` of `TWICE`, with U+0085; fault m14 fails |
| 9, P3: one text three times, two seeds | Open, P3, backlog | Not taken |
| 10, P3: for a specification review of the frozen target | Open, P3, backlog | Not taken, and not the developer’s to take. Add to it: the three new unit tests have no case number in `test-cases.md` |
| 11, P3: the estimates of the size | Open, P3, backlog | The numbers are now: product code +547 and −21 lines in four files, unit tests +1 398 and −94 in four files (of them `tests/stub.rs` +1 242), acceptance 2 785, against 450, 450 and 1 500 of the specification. The growth of this round is what review 1 asked for, and the change was still read in one session |

## 3. The eight faults, run again

My script of review 1, the same texts, on the committed tree; only the folder of the logs differs (`target/cr2-156/mutate2.py` reads `target/cr1-156/mutate.py`). One fault at a time, the file put back with `git checkout`, the tree clean before and after each.

| Fault | Statement | The test that fails | Acceptance tests |
| --- | --- | --- | --- |
| m61: a replaced workflow keeps the definition of its old text | GE7, AP9 | `a_command_changes_what_its_statement_says_and_reads_the_clock_for_a_new_version_only` (unit case 49) | none fails |
| m02: the working directory of a hook or a notification is not read | CK3 | `the_entries_of_the_five_lists_have_their_own_keys_and_their_own_folders` | none fails |
| m03: the entries of `on_success` and of `always` under each other’s key | CK2 | the same | none fails |
| m04: the same for `notify.failed` and `notify.recovered` | CK2 | the same | none fails |
| m07: an absolute path is refused before a control character | CK3 (2) | `the_folder_of_a_working_directory_is_made_from_its_text` (unit case 40) | none fails |
| m08: a part `..` is refused before an absolute path | CK3 (2) | the same | none fails |
| m24: only the first missing secret of a command is a finding | CK4 (3) | `every_missing_secret_of_a_command_is_a_finding_in_the_order_of_the_file` | none fails |
| m81: the secrets of a command in the falling order of their names | CK4 (3) | the same | none fails |

Each fails one unit test and no other. The other four of my twelve: m51 fails unit case 44, m79 unit case 45, m14 unit case 40, and m64 fails nothing (section 5). The other 53 were caught in review 1 and are caught now. The round took away one assertion, the comparison of the names of the list in the helper `copied` of unit case 49, and put the comparison of the bytes of the list in its place, which holds more.

## 4. The new tests themselves

The question was whether a test holds its statement or only the fault that was seeded. I answered it twice: by reading what each test compares, and by seeding faults that review 1 did not have.

| New fault | Result |
| --- | --- |
| v12: a replaced workflow keeps its old definition when the new version is odd (so the first replacement of unit case 49 is right and the second is not) | caught by unit case 49 |
| v21: the entries of `on_failure` and of `notify.failed` under each other’s key | caught by the new test of the lists, and by unit case 39, the new test of the secrets and the acceptance cases 6, 8, 9, 10 and 13 |
| v22: the working directory of a notification is not read, that of a hook is | caught by the new test of the lists |
| v24: the working directory of a hook is not read, that of a notification is | caught by the new test of the lists |
| v23: the entries of a list are counted from its end | caught by the new test of the lists |
| v31: a part `..` is refused before a control character and an absolute path | caught by unit case 40 |
| v34: a control character is refused after the question of the source root | caught by unit case 40 |
| v32: a part `..` is refused after the question of the source root | not caught: finding 12 |
| v41: the secrets of a command in the rising order of their names | caught by the new test of the secrets |
| v42: the secrets of a command are looked at up to the first one that the space has | caught by the new test of the secrets, unit case 39 and the acceptance case 10 |
| v51: the check reads an environment variable, through `use std::{env};` | not caught: finding 13 |
| v52: no fault, a comment in `stub/check.rs` that holds the word “spawned” | fails the search of the source: finding 13 |

Test by test:

- **Unit case 49, finding 1.** It asserts the sentence of AP9 itself: after an apply, `workflow_show` has the text of the request and the JSON of what `pero_workflow::parse` reads from that text, for a workflow that was created, replaced, and replaced again, with `assert_ne!` on the two definitions so that the comparison cannot pass by two equal values. The helper `copied` holds GE5 for the definition whatever the command was: the stub and the stub made from its snapshot give the same bytes for the list and for every show, and the second reads its definitions from the texts. This is the statement, not the fault.
- **The test of the five lists, finding 2.** The lists of `HOOKS` have one, two, three, four and five entries, each kind of list has a plain working directory and one under the source, and the test compares the whole `commands` with a source root and the whole `commands` and `findings` without one. So any two lists that change places, a list read from its end and a working directory that is not read in any one list fail it. Two entries of one list that are alike (the second and the third of `notify.failed`) could change places unseen; no single fault of this code does that.
- **`TWICE` in unit case 40, finding 3 (a).** It has all three pairs of the three refusals that can meet (a control character with a leading `/`, a leading `/` with a part `..`, a control character with a part `..`), a control character that is not an ASCII one, and a control character in a directory under the source, with and without a source root. The order of the four refusals is held whole. What it does not hold is in finding 12.
- **The test of the secrets, finding 3 (b).** A step and a hook, each with three secrets that the space does not have and one that it has between them, in an order that no sorting gives; the whole `findings` is compared. It holds “one finding for every such name” and “in the order of the file” for a step and for an entry.

None of the new tests depends on the machine:

- **The time zone database.** No text of the unit tests names `timezone`; `TWICE`, `HOOKS` and `SECRETS` have no schedule at all. By GE6, layer 1 then reads nothing but the text. Each new text is first shown to pass `check_bytes` without a finding.
- **Time.** Every stub has a `ManualClock`. In unit case 49 the stub stands at `t(100)` and its copy at `t0()`, and their answers are compared byte for byte, so no answer holds the time of the clock.
- **The order of a map.** Every comparison is of a list in the order of the report (`commands`, `findings`), of a JSON value, or of bytes that `serde` writes from structs and `BTreeMap`. The expected lists are written by hand.
- **Files.** The search of the source takes the three files with `include_str!`, when the test is compiled. No new test reads or writes a file when it runs.

## 5. Fault m64: a removal that leaves the definition

I agree with the developer: no command can see it. `stub/mod.rs` reads the map of the definitions in two places, `State::summary` (line 577) and the handler of `workflow_show` (line 788), and both ask for the record of the same key first; `workflow_list` walks the records; a pause and a resume look for the record; an apply reads the records only, and `State::put` writes the definition of the new text over whatever the key had (line 549); `snapshot()` gives the seed, which holds no definition; and a stub made from a snapshot reads its definitions from the texts. So with m64 every answer and every snapshot is the same, and the only difference is one value that a test double keeps in memory until the name is applied again.

Level: no finding against the code or the tests. A unit test could hold it only through a way into the private map that exists for the test alone, and that would be product code written for an effect that nobody can observe.

For the backlog, a matter of wording for a later specification review, and nothing to do now: the first sentence of GE7 (“added, replaced and removed together”, *shown*) and the words “and the definition” of DL3 (*frozen*) say more than any test of either kind can show. What can be shown is already said and held: DL4 (after a delete no command finds the workflow, and an apply of the name creates it) and AP9 with GE5 (a workflow that is shown has the definition of its text). A rewording would say that the definition of a name without a record is never read, and leave “removed together” as the way the stub does it, held by reading `State::remove` (case 58).

## 6. New findings

Both P3, for the backlog.

**12. P3. A part `..` in a directory under the source, without a source root.**
`crates/pero-api/src/stub/check.rs:91` to `105`; `crates/pero-api/src/tests/stub.rs:550` (`TWICE`). Statement: CK3 (2) (*shown*: the text “is refused … when the first of these holds … Otherwise it is relative to the source …”, and “the finding of a command without a folder has the message of 5.4 for the rule that applied”).
Fault v32 moves the refusal of a part `..` behind the question of the source root, and every test passes: for `./a/../b` in a request without a source root the stub would then say that the workflow has no source root, where the model says that the text holds the part `..`. The command has no folder and one finding either way, so the frozen half of CK3 is not touched; only the choice between two *shown* messages for a text that is wrong twice. The same order for a control character is held (step `o` of `TWICE`; fault v34 fails).
It is of the same kind as finding 3 (a) of review 1 and much smaller: that one was a sentence without any unit case, this is one corner that the five directories of `TWICE` leave beside them. I level it as review 1 levelled its like (findings 6 to 8).
Closes it: one more step in `TWICE` with `workdir: ./a/../b`: with and without a source root it has no folder and the finding `the working directory "./a/../b" holds the path component ".."`.

**13. P3. The search of the source is a tripwire for some spellings, and trips over comments.**
`crates/pero-api/src/tests/stub.rs:1127` to `1171` (`the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock`). Statement: GE6 (*frozen*, “by the checks C and R of the test cases”); case 58 of `test-cases.md` (kind R).
It is not a flaw that makes the test wrong today: it reads no file when it runs, depends on nothing of the machine, and names the file and the word when it fails. Its own comment and the notes say what it is: it holds what the module names, not what it calls, and the reading of case 58 stays the check of GE6. Three things make it weaker and more brittle than it looks:

- It searches the comments too, and for bare words: `spawn`, `tokio`, `jiff`, `Zone`, `Instant`. Fault v52, which is no fault, shows it: the comment “No probe is spawned: the seed says how it ends.” fails the test. A doc comment that says what the stub does not do, or a type of the contracts whose name holds `Zone`, will do the same.
- It does not see a read that is spelled otherwise. Fault v51 reads `TZDIR` with `use std::{env};` and `env::var_os`, and the test passes, as does `scripts/check.sh`, whose linter forbids the time of the system but not the environment. So GE6 is held by the reading, as before; the reading was done in review 1 and stands, because the product code changed by a comment only.
- The two counts of `.await` (12 and 11) change with every command that a later task takes out of `not_served!`. That is on purpose, and the notes say so; two tasks that do it at the same time will each write the same new number, the merge will take it without a conflict, and the number will be wrong by one.

For the backlog, whichever the next task that touches the stub prefers: search the code without its comment lines, and compare the two counts with each other (every `.await` but the one inside `admit` is the line of `admit`) in the place of two fixed numbers; or take the test out and leave GE6 to case 58.

## 7. What remains

Nothing that blocks. Open, all P3, for the backlog:

- 5: `folder` returns `Result<String, String>` (`stub/check.rs:72`; CLAUDE.md, “Errors”).
- 9: one text under three names, two seeds, in the unit tests.
- 10: for a specification review of the frozen acceptance target: no case shows a replaced workflow, `LISTS` cannot tell four of its lists apart, no hook there names a working directory, the two gaps that the acceptance test author names, findings 13 to 15 of design review 2; and the three new unit tests want case numbers in `test-cases.md`.
- 11: the estimates of the size.
- 12: `./a/../b` without a source root (one step in `TWICE`).
- 13: the search of the source (comments, spellings, fixed counts).
- A matter of wording, not a finding: GE7 and DL3 name the definition where no test can see it (section 5).

The points of review 1 that had no finding stand as they were, because the product code is the same: the fallback of the apply is out of reach, A6 and A16 each cost one line and one unit case to turn (faults m54 and m53 fail unit case 46 and nothing else), unit case 40 holds the path rule that acceptance case 6 cannot (fault m09 fails it alone), and cases 58 to 61 hold by reading.

## 8. Left behind

The tree is `a62bd1d` and this file. No source file, test, specification or note of another role was changed; every seeded fault was put back with `git checkout`, and `git status --porcelain` was empty after each and at the end. No process was signalled and none is left. Nothing was pushed, and main was not merged.

Scratch of this review, ignored by git and not removed, because no session runs `rm`; `cargo clean` in the worktree removes it with the rest of `target/`: `target/cr2-156/` (`mutate2.py`, `mutants.tsv`, `mutants-run-1.txt` to `mutants-run-5.txt`, `mut/`, `check.log`, `check-results.txt`, `clippy-linux.log`, `final-unit.log`, `final-acc.log`, `nm-pero.txt`, `diff-code.txt`, `diff-notes.txt`, `cases-54-61.txt`, `spec-statements.txt`). The scratch of review 1 is still in `target/cr1-156/`.
