Verdict: changes requested

# Design review 1 of 028-platform-link-walk

Reviewed at the head `817278f` of `task/028-platform-link-walk`: `spec.md`, `test-cases.md`, `notes.md`, `probe/` and the section `## 028-platform-link-walk` of `docs/open-questions.md`, against `docs/concept.md`, `CLAUDE.md`, the specifications and reviews of 014, 018, 026, 135, 136 and 137, the code of `crates/pero-platform/src` and `crates/pero-config/src/links.rs`, the two check workflows, and the saved log of the nightly macOS run of main `40cd2fb`, which the main session handed in while this review ran.

One P1 and two P2 findings are open. Thirteen P3 findings follow; three of them (F4, F5 and F11) should be answered in the same pass, because points for the person rest on them.

The design was not judged by reading alone. I extended the designer's probe with seven layouts and one more reader, and ran 32 400 000 reads of the design's walk inside its premise and 21 800 000 outside it or in its stated limits, on APFS, ext4, tmpfs and overlayfs; I built a stand-in for the macOS loader question and ran it. The numbers are in "What I ran".

In short. Inside its premise, on macOS 27 and on Linux, the guarantee held in every read: no third file. The folder rule L4 is sound there, and the split into 028 and 033 is right. What stops the approval is not the mechanism of the link handle. It is three things around it: the walk keeps the one question that the macOS 26 runner has just shown to fail (F1), the rule for `nosymfollow` can be merged without ever meeting such a mount (F2), and the new floor, macOS 13, is described with a failure that the built binary does not have (F3).

## Findings

