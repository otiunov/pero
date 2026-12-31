Verdict: approved

# 032-contracts-run-source-root: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 032-contracts-run-source-root` of `docs/open-questions.md`, at `5e552c7`, on main `40cd2fb`. Read with them: the concept (“Spaces and sources”, “API and MCP”, “Run folder”, “State files”, “Rerun from a step”, “Parameters, context and variables”, “Workflow definition”), `docs/later.md`, the specifications of 012, 110 and 151, and, read-only, the specification of 200 (section 11.2, R5, R11, W2) with its design reviews 1 and 2.

No P0, P1 or P2 finding. Six P3 findings for the backlog (section 10). Two entries are for the person (section 11); neither blocks the task.

The design was rebuilt from its text in a scratch copy of main `40cd2fb` and run (section 12). Every number of the specification that I measured is the number the specification gives.

## 1. The frame of section 11.2 of 200

**Met as written, row by row. 200 does not go back.**

| Row of 11.2 | This design | Checked |
| --- | --- | --- |
| The name `source_root`, an `Option<String>` left out when absent, no base type | D2, section 4.1, W1 | Built: a context with `None` gives the 753 bytes of E1 and the 449 bytes of C3 of 012 |
| The value is the text of the record, unchanged, whatever its characters | D4, M1, R4, W3 | Built: the ten texts of R4 and T3 (tab, line feed, escape, U+202E, letters outside ASCII) read and write back as they are |
| Absent never means “look at the current record” | M2, M4, and the comment of the member | Read. The comment says it in the type itself, so 203 and 212 meet it where they read the member |
| Written once, at `create_run` | D1, section 4.3, P1 | Built through `FileStore`: `context.json` is `to_json` of the context; the store interface has no second writer of a context |
| Never changes | M3, P2 | Built: `write_run_state` leaves the bytes of `context.json`; a second store value over the same root reads the same context |
| Read by the engine at every start of an attempt, and by 203 and 212 through the store | M4, P2 | Built: `run_context` answers without owning the run (110, Q2) |
| The place is the run context or the run state | The run context (D1) | Inside the frame; it is the place 200 prefers and its design review 2 agrees with |
| No change of `format`, of `NewRun`, of a store method, of `RunSummary` or of an answer | D5, D8, D10, V1, V2 | Built: no line of product code of `pero-state` and none of `src/api/` changes; the answer of `run_show` keeps its 575 bytes |

R5 (the copy when the run is created), R11 and W2 (the root of the run at every start of an attempt, and the refusal of a `./` directory without one) of 200 need nothing that this design does not give, and nothing in another form. Case 96 of 200, written for the run state, does not arise.

The designer’s remark on the pointer paragraph of 11.2 is right: `crates/pero/src/engine.rs` holds no literal of `RunContext`; the two sites of the crate `pero` are `backend.rs` and `tests.rs`.

## 2. The place (assumption A1)

**The run context stands as an assumption. It contradicts neither the concept nor a design rule.**

- The concept’s list of the context file (“id, workflow version, scheduled time, …, and parameters with overrides”) is not closed: 012, S15 already added the hash and the space variables. One more fact of the start is an addition of the same kind, recorded as A1, which is what `CLAUDE.md`, “Source of truth” asks.
- “Only the daemon knows the file layout” speaks of the clients of the API. The member is a path of a source, not of the data root, and no answer of the API carries it (V1).
- “Secret values never appear in … state files”: a clone path is no value of the secret provider.
- **The run state would hide nothing.** A step whose working directory starts with `./` runs inside the root; the step state holds the resolved path; a step runs as the daemon’s user (the concept’s known limitation) and finds the run state next to the context file. So “a step would not see it” is no gain of the other place.
- **The later waves are touched the same way by either place.** “Take over run” passes the state of a run with host paths in it already (`Invocation::workdir`); the archive lists what it keeps and does not keep the root; a Kubernetes step shares no storage with the daemon and reads no context file at all. For containers see finding 2: the wording, not the place, is what could become a commitment.
- **The price of the run state** is real: every writer of the run state must carry the member (three writes of 200, 204, 203, the stub engine until 300), a writer that builds the state anew drops it silently, and the same search for `RunState` has 47 hits in 22 files.

