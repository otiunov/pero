# 033-platform-link-attempt: one attempt of many walks, with an end check by device and file number

The line of the board: “Split from 028 by its design, confirmed by 028 design review 1: the part that reads many paths in one attempt on top of the walk of 028. It keeps E2, E6 and the shared records of ruling 5; 138 keeps E4 and “all roots in one attempt” through its own small trait. 028, 033 and 138 together close the limit that 137 was published with, nothing reaches the daemon before 138, and a rest stays beyond the 40th link of an attempt (028 F11, for the person). 225 depends on it too if its design says so. Stands on the same macOS statements as 028. From design review 1 of 036: the four points of section 13 of the 036 specification bind this design; it also gets, from the macOS run report of 036, the line of the system, the four premise lines and the nine lines of the swap cases. The design says what its caller does on `WalkError::Changed` (try again or pass the refusal on), and a test of its own that runs a swapper without a pause against the walk on macOS allows `Changed` or gives the swapper a limit.”

This is the design of step 1, iteration 1. It stands on three documents of main: `tasks/028-platform-link-walk/spec.md` (the walk of one path; its section 12 holds what its designer decided and measured for this task), `tasks/137-config-scan-links/spec.md`, section 11 (what a scan and a lookup need of an attempt), and `tasks/036-platform-walk-bound-macos-26/spec.md`, section 13 (four points that bind this design). A statement of another task is written with the number of the task in front: 028 L1, 137 E4. A statement without a number in front is one of this specification.

## 1. Scope

In scope:

- In the crate `pero-platform`: the public type `WalkAttempt`, one attempt to read many paths so that they are answered as they were together at one moment, with the values `Place`, `Found` and `Listing` and the error `AttemptError` (section 4); its behaviour (section 5); its unit tests.
- A new acceptance target, `tests/acceptance/tests/platform_attempt/` (section 7).

Out of scope:

- `pero-config` does not change. The second attempt and the refusal after it (137 E4), “all roots of a lookup in one attempt” (137 L2), the mapping of the answers of an attempt to `ScanError` and `WorkdirError`, and the removal of `crates/pero-config/src/links.rs` are task 138. Until 138 is merged nothing of this task is reached by the daemon.
- `open_walked`, `walk_path`, `WalkedPath` and `WalkError` do not change. Every statement of 028, as 036 amended it, holds as written, the folder rule (028 L4) included.
- No function that makes two attempts, and nothing that tries again: section 8 says why, and what a caller does.
- No new call to the system. The hold of a link, which 028 built in `src/sys/`, makes the calls it made; it hands on two values more of an answer that it already has (K1).
- The file handle of Linux as the identity of a link that is not held: proposed as a row of its own (section 11).
- A walk by folder handles, and an open or a listing that refuses every link on its path (028 D10): the first limit of 136 stays (section 13).
- 225 (the two questions of layer 2 below a working directory) and 125 (the working directory in the wrapper).

## 2. What was measured

Two machines, and one run on a third that the loop does not have.

- *The Mac of the loop:* macOS 27.3.1 (build 26C91), 12 processors, APFS.
- *Linux:* `ubuntu:26.04` in a container, the kernel 7.0.12-linuxkit, 12 processors, an ordinary user with a descriptor limit of 1024; ext4 (a volume, mounted at two places), tmpfs, and the overlayfs of the container itself.
- *macOS 26:* run 53090826004 of `check-macos`, on the merged change of 036: macOS 26.7.3, build 25G342, 3 processors, image `macos-26-arm64`. The main session read the lines from the log and handed them to this design; they are in E1 to E6 below, with what each means here. No machine of the loop runs that system.

The instrument is the probe of 028 with the attempt of this design added to it: `tasks/033-platform-link-attempt/probe/` holds the difference to `tasks/028-platform-link-walk/probe/src/main.rs` and the scripts of the container runs; `notes.md` says how it was run. Its readers, as the rows name them:

- *the attempt of this design* (`latect-scan` with `PROBE_NLINK=1`): the first 40 links held, no folder rule, a link that is not held known by its number, its text and its change date, a hold that finds its link gone made again (R2), the end check of section 5;
- *number, text and change date* (`latect-scan`): the same without the rule for a link that is gone. It is the second draft of this design, and M17 is why the rule came in (D6);
- *number and text* (`late-scan`): the same without the change date either. It is the first draft of this design, and its rows are why the change date came in (D6);
- *the sketch of 028* (`new2-scan`): as “number and text”, but a link that is not held is not looked up by its number, and its end check is `symlink_metadata` and `read_link` by the path (028, section 12, “The end check”);
- *with the file handle* (`latefh-scan`): as “number and text”, with the bytes of the file handle of Linux in the place of the text;
- *the walk of 137* (`old-scan`): texts by `read_link`, the end check of 137 E2.

A *call* of a reader is one scan as 137 makes it: an attempt, and a second one when the first was out of date; “refused” is a call whose two attempts were both out of date. Only the runs of M16 make one attempt for a call. A swapper that *never rests* replaces its links as fast as it can.

| Id | What | Where | Result |
| --- | --- | --- | --- |
| M1 | A link is replaced 200 000 times by a rename of a new link over its name, with two texts in turn; nothing is held; after every replacement the link is opened, asked and closed | ext4 | The 200 001 links had 2 file numbers. 199 999 times the link had a number that an earlier link had, and every one of those times it also had the text of that earlier link: number and text come back together. The bytes of the file handle were the same 0 times (type 1, 8 bytes: the number and a generation). The change date was the same 0 times in this loop, which asks every link about itself |
| M2 | The same | tmpfs | 200 001 numbers: no number came back. File handles are given (type 1, 12 bytes) |
| M3 | The same | overlayfs | 2 numbers, as on ext4; number and text came back together 199 999 times. The plain call for a file handle is refused for every link (`EOPNOTSUPP`). Made again with the flag `AT_HANDLE_FID`, which asks for a handle that identifies only and which Linux has from 6.5 on, it gave one for every link (type 248, 32 bytes), and the bytes were the same 0 times in 199 999 |
| M4 | The same | APFS | 200 001 numbers: no number came back (028 M3 had the same for 20 000). macOS has no file handle of this kind |
| M5 to M11, M15, M16 | Scans against a swapper: the layouts, the readers and the counts | ext4, tmpfs, overlayfs, APFS | The tables of the swap runs below |
| M12 | The cost of one scan, nothing moved: 100 plain workflow files; 100 workflow files that are all links; 9 999 workflow files that are all links, with the descriptors counted at the end check and the largest resident set of the process | ext4, tmpfs, overlayfs, APFS | The table of costs below |
| M13 | The descriptor limit of a service | The Mac of the loop | `launchctl limit maxfiles` answers 256 as the soft limit and “unlimited” as the hard one. The user of the container has 1024 |
| M14 | The change date, asked less often: as M1 with 400 000 replacements, of which only every second link, and then only every fourth, is opened and asked, so that the links between them come and go without a question. And the readers with and without the change date on a tree at rest, 5 000 scans of 100 links each | ext4, tmpfs, overlayfs, APFS | ext4: every asked link had the number and the text of the one asked before it, 200 000 times and 100 000 times, and its change date 0 times. overlayfs: the same counts, and 0 times. tmpfs: no number came back. At rest the two readers asked the same number of questions on all four (1 598, 1 597, 1 597, 1 443), and no scan gave another answer than the first: the change date of a link at rest does not move |
| M17 | The change date under a swapper that never rests. A second thread replaces one link as fast as it can, with two texts in turn. The reader makes one hold of the link (open, the handle about itself, its text, close), waits until the swapper has counted three replacements more, so that at least two were made wholly after that hold, and makes a second hold. Counted: how often the second hold gave the number, the text and the change date of the first, of a link that was certainly replaced at least twice in between; and how many holds were of a link that had no name any more, which the handle says by the link count 0. Four times: as it is; with the folder of the link asked before every hold, as a walk through the folder asks it; with a hold of a link without a name made again, at most sixteen times, which is R2; and with both | ext4, tmpfs, overlayfs, APFS | Of 500 000 pairs each on Linux. ext4, as it is: the number came back 3 675 times, with the text 3 480 times, with the change date 2 333 times, and **with the text and the change date 2 306 times**; 7 726 holds were of a link without a name. With the folder asked: 9 686, 9 564, 118 and **109**; 36 818 such holds. With R2: 1 433, 1 210, 1 and **0**. With R2 and the folder asked: 9 355, 3 342, 0 and **0**. overlayfs, in the same order: 749, 665, 251 and **213**; 1 387, 1 300, 83 and **80**; with R2 605, 523, 0 and **0**; with both 562, 484, 0 and **0**. tmpfs: no number came back in any of the four runs, which had 81 680, 11 430, 87 601 and 9 609 holds of a link without a name. APFS, 20 000 pairs as it is: no number came back. With R2, sixteen holds in a row found their link gone in 29 and 2 pairs on ext4, in 1 and 0 on tmpfs and in 0 and 16 on overlayfs; such a pair is not counted, and in an attempt that step is out of date (H7) |

*The swap runs, two attempts for a call (M5 to M11, M15).* One line is one run. A *mix* is an answer that no state of the tree gives. The layouts:

- *two links:* the layout `scan-two` of 028 M16. Two links each go there and back; the states are (oa, ia), (ob, ia), (ob, ib), (ob, ia), and a scan that shows `m.yaml` of oa with `w.yaml` of ib is a mix;
- *one link, two paths:* the layout `scan-alt` of 028. One link is reached under two walked paths; on ext4 the second path is a second mount of the volume, on APFS it is `/System/Volumes/Data` in front of the first. A scan that shows the two entries behind the link from two targets is a mix;
- *behind 41 links:* every attempt first walks 41 links at rest, so that no moving link is among the 40 that are held;
- *60 between* and *300 between:* two links behind 41 links, with that many links at rest between the two moving links in the order of the records, so that their two checks at the end lie far apart.

