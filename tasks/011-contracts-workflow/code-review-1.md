Verdict: changes requested

# 011-contracts-workflow: code review 1

Reviewed at commit 5fc34d3, as the local diff between main and the task branch (`git diff main...HEAD`, merge base 5e4c55b) in the task worktree. The branch is not pushed and has no pull request, as the rule “push once per task” asks.

One P2 finding is open: the one unit test that `test-cases.md` gives to the developer, case 76, is missing. The code itself does what the specification says, statement by statement; no P0 or P1 finding. `scripts/check.sh` is green. Three P3 findings are listed for the backlog.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 1 |
| P3 | 3 |

## Earlier findings

None: this is iteration 1.

## Findings

### P2

**1. The unit test of case 76 is missing.**
File: `crates/pero-contracts/src/workflow/names.rs`, the test module from line 283.
Reference: `test-cases.md`, case 76 (kind U, “unit test next to the code, written by the developer”) and the coverage rows of N1, N2, N3 and N4; `spec.md`, statements N2 and N4, and section 4 (“Unit tests live next to the code”).
No test runs the four name types over the ASCII characters, alone and in second place. Case 76 is the only case of kind U in the file, and “Development, iteration 1” in `notes.md` does not name it. What the unit tests and the acceptance cases 4 to 12 name is a sample: after the first character, of the 32 ASCII punctuation characters only `_`, `-`, `.` and, for variable and secret names, `=` stand in a test, and of the 33 control characters only the line feed. So for `ParamName`, `VarName` and `SecretName` the rest of the alphabet is guarded by no test, and the alphabet is the point of the rule: these names become names of environment variables (decision D8).

Shown with four mutants of `check_shape`, line 95 of `names.rs`, each run against the 79 unit tests and the 74 acceptance tests in a scratch copy of the branch:

| Mutant | Unit tests | Acceptance tests | Case 76, written as a probe |
| --- | --- | --- | --- |
| A. `$` is admitted after the first character | 79 passed | 74 passed | fails |
| B. `:` and `/` are admitted after the first character | 79 passed | 74 passed | fails |
| C. Control characters other than the line feed are admitted after the first character | 79 passed | 74 passed | fails |
| D. Every ASCII punctuation character except `-`, `.` and `=`, and every control character except the line feed, is admitted after the first character | 79 passed | 74 passed | fails |

For comparison, the present tests do catch the usual mutants: letters of the other case after the first character, `-` admitted, a digit or `_` in first place, the length counted in bytes. The gap is the part of the ASCII range that no case names.

The code as it is passes case 76, so only the test is to add: one unit test in `names.rs`, as row 76 describes it.

### P3, for the backlog

**2. A key that appears twice inside `params` is accepted in JSON.**
File: `crates/pero-contracts/src/workflow/definition.rs`, lines 49 and 50.
Reference: `spec.md`, R15 (“a key that appears twice fails with ``duplicate field `NAME` ``”) and section 5.3.
`{"format":1,"name":"w","steps":[],"params":{"p":{"type":"string","default":"a"},"p":{"type":"bool","default":true}}}` reads, and the second `p` wins. A field of a file type that appears twice fails as R15 says, also inside a parameter. In YAML the same document fails with the default options of `serde-saphyr` (“duplicate mapping key: p”), so no workflow file is concerned. The derived map of section 5.3 cannot do otherwise: narrow R15 to the fields of the file types, or give `params` a reader. It fits the one decision for all contracts that row d of S12 waits for.

**3. Schema descriptions: line breaks of the source, and one row of section 3 is shortened.**
File: `crates/pero-contracts/src/workflow/definition.rs`, for example lines 54 and 55, and lines 197 and 198.
Reference: `spec.md`, section 4, fourth rule, S6 and the row `defaults.timeout` of section 3.1; concept, “Reliability” (a timeout for every step, required).
(a) 26 of the 70 descriptions of the schema carry the line break of the documentation comment in the middle of a sentence, for example `an extra run is\nskipped.`; a comment written on one line gives a description on one line. (b) The description of `defaults.timeout` ends with “When absent, each sets its own”, and the one of a step's `timeout` with “When absent, `defaults.timeout`”. Neither says that a step or a command without any timeout is rejected, which the table row says. An agent that writes a workflow from the schema does not learn that a timeout is required.

**4. “Kept as it was written” says more than a number keeps.**
File: `crates/pero-contracts/src/workflow/params.rs`, line 42.
Reference: `spec.md`, P4 and D14; `design-review-1.md`, finding 2, second point.
The comment on `ParamValue::Number` repeats the wording of D14. A number is kept by value: `1.50` reads as `1.5`, `1e3` as `1000.0`, and with the default parser options `010` as `10.0`. What holds is the second half of the sentence: `3` and `3.0` stay different values.

## Design review findings seen again in the code

Not counted above: the design was approved with them, and the code follows the interface of section 5 in both.