- **F1 (P1). D1, W3, L1, L8, A1, H2, H7, section 2 (first paragraph), section 16; concept, “Platforms” (“Linux and macOS are supported”); `CLAUDE.md`, design rule “Linux and macOS only”.** The nightly check of main on the macOS 26 runner failed four frozen swap cases of 137 with named answers, among them a scan with one file of each tree and no error. They are answers of the walk that D1 moves “as it is”. Read together they say that on that system the text question for a link that is being replaced can answer `InvalidInput`, which the merged walk takes for “no link” (`crates/pero-config/src/links.rs:429`); W3 has that rule word for word, and the handle of L1 is asked only after `read_link` said “link”. Every macOS row of section 2 is from Darwin 27.3. So H2 is not established on a supported macOS, and by this reading it is false there. Resolved by the cause on macOS 26 as a measured row (from the design of 139, or measured); by W3, L1, L8 and A1 restated so that no answer that a link under replacement can give is read as “no link” or ends the call as an unnamed `Io`; by swap cases for the questions themselves; and by a first run on the macOS 26 runner before the merge. The section “macOS 26” has the reasoning and what that run needs.
- **F2 (P2). T7, A11, acceptance case 14, unit case 54, case 80, section 12 (“one step in the check workflow”); ruling 1; 018 T12 (“no case passes by counting”).** The plan lets ruling 1 be developed, reviewed and merged without one call ever meeting a mount with the option: case 14 writes `did not run` wherever there is none, case 80 accepts that line for good, and the first half of unit case 54 compares a bit that is never set with a word that is never there. Resolved by making the mount a condition (the task is not published before the check workflow on main has the step), by a switch that forbids `did not run` where the mount was promised (a variable that the workflow sets to the mount point, in the form of case 13, with case 80 as “no line says that case 14 did not run”), and by letting unit case 54 compare bits that are set (below, “`nosymfollow`”).
- **F3 (P2). Section 6 (“macOS before 13”), A4, section 15, point 3, section 13 (232 and 302); concept, “Platforms”; `CLAUDE.md`, “Technical decisions” (a decision for the whole workspace is not taken by one crate).** The specification says that a binary that names `freadlink` does not start on an older macOS. The binary that the pinned toolchain builds announces macOS 11.0 and binds `_freadlink` lazily; a stand-in with the same binding started here with the function missing, ran to its end when it never called it, and died with signal 11 and no message at the call. So on macOS 11 and 12 a daemon would start and die at its first symbolic link, and the person is asked to decide on a sentence that is not true. Nothing in the workspace sets a deployment target, and section 13 has no task for it. Resolved either by the way without a floor (the text by the path, checked against the handle; measured below, with its price), or by keeping `freadlink`, correcting the sentence, and naming what makes the floor real: the deployment target 13.0 for every build of the binary, as a task of the workspace that 300 waits for. Built for 13.0 the stand-in was refused by the loader at its start, with `Symbol not found`.
- **F4 (P3, same pass; for the person). Section 14, “Two different links of one path”; D9, A8; section 15, point 6; section 13, 138, item 6; section 16.** The limit that stays was never measured, not by 136 (“Not measured”) and not here. Measured now, not paced, third files in 2 000 000 reads: ext4, this design 38 787, the walk of 136 349, the system 14; tmpfs 115 388, 8 642 and 16; overlayfs 5 539, 218 and 87; APFS 2 015 in 1 000 000 against 146 in 600 000. Paced: none in 1 000 000 on each Linux file system. So the limit does not “stay as it was published”: with the longer walk it shows about ten to a hundred times more often under a swapper that never pauses. D9 stands (I found no end check that closes it without refusing a path that has a link at rest below a moving one). Resolved by a row in section 2 and by these numbers in section 14, in D9 and in the point for the person; 138 needs them for its item 6.
- **F5 (P3, same pass). The premise of section 5; L4, step 2; section 14, “What the premise of section 5 excludes”; section 16 (“not run: a hard link …, an exchange”).** Run now. A hard link of the link of a second name, put under the name of a kept link: third files in 482 380 of 2 000 000 reads on ext4, 212 333 of 2 000 000 on tmpfs and 58 178 of 600 000 on APFS, where the walk of 136 gave none in 2 000 000 on ext4 and on tmpfs. Two links exchanged under two spellings: 45 369 of 600 000 on APFS; under two mounts of ext4, none in 2 000 000 (step 1 decides by the name). So outside its premise the design is worse than what it replaces, for the hard link. The answer of step 2 already holds the link count: a link with more than one name can be two entries, and “out of date” there closes the hard link at no cost; asking the entry itself once more in that branch catches a link that was moved. Resolved by taking that, or by the numbers in section 14 with the reason.
- **F6 (P3). H3, N5, T5.** `Changed` has a second cause that no statement names: two different links of one folder that are both replaced during a call (L4, step 3). 221 of 1 000 000 on APFS, 833 of 2 000 000 on ext4 and on overlayfs, 165 639 of 2 000 000 on tmpfs in the layout of F4; 1 417 of 2 000 000 on ext4 and 1 061 of 1 000 000 on APFS when one of the two is the link under two walked paths. Resolved by a sentence in H3 and N5.
- **F7 (P3). H7 (“or anything else”) against L1, on macOS.** A link that gives way to a socket, or to any entry whose open for reading fails otherwise than by a permission, ends the call with the `Io` of that open: an answer for neither entry. Resolved by asking the entry, as L8 does, after every failure of the open.
- **F8 (P3). N4, section 10, G1, section 6 (“a file system that does not answer”), the note for 232 and 302.** The question for the flags goes to the file system, which the system's own walk never asks for a link: a request to the server on a network mount, to the daemon of a FUSE mount (one that does not serve it can answer an error, and every link there is then refused with an unnamed `Io`), and a permission of its own under SELinux. Read, not run. Resolved by saying so in N4, as an eleventh difference in G1, and in the note for the page of requirements.
- **F9 (P3). Section 14, “a file system whose file numbers are not one for each file”.** The other direction is missing: one link that has two identities (one export mounted twice with two device numbers; a lower folder beside its overlay). L3 and L4 see two entries there, so the third limit of 136 stays for such a mount. Resolved by naming it.
- **F10 (P3). Unit cases 44, 47, 51 and 54; section 4 (“are `Send`”); reading 60.** Nothing holds: an error of a question about a folder in L4; a hold or a text question that fails otherwise than by a permission, at the level of the walk; an empty text on Linux, where case 11 does not run (a built hold would do); that the three types are `Send`. And `libc` 0.2.192 declares `freadlink` with a `c_int` result where the system returns `ssize_t`: the `// SAFETY:` comment should say why that is sound for a buffer of at most 1 MiB. Resolved by four parts of unit cases and one line of reading 60.
- **F11 (P3, same pass; for the person). Section 11, ruling 7; section 12, the row of 138 (“the limit is gone from the daemon”); section 15, point 1; the first entry for the person in `docs/open-questions.md`; against A10 and section 12, “What is left”.** The words for the person say that three tasks close the limit of 137. A10 says what is left: a link beyond the fortieth of an attempt, on a file system that gives a number again. Resolved by naming that rest to the person, and by asking the design of 033 to weigh holding more than forty links (those that stand above a folder that is listed, for one).
- **F12 (P3). Section 13, the notes for 125 and 225.** Neither note names the premise or the two limits that stay; both tasks get `walk_path` and will read their note first. Resolved by one line each that points to section 14.
- **F13 (P3). `test-cases.md`, “The swap”, the paced swapper; 137, design review 1, F8.** As written the paced swapper waits with `yield_now` for two more calls and does not look at the stop flag while it waits, so the join can hang outside the watchdog once the reader has ended. Resolved by saying that the wait ends when the flag is set.
- **F14 (P3). Test cases 23 and 24; T6; case 72.** On the pull request check neither case runs (the volume tells case apart; no second path), so on Linux L3 and L4 are held by unit cases 43 and 44 and by the container of case 72 alone. That is acceptable; the specification should say that case 72 is a condition of publishing and not a courtesy.
- **F15 (P3). Section 8, the new sentence of the comment.** “A caller that must read through a link that is replaced calls `open_walked`” promises the function for every supported system. After F1 the sentence must not promise more than the walk holds on the oldest macOS that the project names.
- **F16 (P3). `probe/`.** The record is 360 KB, smaller than those of 136 and 137, holds no path of a machine, lies outside the workspace and is read by no frozen test. Keep the source, the prototype, the scripts and the outputs of the swaps, the costs, the fixed paths and the system questions; the build logs can go. No change is asked.