| Id | Layout | Where | Reader | Calls | Moves | Mixes | Refused |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M5 | Two links, every link held | ext4 | Number and text | 500 000 | 3 467 670 | 0 | 455 096 |
| M6 | One link, two paths, every link held | ext4 | Number and text | 500 000 | 4 853 932 | 0 | 499 256 |
| M7 | Two links behind 41 links | ext4 | The sketch of 028 | 500 000 | 37 003 110 | 0 | 191 357 |
| M7 | The same | ext4 | Number and text | 500 000 | 38 290 046 | 0 | 191 001 |
| M7 | The same | ext4 | Number, text and change date | 300 000 | 27 538 024 | 0 | 292 059 |
| M7 | The same | ext4 | The attempt of this design | 300 000 | 27 110 643 | 0 | 299 310 |
| M7 | The same | ext4 | With the file handle | 500 000 | 49 434 135 | 0 | 492 708 |
| M8 | The same | tmpfs | Number and text | 500 000 | 103 137 494 | 0 | 498 484 |
| M8 | The same | tmpfs | With the file handle | 500 000 | 109 368 905 | 0 | 499 435 |
| M8 | The same | overlayfs | Number and text | 300 000 | 14 896 773 | **10** | 82 982 |
| M8 | The same, a second run | overlayfs | Number and text | 300 000 | 15 358 638 | **2** | 95 066 |
| M8 | The same | overlayfs | Number, text and change date | 300 000 | 19 378 296 | 0 | 299 867 |
| M8 | The same | overlayfs | The attempt of this design | 300 000 | 18 464 177 | 0 | 290 448 |
| M8 | The same | overlayfs | With the file handle, by `AT_HANDLE_FID` | 300 000 | 21 807 768 | 0 | 299 890 |
| M8 | The same | APFS | Number and text | 300 000 | 7 499 804 | 0 | 257 032 |
| M9 | 60 between | ext4 | The sketch of 028 | 100 000 | 19 850 835 | **34** | 39 578 |
| M9 | The same | ext4 | Number and text | 100 000 | 21 681 621 | 0 | 50 324 |
| M9 | The same | ext4 | Number, text and change date | 100 000 | 23 192 269 | 0 | 99 553 |
| M9 | The same | ext4 | The attempt of this design | 100 000 | 23 242 104 | 0 | 99 898 |
| M9 | The same | ext4 | With the file handle | 100 000 | 24 591 841 | 0 | 99 991 |
| M9 | The same | tmpfs | Number and text | 100 000 | 50 973 138 | 0 | 99 748 |
| M9 | The same | overlayfs | Number and text | 60 000 | 8 602 870 | 0 | 23 732 |
| M9 | The same | overlayfs | Number, text and change date | 60 000 | 9 454 084 | 0 | 59 919 |
| M9 | The same | overlayfs | With the file handle, by `AT_HANDLE_FID` | 60 000 | 10 711 939 | 0 | 59 361 |
| M9 | The same | APFS | Number and text | 60 000 | 3 938 877 | 0 | 59 955 |
| M9 | 300 between | ext4 | Number and text | 30 000 | 22 747 331 | 0 | 14 711 |
| M9 | The same | ext4 | Number, text and change date | 30 000 | 23 860 823 | 0 | 29 907 |
| M10 | One link, two paths, behind 41 links | ext4 | The sketch of 028 | 500 000 | 42 938 872 | **142 405** | 306 539 |
| M10 | The same | ext4 | Number and text | 500 000 | 42 959 921 | **127 959** | 283 007 |
| M10 | The same | ext4 | Number, text and change date | 300 000 | 28 654 507 | 0 | 297 275 |
| M10 | The same | ext4 | The attempt of this design | 300 000 | 28 666 865 | 0 | 299 710 |
| M10 | The same | ext4 | With the file handle | 500 000 | 50 475 981 | 0 | 491 180 |
| M10 | The same | APFS | Number and text | 100 000 | 2 785 176 | 0 | 97 300 |
| M15 | Two links behind 41 links | ext4 | The walk of 137 | 200 000 | 10 459 639 | **5** | 62 021 |
| M15 | The same | overlayfs | The walk of 137 | 200 000 | 7 083 192 | **6** | 72 500 |
| M15 | One link, two paths, behind 41 links | ext4 | The walk of 137 | 200 000 | 12 199 462 | **3 355** | 135 784 |
| M11 | Two links behind 41 links, the swapper paced | ext4 | Number and text | 200 000 | 99 992 | 0 | 0 |
| M11 | The same | ext4 | With the file handle | 200 000 | 99 995 | 0 | 0 |
| M11 | One link, two paths, behind 41 links, the swapper paced | ext4 | Number and text | 200 000 | 99 986 | 0 | 0 |
| M11 | The same | ext4 | Number, text and change date | 100 000 | 50 000 | 0 | 0 |
| M11 | The same | ext4 | The attempt of this design | 100 000 | 49 999 | 0 | 0 |
| M11 | Two links behind 41 links, the swapper paced | ext4 | The attempt of this design | 100 000 | 49 951 | 0 | 0 |

All runs but those of M11 have a swapper that never rests; the paced one of M11 makes one move and the next when two calls more have returned. No hold was without an answer for its text in any of these runs. In the rows of the attempt of this design a hold found its link gone and was made again 121 974 times (M7), 159 501 times (M8), 52 922 times (M9) and 355 261 times (M10), and 0 and 3 times in the two paced runs. On APFS and on tmpfs no number comes back (M2, M4), so there the three drafts differ only in how many of their attempts hold.

What the lines say:

- *With every link held* (M5, M6) no run gave a mix, and most calls are refused: 91 of 100 with two links, and all but 744 of 500 000 with one link under two paths.
- *Number and text alone* let through what this design must not let through: 127 959 mixes in 500 000 calls with one link under two paths (M10), more than the walk of 137 gives there (M15: 3 355 in 200 000), and 10 and 2 in 300 000 with two links on overlayfs (M8). That it gave none with two links on ext4 (M7), where 62 of 100 calls were answered although each moving link was replaced about ten times during an attempt, is a matter of that layout and no rule. The likely reason, reasoned and not measured: ext4 gives the inner link, in its second state, the very number that the outer link has in its first, so the attempt meets a number that it knows with another text, and is out of date (R3). The sketch of 028, which does not look a number up, gave 34 mixes once the two checks lay apart (M9).
- *With the change date,* with and without the rule of R2 for a link that is gone, no run gave a mix, and neither did the reader with the file handle. All three refuse nearly every call under a swapper that never rests, as a reader must that sees every replacement. That the runs without the rule gave no mix either, although a late hold can pass there (M17), says how much must come together for a mix, and not that the rule is spare: a mix needs such a hold and, in the same attempt, a second record that was read in the other state.
- *The walk of 137* gave mixes in each of the three runs that were made with it (M15): it is the limit that 137 was published with.
- *A paced swapper* gave no refusal and no mix (M11).

*The swap runs, one attempt for a call (M16).* A call is one attempt, as in the swap cases of section 7, and *out of date* is an attempt that did not hold. The reader is the attempt of this design. *In bursts* is the swapper of T5: 1 001 moves as fast as it can, then a rest until two calls more have returned.

| Layout | Where | Swapper | Attempts | Moves | Mixes | Out of date | Held, by its answers |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Two links behind 41 links (case 25) | ext4 | In bursts | 40 000 | 1 746 720 | 0 | 36 609 | 818, 1 708 and 865 |
| The same | tmpfs | In bursts | 40 000 | 3 581 955 | 0 | 33 651 | 1 567, 3 200 and 1 582 |
| The same | overlayfs | In bursts | 40 000 | 1 201 452 | 0 | 37 626 | 572, 1 204 and 598 |
| The same | APFS | In bursts | 50 000 | 657 426 | 0 | 45 540 | 356, 3 704 and 400 |
| The same | ext4 | Never rests | 100 000 | 4 568 081 | 0 | 99 728 | 45, 172 and 55 |
| The same | tmpfs | Never rests | 100 000 | 10 017 183 | 0 | 97 576 | 545, 1 174 and 705 |
| The same | overlayfs | Never rests | 100 000 | 3 205 153 | 0 | 99 972 | 3, 21 and 4 |
| The same | APFS | Never rests | 50 000 | 781 245 | 0 | 47 476 | 122, 2 014 and 388 |
| One link above a tree (case 20) | ext4 | In bursts | 200 000 | 407 123 | 0 | 185 038 | 8 047 and 6 915 |
| The same | ext4 | Never rests | 200 000 | 412 407 | 0 | 192 660 | 4 108 and 3 232 |
| Two links, every link held (case 21) | ext4 | In bursts | 200 000 | 751 627 | 0 | 185 869 | 424, 12 933 and 774 |
| The same | ext4 | Never rests | 200 000 | 755 659 | 0 | 184 266 | 270, 14 470 and 994 |
| One link, two paths, every link held (case 23) | ext4 | In bursts | 200 000 | 991 021 | 0 | 198 598 | 710 and 692 |
| The same | ext4 | Never rests | 200 000 | 989 384 | 0 | 199 886 | 64 and 50 |
| The same | APFS | In bursts | 50 000 | 79 808 | 0 | 49 550 | 230 and 220 |
| The same | APFS | Never rests | 50 000 | 84 017 | 0 | 47 685 | 1 032 and 1 283 |

Every run saw each answer of its case, and none saw another. The shares move with the load of the machine: on APFS, where other sessions were building, more attempts held in the run that never rests than in the one in bursts with one link under two paths, and fewer with two links. What does not move is what the cases stand on: after every burst one attempt is made on a tree at rest. In these runs a hold found its link gone and was made again between 5 668 and 45 211 times a run.

The same sixteen runs, and one more with two links on tmpfs, were also made before R2 had its rule for a link that is gone, with “number, text and change date”: no mix either. Under the swapper that never rests, in the layout of case 25, 37 of 100 000 attempts held there on ext4, 50 of 100 000 on tmpfs, 350 of 100 000 on overlayfs and 2 033 of 50 000 on APFS. Their lines are in `probe/out/linux-r3.out` and `probe/out/mac.out`.

*The costs (M12).* One scan of a tree at rest; a *question* is a call to the system as the probe counts them, every call but a close; the time is the mean of one scan. The times of APFS are of runs that were made one after the other while the Mac was quiet; on the loaded machine the walk of 137 took up to twice as long and the attempt the same as here. The rows of 100 plain files on Linux, and those with the file handle and with the folder rule, were run as “number and text”, and the others as “number, text and change date”; both differ from the attempt of this design in comparisons and in no question. With the rule of R2 the scan of 100 links asked the same 1 598, 1 597 and 1 597 questions on ext4, tmpfs and overlayfs, in 719, 655 and 758 µs of a later run, and no scan gave another answer than the first.

| A scan of | Where | The walk of 137 | The attempt of this design | With the file handle | With the folder rule for the held links |
| --- | --- | --- | --- | --- | --- |
| 100 plain files | ext4 | 111 questions, 64 µs | 115 questions, 64 µs | | |
| 100 plain files | tmpfs | 110 questions, 57 µs | 114 questions, 57 µs | | |
| 100 plain files | APFS | 118 questions, 150 µs | 121 questions, 168 µs | | |
| 100 files that are links | ext4 | 1 011 questions, 442 µs | 1 598 questions, 687 µs | 1 760 questions, 743 µs | 4 819 questions, 1 815 µs |
| 100 files that are links | tmpfs | 1 010 questions, 430 µs | 1 597 questions, 645 µs | 1 759 questions, 689 µs | 4 818 questions, 1 739 µs |
| 100 files that are links | overlayfs | | 1 597 questions, 744 µs | | |
| 100 files that are links | APFS | 1 018 questions, 865 µs | 1 443 questions, 3 358 µs | | |
| 9 999 files that are links | ext4 | 100 001 questions, 50 ms | 169 881 questions, 82 ms | 189 841 questions, 85 ms | |
| 9 999 files that are links | tmpfs | | 169 880 questions, 76 ms | | |
| 9 999 files that are links | APFS | 100 008 questions, 122 ms | 149 928 questions, 475 ms | | |

At the end check of the scan of 9 999 links the process had 44 descriptors open on all three file systems: the 40 held links, its three standard ones and the one of the count itself. With the walk of 137 it had 4.

