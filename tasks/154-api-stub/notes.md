# 154-api-stub: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, the new section `154-api-stub` of `docs/open-questions.md`, and five entries at the end of its section `150-api-server` (one line that says who recorded them, and the assumptions A18 to A21 that code review 1 of 150 asked for in its finding 8). No product code and no test was written, and no tracked file outside these places was changed. The change of `docs/open-questions.md` only adds lines.

The design splits the board line (`spec.md`, section 11). This task is the frame of the stub engine and eight commands. `workflow_check`, `workflow_apply` and `workflow_delete` become 156-api-stub-apply, which depends on 154; 155 then depends on 156 in place of 154.

Test cases: 59 A, 6 U, 8 C, 1 I.

### What was built and run

Everything here ran on this Mac (Darwin 27.3.0, Rust 1.101.0), offline, against the lock file of the workspace. Nothing ran on Linux, and nothing ran as root.

One prototype, a scratch crate with a workspace of its own under `target/design-154/proto/`, built into `target/design-154/proto-target/`. It depends on the crates of this worktree by path (`pero-api`, `pero-access`, `pero-contracts`, `pero-workflow`, and for its tests `pero-acceptance` and `pero-platform`) and changes none of them. It holds a throwaway stub with the whole interface of `spec.md`, section 5 (`src/stub.rs`, 679 lines), two test files and one small binary.

- `cargo build --offline` of the library: exit 0. So the interface compiles as written: the seed with its functions, the seven variants of `SeedError` with `pero_access::AccessMapError` and `pero_workflow::ParseError` as sources, `Stub: Clone + Send + Sync + 'static`, the nineteen implementations of `Handle`, the stub as `Backend` and as `pero_access::Authenticator`, and the call of `pero_access::admit`.
- `cargo test --offline --test cases -- --test-threads=1`: 11 passed, 0 failed, in the last of four runs (the earlier runs added tests). What they showed:
  - The answers of the stub for the seed `BASE` equal the texts of 016 byte for byte: the second text of `Ex18` (`workflow_list`), the first text of `Ex15` and the second of `Ex16` (a summary and a detail), the first value of `Ex22` (`daemon_status`), and the first and third texts of `Ex24` (`secret_names`, `space_vars`).
  - `pero_workflow::parse` reads the four workflow files of the test cases (`YML`, `YM2`, `YM3`, `YM4`), and refuses the text `BROKEN` of case 9.
  - Every text of the section “Values” of `test-cases.md` was written by a test of the prototype (`values_md`, into `target/design-154/values.md`), not by hand. The seven status texts, the five summaries and the four details are what the throwaway stub answered.
  - The seed is a value: the bounds of case 13 compile, and samples of cases 2 to 4 hold (a later call takes the place of an earlier one, the order of the calls does not matter, a `schedules_on` set to `true` changes nothing and a time zone set to `UTC` does).
  - The checks of a seed fail in the order of S6 with the variants and the fields of cases 6 to 10; the seed of case 11 is accepted.
  - A pause and a resume record what W7 says: cases 34 to 40 with the five steps of case 39 and the states of the snapshot, and cases 12, 14, 32 and 42.
  - Each of the eight served commands is complete at the first poll of its future (G5, case 14).
  - The test `dump` wrote 291 answers into `target/design-154/values.txt`: for `BASE`, every caller, the user ids 1999 and 0 among them, with every read command and every space, and the pauses and resumes at `T(100)`; and the calls that the cases make over `MORE`, `INHERIT`, `PLAIN` and the empty seed. The expected results of the cases that are not named in this list were read from that dump; the prototype holds no assertion for them.
  - Through `Served` of the harness on a socket in a temporary folder: the stub crosses to the server thread, the snapshot is read on the thread of the test while the server runs, a resume is recorded with the time of the test’s `ManualClock` and the name seeded for the user id of the test, a seed without users answers 401 with that user id, a reader gets 403 and a caller without a level 404 (cases 56 to 59).
- `cargo test --offline --test bound`: 3 passed. The helper `bounded` of `spec.md`, section 8 gives up with the stated text for a `rest` whose peer stays silent and for an `until` that never holds, and it does not cut short a transfer of 4 MiB over a socket pair. Run alone, three times, that transfer needed 1 022 passes each time. A first number, 99 999, was wrong: the counter is shared by the tests of one process, and the two tests that give up had run first.
- `cargo build --offline --bin nostub`, debug and release: exit 0 both. The binary links the library and names nothing of its module `stub`. `nm` of both binaries: no symbol of the module `stub`, none of `pero_access`, none of `pero_workflow`, and one of the function that the binary does call. This is the measurement behind decision D1 and statement M2, and it shows that the search of test case 69 finds what it looks for.
- `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs`: no match today (test case 68).
- `pgrep -fl proto-target` after the runs and once more at the end of the session: no process.