## macOS 26

The main session asked whether the design holds on an older macOS, what it rests on there, and what its first run on a macOS 26 runner would need. Nothing of this review ran on macOS 26; no workflow was started. What follows is read from the saved log and from the code.

**What the nightly run showed.** The target `config_links` on main `40cd2fb`, on the runner image macos-26-arm64: case 30, a secrets link that is a link at every moment, was refused with “a symbolic link took the place of a part of the path while it was read”; case 27 answered `Err` with `Os { code: 22, InvalidInput }`; case 20 gave a scan with read errors `InvalidInput` and `NotFound`; case 23 gave `a.yaml` of the size 2 with `b.yaml` of the size 1 and no error. Seven other swap cases of the target passed in the same run, four of them not paced.

**What I read from it.** In the merged walk an attempt of a read is out of date in three places: the look finds a link, the open finds one, or the second question of the sticky rule finds none, and the folder of case 30 is not such a folder. The text of case 30 is given when the last attempt of a call is out of date. So that attempt found a link at a walked path whose last part the walk had taken for no link, and the walk takes an entry for no link in one way: `read_link` answered `InvalidInput` (`src/links.rs:429`). The first attempt of the call had ended out of date too, or with `NotFound` behind a link, which that layout does not have. So on that system a text question for a name that holds a link at every moment answered `InvalidInput`, more than once within one call. The other three answers follow from the same step: the link is added to the walked path as if it were a folder, every later question lets the system follow it at its own moment (the mixed tree, the `NotFound`), and the system's own following can fail in the same way (the `InvalidInput` as an error). This is an inference; the design of 139 will name the cause.

**What it means for this design.**