The largest resident set of the probe for the scan of 9 999 links, whose texts have 13 bytes: on ext4 12.9 MB with the walk of 137 and 12.5 MB and 13.3 MB in two runs with the attempt; on APFS 15.0 MB and 15.8 MB. So the records of 9 999 links are within the noise of the process, which also keeps the 9 999 names and answers of the scan itself. That holds only when a record keeps its text at the length of the text. The hold reads a text into a buffer of 1 024 bytes or more, and a probe that kept that buffer in every record had 49.6 MB on ext4, where it reads into 4 097 bytes, and 30.6 MB on APFS (B2).

*The folder rule of 028 (L4), counted from the code:* `record` in `crates/pero-platform/src/walk.rs` asks for every new link the folder of the link and, once, the folder of every kept record, and then the walked path of every kept record of the same folder that has another name. A walk of one path keeps at most 41 records, so that is at most 820 questions. In an attempt, with n links in one folder, which is what a workflows folder full of links is, the k-th new link would ask k − 1 such questions: n(n − 1)/2 in all, 4 950 for 100 links and about 50 million at the bound of 10 000. Kept for the held records alone it is at most 40 questions for every new link: M12 has it measured for 100 links, and at the bound it would be about 400 000 questions on top of 150 000.

**From the run on macOS 26** (run 53090826004; the lines as the main session read them):

- E1. *The line of the system:* `pero-platform: system macos, version 26.7.3, build 25G342, 3 processors`.
- E2. *Premise 1, the question about an entry:* `4 of 4 rounds passed; 1000000 calls, 33100 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row`. So the question that the end check asks about a held link (C2) answered every time on that system while the link was replaced.
- E3. *Premise 2, one hold of a link:* `400000 holds, 57299 moves, 178070 times the text a, 183617 times the text b; no answer: 0 times the open, 0 times the handle about itself, 38313 times the text, 0 times the flags, at most 15 holds in a row; the runs by their length: 1: 29585, 2: 1733, 3: 670, 4: 297, 5: 156, 6: 85, 7: 53, 8: 24, 9: 8, 10: 3, 11: 4, 12: 2, 13: 2, 15: 1`. A hold that is made while the link is replaced loses its text there, 38 313 times for 57 299 moves, and fifteen times in a row once: one short of the sixteen that end an attempt out of date (028 L1).
- E4. *Premise 3, a link that is held:* `20000 replacements, 0 new links with the held number, 0 changes of the held link, 20000 times no answer for its text`. A held link keeps its number there too, and no new link gets it: the end check by number stands on that system. Its handle never gives the text again once the name is replaced; this design asks a handle for its text once, at the hold, and never again.
- E5. *Premise 4, a file whose name is replaced:* `400000 calls, 60705 moves; the question: 400000 times a regular file, 0 times no answer …; the open: 203905 times the file x, 196095 times the file yy, 0 times no answer`. And the premise of `pero-config`: `config_link_premise: case 1: … 800000 calls, 26626 moves, … 13263 questions without a text, at most 2 of them in one call`.
- E6. *The nine swap cases of `platform_walk`,* each `5 of 5 rounds passed` with 100 000 calls, on macOS with the swapper that has a limit (036): case 20, 39 224 moves, the swapper waited 449 times; case 21, 57 651 and 325; case 22, 71 801 and 351; case 23, 84 180 and 1 319, with `74 times Changed`; case 24, 93 900 and 1 101, with `0 times Changed`; case 25, 107 134 and 949; case 26, 14 967 (paced); case 27, 13 651 (paced); case 28, 51 384 and 288. `Changed` came in case 23 alone, one link under two spellings, which allows it (028 H3). The longest run of holds without a text was 15, so the bound of sixteen was not met in that run.

What these mean for this design: of the three ways in which an attempt asks (Q6), two were asked there while a link was replaced, the question about an entry (E2) and the hold (E3); the third, the listing of a folder by a walked path, has no line of that run; a hold can give nothing, and the walk of an attempt makes it again as 028 L1 says; the end check asks a held link with the question of E2 and never asks a handle again (E4); and an attempt is out of date when a link is replaced during sixteen holds in a row, which E3 shows to be within reach of a swapper that never pauses (H7, T5).

## 3. Decisions

Every decision here is an assumption in the sense of `CLAUDE.md`, “Source of truth”: the concept does not mention symbolic links. They are recorded in `docs/open-questions.md` under `## 033-platform-link-attempt`. The decision of the person of 2026-12-30 stands behind all of them: a secrets file or a workflow source may sit behind a symbolic link that is replaced while the daemon runs, and each read gives the old file, the new file or a named refusal.

- **D1. One type, four questions and an end check; no driver.** `WalkAttempt` gives what 137, section 11, lists: one set of records over all walks, a walk of an absolute text, the question about one entry of a folder at a place, the listing of a folder at a place, whether a folder may be entered, the end check, and a bound that the caller gives. It does not make a second attempt: 137 E4 stays in `pero-config` with 138, as the board row says, and a function that takes a closure and runs it twice would be the only generic driver of the crate, for one caller. (The board row; 137, section 11; 028, section 13, item 5.)
- **D2. `Place` and `Listing` are opaque, `Found` and `AttemptError` are plain.** 028, section 13, item 5, asked that every value an attempt gives back can be built by a caller, so that 138 can put a double in its place. This design keeps that for `Found` (public fields) and `AttemptError` (public variants), and changes it for `Place`: a place that a caller could build would let it ask below a path that no walk has walked, and then the system would follow the links in it, which is the one thing the type exists to prevent (028 W5). The small trait of 138 names the place and the listing as associated types, as the private trait of 137 already names its listing, and its double brings its own. (`CLAUDE.md`, “Design rules”: the decision of 2026-12-30 asks for a named refusal, never a third file.)
- **D3. No walk of a text with several parts below a place.** `entry` takes one name. The scan and the lookup of 137 never walk more below a place (137 N2 to N4, L1), and 225 asks paths that it can give as absolute texts to `walk`, where the kept records answer for the links that the lookup crossed. A walk of several parts can be added later without changing anything here.
- **D4. The attempt does not apply the folder rule** (028 L4). 028 left this open for this design. Inside the premise of section 5 the rule never changes the verdict of an attempt: it merges two walked paths of one entry only when the first of the two links has left its name, and then the end check throws the attempt away in any case. What it would change is the cost: up to 40 questions more for every new link when it is kept for the held records alone, three times the questions of a scan of 100 links (M12), and n(n − 1)/2 questions for n links in one folder when it is kept for all (section 2), where the attempt asks none. One link under two walked paths is still one record while it is not replaced (R3), and a replaced one gives no mix (M6). The walk of one path keeps the rule: it has no end check (028 D9).
- **D5. The first 40 links of an attempt are held, and not more** (028 D17, kept). Holding is what makes the end check exact: a held link keeps its number, and no other link gets it (028 S4; E4 for macOS 26). It costs one descriptor for each held link for the time of the attempt. 028, section 12, and its design review 1, F11, asked this design to weigh holding more. It does not: a service of macOS starts with a soft limit of 256 descriptors (M13), a scan runs inside the daemon beside its socket, its clients and whatever its running steps need, and a source can have thousands of links; and holding more moves the border without closing anything, while the file systems that were measured to give a number again can be closed without any descriptor (M1 to M3; the row proposed in section 11). Which links are the first 40 is in the hand of the caller: the links that a deploy moves stand above a source or an apps root, and an attempt that walks its roots first holds those (section 12, for 138).
- **D6. A link that is not held is known by its number, its text and its change date, and all three come from one handle.** In a walk, a hold that gives the number of such a record is that link when it gives its text and its change date too, and otherwise the attempt is out of date (R3). At the end check such a link is held anew, so that the three are of one object (C2). The sketch of 028 asked the path twice there, with `symlink_metadata` and `read_link`, which can be answers about two links; and `read_link` is a question that 028 took out of the walk (028 W5, D4). The new hold is four calls to the system on Linux and three on macOS, with a close, where a question by the path is one, for each link beyond the fortieth (M12).

  The change date is not in the sketch of 028. It came in because of what number and text alone let through on ext4, where a number comes back at once and, under a swapper of two texts, the text with it (M1): one link under two walked paths behind forty links at rest gave a mix in 127 959 of 500 000 calls (M10). That is more than the walk of 137 gives in the same layout, 3 355 in 200 000 (M15), because a hold is several calls where `read_link` is one, so more moves fall between two checks; number and text alone would have made the daemon worse there than it is today. The change date costs nothing, because the hold already asks the handle about itself and the date is in that answer; it needs no call, no `unsafe` and no branch by system. With it the same layout gave no mix in 300 000 calls (M10). For a link at rest it changes nothing: the date of a link changes only when the link itself is changed (M14: no attempt failed at rest, on four file systems).

  *The change date counts only while the link has a name* (R2, C2). When every link is asked while it is there, its date never came back with the number and the text (M1, M3, M14). But a hold can be late: the link is replaced between the open of the hold and the answer of its handle, and the date that the handle then gives is the date of the removal. A link that is made in the same moment can get that date, with the number and the text: under a swapper that never rests that happened in 2 306 of 500 000 pairs of holds on ext4 and in 213 on overlayfs (M17). The handle says that it is late, by the link count 0 in the same answer. So an attempt takes such a hold for one that gave nothing and makes it again, and the end check takes it for a path that does not hold. With that the three came back in none of 1 000 000 pairs on ext4 and in none of 1 000 000 on overlayfs (M17), and no swap run gave a mix (M16, and the rows of the attempt of this design in M7 to M11). It costs no call. It is not a proof either: what is left is the first limit of section 13, and what closes that without a clock is the file handle (section 11). The rule is the attempt’s alone: a read of one path holds every link, knows none by a date, and answers for the old target when its hold was late, as it may (K4).
