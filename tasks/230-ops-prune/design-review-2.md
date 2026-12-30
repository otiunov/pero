Verdict: approved

# Design review 2 of 230-ops-prune

Reviewed at dce3911: `spec.md`, `test-cases.md`, `notes.md` (“Design 2”) and the section `## 230-ops-prune` of `docs/open-questions.md`. `git diff 74cea46 dce3911` is the whole change and was read whole. Review 1 left one P0 (F1), one P2 (F2) and fourteen P3 (F3 to F16). Both blocking findings are closed. This review finds no P0, no P1 and no P2. It adds seven P3, F17 to F23, which do not block.

The cases are 116, as the designer says: A 80, U 19, C 7, R 10, I 0; the numbers 1 to 116 stand once each, and every statement of section 8 is named by a case, OT2 through the range of case 97. OT8 and OB3 have no case, which is right: the first binds later tasks, the second says that there is no bound.

## The findings of review 1

- **F1 (P0): closed.** D26; OR3 to OR6, OR10, OR11; L6; cases 15, 16, 20, 21, 106 to 110, 114, 116. See “1. F1, tried again”.
- **F2 (P2): closed.** D3; OZ2, OZ7, OZ8; OP1; OE3; section 9; cases 73, 74 (g), 79, 111, 115. See “2. F2”.
- **F3: closed for the reads of OL8 and OL9** (OL16, case 83 (f) and (g)). The read of the scan of OL7 is left: F18.
- **F4: closed.** Section 9, “The log of the daemon”, says what two trims can do, the stretch of zero bytes included; A7 and A10 carry it.
- **F5: closed.** Case 15 has a home folder and five spellings, so a build without OR2 answers `HomeFolder`; case 16 holds OR5 before OR6; case 20 (d) and case 108 (b) hold the home checks before OR7; OR4 names `NotFound`, and case 109 holds `Inspect` for a path through a regular file.
- **F6: closed as a statement.** D18, OR3, section 5.10, A8; cases 21 (c), (d), (e), (g) and 110. The home folder from the user database is left for the backlog, with a reason I accept: the marker answers the question behind the check.
- **F7: closed.** D16, A4 with its choices, the note for 231: the notification tells a person once.
- **F8: closed.** `DaemonLog::NotReached`, OL1, OE3; cases 1, 57 (b), 81.
- **F9: closed.** Case 112 (arithmetic checked: `start` 100 040, `after` 199 960, 4 999 lines, a kept part of three buffers that overlaps its target) and case 113 (`Io` at the open of a file of the mode `0o400`).
- **F10: closed.** D19 says that the field must be the effective user and what a wrong value does to the trim.
- **F11: closed by 233**, which section 12 gives in the form of the board.
- **F12: closed.** The note for 231 asks for a timeout and reserves the prefix `PRUNE_`.
- **F13: closed.** Section 10, OB2, A13: the listing grows with the square of the history (figures checked: about 17 s and 12 s for 144 000 runs, about 1 min and 2.5 min for 525 000).
- **F14: closed.** D24.
- **F15: closed.** D21 and the note for the owner of the state store.
- **F16: closed.** D20, OR11, L5 and the note for 232 name the third premise.

## Findings of this review

No P0, no P1, no P2.

### P3, for the backlog

