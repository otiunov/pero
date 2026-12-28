Verdict: approved

# 011-contracts-workflow: design review 1

Reviewed at commit de2770d: `spec.md`, `test-cases.md`, `notes.md` and the entries A1 to A23 under `## 011-contracts-workflow` in `docs/open-questions.md`. Read against `docs/concept.md`, `docs/later.md`, `CLAUDE.md`, the merged specification and code of 010 (`crates/pero-contracts` and the frozen tests in `tests/acceptance/tests/contracts_foundation/`), the board lines of 100 to 102 and, for the shared files only, the unmerged design of 012.

No P0, P1 or P2 finding. Format 1 agrees with the concept field by field, the ten later-wave fields are complete and are rejected by every route I tried, the interface is exact enough to write the tests from, and every expected value of the test cases holds against the designer's prototype. Seven P3 findings are listed for the backlog; two of them (2 and 3) need a word from the main session because 012 is touched by the same question. Neither file tells a role to push, to open a pull request or to run `rm`.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 0 |
| P3 | 7 |

## What was checked

- **The designer's prototype**, `target/design-probe-011/probe`: it builds offline on the pinned toolchain and its 73 tests pass, among them the 46 that follow cases 3 to 75 and the 5 that read `spec.md` and `test-cases.md` themselves (the example, the named documents, the four document sets, the tables of cases 35, 36, 42 and 43). Its types carry the derives and the attributes of section 5, so what it shows holds for the interface as specified.
- **My own probes** against that prototype, in `target/design-review-1-011/`: enum values given as a mapping or a tag; structs given as a list, in YAML and in JSON; the spellings YAML takes for booleans, numbers and null in every kind of field; tags, anchors, aliases, merge keys, duplicate keys, two documents, keys that are not plain text; later-wave fields brought in through a merge key, a merged alias, a quoted key, an explicit key and a tagged key; the error texts as a user sees them; the generated schema in full; the lock file with and without `jsonschema`; float reading of `serde_json` with the features of the workspace list.
- **Counts of the test cases**, by hand: 17, 63 and 24 documents in the sets; 18 documents over all ten file types in case 35; 35 failures in case 40; 20 errors in case 15; 11 documents in case 50; 48 properties (13 + 3 + 2 + 2 + 3 + 12 + 2 + 4 + 3 + 4) and 13 entries of `$defs`.
- **Coverage**: every statement from G1 to S12 has a case. The exceptions are stated in the file and are sound: row d of S12 has none on purpose, L4 rests on case 35, and the layout rules are read by the code reviewer.
- **Compatibility with 010**: `check_name`, `NameError`, `FormatVersion::check_supported`, and the helpers `crate::time::deserialize_text` and `crate::time::string_schema` exist with the visibility the specification relies on. The error texts quoted in R7 and R10 are those of `format.rs` and `time.rs`. Rules K1 to K3 are kept. No frozen test of 010 depends on the lock file, on where `serde_json` stands in the manifest of `pero-contracts` or on the content of `src/workflow/mod.rs`; the `use pero_contracts::workflow` of `skeleton.rs` stays valid, and the new line in `tests/acceptance/Cargo.toml` passes case 80, which looks only at Tokio features.
- **Assumptions**: each of A1 to A23 is in `docs/open-questions.md`, and none contradicts the concept.
- **Scope and size**: the task stays in `src/workflow/` plus the one manifest line, adds no crate to `pero-contracts`, builds nothing of a later wave, and fits one pull request.

## Findings

### P3, for the backlog

**1. Three statements say more than the types do.**
Specification: R9, Y4, S12, A21. `CLAUDE.md`, “Technical decisions”, “JSON Schema” and “Serialization”.
(a) R9 ends with “a list or a map fails”. With the derived readers of section 5.3 a mapping with one key and a null value reads as the enum value, in YAML and in JSON: `on_overlap: {skip: ~}`, `mode: {replace: ~}` and `"type": {"bool": null}` read as `skip`, `replace` and `bool`, and the schema refuses all three. A YAML tag reads too: `on_overlap: !queue` is `queue` for the types, while its JSON value is null and passes the schema. Case 41 uses `{extend: 1}` and `[skip]`, which do fail. (b) Y4 says the two boolean fields reject “other text”; with the default options `yes`, `on`, `y`, `True` and `tRuE` read as `true`. P5 has this caveat for parameter values, Y4 does not. (c) So S12 is not complete, and “only in four listed edge cases” of A21 does not hold; the fifth difference is in YAML, not only in JSON.
Resolve: give the three enums a reader that takes only a string, as the name types have, and R9 holds as written; or narrow R9, add the row to S12 and drop “only” in A21. Give Y4 the sentence of P5. No test case changes either way.

