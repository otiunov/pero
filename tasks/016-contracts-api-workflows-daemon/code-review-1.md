Verdict: approved

# 016-contracts-api-workflows-daemon: code review 1

Reviewed: the whole change of the branch `task/016-contracts-api-workflows-daemon` at 439f8c1, as the local diff against main (`git diff main...HEAD`; main and `origin/main` are both at 7e5a6b6, and nothing of the branch is pushed). The code is eight files in `crates/pero-contracts/src/api/`: the new `workflow.rs` (470 lines), `check.rs` (164), `daemon.rs` (342) and `workflow_daemon_tests.rs` (663), and the changed `backend.rs`, `command.rs`, `mod.rs` and `tests.rs`. Compared with `spec.md` and `test-cases.md` of design iteration 2, with `docs/concept.md` (“Spaces and sources”, “Space inheritance”, “API and MCP”, “Investigation commands”, “Workflow version”, “How the daemon learns about changes”, “Preflight check”, “Development on a shared machine”, “Pausing a workflow”, “Resources and concurrency”, “Access”, “Access to spaces”, “Agents working at the same time”, “Secrets”), with `CLAUDE.md` (“Design rules”, “Code rules”, “Technical decisions”) and with the conventions of the merged task 013 (`tasks/013-contracts-api/`).

Findings: P0 none, P1 none, P2 none, P3 four (findings 1 to 4, for the backlog). This is iteration 1, so there is no earlier finding to close.

The code does what sections 4, 5 and 6 say, statement by statement, and nothing in it is written for a test instead of the specification. The frozen acceptance tests of this task and of 013 are unchanged and pass. Of 164 mutants, 149 fail a test, 8 stop a test target from compiling, 1 does not compile in the crate itself, and 6 pass; the six are listed in the section “Mutants” and are finding 2.

## Checks

Every command ran in the task worktree with a time limit of 10 minutes; the output is in `target/review-016/`.

| Command | Result |
| --- | --- |
| `scripts/check.sh` (`check.log`) | Exit 0, “all checks passed”. 678 tests in 36 test binaries, none failed: among them the 161 unit tests of `pero-contracts`, the 64 tests of `contracts_api_workflows_daemon`, the 85 of `contracts_api`, 92 of `contracts_foundation`, 74 of `contracts_workflow`, 50 of `contracts_state`, 57 of `contracts_step_log`, 64 of `platform` and the 31 unit tests of `pero-platform` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.log`) | Exit 0 |
| `cargo build --workspace --locked` (`build.log`) | Exit 0 |
| `cargo test -p pero-contracts --locked` (`test-contracts.log`) | Exit 0, 161 passed |
| `cargo test -p pero-contracts --locked --lib api::` (`test-api-lib.log`) | Exit 0, 30 passed: the 12 of `api::tests` and the 18 of `api::workflow_daemon_tests` |
| `cargo test -p pero-acceptance --locked --test contracts_api` (`test-013.log`) | Exit 0, 85 passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-contracts --no-deps --locked --offline` (`doc-strict.log`) | Exit 0: no broken link in the documentation comments |
| `git diff --exit-code 95c47189292850f417b1f75b85678a8b692e2f09 HEAD -- tests/acceptance/ Cargo.lock Cargo.toml CLAUDE.md` | Prints nothing, exit 0 |
| `git diff --name-only 95c4718 HEAD` | The eight files of `crates/pero-contracts/src/api/` and `tasks/016-contracts-api-workflows-daemon/notes.md`, nothing else |

## Sections 5 and 6, statement by statement

Each group was read in the code against its statements; “tests” names the acceptance cases that also check it.

| Statements | Where | What the code does | Result |
| --- | --- | --- | --- |
| G4 to G6, general | The three new files | No function can panic: the functions named `new` copy members and sort with `sort_by`, `refusal` takes the first finding with `first()?`, `daemon_version` turns every failure into `None`, and there is no index, no slice and no arithmetic. No file, socket, clock, environment variable or Tokio. The derives are those of the list “Derives”; `WorkflowSchemaResponse` alone has no `Eq`, because `schemars::Schema` has none | Holds. Cases 125, 136, 159, 160, 170 to 172 |
| C8 to C13, the commands | `workflow.rs`, `check.rs`, `daemon.rs`, `command.rs` | Twelve `impl Command` blocks with the names, the answers, the read-only flags and the levels of the table of section 5.1: six read-only commands at the level `Reader`, six others at `Member`. `space()` is `Some(&self.space)` for eight requests, `self.space.as_ref()` for the list and the reload request, `None` for the schema and the status request. `COMMANDS` gets the twelve entries after the seven, in the order of the table. Only the check and the apply request have a `validate` of their own | Holds. Cases 103 to 108 |
| H4 to H6, the backend | `backend.rs` | `WorkflowBackend` with eight bounds, `DaemonBackend` with four and `Backend` as the three groups together, each without a method and with a blanket implementation. No `Send` bound, no attribute; `Handle<C>` and `RunBackend` are as on main | Holds. Cases 109 to 112 |
| F1 to F5, the workflow views | `workflow.rs`, lines 45 to 193 | `AcceptedVersion::new` copies the seven members of the record, each path on its own. `ScheduleStatus::new` takes `paused` from the state or, without one, from the opposite of `schedules_on`; `changed` is present exactly with a state; `active` is “a schedule, `is_enabled()` and not paused”; `definition` is a copy. `WorkflowSummary::new` takes the space and the workflow from the record and the description and the schedule from the definition and compares nothing. `WorkflowDetail::new` keeps the text as given | Holds. Cases 113 to 120 |
| T1 to T4, the check report | `check.rs` | Three layers in the order `File`, `Environment`, `Probe`, with `Ord` derived. `Display` of a finding writes the step key, a colon, a space and the message, or the message alone, and never the layer. `passed` is “`findings` is empty”. `refusal` builds the text of T4 from the number of findings and the first one and gives it to `ApiError::new` with the code `invalid`, so the cut at 512 characters is the one of 013 | Holds. Cases 121 to 126 |
| O1 to O5, the answers of the workflow commands | `workflow.rs`, lines 216 to 428 | `WorkflowListResponse::new` sorts with a stable sort by space, then workflow, and compares nothing else. `WorkflowApplyResponse::new` gives `Created` without a previous version, `Unchanged` when the two version numbers are equal and `Replaced` otherwise. `WorkflowSchemaResponse` holds a `schemars::Schema` as it is | Holds. Cases 127 to 132, 170 |
| M1 to M5, the daemon answers | `daemon.rs` | `DaemonStatus::new` keeps the version text as given and sorts the spaces with a stable sort by name. `daemon_version` checks the bytes for UTF-8, reads one object with a reader written by hand (`deserialize_map`, so a list is refused; the member `version` as a `String`, an error when it occurs twice; every other member through `IgnoredAny`), then asks for the end of the text. `DaemonReloadResponse::new` sorts with a stable sort by space, then by the text of the file | Holds. Cases 133 to 138, 171 to 173 |
| J1 to J5, the JSON forms | The 19 types of the table of J1 | The members stand in the order of J1. See “The forms of the members” below | Holds. Cases 118, 119, 126, 130, 138 to 146 |
| Q10 to Q16, the requests | The 12 request types | The members of the table of Q10, every `Option` with `default` and `skip_serializing_if`. `check_source_root` refuses exactly a root that is given and does not start with `/`, with the message of Q13 through `rule_broken` of 013, so this task writes the request prefix nowhere anew. `base_version` is an `Option<u32>`, so 0 is read. Every request has `deny_unknown_fields`; the two without members are declared with braces | Holds. Cases 147 to 153 |
| K7 to K11, the schemas | The derives | Every schema is derived. The three `schemars` attributes are the ones of decision D46: `extend("pattern" = "^/")` on the two `source_root` members (`workflow.rs`, line 298; `check.rs`, line 147) and `extend("maximum" = u32::MAX)` on `base_version` (`workflow.rs`, line 304). A probe printed the schemas of the twelve requests and of the reload answer: closed objects, a description on every member, the pattern and the bounds at their members, the enums as `oneOf` of `const` | Holds. Cases 154 to 158 |
| X7 to X11, the workspace | The diff | See “Checks” and the next three sections | Holds, with findings 3 and 4 |