- **F17.** D19 (“refuses with a text that says as whom to run it”), OR10, OR7, the note for 301 (“as a second real user: refused with the text of `RootError::NotOwner`”); cases 20 (d) and 108 (b). The looks of OR10 are made below the data root and stand before the owner check. A caller who is not the owner, has a home folder and may not search the data root, which is a second user with `HOME` set at a data root of the mode `0700`, gets `PermissionDenied` at the first tail and so `Inspect` with a path such as `<data root>/<user>`, not `NotOwner` with its advice. OR4 alone needs no search permission in the data root, so before OR10 existed such a caller reached OR7 (looked: a folder without search permission answers a look at itself and refuses a look below it). The refusal is safe either way. To resolve: put OR7 before OR6 and OR10, since the owner is in the answer of OR4 and every check must pass anyway, which changes the expected variant of cases 20 (d) and 108 (b); or keep the order and say in D19 and in the note for 301 that such a caller sees `Inspect`. This is the one finding here whose later fix touches frozen cases.
- **F18.** OL7, OL16, case 83 (f); rest of F3 of review 1. OL16 names the reads of OL8 and OL9, not the read that the scan of OL7 makes. A file cut below `from` between OL6 and the scan gives a read of no byte there. By “Otherwise `start` is `from`” the outcome is defined, since OL8 then meets OL16, but a scan that reads until `L` does not end. To resolve: name OL7 in OL16, and let one variant of case 83 cut the file before the scan.
- **F19.** OE4 against OR10. OE4 says that `Root` is returned “before anything was looked at below the data root”; OR10 looks at the data root joined with every tail, with `std::fs::metadata`, which follows links. Reword OE4: nothing below the data root is opened, listed or changed, and the looks of OR10 are the exception.
- **F20.** Section 1, section 12 (the table, the paragraph on 235, the notes for 232 and for the owner of the state store), A16, `notes.md`, `docs/open-questions.md`. The id 117 is taken on the board by `117-state-probe-files`; the marker task will be `118-state-root-marker`. The ruling is in “4.” below: the texts may stand, with two notes on the board.
- **F21.** Section 12, the scope of the marker tasks; D28 and `notes.md` (“so that it needs no new design”). Three things are left out; each is for the designs of those tasks, and none changes 230. (a) The write of the marker must be a call of its own and not a part of `FileStore::new`, because `prune` builds a store over whatever it is asked to clean (OR9). The call belongs to the start of the daemon, which is the crate `pero`: today `crates/pero/src/daemon.rs` creates the data root itself. A task of `pero-state` cannot make that call, so it is a piece of the assembly, and 235 must wait for it as well; otherwise every cleanup beside a daemon is refused. (b) 235 changes more than case 1. Every case of the frozen target `ops_prune` that expects a cleanup builds its data root in the test, without a daemon, and needs the marker once the sixth check exists. That is a change of the support file of a frozen target, through specification review (`CLAUDE.md`, “Tests”), so 235 has a design step like every task, and the function that writes the marker must be one a test can call. (c) What the daemon does at a folder that has content and no marker is not said. Writing the marker at every start when it is missing marks an older data root at the next start, which is what is wanted; the design of the marker task should say so and say what the text of `NotADataRoot` tells a person until then.
- **F22.** The convention `ALIAS`; cases 106 and 107; `CLAUDE.md`, “Tests” (the Linux job is the one required check). The two cases tell a comparison of folders from a comparison of canonical paths only in the first form of `ALIAS`, which exists on macOS. On Linux, and on a Mac where the first form does not name the folder, the link form is used, and a build that compares canonical paths passes both cases. D26 is then held by unit case 114 and by reading (case 116). I accept that: a second name cannot be made on Linux without privileges, and every local check is a macOS run. The code reviewer and the integration tester should confirm on the Mac of the loop that the helper’s line names the first form; on this machine it does resolve (looked).
- **F23.** Small points of wording. (a) `docs/open-questions.md`, the head of the section: “the numbers A1 to A14” while A15 and A16 exist. (b) D27 and A15 name `--config` and `PERO_DAEMON_DATA_ROOT` as what configures a root, not `PERO_CONFIG`. (c) D3 and A10 in section 13 say “the weight of one run outside two rare cases”; the second bullet of section 9, a removal that fails with an error, is the weight of that run “each time”. The entry in `docs/open-questions.md` has it right. (d) D19 is headed “The owner is asked first” while OR7 is the last check of the order. (e) OR10 could name, beside the network export mounted twice, a folder seen through an overlay and in its upper layer, and a mirror file system: the same class, two device numbers for one folder.

## 1. F1, tried again

**What is compared, and when.** Every look is made once, in this order, before the store is built and before a line is written (OR11).

| Check | Look | Compared |
| --- | --- | --- |
| OR2, OR3 | None | The text of the data root against `/`, and against the home text by parts |
| OR4 | `metadata(P)`, follows links | A folder is there; its identity and its owner are taken from this one answer |
| OR5 | `metadata("/")` | Identity of `/` against the data root |
| OR6 | `canonicalize(H)`, then `metadata` of that path and of every folder above it | Each identity against the data root |
| OR10 | `metadata` of the data root joined with every tail of the canonical home path | Each identity against the canonical home folder |
| OR7 | None | The owner of OR4 against the user of the process |

