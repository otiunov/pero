# 018-platform-mode-nofollow: notes

## Design 1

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
