# 018-platform-mode-nofollow: notes

## Design 3

Changed: `spec.md`, `test-cases.md`, the section `## 018-platform-mode-nofollow` of `docs/open-questions.md`, and this part of the notes. No code and no test was changed. Main was not merged into the branch. The function, its interface, its errors and the cases 1 to 49 are as design review 2 found them, but for the words that are named below. The design is ready for review.

### Answers to design review 2

| # | Level | The finding, in short | What changed, and where |
| --- | --- | --- | --- |
| A | P2 | The place of the socket, in the words of section 6, does not close S4 and L-8, although sections 6, 13 and 14, W5 and PM12 said that it does: a folder that holds a link of the configured path is not checked, and on HFS+ the system names a socket by another name than the daemon’s | The claim is withdrawn, and the condition is worded for the path that the calls use. (1) *The condition* counts every entry that the system passes when it resolves the socket path as it is configured, the folders that hold a symbolic link included, and the bind is made at the path that was checked (section 6, “The condition”). (2) *What a closed place gives* is said for each system, with what it does not give: on macOS “nothing but the socket gets the mode” is a measurement everywhere; the specification claims more than the measurement in one case only, a socket on an APFS volume in a place that is closed in fact, and there by one fact that is measured and not documented; on a volume that is not APFS it claims the measurement and no more, and a closed place gives nothing there for a socket that other users can reach (section 6, the table and the sentence under it). (3) *What 300 does on a volume that is not APFS* is a question for the person, PM14; this design takes neither answer and proposes no task before the person answers. (4) The words for 300 and for 232 are two paragraphs of section 6 that can go to the board as they stand. The sentences that changed are listed below |
| B | P3 | The check of the place sees no access control list and no volume that ignores its owners | Taken as words: section 6, “What such a reading cannot see”, which also binds every place where the specification says what a closed place gives; the paragraph for 300; section 13; PM13; the row of section 16 |
| C | P3 | E6 and L-4 understate HFS+ | Taken as words: E6 and L-4 give the numbers of both orders, the rare one of this function and the usual one of a change with no look before it; L-4 says that a user who can link the socket can make the bind fail on HFS+, and what of that was not run; section 13, 300, point 3 |
| D | P3 | Section 2.4 is not shown to be the kernel that ran | Taken as words: the end of section 2.4 says the two things that are not known and cites the targeted runs of the review (the deep path, the two-step program, the three times); the row of section 16 no longer gives “APFS is not public” as the whole reason |
| E | P3 | Two seeded faults pass every case; a swap in which the socket has no second name would catch the worse one | **Added, after it was run on both systems.** Case 50, of kind A, is that swap. In the prototype it failed the fault it is there for, a change by the path when the change by number found nothing, in 11 of 11 runs on macOS, where every other case and every unit case passed that fault; and it passed with the function as specified in 40 runs on macOS and 17 on Linux. The second fault, `AT_SYMLINK_NOFOLLOW` left out, cannot be failed by an acceptance case (all of them passed it in 4 of 4 runs, case 50 included), so it is held by a new unit case, 51, which failed it in 5 of 5 runs. Specification, the end of section 2.6; T5, T9 and T10; the convention “The swap of case 50” |
| F | P3 | The swap cases put no bound on the answer “not found” | **Added, after it was run.** The bound is read from the lines of the frozen cases and changes no test: case 46 asks for `0 times not found` in the lines of the cases 23 and 24 on a Mac whose folders for the tests are on APFS, and in all three lines on Linux; the cases 48 and 49 name the three lines. Two seeded faults show what it holds: “not found” for nine of ten calls gave 22 532 to 110 406 such answers in the lines that the cases 23 and 24 let pass; a second look at the path that answers “not found” when the name has gone passed every acceptance and unit case, with 52 to 71 such answers, so the bound is the only thing that fails it. With the function as specified the two lines showed 0 in 40 of 40 runs, 14 056 924 calls |
| G | P3 | The remedy for `NoVol` is not said | Taken as words: both board paragraphs of section 6; section 13, 300, point 3, and 232; E5; L-2; the row of section 16 |
| H | P3 | T11: “every number still rising” cannot be read from one output | Taken as words: T11 and the last rule of the convention “The swap” name the counts that a round waits for; a watchdog with one of them at zero is a finding, the others may be rerun once |

### The sentences that changed for finding A

Each line gives the place, what stood there, and what stands there now. `grep -n "closes" tasks/018-platform-mode-nofollow/spec.md` now finds five lines, and each says that something does not close what stays open: the first lines of the file, S4, W5, the sentence under the table of section 6, and L-1.