What stands without the person: the member, its name, form and meaning (M1 to M4), and the run context as its place. 200 may go to step 2a after the merge.

## 3. The format version (assumption A2)

**The sentence of S2 of 012 (text of 019) is rightly applied.** Its three conditions hold and were checked: main holds no `tasks/300-assembly/spec.md` (`git cat-file -e` fails at `40cd2fb`); the member is optional; every older context reads as the same value and is written back byte for byte (built: E1 and C3 both ways).

The reasoning of 024, section 7 does not carry over by itself, because a step reads this file. The specification sees that and gives three reasons of its own (section 7): no user has such a file before 300, a program that takes members by name reads what it read, and from 300 on an addition raises `format`. They are sound. The losing row, an older build that meets a context with the member, was measured with the unchanged types of main: `ReadError::Invalid`, kind `run context`, source “unknown field `source_root`, expected one of …”, also for `null`; a context without the member reads and is written back in the same bytes.

What the design says to a step author: nothing binding, and it says so. See finding 4.

## 4. The sites

**Complete, and each changed in the smallest way.**

- The search of section 9.4 on main `40cd2fb`: 41 hits in 21 files, as stated: nineteen complete literals, two literals with `..`, the declaration, nineteen signatures.
- With only the member added, the compiler refuses the workspace; with the nineteen lines `source_root: None,` it builds without a warning. Nine are in `crates/` (two of product code, `pero-api/src/stub/runs.rs` and `pero/src/backend.rs`; seven in unit tests of `pero-contracts`, `pero-api`, `pero-state` (four) and `pero`) and ten in the nine frozen files. Every file, line number and text of sections 9.1 and 11 is the one I found.
- The whole workspace with the nineteen lines: 3 929 tests, 3 928 passed, one failed: `schemas::case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1` of 012. With line 1 of section 9.1 (`[]` becomes `["source_root"]`, line 73 of `contracts_state/examples.rs`) every test passes; `contracts_state` has its 50. The list `OPTIONAL` of that file is read by case 44 only, so one expected value changes and no other.
- The numbers of section 9.3 per target and per crate are those I counted.
- The standing approval of section 9.4, the same one line for a complete literal that appears before the merge, is bounded (it covers no second expected value and no other failing test) and is accepted.

**030 and 032 can merge in either order.** 030 is now at `6064e3f` with development code; section 9.4 still names `04d56f5` (finding 5). Its 29 files share no code file, no test file and no specification with the files of sections 9.1 and 11; the search has the same 41 hits there. The one shared file is `docs/open-questions.md`, where 030 appends at the end and 032 stands after the section of 024: the trial merge is clean. The same holds for 200 (`e8d493b`) and for 028, which has gained a design commit (`817278f`) that touches its task folder and `docs/open-questions.md` only.

## 5. The stubs write `None`

Right. The stub backend of `crates/pero` reads the workflow file from the folder of the space, takes steps with `id`, `run` and `timeout` only and knows no accepted record: `None` is the only value it has. `RunSeed::new` takes no record, and no answer of the API carries the member, so a setter could be seen by no client test. The frozen targets of 020 (`skeleton`, 43), 151 (`api_stub_runs`, 40) and 158 (`api_stub_log`, 42) pass unchanged with the two lines. M6 says plainly what absence means until 300. Declining the setter follows the ruling of 024 design review 1, section 4.

## 6. The amendments T1 to T5

Each old text and each anchor is in `tasks/012-contracts-state/spec.md` of main exactly once, character for character: line 7 is the paragraph of 024 with an empty line on each side (T1); the row S15 at line 59 (T2); line 308 with the closing brace of `RunContext` after it (T3); the closing fence at line 318 and `### 5.5 Step` at line 320 (T4); the row of `RunContext` in D1 at line 693 (T5). The five comment lines of T3 are those of section 4.1. The new texts agree with the rest of 012: S2 of its schemas then says what S1 of this specification says, and the examples E1, C2 and C3 stay. The edits were not applied to a copy.

