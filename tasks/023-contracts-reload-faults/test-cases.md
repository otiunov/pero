# 023-contracts-reload-faults: test cases

Design pass 1, iteration 1. The statement numbers Z1 to Z17 refer to `spec.md`, section 8; RR1 to RR10 are the items of its section 4, RC1 to RC6 and RD1 those of its section 5, and RM1 to RM3 those of its section 6. “016” is `tasks/016-contracts-api-workflows-daemon/spec.md`, and its test cases are `tasks/016-contracts-api-workflows-daemon/test-cases.md`.

The cases 1 to 36 are the cases of this task. The cases 205 to 221 are cases for a backend: they go on after the cases 174 to 204 of 016 and are not tests of this task.

Task 030-contracts-reload-open-points added the cases 222 to 241 of kind B in its own `test-cases.md`. Two of them are the cases that design review 1 of this task found missing here (finding 4): case 222, the reload after case 215 with the folder readable again, belongs to the table “An unreadable path at the place of a folder”, and case 223, the second reload of case 220, to “The order of the files, and a second reload”, where case 221 leaves case 220 out. No row of this file changed.

Kinds:

- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, the files of that worktree, and the rules and cases of 016 that a case names. There is no pull request at that step.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **B**: a case for a backend, as 016 defines the kind. It fixes what the rules B38 to B41 mean for one starting state. No function of `pero-contracts` can run it, so the acceptance test author, the developer and the integration tester of 023 write and run nothing for it. **155 writes each such case as a test of its stub, and 222 as a test of the daemon**; the column “Run by” says so for every case. The code reviewer of 023 reads each case against the rules (case 29).

**There is no case of kind A and none of kind U.** The task changes sentences and no type. No function of the crate can check a rule of section 7 of 016, as 016 says itself, and no test of the repository holds the text of a comment or of a schema description (specification, section 9). A test that held one of the new sentences would freeze its wording; none is written. The shape of the new entries, a `rejected` entry without `workflow` and `version` and with a finding of the layer `file`, is already held by frozen tests of 016 (specification, section 3.5).

**The task needs no acceptance target.** The acceptance step consists of this, and of nothing else:

1. Read sections 9 and 10 of the specification.
2. Repeat the four searches below on the head of the task branch. They must show what section 9 says.
3. Write under “Acceptance tests” in `notes.md`: no test was added, none was changed, and the list of files under `tests/acceptance/` is empty. The main session records the head commit and that empty list for the freeze check.
4. If a search finds a test that holds an old text or the old meaning, that is a finding against the specification. The author changes no test: the task goes back to the designer with the name of the test.

```sh
# search 1: the old texts stand only in the two source files (14 lines: 9 in daemon.rs, 5 in mod.rs)
grep -rn -F -e 'rejected or found gone' -e 'What a reload did with one workflow file' \
  -e 'if the workflow has one' -e 'The file failed the check' \
  -e 'names too, and what the reload did' -e 'found changed, new, broken or gone' \
  -e 'the file that the workflow' -e 'A file that is accepted as it is has no' \
  -e 'each with a finding that names every other one' -e 'the file of its record was not rejected' \
  -e 'A rejected file changes nothing' -e 'rejected file is part of a success' \
  -e 'every file that was accepted or rejected and one for every workflow' -e 'of those spaces agree' \
  crates tests scripts .github

# search 2: a schema test asks of a description only that it is a text that is not empty
grep -n -F 'description' tests/acceptance/tests/contracts_api/schemas.rs \
  tests/acceptance/tests/contracts_api_workflows_daemon/schemas.rs

# search 3: the files under tests/acceptance that name the reload (12: two of access, ten of
# contracts_api_workflows_daemon); read what each does with an answer
grep -rln -e 'daemon_reload' -e 'ReloadOutcome' -e 'ReloadedFile' -e 'DaemonReload' tests/acceptance | sort

# search 4: nothing of the stub, the server, the skeleton or the harness names the reload (no output)
grep -rn -F -e 'daemon_reload' -e 'DaemonReload' tests/acceptance/tests/api_stub \
  tests/acceptance/tests/api_server tests/acceptance/tests/skeleton tests/acceptance/src
```

## Cases of this task

