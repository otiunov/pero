# 023-contracts-reload-faults: specification

Design pass 1, iteration 1.

This is a contracts task. It adds three decisions to the rules of the reload, B38 to B41 of `tasks/016-contracts-api-workflows-daemon/spec.md`, called “016” below: the approved specification of a closed task. This task is the specification review for that edit. It changes no type and no byte of the wire format: the diff of `crates/` is documentation comments in two files. The texts are given exactly, so that the developer copies them and the reviewers compare them.

Task 030-contracts-reload-open-points took up what this task left open, and it holds from the merge of 030. Finding 1 of design review 1: B38 now says how the text of an unreadable path is written, what lies below the folder `/`, and that no unreadable path lies at or below another. Finding 4: the two cases are the cases 222 and 223 of its test cases. A type changed after all: `file` of a `ReloadedFile` is optional, for the removal of a workflow whose record names no file. So sections 3.4 and 3.5 describe the types and the frozen lines of 016 as they were before 030, and point 1 of section 3.3, “every answer reads with the types of 016”, holds for every answer but one with such an entry. Note 9 for 222 in section 12 is replaced by a rule: step 4 of B39.

“134” is `tasks/134-config-sources/spec.md`, the scan of a space folder in `pero-config`, which is merged. “013” is `tasks/013-contracts-api/spec.md`. A rule “B39” or a statement “M4” without a task named is one of 016, and B1 to B8 are those of 013, as 016 counts them.

## 1. Scope

The board line: part “Contracts”. “Proposed by the 021 design and confirmed by its design review 1 (point 8): the three additions to the reload rules of 016 (B38 to B41) that 134 design review 1 finding 3 asks for. They are decisions, not rewordings: they change reload behaviour and kind B cases of 016. A contracts task, by the contracts owner. It need not precede 156, but it must be merged before the design of 155 starts.” 222-reload-gate waits for it too.

The three additions, in the words of design review 1 of 134 (finding 3):

- **(a)** “By the letter of B39, step 4, a workflow whose file lies below a `pero` folder that could not be listed is removed.” Step 4 must keep it.
- **(b)** “B40 knows entries of workflow files and of removed workflows only; a fault at a folder … is an entry `rejected` whose `file` is no workflow file.”
- **(c)** “Nothing says how `daemon_reload` answers for a space whose scan failed, in a request for several spaces.”

In scope:

1. The new text of ten places of section 7 of 016: the first paragraph, the row of `daemon_reload`, B38, B39 (four places), B40 (two places) and B41 (section 4).
2. The new text of six documentation comments of the reload types, in `crates/pero-contracts/src/api/daemon.rs` and in the code block of section 5.6 of 016, and of the two points on `daemon_reload` in the module documentation of `crates/pero-contracts/src/api/mod.rs` (section 5).
3. The marks that show a reader of 016 what changed, and from when it holds (section 6).
4. Seventeen new cases for a backend, the cases 205 to 221 of kind B, in `test-cases.md` of this task. They go on after the cases 174 to 204 of 016, and 155 and 222 owe them as they owe those.

What the task found about the board line: **no expected value of the cases 174 to 204 changes.** None of them has a path that the reload cannot read, and for a reload without one the new rules give what the old gave. A model of the rules ran all of them under both texts (`notes.md`). So the kind B cases of 016 are not edited; they get seventeen more.

Out of scope:

- Every type, member, variant, attribute, constant, function and test of `pero-contracts`. Section 3.5 says why no type changes and what fixes the present ones.
- What decides that a path cannot be read, and when a space cannot be read: 134 has decided it for the scan, and 222 decides it for the reload. The contract names the two notions and says what follows from them (decision D11).
- The reload itself, the periodic check, the notifications of the gate, the stub: 222 and 155. Section 12 holds notes for them, which are no rules.
- The state in which the scan answers “known and empty” where it could not see (134, design review 1, finding 1): an empty mount point, a clone of which only `.git` exists, a `pero` that was renamed away. It is with the person, as question 1 of 134, and with 222. Section 12 says how the new rule (c) takes an answer to it without another contracts task.
- Everything under `tests/acceptance/`: nothing there changes (section 9).
- The texts of D43, A41 and A48 of 016, and its notes for other tasks: they stay as 016 took them (decision D14).

## 2. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | Words only. No type, member, variant or byte of the wire changes; the diff of `crates/` holds added and removed comment lines in two files and nothing else | 134, design review 1, finding 3 (“The types of 016 hold all three (`workflow` and `version` may be absent); the sentences do not”); 013, N4 (an answer is read strictly); section 3.5. Assumption A1 |
| D2 | One notion, *a rejected path*, covers a workflow file that the reload rejected and a path that it could not read. No member tells a client which of the two an entry is, or that its `file` is the folder of a space: the client reads `findings`, and what it does with the entry is the same | `CLAUDE.md`, “Design rules” (thin clients of one API); 016, the note for 152 (“`pero reload` ends with the exit code 1 when an entry is `rejected`”). Assumption A1 |
| D3 | **(a)** Step 4 of B39 keeps a workflow whose record names a rejected path or a path below one. “Below” compares texts: the path starts with the other followed by `/`; nothing is resolved | Concept, “Workflow version” (“a file that fails the check on reload therefore changes nothing: the accepted copy stays and keeps running until a valid file arrives”) and “Preflight check” (“keeps the last valid one”); 134, D14, R2 and A7; 016, M4 (paths are texts). Assumption A2 |
| D4 | **(a)** Only what lies at or below the rejected path is kept. A workflow whose file is gone from a folder that the reload could read is removed as before, whatever else of the space cannot be read | 016, A41 (“A workflow whose file is gone is removed from the space”) and B39; a space in which one folder is unreadable for long must not keep every deleted workflow running. Assumption A2 |
| D5 | An unreadable path names no workflow, and no workflow file lies below it. Steps 2 and 3 of B39 deal with the workflow files that the reload could read, as before: a file elsewhere that names a workflow of an unreadable folder is dealt with as if the folder held no file of that name, and can be accepted | 016, B38 (“A file that fails layer 1 names no workflow, whatever a reader could still make out of it”) and its cases 182 and 192, where a broken file at the place of the record does not keep another file from being accepted; 134, F3 (a workflows folder that cannot be listed gives none of its files). Assumption A3 |
| D6 | **(b)** An unreadable path is rejected: one entry of its own, `rejected`, with the path as `file` and with findings that say why, at least one, each with the layer `file` and no `step`. The contract names the layer, because two backends owe the same cases and a client reads the layer; the messages stay with 222 | 016, B25 (the layers run in the order `file`, `environment`, and a path whose bytes the daemon could not get never passes the first); concept, “Preflight check” (layer 2 checks a workflow against the environment of the space: there is no workflow here); 100, E1 (a file over the size limit is a finding of layer 1 in `workflow_check`). It departs from 134, design review 1, finding 4 (d), which left the layer to 222. Assumption A4 |
| D7 | **(b)** `workflow` and `version` of that entry follow the rule that B40 has for a file that fails layer 1: the workflow whose record, after the reload, names exactly this path, and its version; absent when no record does and when more than one does. So the entry of a folder has neither, and the entry of a file that could not be read names the workflow that was read from it | 016, B40, and the comment of `ReloadedFile::workflow` (“when the file cannot be read that far, the accepted workflow that was read from this file”), which stays true word for word. It refines the board line of this task as 021 proposed it (“with `workflow` and `version` absent”), which holds for a folder. Assumption A5 |
| D8 | **(c)** When the reload cannot read a space, it takes none of the steps there: it reads no file, accepts nothing, changes no record and removes no workflow. The space has exactly one entry: `rejected`, with the folder of the space as `file`, no `workflow`, no `version`, and findings as in D6 | Concept, “Workflow version” (as D3); 134, D13, R4 and note 2 for 222 (“A `ScanError` means that nothing is known about the space: the reload changes nothing and removes nothing in that space and reports the error with its chain”). Assumption A6 |
| D9 | **(c)** That answer is a success, for a request that names the space and for one that names none, and the other spaces of the command are reloaded as if they were alone. No error code is used | 013, B6 (“a command that is answered with an error other than `internal` has changed nothing”, while the other spaces were reloaded) and B7 (`internal` is for a failure of the daemon itself, and the spaces root is written from outside); 016, B38 (each space by itself), the row of `daemon_reload` (no `not_found`, `invalid` or `conflict`; “a rejected file is part of a success”); 134, note 2 (a missing folder “is the usual state of a space that has a space file and whose folder is not there yet”). Assumption A6 |
| D10 | **(c)** A space that cannot be read is listed by every reload for as long as it lasts, also when the space has no workflow. An answer without a `rejected` entry therefore still means what B41 promises, and more: that the daemon could read the folders | 016, B41; the note of 016 for 152 (an answer with no files reads as “everything is accepted”). Assumption A6, with a question for the person |
| D11 | The contract does not say which paths are unreadable or when a space cannot be read. B38 names both notions and the tasks that decide them, 134 and 222, and no type or function of `pero-config` | `CLAUDE.md`, “Contracts” (data types and interfaces only; `pero-contracts` does not depend on `pero-config`); 021, D3 (the contract names the task that sets a bound, not the bound). Assumption A7 |
| D12 | B41 keeps both of its promises with the additions. A second reload with nothing changed answers with exactly the `rejected` entries of the first, the entries of unreadable paths and spaces among them, and changes nothing | 016, B41 and case 202; `notes.md` (the model ran both checks on every new case and on 200 000 random folders) |
| D13 | The rule reaches a client where it reads: six comments of the reload types and the two points on `daemon_reload` of the module documentation are reworded. The description of `DaemonReloadRequest` is the one that a published schema holds, so it says that an unreadable file or folder is listed as rejected and that nothing read from it is removed. Two points that code review 1 of 016 left for “the next contracts task that touches this module” are closed in passing | `CLAUDE.md`, “JSON Schema” (the inputs of API and MCP commands are published); 016, X11 (the module documentation gives the rules of section 7 in short); 016, code review 1, findings 3 and 4; 021, D8. Assumption A8 |
| D14 | 016 holds the new text in place, with one pointer line under its “Design pass” line and a short mark at each changed place, as 021 marked 013. The new text holds from the merge of 023. D43, A41 and A48 of 016 are summaries of the rules as 016 took them and are not edited; the pointer line says that the rules hold where they say less | 021, D10 and section 6; the main session’s word for this task (“a mark says ‘holds from the merge of <task>’”). Assumption A9 |
| D15 | No kind B case of 016 is edited: none of the cases 174 to 204 gets another expected value. The seventeen new cases stand in `test-cases.md` of this task with the numbers 205 to 221, and the `test-cases.md` of 016 gets one pointer line. 155 owes each of the 48 cases as a test of its stub and 222 as a test of the daemon | 016, section 7, first paragraph, and its `test-cases.md`, kind B; the board, rows 155 and 222. Assumption A10 |
| D16 | No acceptance test and no unit test is added or changed. The cases of this task are of kind R (reading), C (a command) and B (for a backend) | 021, D14, and its design review 1 (“no kind A or U case is right”, for a task that changes sentences); sections 9 and 10 below. Assumption A11 |
| D17 | No split. One pull request: two files of comments, one specification, one pointer line and this folder | `CLAUDE.md`, “Main session and the board” (a task fits one pull request that a reviewer can read in one session); section 11 |