A failed look refuses the cleanup (`Missing`, `Inspect`) in every case but two, and both are right: a home folder that is not there cannot be harmed, and a tail of OR10 that is not there is the usual answer. Design 2 reversed one answer of design 1 here, on purpose: a home folder that cannot be looked at now refuses (case 110).

**Second names.** I tried every second name I could make or look at. A comparison by device and file number finds each of them.

| Where | What | Result |
| --- | --- | --- |
| macOS, `stat` only | A scratch folder by its plain path, with `/System/Volumes/Data` in front, through a link, and as `/.vol/<device>/<file number>` | One identity, four times |
| macOS, looked at only | The home folder of the account and the canonical temporary folder, each by both spellings | One identity each |
| macOS, looked at only | `/`, `/System`, `/System/Volumes`, `/System/Volumes/Data` | Four file numbers; all owned by the user 0; `/Users` and `/System/Volumes/Data/Users` are one folder |
| Linux, container | One volume bound at two places, and a folder below each | One identity: a bind mount keeps both numbers |
| Linux, container | `/`, `/proc/self/root`, `/proc/self/cwd`; a folder and the same through `/proc/self/root` | One identity each |
| Linux, container | The overlay that is `/`, and the disk below it | Two device numbers: 64 and 65025 |

So neither `/` nor a home folder appears under a second identity through a firmlink, the data volume, a volume path, a link or a bind mount. A second mount of one file system on a block device keeps both numbers too, by what I know of Linux; I could not probe it without privileges. A folder has two identities where the system itself presents it twice: through an overlay and in its upper layer, which only the administrator of the host reaches; one network export mounted twice; a mirror file system. OR10 states that class. Folder hard links do not exist on APFS or on Linux, and one would have a single identity.

**The limit of OR10 is acceptable, and not only until the marker.** It is no P0 left open. Three reasons.

- What can be harmed is narrow. The cleanup works below `P/runs` and `P/active` and on `P/daemon.log` alone, and the store goes through no link. A folder that stands above the home folder never has the home folder’s content reached through it. Harm needs a data root that is the home folder itself, or `/`, and both are now found under every name that leads to one identity.
- The folders that the limit names on macOS, `/System` and `/System/Volumes`, belong to the user 0, so OR7 refuses them for everybody else, and nothing exists there at `runs`, `active` or `daemon.log` (looked).
- Where a home folder does have a second identity, a cleanup there removes run folders whose run state is whole and names its own place, which only Pero writes, and trims a `daemon.log` above 16 MiB on macOS. That is the wrong folder of the same user, which A8 already names and the marker closes.

**The window of OR11** is not the swap limit of 113, and it is not new. 113 bounds a swap below the data root by its two premises. This window is above it: whoever can write a folder above the data root can put another folder at the text between the looks and the first call. Design 1 had the same window, and the daemon itself resolves the text at every write. It is the third premise, stated in D20, OR11, L5 and the note for 232. A data root that is a link is covered by it, since the folder that holds the link is a folder above the text.

**Would the new cases fail on a build that still compares names?** Cases 106 and 107: yes in the first form of `ALIAS`, no in the link form (F22). Case 108 fails on a build without OR10 on both systems. Case 110 fails on a build that passes an unreadable home folder over. Case 109 fails on a build that answers `Missing` for every refusal. Cases 15, 16 and 20 (d) now hold the orders OR2 before OR3, OR5 before OR6 and OR6 before OR7. A second name of `/` that is no link is held by unit case 114 (d) alone, which is the safe place for it.

**Can a new test touch a real path if the product is wrong?** No. I found no way for a test to remove or trim outside its own temporary folder.

