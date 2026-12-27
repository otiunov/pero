Verdict: approved

# 012-contracts-state: code review 2

Reviewed at commit de67332: first that the P1 and the P2 finding of `code-review-1.md` are closed, then what changed since that review, `git diff 6a0d851 de67332` (`file.rs`, one unit test each in `run.rs` and `step.rs`, and `notes.md`), then the whole change of the branch as the local diff `git diff main...HEAD`. main is at 5e4c55b, which is still the merge base. Read against `spec.md` (statements F7, F8, F13 and F15, decision S3, section 8), `test-cases.md` and `CLAUDE.md`.

No P0, P1 or P2 finding is open. Both blocking findings of review 1 are closed, and this review adds no finding. The four P3 findings of review 1 stay in the backlog; none has become worse. `scripts/check.sh` is green.

## What was run

- `scripts/check.sh` in the worktree: exit 0. 89 unit tests in `pero-contracts` (41 of them in `state`), the 50 acceptance tests of `contracts_state`, the 92 of `contracts_foundation`; formatting, the linter and the dashboard checks pass.
- `cargo test -p pero-contracts --locked`: 89 pass. The 41 tests of `state` are the same names with the same results as in the full check. `cargo tree -e features -i serde_json` gives `serde_json` the features `std` and `alloc` in both builds and no other.
- The same tests with `--features serde_json/float_roundtrip`: the 89 unit tests, the 50 and the 92 acceptance tests pass. This is the build that matters next: the branch of 011 adds `jsonschema` 0.67 to the `[dev-dependencies]` of the acceptance crate, and `jsonschema` turns on `serde_json/float_roundtrip`, so after 011 is merged the test build of the workspace has the feature and `cargo test -p pero-contracts` does not. No test passes in one build and fails in the other.
- `git diff --exit-code 8b3f2f8 HEAD -- tests/acceptance/`: no difference. The branch adds the twelve files of `tests/acceptance/tests/contracts_state/` and changes no other file under `tests/acceptance/`.
- `git diff --exit-code 8b3f2f8 HEAD -- Cargo.lock`: no difference; `Cargo.lock` equals that of main.
- `crates/pero-contracts/Cargo.toml`: line 17 is `serde_json = { workspace = true }`, under `[dependencies]`, after `serde` and before `sha2`, with no feature; nothing else differs from main. `git diff HEAD task/011-contracts-workflow -- crates/pero-contracts/Cargo.toml` shows nothing: the two files are byte-identical.
- My own probes, in the scratch package of review 1, through the public interface only. Their results are in the sections below.

## The findings of review 1

### 1. A newer format is reported for bytes that are not a JSON document (P1): closed

`crates/pero-contracts/src/state/file.rs`, lines 55 to 83 and 86 to 119. `from_json` now follows the order of F7. The first pass returns its error as `Invalid`, then the check for bytes after the document, then a missing `format`; only after that is the version compared with `FORMAT`. The reader of the version no longer writes into a slot that outlives an error: it returns the version when the whole object was read. The documentation comment, the comments inside the function and the first bullet of “What the reviewer should know” in `notes.md` are corrected.

I did not take the new unit test as proof. Measured with `ActiveRunMarker::from_json`:

| Input | F7 and F8 say | Review 1 | Now |
| --- | --- | --- | --- |
| `{"format":2} x` | `Invalid` | `Unsupported` | `Invalid`: trailing characters |
| `{"format":2}{"format":1}` | `Invalid` | `Unsupported` | `Invalid`: trailing characters |
| `{"format":2` | `Invalid` | `Unsupported` | `Invalid`: EOF while parsing an object |
| `{"format":2,"space":"te` | `Invalid` | `Unsupported` | `Invalid`: EOF while parsing a string |
| `{"format":2,"x":nope}` | `Invalid` | `Unsupported` | `Invalid`: expected ident |
| `{"format":2,"x":[1,2}` | `Invalid` | `Unsupported` | `Invalid` |
| `{"x":nope,"format":2}` | `Invalid` | `Invalid` | `Invalid` |
| `{"format":1} x` | `Invalid` | `Invalid` | `Invalid` |