## 3. The three additions

### 3.1 The words

B38 gets three notions (the exact text is RR3 in section 4).

- **The folder of the space**: the folder that holds its sources, as an absolute path without a `/` at its end. A path lies **below** another when its text starts with the text of the other followed by a `/`. `/srv/pero/spaces/team/portal/pero/nightly.yaml` lies below `/srv/pero/spaces/team/portal/pero` and below `/srv/pero/spaces/team/portal`. `/srv/pero/spaces/team/portal-eu/pero/report.yaml` does not lie below `/srv/pero/spaces/team/portal`: the text goes on with `-`, not with `/`. This is `SpaceScan::hides` of 134 (R2) in the words of the contract.
- **An unreadable path**: a path below the folder of the space at which the reload found something that it could not read. With the scan of 134 these are the paths of its faults (`ScanEntryError`: an entry that cannot be looked at, a `pero` folder that cannot be listed, a file with the name of a workflow file that is no regular file, a name that is not UTF-8 or holds a control character) and the path of a workflow file whose read failed (`WorkflowFileError`). It is no workflow file, names no workflow and has no root, and no workflow file lies below it.
- **The reload cannot read a space**: it cannot find out which sources and which workflow files the folder holds. With the scan of 134 this is a `ScanError`: the folder does not exist, is no folder, cannot be listed, or holds more entries than one scan reads.

**A rejected path** is then a workflow file that the reload rejected, by step 1, 2 or 3 of B39, or an unreadable path.

### 3.2 What a reload does and answers, before and after

The setting is that of the kind B cases: the space `team` with the folder `S` = `/srv/pero/spaces/team`, the sources `P` = `S/portal` and `Q` = `S/billing`, and one workflow, `nightly`, at version 2, read from `P/pero/nightly.yaml`. “Before” is what the letter of 016 gives a backend that follows it; no backend exists yet (section 3.4).

| | The state of the folder | Before | From the merge of 023 |
| --- | --- | --- | --- |
| (a) | `P/pero` cannot be listed; nothing else changed | No workflow file names `nightly`, and the file of its record “is not a file that this reload rejected”: step 4 removes it. The accepted copy and the record are gone, no run starts on the schedule, and the file comes back as a new version when the folder can be read again. The answer is `removed(P/pero/nightly.yaml, nightly, 2)` | The file of the record lies below a rejected path: `nightly` stays as it is, with its accepted copy, its version and its schedule. The answer is `rejected(P/pero, –, –; findings)` (case 211) |
| (b) | The same | B40 gives an entry to a workflow file and to a removed workflow, and `P/pero` is neither: by the letter no entry says that the folder could not be read. 134 (note 5 for 222) asks for a `rejected` entry that no rule of 016 describes | An unreadable path has exactly one entry: `rejected`, the path as `file`, findings with the layer `file`. `workflow` and `version` are those of the record that names exactly this path, so a folder has neither, and `P/pero/nightly.yaml`, when it is the file that cannot be read, has `nightly` and 2 (case 205) |
| (c) | `S` does not exist, is no folder or cannot be listed | No rule. A backend could answer `internal`, could answer one error for a request that covers several spaces, or could take the space for empty and remove every workflow of it | The space is left as it is: no file is read, no record changes, nothing is removed. The answer is a success with exactly one entry for the space, `rejected(S, –, –; findings)`; in a request for several spaces the others are reloaded as usual (cases 218 and 220) |

What does not change:

- **Steps 2 and 3 of B39.** They deal with the workflow files that the reload could read. An unreadable path names nothing and hides what lies below it, so a file elsewhere that names `nightly` is the only file of that name: with other bytes it is accepted as version 3 (cases 206 and 215), with the accepted bytes the record follows it (case 216), and when it fails layer 2 it is rejected and the workflow stays (case 207). This is what 016 already does when the file of the record fails layer 1 (its cases 182 and 192). Assumption A3 records the consequence.
- **Removal of what is gone.** A workflow whose file is gone from a folder that the reload could read is removed, also while another folder of the space is unreadable (cases 208, 213 and 214).
- **The order of the answer.** M4: by the space, then by the bytes of `file`. A folder stands before every path below it. Because `-` is less than `/`, `S/portal` stands before `S/portal-eu/pero/report.yaml`, which stands before `S/portal/pero/nightly.yaml` (case 214, and the example of section 7).
- **The cases 174 to 204.** Every expected entry and every expected record.

### 3.3 What a client may rely on

Each point names the rule it rests on, as section 4 words it.

1. Every answer reads with the types of 016. A client of the contract of 016 reads every answer that the new rules give (section 3.4).
2. An entry with the outcome `rejected` has at least one finding (B40). Its `file` is an absolute path and can be a workflow file, another file, a folder below the folder of the space, or the folder of the space. Nothing but the findings says which.
3. A rejected path removes nothing: within one space, no `removed` entry of an answer has the `file` of a `rejected` entry or a `file` below one (B39, step 4).
4. Within one space, no entry but its own has a `file` at or below an unreadable path: the reload saw no file there, and it removed nothing that was read from there (B38, B39). A client cannot tell an unreadable path from a rejected workflow file by a member, so this point is for a reader of the rules.
5. A space that the reload could not read has one entry, and that entry has no `workflow` and no `version` (B40). The other spaces of the answer are complete.
6. The answer is a success in all of these states (B41, the row of `daemon_reload`). `internal` stays what B7 of 013 makes it: a failure of the daemon itself, such as a data root that cannot be written.
7. An answer without a `rejected` entry means that the daemon could read the folders of the spaces of the command and that folders and accepted workflows agree one to one (B41).
8. The same folders give the same answer: a second reload with nothing changed answers with exactly the `rejected` entries of the first and changes nothing (B41).

What stays forbidden, each by the sentence named:

