# 030-contracts-reload-open-points: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 030-contracts-reload-open-points` at the end of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed.

The branch point is main 12fe303. While the design ran, 024 was merged (main 3499369). The branch was not updated, as the main session asked. `git diff --stat HEAD main` over every path that the design names printed nothing: the folders of 016, 023, 155 and 131, the two acceptance folders, `crates/pero-contracts/src/api` and `crates/pero-api/src/stub`. So every line number of the specification holds on main 3499369. No amendment touches the specification of 013, which 024 changed.

### What was measured

All of it in a scratch copy of the worktree, `target/design1-030/ws`, on macOS. The crate `pero` of the copy was never changed (`diff -rq` against the worktree printed nothing), and the guard case `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67` passed there before the first change and again before the run of the whole workspace.

1. **The type change alone.** `cargo check --workspace --all-targets --locked --keep-going` fails at seven lines of `crates/`: `crates/pero-contracts/src/api/workflow_daemon_tests.rs` 57 and 558, and `crates/pero-api/src/stub/reload.rs` 84, 248, 279, 295 and 313.
2. **With those seven lines** it fails at 22 places, all in two acceptance targets: `api_stub_reload/expect.rs` (185, and 267 twice) and `contracts_api_workflows_daemon` (`daemon.rs` 191, 219, 266, 366, 374, 386, 398; `long_lists.rs` 117 to 120, 127, 151, 156, 165, 169, 184; `skeleton.rs` 236; `support.rs` 199).
3. **With the 23 lines that the compiler asks for**, `api_stub_reload` passes with 83 tests, and `contracts_api_workflows_daemon` has 62 passed and 2 failed: case 139 (`forms.rs`) and case 158 (`schemas.rs`). With the three lines of those two files, 64 pass.
4. `cargo test -p pero-contracts -p pero-api --locked --no-fail-fast`: 162 and 102 unit tests pass.
5. `cargo fmt --all --check` accepts the frozen lines and the source lines as the specification gives them; `cargo clippy --workspace --all-targets --locked -- -D warnings` ends with 0.
6. `cargo test --workspace --locked --no-fail-fast`: 77 test programs, 3 817 tests, none failed, none ignored (the count holds the eleven tests that the probe had then).
7. **The probe** `target/design1-030/ws/tests/acceptance/tests/probe_030/main.rs` holds the expected values of the cases 1 to 18 and of the unit case 20 as assertions: 13 tests, all passed on the final text of `daemon.rs` (`probe-2.log`). It printed the generated schemas: `required` of `ReloadedFile` is `space`, `outcome`, `findings`, and the property `file` has the type `["string","null"]`.
8. **Faults in `DaemonReloadResponse::new`.** Eight wrong versions of the function, one at a time, through a switch that was removed afterwards (a copy is `daemon-with-faults.rs.txt`). Each made the probe fail: entries without a file last (the order case, `Ex28`, the long list); a sort that is not stable (the long list alone); the workflow as a third key (the order case, the long list); the files compared as paths (the order case alone); the file before the space (the order case, `Ex28`); longer files first (the order case alone); no sort and the space as the only key (all three).
9. **The numbers of the commands of kind C**: `git diff --no-index --numstat` between the worktree and the copy gave 19 and 9 for `daemon.rs`, 13 and 9 for `mod.rs`, 5 and 5 for `stub/reload.rs`, and for the frozen files 13 and 7, 2 and 2, 15 and 12, 1 and 1, 1 and 1, 1 and 1, 2 and 2 (`numstat.txt`). No new line of the two contract files is longer than 93 columns, and no line of them is longer than 100.
10. **The old texts.** `check_old_texts.py` reads the specification and looks for every text that it quotes as “Old” in the file that it names: 16 texts, all found character for character (`old-texts.out`). The old texts that stand inside a sentence (`AM15`, `AM20`, `AM23`, `AM26` to `AM29`) were looked up with `grep`.
11. **The model of the rules.** `model.py` is B38 to B41 with the amendments, one small Python file with the cases as a table. It ran 19 cases of 016 and 023 as a check of itself (174, 175, 177, 178, 183, 188, 190, 191, 195, 196, 198, 205, 208, 211, 213, 214, 215, 216, 220) and the new cases 222 and 224 to 240, each in both orders of reading, with the second reload of case 241 after every reload, and with the check that folders and workflows agree after an answer without a `rejected` entry: no failure (`model-R2.out`). Under the rule “remove whenever no file names the workflow” the cases 228, 229, 234 and 236 fail (`model-R1.out`); under “keep only while an unreadable path exists” the cases 228, 234 and 236 fail (`model-note9.out`).
12. **The search for sites**: `git grep -nE "ReloadedFile \{" -- crates tests` has 18 hits in 7 files at 12fe303 and at main 3499369.

### What was not run

- `scripts/check.sh`, and any build or test in the worktree itself.
- Anything on Linux.
- The kind B cases against a backend: no backend of the reload exists but the stub of 155, which refuses the states of the cases 224 to 236. They were run against the model only. The model is not the 20 000 random folders of the review of 023: it runs the listed cases.
- The check of the dashboard project (`bun run check`): nothing of it is touched.

### A mistake of this session

The first command of the session that built something, `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, was started without a `cd` into the scratch copy, so it compiled and ran in the main checkout, `/Users/otiun/Projects/20k_experiment/pero`. It ran one test, which passed, started no `pero` binary by hand, and changed no tracked file: `git status --short` of the main checkout printed nothing afterwards. It left build output in the `target` folder of the main checkout. Every later command began with `cd` into the scratch copy or the worktree.

`ls -d ~/.pero` at the start and at the end of the session: the folder does not exist.

### Leftovers

- `target/design1-030/` in the task worktree, 25 MB after `cargo clean` in its copy `ws`: the copy of the sources with the prototype (`ws/`), the probe, `model.py`, `check_old_texts.py`, the logs and the two diffs of the frozen files. Git ignores it. It goes with the worktree.
- `/Users/otiun/Projects/20k_experiment/pero/target`, 1.1 GB: build output in the main checkout, from the mistake above or older. Not removed: the main checkout is not this session’s to change, and it is not known whether the folder was there before. `cargo clean` in the main checkout removes it.
