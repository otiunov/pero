# 155-api-stub-reload: notes

## Design 1

Written: `spec.md`, `test-cases.md`, and the section `155-api-stub-reload` of `docs/open-questions.md` (A1 to A9, the proposed contracts task and what was not verified). No product code and no test.

### What was read

- 016: the contract of `daemon_reload`, the rules B21, B25 to B29, B31, B32 and B38 to B41 as 023 words them, the row of the command in its table, and the kind B cases 174 to 204 with their setting.
- 023: the kind B cases 205 to 221 with their setting, its notes for 155 and its design review 1 (findings 1 and 4, and the four cases that are each the only catcher of one fault).
- 150 (the split and its section 11), 154, 156, 151 and 158: the statements of the stub, what a later task may change, and their notes for 155.
- 131, its note for 221 and 222, for a record without a `source_file`.
- The code of `crates/pero-api/src/stub/`, the unit test of the source search in `crates/pero-api/src/tests/stub.rs`, the helpers of the acceptance target `api_stub_apply`, `pero_access::admit` with its access map, and the reload types of `pero-contracts`.

### The prototype

A scratch crate under `target/design1-155/proto/`, outside the workspace and not committed. It holds a model of B38 to B41 over the seed that the specification describes, the seed checks of SC2, and the cases as data. Layer 1 is `pero_workflow::check_bytes`; the rest of layer 2 is `workflow_check` of the stub of main, called in the process. It never starts the binary `pero`.

What it showed, in its last run (`target/design1-155/run-5.txt`: 57 cases, 0 problems):

- Every expected entry and every expected record of the 48 owed kind B cases and of the rows 52 to 57 equals what the model gives.
- For every row: the second reload, by `carol` at `T2`, answers exactly the `rejected` entries of the first and changes nothing; and an answer without a `rejected` entry goes with a folder and workflows that agree one to one. The rows without a `rejected` entry are those that `test-cases.md` lists in its cases 58 to 60.
- The ends of the kind B cases 196, 204, 217 and 218 are the starts that later cases name (S3, S4, S2, S2), and the end of case 215 is the start of row 52.
- The seed of every row passes the checks of SC2. The refusals and the accepted folders of the cases 76 to 80 give the variants that the cases name (`probe.txt`).
- The texts `N2`, `N3`, `N4`, `NP`, `R1`, `R2`, `E1` and `W(n)` pass layer 1 and `X` fails it; their sizes and hashes are in `texts.md` and `extra.txt`. In a space that lacks `NIGHTLY_BUCKET` or `REPORT_KEY` the stub of main gives the texts that name it one finding of the layer `environment`, and `N3` without a source root one finding for its working directory.
- `size_of::<SeedError>()` is 112 on main; `decode_request::<DaemonReloadRequest>` reads no body, `{}` and `{"space":null}` as a request without a space and refuses the other bodies of case 65 that were tried (`{"space":7}` and `{"spaces":"team"}` were not tried; the case compares with `decode_request` in the test, so it holds either way); the stub of main answers `daemon_reload` with `unavailable`; and `DaemonReloadResponse::new` puts `team` before `team-eu` and `…/portal` before `…/portal-eu/…` before `…/portal/…`.
- The reloads of the cases 67 to 70, 82 and 83 (`extra.txt`).

One correction came out of writing the cases, not out of a run: check 4 of SC2 counts only the names that follow the folder of the space. As first written, the path `/srv/pero/x.yaml` in a folder `/srv/pero` would have passed for a workflow file with the root `/srv`, above the folder. The specification, the model and case 78 hold the corrected rule.

### What was run, and what was not

- Run: five builds and five runs of the prototype, each with a time limit and its output in a file under `target/design1-155/`. Searches with `grep` over the frozen acceptance tests, whose results are in `spec.md`, section 10.
- Not run: `scripts/check.sh`, a build or a test of the workspace, anything on Linux, Docker, and the binary `pero` in any form. The task writes two documents; nothing of the product changed.
- Not verified by a run: the cases of the callers, 61 to 65. They follow 140, the code of `pero_access::admit` and the frozen cases of 156; the stub of main does not serve the command, so there was nothing to run them against.
- The task branch is one commit behind `origin/main`. The design did not update it; nothing that it read is known to have changed.

### For the design reviewer

- The seed states folders and never what the two layers say (`spec.md`, D1). This departs from the sketch in the split of 150, on purpose.
- Three seed rules go beyond the words of 016 and 023, and each is an assumption: no path at or below an unreadable path (A3), no folder `/` (A2), and no record without an absolute `source_file` next to a stated folder (A4, for the person).
- The default for a folder that is not stated (RL4, A5) is the one promise of this task to later tasks; acceptance cases 66 and 74 hold its form only.
- The table of `test-cases.md` was generated by the prototype (`rows.md`) and pasted in without a change by hand.

## Leftovers

Scratch of the design, all under `target/design1-155/` in the task worktree, which git ignores. The build output of the prototype was removed with `cargo clean` (637.6 MiB, `clean.log`). What is left is text, 240 KiB in all, and can be deleted by hand:

- `proto/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`);
- `build-1.log` to `build-5.log`, `run-1.txt` to `run-5.txt`, `clean.log`;
- `rows.md`, `texts.md`, `probe.txt`, `extra.txt`;
- `tc-head.md` and `tc-tail.md`, the two halves from which `test-cases.md` was put together.

Nothing was written outside that folder and the three documents of the task.