- `ALIAS` in its first form is a text outside `TMP` that names a folder inside it. The helper proves that by device and file number before it calls the product and falls back to a link inside `TMP` otherwise (OT1, OT4). A wrong product then cleans the test’s own folder. Only the user of the test and an administrator can change what that text names.
- Case 108 has a link below the data root, into the same `TMP`; the store follows no link.
- Case 111 removes by itself, through a `FileStore` over its own `ROOT`, and in no other way.
- Cases 110 and 113 change modes inside `TMP` under the guard of OT6 and fail at their start for the user 0.
- `/` is still named by cases 15 and 16 alone, which a wrong product would meet with two owner checks, its own and the store’s.

## 2. F2

**What `Kept(Absent)` means in the merged store.** `remove_run` gives it at four places: the examination, the weighing, the looks above, the rename. In each the folder that was listed is gone at the call. No other reason gives the same answer:

- A listing names only real folders whose name is exactly a run id, and the examination builds the same path from the same parts, so no entry is listed that is absent by construction. A link is a foreign entry and is not listed.
- The time rules and the sweep of the same cleanup end before the size pass lists (OZ2), and a parked folder is in no listing.
- `pero-state` removes or renames a run folder nowhere but in the cleanup. The daemon never does.

So in the size pass the answer means a second cleanup, or a hand or a script that removes run folders. OZ7 reads it rightly.

**The bound.** Two cleanups walk from the oldest, so the first run that both ask for ends one of the two passes; they cannot both yield at one run, because one of them removed it. What remains is what section 9 lists, and I found nothing beyond it: the rest of one run that was being removed during the measurement, a run at which a removal fails with an error, and the two rare layouts. Case 111 holds it from outside (arithmetic checked: `visited` 2, `runs` 0, `after` equal to `before.on_disk`; a build without OZ7 removes one megabyte more). It rests on the new promise of OP1 that a `kept:` line is written before the next call of the store.

**No layout leaves the rule unmet for ever.** A pass yields only when a listed run is gone, and nothing in Pero makes that happen every night. A cleanup by hand beside the nightly one costs that night the exit code 1, which the note for 231 says. A script of the installation that removes run folders every night at the same hour would do it every night; that is outside the design.

## 3. What changed beyond the findings

New statements of behaviour, each of which I accept:

- OR3: a home text that does not begin with `/` is no home folder (case 21 (g)). Passing it over, and not refusing, is right: the path could only be resolved against the working directory.
- OR6: a home folder that cannot be looked at refuses the cleanup. This reverses design 1.
- OR10 and OR11, as above.
- OZ2: the size pass lists before it measures. A cleanup with the size rule alone and a size within the limit therefore makes one `old_runs` where design 1 made none, so `foreign` is filled there (OP2), at the cost of one pass over the names.
- OZ7 and OZ8, `BySize::yielded`, the line `yielded:`, the fourth text of `Incomplete`, the exit code 1.
- OP1: `kept:`, `failure:` and `yielded:` are written before the next call of the store.
- OE3: the size pass has begun when `runs_size` has answered (case 74 (g)).
- OL16, `DaemonLog::NotReached`, the text of `RootError::Inspect`.
- D27, D28 and OT8.

No decision of the person is reopened. Cases of kind A whose expectation changed: 1, 15, 16, 20, 21 and 57; new: 106 to 113. Nothing of the second or third wave is built, no dependency is added, and the identity comes from `std::os::unix::fs::MetadataExt`, which is `std` and needs no `cfg`.

## 4. D27, the marker tasks, and the id 117

**D27 is acceptable until the marker exists.** The name `.pero/data` is Pero’s own. A missing folder is refused and never created. With no rule set the command sweeps and, on macOS, trims, and removes no run. With the rules of a real configuration it does what the nightly cleanup does. OT8 binds every test that starts the process. On this machine nothing is at `.pero` in the home folder today (looked), so a bare command here would answer `Missing`; OT8 must hold all the same, because the daemon will create that folder once 300 wires the configuration.

**The marker tasks: the kind is right, the scope has gaps (F21).** The state store owns the layout, the daemon is the one writer, and the command only asks. The order should be: the marker task in `pero-state`; then the call at the start of the daemon, in the crate `pero`; then 235; then 232. 230, 231 and 233 wait for none of them. A data root made before the marker existed gets it at the next start of a daemon, if the daemon writes it whenever it is missing; until then a cleanup refuses, which is the safe direction. The end-to-end cases of 231 and 301 run beside a daemon and get the marker from it.