| Where | Iteration 2 | Iteration 3 |
| --- | --- | --- |
| Section 6, the third point | “This holds by measurement (S3) and not by construction (S4).” | “This is a measurement (S3) and not a promise of the system (S4), and nothing that the function does makes it more. Where the socket lies can: “The place of the socket” below says where it does, on what that rests, and where it does not.” |
| Section 6, “What stays open on macOS, exactly” | “the real path of the socket”, three points | “the path that the system builds for the socket”, four points. The new point 2 says which path that is: the first name on APFS, by 712 909 of 712 909 questions of the review, and not so on HFS+. Point 4 names the hard link to the socket as unchecked. “Who cannot use it” has two more sentences, for APFS and for another volume |
| Section 6, “The place of the socket” | “One condition closes S4, and L-8 on Linux, for every mode”; “Take the folder that holds the socket file, made canonical … and every folder above it”; “A place that passes can be changed afterwards only by the two users that are trusted, so the check is made once, before the bind” | All three sentences are gone. Written anew: the condition for the path as it is configured; the two shorter forms that are not enough, the second of which is the one of iteration 2; what a check can read with `std`; what such a reading cannot see; the table of what a closed place gives and does not give; “So this specification does not say that the place of the socket closes S4, and no text of the task may say it …”; the two paragraphs for the board; what stays open for the person |
| S4, the last sentence | “Section 6 says who could use it, what they would gain and what closes it.” | “Nothing closes it everywhere. Section 6 says who could use it, what they would gain, where the place of the socket takes the use of it away from other users, and where it does not.” |
| W5, and with it case 39 | “… what `NoVol` means, and what closes S4: the place of the socket (section 6).” | “… that the function does not look at where the socket lies, and that on macOS it depends on that place, which is the caller’s, whether another user could use what the measurement leaves open (section 6); and what `NoVol` means. No comment says that the function, a condition of 140 or the place of the socket closes S4, and none says of macOS that the promise holds by construction.” |
| Section 13, 300, point 2 | “On macOS it is what turns the measured promise of this function into one that holds by construction (S3, S4)” | “It does not turn the promise of this function on macOS into one that holds by construction. On an APFS volume, in a place that is closed in fact, the promise holds by the place and by one measured fact. On a volume that is not APFS it is a measurement alone for a socket that other users can reach, and whether a daemon binds with `Everyone` there is the question PM14 …” |
| Section 13, 232 | “a place that is closed in the words of section 6, which is more than the folder that condition 4 of 140 names” | The same, and: the folders that hold a link, a local APFS volume on macOS, the remedy for `NoVol` |
| L-1 | “… and what closes it: the place of the socket, which 300 and 232 hold.” | “Nothing that the function does closes it, and nothing closes it everywhere. Section 6 says … what the place of the socket takes away: on an APFS volume, in a place that is closed in fact, the use of it by another user, resting on one measured fact; on a volume that is not APFS nothing, for a socket that other users can reach (PM14).” The runs of design review 2 are cited beside the others |
| L-8 | “… and the place of the socket closes both.” | “A place that is closed in fact takes both away from other users, because its condition counts the folders that hold a link of the path as it is configured (section 6). The canonical folders alone, which iteration 2 named, do not.” |
| PM5, in section 15 and in `docs/open-questions.md` | “the place of the socket closes the rest”; “What closes it is the place of the socket (PM12).” | “nothing in the function makes it more. Where the place of the socket does, and where it does not, is in section 6 (PM12, PM14)”; “Nothing in the function closes it, and nothing closes it everywhere …” |
| PM12, in both | “On macOS it is what makes the promise of PM5 hold by construction” | The condition for the path as configured; “It does not close what PM5 leaves open: on macOS the specification claims more than the measurement only for a socket on an APFS volume, in a place that is closed in fact, and there by one fact that is measured and not documented” |
| PM13, in both | “two facts”; “No claim of the design rests on the first” | “three facts”, the link to a socket among them; “Statements of the design rest on them and say so”, with the statements named; the volume that ignores its owners as a fourth, from the manual |
| PM14, in both | - | New: the question for the person, and the assumption that this task builds nothing for it |
| The first lines of the specification; section 12, point 6; two rows of section 16 | “what closes it”; the place of the socket | No “closes”; the question PM14 beside the place; the link to a socket and the volume that ignores its owners among what needs a second user |

### For the main session

- **Nothing of the function changed.** `pero_platform::set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError>`, six values of the error, `pero-platform` only, no split, nothing that 018 waits for.
- **The board.**
  1. *`api-socket-mode`*, as before: specification, section 12, points 1 to 6.
  2. *The words for 300 and for 232* are in the specification, section 6, under “What 300 and 232 must hold”: one paragraph each, to be copied as they stand. They take the place of what “Design 2” below says about the two tasks.
  3. *No new task now.* A function of `pero-platform` that names the kind of a volume becomes a task only if the person answers PM14 with no.
- **For the person.** One new question, PM14: is a socket that is open to every user wanted on a Mac whose socket lies on a volume that is not APFS? There no place of the socket makes the promise of the function more than a measurement. It need not be answered before 018 is developed; 300 needs the answer before it binds with `Everyone` on a Mac. PM3, the kernel floor, stands. PM13 lists what one command each as a second user would settle: a hard link to a file and to a socket of another user, the rule of the sticky bit, and a volume that ignores its owners.
- **The cases:** 51. 27 of kind A (1 to 26, and 50), 8 of kind U (27 to 33, and 51), 9 of kind R, 6 of kind C, 1 of kind I.

