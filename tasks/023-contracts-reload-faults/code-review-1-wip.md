# 023-contracts-reload-faults: code review 1, work in progress

This file is no review and carries no verdict. The person paused the loop while code review 1 was under way; the main session asked for the state to be saved. `code-review-1.md` does not exist yet. When the review is resumed, this file becomes `code-review-1.md` (step 5 of “Next steps”).

Reviewed so far: the branch `task/023-contracts-reload-faults` at eee9508, as the local diff `git diff origin/main...HEAD`, merge base 29ab853, main 18f3b9d. `spec.md`, `test-cases.md` and the section of `docs/open-questions.md` are unchanged since the approved design (3f877b0).

## State at the pause

- The tree is clean: `git status --porcelain` prints nothing, and `git diff --exit-code HEAD -- crates tasks/016-contracts-api-workflows-daemon docs` ends with 0.
- No process of mine is running. `pgrep -fl '023-contracts-reload-faults'` and `pgrep -fl 'target/debug/pero|pero daemon|pero wrapper'` found nothing. Nothing was killed.
- No command hit its time limit.
- One probe edited tracked files and put them back: for the schema comparison, `crates/pero-contracts/src/api/daemon.rs` and `crates/pero-contracts/src/api/mod.rs` were replaced by their text of 29ab853 for one build and then written back from `HEAD`, with their modification dates restored (`touch -r`). Both have the sha256 they had before, and git sees no change. No file of 016 and no other file was edited.

## What was checked, with the result

Every script is mine, written from the specification or from the text of 016 at the head; the developer's `target/dev1-023/apply.py` was not used. Outputs are under `target/cr1-023/`.

