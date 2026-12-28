Verdict: changes requested

# 016-contracts-api-workflows-daemon: design review 1

Reviewed: `spec.md` and `test-cases.md` at commit a9ae2a9, `notes.md`, and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md` (A23 to A45, the seven questions passed on and the note for the person), against `docs/concept.md`, `CLAUDE.md`, the specifications of 010, 011, 012 and 013, the code of `crates/pero-contracts`, the sixteen frozen files in `tests/acceptance/tests/contracts_api/` and the board on the branch `board`. `docs/later.md` was read only for compatibility. The designer’s prototype in `target/design-016/` was built and run.

Findings: P0 none, P1 none, P2 one (finding 1), P3 twelve (findings 2 to 13).

The design is sound: the twelve commands are the ones the concept’s table asks for, nothing of a later wave is built, the levels and the rule for a command without a space agree with the concept and with 013, the types follow the “Contracts” passage, and the examples are built so that a dropped optional member or a wrong sort key shows. One thing blocks it: the rules of the reload do not say what happens when files and workflow names are not one to one, and read as written they break a rule of the concept. The change is a few sentences of section 7 and no type. The P3 findings are for the backlog; the small ones can be taken along in iteration 2.

## Findings

### 1. P2: the rules of the reload fail when files and workflow names are not one to one

- Specification: B39, B40, B41; the row of `daemon_reload` in the table of section 7; the notes for 150 and 222; A41.
- Rules: concept, “Spaces and sources” (“Workflow names are unique within a space. Two workflows with the same name are a validation error.”) and “Workflow version” (“a file that fails the check on reload therefore changes nothing: the accepted copy stays and keeps running until a valid file arrives”); `CLAUDE.md`, “Design rules” (workflow names are unique within a space; the daemon keeps the last valid version).

B39 finds the workflow of a file by the name that the file gives, says that “each file is dealt with on its own”, and lets a file that passes layers 1 and 2 “become the accepted version of its workflow”. Two cases fall through:

- **Two files of a space name the same workflow**, for example in two sources of the space or after a file was copied. No layer of B25 to B28 knows the other file, so each file passes. With different bytes, neither file is ever “the accepted copy” for long: one reload command accepts the first, then the second, lists both as `accepted` and raises the version by two, every time it is called, and which of the two runs depends on the order in which the files are read. With the same bytes neither has an entry. The concept calls this a validation error. The specification has no rule for it, and `workflow_check` cannot find it, because it sees one text.
- **A file is moved or renamed with its bytes unchanged**, for example into another source. Its bytes are the accepted copy, so it “has no entry”, and nothing says that the record follows the file: `source_file` and `source_root` keep the old paths. From then on a working directory that starts with `./` resolves under the old clone; when the moved file is later broken, B40 finds no “workflow that was accepted from this file”; and 222, which is told to tell a file that is gone “with the `source_file` of the record”, sees a file that is gone for a workflow that the folder still holds, and removes a workflow whose accepted copy the concept says must stay. B31 has the matching sentence for apply (item 2: the source root of the record becomes that of the request); the reload has none.

The rule cannot be left to 222: 150 is told to keep B39 as it stands in its stub, and the clients are built against the tests of that stub.

Resolved by two additions to B39 and B40, a line in the notes for 150 and 222, and an assumption in `docs/open-questions.md`. For example: when several files of a space name one workflow, none of them is accepted, and each is listed as `rejected` with a finding that names the other file and says which layer reports it; and a file whose bytes are the accepted copy and whose path is not the `source_file` of the record makes the record take the new file and the new root, with the version and who accepted it unchanged, as in B31, with a statement whether such a file has an entry. No type has to change: a `rejected` entry with a finding carries the first case, and B41 stays true.

### 2. P3: `daemon_version` does not do what M3 says in the prototype, and no case shows it

- Specification: M3 (“`Some(text)` exactly when the body is one JSON object”); case 136; `notes.md` (“every value that the specification and the test cases state comes from a throwaway implementation”).

The prototype reads the body with a derived struct of one member, and a derived reader also takes an object given as a list of its members (013 names this in its K5). So `daemon_version(br#"["0.1.0"]"#)` is `Some("0.1.0")` there (probe), against “exactly when the body is one JSON object”. Case 136 has `[]` and `["version","0.1.0"]`, which fail for other reasons, and not a list of one string. A developer who writes the function as the prototype does passes every frozen test and breaks M3. Resolved by adding the body `["0.1.0"]` to case 136, or by excepting the list form in M3 as K5 of 013 does.

### 3. P3: three gaps in the cases

- Specification: O1, M2, M4 (“keep the order they were given in”), Q15; cases 127, 134, 137, 151.

- The entries with equal keys are given in the rising order of the member that tells them apart: versions 2 and 8 in case 127, the levels `Reader` and `Member` in case 134, versions 2 and 6 in case 137. A tie broken by that member gives the same answer. Give them in falling order.
- The lists have 9, 7 and 7 entries. On the pinned toolchain `sort_unstable_by` keeps equal elements in place for a list of up to 20 entries and moves them from 21 on (probe), so the most likely fault against these statements, an unstable sort, passes all three cases. One list of more than 20 entries with a few equal keys shows it. Equal keys are real for the reload: a file whose `name` was changed gives one `accepted` and one `removed` entry with the same space and the same file, so 222 relies on the order.
- Case 151 has no `WorkflowShowRequest` with an unknown member; Q15 says “every request”. Case 154 catches the missing attribute through the schema only.

### 4. P3: `Ex22` shows an answer that B37 does not allow

- Specification: `Ex22`; B36, B37, D42 (“every pool that a step of the space may name, its own and the inherited ones”). Concept: “Space inheritance” (pools are inherited and shared).

`sandbox` has the parent `team` and lists the pool `browsers` only, while `team` lists `browsers` and `db`. By B37 the child lists `db` too. 150 and 161 read the examples as what a daemon answers. Resolved by adding `db` to the pools of `sandbox` in `Ex22`, with the same numbers as in `team`.

### 5. P3: two documentation comments say “in the order of the list”

- Specification: section 5.3, `WorkflowListResponse::new` (“The answer that holds these workflows, in the order of the list.”); section 5.6, `DaemonReloadResponse::new` (“The answer that holds these files, in the order of the list.”); O1, M4; X11.

Both functions sort, and “the order of the list” reads as “the order they were given in”. X11 makes these words the public documentation. Resolved by wording them as the comment of `DaemonStatus::new` is worded: “in the order of their spaces and names”, “in the order of their spaces and paths”.

### 6. P3: B36 and B37 know only pools that a space defines

- Specification: B36 (“in the space that defines the pool and in all spaces that inherit it”), B37, the note for 131 and 211. Concept: “Layout on disk and configuration” (the main file gives defaults for all spaces; pools are a per-space setting), “Resources and concurrency”.

B43 names the variables “set for all spaces”; the rules for pools do not say what the load of a pool counts when the main file defines it for all spaces: one pool for the daemon, or one per space. Resolved by a clause in B36 that passes the choice to 131 and 211 and says that the numbers then follow it.

### 7. P3: two of the questions passed on leave out what makes them matter

- Specification: section 11, the notes for 111, 221 and 222; A37, A38; `docs/open-questions.md`, the questions on the paused state of a deleted workflow and on the audit record of an unchanged apply.

- The paused state and the version count of a workflow that is removed. The question names 111, 210 and 221 and an apply after a delete. The common case is the reload: B39 removes a workflow whose file is gone “as B32 removes one”, and a file can be gone for one check only, during a sync or a rename. If the paused state goes with it, a workflow that an operator paused runs again on its schedule when the file is back, in a space with schedules on. Add 222 to the question and name this case; the advice of this review is that a removal by the reload keeps the paused state and the version count.
- An apply with the outcome `unchanged` can change the source root (B31, item 2), which changes which copy of an application runs, while `accepted_by` and `accepted_at` stay those of the earlier caller. The question for 221 asks only whether an audit record is written; say there that this apply changes what runs, so that 221 records who did it.

### 8. P3: three tasks keep rules of this specification and do not reach it on the board

- Specification: section 11, “Board”; the notes for 100, 101 and 140; the row of B21 in the coverage table of `test-cases.md`.

111 and 131 get 016 in “Depends on” because they keep rules of section 7 and their designers must find this specification on main. The same holds for 140, which owes the tests of B21 and keeps the rule of B37 for the system space, and for 100 and 101, which keep B23 (a file that is not UTF-8), B26 and B28 for the file layer. All three depend on 020 only. The two changes asked for are right; the list is not complete by its own reason. Resolved by adding the three tasks, or by saying that for them the notes are enough and asking the main session to record the notes on the board when the design is approved.

### 9. P3: two notes for the clients

- Specification: the notes for 152 and 153; B21, B24, B30.

- 153: “on `conflict` it reads the workflow again”. An apply has two conflicts, and the one of B24 never goes away. The note should say: only when the request carried a `base_version`; the agent reads `managed_by` in `daemon_status` before it applies.
- 152: `pero reload` without a space, called by a user who is a member of no folder-managed space, is a success with no files (B21), which reads as “everything is accepted”. The note should ask the CLI to say that no space was reloaded.

### 10. P3: “a workflow file that is not UTF-8 is never accepted” is decided without an entry

- Specification: B23, the note for 100 and 101. Rule: `CLAUDE.md`, “Source of truth” (an undefined point is recorded as an assumption).

The rule follows from `yaml` being a JSON string, and it is a decision for the workflow crate: YAML allows UTF-16. Resolved by one assumption in `docs/open-questions.md`.

### 11. P3: B35 promises the answer of `daemon_status` and not its request

- Specification: B35, D31, the note for 152.

“A later contracts task may add members to `DaemonStatus` and may not remove, rename or retype `version`.” The client of another build also has to be able to ask: add that a body of zero bytes stays a request of `daemon_status` in every build.

### 12. P3: A44 does not say which part of the audit record nobody can read

- Specification: D32, A44, section 1 (“Out of scope”); 013, A13. Concept: “Access” (“History records who started or changed a workflow”); `CLAUDE.md`, “Scope” (the audit record of who started and who changed a workflow).

The decision stands: the concept’s table has no audit command, and who accepted the current version is in every summary and in the answer of an apply. What is written by 111 and read by no command: who deleted a workflow, and who accepted a version before the previous one. Resolved by saying so in A44, so that the person sees what the first version leaves unread.

### 13. P3: the note for the person understates what a check can reach

- Specification: A32, D28, the note “For the person” in `docs/open-questions.md`. Concept: “Access to spaces” (every step runs as the daemon’s operating system user and can read another space’s secrets file).

The reading of the concept is right (see “The points that were asked”). The note says “with the secrets of the space”. A probe runs as the daemon’s user, in a working directory under any path that the caller sends as `source_root`, so a member of one folder-managed space reaches what every step reaches. Resolved by one clause in the note.

## The points that were asked

- **Completeness and scope.** The twelve commands are the workflow row and the daemon row of the concept’s table, with apply and change as one command and the schema command of 013. No command, member, level or outcome belongs to a later wave; Q15 rejects `draft`, `probes` and `until`. `pero prune` and `pero install` need no command: the concept makes the first a step of a system workflow and the second a setup of the service. The dashboard has what the concept asks: the list, the show command, the spaces, the variables and the secret names are read-only, so `pero ui` forwards them. The audit record is finding 12; it is an open question (A44, and A13 of 013), not a silent design.
- **Levels.** They agree with “Reader: sees the space, its history and logs. Member: everything inside the space, that is, run, apply, check, pause, cancel”. Delete, resume and reload as member commands are recorded in A24. Apply and delete in a folder-managed space are answered with `conflict`, after the access check and before the file is read (B24), which is the design rule; the place in the order of B5 of 013 is recorded as an exception (A35). Pause and resume work in both modes, as “Pausing a workflow” says. `workflow_check` as a member command that takes a text and runs its probes in a folder-managed space is what the concept describes: the check “tests a workflow before it is deployed”, “against a specific space”, its third layer runs “with its secrets”, and in the folder mode workflows “can be read, validated and run but not changed”. Marking it as not read-only is right, and the entry for the person is the right place for it (finding 13).
- **B21 and `daemon_status`.** One rule, consistent with B2 and B9 of 013. No answer names a space, a workflow, a pool or a secret that the caller may not see: the parent is hidden without a level in it; pools, variables and secret names of a parent are shown to the child because the concept makes them part of the child. What every caller sees is numbers: the global load, and the load of a shared pool (A40). A command with a required space stays under B2, so a hidden space is `not_found` everywhere.
- **Secrets and variables.** `secret_names` holds names only, B28 keeps values out of findings and messages, and no example holds a value. Variables with their values for a reader follow the concept (“visible in the UI, through MCP and in the run context”); `RunDetail` of 013 already shows them to a reader.
- **`workflow_apply`.** B29 to B31 are complete for an API-managed space and agree with the design rules: the hash over the bytes of `yaml`, the version one more for a hash that is not the accepted one, the copy stored byte for byte, the refusal with nothing changed, the base version compared in one step with the write, and an answer that names the version before with who and when. `unchanged` keeps the version, as “increments it whenever it accepts a workflow with a new content hash” asks. See finding 7 for its audit side.
- **The traits.** `WorkflowBackend`, `DaemonBackend` and `Backend` are supertraits of `Handle<C>` with blanket implementations, like `RunBackend`: no `Send` bound, no Tokio, nothing new in kind. 150 and 300 need no change to the seam of 013.
- **The forms.** Every member that may be absent is an `Option`; the ten lists, sets and maps are all in answers and in the required form; no request has one; `Workflow` and `Schedule` keep their forms inside an answer (J2, case 144). Base types are used wherever one exists; the time zone and the paths are strings, as in 011 and 012.
- **Assumptions and questions passed on.** A23 to A45 each take the simplest reading and none contradicts the concept. Two things are decided without an entry: findings 1 and 10. None of the seven questions has to be answered now to make a type final; two need a better wording (finding 7).
- **The board.** Finding 8.
- **The unit test and the frozen tests of 013.** The claim holds. Of the sixteen files only `commands.rs` looks at the table: case 11 takes `COMMANDS[..7]` and asks for at least seven entries, case 12 walks every entry for the form of the name, and case 13 uses texts that are no name of this task. The `dispatch` of `backend.rs` is called with run commands and `/v1/nope` only. Run against the prototype with nineteen commands, 83 of 85 pass, and cases 90 and 91 fail for the path of the scratch copy. The unit test is the only one of the twelve of `api::` that fails there, and the change of one line keeps what it checks.
- **Tests.** Each of the eleven optional members of J1 is present in one compared text and absent in another; every required member of a view takes at least two values; cases 116 and 113 use documents that disagree, so a member taken from the wrong document shows; cases 127, 134 and 137 tell the key order and the byte order apart. Every case has an expected result and a kind, case 162 says what the unit test must show, and the acceptance cases can be written from the specification alone. The gaps are findings 2 and 3.
- **Size.** One pull request. The prototype adds about 980 lines to the module, of which most are declarations with their comments, and nine short functions; 013 merged about 1 700. A split into the two groups would cut through `CheckFinding`, which the reload uses, and through `Backend`, C10 and C11, which need all nineteen commands.

## How this was checked

- Read the files named above in full, and the frozen tests of 013 for every use of `COMMANDS`, `command` and `route`.
- In `target/design-016/`, with a time limit on every command: `cargo test --offline -p probe --test statements` (19 pass), `--test extra` (11 pass; `notes.md` says 9), `--test frozen013` (83 pass, cases 90 and 91 fail for the path), and `cargo test --offline -p pero-contracts --lib api::` (11 pass, `the_table_holds_the_seven_run_commands_in_order` fails).
- A probe, `target/design-016/probe/tests/review1.rs`: `daemon_version` of a list of one string (finding 2); the 61 characters of T4; a `source_root` with a control character is read.
- A second probe in the system temp directory, built with `rustc` of the pinned toolchain: a stable and an unstable sort of the list of case 127 and of longer lists (finding 3).
- The sizes and the hashes of `YML`, `YM2` and `YM3` were computed again with `shasum`: 593, 93 and 149 bytes, and the three hashes of section 8. The four body lengths of Q16 were checked by arithmetic.

## Scratch files

Nothing was deleted with `rm`. The build output of the prototype was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`. These stay in place and are listed in `notes.md`:

- `target/design-016/probe/tests/review1.rs`, in the designer’s scratch folder; `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016/` (`stable.rs` and its binary) and `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016-proto.log`, in the system temp directory.