### What was run in iteration 3, and how to run it again

Everything is under `target/design3-018/` of the task worktree, which git ignores.

- `proto/`: the prototype of iteration 2 with three additions. The swap of case 50 in `tests/cases.rs`. The unit case 51 in `src/sys/macos.rs`. And faults that the variable `PROTO018_FAULT` switches on; without it the code is that of iteration 2. On macOS: `fallback` (a change by the path when the change by number found nothing), `follow` (`AT_SYMLINK_NOFOLLOW` left out), `notfound9c` (“not found” for nine of ten calls that saw a socket), `gone` (a second look at the path, “not found” when the name has gone), and `notfound9` (“not found” for nine of ten sockets by their number, a first try: it failed the cases 3 to 9 and 26, and the cases 23 and 24 by the watchdog, because their one socket was never answered). On Linux: `bypath` (the handle is judged and the path is changed). `PROTO018_ROUNDLOG=1` writes one line for every round.
- `mac-run1.sh`: on the Mac, 20 runs one after the other and 5 times four at once with the function as specified, then the faults. `timeout 1500 ./mac-run1.sh`.
- `linux-run1.sh`: in one container, the unit tests, then 3 runs on each of ext4, tmpfs and overlayfs and 2 times four at once on ext4, then `bypath` 3 times on ext4 and on tmpfs:

  ```sh
  W=<the task worktree>
  docker run -d --rm --name pero-linux-design3-018-run1 -v "${W}:/src:ro" -v "${W}/target/design3-018:/src/target/design3-018" \
    -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-018:/tgt --tmpfs /t:exec,mode=1777 \
    ubuntu:26.04 timeout 2400 bash /src/target/design3-018/linux-run1.sh
  ```

  No `--cap-add` and no `--privileged`. The folder on ext4 is `/e/design2-018` of iteration 2, used again. The script holds no command that deletes: the tests remove their own folders, and the run ended with 0 entries in that folder.
- The output is in `out/`: `mac-run1.log`, `mac-honest-seq-*.log`, `mac-honest-par-*.log`, `mac-fault-*.log`, `linux-run1.log`, `linux-honest*.log`, `linux-fault-bypath*.log`. The numbers are in the specification, at the end of section 2.6.
- The systems: macOS 27.3.1 (Darwin 27.3.0, arm64), the folders of the tests on APFS; Linux 7.0.12-linuxkit, arm64, Ubuntu 26.04, Rust 1.101.0, as the user 1001. Everything ran as an ordinary user. The Mac was loaded by other sessions during the runs.
- The numbers of design review 2 that the specification cites are taken from `design-review-2.md` as it gives them. None was run again by this design.

### For the acceptance test author

The notes of “Design 2” and “Design 1” stand, and:

- Case 50 is the swap with four differences, and the convention “The swap of case 50” lists them. Its swapper binds a socket at `t/n` for every second move and drops the listener at once; `t/n` is free each time, because the move before took it away. On macOS its reader goes on until it has seen `Io` with `NotFound` once; on Linux that answer fails the case, as in the cases 23 and 24.
- Case 50 reads nothing when a round ends. The cases 23 and 24 still read the mode of `t/s`.
- The line of a case is the same for the three cases. Case 46 reads its last number.

### For the developer

The notes of “Design 2” and “Design 1” stand, and:

- The unit case 51 gives `change_by_number` the numbers of a symbolic link. It needs no socket.
- Case 50 fails a function that changes by the path after the change by number found nothing. There is no such second way (R5, step 5).
- The documentation comments must not say that anything closes S4, and must not say “by construction” of macOS (W5, case 39).

### Leftovers

Nothing was removed with `rm`, and no command of this iteration deleted anything.

- `target/design3-018/` in the task worktree, 45 MB: the prototype with its build output, the two scripts, `out/` with 103 files, and `sec6-place.md`, a draft of one part of section 6. `cargo clean` in the worktree should remove it.
- In the Docker volume `pero-linux-target-018`: the folder `/tgt/proto3`, beside those of the earlier iterations and of the reviews. The folder `/e/design2-018` on `pero-linux-ext4` is empty.
- No container is left: the one of this iteration was started with `--rm` and has ended. No disk image was made or attached in this iteration.
- `target/design1-018/`, `target/design2-018/`, and the reviewers’ `target/dr1-018/` and `target/dr2-018/` are as they were.

### Not run

- The cases on a volume of macOS that is not APFS: no image was attached in this iteration. Case 50 waits on macOS for an answer that was measured on APFS (specification, section 16).
- The lint on the prototype of iteration 3, which holds the seeded faults; the product shape is that of iteration 2, which passed it for both systems.
- A second user; the user id 0; a network volume; x86_64; a kernel other than 7.0.12; a macOS other than 27.3.1.
- `scripts/check.sh`: the design changes no code.