No daemon was started and no signal was sent. The socket tests of the prototype served the stub inside the test process, on sockets in folders that `tempfile::tempdir_in("/tmp")` made.

### What was not run, and what was only worked out by hand

- `scripts/check.sh`, and any build or test of the workspace itself. The design changes no code.
- Linux. The stub has no code that differs by system; the four socket cases lean on `Served`, which the tests of 150 already run on Linux.
- A run as root. Cases 56 to 59 seed the user id of the test, whatever it is, so they do not depend on it; that was read, not run.
- The pass counts of the real unit tests of `pero-api`. The 1 022 passes are of the prototype’s own transfer. The developer measures the real ones (T3).
- That `nm target/debug/pero` shows no symbol of the stub. It was measured with the stand-in binary, not with `pero`, because the module does not exist yet.
- The sizes in `spec.md`, section 11. They are estimates from the prototype (679 lines without doc comments and without the unit tests) and from the size of the acceptance tests of 150.

### Hints for the developer

Not part of the specification; the statements are.

- The access data never changes after `Stub::new`: keep the `AccessMap` and the table of users outside the lock, in an `Arc`, and implement `Authenticator` for that value. Then `admit(&access, &access.map, caller, &request).await` runs before the lock is taken, and no guard lives across an `.await` (G6).
- Read the definitions once, in `Stub::new`, with `pero_workflow::parse`, and keep them next to the seed. A command then never parses.
- `Mutex::lock` returns a `Result`; `unwrap_or_else(PoisonError::into_inner)` keeps the code free of `unwrap`.
- One private function for the eleven unserved commands keeps N1 in one place, and the task that serves a command removes one call.
- `snapshot()` is a clone of the seed inside the state. The paused states live in the seed, so W7 changes the seed itself and V3 needs no second structure.
- For Q6 and Q8, build the map from the daemon’s entries, then `extend` with the parent’s, then with the space’s: the later one takes the place of the earlier one.
- `bounded` of section 8 with `tokio::select!` and `biased` polls the wait first in every pass, so a wait that is ready never loses to the count.

### Notes for other tasks

`spec.md`, section 12 holds them, for 156, 155, 151, 152, 153, 160, 161, 300 and the contracts owner. The ones that change a board line or need a decision:

- The main session: add 156-api-stub-apply (depends on 154). 155 depends on 156 in place of 154. 151, 152, 153, 160 and 161 keep their lines. The board line of 154 may name 140 and 100 next to 150 and 016; all four are merged.
- The board notes for 154 from code review 1 of 150: findings 4 and 5 are covered by `spec.md`, section 8 and test cases 64, 65 and 73; finding 8 is recorded in `docs/open-questions.md` under `150-api-server`, as A18 to A21.
- 300 removes nothing of the stub: it is no part of the binary. It keeps M2 (no file of the crate `pero` names `pero_api::stub`) and removes the skeleton backend.

### For the main session and the acceptance test author

- The acceptance target is new: `tests/acceptance/tests/api_stub/`, found by Cargo by its folder. No manifest, no file of the harness and no frozen file of another task changes. The freeze list of this task is that folder alone.
- Between step 2a and the end of development the target `api_stub` does not build on this branch, because `pero_api::stub` does not exist yet. The other targets of the acceptance crate build, since each target is compiled on its own; `scripts/check.sh` is red on the branch in that time.
- The texts of “Values” in `test-cases.md` are long. They can be copied from there; `target/design-154/values.md` in this worktree is the same text as the prototype wrote it, as long as nobody runs `cargo clean`.
- The acceptance tests start no process and write no file. Cases 56 to 59 need a `Sandbox` only for the path of its socket.

### For the person

Marked in `docs/open-questions.md`, section `154-api-stub`: A1 (the stub is a plain public module of `pero-api`, with no cargo feature; it stays out of the binary because nothing of `pero` names it, which a check by command verifies), A2 (two new dependencies inside the workspace, `pero-api` on `pero-access` and on `pero-workflow`), A4 (a command that the stub does not serve yet is answered `unavailable`, because the contracts have no code for “not implemented”) and A5 (the split, with one more task on the board).

### Leftovers

Scratch files of this design. None is tracked, and nothing of them is in the source tree. They can only be removed with `rm` or with `cargo clean`, so they stay:

- `target/design-154/` in this worktree: the prototype `proto/`, its build output `proto-target/` (881 MB), the logs of the builds and the test runs, a copy of the board, a copy of the specification of 101 read from its branch, and the drafts from which `test-cases.md` and the two blocks of `docs/open-questions.md` were put together. `cargo clean` removes all of it with the rest of `target/`.

Nothing was left in the system temp directory. One thing to say plainly: the two socket tests of the prototype made their folders with `tempfile` under `/tmp`, and `tempfile` removed each folder when its test ended, as the tests of the workspace do with theirs; `Served::stop` removed its own socket file before that. No other file was deleted in this session, `rm` was not run, and no process was signalled.
