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