## Design 2

Kept as the record of iteration 2. Where “Design 3” above says otherwise, it holds: what the place of the socket gives and what it does not, the words for 300 and 232, the question PM14, and the cases 50 and 51.

Written again: `spec.md`, `test-cases.md`, the section `## 018-platform-mode-nofollow` of `docs/open-questions.md`, and this part of the notes. No code and no test was changed. Main was not merged into the branch. The design is ready for review.

### Answers to design review 1

| # | Level | The finding, in short | What changed, and where |
| --- | --- | --- | --- |
| 1 | P1 | The limit of macOS is not closed by condition 4 of 140; `Owner` is not covered; who can use it rests on an unchecked fact | The way of macOS changed (finding 2), so the measured hole is gone: under the swap of the folder, which changed the file 1 526 times in 1 000 000 calls by the way of iteration 1, it never changed in 16 000 000 calls (specification, Q27 and Q28). What stays is stated in full and nowhere called closed by condition 4: S4, and section 6 with who could use it, by which rights on which folder, what they gain for `Owner`, for a group and for `Everyone`, and the one condition that closes it, “the place of the socket”, in words that can be built. 300 and 232 hold it, for `Owner` too (sections 6 and 13, L-1, PM12). The two facts that need a second user are named as unchecked and no claim rests on them: the limit is stated as if macOS allowed a hard link to a file of another user, and the sticky clause of the condition says that it rests on the manual (section 6, PM13, section 16) |
| 2 | P2 | “macOS cannot” is not established: the change by number, and a socket created with its mode | Both were measured by this design. The change by number is taken (D6, R5, S3): 64 000 000 calls under four swaps on APFS and 6 000 000 on HFS+, never another entry; the costs are weighed in the table of D6 and stated as L-1 to L-5. The sources of the kernel were read for it (section 2.4): they leave a moment inside the one call open, and the specification claims the measurement and no more (S4). A socket created with its mode is refused, plainly and with its measurement (D16, Q31, Q32). The handle on the folder and a private folder are refused in the table of D6. Case 24 is strict on both systems; T12 of iteration 1 and the second exception of T5 are gone |
| 3 | P2 | Case 24 passes on macOS by a count, with no line that says so; case 42 is silent on it | Case 24 checks the file after every call on both systems, and the socket at the end of each round. A new rule, T12: no case passes by counting. The line of a swap case holds only numbers of answers that were checked. The reading case, now 46, says which lines a run must show and that a run as an ordinary user has no `did not check` and no `did not run` line |
| 4 | P3 | The texts still wait for 136 | Taken. 136 is merged: C3 states that and asks nothing; case 45 is removed; PM10 and these notes say so |
| 5 | P3 | On macOS a `bind` on a link that leads to nothing creates the socket where the link leads | Taken, as the reviewer measured it: one more decision for the task in `pero-api` (section 12, point 3) |
| 6 | P3 | Section 16 can cite the runs with a restricted `/proc` | Taken: the row of section 16 cites them, with the kernel they ran on |
| 7 | P3 | P6, a relative path, can be an acceptance case | Taken: case 26, with the convention `rel(x)`. The working directory is read and never changed. The prototype ran it on both systems |
| 8 | P3 | M6 is held by reading only | Taken: the table at the end of section 7 and case 41 say so |

### For the main session

- **The function is as before**, with one more value of its error: `SocketModeError::NoVol`, for macOS. The task changes `pero-platform` only. No split. Nothing that 018 waits for: 136 is merged.
- **The board, three things.**
  1. *The task in `pero-api`* (F22 of design review 2 of 140; specification, section 12; the name `api-socket-mode`, an id of the API part that is free). The six points of “Design 1” below stand, with these changes: in point 3, `NoVol` is one more answer after which the path may or may not name the socket, and the bind decides what it does about a socket that macOS created behind a link that led to nothing; in point 4, the look of step 6 is asked for on both systems, because `Ok(())` speaks of the time of the call; point 6 names the place of the socket beside the conditions of 140.
  2. *300 and 232 each get one more duty:* the place of the socket (specification, section 6 and section 13). Every folder from `/` down to the folder of the socket lets nobody but the user of the daemon and the user id 0 rename an entry of the path; the section has it in words that can be built with `std`. It is F19 of design review 2 of 140, which is no part of the specification of 140 today. 300 checks it before the bind, for `Owner` as for `Everyone`; on macOS a daemon whose place fails does not bind with `Everyone`. 232 puts the socket of a service into such a place.
  3. *Not for the board:* the two tasks that “Design 1” named as “only if the person chooses”. The one for `AT_UNIQUE` has no reason left (D11). The one for a way without `/proc` stays what PM4 says: only if a daemon without `/proc` is ever wanted.
