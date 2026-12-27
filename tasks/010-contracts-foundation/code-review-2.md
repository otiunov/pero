Verdict: approved

# 010-contracts-foundation: code review 2

Reviewed at commit ec15911, as the local diff between main and the task branch (`git diff main...HEAD`, merge base 7c05490) in the task worktree, and `git diff 74692fd ec15911` for what iteration 2 changed. Nothing was fetched and nothing was pushed.

The one P2 finding of review 1 is closed: the unit tests of cases 70, 71 and 72 are there, and each of the three mutants of review 1 now fails exactly the test of its case. Iteration 2 changed no code outside the test module of `clock.rs`. No P0, P1 or P2 finding is open. Seven P3 findings are listed for the backlog: five from review 1, unchanged, and two new ones.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 0 |
| P3 | 7 |

## Earlier findings

| # | Level | State | How it was checked |
| --- | --- | --- | --- |
| 1 | P2 | Closed | See below |
| 2 to 6 | P3 | Open, for the backlog | The code they point at did not change; they are listed again under “Findings” |

**1. The unit tests of cases 70, 71 and 72 are missing: closed.**
File: `crates/pero-contracts/src/clock.rs`, lines 295 to 349.
Reference: `test-cases.md`, cases 70, 71 and 72; `spec.md`, M5.
`every_sleep_that_is_due_is_woken` (line 297) is row 70, `the_waker_of_the_last_poll_is_woken` (line 317) is row 71 and `a_sleep_is_not_woken_before_its_deadline` (line 332) is row 72: start, action and expected result of each row are in the test. The mutants were written again for this review and run in a scratch copy of the branch with `cargo test -p pero-contracts --lib clock`, 11 tests:

| Mutant of `clock.rs` | Tests that fail |
| --- | --- |
| A. `poll` keeps the waker of the first poll (line 208) | `the_waker_of_the_last_poll_is_woken` |
| B. `set` wakes only the first of the sleeps that are due (line 113) | `every_sleep_that_is_due_is_woken` |
| B2. `set` wakes only the last of them | `every_sleep_that_is_due_is_woken` |
| C. `set` wakes a sleep one millisecond early (line 112) | `a_sleep_is_not_woken_before_its_deadline` |
| C2. `set` wakes a sleep only after its deadline, `<` for `<=` | 5 tests, the three new ones among them |
| D. `set` wakes every polled sleep, whatever its deadline | `a_sleep_is_not_woken_before_its_deadline` and the test at line 279 |

A, B and C are the mutants of review 1. Before iteration 2 they passed all tests; now each fails the one test written for its case, so the three tests are not copies of one another.

## Findings

### P3, for the backlog

Findings 2 to 6 are those of `code-review-1.md`, where the full text is. The lines are the same, because no code outside the test module changed.

**2. A sleep that is due when it is created completes even if the time goes back before its first poll.**
File: `crates/pero-contracts/src/clock.rs`, lines 165 to 167 and 201 to 203; pinned by the test at line 366.
Reference: `spec.md`, M4 and C1 against M6; `design-review-2.md`, finding 9.
The specification contradicts itself here and the code took the side of M6. Put the choice into M4 and M6 at the next contracts change.

**3. `wait_for_pending` collects one waker for every poll and never drops them.**
File: `crates/pero-contracts/src/clock.rs`, lines 143 to 154.
Reference: `spec.md`, M7; quality.
Keep one waker for each waiting future, or skip a waker that `will_wake` the one already kept.

**4. An interval is also read from a JSON array.**
File: `crates/pero-contracts/src/time.rs`, lines 464 to 477.
Reference: `spec.md`, I3, I4 and G5; `CLAUDE.md`, “Serialization”.
The derived reader accepts what the published schema rejects. It needs one decision for all contracts of 011 to 013.

**5. The helpers of all base types live in `time.rs`.**
File: `crates/pero-contracts/src/time.rs`, lines 25 to 84.
Reference: `spec.md`, section 4.
A private module of their own needs a line in the specification first.

**6. How YAML scalars reach the base types: a note for 011 and 100.**
File: `crates/pero-contracts/src/format.rs`, line 83; `crates/pero-contracts/src/time.rs`, line 59.
Reference: `spec.md`, F5, G2 and N1; `design-review-1.md`, finding 7.
From YAML, `0x1`, `+1` and `1_0` read as format versions, and `name: null` is rejected although `null` is a valid name. Not checked again in this review.

New in this review:

**7. A waker is dropped while the clock is locked.**
File: `crates/pero-contracts/src/clock.rs`, lines 208, 212 and 224.
Reference: `spec.md`, M5 and G4; the comment at line 117, “a waker may call back into the clock”, which the code follows for `wake` only.
A second poll replaces the stored waker, and a sleep that completes or is dropped removes its entry, all under the lock, so the old waker is dropped there. A waker whose `Drop` calls the clock then never returns: in a probe with such a waker the three paths hang, and the control, a waker that calls the clock from `wake`, passes. I found no way to reach this with a task waker of an ordinary runtime, and did not test it against Tokio, which this crate does not depend on; so it is a point of robustness. Move the old waker out and drop it after the lock is released.

**8. Two things that `set` does are guarded by no test.**
File: `crates/pero-contracts/src/clock.rs`, lines 107 and 113; `test-cases.md`, cases 59 to 72.
Reference: `spec.md`, M5 and M7.
Two mutants pass all 48 unit tests and all 92 acceptance tests. In the first, `set` forgets the waker of a sleep once it has woken it; that breaks M5 for a sleep that was woken, was not polled, and whose deadline is reached again after the time went back. In the second, `set` no longer wakes `wait_for_pending`; that breaks “completes once `pending_sleeps() >= n`” of M7 when the time goes back and a sleep becomes pending again. No row of `test-cases.md` asks for either, so this is not a miss of the developer: add two cases at the next contracts change.

## What was checked

- **`scripts/check.sh`**: passes, exit 0. Dashboard checks, formatting, clippy and build are clean; 48 unit tests in `pero-contracts` and 92 acceptance tests pass; the output has no line with “warning”.
- **Frozen acceptance tests**: `git diff --exit-code ac3f6d1 HEAD -- tests/acceptance/` shows nothing. Compared with main the branch changes `tests/acceptance/Cargo.toml` and adds the 13 files of `tests/acceptance/tests/contracts_foundation/`, and ac3f6d1 is the only commit of the branch that touches the folder.
- **What iteration 2 changed**: 56 added lines in `crates/pero-contracts/src/clock.rs`, one hunk, all inside `mod tests`, and 15 lines in `notes.md`. No line outside tests, no manifest, no `Cargo.lock`.
- **The new tests against the rules**: no real time, no sleep, no network, no file; futures are polled by hand with a counting waker. `unwrap` appears only inside the test module. The tests assert a little more than their rows: exactly one wake where the row says “was woken”, and in case 71 that waker 1 is not woken. Both hold for the code and agree with the contract of `Future::poll`, so they are not findings.
- **`notes.md`, “Development, iteration 2”**: agrees with the diff. The count of 48 unit tests is right, and its three mutant results are the ones I got.
- **Cases of kind R, run again by script at ec15911**: `CLAUDE.md` is the file of the merge base plus the block of section 3.1 before `## Process`; the root `Cargo.toml` ends with the text of section 3.2 and its head is unchanged; `clippy.toml` is the text of section 3.3; `src/lib.rs` ends with the module list and the re-exports of K4 and has no other code; the manifest ends with the two sections of section 7; the 15 error messages equal those of section 5.
- **Files touched (section 8)**: `crates/pero-contracts/**`, `CLAUDE.md`, the root `Cargo.toml`, `clippy.toml`, `Cargo.lock`, `docs/open-questions.md`, the task folder and the frozen acceptance files. Nothing else.
- **The code outside tests, read again in full** against section 6: `format.rs`, `ids.rs`, `hash.rs`, `time.rs` and `clock.rs`. Nothing beyond the P3 findings above. A search of the code outside tests finds no `unwrap()`, `expect(`, panic macro, `unsafe`, `target_os`, system time, sleep, print, `#[allow`, `#[non_exhaustive]` or `anyhow`.
- **`cargo build --workspace --locked`**: no line with “unused”.
- **More mutants of `clock.rs`**, against unit and acceptance tests: creating a sleep does not wake `wait_for_pending`; a dropped sleep stays in the set; a completed sleep stays in the set. Each fails a unit test and an acceptance test. A sleep that is due at its creation and is registered like any other fails only the unit test at line 366, which is the corner of finding 2.

Not findings:

- main has a “Cleanup” section at the end of `CLAUDE.md` that the branch does not have. The publish step merges main.
- `code-review-1.md` says that the branch is not pushed. More exactly: the local remote-tracking ref `origin/task/010-contracts-foundation` stands at 438cbbb, the design commit, and is an ancestor of the head; the eight commits since then, all of the acceptance tests, the development and the reviews, are local only. This was read from the local refs, without a fetch.

## Scratch files

`target/code-review-2/` in the task worktree, 448 KB: the output of `scripts/check.sh`, two mutant scripts with their output, the output of the comparison script of review 1, and `ws`, an export of the branch at ec15911 with one probe test file, `crates/pero-contracts/tests/probe.rs`. The build output of `ws` was removed with `cargo clean`. `target/` is ignored by git, so nothing is in the source tree. It is not a leftover: the next `cargo clean` in the worktree removes it.
