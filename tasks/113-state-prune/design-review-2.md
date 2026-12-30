Verdict: approved

# 113-state-prune: design review 2

Reviewed: `git diff 30b3f31 04acad8` (the specification, the test cases, `notes.md`, the section `## 113-state-prune` of `docs/open-questions.md`) against `design-review-1.md`, the concept, `CLAUDE.md`, the merged code of `pero-state` and `pero-platform`, the frozen case 81 of 010, and the documentation and source of `std::fs::remove_dir_all` in the pinned toolchain 1.101.0. Four probes ran on macOS (APFS). Nothing ran on Linux, and nothing as root.

Result: the P0, the P1 and the three P2 findings of review 1 are resolved. No finding of P0, P1 or P2 is open. Seven new findings are P3 and go to the backlog; two of them are what is left of finding 1 (a), and the sections for the later steps and for the person carry what they mean in practice.

## The findings of review 1

| Finding | State | How I checked |
| --- | --- | --- |
| 1 (a), P0: a folder above the run swapped during a call | Resolved in the second of the two ways review 1 named: bounded and said. Left: N1 and N2, both P3 | Point 1 below |
| 1 (b), P0: a run renamed while its marker is there | Closed | Point 2 below |
| 2, P1: the size is not a size on disk | Closed: `TreeSize::on_disk` | Point 3 below; probe `blocks` |
| 3, P2: a rerun loses the output it reuses | Closed as asked: said (D22), put to the person (A10, three choices), the note for 203 fits 012 | Read against 012 and the concept |
| 4, P2: case 74 | Closed | Ran the command: outside files named `tests.rs` the one match is `src/file/io.rs:217` |
| 5, P2: names that are not UTF-8 | Closed: case 92, kind U, in the form of case 53 of 114 | Read against `src/file/history/tests.rs` |

The twelve P3 findings, one line each:

- 6: taken. Section 9 says what a call that reads two files can see; notes for 151 and for the backlog of 114.
- 7: taken. PR4 answers `Kept(Absent)` when the weighing finds nothing; PW5 names a look.
- 8: taken. The sentence on logs is limited to attempts with an end time.
- 9: taken. Section 12 has the two rules for 200, 201 and 210; D7 and section 9 name them.
- 10: taken, all four parts.
- 11: taken. A walk from a time starts one second earlier, and the reason is right.
- 12: taken. The numbers for 525 000 run folders are in section 10 and A14; the cleanup has its own selection.
- 13: taken. "From the merge of 113", and the record is section 3.
- 14: taken. T5 and case 36 hold a guard.
- 15: taken but for PZ3, PT3 and PT4, which stay by reading with a reason I accept. PW6 is case 46, PS6 case 86, PS8 without `ACTIVE` case 88, PO7 and the "gone" half of PW5 case 93, PT1 on a runtime case 2.
- 16: taken. The weight and the tree removal do not stop at a mount point.
- 17: taken. A15 says that the listing assumption is checked nowhere and why that is harmless.

## New findings, all P3

**N1. P3: the bound of D21 rests on two premises that are worded as facts, and its cost is not told.** References: D21; PK5, third case ("a process that can write below the data root has the rights of that user already"); section 12, "Who runs it" ("the user of the daemon, which owns the data root"); A16. 110, A12: files and folders get the permissions that the mode mask of the daemon leaves.

The bound holds exactly when (p1) the owner of the top folder of the data root is the user the daemon runs as, and (p2) the folders of the layout keep the modes the daemon gave them. Under p2 the modes are the same everywhere, so whoever can write one layout folder can also replace an accepted copy below `workflows` and has the daemon's rights, which is the argument of D21. A16 records p1 as an assumption in its second sentence; D21 and PK5 state both as facts.

- Where p1 fails, because another user made the top folder (a mount point, a folder made with `sudo` and opened with a group bit, a folder bound into a container): the cleanup of the built-in workflow is refused every night with `NotOwner`, so nothing is ever cleaned; and the cleanup passes for that other user, root in the usual case, for whom the bound does not hold. The rule fails closed for the daemon's own cleanup, and the open half needs a person to run the command as that other user.
- Where p2 fails, because a step or a person opened a layout folder for other users: a user with write access at the level of a workflow folder or above can already make the daemon run a command (it can swap the folder of a run that is about to start), so nothing is gained; a user with write access only to the folder or the `steps` folder of a finished run can lead `remove_run_logs` to files with a log name in a folder of its choice.

