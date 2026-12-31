Verdict: approved

# Code review 1: 030-contracts-reload-open-points

Reviewed: the local diff `git diff origin/main...HEAD` of the branch `task/030-contracts-reload-open-points` at `6064e3f` (the work is `62bdca5`), against main `40cd2fb`. Nothing is pushed.

No finding of level P0, P1 or P2. Three findings of level P3, for the backlog. `scripts/check.sh` is green: “all checks passed”, exit code 0, 3 951 tests passed, none failed, none ignored.

## Findings

### F1 (P3). The specification still fixes lines of `mod.rs` that the source does not have

`tasks/030-contracts-reload-open-points/spec.md`, section 4.2 (lines 161 to 169, and the count in line 179) and T2 (line 271); `test-cases.md`, reading case 23 (line 86) and command case 40 (line 108). Against `crates/pero-contracts/src/api/mod.rs`, lines 196 to 203. Reference: T2; design review 1, finding F4.

The source has the wording that finding F4 of the design review asked for, so section 4.2, T2 and the two cases state lines and a count (`13 9`) that the branch does not have (`10 6`), and “three of the twelve old lines stand unchanged” is six now. The departure is recorded in `docs/open-questions.md` (line 1216) and in the notes (lines 212 to 216), but `spec.md` itself carries no mark, so a reader of the specification alone is misled. Resolved by a marked note at section 4.2, T2 and the cases 23 and 40, by the designer, at the latest in the next contracts task that touches `api/mod.rs`. It is no finding against the code: see point 1 below.

### F2 (P3). “so is a file for whose workflow there is no next version number” says more than the rule

`crates/pero-contracts/src/api/mod.rs`, line 195, which is line 161 of `spec.md`, section 4.2, copied as T2 asks. Reference: V4; B39, step 3 (c), as AM12 words it; kind B case 239.

The sentence stands after “In the last two cases the environment layer is run first, and a file with findings is rejected”, and the last two cases are a record that follows a file with the accepted bytes and a new or changed file. Only the second needs a next version number: by V4 and case 239 a file with the accepted bytes is left alone or taken by its record at the version 4294967295 too. Read as it stands, the sentence rejects that file. The fault is in the text of the specification, not in how it was copied. Resolved by “so is a new or changed file for whose workflow …”, together with F1.

### F3 (P3). Ten seeded faults pass every test

`crates/pero-contracts/src/api/workflow_daemon_tests.rs`, the lists of the tests at the lines 577 to 726; the frozen lists of `tests/acceptance/tests/contracts_reload_open_points/` are named for the record only. Reference: O1 and M4 as AM5 words it (the first six), R2 and W2 (the last four), R5.

Of 70 faults that I seeded, 10 were caught by no test of the branch, old or new. All are a matter of taste and none shows a gap near the code of this task: the line that sorts is the line of main, the two keys are compared by the derived order of `SpaceName` and of `Option<String>`, and `file` has the two serde attributes of every optional member of the crate, so each fault needs a comparator, a filter or a reading function where the branch has none. The design review gave its two neighbours (its F3) the same level.

| Fault | What no list holds | One entry that closes it |
| --- | --- | --- |
| The spaces compared without their `_`; `-` and `_` of a space compared alike | Two spaces that differ in a `_` (a name may hold one, `ids.rs`) | The spaces `team-b`, `team_a`, `team_b`, `teama` in the list of the test for F3 (b) |
| The files compared in UTF-16 units | A character above U+FFFF beside one from U+E000 to U+FFFF | Two files that differ in U+FF5E and U+10000 |
| Runs of digits compared as numbers | Two texts that differ in the length of a number | `/x/file10.yaml` beside `/x/file9.yaml` |
| `new` drops an entry without a file whose outcome is not `removed`; `new` gives such an entry the empty text | An entry without a file that is `accepted` or `rejected`, given to `new` (O1: “every entry of the list as it was given”; R5 holds it for reading and writing only) | One such entry in a unit list |
| A relative text refused on reading; the text trimmed on reading; an ending `/` cut on reading; an ending `/` cut on writing | A text that is not an absolute path without blanks and without an ending `/`, other than the empty one (R2: “kept as it is. Nothing of the text is checked”) | A round trip of `pero/x.yaml`, of ` /a ` and of `/a/` |

