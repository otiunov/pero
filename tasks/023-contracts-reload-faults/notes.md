# 023-contracts-reload-faults: notes

## Design 1

Designer and contracts owner session, design pass 1, iteration 1, on the branch `task/023-contracts-reload-faults`, created from main 29ab853. It wrote `spec.md`, `test-cases.md`, this section and the section `## 023-contracts-reload-faults` of `docs/open-questions.md`. Nothing under `crates/`, `tests/` or another task folder was changed.

### What was read

`CLAUDE.md`; `.claude/agents/designer.md`; `docs/concept.md` (all; for this task “Workflow version”, “How the daemon learns about changes”, “Preflight check”, “Notifications”, “Spaces and sources”, “Layout on disk and configuration”); `docs/later.md` (searched for the reload and for folder-managed spaces: nothing beyond what the concept says of workflows kept on S3). Of 021: section 10, D12, A8, design review 1 (point 8) and design review 2, and the whole specification and test cases as the model for a task that amends a closed specification. Of 134: design review 1 (findings 1 to 4), the specification (sections 5, 6 and 10) and how its acceptance tests make a path unreadable. Of 016: sections 5.6, 6, 7 (B21 to B43), 8 (`Ex23`, `Ex27`), 11 and 12, the test cases 133 to 204 with the kind B setting, both design reviews and code review 1 (findings 3 and 4). Of 013: B1 to B8, N1 to N7, S1 to S6, K1 to K6. Of 131, 150 and 154: what they say of `Space::folder()`, of the kind B cases and of the commands that the stub does not serve. The code under `crates/pero-contracts/src/api/`, `crates/pero-api/src/stub/`, and the frozen tests that name the reload. The board, as `git show board:tasks/board.md`.

### What the design found

1. **No expected value of the cases 174 to 204 of 016 changes.** The board line says that the additions “change reload behaviour and kind B cases of 016”. They change what a reload does in states that those cases do not have. The model below ran all of them under the text of 016 and under the new text: the same entries and the same records in every case. So the test cases of 016 get a pointer line and seventeen more cases, in this folder, and no edit of a row.
2. **No frozen line changes and no change is forced in another crate.** No type, member or variant changes (specification, section 3.5 and section 9).
3. **The stub of main does not serve `daemon_reload`**: it answers `unavailable`, and no frozen test of `api_stub` holds that answer or names the command. Checked on the branch (29ab853) and with `git grep` on main e03e266, which holds 122, 156, 135 and 113; between 29ab853 and that commit no file of `crates/pero-contracts/src/api/`, of the task folders of 013, 016 and 134 or of the frozen tests of 013, 016 and 154 changed.
4. **Two places where the design departs from what was passed to it**, both marked as assumptions:
   - The board line, as 021 proposed it, says that the entry of a path that is no workflow file has “`workflow` and `version` absent”. The design gives that entry the rule that B40 already has for a file that fails layer 1: the workflow whose record names exactly that path. A folder then has neither, and a file that could not be read names the workflow that was read from it. The comment of `ReloadedFile::workflow` says exactly this today (“when the file cannot be read that far”), and the answer then does not depend on whether a file over the size limit is refused by the read of 134 or by layer 1 of 100 (decision D7, assumption A5).
   - Design review 1 of 134 (finding 4 (d)) left the layer of such a finding to 222. The design fixes it in the contract, as `file`: the stub of 155 is designed before 222 and owes the same cases (decision D6, assumption A4).
5. **In passing**, two P3 findings of code review 1 of 016 are closed by the reworded texts: finding 3 (the module documentation) and finding 4 (section 5.6 and the source differ by two clauses).

### Scratch and prototypes

All under `target/design1-023/` in the task worktree, which git ignores. No scratch file is in the source tree, and no scratch program deletes anything.