Would resolve: PK5 and D21 word the sentence as the premise it is; A16 tells the person the cost (the section for the person below does); section 12 gets a note for 300 and 232 that the daemon makes or owns its data root and says so at its start when it does not, and for 230 that `NotOwner` must be loud. A variant worth the person's eye: compare the user with the owner of `runs` and `active`, which the daemon made, in place of the top folder; then the rule follows the user that writes the layout wherever the top folder came from.

**N2. P3: the weighing walks by path, and that is missing from PK5.** References: PK5, second case ("the same holds as for a tree that lies still") and the list of the third; S6 ("listed, weighed"); PK1; section 4, *weigh*.

*weigh* and `runs_size` descend by path. A folder inside the tree that is swapped for a link after its look is gone through: the probe `weighswap` listed and added up the files of the folder beside the data root. Nothing is removed there, only listed and weighed. But `runs_size` also walks the runs whose steps still write, and a step may replace a folder of its own output with a link, as the concept lets it; so the second case of PK5 is not exact for the size, and the list of "folders above the last part" in the third omits the folders inside a tree that is weighed. The effect is a size that is too large for one night, after which a size rule removes more runs than it had to. The same reading happens after a repeated look of PW2 has failed: the pass goes on through the swapped folder and removes nothing.

Would resolve: PK5 names it, and section 4 says that *weigh* takes the kind of a folder from its own look, the one that gives the blocks, and lists the folder directly after it, never on a kind that a listing reported earlier; then the window is one system call. The section for the developer below asks for exactly that, within what PK1 allows.

**N3. P3: `ACTIVE` is looked at when the sweep starts and listed after the whole pass over `RUNS`.** References: PW1, PW3, PK5. Between the look and the removal of a temporary marker file lies the weighing and the removal of every parked folder, which is what the repeated looks of PR3 and PW2 were added to avoid. One more look at `ACTIVE` directly before its listing would give these files the same. What can be reached is only a file with a temporary marker name, so this is small.

**N4. P3: A9 does not say that blocks shared by two files count for each.** References: A9; section 7. A clone on APFS and a reflink copy report their blocks in full for every file, like a file with several names, so `on_disk` can be more than the space that a removal gives back. One sentence in A9.

**N5. P3: case 85 names its cause for one of its two ways of failing.** A file system that reports blocks late but steadily fails the case at "at least 1 048 576" with no word on why; the message that the file system reports the blocks late should come in both ways. On APFS the case is steady (probe `blocks`).

**N6. P3: PG7, "following links at it", has no case.** A store built over a link to its data root, which 110, F2, allows, is in no case; the probe `owner` shows that the owner is then the folder's and not the link's. One unit case, or a line in case 91.

**N7. P3: a sentence stands twice in section 4** ("The documentation of `PruneStore` in `src/prune_store.rs` says for whom the store removes (PG7) and names the limit of PK5.").

## The seven points

### 1. Finding 1 (a)

The design does not close the swap. It bounds it, and I take the finding below P2: review 1 said what the second way had to hold (true statements, the assumption recorded for the person, the rule that makes it hold, repeated looks, a case that names the limit), and all five are there, the rule even in the store, where no caller can forget it. The only way out is not the platform task; 113 need not wait for it.

**(i) Is every "never" true as written, for the scope it names?** I reread sections 6, 8 and 9 for "never", "nothing" and "no".

