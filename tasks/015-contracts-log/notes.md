# 015-contracts-log: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 015-contracts-log` of `docs/open-questions.md` with the assumptions A1 to A12.

The three points that the main session asked this design to settle:

| Point | Decision | In `spec.md` |
| --- | --- | --- |
| Where the code lives | A new module `pero_contracts::step_log`, in the folder `crates/pero-contracts/src/step_log/`. `src/lib.rs` gets four lines: `pub mod step_log;` and three lines of documentation | L1, sections 3 and 4 |
| Does 013 depend on this task | Yes. The answers of the log commands carry entries with their parts, as `LogEntry`, and the position as `LogPosition` | L2, section 10 |
| Which task defines a position in a log | This one: `LogPosition`, the number of bytes of the lines of output written before that point, whether or not they are still in the file; `LogMap` turns it into an offset | L3, sections 5.1, 5.4 and 5.8 |

Change that the board needs: `013-contracts-api` gets 015 in “Depends on”. 112 and 121 already depend on 015. No new task is proposed.

What goes beyond the literal board line, “the format of a step log line”, each as an assumption:

- The file has a header line with the format version (A3).
- The note that stands for a dropped middle, and the place of it in the header (A7).
- The position in a log and the arithmetic between positions and offsets (A8).
- The JSON form and the schema of an entry, because 013 carries entries in API answers (A9).
- A longest entry of 16 384 bytes of text, with a mark for the continuation of a longer line (A5).

Shared files: only `crates/pero-contracts/src/lib.rs` changes, by four added lines. `crates/pero-contracts/Cargo.toml`, the root `Cargo.toml`, `Cargo.lock` and `tests/acceptance/Cargo.toml` stay as they are; the module does not need `serde_json` outside tests. Checked in the worktrees of 011 and 012, read-only: neither branch changes `src/lib.rs`.

### How the behaviour was checked

Every statement of section 6 of the specification and every case of kind A or U in `test-cases.md` was run against a throwaway implementation of the whole interface, on the pinned toolchain, offline. `tests/cases.rs` of that package has one test per case, with the number of the case in its name: 59 tests, for the cases 1 and 3 to 60. All pass. The examples E1 to E4 and C1 to C3 in `spec.md` were compared with the constants of those tests, byte for byte, by a script; the two lines that end with a space are the lines of e6 in E3 and E4, and they are meant to.

The linter passes on the throwaway library with the lint levels of the workspace (`unwrap_used`, `expect_used`, `panic` and the others denied) and the `clippy.toml` of the repository, so the interface can be built within the code rules.

What the checks found, all recorded in the specification:

- `serde`’s derived readers accept an entry, a line and a note given as a list of the members in order, and a stream given as an object with one member (statement J6: not part of the contract).
- A documentation comment on the variants of `LogStream` changes the shape of its schema to a `oneOf` list with `const` (statement K2 allows both shapes).
- `Timestamp` does not read the second 60, and with that every line that `decode` accepts has exactly one byte form (statement R2). Checked by changing every byte of four lines and of two headers to every value: 2708 changed lines and 48 changed headers were still accepted, and each encodes back to itself.
- The schema of `LogPosition` is written in place also inside an `Option`, as `"type": ["string", "null"]` with the pattern.
- `cargo test … -- case_57_ case_58_ case_59_ case_60_` runs the tests that match any of the four filters, which is what case 61 relies on.

### Scratch files

The throwaway implementation is the package in `target/design-015/` of this worktree: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `src/lib.rs`, `src/experiment.rs` (an abandoned experiment that is not compiled) and the tests `tests/cases.rs`, `tests/explore.rs`, `tests/more.rs`, `tests/schemas.rs` and `tests/lists.rs`. `target/` is ignored by git, so nothing of it is in a commit. It is not a leftover that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with everything in it. Its own build output was removed with `cargo clean` inside that folder.

To run it again: `cargo test --offline` in `target/design-015/`.
