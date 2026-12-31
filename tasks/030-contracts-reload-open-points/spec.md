# 030-contracts-reload-open-points: specification

Design pass 1, iteration 1.

This is a contracts task. It closes five open points of the reload contract, which is `DaemonReloadResponse` with the rules B38 to B41 of `tasks/016-contracts-api-workflows-daemon/spec.md`, as `tasks/023-contracts-reload-faults/spec.md` words them. One type changes: `file` of a `ReloadedFile` becomes an `Option<String>`. The rest is sentences of approved specifications of closed tasks, for which this task is the specification review, and cases for a backend. The texts are given exactly, so that the developer copies them and the reviewers compare them.

“016”, “023”, “155”, “131”, “134”, “111”, “221”, “013” and “024” are the specifications of those tasks: `tasks/016-contracts-api-workflows-daemon/spec.md`, `tasks/023-contracts-reload-faults/spec.md`, `tasks/155-api-stub-reload/spec.md`, `tasks/131-config-spaces/spec.md`, `tasks/134-config-sources/spec.md`, `tasks/111-state-workflows/spec.md`, `tasks/221-apply-versions/spec.md`, `tasks/013-contracts-api/spec.md` and `tasks/024-contracts-attempt-log-stop/spec.md`. A rule “B39” or a statement “M4” without a task named is one of 016. “The record” of a workflow is its `state::AcceptedWorkflow`, as in 016. Line numbers are those of the branch point, main 12fe303; main 3499369 (024 merged) has every file that this specification names unchanged (measured, `notes.md`).

## 1. Scope

The board line, part “Contracts”, in its words: “the open points of the reload contract”, proposed by the design of 155 and confirmed by its design review 1. “(1) The entry of a reload answer for a removed workflow whose record has no `source_file`”, of which the line says: “DECIDED by the person on 2026-12-31 for point (1): choice (a), the contract gets an entry for that removal (most likely an optional `file` for a `removed` entry; the design fixes the exact form and lists the frozen tests of 155 that then go through specification review); choice (b), forbidding the change of the management mode, is not taken.” “(2) the three open points of finding 1 of 023 design review 1; (3) a file whose workflow has no next version number; (4) two missing kind B cases, the reload after 215 and the second reload of 220; (5) a contracts test for the prefix order of `DaemonReloadResponse::new`.” 152 and 153 are designed after this task, and 222 depends on it.

In scope:

- **Point 1.** `ReloadedFile::file` as an optional member; the rules of 016 for a record that names no file; what the published schemas say; the frozen acceptance tests of 016 and 155 that the type breaks, line by line.
- **Point 2.** Four clauses in B38: how the text of an unreadable path is written, what lies below the folder `/`, the folder of a space that is itself its one source, and that no unreadable path lies at or below another.
- **Point 3.** One rule in step 3 (c) of B39: a file for whose workflow there is no next version number is rejected.
- **Point 4.** The two cases, as the kind B cases 222 and 223 of `test-cases.md`, and where each belongs.
- **Point 5.** The order of `DaemonReloadResponse::new` for a text and a longer text that starts with it, held by frozen acceptance tests of the contracts crate and by unit tests; M4 says it in words.
- The marked amendments of 016, 023, 155 and 131 that follow from the five points.
- Five lines of `crates/pero-api/src/stub/reload.rs` that the compiler asks for.

Out of scope:

- Choice (b) of the person’s decision, forbidding a change of the management mode while a space has workflows. It was not taken and is not designed.
- The logic of the stub of 155. Its refusal of a seed with a record without `source_file` stays; lifting it is the proposed task `165-api-stub-reload-no-file` (section 13).
- The reload of the daemon (222), `pero reload` (152) and the MCP tool (153). Section 14 says what each gets.
- State files. `AcceptedWorkflow` and every other state document are untouched: this is an API answer.
- A new outcome, a new member, a new command, a new error code or exit code.
- The three notes of 221, section 12 (“Needed in a contract”): B31 and `previous` after a damaged record, B32 and a delete with a damaged record, and Q13. They are about apply and delete, the first of them changes a comment of a state type, and the main session keeps them on the list for 022 or 025 (024, section 14).
- `CLAUDE.md`, every `Cargo.toml`, `Cargo.lock`: no dependency and no technical decision changes.

## 2. Decisions

- **D1. `file` of a `ReloadedFile` is an `Option<String>`, left out when it is absent.** The person’s decision of 2026-12-31, choice (a): the answer says the truth, the workflow was removed and there is no file to name. `CLAUDE.md`, “Contracts”: “a field that may be absent is an `Option` that is left out when empty”; “Paths”: a path in a contract type is a `String`. Considered and not taken: (i) the empty text as “no file”, a magic value that a client would print as a path and that contradicts B40, “every `file` is an absolute path”; (ii) a second list of removed workflows beside `files`, two places for one fact with no order between them; (iii) the folder of the space as `file`, which is untrue and gives the entry the key of a space that the reload cannot read; (iv) a fourth outcome: the outcome is `removed`, and 023, D2 says why a client gains nothing from more outcomes; (v) a sum type of a file entry and a workflow entry, which changes the wire form of every entry.
- **D2. One kind of entry lacks the member, and the type does not check which.** The rule is B40: the `removed` entry of a workflow whose record has no file, and no other entry. The types are plain data (016, J4), so reading accepts an `accepted` entry without `file`; a backend never writes one.
- **D3. The member keeps its place, and an entry with a file keeps its bytes.** `file` stays the second member of the declaration. So every answer that could be written before is written byte for byte as before, and `Ex23` and `Ex27` of 016 stand (016, J1: an optional member is written at its place, only when it has a value).
- **D4. `null` reads as absent.** `CLAUDE.md`, “Contracts”: for an `Option`, `null` reads as absent; 016, J3.
- **D5. An entry without a file stands before every entry of its space that has one.** The code of `DaemonReloadResponse::new` does not change: it compares `space` and then `file`, and for an `Option` the standard order puts `None` before every `Some`. The other choice, last, needs a comparison of its own and gains nothing. Entries of one space without a file keep the order they were given in, and B40 says that a backend gives them in the order of their workflows. Assumption A7.
- **D6. The rules cover a record that names no file.** 016, B38 said that they do not, and passed the question to 131; 131, D22 and its note for 221 and 222 answered it in one sentence; 155, D8 found that the contract had no entry for it. From this task on B38 to B40 say it: such a record follows a file with its bytes (step 3 (b)), gets the next version from a file with other bytes (step 3 (c)), and step 4 has a condition of its own for it (D7).
- **D7. A workflow whose record has no file is removed when no workflow file names it and step 1 rejected nothing in the space.** A record with a file is kept while its file is a rejected path or lies below one. A record without a file has no path to compare, so any path that the reload could not read as a workflow, an unreadable path or a file that fails layer 1, may be its file. The concept, “Workflow version”: “a file that fails the check on reload therefore changes nothing: the accepted copy stays and keeps running until a valid file arrives”; 134, D14: “a fault means ‘something is here and I could not read it’”; 023, note 9 for 222 advised the half of it that concerns an unreadable path. The cost: after a change of the management mode, a workflow that should go stays for as long as one path of the space is rejected in step 1, and the answer lists that path every time. Two other rules were considered: removal whenever no file names the workflow, which is 131 as it was written and removes the workflow of a file that is merely broken; and keeping only while an unreadable path exists, which is the advice of 023 and treats a broken file as a file that is gone. Assumption A3, for the person.
- **D8. A file that step 2 or the rest of layer 2 rejected keeps no workflow whose record has no file.** Such a file names a workflow, so it is known not to be the file of another one. This is the rule that 016 has for a record with a file: a rejected path keeps the workflow that it names and the workflows whose record names it.
- **D9. B41 stays as it is.** Both of its promises hold with a record that has no file: a second reload with nothing changed answers with the `rejected` entries of the first and changes nothing, and an answer without a `rejected` entry means that folders and accepted workflows agree one to one, so every record then has a file. Checked with a model (`notes.md`).
- **D10. Point 2: four clauses in B38, and no rule of step 4 changes.** 023, design review 1, finding 1 (P3) named them; 155 took them as its seed rules (SC2, checks 2, 3 and 6; A2, A3), and 134 builds every path that way (C3, S1, S6, F2, F3). The contract now says what both already do.
- **D11. Point 3: a file for whose workflow there is no next version number is rejected.** The file passed both layers and cannot be accepted. The concept, “Preflight check”, “Gate on reload”: the daemon “does not accept the new version, keeps the last valid one”. An error of the command is not taken: B41 says that the command answers when every file has been dealt with, a reload is about many files and many spaces, and the periodic check has nobody to answer an error to. The stub of 155 does this already, as a shown choice (its D13 and RL13). The apply keeps its answer, `internal` (221, D12): it is about one file, and its error is its answer. Assumption A5, for the person.
- **D12. Point 4: the two cases are cases of this task, numbered on from 221.** They are 222 and 223 of `test-cases.md`. The test cases of 023 get a pointer and no new row, so its case numbers and counts stand. 155 holds both already, as rows 52 and 51 with case 60 of its table; 222 owes them.
- **D13. Point 5: the order is held in the contracts crate.** 023, the acceptance step, and 155, section 12, point 5: no frozen test of `pero-contracts` held that a text stands before a longer text that starts with it; only rows of 155 did, through the stub. The new acceptance target holds it for spaces and for paths, with the order of entries without a file.
- **D14. The prefix `/v1/` stays, and no format version is involved.** 013, D2: `v1` “changes only when a deployed client could misread an answer”. No client of `daemon_reload` is deployed or merged, and a client of the type before would not misread an answer: it would refuse it (section 9). `CLAUDE.md` gives a format version to workflow files and state files, not to API answers.
- **D15. The request type and its comment do not change.** The comment of `DaemonReloadRequest` is the description of the tool for an agent (023, D13). It stays true, and the published input schema of `daemon_reload` stays byte for byte (section 11).
- **D16. Frozen tests of 016 and 155 change in 26 lines, which become 35.** Rust refuses the old lines, and two cases of 016 expect `file` among the required members. Section 10 gives every line; it is the smallest change that keeps every assertion that still holds.
- **D17. The stub of 155 gets five lines here and its logic in a task of its own.** The five lines are `Some(…)` around a path, without which the workspace does not build. The stub then answers every seed as before, byte for byte. Lifting the refusal of a record without `source_file` is not one line: it changes a `SeedError` that the frozen case 81 of 155 expects, adds a branch to step 4 with the rule of D7, adds an entry without `file`, and needs rows of its own. `CLAUDE.md`, “Roles and the loop”: “Work inside the crate your task owns. If you need a change elsewhere, record it as a task.” The setter of 024 was different: an addition on which no behaviour and no frozen test depended.
- **D18. The amendments are marked as 023 and 024 marked theirs.** A pointer paragraph at the head of each changed file, the new text in place, and a mark “(Text of 030: …)” where a rule changed. Sections 7 and 8 hold the old and the new text of each.

