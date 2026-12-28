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
