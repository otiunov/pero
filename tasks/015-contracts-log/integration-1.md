Verdict: approved

# 015-contracts-log: integration tests, iteration 1

Run on the local branch `task/015-contracts-log` at 62541bb, in the task worktree, on macOS with the pinned toolchain (rustc 1.101.0). main is at 5e4c55b, which is also the merge base: main has not moved since the branch was created. Nothing failed, so there is no failure output to record.

## Findings

None. No P0, P1, P2 or P3.

## What was run

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` (case 64) | Ends with “all checks passed”, exit code 0. Dashboard install and check, `cargo fmt` check, clippy, build and tests all green. Rust tests: 207 passed, 0 failed, among them `contracts_foundation` 92 passed, `contracts_step_log` 57 passed, `pero-contracts` unit tests 58 passed |
| 2 | `cargo test -p pero-acceptance --locked --test contracts_step_log` | 57 passed, 0 failed: all 57 tests listed in `notes.md` (“Acceptance tests”, table “Tests”), each reported `ok` by name |
| 3 | `cargo test -p pero-acceptance --locked --test contracts_foundation` | 92 passed, 0 failed. The acceptance tests of the merged task 010 still pass on this branch |
| 4 | `cargo test -p pero-contracts --locked --lib -- case_57_ case_58_ case_59_ case_60_` (case 61) | 4 passed, 54 filtered out: `step_log::tests::case_57_…`, `case_58_…`, `case_59_…`, `case_60_…` |
| 5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0, no warning. The first run was served from cache in 0.19 s, so the lint output of `pero-contracts` and `pero-acceptance` for that target was removed with `cargo clean -p pero-contracts -p pero-acceptance --target x86_64-unknown-linux-gnu`, and the second run, which re-checked both crates, is also clean. The Linux tests run only in GitHub Actions after publishing |
| 6 | `git diff --exit-code 5c1774f HEAD -- tests/acceptance/` | Empty, exit code 0: the acceptance tests are as they were frozen |
| 7 | `git diff --name-only main...HEAD -- tests/acceptance/` | Exactly the thirteen files of `tests/acceptance/tests/contracts_step_log/` listed in `notes.md` (`main.rs`, `support.rs`, `skeleton.rs`, `stream.rs`, `position.rs`, `encode.rs`, `decode.rs`, `header.rs`, `map.rs`, `files.rs`, `json.rs`, `schemas.rs`, `general.rs`). No other file under `tests/acceptance/` |
| 8 | `git diff --name-only main...HEAD -- '*Cargo.toml' Cargo.lock` | Empty: the branch changes no `Cargo.toml` and not `Cargo.lock` |
| 9 | `git diff --name-only main...HEAD` (case 66) | 27 paths, all `crates/pero-contracts/src/lib.rs`, `docs/open-questions.md`, or under `crates/pero-contracts/src/step_log/`, `tests/acceptance/tests/contracts_step_log/` or `tasks/015-contracts-log/` (spec section 9) |
| 10 | `git diff main...HEAD -- crates/pero-contracts/src/lib.rs` (case 65) | Four added lines and no removed line: three documentation lines at the end of the crate documentation and `pub mod step_log;` between `pub mod state;` and `pub mod time;` (spec section 3) |
| 11 | Hand check, below | Passed |

## Hand check

There is no end-to-end skeleton yet (task 020) and nothing uses the module yet, so the module was used from a scratch program, `target/integration-015/hand/` (a package outside the workspace that depends on `pero-contracts` by path, built offline). It writes a real log file, `target/integration-015/hand/run/step.log`, as a writer that keeps F6 and F7 would, and follows it with the procedure of section 5.9, opening the file once for every read (F8.1).

- The writer starts with the header alone. A read then returns no entries and the position 0 (F7.1).
- It writes twelve lines of output from both streams: an empty line, a line with multi-byte UTF-8, a line with a tab and a trailing space, and one line of 40 000 bytes that `encode_line` takes as three entries, the second and third marked `continued`. After every write the file equals the bytes the model expects.
- It appends a half-written entry (the first 10 bytes). A read stops before it and the position does not move (step 5). Then it completes the entry, and the next read returns it.
- It drops the middle twice, each time writing the whole file under another name and renaming it onto the log (F7.4). The second drop extends the first, as E3 to E4 do. The final header is `pero-log 1 gap=93` and the note is `gap bytes=40271 lines=7`. The note is written with the time of the latest drop, which is later than some entries after it (L16).
- One follower reads after every write. It got every line exactly once, in order, at the positions the writer recorded, and no note. A second follower read only at the start and at the end. It got the two head lines, the one note at position 93, and the six lines of the tail. Every read was compared entry by entry with what the model expects. Positions never went back.
- From the position of every entry ever written, including positions inside the dropped middle and positions from earlier versions, a read of the final file returns exactly the expected entries and the end of the log, 40575 (F8.2, F8.3). Step 3's promise held every time: the start offset was within the file and directly after the header or after a line feed.
- The long line came back whole when the `continued` parts were joined.
- Every entry of the final file goes through `serde_json` and back unchanged. A position is written as `"45"`.
- Failure cases of section 5. Each came back as the expected variant with the message of the specification, and nothing was appended to the output on an encode error:
  - `encode_line`: a line feed in the text gives `LineFeed { index: 1 }`; 16 385 bytes give `TextTooLong`; a note of 0 bytes gives `EmptyGap`.
  - `LogHeader::decode`: `pero-log 2` gives `Unsupported`; `pero-logs 1` and `gap=007` give `Malformed`.
  - `LogEntry::decode`: the marker `oot` gives `Prefix`; a byte `FF` gives `NotUtf8 { valid_up_to: 31 }`; `bytes=0` gives `Gap`; a line feed in the line gives `LineFeed { index: 31 }`.
  - `LogPosition`: `"007"` and 2^64 are refused, and `18446744073709551615` is read.

Output of the program (the line of 40 000 bytes was dropped and is not in the final file):

```text
long line of 40000 bytes came back from 3 entries
final header gap at 93, note bytes=40271 lines=7
lazy got 8 lines and the note; eager got 15 lines
final file: 371 bytes, end of log 40575
  | pero-log 1 gap=93
  | 2026-12-11T14:40:00.250Z out starting step
  | 2026-12-11T14:40:00.500Z err warning: slow source
  | 2026-12-11T14:40:02.850Z gap bytes=40271 lines=7
  | 2026-12-11T14:40:01.751Z out half
  | 2026-12-11T14:40:02.000Z out row 2
  | 2026-12-11T14:40:02.250Z out row 3
  | 2026-12-11T14:40:02.500Z err retrying
  | 2026-12-11T14:40:02.750Z out row 4
  | 2026-12-11T14:40:03.000Z out done
hand check passed
```

## Flaky

None. Every test passed on its first run.

## Failure in merged code

None.

## Trial merge

A fact from the main session, not a result of this run: the main session has already done the trial merge next to 011 and 012 itself, and it is clean (`src/lib.rs` and `docs/open-questions.md` merge by themselves). This session made no trial merge.

## Scratch files

All under `target/` of this worktree, which git ignores. `cargo clean` at the root of the worktree removes all of them. Nothing needs `rm`.

- `target/integration-015-check.log`: the output of `scripts/check.sh`.
- `target/integration-015-clippy-linux.log`: the output of the Linux lint.
- `target/integration-015/hand/`: the scratch package, its `Cargo.lock` copied from the workspace, and the log `run/step.log`.
- `target/integration-015/hand-target/`: its build output.