- A `removed` entry for a workflow whose record names a rejected path or a path below one (B39, step 4).
- An entry `accepted`, or a record that changed, in a space that the reload could not read (B39, the head).
- An error answer of `daemon_reload` because a folder of the spaces root is missing or cannot be read (B41).
- An answer without a `rejected` entry while a path or a space could not be read (B40: each has exactly one entry).
- A `rejected` entry without a finding, or with a finding of the layer `environment` for a path that could not be read (B39, step 1; B40).
- Keeping a workflow whose file is gone from a readable folder because another folder of the space is unreadable (B39, step 4: “exactly when”).

### 3.4 What a client that knows the contract of 016 sees

No such client exists outside the tests: on main the stub of 154 answers `daemon_reload` with `unavailable`, and no command line client is merged (section 9, point 4). A client written against 016 would see:

- **The same types.** `decode_response::<DaemonReloadRequest>` reads every answer, and a strict reader meets no unknown member and no unknown text of an enum.
- **Fewer `removed` entries**, in the states of (a).
- **`rejected` entries whose `file` is no workflow file.** A client that opens the `file` of a rejected entry as YAML meets a folder; the finding says why the entry is there. Such an entry has the shape of the second entry of `Ex23` of 016, a rejected file with no `workflow`, no `version` and one finding of the layer `file`, which 016 already allows and freezes.
- **A success where it may have expected an error**, for a space whose folder is missing. The advice of 016 for 152, the exit code 1 when an entry is `rejected`, covers it unchanged.

### 3.5 Why no type changes, and what fixes the types

Considered and not taken: a fourth outcome, such as `unreadable`; a member of `ReloadedFile` that says what kind of path the entry is about; a list of spaces that could not be read beside `files`.

- **No rule lets an answer type of the reload grow.** 013, N4: `decode_response` reads an answer strictly, and an object with an unknown member is `ResponseError::Malformed`. 016 promises growth for one type only: B35 lets a later contracts task add members to `DaemonStatus` and optional members to `DaemonStatusRequest`. For every other answer a new member or a new text of an enum is a change that a client of the build before cannot read; it would get `Malformed`, and by the note of 016 for 152 it would then ask `daemon_status` for the version and say that the daemon has to be restarted. That is survivable, since client and daemon are one binary, and it is not needed here.
- **The client does the same with all three.** It shows the path and the findings and reports a failure. A new outcome would ask every client to handle a fourth value for no difference in what it does (decision D2).
- **Frozen tests of 016 fix the present set**, and each of the three alternatives changes frozen lines of a closed task. The three texts of `ReloadOutcome`: `daemon.rs` lines 26 to 41 (the three pairs, and `"unchanged"` is refused), `schemas.rs` line 452 (`names_the_texts::<ReloadOutcome>(&["accepted", "rejected", "removed"])`, exactly these) and `skeleton.rs` lines 229 to 233 (an array of the three variants). The members of `ReloadedFile` and of `DaemonReloadResponse`: `schemas.rs` lines 378 and 379 (closed objects with exactly these required members), `forms.rs` lines 78, 79, 178 and 179 (an unknown member is refused) and the struct expressions without `..` in `skeleton.rs` lines 234 to 244, `support.rs` lines 196 to 204 and `daemon.rs` lines 189 to 196, which stop compiling when a member is added. All files are in `tests/acceptance/tests/contracts_api_workflows_daemon/`, lines of main 29ab853.
- **The same frozen tests already hold the shape that the new entries have.** `forms.rs` lines 120 and 121: `workflow` and `version` of a `ReloadedFile` may be absent. `daemon.rs` lines 251 and 252: `Rejected` entries with neither. `Ex23`, second entry: `rejected`, no `workflow`, no `version`, one finding of the layer `file`. Case 137 of 016: the order of `file` is that of the bytes, `/z/a-b.yaml` before `/z/a.yaml` before `/z/a/b.yaml`.

## 4. The changed rules of 016

Ten places of section 7 of `tasks/016-contracts-api-workflows-daemon/spec.md`. For each item the old text and the new text stand one directly under the other. The text between the fence lines is exact; in 016 a rule and each of its points is one line, and a point is indented as shown. Steps 2 and 3 of B39, the first, third and fourth point of B40 and its last paragraph are not touched.

**RR1. The first paragraph of section 7.** One sentence is added after its last sentence; the rest of the paragraph stays.

Old:

```text
For the rules of the reload, B38 to B41, `test-cases.md` gives the expected answer and the expected records for every combination of files and records that the rules tell apart, as the cases 174 to 204 of kind B: they are not tests of this task, and 150 and 222 write them as tests.
```

New:

```text
For the rules of the reload, B38 to B41, `test-cases.md` gives the expected answer and the expected records for every combination of files and records that the rules tell apart, as the cases 174 to 204 of kind B: they are not tests of this task, and 150 and 222 write them as tests. The cases 205 to 221, for a path and for a space that the reload cannot read, are in `tasks/023-contracts-reload-faults/test-cases.md`; 155, which took the stub of the reload over from 150, and 222 write them as tests in the same way. (The last sentence is of 023.)
```

**RR2. The row of `daemon_reload`** (the table of the daemon commands).

Old:

```text
| `daemon_reload` | Reads the workflow files of the folder-managed spaces of the command and accepts, rejects or removes workflows (B38 to B41). The answer is `DaemonReloadResponse::new` of the entries of B40: one for every file that was accepted or rejected, and one for every workflow that was removed. A rejected file is part of a success | none | none | none |
```

New:

```text
| `daemon_reload` | Reads the workflow files of the folder-managed spaces of the command and accepts, rejects or removes workflows (B38 to B41). The answer is `DaemonReloadResponse::new` of the entries of B40: one for every file that was accepted or rejected, one for every unreadable path, one for every workflow that was removed, and one for a space that the reload cannot read. A rejected file, an unreadable path and a space that cannot be read are part of a success (text of 023: the unreadable path and the space that cannot be read) | none | none | none |
```

**RR3. Rule B38.** Three points are added after its third point; the head and the three points stay.

Old:

```text
  - *The file of the record* of a workflow is the path that its record has as `source_file`. In a folder-managed space every record has one, because every workflow there was accepted by a reload or by the periodic check. What becomes of the workflows of a space whose management mode is changed in the configuration is decided by 131 (a question passed on), and these rules do not cover it.
```

New:

```text
  - *The file of the record* of a workflow is the path that its record has as `source_file`. In a folder-managed space every record has one, because every workflow there was accepted by a reload or by the periodic check. What becomes of the workflows of a space whose management mode is changed in the configuration is decided by 131 (a question passed on), and these rules do not cover it.
  - *The folder of the space* is the folder that holds its sources, as an absolute path without a `/` at its end, unless it is `/`. A path lies *below* another when its text starts with the text of the other followed by a `/`: the texts are compared byte by byte, as M4 compares them, and nothing is resolved. (Text of 023: this point and the two that follow.)
  - An *unreadable path* is a path below the folder of the space at which the reload found something that it could not read: a file with the name of a workflow file whose bytes it could not get, a folder that it could not look into, or an entry that it could not look at or whose name it cannot use. It is no workflow file, it names no workflow and it has no root, and no workflow file lies below it: what the reload could not look into gives it no file. Which paths these are is decided by 134, which also decided which files are workflow files, and by 222. Whether a file that the daemon does not read to its end, such as one over the size limit, is an unreadable path or a workflow file that fails layer 1 is 222’s to decide: the rules give both the same entry, but for the number and the texts of its findings.
  - The reload *cannot read a space* when it cannot find out which sources and which workflow files the folder of the space holds, for example because the folder does not exist, is no folder or cannot be listed. When that is so is decided by 134 and 222.
```

**RR4. Rule B39, the head.**

Old:

```text
- B39. The reload reads every workflow file of the space and deals with the files in the four steps below. What it does depends on the paths and the bytes of the files, on the records and on the environment of the space, and never on the order in which the files are read. In the steps, `hash` is `ContentHash::of` of the bytes of a file, and “the rest of layer 2” is layer 2 of B25, run with the root of the file as the source root.
```

New:

```text
- B39. The reload reads every workflow file of the space and deals with the files in the four steps below. What it does depends on the paths and the bytes of the files, on the unreadable paths, on the records and on the environment of the space, and never on the order in which the files are read. In the steps, `hash` is `ContentHash::of` of the bytes of a file, and “the rest of layer 2” is layer 2 of B25, run with the root of the file as the source root. When the reload cannot read the space, it takes none of the steps: it reads no file, accepts nothing, changes no record and removes no workflow, whatever the records of the space name. (Text of 023: “on the unreadable paths”, and the last sentence.)
```