- **D7. The end check asks every walked path under which the attempt keeps a link,** also the second path of a link that was reached under two (R3). Inside the premise the second path names the same entry and the question is spare; outside it (a hard link of a link) it is what finds a second name that was replaced. One rule for all, and the bound counts the same paths.
- **D8. The bound is the caller’s, counts walked paths of links, and is checked before a link is opened** (137 E6; 028 D17). 138 gives 10 000. A link is not opened when the attempt is full, so the answer does not depend on what the hold would have found.
- **D9. “Out of date” and “full” end an attempt; every other error is an answer** (137 E3, E5, E6, N7). After either of the two, every question answers the same again and asks nothing.
- **D10. Nothing at the end check is asked twice.** An answer that is not the expected one, an error of any kind, and no answer (`InvalidInput`) all mean that the attempt does not hold, as every error does in 137 E2. In a walk a question without an answer is asked again up to sixteen times (028 W6, L1), because there “no answer” must not be read as a property of the entry. At the end check it can only cost an attempt, never give a wrong one; and on the one system that is known to give no answer, it does so for a link that is being replaced (E3, E4), which is what the check looks for.
- **D11. `enter` asks `symlink_metadata` for the walked path with `/.`,** the question of 028 W4, where 137 P8 asks `read_link` for the same path and reads `InvalidInput` as “yes”. The answers are the same for a folder that may be searched, one that may not, and an entry that is no folder; and the attempt keeps to two kinds of questions and the listing (Q6).
- **D12. A type of errors of its own.** `AttemptError` has the refusals of a walk that an attempt can give, with the fields of `WalkError` (the path is a `PathBuf`, because a place need not be UTF-8) and its texts (`Io` says “read” where `WalkError` says “walk”, because it is also the answer of a listing), and three that only an attempt has. `WalkError` is not used: it has `Changed` and `NotRegular`, which an attempt never answers, and the enums of the workspace are not `#[non_exhaustive]`, so a caller would have to handle what cannot come. (`CLAUDE.md`, “Errors”.)
- **D13. The acceptance target has its own support, and shares none by `#[path]`.** Its swapper is also another one, a cycle of moves over several names as `config_links` has it, so the support of `platform_walk` does not fit as it is. And the support of `platform_walk` writes the name of its target into every line, is frozen with that target, and was changed by 036 through a specification review after it was frozen; a second target that loads it by `#[path]` would change with it without a review of its own. The tree already says “Test targets share no code” (`tests/acceptance/tests/platform_walk/support.rs`), and 028 and 137 each copied.
- **D14. Every swap case allows out of date in any number, and its swapper rests after every 1 001 moves, on both systems.** 036, section 13, point 3, asks for one of the two on macOS; this design needs both, on both systems.

  *Out of date is allowed,* because an attempt that a move crosses is out of date by design (H3). Under a swapper that never rests most attempts are: in the layout of case 25 all but 272 of 100 000 on ext4, all but 2 424 of 100 000 on tmpfs, all but 28 of 100 000 on overlayfs and all but 2 524 of 50 000 on APFS (M16).

  *The swapper rests,* so that a round ends by a rule and not by luck. A round must see two different answers. How many attempts hold between two moves of a swapper that never rests depends on the machine and the file system (M16), and on macOS 26, where a hold loses its text under a replacement (E3), nobody has measured it. So the swapper of the cases that are not paced moves *in bursts* (T5): 1 001 moves as fast as it can, then a rest until two calls more have returned. During a burst the reader races a swapper that never pauses, as in the measurements of section 2. In every rest one attempt is made on a tree at rest, and it holds (H5).

  *Not the limit of 036.* `platform_walk` has, on macOS, at most 8 moves while no call returns. A call of these cases is a whole scan and far longer than eight moves, so those moves would all fall on its first questions, and none between a hold and the end check. And 8 is a whole number of the cycles of two and of four moves that the cases have, so every rest would show the same state. 1 001 is a multiple of neither, so the state at rest is the next one of the cycle each time, and two rests give two different answers in every case.
- **D15. No new dependency, no `unsafe`, no `cfg(target_os)`.** The module is plain Rust on `std` and on the hold of `src/sys/`, which gets no new call (K1).

### The four points of 036, section 13

They bind this design; this is where each is met.

1. *A call answers for the old target, for the new target or with `Changed`, never for a third file.* `open_walked` and `walk_path` answer as before (K4). The attempt has the same rule in its own words: an attempt that holds answers as one moment (H1), and one that does not hold is no answer (C6, H8). It never answers `Changed`; its word is `OutOfDate`, for one attempt.
2. *`Changed` by holds without an answer needs sixteen replacements during each of two attempts; one replacement costs one hold at most.* In an attempt sixteen holds in a row of one step make that one attempt out of date (X1, H7), and the second attempt is the caller’s. One replacement costs one hold at most in a walk; at the end check it costs the attempt, as it must (H3).
3. *Nobody may rely on “no `Changed` however often a link is replaced”; a caller that must not fail tries again on `Changed` alone; a test with a swapper that never pauses on macOS allows `Changed` or gives the swapper a limit.* Section 8 says what a caller does. Every swap case allows out of date, the word of an attempt for what `Changed` is to a read, in any number, and its swapper rests after every 1 001 moves (D14, T5, T6).
4. *The facts of macOS 26.* E1 to E6 of section 2, from the one run of 036, with its id.

## 4. Interface

All of it is public at the root of `pero-platform`. The module is `crates/pero-platform/src/attempt.rs`.

```rust
/// One attempt to read many paths so that they are answered as they were together at one
/// moment.
pub struct WalkAttempt { /* private */ }

impl WalkAttempt {
    /// An attempt that keeps at most `bound` walked paths of links. It has asked nothing.
    pub fn new(bound: usize) -> WalkAttempt;

    /// Walks an absolute path from `/` and says what it names.
    pub fn walk(&mut self, path: &str) -> Result<(Place, Found), AttemptError>;

    /// Says what the entry `name` of the folder at `place` names.
    pub fn entry(&mut self, place: &Place, name: &std::ffi::OsStr)
        -> Result<(Place, Found), AttemptError>;

    /// Lists the folder at `place`.
    pub fn list(&mut self, place: &Place) -> Result<Listing, AttemptError>;

    /// Says whether the folder at `place` may be entered.
    pub fn enter(&mut self, place: &Place) -> Result<(), AttemptError>;

    /// The end check: whether every link that the attempt read is still the link under its
    /// walked path. It ends the attempt.
    pub fn holds(self) -> bool;
}

/// A place that an attempt reached: a path without a symbolic link, and the count of links on
/// the way to it. Only an attempt makes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place { /* private */ }

impl Place {
    /// The walked path, as `WalkedPath::path()` of 028 has it.
    pub fn path(&self) -> &std::path::Path;
    /// The number of link texts that were read or used again on the way from `/`.
    pub fn links(&self) -> usize;
}

/// What the system said about the entry at a place, in one answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// `None` for a regular file; never `Some(EntryKind::Link)`.
    pub kind: Option<EntryKind>,
    /// The twelve permission bits.
    pub mode: u32,
    /// The user id of the owner.
    pub owner: u32,
    pub device: u64,
    pub file_number: u64,
    /// The size in bytes, as the system gives it for the entry.
    pub size: u64,
    pub modified_seconds: i64,
    pub modified_nanoseconds: i64,
    pub changed_seconds: i64,
    pub changed_nanoseconds: i64,
}

impl Found {
    /// `kind` is `None`.
    pub fn is_file(&self) -> bool;
    /// `kind` is `Some(EntryKind::Folder)`.
    pub fn is_folder(&self) -> bool;
}

/// The names of the entries of a folder, read as they are taken.
#[derive(Debug)]
pub struct Listing { /* private */ }

impl Iterator for Listing {
    type Item = std::io::Result<std::ffi::OsString>;
}

/// Why a question of an attempt gave nothing.
#[derive(Debug, thiserror::Error)]
pub enum AttemptError {
    #[error("the path {} does not start with /", path.display())]
    NotAbsolute { path: PathBuf },
    #[error("cannot read the path {}", path.display())]
    Io { path: PathBuf, #[source] source: std::io::Error },
    #[error("more than 40 symbolic links on the path {}", path.display())]
    TooManyLinks { path: PathBuf },
    #[error("the symbolic link {} on the path {} is not followed: it belongs to the user with the id {owner}, and every user may write the folder that holds it", link.display(), path.display())]
    ForeignLink { path: PathBuf, link: PathBuf, owner: u32 },
    #[error("the symbolic link {} on the path {} may not be read by the user of the process", link.display(), path.display())]
    UnreadableLink { path: PathBuf, link: PathBuf },
    #[error("the symbolic link {} on the path {} is not followed: it lies on a mount with the option nosymfollow", link.display(), path.display())]
    NoFollowMount { path: PathBuf, link: PathBuf },
    #[error("a symbolic link changed during the attempt; the path {} was not answered", path.display())]
    OutOfDate { path: PathBuf },
    #[error("more than {bound} symbolic links were read in one attempt; the path {} was not answered", path.display())]
    TooManyKept { path: PathBuf, bound: usize },
    #[error("{name:?} is not the name of one entry of the folder {}", folder.display())]
    NotAName { folder: PathBuf, name: std::ffi::OsString },
}
```

- `EntryKind` is the type of `pero_platform::open` as it is; nothing is added to it.
- The types of the ten fields of `Found` after `kind` are those of `std::os::unix::fs::MetadataExt` for the same values, so the stamp of 137 (`device`, `file_number`, `size` and the four parts of the two dates) is read off it unchanged.
- All five types are `Send`. `WalkAttempt` is neither `Clone` nor `Copy`; it need not be `Debug`.
- `AttemptError` is not `#[non_exhaustive]` and has no `From` of another error. Its messages start in lower case, have no full stop at the end, and hold no secret: a path and the text of no file.
- The field `path` of an error is *what the call asked*, unchanged: for `walk` the text that it was given; for `entry` the walked path of the place with the name added, with one `/` between them, or none when the walked path is `/`; for `list` and `enter` the walked path of the place. `link` is the walked path of the link, as in `WalkError`.
- The doc comment of `WalkAttempt` says, in this order: what an attempt is for; the premise and H1 in two sentences; that an answer of an attempt that does not hold must not be used; the first limit of section 13, for a link after the fortieth, in two sentences; that the calls block and may be moved to a blocking thread; and the most descriptors (B1). The comments of the methods name their statements in words, not by number.

## 5. Behaviour

Words. *Text*, *entry*, *walked path*, *part*, *folder mark*, *out of date*, *no answer*, *the hold* and `me` are those of 028, section 5. A *record* is what an attempt keeps of one link: its device and file number, its owner, its text, its change date, the link count that the question about its entry gave when the record was made, and, for a *held* record, the open handle. The *change date* of a link is the time of the last change of the link itself, as its handle gives it of itself at the hold: the two values that `std::os::unix::fs::MetadataExt` calls `ctime` and `ctime_nsec`. A hold *finds its link gone* when it gave a symbolic link and its text (028 L1, the fifth end) and its handle gave the link count 0 (`nlink()` of the answer of the handle about itself) although the question about the entry had given a count above 0: the link was replaced between the open of the hold and the answer of its handle, and it has no name any more. A *kept path* is a walked path under which the attempt keeps a record. An attempt is *full* when it keeps as many paths as its bound says. The attempt has three states: *open*, *out of date* and *full*.

### The questions

- Q1. *`walk(path)`.* A path that does not start with `/`, the empty one included, is `NotAbsolute`. A path that starts with `/` and holds a NUL byte is `Io` whose source has the kind `InvalidInput`. Nothing is asked for either (028 A5). Every other path is walked from the walked path `/` with the count 0 by 028 W1 to W4 and W6, with R1 to R6 of this specification where 028 has L3 to L5, and with 028 L6, L7 and L8 as they are. Then the walked path is asked once with `std::fs::symlink_metadata` (the look, 028 A1 and W6): an error is `Io`; a symbolic link makes the attempt out of date; anything else is the answer, a `Place` with the walked path and the count, and a `Found` filled from that one answer.
- Q2. *`entry(place, name)`.* A name that is empty, is `.` or `..`, or holds a `/` or a NUL byte is `NotAName`, and nothing is asked. Otherwise the *entry path* is the walked path of the place with the name added.
  1. When the entry path is a kept path: step 3.
  2. Otherwise the entry path is asked with `std::fs::symlink_metadata` (028 W3, W6). An error is `Io`. An entry that is no symbolic link is the answer: a `Place` with the entry path and the count of `place`, and a `Found` filled from this one answer. Nothing more is asked: one question for an entry that is no link (137 P6).
  3. A symbolic link: the one part `name` is walked from the walked path and the count of `place`, as Q1 walks a part; the link is at the last part (028 L6); its text is walked to its end; and the look follows as in Q1. The question of step 2 is the question of 028 W3 for this part and is not asked again.