## Notes, no finding

- **The two unit tests of F3 carry five faults alone.** An entry without a file compared as the empty text, as `/`, placed after the empty text, or placed directly after `/`, is caught only by `a_reload_answer_puts_an_entry_without_a_file_before_one_with_the_empty_text`; the spaces compared without `-` only by `a_reload_answer_compares_the_spaces_with_their_hyphens`. No frozen case catches any of the five. The two tests are the developer’s and not frozen, so a later change of that file must keep them.
- **An unstable sort** is caught by no unit test, only by the frozen long lists: case 11 of 030 and case 172 of 016. The unit lists are too short for the standard library to reorder them. That is enough.
- **`crates/pero-api/src/stub/reload.rs`, line 260**, “a record without one is left alone”: the branch at line 268 cannot be reached, because `Stub::new` and `set_folder` refuse a seed whose folder is stated and whose space has a record without `source_file` (SC2, check 7), and the comment is not what B39 says since AM13. Section 14 of the specification gives both to the task proposed as `165-api-stub-reload-no-file`, and X4 forbids a sixth changed line here.
- **`workflow_daemon_tests.rs`, line 717**, the text `T1N`, is longer than 100 columns. It is a string that `rustfmt` leaves and `cargo fmt --check` accepts; T2 speaks of `daemon.rs` and `mod.rs` only.

## The seven points

### 1. The departure on F4: the wording is right, a note is enough

No finding against the code; F1 (P3) against the specification.

- **Against the rules.** Step 4 of B39 as AM13 words it (`tasks/016-contracts-api-workflows-daemon/spec.md`, line 911) has two second conditions: for a record with a file, that the file “is neither a path that this reload rejected nor a path below one”; for a record without one, that “step 1 of this reload rejected nothing in the space, neither a file that fails layer 1 nor an unreadable path”. Section 4.2 said “A workflow is removed exactly when …” of every workflow, which read alone removes a record without a file whenever no file names it and so contradicts its own next sentence, N3 and the cases 228, 229 and 234; and it left out “in that space”, which N4 (“A rejected path in another space keeps nothing”) and case 236 need. The source says both as the rule does.
- **How far it departs.** By script against section 4.2: the words differ in exactly two insertions, “whose record names a file” and “in that space”. Of the sixteen lines after the anchor line 194, eight are those of 4.2 (195 and 204 to 210, the whole second point); 196 to 203 break at other places, the longest at 93 columns. Every other line of the file is as on main. `daemon.rs` is section 4.1 line for line.
- **What contradicts the source now.** Section 4.2, T2, reading case 23 and command case 40. No frozen test reads the module documentation or a line count (searched in the three targets). The departure is the resolution that finding F4 names (“here or in the next contracts task that touches the module”), the main session asked for it, and it is recorded as an assumption. So no specification review round is needed: no rule, no type and no frozen test moves. A marked note in `spec.md` is enough (F1).
- **For the integration tester.** Command case 40 is the only expected value of kind C that moves: measured `19 9` for `daemon.rs`, `10 6` for `mod.rs`, `5 5` for the stub. Of kind R, case 23 holds but for the lines 196 to 203, with the sixteen lines and the anchor as it says. The cases 35, 39, 41, 42 and 43 give what they say (run).

### 2. The type and its serialization: as section 4 and “Contracts” ask

No finding. `file` is the second member, an `Option<String>` with `#[serde(default, skip_serializing_if = "Option::is_none")]`, and `deny_unknown_fields` stays. Measured with a probe in a scratch copy, against the type of main compiled beside it:

- 1 458 entries with a file (3 spaces, 6 files, 3 workflows, 3 outcomes, 3 versions, 3 lists of findings), and a whole answer, are written by `to_string`, `to_string_pretty` and `to_vec` with exactly the bytes that the type of main writes.
- An absent member and `null` read as `None`; the empty text, a relative text, a text with blanks and one with an ending `/` are kept as they are; a number, a fraction, a boolean, a list and an object are refused; so are a second `file` and the unknown member `path`; the member reads at any place of the object.
- The schema is generated by `schemars`: `additionalProperties` is false, `required` is `space`, `outcome`, `findings`, and `file` has the type `["string","null"]`, the new comment as its description and no default.