## 7. The test plan

**Exact enough.** I wrote a probe of cases 1 to 33 from `spec.md` and `test-cases.md` alone, taking every text from their fenced blocks, and it passed on the prototype: every byte count (753, 449, 546, 802, 652, 589, 488, 514, 615, 468, 465, 530, 575), the order of the members, `null`, the nine wrong values, the lone surrogate and the byte that is not UTF-8, the duplicates, the six near names, the 801 prefixes, the 200 000 brackets, the round trips, the schema (fourteen required, fifteen properties, the validator of case 26, the sixteen texts of case 27), and the four cases through `FileStore`. One wording had to be guessed (finding 5).

Every behaviour statement has a case, failures included. M1 to M5 have none here and rightly: no code of this task carries them, and 200 owns their tests. F3 has no acceptance case for a stated reason (a reader from before the task cannot be built in this workspace); I repeated its measurement.

**Cases 30 to 33 belong in this target.** They are the proof of the rows “written once”, “read through the store” and “no change of `pero-state`” of 11.2. They bind `pero-state` to nothing that 110 does not already state (D3, N3, Q2, Q3): the bytes of `context.json` are `to_json` of the context, `run_context` returns it whole and without ownership, and `write_run_state` does not touch it. See finding 6.

“A case that cannot run where it must run fails; a case of kind C or R that cannot be carried out is reported as `did not run` and counts as failed” is in the test cases.

## 8. The notes for other tasks

Right and complete for 200, 212, 300, 303, 304, 151, 158, 159, the clients and `pero-state`, with one exception: the note on a rerun (finding 1). 203 is the right owner of building and testing which root a rerun gets.

## 9. Size and speed

One small pull request. Nothing in the design that I can see would send it back from code review or integration. Three things to watch, none a flaw of the design:

- Between step 2a and development the acceptance crate does not compile on this branch (section 9.5); that is expected.
- Whoever updates the branch with main repeats the search of section 9.4. If 030 merges first, the number of unit tests of `pero-contracts` is no longer 164; case 43 anchors it to `40cd2fb`.
- `scripts/check.sh` as a whole and Linux were run by neither the designer nor me.

## 10. Findings

All P3. None blocks.

1. **P3. The note on a rerun says the contract allows both roots; with the concept it allows one.** Section 14, “203 … and 212”, third point (“this contract allows both”), and section 1, “Which root a rerun gets”, against M1, D7 and the comment of the member in 4.1 (“the accepted workflow record that the run was created from”) and the concept, “Rerun from a step” (“The daemon creates a new run”, “The new run takes the current YAML version”). A rerun is a run created from the current record, so M1 already gives it that record’s root; the root of the old run would pair the current workflow with the path of another or a removed source. Resolve by saying that M1 holds for a rerun as for every created run and that 203 builds it; if 203 wants the old root, it comes back with a change of the comment.
2. **P3. M5, D11 and row 6 of section 3 read as a licence for a step to build on the member.** “A step may read it in the context file”, “a step that wants the root reads the context file” (also A8 in `docs/open-questions.md`), against `docs/later.md`, “Containers” (“Nothing changes for the task: the same environment variables and the same folders”) and the Kubernetes step (“No shared storage between the daemon and the pod”). “The context against the later waves” in section 2 does not treat containers. A step that builds paths from the member holds a path of the daemon’s machine, which a container need not have. Resolve with one sentence: the member is for the daemon and for a reader of the run folder; Pero promises a step nothing about it, and a step that needs its source uses its working directory.
3. **P3. A1 does not say until when the other place is cheap.** Section 15, A1, and the entry in `docs/open-questions.md`, against `CLAUDE.md`, “Roles and the loop” (“A person oversees the loop and does not take part in each iteration”). Moving the member to the run state costs a design iteration of 032 before step 2a of 200, a reviewed change of frozen tests of 200 after it, and a format question for two documents after 300 (012, S2). Resolve by adding that limit to A1.
4. **P3. The open point of A2 has no choices, no owner and no date.** Section 7 (“What a step may rely on within one format version … is not decided”) and A2, against the concept, “Workflow definition” (“carry a format version number, so a newer daemon can read older files”) and 012, S2. Point 3 of section 7 already gives half an answer: from 300 on a new member raises `format`, so one number means one closed list of members. What is left is whether Pero tells a step author to take members by name and to check `format`, and which task writes it down. Resolve by naming the two choices (a closed list per number, which is S2 as it stands; or “pass over unknown members”, which would change S2), and that it is decided before 300.
5. **P3. Small texts.** (a) Section 9.4 describes 030 at `04d56f5` and 028 without a commit; they are at `6064e3f` and `817278f`, with the same result. (b) Case 9 writes “`format` set to `FormatVersion::new(2)`”; `new` returns a `Result`, so the value is its `Ok`. (c) Section 7 quotes the answer of an older build as one message; the type gives “the run context is not valid” and its source gives “unknown field `source_root`, expected one of …”, followed by the line and the column. (d) Case 37 lets its numbers follow main and case 43 names `40cd2fb` for its 164; case 36 (50 tests) has neither clause, though no branch in flight touches `contracts_state`.
6. **P3. Section 14 tells `pero-state` “Nothing changes” and does not say that cases 30 to 33 freeze four statements of 110 a second time.** P1 to P3 and cases 30 to 33, against `CLAUDE.md`, “Roles and the loop” (“Work inside the crate your task owns”) and 110 (D3, N3, Q2, Q3). A later task of the store that changes `run_files` or the way a context is written meets this contracts target too. Resolve with one line in the note for `pero-state` that names the four cases and the statements of 110 they repeat.