- Q3. *`list(place)`.* `std::fs::read_dir` for the walked path of the place. An error is `Io`. Otherwise the `Listing` gives the name of every entry as the system gives it, byte for byte, without `.` and `..`, in the order of the system; an error of the system for one entry is that item. It reads as it is taken, holds one descriptor until it is dropped, and is no part of the attempt: it keeps no record, and it may be dropped or kept as the caller likes. An error of the kind `InvalidInput` has no special meaning here.
- Q4. *`enter(place)`.* `std::fs::symlink_metadata` for the walked path of the place followed by `/.` (028 W4, W6); for the place `/` that is `/.`. Any answer is `Ok(())`: the place names a folder that the process may search. An error is `Io`.
- Q5. *The order in every call.* First the state: an attempt that is out of date answers `OutOfDate` and a full one `TooManyKept` (X1, X2). Then the checks of Q1 and Q2 that ask nothing. Then the questions.
- Q6. *What is asked of the system.* An attempt asks in three ways and in no other: `std::fs::symlink_metadata`, the hold of a link (028 L1) and `std::fs::read_dir`. It never calls `std::fs::read_link`, `std::fs::metadata` or `std::fs::canonicalize`. Every question names a walked path, in which no part was a link when it was asked, and at most one part more; none follows a link at its last part but `read_dir`, whose path is a walked path. Nothing is opened but links, for their holds, and the folder of a listing.
- Q7. *The values.* `Place::path()` starts with `/`, has no empty part, no part `.` and no part `..`, and ends with `/` only when it is `/`; it need not be UTF-8. `Found::kind` is `None` for a regular file, `Some(EntryKind::Folder)` for a folder, and never `Some(EntryKind::Link)`; `mode` is the mode `& 0o7777`. The values of a `Found` are of one answer about a path at one moment, not of a handle (028 P1).
- Q8. *A place belongs to its attempt.* `entry`, `list` and `enter` are for places that the same attempt gave. The crate does not check it; a place of another attempt is asked as if the attempt had walked it, and the end check then knows nothing of the links on its way.

### The records

- R1. *A kept path answers.* When a walk comes to an entry whose walked path is a kept path, the record is the answer: nothing is asked about the entry and nothing is held. 028 L6 and L7 follow. So within one attempt a link under one walked path has one text and one owner, however many walks cross it (137 P3; 028 L9).
- R2. *Otherwise the link is held,* after 028 W3 has found it a symbolic link and R6 has found room: the hold of 028 L1 with its five ends, made again while it gives nothing, at most 16 holds; and 028 L2 for every hold that gave a text. *In an attempt a hold that finds its link gone is a hold that gave nothing:* it is made again, it counts among the 16, and nothing of its answer is used, neither its text nor its change date nor what 028 L2 would judge. The count of the question is the one that 028 W3 has just got for this entry. When that count is 0 itself, on a file system that gives no link counts, the rule does nothing.
- R3. *A number that the attempt knows.* When the attempt has a record with the device and the file number of the handle:
  1. *The record is held:* the entry is that link under another walked path. The record is the answer and is kept under this walked path too; the new handle is closed.
  2. *The record is not held, and the handle gave its text,* byte for byte, *and its change date,* both values: the same.
  3. *The record is not held, and the handle gave another text or another change date:* the number belongs to another link by now, so the link of the record has left its name. The attempt is out of date.
- R4. *A new record.* Otherwise the link is new to the attempt: a record is made with what the handle said and is kept under the walked path of the entry. The first 40 records of an attempt are held: the handle stays open in the record. For every later record the handle is closed at once.
- R5. *No folder rule.* Making a record asks nothing about the folder of the link and nothing about another kept link. (028 L6 asks the folder of a link at the last part, for its mode; that is another question and stays.)
- R6. *The bound.* When a walk comes to an entry that 028 W3 has found a symbolic link, whose walked path is no kept path, and the attempt keeps `bound` paths, the call answers `TooManyKept` and the attempt is full; the link is not opened. So exactly `bound` kept paths are no error, a bound of 0 refuses the first link, and a kept path that is crossed again is never refused.
- R7. *Nothing outlives the attempt.* Every handle is closed when `holds` returns and when an attempt is dropped without it. No record, no handle and no answer is kept between attempts; the crate has no cache.

### The states

- X1. *Out of date.* The attempt becomes out of date where 028 says that an attempt ends out of date in a walk or a look (W6, L1, A1: a question or a hold without an answer for the sixteenth time, where a hold that finds its link gone is one without an answer by R2; an entry that was a link and is none at its hold; a link at the look), and by R3, case 3. The call answers `OutOfDate`. From then on every call of `walk`, `entry`, `list` and `enter` answers `OutOfDate` and asks nothing, and `holds` is false (C1).
- X2. *Full.* By R6. From then on every call of `walk`, `entry`, `list` and `enter` answers `TooManyKept` and asks nothing. The end check is still made (C2).
- X3. *Every other error is an answer.* `NotAbsolute`, `Io`, `TooManyLinks`, `ForeignLink`, `UnreadableLink`, `NoFollowMount` and `NotAName` leave the attempt as it is: the next call is asked as usual. The records that a walk made before it failed stay kept and are asked at the end check: an error behind a link is an answer only if that link has not moved.
- X4. *No second try.* An attempt never walks a path again by itself. In particular an error of the kind `NotFound` behind a link is an `Io` like any other (137 E5), where a read of one path makes a second attempt (028 A3): here the end check decides, and the caller makes the second attempt.

### The end check

- C1. `holds` of an attempt that is out of date is false, and nothing is asked.
- C2. Otherwise every kept path is asked once, in the order in which the paths were kept:
  - *its record is held:* `std::fs::symlink_metadata` for the kept path. The path holds when the answer is a symbolic link with the device and the file number of the record.
  - *its record is not held:* one hold of the kept path (028 L1, once). The path holds when the hold gives a symbolic link with the device, the file number, the text and the change date of the record, and does not find its link gone; here the count that the record keeps stands for the count of the question. The handle is closed at once. The flags of the mount are not judged again.

  Everything else means that the path does not hold: another number, another kind, another text, another change date of a link that is not held, a link that is gone, an error of any kind, and no answer. Nothing is asked a second time (D10). The change date of a held record is not compared.
- C3. The first kept path that does not hold ends the check: `holds` is false, and no later path is asked.
- C4. When every kept path holds, and when the attempt keeps none, `holds` is true.
- C5. A full attempt is checked in the same way for what it keeps.
- C6. *What a caller may use.* The answers of an attempt, its values and its errors alike, are answers only when `holds` returned true. An attempt that answered `OutOfDate`, or whose `holds` is false, gives nothing: what it answered before is of no moment and must not reach anybody (137 E4, E5).

### What holds when links are replaced

The premise is that of 028, section 5, for the time of one attempt: a link is replaced by a rename of a newly made link over its name; a link that was replaced is not put back under a name on a walked path (links are not exchanged, a link has no second hard link, a link is not moved from one name to another); no folder on a walked path is replaced by another entry; and, as in 137 H1, nothing else changes. The behaviours of the system that the statements rest on are 028 S1 to S6, as 036 has them; E2 to E4 are what macOS 26 showed of them.

- H1. *One moment, for the links that are held.* When `holds` is true and the attempt made at most 40 records, every link that it read was under its walked path, with the text that the attempt used, at every moment from its hold to its question at the end check; all holds come before all those questions; so at the moment the end check began, all of them were in place together. Every answer of the attempt is then the answer that the same question gets in a tree at rest in which each of these links has that text.
- H2. *So no mix.* An attempt that holds never answers two walks through one link from two targets; never answers from two links that each went there and back as if each had stayed (137 H4, point 5; M5); and never answers one link under two walked paths from two targets (137 H4, point 7; M6). This is true while every link of the attempt is held.
- H3. *One replacement is always seen.* When a kept link is replaced once between its hold and its question at the end check, `holds` is false: on every file system, for a held record and for one that is not held, and whatever the text of the new link, the same text included. The new link is made while the old one is still there, so it has another number.
- H4. *A link that is not held* holds at the end check when a link with its number, its text and its change date is under its walked path then. On a file system that does not give the number of a removed link to a new one, H1 and H2 hold for such links as for held ones (measured: tmpfs, APFS; M2, M4, M8 to M10). On one that does (measured: ext4, and overlayfs above it; M1, M3) they hold as long as no new link gets the number, the text and the change date of one that the attempt read. On the kernel that was measured that happened to holds that found their link gone, which is why R2 makes such a hold again, and with R2 it did not happen in any run (M17, and the swap runs). Where it can still happen, and what follows, is the first limit of section 13.
- H5. *No false alarm.* An attempt holds when, from its first question to the end of its end check, no link that it keeps was replaced, removed or changed, no entry that it asked about changed its kind, and the system gave an answer to every question and every hold. So one move of one link costs at most the attempt that was on its way, and the next attempt holds.
- H6. *No question goes astray.* No question of an attempt lets the system follow a link that the attempt found (Q6), so an answer is never from the folder that holds a link (137 H3).
- H7. *Sixteen holds in a row, and macOS 26* (036, section 13). An attempt is out of date also when a link is replaced during each of sixteen holds in a row of one step: on every system because such a hold finds its link gone (R2), and on macOS 26 because it loses its text (E3: fifteen in a row were seen there). One replacement during an attempt costs one hold at most in the walk; at the end check it costs the attempt, which is H3 and right. Nothing here promises that an attempt holds, or that two attempts in a row do not both fail, under a swapper that never pauses, on any system.
- H8. *An attempt that does not hold is never a wrong answer.* It is no answer (C6).

### A tree that nobody changes

- G1. `walk(p)` answers as `walk_path(p)` does for the same path: the same walked path and count, the same kind, mode and owner, and for a path that `walk_path` refuses the variant of the same name with the same `link`, `owner` and source kind; with the differences that Q1 and the types give: `path` is a `PathBuf`, and there is no `Changed` and no second attempt, so where `walk_path` would make a second attempt or answer `Changed` the attempt is out of date (X1, X4). In a tree that nobody changes neither comes. So 028 G1 holds for it with its thirteen differences to the system.
- G2. `entry(place, name)` answers as `walk` answers for the walked path of the place with the name added, except that the count starts at the count of the place, and that a name of Q2 is refused. `list` gives what `std::fs::read_dir` gives for the walked path, and `enter` what `std::fs::symlink_metadata` gives for it with `/.`: `Ok` for its `Ok`, and an `Io` of the same kind for its error.
- G3. `holds` is true.

### Bounds, and what a caller must know