- On removal, renaming and writing: yes. S1 to S5 speak of the paths the code builds and hold as written. S8 and PG7 hold as written: the three methods do nothing for another user, root included, by the rule and not by a special case. PN1 to PN5 and PN7 hold. PN2 is now exact (point 2). PN6 and S6 are scoped by PK5. In the first two cases of PK5 nothing outside is renamed or removed: a tree that lies still is refused at every level, and none of the daemon, the wrapper or a step puts a link in the place of a layout folder, while inside a tree that is removed the standard library goes through no link whatever a step does there. The third case names the limit truthfully for the rename and the three removals.
- Two sentences are not exact, and both are P3. In the third case of PK5, "a process that can write below the data root has the rights of that user already" is a premise (N1). In the second case, "the same holds as for a tree that lies still" does not cover the weighing of a tree that a step is writing, and the list of the third case omits it (N2); that concerns "listed" and "weighed", never "removed".
- The data root itself and the folders above it are outside the promise by D11 ("taken as given"; 110, F2). That is said, and right: whoever can replace the data root replaces `workflows` with it.

**(ii) Does a process that can swap gain anything?** When it is the owner, a step for example: no. Whatever the cleanup can be led to remove, the owner's home included, that process removes itself with one call. A swapper that is not the owner exists only where a layout folder was opened for others, because the daemon makes all of them with one mode mask (110, A12): with a mask that lets a group write, the group writes `workflows` too and has the daemon's rights, so nothing is gained; with one folder opened by hand or by a step, N1 says what is reachable, which is narrow. A folder of the mode 777 that a step leaves in its output is above no path that the cleanup removes by, and inside a removed tree the standard library is safe; it only matters for the weighing (N2). Steps run as the daemon's user in the first version; a child that a step starts as another user is such a non-owner and gets nothing more.

**(iii) The owner check itself.** One look at the data root that follows links: the owner of the folder is taken, not of a link to it, which is right, and the probe `owner` confirms it. Root is refused by the comparison itself; root passes exactly when root owns the top folder, which is right when the daemon runs as root and is the open half of N1 when it does not. The user is the effective one (`pero_platform::current_uid` is `effective_uid`), so `sudo pero prune` is refused and `sudo -u <owner>` passes. The data root can be swapped after the look only by someone who can write the folder above it; that is outside the promise (D11) and gives that someone the daemon in any case.

**(iv) The reading half without the rule.** Safe to leave. The three methods remove and write nothing. A reader with more rights than the owner can be led by a swap to list names, to read a file named `run.json` and answer a status and two times when it is the run state of exactly that address, and to add up sizes outside the data root; no content is handed out. 230 should ask the owner question before its first call of any kind; section 12 says "may".

**(v) The repeated looks.** They give a test something to state: cases 89 and 90 show that a swap before the repeated looks is found and leaves the data root and the second folder untouched, and case 95 reads that nothing stands between the last look and the operation. What comes after the last look cannot be shown safe by a test, and the coverage table says so. `remove_run_logs` and the temporary marker files have no repeated looks; the owner rule covers them exactly as it covers the rest, by rights and not by time, and what can be reached there is only a file with a log name or a temporary marker name. N3 is the one place where a look more would be cheap.

### 2. Finding 1 (b)

Closed. The order is `RUNS`, the space folder, the workflow folder, `DIR(r)`, `ACTIVE`, `MARKER(r)`, `RUN(r)`, the read, and `MARKER(r)` again before every answer of `Leftover`, `Damaged`, `Finished` and `Unfinished`. Against the writers of the merged store (`src/file.rs`): the marker is written once, in `create_run`, after the run folder and before every file of the run; it is removed after the finished state (W4), by `take_run` for a marker without a run state or with a finished one, and by a failed creation (N7). So when a run state was read and the marker is not there afterwards, the run was created whole and its marker was removed: it is over, and no marker comes again. A leftover with no marker at both looks is a creation between its folder and its marker, which has a run id of this moment, or what a dead creation left. A damaged `run.json` cannot be a write in progress, because the store writes through a rename. The row for a cleanup that is held up for the whole life of a run is right in all three outcomes. The counts are consistent: 8 looks and 1 read (PS10), at most 9 looks (PB2; the ninth is the look of PS5 when the file is gone at the read), 16 operations for `remove_run` (PR9), and the unit cases 56 to 62, 87 and 88 number them correctly, with and without `ACTIVE`.

### 3. Finding 2