### 3. `DaemonReloadResponse::new`: the line of main, and the tests hold it

F3 (P3). The line that sorts is unchanged; `None` is less than every `Some`, so an entry without a file stands first in its space, and the stable sort keeps the given order of such entries, which is the order of their workflows that N6 asks of a backend. Of 40 faults of the order, 34 were caught and 6 survived: the table is below.

### 4. The five lines of the stub: only `Some(…)`, and the 83 tests would notice

No finding. `git diff --numstat` gives `5 5`, and the diff holds the lines 84, 248, 279, 295 and 313, each with the same value in `Some(…)`. The five lines are the ones that section 12 and X4 name, without which the workspace does not compile. I put `None` and then `Some` of the empty text at each of the five sites: all ten are caught, each by 9 to 27 cases of `api_stub_reload`, and the sites 1 to 4 by unit tests of `pero-api` too. The 83 tests compare the values read from the body, not its bytes: with `file` moved to the fifth place of the object all 83 still pass. The bytes are held by the cases 3, 12 and 13 of 030 and 138, 140, 143 and 173 of 016, and by the probe of point 2.

### 5. The thirty amendments: exact, and consistent

No finding.

- **Exact.** I applied AM1 to AM30 to the documents of main with the design reviewer’s script, which was written before development, and compared the result with the branch: no difference in the six files, byte for byte. The marks of 030 count 15, 3, 2, 1, 5 and 1 (case 43). I read every changed part by eye against sections 7 and 8: nothing else changed. `spec.md` and `test-cases.md` of 030 are as the design left them.
- **Consistent.** I worked the kind B cases 222 to 241 by hand against B38 to B41 and M4 as amended: every expected entry and every expected state follows. By the reading of case 32 no amended sentence asks anything new of the 48 cases of 016 and 023, and the frozen targets pass with the lines of section 10.1 alone. T3 holds: the code block of section 5.6 of 016 and the source say the same, line for line.
- **If the person chose rule (ii) or (iii) of A3.** No executable code and no test of this branch would change. The type, `new`, the five lines of the stub, the unit tests and the 18 new cases say nothing about when a workflow whose record has no file is removed, and the stub never meets such a record. What would change is one sentence of the module documentation, `mod.rs` lines 198 to 200, which is source and so a contracts task after the merge, and the documents: AM13, AM14, AM23, AM30, N3, N4, N7 (which holds under neither), the third thing that section 3 lets a client rely on, note 2 for 222, the kind B cases 228, 229, 234 and 236 and the reading cases 31 and 33.

### 6. The unit tests test what they name

No finding. Case 19 is the two changed lines, 57 and 558 of main (590 on the branch). `a_reload_answer_puts_an_entry_without_a_file_first_and_a_text_before_a_longer_one` is the list and the expected order of case 20, and asserts by the versions that the two entries without a file kept their given order. `an_entry_without_a_file_is_read_from_an_absent_member_and_from_null` is case 21: it fails for an entry written with `null`, written with the empty text, and for `null` refused on reading. Each of the two tests for F3 fails for its fault and is the only test that does (see the notes above); the first gives the empty text before and after the entries without a file, in two lists.

### 7. Code rules

F2 (P3) for one sentence of the module documentation; nothing else. The added lines of the three product files hold no `unwrap`, `expect`, panic or print macro, no error type is added, and the lint with `-D warnings` is clean for macOS and for the Linux target. No manifest and no `Cargo.lock` changed, so no dependency is new. The new unit tests use no time, no network and no file. The other comments of `daemon.rs` are true to the rules: N5 for `file`, N6 for `files`, O2 and O4 for `new`.

## Seeded faults

All in the scratch copy `target/cr1-030/ws/`, chosen at run time by an environment variable, so one build served every run; three were compiled in. For each fault: the unit tests of `pero-contracts` and of `pero-api` and the targets `contracts_reload_open_points`, `contracts_api_workflows_daemon` and `api_stub_reload`. Without a fault the copy passes, before and after: 8, 83, 64, 18, 105 and 171 tests.