Points that no acceptance case fixes were checked with a probe test in a scratch copy (`target/review-016/probe.log` and `probe-2.log`):

- `daemon_version` has no limit on the depth of the other members: it gives `Some("1")` for a body whose other member is nested 129, 1 000, 100 000 and 2 000 000 levels deep as lists, and 129, 1 000 and 100 000 levels deep as objects. `serde_json` passes over an ignored value in a loop and counts no depth there. A body of 10 000 times `[` and one of 1 000 000 times `{"a":` give `None` without a stack overflow (G4). This is the opposite of what the developer’s notes say; see “The developer’s two notes” and finding 1.
- Further edges of M3, all as the statement asks: a byte order mark before the object gives `None`; so does the object between a no-break space and U+2028, and so do a form feed, a NUL byte and a comment after it; `{"version":7,"version":"0.1.0"}` gives `None`; `{"version":"1","x":1e999}` gives `Some("1")`; `{"\u0076ersion":"1"}` gives `Some("1")`, because the name is compared after JSON has read it.
- A record with the version 0 gives a view with the version 0, and a description `" x "` is kept with its spaces (F1, F3).
- `DaemonStatus` with `version` twice is refused. A name that occurs twice in `vars` or in `pools` is read with its last value; see “Not findings”.

Behaviour that the specification does not ask for: none.

## The four changes to what 013 wrote

- **`command.rs`.** Three comments are reworded, word for word as section 4 gives them (`READ_ONLY`, `LEVEL`, `COMMANDS`); three `use` lines and twelve entries of `COMMANDS` are added. No line of the seven run commands, of `CommandInfo`, of `command` or of `route` is changed.
- **`backend.rs`.** Only additions: three `use` lines and the three traits with their blanket implementations.
- **`mod.rs`.** The owners are now 013 and 016; the module documentation has the table of the nineteen commands in the order of `COMMANDS`, rule B21 in the order of the checks, and the parts “The workflow commands” and “The daemon commands”. The three new submodules are private, and `pub use` names the 39 new names (35 types, 3 traits, `daemon_version`). `check_source_root` is `pub(super)` and is not exported.
- **`tests.rs`.** One line of one test; see “The unit test of case 162”.

Outside the folder the developer changed nothing but `notes.md`: `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, the manifests of the crates and `crates/pero-contracts/src/lib.rs` are as on main, and no dependency is new. `docs/open-questions.md` was changed by the two design commits (a9ae2a9 and 361da65) only.

## The forms of the members

Checked against the passage “Contracts” of `CLAUDE.md`, member by member.

- **Members that may be absent.** Sixteen, all `Option` with `#[serde(default, skip_serializing_if = "Option::is_none")]`: `source_root` and `source_file` of `AcceptedVersion`; `definition` and `changed` of `ScheduleStatus`; `description` of `WorkflowSummary`; `previous` of `WorkflowApplyResponse`; `step` of `CheckFinding`; `workdir` of `CheckedCommand`; `parent` of `SpaceStatus`; `workflow` and `version` of `ReloadedFile`; `space` of the list and of the reload request; `source_root` of the check request; `source_root` and `base_version` of the apply request. None is written as `null` (mutants W42 to W47, W68, K14, K15, D28 to D30, D54), and `null` reads as absent (cases 140 and 148).
- **Lists, sets and maps.** Ten, none in an `Option` and none with a `serde` attribute, which is the required form: `workflows`, `layers`, `findings` and `commands` of a report, `spaces`, `pools`, `findings` of a reloaded file, `files`, `secrets` and `vars`. All ten are in answers, which only Pero writes. No request of this task has a list, a set or a map, so the optional form occurs nowhere, as J2 says. The maps are `BTreeMap` and the set is a `BTreeSet`.
- **Shared types keep their forms.** `definition` of a `WorkflowDetail` is `workflow::Workflow` and `definition` of a `ScheduleStatus` is `workflow::Schedule`, used as they are, with no `serde` attribute that would change how they are written. `Actor` and `AcceptedThrough` are those of the state contracts.
- **Base types.** `SpaceName`, `WorkflowName`, `ContentHash`, `Timestamp`, `StepKey`, `PoolName`, `SecretName`, `VarName` and `AccessLevel` wherever the value has one. The bare strings are a path (`source_root`, `source_file`, `file`, `workdir`: “Paths” in `CLAUDE.md`), the text of a file (`yaml`), a message, the version of the binary, the name of a time zone and the value of a variable; the numbers are a workflow version, as `u32` like the record of the state contracts, and three counts.
- **Strict reading.** All 31 structs have `#[serde(deny_unknown_fields)]` and the four enums `#[serde(rename_all = "snake_case")]` (mutants W50 to W56, W59 to W67, K18 to K21, D40 to D50).