### The texts in their places

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The task worktree after development | Read the first paragraph of section 7 of 016 | Its last two sentences are the new text of RR1, character for character: the sentence on the cases 174 to 204 as on main, then the sentence on the cases 205 to 221, which names 155 and 222, and the mark “(The last sentence is of 023.)”. The rest of the paragraph is as on main | Z1 | R |
| 2 | The same | Read the row of `daemon_reload` in the table of the daemon commands of 016 | The second cell is the new text of RR2, with “one for every unreadable path” and “one for a space that the reload cannot read”, and with its mark. The three cells `none` are as on main | Z1 | R |
| 3 | The same | Read rule B38 of 016 | The head and its first three points are as on main. Three points follow, the new text of RR3, each indented by two spaces: the folder of the space and “below”, with the mark; the unreadable path, which names 134 and 222; and “cannot read a space” | Z1 | R |
| 4 | The same | Read the head and the four steps of B39 | The head is the new text of RR4: it names the unreadable paths among what the reload depends on, and ends with the sentence on a space that the reload cannot read and the mark. Step 1 is RR5. Steps 2 and 3, with (a), (b) and (c), are as on main, word for word. Step 4 is RR6: “is neither a path that this reload rejected nor a path below one”, with the mark | Z1 | R |
| 5 | The same | Read the paragraph after the steps of B39 and its points | The paragraph and five points, the new text of RR7. The first, the second and the fourth point are as on main. The third has “fails layer 1, is an unreadable path, lies below one, or is rejected under another name”. The fifth is new and ends with the mark | Z1 | R |
| 6 | The same | Read rule B40 | The head is RR8, with the sentence on an unreadable path before the sentence on a removed workflow, and the sentence on a space that cannot be read at its end. The second point is RR9. The first, the third and the fourth point and the paragraph “Two records can have one path …” are as on main | Z1 | R |
| 7 | The same | Read rule B41 | It is the new text of RR10. Its first two sentences and the sentence “A second reload …” are those of main, word for word. It ends with the mark | Z1 | R |
| 8 | The same | Read the code block of section 5.6 of 016 | The comments of `DaemonReloadRequest`, `ReloadOutcome`, `Rejected`, `ReloadedFile`, `file` and `files` are RC1 to RC6, line for line; a comment of a type starts in the first column, and a comment of a member or of a value is indented by four spaces. Every other line of the block is as on main, among them the comments of `Accepted`, `Removed`, `workflow`, `version` and `findings` | Z2 | R |
| 9 | The same | Read `crates/pero-contracts/src/api/daemon.rs` | The six comments are those of case 8, line for line. The comment of a type stands directly above its `#[derive(…)]` attribute, and the comment of `Rejected`, of `file` and of `files` directly above the value or the attributes of the member. The derives, the attributes, the types, `as_str`, `Display` and `new` are as on main | Z3 | R |
| 10 | The same | Read the part “The daemon commands” of the module documentation in `crates/pero-contracts/src/api/mod.rs` | The two points on `daemon_reload` are those of RD1, line for line: the first has fourteen lines and the second seven; each first line starts with `//! - ` and the others with `//!   `. They stand between the point on `daemon_status` and the point on `secret_names`, which are as on main. The first sentence of the module documentation, which names 013 and 016, is as on main | Z4 | R |
| 11 | The same | Read the head of 016 and the paragraph after the code block of section 5.6 | The pointer line RM1 stands as a paragraph of its own directly under the line “Design pass 1, iteration 2. …”, with an empty line before and after it. The paragraph RM2 follows the sentence “`AccessLevel` is that of 013; …”, with an empty line before and after it | Z1 | R |
| 12 | The same | Read the head of the test cases of 016, and the local diff of that file | The paragraph RM3 stands directly under the line “Design pass 1, iteration 2, which resolves …”. The diff of the file holds that paragraph and one empty line, and nothing else: no row of a table changed | Z6 | R |
| 13 | The local diff of `tasks/016-contracts-api-workflows-daemon/spec.md` | Read every hunk | Eighteen changed places, these and no other: RM1; the six comments of section 5.6; RM2; and in section 7 the first paragraph, the row of `daemon_reload`, the three new points of B38, the head, step 1 and step 4 of B39, the paragraph after the steps with its third and its fifth point, the head and the second point of B40, and B41. They are seventeen hunks with `git diff -U0` and eight with the default context. Untouched: D43, A41 and A46 to A48, steps 2 and 3 of B39, M4, the examples `Ex23` and `Ex27`, section 11 and every note for another task | Z1, Z2 | R |
| 14 | The local diff of `crates/` | Read it | Two files, `src/api/daemon.rs` and `src/api/mod.rs`. Every removed and every added line is a `///` or a `//!` comment. No type, member, variant, attribute, constant, function or test changes; no other file of the crate, no other crate and no `Cargo.toml` is in the diff | Z5 | R |