Fifty-three more inputs, each with format 2, give `Invalid`: bytes after the document (`}`, `]`, `,`, `null`, a comment, a NUL byte, a byte order mark, the bytes `FF FE`); a document that ends early (inside a string, after a backslash, 100 000 `[` with none or with 99 999 `]`); a member that is not JSON (a trailing comma, a missing colon or value, `01`, `+1`, `1.`, `NaN`, `True`, a string in single quotes, a name without quotes, a bad escape, a raw tab, line feed or NUL inside a string, brackets closed by the wrong kind); and a byte order mark, a vertical tab, a form feed or a no-break space before the document.

**One small change in every example.** Each of the 29 documents of section 7, with `format` set to 2, changed in one place, for every place: cut off there, one byte removed, one of 20 bytes inserted or put in place of the byte, two neighbours swapped. That is 368 199 inputs. The reference was a plain JSON reader, `serde_json::Value`: `Invalid` when the bytes are not one JSON object with a format version in `format`, `Unsupported` when they are.

| The reference says | `from_json` returns | Inputs |
| --- | --- | --- |
| Not one JSON document with a format version | `Invalid` | 159 346 |
| One JSON document of a newer format | `Unsupported` | 199 516 |
| Not one JSON document | `Unsupported` | 9 337 |

The 9 337 inputs of the last row are all the same case: a byte that is not UTF-8 inside the string value of a skipped member. That is finding 3 of review 1, which is in the backlog; nothing else differs. The same changes on the examples with format 1, 368 228 inputs, differ from the reference nowhere, and against the strict read alone `from_json` never accepts what the strict read rejects, never gives another value, and rejects what the strict read accepts only for the 125 inputs where the change made the version newer.

**The other direction.** The new order must not turn a whole document of a newer format into `Invalid`. Each of these gives `Unsupported`: `{"format":2}`; format 2, 3 and 4294967295 in every one of the 29 examples; `format` as the last member; white space, tabs and carriage returns around and between the tokens; 100 000 nested lists, 100 000 nested objects, and the same before the member `format`; `1e400`, `-1e-400`, a number of 100 000 digits; an escaped NUL and an escaped surrogate pair in a string; an empty member name; a member name of 1 000 000 bytes; a skipped member twice; `"Format"`, `"FORMAT"` and `"format "` next to the real member; the name written with an escape, `"\u0066ormat"`.

**A missing or wrongly typed `format`.** Each of these gives `Invalid`, alone, with the other members of E5, and as the last member: `"2"`, `2.0`, `2e0`, `20e-1`, `[2]`, `{"v":2}`, `true`, `false`, `null`, `0`, `-0`, `-1`, `4294967296`, 18446744073709551615, 18446744073709551616, `1e400`, `1.5`, `""`, `[]`, `{}`. So do `{}`, an object with every member but `format`, `"Format"`, `"FORMAT"`, `"format "`, a `format` one level down, `[{"format":2}]`, `[2]`, `2`, and a name with a Cyrillic letter in place of the `a`.

**The member `format` twice.** As `notes.md` says and F15 allows: the first one decides step 2 (`{"format":2,"format":1}` is `Unsupported`), a second one that is no format version fails step 1, and a readable first one fails the strict read as a duplicate member. No such document is read successfully.

**Parsed twice, and what it costs.** A document is read twice: once by the reader of the version, which skips every other member, and once strictly. Iteration 2 did not add this. The first pass of iteration 1 also read to the end of the document unless it failed, so the fix costs nothing. Measured in a release build of the scratch package, the best of five runs:

| Document | Size | Strict read alone | First pass alone |
| --- | --- | --- | --- |
| Step state, 3 attempts, 200 variables | 14 KB | 0.07 ms | 0.02 ms |
| Step state, 1 000 attempts | 350 KB | 0.9 ms | 0.4 ms |
| Run context, 100 000 parameters and 100 000 variables | 19 MB | 55 ms | 15 ms |

The first pass adds a quarter to a half of the time of the strict read; times under a millisecond are noisy. It allocates once, 8 bytes, whatever the size of the document, where the strict read of the 19 MB document allocates 1.1 million times. This is the reader that the developer note of section 8 describes, and decision S3 asks for the version to be read before the content. No finding.