| What | How | Result |
| --- | --- | --- |
| The texts of sections 4 to 6 in their places (Z1 to Z4, Z6; cases 1 to 13) | `compare.py`: takes every “Old” and “New” block out of `spec.md`, applies them to the four files of 29ab853, each old text required exactly once, and compares with the head | 141 checks, 0 problems. The four files built this way are byte for byte those of the head (159 965, 78 754, 13 804 and 16 317 bytes), so nothing else in them changed. Each new text stands exactly once; each old text is gone as whole lines. Two old texts stay as part of the new by the specification: RR3 (the old point is the first line of the new) and RR1 (the old sentence is the start of the new line). RM1 and RM3 are line 5 of their files, RM2 follows the `AccessLevel` sentence, each with an empty line before and after. The six comments stand inside the code block of section 5.6 and, in `daemon.rs`, directly above the attributes, the value or the member. RD1 has 14 and 7 lines, between the points on `daemon_status` and `secret_names` |
| The four files between 29ab853 and main 18f3b9d | `git diff --stat 29ab853 18f3b9d` on them | No difference, so “differs from main in nothing else” holds for main as it is now |
| Comments only (Z5; case 14) | `strip.py`: a small lexer of Rust (line and nested block comments, strings, raw strings, byte strings, character literals, lifetimes) removes every comment; a self-test shows that it sees a changed string, attribute, member type and a comment line turned into code | Without comments `daemon.rs` has 7 369 bytes and `mod.rs` 1 791 bytes at the base and at the head, byte for byte the same (`cmp`). Every one of the 16 + 9 and 17 + 14 changed lines is a `///` or `//!` line that starts in code, in the first column or after four spaces |
| Kind C cases 30 to 35 | As typed in `test-cases.md`; output in `cases.txt` | All as expected: nine file names; no output for `tests/acceptance`; case 32 prints nothing and 16/9, 17/14; case 33 prints nothing, 6 and 6, 3; case 34 gives 35/19 and 2/0; case 35 prints nothing. Hunks: 17 with `-U0` and 8 by default for the specification of 016, 6 for `daemon.rs` |
| Kind C case 36, `scripts/check.sh` on the clean tree at eee9508 | `timeout 5400 scripts/check.sh`, output in `check.txt` | Exit code 0, “all checks passed”. 59 test results, 2 602 passed, 0 failed, 0 ignored; `contracts_api` 85, `contracts_api_workflows_daemon` 64. It took 32 seconds: the formatting, the linter and the build were fresh in cargo's cache from the developer's run on the same sources; the tests ran |
| `cargo doc -p pero-contracts --no-deps --locked` | `doc.txt`; again with `RUSTDOCFLAGS="-D warnings"`, which makes rustdoc run on the crate (`doc-deny.txt`) | Both exit 0, no warning |
| Linux lint of the workspace | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.txt`) | Exit 0, no warning; fresh from the cache |
| The changed crate from a build of my own | `--target-dir target/cr1-023/tgt`: `cargo clippy -p pero-contracts --all-targets --locked -- -D warnings` for macOS and for `x86_64-unknown-linux-gnu`, and `cargo test -p pero-contracts --locked` | All three exit 0. The crate was checked and compiled anew; 161 unit tests pass, no doc test exists |
| Z14, the example of section 7 | `probe/`, a scratch program with a path dependency on the crate at the head and the versions of the workspace lock file; it builds the four entries by hand | All hold: the example is `to_string_pretty` of `DaemonReloadResponse::new` of the entries in the order of section 7 and in the opposite order; it reads back equal; it is valid against `schema_for!(DaemonReloadResponse)`, and is not with an unknown member or a fourth outcome; `decode_response` reads what `encode_response` writes |
| Z15, the schemas (case 26) | The probe wrote the request and answer schema of the 19 commands and the workflow format at the head and at 29ab853; `schemas.py` compares | 39 documents, 2 differ (`daemon_reload` request and answer), in exactly six `description` values. Old and new texts are the comments of section 5.1, with the sizes of section 10: 174→333, 41→82, 158→309, 162→206, 100→301, 172→210 bytes |
| Kind B cases 205 to 221 against the rules (cases 15, 17, 18, 19, 29) | `model.py`: a model of B38 to B41 written from section 7 of 016 as the head holds it, expected values typed from the tables | 111 checks, 0 problems: the entries, their order and the state of every case, the opposite order, the second reload, and the one-to-one check after the second reload of 217 and after 219. By the letter of 016 before 023 all sixteen first reloads give another result |
| No test holds a text or the old meaning (cases 25, 27) | The four searches at the head and with `git grep` on main (`searches.txt`); the frozen lines that section 3.5 names, read; `crates/pero-api/src/stub.rs`, read | As section 9 says. The old and the new pieces stand only in the two sources. The frozen lines are as section 3.5 gives them. The stub answers `daemon_reload` with `unavailable` |
| Nothing else changed; the commits | `git diff --name-status`, `git log` (`commits.txt`) | Nine files, all allowed by section 11. No manifest, lock file, `CLAUDE.md`, other crate, script or test file. The development commit 4bf4b67 holds exactly the four files. No `Co-Authored-By` line in the five commits. `git merge-tree --write-tree HEAD origin/main` is clean |
| The words (cases 16, 20 to 24, 28) | Read: section 7 of 016 as amended, the six comments and the module documentation in the sources, D43, A41, A46 to A48 and section 11 of 016, the concept (“Spaces and sources”, “Workflow version”, “How the daemon learns about changes”, “Preflight check”, “Notifications”), `docs/open-questions.md`, `SpaceScan::hides` of 134 | Read once, no contradiction found. The comments and the rules say one thing; each sentence of RC1 to RC6 and RD1 follows from a rule; the additions extend the concept's “changes nothing: the accepted copy stays” and contradict nothing in it; `hides` is “at or below” as step 4 has it. The eight points and the six forbidden answers of section 3.3 follow. Where an old wording still stands is under “Candidate findings” |

## Candidate findings

None is final. No candidate of level P0, P1 or P2 so far.

1. **P3, new, sure of the fact, fairly sure of the level.** `crates/pero-contracts/src/api/check.rs`, lines 61 and 34 to 35. The comment of `CheckFinding` is “One thing that the preflight check found wrong with a workflow file”, and that of `CheckLayer::File` lists the syntax, unknown fields, the dependencies, the schedule and the parameters. By B39, step 1, and B40 as amended (D6, A4) a finding of the layer `file` now also says why a folder, or the folder of a space, could not be read, and B38 says that such a path “is no workflow file”. Both comments are descriptions in the answer schema of `daemon_reload`. Section 5.1 of the specification lists as unchanged only comments of `daemon.rs`; neither the specification nor design review 1 names these two. A gap of the design (D13, Z13), not of the developer, who copied what was approved. For the backlog of the contracts owner.
2. **P3, an extension of finding 2 of design review 1, sure.** The old removal rule stands in two more places than that finding names. `docs/open-questions.md`, section `## 016-…`, line 198 (A48: “removed exactly when … the file that its record names was not rejected by this reload”) and line 191 (A41, which says less). `tasks/016-contracts-api-workflows-daemon/test-cases.md`, line 206 (case 176), quotes “a rejected file changes nothing”, which B39 no longer has in those words. Section 11 of the specification lets the developer touch none of them. To be closed with finding 2.
3. **The six P3 findings of design review 1** (backlog order 2, 1, 3, 5, 4, 6): all still open, and the applied texts make none worse. Findings 1 and 2 now stand in the approved text of 016 as that review foresaw (B38 without the form of the text of an unreadable path; RM1 with “where they say less” beside A48, which says something else; the first point of B38 with 131 beside 134; the notes for 150 and 222 with the cases 174 to 204 only). They become live with the merge, because the design of 155 reads B38: closing them before that design starts is advice, to be worded in the review. Findings 3, 4, 5 and 6 are about texts that sections 4 to 6 do not hold; 6 (c) stands in 016 as approved.
4. **The P3 of the acceptance step** (no frozen test holds the order of a text and a longer text that starts with it): still open, not new. The probe shows that the order holds: `team` before `team-eu`, a folder before a path below it.
5. **Looked at and not taken as a finding:** in RD1 the sentence “A workflow is removed exactly when …” is followed two sentences later by the space that could not be read, which “is left as it is”; the exception is said, so the summary is not wrong.

