Verdict: changes requested

# 010-contracts-foundation: code review 1

Reviewed at commit d370a9b, as the local diff between main and the task branch (`git diff main...HEAD`, merge base 7c05490) in the task worktree. The branch is not pushed and has no pull request, as the rule “push once per task” asks.

One P2 finding is open: the three unit tests that `test-cases.md` gives to the developer (cases 70, 71 and 72) are missing. The code itself does what the specification says; no P0 or P1 finding. Five P3 findings are listed for the backlog.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 1 |
| P3 | 5 |

## Earlier findings

None: this is iteration 1.

## Findings

### P2

**1. The unit tests of cases 70, 71 and 72 are missing.**
File: `crates/pero-contracts/src/clock.rs`, the test module from line 230.
Reference: `test-cases.md`, cases 70, 71 and 72 (kind U, “unit test next to the code, written by the developer”) and the coverage row “M1 to M8”; `spec.md`, statement M5.
No test polls three sleeps with a waker each (70), no test polls one sleep with a second waker (71), and no test sets the time to one millisecond before the deadline (72; the test at line 279 has only its 9 second step). So three parts of M5 are guarded by no test at all, in the clock that the tests of every later crate stand on.

Shown with three mutants of `clock.rs`, each run against the 45 unit tests and the 92 acceptance tests in a scratch copy of the branch:

| Mutant | Unit tests | Acceptance tests | Cases 70 to 72, written as a probe |
| --- | --- | --- | --- |
| A. Line 208 keeps the waker of the first poll instead of the last | 45 passed | 92 passed | fails |
| B. `set` wakes only one of the sleeps that are due (lines 108 to 114) | 45 passed | 92 passed | fails |
| C. `set` wakes a sleep one millisecond early (line 112) | 45 passed | 92 passed | fails |

The code as it is passes the three cases, so only the tests are to add: three unit tests in `clock.rs`, as the rows 70, 71 and 72 describe them.

### P3, for the backlog

**2. A sleep that is due when it is created completes even if the time goes back before its first poll.**
File: `crates/pero-contracts/src/clock.rs`, lines 165 to 167 and 201 to 203; pinned by the test at line 310.
Reference: `spec.md`, M4 and C1 against M6; `design-review-2.md`, finding 9, which is open.
Such a sleep is never registered and its poll returns `Ready`, also when `now()` is before its deadline at that poll, where M4 read alone asks for `Pending`. The specification contradicts itself at this point and the code took the side of M6; the choice is written only in `notes.md`. Put it into M4 and M6 at the next contracts change.

**3. `wait_for_pending` collects one waker for every poll and never drops them.**
File: `crates/pero-contracts/src/clock.rs`, lines 143 to 154.
Reference: `spec.md`, M7; quality.
Every poll that returns `Pending` pushes a waker, and a dropped future leaves its wakers behind: 1000 polls of one future leave 1000 wakers, and the next sleep wakes the same task 1000 times. Keep one waker for each waiting future, or skip a waker that `will_wake` the one already kept.

**4. An interval is also read from a JSON array.**
File: `crates/pero-contracts/src/time.rs`, lines 464 to 477.
Reference: `spec.md`, I3, I4 and G5 (`"type": "object"`); `CLAUDE.md`, “Serialization”.
The derived reader accepts `["2026-12-09T03:00:00Z","2026-12-10T03:00:00Z"]` as an interval, which the published schema rejects. Every derived struct of 011 to 013 will do the same, so it needs one decision for all contracts, not a fix here.

**5. The helpers of all base types live in `time.rs`.**
File: `crates/pero-contracts/src/time.rs`, lines 25 to 84; used from `hash.rs` line 12 and `ids.rs` line 11.
Reference: `spec.md`, section 4 (the file table).
`deserialize_text`, `string_schema` and `has_shape` are not about time, and `hash.rs` depends on the time module only for them. Section 4 fixes the list of files, so a private module of their own needs a line in the specification first.

**6. How YAML scalars reach the base types: a note for 011 and 100, not a defect of this code.**
File: `crates/pero-contracts/src/format.rs`, line 83 (`deserialize_u32`); `crates/pero-contracts/src/time.rs`, line 59 (`deserialize_str`).
Reference: `spec.md`, F5, G2 and N1; `design-review-1.md`, finding 7, which is open.
With `serde-saphyr` 3.2 and default options: `format: 0x1`, `format: 0o1` and `format: +1` read as version 1, and `format: 1_0` as version 10. `name: null` and `name: ~` are rejected, although `null` is a valid name by N1; quoted it reads. Inside `#[serde(flatten)]` a name made of digits (`name: 123`) fails with “invalid type: integer”, because the buffered scalar is a number; without `flatten`, `name: 123`, `name: true` and the key `1:` read as names.