- **Finding 1 of `design-review-1.md` (R9, Y4).** With the derived readers of section 5.3, `on_overlap: {skip: ~}`, `mode: {replace: ~}`, `type: {bool: ~}` and `on_overlap: !queue` read as the enum value, in JSON `{"on_overlap":{"queue":null}}` too, and `enabled: yes` and `safe_to_restart: on` read as `true`. A number does not read as a variant: `on_overlap: 1` fails with ``unknown variant `1` ``. No later-wave value gets in this way.
- **Finding 2 of `design-review-1.md` (J3).** Seen in both builds. Without `float_roundtrip`, which is the build of `cargo test -p pero-contracts`, a workflow with `default: 902233.9141763181` is written to JSON with that number and reads back with `902233.914176318`, so J3 does not hold for it. With the feature, which the acceptance crate's `jsonschema` turns on for the workspace build, it holds. No test depends on it: see below.

## What was checked

- **`scripts/check.sh`**: exit code 0. The dashboard checks, formatting, the linter with `-D warnings`, the build and the tests pass, all with `--locked`: 79 unit tests of `pero-contracts`, 74 tests of `contracts_workflow`, 92 of `contracts_foundation`. The build prints no “unused” (case 78).
- **The crate alone**: `cargo test -p pero-contracts` passes the same 79 tests. In that build `serde_json` has the features `std` and `alloc`; in the workspace build also `default` and `float_roundtrip`. The lists of test names and results are identical, so no test passes in one build and fails in the other. The only fractions in the unit tests are 0.5, 1.5 and 3.0.
- **The frozen tests**: `git diff --exit-code d7a2007 HEAD -- tests/acceptance/` prints nothing. Against main the branch changes under `tests/acceptance/` the one line of `Cargo.toml` and the twelve files of `tests/contracts_workflow/`, all from commit d7a2007. `Cargo.lock` has not changed since d7a2007.
- **Files (cases 2 and 80)**: commit 5fc34d3 touches `crates/pero-contracts/Cargo.toml`, the six files of `src/workflow/` and `notes.md`. The manifest differs by the one moved line, exactly `serde_json = { workspace = true }`, with no feature. `src/lib.rs`, the base files, `src/state/`, `src/api/`, the root `Cargo.toml`, `clippy.toml` and `CLAUDE.md` are unchanged. The five submodules are private, and `mod.rs` re-exports the 29 items of section 5 and nothing else.
- **The interface (case 81)**: field types, field names, field order, derives and signatures are those of section 5. The ten file types carry `#[serde(deny_unknown_fields)]`. There is no `flatten`, `untagged` or `tag` attribute. `workflow_schema()` is `schemars::schema_for!(Workflow)`, unchanged. Every public item has a documentation comment: `-W missing_docs` and `cargo doc` print nothing.
- **Behaviour**: the statements G1 to S12 against the code, by reading and with probes on the real crate. Case 76 passes. The messages of the error types are the texts of sections 5.1 and 5.2.
- **Later-wave fields**: `LATER_FIELDS` is the table of L1. Each of the ten names is rejected at its place with ``unknown field `NAME` `` as a plain key, a quoted key, an explicit key, through a merge key and as a tagged key, and in JSON. A later-wave name at another place is an unknown field: in a hook or notification command, in `defaults`, `retries`, `check`, `concurrency` and a parameter. Nothing of a later wave is accepted in another form: `Notify` has three fields, the three enums hold only first-version values (`any_success`, `stalled` and `wait` fail with `unknown variant`), no field takes content of any shape, and a parameter value is a scalar. Other spellings (`container`, `memory`, `cpu`, `if`, `catch_up`, `heartbeat`, `version`) are unknown fields. In the schema all ten file types are closed and no property has a later-wave name.
- **Rules of `CLAUDE.md`**: outside the test modules there is no `unwrap`, `expect`, `panic!`, `unsafe`, printing, time, file or network access. The errors are typed, and their messages start in lower case, end without a full stop and name the value. `cargo tree -p pero-contracts -e normal` holds no `tokio`, `jsonschema` or `serde-saphyr` (case 79). The unit tests read text only: no time, no network, no files.
- **No panic (G3)**: 100 000 nested brackets and texts of 5 MB return from both readers, from the name types and from `later_field`.

## Scratch files

All under `target/` of the task worktree, which git ignores:

- `target/code-review-1-011/probe/`, 60 KB: a package with two test files that run the real crate, and the schema it printed.
- `target/code-review-1-011/mutants/`, 450 KB: a copy of `crates/pero-contracts` and `tests/acceptance` for the mutants, restored to the text of the branch.
- `target/check-011-review1.log`, `target/review1-alone.txt`, `target/review1-full.txt`: the output of the check and the two lists of unit test results.

The build output of the two packages, about 2.2 GB over all runs, was removed with `cargo clean` in each. The next `cargo clean` in the worktree removes the rest with `target/`. Nothing was written to the system temp directory, and nothing is left that needs `rm`.
