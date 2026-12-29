Verdict: approved

# 111-state-workflows: code review 1

Reviewed at head `0ce2e88`: the local diff `git diff origin/main...HEAD` (merge base `353f3be`), and in it the product code of the last commit: `crates/pero-state/src/workflow_store.rs`, `file/workflows.rs`, `file/workflows/tests.rs`, and the additions to `error.rs`, `lib.rs`, `file/layout.rs` and `file.rs`. Read against `spec.md`, `test-cases.md`, both design reviews, `notes.md`, `CLAUDE.md`, the concept sections on the data root, the workflow version, pausing, intervals and access, and the code of `pero-contracts` and `pero-platform` that the crate calls.

No P0, P1 or P2 finding. Four P3 findings follow, for the backlog. The code does what every numbered statement of the specification says, in the order that AC7 and RM2 give, and nothing was found that the specification does not ask for. Finding 1 is the one to read: it is the only place where a file that the specification does not name can be removed, and it needs a link that somebody put below the data root by hand.

The sections follow the nine points of the main session.

## 1. Removals

The crate removes with one helper, `Io::remove_file` (`file/io.rs:147`), which calls `fs::remove_file`: one directory entry, never a folder (the system refuses), never anything below it, and for a link the link itself and not what it leads to. There is no `remove_dir`, no `remove_dir_all` and no rename that serves as a removal anywhere in the crate. The new code calls the helper at five places.

| Line of `file/workflows.rs` | Path, and what it is built from | Looked at before | A failure |
| --- | --- | --- | --- |
| 296, `change_with_audit` | `DIR/audit/<number in ten digits>.json`, from the space name, the workflow name and a `u32`: one more than the greatest record name of the listing, of whatever kind | The folder was listed, and the write of this very path by this call succeeded: line 294 returns before the removal otherwise. Nothing had the name, because the number is above every name of the listing | Dropped; the failure of the change is returned (AC8, RM3) |
| 323, `clean_copies` | `DIR/v<version>.yaml`, from the two names and the `u32` that a listed name parsed to. A copy name has one spelling (`layout.rs:180`: no sign, no leading zero, digits only), so the path is the listed entry | The entry is a regular file by the listing, which follows no link, its name is a copy name, and it is not the version to keep | Dropped (AC8, RM3). A failed listing removes nothing |
| 535, `remove` | `DIR/accepted.json`, from the two names | The read of this file gave a whole record of this place or a damaged one; the tombstone and the audit record are written | The audit record is removed again, and `Storage(Remove)` with the path is returned |
| 645, `remove_paused_state` | `DIR/paused.json`, from the two names | Nothing, as SD6 says: whatever the file holds, whether or not the workflow exists | `StorageError::Remove`; a missing file or folder above is `Ok` |
| 666, `remove_last_interval` | `DIR/last-interval.json`, from the two names | As above | As above |

- **Can a name reach the layout that is not a checked contract type?** No. Every function of the layout for a workflow takes `&SpaceName`, `&WorkflowName` and a `u32` (`layout.rs:118–170`). A name of a listing never becomes part of a path: `workflow_of_folder_name` goes through `WorkflowName::new`, and a copy and an audit record go through their number. The name rule (`^[a-z0-9][a-z0-9_-]{0,63}$`) has no dot and no slash, also for a name read from a document, and a document's names are only compared with the place, never used for a path.
- **A version number** is a `u32` in a fixed name. A record with the version 0 or 4294967295, written by hand, names `v0.yaml` or `v4294967295.yaml` in `DIR` and nothing else.
- **A damaged record** is removed as `accepted.json` of its own folder (line 535), after its bytes are kept as the tombstone.
- **A link in place of a file.** At `accepted.json`: the read follows it, and a removal takes the link and not its target, by the rule of the system for the helper (not run for this file; run for `paused.json`); for a link that leads nowhere the removal answers `Absent` and the link stays (frozen case 77). At a copy name: the cleanup passes it over by its kind (unit test, with a target outside the data root: link and target stay). At `paused.json`: the link goes, the target stays (unit test).
- **A folder in place of a file.** At `accepted.json` the read fails and nothing is removed (cases 43, 44). At a copy name the cleanup passes it over (case 28). At `paused.json` and `last-interval.json` the call fails with `Remove` and the folder stays with what is in it (case 74, unit test). At the name of an audit record it counts for the next number and is never removed (case 27d).
- **Another workflow, a run folder, a file outside the data root:** not reachable with any argument or any file content. Mutant M27 (the cleanup without the check of the kind) and M53, M54 (a removal that removes more) are caught. **The one exception is a link in place of a folder on the way to the file: finding 1.**
- **The two points of design review 2 (its finding 11).** `remove` returns `Removal::Absent` at line 508 after the one read and before any other file operation, and neither it nor anything else of the store makes the two removals of SD6 for the caller. No method awaits anything: each future is ready at its first poll (frozen case 2), so three calls that 221 makes without an await between them cannot be interleaved. Whether the delete command makes the two removals on `Absent` is 221’s to decide; nothing in the code or in its doc comments repeats the advice of the note. Finding 11 must still travel with the note for 221.