**RR5. Rule B39, step 1.**

Old:

```text
  1. **A file that fails layer 1** is rejected, with the findings of that layer.
```

New:

```text
  1. **A file that fails layer 1** is rejected, with the findings of that layer. **An unreadable path** is rejected too, with findings that say why it could not be read: at least one, each with the layer `file` and no `step`. Steps 2 and 3 are about workflow files, so they see neither an unreadable path nor anything below one. (Text of 023: everything after the first sentence.)
```

**RR6. Rule B39, step 4.**

Old:

```text
  4. **Removal.** After that, a workflow that exists in the space is removed, as B32 removes one, exactly when both of these hold: no workflow file of the space names it, and the file of its record is not a file that this reload rejected.
```

New:

```text
  4. **Removal.** After that, a workflow that exists in the space is removed, as B32 removes one, exactly when both of these hold: no workflow file of the space names it, and the file of its record is neither a path that this reload rejected nor a path below one. (Text of 023: the second condition.)
```

**RR7. Rule B39, the paragraph after the steps and its points.** The paragraph and its third point change, and a fifth point is added; the first, the second and the fourth point stay.

Old:

```text
  A rejected file changes nothing: no accepted copy and no record changes because of it, and step 4 removes neither the workflow that it names nor a workflow whose record has it as the file of the record. It does not keep a file that names another workflow from being accepted. So:
  - a workflow whose file is gone, with no other file that names it, is removed; so is a workflow whose file passes under another name: a `name` that changes from `a` to `b` in a file that is accepted gives the workflow `b` its first version and removes `a`;
  - a file that was renamed or moved with its bytes unchanged keeps the version of its workflow, and the record follows it (step 3 (b)). A file that is gone while another file with the same name appeared is the same case when the bytes are the same, and gives the next version when they differ (step 3 (c)). In neither case is the workflow removed;
  - a workflow stays as it is, with its accepted copy and its version, while the only files that name it are rejected, and while the file it was read from fails layer 1 or is rejected under another name;
  - a file that is moved and broken in one change is, for the reload, a new file that fails layer 1 and a file that is gone: it is rejected, and its workflow is removed.
```

New:

```text
  A rejected path, be it a workflow file or an unreadable path, changes nothing: no accepted copy and no record changes because of it, and step 4 removes neither the workflow that it names nor a workflow whose record has it, or a path below it, as the file of the record. It does not keep a file that names another workflow from being accepted. So:
  - a workflow whose file is gone, with no other file that names it, is removed; so is a workflow whose file passes under another name: a `name` that changes from `a` to `b` in a file that is accepted gives the workflow `b` its first version and removes `a`;
  - a file that was renamed or moved with its bytes unchanged keeps the version of its workflow, and the record follows it (step 3 (b)). A file that is gone while another file with the same name appeared is the same case when the bytes are the same, and gives the next version when they differ (step 3 (c)). In neither case is the workflow removed;
  - a workflow stays as it is, with its accepted copy and its version, while the only files that name it are rejected, and while the file it was read from fails layer 1, is an unreadable path, lies below one, or is rejected under another name;
  - a file that is moved and broken in one change is, for the reload, a new file that fails layer 1 and a file that is gone: it is rejected, and its workflow is removed.
  - A folder that the reload could not look into keeps every workflow that was read from a file below it and that no workflow file names, for as long as it cannot be read. It keeps nothing else: a workflow whose file is gone from a folder that the reload could read is removed as before. Steps 2 and 3 deal with a workflow file elsewhere that names a workflow of the unreadable folder as if the folder held no file of that name: when it is the only such file, it is accepted or the record follows it, unless the rest of layer 2 rejects it; and when the folder can be read again, a file there that names the same workflow makes both rejected (step 2). (Text of 023: “be it a workflow file or an unreadable path” and “or a path below it” in the paragraph, “is an unreadable path, lies below one” in the third point, and this point.)
```

**RR8. Rule B40, the head.**

Old:

```text
- B40. The entries of the answer. A workflow file has at most one entry of its own, with its path as `file`: a `rejected` entry when the reload rejected it, an `accepted` entry when step 3 (c) accepted it, and none when step 3 (a) or step 3 (b) left it without findings. A workflow that step 4 removed has one entry, `removed`, with the file of its record as `file`.
```

New:

```text
- B40. The entries of the answer. A workflow file has at most one entry of its own, with its path as `file`: a `rejected` entry when the reload rejected it, an `accepted` entry when step 3 (c) accepted it, and none when step 3 (a) or step 3 (b) left it without findings. An unreadable path has exactly one entry of its own, `rejected`, with the path as `file`. A workflow that step 4 removed has one entry, `removed`, with the file of its record as `file`. A space that the reload cannot read has exactly one entry and no other: `rejected`, with the folder of the space as `file`, without `workflow` and without `version`, and with findings that say why the space could not be read: at least one, each with the layer `file` and no `step`. (Text of 023: the sentence on an unreadable path, and the last sentence.)
```

**RR9. Rule B40, the point on `rejected`** (its second point).

Old:

```text
  - With `rejected`, `findings` is not empty. `workflow` is the workflow that the file names. For a file that fails layer 1 it is the workflow whose record, after the reload, has the path of this file as the file of the record; it is absent when no record has, and when more than one has. `version` is the accepted version of that workflow after the reload, and absent when `workflow` is absent or that workflow does not exist.
```

New:

```text
  - With `rejected`, `findings` is not empty. `workflow` is the workflow that the file names. For a file that fails layer 1, and for an unreadable path, it is the workflow whose record, after the reload, has the path of the entry as the file of the record; it is absent when no record has, and when more than one has. `version` is the accepted version of that workflow after the reload, and absent when `workflow` is absent or that workflow does not exist. (Text of 023: “and for an unreadable path”, and “the path of the entry”.)
```

**RR10. Rule B41.**

Old:

```text
- B41. The command answers when every file has been dealt with, and its effect is recorded before the answer (B6). A file that was rejected before and has not changed since is rejected again, with the same entry: the answer lists every rejected file every time. A second reload, with no change to a file or to the environment in between and no other command that changed a record, accepts nothing, removes nothing, changes no record and answers with exactly the `rejected` entries of the first. So an answer without a `rejected` entry means that the folders and the accepted workflows of those spaces agree one to one: every workflow file is the accepted copy of the workflow that it names, the record of that workflow has the path of the file as `source_file` and its root as `source_root`, and no other workflow exists in those spaces.
```

New:

```text
- B41. The command answers when every file has been dealt with, and its effect is recorded before the answer (B6). A file that was rejected before and has not changed since is rejected again, with the same entry: the answer lists every rejected file every time. So it is with an unreadable path and with a space that the reload cannot read: each is listed by every reload for as long as it lasts. Neither is an error of the command: the answer is a success, for a request that names the space and for one that names none, and in a request for several spaces every other space is reloaded as if it were alone (B38). A second reload, with no change to a file or to the environment in between and no other command that changed a record, accepts nothing, removes nothing, changes no record and answers with exactly the `rejected` entries of the first. So an answer without a `rejected` entry means that the daemon could read the folders of those spaces and that the folders and the accepted workflows of those spaces agree one to one: every workflow file is the accepted copy of the workflow that it names, the record of that workflow has the path of the file as `source_file` and its root as `source_root`, and no other workflow exists in those spaces. (Text of 023: the third and the fourth sentence, and “that the daemon could read the folders of those spaces and”.)
```

## 5. The changed comments

### 5.1 The six comments of the reload types

Each stands twice: in `crates/pero-contracts/src/api/daemon.rs`, and in the code block of section 5.6 of 016. The new text is the same in both. For RC3 and RC4 the two old texts differ: the source says more than section 5.6, which code review 1 of 016 (finding 4) left for the next contracts task that touches this module. A comment of a type starts in the first column, and a comment of a member or of a value is indented by four spaces.

**RC1. `DaemonReloadRequest`.**

Old:

```rust
/// Makes the daemon read the workflow files of folder-managed spaces now, without waiting
/// for its periodic check. The answer lists the files it accepted, rejected or found gone.
```

New:

```rust
/// Makes the daemon read the workflow files of folder-managed spaces now, without waiting
/// for its periodic check. The answer lists the files it accepted, rejected or found gone,
/// and every file and folder that it could not read: such a path is listed as rejected, and
/// no workflow that was read from it or from a file below it is removed.
```

**RC2. `ReloadOutcome`.**

Old:

```rust
/// What a reload did with one workflow file.
```