- **For the person, nothing that blocks.** PM3 stands: the kernel floor of the workspace is written down nowhere, and this function needs Linux 3.6 and `/proc`. The question about `AT_UNIQUE` is gone. Two notes: the one way that is exact by construction on macOS is the mode mask around the bind, refused for what it does to other threads (D16); and two facts could be checked by one command each as a second user, if wanted (PM13).

### The decisions that matter

- **Linux: unchanged.** The handle that opens nothing, the kind asked of the handle, the change through `/proc/self/fd`. No `unsafe`. Measured again under two more swaps, by an exchange of two names and of two folders in one step: never another entry in 36 000 000 calls on ext4, tmpfs and overlayfs.
- **macOS: the look by the path, the change by the number.** `symlink_metadata` gives the kind and the two numbers of one entry; the mode is changed with `fchmodat` and `AT_SYMLINK_NOFOLLOW` on `/.vol/<device>/<number>`. The same one `unsafe` block as in iteration 1, with another path. A name that goes to another entry after the look leads the change nowhere else: it reaches the socket under its new name, or fails with “not found” and changes nothing.
- **What is not promised.** The kernel turns the number into a path and looks the path up, with nothing held in between, so its sources do not exclude another entry inside the one call. No measurement met it. The specification says so (S4) and names the condition that closes it.
- **Refused, with measurements:** the change by the path (iteration 1), the mode mask around the bind. **Refused, from the reviewer’s measurements and by reasoning:** a handle on the folder, a private folder with a move.

### What was measured in iteration 2, and how to run it again

Everything is under `target/design2-018/` of the task worktree, which git ignores.

- `probe2/`: the crate `probe2018` (one file, `src/main.rs`; `libc` 0.2.192 and nothing else). `vol <folder>`: macOS, what a path by number does for every kind and after the name went elsewhere (Q20, Q21, Q23, Q24, Q25). `vols <folder>...`: which volumes answer by number and whether a socket can be bound there (Q22). `swap <folder> <shape> <way> <rounds> <calls>`, with the shapes `link`, `hard`, `xname`, `xdir` and the ways `path`, `number` (macOS) and `handle` (Linux): Q27 to Q30. `mask <folder> <binds>`: Q31, Q32. `time <folder> <way> <calls>`: Q26. Run it from `target/design2-018/r` with the folder `.`, so that the paths of its sockets stay short.
- `proto/`: the prototype of iteration 1 with the macOS way of R5, the value `NoVol`, the unit cases 30 to 33 and, in `tests/cases.rs`, the cases 2 to 21, 23, 24 and 26 in their final form. On the Mac: `cargo test --offline --locked -- --nocapture` and `cargo clippy --offline --locked --all-targets -- -D warnings`, also with `--target x86_64-unknown-linux-gnu`.
- On Linux: `linux-run1.sh` (the probe and the prototype on ext4, tmpfs and overlayfs) and `linux-run2.sh` (the final prototype, three times on each), each inside one container:

  ```sh
  W=<the task worktree>
  docker run -d --rm --name pero-linux-design2-018-run<N> -v "${W}:/src:ro" -v "${W}/target/design2-018:/src/target/design2-018" \
    -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-018:/tgt --tmpfs /t:exec,mode=1777 \
    ubuntu:26.04 timeout 2400 bash /src/target/design2-018/linux-run<N>.sh
  ```

  No `--cap-add` and no `--privileged`. In run 2 the relative-path case made one more call than case 26 has; the three calls of the case were among them, with the expected answers.
- The volumes: three disk images of 24 MB, HFS+, exFAT and FAT, made with `hdiutil create` in `img/`, attached with `hdiutil attach -mountpoint r/m<x> -nobrowse` as an ordinary user, and detached again with `hdiutil detach`; `mount` showed none of them afterwards.
- The sources of the kernel of macOS were read through a tool that fetched three public files and answered questions about them; it quotes identifiers and no long passages. Section 2.4 of the specification says what was read and marks it as read, not measured. Nothing about this project was sent.
- The output is in `out/`: `mac-vol-*.log`, `mac-vols-*.log`, `mac-swap-*.log`, `mac-mask-*.log`, `mac-time-1.log`, `mac-proto2-*.log`, `linux-run*.log`, `linux-swap_*.log`, `linux-mask_*.log`, `linux-proto2-*.log`.
- The systems: macOS 27.3.1 (Darwin 27.3.0, arm64; APFS, and HFS+, exFAT and FAT on images); Linux 7.0.12-linuxkit, arm64, Ubuntu 26.04, glibc 2.43, Rust 1.101.0. Everything ran as an ordinary user.

### For the design reviewer

- What decides the macOS way: Q27 against Q28, and Q21 for the three states without a race. All can be run again with `probe2018`.
- What the specification does not claim: that macOS excludes another entry inside the one call (S4, section 2.4). The numbers of design review 1 are cited as its findings give them and were not run again by this design; its 126 200 000 calls and this design’s 64 000 000 are separate runs.
- The condition for 300 and 232 is in section 6 once and is referred to from sections 12, 13 and 14.