`std::os::unix::fs::MetadataExt` is allowed in `pero-state`. The "Platform module" decision reserves `unsafe`, `cfg(target_os)` and calls beyond `std` and Tokio; this is `std`, needs no `cfg`, and the crate already uses `std::os::unix::fs::FileExt`. The frozen case 81 of 010 forbids only the words `unsafe_code` and `target_os` outside `pero-platform` (`workspace.rs`, lines 311 to 331). `pero_platform::current_uid` exists and is what the decision asks other crates to call.

"512 times the blocks" is right on both systems: Linux and macOS both count `st_blocks` in units of 512 bytes whatever the block size of the file system. A sparse file counts what is allocated, which is the right answer for a size on disk and one the lengths get wrong the other way. A folder counts its own blocks: none on APFS (measured), a block or more on ext4. A clone or a reflink copy counts in full for each file (N4).

Case 85 cannot be flaky on the systems the check runs on. It syncs every file, takes its own sum before and after the two calls of `size()` and fails with a reason when they differ, and asks only for inequalities of one mebibyte where a folder's own blocks could differ. Measured on APFS: the sum taken six times was the same, 1 056 768 bytes for 1 049 076 bytes of length in 10 entries; the file of 1 048 576 bytes reported 2 048 blocks before the sync, after it and after the close; before minus the weight removed was the size after, exactly. On ext4 a synced file has its final blocks; not run. On overlayfs not run. Where blocks come late it fails, as the head of the test cases says (N5).

### 4. Findings 3, 4 and 5

Closed, all three. Case 92 gives its verdict on Linux, where a refusal of a name fails it, and on macOS writes to standard error that it did not run and gave no verdict, as case 53 of 114 does. Its expected answers are right: one foreign entry, the folder whose name starts with a dot and the parked folder passed over, the weight and the removal with every such name in it.

### 5. The three changes no finding asked for

All three are right.

- *remove tree* says when nothing was at the path, and PW5 and PR6 define "gone" at a removal. The pinned documentation carries it: "The directory you are deleting must exist, meaning that this function is not idempotent", and "`io::ErrorKind::NotFound` is only returned if no removal occurs". By the source the path is looked at first and a missing one is that error. Measured on macOS, in both reviews: `Err(NotFound)` for a missing path, `Ok` for a folder, `Err(NotFound)` again. `remove_run` counts the weight when the parked folder is gone at the tree removal and the sweep does not; both are said, and D20 and A13 say that two cleanups can count twice.
- PW2 and PR4 on a repeated look: nothing there is `Kept(Absent)` or passed over, something else is `Kept(Blocked)` or a failure with `NotAFolder`, a refusal is `Storage`. Consistent with PW5 and with the error type.
- The documentation of `PruneStore` names the owner rule and the limit of PK5. Right, and case 95 reads it.

### 6. Anything the rework broke

Nothing. My own comparison of the two commits, statement by statement and case by case (`target/dr2-113/compare.py`, read-only), gives exactly the lists of `notes.md`: 91 statements and assumptions byte-identical, 31 changed, 5 new (D21, D22, S8, PG7, A16), none gone; 67 cases identical, 17 changed, 11 new, none gone; 57 A, 20 U, 8 C, 10 R; sections 5.2, "The runs, the oldest first", "Removing the logs of a run" and "The thread" identical. Only the four files changed, and in `docs/open-questions.md` only the section of 113.

The new statements agree with the rest. PG7 stands before PR1, PL1 and PW1 and agrees with PG6 (no data root: nothing to compare). `NotOwner` has the form the "Errors" decision asks. `on_disk` is the same in sections 5.1 and 7, PZ4, A9 and section 12, and the unchanged cases still hold because they compare `bytes` and `entries`. The owner rule is no access decision in the sense of the design rule on the authentication and authorization interfaces: `pero prune` is no caller of the API (016, A44), and the store compares its own process with the owner of a folder. The eleven new cases and the seventeen changed ones match their statements; the coverage table is right, with the gap of N6. Case 94 gives no match on main today, as it says.

### 7. The later steps and the person

The sections below are in their final form.

## For the acceptance test author

