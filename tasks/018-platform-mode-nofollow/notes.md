# 018-platform-mode-nofollow: notes

## Design 2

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