- B1. *Descriptors.* An attempt has at most 41 descriptors open for links: 40 held, and the one that is being asked, which becomes a held record or is closed before the next is opened (028 N1). At the end check at most 41 as well. Each `Listing` that the caller keeps is one more. After `holds` has returned, or the attempt is dropped, it has none. Every descriptor is opened through `std`, which sets close-on-exec. An idle daemon holds nothing of this: there is no attempt between two scans.
- B2. *Memory.* An attempt keeps, for every kept path, the bytes of the path, and for every record its text and a fixed part; nothing else grows, and all of it is freed when the attempt ends. A record keeps its text in as many bytes as the text has, not in the buffer of 1 024 bytes or more that the hold read it into: at the bound of 10 000 that is the difference between some hundred kilobytes and 10 MB or more (M12).
- B3. *Counts.* One walk follows at most 40 links, counted from `/` through the place (028 L7; 137 P2). One question of a walk is asked at most 16 times, and one step makes at most 16 holds (028 W6, L1). The end check asks every kept path once. An attempt keeps at most `bound` paths.
- B4. *Nothing waits, and nothing else is read.* No call waits for another process, creates, changes, removes or locks anything, or reads the clock, the environment or the current directory. Of the process it reads the effective user id, and only in 028 L6.
- B5. *The calls block,* as 028 N4 says of a walk: about one question for every part of a path, one hold for every link that is new to the attempt, and at the end check one question for a held link and one hold for one that is not held. A hold with its close is five calls to the system on Linux and four on macOS (section 6; section 10). A caller that scans a large source, or a volume that may hang, decides for itself whether the attempt goes to `tokio::task::spawn_blocking`; the types are `Send`, so it can.

### Workspace

- K1. `src/attempt.rs` holds none of the texts `unsafe`, `target_os` and `libc::` (the frozen cases 77 of `platform` and 26 of `platform_open`). `src/sys/mod.rs` changes in one place: `HeldLink` gets the change date of the link, two fields of the type `i64`, filled in `hold_link` from the answer that the handle has already given about itself (`ctime()` and `ctime_nsec()` of it). No call, no `unsafe` and no branch by system is added there, and nothing else in `src/sys/` changes. The size and the dates of `Found` come from the answer of `std::fs::symlink_metadata`, in `src/walk.rs`.
- K2. No manifest of the workspace changes (the frozen case 76 of `platform`).
- K3. `src/lib.rs` gets the line `mod attempt;`, the five public names in a `pub use`, and their names in the sentence of the crate comment that lists what the crate offers.
- K4. `open_walked` and `walk_path` answer as before. What the attempt shares with them in `src/walk.rs` (the private trait, the parts of a text, the question, the hold, the step of a walk) may be made visible inside the crate and given a parameter; the private trait gets a listing, and what a hold gives gets the change date of K1; the link counts of the question and of the hold are there already (028 L1, W3). A hold that finds its link gone is made again in an attempt alone (R2): in `open_walked` and `walk_path` such a hold is the answer that it is today. The unit cases of 028 and 036 keep their names and what they assert. The frozen target `platform_walk` passes unchanged.
- K5. No file outside `crates/pero-platform/src/` and `tests/acceptance/tests/platform_attempt/` changes, besides the documents of section 9.

## 6. The calls to the system

| Where | Call | Follows a link |
| --- | --- | --- |
| A part of a walk, the look, `entry`, `enter`, the end check of a held record | `std::fs::symlink_metadata` of a walked path with at most one part more, or with `/.` | Never at the last part; the parts above it were no links when they were asked |
| A link that is new to the attempt; the end check of a record that is not held | The hold of `src/sys/`: on Linux an open with `O_PATH` and `O_NOFOLLOW`, then the handle is asked about itself, for its text and for the flags of its mount; on macOS an open with `O_SYMLINK`, then the handle is asked about itself and for its text (028, section 6) | Never |
| `list` | `std::fs::read_dir` of a walked path | Its path is a walked path |

Nothing else. `src/attempt.rs` has no foreign call and no branch by system: the hold is the one that 028 built, and the change date and the link count of a link are read from the answer of its second call (K1).

## 7. How it is tested

### Unit tests

In `src/attempt.rs`, against the private trait with the double of the walk’s unit tests: it counts the questions by their kind and their path, answers from a real temporary folder or from a script, lets a test change a folder between two questions, and counts the handles that are alive. Where the double must be shared it moves to a module that only tests build; the unit cases of 028 and 036 keep their names. The cases are 40 to 61 of `test-cases.md`; case 61 runs the walk of one path through the same double. They hold what no real file system can stage on demand: the counts of questions (Q2, R1, R5, C2, C3), the states (X1 to X4), the descriptors (B1), a number that comes back with or without its change date (R3, H4), a hold that finds its link gone, in a walk and at the end check (R2, C2), no answer at the end check (D10), and the bytes that a record keeps (B2).

### The acceptance target

`tests/acceptance/tests/platform_attempt/`, written from this specification and `test-cases.md` alone. Cargo finds it by its `main.rs`; the manifest of the acceptance crate does not change. Its support is its own (D13). Its author may start from copies of the support of `platform_walk` as it is on main with 036 merged (the line of the system, the second path of a folder in `support/mounts.rs`, the wait for the two threads) and of `config_links` (a plan of several moves in a cycle); no file of another target is loaded or changed. The rules below say everything that a case needs:

- T1. The tests call `pero_platform::WalkAttempt` in process, on temporary folders that they make themselves, without a clock, a runtime or the network. None starts `pero`. Of the harness they use `wait_for` alone. No test sleeps, reads the time or asserts how long something took.
- T2. The target has no `cfg(target_os)` and no `unsafe`. What depends on the system is asked of `pero_platform::Platform::current()`: the number of rounds, the line of the system, the candidates for a second path of a folder.
- T3. A case that cannot show its behaviour where it runs writes `platform_attempt: case N did not run: <reason>` directly to `std::io::stderr()` with `writeln!` and returns; a case that can show a part writes `platform_attempt: case N did not check: <what>` and goes on. The reasons are those that the rows of `test-cases.md` name, and no other.
- T4. A swap case names its allowed answers, and any other answer fails it at once, with the answer and the number of the call. **Such a failure names an answer: it is never flaky and is never run again.** Only the watchdog ending a round without an answer may be a machine too slow for the floors, and the numbers that the round then writes say so.
- T5. *The pace.* There are two swappers, the same on both systems (D14).
  - *In bursts:* it makes 1 001 moves as fast as it can and waits for nothing between them. After every 1 001st move it reads the count of calls that have returned and rests until two calls more have returned. Then the next burst follows. The count of its moves goes on over the bursts, and so does its place in the cycle.
  - *Paced:* it rests in the same way after every move. So no call sees more than one move of a paced swapper, and after a call that saw one comes a call that sees none.

  A swapper rests with `std::thread::yield_now` and looks at the stop flag of its round while it rests, so a reader that has ended never leaves it waiting. The cases 20 to 23 and 25 are in bursts. Case 24 is paced.
- T6. *A call of the reader is one attempt,* made and ended inside the call: a new `WalkAttempt`, the questions of the case, and `holds`. Its verdict is one of the answers that the case allows, when `holds` was true; *out of date*, when a question answered `OutOfDate` or `holds` was false, whatever the attempt had answered before; or *not allowed*, with a text, for everything else: an answer of an attempt that held and that the case does not list, and any other error of a question. Out of date is allowed in every swap case. In case 24 two calls in a row that are out of date are not allowed.
- T7. *Rounds, floors and lines.* Each swap case is 20 rounds on Linux and 5 on macOS, each round with a temporary folder, entries and threads of its own, and the first round that fails fails the case; the swap cases take turns under one lock of the target, which a case holds from its first round to its last and takes also when a failed case left it poisoned. A plan gives the moves of one cycle as a list of `put(name, text)`; the swapper makes them in their order, again and again, each through the spare name `<name>.next`, and adds 1 to the moves when a `put` is done. The reader makes the call of the case again and again and ends at the first of: an answer that is not allowed; the swapper has ended; or 10 000 calls have returned, 1 000 moves were made, and as many different allowed answers were seen as the case asks for. In case 25, whose call is some fifteen times longer, the floor of calls is 2 000. Out of date need not be seen. With a swapper in bursts the two different answers are seen after the second rest at the latest, because two rests that follow each other show two states with different answers in every case (D14); so a round ends when its floors are met and 2 002 moves were made, whatever share of the attempts in a burst holds. The test waits for the reader with `wait_for`, then sets the stop flag, waits with `wait_for` for the mark that the swapper leaves when it ends, and only then joins it; the reader is never joined. Each swap case writes one line when it ends, by passing or by a round that fails, directly to `std::io::stderr()`: `platform_attempt: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times <answer>` for each allowed answer in the order of its row, then `, K times out of date`, with the sums over the rounds that passed. A round that fails writes the numbers of the reader at that moment. Before the first round of the swap case that runs first, once in a run of the target, the line of the system is written. On Linux: `platform_attempt: the system: linux, kernel <release>; processors <n>; the folder of a round <path>; its mount <mount point, file system type and options>`, from `/proc/sys/kernel/osrelease`, `std::thread::available_parallelism()` and `/proc/self/mountinfo`. On macOS: `platform_attempt: the system: macos, version <version>, build <build>; processors <n>; the folder of a round <path>`, from `/System/Library/CoreServices/SystemVersion.plist`. What cannot be read is written as its error, and no verdict depends on the line.
- T8. A test names the variant of an error that it expects and treats every other result as a failure with a wildcard arm; no test matches `AttemptError` exhaustively. Of the source of an `Io` it compares `kind()`, never the text of the system. The field `path` is checked in every error that a case expects.
- T9. A test that takes a permission away gives the mode back through a guard that also runs when the test fails. A case that depends on who runs it gives its verdict for an ordinary user and writes `platform_attempt: case N, run as the user id 0, did not check: <what>` where it cannot.

Case 25 is the one swap case that reads moving links after the fortieth link of its attempt. It asks the volume of its temporary folder whether a file number comes back there. Where none does, the mix is a failure, as H4 says. Where one does, the case cannot ask for more than the design gives: it counts the mix and writes the count, so that every run on such a volume says how often the first limit of section 13 showed.

### The run on macOS 26

The loop has no macOS 26. The first run of this type against that system is on the runner of GitHub, at the publish of the task (`CLAUDE.md`, “Push once per task”). The model is section 12 of the specification of 036; the rules are repeated here so that the section stands alone.

**What only that system can show.** Everything of this task is shown on Linux and on macOS 27 by the check and the integration tester. What those cannot show is how an attempt fares where a hold loses its text (E3): that an attempt on a tree at rest holds there every time, on which the end of every round of the cases 20 to 23 and 25 stands (D14, H5); what share of the attempts inside a burst holds there, which the lines of the cases say; that case 24 holds its rule, one move costing at most the attempt on its way (H5), on a system where the move is also felt inside a hold; and that the fixed cases 4, 8 and 12 hold there, whose links after the fortieth are held anew at the end check. No count of that run is a condition: the swap cases allow out of date in any number.

- **V1. Before the push** everything that can be known locally is known: `scripts/check.sh` is green in the worktree on macOS 27; the integration tester has run the target as the cases 73 and 74 of `test-cases.md` say; the lines of those runs are in `integration-N.md`.
- **V2. The publish session and the run.** The session does what `CLAUDE.md` gives it. For this task the main session gives it one job more, in words: one run of `check-macos` for the pushed branch.
  1. *When a run counts.* A run **ran** when the step `Build, formatting, linter and tests` of the job `check (macos-latest)` started and ended by itself, with `success` or `failure`. It **did not run** when that step never started. It was **cut off** when the step started and did not end by itself.
  2. *Before a start:* the time, read with `date -u`, is not between 10:30 and 12:00 UTC, and `gh run list --workflow check-macos.yml --limit 10 --json databaseId,status,event,headBranch,createdAt` shows no run whose status is other than `completed`; otherwise the session waits and looks again. It cancels no run.
  3. *The start* is `gh workflow run check-macos.yml --ref task/033-platform-link-attempt`, issued once for a start. A start that is refused is reported, and the outcome is “no run ran”.
  4. *The wait.* The session looks at the run with `gh run view` until its status is `completed`. When it is not completed 45 minutes after it was created, the session stops waiting, cancels nothing and reports the id; the outcome is “no run ran”.
  5. *A second and a third start.* A run that did not run is no result: at most two starts more, three in all, and none at or after the first 10:30 UTC that follows the push. A run that was cut off is read first; when its log shows the `test result` line of `platform_attempt` or a failure, it counts as a run that ran. A run that ran is never started again. The session uses neither `gh run rerun` nor `gh run cancel`.
