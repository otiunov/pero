Verdict: approved

# 167-cli-run-changes: design review 2

Reviewed: `spec.md`, `test-cases.md` and `notes.md` of this task, the section `## 167-cli-run-changes` of `docs/open-questions.md`, and the three markers in `tasks/152-cli/spec.md` and `tasks/152-cli/test-cases.md`, at the design commit 1938165, which stands on the merge of main a2f0d1e. Against: design review 1 of this task (`design-review-1.md`), `docs/concept.md`, `CLAUDE.md`, the merged specifications of 013, 152, 159 and 166, the harness in `tests/acceptance/src/`, and the frozen targets `cli`, `cli_wire` and `skeleton`.

No finding is open: no P0, no P1, no P2, and this review adds no P3. Every finding of design review 1 is closed. What design 2 added beyond that review was checked as new ground and rests on its rulings.

## The findings of design review 1

| Finding | State | Where, and how it was checked |
| --- | --- | --- |
| P1-1, point 1: one arguments type and one function for `pero run` | closed | D1, sections 1, 4 and 5.1, ARG1, RUN1 to RUN5: `RunArgs` gains `#[command(flatten)] pub params: ParamArgs` behind `output`, `run` keeps its name and its signature. `StartArgs` and `start` stand in the two documents only where they say that the pair is gone. Built and run, below |
| P1-1, point 2: the one added line in the frozen file of 152 | closed | D17 and section 7.1 give the line, who writes it and when, the checks and the freeze record, as the review ruled them; case 52 holds the checks. In my copy the file differs by 1 added and 0 removed lines and `rustfmt --check` is clean |
| P1-1, point 3: the crate `pero` is not changed, and process cases hold `pero run --param` in the binary | closed | Sections 1 and 5.7, D14, BIN1 to BIN5, the cases 61 to 65. Written from the document and run on macOS and on Linux, below |
| P1-1, point 4: the statements and cases that named the second pair | closed | D1; sections 1, 2, 5.1, 5.7; ARG1; RUN1; RUN5; WRK2 with case 44; WRK3 with the cases 51 and 52; case 28, now one call with a literal of four fields; fault 60; section 9; A1 in the specification and in `docs/open-questions.md`; entry 6 of section 13. Every changed place of the specification was read against design 1 |
| P1-1, point 5: what section 9 gains | closed | Section 9 and WRK4: one line in each of the two `RunArgs` literals of the unit tests, the one line of `arguments.rs`, the markers. The tree has exactly these three literals of `RunArgs` |
| P1-1, point 6: the markers in the documents of 152 | closed | D18; three markers placed. See “The markers” below |
| P3-1: a trimmed name of a parameter | closed | PAR1, PAR3, case 3 with the two names with a space, fault 66. With the fault seeded, case 3 fails and no case of design 1 does |
| P3-2: a trimmed text of a boolean or of a choice | closed | CNV2, CNV3, case 30 with 41 rows, faults 67 and 68. With each fault seeded, case 30 fails in exactly the rows that the table names |
| P3-3: a cancel that sends a second request | closed | The body `R_ASKED`, the second part of case 32, fault 69, and the sentence added to reading case 47. With the fault seeded, case 32 fails in its second part |
| P3-4: the help line of `--param` | closed | The line is `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it`, 94 characters, in sections 5.2 and 5.6, D12, SEC3, A10 and the cases 10 and 65. It still says what SEC3 asks |
| Rulings 1 and 3: the two requests, and `--from` required | kept | D3, D6, D7, A5, A6 carry the reasons of the review |

## What design 2 added

1. **The five process cases, 61 to 65.** They start the binary only through `Sandbox::pero` of the harness, as the frozen cases 47 to 52 of 152 do: `Sandbox::command` clears the environment and gives the process the five settings of the sandbox, its socket among them, and the test clock file, and `Sandbox::run` waits with the watchdog of `wait_for` and ends the held child when the watchdog passes. No `pero daemon` process is started, only the command `run` is, and what answers is the stub that the test process serves. They live in the new target and take `../cli/support.rs` in unchanged with `#[path]`, so they change no frozen file; the one ruled line of `arguments.rs` stays the only change of one. The search of case 53 finds nothing in a target that holds them. This is what point 3 of P1-1 asked for, and the five are the five that the finding lists.
2. **D17, D18, BIN1 to BIN5, section 7.1.** Each restates a ruling of review 1 as a decision or a statement. BIN1 to BIN5 each have one process case, and the texts of the cases are what the binary prints.
3. **WRK4.** It gives a number to point 5 of P1-1, the two unit test literals, and adds nothing to it; cases 44 and 51 hold it.
4. **Fault 70, the two fields of `RunArgs` in the other order.** The review ruled the order (`params` behind `output`, so that the help keeps `--json` in front of `--param`), ARG7 and BIN5 state it, and the fault shows that the cases 10 and 65 hold it. Seeded in my copy it fails exactly those two, and the frozen targets still pass. It is a welcome addition and no new ground.

