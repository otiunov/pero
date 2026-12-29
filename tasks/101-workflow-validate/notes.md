# 101-workflow-validate: notes

## Design, iteration 1

### What was written

- `spec.md`: the scope and the table “who judges what”, 18 decisions, the interface (`validate`, `ValidationError` with 24 variants, `TextField`, `check_bytes`, `FileCheck`, `FileError`, three constants), the statements G, V, P, Z, S, N, Y, C, T, H, K, O, M, F, L, W and X, the documents and the examples, the notes for other tasks, 14 assumptions. No split.
- `test-cases.md`: 168 cases: 157 acceptance tests in process (kind A), 6 unit tests (U), 4 checks by reading or by a command (C), 1 check of the integration step (I).
- `docs/open-questions.md`, section `## 101-workflow-validate`: the assumptions A1 to A14, four of them marked for the person, and one point passed on to 151 and 200.

### How the board notes were settled

| Note of the board | Where it is settled |
| --- | --- |
| A NUL or another control character through an escape (100, design review 1, finding 5) | D10, D11, C3, C4, P3, P4, assumption A4: a NUL is refused in the seven texts, every other control character may stand |
| A bound for a value repeated in a finding (100, code review 1, finding 5) | D7, M3, M4, assumption A7: 64 characters through Q of 100. The reader’s 290 characters stay; section 10 of the specification proposes a contracts task of level P3 |
| First fault or all faults; one answer of layer 1 | D2, D16, O1 to O4, F2, F3, assumption A1 |
| No recursion; a limit on the number of steps (100, code review 1, finding 10) | D12, D13, G3, Y2, S2, H1, assumption A2 |
| The content hash; the version is not ours | D15, F1, section 1 |
| What a finding may quote; no secret value | D7, M3 |
| Room for 102 | Section 5.12 (X1 to X3), section 7, the note for 102 in section 10 |

### How the design was checked

Every expected result of the specification and of the test cases comes from a prototype of the designed interface that was built against the merged `pero-workflow` (the reader of 100) and `pero-contracts` of this worktree, at main 3423232, and run. Nothing is taken from memory. The prototype is scratch code, not production code and not a model for it: it prints, and its driver uses `unwrap`.

What was run, each under `perl -e 'alarm shift; exec @ARGV' <seconds>`, with the output in a file:

- `cargo build --offline --release` of the prototype, five times, each with exit 0.
- `probe101 cases`, three times after changes of the design; the last run is `cases-3.txt`. 163 documents shown in full and 29 generated ones in summary: every file of the test cases that goes through `validate`, with its faults as values, `Display` texts, messages and JSON. The driver asserts the message rules of the test cases on every fault it shows: 1,129 faults, none broke a rule, and the longest text has 346 characters.
- `probe101 check`, twice: `check_bytes` on three files, with the `Display` text and the source of the `FileError` and the findings as JSON.
- `probe101 measure all` and `probe101 measure deep`, once each: the times of section 9 of the specification, on workflows built by hand (a chain, a dense graph, a ring, 500 cycles with long walks, a complete graph, 130,000 `needs` entries, files at the size limit, a chain of 1,000,000 steps) and the sizes of `Step`, `Hook`, `Workflow` and `ValidationError`.
- `probe101 round4`, once: the files of section 6.3 and 6.4 of the specification with their hashes, and every start of `HELLO`, `FULL`, `ORDER` and `F("", "")` through `check_bytes` with the assertions of case 9 (2,205 starts, no panic).
- `probe101 round5`, once: cases 116, 159, 162, 163 and 164 and the text of an empty `Cycle`.
- `shasum -a 256` on the bytes of seven files, for the hashes of the examples; the hash of `HELLO` is equal to the one the prototype printed.
- After every run that could leave a process, `pgrep -fl probe101`: none was left.

What the prototype showed and the design then took:

- What the reader hands over: `default: .inf`, `.nan`, `1e400` and `~` are faults of reading and never reach validation; `+5` is the number 5, `0o17` the number 15, `3.0` stays `3.0`, `1.50` becomes `1.5`, `on` is a text, `TRUE` a boolean; `attempts: 0`, `max_runs: 0` and `timeout: 0` are faults of reading, `timeout: 0h` reads as zero. An entry of `choices` such as `1` or `true` arrives as a text.
- A file at the size limit holds 11,878 minimal steps or 131,030 `needs` entries, and checking either takes at most 50 ms, most of it reading. The cycle search needs no limit on the number of steps to be safe; the limit of D12 has other reasons.
- Two earlier forms of the design were dropped after the first run: a position of the NUL in the message (the escape in the file is not at that position, and the text became harder to specify), and a `Display` text without the key (an error that does not name its step).

What was not run:

- `scripts/check.sh`, `cargo test` and `cargo clippy` of the workspace: the design changes no code and no test.
- No acceptance test exists yet, so no case of `test-cases.md` was run as a test; the prototype stands in for them. The hand-built values of cases 140 to 151 were not all built in the prototype: their texts follow from M1 and M2, and the forms of the keys (`notify_failed.0`, `on_success.99`) were seen in the runs. The text of case 161 follows from F4 and case 133.
- Linux: everything ran on macOS, the design machine. Nothing in the design depends on the platform.
- No measurement of memory at run time; the sizes of section 9 are `size_of` values.

### Leftover

The prototype and its outputs are in `target/design-101/` of this worktree, about 700 KB in all:

- `target/design-101/probe/`: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `src/` with six files (`main.rs`, `validate.rs`, `cases.rs`, `measure.rs`, `round4.rs`, `round5.rs`).
- `target/design-101/`: `board.txt` (a read-only copy of the board, taken with `git show board:tasks/board.md`), `build-1.log` to `build-5.log`, `clean-1.log`, `cases-1.txt` to `cases-3.txt`, `check-1.txt`, `check-2.txt`, `measure-1.txt`, `measure-deep-1.txt`, `round4-1.txt`, `round5-1.txt`.

`target/` is ignored by git, so nothing of it is in a commit. The build output of the prototype, 115 MiB, was removed with `cargo clean` in its folder. The sources and the outputs cannot be removed without `rm`; they go away with `cargo clean` at the root of the worktree or when the worktree is removed.

To run the prototype again: `cd target/design-101/probe && cargo build --offline --release`, then `./target/release/probe101 <group>` with one of the groups `cases`, `check`, `measure [all|chain|dense|ring|pairs|complete|unknown|file|deep]`, `round4` and `round5`.