## 2. The order of the file operations, and a death between any two

The operations, as the unit walks observe them, are those of the specification:

- First accept: read `accepted.json` (AC1); read `removed.json` (AC6); create `DIR` with the folders above (AC7, 1); create `audit`, list it (2); write `v1.yaml` (3); write the audit record (4); write `accepted.json` (5); list `DIR` (6).
- New version: the same without the read of the tombstone, and one removal per older copy at the end.
- The same text from another source: read `accepted.json`; read the copy (AC4); create and list `audit`; write the audit record; write `accepted.json`. No cleanup.
- Removal: read `accepted.json` (RM1); create and list `audit` (RM2, 1); write `removed.json` (2); write the audit record (3); remove `accepted.json` (4); list `DIR`, remove the copies (5).

The base version is compared after the one read and before anything else (lines 340–363); the bytes of the record and of the audit record are made before the first storage step (410–415, 476–481, 512–524); the tombstone is the bytes of the read (506, 531). Every write is `Io::write`, that is `pero_platform::write_atomic`; there is no write in place and no lock.

Beyond the unit cases 29, 30, 34, 40 and 79, I ran the walk of design review 2 on the real code, as a probe appended to the unit tests for one run (section 9): eight start states (nothing; two versions; a removal between versions; removed; removed twice; a damaged record; a damaged record beside an old tombstone; a damaged tombstone), two calls one after the other, each an accept of a new text, an accept of the accepted text from another root or a removal, each dying at its n-th file operation or failing at that one alone, for n from 0 to 20, then one more accept of a new text without a base version. **63 504 runs.** In every one: after each step a new store reads `None` or a whole pair (and `Document` for `accepted.json` only where the start had a damaged record), the trail has nothing damaged, the workflow is listed exactly when `accepted.json` is there; the last accept succeeds with a version greater than every version that a record held or an accept answered before; and one copy is left, its own. 1 980 runs left a number out, which DM7 allows. No number fell back and none was given twice.

## 3. The flush (B8)

The code makes it no worse than the specification states. It performs exactly the file operations of AC4, AC5, AC7, RM2, SD1 and SD6 in their order and adds none: no second write of a file, no removal that the specification does not name, no truncation. The two places where a crash of the machine costs most are the ones the note for the person already names: the earlier copy is removed in the same call, right after the rename of the record (line 434), and the record is removed right after the tombstone is written (530–536). Finding 12 of design review 2 (a record that did not reach the disk gives its number a second time) holds for the code as for the design.

## 4. A damaged `accepted.json`

The way out of the approved design is there, with the errors of the specification.

- `read_for_change` (197–218) is the one place that decides: `ReadError::Invalid` is `Found::Damaged`; a newer format is `Document`; another place is `Misplaced`; a refused read is `Storage`. So only what DM1 calls damaged reaches the surviving count, at its three call sites (374, 384, 510).
- An accept with a base version over a damaged record returns `Document` with the path and the cause of the read (341–346), whatever the number. Without one it takes the number after the surviving count and answers `damaged: Some(path of accepted.json)` (373–377); beside a damaged tombstone `Some(path of removed.json)` (383–387). A removal answers `RemovedDamaged { path, version }` and keeps the damaged bytes as the tombstone (510, 531, 542–545). The reads return `ReadWorkflowError::Document` and repair nothing (79–82).
- Held by the frozen cases 22, 23, 43 and 68 to 71 and by unit case 79; the mutants M12, M13, M14, M31, M35, M36, M50, M59, M60 and M65 are all caught.

