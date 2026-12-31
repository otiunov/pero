# 221-apply-versions: notes

## Design, iteration 1

### What was read

`CLAUDE.md`, `.claude/agents/designer.md`, `docs/concept.md` (whole), and the specifications this task builds on: 220 (whole; sections 12, 13 and the note for 221), 016 (B21 to B43, sections 7 and 11), 013 (B1 to B7), 111 (whole; sections 6, 7, 12), 156 (5.4 and the statements tagged `[shown]`), 140 (section 14), 134 and 101 (their notes for 221), 014 (B8, AW11), 150 (N3, Z4, A5), 131 (D21, D22, the reserved name, and the note for 221 and 222 in its section 10), 012 (its note for 221 and 222). Code: `crates/pero-preflight/src`, the workflow store of `pero-state` and its errors, `pero-access` (`Admitted`, `Identity`, `Scope`), the API types of the three commands in `pero-contracts`, `pero-config` (`Space`, `Config`, `SecretProvider`), the clock. The board was read for the neighbours of this task (152, 157, 222, 223, 231, 300, 303, 304) and for the free ids.

### The prototype

A throwaway crate with a workspace of its own, outside the workspace members: `target/design1-221/proto/`. It holds the interface of section 5.2 of the specification, built against the real `pero-access`, `pero-config`, `pero-contracts`, `pero-preflight` and `pero-state`, and 18 scenes in `tests/scenes.rs` and `tests/more.rs`. Every root of a scene is a temporary folder below `target/design1-221/tmp/`; no `pero` process was started. The outputs are beside it: `proto-scenes.txt`, `proto-scene11.txt`, `proto-scene12.txt`, `proto-more.txt`, `proto-more-j.txt`.

What it showed, and where the two documents quote it:

- The interface compiles, and `cargo clippy` with the lint set of the workspace passes. It failed once: with `source: StorageError` in the two `Leftover` variants both error types were 128 bytes, and `clippy::result_large_err` fires at 128. With `Box<StorageError>` both are 88 bytes. This is statement ER6 and case 28.
- Every expected value of `test-cases.md` of kind A comes from a run of a scene, with these exceptions, which follow from statements of 111 and were not run: the apply with a base version over a record of a newer format (case 78, second action; 111 DM6), and that the workflow is as it was after `AuditFull` (case 81; 111 RM3 and AC8).
- The call lists of section 6 (ST3, DL2) were recorded with a store that wraps the `FileStore`.
- The check runs on the blocking pool: with the one thread of a pool of one held, an apply stays pending over 200 polls, makes no store call and leaves no data root; a dropped apply leaves none either; and the time of the record is the time after the gate (cases 43 to 45).
- One step: a second future in the same `join!` sees the state before the first store call and after the last, and nothing between (cases 65 and 89).
- The examples E1 to E5 of the specification are the JSON that scene 12 printed.

What it does not show:

- **Linux.** The design ran on macOS only. The cases 73, 74 and 95 to 97 rest on the system refusing to remove a folder with the call that removes a file. macOS answers “Operation not permitted”; Linux answers `EISDIR` for `unlink` of a folder. Both are errors that `FileStore` returns as `StorageError::Remove` (`crates/pero-state/src/file/io.rs`: only “not found” is taken as success), and the cases compare the variant and the path, not the cause. Not run on Linux by the design.
- A volume that hangs and a crash of the machine: section 7 and D17 of the specification argue from 220 T3 and from 014 AW11; nothing was run.

### The eight notes of the main session

1. *No removals on `Removal::Absent`; nothing awaited between the three calls of a delete.* D9, DL2, DL3; cases 85, 86, 88, 89; reading case 68.
2. *A paused state left for a name without a record.* The design does the opposite of the stub: an apply that creates a workflow removes the leftovers first (D10, ST3, PS1; cases 65, 69, 70, 77). A1, for the person. A removal by the reload keeps both, and an accept by the reload does not clear (note for 222).
3. *A workflow file cut short can still parse.* This task reads no workflow file and no accepted copy from disk: the text and its hash come from the request. Readers of the copy go through `accepted_workflow`, which compares the hash at every read, and an apply of the accepted text writes a cut or missing copy anew (D18, section 7; case 82).
4. *A machine crash after an accept.* D19 and section 7: the design assumes that the text can be applied again from where it came from; no flush and no second copy. A10, for the person.
5. *No bound on checks in flight.* Passed on, with three reasons, to a proposed task `224-preflight-check-bound` (D17, section 12). A5, for the person. What this task does guarantee: a check that hangs has written nothing and holds nothing but its thread and its connection (CK3; cases 43, 45).
6. *Control characters and the stack.* `check_file` runs only inside `spawn_blocking`, with the default stack (D5, CK2; case 43, reading case 51). The crate logs one line, with names and a path of the store, and never a text of a request (D16, LG1, LG2; cases 50, 75, 99, reading case 100).
7. *Sources behind a replaced link.* The functions open nothing below a source root or a spaces root; the only questions to the file system are those of `check_file` (kind and mode of paths). No reader is designed, and nothing is needed from 136 (D18).
8. *What is handed to 152, 222, 300 and the others.* Section 13 of the specification.

### Where the design departs from earlier advice

- 111, section 12, advised the two removals also on `Removal::Absent`. Not taken (note 1 of the main session; 013 B6). The gap this leaves, a delete in which the daemon died, is closed by D10.
- 111, section 12, advised that a delete reads `accepted_record` first and refuses a damaged record without removing. Not taken: D13, A3, for the person.
- The stub of 156 answers `conflict` when there is no next version and lets a created workflow adopt a leftover pause. Section 9 of the specification lists the differences; `163-api-stub-apply-align` is proposed to bring the stub in line.

### For the design review

The points that carry the most weight, in the designer’s view:

- D10 with ST3: the clear before the accept, only without a base version and only when `accepted_record` answers `Ok(None)`, and the claim that every error after the clear is `internal` (D12, ER3; case 80).
- D13 and DM3: a delete that removes and then answers `internal`.
- D17: no bound, and whether the three reasons hold.
- D2 and FR1: a second look at the admission inside the functions, against 140’s “do not decide who may do what”.
- D3: `TargetSpace` as a new owned type beside `CheckEnvironment`, because of the blocking thread and the system space.
- D11 and A14: “one step” resting on 111 GN3.

### Leftovers

Nothing in the source tree. Everything the design wrote besides the four documents is below `target/design1-221/`, which git ignores: the prototype, its build output in `proto-target/`, the outputs of its runs, extracts of other specifications (`refs-*.txt`, `board*.txt`) and the empty folder `tmp/`. `cargo clean` removes all of it with the rest of `target/`; nothing needs `rm`.

## Design review 1

The review is `design-review-1.md`. This section only records what the review left behind and could not remove with the commands of “Cleanup”.

### Leftovers

- Docker, from the Linux runs of the review: the volume `pero-linux-target-221` (the build output of the reviewer's probe), and the folder `/e/dr1-221` with an empty folder `tmp` in the volume `pero-linux-ext4`. No container is left: every run was `docker run --rm`.
- `target/dr1-221/` in the task worktree, which git ignores: the sources of the probe and the logs, 272 KiB. `cargo clean` removes it with the rest of `target/`; nothing needs `rm`.