## Secrets, later waves

- No type of this task has a member for a secret value. `SecretNamesResponse` holds a `BTreeSet<SecretName>`; the comment of its request says “The values are never returned”. The comment of `CheckFinding::message` says that a message never holds a secret value, which is rule B28 for the backend. The messages that this task builds itself are the one of Q13, which is a fixed text, and the one of T4, which repeats a finding.
- The tests, the examples and the comments carry secret names only (`PORTAL_TOKEN`, `S3_KEY`), never a value.
- `SpaceVarsResponse` returns the values of variables. In the concept they are not secrets (“Parameters, context and variables”: space variables are non-secret pairs, visible in the UI and through MCP), and the command asks for the level `reader` in the space.
- Nothing of the second or third wave: no token, runner or draft level, no port, no `run_after`, no archive. Q15 has the requests refuse the members that such features might add, and case 151 checks it.

## The developer’s two notes

**The two reworded comments** (`notes.md`, line 306; `daemon.rs`, lines 210 and 211, 235 and 236). The developer is right, and the change is not a finding against the code.

- X11 asks for the wording of section 5 only “for a request type and its members”, and for every other item “the meaning that section 5 gives it”. `ReloadOutcome` and `ReloadedFile` are answer types.
- The added clauses are true by section 7: B39, step 2, rejects every file of a space that names a workflow which another file names too, also when its bytes are the accepted ones, and B40 gives such an entry no version when the workflow has none (cases 180, 181, 191, 201). The sentence of section 5.6, “the daemon keeps the version it had accepted before”, did not cover a rejected file of a workflow that does not exist; “if the workflow has one” does. This is finding 5 of design review 2, closed in the code.
- The published schemas: the comments of all twelve request types and of their nineteen members are word for word those of section 5 (compared by a script), so the descriptions that `CommandInfo::request_schema` gives an agent are what the specification wants. The two reworded comments appear only in the answer schema of `daemon_reload`, where they now say what the backend does.
- What is left is that section 5.6 and the code differ by two clauses: finding 4, P3, for the specification.

**The depth of a body** (`notes.md`, line 307). Level P3, and the note is wrong, not the code: finding 1. `daemon_version` has no limit of 128 levels for the members that it passes over; the probe above shows 2 000 000. `serde_json` counts the depth of the values that it reads into a type; a value that is ignored is skipped in a loop, without a count, and this function reads nothing but one string. So M3 (“every other member is passed over, whatever its name and its value”) holds in full, and nothing needs the feature `unbounded_depth`.

## The unit test of case 162

`the_table_holds_the_seven_run_commands_in_order` differs from main in one line, `let names: Vec<&str> = COMMANDS.iter().take(7).map(|info| info.name).collect();`, which is the line that section 4 gives. It still shows what 013 wanted: the first seven entries are the seven run commands in their order, and the checks of `CommandInfo::of::<RunShowRequest>()` that follow are as on main. It is also what finding 1 of code review 1 of 013 asked for. No other test of `tests.rs` is changed: `git diff main...HEAD -- crates/pero-contracts/src/api/tests.rs` is that one line.

The order of the twelve new commands is fixed twice: by the frozen acceptance case 105 and by the unit test `the_table_holds_the_twelve_commands_after_the_seven` (`workflow_daemon_tests.rs`, line 74). Mutants C01 to C05 swap two entries, drop one, write one twice and move a group; each fails both.

## The reviewer cases, the unit case and the command cases

| Case | Kind | What I did | Result |
| --- | --- | --- | --- |
| 102 | R | Read `mod.rs`: `mod check; mod daemon; mod workflow;` without `pub`, and `pub use` lines for the 39 names of section 5. Case 101 imports all of them from `pero_contracts::api` and compiles. `git diff main...HEAD -- crates/pero-contracts/src/lib.rs` is empty; `lib.rs` has `pub mod api;` and re-exports nothing of it | Holds |
| 161 | R | Searched `workflow.rs`, `check.rs`, `daemon.rs`, `backend.rs` and `command.rs` for `unwrap`, `expect`, `panic`, `todo!`, `unimplemented!`, `unreachable!`, `println`, `eprintln`, `dbg!`, `unsafe`, `tokio`, `std::fs`, `std::env`, `std::time`, `std::net`, `std::io`, `std::process`, `non_exhaustive` and `allow(`: the only hit is one `unwrap_or` of 013 in `command.rs`. Read every function for a hidden panic. Every time in an answer is copied from an argument (`accepted_at`, `changed_at`) | Holds |
| 162 | U | Read the test and its diff; see the section above. In the scratch copy, mutant C05 (the workflow group before the run group) fails it | It shows what the case asks |
| 163 | C | `cargo test -p pero-contracts --locked --lib api::` | Exit 0; the output lists `api::tests::the_table_holds_the_seven_run_commands_in_order ... ok` |
| 164 | C | `cargo test -p pero-acceptance --locked --test contracts_api` | Exit 0, 85 passed |
| 165 | C | `git diff --exit-code main...HEAD -- tests/acceptance/tests/contracts_api tests/acceptance/Cargo.toml` | Prints nothing, exit 0 |
| 166 | C | `scripts/check.sh` | Exit 0, “all checks passed” |
| 167 | C | `git diff --name-only main...HEAD`: eight files under `crates/pero-contracts/src/api/`, `docs/open-questions.md`, five under `tasks/016-contracts-api-workflows-daemon/`, fifteen under `tests/acceptance/tests/contracts_api_workflows_daemon/` | Holds |
| 168 | R | A script took every documentation comment of the code blocks of section 5 (146 items) and compared it with the comment of the same item in the code. 135 are word for word those of section 5, among them the 31 comments of the twelve request types and their members and those of the three traits. Nine have a further paragraph after the sentence of section 5 (`AcceptedVersion::new`, `ScheduleStatus::new`, `WorkflowSummary::new`, `WorkflowDetail::new`, `WorkflowListResponse::new`, `WorkflowApplyResponse::new`, `DaemonStatus::new`, `daemon_version`, `DaemonReloadResponse::new`); every one says what its statement says. Two are reworded (`ReloadOutcome::Rejected`, `ReloadedFile`). The three comments of `command.rs` are those of section 4. Read the module documentation against X11 and section 7. Everything is in English | Holds, with findings 3 and 4 |
| 169 | R | Listed every `pub struct` and `pub enum` of the three files with the attribute lines above it, and every `schemars(` attribute; read the diff of `command.rs` and of `tests.rs` | Holds: the derives of the list, 31 structs with `deny_unknown_fields`, four enums with `rename_all`, `WorkflowSchemaRequest {}` and `DaemonStatusRequest {}` with braces, three `extend` attributes and nothing else written by hand |