## 3. Who writes an entry without a file, who reads it, and what a client sees

**Who writes it.** A backend of `daemon_reload`, in one situation: step 4 of B39 removes a workflow whose record has no `source_file`. Such a record is left by an apply (B31: “no `source_file`”), and it stands in a folder-managed space only when the management mode of the space was changed from `api` to `folder` in the configuration, across a restart (131, D22). The daemon of 222 is the one backend that will write it. The stub of 155 does not write it until `165-api-stub-reload-no-file`: it refuses the seed that would lead to it.

**How often.** At most once for each such workflow: the entry says that the workflow is gone. A record that a file takes over gets a `source_file` and is a record like every other from then on. So entries without a file appear in the first reloads after a change of the management mode and never again.

**Who reads it.** `decode_response::<DaemonReloadRequest>`, which the client of `pero-api` calls for `pero reload` (152) and for the MCP tool (153). Neither exists yet. `pero ui` forwards read-only commands only, and `daemon_reload` is none.

**What a client sees.** The JSON object of the entry has no member `file`: not `null`, not the empty text.

```json
{"space":"sandbox","workflow":"cleanup","outcome":"removed","version":3,"findings":[]}
```

- `workflow` and `version` are present, as in every `removed` entry (B40): the name and the last accepted version.
- The entry stands before the entries of its space that have a file (M4).
- A client can rely on this: an entry without `file` has the outcome `removed`; every `accepted` and every `rejected` entry has a `file`; and within one space, an answer that holds a `removed` entry without `file` holds no `rejected` entry with a finding of the layer `file` (B39, step 4).
- A client must not treat the entry as a failure. For 152 the advice of 016 stands: the exit code 1 when an entry is `rejected`.

## 4. Interface

### 4.1 `pero_contracts::api::ReloadedFile` and `DaemonReloadResponse`

In `crates/pero-contracts/src/api/daemon.rs`. The two types and the function as they stand after this task; every line that is not shown here is as on main. `DaemonReloadRequest`, `ReloadOutcome` with `as_str` and `Display`, the derives and the attributes of the types are unchanged.

```rust
/// One workflow file that a reload found changed, new, broken or gone, or found to name a
/// workflow that another file of the space names too, or one path that the reload could not
/// read, or one workflow that the reload removed and whose record names no file; and what
/// the reload did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReloadedFile {
    /// The space of the file, or of the workflow when the entry has no file.
    pub space: SpaceName,
    /// The file, as an absolute path. With the outcome `removed`: the file that the workflow
    /// was read from. It is absent when the record of that workflow names no file, as the
    /// record of a workflow that was applied through the API does, and present in every
    /// other entry. With `rejected` it can also be a path that the daemon could not read:
    /// a file, a folder below the folder of the space, or the folder of the space itself
    /// when the daemon could read nothing of the space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The workflow that the entry is about: the one that the file names or, when the file
    /// cannot be read that far, the accepted workflow that was read from this file. Absent
    /// when there is neither, and when more than one accepted workflow was read from it.
    /// With `removed` it is the workflow that was removed, also when the entry has no file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<WorkflowName>,
    /// What the reload did.
    pub outcome: ReloadOutcome,
    // `version` and `findings`, with their comments and attributes, as on main.
}

/// The answer of `daemon_reload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DaemonReloadResponse {
    /// The files that the reload accepted, rejected or found gone, and the paths that it
    /// could not read, in the order of their spaces and, within a space, of their paths. A
    /// file that is accepted as it is has no entry. A workflow that was removed and whose
    /// record names no file has an entry without a file, before the other entries of its
    /// space.
    pub files: Vec<ReloadedFile>,
}

impl DaemonReloadResponse {
    /// The answer that holds these files, in the order of their spaces and paths.
    ///
    /// The paths are compared as texts, byte by byte, so a path stands before every longer
    /// path that starts with it. An entry without a file stands before every entry of its
    /// space that has one. Entries with the same space and the same file, or with the same
    /// space and no file, keep the order they were given in: a backend gives the entry of a
    /// file before the `removed` entries of the workflows that were read from it.
    pub fn new(mut files: Vec<ReloadedFile>) -> DaemonReloadResponse {
        // A stable sort: equal keys keep the order of the argument. An entry without a file
        // is before every entry with one, because `None` is less than every `Some`.
        files.sort_by(|a, b| a.space.cmp(&b.space).then_with(|| a.file.cmp(&b.file)));
        DaemonReloadResponse { files }
    }
}
```

The changes against main, all of them: the comment of `ReloadedFile` (its third line becomes two), the comment of `space`, three lines more in the comment of `file`, the attribute and the type of `file`, one line more in the comment of `workflow`, two lines more in the comment of `files`, the second paragraph of the comment of `new`, and the comment inside `new`. The line that sorts is the line of main. With `git diff --numstat`: 19 lines added and 9 removed (measured on the prototype).

### 4.2 The module documentation

In `crates/pero-contracts/src/api/mod.rs`, the part “The daemon commands”. The two points on `daemon_reload`, as 023 worded them, change after the line `//!   the last two cases the environment layer is run first, and a file with findings is`, which is line 194 of main and stays. Old, lines 195 to 206 of main:

```rust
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

New:

```rust
//!   rejected; so is a file for whose workflow there is no next version number. A workflow
//!   is removed exactly when no file of the space names it and the file of its record is
//!   neither a rejected path nor below one. A record that names no file, as an apply leaves
//!   it, follows a file with its bytes like any other; its workflow is removed when no file
//!   names it and the reload rejected neither a file in the file layer nor a path that it
//!   could not read. A rejected path changes nothing and removes nothing, and what the
//!   reload does never depends on the order in which it reads the files. A space that the
//!   daemon could not read at all is left as it is, with its folder as the one rejected
//!   path: that is no error of the command.
//! - The answer of a reload is [`DaemonReloadResponse::new`] of one [`ReloadedFile`] for
//!   every file that was accepted or rejected, one for every path that could not be read and
//!   one for every workflow that was removed, the entry of a file before the `removed`
//!   entries of the workflows read from it. The entry of a removed workflow whose record
//!   names no file has no `file`. A rejected path is part of a success and is listed by
//!   every reload until it is fixed, so an answer without a `rejected` entry means that the
//!   daemon could read those spaces and that their folders and accepted workflows agree.
```

Every other line of the module documentation is as on main. Three of the twelve old lines stand unchanged among the sixteen new ones, the first three of the second point, so `git diff --numstat` shows 13 lines added and 9 removed (measured).

### 4.3 The JSON of an entry

| Name | Text |
| --- | --- |
| `T1`, an entry without a file | `{"space":"team","workflow":"nightly","outcome":"removed","version":2,"findings":[]}` |
| `T1N`, the same with `null` | `{"space":"team","file":null,"workflow":"nightly","outcome":"removed","version":2,"findings":[]}` |
| `T2`, an entry with a file | `{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"removed","version":2,"findings":[]}` |
| `T3`, the least entry | `{"space":"team","outcome":"accepted","findings":[]}` |
| `T4`, the empty text as a file | `{"space":"team","file":"","workflow":"nightly","outcome":"removed","version":2,"findings":[]}` |

The members of a `ReloadedFile`, as 016, J1 lists them from this task on: `space`, `outcome` and `findings` are required; `file` is optional and written after `space`; `workflow` is optional and written before `outcome`; `version` is optional and written before `findings`.

### 4.4 Errors and exit codes

None is added or changed. `daemon_reload` has no error of its own (016, the row of the command). A client that reads an answer which is not one gets `ResponseError::Malformed`, as before (013, N4). No command is defined here, so there is no exit code.

## 5. Behaviour

The statements I, W, R, O, S and E are checked by the acceptance tests and the unit tests of this task. The statements N, V and P say what the amended rules of 016 mean for a backend: no function of `pero-contracts` can check them (016, section 7), the code reviewer reads them against the rules, and the kind B cases 222 to 241 fix them for the tasks that build a backend. T and X are about the texts and the workspace.

### Interface

- I1. `ReloadedFile` has the six public members `space`, `file`, `workflow`, `outcome`, `version` and `findings`, in this order, and `file` is an `Option<String>`: a struct expression with `file: None` compiles, and so does one with `file: Some(String::from("/x.yaml"))`.
- I2. Two entries are equal exactly when their six members are equal. An entry without a file is not equal to the same entry with the empty text as its file.
- I3. `DaemonReloadRequest`, `ReloadOutcome`, `DaemonReloadResponse` and the signature of `DaemonReloadResponse::new` are as on main, and the module exports the names that it exported before, no more and no fewer.

### Writing

- W1. An entry whose `file` is `None` is written without the member `file`: the value of `T1` is written as exactly `T1`, and the object has the five members `space`, `workflow`, `outcome`, `version` and `findings`.
- W2. An entry whose `file` is `Some` is written with `file` as its second member, directly after `space`: the value of `T2` is written as exactly `T2`. So every answer whose entries all have a file is written with the bytes that the type of main gave: the texts of `Ex23` and `Ex27` of 016 are unchanged, and the frozen cases 138 and 173 of 016 hold them.
- W3. `Some` of the empty text is written as `"file":""`: the value of `T4` is written as exactly `T4`.

### Reading

- R1. A text without the member `file` reads as an entry whose `file` is `None`. `"file":null` reads the same: `T1N` reads as the value of `T1` and is written back as `T1`.
- R2. A `file` that is a string reads as `Some` of that text, kept as it is. Nothing of the text is checked: `T4` reads, with `Some` of the empty text.
- R3. A `file` that is a number, a boolean, a list or an object is rejected: `T2` with `file` set to `7`, to `true`, to `["/a.yaml"]` and to `{"path":"/a.yaml"}`.
- R4. Everything else reads as before. `T1` with the unknown member `"path":"/a.yaml"` is rejected. `T1` without `space`, without `outcome` and without `findings` is rejected, and so is `T1` with `"findings":null`. `T1` without `workflow` reads, and `T1` without `version` reads.
- R5. The type checks no rule between its members (016, J4): `T3`, an `accepted` entry without a file, a workflow and a version, reads and is written back as `T3`. Which entries lack a file is a rule for a backend (N5).

### The order

- O1. `DaemonReloadResponse::new(files)` holds every entry of the list as it was given, in the order of their `space` and, for equal spaces, of their `file`, as M4 says (section 7, AM5).
- O2. An entry without a file stands before every entry of its space that has one, and after every entry of a space whose name is less.
- O3. A text stands before every longer text that starts with it, for spaces and for files: the space `team` before `team-eu`; `/srv/pero/spaces/team` before `/srv/pero/spaces/team/portal`, which is before `/srv/pero/spaces/team/portal-eu/pero/report.yaml`, which is before `/srv/pero/spaces/team/portal/pero`, which is before `/srv/pero/spaces/team/portal/pero/nightly.yaml`. The list `OL` of section 6 gives the order `OE`.
- O4. Entries with the same space and no file keep the order they were given in, in a list of any length: `OL` given in the opposite order gives `OE` with its first two entries in the other order, and the long list of section 6 gives its 24 entries without a file first, in the order they were given in.

### Schemas

- S1. `schemars::schema_for!(ReloadedFile)` gives a root with `"type": "object"` and `"additionalProperties": false`. Its `required`, as a set, is exactly `space`, `outcome` and `findings`. Its `properties` have exactly the six names of I1.
- S2. Checked with `jsonschema` against that schema: `T1`, `T1N`, `T2`, `T3` and `T4` are valid. `T2` with `file` set to `7`, to `true`, to `["/a.yaml"]` and to `{}` is not valid, and `T1` with the member `"path":"/a.yaml"` is not valid.
- S3. The values of `Ex28` and `Ex29` (section 6) are valid against the schema of `DaemonReloadResponse`.
- S4. The schema of `DaemonReloadRequest` is the one that main generates: the type and its comments are untouched.

### The frame

- E1. `to_string_pretty` of `DaemonReloadResponse::new` of the four entries of `Ex28`, given in the order that the example names, is exactly the text of `Ex28`, and reading that text gives an equal value.
- E2. `encode_response::<DaemonReloadRequest>(&Ok(answer))` of that answer is the status 200 with exactly the compact text of `Ex28`, and `decode_response::<DaemonReloadRequest>(200, …)` of those bytes gives an equal answer.
- E3. The compact text of `Ex28` with `"file":7` in the place of the `file` of its last entry is no answer: `decode_response::<DaemonReloadRequest>(200, …)` returns `Err(ResponseError::Malformed { command: "daemon_reload", status: 200, .. })`.
- E4. The text of `Ex29` reads as a `DaemonReloadResponse` and is written back as the same text; its one entry has the version 4294967295, which is `u32::MAX`, and one finding with the layer `environment`, no `step` and the message of the example.

### A record that names no file: the rules for a backend

- N1. A workflow whose record has no `source_file`, and one workflow file that names it with the accepted bytes: step 3 (b). The rest of layer 2 is run. When it finds nothing, the record takes the path of the file as `source_file` and its root as `source_root`; the version, the hash, `accepted_at`, `accepted_by` and `through` stay, so `through` stays `apply`; the file has no entry. Otherwise the file is rejected and the record is unchanged.
- N2. The same with other bytes: step 3 (c). The file is accepted as the next version, through `reload`, or rejected.
- N3. Such a workflow is removed in step 4 exactly when no workflow file of the space names it and step 1 of this reload rejected nothing in the space: no file that fails layer 1 and no unreadable path.
- N4. A file that step 2 or the rest of layer 2 rejected, and a file that 3 (c) rejected for the lack of a next version number, does not keep such a workflow, unless it names it. A rejected path in another space keeps nothing.
- N5. The entry of that removal is `removed`, without `file`, with the workflow, its last accepted version and no finding. No other entry lacks `file`.
- N6. Of the entries of one space, those without a file come first, in the order of their workflows.
- N7. Within one space, an answer with a `removed` entry without `file` has no `rejected` entry with a finding of the layer `file`.
- N8. B41 holds: a second reload with nothing changed answers with exactly the `rejected` entries of the first and changes nothing; and after an answer without a `rejected` entry every record of those spaces has the path of its file as `source_file`.
- N9. A space that the reload cannot read is left as it is, whatever its records name (B39, the head): no record without a file is removed there.

### No next version number: the rules for a backend

- V1. A file of step 3 (c) that the rest of layer 2 passes, for a workflow whose next version number does not exist, is rejected with exactly one finding: the layer `environment`, no `step`, and a message that names the workflow. Nothing changes, and the command succeeds.
- V2. The rest of layer 2 comes first: a file that it faults is rejected with those findings alone.
- V3. The entry is that of every rejected file that names a workflow (B40): `workflow` is the name, and `version` is the accepted version, 4294967295, or absent when the workflow does not exist. Every reload lists it again (B41).
- V4. Steps 3 (a) and 3 (b) need no next version number: a file with the accepted bytes is left alone or taken by the record, at the version 4294967295 too.

### The folder and the unreadable path: the rules for a backend

- P1. The text of an unreadable path is the folder of the space, or nothing in its place when that folder is `/`, followed by one or more times a `/` and a name. It has no `/` at its end, and nothing of it is resolved.
- P2. Below the folder `/` lies every other absolute path.
- P3. The folder of a space is the folder that holds its sources, or that is itself the one source of the space.
- P4. No workflow file and no other unreadable path lies at or below an unreadable path: one text is one unreadable path, with one entry that holds every finding of what could not be read there.

### The texts

- T1. The specifications of 016, 023, 155 and 131 and the test cases of 016 and 023 hold the new texts of sections 7 and 8, each at its place, character for character, and differ from main in nothing else.
- T2. The comments of `daemon.rs` and the module documentation of `mod.rs` are those of 4.1 and 4.2, line for line, and no line of the two files is longer than 100 columns.
- T3. The code block of section 5.6 of 016 and the source say the same about `ReloadedFile`, its members `space`, `file` and `workflow`, and `files`.

### Workspace

- X1. `scripts/check.sh` passes in the task worktree.
- X2. The branch changes, outside `tasks/030-contracts-reload-open-points/` and `docs/open-questions.md`, only the files of section 12. The crate `pero` is as on main.
- X3. The frozen targets pass with the lines of section 10 and with no other change: `contracts_api_workflows_daemon` with its 64 tests and `api_stub_reload` with its 83.
- X4. The stub of 155 answers as before: `crates/pero-api/src/stub/reload.rs` differs from main in the five lines of section 12, and the unit tests of `pero-api` pass unchanged.

## 6. Examples

### `Ex28`: an answer after a change of the management mode

The space `sandbox` was API-managed and is folder-managed now. Its workflows `cleanup` and `export` were applied and no file of the folder names them; a file names `nightly` with other bytes than the accepted ones. In the space `archive` a file is gone. The value is `DaemonReloadResponse::new(files)`, where `files` holds the four entries in this order: the `accepted` entry of `sandbox`, the `removed` entry of `cleanup`, the `removed` entry of `archive`, the `removed` entry of `export`. Written with `serde_json::to_string_pretty`:

```json
{
  "files": [
    {
      "space": "archive",
      "file": "/srv/pero/spaces/archive/pero/old-export.yaml",
      "workflow": "old-export",
      "outcome": "removed",
      "version": 4,
      "findings": []
    },
    {
      "space": "sandbox",
      "workflow": "cleanup",
      "outcome": "removed",
      "version": 3,
      "findings": []
    },
    {
      "space": "sandbox",
      "workflow": "export",
      "outcome": "removed",
      "version": 5,
      "findings": []
    },
    {
      "space": "sandbox",
      "file": "/srv/pero/spaces/sandbox/main/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "accepted",
      "version": 3,
      "findings": []
    }
  ]
}
```

The same value written with `serde_json::to_string`, the compact text:

```json
{"files":[{"space":"archive","file":"/srv/pero/spaces/archive/pero/old-export.yaml","workflow":"old-export","outcome":"removed","version":4,"findings":[]},{"space":"sandbox","workflow":"cleanup","outcome":"removed","version":3,"findings":[]},{"space":"sandbox","workflow":"export","outcome":"removed","version":5,"findings":[]},{"space":"sandbox","file":"/srv/pero/spaces/sandbox/main/pero/nightly.yaml","workflow":"nightly","outcome":"accepted","version":3,"findings":[]}]}
```

### `Ex29`: a file for whose workflow there is no next version number

Written with `serde_json::to_string`:

```json
{"files":[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"rejected","version":4294967295,"findings":[{"layer":"environment","message":"the workflow nightly of the space team has the version 4294967295, and there is no next one"}]}]}
```

The wording of the message is an example. What binds is V1.

### `OL` and `OE`: the order

`OL` is this list of eleven entries. An entry with a file is `rejected`, without a workflow and a version; an entry without a file is `removed`, with the workflow and the version given. No entry has a finding: the function looks at none (016, J4).

| # | Space | File | Workflow, version |
| --- | --- | --- | --- |
| 1 | `team-eu` | `/srv/pero/spaces/team-eu/main/pero/nightly.yaml` | none |
| 2 | `team` | `/srv/pero/spaces/team/portal/pero/nightly.yaml` | none |
| 3 | `team` | `/srv/pero/spaces/team/portal-eu/pero/report.yaml` | none |
| 4 | `team-eu` | none | `beta`, 6 |
| 5 | `team` | `/srv/pero/spaces/team/portal` | none |
| 6 | `team` | `/srv/pero/spaces/team` | none |
| 7 | `team` | none | `zeta`, 9 |
| 8 | `team` | `/srv/pero/spaces/team/portal/pero` | none |
| 9 | `team-eu` | `/srv/pero/spaces/team-eu` | none |
| 10 | `team` | none | `alpha`, 1 |
| 11 | `team-eu` | `/a.yaml` | none |

`OE`, the order that `DaemonReloadResponse::new(OL)` holds, by the numbers of `OL`: 7, 10, 6, 5, 3, 8, 2, 4, 11, 9, 1. In words: the space `team` first; in it the two entries without a file, `zeta` before `alpha`, as they were given; then the folder of the space, the source root `portal`, the file of `portal-eu`, the folder `portal/pero` and the file in it. Then the space `team-eu`: the entry without a file, `/a.yaml`, the folder of the space, and the file.

`OL` given in the opposite order, entry 11 first, gives 10, 7, 6, 5, 3, 8, 2, 4, 11, 9, 1: the same, but `alpha` before `zeta`.

### The long list

48 entries of the space `s`. For `i` from 0 to 23, in this order: an entry with the file `/f/NN.yaml`, where `NN` is `23 - i` in two digits, `rejected`, without a workflow and a version; then an entry without a file, `removed`, with the workflow `wMM`, where `MM` is `(i * 7) % 24` in two digits, and the version `i + 1`. So the workflows are given in the order `w00`, `w07`, `w14`, `w21`, `w04`, …, which is neither rising nor falling, and the files in falling order.

`DaemonReloadResponse::new` of the list holds 48 entries: first the 24 without a file, with the workflows in the order they were given in, `w00`, `w07`, `w14`, `w21`, `w04` and so on to `w17`, the name for `i` equal to 23; then the 24 with a file, `/f/00.yaml` to `/f/23.yaml` in rising order.

## 7. The changed texts of 016

The developer makes these edits. Each new text is copied whole. “Old” is the text of main.

### 7.1 `tasks/016-contracts-api-workflows-daemon/spec.md`

**AM1. A pointer paragraph, new.** A paragraph of its own directly after the paragraph that begins “Task 023-contracts-reload-faults added three things”, with an empty line before and after it:

> Task 030-contracts-reload-open-points closed five open points of the reload. One type changed: `file` of a `ReloadedFile` is an `Option<String>`, absent in the `removed` entry of a workflow whose record names no file and present in every other entry. The rules now cover a record without a `source_file`, say how the text of an unreadable path is written and what lies below the folder `/`, and reject a file for whose workflow there is no next version number. Changed for it: in the code block of section 5.6 the comments of `ReloadedFile`, of its members `space`, `file` and `workflow`, and of `files`, and the type of `file`; the paragraph after that block; M4; the row of `ReloadedFile` in the table of J1; and in section 7 the first paragraph, B38, B39 and B40. The old and the new text of each stand in section 7 of `tasks/030-contracts-reload-open-points/spec.md`, and the cases 222 to 241 of kind B in its `test-cases.md`. This file holds the new text, and it holds from the merge of 030. `Ex23` and `Ex27` are unchanged: an entry with a file is written as before.

**AM2. Section 5.6, the code block: `ReloadedFile` up to its member `workflow`.** Old:

```rust
/// One workflow file that a reload found changed, new, broken or gone, or found to name a
/// workflow that another file of the space names too, or one path that the reload could not
/// read; and what the reload did.
pub struct ReloadedFile {
    /// The space of the file.
    pub space: SpaceName,
    /// The file, as an absolute path. With the outcome `removed`: the file that the workflow
    /// was read from. With `rejected` it can also be a path that the daemon could not read:
    /// a file, a folder below the folder of the space, or the folder of the space itself
    /// when the daemon could read nothing of the space.
    pub file: String,
    /// The workflow that the entry is about: the one that the file names or, when the file
    /// cannot be read that far, the accepted workflow that was read from this file. Absent
    /// when there is neither, and when more than one accepted workflow was read from it.
    pub workflow: Option<WorkflowName>,
```

New:

```rust
/// One workflow file that a reload found changed, new, broken or gone, or found to name a
/// workflow that another file of the space names too, or one path that the reload could not
/// read, or one workflow that the reload removed and whose record names no file; and what
/// the reload did.
pub struct ReloadedFile {
    /// The space of the file, or of the workflow when the entry has no file.
    pub space: SpaceName,
    /// The file, as an absolute path. With the outcome `removed`: the file that the workflow
    /// was read from. It is absent when the record of that workflow names no file, as the
    /// record of a workflow that was applied through the API does, and present in every
    /// other entry. With `rejected` it can also be a path that the daemon could not read:
    /// a file, a folder below the folder of the space, or the folder of the space itself
    /// when the daemon could read nothing of the space.
    pub file: Option<String>,
    /// The workflow that the entry is about: the one that the file names or, when the file
    /// cannot be read that far, the accepted workflow that was read from this file. Absent
    /// when there is neither, and when more than one accepted workflow was read from it.
    /// With `removed` it is the workflow that was removed, also when the entry has no file.
    pub workflow: Option<WorkflowName>,
```

**AM3. Section 5.6, the code block: the comment of `files`.** Old:

```rust
    /// The files that the reload accepted, rejected or found gone, and the paths that it
    /// could not read, in the order of their spaces and, within a space, of their paths. A
    /// file that is accepted as it is has no entry.
    pub files: Vec<ReloadedFile>,
```

New:

```rust
    /// The files that the reload accepted, rejected or found gone, and the paths that it
    /// could not read, in the order of their spaces and, within a space, of their paths. A
    /// file that is accepted as it is has no entry. A workflow that was removed and whose
    /// record names no file has an entry without a file, before the other entries of its
    /// space.
    pub files: Vec<ReloadedFile>,
```

**AM4. The paragraph after the code block of section 5.6.** Old:

> The comments of `DaemonReloadRequest`, of `ReloadOutcome` and of its value `Rejected`, of `ReloadedFile` and of its member `file`, and of `files` of `DaemonReloadResponse` are as 023 reworded them.

New:

> The comments of `DaemonReloadRequest`, of `ReloadOutcome` and of its value `Rejected`, of `ReloadedFile` and of its member `file`, and of `files` of `DaemonReloadResponse` are as 023 reworded them. The type of `file`, and the comments of `ReloadedFile`, of its members `space`, `file` and `workflow`, and of `files`, are as 030 has them. (The last sentence is of 030.)

**AM5. M4.** Old:

> - M4. `DaemonReloadResponse::new(files)` holds every entry of the list as it was given, in the order of their `space` and, for equal spaces, of their `file`. The files are compared as texts, byte by byte, and not as paths: `/z/B.yaml` is before `/z/a-b.yaml`, which is before `/z/a.yaml`, which is before `/z/a/b.yaml`. Nothing else is compared, and entries with the same space and the same file keep the order they were given in, in a list of any length. A reload can give two entries for one file, and B40 says in which order a backend gives them; the function keeps that order and does not know it: given the third and the fourth entry of `Ex27` in the other order, it holds them in the other order.

New:

> - M4. `DaemonReloadResponse::new(files)` holds every entry of the list as it was given, in the order of their `space` and, for equal spaces, of their `file`. An entry without a `file` stands before every entry of its space that has one. The spaces are compared in the byte order of their names, and the files as texts, byte by byte, and not as paths: `/z/B.yaml` is before `/z/a-b.yaml`, which is before `/z/a.yaml`, which is before `/z/a/b.yaml`. A text stands before every longer text that starts with it: the space `team` before `team-eu`, and `/srv/pero/spaces/team/portal` before `/srv/pero/spaces/team/portal-eu/pero/report.yaml`, which is before `/srv/pero/spaces/team/portal/pero`. Nothing else is compared, and entries with the same space and the same file, or with the same space and no file, keep the order they were given in, in a list of any length. A reload can give two entries for one file, and several without a file, and B40 says in which order a backend gives them; the function keeps that order and does not know it: given the third and the fourth entry of `Ex27` in the other order, it holds them in the other order. (Text of 030: the second and the fourth sentence, “The spaces are compared in the byte order of their names, and”, “or with the same space and no file”, and “and several without a file”.)

**AM6. The row of `ReloadedFile` in the table of J1.** Old:

```
  | `ReloadedFile` | `space`, `file`, `outcome`, `findings` | `workflow`, before `outcome`; `version`, before `findings` |
```

New:

```
  | `ReloadedFile` | `space`, `outcome`, `findings` | `file`, after `space` (text of 030: it was required); `workflow`, before `outcome`; `version`, before `findings` |
```

J3 and K11 need no edit: they speak of “the required members of J1” and of “an optional member”, and hold for the new row. The table then has 51 required members.

**AM7. Section 7, the first paragraph.** One sentence is added at its end, after “(The last sentence is of 023.)”:

> The cases 222 to 241, for a record that names no file, for a file without a next version number and for two reloads that 023 left out, are in `tasks/030-contracts-reload-open-points/test-cases.md`; 222 writes them as tests of the daemon, and the task that brings the stub of 155 to these rules, proposed as 165, as tests of the stub. (The last sentence is of 030.)

**AM8. B38, the third point.** Old:

> - *The file of the record* of a workflow is the path that its record has as `source_file`. In a folder-managed space every record has one, because every workflow there was accepted by a reload or by the periodic check. What becomes of the workflows of a space whose management mode is changed in the configuration is decided by 131 (a question passed on), and these rules do not cover it.

New:

> - *The file of the record* of a workflow is the path that its record has as `source_file`. A record *has no file* when it has no `source_file`. An apply leaves such a record (B31), and a folder-managed space holds one when its management mode was changed from `api` to `folder` in the configuration, which 131 allows (its D22). Step 3 (b), step 4 and B40 say what the reload does with it. (Text of 030: everything after the first sentence. Before it the rules did not cover such a record.)

**AM9. B38, the fourth point.** Old:

> - *The folder of the space* is the folder that holds its sources, as an absolute path without a `/` at its end, unless it is `/`. A path lies *below* another when its text starts with the text of the other followed by a `/`: the texts are compared byte by byte, as M4 compares them, and nothing is resolved. (Text of 023: this point and the two that follow.)

New:

> - *The folder of the space* is the folder that holds its sources, or that is itself the one source of the space, as an absolute path without a `/` at its end, unless it is `/`. A path lies *below* another when its text starts with the text of the other followed by a `/`: the texts are compared byte by byte, as M4 compares them, and nothing is resolved. Below the folder `/` lies every other absolute path: there the text of the folder is itself the `/`. (Text of 023: this point and the two that follow. Text of 030: “or that is itself the one source of the space”, and the last sentence.)

**AM10. B38, the fifth point.** Old:

> - An *unreadable path* is a path below the folder of the space at which the reload found something that it could not read: a file with the name of a workflow file whose bytes it could not get, a folder that it could not look into, or an entry that it could not look at or whose name it cannot use. It is no workflow file, it names no workflow and it has no root, and no workflow file lies below it: what the reload could not look into gives it no file. Which paths these are is decided by 134, which also decided which files are workflow files, and by 222. Whether a file that the daemon does not read to its end, such as one over the size limit, is an unreadable path or a workflow file that fails layer 1 is 222’s to decide: the rules give both the same entry, but for the number and the texts of its findings.

New:

> - An *unreadable path* is a path below the folder of the space at which the reload found something that it could not read: a file with the name of a workflow file whose bytes it could not get, a folder that it could not look into, or an entry that it could not look at or whose name it cannot use. Its text is written as the path of a workflow file is: the folder of the space, or nothing in its place when that folder is `/`, followed by one or more times a `/` and a name; so it has no `/` at its end, and nothing of it is resolved. It is no workflow file, it names no workflow and it has no root, and no workflow file and no other unreadable path lies below it: what the reload could not look into gives it no file and no path. One text is one unreadable path, whatever the reload could not read there: its one entry holds every finding (step 1 of B39). Which paths these are is decided by 134, which also decided which files are workflow files, and by 222. Whether a file that the daemon does not read to its end, such as one over the size limit, is an unreadable path or a workflow file that fails layer 1 is 222’s to decide: the rules give both the same entry, but for the number and the texts of its findings. (Text of 030: the second sentence, “and no other unreadable path”, “and no path”, and the sentence “One text is one unreadable path …”.)

**AM11. B39, step 3 (b).** Old:

> - (b) *The same bytes at another place.* The workflow exists and its accepted hash is `hash`, and the record has another `source_file` or another `source_root`: the file was renamed or moved, or the file of the record is gone and this one holds the same bytes. The daemon runs the rest of layer 2. When that finds nothing, the record follows the file: it takes the path of the file as `source_file` and its root as `source_root`, and its version number, its hash, `accepted_at`, `accepted_by` and `through` stay as they are, as in case 2 of B31. Otherwise the file is rejected, with the findings.

New:

> - (b) *The same bytes at another place.* The workflow exists and its accepted hash is `hash`, and the record has another `source_file` or another `source_root`, or lacks one of the two: the file was renamed or moved, or the file of the record is gone and this one holds the same bytes, or the record has no file. The daemon runs the rest of layer 2. When that finds nothing, the record follows the file: it takes the path of the file as `source_file` and its root as `source_root`, and its version number, its hash, `accepted_at`, `accepted_by` and `through` stay as they are, as in case 2 of B31; so a record that an apply left keeps `through` equal to `apply`. Otherwise the file is rejected, with the findings. (Text of 030: “or lacks one of the two”, “or the record has no file”, and the clause on `through`.)

**AM12. B39, step 3 (c).** Old:

> - (c) *New or changed.* The workflow does not exist, or its accepted hash is not `hash`. The daemon runs the rest of layer 2. When that finds nothing, the file is accepted: the daemon stores its bytes as the accepted copy and records a new accepted version, with the next version number as in case 1 of B31, `hash`, the time of the command as `accepted_at`, the caller as `accepted_by` (B1), `through` equal to `reload`, the path of the file as `source_file` and its root as `source_root`. Otherwise the file is rejected, with the findings.

New:

> - (c) *New or changed.* The workflow does not exist, or its accepted hash is not `hash`. The daemon runs the rest of layer 2. When that finds nothing and there is a next version number, the file is accepted: the daemon stores its bytes as the accepted copy and records a new accepted version, with the next version number as in case 1 of B31, `hash`, the time of the command as `accepted_at`, the caller as `accepted_by` (B1), `through` equal to `reload`, the path of the file as `source_file` and its root as `source_root`. When the rest of layer 2 finds something, the file is rejected, with the findings. When it finds nothing and there is no next version number, because the number that the next one would follow is 4 294 967 295, the file is rejected with exactly one finding: its layer is `environment`, it has no `step`, and its message names the workflow, for example `the workflow nightly of the space team has the version 4294967295, and there is no next one`. That is no error of the command, and every reload lists the file again, as it lists every rejected file (B41). (Text of 030: “and there is a next version number”, and the last two sentences. The sentence before them was “Otherwise the file is rejected, with the findings.”)

**AM13. B39, step 4.** Old:

> 4. **Removal.** After that, a workflow that exists in the space is removed, as B32 removes one, exactly when both of these hold: no workflow file of the space names it, and the file of its record is neither a path that this reload rejected nor a path below one. (Text of 023: the second condition.)

New:

> 4. **Removal.** After that, a workflow that exists in the space is removed, as B32 removes one, exactly when both of these hold: no workflow file of the space names it, and the file of its record is neither a path that this reload rejected nor a path below one. For a workflow whose record has no file the second condition is another one: step 1 of this reload rejected nothing in the space, neither a file that fails layer 1 nor an unreadable path. (Text of 023: the second condition. Text of 030: the last sentence.)

**AM14. B39, a sixth point after the five points that follow “So:”.** The paragraph that begins “A rejected path, be it a workflow file or an unreadable path, changes nothing” and its five points are as on main. A sixth point is added after the point that begins “A folder that the reload could not look into”, with the indentation of that point:

> - A record that has no file belongs to a workflow that was applied through the API, in a space that is folder-managed now. A workflow file that names the workflow takes the record when it holds the accepted bytes (step 3 (b)) and gives the next version when it holds other bytes (step 3 (c)), as for every record. No path says where the file of such a workflow would be. So a path that the reload could not read as a workflow, an unreadable path or a file that fails layer 1, may be its file: while step 1 rejects a path of the space, no workflow of the space whose record has no file is removed. A file that step 2 or step 3 rejected names a workflow, so it keeps that workflow and no other: it does not keep a workflow whose record has no file and that no workflow file names. (Text of 030: this point.)

**AM15. B40, the head.** One clause is added to the sentence on a removed workflow, and the mark grows. Old sentence:

> A workflow that step 4 removed has one entry, `removed`, with the file of its record as `file`.

New sentence:

> A workflow that step 4 removed has one entry, `removed`, with the file of its record as `file`, and without `file` when its record has no file.

The mark at the end of the head, old: “(Text of 023: the sentence on an unreadable path, and the last sentence.)”. New: “(Text of 023: the sentence on an unreadable path, and the last sentence. Text of 030: “and without `file` when its record has no file”.)” The other sentences of the head are as on main.

**AM16. B40, the third point.** Old:

> - Entries with the same space and the same `file` are the entry of a file and the `removed` entries of the workflows that were read from its path. The backend gives them to `DaemonReloadResponse::new` in this order: the entry of the file first, then the `removed` entries in the order of their workflows; M4 keeps it. So a file whose `name` changed is listed as `accepted` and, after that, as `removed`, as in `Ex27`.

New:

> - Entries with the same space and the same `file` are the entry of a file and the `removed` entries of the workflows that were read from its path. The backend gives them to `DaemonReloadResponse::new` in this order: the entry of the file first, then the `removed` entries in the order of their workflows; M4 keeps it. So a file whose `name` changed is listed as `accepted` and, after that, as `removed`, as in `Ex27`. Entries of one space without `file` are `removed` entries: the backend gives them in the order of their workflows, and M4 keeps that order and puts them before every entry of the space that has a `file`. (Text of 030: the last sentence.)

**AM17. B40, the fourth point.** Old:

> - Every `file` is an absolute path.

New:

> - Every `file` is an absolute path. `file` is absent in the `removed` entry of a workflow whose record has no file, and in no other entry: every `accepted` and every `rejected` entry has one. (Text of 030: the second sentence.)

Not changed in 016: the comment of `DaemonReloadRequest` and of `ReloadOutcome`; the row of `daemon_reload` in the table of the daemon commands (“one for every workflow that was removed” holds); steps 1 and 2 of B39 and its head; the second point of B40 and its last paragraph; B41; `Ex23` and `Ex27`; D43, A41 and A46 to A48, of which the pointer paragraph of 023 already says that the rules hold where they say less; and the notes of section 11.

### 7.2 `tasks/016-contracts-api-workflows-daemon/test-cases.md`

**AM18. A pointer paragraph, new.** Directly after the paragraph that begins “Task 023-contracts-reload-faults added to the rules of the reload”, with an empty line before and after it:

> Task 030-contracts-reload-open-points made `file` of a `ReloadedFile` an optional member and added rules for a record that names no file and for a file without a next version number. Changed in this file: the convention `reloaded`, and the number of required members in case 139. The frozen tests of the cases 101, 137, 138, 139, 158, 172 and 173 changed in the lines that section 10 of `tasks/030-contracts-reload-open-points/spec.md` lists. No expected value of another case changed, and none of the cases 174 to 204: no start of theirs has a record without a file or a version without a next one. The cases 222 to 241 of kind B are in the test cases of 030.

**AM19. The convention `reloaded`.** Old:

> - `reloaded(space, file, version)` stands for `ReloadedFile { space: sp(space), file: file.to_string(), workflow: None, outcome: ReloadOutcome::Accepted, version: Some(version), findings: vec![] }`.

New:

> - `reloaded(space, file, version)` stands for `ReloadedFile { space: sp(space), file: Some(file.to_string()), workflow: None, outcome: ReloadOutcome::Accepted, version: Some(version), findings: vec![] }`.

**AM20. Case 139, the cell “Expected”.** Old: “Every text reads as it stands. Without a required member it is rejected, for each of the 52 required members of the table”. New: “Every text reads as it stands. Without a required member it is rejected, for each of the 51 required members of the table (text of 030: 51; `file` of a `ReloadedFile` was the 52nd)”.

**AM21. Case 140, the cell “Action”.** Inside the brackets of the list of optional members, after `` `version` ``, this is added: “; text of 030: `file` of a `ReloadedFile` is an optional member too, and the cases 2 and 4 of 030 hold it”. So the cell reads “For each optional member of the table of J1 (`source_root`, …, `workflow`, `version`; text of 030: `file` of a `ReloadedFile` is an optional member too, and the cases 2 and 4 of 030 hold it): read the text …”. The frozen test of case 140 is not changed: it walks the eleven members that it names.

## 8. The changed texts of 023, 155 and 131

The developer makes these edits too.

### 8.1 `tasks/023-contracts-reload-faults/spec.md`

**AM22. A pointer paragraph, new.** Directly after the paragraph that begins “This is a contracts task. It adds three decisions”, with an empty line before and after it:

> Task 030-contracts-reload-open-points took up what this task left open, and it holds from the merge of 030. Finding 1 of design review 1: B38 now says how the text of an unreadable path is written, what lies below the folder `/`, and that no unreadable path lies at or below another. Finding 4: the two cases are the cases 222 and 223 of its test cases. A type changed after all: `file` of a `ReloadedFile` is optional, for the removal of a workflow whose record names no file. So sections 3.4 and 3.5 describe the types and the frozen lines of 016 as they were before 030, and point 1 of section 3.3, “every answer reads with the types of 016”, holds for every answer but one with such an entry. Note 9 for 222 in section 12 is replaced by a rule: step 4 of B39.

**AM23. Section 12, the note 9 for 222.** A mark is added at its end. Old end: “the advice is to remove no record without a `source_file` in a reload that has an unreadable path in the space.” New end: “the advice is to remove no record without a `source_file` in a reload that has an unreadable path in the space. (Text of 030: this is a rule now, and a wider one. B38 covers such a record, and step 4 of B39 removes its workflow only when step 1 of the reload rejected nothing in the space, neither an unreadable path nor a file that fails layer 1.)”

### 8.2 `tasks/023-contracts-reload-faults/test-cases.md`

**AM24. A pointer paragraph, new.** Directly after the paragraph that begins “The cases 1 to 36 are the cases of this task.”, with an empty line before and after it:

> Task 030-contracts-reload-open-points added the cases 222 to 241 of kind B in its own `test-cases.md`. Two of them are the cases that design review 1 of this task found missing here (finding 4): case 222, the reload after case 215 with the folder readable again, belongs to the table “An unreadable path at the place of a folder”, and case 223, the second reload of case 220, to “The order of the files, and a second reload”, where case 221 leaves case 220 out. No row of this file changed.

### 8.3 `tasks/155-api-stub-reload/spec.md`

**AM25. A pointer paragraph, new.** Directly after the paragraph that begins “‘016’ is `tasks/016-contracts-api-workflows-daemon/spec.md`” (line 5), with an empty line before and after it:

> Task 030-contracts-reload-open-points is the contracts task that section 12 proposes, and it holds from the merge of 030. It decided the five points: the contract has an entry for the removal of a workflow whose record has no `source_file`, a `removed` entry without `file`, and rules for such a record (016, B38 to B40); the seed rules of SC2, checks 2, 3 and 6, are what B38 says of every reload; RL13 is step 3 (c) of B39; rows 52 and 51 with case 60 are the kind B cases 222 and 223 of 030; and the contracts crate holds the order of a text and a longer text that starts with it. The stub of this task changed in five lines, in which it writes `Some` of a path, and answers every seed as before. It still refuses a seed whose folder is stated and whose space has a record without `source_file` (SC2, check 7): the task proposed as `165-api-stub-reload-no-file` lifts that. So the two choices that the note for 222 in section 12 calls open are decided by 016, and the stub does not model the first of them yet.

**AM26. Section 2, the point “The contract”.** Its last sentence, old: “Nothing of it changes.” New: “Nothing of it changes in this task. (Text of 030: `file` of a `ReloadedFile` is an `Option<String>` from the merge of 030; M4 puts an entry without a file before the entries of its space that have one.)”

**AM27. D8.** A mark is added at its end, after “This is a gap of the contract: section 12, and assumption A4.”:

> (Text of 030: the gap is closed. 016, B40 has the entry, a `removed` entry without `file`, and step 4 of B39 says when such a workflow is removed. The stub still refuses the state, because it does not model that rule; `165-api-stub-reload-no-file` lifts the refusal.)

**AM28. RL13.** A mark is added at its end, after “[shown]”:

> (Text of 030: this is 016, B39, step 3 (c) from the merge of 030: the file is rejected with exactly one finding of the layer `environment` without a `step`, after the rest of layer 2 found nothing. The wording of the message stays the stub’s, and no acceptance test of this task holds the statement.)

**AM29. A4, in section 13.** A mark is added at its end:

> (Text of 030: the contract has that entry from the merge of 030; the refusal stays until `165-api-stub-reload-no-file`.)

The test cases of 155 are not changed: every case, among them case 81, which expects `SeedError::NoSourceFile`, holds for the stub as it stands after this task.

### 8.4 `tasks/131-config-spaces/spec.md`

**AM30. Section 10, the note for 221 and 222.** One sentence changes. Old:

> From `api` to `folder`: the first reload treats a record without `source_file` as a record whose file is none of the files of this reload, and 016 B39 does the rest: a file with the same name and the same bytes becomes the file of the record, one with other bytes is the next version, and a workflow that no file names is removed.

New:

> From `api` to `folder`: a reload deals with a record without `source_file` as 016 B39 says for a record that has no file: a file with the same name and the same bytes becomes the file of the record, one with other bytes is the next version, and a workflow that no file names is removed, with a `removed` entry that has no `file`, unless the reload rejected a file in layer 1 or a path that it could not read in that space: then the workflow stays until a reload rejects none. (Text of 030: 016 B38 to B40 cover such a record from the merge of 030; the sentence was “the first reload treats a record without `source_file` as a record whose file is none of the files of this reload, and 016 B39 does the rest: … and a workflow that no file names is removed.”)

D22 and A16 of 131 stand as they are: a change of the management mode converts nothing, and the rules of the reload do the rest.

## 9. Builds that meet

**State files.** None is touched. The record of a workflow, `AcceptedWorkflow`, already allows a record without `source_file` (012; 111). No format version changes, and no build has to read a file that another build wrote differently.

**The API answer.** An answer of the API carries no format version: `CLAUDE.md` gives one to workflow files and state files. What the API has is the prefix `/v1/`, which “changes only when a deployed client could misread an answer” (013, D2), strict reading (013, N4), and the rule that “the clients come from the same build as the daemon” (013, A16).

| Pair | What happens |
| --- | --- |
| A client of this task reads an answer of a daemon from before it | It reads every such answer: the older daemon writes `file` in every entry, and a present member reads as before (R2) |
| A client from before this task reads an answer of a daemon of this task in which every entry has a file | It reads it: the bytes are those of before (W2) |
| A client from before this task reads an answer with a `removed` entry without `file` | It refuses the answer: `ResponseError::Malformed`, because its type requires the member. The frozen case 139 of 016, as main has it, shows that the older type rejects a `ReloadedFile` without `file`. It misreads nothing. The note of 016 for 152 then applies: the client asks `daemon_status` for the version and says that the versions differ |

**Can such a pair exist in the first version?** Not today, and after 152 only as a daemon that was not restarted after an upgrade:

- No client of `daemon_reload` is merged: there is no `pero reload` and no MCP tool, and `pero ui` forwards read-only commands only.
- The binary of main answers `daemon_reload` with `unavailable` (`crates/pero/src/backend.rs`, the list of `not_served!`). The only backend that serves the command is the stub of 155, inside tests.
- Client and daemon are one executable. 152 and 153 are designed after this task, so the first client that exists has the type of this task.

So `/v1/` stays (D14): no deployed client could misread an answer, and none is deployed. Assumption A6.

## 10. The frozen acceptance tests

### 10.1 What changes

26 lines in seven frozen files of two closed tasks become 35 lines. The acceptance test author of this task makes the changes, with the new target, as changes that this specification review approves. Line numbers are those of main 12fe303, and main 3499369 has the seven files unchanged. 023 has no frozen file: its freeze list is empty.

All files but the last are in `tests/acceptance/tests/contracts_api_workflows_daemon/` and belong to 016; the last is in `tests/acceptance/tests/api_stub_reload/` and belongs to 155. The new lines are as `cargo fmt` lays them out (measured: `cargo fmt --all --check` accepts them).

**`daemon.rs`, 7 lines become 13.**

Line 191, in the helper `entry`:

```rust
        file: file.to_string(),
```

becomes

```rust
        file: Some(file.to_string()),
```

Line 219, in case 137:

```rust
        .map(|file| (file.space.as_str(), file.file.as_str(), file.version))
```

becomes

```rust
        .map(|file| {
            (
                file.space.as_str(),
                file.file.as_deref().unwrap_or(""),
                file.version,
            )
        })
```

Line 266, in case 137:

```rust
    assert_eq!(answer.files[2].file, "/z/c.yaml");
```

becomes

```rust
    assert_eq!(answer.files[2].file.as_deref(), Some("/z/c.yaml"));
```

Lines 366, 374, 386 and 398, the four literals of `Ex23` in case 138:

```rust
        file: "/srv/pero/spaces/archive/pero/old-export.yaml".to_string(),
        file: "/srv/pero/spaces/team/billing/pero/invoices.yaml".to_string(),
        file: "/srv/pero/spaces/team/portal/pero/nightly.yaml".to_string(),
        file: "/srv/pero/spaces/team/portal/pero/portal-export.yaml".to_string(),
```

become, each at its line,

```rust
        file: Some("/srv/pero/spaces/archive/pero/old-export.yaml".to_string()),
        file: Some("/srv/pero/spaces/team/billing/pero/invoices.yaml".to_string()),
        file: Some("/srv/pero/spaces/team/portal/pero/nightly.yaml".to_string()),
        file: Some("/srv/pero/spaces/team/portal/pero/portal-export.yaml".to_string()),
```

**`forms.rs`, 2 lines, both in case 139. An expected value changes.**

Line 78:

```rust
    members += requires::<ReloadedFile>(RELOADED_FILE, &["space", "file", "outcome", "findings"]);
```

becomes

```rust
    members += requires::<ReloadedFile>(RELOADED_FILE, &["space", "outcome", "findings"]);
```

Line 82:

```rust
    assert_eq!(members, 52);
```

becomes

```rust
    assert_eq!(members, 51);
```

**`long_lists.rs`, 12 lines become 15.**

Lines 117 to 120, in case 172:

```rust
    assert_eq!(list[0].file, "/d.yaml");
    assert_eq!(list[1].file, "/b.yaml");
    assert_eq!(list[2].file, "/a.yaml");
    assert_eq!(list[3].file, "/c.yaml");
```

become

```rust
    assert_eq!(list[0].file.as_deref(), Some("/d.yaml"));
    assert_eq!(list[1].file.as_deref(), Some("/b.yaml"));
    assert_eq!(list[2].file.as_deref(), Some("/a.yaml"));
    assert_eq!(list[3].file.as_deref(), Some("/c.yaml"));
```

Line 127, in case 172:

```rust
        .map(|file| (file.file.as_str(), file.version))
```

becomes

```rust
        .map(|file| (file.file.as_deref().unwrap_or(""), file.version))
```

Lines 151 and 156, in case 173:

```rust
    assert_eq!(accepted.file, file);
    assert_eq!(removed.file, file);
```

become, each at its line,

```rust
    assert_eq!(accepted.file.as_deref(), Some(file));
    assert_eq!(removed.file.as_deref(), Some(file));
```

Lines 164 and 165, and lines 168 and 169, in case 173:

```rust
        rejected_billing.file,
        "/srv/pero/spaces/team/billing/pero/nightly.yaml"
        rejected_portal.file,
        "/srv/pero/spaces/team/portal/pero/nightly.yaml"
```

become, each at its line,

```rust
        rejected_billing.file.as_deref(),
        Some("/srv/pero/spaces/team/billing/pero/nightly.yaml")
        rejected_portal.file.as_deref(),
        Some("/srv/pero/spaces/team/portal/pero/nightly.yaml")
```

Line 184, in case 173:

```rust
            format!("the workflow nightly is also defined in {}", other.file)
```

becomes

```rust
            format!(
                "the workflow nightly is also defined in {}",
                other.file.as_deref().unwrap_or("")
            )
```

**`schemas.rs`, 1 line, in case 158. An expected value changes.**

Line 378:

```rust
    is_a_closed_object::<ReloadedFile>(&["space", "file", "outcome", "findings"]);
```

becomes

```rust
    is_a_closed_object::<ReloadedFile>(&["space", "outcome", "findings"]);
```

**`skeleton.rs`, 1 line, in case 101.**

Line 236:

```rust
        file: String::from("/srv/a/pero/nightly.yaml"),
```

becomes

```rust
        file: Some(String::from("/srv/a/pero/nightly.yaml")),
```

**`support.rs`, 1 line, in the helper `reloaded`.**

Line 199:

```rust
        file: file.to_string(),
```

becomes

```rust
        file: Some(file.to_string()),
```

**`api_stub_reload/expect.rs` (155), 2 lines.**

Line 185, in `assert_entry`:

```rust
        file: expected.file.clone(),
```

becomes

```rust
        file: Some(expected.file.clone()),
```

Line 267, in `assert_unstated`:

```rust
        found.file.starts_with('/') && !found.file.ends_with('/'),
```

becomes

```rust
        matches!(&found.file, Some(file) if file.starts_with('/') && !file.ends_with('/')),
```

The sum by file, as `git diff --numstat` will show it: `daemon.rs` 13 added and 7 removed; `forms.rs` 2 and 2; `long_lists.rs` 15 and 12; `schemas.rs` 1 and 1; `skeleton.rs` 1 and 1; `support.rs` 1 and 1; `expect.rs` 2 and 2. Together 35 added and 26 removed.

**Two expected values of frozen cases change, and one assertion goes.** Case 139 of 016 no longer asserts that a `ReloadedFile` without `file` is rejected, and counts 51 required members; case 158 expects the `required` list of the schema without `file`. Both follow J1 as AM6 has it. Every other changed line builds the value or compares the text that it did before:

- The helpers and the literals (`daemon.rs` 191, 366, 374, 386, 398; `skeleton.rs` 236; `support.rs` 199; `expect.rs` 185) build the entries that they built, with `Some` of the same path.
- The comparisons with `as_deref()` and `Some("…")` hold exactly what they held: the path is this text.
- `unwrap_or("")` in three places (`daemon.rs` 219, `long_lists.rs` 127 and 184) keeps the expected lists of those cases untouched. No expected text of those lists is empty, so an entry without a file fails the comparison as an entry with a wrong path does.
- `expect.rs` 267 keeps its assertion, an absolute path without a `/` at its end, and now fails for an entry without a file too.

### 10.2 Why none can be avoided

- 23 of the 26 lines stop compiling when `file` is an `Option<String>`: a literal gives a `String` where an `Option` is asked, a comparison compares an `Option<String>` with a text, and `as_str`, `starts_with`, `ends_with` and `{}` do not exist for the `Option`. The compiler named 22 places in these lines (line 267 of `expect.rs` twice, and the lines 164 and 165, and 168 and 169, as one comparison each).
- 3 lines compile and fail: `forms.rs` 78 and 82 and `schemas.rs` 378 expect `file` among the required members.

A design that changes no frozen line cannot make the member optional: every one of the alternatives of D1 that keeps `file: String` is a magic value, an untruth or a second list. The person chose (a).

### 10.3 What does not change, and how it was measured

The prototype was built in a scratch copy of the branch (`notes.md`): the type and the comments of 4.1 and 4.2, and then only what the compiler and the tests asked for.

1. **With the type change alone,** `cargo check --workspace --all-targets` fails in exactly two places of `crates/`: `crates/pero-contracts/src/api/workflow_daemon_tests.rs` (lines 57 and 558) and `crates/pero-api/src/stub/reload.rs` (lines 84, 248, 279, 295 and 313). With those seven lines it fails only in the two acceptance targets, at the lines of 10.1. No other crate and no other target names the member.
2. **With the 23 lines that the compiler asks for,** `api_stub_reload` passes with its 83 tests, and `contracts_api_workflows_daemon` runs 64 tests of which exactly two fail: case 139 and case 158. With the three lines of `forms.rs` and `schemas.rs` all 64 pass.
3. **Every other target is untouched and passes:** `cargo test --workspace --locked --no-fail-fast` ran 77 test programs with 3 817 tests, none failed. Among them `contracts_api` of 013, whose cases walk the nineteen commands, and the unit tests of `pero-contracts` (162) and `pero-api` (102).
4. **The texts of the examples are unchanged:** case 138 writes `Ex23` and case 173 writes `Ex27`, both with `to_string_pretty`, and both pass without a change of an expected text.
5. **No frozen test stores a schema or compares a description.** Case 158 is the only one that lists the required members of `ReloadedFile`.
6. `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` accept the prototype.

### 10.4 A site that appears later

The search is `git grep -nE "ReloadedFile \{" -- crates tests`. At 12fe303 and at main 3499369 it has 18 hits in 7 files: 14 complete literals (five in the stub, one in the unit tests of the contracts crate, one in `expect.rs`, five in `daemon.rs`, one in `skeleton.rs`, one in `support.rs`), the declaration of the type, and three signatures.

This specification approves the same change for every site that appears before the merge: a complete literal gets `Some(…)` around the value of `file`; a comparison of `file` with a text becomes a comparison of `file.as_deref()` with `Some` of that text; and a place that needs the text itself takes `file.as_deref().unwrap_or("")` only where no expected text is empty. The acceptance test author repeats the search at the freeze, and whoever updates the task branch with main repeats it. A new site in `crates/` gets its line from the developer. A new site in a frozen file gets it from the acceptance test author, and the main session records the new commit; it is no new finding against this design. The compiler is the last word.

### 10.5 For the freeze check of the main session

The files under `tests/acceptance/` that this task adds or changes are: every file of the new folder `tests/acceptance/tests/contracts_reload_open_points/`, and the seven files of 10.1. `tests/acceptance/Cargo.toml` and `Cargo.lock` do not change: Cargo finds the new target by its folder, and the crate already lists `pero-contracts`, `serde`, `serde_json`, `schemars` and `jsonschema` (the probe of the design built without a change of a manifest).

Between the acceptance step and the development the acceptance crate does not compile on this branch, because the changed lines and the new target ask for a type that does not exist yet. That is the usual state of a contracts task before its code (024, section 9.5).

## 11. The published schemas

**What changes.** In the schema that `schemars` generates for `ReloadedFile`, measured: `file` leaves the `required` list, which becomes `space`, `outcome`, `findings`; the property `file` gets the type `["string", "null"]` in the place of `"string"`; and the `description` of the type, of `space`, of `file` and of `workflow` are the new comments. In the schema of `DaemonReloadResponse` the same stands in `$defs.ReloadedFile`, and the `description` of `files` is the new comment. The shapes are shown for the reviewer; S1 to S3 say what is contract.

**What Pero publishes.** `CLAUDE.md`, “JSON Schema”: the workflow format and the inputs of API and MCP commands. The input of `daemon_reload` is `DaemonReloadRequest`, which this task does not touch, so its schema and the description of the tool for an agent are the ones of main (S4, D15). The schema of the answer is generated where a client asks for it and gains the change by itself. No schema is stored in the repository, and none is written by hand.

## 12. Ownership, files and dependencies

The task owns the reload contract in `pero-contracts`. It may touch these files and no other.

| File | Who | What |
| --- | --- | --- |
| `crates/pero-contracts/src/api/daemon.rs` | Developer | 4.1 |
| `crates/pero-contracts/src/api/mod.rs` | Developer | 4.2 |
| `crates/pero-contracts/src/api/workflow_daemon_tests.rs` | Developer | Line 57, `file: file.to_string(),` becomes `file: Some(file.to_string()),`. Line 558, `.map(\|file\| (file.file.as_str(), file.outcome))` becomes `.map(\|file\| (file.file.as_deref().unwrap(), file.outcome))`. The unit cases 19 to 21 of `test-cases.md` |
| `crates/pero-api/src/stub/reload.rs` | Developer | Five lines. Line 84, `file: folder,` becomes `file: Some(folder),`. Line 248, `file: file.path.to_owned(),` becomes `file: Some(file.path.to_owned()),`. Line 279, `file: file.to_owned(),` becomes `file: Some(file.to_owned()),`. Lines 295 and 313, `file: path.to_owned(),` become `file: Some(path.to_owned()),` |
| `tasks/016-contracts-api-workflows-daemon/spec.md` and `test-cases.md` | Developer | AM1 to AM21 |
| `tasks/023-contracts-reload-faults/spec.md` and `test-cases.md` | Developer | AM22 to AM24 |
| `tasks/155-api-stub-reload/spec.md` | Developer | AM25 to AM29 |
| `tasks/131-config-spaces/spec.md` | Developer | AM30 |
| `tests/acceptance/tests/contracts_reload_open_points/**` | Acceptance test author | The new target: a `main.rs` and what it lists |
| The seven files of section 10.1 | Acceptance test author | The lines of section 10.1 |
| `tasks/030-contracts-reload-open-points/**`, and the section `## 030-contracts-reload-open-points` of `docs/open-questions.md` | Every role, its own files | |

In the table a `\|` stands for the character `|` of the code.

**What must be in this pull request for the workspace to build.**

| Crate | Changes | Why |
| --- | --- | --- |
| `pero-contracts` | The type, the comments, two lines of the unit tests and the new unit cases | The task |
| `pero-api` | Five lines of the stub, each `Some(…)` around the value of `file` | The compiler. No behaviour changes: the five entries are written with the bytes of before |
| `pero-acceptance` | The lines of section 10.1 and the new target | The compiler, the cases 139 and 158, and this task’s tests |
| Every other crate, and `crates/pero-dashboard/ui/` | Nothing | None names `ReloadedFile` (the search of section 10.4). The crate `pero` is untouched |

The five lines of `pero-api` are in a crate that this task does not own. They are allowed because the workspace does not build without them, and they are held to one rule: `Some(…)` around the value, and nothing else (024, section 11 is the model).

Not touched: every `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `docs/concept.md`, `src/lib.rs` and `src/state/` of the contracts crate, `crates/pero/`, every other file of `crates/pero-api/`, the test cases of 155 and of 131, and the specifications of 013, 111, 134 and 221.

**Dependencies.** None is added, removed or changed. No technical decision of `CLAUDE.md` is touched.

**The size.** Small: one member type and about thirty comment lines in two source files, seven forced lines in two crates, three unit cases, thirty marked places in six documents of four closed tasks, one new acceptance target of eighteen cases, and 26 frozen lines. One pull request that a reviewer reads in one session.

**The order of the work.** The acceptance test author writes the new target and makes the lines of section 10.1. The developer changes the type and the comments, makes the seven lines, writes the unit cases, makes the edits of sections 7 and 8, runs `scripts/check.sh` and writes in `notes.md` what was done.

## 13. Split, and the proposed task

**No split.** The five points are one type change, sentences and cases, and they touch the same two source files and the same rules. Point 1, for which 152 waits, cannot be made smaller by putting the others aside: points 2 to 5 add no code.

**One task is proposed for the board.**

| Id | Crate | Scope | Depends on |
| --- | --- | --- | --- |
| `165-api-stub-reload-no-file` | `pero-api` | The stub of 155 with the rules of 030 for a record that names no file: check 7 of SC2 no longer refuses a record without `source_file` (a `source_file` that is there still has to be absolute); step 4 removes such a workflow by the rule of 016, B39 as 030 words it; the `removed` entry without `file`; the kind B cases 224 to 236 and what of case 241 concerns them as rows of the table of `api_stub_reload`; a frozen case for RL13 if its designer wants it, with the cases 237 to 240. The frozen case 81 of 155, which expects `SeedError::NoSourceFile` for a record without `source_file`, changes through that task’s specification review | 030, merged |

The id 165 is free on the board as the design read it (150 to 164 are taken). Nothing of 030 waits for it. 152 and 153 can be designed without it; an acceptance case of theirs that shows an entry without `file` on the stub needs it.

## 14. Notes for other tasks

These are notes and advice, no rules. What binds is sections 4, 5 and 7.

### 222-reload-gate

1. You build the one backend that writes an entry without `file`. It owes the kind B cases 174 to 204 of 016, 205 to 221 of 023 and 222 to 241 of 030 as tests of the daemon.
2. **Step 4 for a record without `source_file`:** remove the workflow only when no workflow file names it, the scan has no fault (`SpaceScan::faults()` is empty), no `WorkflowFile::read` failed and no file failed layer 1. A file that step 2 or layer 2 rejected does not count. `hides` cannot be asked: there is no path.
3. **The periodic check** takes the same steps. After a change of the management mode from `api` to `folder` and a restart, the first check removes every workflow of the space that no file names, if the folder can be read and holds no broken file. The entry for the person in section 15 says what that means for an operator; a notification for a removal is yours to decide, with note 5 of 023.
4. **No next version number:** `ChangeWorkflowError::VersionOverflow` of 111 in a reload is a rejected file with the one finding of step 3 (c), not an error of the command; the message of 111 is the example of B39. Find it before anything is written. `AuditFull` and a failure of the store are not covered by this rule: they stay failures of the daemon (013, B7), and what a reload answers when one file of many meets them is yours to design.
5. **One text, one unreadable path.** 134 replaces bytes that are not UTF-8 with U+FFFD in the path of a fault (S6, F2). So two faults can have one text: give one entry with the findings of both, as note 2 of 023 says. And the text of a fault can be the text of an entry that was read, or lie above one: B38 says that no workflow file lies at or below an unreadable path, so treat what was read there as not seen in this reload. Nothing below it is accepted, and step 4 keeps what a record names there. It needs a name with bytes that are not UTF-8 beside a name that holds U+FFFD itself.
6. The text of every path is the stem of 134, a `/` and names (134, C3), which is what B38 asks. For the folder `/` the stem is empty.

### 152-cli

1. `ReloadedFile::file` is an `Option<String>`. An entry without it is a `removed` entry: print the workflow in the place of the path, and say that the workflow had no file, for example `removed  nightly (version 2), which was applied and has no file`. Do not print an empty path.
2. Such an entry is no failure: the exit code 1 is for an answer with a `rejected` entry, as 016 advises.
3. Entries without a file are the first entries of their space. A printout that groups by space needs nothing new.
4. A file for whose workflow there is no next version number is a `rejected` entry like every other, with its finding.
5. To show an entry without `file` in an acceptance test against the stub you need `165-api-stub-reload-no-file`. Without it, the unit tests of the command can build the answer with `DaemonReloadResponse::new`.
6. A client that gets `ResponseError::Malformed` from a daemon of another build follows the note of 016: ask `daemon_status`, compare the versions, say that the daemon has to be restarted.

### 153-mcp

1. The tool answer is the JSON of the answer. An entry without `file` has no such member; do not add `null` or an empty text.
2. The description of the tool comes from the comment of `DaemonReloadRequest`, which is unchanged. If you describe the answer to an agent, one sentence is enough: an entry without `file` is a workflow that was applied through the API and was removed because no file of the folder names it.

### 160 and 161, the dashboard

Nothing to build. `daemon_reload` is not read-only, and `pero ui` does not forward it.

### 165-api-stub-reload-no-file and the stub of 155

1. After 030 the stub compiles with five `Some(…)` and behaves as before. It is narrower than the contract in one place, and never wrong: every seed that it accepts has a `source_file` in every record of a stated folder, so no rule of 030 for a record without a file applies, and every answer that it gives is one that the contract of 030 allows.
2. Step 3 (b) of the stub already takes a record that lacks a `source_file` or a `source_root` (RL8 (b), “or lacks one of them”), and RL13 already is step 3 (c) of B39, with the rest of layer 2 first. What is missing is step 4 for a record without a file, the entry without `file`, and check 7 of SC2.
3. The comment in step 4 of `stub/reload.rs`, “a record without one is left alone”, describes a branch that no accepted seed reaches today. 165 replaces it.

### 163-api-stub-apply-align

Nothing changes for you. The apply answers `internal` for a version without a next one (221, D12), and the reload rejects the file; they differ knowingly (D11).

### The acceptance test author

- The lines of section 10.1 are exact. Record in `notes.md` the two expected values that change: the required members of `ReloadedFile` in case 139 (and its count, 51) and in case 158.
- Repeat the search of section 10.4 at the freeze. The compiler is the last word.
- The crate does not compile until development (section 10.5). The scratch probe of the design, with the expected values of the cases 1 to 18 as assertions that passed on the prototype, is `target/design1-030/ws/tests/acceptance/tests/probe_030/main.rs` in the task worktree, as long as the scratch folder is there. It is scratch and not a test to copy file by file: write the target from the test cases.
- Copy the texts from sections 4.3 and 6.
- No case needs a file, a folder, a clock, a process or an async runtime: every case calls pure functions of `pero-contracts`, so every case runs on every machine and none is skipped.
- Build an entry in one helper with one complete literal of `ReloadedFile`, so that a later member breaks one line.

### The developer

- The comment lines are those of 4.1 and 4.2, line for line; the longest has 93 columns. The line that sorts in `new` is not changed.
- In `crates/pero-api/` change the five lines and nothing else. `stub/reload.rs` has one line of 112 columns on main, line 225, which is not yours.
- The marks “(Text of 030: …)” are part of the new texts. Copy each new text whole.
- `docs/open-questions.md` is merged by union (`.gitattributes`); the section of this task stands at the end of the file.

### The main session

- **The board.** Row 222: it owes the kind B cases 222 to 241 of 030 beside those of 016 and 023. Rows 152 and 153: designed after 030 is merged; what each gets is above. A new row `165-api-stub-reload-no-file` (section 13).
- **The freeze** of this task covers every file of `tests/acceptance/tests/contracts_reload_open_points/` and seven files of closed tasks: six of 016 (`daemon.rs`, `forms.rs`, `long_lists.rs`, `schemas.rs`, `skeleton.rs`, `support.rs` in `contracts_api_workflows_daemon/`) and one of 155 (`api_stub_reload/expect.rs`). They reach main with 030, so the new freeze commit of 016 and of 155 for these files is the commit of the acceptance step of 030.
- **A session in flight** that writes a new complete `ReloadedFile` literal, or reads `file` of one, before 030 is merged needs the change of section 10.4 when it meets 030. Today no branch that the design saw has one.
- **The three notes of 221, section 12** are not taken here (section 1). They stay on the list for 022 or 025.
- **For the person:** A3, A4 and A5, and the points at the end of section 15.

## 15. Assumptions

Each is recorded in `docs/open-questions.md` under `## 030-contracts-reload-open-points`. A3, A4 and A5 are for the person.

- A1. The entry for the removal of a workflow whose record has no `source_file` is a `removed` entry without the member `file`: `file` of a `ReloadedFile` is an `Option<String>`, left out when absent (D1). This is the form of choice (a) that the person decided on 2026-12-31; the choice itself is not an assumption.
- A2. Only that entry lacks the member, by rule B40, and the type does not check it (D2).
- A3. **For the person.** A workflow whose record has no file is removed when no workflow file names it and step 1 of the reload rejected nothing in the space; a file that fails layer 1 and an unreadable path keep it, a file that was rejected for another reason does not (D7, D8). The concept does not speak of a record without a file. The other rules that were considered: remove whenever no file names it (131 as it was written), and keep only while an unreadable path exists (the advice of 023).
- A4. **For the person.** After a change of the management mode from `api` to `folder`, the first reload, and before it the first periodic check after the restart, removes every workflow of the space that no file of the folder names, when the folder can be read and no file of it fails layer 1. This follows from choice (a) and from A16 of 131. An operator who changes the mode before the files are in the folder loses the workflows of the space; their runs, the count of their versions and their paused states stay (111). A folder that does not exist is a space that the reload cannot read, and nothing is removed there.
- A5. **For the person.** A file for whose workflow there is no next version number is rejected by the reload with one finding, every time, and the command succeeds (D11). The apply answers the same state with `internal` (221). The number is out of reach in practice: 4 294 967 295 versions of one workflow.
- A6. A client from before this task refuses an answer with an entry without `file` and misreads nothing; no such client exists, so `/v1/` stays and no rule is added for the pair (D14, section 9).
- A7. Entries without a file are the first entries of their space, in the order of their workflows (D5).
- A8. An unreadable path is written as the folder of the space, a `/` and names; below the folder `/` lies every other absolute path; and no unreadable path lies at or below another (D10). These are the answers that design review 1 of 023 proposed and that 134 and 155 already follow.
- A9. The lines of the stub of 155 and of frozen files of 016 and 155 that the type breaks are part of this task, and so are two expected values: the required members of `ReloadedFile` in the cases 139 and 158 of 016 (D16, D17, section 10).
- A10. Lifting the stub’s refusal of a record without `source_file` is a task of `pero-api`, proposed as `165-api-stub-reload-no-file`, and not a line of this task (D17).
- A11. The three notes of 221, section 12 are left to 022 or 025 (section 1).

**What a person should see.**

1. The rule of A3, with its two alternatives. It is cheap to change before 222 and 165 freeze tests on it: one sentence of step 4 and the cases 228, 229, 234 and 236.
2. The consequence of choice (a) for an operator, A4: files first, then the restart that changes the mode.
3. A5: the reload and the apply answer a version without a next one differently, knowingly.
4. Until `165-api-stub-reload-no-file` is merged, no test of a client can show an entry without `file` against the stub.