- *The walk.* W3 is that rule: “an error of the kind `InvalidInput`: the entry is there and is no link. The part is added to the walked path.” The handle changes nothing here, because a link is opened only after `read_link` gave a text. If the inference holds, `open_walked` and `walk_path` give a third file on macOS 26 through the same door.
- *The handle.* Whether `open` with `O_SYMLINK`, `fstat` and `freadlink` behave on macOS 26 as M1 and M2 saw them on 27 is unknown. If the text question through the handle fails for a link whose name has just gone to another, L1 ends the call with that error (“fails in another way”): an `Io` that is neither file nor named refusal.
- *The error list.* It needs no new variant. What it needs is that such an answer makes the attempt out of date, so that it ends as the old file, the new file or `Changed`. `Io` with `InvalidInput` keeps its one honest meaning, a NUL in the path (case 4).
- *The guarantee.* “Old file, new file or a named refusal” rests on five behaviours of the system, each measured on Darwin 27.3 alone: a text question by the path for a name that always holds a link gives one of the two texts (W3; 136 M11); the open of the link gives a handle on one of the two links; that handle is called a link and keeps its number from every other link while it is open (M3); it gives its text also after its name went to another link (M2); and a question about an entry under replacement answers for one of the two entries (L4, L6, A1). The first is now in doubt on macOS 26; the others were never asked there. H2's “and no refusal” may not survive either: if an answer under replacement becomes “out of date”, the cases 20 to 22, 25 and 28 must allow `Changed` on that system, or the walk asks again in place.
- *One possible shape, for the designer to weigh.* Let the gate be the question about the entry (`symlink_metadata`), which does not read a text: a link is held, anything else is a part; a handle that is no link, or whose text question fails, is out of date. Then no step of the walk reads “no link” from a failed text question, on either system, at the same count of questions. Whether that question is steady on macOS 26 must be measured there.

**What the test plan lacks for it.** Nothing in the plan would have told macOS 26 from 27. A swap case has 2 rounds on macOS, 40 000 reads; the nightly run passed four of the eight cases of `config_links` that are not paced, each with 6 000 to 100 000 calls, so one green run is weak evidence. No line of the target names the macOS version. And no case asks a primitive under a swap, so a system that breaks one shows as a symptom three layers up.

**What the first run on a macOS 26 runner needs.**

1. *A way to have it before the merge.* The workflow `check-macos` has `workflow_dispatch`. After the one push of the task, the main session or the person can start it on the task branch; a role session does not. A red run there is a finding like a red pull request check. The specification should make that run a condition of the merge, in section 13, because the loop has no macOS 26 machine: this Mac is 27.
2. *The system in the output.* One line on macOS as the Linux line of the swap support: the product version (`sw_vers -productVersion` through `std::process::Command`, as `mkfifo` and `chmod` are started) and whether the volume ignores case.
3. *Cases for the questions themselves,* in the unit tests of `pero-platform` or in the target, each a swap of one name between two links with a reader that asks one thing: the text by the path (every answer is one of the two texts, never an error); the hold (every hold is a link with one of the two texts, also when it is asked after the name has moved on); the question about the entry (always a link). On a system that breaks one of them the failure names it.
4. *Enough reads.* More rounds on macOS for this target, or a variable that the nightly workflow sets to raise them; the second needs a line in the rules of `test-cases.md`, which today allow one variable.
5. *The cause first.* Iteration 2 of this design should start when the design of 139 has named the cause, and cite it. 033 and 138 stand on the same statements.

## The seven rulings

| # | Ruling | Judgement |
| --- | --- | --- |
| 1 | `nosymfollow` is honoured | Met on paper by L2, H5, D6 and G1, point 5; the route is verified for five other bits of the same answer (below); no real mount was met and none must be (F2). 033 must keep L2 for every link that it opens, held or not. 138 must give `NoFollowMount` its row and amend 136 D21, G2 point 5 and A16, as section 13 lists |
| 2 | One link by device and file number; the third limit of 136, section 14, goes | Met for a read of one path by L3 with L4, inside the premise, on macOS 27 and on Linux: no third file in my 32 400 000 reads. The number alone does not do it, as the designer says: 533 229 third files in 1 000 000 on ext4 mounted twice. For a scan and a lookup it is met only with 033 (shared records, end check by number) and 138 (amends 136 X12 and the third limit). Open on macOS 26 (F1); worse than 136 for a hard link outside the premise (F5) |
| 3 | The text and the owner from one handle | Met: L1, L6, H4, D7. 033 must take the owner from the hold for every link that it judges. 138 amends 136 X13 and D19 |
| 4 | A link on macOS that may not be read | Set aside as “stays refused” (D8, A5), and I accept the reason: on this Mac `read_link`, `open` with `O_SYMLINK` and `open` with `O_EVTONLY` all answer `PermissionDenied` for such a link while the system follows it, so there is nothing to hold and nothing to know it by. Design review 2 of 136 called the refusal enough for the first version. It stays a point for the person |
| 5 | The link held open; the bound; E2, E4, L2 and E6 of 137 | This task gives the hold. The end check and the bound are 033's: the first 40 links held, 10 000 records, and a rest beyond the fortieth (F11). The split of section 13, item 5, is sound: E2, E6 and the shared records as unit cases of 033 through the private trait; E4 and “all roots in one attempt” in `pero-config`, through a small trait of its own with a scripted double. That needs what section 12 asks of 033: every value of an attempt can be built by a caller |
| 6 | The comment of `open_regular` | Met. The old three lines are those of `src/open.rs` today, the ten frozen lines above them are untouched, and no frozen test holds the three. See F15 |
| 7 | The published limit of 137 | Three tasks close it, 028, 033 and 138, and nothing of it is closed in the daemon before 138. That is sound, with two additions for the person: the rest beyond the fortieth link (F11), and that all three now stand behind what 139 finds on macOS 26 (F1) |