## Kind B, cases 174 to 204

Not tests of this task; tasks 150 and 222 turn them into tests. I read them against the types and the comments that a backend will fill.

- A `ReloadedFile` can say everything that the cases expect: an entry without a workflow and without a version (case 204, (b)), with a workflow and no version (cases 181, 191, 201), with both (cases 179, 180, 196), and with findings only when it is rejected.
- Two entries of one file (case 190, `Ex27`) keep the order in which the backend gives them, because `DaemonReloadResponse::new` sorts with a stable sort and compares the space and the file only (cases 172 and 173; mutants D08, D10 to D13).
- The comments of `workflow` and `version` of a `ReloadedFile` say when each is absent as B40 does. The comments of `ReloadOutcome` agree with B39 after the change of the developer.
- One sentence of the module documentation is less exact than B39, step 2: finding 3.

## The frozen acceptance tests

The fifteen files of `tests/acceptance/tests/contracts_api_workflows_daemon/` are byte for byte those of commit 95c4718, and the folder of 013 is as on main. All 64 and all 85 tests pass.

They are met honestly. The code has no branch, constant or message that exists for a test input: its constants are the rule text of Q13, the text of T4, the names, flags and levels of the table of section 5.1, the texts of the four enums and the member name `version`, and each is one that a statement names. No test was changed, skipped or made easier by the developer. The both-orders controls that the acceptance test author added to cases 127 and 134 ask no more than O1 and M2 say, and the two cases catch every mutant that breaks a tie by another member (W25 to W27, D03, D04); W27, D03 and D04 fail no other test.

The kinds of fault that code review 1 of 013 found untested were looked for here, each with mutants:

- A view that drops an optional member: W01, W06, W16, W22, W35. All caught.
- A member that is always written with one value: W03, W04, W15, W20. All caught.
- An ordering by the wrong key, or one that is not stable: W23 to W31, D01 to D05, D07 to D15, K26. All caught.

What the tests of this task do not catch is narrower: two edges of the views and four of `daemon_version` (finding 2).

## Mutants

Three copies of the sources lie in `target/review-016/mw/`, `mw2/` and `mw3/`, each a workspace of `pero-contracts`, `pero-platform` and the acceptance crate. One change at a time was made there, never in the worktree, and `cargo test --offline -p pero-contracts -p pero-acceptance --lib --test contracts_api --test contracts_api_workflows_daemon --no-fail-fast` was run on it: the 161 unit tests of the crate, the 85 acceptance tests of 013 and the 64 of this task. Without a mutant all of them pass in the copies. After the runs the copies were compared with the sources and are equal.

164 mutants:

- 149 fail at least one test. 148 of them fail at least one acceptance test, and 55 fail acceptance tests only. One, D18 (the bytes are not checked for UTF-8), is caught by a unit test alone, `the_version_is_read_from_a_body_without_the_rest`: read with `serde_json::Deserializer::from_slice`, the lone byte `\xFF` of case 136 still gives `None`, and only a body with such a byte inside a member that is passed over, `{"version":"0.1.0","a":"\xff"}` of the unit test, tells the two readers apart.
- 8 stop a test target from compiling, which is a test that fails: W58, D56, D57, D58, B01, B03 and B04 the acceptance target, K24 the unit tests. K26 is the mutant of the same statement that compiles, and it is caught.
- 1, B02, does not compile in the crate itself and says nothing about the tests; B04 is the same change made so that the crate compiles.
- 6 pass every test.

The six that no test catches:

| Mutant | What it shows | Where it goes |
| --- | --- | --- |
| W05 | No test builds a view from a record with the version 0, so a view that shows 0 as 1 passes | Finding 2 |
| W72 | Every description of the inputs of section 8 has no white space at its ends and is not empty, so a summary that trims it passes | Finding 2 |
| D21 | Case 135 nests another member 100 levels deep and has no number outside the range of a float, so a reader that keeps the other members as `serde_json::Value`, with its limit of 128 levels, passes | Finding 2 |
| D22 | Case 136 has no white space around the object other than the four characters of JSON | Finding 2 |
| D55 | Case 136 has `{"version":1}` and the member twice with two strings, and not a number followed by a string | Finding 2 |
| D59 | Case 136 has no body that starts with a byte order mark | Finding 2 |

All mutants, by file. In the column “Statement”, F2.1 to F2.4 are items 1 to 4 of statement F2. “1 unit test” means that one unit test of the crate failed as well, and so on. Case numbers below 100 are cases of 013.