### For the acceptance test author

The notes of “Design 1” stand, with the case numbers of iteration 2, and with these:

- Both swap cases check the file `v` after every call on both systems, and the socket at the end of each round. On macOS a third answer is allowed, `Io` with `NotFound`; it was never met on APFS and was met on HFS+.
- The line of a swap case has no number of anything unchecked: calls, moves, `Ok`, the refusal, not found.
- Case 26 reads the working directory and must not change it; no case of the target may, because all tests of a target share it.

### For the developer

The notes of “Design 1” stand, and:

- The variant `NoVol` of the private `SocketModeFailure` is built on Linux by tests only and needs the `allow` of R2 there, as `NoProc` does on macOS.
- `change_by_number` takes the folder that finds entries by number as an argument, so that the unit case 33 can give it an empty folder. The device number 0 is a second way to the same answer with the real `/.vol`.
- The unit cases 31 to 33 bind a socket: their temporary folder is `tempfile::tempdir_in("/tmp")`.
- The path that was given is not used after the look. There is no second way that changes by the path, also not when `/.vol` does not answer.

### Leftovers

Nothing was removed with `rm`.

- `target/design2-018/` in the task worktree, 206 MB: the two crates with their build output, the three images in `img/` (72 MB), the scripts, `out/`, and `r/` with the 62 folders of the probe runs on the Mac. The probe removed nothing there. The mask probe made folders without the search bit and one run of `vol` left a folder with the mode `0o640`; every folder under `r/` has the permissions of its owner again (`chmod u+rwx`, inside the scratch folder only). Two folder trees under `r/vol-<pid>/` are deeper than the limit of a path, 1 277 and 2 437 bytes. `cargo clean` in the worktree should remove all of it; if it stops at the deep trees, they are for the person.
- The three images are detached; `r/mh`, `r/mx` and `r/mf` are the empty folders they were mounted on.
- The Docker volume `pero-linux-target-018`, with the build output of both iterations. This session may not remove a volume.
- The folder `/e/design2-018` on the volume `pero-linux-ext4`, empty: each run emptied it inside the container, as the rules of that volume ask.
- No container is left: both were started with `--rm` and have ended.
- `target/design1-018/` and the reviewer’s `target/dr1-018/` are as they were.

### Not run

- A second user; the user id 0; macOS other than 27.3.1 and on x86_64; a network volume; a process with a changed root on macOS; Linux on x86_64 and the runner of GitHub; a kernel older than 7.0. Section 16 of the specification says what follows from each.
- The moment that S4 leaves open was looked for and not met; why it is not met is not known.
- `scripts/check.sh`: the design changes no code.

## Design 1

Kept as the record of iteration 1. Where “Design 2” above says otherwise, it holds: the macOS way, the limit of macOS and what closes it, the two tasks “only if the person chooses”, the publish order after 136, and every case number from 26 on.

Written: `spec.md`, `test-cases.md`, this file, and the section `## 018-platform-mode-nofollow` of `docs/open-questions.md`. No code and no test was changed. The design is ready for review.

### For the main session

- **The function.** `pero_platform::set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError>`. It sets the mode of a socket file and of nothing else, refuses a symbolic link at the last component with `NotASocket { kind: EntryKind::Link }`, and never changes what a link leads to. The task changes `pero-platform` only.
- **No split, and nothing that 018 waits for in design or development.**
- **Publish order: 018 is published after 136 is merged.** It carries the new text of the third limit in the comment of `open_regular` (specification, section 8), whose last sentence names the code of 136. The text was found, in section 8.5 of the specification of 136, and is in the specification of 018 as it stands there. When this design was written, main was `a3b1d79` and 136 was in publish. Case 45 is the check: the session that publishes updates the branch with main and pushes only when `tasks/136-config-open/spec.md` is then in the worktree. If 136 does not get merged, the section 8 and the cases 25, 36 and 45 go out through a specification review, and the duty passes to 028.
- **The task in `pero-api` that F22 of design review 2 of 140 asks for.** It is proposed in section 12 of the specification and is yours to place; the ids 150 to 159 are taken, and the name `api-socket-mode` fits. Part API, crate `pero-api`. It depends on 018, and 300 waits for it before it may bind with `Everyone`. What it must call and check:
  1. In `crates/pero-api/src/server/socket.rs`, step 5 of `Listener::bind`, call `pero_platform::set_socket_mode(&socket, access.mode())` in the place of `std::fs::set_permissions`. Both modes of `SocketAccess`, `0o600` and `0o666`, are accepted. `pero-api` depends on `pero-platform` already.
  2. Decide how `BindError::Permissions` carries the error: its `source` is a `std::io::Error` today (a public type of 150), and `SocketModeError` is not one. Either the type of the field changes, through the specification review of that task, or the error is wrapped with `std::io::Error::other`. No frozen test of 150 builds or matches the variant.
  3. Remove nothing without a look after a failure. Today the bind removes the path after a failed change. After `NotASocket` or `RegularFile` the path names an entry that somebody else put there, and the bind must not remove it. After `Io` or `NoProc` a removal, if that design wants one, looks first and removes nothing but a socket.
  4. Have the look of step 6 require, for the bind to succeed, a socket whose permission bits are exactly `access.mode()`. Today an entry that is not a socket only leaves the identity empty, and the mode is not read. On macOS `Ok(())` of the function does not prove that the socket is the entry that got the mode.
  5. Cases: a link to a file of the test in the place of the new socket leaves the file with its mode; the frozen cases of 150 pass unchanged.
  6. It does not check the conditions 1, 2 and 4 of 140, section 14. They stay 300’s, and on macOS condition 4 (only the user of the daemon can write the folder of the socket) is what closes the limit of the function there.