## 5. Contracts and rules

| Rule | Result |
| --- | --- |
| One writer per state file | The six changing methods are documented as the daemon’s alone (`workflow_store.rs:82–84`); nothing detects a second writer, as GN12 says |
| Format version in every state file | Every document is a `StateFile` written with `to_json` and read with `from_json`; the copy is the workflow text, byte for byte |
| Contract types | `SpaceName`, `WorkflowName`, `Timestamp`, `Actor`, `AcceptedThrough`, `ContentHash`; the version is a `u32` as in the contracts; a path is a `String` |
| `deny_unknown_fields`, `BTreeMap` | The crate defines no type that is read from a file; the documents are those of the contracts. No map in the new code |
| Errors | Three enums with `thiserror`, named `…Error`, the failing value in the fields, the cause as `#[source]` or transparent, none `#[non_exhaustive]`; variants, fields and messages are those of section 5.3. `StorageError` has its six variants; nothing of 110 changed in `error.rs` but the import line. Sizes below 128 bytes (unit test) |
| No `unwrap`, `expect`, `panic` outside tests; no `unsafe` | None. A text search of `crates/pero-state/src` finds neither of the two texts of case 81 of 010, and the only lint attribute is the `expect` of 110 on `create` |
| Time, printing, logging | No clock, no `log`, no print; every time is an argument |
| Interface | `WorkflowStore` has the twelve methods of section 5.2, no supertrait, no bound, and no path among its arguments. The paths in `Acceptance::damaged`, `Removal::RemovedDamaged` and the errors are for the log, as the specification says |
| Memory, restart | `FileStore` has no new member; making a store makes no file operation (unit test); the audit trail of one workflow is read only by `audit_trail` and by the surviving count |
| Crate rules L1 to L5 | No public module; every path in `layout.rs`; every file operation through `file/io.rs`, which is unchanged; no `Path` in a public signature |
| Manifest and lock | `git diff origin/main...HEAD -- Cargo.lock Cargo.toml crates/pero-state/Cargo.toml` is empty. Direct dependencies: `pero-contracts`, `pero-platform`, `thiserror` |
| Documentation | `cargo doc -p pero-state --no-deps`: no warning. The crate documentation says what section 4 asks |

The reviewer cases 64 to 67 of `test-cases.md` hold as read.

## 6. Tests

Every case of kind U has a unit test that fails when its rule breaks:

| Case | Test | Mutants that only show it, or show it too |
| --- | --- | --- |
| 29, 30 | The two walks of an accept, with the list of operations in the order of AC1, AC6 and AC7 | M25, M32, M37, M39, M40, M61, M62 |
| 31, 32 | The write of the record fails alone; it and the removal of the audit record fail | M24, M26 |
| 33 | One operation of the cleanup fails alone | M29 |
| 34 | A record that takes another source | M42, M47, M58 |
| 35 | The names of LY2 and LY3 and the paths of section 6, in `layout.rs` | L01 to L09 |
| 40 | The walk of a removal, and the removal of the record alone | M49, M52, M57 |
| 78 | A look that fails | M07, M66 |
| 79 | The two walks over a damaged record | M14, M15, M17, M22, M59, M65 |

The lists of the walks are the order of the specification, not a copy of the code: each entry is a statement (AC1, AC6, the steps of AC7 and RM2, AC4), and every mutant that changes that order is caught. One part of the lists of case 79 has no statement behind it: finding 3.

**Mutation pass:** 75 mutants, one change each, 66 in `file/workflows.rs` and 9 in `file/layout.rs`, against `cargo test -p pero-state` and `cargo test -p pero-acceptance --test state_workflows`. All compiled. **73 caught:** 9 by the unit tests alone (M07, M22, M26, M27, M37, M42, M59, L03, L06), 25 by the acceptance tests alone, 39 by both. **2 not caught:** M18, which is equivalent in outcome (the count reads once more a tombstone that was just found damaged), and M21 (finding 2). **None was caught only by a time limit.** The list with the failing tests of each is in `target/cr1-111/mutants.log`.

No unit test waits, reads a clock, opens a connection, starts a process or changes a file mode. Each works in a `tempfile::tempdir()`; the two paths “outside” are beside the data root inside that folder.

## 7. The frozen acceptance tests