| Mutant | File | Statement | What the mutant does | Caught by |
| --- | --- | --- | --- | --- |
| W01 | workflow.rs | F1 | the view of a record has no source_file | cases 113, 118, 119, 128; 1 unit test |
| W02 | workflow.rs | F1 | source_root is taken from source_file | cases 113, 118, 119, 128, 130; 1 unit test |
| W03 | workflow.rs | F1 | through is always apply | cases 113, 116, 118, 119, 128; 1 unit test |
| W04 | workflow.rs | F1 | accepted_by is always the daemon | cases 113, 118, 119, 128, 130; 1 unit test |
| W05 | workflow.rs | F1 | a version 0 of a record is shown as 1 | **not caught** |
| W06 | workflow.rs | F1 | source_file is kept only with a source_root | case 113; 1 unit test |
| W07 | workflow.rs | F2.2 | without a state the workflow is never paused | cases 114, 115, 116, 117, 118, 119, 128; 1 unit test |
| W08 | workflow.rs | F2.2 | with a state the default of the space still pauses | cases 114, 115, 118; 2 unit tests |
| W09 | workflow.rs | F2.3 | changed is present only after a pause | cases 114, 115, 116, 118; 1 unit test |
| W10 | workflow.rs | F2.4 | active does not look at enabled | cases 114, 115; 1 unit test |
| W11 | workflow.rs | F2.4 | active needs enabled written as true | cases 114, 115, 116, 117, 118, 128, 159; 2 unit tests |
| W12 | workflow.rs | F2.4 | active ignores a pause by the default of the space | cases 114, 116; 1 unit test |
| W13 | workflow.rs | F2.1 | the definition loses its enabled | cases 114, 115; 1 unit test |
| W14 | workflow.rs | F2.1 | a schedule that is switched off has no definition | cases 114, 115; 1 unit test |
| W15 | workflow.rs | F2.3 | changed.by is always the daemon | cases 114, 115, 116, 118, 119, 128; 1 unit test |
| W16 | workflow.rs | F3 | the summary has no description | cases 116, 118, 119, 127, 128; 1 unit test |
| W17 | workflow.rs | F3 | the summary takes the workflow from the definition | cases 116, 127, 128, 159, 170; 1 unit test |
| W18 | workflow.rs | F3 | the summary ignores the paused state | cases 111, 116, 118, 119, 128; 1 unit test |
| W19 | workflow.rs | F3 | the summary uses a paused state only of the same workflow | cases 116, 128; 1 unit test |
| W20 | workflow.rs | F4 | the detail takes schedules as on | cases 117, 119; 1 unit test |
| W21 | workflow.rs | F4 | the detail trims the end of the text | cases 117, 119 |
| W22 | workflow.rs | F4 | the definition of a detail loses its description | cases 117, 119, 159; 1 unit test |
| W23 | workflow.rs | O1 | the list is ordered by workflow, then space | cases 127, 128; 1 unit test |
| W24 | workflow.rs | O1 | the list is ordered with an unstable sort | case 170 |
| W25 | workflow.rs | O1 | equal keys are ordered by the version, rising | cases 127, 170; 1 unit test |
| W26 | workflow.rs | O1 | equal keys are ordered by the version, falling | case 127; 1 unit test |
| W27 | workflow.rs | O1 | equal keys are ordered by accepted_at | case 127 |
| W28 | workflow.rs | O1 | equal summaries are merged | case 159 |
| W29 | workflow.rs | O1 | summaries with one key are merged | cases 127, 159, 170; 1 unit test |
| W30 | workflow.rs | O1 | the list is not ordered | cases 127, 128, 170; 1 unit test |
| W31 | workflow.rs | O1 | the list is ordered by space only | cases 127, 128, 170; 1 unit test |
| W32 | workflow.rs | O3 | unchanged is decided by the hash | cases 129, 159; 1 unit test |
| W33 | workflow.rs | O3 | a version that goes down is unchanged | cases 129, 159; 1 unit test |
| W34 | workflow.rs | O3 | unchanged needs the two versions to be equal in every member | cases 129, 130; 1 unit test |
| W35 | workflow.rs | O3 | an unchanged apply has no previous | cases 129, 130; 1 unit test |
| W36 | workflow.rs | C8 | workflow_resume is read-only | cases 103, 106, 107; 1 unit test |
| W37 | workflow.rs | C8 | workflow_schema needs member | cases 103, 106, 107; 1 unit test |
| W38 | workflow.rs | C9 | workflow_list names no space | case 104; 1 unit test |
| W39 | workflow.rs | Q13 | the apply request does not check source_root | cases 111, 149; 1 unit test |
| W40 | workflow.rs | K8 | base_version has no maximum in the schema | cases 155, 156; 1 unit test |
| W41 | workflow.rs | K8 | source_root of apply has no pattern in the schema | cases 155, 156; 1 unit test |
| W42 | workflow.rs | J1 | previous is written as null | cases 130, 140, 145; 1 unit test |
| W43 | workflow.rs | J1 | description is written as null | cases 118, 119, 128, 140, 145 |
| W44 | workflow.rs | J1 | source_file is written as null | cases 113, 118, 119, 128, 130, 140, 145 |
| W45 | workflow.rs | J1 | changed is written as null | cases 115, 118, 119, 128, 140, 145; 1 unit test |
| W46 | workflow.rs | J1 | definition of the status is written as null | cases 115, 118, 119, 128, 140, 145; 1 unit test |
| W47 | workflow.rs | Q11 | base_version is written as null | cases 147, 148 |
| W48 | workflow.rs | J2 | workflows may be missing | cases 139, 143, 158; 1 unit test |
| W49 | workflow.rs | J2 | empty workflows are left out | cases 112, 128, 143; 1 unit test |
| W50 | workflow.rs | J3 | PauseChange takes unknown members | cases 141, 158 |
| W51 | workflow.rs | J3 | WorkflowDeleteResponse takes unknown members | cases 141, 158 |
| W52 | workflow.rs | O5 | WorkflowSchemaResponse takes unknown members | cases 132, 141, 158; 1 unit test |
| W53 | workflow.rs | J3 | WorkflowDetail takes unknown members | cases 141, 158 |
| W54 | workflow.rs | Q15 | WorkflowShowRequest takes unknown members | cases 151, 154 |
| W55 | workflow.rs | Q15 | WorkflowSchemaRequest takes unknown members | cases 151, 154, 156; 1 unit test |
| W56 | workflow.rs | Q15 | WorkflowResumeRequest takes unknown members | cases 151, 154 |
| W57 | workflow.rs | O2 | as_str of unchanged differs from its JSON text | case 129; 1 unit test |
| W58 | workflow.rs | Q14 | base_version 0 is refused | the acceptance target does not compile (case 101; `requests.rs`) |
| W59 | workflow.rs | J3 | AcceptedVersion takes unknown members | cases 141, 158; 1 unit test |
| W60 | workflow.rs | J3 | WorkflowSummary takes unknown members | cases 141, 158 |
| W61 | workflow.rs | J3 | ScheduleStatus takes unknown members | cases 141, 158 |
| W62 | workflow.rs | J3 | WorkflowApplyResponse takes unknown members | cases 141, 158 |
| W63 | workflow.rs | J3 | WorkflowListResponse takes unknown members | cases 141, 158 |
| W64 | workflow.rs | Q15 | WorkflowListRequest takes unknown members | cases 151, 154, 156 |
| W65 | workflow.rs | Q15 | WorkflowApplyRequest takes unknown members | cases 151, 154, 156; 1 unit test |
| W66 | workflow.rs | Q15 | WorkflowDeleteRequest takes unknown members | cases 151, 154 |
| W67 | workflow.rs | Q15 | WorkflowPauseRequest takes unknown members | cases 151, 154 |
| W68 | workflow.rs | J1 | source_root of a version is written as null | cases 113, 118, 128, 130, 140, 145 |
| W70 | workflow.rs | F3 | the summary takes the space from the paused state | cases 116, 127, 128, 159; 1 unit test |
| W71 | workflow.rs | F2.2 | a workflow without a schedule is never paused | cases 114, 115, 117, 118, 119, 128; 1 unit test |
| W72 | workflow.rs | F3 | the description is trimmed and an empty one is dropped | **not caught** |
| K01 | check.rs | T4 | the refusal names the last finding | case 124; 1 unit test |
| K02 | check.rs | T4 | the refusal counts at most 999 findings | case 124 |
| K03 | check.rs | T3 | a report without layers has not passed | case 123; 1 unit test |
| K04 | check.rs | T4 | the refusal counts the findings of the first layer only | case 124 |
| K05 | check.rs | T2 | a finding is shown with its layer | cases 122, 124, 125; 1 unit test |
| K06 | check.rs | T4 | the refusal shows the first finding without its step | cases 124, 125 |
| K07 | check.rs | Q13 | white space before the slash is accepted | case 149; 1 unit test |
| K08 | check.rs | Q13 | a root with .. is refused | cases 149, 157; 1 unit test |
| K09 | check.rs | Q13 | an empty root is accepted | case 149; 1 unit test |
| K10 | check.rs | Q13 | another message of the source_root rule | case 149; 1 unit test |
| K11 | check.rs | Q13 | the check request does not check source_root | case 149; 1 unit test |
| K12 | check.rs | C8 | workflow_check is read-only | cases 103, 106, 107; 1 unit test |
| K13 | check.rs | T1 | as_str of probe differs from its JSON text | case 121; 1 unit test |
| K14 | check.rs | J1 | step of a finding is written as null | cases 126, 138, 140, 173; 1 unit test |
| K15 | check.rs | J1 | workdir is written as null | cases 126, 140 |
| K16 | check.rs | J2 | commands may be missing | cases 139, 143, 158; 1 unit test |
| K17 | check.rs | J2 | empty layers are left out and may be missing | cases 139, 143, 158; 1 unit test |
| K18 | check.rs | J3 | CheckedCommand takes unknown members | cases 141, 158 |
| K19 | check.rs | J3 | CheckFinding takes unknown members | cases 141, 158 |
| K20 | check.rs | J3 | CheckReport takes unknown members | cases 141, 158 |
| K21 | check.rs | Q15 | WorkflowCheckRequest takes unknown members | cases 151, 154, 156 |
| K22 | check.rs | K8 | source_root of check has no pattern in the schema | cases 155, 156; 1 unit test |
| K23 | check.rs | J2 | empty findings are left out and may be missing | cases 126, 139, 143, 158; 1 unit test |
| K24 | check.rs | T1 | a layer has no order: `PartialOrd` and `Ord` are not derived | the unit tests of the crate do not compile, and the acceptance target compares two layers with `<` as well (case 121; `check.rs`, lines 33 and 34) |
| K25 | check.rs | T4 | the refusal has the code bad_request | cases 111, 124, 125; 1 unit test |
| K26 | check.rs | T1 | the probe layer is declared before the environment layer, so it orders first | case 121; 1 unit test |
| D01 | daemon.rs | M2 | the spaces are not ordered | cases 134, 138, 171; 1 unit test |
| D02 | daemon.rs | M2 | the spaces are ordered with an unstable sort | case 171 |
| D03 | daemon.rs | M2 | equal names are ordered by the level, rising | case 134 |
| D04 | daemon.rs | M2 | equal names are ordered by the level, falling | case 134 |
| D05 | daemon.rs | M2 | entries with one name are merged | cases 134, 171; 1 unit test |
| D06 | daemon.rs | M2 | an empty version is replaced | cases 134, 135, 159; 1 unit test |
| D07 | daemon.rs | M4 | the files are ordered by file, then space | case 137; 1 unit test |
| D08 | daemon.rs | M4 | the files are ordered with an unstable sort | case 172 |
| D09 | daemon.rs | M4 | the files are compared as paths | case 137; 1 unit test |
| D10 | daemon.rs | M4 | equal keys are ordered by the outcome | case 173; 1 unit test |
| D11 | daemon.rs | M4 | equal keys are ordered by the workflow | case 173 |
| D12 | daemon.rs | M4 | equal keys are ordered by the version, falling | case 173 |
| D13 | daemon.rs | M4 | equal keys are ordered by the version, rising | cases 137, 172, 173 |
| D14 | daemon.rs | M4 | the files are compared without case | case 137; 1 unit test |
| D15 | daemon.rs | M4 | the files are not ordered | cases 137, 138, 172, 173; 1 unit test |
| D16 | daemon.rs | M3 | of two version members the last one is taken | case 136; 1 unit test |
| D17 | daemon.rs | M3 | what follows the object is not looked at | case 136; 1 unit test |
| D18 | daemon.rs | M3 | the bytes are not checked for UTF-8 | 1 unit test |
| D19 | daemon.rs | M3 | the version is read with a derived reader | case 136; 1 unit test |
| D20 | daemon.rs | M3 | the member name is compared without case | case 136; 1 unit test |
| D21 | daemon.rs | M3 | another member is read as a value, with the limits of serde_json | **not caught** |
| D22 | daemon.rs | M3 | any white space of Unicode may surround the object | **not caught** |
| D24 | daemon.rs | C8 | daemon_reload needs reader | cases 103, 106, 107; 1 unit test |
| D25 | daemon.rs | C8 | secret_names is not read-only | cases 103, 106, 107; 1 unit test |
| D26 | daemon.rs | C9 | daemon_reload names no space | case 104 |
| D27 | daemon.rs | C9 | space_vars names no space | case 104; 1 unit test |
| D28 | daemon.rs | J1 | parent is written as null | cases 138, 140, 143, 146 |
| D29 | daemon.rs | J1 | workflow of a reloaded file is written as null | cases 138, 140, 143; 1 unit test |
| D30 | daemon.rs | J1 | version of a reloaded file is written as null | cases 138, 140; 1 unit test |
| D31 | daemon.rs | J2 | findings of a reloaded file may be missing | cases 139, 143, 158; 1 unit test |
| D32 | daemon.rs | J2 | empty findings of a reloaded file are left out | cases 138, 143, 173; 1 unit test |
| D33 | daemon.rs | J2 | pools may be missing | cases 139, 143, 158 |
| D34 | daemon.rs | J2 | empty pools are left out | cases 138, 143 |
| D35 | daemon.rs | J2 | spaces may be missing | cases 139, 143, 158 |
| D36 | daemon.rs | J2 | files may be missing | cases 139, 143, 158 |
| D37 | daemon.rs | J2 | secrets may be missing | cases 139, 143, 158; 1 unit test |
| D38 | daemon.rs | J2 | empty secrets are left out | cases 138, 143 |
| D39 | daemon.rs | J2 | vars may be missing and empty ones are left out | cases 138, 139, 143, 158; 1 unit test |
| D40 | daemon.rs | J3 | StepLoad takes unknown members | cases 141, 158 |
| D41 | daemon.rs | J3 | SpaceStatus takes unknown members | cases 141, 158 |
| D42 | daemon.rs | J3 | DaemonStatus takes unknown members | cases 141, 158 |
| D43 | daemon.rs | J3 | ReloadedFile takes unknown members | cases 141, 158 |
| D44 | daemon.rs | J3 | DaemonReloadResponse takes unknown members | cases 141, 158 |
| D45 | daemon.rs | J3 | SecretNamesResponse takes unknown members | cases 141, 158 |
| D46 | daemon.rs | J3 | SpaceVarsResponse takes unknown members | cases 141, 158 |
| D47 | daemon.rs | Q15 | DaemonStatusRequest takes unknown members | cases 151, 154, 156 |
| D48 | daemon.rs | Q15 | DaemonReloadRequest takes unknown members | cases 151, 154 |
| D49 | daemon.rs | Q15 | SecretNamesRequest takes unknown members | cases 151, 154 |
| D50 | daemon.rs | Q15 | SpaceVarsRequest takes unknown members | cases 151, 154 |
| D51 | daemon.rs | M1 | as_str of removed differs from its JSON text | case 133; 1 unit test |
| D52 | daemon.rs | M1 | as_str of api is written in capitals | case 133; 1 unit test |
| D53 | daemon.rs | J1 | schedules_on may be missing | cases 139, 158 |
| D54 | daemon.rs | Q11 | space of a reload request is written as null | case 147 |
| D55 | daemon.rs | M3 | a version that is not a string is passed over | **not caught** |
| D56 | daemon.rs | section 5.6 | limit of a load is a number of 64 bits | the acceptance target does not compile (case 101) |
| D57 | daemon.rs | section 5.6 | waiting of a load is a number of 64 bits | the acceptance target does not compile (cases 101, 159) |
| D58 | daemon.rs | section 5.6 | version of a reloaded file is a number of 64 bits | the acceptance target does not compile (case 137) |
| D59 | daemon.rs | M3 | a body with a byte order mark is read | **not caught** |
| C01 | command.rs | C10 | secret_names and space_vars swapped in COMMANDS | cases 105, 106; 1 unit test |
| C02 | command.rs | C10 | workflow_pause and workflow_resume swapped in COMMANDS | case 105; 1 unit test |
| C03 | command.rs | C10 | space_vars is not in COMMANDS | cases 105, 106, 107; 1 unit test |
| C04 | command.rs | C10 | daemon_reload stands twice in COMMANDS, daemon_status not at all | cases 12, 105, 106, 107; 1 unit test |
| C05 | command.rs | C10 | the workflow group comes before the run group | cases 11, 12, 105, 106; 2 unit tests |
| B01 | backend.rs | H4 | a Backend need not carry out the daemon commands | the acceptance target does not compile (cases 101, 109) |
| B02 | backend.rs | H5 | a WorkflowBackend must be Send | the crate itself does not compile; see B04 |
| B03 | backend.rs | H4 | a DaemonBackend need not carry out space_vars | the acceptance target does not compile (case 101) |
| B04 | backend.rs | H5 | a WorkflowBackend must be Send, in the trait and in its general implementation | the acceptance target does not compile (cases 109, 110) |

