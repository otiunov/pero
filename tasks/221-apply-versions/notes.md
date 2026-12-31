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

## Answers to design review 1

Design iteration 2. The review ruled that the design stands: the three departures from earlier advice are right, “one step” holds with the `FileStore`, the task is one pull request, 163 goes to the board and 224 does not. So no decision changed. What changed is the test cases, some wording, one small public method, and one question that is passed on.

### The findings

1. **P2, the cases 65 and 89 depended on scheduling and did not see the fault they are there for.** Both are rewritten without a watcher and without a second future. `REC` notes with every call the number of the poll of the command's future during which the call was made; the case counts the polls itself, through `counted` (`test-cases.md`, “The poll number”). Case 65 (a): on the runtime of the cases 43 to 45, with the pool held, the apply is polled 50 times, the gate opens, and the four store calls of a create over leftovers have one poll number, greater than 50. Case 65 (b): on the ordinary runtime, a create over leftovers, a replace, an unchanged apply that changes the root and an apply with a base version each have one poll number. Case 89: a delete is polled once by hand and is complete, with its three calls at the poll number 1, and the same for a delete of nothing. The specification says what the cases check: ST4 (all the store calls of an apply fall into one poll of its future), DL2 (a delete awaits nothing but its store calls, so with a `FileStore` its future is complete at its first poll) and D11. The table “Which statement is held by which case” gives ST4 to 65, 68 and 89; the cases 64 and 90 stay and hold GN6 only, as the review said. The runs are below.
2. **P3, a check that leaves out the pools, the `PATH` or the default notifications.** Taken. Case 49 has three more parts: (c) a text that names a pool of the space and starts with a program that only a folder of the space's `path` holds answers `created`, and two findings in `DEV`; (d) and (e) a default command of the space, in `notify_failed` and in `notify_recovered`, whose program is not found refuses the file with a finding at `notify_failed.0` or `notify_recovered.0`. With the fault seeded (a check built with no pools, an empty `path` and no default command) each of the three parts fails.
3. **P3, A1 and the one pause that is forgotten without a delete.** Taken. One passage in A1 (specification, section 14, and `docs/open-questions.md`) and one note for 302 (section 13): a folder-managed space that is changed to `api` while the file of a paused workflow is missing.
4. **P3, the way out before the path in `DamagedRecord`.** Taken. The text is now `the record of the workflow <workflow> is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file <path>` (specification 5.2 and 5.3, with a sentence on the order; the cases 15 and 76). Case 27 has a second value: with a path of 5,000 letters the cut message still holds the way out.
5. **P3, a source root with control characters.** Decided: this task refuses no source root that `validate()` of the contract accepts, and passes the question on. New: decision D22 and assumption A17, for the person (specification, sections 2 and 14; `docs/open-questions.md`); the question for 016 Q13 in section 12, “Needed in a contract”; and in section 13 one note each for 152 and 153, for 161 (the dashboard pages) and for 200, and one more sentence in note 7 for 300. No frozen case holds that such a root is accepted, so a contract that later refuses it changes no test of this task.
6. **P3, X1 of 220.** Taken, and G4 with it. Section 3 of the specification says that X1 of 220 (“and nothing else”) and G4 of 220 (“the crate writes no log”) end with this task, what holds from now on, and that no frozen test holds either; WS1 and section 10 point there.
7. **P3, a failed delete that removed the workflow.** Taken. `DeleteError::removed(&self) -> bool`, `true` for `Damaged` and `Leftover` (specification 5.2, statement ER7; note 3 for 300 and the note for 231 use it). The cases 20 to 25 check it for every value built by hand, and the cases 85, 94, 95, 97 and 98 for errors of real calls.
8. **P3, DM4 and a tombstone that cannot be used.** Taken as a statement of its own, DM5, with a sentence in D14, and the new case 110: a tombstone of a newer format with both leftovers by hand; an apply with a base version answers `conflict` and a delete `not_found`, and neither changes anything; an apply without a base version answers `internal` with the path of the tombstone, and both leftovers are gone.
9. **P3, case 4 took its configuration from another test target.** Taken. The configuration `LAB` stands in `test-cases.md` with its two files, its four variables and the value that `TargetSpace::of` must give; each of the eight members differs from its empty value and from the default. Case 5 uses it too.
10. **P3, “as any user, root included”.** The five cases no longer rest on the system: the removal that fails is made by `REC` with a failing method (`remove_paused_state`, `remove_last_interval`, also both), which answers `StorageError::Remove` with a path of its own. So there is no user for whom they cannot hold, and no case needs a condition or a `did not run`. The head of `test-cases.md` now says what the cases rest on and what was tried: an ordinary user, nobody as the user id 0. What is no longer frozen here is that the `FileStore` answers `StorageError::Remove` when the system refuses a removal; that is a statement of 111, and it was run in the old form by the design on macOS and by the review on Linux.