- **300.** Condition 3 of 140, section 14, is met by 018 and the task above together. A daemon on Linux whose root has no `/proc` cannot set the mode of its socket; once `Listener::bind` uses the function, it cannot bind.
- **Proposed only if the person chooses it** (open questions, PM4 and PM5): a task of `pero-platform` that narrows the limit of macOS with the flag `AT_UNIQUE`, for which the oldest macOS of the workspace has to be named first; and one that gives Linux a second way without `/proc`, through `fchmodat2`, for kernels from 6.6.
- **Two questions for the person**, neither blocking: the kernel floor of the workspace (PM3: this function needs 3.6 and `/proc`), and whether to use `AT_UNIQUE` on macOS (PM5).

### The decisions that matter

- **Linux:** a handle that opens nothing (`O_PATH | O_NOFOLLOW`, through `std`), the kind asked of the handle, the mode changed through `/proc/self/fd/<n>` with `std::fs::set_permissions`. No `unsafe`. The entry that is judged is the entry that is changed, so only a socket ever gets the mode, whatever is swapped: 0 wrong in 4 400 000 calls for each of the two swaps on ext4, and in 1 000 000 each on tmpfs and on overlayfs. Without `/proc` the function fails with `NoProc` (measured in a `chroot`).
- **macOS:** a look at the path with `symlink_metadata`, then `fchmodat` with `AT_SYMLINK_NOFOLLOW`, the one `unsafe` block of the task. macOS has no handle on a socket file: every open of one failed with the error 102. The target of a link is never reached (0 in 3 377 602 calls). A file that is linked or moved under the name between the two calls gets the mode (442 times in 2 106 966 calls). That is the stated limit; only a process that may write the folder of the socket can use it.
- **What was refused, with numbers:** today’s `set_permissions` (the target of a link changed in every round, first within 31 calls); a look followed by a change that follows; `fchmodat` with `AT_SYMLINK_NOFOLLOW` alone or after a look, on Linux, which a hard link defeats in 11 to 20 of 20 rounds; `fchmodat2`; `fchmod` on the descriptor of the listener, which changes nothing of the file on either system.

### What was measured, and how to run it again

Everything is under `target/design1-018/` of the task worktree, which git ignores. Nothing of it is committed.

- `probe/`: the crate `probe018` (one file, `src/main.rs`; `libc` 0.2.192 and nothing else). `probe018 kinds <folder>` tries every way of section 2.1 of the specification on every kind of entry and every shape of a path and prints a table. `probe018 swap <folder> <rounds> <calls> <moves> [filter]` runs the swaps of section 2.2 for every way whose name contains the filter. It changes into its folder and binds its sockets with relative names, because the path of the worktree is too long for a socket. With `PROBE018_DELETE=1` it removes the folders it made; that was set only inside the containers. `PROBE018_NO_BOTH=1` ends a round without waiting for both answers, for ways that can only give one.
- `proto/`: the crate `proto018`, the shape of section 9 of the specification (`src/mode.rs`, `src/sys/{mod,linux,macos,proc_fd}.rs`, a copy of `EntryKind` in `src/kind.rs`) with the unit cases 26 to 29 and, in `tests/cases.rs`, the cases 2 to 21, 23 and 24. It has copies of the `Cargo.lock`, the `rust-toolchain.toml` and the `clippy.toml` of the workspace. It is throwaway code and no source of the tests or of the product: the specification and the test cases are.
- On the Mac: `cargo build --offline` and `cargo test --offline --locked -- --nocapture` in those two folders, and `cargo clippy --offline --locked --all-targets -- -D warnings`, also with `--target x86_64-unknown-linux-gnu`.
- On Linux: `linux-run1.sh` to `linux-run5.sh`, each inside one container, started as the rules for containers of this loop say:

  ```sh
  W=<the task worktree>
  docker run -d --rm --name pero-linux-018-run<N> -v "${W}:/src:ro" -v "${W}/target/design1-018:/src/target/design1-018" \
    -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-018:/tgt --tmpfs /t:exec,mode=1777 \
    ubuntu:26.04 timeout 2400 bash /src/target/design1-018/linux-run<N>.sh
  ```

  A script installs a C linker, adds the user `pero`, and runs the build and every probe as that user: on `/e/design1-018` (ext4), on `/t/w` (tmpfs) and on `/tmp/w` (the overlay of the container). Run 1: the kinds on the three file systems, the swaps, and the kinds in a root without `/proc` (a static build of the probe in a `chroot` with `--userspec=pero:pero`). Run 2: 200 rounds of the swap on ext4, 50 on tmpfs and overlayfs, and four copies at once. Runs 3 to 5: the tests of the prototype with `TMPDIR` on each of the three file systems, and its lint.