## Findings

### 1. P3: the notes state a limit of `daemon_version` that it does not have

- Where: `tasks/016-contracts-api-workflows-daemon/notes.md`, line 307; the code it describes is `crates/pero-contracts/src/api/daemon.rs`, lines 145 to 156 and 174 to 180. Also lines 317 and 332 of the notes.
- Reference: statement M3 (“Every other member is passed over, whatever its name and its value”); statement G4; `CLAUDE.md`, “Process” (“Sessions share no memory”; the developer leaves what was done in `notes.md`).

The note says that `daemon_version` gives `None` for a body in which another member is nested deeper than 128 levels, and that lifting this needs the feature `unbounded_depth`. Neither is so: the function passes over such a member at any depth (`target/review-016/probe.log`: `Some("1")` at 129, at 100 000 and at 2 000 000 levels), because `serde_json` skips an ignored value without recursion. The code keeps M3 in full. The note should be corrected, so that tasks 152 and 153, whose clients call the function, do not plan around a limit that does not exist. Two numbers of the notes are also off by one: `workflow_daemon_tests.rs` has 18 unit tests, not 19, and main has 143 unit tests in the crate, not 142; the sum of 161 is right.

### 2. P3: six mutants pass the tests

- Where: `tests/acceptance/tests/contracts_api_workflows_daemon/views.rs` (case 113 from line 20, case 116 from line 225) and `daemon.rs` (case 135, lines 119 to 124; case 136 from line 144); `crates/pero-contracts/src/api/workflow_daemon_tests.rs`, the tests from lines 207, 262 and 500.
- Reference: statements F1 (W05), F3 (W72) and M3 (D21, D22, D55, D59); `CLAUDE.md`, “Tests” (the acceptance tests are frozen, and a change goes through specification review).

