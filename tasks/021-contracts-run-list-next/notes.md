# 021-contracts-run-list-next: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 021-contracts-run-list-next` at the end of `docs/open-questions.md`. Nothing else is changed in this step: the edits of `tasks/013-contracts-api/spec.md` and of the four comments in `crates/pero-contracts/` are the development step’s, and the specification gives their exact text.

### What the design settles

- Nine places of 013 and four comments of the source, in two halves and one note. Run list (RL1 to RL4): rule B11, the comments of `RunListRequest::after` and `RunListResponse::next`, one word of D13. Step log (SL1 to SL4): rules B15 and B17, the comments of `RunLogResponse::next` and `RunLogResponse::more`. Neither half (NT1): the number of files in the note for 110 and 111.
- The old and the new text of each stand one under the other in sections 3.1, 4.1 and 5 of the specification, not in a table of two columns: the new B11 has five numbered points, and the developer copies the text between the fence lines as it is.
- Not changed, after a look at each: B9, B10, B12 to B14, B16, B18 to B20, D15, the comment of `ended`, every comment of `RunLogRequest`, the examples, and the module documentation of `pero_contracts::api`.
- The three additions to 016 of design review 1 of 134 (finding 3) are out; proposed `023-contracts-reload-faults` (specification, section 10).
- No frozen acceptance case changes and no schema file exists; four generated `description` texts change (specification, sections 8 and 9).
- No case of kind A or U. 35 cases: 28 of kind R, 7 of kind C.

### What came from a run

One scratch crate, `target/design1-021/probe/`, with a workspace of its own, a path dependency on `crates/pero-contracts`, and copies of `RunListRequest`, `RunListResponse` and `RunLogResponse` that differ from the source only in the four new comments. Built offline with a target folder of its own and run under an alarm, twice: once with a first wording of the two run list comments (`build-1.txt`, `run-1.txt`) and once with the wording of the specification (`build-2.txt`, `run-2.txt`). All four ended with the exit code 0, and the numbers below are those of the second run. It showed, with `schemars` 1.2.3:

- The description of a member is its comment without the `///` prefixes, with one line feed at each line break of the source. An empty `///` line gives two line feeds. The name of a type becomes its `title`.
- The four old descriptions have 80, 74, 52 and 90 bytes and one line each. The four new ones have 245, 325, 166 and 315 bytes and three, four, two and four lines.
- For each of the three types, the schema of the copy with the new comments and the schema that the crate generates today are equal as values but for these descriptions; no other member differs. The `diff` of the pretty-printed schemas has two changed lines for `RunListRequest`, two for `RunListResponse` and four for `RunLogResponse`: each old description line and its new one.
- Comments of several lines exist today (`RunLogRequest` and three of its members), and their descriptions hold line feeds.

Also run, as commands in the worktree:

- The searches of section 8 of the specification (below).
- A simulation of the development, `sim.py`: it reads the nine pairs of old and new text out of `spec.md`, finds every old text exactly once in the file it belongs to (the four comments once in 013 and once in the source), and writes copies of 013 and of the two source files with the new texts and the three marks to `sim/`. Against those copies the patterns of the cases 31 to 33 give what the cases expect: no old text, each new comment once in the source and once in 013, and `at most 1 002 files`. The copies differ from the files of the branch in 2 removed and 7 added lines of `requests.rs`, 2 removed and 6 added lines of `log.rs`, all `///` comments, and in twelve hunks of 013, the twelve of case 11.
- The commands of the cases 30 to 33 of `test-cases.md`, on the branch before development: the pipelines have no error; the patterns for the old texts find exactly the places that the task changes (the source lines 192 and 240 of `requests.rs`, 109 and 111 of `log.rs`; the lines 67, 607, 624, 694, 696, 919, 926, 928 and 1268 of 013), and the patterns for the new texts find nothing yet. The filter of case 30 lets a line through that is no `///` comment (tried on five made-up diff lines).
- The width of the new comment lines: at most 94 columns with their indent of four spaces. The workspace has no `rustfmt.toml`, so `cargo fmt` leaves comments as they are.