Section 12: 163 stays, with the dependency as the review wrote it (221 merged; 152 and 153 do not wait). 224 is no longer in the table of the split; it stands under “A proposal for the person, not a task”.

### What was run

A second throwaway crate, `target/design2-221/proto/`: the library of iteration 1 with the new text, `removed()` and six faults behind features, and `tests/steps.rs` with nine scenes. Every root of a scene is a temporary folder below `target/design2-221/tmp/`; no `pero` process was started. macOS, 12 processors, an ordinary user, a debug build; every program ran under an alarm. The outputs are in `target/design2-221/runs2/`.

- **The rewritten cases under load, without a fault.** The four scenes of the cases 65 (a), 65 (b) and 89 (once outside a runtime and once, as the document writes it, inside the local runtime of an async case), 500 rounds each, with 0, 16 and 48 threads that spin: in every one of the 6,000 rounds the expected outcome, and no other.
- **The faults, seeded again.** One `tokio::task::yield_now().await` at each of five places, 300 rounds each with 0 and with 16 spinning threads. In every round the case that is there for the fault fails:

  | The yield | Case 65 (a) | Case 65 (b) | Case 89 |
  | --- | --- | --- | --- |
  | Between `accepted_record` and the removals of an apply (the review's first) | fails | fails for the create | |
  | Between the removals and `accept_workflow` (the review's second) | fails | fails for the create, the replace and the unchanged apply | |
  | Between `remove_workflow` and the removals of a delete (the review's third) | | | pending after one poll, one call made |
  | Between the two removals, in an apply and in a delete | fails | fails for the create | pending, two calls made |
  | Before the first store call of a delete | | | pending, no call made |

  A cell without a text: the fault is not in the code that the case runs, and the case passes.
- **The new parts.** Case 49 (c) to (e), with and without the fault of finding 2; the cases 73, 74 and 95 to 97 with the failing methods; case 110 in the order of the document; the text of the cases 15 and 76 and the cut of case 27; `removed()` of the seven variants; the configuration `LAB` with the value of case 4 and the comparison of case 5; both error types are still 88 bytes. Every expected value of the changed cases comes from these runs.

Not run: Linux, the user id 0, a release build. On Linux the review ran the forms of iteration 1. The rewritten cases take one thing from the system that the old ones did not, the mode of a file that case 49 makes, and they no longer take the answer of the system to the removal of a folder; nothing in them is known to differ between the two systems, and that is a reading, not a run.

### Leftovers

`target/design2-221/` in the task worktree, which git ignores: the sources of the prototype (`proto/`), the outputs of the builds and runs (`runs2/` and the text files beside it), and the empty folder `tmp/`; 392 KiB. The build output of the prototype was cleared with `cargo clean` for that crate. The rest goes with `cargo clean` in the worktree or with the worktree; nothing needs `rm`. `target/design1-221/` is as it was.

## Design review 2

The review is `design-review-2.md`. This section only records what the review left behind and could not remove with the commands of “Cleanup”.

### Leftovers

- Docker, from the two Linux runs of the review: the folder `/tgt/dr2` in the volume `pero-linux-target-221` (the build output of the reviewer's probe), and the folder `/e/dr2-221` with an empty folder `tmp` in the volume `pero-linux-ext4`. No container is left: every run was `docker run --rm`.
- `target/dr2-221/` in the task worktree, which git ignores: the sources of the probe, the logs and the two container scripts, 492 KiB. The build output of the probe on macOS was cleared with `cargo clean` for that crate. `cargo clean` removes the rest with the rest of `target/`; nothing needs `rm`. `target/dr1-221/` of review 1 is as it was.