- `model.py`: a model of B38 to B41 in Python, with a switch between the letter of 016 and the text of 023. `python3 target/design1-023/model.py > target/design1-023/model-out.txt` ended with the exit code 0 and “problems in all: 0”. It showed:
  - the cases 174 to 201 and 204 of 016 (with the two further reloads of 204) give the entries that the table of 016 expects, under both texts, and case 203 gives its entries;
  - the cases 205 to 219 give the entries that `test-cases.md` expects, which were written by hand before the model ran them, and the records that it describes; beside each the model prints what the letter of 016 gives when the unreadable path is simply not seen. The two spaces of case 220 were run one by one and their entries read;
  - the two checks of case 202 of 016 (the opposite order; a second reload) hold for every old and every new case;
  - on 200 000 random folders, with up to three source roots, three workflows, unreadable files, `pero` folders and source roots, and layer 2 failures: the second reload answers with exactly the `rejected` entries of the first and changes no record; an answer without a `rejected` entry means that folder and workflows agree one to one; no workflow whose file is at or below an unreadable path is removed; every workflow that is kept is named by a file or has its file at or below a rejected path; every unreadable path has exactly one entry; no other entry lies at or below one; without an unreadable path the old and the new text give the same answer and the same records (25 287 of the folders); and a space that cannot be read gives one entry and no change.
- `probe/`: a throwaway Rust program with a path dependency on `crates/pero-contracts` as it is on the branch (no source of the crate was copied or changed). `cargo run --offline` in `target/design1-023/probe` ended with the exit code 0. It showed, on the types of main: the text of the example of section 7 of the specification; that `DaemonReloadResponse::new` puts its four entries in that order; that the text reads back as an equal value and is valid against `schema_for!(DaemonReloadResponse)`; that `decode_response::<DaemonReloadRequest>` reads what `encode_response` writes for it; and the present `description` texts of the two schemas, which are the comments with their lines joined by a line feed. Output: `probe-out.txt`.
- `verify.py`: takes every “Old” and “New” block out of `spec.md`, checks that each old text stands exactly once in its file, and applies the new texts to copies of the four files under `target/design1-023/applied/`. `python3 target/design1-023/verify.py > target/design1-023/verify-out.txt` ended with “no problem”. The numbers of the specification and of the test cases were counted on those copies with `git diff --no-index`:
  - `daemon.rs`: 16 added, 9 removed lines, six hunks with `-U0`; `mod.rs`: 17 added, 14 removed; every changed line is a comment; the longest line of the two files stays at 96 and 98 columns, and the longest new line has 94;
  - the specification of 016: 35 added, 19 removed lines, seventeen hunks with `-U0` and eight with the default context; its test cases: 2 added lines;
  - the six `description` texts, old and new, in bytes and lines (section 10 of the specification); the six old ones are the texts that the probe printed from the schemas of main;
  - the commands of the cases 32, 33 and 35, run on the copies, give what the cases expect.
- `board.md` and `spec-019.md`: copies of the board and of the specification of 019, read with `git show`. `016-index.txt`, `134-index.txt`, `search1.txt`, `search1-main.txt`, `daemon.diff`, `mod.diff`, `desc-check.txt`: outputs of searches.

### The searches of section 9

Run in the task worktree; the first, the third and the fourth on the branch and, with `git grep … main --`, on main e03e266, with the same result: the four acceptance targets that main has and the branch has not (`api_stub_apply`, `platform_open`, `state_prune`, `wrapper_grace_group`) name neither the reload nor a piece of the old texts.

```sh
# 1: fourteen pieces of the old texts: 14 lines, 9 in daemon.rs and 5 in mod.rs, and no other file
grep -rn -F -e 'rejected or found gone' -e 'What a reload did with one workflow file' \
  -e 'if the workflow has one' -e 'The file failed the check' \
  -e 'names too, and what the reload did' -e 'found changed, new, broken or gone' \
  -e 'the file that the workflow' -e 'A file that is accepted as it is has no' \
  -e 'each with a finding that names every other one' -e 'the file of its record was not rejected' \
  -e 'A rejected file changes nothing' -e 'rejected file is part of a success' \
  -e 'every file that was accepted or rejected and one for every workflow' -e 'of those spaces agree' \
  crates tests scripts .github

# 2: descriptions in the schema tests: only the helper `is_a_text` and its callers
grep -n -F 'description' tests/acceptance/tests/contracts_api/schemas.rs \
  tests/acceptance/tests/contracts_api_workflows_daemon/schemas.rs

# 3: twelve files, two of access and ten of contracts_api_workflows_daemon
grep -rln -e 'daemon_reload' -e 'ReloadOutcome' -e 'ReloadedFile' -e 'DaemonReload' tests/acceptance | sort

# 4: no output
grep -rn -F -e 'daemon_reload' -e 'DaemonReload' tests/acceptance/tests/api_stub \
  tests/acceptance/tests/api_server tests/acceptance/tests/skeleton tests/acceptance/src

# on main: the reload outside the frozen tests of 016 (the stub does not serve it)
git grep -n -e 'daemon_reload' -e 'DaemonReload' -e 'ReloadedFile' -e 'ReloadOutcome' main -- \
  tests/acceptance crates/pero-api crates/pero
```

