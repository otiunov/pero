Verdict: approved

# 011-contracts-workflow: code review 2

Reviewed at commit f7631e5, as the local diff between main and the task branch (`git diff main...HEAD`, merge base 5e4c55b, main has no newer commit) in the task worktree. The branch is not pushed and has no pull request, as the rule “push once per task” asks.

The one P2 finding of review 1 is closed: the unit test of case 76 is there, it is the test that row 76 describes, and it fails for each of the four mutants of review 1. No P0, P1 or P2 finding is open and iteration 2 adds no new finding. `scripts/check.sh` is green. The three P3 findings of review 1 stay open for the backlog.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 0 |
| P3 | 3, all from review 1, none new |

## Earlier findings

**Finding 1 of review 1 (P2), the unit test of case 76 is missing: closed.**
`the_ascii_table_of_the_four_name_types`, `crates/pero-contracts/src/workflow/names.rs`, lines 338 to 455, in the test module next to the code (`spec.md`, section 4).

- It is row 76, cell by cell: the codes 0 to 127; for each of the four name types `new` of the character alone and `new` of `a`, or `A` for `VarName` and `SecretName`, followed by the character; the accepted sets are those of the row. `PoolName`: alone `a` to `z` and `0` to `9`, in second place also `_` and `-`. `ParamName`: alone `a` to `z`, in second place also `0` to `9` and `_`. `VarName` and `SecretName`: alone `A` to `Z`, in second place also `0` to `9` and `_`.
- “Exactly” holds: every one of the 128 codes is compared in both places, so a character that is accepted but should not be fails as much as one that is rejected but should not be.
- The expected alphabets are written out in the test as three constants and do not call the checks of the code. The asserted counts, 36 and 38 for `PoolName`, 26 and 37 for the three others, are the sizes of those sets.
- For a rejected text it also asserts `InvalidCharacter` with that character and the position 0 or 1, which is N3 and N4, and for `PoolName` the base rule that N1 names.
- It reads no clock, no file and no network, and uses no `unwrap`.

The developer ran one of the four mutants. All four were run here, and six more: see “The mutants”.

**Findings 2, 3 and 4 of review 1 (P3): open, for the backlog.** `definition.rs` and `params.rs` have not changed since review 1, so the lines are the same. They are listed again below.

## Findings

No P0, P1 or P2 finding.

### P3, for the backlog

Carried over from review 1, unchanged. The numbers are those of review 1.

**2. A key that appears twice inside `params` is accepted in JSON.**
File: `crates/pero-contracts/src/workflow/definition.rs`, lines 49 and 50.
Reference: `spec.md`, R15 and section 5.3.
In JSON a parameter name that appears twice reads, and the second one wins; R15 asks for ``duplicate field `NAME` ``. In YAML the same document fails, so no workflow file is concerned.

**3. Schema descriptions: line breaks of the source, and one row of section 3 is shortened.**
File: `crates/pero-contracts/src/workflow/definition.rs`, for example lines 54 and 55, and lines 197 and 198.
Reference: `spec.md`, section 4, fourth rule, S6 and the row `defaults.timeout` of section 3.1.
26 of the 70 descriptions carry the line break of the documentation comment in the middle of a sentence. The descriptions of `defaults.timeout` and of a step's `timeout` do not say that a step or a command without any timeout is rejected.

**4. “Kept as it was written” says more than a number keeps.**
File: `crates/pero-contracts/src/workflow/params.rs`, line 42.
Reference: `spec.md`, P4 and D14; `design-review-1.md`, finding 2, second point.
A number is kept by value, not by its text: `1.50` reads as `1.5`. What holds is that `3` and `3.0` stay different values.

The two design review findings that review 1 saw again in the code (R9 and Y4; J3 without `float_roundtrip`) are as they were: no code outside the test module of `names.rs` changed.

## The mutants

Each mutant is one changed expression in a scratch copy of the branch at f7631e5, run against the 80 unit tests of `pero-contracts` and the 74 tests of the acceptance target `contracts_workflow`. In every run the new test is the only test that fails: 79 unit tests passed and 1 failed, and the 74 acceptance tests passed. Without the new test all ten mutants pass everything.

The four of review 1, in `check_shape`, line 95 of `names.rs`:

| Mutant | Unit tests | First failed assertion of the new test | Acceptance tests |
| --- | --- | --- | --- |
| A. `$` is admitted after the first character | 79 passed, 1 failed | `ParamName: "a$"`, accepted but expected rejected (line 372) | 74 passed |
| B. `:` and `/` are admitted after the first character | 79 passed, 1 failed | `ParamName: "a/"`, the same; `/` is code 47 and comes before `:` | 74 passed |
| C. Control characters other than the line feed are admitted after the first character | 79 passed, 1 failed | `ParamName: "a\0"`, the same | 74 passed |
| D. Every ASCII punctuation character except `-`, `.` and `=`, and every control character except the line feed, is admitted after the first character | 79 passed, 1 failed | `ParamName: "a\0"`, the same | 74 passed |