| Group | Seeded | Caught | Survivors |
| --- | --- | --- | --- |
| The order of `new` | 40 | 34 | 6 |
| Writing and reading `file` | 15 | 11 | 4 |
| Equality of two entries | 2 | 2 | 0 |
| The five sites of the stub, `None` and the empty text | 10 | 10 | 0 |
| Compiled in: `alias = "path"`, `minLength` 1 in the schema, `file` as the fifth member | 3 | 3 | 0 |
| **All** | **70** | **60** | **10** |

- **Order, caught:** entries without a file last in their space; an unstable sort; the workflow, the version or the outcome as a third key; files compared as paths by their parts; the file before the space; a longer text before the text that it starts with, for files and for spaces; no sort; the space alone; entries without a file by workflow, up and down, and by version; no file as the empty text, as `/`, after the empty text, after `/`; spaces without `-`; entries without a file before all spaces; spaces or files by their length; files without case; everything, the spaces or the files in the opposite order; entries with equal keys dropped, all of them or only those without a file; entries with equal keys in the opposite order, those without a file or those with one; a `/` put after the space or after the file; files without `-`; spaces by their part before the first `-`.
- **Order, survivors:** spaces without `_`; `-` and `_` of a space alike; UTF-16 units; digits as numbers; `new` drops, or gives the empty text to, an entry without a file that is not `removed`.
- **Writing and reading, caught:** `None` written as `null` and as the empty text; the empty text left out; the empty text read as `None`; `null` refused; a number, a boolean, a list and an object read; the text written or read in lower case (case 82 of 155 alone).
- **Writing and reading, survivors:** a relative text refused; the text trimmed; an ending `/` cut on reading and on writing.
- **Compiled in:** the alias by case 7 of 030 alone, the schema by case 17 alone, the place of the member by five cases of 030, four of 016 and one unit test.

The outputs: `target/cr1-030/10-order-faults.out`, `11-write-read-faults.out`, `12-stub-faults.out` and one log for each fault.

## The main session’s own checks

I found the same: the tree is clean; `git diff --exit-code 04d56f5 HEAD -- tests/acceptance/` exits 0; since the freeze the branch changes exactly twelve files; the frozen files differ from main in the lines of section 10.1 and in the seven new files; no manifest, no `Cargo.lock` and nothing of `crates/pero` changed (case 41 exits 0); `git diff --check` is clean; no `unwrap`, `expect`, panic or print macro among the added product lines.

## What I ran

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- In the worktree: `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed. Then `scripts/check.sh`: green, as above; in it `contracts_reload_open_points` 18, `contracts_api_workflows_daemon` 64, `api_stub_reload` 83 and `contracts_api` 85. Then `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning.
- The commands of the cases 35 and 39 to 43, the freeze check, and three read-only scripts of my own under `target/cr1-030/`.
- In the scratch copy: the same guard first (1 passed), the probe of point 2, and the 70 faults.

## What I did not run

- Anything on Linux but the lint for the Linux target.
- `bun run check` by hand: nothing of the dashboard is touched, and `scripts/check.sh` ran what it runs.
- The kind B cases 222 to 241 against a backend: none serves a record without a file yet. I worked them by hand; 165 and 222 are to freeze them.
- The 26 faults of the acceptance test author one by one: my 70 include their neighbours, not a repeat of each.
- No `pero` binary was started by hand.

## Leftovers

No `rm` was run. Everything of mine lies under `target/cr1-030/` in the worktree, which git ignores: the logs and outputs, three scripts (`changed_parts.py`, `compare_41_42.py`, `sum_faults.py`), `main-docs/` (the four task folders of main), `applied/` (the six documents with the amendments applied) and `ws/` (the copy of the sources with the fault switch). `cargo clean` in `ws/` removed its build output, 36 985 files and 3.4 GiB; 30 MB are left. The worktree’s own `target/` holds the build output of the check and of the Linux lint. I ran the design reviewer’s `target/dr1-030/apply_am.py` unchanged, with my own output folder. Nothing of the worktree’s tracked files, of the main checkout or of another session’s files was changed, and a `.DS_Store`, if there is one, was not touched.