`git diff --exit-code 5cfc7afa8b1f1ac7439dbc7bd6d7a0bc2f31c50e HEAD -- tests/acceptance/tests/state_workflows/` prints nothing and exits 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists the eleven added files of that folder and nothing else. All 95 tests pass.

## 8. What may differ on Linux

Nothing of this task ran on Linux; the code was linted for that target (section 9).

- **The kind of the system error.** The store tells apart only “nothing there” (and, for one folder, “already there”) from every other answer. A folder in place of a file is “is a directory” for a read on both systems, and for a removal “operation not permitted” on macOS and “is a directory” on Linux; a path below a plain file is “not a directory” on both. The Linux half is what the system documents and what design review 2 relied on; it was not run. None reads as “nothing there”. No test compares a kind or a text of a system error: the unit tests compare the variant and the path (`storage`, `tests.rs:292`), and a text search of both test trees finds no `ErrorKind`, no `kind()` of a cause and no `raw_os_error`.
- **A rename over a folder, a folder at the temporary name.** Refused by `write_atomic` on both systems (frozen tests of 014). Only the frozen cases 27, 75 and 76 rely on it; no unit test does.
- **The order of the entries of a folder.** The store sorts the names and the numbers it returns, takes a greatest number where it counts, and removes copies in the order of the listing, where no outcome depends on it. No unit test depends on the order: where one operation of a cleanup fails alone (case 33) there is one copy to remove, the looks of case 78 are made in the sorted order, and the trees are compared as sorted maps. M06 and M08 (no sorting) are caught on this machine too.
- **The case of file names** differs between the two systems, and one unit test builds a different state on each: finding 4. It passes on both by reading.
- The unit test of the error sizes assumes 64 bits.

## 9. What was run

All on macOS with the pinned toolchain, each under a time limit, the outputs under `target/cr1-111/`. No run hit its limit; `pgrep -fl pero` found no process of this session afterwards.