**2. Whether a number survives JSON depends on which crates are in the build.**
Specification: J3, P4, D14, section 7. `CLAUDE.md`, “Technical decisions”, “Dependencies”. It is the same root as finding 2 of the 012 design review.
`serde_json` with the features of the workspace list does not read back every float it writes: of 2 000 000 values with 15 to 17 digits, 8 % came back different (`902233.9141763181` as `902233.914176318`); of 2 000 000 decimals with up to 7 digits, none. `jsonschema` 0.67 asks for `serde_json` with `float_roundtrip`, and Cargo unifies features. So once the acceptance crate lists `jsonschema`, `cargo test --workspace` reads floats exactly, while `cargo test -p pero-contracts` and a binary built before task 201 do not, and J3 is true in one build and false in the other for a parameter default with many digits. No case depends on it: 0.5, 3.0, -2.25 and 1.5 read back in both. A smaller point in D14: a number is kept by value, not “exactly as written”: `1.50` is `1.5`, `1e3` is `1000.0`, and with the default options `010` is `10.0`.
Resolve: the main session decides once, for 011 and 012 together, whether the line that K3 lets both tasks move carries `features = ["float_roundtrip"]`. Both must make the same edit, or the line conflicts at the second merge. Without the feature, J3 names the exception as F6 of 012 does.

**3. A20 states a rule for every contract type.**
Specification: D6, A20. `CLAUDE.md`, “Technical decisions”, “Contracts” (“a field that may be absent is an `Option` that is left out when empty”), and “Code rules”, last bullet (shared decisions are recorded in that file).
For the workflow file the choice is sound and I do not read it as a contradiction: what the rule fixes, a member that is left out when empty, is kept, and only the Rust type differs. But A20 speaks of “a contract type” and is recorded only in the open questions, and 012 takes another form for its lists and maps (always written, required when read), which is also inside the rule.
Resolve: word D6 and A20 for the workflow file types. If one reading is wanted for 013 and later, it goes into “Contracts” of `CLAUDE.md` through the contracts owner.

**4. Null as “absent” hides a forgotten value.**
Specification: D7, R5, A8, the document `NULLS`. Concept, “Workflow definition” (unknown fields are rejected so that a typo is not a silently missing timeout).
D7 refuses `vars:` with nothing after the colon because it “is more likely a mistake than a choice”. The same is true of `pool:`, `check:`, `timeout:` and `grace:`, which read as absent: the step then runs without its pool, without its result check, or with the timeout of `defaults`. The choice is consistent, it is what serde and the generated schema do, and A8 records it; it is the lenient one of two.
Resolve: for the person to confirm. The strict form needs a reader for optional fields and a schema without `null`, which is more code in this module.

**5. `Hook` also names a notification command.**
Specification: section 5.3, `Hook` and `hook_timeout`; section 9, note for 131. `CLAUDE.md`, “Design rules” (only notifications have a space default; hooks exist only in the workflow).
Section 3.1 calls the thing “a command”, the type calls it `Hook`, and a space file would then hold `Hook`s although a space has no hooks. 012 says “command” for the same thing (`CommandList`). A rename to `Command` and `command_timeout` costs nothing before 131, 202 and 013 use the path; afterwards it is a contracts change in several crates. For 131 as well: `timeout` is optional and resolves only through a workflow, and the notification that the gate on reload sends has no workflow (concept, “Notifications”, last bullet), so a default notification of a space needs its own rule for the timeout.