**The id.** The texts that name 117 may stand: P3 (F20). The full name `117-state-root-marker` misleads nobody, since no task folder and no line of the board carries it. The bare number can: “Depends on: 230 and 117”, “the function of 117”, “The marker of 117”. A session that checks the board finds 117 as `117-state-probe-files` and may take the dependency for met. So the board lines of `118-state-root-marker` and of 235 should say that this specification calls the task `117-state-root-marker`, and the main session should say so when it starts the designers of 118, 235 and 232. If this specification is opened again, the number is corrected then.

## For the person

My advice of review 1 stands for A1, A3, A4, A6, A7 and A8: accept each as assumed. A4 now says that the notification tells a person once. A7 holds on the condition that 232 verifies append mode under launchd. A8 now compares by device and file number, and its last gap, that nothing proves a folder to be a data root, is the marker.

New, and worth a look:

- A10: a cleanup whose size pass meets a second cleanup leaves the rule to it and ends with the exit code 1, so the nightly run fails for one night when somebody cleans by hand at that hour.
- A15: a bare `pero prune` works on `.pero/data` in the home folder of the account.
- A16: two more tasks before the installation, and by F21 a third piece, the call in the daemon.
- The limit of OR10, which I rate as acceptable for good.

## For the main session

- Board: `233-ops-wire-prune` as ruled in review 1; `118-state-root-marker` with the note on its old name; 235 depends on 230, on 118 and on the call that writes the marker at the start of the daemon; 232 waits for all of them.
- Give F21 to the designers of 118 and 235, and F17 to whoever next changes this specification.
- Step 2a: the acceptance test author follows OT1 to OT7; the helper of `ALIAS` proves the identity before the product is called, and the cases 15, 16, 110 and 113 fail at their start for the user 0.

## What I ran, and what I did not

Ran, all as the normal user:

- `git diff 74cea46 dce3911`, read whole, in four scratch files.
- On macOS, `stat` and nothing else: a scratch folder of mine by four spellings, and looks at `/`, the folders of the system above the home folder, the home folder and the temporary folder by two spellings, and whether anything is at `.pero` in the home folder. `target/dr2-230/looks-mac-1.log`.
- On macOS, for F17: a scratch folder of mine with the mode 0, a look at it and at a name below it, and the mode set back. `target/dr2-230/perm-1.log`.
- On Linux, one container, `docker run --rm --name pero-linux-230-dr2-ident`, the image `ubuntu:26.04`, no network, the user 1000, a time limit inside, the volume `pero-linux-cargo` mounted read-only at two places: `stat` on both, on `/` under three names and on a folder made in the container. `target/dr2-230/linux-ident-1.log`.
- Read: `crates/pero-state/src/file/prune.rs`, `layout.rs` and `io.rs` for what `Kept(Absent)` means; `crates/pero/src/daemon.rs` for who creates the data root; the designer’s logs `target/design2-230/looks-1.log` and `home-1.log`.
- Counted the cases by kind and checked that every statement is named.

Did not run:

- The product, which does not exist, and no probe in Rust: none was needed, and the Linux image has no linker.
- Anything as the user 0 or as a second user; two cleanups as two processes; two trims; launchd.
- A second mount of one file system, the upper layer of an overlay, a network export mounted twice: they need privileges, and what I say of them is from knowledge.
- The designer’s probe again; I read its log. Whether `sudo` keeps `HOME` on macOS.

No real path was written to, created in or removed from.

## Leftovers

Ignored by git, in this worktree; they go with `cargo clean` there or with the worktree. Nothing was removed with `rm`. No container, image or volume was left or made, and the volume was not written.

- `target/dr2-230/`: `diff-spec.txt`, `diff-cases.txt`, `diff-notes.txt`, `diff-oq.txt`, `cases-look.txt`, `looks-mac-1.log`, `perm-1.log`, `linux-ident-1.log`, `scratch/ident-1/` with three folders and one link, and `scratch/perm-1/` with two folders, both of the mode `0755` again.
- `target/dr1-230/`, from review 1, as listed there.