The code is right in all six places; the tests would not notice if it stopped being so. The level is P3 and not P2: each place is one member that is copied or one branch of one reader and reads straight off its statement; none of the six would lose data or let a caller see what it may not; and the gaps come from the inputs of section 8 and the lists of cases 135 and 136, which the frozen tests follow, so they are not a flaw of the developer’s work. What each gap needs:

- A record with the version 0, and its view compared with 0.
- A definition whose description has white space at its ends, and one whose description is the empty text, with the summary compared member by member.
- For `daemon_version`, bodies that give `Some`: another member nested deeper than 128 levels, and another member that is the number `1e999`.
- For `daemon_version`, bodies that give `None`: `{"version":7,"version":"0.1.0"}`; the object after a byte order mark; the object with a no-break space or U+2028 before or after it.

The frozen tests are not the developer’s to change. Until the acceptance test author adds these through specification review, unit tests in `api/workflow_daemon_tests.rs` can close the same gaps; the one for the depth also fixes the behaviour that finding 1 is about. When case 136 is next changed, a body with a byte that is not UTF-8 inside another member belongs there too: today only the unit test has it (mutant D18).

### 3. P3: the module documentation gives one finding where B39 gives one for every other file

- Where: `crates/pero-contracts/src/api/mod.rs`, lines 188 and 189.
- Reference: statement X11 (the parts for the workflow and the daemon commands “give, in short, the rules of section 7”); rule B39, step 2 (“Its findings are one for every other file that names the workflow, in the order of the paths of those files”); case 181.