**6. `later_field` knows the place, its caller does not.**
Specification: L2, L4, section 5.4, the note for 100 in section 9.
The function looks up by name alone, and L4 makes a later-wave name at another place an ordinary unknown field. The unknown-field error of `serde-saphyr` gives the field, the expected fields and the location, not the type, so task 100 can find the place only by comparing `expected` with field lists that this module does not export.
Resolve: say that 100 names the feature wherever the name stands, and `LaterPlace` is then documentation; or export what 100 needs to find the place.

**7. The notes of section 9 miss four things.**
Specification: section 9, R14. `CLAUDE.md`, “Design rules” (no templates, expressions or functions in YAML; a working directory relative to its root; thin clients).
- For 100: tags. With the default options a custom tag is dropped without an error (`run: !shell echo` reads as `echo`), `!!binary` is decoded (`run: !!binary ZWNobw==` reads as `echo`), and a tag reads as an enum value (finding 1). Anchors and merge keys also work by default: a command with `<<: *d` takes the `timeout` of the anchored block. Whether a file may use them is 100's decision; the list should name tags next to aliases and merge keys.
- For 013 and 152: “turning the text of a command-line option into a value of the right type is the client's business” decides an API question here. The client then needs the parameter definitions before it can start a run. Leave it to 013; if the daemon converts, the function belongs next to `check_value`.
- For 101, 200 and 220: R14 lists “any text as `workdir`, `file`, `schema`” and names no owner for the rule that these paths stay under their root. `/etc` and `../x` read (documents 10, 11 and 13 of `UNCHECKED`); name the task that refuses them.
- For 200 and 132: `SecretName` admits `PATH`, `HOME` and names that start with `PERO_`. If 200 refuses them, the rule belongs in the type and its schema, which is a contracts change; decide it before 132 keys secrets by this type.

## Answers for the main session

### The format, field by field

| Block | Judgement |
| --- | --- |
| `format` | Required and equal to 1 (A1). Agrees with the concept, “Format version”, and with “Contracts” in `CLAUDE.md`. The draft has no such line; 010 left the question here. Without the line a file of a later format could not be told apart. |
| `name`, `description`, `vars`, `steps`, the three hooks | The names and places of the draft. `vars` only lists what the workflow needs and defines nothing, as “no third level of variables” asks. |
| What is not there | No `version` (case 35 refuses it), no space, no pool definition, no default notifications: as the design rules ask. A step only names its pool; `notify` holds only the workflow's own commands. |
| `params` | The concept's block. `bool` is the spelling of the concept's example (A6). A required `default` agrees with “declared in the YAML with a default”. A value is a scalar, so nothing in the file computes. |
| `schedule` | Draft names. `enabled` is on when absent (A9); the space default of “Pausing a workflow” works through the paused state, not through this field, so the two do not collide. An absent zone stays absent, and the space or UTC applies later. |
| `concurrency` | Draft names; 1 is the concept's default; `skip` when absent is A10. `queue` is the queue of one of the first version. |
| `defaults`, `retries` | `timeout` and `retries` only, as in the draft, resolved field by field (A11). `defaults.timeout` for hook and notification commands follows “ordinary steps with a command and a timeout”. For the person: `backoff` is a whole number (A12), and unlike a name rule it cannot be widened without changing the types `Retries` and `StepSettings`. |
| Step | Draft names. `timeout` is optional in the type and required through the step or `defaults`, checked by 101: the concept's own example needs this, its `fetch` step has none. `workdir` is optional (A15) because the draft's hooks have none. `grace` (A13) names what “configurable per step” describes. `safe_to_restart` is `false` when absent, the careful side. |
| `check` | Both fields required: “the file exists and matches a schema”. What the paths are relative to (A16) is applied by 201 and 220. |
| Command | `workdir` is not an invention: “Shared hooks” says a workflow refers to one with the working directory `hooks`. `secrets` is an addition (A17) that the concept's own Slack example needs, and a command gets only the secrets it names. No `retries`, `check` or `pool`. |
| `notify` | `mode` (A18) is the smallest way to say “extend or replace”. Only the two events of the first version. |
| Names | A4 and A5 follow the concept's spellings (`region`, `PORTAL_API_URL`, `PORTAL_TOKEN`, `browsers`) and are strict on purpose. |