The developer's reasoning for B, C and D is right. `check_shape` is shared by three types and the test stops at its first failed assertion, so all four show in `ParamName`, the first of the three that the test runs. Six more mutants show that the other parts of the test catch a fault by themselves:

| Mutant | Unit tests | First failed assertion of the new test | Acceptance tests |
| --- | --- | --- | --- |
| E. `$` is admitted in first place, in `check_shape` | 79 passed, 1 failed | `ParamName: "$" alone` (line 363) | 74 passed |
| F. A pool name admits `~` after the first character, in `check_pool_name` | 79 passed, 1 failed | `PoolName: "a~"` | 74 passed |
| G. The last code, 127, is admitted after the first character | 79 passed, 1 failed | `ParamName: "a\u{7f}"` | 74 passed |
| H. The first code, 0, is admitted after the first character | 79 passed, 1 failed | `ParamName: "a\0"` | 74 passed |
| I. Only variable and secret names admit `$` after the first character, in `check_env_name` | 79 passed, 1 failed | `VarName: "A$"` | 74 passed |
| J. Only secret names admit `$` after the first character, in `check_secret_name` | 79 passed, 1 failed | `SecretName: "A$"` | 74 passed |

## What was checked

- **What changed since review 1**: `git diff 4341baf f7631e5` touches two files. In `names.rs` it is one hunk of 119 added lines inside the test module and no removed line; the rest is `notes.md`. What “Development, iteration 2” says there agrees with what was found here.
- **Cases of kind U**: `test-cases.md` has 81 rows, numbered 1 to 81 without a gap: 74 of kind A, 3 of kind C (77, 78, 79), 3 of kind R (2, 80, 81) and 1 of kind U, which is 76. So case 76 is the only unit test that the test cases give to the developer, as the developer says.
- **`scripts/check.sh`**: exit code 0. The dashboard checks, formatting, the linter with `-D warnings`, the build and the tests pass, all with `--locked`: 80 unit tests of `pero-contracts`, 74 tests of `contracts_workflow`, 92 of `contracts_foundation`. The linter step of that run was answered from the build cache, so formatting and the linter were also run from an empty build on the scratch copy of `pero-contracts` and the acceptance crate, with the lint settings of the workspace: both exit with 0.
- **The crate alone**: `cargo test -p pero-contracts --locked` passes the same 80 tests. In that build `serde_json` has the features `alloc` and `std`; in the workspace build also `default` and `float_roundtrip`. The two lists of test names and results are identical, so no test passes in one build and fails in the other. The new test reads no JSON and has no number with a fraction.
- **The frozen tests**: `git diff --exit-code d7a2007 HEAD -- tests/acceptance/` prints nothing and exits with 0. Against main the branch changes under `tests/acceptance/` the one added line of `Cargo.toml`, `jsonschema = { workspace = true }`, and the twelve files of `tests/contracts_workflow/`, all from commit d7a2007. `Cargo.lock` has not changed since d7a2007.
- **The manifest**: `crates/pero-contracts/Cargo.toml` differs from main by the one moved line. It is exactly `serde_json = { workspace = true }`, under `[dependencies]`, with no feature.
- **Cases 2, 80 and 81, by reading**: the files changed against main are those of section 8. `src/lib.rs`, the base files, `src/state/`, `src/api/`, the root `Cargo.toml`, `clippy.toml` and `CLAUDE.md` are unchanged. The five submodules are private and `mod.rs` re-exports the items of section 5. There is no `flatten`, `untagged` or `tag` attribute, and the ten file types carry `deny_unknown_fields`.
- **Cases 78 and 79**: both commands print 0.
- **Rules of `CLAUDE.md`**: before the test modules, the five files hold no `unwrap`, `expect`, `panic!`, `unsafe`, printing, time, file or network access. The new test is English, waits for nothing and uses no network and no file.

## Scratch files

Under `target/` of the task worktree, which git ignores:

- `target/code-review-2-011/`, 624 KB: the scratch copy of `crates/pero-contracts` and `tests/acceptance` in `mutants/`, restored to the text of f7631e5, the two scripts that write and run the mutants, and the output of each run. The tracked files of the worktree were not changed for the mutants.
- `target/check-011-review2.log`, `target/review2-alone-raw.txt`, `target/review2-alone.txt`, `target/review2-full.txt`: the output of the check and the two lists of unit test results.

The build output of the scratch copy, 891 MB, was removed with `cargo clean` there. The next `cargo clean` in the worktree removes the rest with `target/`.

One file is in the system temp directory and can only be removed with `rm`, or by the system when it clears that directory: `/private/tmp/claude-502/s/192299795534/scratchpad/kinds.txt`, 81 short lines, the count of the cases by kind. It is recorded in `notes.md`.