## `nosymfollow` and the step in the check workflow

**No mount with the option can be had within the rules of this loop.** `/proc/self/mountinfo` of the container shows none, and I tried no other route, as instructed. The designer names one that I did not take either: a volume of the container tool of the type tmpfs with the option. It would give the integration tester a real mount before the push; it leaves a volume that the loop may not remove, so it needs the person's word.

**What I could verify without a mount.**

- *The value.* The headers of the image give it: `/usr/include/aarch64-linux-gnu/bits/statvfs.h:110` has `ST_NOSYMFOLLOW = 8192`, which is `0x2000`. The same image has two other numbers of the same name in `linux/mount.h`, `MS_NOSYMFOLLOW` 256 and `MOUNT_ATTR_NOSYMFOLLOW` `0x00200000`; reading 62 is right to ask for the name `ST_NOSYMFOLLOW` and its source.
- *The route.* The flags that `fstatvfs` gives for the handle of a link are those of the mount of that link, for every bit that was set: a link on the tmpfs mounted `nosuid,nodev,relatime` gave `0x1006`; `/proc/self`, on `nosuid,nodev,noexec,relatime`, `0x100e`; `/sys/class/net/lo`, on `ro,nosuid,nodev,noexec,relatime`, `0x100f`; a link on ext4 and on overlayfs, `relatime` alone, `0x1000`. So the call asks the right mount and reads the right field. Only the bit `0x2000` itself was never seen set.
- *Case 14 on paper.* On such a mount links can be made and read, the handle opens, and the system's own read fails; the mount shows its option in the sixth field of `/proc/self/mountinfo`. So the case is right as written. This is read from how the option is documented, not run.

**The step.** `sudo mkdir -p /mnt/pero-nosymfollow` and `sudo mount -t tmpfs -o nosymfollow,mode=1777 tmpfs /mnt/pero-nosymfollow`, before `scripts/check.sh`, is sound for the runner of `check (ubuntu-latest)`, as far as I can tell without running it: such a runner has `sudo` without a password, the option is old enough for its kernel and its `mount`, and a step that fails fails the job, so a runner that cannot make the mount says so at once. It changes `.github/workflows/check.yml`, which is the main session's, through a pull request of its own that is merged before 028 is published; the task branch then gets the step when it is updated with main. It does no harm to other tasks.

**What is missing** is F2: the step is a wish, and the case may print `did not run` on the very runner that has the mount if its search goes wrong. With the condition and the switch of F2, ruling 1 is verified on a real mount before the merge. Without them the verdict on the rule rests on two unit cases with built answers and on the reading of a constant, and that is a P2.

**For unit case 54.** On Linux a real link whose mount has bits set is at hand in every run: `/proc/self`. Comparing `nosuid`, `nodev` and `noexec` of its flags with the words of its mount turns a comparison of nothing with nothing into a check of the route.

## The system calls, `unsafe`, and macOS 13