New:

```rust
/// What a reload did with one workflow file, or with one path that it could not read.
```

**RC3. `ReloadOutcome::Rejected`.**

Old, in section 5.6 of 016:

```rust
    /// The file failed the check: the daemon keeps the version it had accepted before.
```

Old, in the source:

```rust
    /// The file failed the check, or another file of the space names the same workflow: the
    /// daemon keeps the version it had accepted before, if the workflow has one.
```

New:

```rust
    /// The file failed the check, or another file of the space names the same workflow, or
    /// the daemon could not read what is at the path, which can be a folder. The daemon keeps
    /// the version it had accepted before, if the workflow has one, and removes no workflow
    /// that was read from this path or from a file below it.
```

**RC4. `ReloadedFile`.**

Old, in section 5.6 of 016:

```rust
/// One workflow file that a reload found changed, new, broken or gone, and what the reload
/// did.
```

Old, in the source:

```rust
/// One workflow file that a reload found changed, new, broken or gone, or found to name a
/// workflow that another file of the space names too, and what the reload did.
```

New:

```rust
/// One workflow file that a reload found changed, new, broken or gone, or found to name a
/// workflow that another file of the space names too, or one path that the reload could not
/// read; and what the reload did.
```

**RC5. `ReloadedFile::file`.**

Old:

```rust
    /// The file, as an absolute path. With the outcome `removed`: the file that the workflow
    /// was read from.
```

New:

```rust
    /// The file, as an absolute path. With the outcome `removed`: the file that the workflow
    /// was read from. With `rejected` it can also be a path that the daemon could not read:
    /// a file, a folder below the folder of the space, or the folder of the space itself
    /// when the daemon could read nothing of the space.
```

**RC6. `DaemonReloadResponse::files`.**

Old:

```rust
    /// The files that the reload accepted, rejected or found gone, in the order of their
    /// spaces and, within a space, of their paths. A file that is accepted as it is has no
    /// entry.
```

New:

```rust
    /// The files that the reload accepted, rejected or found gone, and the paths that it
    /// could not read, in the order of their spaces and, within a space, of their paths. A
    /// file that is accepted as it is has no entry.
```

Not changed, because they stay true word for word: the comments of `ReloadOutcome::Accepted` and `ReloadOutcome::Removed`, of the members `space`, `workflow`, `outcome`, `version` and `findings` of `ReloadedFile`, of `DaemonReloadResponse` and of `DaemonReloadResponse::new`, and of `space` of `DaemonReloadRequest`. In them “the file” is the `file` of the entry. The comment of `workflow` (“when the file cannot be read that far, the accepted workflow that was read from this file. Absent when there is neither, and when more than one accepted workflow was read from it”) is rule RR9 for an unreadable path, and the comment of `version` (“Absent when a rejected file is about no accepted workflow”) holds for it too.

### 5.2 The module documentation

**RD1. The two points on `daemon_reload`** in the part “The daemon commands” of the module documentation of `crates/pero-contracts/src/api/mod.rs`. They stand in the source only; 016 does not hold the text (its X11 asks that the documentation gives the rules of section 7 in short). The first line of a point starts with `//! - ` and the others with `//!   `.

Old:

```rust
//! - `daemon_reload` reads the workflow files of the folder-managed spaces of the command
//!   now; it does nothing in an API-managed space and does not read the configuration. A
//!   file that fails the file layer is rejected. Several files of one space that name one
//!   workflow are all rejected, each with a finding that names every other one. A file that
//!   alone names its workflow is left as it is when it is the accepted copy at the place of
//!   the record; with the accepted bytes at another place the record follows it and keeps
//!   its version; a new or changed file becomes the next version, accepted by the caller
//!   through `reload`. In the last two cases the environment layer is run first, and a file
//!   with findings is rejected. A workflow is removed exactly when no file of the space
//!   names it and the file of its record was not rejected. A rejected file changes nothing
//!   and removes nothing, and what the reload does never depends on the order in which it
//!   reads the files.
//! - The answer of a reload is [`DaemonReloadResponse::new`] of one [`ReloadedFile`] for
//!   every file that was accepted or rejected and one for every workflow that was removed,
//!   the entry of a file before the `removed` entries of the workflows read from it. A
//!   rejected file is part of a success and is listed by every reload until it is fixed, so
//!   an answer without a `rejected` entry means that the folders and the accepted workflows
//!   of those spaces agree.
```

New:

```rust
//! - `daemon_reload` reads the workflow files of the folder-managed spaces of the command
//!   now; it does nothing in an API-managed space and does not read the configuration. A
//!   file that fails the file layer is rejected, and so is a path that the daemon could not
//!   read, a file or a folder. Several files of one space that name one workflow are all
//!   rejected, each with one finding for every other one. A file that alone names its
//!   workflow is left as it is when it is the accepted copy at the place of the record; with
//!   the accepted bytes at another place the record follows it and keeps its version; a new
//!   or changed file becomes the next version, accepted by the caller through `reload`. In
//!   the last two cases the environment layer is run first, and a file with findings is
//!   rejected. A workflow is removed exactly when no file of the space names it and the file
//!   of its record is neither a rejected path nor below one. A rejected path changes nothing
//!   and removes nothing, and what the reload does never depends on the order in which it
//!   reads the files. A space that the daemon could not read at all is left as it is, with
//!   its folder as the one rejected path: that is no error of the command.
//! - The answer of a reload is [`DaemonReloadResponse::new`] of one [`ReloadedFile`] for
//!   every file that was accepted or rejected, one for every path that could not be read and
//!   one for every workflow that was removed, the entry of a file before the `removed`
//!   entries of the workflows read from it. A rejected path is part of a success and is
//!   listed by every reload until it is fixed, so an answer without a `rejected` entry means
//!   that the daemon could read those spaces and that their folders and accepted workflows
//!   agree.
```

“each with one finding for every other one” replaces “each with a finding that names every other one”: B39, step 2, gives a file one finding for every other file (case 181 of 016), which code review 1 of 016 (finding 3) noted for the author of the reload. Nothing else of the module documentation changes; the sentence that names the owners of the module stays as it is, as 021 left it.

## 6. The marks in the specification of 016

A reader of 016 sees what this task changed in three ways.

**RM1. The pointer line.** A new paragraph directly under the line “Design pass 1, iteration 2. …” (line 3 of `tasks/016-contracts-api-workflows-daemon/spec.md`), with an empty line before and after it:

New:

```text
Task 023-contracts-reload-faults added three things to the rules of the reload, without a change of a type or of the wire format: a workflow whose file lies below a path that the reload rejected is not removed; a path that the reload cannot read is a rejected path with an entry of its own; and a space that the reload cannot read is left as it is and has one `rejected` entry, in an answer that is a success. Changed for it: six comments in the code block of section 5.6; and in section 7 the first paragraph, the row of `daemon_reload` in the table of the daemon commands, and B38 to B41. The old and the new text of each stand in sections 4 and 5 of `tasks/023-contracts-reload-faults/spec.md`, and the cases 205 to 221 of kind B in its `test-cases.md`. This file holds the new text, and it holds from the merge of 023. Decision D43 and the assumptions A41 and A48 say the rules in short, as 016 took them; where they say less than B38 to B41, the rules hold.
```

**The marks in the text.** They are part of the new texts of section 4: the parentheses “(Text of 023: …)” at the ends of the changed points, “(The last sentence is of 023.)” in the first paragraph of section 7 and “(text of 023: …)” in the row of the table. Steps 2 and 3 of B39 and the unchanged points of B40 carry none.

**RM2. The mark under the code block.** A comment in a code block of section 5 is the text of the source and of a schema, so it carries no mark. One new paragraph follows the block of section 5.6, after the sentence that stands there today (“`AccessLevel` is that of 013; `PoolName`, `SecretName` and `VarName` are those of `pero_contracts::workflow`.”), with an empty line before and after it:

New:

```text
The comments of `DaemonReloadRequest`, of `ReloadOutcome` and of its value `Rejected`, of `ReloadedFile` and of its member `file`, and of `files` of `DaemonReloadResponse` are as 023 reworded them.
```

**RM3. The pointer line of the test cases.** A new paragraph directly under the line “Design pass 1, iteration 2, which resolves `design-review-1.md`. …” (line 3 of `tasks/016-contracts-api-workflows-daemon/test-cases.md`), with an empty line before and after it. Nothing else of that file changes: no case of it gets another number, start, action or expected value.

New:

```text
Task 023-contracts-reload-faults added to the rules of the reload (B38 to B41) what a reload does with a path and with a space that it cannot read. No case of this file changed: the cases 174 to 204 have no such path, and the new rules give them the entries and the records that stand here. The cases 205 to 221 of kind B, in `tasks/023-contracts-reload-faults/test-cases.md`, cover the additions; 155, which took the stub of the reload over from 150, and 222 owe them as they owe the cases 174 to 204.
```

**From when.** The new text holds from the merge of 023. Until then the old text holds, and nothing is built on either in between: 155, the first task that answers `daemon_reload`, starts its design after 023, and 222 waits for 023 too.

## 7. An example answer

It is for the readers of section 12 and no test holds it; statement Z14 says what was checked. A caller who is a member of `team` and of `team-eu` reloads without a space. In `team`, the workflows folder of the source `billing` cannot be listed; the file of `nightly`, accepted at version 2, has grown over the size limit, and 222 reports that as an unreadable path; and the file of `report`, in the source `portal-eu`, is gone from a folder that could be read. The folder of `team-eu` does not exist. The value is `DaemonReloadResponse::new(files)`, where `files` holds the four entries in the order: the entry of `team-eu`, the entry of `nightly.yaml`, the `removed` entry, the entry of `billing/pero`. Written with `serde_json::to_string_pretty`:

```json
{
  "files": [
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/billing/pero",
      "outcome": "rejected",
      "findings": [
        {
          "layer": "file",
          "message": "cannot read /srv/pero/spaces/team/billing/pero: Permission denied (os error 13)"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal-eu/pero/report.yaml",
      "workflow": "report",
      "outcome": "removed",
      "version": 5,
      "findings": []
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "rejected",
      "version": 2,
      "findings": [
        {
          "layer": "file",
          "message": "the workflow file /srv/pero/spaces/team/portal/pero/nightly.yaml has more than 262144 bytes"
        }
      ]
    },
    {
      "space": "team-eu",
      "file": "/srv/pero/spaces/team-eu",
      "outcome": "rejected",
      "findings": [
        {
          "layer": "file",
          "message": "the space folder /srv/pero/spaces/team-eu does not exist"
        }
      ]
    }
  ]
}
```

The three messages are those that the errors of 134 give today (`ScanEntryError::Read` with its cause, `WorkflowFileError::TooLarge`, `ScanError::Missing`); they are examples, and no rule of this task fixes a message. Whatever was read from a file below `billing/pero` is not in the answer: it stays as it is. `nightly` stays at version 2. `report` is removed, because `portal-eu/pero` could be read and its file is gone; that `portal-eu/…` stands before `portal/…` is the order of M4.

## 8. Statements

After development these hold. Z1 to Z6 are about the texts in their places. Z7 to Z13 are about what the new texts say. Z14 to Z16 are about types, schemas and tests, and Z17 about the cases for a backend.

- Z1. `tasks/016-contracts-api-workflows-daemon/spec.md` holds the new text of RR1 to RR10 exactly as section 4 gives it, at the place of the old text, and the old text of each is no longer in the file. It holds the paragraphs RM1 and RM2 at their places. No other line of the file differs from main, but the comments of statement Z2.
- Z2. The code block of section 5.6 of 016 holds the new comments RC1 to RC6, line for line; the old text of each, as section 5.1 gives it for 016, is gone. Nothing else of the block differs from main.
- Z3. `crates/pero-contracts/src/api/daemon.rs` holds the new comments RC1 to RC6, line for line as in section 5.6 of 016. Each stands directly above the attributes of its type, or directly above its member or value, where the old comment stood.
- Z4. `crates/pero-contracts/src/api/mod.rs` holds the two points of RD1, line for line, at the place of the old two, between the point on `daemon_status` and the point on `secret_names`.
- Z5. The diff of `crates/` between main and the task branch holds only removed and added comment lines, in those two files: lines that start with `/// ` or with four spaces and `/// ` in `daemon.rs`, 16 added and 9 removed, and lines that start with `//! ` in `mod.rs`, 17 added and 14 removed, as `git diff --numstat` counts them. No type, member, variant, attribute, constant, function, test or manifest line changes. No line of the two files is longer than 100 columns.
- Z6. `tasks/016-contracts-api-workflows-daemon/test-cases.md` holds the paragraph RM3 at its place and differs from main in nothing else. No file under `tests/acceptance/` differs from main, no file of another crate does, and `scripts/check.sh` passes.
- Z7. **(a)** By the new step 4 a workflow is removed exactly when no workflow file of the space names it and the file of its record is neither a rejected path nor below one. A workflow whose file lies below a folder that the reload could not look into is kept, with its record and its accepted copy unchanged. A workflow whose file is gone from a folder that the reload could read is removed, whatever else of the space is unreadable. A path that only starts with the text of a rejected path, without a `/` after it, is not below it.
- Z8. For a reload in which no path and no space is unreadable, B38 to B41 give after this task what they gave before it: every expected entry and every expected record of the cases 174 to 204 of 016 stands. The one difference of the letter, “a path below” a rejected workflow file, names nothing: a workflow file is a file, and no file of a record lies below it.
- Z9. **(b)** An unreadable path has exactly one entry: `rejected`, the path as `file`, at least one finding, each with the layer `file` and no `step`. Its `workflow` is the workflow whose record, after the reload, names exactly that path, and absent when no record does and when more than one does; its `version` is the version of that workflow. It keeps no workflow file from being accepted, and steps 2 and 3 of B39 give a workflow file the result that they give when the unreadable path is not there.
- Z10. **(c)** For a space that the reload cannot read, the answer holds exactly one entry of that space: `rejected`, the folder of the space as `file`, no `workflow`, no `version`, at least one finding, each with the layer `file` and no `step`. No record and no accepted copy of the space changes, whatever its records name, and nothing is accepted or removed there. The command succeeds, with a request that names the space and with one that names none, and every other space of the command is reloaded as B38 to B41 say for a space alone.
- Z11. B41 holds with the additions. A second reload, with nothing changed in between, answers with exactly the `rejected` entries of the first, with the same members, and changes no record. An answer without a `rejected` entry means that the daemon could read the folders of the spaces of the command and that folders and accepted workflows agree one to one.
- Z12. The eight points of section 3.3 follow from the new texts, each from the rule that it names, and no answer of its list of forbidden answers is allowed by them.
- Z13. No sentence of RC1 to RC6 or of RD1 promises what B38 to B41 do not, and none names a task, a type of another crate or a number. The contract says in no place which paths are unreadable or when a space cannot be read: B38 names 134 and 222 for both.
- Z14. No type changes, and the types of main carry every answer that the new rules give. The example of section 7 is `to_string_pretty` of `DaemonReloadResponse::new` of its four entries, given in the order that section 7 names; it reads back as an equal value; it is valid against the schema that `schemars::schema_for!(DaemonReloadResponse)` gives; and `decode_response::<DaemonReloadRequest>` reads what `encode_response` writes for it. A throwaway program showed all four on main (`notes.md`); no test holds the example.
- Z15. The schemas that `schemars` generates differ from those of main in six `description` texts and in nothing else (section 10).
- Z16. No frozen acceptance case changes (section 9).
- Z17. Each of the cases 205 to 221 follows from B38 to B41 as section 4 words them, with the entries in the order of M4, and each keeps the two checks of case 202 of 016: the same answer when the files are read in the opposite order, and a second reload that answers with exactly the `rejected` entries and changes no record.

## 9. The frozen acceptance tests

**No frozen case changes**, of 016 (`tests/acceptance/tests/contracts_api_workflows_daemon/`), of 013 (`tests/acceptance/tests/contracts_api/`), of 154 (`tests/acceptance/tests/api_stub/`) or of any other task, and no line of a closed task is on a list for the acceptance test author. This is how it was checked, on main 29ab853 and again on main e03e266, which holds 122, 156, 135 and 113; `notes.md` has the commands.