### What the new texts say

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 15 | The new step 4 of B39, the new points of B38 and the paragraph after the steps | Try three states against them, in the setting of the kind B cases: (1) `P/pero` is unreadable and the record of `nightly` names `P/pero/nightly.yaml`; (2) `P/pero` is unreadable and the record of `report` names `Q/pero/report.yaml`, which is gone; (3) `P` is unreadable and the record of `report` names `P2/pero/report.yaml`, which is gone | (1) `nightly` is kept: the file of its record lies below a rejected path, so the second condition of step 4 fails. (2) `report` is removed: no file names it, and its file is neither `P/pero` nor below it. (3) `report` is removed: the text of `P2/pero/report.yaml` starts with the text of `P`, but a `-` follows and not a `/`, so it is not below `P`. These are the cases 211, 213 and 214 | Z7 | R |
| 16 | The new B38 to B41, and the cases 174 to 204 of 016 | Read what each changed sentence asks of a reload in which no path and no space is unreadable | Nothing new. Step 1: the added sentences speak of unreadable paths. Step 4: for a rejected workflow file the new condition is the old one, because no file of a record lies below a file. The head of B39: the added sentence speaks of a space that cannot be read. B40: the two added sentences speak of an unreadable path and of such a space; the point on `rejected` is the old rule for a file that fails layer 1. B41: the added sentences speak of the two. So every expected entry and every expected record of the cases 174 to 204 stands, and the test cases of 016 change in nothing but the pointer line | Z8 | R |
| 17 | Step 1 of B39, the head and the second point of B40, and the cases 205 to 210 | Read the entry of an unreadable path in each case | Exactly one entry for the path, `rejected`, with the findings `FU`. `workflow` and `version`: `nightly` and 2 in the cases 205 and 207, where the record of `nightly` names the path after the reload; none in case 206, where the record went to the file in `Q`; none in the cases 208 and 209, where no record names the path; none in case 210, where two records name it. In case 209 the unreadable path does not keep the file beside it from being accepted. The results of the readable files in the cases 206 and 207 are those that 016 gives when the file of the record is broken or gone (its cases 192 and 187): steps 2 and 3 do not see the unreadable path | Z9 | R |
| 18 | The head of B39, the head of B40 and B41, and the cases 218 to 220 | Read what a reload does with a space that it cannot read | No step is taken: no record of the three starts of case 218 changes, also the one that names a path outside the folder. The space has exactly one entry, `rejected(S, –, –; FS)`. The command succeeds with a request that names the space (case 218) and with one that names none (case 220), and in case 220 the other space is reloaded as if it were alone. When the folder can be read again, the reload does what it would have done (case 219) | Z10 | R |
| 19 | B41 as RR10 words it, and case 221 | Read the two promises of B41 with the additions | A second reload with nothing changed lists every unreadable path and every space that cannot be read again, with the same entry, and accepts, removes and changes nothing. An answer without a `rejected` entry cannot come from a reload that met an unreadable path or a space that it could not read, because each has exactly one `rejected` entry (B40); so such an answer means that the folders were read and agree with the workflows | Z11 | R |
| 20 | Sections 3.3 of the specification and the new rules | Read the eight points, each against the rule it names; then try each of the six forbidden answers against the rules | Each point follows from its rule. No forbidden answer is allowed, each by the sentence that section 3.3 names | Z12 | R |
| 21 | RC1 to RC6 and RD1, and the new B38 to B41 | Read each sentence of the comments and of the two points against the rules | None promises what the rules do not: “no workflow that was read from it or from a file below it is removed” is step 4; “the folder of the space itself when the daemon could read nothing of the space” is the head of B40; “each with one finding for every other one” is step 2; “that is no error of the command” is B41. None names a task, a type or a function of another crate, or a number. B38 names 134 and 222 for which paths are unreadable and for when a space cannot be read, and no rule says it | Z13 | R |
| 22 | The comments of `daemon.rs` that this task does not change, and the new rules | Read the comments of `Accepted`, `Removed`, `space`, `workflow`, `outcome`, `version`, `findings`, `DaemonReloadResponse` and `DaemonReloadResponse::new` as comments of an entry whose `file` is an unreadable path or the folder of a space | Each stays true. `workflow`: “when the file cannot be read that far, the accepted workflow that was read from this file. Absent when there is neither, and when more than one accepted workflow was read from it” is RR9. `version`: “Absent when a rejected file is about no accepted workflow”. `findings`: “Why the file was rejected” | Z13 | R |
| 23 | The comment RC1 alone, as an agent reads it in the request schema of `daemon_reload` | Read it without the rules and without the answer type | It says what the command does, that the answer also lists every file and folder that could not be read, as rejected, and that no workflow read from such a path or from a file below it is removed | Z13, decision D13 | R |
| 24 | The example of section 7 of the specification, and the new rules | Read its four entries against B38 to B41 and M4 | The entry of `billing/pero` is that of an unreadable path that no record names: no `workflow`, no `version`, one finding of the layer `file`. The entry of `portal/pero/nightly.yaml` is that of an unreadable path that the record of `nightly` names: `nightly`, 2. The `removed` entry does not lie below a rejected path: `portal-eu/pero/report.yaml` is not below `billing/pero`. The entry of `team-eu` is that of a space that could not be read: its folder, no `workflow`, no `version`. The order is that of M4: the space `team` before `team-eu`; within `team`, `billing/…` before `portal-eu/…` before `portal/…`. Every member is one that the types of main have, written as `Ex23` and `Ex27` of 016 write them | Z14 | R |
| 25 | Section 3.5 of the specification | Read the frozen lines that it names, in `tests/acceptance/tests/contracts_api_workflows_daemon/` | They are as it says: the three texts of `ReloadOutcome` and the refusal of a fourth; the closed objects and the refusal of an unknown member; the struct expressions without `..`; and, for the shape of the new entries, `may_be_absent` for `workflow` and `version`, the `Rejected` entries without both, the second entry of `Ex23` and the byte order of case 137 | Z14, Z16 | R |
| 26 | The local diff of `crates/` and section 10 of the specification | Read what can change in a generated schema | Only documentation comments changed, and `schemars` takes nothing else of a schema from a comment, so the schemas of `DaemonReloadRequest` and of `DaemonReloadResponse` differ from those of main in the six `description` texts of section 10 and in nothing else. No attribute `#[schemars(…)]` or `#[serde(…)]` is in the diff. The module documentation is in no schema | Z15 | R |
| 27 | Section 9 of the specification | Read its six points against the tests under `tests/acceptance/` and against `crates/pero-api/src/stub/` | No frozen case holds a text that changed or asserts the old meaning; the stub of main answers `daemon_reload` with `unavailable`, and no frozen test holds that answer | Z16 | R |
| 28 | Section 12 of the specification | Read the notes for 155, 222, 210, 152, 153, 161, 300 and the main session | Each is a note or advice and is worded as one. None states as a rule what B38 to B41 do not say, and none takes back what they say | Z13 | R |
| 29 | The cases 205 to 221 below, and the new B38 to B41 | Work out each case by the rules: which paths are rejected, what steps 2 and 3 do with the readable files, what step 4 removes, the entries of B40 and their order by M4 | The entries and the state of every case, as the table gives them. In particular the `workflow` and the `version` of every `rejected` entry, and the order of the two entries in the cases 206, 207, 208, 209, 213, 214 and 215 | Z17 | R |

### Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | The task worktree, after development | `git diff --name-only main...HEAD` | Every line is `crates/pero-contracts/src/api/daemon.rs`, `crates/pero-contracts/src/api/mod.rs`, `docs/open-questions.md`, `tasks/016-contracts-api-workflows-daemon/spec.md`, `tasks/016-contracts-api-workflows-daemon/test-cases.md` or a file of `tasks/023-contracts-reload-faults/` | Z1, Z5, Z6 | C |
| 31 | The same | `git diff --exit-code main...HEAD -- tests/acceptance` | No output and the exit code 0 | Z6, Z16 | C |
| 32 | The same | `git diff -U0 main...HEAD -- crates \| grep -E '^[+-]' \| grep -vE '^(\+\+\+\|---) ' \| grep -vE '^[+-](    )?/// \|^[+-]//! '`, and then `git diff --numstat main...HEAD -- crates` | The first prints nothing: every changed line of `crates/` is a `///` comment, in the first column or indented by four spaces, or a `//!` line. The second prints two lines: 16 added and 9 removed in `crates/pero-contracts/src/api/daemon.rs`, 17 added and 14 removed in `crates/pero-contracts/src/api/mod.rs` | Z5 | C |
| 33 | The same | The first `grep` of the block below, for eleven pieces of the old texts in `crates` and in the specification of 016; then the second, which counts six pieces of the new comments in `daemon.rs` and in the specification of 016; then the third, which counts three pieces of RD1 in `mod.rs` | The first prints nothing. The second prints the count 6 for each of the two files. The third prints 3 | Z1, Z2, Z3, Z4 | C |
| 34 | The same | `git diff --numstat main...HEAD -- tasks/016-contracts-api-workflows-daemon` | Two lines: 35 added and 19 removed in `spec.md`, 2 added and 0 removed in `test-cases.md` | Z1, Z6 | C |
| 35 | The same | `awk 'length($0) > 100' crates/pero-contracts/src/api/daemon.rs crates/pero-contracts/src/api/mod.rs` | It prints nothing: no line of the two files is longer than 100 columns | Z5 | C |
| 36 | The same | `scripts/check.sh` | It ends with “all checks passed” and the exit code 0. The frozen schema cases of 013 and of 016 run in it and pass: every description is still a text that is not empty, and no member of a schema moved | Z6, Z15 | C |