### What came from reading

- The specification of 013 (sections 2, 5.8, 5.9, 6 “Schemas” and “Workspace”, 7, 8, 11, 12) and its test cases; the merged source of `crates/pero-contracts/src/api/` (`requests.rs`, `log.rs`, `mod.rs`, `command.rs`, `tests.rs`).
- The specifications of 114 (D3, D7, D9, HS1 to HS4, HO1 to HO9, HE1 to HE7, HU1, HU2, HC1 to HC4, section 12, A2, A4, A12) and of 112 (D2, D8, section 6, FI, TL, FW, SR, SC and VR statements, section 12 with “Rulings”, “Contracts” and N1 to N15, A1, A8), their design reviews 1 and 2, and the test cases that the specification cites (114: 55 to 60; 112: 59 to 61, 79).
- That the store keeps the new rules: W6 and W9 of the specification were reasoned from those statements, not run. So was the one exception of W9 (a note whose length is near the largest number, 112, A8).
- Design review 1 of 134, finding 3, and B38 to B41 of 016, for section 10.
- `docs/concept.md` (“API and MCP”, “Investigation commands”, “Run folder”, “Logs”): it does not speak of pages of the run list or of a bound on a read; both are assumptions of 013, 114 and 112. `docs/later.md` only for the archive that continues the run list.
- The board, as a read-only copy of `git show board:tasks/board.md` under `target/`: 151 depends on 021; the id 022 is taken.

### The searches of section 8

Run in the worktree on the head of the branch. The acceptance step repeats them.

```sh
# 1. The old comment texts: expected in requests.rs and log.rs of pero-contracts only.
for t in 'The last run of this answer' 'Only the runs that follow this one' \
  'The position to send as' 'a limit ended the answer' 'holds entries from' \
  'when more runs follow'; do
  echo "== $t"
  grep -rl -F --exclude-dir=node_modules --exclude-dir=target -e "$t" tests crates scripts docs .github
done

# 2. Where a test takes a description out of a schema: expected only checks that it is
#    a text that is not empty (is_a_text, is_text, trim().is_empty()), and two
#    is_none() checks of a workflow member in contracts_api_workflows_daemon/views.rs.
grep -rn -E 'get\("description"\)|\["description"\]' tests/acceptance --include='*.rs'

# 3. Every use of next and more in the frozen tests of 013 and 016: expected forms only
#    (member lists, examples, next: None of test backends, the helper largest_answer).
grep -rn -E '\bnext\b|\bmore\b' --include='*.rs' \
  tests/acceptance/tests/contracts_api tests/acceptance/tests/contracts_api_workflows_daemon

# 4. The run list and the run log in the tests of the server, the stub and the skeleton:
#    expected no output.
grep -rn -E 'RunList|RunLog|run_list|run_log' \
  tests/acceptance/tests/api_stub tests/acceptance/tests/api_server \
  tests/acceptance/tests/skeleton tests/acceptance/src

# 5. Schema files in the repository: expected only Rust files that generate or test schemas.
git ls-files | grep -i schema
```

After development the first search still finds “The position to send as” in `log.rs`: the new comment of `next` begins with the same words.

### Left under `target/`

Everything is under `target/design1-021/` in the task worktree, which git ignores. Nothing was deleted, and nothing was written outside it.

- `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`): the scratch crate.
- `probe-target/`: its build output.
- `build-1.txt`, `run-1.txt`, `build-2.txt`, `run-2.txt`: the output of the two builds and of the two runs.
- `out/`: the generated schemas, `old-*.json` and `new-*.json`, and `diff-*.txt`.
- `grep-description.txt`, `grep-next-more.txt`: search output.
- `sim.py`, `sim/`: the simulation of the development, with the three copies and their diffs.
- `case-commands.sh`, `case-commands.out`: the commands of the cases 30 to 33 as `test-cases.md` gives them, and their output before development.
- `102-marks-of-101.diff`: how 102 marked its changes of 101.
- `board.md`, `board.err`: the read-only copy of the board.

`cargo clean` in the worktree removes `target/` with all of it; the main session removes the worktree after the merge.