- **V3. What is reported,** from a run that ran: the conclusion of the step; the image of the runner and the release of macOS, from the set-up of the job and from the line `platform_attempt: the system …`; the six lines of the swap cases of `platform_attempt`, word for word; every line `did not run` and `did not check` of the target; the `test result` lines of `platform_attempt` and of `platform_walk`; and the name of every target and of every unit test of `pero-platform` that failed, with each line of it that names an answer. The main session copies the six lines and the release to the board. From the Linux check of the pull request the session reports three lines of `platform_attempt` as well: the line of the system, the line of case 25, and its line `did not check` if it wrote one. That runner has a kernel and a volume that the loop does not have, and case 25 says there whether a file number comes back and how often the mix showed (section 13, the first limit). No count of it is a condition of merge.
- **V4. The condition of merge.** The task is merged when the Linux check is green and one run of `check-macos` on the pushed branch ran with `platform_attempt` passed and with no failed unit test of `pero-platform` whose name begins with `attempt::`. When no run showed the target either way, the task is merged on the Linux check alone, stays open on the board, and the first nightly run on main that ran decides.
- **V5. What follows each outcome.**

  | Outcome | It means | What follows |
  | --- | --- | --- |
  | The target passed | On that system an attempt at rest held in every rest of every round, and no attempt that held gave an answer that its case does not allow | V4 is met. The six lines go to the board |
  | A swap case names an answer of an attempt that held and that the case does not list | A mix: H1 or H2 does not hold there, or a behaviour of 028 S1 to S5 does not | No merge. A finding, P0, with the line. Development says which statement; when the system breaks a premise of 028, the main session decides between the return to design and a block |
  | A swap case names an `Io` of the kind `InvalidInput` | No answer reached a caller as an answer | No merge. A finding, P1, against Q1 and 028 W6 |
  | Case 24 names two calls in a row that were out of date | One move cost two attempts there: H5 does not hold on that system | No merge. A finding, P1, against H5, with the line; it is news for 138, whose second attempt rests on it |
  | A fixed case failed there and passes on macOS 27 | That system answers a fixed path otherwise than the case expects | No merge. A finding, P1, against the statement that the case names; development says whether the type is as specified, and when it is, the main session decides between the return to design and a block |
  | A swap case was ended by the watchdog and names no answer | With calls and moves that still rise and with answers among them: a runner too slow for the floors. With calls and moves that rise, more than 2 002 moves and no answer but out of date: attempts at rest do not hold there, against H5. With calls that stand: a call that does not return | Too slow: for the merge it is “no run showed the target”. Against H5: no merge, a finding P1 with the line. A call that does not return: no merge, a finding P0 with the output |
  | The target passed and another target or package failed | A fault of other merged code on that system | V4 is met; each such target has or gets a fix task of its own |
  | The step failed in front of its tests, or no run ran | Nothing is known of that system | V4: the merge on the Linux check, the task open on the board, the first nightly run that ran decides |

- **V6.** The unit tests of `pero-platform` run in the same step. The premise cases of 028 and 036 print their lines there as in every run; a failure of one of them is not of this task.

## 8. What a caller does, on `Changed` and on an attempt that does not hold

The board row asks for this in so many words. What is decided here is what the type does and what its contract is; what 138 and 225 decide is named as theirs.

**Decided here.**

1. *The type tries nothing again.* A question without an answer is asked up to sixteen times in place (028 W6, L1), and that is all. An attempt that is out of date stays so (X1), and `holds` is asked once.
2. *An attempt that does not hold gives nothing* (C6). Its values and its errors are dropped, all of them: an `Io` with `NotFound` from such an attempt is no more a fact than a list of files is.
3. *A caller may make a new attempt at once,* from its own texts, with a new `WalkAttempt`. The type sets no number and offers no help for it.
4. *`OutOfDate` and a false `holds` are the only answers that call for a new attempt.* Every other error is an answer about a tree at rest once the attempt holds (X3), and trying again would give it again.

**For 138, as this design recommends it; the decision is its own.**

1. *A scan and a lookup keep 137 E4 as it is:* one second attempt, never a third, then the refusal of 137 with its text, `a symbolic link changed during each of the two attempts to read it`, in `ScanError::Read` and `WorkdirError::Read`. One move of one link never refuses such a call: it costs at most the attempt on its way (H5). A refusal needs, in each of the two attempts, a kept link that is replaced before its check at the end, or a link that is replaced during each of sixteen holds in a row (H7).
2. *`WalkError::Changed` from `open_walked`, in the two reads of a file, is passed on,* and `pero-config` does not call again. `Changed` already says that two attempts failed. On Linux and macOS 27 it needs one link under two walked paths, or two links of one folder, replaced again and again (028 H3, H3a); on macOS 26 also one link that is replaced sixteen times during each attempt (036, section 13, point 2). A deploy moves a link once. What replaces a link thirty-two times within one read is a loop, and a third attempt made at once meets the same loop; and a refusal that is hidden behind quiet tries is a fault of a deploy that nobody sees. None of today’s readers tries again by itself (design review 1 of 036).
3. *Who tries again later* is who already does: the reload and the periodic check of 222 ask again on their next turn and keep what the daemon had until then; a step whose lookup or whose secrets were refused has failed to start, and its retries, if the workflow gives it any, are the second try (137, section 15, point 3).
4. *What the operator sees* is the refusal, with its path and its cause, where the read was made: in the answer of a reload and of `pero check`, in the log line of the periodic check, in the failed start of a step. 138 decides whether the cause stays a variant of its own in `SecretsError` and `WorkdirError` or a text (028, section 12, point 6); this design asks only that it stays told apart from “not found”.
5. *It says in its specification* that under a swapper that never pauses most calls are refused, and that this is the designed answer (M5: 91 of 100 calls on ext4).

**For 225.** Whether its two questions below a working directory join the attempt of the lookup is its design. If they do, the refusal is the one of the lookup, and the points above hold for it.

## 9. Files and the crate

The task owns the crate `pero-platform`.

| Who | Changes |
| --- | --- |
| The design | `spec.md`, `test-cases.md`, `notes.md` and `probe/` in this folder; the section `## 033-platform-link-attempt` of `docs/open-questions.md` |
| The acceptance test author | `tests/acceptance/tests/platform_attempt/`: new. No other file under `tests/acceptance/` |
| The developer | `crates/pero-platform/src/attempt.rs`: new. `crates/pero-platform/src/walk.rs`: what K4 allows. `crates/pero-platform/src/sys/mod.rs`: the two fields of K1. `crates/pero-platform/src/lib.rs`: K3. `notes.md` |
| The publish session | Nothing in the tree; the run of section 7 and its report |

## 10. Dependencies, `unsafe` and cost

No new dependency: `thiserror` is in the crate already. No `unsafe` and no foreign call is added. No change of a manifest.

What the type costs, beside the walk that `pero-config` has today (M12; one scan of a tree at rest):

- **Descriptors.** At most 41 for links during an attempt, and one for each listing that the caller keeps (B1). The scan of 9 999 links had 44 open at its end check, its own three and the one of the count among them. Between two attempts there is none.
- **Memory.** What B2 says: a path, a text and a fixed part for every link. For 9 999 links the largest resident set of the probe was 12.5 MB and 13.3 MB with the attempt against 12.9 MB with the walk of 137 on ext4, and 15.8 MB against 15.0 MB on APFS. Nothing is kept between two attempts.
- **A source without links,** which is what the budget test of `CLAUDE.md` has: 4 questions more for a scan of 100 workflow files on Linux and 3 on macOS, in the same 64 µs on ext4 and in 168 µs against 150 on APFS.
- **A source whose 100 workflow files are all links:** 1 598 questions against 1 011 on ext4, and 687 µs against 442; on APFS 1 443 against 1 018, and 3.4 ms against 0.9 ms. A hold is an open and a close around two or three questions, and an open is dear on macOS: that is the price of knowing a link by its handle, which 028 already pays for every read of one path.
- **At the bound,** 9 999 links in one scan: 82 ms against 50 ms on ext4, and 475 ms against 122 ms on APFS. Such a scan blocks for that long, and B5 says what a caller does about it.

So the lightness budget is met as before. An idle daemon has no attempt, and so no record, no path and no handle of this type; a scan of 100 plain workflow files asks a few questions more; and the first criterion is why only 40 links are held (D5).

## 11. Split, and tasks elsewhere

**No split.** The type, its unit cases and its target are one pull request: one new module, a few changed lines in `walk.rs`, and a test target whose support is a copy. It is the half of the board line of 028 that its design cut off as “as much again” as the walk.

**One row is proposed,** for the design reviewer to confirm and the person to weigh (028, design review 1, F11):

| Id | Part | Scope | Depends on | Who waits for it |
| --- | --- | --- | --- | --- |
| `039-platform-link-handle` | Platform | On Linux a link of an attempt that is not held is also known by the bytes of its file handle, asked of the open handle with `name_to_handle_at`, and with the flag `AT_HANDLE_FID` where the plain call is refused: in R3, R4 and C2 of 033, beside the number, the text and the change date, which stay the whole rule where no file handle is given, and on macOS. One foreign call in `src/sys/linux.rs`, unit cases, and case 25 of `platform_attempt` made strict where a handle is given, which is a change of a frozen file through its specification review. It closes the first limit of 033, section 13, for ext4, for overlayfs above it, and for every file system whose handle names one link and no later one | 033 | Nobody. It is the answer to 028 F11, if the person wants one |

*What the row stands on.* The bytes of the file handle were the same for two links 0 times in 199 999 on ext4 (8 bytes, the number and a generation) and, asked with `AT_HANDLE_FID`, 0 times in 199 999 on overlayfs (32 bytes); tmpfs gives one too (M1 to M3). A reader with the handle gave no mix in any layout that was run, on ext4, tmpfs and overlayfs (M7 to M10). It is one call more in every hold: 1 760 questions where the attempt of this design asks 1 598 for a scan of 100 links, and 743 µs where that takes 687 (M12).

*What its design has to settle.* Which file systems put a generation into the handle: for one that does not, the handle says no more than the number. The kernel before 6.5, which has no `AT_HANDLE_FID`. And whether the change date stays beside the handle.

*Why it is not in this task.* It is a foreign call with `unsafe`, a rule by file system, and cases that must run on ext4. The change date and the link count need none of that, and with them no run gave a mix on the kernel that was run. 138 does not wait for the row: its statements for a link after the fortieth are H4 and the first limit of section 13 with or without it.