No templates, expressions or functions: every value is a literal, and `$PERO_PARAM_REGION` in the example is expanded by `sh`.

### Later-wave fields

The ten names are complete: `when`, `trigger`, `start`, `poll`, `catchup`, `max_catchup` and `stalled` from the concept's example, and `run_after`, `image` and `compose` from `docs/later.md`. The memory and CPU limits and the Kubernetes step type have no name there, so they cannot be listed. Nested names (`interval` of `poll`, the members of `when`, `workflows` of `run_after`) fall with their parent.

Nothing of a later wave is accepted another way. `Notify` has three fields and refuses a third event. `ParamDef` has four fields and no option of a later wave. `ParamType`, `OnOverlap` and `NotifyMode` hold only first-version values. A later-wave field is refused with ``unknown field `when` `` also when it comes through a merge key, a merged alias, a quoted key, an explicit key or a tagged key. The table holds names and texts and builds nothing.

### The four differences of S12

| Row | Judgement |
| --- | --- |
| a | Acceptable. The schema is the stricter side, so a file that passes it is never refused for this reason. It comes from turning YAML into a JSON value, not from the types. |
| b | Acceptable. It is how JSON Schema defines an integer; a generated schema cannot say otherwise, and Pero's side fails with a clear error. |
| c | Acceptable. No pattern expresses the range. |
| d | Acceptable for this task. It is JSON only, and Pero never reads a workflow file from JSON; in YAML a list in place of a block fails, also for `check: [a, b]` and for the root. It stays one decision for all contracts, with finding 4 of the 010 code review. |

A fifth difference is missing from the list: finding 1.

### The types that 012 and 013 may take by path

- `PoolName`, `ParamName`: stable.
- `VarName`, `SecretName`: stable as types. The rule is strict, and widening it later breaks no file. One open point for `SecretName`: finding 7, last bullet.
- `ParamValue`: stable. It writes a number as `serde_json::Number` does, so the `250` of a context file stays `250`, which is the condition that finding 3 of the 012 design review sets. It relies on `arbitrary_precision` staying off; `jsonschema` turns it on only with its own optional feature. See finding 2 for fractions.
- `Hook`: stable in shape; its name and its timeout are finding 5.

012 keeps parameter values as plain JSON and names as strings and uses nothing of `workflow`, so the two tasks need no order. A later contracts task can put these types in place.

### Shared files and the lightness budget

- The `serde_json` line: 011 and 012 specify the same edit, so it merges cleanly, with the caveat of finding 2.
- `jsonschema` in the acceptance crate: acceptable. It is in the decided set (010, D7), it is a development dependency there and nowhere else, and S11 cannot be checked without a validator. The lock gains 51 package names, counted in the lock of the prototype against the 72 of today; none enters the normal tree of a crate under `crates/` through this task, and case 79 checks that for `pero-contracts`. `tokio` enters the lock only through an edge for a web target, and `cargo tree -i tokio` prints nothing for the host. The binary and the budget are not touched. Its one side effect is finding 2.
- 012 changes neither `Cargo.lock` nor `tests/acceptance/Cargo.toml`, so only 011 touches them.

### The schema has no task that serves it (A3)

A task is needed. “JSON Schema” in `CLAUDE.md` counts the workflow schema among the schemas Pero publishes, the board line of 011 delivers it, and after this task nothing calls `workflow_schema()`. It belongs to the API part, `pero-api`, as a read-only command of the workflow group: 013 defines the answer, 150 serves it, 152 prints it, 153 offers it to agents. Either widen those four scopes by a line each, or add one small row after 153. The daemon should answer, not the client from its own copy, because the daemon is what accepts the files. The concept's command table does not list the command, so by “Scope” in `CLAUDE.md` it has to be on the board before anyone builds it.

## Scratch files

`target/design-review-1-011/` in the task worktree, 72 KB: two small probe packages (`rprobe`, `fprobe`) and two lists of package names. Their build output, and the build output that running the designer's prototype produced again (about 900 MB), were removed with `cargo clean` in `target/design-probe-011/probe` and in `fprobe`. `target/` is ignored by git, so nothing is in the source tree; the next `cargo clean` in the worktree removes the rest.