In the table a `\|` stands for the character `|` of the command. The commands of the cases 32 and 33 as they are typed, with the patterns in single quotes so that the shell does not read the backticks:

```sh
# case 32
git diff -U0 main...HEAD -- crates | grep -E '^[+-]' | grep -vE '^(\+\+\+|---) ' \
  | grep -vE '^[+-](    )?/// |^[+-]//! '
git diff --numstat main...HEAD -- crates

# case 33
grep -rn -F -e 'rejected or found gone.' -e 'What a reload did with one workflow file.' \
  -e 'if the workflow has one.' -e 'The file failed the check: the daemon' \
  -e 'names too, and what the reload did.' -e 'broken or gone, and what the reload' \
  -e 'each with a finding that names every other one' -e 'the file of its record was not rejected' \
  -e 'is not a file that this reload rejected' -e 'A rejected file changes nothing' \
  -e 'A rejected file is part of a success |' \
  crates tasks/016-contracts-api-workflows-daemon/spec.md
grep -c -F -e 'and every file and folder that it could not read: such a path is listed as rejected' \
  -e 'What a reload did with one workflow file, or with one path that it could not read.' \
  -e 'the daemon could not read what is at the path, which can be a folder.' \
  -e 'or one path that the reload could not' \
  -e 'With `rejected` it can also be a path that the daemon could not read:' \
  -e 'The files that the reload accepted, rejected or found gone, and the paths that it' \
  crates/pero-contracts/src/api/daemon.rs tasks/016-contracts-api-workflows-daemon/spec.md
grep -c -F -e 'each with one finding for every other one' \
  -e 'of its record is neither a rejected path nor below one' \
  -e 'its folder as the one rejected path: that is no error of the command' \
  crates/pero-contracts/src/api/mod.rs
```

A `grep` that finds nothing ends with the exit code 1; that is the expected end of the first command of the cases 32 and 33. The numbers of the cases 13, 32, 34 and 35 were counted on copies of the four files with the edits applied (`notes.md`).

## The reload: kind B, cases for a backend

These cases are not tests of this task (see “Kinds”). They cover what this task adds to B38 to B41, and they are written so that the designs of 155 and 222 can copy them. Every expected entry and every expected record was checked against a model of B38 to B41 with the additions, which also ran the cases 174 to 204 of 016 under the old and under the new text and found no difference (`notes.md`).

The setting is that of the cases 174 to 204. It is repeated here, with what is new marked as new:

- The space `team` is folder-managed. **New:** `S` stands for its folder, `/srv/pero/spaces/team`. `P` stands for the source root `S/portal` and `Q` for `S/billing`. **New:** `P2` stands for `S/portal-eu`, a third source root, which holds a file only where a start says so. A file written `P/pero/x.yaml` has the root `P`.
- As texts, every path under `Q` is before `P`, `P` is before every path under `P2`, and every path under `P2` is before every path under `P`, because `-` is less than `/`. So `P/pero` is after `P2/pero/report.yaml`.
- The bytes of a file decide what it names. `N2`, `N3` and `N4` are three different files that pass layer 1 and name `nightly`; `R1` and `R2` are two that name `report`; `E1` is one that names `report-eu`; `X` is a file that fails layer 1.
- The rest of layer 2 finds nothing for a file, unless the case says that the file *fails layer 2 under* a root; `F` stands for the one finding then, with the layer `environment`.
- **New:** `path = U` says that the path is an unreadable path of this reload: something is there, and the reload cannot read it. The stub of 155 is told so by its seed. The daemon of 222 is given a real cause, such as a link that leads nowhere, a folder with the name of a workflow file, or a `pero` folder that its user may not list; the case does not fix the cause. Nothing is said about what lies below such a path: the reload cannot see it.
- **New:** `FU` stands for the findings of an unreadable path: at least one, each with the layer `file`, no `step`, and a message that holds the path. `FS` stands for the findings of a space that cannot be read: at least one, each with the layer `file`, no `step`, and a message that holds `S`.
- **New:** “the space cannot be read” says that the reload cannot find out what `S` holds: the stub by its seed, the daemon for example because `S` does not exist.
- `T0` is `2026-12-08T14:00:00.000Z`, `T1` is `2026-12-20T09:00:00.000Z` and `T2` is `2026-12-20T09:05:00.000Z`. `alice`, `bob` and `carol` are members of `team`.
- **S1**: the space has one workflow, `nightly`, at version 2, with `N2` as its accepted copy; the record has the hash of `N2`, `accepted_at` `T0`, `accepted_by` `alice`, `through` `reload`, `source_file` `P/pero/nightly.yaml` and `source_root` `P`. **S2** is S1 and a second workflow, `report`, at version 5, with `R1` as its accepted copy, accepted by `alice` at `T0` through a reload from `P/pero/report.yaml`, root `P`. **S3** is the state that case 196 of 016 ends in: `nightly` as in S1, and `report-eu` at version 1 with `E1`, accepted by `bob` at `T1`, with the same `source_file` `P/pero/nightly.yaml`. **New: S5** is S1 and `report` as in S2, but read from `Q/pero/report.yaml`, root `Q`. **S6** is S1 and `report` as in S2, but read from `P2/pero/report.yaml`, root `P2`. **S7** is S1 with another place in the record: `source_file` `/srv/pero/old/team/portal/pero/nightly.yaml` and `source_root` `/srv/pero/old/team/portal`, as when the folder of the space was another one at the time the workflow was accepted.
- “Files” lists every workflow file of the space at the time of the command. A file that the start names and the list does not, and that does not lie at or below a path marked `U`, is gone.
- The action of every case is `daemon_reload` with the space `team`, called by `bob` at `T1`, unless the case names another. It succeeds.
- The expected entries are given in the order of the answer, as `accepted(file, workflow, version)`, `removed(file, workflow, version)` and `rejected(file, workflow, version; findings)`, where `–` says that the member is absent. “Unchanged” for a record means every member, and that the accepted copy is the same bytes.