### 2. The unit test of case 25 is missing (P2): closed

`crates/pero-contracts/src/state/run.rs`, lines 279 to 291: `a_key_that_occurs_twice_in_a_map_keeps_the_last_value` reads a `RunContext` with `"params":{"a":1,"a":2}` and `"vars":{"X":"1","X":"2"}` through `from_json` and expects one entry each, `a` → 2 and `X` → `"2"`. `crates/pero-contracts/src/state/step.rs`, lines 312 to 320, does the same for `env`, which F13 names and case 25 does not. Both tests assert first that the text they replace is there.

The document of the first test is the test module’s own context in the layout of `to_json`, not the text of C3: it differs from C3 in `started_by` and in the white space. The two members that case 25 changes are exactly those of the case, and for F13 the rest does not matter. Not a finding.

Every case of kind U has its unit test: case 25 is the only one. `test-cases.md` has 57 cases: 50 of kind A, 1 of kind U, 1 of kind C and 5 of kind R.

## Findings

None at any level in this iteration.

## P3, the backlog of review 1

Unchanged, and none has become worse. They are not raised again; the numbers are those of `code-review-1.md`.

- 3. Bytes that are not UTF-8 inside a skipped string of a newer document give `Unsupported`. Measured again: the same result as in review 1. One note for whoever takes it: the documentation comment of `from_json` now says “as long as the whole file is JSON” (`file.rs`, lines 53 and 54), and this case is where that sentence does not hold. A lone surrogate escape in a skipped string, `{"format":2,"x":"\ud800"}`, has the same root: `Unsupported`, while `serde_json` refuses that string wherever it builds it, also as a member name.
- 4. The errors of three enums name a private type.
- 5. Comments on variants state rules of the life cycle.
- 6. Nothing keeps the public enum and its private copy in step.

## Answers for the main session

- **Both blocking findings are closed**, by behaviour that I measured and not only by the new tests.
- **The frozen acceptance tests are unchanged** since 8b3f2f8, and so is `Cargo.lock`.
- **The `serde_json` line** is `serde_json = { workspace = true }` under `[dependencies]` with no feature, and the manifest is byte-identical with the one on the branch of 011.
- **The two builds agree.** Today the full check and `cargo test -p pero-contracts` have the same features of `serde_json`. After 011 is merged they will differ in `float_roundtrip`; every unit test and every acceptance test of this task passes with and without it.
- **Where iteration 2 worked.** The developer’s commit de67332 touches `file.rs`, `run.rs` and `step.rs` in `crates/pero-contracts/src/state/` and `notes.md`, and nothing else. Outside `tasks/` and `docs/open-questions.md` the branch still changes only `crates/pero-contracts/src/state/**`, the acceptance tests of this task and the one line of the manifest.
- **The rules of the code.** Outside the test modules the folder has no `unwrap`, `expect`, `panic`, `unsafe`, printing, time, file or network use, and no `allow`. No probe input, about 740 000 of them, made `from_json` panic or overflow the stack.
- This was iteration 2 of at most 5.

## The cases of kind R

| Case | Result at de67332 |
| --- | --- |
| 3 | Holds. `src/state/mod.rs` is unchanged since review 1: the 30 names of section 5 are re-exported, the seven submodules are private, `src/lib.rs` equals main |
| 52 | Holds. `to_json` maps a failure of `serde_json` to `WriteError::Json` with `KIND` and the cause. `from_json` and `to_json` have no `unwrap`, `expect` or `panic` |
| 53 | Holds, with finding 5 of review 1. Iteration 2 changed no documentation comment of a type |
| 55 | Holds |
| 56 | Holds |

## Scratch files

All under `target/review-012/` in this worktree, which git ignores. New in this iteration: `check-2.log`, `contracts-alone.log`, `iter2.log`, `iter2_cost.log`, `state-tests-check.txt`, `state-tests-alone.txt`, and in the package `probe/` the files `tests/iter2.rs` and `tests/iter2_cost.rs`. The build output of the package was removed with `cargo clean` inside the folder. Nothing needs `rm`: `cargo clean` at the root of the worktree removes `target/` with the folder.
