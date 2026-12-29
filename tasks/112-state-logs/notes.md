# 112-state-logs: notes

## Design, iteration 1

### What was written

- `tasks/112-state-logs/spec.md`: the scope, the decisions D1 to D16, the interface, how one call reads (section 6), the statements of section 7, the examples X1 to X16 and S1 to S7, the work of the developer from the backlog of 114, the files, the proposed tasks, the notes N1 to N15 for other tasks and the assumptions A1 to A14.
- `tasks/112-state-logs/test-cases.md`: 103 cases. Kind A: 1 to 66 (66). Kind U: 67 to 86 (20). Kind R: 87 to 97 (11). Kind C: 98 to 103 (6). No case of kind I: nothing of this task is reachable through the socket before 151.
- `docs/open-questions.md`: a new section `## 112-state-logs`, placed between the section of 114 and `## 121-wrapper-logs`, with an empty line before both headings.

### The design in a few lines

- One trait, `LogStore`, with one method: `async fn read_log(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError>`. The query is the request of 013 as it came, and the answer of the command is `LogRead::answer`, a `RunLogResponse` of 013. `LogRead` adds two members that only the daemon sees: `cut` and `damaged`. No contract type is new.
- The tail is a request without `after`, a search is one with `search`, and following is a request with `attempt` and `after`: 013 defines following as a poll with a position (B19, B20), so the store never waits, reads no clock and keeps nothing between two calls.
- One call reads the step state once, looks at the log path without following a link, opens the file once and reads everything through that handle, in pieces of 65 536 bytes: from the end backwards without `after`, forwards with it. A line boundary is a line feed, which the format of 015 allows in no other place.
- One call reads at most `LOG_SCAN_LIMIT` = 64 MiB of a log. A read forwards goes on from `next`; a read from the end that reaches the bound is marked with `cut`.
- A damaged line is passed over and counted, and never fails a call. A header that is not one of a step log, a note that is not at its place and a link, a folder or a named pipe at the log path fail it, with typed errors that hold no byte of the file and never the search text.
- The store reads only: the two new file helpers open and read.

### What was run

Everything ran in the worktree, with a time limit, with the output in files under `target/design-112/`. No run hit its limit.

- A throwaway prototype, the crate `proto112` under `target/design-112/proto/`, no member of the workspace, with its own target folder `target/design-112/proto-target/`. It depends on `pero-contracts` by path and holds a reference reader (`src/reader.rs`) with the bound of the scan as a parameter. Five builds with `cargo build --offline`, release and dev, each with the exit code 0 (`build-1.txt` to `build-5.txt`).
- `proto112 values` (`values-1.txt`): the files E1 to E4, the files without a whole header, the refused headers, the six forms of a missing note, `G0`, `D1` to `D3`, and the scans of 30 to 214 bytes on small files.
- `proto112 big`, release and dev (`big-1.txt`, `big-2-debug.txt`): a log of 72 000 011 bytes with lines of 100 bytes.
- `proto112 big2`, dev (`big2-debug.txt`): `BIG`, `ZEROS(0)` and `ZEROS(1)`.
- `proto112 extra` and `extra2`, release (`extra-1.txt`, `extra2-1.txt`): `MANY`, `WIDE`, `TALL`, the search of case 50, the three lines of case 57, the walks with `limit` 1 over E1 to E4.

Measured, on a machine under load, so as an order of size and not as a promise:

- A tail with the default limits of the 72 MB log reads 65 572 bytes in two reads, in under a millisecond; with the largest limits it reads three pieces. Neither depends on the size of the file.
- A search that passes the whole scan of 64 MiB takes 0.09 to 0.14 seconds in a release build and 0.6 to 0.95 seconds in a dev build. That is the longest that one call holds a blocking thread on a local disk.
- `BIG` (72 000 lines of 1 000 bytes) is written in about 0.6 seconds through a buffered writer; `ZEROS(k)` is a sparse file and costs no time to make.

### Which expected values come from where