1. **No test holds a text that changes.** A search of `crates/`, `tests/`, `scripts/` and `.github/` for fourteen pieces of the six old comments and of the two old points finds them only in `crates/pero-contracts/src/api/daemon.rs` and `crates/pero-contracts/src/api/mod.rs`, at those texts themselves. No unit test of the crate holds one.
2. **No test compares a description.** The schema cases of 016 (`contracts_api_workflows_daemon/schemas.rs`) ask of a `description` only that it is a text that is not empty, as those of 013 do. The other schema cases ask for the member names, the closed objects, the texts of the enums and that the examples are valid. None of that changes.
3. **No test asserts the old meaning.** The rules of section 7 of 016 have no test in 016: “No function of this module can check these rules.” Twelve files under `tests/acceptance/` name `daemon_reload` or one of its types. The ten of `contracts_api_workflows_daemon` check forms: the members and the strict reading, the three texts, the order of M4, the examples `Ex23` and `Ex27`, and test backends that answer with no files. None holds “a workflow below an unreadable folder is removed”, “an entry is always about a workflow file” or “a reload of a missing folder is an error”. The two of `access` build `DaemonReloadRequest` values to test the access check and read no answer.
4. **No command is served yet.** No frozen file of `api_stub`, `api_server` or `skeleton`, and no file of the harness in `tests/acceptance/src/`, names `daemon_reload` or one of the reload types; neither does a file of the four targets that main e03e266 has and the branch has not (`api_stub_apply`, `platform_open`, `state_prune`, `wrapper_grace_group`). On main the stub of 154 and 156 answers `daemon_reload` with `unavailable` (`crates/pero-api/src/stub/mod.rs`: the command is “answered `unavailable` until the tasks 151 and 155 serve [it]”), and by 154 (its A4) no frozen test holds that answer. The one test that names it is a unit test of `pero-api` (`crates/pero-api/src/tests/stub.rs`, the list `NOT_SERVED`), which 155 changes when it serves the command. So neither the stub nor its tests fix a behaviour that this task changes.
5. **No change is forced in another crate.** No type, member or variant changes, so no literal stops compiling: `pero-api`, `pero` and the acceptance crate build as they are.
6. **No test reads a file that this task edits.** The cases that read files of the repository read the root `Cargo.toml` and `CLAUDE.md` (013, cases 90 and 91) and scan sources for the texts `unsafe_code` and `target_os` (010, case 81); the new comments hold neither text.

What fixes the present types, so that a later task knows what a change of them costs, is in section 3.5.

So the freeze check of the main session for this task has an empty file list: the branch must change no file under `tests/acceptance/` (statement Z6).

## 10. The published schemas

**What `schemars` makes of a comment** (021, section 9, measured there; seen again in the output of the throwaway program of this design): the `description` of a type, a member or a value is its documentation comment with the `///` and one blank removed from each line, and one line feed where the source has a line break.

**What changes, byte for byte.** Six `description` texts, and nothing else of any schema:

| Schema of | Place | Old text | New text |
| --- | --- | --- | --- |
| `DaemonReloadRequest` | the root | 174 bytes, two lines | 333 bytes, four lines |
| `DaemonReloadResponse` | `$defs.ReloadOutcome` | 41 bytes, one line | 82 bytes, one line |
| `DaemonReloadResponse` | the value `rejected` of `$defs.ReloadOutcome` | 158 bytes, two lines | 309 bytes, four lines |
| `DaemonReloadResponse` | `$defs.ReloadedFile` | 162 bytes, two lines | 206 bytes, three lines |
| `DaemonReloadResponse` | `file` of `$defs.ReloadedFile` | 100 bytes, two lines | 301 bytes, four lines |
| `DaemonReloadResponse` | `files` | 172 bytes, three lines | 210 bytes, three lines |

Each new text is the new comment of section 5.1 without its `///` prefixes, its lines joined by one line feed. No attribute `#[schemars(…)]` or `#[serde(…)]` changes, and `schemars` takes nothing else of a schema from a comment, so no other keyword of any member or definition differs. The module documentation (RD1) is in no schema.

**No file changes.** No schema is stored in the repository.

**Who could notice.** `CLAUDE.md`, “JSON Schema”, names what Pero publishes: the workflow format and the inputs of API and MCP commands.

- The description of `DaemonReloadRequest` is in a published schema: the input schema of `daemon_reload`, which 013 gives to the MCP tool of 153 through `CommandInfo::request_schema`. An agent will read the new text there, and that is the purpose (decision D13). No merged code serves the schema yet.
- The other five are in the answer schema, which `CommandInfo::response_schema` can generate and nothing publishes.
- A consumer that validates documents sees no difference: a `description` takes no part in validation.

## 11. Ownership, files and dependencies

The task owns the wording of the API contract. It may touch these files and no other:

| File | What |
| --- | --- |
| `crates/pero-contracts/src/api/daemon.rs` | The six comments RC1 to RC6 |
| `crates/pero-contracts/src/api/mod.rs` | The two points of RD1 in the module documentation |
| `tasks/016-contracts-api-workflows-daemon/spec.md` | RR1 to RR10, RC1 to RC6 in the code block of section 5.6, RM1 and RM2 |
| `tasks/016-contracts-api-workflows-daemon/test-cases.md` | The paragraph RM3 |
| `tasks/023-contracts-reload-faults/` | This folder |
| `docs/open-questions.md` | The section `## 023-contracts-reload-faults` only |