- The target is `tests/acceptance/tests/state_prune/`, with its own `support.rs`, and needs no line in `tests/acceptance/Cargo.toml`. It holds the 57 cases of kind A: 1 to 55, 85 and 86. Everything is in process and through the public interface: the names of section 5 from the root of `pero_state`, `RunStore` to make runs, `pero_contracts`, and `pero_acceptance::tree`.
- The target cannot compile before development, because the names of section 5 do not exist yet. Nothing of it runs until the developer has added them.
- Removal safety, section 6, T1 to T6, binds every test. Every store is built over `<own TempDir>/data`, after the helper has compared the canonical path of the parent of that root with the canonical path of the `TempDir` it holds. No path comes from an argument, an environment variable or the working directory, and none is built from `$HOME`, `/`, the repository or `target/`. A link "beside the data root" leads into a second `TempDir` of the same test, whose picture (every path with its kind, the bytes of a file, the target of a link) is taken before the action and compared after it. No signal, no process, no `rm`, no sleep, no clock.
- Two `TreeSize` values are compared in `bytes` and `entries`. `on_disk` is compared by case 85 alone, on files that the test synced with `File::sync_all`; a helper asserts of every `TreeSize` a store method answers that `on_disk` is a multiple of 512. In case 85 let both ways of failing say that the file system reports its blocks late (N5).
- Case 36 holds the guard of T5, which sets the mode back when it is dropped, at the path the folder has then. Run as root the case fails, as it must; nothing of this loop runs as root.
- No case of kind A can stage `NotOwner`: a test owns its temporary folder. Case 1 builds the value and compares its text; the refusal itself is the unit case 91.
- `Sweep` has no `PartialEq`: case 55 compares its fields. Where the system or `serde_json` names a cause, compare the variant and the paths, never the text or the kind.
- No case of kind A uses a name that is not UTF-8; that is the unit case 92.

## For the developer and the code reviewer

- Build what the specification says. The P3 findings change no behaviour; three of them say how to read a sentence, and the code reviewer checks them:
  - *weigh* takes the kind of every entry from its own look, the one that gives the length and the blocks, and lists a folder directly after that look. It never descends on a kind that a listing reported earlier (N2). It is not built on the helpers `list` and `each_entry`, which drop or rewrite a name that is not UTF-8; case 92 checks that on Linux.
  - The documentation of `PruneStore` names, beside the owner rule and the limit of PK5, the two premises of N1: the owner of the data root is the user the daemon runs as, and the folders of the layout keep the modes the daemon gave them.
  - The sentence that stands twice in section 4 is a slip (N7).
- The comparison of PG7 is the first file operation of the three methods that remove, and no reading method makes it. The user comes from `pero_platform::current_uid` in one private function of `src/file/io.rs`; the user id that a test can tell an `Io` exists only under `cfg(test)`. On a runtime the work gets `Io::default()` (`blocking::off_thread`), so a unit test that uses the switch, the action or the told user calls outside a runtime.
- The order of the looks is that of PS10 and PR9: 9 operations for `run_standing`, 16 for `remove_run`. Nothing stands between the three repeated looks, the rename and the tree removal, and nothing between the three looks and each tree removal of the sweep.
- *remove tree* tells "nothing was there" (`NotFound`) from every other refusal.
- Case 92 has the form of the unit test of case 53 of 114: a refusal of a name fails it on Linux; on another system it writes to standard error that it did not run and gave no verdict.
- Only the files of section 11 change; `src/file/history.rs` in visibility alone; `Cargo.toml` and `Cargo.lock` not at all. No new dependency, no `cfg(target_os)`, no `unsafe`.
- No look at `ACTIVE` is added beyond PW1 (N3 is for the backlog and would move the counts of case 64).
- Every unit test follows section 6 as the acceptance tests do. The actions of the cases 61, 62, 89, 90 and 93 move folders only inside the temporary folder of the test.

## For the integration tester