| Command | Result | Output |
| --- | --- | --- |
| `scripts/check.sh` | exit 0, “all checks passed”; 1 114 tests passed, 0 failed, 0 ignored | `check.log` |
| `cargo test -p pero-state --locked` | 30 passed | `unit.log` |
| `cargo test -p pero-acceptance --test state_workflows --locked` | 95 passed | `accept-state_workflows.log` |
| `cargo test -p pero-acceptance --test state_runs --locked` | 76 passed | `accept-state_runs.log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | The first run was answered from the cache: `Finished` in 0.24 s and no crate checked. After `cargo clean -p pero-state -p pero-acceptance --target x86_64-unknown-linux-gnu` the second run printed `Checking pero-state` and `Checking pero-acceptance` and exited 0. So the two crates of this task were really linted for Linux; the others came from the cache of the same head | `clippy-linux-1.log`, `clippy-linux-2.log` |
| `cargo doc -p pero-state --no-deps --locked` | no warning | `doc.log` |
| The mutation pass | section 6 | `mutants.py`, `mutants.log`, `mutant-<id>.txt` |
| The two probes | section 2 and finding 1 | `probe.rs`, `probe-run.log` |

`git merge-tree --write-tree HEAD origin/main` (main at `3c43189`) reports no conflict. With two dots, `git diff --stat main -- Cargo.lock` shows the one line that task 131 added on main; case 60 of `test-cases.md` is written with two dots, so the integration tester will see that line until the publish step has merged main.

## Findings

All P3, for the backlog.

1. **P3. A link in place of a folder on the way to a file is followed, also by the removals.** `crates/pero-state/src/file/workflows.rs:645`, `:666`, `:323`, `:535`; `file/io.rs:156`. `spec.md` LY4 (“a link where the folder of a workflow would be” is “left alone and ignored”), GN5, GN10, SD7, RM5. `workflow_names` leaves such a link out, as RD3 says. Every method that is given the name goes through it. Probe, in a temporary folder: with `workflows/team/linked` a link to the folder of the workflow `billing`, `remove_paused_state(team, linked)` answers `Ok(())` and the paused state of `billing` is gone; the accept, the removal and the reads of `linked` are refused with `Misplaced`, because the record there names `billing`. With `workflows/team/out` a link to a folder beside the data root, `remove_last_interval(team, out)` removes `last-interval.json` in that folder, and `accept_workflow` for `out` writes its record, its copy and its audit folder there and its cleanup removes a file `v3.yaml` there. A link at `workflows`, at `workflows/<space>` or at `DIR/audit` was not probed; the system follows it by the same rule.
   - Why it is P3 and not more: no argument and no file content of the interface produces such a link. The store makes none, and only the user of the daemon can write below `workflows`, who can remove those files without the store. The specification names a link in two places only, at `accepted.json` (GN5) and in a listing (LY4, RD3), and the frozen tests hold no more. Every path-based store behaves so, the merged `RunStore` of 110 included, and a data root that is itself reached through a link must keep working, so “refuse every link” is not the answer.
   - What to do: one design decision for the whole crate, before 113-state-prune removes folders: either LY4 says that “ignored” speaks of the listing, or the changing methods refuse a `DIR` that is not a folder. It changes the count of file operations of section 2 of the specification, so it is not a fix inside this task.
2. **P3. No test fails when the surviving count ignores `workflow_accepted` events.** `crates/pero-state/src/file/workflows.rs:249–253`; `spec.md` DM2, third source; `test-cases.md` 69 (c). Mutant M21 passes all 30 unit tests and all 95 acceptance tests: in case 69 (c) the greatest number comes from the `workflow_deleted` record, and everywhere else a copy name names the same version. The code is right. One assertion closes it: `EMPTY` with one audit record `acc(0, alice, 9, Y1, Apply)` gives the version 10.
3. **P3. The walks of case 79 fix an order that no statement gives.** `crates/pero-state/src/file/workflows/tests.rs:659–674` and `:735–749`; `spec.md` DM2 (“Counting lists `DIR` and `DIR/audit`, reads the tombstone and the audit records”). The five operations of the surviving count are listed in the order of the code. A harmless change inside the count, such as reading the tombstone last, fails both tests. A comment that this part is not the order of a statement would do.
4. **P3. One bystander of the cleanup test is the copy itself on macOS.** `crates/pero-state/src/file/workflows/tests.rs:840–848`; `spec.md` LY2 (`V1.yaml` is no copy name); `CLAUDE.md`, “Tests” (macOS is covered locally). The volume of this machine ignores the case of file names, so writing `DIR/V1.yaml` by hand writes the bytes `kept` into the accepted copy `v1.yaml`, and no separate entry exists. The test still passes, and by reading it passes on Linux, where `V1.yaml` is a file of its own that must stay. So that one name is checked on Linux only, and on macOS the state of the test has a copy with a wrong hash that nothing reads. A name that differs in more than its case, as `w1.yaml`, behaves the same on both.

## For the board and the person

- Finding 1 wants a designer’s sentence, and it concerns 110 and 113 as much as this task. It blocks nothing here.
- Finding 11 of design review 2 (the note for 221) is open as before and is not a matter of this code.
- The open point B8 stands as the specification states it (section 3).

## Scratch files and what was touched

- Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/111-state-workflows/target/cr1-111/`, 2.7 MB, ignored by git; they go with a `cargo clean` of the worktree or with the worktree: `check.log`, `unit.log`, `accept-state_workflows.log`, `accept-state_runs.log`, `clippy-linux-1.log`, `clippy-linux-2.log`, `doc.log`, `mutants.py`, `mutants.log`, `mutants-run.out`, the 75 files `mutant-M01.txt` to `mutant-M66.txt` and `mutant-L01.txt` to `mutant-L09.txt`, `probe.rs`, `probe-build.log`, `probe-run.log`, and the empty file `CaseProbe.txt`.
- `target/doc/` of the worktree, from `cargo doc`: build output.
- `cargo clean -p pero-state -p pero-acceptance --target x86_64-unknown-linux-gnu` removed 519 MiB of build output of the Linux target, so that the lint compiled; nothing else was cleaned. `target/dev-111/` of the developer is as it was.
- The trial `git merge-tree --write-tree` left a few unreferenced objects in the object store; it changed no branch and no file.
- Source files: each mutant and the probes changed one tracked file (`file/workflows.rs`, `file/layout.rs` or `file/workflows/tests.rs`) for one run, and `git checkout -- <file>` put it back each time; `git status --porcelain` was empty after every mutant and is empty now. No mutant built a path outside `<data root>/workflows/<space>/<workflow>/` of a temporary folder of a test, and none was made in `pero-wrapper` or `pero-platform`.
- No signal was sent, no `rm` was run, nothing was pushed. Nothing is running.