Not touched: every other source file, every `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, everything under `tests/acceptance/`, `crates/pero-api`, `crates/pero-config`, and the specifications of 013, 131, 134, 150 and 154.

**Dependencies.** None is added, removed or changed. No technical decision of `CLAUDE.md` is touched.

**Split.** None (decision D17). The three additions are one change of four rules that refer to one another: (a) needs the unreadable path of (b), and (c) is the same decision for the whole folder. They belong in one pull request, and 155 and 222 should read one text. Changes needed elsewhere are none: no other crate changes (section 9, point 5).

**Work of the developer.** Copy the new texts of sections 4 and 5 into their places, add the paragraphs RM1 to RM3 of section 6, run `scripts/check.sh`, and write in `notes.md` what was done. Where section 5.1 gives two old texts, the one “in the source” is replaced in `daemon.rs` and the one “in section 5.6 of 016” in the specification. `cargo fmt` does not rewrap comments in this workspace; the lines stay as given, and the longest new one has 94 columns.

**The acceptance step.** No test is written (decision D16). `test-cases.md` says what the acceptance test author does in its place: repeat the searches of section 9 and record an empty file list.

**With 019.** 019-contracts-step-log-state is merged before this task. It touches the state files, `tasks/012-contracts-state/` and frozen files of 012, 020 and 110, and nothing that this task touches but `docs/open-questions.md`, where each task appends a section of its own and the file is merged by union (`.gitattributes`).

## 12. Notes for other tasks

These are notes and advice, no rules. What binds is section 7 of 016 as section 4 words it.

### 155-api-stub-reload

1. It owes the 48 cases of kind B as tests of the stub: 174 to 204 of 016 and 205 to 221 of this task. The setting of the new cases is in `test-cases.md`, written so that a design can copy it.
2. The seed of the stub needs three things beyond the files of a folder-managed space that 150 and 154 foresee: the folder of a space; a way to mark a path of a space as unreadable, with the findings that the answer shall hold; and a way to mark a whole space as one that the reload cannot read, with its findings. The stub decides nothing about why: a test says which paths are unreadable.
3. A workflow file that the seed holds below a path marked unreadable is not seen by the reload (B38: no workflow file lies below an unreadable path). The stub may refuse such a seed or pass the file over; the cases never seed one.
4. The expected values of all 48 cases were run against a model of B38 to B41 that was written for this design (`notes.md`). It is scratch and not in the repository: the stub is written from the rules, not from it.

### 222-reload-gate

1. It owes the same 48 cases as tests of the daemon, and builds the reload and the periodic check on the scan of 134.
2. **The mapping from 134.** Every `ScanEntryError` of `SpaceScan::faults()` is an unreadable path, with `path()` as `file`. A `WorkflowFileError` of `WorkflowFile::read` is an unreadable path at the path of that file, or, for `TooLarge`, a failure of layer 1 if 222 prefers (B38 leaves it open; the entry differs only in its findings). A `ScanError` is “the reload cannot read the space”; its entry has the folder of the space as `file`, which is `Space::folder()` without the `/` characters at its end, also when the error names another path (`ScanError::Read` for `<folder>/pero`, 134 S3). The finding is the chain of the error with the layer `file`; two faults that have one path (134, the question of development 1 on R1) give one entry with two findings, in the order of the faults.
3. **Step 4.** A workflow is kept when `scan.hides(source_file)` is true, and also when its `source_file` is the path of a workflow file that this reload rejected or whose read failed: `hides` knows the faults of the scan only.
4. **The messages** are 222’s. They keep B28 of 016: one sentence that names the path, and no secret value. A `file` can hold a control character, or U+FFFD in place of bytes that are not UTF-8 (134, S6 and F2); the messages of 134 replace control characters, the `path` fields do not.
5. **Notifications.** The concept says that the daemon sends the default failed notification of the space “when a workflow fails the check on reload”. An unreadable folder is no workflow, so the concept does not cover it. The advice is to send that notification for an unreadable path and for a space that cannot be read too, once when the state begins and not at every check: otherwise a workflow keeps running an old version for days and nobody is told. 222 decides, and records it for the person.
6. **The periodic check** takes the same four steps and answers nobody. What design review 1 of 134 (finding 4) asks of it stands: keep as “the last scan” the one that was taken before the bytes were read; start no second scan of a space while one has not returned; do not let the question whether a rejected path is reported again rest on `same_as`; a state that lasts, such as a missing folder, is reported once and not every half a minute (134, note 7). The rules of the contract bind the outcome of a reload and not the way to it, so they do not rule out a check that looks at file dates first (016, design review 2, finding 3).
7. **A scan that does not return.** B41 says that the command answers when every file has been dealt with. If 222 gives up on a folder after a wait of its own, on a network drive that hangs, the answer is the one of rule (c): the reload cannot read the space. No contracts task is needed for that.
8. **“Known and empty.”** Design review 1 of 134 (finding 1) lists states in which the scan answers with no source and no fault although it could not see: an empty mount point, a clone of which only `.git` exists, a `pero` that was renamed away, a subfolder that lost its `pero`. Step 4 then removes the workflows, after this task as before. The remedies that the review names stay open for 222 and for the person (question 1 of 134). One of them needs no contracts task: a state that 222 or 134 decides to treat as “nothing is known” is, by B38 as it now stands, a space that the reload cannot read, and rule (c) gives its answer. A remedy that changes what the *command* answers in another way, such as a reload that refuses to remove the last workflow of a space, would be a contracts task.
9. **A record without `source_file`.** After a change of the management mode from `api` to `folder`, 131 asks the first reload to treat such a record “as a record whose file is none of the files of this reload”. With an unreadable path in the space that removes a workflow whose file may be the hidden one. B38 says that the rules do not cover a changed management mode; the advice is to remove no record without a `source_file` in a reload that has an unreadable path in the space. (Text of 030: this is a rule now, and a wider one. B38 covers such a record, and step 4 of B39 removes its workflow only when step 1 of the reload rejected nothing in the space, neither an unreadable path nor a file that fails layer 1.)
10. `internal` stays the answer for a failure of the daemon itself, such as an accepted copy that cannot be written (013, B7). A fault of the spaces root is never `internal`.
11. **Tests on a real folder.** An unreadable path can be made without special rights by a link that leads nowhere at the place of a source, or by a folder with the name of a workflow file; a mode without read permission works only when the tests do not run as root (134 uses all three in its acceptance tests). A space that cannot be read is a folder that does not exist.

### 210-scheduler-schedule

1. The periodic check of file dates is built by 222, not by 210 (134, design review 1, finding 4).
2. A workflow that a reload keeps because its file is a rejected path or lies below one is, for the scheduler, a workflow like every other: it exists, its record and its accepted copy are unchanged, and its schedule goes on (concept, “Workflow version”: “the accepted copy stays and keeps running”). Nothing in `ScheduleStatus` or in a summary says that its file cannot be read.
3. Such a workflow can fail at its start for the same cause: a step with a working directory that starts with `./` runs under the source root, which may be the folder that cannot be read. That is a failed run with its notification, and not a matter of the scheduler.

### 152-cli

1. `pero reload` prints every entry and ends with the exit code 1 when an entry is `rejected`, as 016 advises; that covers an unreadable path and a space that cannot be read without a line of code for them.
2. The `file` of a `rejected` entry can be a folder, or the folder of a space, and such an entry has no `workflow`: print the path and the findings, and do not call the entry a workflow file.
3. A `file` can hold a control character (note 4 for 222): write it so that it cannot change the terminal.
4. An answer with no files still reads as “everything is accepted”, and now also as “every folder could be read”; the advice of 016 for a caller who is a member of no folder-managed space stands.
5. `pero reload` for a space whose folder is not there yet ends with the exit code 1 every time, also when the space has no workflow (decision D10; it is a question for the person).

### 153-mcp

1. The description of the tool `daemon_reload` is the comment RC1, through the request schema. It tells an agent that a path which could not be read is listed as rejected and that nothing read from it is removed.
2. An agent that goes to the `file` of a `rejected` entry to repair a workflow may find a folder; the finding says why.

### 161-dashboard-pages

Nothing to build. `daemon_reload` is not read-only, so `pero ui` does not forward it (016, the note for 160). A workflow that a reload kept below an unreadable path looks in `workflow_list` and `workflow_show` as it did before; no member says that its file cannot be read.

### 300-assembly

1. A space folder that is missing or cannot be read does not stop the daemon and removes no workflow (rule (c); 131 does not look at whether a folder exists). The first check after the start reports it.
2. The guard of the nineteen commands needs nothing new: `daemon_reload` has no new error code, and B21 holds as before.
3. If 300 reports at the start what 134 asks it to (space folders that hold one another), it may name there a space folder that cannot be read; that is advice.

### The main session

1. **The board.** Row 155: “owes the kind B cases 174 to 204 of 016 and 205 to 221 of 023”. Row 222: the same cases, as tests of the daemon.
2. **The freeze check** has an empty file list: `git diff --exit-code main...HEAD -- tests/acceptance` alone (section 9).
3. **The acceptance step** writes no test; `test-cases.md` says what it does.
4. **In passing**, two points of code review 1 of 016 are closed: finding 3 (the module documentation said “a finding that names every other one”) and finding 4 (section 5.6 of 016 and the source differed by two clauses in two comments).
5. **For 232 and 302** (documentation and installation), one sentence beside those that 134 passes on: a folder that the daemon cannot read keeps its workflows running from their accepted copies, and `pero reload` lists it every time until it can be read.

## 13. Assumptions

The same entries stand in `docs/open-questions.md`, section `## 023-contracts-reload-faults`.

- A1. No type changes. A path that the reload cannot read, and a space that it cannot read, are `rejected` entries of the types of 016, and no member tells a client which kind of rejected path an entry is about (D1, D2).
- A2. Step 4 keeps a workflow whose record names a rejected path or a path below one, compared as texts, and nothing else: a workflow whose file is gone from a readable folder is removed while another folder is unreadable (D3, D4).
- A3. An unreadable path names no workflow and hides what lies below it, so steps 2 and 3 see the readable files only. **Consequence, for the person:** while a folder is unreadable, a file elsewhere that names a workflow of that folder is accepted as the only file of its name. A copy that was rejected at every reload as a second file of the name is thus accepted when the folder of the first becomes unreadable, also for a short time; when the folder comes back, both are rejected and the workflow stays at the version of the copy. 016 does the same today when the first file is broken (its case 192).
- A4. The findings of an unreadable path and of a space that cannot be read have the layer `file`, and there is at least one. The contract fixes the layer, although design review 1 of 134 left it to 222, because the stub of 155 and the daemon of 222 owe the same cases (D6).
- A5. The entry of an unreadable path has the `workflow` and the `version` of the record that names exactly that path, as a file that fails layer 1 has. The board line said “with `workflow` and `version` absent”; that holds for a folder and for the folder of a space (D7).
- A6. A space that the reload cannot read is left as it is and has one `rejected` entry with its folder, in an answer that is a success; the other spaces of the command are reloaded. **For the person:** the entry is given every time, also for a space that has no workflow and whose folder is not there yet, so `pero reload` then reports a failure until the folder exists. The other choice, to pass over a missing folder of a space without workflows, would make an answer without a `rejected` entry mean less (D8, D9, D10).
- A7. The contract does not say which paths are unreadable or when a space cannot be read; 134 and 222 decide. So the state in which the scan answers “known and empty” where it could not see is not settled here: it stays with question 1 of 134 for the person, and with 222 (D11; section 12, note 8 for 222).
- A8. The six comments and the two points of the module documentation are reworded, and the description of `DaemonReloadRequest`, which a published schema holds, carries the rule for an agent (D13).
- A9. 016 holds the new text in place, with a pointer line and marks, from the merge of 023. D43, A41 and A48 of 016 are not edited (D14).
- A10. The seventeen new cases for a backend stand in `test-cases.md` of this task, with the numbers 205 to 221, and no case of 016 is edited (D15).
- A11. No acceptance test and no unit test is written; the acceptance step repeats the searches of section 9 and records an empty file list (D16).

**For the person**, in one place: the consequence of A3; the question of A6; and, with (a) and (c) together, that a folder which cannot be read keeps every workflow that was read from it running from its accepted copy for as long as it lasts, which is what the concept says of a file that fails the check and what 134 already told the person of a space folder that is removed. Whether a notification is sent for such a folder is 222’s to decide (note 5 for 222).
