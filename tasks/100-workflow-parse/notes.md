# 100-workflow-parse: notes

## Design, iteration 1

### What was written

- `spec.md`: the scope, the line between 100 and 101, the decisions, what the library does by itself, the interface, the statements G, O, E, Y, F, K, V, M, L and S, 83 examples, the notes for the developer and for other tasks, 14 assumptions. No split.
- `test-cases.md`: 205 cases: 197 acceptance tests in process, one check of the integration step, seven unit tests.
- `docs/open-questions.md`, section `## 100-workflow-parse`: the assumptions A1 to A14 and one note for the person.

### How the design was checked

Every result in the examples and in the test cases comes from a prototype of the staged reader that was run against `serde-saphyr` 3.2.0 and `granit-parser` 3.1.1, the versions of `Cargo.lock`. Nothing is taken from memory of the library. The prototype is scratch code, not production code and not a model for it: it has no tests, prints, and uses `unwrap`.

- The prototype read about 760 failing files and 200 good ones, besides the sets below. Every failing file gave one fault with the variant, the place and the text that the specification names; no `Display` text had more than 322 characters or a control character.
- The document sets of the 011 tests: the 17 documents of `VALID`, the 24 of `UNCHECKED` and the six named ones read and are equal to what `serde_saphyr::from_str` gives; the 63 of `INVALID` and the 10 of `LATER` fail, each of `LATER` with the entry of `LATER_FIELDS` at the same index.
- 42,503 inputs made from eight files, every start of each file and every byte of the short ones replaced or preceded by one of 27 bytes: no panic, the same result twice, and every text within the rules M3 to M5.
- Files at the size limit, each run with `timeout 10` and `/usr/bin/time -l`: the table of section 3 of the specification. The slowest took 43 ms and the largest peak was 9.9 MB.
- The library alone, with its default options, on a file of 1,601 bytes with nested aliases: a budget error after 0.14 s and a peak of 173 MB. This is the reason for decision D6.

### Leftover

The prototype is in `target/design-probe-100/probe/` of this worktree: `Cargo.toml`, `Cargo.lock` and `src/` with four files, about 150 KB in all. `target/` is ignored by git, so nothing of it is in a commit. Its build output was removed with `cargo clean`. The sources cannot be removed without `rm`; they go away with `cargo clean` at the root of the worktree or when the worktree is removed.

To run it again: `cd target/design-probe-100/probe && cargo build --offline --release`, then `./target/release/probe <group>` with one of the groups `examples`, `verify`, `extra`, `extra2`, `extra3`, `pipeline`, `misc`, `places`, `last`, `corpus`, `fuzz`, `alone` and `hostile2 <case>`.

Files in the scratchpad of the session, outside the repository, hold the outputs of those runs. They belong to the system temporary directory and need no action.

## Acceptance tests (step 2a): PAUSED, UNFINISHED, NOT FROZEN

The loop was paused by the person while step 2a was under way. Nothing below is frozen, and the main session must not record a freeze commit for this task yet. The step is finished by resuming the acceptance test author.

### Done

- `origin/main` (657cad7) is merged into the task branch, as its own commit (72dfbcc). The merge was clean.
- `tests/acceptance/Cargo.toml`: the one line `pero-workflow = { workspace = true }` under `[dev-dependencies]`, after `pero-state`. `Cargo.lock`: the one line `"pero-workflow",` under `pero-acceptance`. `cargo metadata --locked --offline` accepts the lock.
- `tests/acceptance/tests/workflow_parse/support.rs`: a first draft of the helpers (the files `HELLO` and `W`, the lists of K1, Q and C of M3, the text of M1, the message rules, the assertions). It was never compiled, linted or run, and it is marked as work in progress in its first lines. That mark goes away when the step is finished.

### Open

- No test case is written yet: all cases of kind A, 1 to 197, are open. Case 154 will be left out on purpose (design review 1, finding 3) and passed to the developer as a unit test.
- There is no `main.rs` in `tests/acceptance/tests/workflow_parse/` yet, on purpose: without it Cargo does not see the folder as a test target, so the workspace builds and `scripts/check.sh` is not affected by the draft. `cargo fmt` does not look at the draft for the same reason.
- The planned layout: `main.rs` (the module list; includes `../contracts_workflow/support.rs` by `#[path]` as `support011`), `support.rs`, and one module for each section of `test-cases.md`: `general.rs` (cases 1 to 10), `encoding.rs` (11 to 28), `order.rs` (29 to 48), `yaml.rs` (49 to 87), `format.rs` (88 to 103), `fields.rs` (104 to 130), `values.rs` (131 to 172 without 154), `messages.rs` (173 to 185), `bounds.rs` (186 to 194), `skeleton.rs` (195 to 197). Test names start with `case_<number>_`.
- Not done: compiling, linting (macOS and `--target x86_64-unknown-linux-gnu`) and running the tests against the stand-in, the seeded faults, the list of test names with their cases, and the final form of this section.

### Scratch files

All under `target/` of this worktree, ignored by git, never committed. Nothing was built there, so there is no build output. They can only be removed with `rm`, with `cargo clean` at the root of the worktree, or with the worktree itself.

- `target/standin-100/`: a workspace of its own for checking the tests before the code exists. `Cargo.toml`, `Cargo.lock` (a copy of the root lock, to pin `serde-saphyr` 3.2.0 and `granit-parser` 3.1.1), `clippy.toml` (a copy of the root file), `pero-workflow/` (a package named `pero-workflow` whose `src/lib.rs` is the designer's prototype `target/design-probe-100/probe/src/pipeline.rs`, changed to the interface of section 5: `allowed` for `known`, no `TooDeep`, the derives of `Place`, `parse` added) and `accept/` (a package whose one test target is `tests/acceptance/tests/workflow_parse/main.rs` by path, with the lints of `tests/acceptance/Cargo.toml`). Not built yet.
- The designer's and the reviewer's leftovers, `target/design-probe-100/` and `target/design-review-1-100/`, are unchanged.

Nothing is running: no build, no test run and no other process was left behind.