## The markers in the documents of 152

Three places changed, and in each the old text stands as it was with the marker behind it; nothing is reworded. Compared character by character: in `tasks/152-cli/spec.md` the marker is added behind the last sentence of the paragraph under the code of section 5.1, and behind RN1; in `tasks/152-cli/test-cases.md` it is added at the end of the expected cell of case 5, with one full stop in front of it. The form is that of the markers that the design of 152 placed for 159 (152, D18) in the specifications of 151, 154 and 158, which begin “(Text of 159: from the merge of 159”: here “(Text of 167: from the merge of 167 …)”, a note that says what holds from when, and that names the statement of 167 it comes from. It is the lighter of the two forms in use: the amendments of 016 by 023 and 030 changed the text itself and marked which words are new, which is right for a contract and not needed here, because no statement of 152 becomes false: RN1 to RN3 hold as written for `pero run` without `--param`. What the three say is correct against the design: the fourth field and its place, that a literal names it, that the signature of `run` and the binary are unchanged, and that the literal of case 5 has one more line through design review 1 of 167.

## Section 11 against the rows of review 1

The eight paragraphs of section 11 were compared with the eight of “Rows for the board” in `design-review-1.md` by a script of my own: each is equal character for character, begins and ends with a typographic quotation mark, and holds no vertical bar, no straight quotation mark, no backtick and no inner typographic quotation mark. They are repeated below as the final texts. None needs a change after design 2 or after the merges of 204 and 207 into main.

## Rows for the board

Each paragraph is final and stands as it is.

Row 167, add:

> “From 167 design review 1: one arguments type for pero run. RunArgs gains the field params and run handles the parameters; there is no StartArgs and no start. The frozen file tests/acceptance/tests/cli/arguments.rs of 152 changes by one added line in its case 5, which the acceptance test author of 167 writes in step 2a and which went through this specification review. The freeze record of 167 names that file beside everything below tests/acceptance/tests/cli_run_changes/, and before the merge git diff --numstat main of that file prints 1 0. The crate pero is not touched: pero run --param is in the binary from the merge of 167 on, and 167 holds process cases for it.”

Row 168, add:

> “From 167 design review 1, which confirms the note of 167 design 1: a run is named on the command line by the three positional arguments SPACE WORKFLOW RUN_ID, as the fields space, workflow and run_id of the arguments type with the types of the contracts. There is no shared address type, so pero show declares the same three fields with the same help lines: The space of the workflow, The name of the workflow, and a line that starts with The run id of. pero show is where a person sees what the commands of 167 did: the parameters of a run with the names that were overridden, the cancel and resume requests with who sent them, and for a rerun the run it is based on and its first step. A module named runs has its mod line in cli/mod.rs and in crates/pero-api/src/tests.rs directly behind the one of run_changes; whichever of the two tasks comes second keeps both lines in the order of the names.”

Row 169, add:

> “From 167 design review 1, which confirms the note of 167 design 1: the address of a run is the three positional arguments SPACE WORKFLOW RUN_ID of 167, section 5.1, declared again in the arguments type of pero logs, with STEP behind them. A module named logs has its mod line between the lines of daemon and run_changes, next to the line of 167; the later task keeps both.”

Row 170, add:

> “From 167 design review 1, which confirms the note of 167 design 1 with one addition: pero workflow SPACE WORKFLOW is where a person looks up what pero run --param takes, so it shows for each parameter its name, its type as the word string, number, bool or choice, its choices, its default and its description. The help of --param lists no type. A number is given to --param as JSON writes it and a boolean as true or false; print a default in that same form, and a text default as the text itself without the quotes of JSON, so that a person can copy it behind NAME=.”

Row 171, add:

> “From 167 design review 1, which confirms the note of 167 design 1: 167 adds no variant to CliError and does not measure a request before it is sent. If the check of a size against MAX_REQUEST_BYTES goes into the one function that every command sends through, pero run --param gets it too. If it stays with the commands that send a file, a start request with parameter values of a mebibyte is answered too_large by the daemon or fails while it is written, with the code 1 either way.”

Row 172, add:

> “From 167 design review 1, which replaces the note of 167 design 1: the review ruled one arguments type for pero run, so RunArgs itself takes --param, the variant Run of the binary stays as 166 left it with its arm and its doc comment, and pero run --param is in the binary from the merge of 167 on with its process cases in the target of 167. 172 adds the variants Rerun, Resume and Cancel directly behind Run, in the order of 166, AD3, with the help lines and the full usages of section 5.6 of the 167 specification. Each arm is the arm of Run with its own function, and reads_config answers for the three what it answers for Run. Hold with process cases for the three: the help line and the full usage of each; rerun without --from as a wrong usage with the code 2; a run id or a step that its parser refuses and --from without its value, each with the usage of its command that parse of the binary adds; and against the served stub one success as text and with --json and one failure with the code 1 and its one line. For the case against a pero daemon process (166, AD10) the rows are a rerun, a resume and a cancel of a run that is not there and a run --param of a workflow that is not there, each answered the same twice and compared with what that daemon answers and with no text; the skeleton answers the three and workflow_show with unavailable today. A run, a rerun, a resume or a cancel of something that exists is no row.”

Row 304, add:

> “From 167 design review 1, which confirms the note of 167 design 1: pero run with a parameter sends workflow_show and then run_start, and the accepted version can change between the two, so the daemon judges every value against the version that it starts and the CLI judges nothing. A text that is no value of the declared type, and a name that the workflow does not declare, arrive as a JSON string and must be answered invalid; the message is the whole of what the person sees, so it names the parameter and the value, and for a choice the choices. Numbers arrive as serde_json reads the text: 3 and 3.0 are two values, and 1e3 arrives as 1000.0. The CLI prints no status for a resume or a cancel and does not wait; it treats every success of run_cancel alike, a second cancel too. pero rerun always sends from_step and never a parameter. Which parameter values a rerun gets is a matter of 304 and 207; the help of pero rerun says nothing about them.”

Row 300, add:

> “From 167 design review 1, which confirms the note of 167 design 1: Run and the three variants that 172 adds take their client from the one function of the binary and answer in reads_config as Run does; nothing of 167 reads a configuration. What only a real daemon can show for these commands, as one list: that a value of --param reaches a step as its environment variable, PERO_PARAM_REGION for the parameter region, and stands in the context of the run with its name among the overridden ones; that a number and a boolean reach the step in the form the engine gives them; that pero rerun creates a run whose earlier steps are reused; that pero resume runs the lost step of a run that needs attention again; that pero cancel stops a running step within its grace time and the run ends as cancelled; that a reader is refused each of the four with one line and the code 1; and that the second pero cancel of a run succeeds.”

## For the person

None of the six entries of section 13 blocks the task, and none has to wait.

| Entry | Should the person see it |
| --- | --- |
| 1. `pero rerun` without `--from` | Yes, as a matter of taste: `--from` is required. A rerun that picks a step itself would be a contracts task first |
| 2. A parameter given twice | No: it is a wrong usage, and a refusal can be relaxed later without breaking a script |
| 3. A value that does not fit its type | No: the daemon refuses it with the code 1, which follows 013, D14 |
| 4. Other spellings of a boolean and of a number | Yes, as a matter of taste: only `true` and `false`, and a number as JSON writes it; `yes`, `1` and `+5` are refused. It can be relaxed later |
| 5. An exponent, and a number beyond 64 bits | No: it is how `serde_json` reads every request of this API |
| 6. One type for `pero run` | For information: design review 1 ruled it, with one added line in a frozen file of 152. To overrule it is cheap only before step 2a freezes the cases that name `RunArgs` and `run` |

## For the roles that follow

- Acceptance test author: the cases 1 to 38 and 61 to 65 can be written from the document alone; I wrote them so, and they pass against a prototype written from the specification. The line in case 5 of `tests/acceptance/tests/cli/arguments.rs` is the one of section 7.1, with the path of `ParamArgs` in full. Neither the new target nor the target `cli` compiles until the product code is there.
- Acceptance test author and code reviewer: a fault that is switched at run time in the test process does not reach the binary, because `Sandbox::command` clears the environment; a seeded fault that the cases 61 to 65 are to see must be compiled in.
- Main session: main is at 6495c0f, one commit ahead of what the branch holds; a trial merge computed without touching the worktree is clean, and that commit touches nothing this design rests on.

## What I ran

A prototype written from the specification alone, in a scratch copy of the branch head 1938165 under `target/dr2-167/`, with a build folder of its own, `--locked --offline`. The scratch folders of the designer were not read. Nothing of it is committed.

macOS, arm64, the pinned toolchain:

- `ops_wire_prune`, case 67, alone first: passed.
- My target, 46 tests, all passed: the cases 1 to 38 with what design 2 changed in them (case 3 with the two names with a space, case 10 with the new line of `--param` behind the line of `--json`, case 28 as one call, case 30 with its 41 rows, case 32 with its second part), the cases 61 to 65 as the document has them, and three checks of my own. Through the binary: `error: the argument '--param limit=<VALUE>' cannot be used multiple times` and `error: invalid value 'limit' for '--param <NAME=VALUE>': the parameter "limit" has no '=': a parameter is given as NAME=VALUE`, each with the line `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>` and the code 2; the one line `pero: ` and the message of the daemon with the code 1; and the help of `pero run` with its first line, its usage, and `--json` in front of `--param <NAME=VALUE>`.
- The frozen targets that case 52 names: `cli` with the one added line 54 passed, `cli_wire` 27, `skeleton` 42. The unit tests of the crate `pero`, unchanged: 40 passed. The unit tests of `pero-api` with the two literals extended: 138 passed, two of them my own.
- Twelve seeded faults, one run each. 54 fails 11, 12, 16, 17, 29, 30, 31 and 34 to 37; 55 fails 4; 56 fails 34 to 37; 57 fails 32 and 33; 58 fails 15 and 30; 59 fails 35 to 37; 60 fails 28, 33 and 34 to 37; 66 fails 3; 67 fails 30 in its two rows of `full_refresh` with a space; 68 fails 30 in its row `region= us`; 69 fails 32 in its second part; 70, compiled in, fails 10 and 65 and no frozen target.
- `rustfmt --check` of `arguments.rs` with its added line: clean. Its difference from the branch: 1 added, 0 removed.
- The comparison of section 11 with the rows of review 1 and, after this file was written, with the rows of this file, and the comparison of the markers character by character.

Linux, aarch64, one container of the image `ubuntu:26.04` with the pinned toolchain, an ordinary user, the source read-only:

- Case 67 alone first: passed. My target: 46 passed, the cases 61 to 65 with the same texts as on macOS. `cli` 54, `cli_wire` 27, `skeleton` 42. The unit tests of `pero` 40 and of `pero-api` 138.
- The faults 60 and 66 to 69: the same cases fail as on macOS.

`~/.pero` did not exist at the start and at the end, on the Mac and for the user of the container.

## What I only read

The harness (`tests/acceptance/src/sandbox.rs`: `command`, `run`, `pero`), the frozen `support.rs` and `run.rs` of the target `cli`, the markers of 159 in the specifications of 151, 154 and 158 and those of 023 and 030 in the specification of 016, `notes.md`, the section of `docs/open-questions.md`, and every place where the specification of design 2 differs from design 1.

## What nobody has verified

- The unit cases 39 to 43 as the developer will write them, and the acceptance cases as the acceptance test author will write them.
- `cargo clippy` and `scripts/check.sh` on my prototype; the designer reports `cargo clippy` and `cargo fmt --check` clean on its own.
- The faults 54 to 59 and 70 on Linux, and fault 60 inside the binary: the designer reports that the frozen case 51 of 152 fails with it, and my switch does not reach the process.
- `pero rerun`, `pero resume` and `pero cancel` through the binary, which 172 wires, and anything against a `pero daemon` process or a daemon that serves the four commands (304, 300).

## Left under `target/`

All of it is ignored by git and can only be removed with `rm`. The build folder `target/dr2-167/build` was removed by `cargo clean`, and so was my folder in the shared Linux build volume. No container is left.

- `target/dr2-167/head-1938165.tar` (33 MB): the archive of the branch head.
- `target/dr2-167/copy/` (35 MB): the scratch copy with the prototype.
- `target/dr2-167/logs/` (19 files): the output of every run, and two diffs of the design documents.
- `target/dr2-167/linux/`: the two scripts of the container run.
- `target/dr2-167/scripts/rows.py`: the comparison of the rows.
- What review 1 left under `target/dr1-167/` is still there, as its file lists it.

## Slips and refused commands

- No command was refused.
- One slip: a scratch diff was first written to `target/dr2-167-testcases.diff`, beside my folder and not inside it; it was moved into `target/dr2-167/logs/`. No tracked file was touched.