## What was checked

- **`scripts/check.sh`**: passes, exit 0. Dashboard checks, formatting, clippy and build are clean; 45 unit tests and 92 acceptance tests pass; the output has no warning.
- **Frozen acceptance tests**: `git diff --exit-code ac3f6d1 HEAD -- tests/acceptance/` shows nothing. Compared with main the branch changes `tests/acceptance/Cargo.toml` and adds the files of `tests/acceptance/tests/contracts_foundation/`, all from commit ac3f6d1.
- **Section 3, compared by a script, not by eye**: `CLAUDE.md` is the file of the merge base with the block of section 3.1 before `## Process`, one empty line before and after, and nothing else changed. The root `Cargo.toml` keeps `[workspace]` and `[workspace.package]` and ends with the text of section 3.2. `clippy.toml` is the text of section 3.3.
- **Files touched (section 8, case 85)**: only `crates/pero-contracts/**`, `CLAUDE.md`, the root `Cargo.toml`, `clippy.toml`, `Cargo.lock`, `docs/open-questions.md`, the task folder and the frozen acceptance files. No other crate gained code or a dependency.
- **`Cargo.lock`**: 58 packages from the registry, every one reachable from `pero-contracts` or `pero-acceptance`; no Tokio. The normal dependencies of `pero-contracts` resolve to 30 crates, as section 7 says. `cargo build --workspace --locked` prints no line with “unused”.
- **Section 4 and 7 (case 2)**: `src/lib.rs` ends with the module list and the re-exports of K4, word for word, and has no other code; its documentation states K1, K2 and K3. Each placeholder is one documentation comment that names its task. The manifest ends with the two sections of section 7.
- **Section 5**: every type, derive list, `const`, signature and trait implementation is there, and nothing public is added. The 15 error messages equal those of the specification, compared by a script.
- **Section 6, statement by statement**: G1 to G5, F1 to F5, N1 to N4, R1 to R5, H1 to H3, T1 to T11, D1 to D5, I1 to I4, C1 to C3 and M1 to M8 hold, with the one corner of finding 2. No arithmetic can overflow and nothing is indexed, so G4 holds: the digits are checked before they are used, and the differences stay inside the range of T1.
- **Rules of `CLAUDE.md`**: no `unwrap`, `expect` or `panic` outside tests (the fallbacks that cannot be reached return a value); typed errors, not `#[non_exhaustive]`; no `unsafe`, no `target_os`; no system time, no sleep, no print; the crate does no input or output and does not depend on Tokio; `Interval` rejects unknown fields. Unit tests use no real time, no network and no files.
- **Push once and cleanup**: nothing in the change tells a role to push, to open a pull request or to run `rm`. `notes.md` says that the developer did not push.

Probes, in a scratch copy of the branch (see “Scratch files”):

- The schemas of the nine types, alone and inside another struct: the keywords of G5 and nothing else; `Interval` goes to `$defs`, the others are inlined, and a map with `StepId` keys gets `patternProperties` with the name pattern.
- A waker that calls `now()`, `pending_sleeps()` and `sleep()` from inside `wake` does not deadlock: wakers are called after the lock is released.
- `HashMap` lookups by `&str` work for a name and a run id, so `Hash` agrees with `Borrow<str>`.
- Edges: 5000 leading zeros in a duration; `0000-02-29` and `9999-12-31T23:59:59.999Z` are out of range; `jiff` values one nanosecond before 1970, at `MAX` plus 999 999 nanoseconds and at `MAX` plus one millisecond; JSON from a reader, with escapes, and through `serde_json::Value`.

Not findings:

- main has a “Cleanup” section at the end of `CLAUDE.md` that the branch does not have. The publish step merges main; the block of this task sits before `## Process` and does not touch it.
- `RunId::start()` parses the text again on every call. The id holds only its text so that `Hash`, `Eq` and `Ord` agree with `str`; the cost is small.

## Scratch files

`target/code-review-1/` in the task worktree, 1.1 MB: the output of `scripts/check.sh`, two scripts, the output of `cargo metadata`, and `ws`, an export of the branch with one probe test file. Its build output was removed with `cargo clean`. `target/` is ignored by git, so nothing is in the source tree. It is not a leftover: the next `cargo clean` in the worktree removes it.