The frozen lines that section 3.5 of the specification names were printed and read: `daemon.rs` 26 to 41, 189 to 196, 251 and 252; `skeleton.rs` 229 to 244; `support.rs` 196 to 204; `forms.rs` 78, 79, 120, 121, 178, 179 and 209; `schemas.rs` 378, 379 and 452, all in `tests/acceptance/tests/contracts_api_workflows_daemon/`.

### What was not run

- `scripts/check.sh` and the tests of the workspace: this step changes no source file. The new comments were applied to copies as text and were not compiled; they hold no code block, no link that the old ones do not have, and no attribute.
- Nothing on Linux.
- No test of a stub or of a daemon: neither serves `daemon_reload` yet. The kind B cases were run against the model only.

### Leftovers

`target/design1-023/` in the task worktree. The build output of the probe, about 600 MB, was removed with `cargo clean` in `target/design1-023/probe`; the rest is small text. `cargo clean` in the worktree removes all of it. Nothing was left outside the worktree, and no process was left running.

## Acceptance tests

Acceptance test author session, step 2a, iteration 1, at the head 3f877b0 (design review 1, approved). The branch stands on main 29ab853; main is 18f3b9d. Read: `CLAUDE.md`, `.claude/agents/acceptance-tester.md`, `spec.md` (sections 1 to 3, 5 and 7 to 13), `test-cases.md`, `design-review-1.md`, this file, and the frozen tests under `tests/acceptance/` that the searches name. No file under `crates/` was opened; the two sources appear only as the lines that search 1 prints.

### The result

- **Tests added: none. Tests changed: none.**
- **Files added or changed under `tests/acceptance/`: none. The list for the freeze check is empty.**
- No manifest, no `Cargo.lock`, no specification and no source file was changed. This section is the only change of the step.

### Why no test is written

`test-cases.md` has 53 rows and none of kind A or U. Counted from the last column of every row: kind R 29 (the cases 1 to 29), kind C 7 (30 to 36), kind B 17 (205 to 221); `grep -n -E '\| (A|U) \|$' tasks/023-contracts-reload-faults/test-cases.md` prints nothing. That agrees with the specification: decision D16, section 9, and the line “The acceptance step” of section 11 (“No test is written”); design review 1, point 1, ruled the same.

- The kind R cases are read by the code reviewer and the kind C cases are commands of the integration tester.
- The kind B cases fix what B38 to B41 mean for a backend. No function of `pero-contracts` runs a reload, so no test of this task can run them; 155 owes each as a test of its stub and 222 as a test of the daemon.
- The task changes comments and no type. A test that held a new sentence, in a source or as a `description` of a schema, would freeze prose.

### The searches

All run in the task worktree at 3f877b0; the outputs are under `target/acc-023/`. The four commands are those of `test-cases.md`, as typed there.

1. **Search 1, the fourteen pieces of the old texts in `crates tests scripts .github`**: exit code 0, 14 lines, 9 in `crates/pero-contracts/src/api/daemon.rs` (lines 183, 204, 210, 211, 235, 236, 242, 265, 266) and 5 in `crates/pero-contracts/src/api/mod.rs` (lines 189, 195, 199, 201, 203). Every line is a `///` or a `//!` comment. No line under `tests/`, `scripts/` or `.github/`. As the specification says (section 9, point 1).
2. **Search 2, `description` in the two schema files**: 7 lines in `tests/acceptance/tests/contracts_api/schemas.rs` and 7 in `tests/acceptance/tests/contracts_api_workflows_daemon/schemas.rs`: in each the helper `is_a_text` (“a string with at least one character”), its two callers in `is_the_schema_of_a_request`, and the name of one test. No line compares a description with a text. As section 9, point 2.
3. **Search 3, the files that name the reload**: 12 files, two of `access` (`command.rs`, `support.rs`) and ten of `contracts_api_workflows_daemon` (`backend.rs`, `commands.rs`, `daemon.rs`, `forms.rs`, `general.rs`, `long_lists.rs`, `requests.rs`, `schemas.rs`, `skeleton.rs`, `support.rs`). I read all 140 lines that name the reload, and in full the tests of the order and of the schemas (cases 137, 138, 154 to 158, 172 and 173) and the places where a test backend answers (cases 109 and 112). The two of `access` build `DaemonReloadRequest` values and read the name `daemon_reload` in an `AccessError`; they read no answer. The ten check forms: the members and the strict reading, the three texts of `ReloadOutcome`, the order of M4 (cases 137, 172 and 173), the examples `Ex23` and `Ex27`, the schemas, and test backends that answer with no files. None holds a rule of B38 to B41, old or new. As section 9, point 3.
4. **Search 4, the reload in `api_stub`, `api_server`, `skeleton` and `tests/acceptance/src`**: no output, exit code 1. As section 9, point 4.