The sentence reads “Several files of one space that name one workflow are all rejected, each with a finding that names every other one.” That is one finding that names all the other files. B39 gives each file one finding for every other file, so each of three files has two findings (case 181). The author of the reload in task 150 reads this documentation next to the types; it should say “each with one finding for every other one”.

### 4. P3: section 5.6 of the specification and the code differ by two clauses

- Where: `tasks/016-contracts-api-workflows-daemon/spec.md`, lines 597 and 611 to 612; `crates/pero-contracts/src/api/daemon.rs`, lines 210 and 211, 235 and 236.
- Reference: statement X11; finding 5 of design review 2; rules B39, step 2, and B40.

The comments of `ReloadOutcome::Rejected` and of `ReloadedFile` say more in the code than in the code blocks of section 5.6, and the code is the one that agrees with section 7 (see “The developer’s two notes”). X11 allows it, so nothing is to change in the code. The specification is the document that later tasks read for the wording, so the next contracts task that touches this module should take the two clauses into section 5.6, or its successor, so that the two do not drift further.

## Not findings, for the record

- A name that occurs twice in the text of `vars` or of `pools` is read with its last value, where the request member `params` of 013 refuses a name twice. No statement asks for a refusal here: J5 speaks of a secret name that is listed twice, which a set reads once, and both maps are in answers that only Pero writes, from a `BTreeMap`, which cannot hold a name twice.
- The crate documentation in `crates/pero-contracts/src/lib.rs` still gives the module `api` to 013 alone. X8 forbids this task to touch `lib.rs`; the module documentation in `mod.rs` names both owners, as X11 asks.
- The `#[serde(default)]` next to `skip_serializing_if` on an `Option` is not needed by `serde`; it follows the convention of 013 and of the state contracts.
- The descriptions in the schemas hold a line feed where the documentation comment wraps, as in 013.
- `WorkflowApplyResponse::new` gives `Replaced` also when the version number goes down, as O3 says in so many words (“Only the two version numbers are compared”); mutant W33 shows that the tests fix it.

## Scratch files

- `target/review-016/` in the worktree, about 5 MB: the logs of the checks, `probe.log` and `probe-2.log`, `baseline.log` and `baseline-2.log`, the mutant results (`mutants-0.jsonl` to `mutants-4.jsonl`, the `.out` files, `mutant-table.md`) and the three scratch copies of the sources in `mw/`, `mw2/` and `mw3/`, each with the probe test `tests/acceptance/tests/probe_cr1/main.rs`. Their build output, 5.6 GiB together and two later builds of `mw/` of 1.0 GiB and 0.7 GiB, was removed with `cargo clean --manifest-path target/review-016/<copy>/Cargo.toml`. The folder lies inside the ignored `target/` folder, and `cargo clean` at the root of the worktree removes it.
- `/private/tmp/claude-502/s/192299795534/scratchpad/cr1-016/` in the system temp directory: three Python scripts of this review, `doccmp.py`, `mutants.py` and `table.py`. Only `rm` can delete them, so they stay; the path is recorded in `notes.md`.
- `crates/pero-dashboard/ui/node_modules/` and `crates/pero-dashboard/ui/dist/` in the worktree were written again by the two dashboard steps of `scripts/check.sh`. Both are ignored by git and were already recorded by the developer.
- The tracked files of the worktree are as committed: nothing but this file and one section of `notes.md` was written.
