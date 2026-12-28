# 016-contracts-api-workflows-daemon: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md` (assumptions A23 to A45, seven questions passed on, one note for the person). No split. No change outside `crates/pero-contracts/src/api/` is specified, and no edit of `CLAUDE.md`.

### How the values were checked

Every value that the specification and the test cases state comes from a throwaway implementation of the whole interface, built on the pinned toolchain (rustc 1.101.0) in a scratch workspace under `target/design-016/`:

- `pero-contracts/`: a copy of the crate from main at `7e5a6b6` with the twelve commands added in `src/api/` (`check.rs`, `workflows.rs`, `daemon.rs`, and the edits of `mod.rs`, `command.rs` and `backend.rs`).
- `probe/tests/statements.rs`: 19 tests, one group for each letter of section 6 of the specification. All pass.
- `probe/tests/extra.rs`: 9 more tests for the values that only the test cases state (the size limit at its border, the two orders with members that must play no part, a backend of one group, odd input, the derives, single optional members, sets and maps). All pass.
- `probe/tests/examples.rs`: prints every text of section 8 and checks that each shown value is valid against the schema of its type and reads back equal. The texts of section 8 were copied into `spec.md` by a script from this output, not typed.
- The frozen acceptance tests of 013, compiled by path against the prototype with nineteen commands (`[[test]] frozen013` in `probe/Cargo.toml`): 83 of 85 pass. The two that fail, cases 90 and 91, read `Cargo.toml` and `CLAUDE.md` two folders above the crate, which the scratch workspace does not have; this task changes neither file.
- The unit tests of the crate, `cargo test -p pero-contracts --lib api::` on the copy: 11 pass and one fails, `api::tests::the_table_holds_the_seven_run_commands_in_order`, the test that section 4 of the specification changes (case 162).

Commands, all with a time limit and offline, run in `target/design-016/`:

```text
timeout 500 cargo test --offline -p probe --test statements
timeout 500 cargo test --offline -p probe --test extra
timeout 500 cargo test --offline -p probe --test examples print_examples -- --nocapture
timeout 500 cargo test --offline -p probe --test frozen013
timeout 500 cargo test --offline -p pero-contracts --lib api::
```

### The frozen acceptance tests of 013

No file under `tests/acceptance/tests/contracts_api/` fixes the number or the list of the commands: case 11 takes the first seven entries of `COMMANDS`, case 12 walks every entry, and case 13 asks for names that this task does not use. So none of them has to change, and the acceptance tests of this task go into a folder of their own (decision D49).

### For the main session

- Board: 111-state-workflows and 131-config-spaces get 016 in “Depends on” (section 11 of the specification, “Board”). Nothing else changes.
- Section 11 of the specification holds notes for 100, 101, 111, 131, 132, 140, 150, 152, 153, 160, 161, 210, 211, 220, 221, 222, 231 and 300.
- `docs/open-questions.md` has one entry marked “For the person”: what `workflow_check` with probes lets a member of a folder-managed space do.

### Leftovers

Nothing was deleted with `rm`. These scratch files stay in place:

- `target/design-016/` in the task worktree: the sources of the prototype, kept for the design review. It is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`. Its own build output was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/` in the system temp directory: the three parts of the specification (`spec016-a.md`, `spec016-b.md`, `spec016-c.md`), the output of the prototype (`examples.txt`, `examples2.txt`, `examples3.txt`, `schemas.txt`) and the script that rendered `spec.md` (`tools/render016.py`).

## Design review, iteration 1

Written: `design-review-1.md`. Verdict: changes requested, with one P2 finding (the rules of the reload when files and workflow names are not one to one) and twelve P3 findings.

The review changed no tracked file other than this one and built nothing in the source tree. It ran the designer’s prototype in `target/design-016/` and added one test file to it.

### Leftovers

Nothing was deleted with `rm`. The build output of the prototype, which the review created again by running it, was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`; the sources of the prototype are as the designer left them. These scratch files stay in place:

- `target/design-016/probe/tests/review1.rs` in the task worktree: the probe of the review, inside the designer’s scratch folder. It is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016/` in the system temp directory: `stable.rs` and its binary `stable`, the probe of the sort order.
- `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016-proto.log` in the system temp directory: the output of the prototype’s tests.