## 11. For the person

- **A1, the place.** Confirm that the context file, which a step is pointed at, may hold the source root, so that the concept’s list of it grows by one; or move the member to the run state. My reading: the context is the better place, and finding 2 removes the one commitment it could create. The decision is cheapest before the acceptance tests of 200 are written.
- **A2, the format version.** Confirm the sentence that 019 put into S2 of 012; this is its third use and the first for a file that the programs of a user read. Decide before 300 what a step author is told about `format` of the context file (finding 4). If the sentence is refused, the run context becomes version 2 and nothing else of this design changes.

## 12. What was run, and what was not

All in scratch copies of main `40cd2fb` under `target/dr1-032/` of the worktree, on macOS, with `--locked`. No command ran in the main checkout, and no `pero` binary was started by hand. `~/.pero` did not exist at the start and does not exist at the end.

| Command | Result |
| --- | --- |
| `cargo check --workspace --all-targets --keep-going`, the member only | Fails: missing field `source_root` (E0063) in the crates it reaches |
| The same with the nineteen lines | Exit 0, no warning |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test --workspace --no-fail-fast`, without line 1 of 9.1 | 3 929 tests, one failed: case 44 of 012 |
| The same with line 1 and my probe of cases 1 to 33 | 3 936 passed (3 929 and the 7 tests of the probe), 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 |
| `cargo fmt --all --check` | Differences in my scratch probe only |
| A probe against the unchanged types of main (statement F3) | 1 passed: section 7 holds |
| `git merge-tree --write-tree` of the task branch with 030, with 200 and with 028 | Clean, three times |
| `cargo clean` in both scratch copies | Done |

Not run: `scripts/check.sh` as a whole (no build of the dashboard); anything on Linux; the edits T1 to T5 applied to a copy; the designer’s program `target/design1-032/probe-old`, which lies in another session’s scratch folder (its measurement was repeated with a probe of my own).

## Leftovers

Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/032-contracts-run-source-root/target/dr1-032/`, ignored by git, for the person to delete; the build output was removed with `cargo clean`:

- `ws.tar`, the archive of main `40cd2fb`;
- `ws/`, its copy with the prototype of the change and my probe (`tests/acceptance/tests/probe_dr1/main.rs`);
- `main/`, a second, unchanged copy with one probe file (`crates/pero-contracts/tests/probe_old_dr1.rs`);
- twelve output files `*.out`.

The designer’s `target/design1-032/` was not touched.