- The commands are the cases 69 to 75 and 94. Nothing of this task is reachable through the binary, so there is no case that starts a process.
- Case 74: outside files named `tests.rs` every match lies in `src/file/io.rs`; on main there is one, line 217. Case 94: the same for `current_uid` and `MetadataExt`; on main there is none. Case 75: no match in code.
- Cases 71 and 72: the frozen targets of 110, 111, 112 and 114 pass and are unchanged.
- On macOS case 92 writes to standard error that it did not run and gave no verdict. That is no failure; its verdict is the check on Linux.
- Case 85 fails on a file system that reports blocks late. On APFS and ext4 a failure is a finding.
- Cases 36 and 91 (b) fail when the tests run as root. Run nothing as root.
- Run only these commands. The tests remove only inside their own temporary folders; never run `rm`; what a failed test leaves in the system temp directory stays there and is recorded.

## For the person

Each is an entry of `docs/open-questions.md`, section `## 113-state-prune`, with the same letters for the choices.

1. **A2. What happens to a run that is not finished and has no marker?** It arises when the whole machine crashes in the seconds around the creation or the end of a run, or when a marker is removed by hand: some tens after a year of a crash a month. Assumed: the cleanup never removes it; it is reported by every cleanup and stands as running in every run list for ever. (a) As assumed: costs nothing now; the folder stays until someone removes it by hand, for which Pero has no command. (b) The cleanup takes it after a longer time, for example `keep_runs`: costs the one case in which the marker was lost and the steps still work. (c) The daemon finds and ends such runs: the clean answer, and a task of the run engine that is not on the board.
2. **A3. May the cleanup remove a run whose run state it cannot read?** Assumed: a damaged `run.json` goes like a leftover once it is an hour old and a rule says so; a newer format and the state of another run never go. (a) As assumed: a damaged run loses its logs, the evidence of what broke. (b) Never: such folders stay for good and are reported by every list and every cleanup. (c) A newer format goes too: after a step back, an older Pero deletes runs that the newer one could read.
3. **A4. A step can leave a folder without the write bit.** The removal then fails and leaves the renamed folder. Assumed: the store changes no mode; every sweep tries again and counts a failure, and the folder stays in the size, so a size rule removes newer runs to make up for it. (a) As assumed: such a workflow defeats retention for its runs. (b) The store gives the owner the write and search bits inside the folder it is removing and tries once more: about 30 lines and two cases, a rule that the cleanup changes modes, and no help with a file of another user.
4. **A5. Which rule on links holds for the whole crate?** Assumed: below the data root nothing goes through a link; the data root may be reached through one, and a mount point is a folder. (a) The rule, and `116-state-links` to bring 110, 111 and 112 to it: one task that changes statements of merged specifications and perhaps frozen tests; a person who moved a folder to another disk with a link must use a mount. The rule is about links that lie still. (b) Links at folders are supported: then 113 and 114 change, and "nothing outside the data root" can be promised no longer.
5. **A10. May retention remove a run while a rerun reuses its output?** By 012 the output stays in the step folder of the earlier run. Assumed: yes; the store does not look, 230 cannot, and 203 fails the step with a reason that says so. (a) As assumed: costs nothing now; a rerun of an old run can fail when the cleanup falls into its hours. (b) The store keeps a run that a run with a marker names: the task `state-prune-reused-runs`, some more reads for every removal, and the moment of the creation of a rerun stays open. (c) 203 copies or links the output into the new run: a change of 012 and disk for every rerun, and the only choice after which retention needs to know nothing of reruns.
6. **A16. Who may run the cleanup?** A process that can write below the data root can swap a folder above a run for a link during a call, and the cleanup then renames or removes in the folder the link leads to; what it can reach there is a folder named like a run id or a parked name, a file with a log name, or a temporary marker file. Assumed: only the owner of the data root, root refused like any other, so that the cleanup has no right that such a process lacks. What the entry does not yet say (N1): this holds when the top folder of the data root belongs to the user the daemon runs as and nobody opened a folder of the layout for others. A data root whose top folder another user made, a mount point for example, is never cleaned by the built-in workflow, which fails every night with `NotOwner`, and it passes for that other user without the bound. (a) As assumed: an administrator runs the command as the daemon's user; 300 and 232 must then make sure that the daemon owns its data root and says so when it does not. A variant that costs one statement and one unit case: compare with the owner of `runs` and `active`, which the daemon made. (b) Any user with the rights may run it: then the swap is closed in the code, with `platform-open-beneath`, which needs `unsafe` on both systems, and `state-prune-handles`; two tasks and platform code to review with care. (c) Keep the assumption and add those two tasks later as a second line of defence.
7. **For 230 to put: what does a cleanup that a person starts by hand leave in the history?** The concept says that every cleanup is visible in history. The built-in one is a run of `system/prune`; one by hand is a run of no workflow, and the store writes no record. Assumed: 230 decides, and the store gives it the numbers in both cases.