- The output is in `out/`: `mac-kinds*.log`, `mac-swap-*.log`, `mac-proto-test-*.log`, `linux-run*.log`, `linux-kinds-*.log`, `linux-swap-*.log`, `linux-proto-test*.log`.
- The systems: macOS 27.3.1 (Darwin 27.3.0, arm64, APFS); Linux 7.0.12-linuxkit, arm64, Ubuntu 26.04, glibc 2.43, Rust 1.101.0. Everything ran as an ordinary user.

### For the design reviewer

- The two things that decide the design are in section 2.2 of the specification: Q16 against Q18 on Linux (a look at the path is not enough, a handle is), and Q17 on macOS (the limit that stays). Both can be run again with `probe018 swap`.
- The limit of macOS is stated in the specification in S3, in section 6, in L-1 of section 14 and in PM5, and case 24 reports it in every run on a Mac. The specification does not claim that the function closes it.
- `tasks/136-config-open/spec.md` is not in this worktree: it is in the worktree of 136 until that task is merged. The two texts of section 8 were copied from that file and from `crates/pero-platform/src/open.rs` by a script that compared the old text of both.

### For the acceptance test author

- The target is new: `tests/acceptance/tests/platform_mode/`. No file of another target changes.
- The harness has no helper for a short temporary folder outside the `Sandbox`; the rule T3 is a few lines in the support module of the target. On this Mac `tempfile::tempdir()` gives a path of about 60 bytes, so the fallback to `/tmp` is not taken here.
- The line of a swap case is written with one write of the whole line: build the text first and write it with one `write_all`. The prototype used `writeln!` with arguments, and in one run two lines of two tests ran into each other.
- Case 6: an accepted connection has the non-blocking mode of its listener on macOS and not on Linux, so the case sets it back to blocking before it reads.
- Case 4 leaves the set-group-id bit out on purpose: on macOS a new entry has the group of its folder, and a user who is not in that group cannot set the bit, which would fail the helper `set` in a folder under `/tmp`.
- The reader of a swap is never joined, and the swapper is joined only after the flag is set.
- `pero_acceptance::wait_for(what, probe)` polls `probe` until it gives `Some`; its watchdog is 60 seconds and only ends a failing test.

### For the developer

- `OpenOptions` needs `.read(true)` beside the two flags: `std` refuses an open without an access mode, and the system ignores it for `O_PATH`.
- On macOS the variant `NoProc` of the private `SocketModeFailure` is built by tests only, and the lint for dead code fails the build without the `allow` of R2.
- The unit tests of `src/sys/proc_fd.rs` bind a socket, so their temporary folder needs a short path too.
- The Linux way is compiled on a Mac only by the lint for the other system (case 40) and runs first in case 44, in a container. `scripts/check.sh` on a Mac does not run it.
- `cargo fmt` does not wrap comments, so the thirteen lines of section 8 keep their line breaks.

### Leftovers

Nothing was removed with `rm`. What is left, and how it goes:

- `target/design1-018/` in the task worktree, 112 MB: the two crates with their build output, the scripts and `out/`. `out/mac/` holds the 85 folders of the probe runs on the Mac, with sockets, links, files and one named pipe; no folder in it has lost a permission of its owner. `cargo clean` in the worktree removes all of it, and so does the removal of the worktree.
- The Docker volume `pero-linux-target-018`, with the build output of the probe and of the prototype on Linux. This session may not remove a volume; it is for the main session or the person.
- The folder `/e/design1-018` on the volume `pero-linux-ext4`, empty. Every run removed what it made there, inside the container.
- No container is left: each was started with `--rm` and has ended.
- **Said plainly:** the first runs of the probe on the Mac removed the folders that the same run had made, with `std::fs::remove_dir_all` from the probe itself, all of them inside `target/design1-018/out/mac`. From then on the probe removes nothing on the Mac (`PROBE018_DELETE` is not set there), which is why 85 folders are left.
- The tests of the prototype made their temporary folders with `tempfile::tempdir()` under the temporary folder of the system, as the acceptance tests will, and `tempfile` removed each when its test ended.

### Not run

- Linux on x86_64 and the runner of GitHub; any kernel older than 7.0; anything as the user id 0; a second user; a volume mounted read-only; a restricted `/proc`; macOS older than 27. Section 16 of the specification says what follows from each.
- `scripts/check.sh`: the design changes no code.