### An unreadable path at the place of a file

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 205 | S1. `P/pero/nightly.yaml` = `U`; no file | `rejected(P/pero/nightly.yaml, nightly, 2; FU)` | The record is unchanged, and the accepted copy is still `N2`: the file of the record is a rejected path. The entry has the workflow and the version from that record | B39 steps 1 and 4, B40 | 155, 222 | B |
| 206 | S1. `P/pero/nightly.yaml` = `U`; `Q/pero/nightly.yaml` = `N3` | `accepted(Q/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero/nightly.yaml, –, –; FU)` | `nightly` has version 3, the hash of `N3`, by `bob` at `T1`, `source_file` `Q/pero/nightly.yaml` and `source_root` `Q`. The unreadable path names no workflow, so the file in `Q` is the only file of the name. The rejected entry has no workflow: after the reload no record names that path. As case 192 of 016, with `U` in place of `X` | B39 steps 1 and 3 (c), B40 | 155, 222 | B |
| 207 | S1. `P/pero/nightly.yaml` = `U`; `Q/pero/nightly.yaml` = `N3`, which fails layer 2 under `Q` | `rejected(Q/pero/nightly.yaml, nightly, 2; F)`, `rejected(P/pero/nightly.yaml, nightly, 2; FU)` | The record is unchanged. Both entries have `nightly` and 2: the first because the file names it, the second because the record still names the path | B39 steps 1 and 3 (c), B40 | 155, 222 | B |
| 208 | S1. `P/pero/night.yaml` = `U`; no file: the file of the record is gone, and a path beside it cannot be read | `rejected(P/pero/night.yaml, –, –; FU)`, `removed(P/pero/nightly.yaml, nightly, 2)` | The space has no workflow. The file of the record is not the rejected path and does not lie below it: a path in the same folder keeps nothing. As case 188 of 016, with `U` in place of `X` | B39 steps 1 and 4, B38 (“below”) | 155, 222 | B |
| 209 | S1. `P/pero/nightly.yaml` = `N3`; `P/pero/other.yaml` = `U` | `accepted(P/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero/other.yaml, –, –; FU)` | `nightly` has version 3 by `bob` at `T1`, from the same file. An unreadable path does not keep a file beside it from being accepted | B39 steps 1 and 3 (c) | 155, 222 | B |
| 210 | S3. `P/pero/nightly.yaml` = `U`; no file | `rejected(P/pero/nightly.yaml, –, –; FU)` | Both records are unchanged. The entry has no workflow, because two records name the path. As case 197 of 016, with `U` in place of `X` | B39 steps 1 and 4, B40 | 155, 222 | B |

### An unreadable path at the place of a folder

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 211 | S1. `P/pero` = `U`; no file | `rejected(P/pero, –, –; FU)` | The record is unchanged, and the accepted copy is still `N2`: the file of the record lies below a rejected path. By the letter of 016 the workflow was removed here. The entry has no workflow: no record names the folder | B39 step 4, B38 (“below”), B40 | 155, 222 | B |
| 212 | S1. `P/pero/nightly.yaml` = `N2`; `Q/pero` = `U` | `rejected(Q/pero, –, –; FU)` | The record is unchanged. A folder that cannot be read is listed also when nothing was read from it | B39 steps 1 and 3 (a), B40 | 155, 222 | B |
| 213 | S5. `P/pero` = `U`; no file: the file of `report`, in `Q`, is gone | `removed(Q/pero/report.yaml, report, 5)`, `rejected(P/pero, –, –; FU)` | `nightly` is unchanged. `report` does not exist: its file is gone from a folder that the reload could read, and an unreadable folder elsewhere keeps nothing but what lies below it | B39 step 4 | 155, 222 | B |
| 214 | S6. `P` = `U`; no file: the source root itself cannot be read, and the file of `report`, in `P2`, is gone | `rejected(P, –, –; FU)`, `removed(P2/pero/report.yaml, report, 5)` | `nightly` is unchanged: its file lies below `P`. `report` does not exist: the text of `P2/pero/report.yaml` starts with the text of `P`, and a `-` follows, not a `/`, so it is not below `P`. The entry of `P` stands before the `removed` entry | B39 step 4, B38 (“below”), M4 | 155, 222 | B |
| 215 | S1. `P/pero` = `U`; `Q/pero/nightly.yaml` = `N3` | `accepted(Q/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero, –, –; FU)` | `nightly` has version 3 by `bob` at `T1`, `source_file` `Q/pero/nightly.yaml` and `source_root` `Q`. Steps 2 and 3 see the file in `Q` alone | B39 steps 1 and 3 (c) | 155, 222 | B |
| 216 | S1. `P/pero` = `U`; `Q/pero/nightly.yaml` = `N2` | `rejected(P/pero, –, –; FU)` | `nightly` has version 2, the hash of `N2`, by `alice` at `T0`, as before; `source_file` is `Q/pero/nightly.yaml` and `source_root` is `Q`: the record followed the file with the accepted bytes. The file has no entry | B39 step 3 (b), B40 | 155, 222 | B |
| 217 | S2. `P/pero` = `U`; no file. Then, from the state that this ends in, a second reload by `bob` at `T1`: `P/pero` can be read again, `P/pero/nightly.yaml` = `N2`, and `P/pero/report.yaml` is gone | First: `rejected(P/pero, –, –; FU)`. Then: `removed(P/pero/report.yaml, report, 5)` | After the first reload both records are unchanged: one unreadable folder keeps every workflow that was read from below it, with one entry. After the second `nightly` is unchanged and `report` does not exist: what was removed in the folder while it could not be read is removed when it can be read | B39 step 4, B40, B41 | 155, 222 | B |