A1 and A6 need no decision.

## For the main session: tasks and notes

On the board now:

- `116-state-links`, as it is: after 113, blocked on the answer to A5, through specification review. Nothing waits for it.

Only on an answer of the person:

- `platform-open-beneath` (`pero-platform`) and after it `state-prune-handles` (`pero-state`): on (b) or (c) of A16. 113 does not wait for them.
- `state-prune-reused-runs` (`pero-state`): on (b) of A10. On (c) instead a contracts task for 012 and a change of 203.
- A task of the run engine that finds and ends unfinished runs without a marker: on (c) of A2. A small task of `pero-state` for the mode repair: on (b) of A4.

Notes to hand to tasks when they are designed; all but the last are in section 12 of the specification:

- 200, 201, 210: a run id is made from the clock at the moment `create_run` is called; a finished run state is written only when no wrapper of the run is alive.
- 203: the note on reused output.
- 151, 212: a run can go between two calls, and between two reads of one call.
- 114, backlog: look at the run folder again when the context is missing.
- 230, 231: what 230 gets; `NotOwner` as a loud failure of the command; ask the owner question before the first call; no second cleanup at the same time; a size taken while steps write can be too large for one night (N2).
- 300, 232, new with this review (N1): the daemon makes its data root itself or checks at its start that it owns it, and runs with a mode mask that leaves its folders writable by their owner alone.

The seven P3 findings N1 to N7 are for the backlog of this crate.

## What I ran, and what I could not check

Ran, on macOS (APFS), release build, toolchain 1.101.0, each under an alarm, each ended by itself with exit 0. Every probe worked inside one `tempfile::TempDir` of its own run, with the data root at `<that folder>/data` and "beside the data root" at `<that folder>/outside`, behind a guard that compares canonical paths before every rename and every removal. No signal, no process started, no `rm`, nothing as root.

| Probe | What it showed |
| --- | --- |
| `blocks` | Case 85 as staged: the sums are steady, a synced and an unsynced file of 1 048 576 bytes report 2 048 blocks at once, folders and the link report none, before minus removed is after |
| `owner` | The user of the process owns the folder it made; through a link to the data root the owner is the folder's; a data root that is not there gives "nothing" |
| `weighswap` | N2: a walk by path lists and adds up the files of the folder beside the data root after a swap that follows the look |
| `notfound` | The tree removal at a path with nothing: `NotFound`; at a folder: `Ok`; again: `NotFound` |

Also ran, read-only: `target/dr2-113/compare.py` over the two commits; the commands of the cases 74 and 94 on the branch. Read: the documentation of `std::fs::remove_dir_all` in 1.101.0; `pero_platform::current_uid`; `blocking::off_thread`; the frozen case 81 of 010; the unit test of case 53 of 114; 110, A12.

Could not check: anything on Linux, ext4 or overlayfs, case 85 there included; anything as root, so the refusal of root by D21 is judged by reading; two real processes; the swap after the last look, which no test can show safe. The probes of review 1 were not run again.

## Leftovers

- `target/dr2-113/` in the worktree, ignored by git: `probe/` (`Cargo.toml`, a copy of `Cargo.lock`, `src/main.rs`), `build/`, the logs `build-1.log`, `blocks-1.log`, `owner-1.log`, `weighswap-1.log`, `notfound-1.log`, the four diffs, `compare.py` and `compare.log`. It goes with `cargo clean` or with the worktree.
- `target/dr1-113/` of review 1, as it was. `target/design1-113/` and `target/design2-113/` of the designer were not touched.
- The system temp directory: every probe run ended with exit 0, so every temporary folder removed itself; I did not list the directory to confirm it.