The same on main 18f3b9d, with `git grep … main --`, because the branch is updated with main before it is published: search 1 gives the same 14 lines in the same two files; search 3 gives the same twelve files; search 4, with the five targets that main has and the branch has not (`api_stub_apply`, `platform_open`, `state_prune`, `wrapper_grace_group`, `contracts_step_log_state`), gives no output. `git diff --stat HEAD main -- tests/acceptance/tests/contracts_api tests/acceptance/tests/contracts_api_workflows_daemon tests/acceptance/tests/access crates/pero-contracts/src/api` prints nothing: the frozen files of 013 and 016, those of `access` and the sources of the API contract are the same on both.

Two more searches, for points 2 and 6 of section 9:

5. `grep -rn -i -F 'description' tests/acceptance`: 135 lines in 29 files. All but those below are the member `description` of a workflow, of a parameter or of a workflow summary, in YAML, in JSON or as a member of a value, or the `description` of the manifest of the acceptance crate.
6. `grep -rn -e 'CARGO_MANIFEST_DIR' -e 'include_str!' -e 'include_bytes!' tests/acceptance`, and the uses of each hit: see “Files of the repository that a test reads”.

### Which frozen tests read a `description` of a schema, and of which types

| Test | Types | What it asks |
| --- | --- | --- |
| 016, case 154 (`contracts_api_workflows_daemon/schemas.rs`, `case_154_the_schema_of_a_request_is_a_closed_object_with_descriptions`) | The twelve request types of 016, `DaemonReloadRequest` among them: the root and every property | A string that is not empty |
| 013, case 78 (`contracts_api/schemas.rs`) | The seven request types of 013; none of the reload | A string that is not empty |
| 011, cases 69 and 70 (`contracts_workflow/schema.rs`) and case 31 (`contracts_workflow/params.rs`) | The workflow schema, with its root, its properties and its definitions, and `ParamValue` | A string that holds a character that is no white space |

- Of the six `description` texts that the task changes (specification, section 10), **one is read by a frozen test**: the root of the schema of `DaemonReloadRequest` (RC1), by case 154, which asks that it is a string that is not empty. The description of its member `space`, which case 154 reads too, does not change.
- **The other five are read by no frozen test**: `ReloadOutcome`, its value `rejected`, `ReloadedFile`, `file` of `ReloadedFile` and `files` of `DaemonReloadResponse` stand in the schema of an answer, and no frozen test reads a `description` in the schema of an answer.
- Three frozen tests compare a whole schema with a schema, and both sides are generated from the same type in the same build, so a comment cannot make them differ: 013, case 10, and 016, case 105 (`CommandInfo` against `schema_for!`), and 011, case 66.
- 016, case 158, searches the text of the schema of `ReloadOutcome` for the three texts in quotes (`names_the_texts`); it takes the texts from `enum` and `const` and asks that each is found, so more words in a description change nothing.

### The freeze check, for the main session

- `git diff --name-status origin/main...HEAD -- tests/acceptance/` prints nothing, exit code 0.
- `git diff --exit-code main...HEAD -- tests/acceptance` prints nothing, exit code 0.
- `git diff --name-only 29ab853 HEAD -- tests/acceptance` and `git status --short -- tests/acceptance` print nothing.
- **No file under `tests/acceptance/` differs between main and the branch, and the freeze list of 023 is empty.** The check before the merge is `git diff --exit-code main...HEAD -- tests/acceptance` alone (specification, section 12, “The main session”, point 2), with three dots. With two dots, `git diff --name-only origin/main HEAD -- tests/acceptance` lists 46 files today: they are what main got after 29ab853 and no change of the branch.