Nothing is needed in another crate for this task. 138 and 225 are on the board.

## 12. Notes for other tasks

**138-config-links-platform.** It is a swap of the private border of 137 (its section 4.4) for this type, and these are the points where the two differ:

1. *The shape.* `Attempt::path` is `walk`, `entry` is `entry`, `list` is `list`, `enter` is `enter`, `holds` is `holds`, and `holds` takes the attempt by value. The bound is the argument of `new`; `Halt::Full` is `TooManyKept`, `Halt::OutOfDate` is `OutOfDate`, `Halt::Io` is `Io` and the four named refusals. `Named` and `Stamp` are read off `Found`.
2. *Its own small trait* for the scripted double of 137 E4 has the five methods, with the place and the listing as associated types (D2).
3. *The order inside an attempt.* The first 40 links are the ones that are held (D5). A scan that walks the space folder first, and a lookup that walks its roots in their order, hold the links above them, which are the ones a deploy moves. A caller that puts several sources into one attempt should walk all their roots before it asks about their entries.
4. *What changes for its statements.* 137 P8 asks `read_link`; `enter` asks `symlink_metadata` (D11), and 137 P9 then names two ways of asking and the listing. 137 E2 becomes C2. 137 E6 counts kept paths, as before. 137 H4, points 5 and 7, are closed for the links that are held, and the first limit of section 13 takes their place for the others.
5. *The frozen target `config_links`.* Case 9, 10 000 links in one scan, passes by B1. The cases that are not paced refuse more often on APFS than with the walk of 137 (028, section 12, the table). And on macOS 26 a hold loses its text under a replacement (E3), which the walk of 137 meets far more rarely (E5: at most 2 questions without a text in one call): should a case there that is not paced no longer see both answers, its swapper needs another pace. The limit of 036 as it is would not do for a scan: it rests after every eighth move, a whole number of cycles of two moves, so every call that holds would see the same answer; the swapper in bursts of this design would do (D14, T5). Any such change is one of a frozen file and goes through its specification review.
6. *Section 8,* the five points.

**225.** `walk` of an absolute text inside the attempt of the lookup answers its two questions: `Found::is_file()` and `Found::mode` are what layer 2 reads today from `std::fs::metadata`.

**222.** A reload acts on a changed scan only when a second scan agrees (134 R3). While a link is replaced without a pause it acts on nothing, which is the designed answer; the operator should be told (028, section 12, point 6).

**For the board.** The rows of 138 and 225 get the points of this section and of section 8. The proposed row is in section 11. The six lines of V3 go to the board when the run has them.

## 13. Known limits

- **A link after the fortieth, on a file system that gives a number again** (H4; 028 F11). A record that is not held passes its end check when a link with its number, its text and its change date is under its walked path. This is the rest that the board row names, and it is stated here as far as it was measured and no further.
  - *Where a number comes back.* On ext4, and on overlayfs above it, a new link gets the number of the link that was removed just before, and with a swapper of two texts the number and the text come back together at every second replacement (M1, M3). On tmpfs and on APFS no number came back in 200 000 replacements (M2, M4); there this limit was empty in every run (M8 to M10).
  - *The change date, as measured.* On the one kernel that was run, 7.0.12, a link that was asked while it had its name never had the change date of an earlier link with its number and its text: 0 times in 199 999 on ext4 and on overlayfs when every link was asked, and 0 times in 200 000 and in 100 000 when only every second and every fourth link was asked (M1, M3, M14). A hold that found its link gone did: under a swapper that never rests the number, the text and the change date of such a hold came back in 2 306 of 500 000 pairs of holds on ext4 and in 213 on overlayfs, and still in 109 and in 80 when the folder was asked before every hold (M17). With R2, which makes such a hold again, the three came back in none of 1 000 000 pairs on ext4 and in none of 1 000 000 on overlayfs; the number and the change date came back together once in those 2 000 000, with the other text (M17). And with the change date and R2 no layout gave a mix, in the tables of section 2: one link under two mounts, where number and text alone gave 127 959 mixes in 500 000 calls and the walk of 137 gives 3 355 in 200 000; and two links that each go there and back, where number and text alone gave 10 and 2 in 300 000 on overlayfs and the walk of 137 gives 5 and 6 in 200 000.
  - *Why, and where it is not known.* As this design reads the history of the kernel, and this is read and not run: from Linux 6.13 on, ext4, btrfs, xfs and tmpfs give a change of an entry whose date has been asked a date later than the one that was given out, and give no later change of any entry an earlier one. A hold that asks a link while it has its name makes the removal of that link such a change, so a link that is made after the removal has a later date. A hold that is late has asked nothing before the removal, and then the removal and a new link of the same tick of the clock can have one date: that is what M17 counted. What R2 leaves is the moment of a removal itself. The answer of a handle about itself is not put together in one step, so a handle that is asked in that moment can give the date of the removal beside a link count of 1. The one pair of M17 in which the number and the date came back under R2 is read as that; had the text been the same, that pair would have passed. On a kernel before 6.13 the change date is the tick of a coarse clock, 1 to 10 milliseconds by the build of the kernel, and a new link can get the number, the text and the change date of a link that was replaced within the same tick, also when that link was asked while it had its name. No such kernel was run, and neither was a clock that is set back. So this is a measurement on one kernel and not a proof, and H4 says “as long as” and nothing more.
  - *What follows when such a link passes.* The attempt holds although that link was away between its hold and its check. Its answers are still those of one moment when nothing else of the attempt moved: every link then has, at the check, the text that the attempt used. A mix needs a second record of the attempt, of another link that moves or of the same link under a second walked path, that was made while the first link had its other text, and that passes its check as well.
  - *What does not cause it.* One replacement (H3). A link among the first 40 of its attempt (H1). A link that is replaced once in seconds or minutes, as a deploy does it, on any kernel: the link must be replaced at least twice between its hold and its check at the end of the same attempt, back to the text that it had, and the link that gets its number must be made within the same tick of the clock as the link that the attempt read or as its removal.
  - *Who closes it.* The file handle of Linux knows a link without a descriptor and without a clock: its bytes were never the same for two links, and with it no layout gave a mix (M1, M3, M7 to M10). It is the proposed row `039-platform-link-handle` (section 11), for the person to weigh. Until then the statement of this design for a link after the fortieth is H4 with this limit.
- **A folder that gives way to a link during an attempt** (136, section 14, the first limit; 028, section 14). The attempt asks every part once and lists a folder by its walked path; a folder that a link has replaced by then is followed by the system, and no record exists that the end check could ask. 028 names two remedies for the backlog; an attempt would need the same for its listing.
- **What the premise excludes.** Links that are exchanged, a link that is moved away and back, and a hard link of a link put under a name on a walked path can put a link back under its name while it is held. The end check then finds the link it knew and cannot know that it was away (028, section 14).
- **What is no link** (137 H4, points 1 to 4). A link that is removed and made again, a change in place, a spare link inside a folder that is listed, and a tree that is changed before its link has left it are not seen by an end check that asks links. The rule of 222 stands for those.
- **Under a swapper that never pauses most attempts do not hold** (M5 to M10, M16). An attempt can then also be out of date by sixteen holds in a row: of a link that each of them finds gone, on every system (M17: 29 of 500 000 pairs of holds on ext4), and without a text on macOS 26 (H7). A caller that makes two attempts then refuses; that is the designed answer.
- **A file system that gives one number to two links, or two numbers to one,** is not told apart from the above (028, section 14).
- **On macOS an entry that takes the name of a link is opened for a moment** (028, section 14): a hold is an open for reading there, in a walk and at the end check of a record that is not held.
- **The end check is not one moment.** It asks the kept paths one after the other. What it proves is the moment before its first question (H1), not its end.

## 14. Assumptions, and what is for the person

The assumptions A1 to A9 and the points for the person are in `docs/open-questions.md`, `## 033-platform-link-attempt`. In short:

- A1. One type without a driver; 137 E4 stays with 138 (D1).
- A2. `Place` is opaque (D2).
- A3. No folder rule in an attempt (D4).
- A4. The first 40 links of an attempt are held; a later link is known by its number, its text and its change date, read while the link has its name; and what that leaves open is stated and not closed here (D5, D6, R2; section 13).
- A5. The end check asks every kept path once, and anything but the expected answer fails it (D7, D10).
- A6. The bound is the caller’s and counts kept paths (D8).
- A7. A caller passes `Changed` on and makes one second attempt of a scan or a lookup, never a third (section 8).
- A8. The swap cases allow out of date in any number, and their swapper rests after every 1 001 moves until two calls more have returned (D14).
- A9. The support of the target is a copy (D13).

For the person: the first limit of section 13 with its numbers, and the row that would close it on Linux (section 11); that a folder which gives way to a link is as open for a scan as it is for a read; and that under a swapper that never rests most attempts are out of date, which is the designed answer.

## 15. Not verified, not measured

- **macOS 26.** Nothing of this type has run there. What is known of that system is E1 to E6, from the run of 036; the run of section 7 is where the type meets it.
- **Other kernels.** Every Linux number of section 2 is of the kernel 7.0.12. What the change date does on a kernel before 6.13 is read from the history of the kernel and was not run (section 13); so is the reason why a late hold gets the date of a later link, and why R2 ends that: what was run is M17, which counted both. `AT_HANDLE_FID` needs 6.5 and was run on 7.0.12 alone. The kernel of the runner of the pull request check is not known to this design; case 25 writes what it sees there, and the publish session reports its line (V3).
- **Other file systems.** xfs, btrfs, NFS, and the network and FUSE mounts of 028 N4 were not measured. Whether a number comes back there, what the change date of a link is worth there, whether a handle gives the link count 0 for a link that has left its name, and whether a file handle is given, is not known to this design. A file system whose links have the count 0 while they have a name was not found; R2 is written so that an attempt reads such a one as it would without the rule.
- **The link count on macOS 26.** On APFS of macOS 27 the handle of a link that was replaced gives the link count 0 (M16: between 5 668 and 11 176 such holds in each of the four runs on APFS). Whether it does on macOS 26 was not run. No statement depends on it there: no number comes back on APFS (M4), and a hold of a replaced link loses its text on that system in any case (E3).
- **The probe is not the product.** The numbers of section 2 are of the probe of 028 with the attempt of this design written into it a second time, for the measurement. The type of `pero-platform` does not exist yet; the statements of section 5 are what its tests hold, and the swap cases run it for the first time. The probe makes a hold with the link count 0 again without asking what the question about the entry had counted; on the four file systems that were run a link with a name has a count of 1, so that is R2 there.
- **The frozen targets of `pero-config`** (`config_links`, `config_scan`) were not run against this attempt: nothing of it reaches `pero-config` before 138.
- **The premise cases of 028 and 036** were not run again for this design; their lines of the Mac of the loop and of Linux are in the documents of those tasks.
- **H1 for many links that move at once** was run with two moving links and with one link under two mounts. It follows from C2 and 028 S4 for any number of held links.
- **The end check of the probe** holds a link that is not held up to sixteen times when a hold has no answer for its text, where C2 holds it once. No hold was without an answer in any run on Linux and on macOS 27 (`no_text=0` in every line), so the numbers are those of C2 there. A hold that finds its link gone ends the check of the probe at once, as in C2.