- **Linux.** `open` with `O_PATH` and `O_NOFOLLOW` through `std`, `File::metadata`, `readlinkat` with the handle and an empty path, `fstatvfs` with the handle: all four ran here as an ordinary user on ext4, tmpfs and overlayfs and gave what M1 and M4 say. The floors agree with the history of the kernel as I know it (read, as the designer read it; the kernel here is 7.0): the handle and the text through it from 2.6.39, `fstat` of such a handle from 3.6, the flags from 3.12, and “bad file descriptor” before that can only mean a kernel without the option. A held link kept its text after its name went to another link, and on ext4 its number came back 10 000 times in 20 000 replacements when nothing was held and never when it was held, as M3 says.
- **macOS.** `open` with `O_SYMLINK` and `freadlink` ran here (Darwin 27.3). The system header gives `freadlink` from macOS 13.0. There is no older call for the text of a handle: I tried `readlinkat` with the handle, `read`, and `F_GETPATH`, which gives the path of the link and not its text.
- **The `unsafe` blocks.** Three on Linux and one on macOS, each one foreign call or the read of what one call filled, with arguments that the function owns for the whole call. The arguments of section 6 are sound. One line is missing (F10): the declared result type of `freadlink`.
- **The floor.** The concept names no macOS version, so the floor is the person's to set, and A4 with the point for the person is the accepted form (018 PM3 set the Linux floor in the same way). Two things are wrong around it, and they are F3: the stated failure, and that nothing makes the floor real. Release 13 is from 2022; as a product decision I see nothing against it.
- **A way without a new floor exists,** the one that D4 rejects: read the text by the path while the handle is held, and take it only when the name still holds the link of the handle. I built it into the probe. It gave no third file in 14 600 000 reads. Its price is `Changed` where the handle never refuses, with a swapper that never pauses: on ext4 16 433, 5 156 and 27 118 of 2 000 000 reads in the three layouts of M10; on tmpfs 230 508, 124 003 and 219 309; on APFS 19 600 of 600 000 under two spellings, where the handle refused 2 134 of 1 000 000. One mismatch made my attempt out of date; asking again in place would lower the numbers and not to zero. So the choice of `freadlink` has a reason that the specification does not give: it keeps H2 free of refusals. After F1 that way also rests on the question that failed on macOS 26.

## The guarantee

**Inside the premise I could not break it.** The premise is that a link is replaced by a rename of a new link, that a replaced link is not put back, and that no folder gives way. My attempts on L4:

- *Two links of one folder, both replaced, one of them reached under two walked paths* (`case-pair` on APFS, `alt-pair` on ext4 mounted twice, with a third link at rest between the crossings): no third file in 3 000 000 reads not paced and 1 000 000 paced; `Changed` in 2 478 (F6).
- *Across mounts:* one link reached through a second mount of its folder, 4 000 000 reads on ext4 and 600 000 through the second path of the data volume on APFS: no third file and no refusal. The folder of both paths has one device and file number, and step 1 decides by the name.
- *A volume that ignores case:* 1 000 000 reads under two spellings on APFS, no third file, 2 134 `Changed`, where the designer saw 18; the machine ran three other swaps at the time. H3 allows it.
- *By reading:* each branch of L4 is right under the premise. Step 3 is the one that leans on it: a name that showed the new link, then a third, then the new link again would be one entry, and that needs a link put back.

**Outside the premise** it breaks as section 14 says, and for a hard link more often than the walk that it replaces (F5). A folder that gives way to a link, by an exchange, gave a third file with every reader: in 2 000 000 reads on ext4, this design 237 598, the walk of 136 924 574, the system 131 773; on tmpfs 566 209, 529 754 and 9 973; on APFS this design 110 716 of 600 000. Two ways show. One is the way that section 14 describes: the system passes a name that the walk had asked as a folder. The other it does not name: a path that crosses the name twice, once as a folder and once as a link; on APFS that was 110 054 of the 110 716. A folder cannot give way to a link by a rename, only by an exchange or in two steps.

## The limits that stay

They are stated in section 14, in D9 and D10, in A8 and A9, in section 13 for 138 (item 6) and in the point for the person; reading 66 puts them into the documentation comments. They are not in the notes for 125 and 225 (F12), and the second one is stated without a number, which F4 gives.