### A scratch program

`target/acc-023/probe/`: a throwaway program with a path dependency on `crates/pero-contracts` as it is at this head; no source of the crate was copied, changed or opened. `cargo run --offline` there ended with the exit code 0 (`target/acc-023/probe-out.txt`). It is no test and nothing under `tests/acceptance/`. It showed:

- `DaemonReloadResponse::new` puts a text before a longer text that starts with it, for `space` and for `file`, whatever order the entries are given in: `/srv/pero/spaces/team`, `…/team/portal`, `…/team/portal-eu/pero/report.yaml`, `…/team/portal/pero`, `…/team/portal/pero/nightly.yaml` in the space `team`, then the entry of the space `team-eu`.
- The example of section 7 of the specification, taken from `spec.md` by the program, is `to_string_pretty` of `DaemonReloadResponse::new` of its four entries in the order that section 7 names, and reads back as an equal value (two of the four checks of statement Z14).
- The six `description` texts that change have today 174, 41, 158, 162, 100 and 172 bytes, which are the old sizes of section 10 of the specification.

### For specification review: one statement, and one small correction

No test was written for either.

1. **The order of a text and a longer text that starts with it is held by no frozen test.** The specification, section 3.2 (“The order of the answer”): “A folder stands before every path below it. Because `-` is less than `/`, `S/portal` stands before `S/portal-eu/pero/report.yaml`”; the setting of the kind B cases says the same (“`P` is before every path under `P2`”), and the cases 214 and 220 and the example of section 7 (`team` before `team-eu`) rest on it. It is a property of `DaemonReloadResponse::new`, a function of `pero-contracts`, so a test of the crate could hold it today, and the scratch program shows that it holds. The frozen tests of 016 that call the function (cases 137, 138, 172 and 173) hold the order of texts that differ at a byte (`/z/B.yaml`, `/z/a-b.yaml`, `/z/a.yaml`, `/z/a/b.yaml`), of the spaces `a` and `b`, and of equal files; in none of them is one `file` the start of another `file` or one `space` the start of another `space`. 013 has no reload and 021 has no test. Design review 1 (point 1) says that every property of the example is already frozen by 016, “the byte order of case 137” among them; that holds for `-` before `/` and not for `team` before `team-eu`.
   - Against a test: the property is M4 of 016 (“compared as texts, byte by byte”), which 023 lists under “What does not change”; it follows from the usual comparison of two strings; and a test would make the freeze list of a task of words not empty.
   - For a test: 023 is the task with which such pairs become ordinary. Until now a `file` was a workflow file; with 023 it can be a source root or the folder of a space (case 214), and two backends owe that order.
   - My reading: P3 at most. It blocks nothing of the development of 023, which copies texts.
2. **Section 9, point 6, of the specification names fewer tests than read files of the repository; its conclusion stands.** It names 013, cases 90 and 91 (the root `Cargo.toml`, `CLAUDE.md`) and 010, case 81 (the sources of every crate but `pero-platform`, for the texts `unsafe_code` and `target_os`). See the next part for the others. None of them reads a file that this task edits.

### Files of the repository that a test reads

From search 6, at this head and with `git grep` on main 18f3b9d:

| Test | Reads | Touched by 023 |
| --- | --- | --- |
| 010, `contracts_foundation/workspace.rs` | The root `Cargo.toml`, `clippy.toml`, `CLAUDE.md`, every `Cargo.toml` under `crates/` and that of the acceptance crate; case 81: every `.rs` file under `crates/*/src` but `pero-platform`, for the texts `unsafe_code` and `target_os` | Only case 81 reads the two edited sources. No new text of sections 5.1 and 5.2 of the specification holds `unsafe_code` or `target_os` |
| 013, `contracts_api/workspace.rs`, cases 90 and 91 | The root `Cargo.toml`, `CLAUDE.md` | No |
| 014, `platform/workspace.rs` | The root `Cargo.toml`, `CLAUDE.md`, `crates/pero-platform` | No |
| 017, `platform_group_members/source.rs` | `crates/pero-platform/src` | No |
| 130, `config_main/general.rs` | `crates/pero-config/src` | No |
| On main only: `platform_open/source.rs` | `crates/pero-platform/src` | No |
| The harness, `tests/acceptance/src/exe.rs` | The path of the workspace, to find the built `pero` | No |