- Produced by the prototype: the entries, positions, `next`, `more`, `cut` and damaged counts of every case of 2 to 62 and of 67 to 80 that reads a log file, and the number of reads of a log.
- Derived from the statements and not run: everything about the step state and the choice of the attempt (the cases 3 to 14, apart from the entries); the kinds of entry at the log path (the cases 26 and 27); the case with the types of the wrapper (case 51), which was checked by reading `crates/pero-wrapper/src/mask.rs` and `encoder.rs`; the messages of case 66; the unit cases 70 to 77 and 81 to 86.
- The counts of operations of the cases 68 and 69 are the reads of the prototype plus 3, for the read of the step state, the look and the open, which the prototype does not make. One difference: the prototype makes one read of no bytes for a file of no bytes, and the specification makes none, so that count is 3.

### What was not run

- `scripts/check.sh`, `cargo test --workspace` and every other build of the workspace: the design changes no code.
- No `pero wrapper` and no `pero daemon` was started.
- The prototype is not the product: it has no step state, no look and no open helper, no thread and no failure switch.

### Decisions on the findings handed over

- **Code review 1 of 111, findings 2 and 3** (mutant M21; the walks of case 79): they do not touch this task. Both are about the count of surviving versions in `src/file/workflows.rs` and its tests, and this task reads no file of a workflow and does not edit that file. They stay in the backlog; the board can move them to the next task that works on the workflow part of the crate.
- **Backlog of 114** (`tasks/114-state-history/code-review-1.md`), specification section 10:
  1. The test `a_document_that_is_gone_at_the_read_is_taken_as_nothing_there` never reaches the read: the developer closes it, with the action before the n-th operation that this task adds to the test switch of `Io` (decision D16, case 83).
  2. Case 53 of 114: the developer closes it. The test fails on Linux when the file system refuses the name, and elsewhere writes its line with `writeln!` to `std::io::stderr()` (case 84, command 102); the conversion of a name becomes a private function with a unit test on bytes, without a file (case 85). The first run of case 53 itself is still the Linux check of the pull request.
  3. The runtime built by hand becomes a `LocalRuntime` (case 86): the developer closes it.
  4. The empty line before `## 121-wrapper-logs`: closed by this design, because the new section stands there and ends with one.

  None of the four touches a frozen test or an approved statement of 114.
- The code review of 114 says that every other section of `docs/open-questions.md` is set off by an empty line. That is not so: twelve more headings have none before them (lines 69, 87, 113, 210, 255, 272, 301, 342, 366, 419, 466 and 488 of the file on main at ba6a6c4). They are left as they are, and the entry in `docs/open-questions.md` says so.

### Proposed tasks, for the main session

- `022-contracts-run-log-cut` (Contracts; depends on 013; the design of 151 waits for it): B15 and B17 of 013 and the comments of `RunLogResponse::more` and `RunLogResponse::next` do not allow an answer that ends at a bound of the daemon. See assumption A1.
- `115-state-log-open` (State store; depends on 135 and 018; backlog): an open that does not wait and follows no link, from `pero-platform`, in place of the look before the open. See assumption A6.
- No split: the task stays one pull request.

### Questions for the person

- **A1.** One call reads at most 64 MiB of a log. The other choice is no bound: then a call reads a file of any size, B15 and B17 hold by the letter, and `LOG_SCAN_LIMIT`, `cut`, `NoLineEnd` and the statements SC1 to SC4 go.
- **A5.** A link at the place of a log is an error, and a link at a folder on the way is followed. With 110 and 111 (links are followed) and 114 (none is followed) the crate then has three answers to one question.

### Left behind

Nothing in the source tree. Everything below is under the git-ignored `target/design-112/` of the worktree, about 520 MB, and `cargo clean` in the worktree takes it; nothing was deleted and nothing needs `rm`.

- `proto/` (the prototype: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/reader.rs`) and `proto-target/` (its build output, 289 MB).
- `scratch/` (230 MB): 219 small files `case-*.log`, and four large ones, none above 1 GB: `big-small-lines.log` and `big-1000.log` (72 000 011 bytes each), `zeros-0.log` (67 108 875 bytes) and `zeros-1.log` (67 108 876 bytes), the last two sparse.
- The outputs `build-1.txt` to `build-5.txt`, `values-1.txt`, `big-1.txt`, `big-2-debug.txt`, `big2-debug.txt`, `extra-1.txt`, `extra2-1.txt`, and two extracts of the board, `board.md` and `board-112.txt`.

No process of this session is left: `pgrep -fl proto112` shows none.