The decision of the person of 2026-12-30 holds with them as it held after 136: one move of a deploy cannot produce either. The second limit needs two different links of one path replaced within one read, the outer one first; with one move of each within a call it never showed. The first needs an exchange of a folder and a link. What the person should know is new in number only: under a swapper that never pauses, the second limit shows in up to 6 of 100 reads with this walk, where the walk of 136 showed it in fewer than 1 of 200.

## The split, and who closes the limit of 137

`033-platform-link-attempt` is rightly a task of its own, and the cut is right. The walk of one path with its hold, its two functions and its target is one pull request; the attempt of many walks with its type, its listing, its end check and its bound is a second one with a design question of its own (whether it applies L4, and how many links it holds). 125 needs `walk_path` and nothing of 033. 225 can ask each of its two questions with `walk_path` and needs 033 only if its design wants one moment for both. 138 can move its two reads onto `open_walked` with 028 alone and needs 033 for the scan and the lookup; keeping it one task behind both is the simpler order.

The row is sound and can go onto the board as section 12 has it:

- `033-platform-link-attempt`, part Platform, depends on 028.
- 138 depends on 028, 033 and 137. 125 depends on 028 and 124. 225 depends on 028 and 137, and on 033 if its design says so.
- 300 waits for 138, and through it for 033.
- The id 033 is free on the board today.

The published limit of 137 (H4, points 5 and 7) is closed by 028, 033 and 138 together, not by 028 and 138. 028 closes “one link under two walked paths” for a read of one path. 033's end check closes both points for a scan, for the links that are held. 138 brings both into the daemon. Before 138 nothing is closed there, and after it a rest stays (F11). Since the nightly run, all three also wait for the cause that 139 finds.

## The refusal rate, and the thread

**`Changed` is enough at this level.** It is a variant of its own, no other answer says it, and a caller can match it. No rule of a caller has to change now: 200 treats a refused lookup as a failed start and the retries of the step catch it, and design review 1 of 137 already settled that the engine may look a second time on any `Read` without reading a text. Two things are worth a line on the board row of 138: its design decides whether the cause stays visible in `SecretsError` and `WorkdirError`; and the reload of 222, which acts on a changed scan only when a second scan agrees, will act on nothing while a link is moved without a pause, which is the designed answer and should be said to the operator.

**The thread.** The walk is the case of `open_regular` (135 D12 and N3), with more questions: a dozen for a path with one link, 6 to 12 microseconds on a local Linux disk and 45 to 91 on APFS by the designer's numbers. N4 says what a caller must know, and the three types are `Send`. One thing is new and is F8: the question for the flags goes to the file system itself, so a mount that hangs or does not serve that question holds or refuses a path that one open would have passed.

## The test plan

The 24 acceptance cases can be written from the specification alone. I walked each fixed case through the statements and found every expected value to follow: the four links of `two` in case 6, the kinds of `IoAs` in case 2, the counts of case 3 with a link that is used again, the three answers of case 7, and the NUL of case 4. The swap cases have rounds, floors, a watchdog, a lock so that they take turns, a line with the numbers of the reader, and no sleep and no clock; a paced swapper lets no call see two moves, also with the three steps of case 27. What a case prints where it cannot show its behaviour is fixed for every case (T3). The scratch is safe: every case works in a temporary folder of its own, the chains of 41 links and the link with a text that is not UTF-8 lie there and nowhere in the source tree.

What is missing is in the findings: a case that must meet a real mount (F2), the system line and the reads for macOS 26 with cases for the questions themselves (F1), the stop flag in the wait of the paced swapper (F13), and four parts of unit cases (F10). The zero bound of T5 for `Changed` held in my runs of the layouts of the cases 20, 21, 22 and 25: no refusal in 22 800 000 reads (the layout of case 22 on Linux only).

## The assumptions

None of A1 to A11 contradicts the concept.

- *Sound as written:* A1 (the split), A3 (the Linux floor), A6 (a path that is not absolute), A7 (a link text that is not UTF-8; “Paths” of `CLAUDE.md` is about the paths that Pero is given).
- *Sound, with a finding:* A2 (the premise; F5), A8 (no end check; F4), A9 (the first limit), A10 (the forty links; F11), A11 (F2).
- *Not sound as written:* A4, for its second sentence (F3).
- *For the person:* A4 (macOS 13, with F3, and with F1: the oldest macOS that the project can name is the oldest on which the target ran green, which today is 27); A5 (the link that may not be read); A2 with F5 (what a hard link does); A8 with the numbers of F4; A10 with F11; A11 with F2; A1 (three tasks).