No test reads a file under `tasks/` or `docs/`.

### What was not run

- `scripts/check.sh` and the tests of the workspace: the step changes no source file and no test.
- The other two checks of statement Z14 (valid against the schema; `encode_response` and `decode_response`): the designer and design review 1 ran them, and the program of this step needs no `jsonschema` for what it had to show.
- Nothing on Linux.

### Leftovers

`target/acc-023/` in the task worktree, 128 KB of text, under `target/`, which git ignores: the outputs of the searches (`search1.txt` to `search4.txt`, `search1-main.txt`, `search3-main.txt`, `search4-main.txt`, `search3-lines.txt`, `search6.txt`, `search6-uses.txt`, `desc-all.txt`, `schema-gen.txt`, `reload-schema-uses.txt`, `two-dot.txt`, `kinds.txt`), `probe-out.txt`, `probe-err.txt`, `probe-exit.txt`, and `probe/` with its manifest, its lock file and one source file. The build output of the probe, 216 MiB, was removed with `cargo clean` in `target/acc-023/probe`. `cargo clean` at the root of the worktree removes the rest. No `rm` was run, nothing was left outside the worktree, and no process was left running. `target/design1-023/` and `target/dr1-023/` are as I found them.

## Development 1

Developer and contracts owner session, step 3, iteration 1, started at the head cc7730d. The branch stands on main 29ab853; main is 18f3b9d and was not merged (the publish does that). The change is commit 4bf4b67; this section is a second commit.

### What was done

The texts of sections 4 to 6 of the specification were copied into their places by a script, `target/dev1-023/apply.py`, which takes every “Old” and “New” block out of `spec.md`, checks that each old text stands exactly once in its file, and writes nothing when one does not. 23 replacements and 3 insertions:

| File | Items | Added | Removed | The design’s copies |
| --- | --- | --- | --- | --- |
| `crates/pero-contracts/src/api/daemon.rs` | RC1 to RC6 (for RC3 and RC4 the old text “in the source”) | 16 | 9 | 16 / 9 |
| `crates/pero-contracts/src/api/mod.rs` | RD1 | 17 | 14 | 17 / 14 |
| `tasks/016-contracts-api-workflows-daemon/spec.md` | RR1 to RR10, RC1 to RC6 in the code block of section 5.6 (for RC3 and RC4 the old text “in section 5.6 of 016”), RM1, RM2 | 35 | 19 | 35 / 19 |
| `tasks/016-contracts-api-workflows-daemon/test-cases.md` | RM3 | 2 | 0 | 2 / 0 |

Counted with `git diff --numstat main...HEAD`. All four pairs agree with the design. The diff of the specification of 016 has 17 hunks with `-U0` and 8 with the default context, that of `daemon.rs` 6 with `-U0`; the longest new line under `crates/` has 94 columns.

Nothing else changed: no file under `tests/acceptance/`, no other crate, no manifest, no lock file, not `CLAUDE.md`, not the specification or the test cases of 023.

### The comparison with the specification

`python3 target/dev1-023/apply.py verify` reads the blocks from `spec.md` again and the four files as they are committed: “checks: 26; problems: 0”. For each of the 23 replacements the new text stands exactly once in its file, as whole lines, and the old text is gone; for each of RM1 to RM3 the paragraph stands once, directly under its anchor line, with an empty line before and after it, RM1 and RM3 under line 3 of their files.

Two things about how the old texts were matched, neither a departure:

- **RR1** is a sentence at the end of a paragraph line, as the specification says (“One sentence is added after its last sentence; the rest of the paragraph stays”), so its old text was matched as the end of a line and not as a whole line. It stood exactly once.
- **RR3**: the old text is the first line of the new text (three points are added after it), so it stays in the file by design; every other old text is gone.

Every other old text was matched as whole lines and stood exactly once at cc7730d. No text was adapted, and there is no departure from the specification.

### The kind C cases

Outputs in `target/dev1-023/cases.txt`. `main` is 18f3b9d here, and `main...HEAD` compares with the merge base 29ab853.