### A space that the reload cannot read

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 218 | The space cannot be read. Three starts: S2; a space with no workflow; S7 | In each of the three: `rejected(S, –, –; FS)`, and no other entry | No record and no accepted copy changed: both workflows of S2 exist as before, the empty space is empty, and the workflow of S7 exists although its record names a path outside `S`. The command succeeded in all three | B39 (the head), B40, B41 | 155, 222 | B |
| 219 | S2, after the reload of case 218. `S` can be read again; `P/pero/nightly.yaml` = `N2`, and `P/pero/report.yaml` is gone | `removed(P/pero/report.yaml, report, 5)` | `nightly` is unchanged, by `alice` at `T0`; `report` does not exist. The reload of case 218 left nothing behind that this one meets | B39 steps 3 (a) and 4 | 155, 222 | B |
| 220 | `team` is in S1 and cannot be read. A second folder-managed space, `team-eu`, whose parent is `team`, has no workflow and one source with the root `/srv/pero/spaces/team-eu/main` and the file `/srv/pero/spaces/team-eu/main/pero/nightly.yaml` = `N2`. `bob` is a member of both. The action here is `daemon_reload` without a space, by `bob` at `T1` | In `team`: `rejected(S, –, –; FS)`. Then, in `team-eu`: `accepted(/srv/pero/spaces/team-eu/main/pero/nightly.yaml, nightly, 1)` | The command succeeded. `nightly` of `team` is unchanged. `team-eu` has `nightly` at version 1, by `bob` at `T1`: a space that cannot be read does not keep another space of the command from being reloaded, and is no error of the command | B38 (each space by itself), B40, B41, M4 | 155, 222 | B |

### The order of the files, and a second reload

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 221 | Each of the cases 205 to 219, with its start, its files and its unreadable paths; for case 217 each of its two reloads, and for case 218 each of its three starts. Two more actions, as in case 202 of 016: (1) the reload of the case with the same files and paths met by the daemon in the opposite order; (2) after the reload of the case, `daemon_reload` of `team` by `carol` at `T2`, with no file, no unreadable path and nothing of the environment changed | (1) The entries of the case, in the same order. (2) Exactly the `rejected` entries of the first answer, in their order and with the same members, and no other entry: an unreadable path and a space that cannot be read are listed again, and nothing is `accepted` or `removed` a second time | (1) The records of the case. (2) No record changed in the second reload: none has `carol` as `accepted_by` or `T2` as `accepted_at`. (3) The first answer has a `rejected` entry in every case but two: the second reload of case 217 and case 219. After these two the folder and the workflows agree one to one: the space has as many workflows as files, every file is the accepted copy of the workflow that it names, and the record of that workflow has the path of the file as `source_file` and its root as `source_root` | B39 (the order of the files), B41 | 155, 222 | B |

## Coverage

| Statement | Cases |
| --- | --- |
| Z1 | 1, 2, 3, 4, 5, 6, 7, 11, 13, 30, 33, 34 |
| Z2 | 8, 13, 33 |
| Z3 | 9, 33 |
| Z4 | 10, 33 |
| Z5 | 14, 30, 32, 35 |
| Z6 | 12, 30, 31, 34, 36 |
| Z7 | 15; for a backend 208, 211, 213, 214, 217 |
| Z8 | 16 |
| Z9 | 17; for a backend 205 to 210, 212, 215, 216 |
| Z10 | 18; for a backend 218, 219, 220 |
| Z11 | 19; for a backend 221 |
| Z12 | 20 |
| Z13 | 21, 22, 23, 28 |
| Z14 | 24, 25 |
| Z15 | 26, 36 |
| Z16 | 25, 27, 31 |
| Z17 | 29 |
| B38 to B41 as this task words them | No test of this task: rules for the reload. The cases 174 to 204 of 016 and 205 to 221 here, of kind B, fix them. 155 owes each as a test of its stub and 222 as a test of the daemon |

Counts: 53 cases. Kind R: 29 (the cases 1 to 29). Kind C: 7 (the cases 30 to 36). Kind B: 17 (the cases 205 to 221), each owed by 155 and by 222. Kind A: none. Kind U: none.