## What I ran

A Mac with 12 processors, macOS 27.3 on APFS that ignores case; and a container of the image `ubuntu:26.04` without privileges, kernel 7.0.12-linuxkit, as the ordinary user `pero`, on ext4 (the volume of the project, mounted at two places), tmpfs and overlayfs. The probe is the designer's, with my layouts and one reader more, in `target/dr1-028/probe/`. “Third” is an answer that the path named at no moment. All swaps are not paced unless the row says so.

**The design's walk, inside the premise.**

| Layout | APFS | ext4 | tmpfs | overlayfs |
| --- | --- | --- | --- | --- |
| A link above the file, with a decoy | 600 000: none | 2 000 000: none | 2 000 000: none | 2 000 000: none |
| A link as the last part | 600 000: none | 2 000 000: none | 2 000 000: none | 2 000 000: none |
| The path crosses the link twice | | 2 000 000: none | 2 000 000: none | 2 000 000: none |
| Two links of one folder, one replaced | 600 000: none | 1 000 000: none | 1 000 000: none | 1 000 000: none |
| One link under two spellings | 1 000 000: no third, 2 134 `Changed` | | | |
| One link under two paths of its folder | 600 000: none | 3 000 000: none; paced 1 000 000: none | | |
| The same, and a second link of the folder replaced too | 1 000 000: no third, 1 061 `Changed` | 2 000 000: no third, 1 417 `Changed`; paced 1 000 000: none | | |

“None” is no third file and no refusal. Together 32 400 000 reads without a third file.

**Other readers on the same layouts,** ext4: the system, a link above the file, 47 times the decoy in 2 000 000; the walk of 136, one link under two mounts, 555 258 third files in 1 000 000, and 548 955 with the second link; by device and file number alone, 533 229 in 1 000 000.

**The limits and what the premise excludes:** the numbers are in F4 and F5 and in “The guarantee”.

**The text by the path:** the numbers are in “The system calls”.

**The loader.** `rustc --print deployment-target` gives 11.0; the probe binary has `minos 11.0` and a lazy bind of `_freadlink`. A C program that names a function of a library of its own, run against a build of that library without the function: built for 11.0 it starts, exits with 0 when it does not call the function, and ends with signal 11 at the call; built for 13.0 the loader ends it at the start with `Symbol not found`. Run on the loader of this Mac, not on macOS 11 or 12.

**From the designer's record, not run again:** the frozen targets `config_open`, `config_links` and `config_sources` against the prototype (M15). The outputs of the Linux runs are in `probe/out/` and say 31, 20 and 60 passed.

## What I did not run

- Anything on macOS 26, or on any macOS but 27.3. No GitHub workflow.
- A mount with `nosymfollow`.
- macOS 11 or 12, Linux before 3.12, anything as the user 0, a link of another user.
- The frozen targets against the prototype: a scratch copy with the prototype applied is prepared in `target/dr1-028/copy/` and was not built.
- `walk_path` under a swap (the probe has no reader for it; case 28 will), xfs, btrfs, a network or a FUSE file system.
- The acceptance cases as tests: step 2a is the first time that they meet a compiler.

## Leftovers

Nothing of the source tree was changed, and no file of another session was written. `~/.pero` did not exist at the start and does not exist at the end. No container is left.

- In the worktree, ignored by git, 47 MB: `target/dr1-028/` with `probe/` (the source; its build was removed with `cargo clean`), `linux/` (the two scripts of the container), `out/` (the outputs), `work/` (thirteen folders of layouts, `m01` to `m12` and `sys1`), `dyld/` (three C files, two libraries, four programs, their outputs), `head.tar` and `copy/` (the tree of the head with the prototype applied, not built).
- On the volume `pero-linux-ext4`: the folder `dr1-028`, with the layouts of the Linux run.
- On the volume `pero-linux-target-137`: the folder `028` now holds my build of the probe, which replaced the designer's build of it there. No new volume was made and no image was pulled.
- The designer's `target/design1-028/` was not touched.