| Case | Result |
| --- | --- |
| 30 | As expected: the two sources, `docs/open-questions.md`, the two files of 016 and four files of `tasks/023-contracts-reload-faults/` |
| 31 | No output, exit code 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` prints nothing too |
| 32 | The first command prints nothing (exit code 1 of `grep`); the second prints 16/9 for `daemon.rs` and 17/14 for `mod.rs` |
| 33 | The first prints nothing; the second prints 6 for each of the two files; the third prints 3 |
| 34 | 35/19 for `spec.md` and 2/0 for `test-cases.md` of 016 |
| 35 | Prints nothing |
| 36 | `scripts/check.sh` ended with “all checks passed”, exit code 0 (below) |

### What ran

On macOS, on the clean tree at 4bf4b67; outputs under `target/dev1-023/`.

- `scripts/check.sh` (`check.txt`): exit code 0, “all checks passed”. 59 test results, 2602 tests passed, 0 failed, 0 ignored. `contracts_api`: 85. `contracts_api_workflows_daemon`: 64. No test was added or changed, so the total is that of main 29ab853; main at 29ab853 was not run again for the count. The branch does not hold the target `platform_open`, which main got later.
- `cargo doc -p pero-contracts --no-deps --locked` (`doc.txt`): exit code 0, no warning.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.txt`): exit code 0, no warning.
- After the check, `pgrep -fl pero` found no process.

### What did not run

- Nothing on Linux itself; the Linux lint ran as a cross check on macOS.
- The check on the merge with main 18f3b9d: the publish step does it.
- The kind R cases 1 to 29 are the code reviewer’s; the kind B cases have no backend yet.

### The backlog of design review 1

The six P3 findings stay open; the change makes none of them, because sections 4 to 6 of the approved specification hold none of their texts:

- Finding 2 (a mark at A48 of 016; the notes for 150 and 222 in section 11 of 016 name only the cases 174 to 204): open. A48 and section 11 of 016 are untouched (decision D14).
- Finding 1 (a clause in B38 on how the text of an unreadable path is written): open. RR3 was copied as approved.
- Findings 3, 5, 4 and 6 (the entry of A3 for the person, the notes for 222, two gaps in the kind B cases, small corrections of the specification of 023): open. They are about the specification and the test cases of 023, which a developer does not change.

Also open, from the acceptance step: no frozen test holds the order of a text and a longer text that starts with it (P3 at most).

### Leftovers

`target/dev1-023/` in the task worktree, small text files: `apply.py`, `apply-out.txt`, `verify-out.txt`, `cases.txt`, `check.txt`, `doc.txt`, `clippy-linux.txt`. The build output of the check, of `cargo doc` and of the Linux lint is in `target/`; `cargo clean` removes all of it. No `rm` was run, nothing was written outside the worktree, and no process was left running.

## Publish

Developer session, step publish, attempt 1. No product code, no test and no specification was changed.

- **Merge.** `git fetch origin`, then `git merge origin/main` (5385f89) into the branch at 0c24d6e: clean, no conflict, the merge commit is 6ad9524.
- **Check.** `scripts/check.sh` on the merged tree, on macOS: exit code 0, “all checks passed”. 65 `test result` lines, 2956 tests passed, 0 failed, 0 ignored. Nothing was rerun. The four `platform_open:` lines (cases 24, 25, 43, 44) each say “2 of 2 rounds passed”. Output: `target/publish-023/check.txt`.
- **Linter.** `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning (`clippy-linux.txt`).
- **Build.** `cargo build --workspace --locked`: exit code 0 (`build.txt`).
- **Acceptance tests.** `git diff --name-status origin/main...HEAD -- tests/acceptance/` prints nothing. Against origin/main the branch changes `crates/pero-contracts/src/api/daemon.rs`, `crates/pero-contracts/src/api/mod.rs`, `docs/open-questions.md`, `spec.md` and `test-cases.md` of `tasks/016-contracts-api-workflows-daemon/`, and adds the six files of `tasks/023-contracts-reload-faults/`.
- **Leftovers.** `target/publish-023/` in the task worktree: `fetch.txt`, `merge.txt`, `check.txt`, `clippy-linux.txt`, `build.txt`, and the files written after this commit (the body of the pull request, the log of the Linux run). The build output is in `target/`; `cargo clean` removes all of it. No `rm` was run and no process was left running.