## What has not run

- Two commands that the pause stopped: the search of the rendered documentation for the new text, and the removal of my build output with `cargo clean`.
- The cases 174 to 204 of 016 against my model under both texts (Z8, case 16). Checked by reading only: every changed sentence speaks of an unreadable path or space, but “nor a path below one” in step 4, and no file of a record lies below a workflow file. Design review 1 ran them.
- `scripts/check.sh` from an empty `target/`: the Rust steps of my run were fresh from the developer's build. The crate that changed was linted and tested from a build of my own.
- The check on the merge with main 18f3b9d: the publish step does it. Only `git merge-tree` ran.
- Nothing on a Linux machine: the Linux lint is a cross check on macOS.
- No stub and no daemon serves `daemon_reload`, so no kind B case ran against a backend.

## Next steps, in order

1. `git status --porcelain` and `git log --oneline -3` in the worktree: the head must be eee9508 plus the commit of this file. If the branch moved, run `python3 target/cr1-023/compare.py 29ab853 HEAD` and `python3 target/cr1-023/strip.py 29ab853 HEAD` again (seconds), and the check.
2. Remove the build output: `cargo clean` in `target/cr1-023/probe`, and `cargo clean --target-dir target/cr1-023/tgt` at the root of the worktree. Never `cargo clean` at the root without `--target-dir`: the other sessions' build is there.
3. `grep -c 'its folder as the one rejected path' target/doc/pero_contracts/api/index.html` (the rendered documentation holds the new text).
4. Decide on Z8: either add the cases 174 to 204 to `model.py` and run them under both texts, or state in the review that case 16 was checked by reading.
5. Write the review: `git mv tasks/023-contracts-reload-faults/code-review-1-wip.md tasks/023-contracts-reload-faults/code-review-1.md`, then rewrite it with the verdict line first, the findings with level, file, line and reference, what ran with counts, what did not run, and the leftovers.
6. `git status --porcelain` must show that one file only; `pgrep` for leftover processes; commit locally; hand back.

## Scratch and leftovers

All under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/023-contracts-reload-faults/target/cr1-023/`, which git ignores. No `rm` was run, and no script of mine deletes anything.

- **Build output, 1.2 GB, to be removed in step 2:** `tgt/` (615 MB) and `probe/target/` (611 MB).
- Scripts: `compare.py`, `strip.py`, `model.py`, `schemas.py`, and `probe/` (a manifest, a lock file copied from the root and pruned by cargo, one source file).
- Outputs: `compare-out.txt`, `strip-out.txt`, `stripped/`, `built/`, `cases.txt`, `commits.txt`, `merge-tree.txt`, `check.txt` with `check-start.txt` and `check-exit.txt`, `doc.txt`, `doc-deny.txt`, `clippy-linux.txt`, `doc-exit.txt`, `own-clippy-macos.txt`, `own-clippy-linux.txt`, `own-test.txt`, `own-exit.txt`, `probe-head*.txt`, `probe-base*.txt`, `schemas-head/`, `schemas-base/`, `schemas-out.txt`, `example.json`, `model-out.txt`, `searches.txt`, `016-reload-lines.txt`, `crates.diff`, `016.diff`, the two `status-before-*.txt`, `swap-status-during.txt`, `swap-sha-before.txt` and two empty files `mtime-*.ref`.
- Outside the worktree: the output files that the session keeps for five background commands; each command wrote its output under `target/cr1-023/`.
- `target/dev1-023/` is as I found it. The main build in `target/debug`, `target/doc` and `target/x86_64-unknown-linux-gnu` was used and not cleaned.
