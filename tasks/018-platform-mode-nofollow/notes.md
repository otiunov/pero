# 018-platform-mode-nofollow: notes

## Publish

Publish, attempt 1, on macOS. No code and no test changed.

- `git fetch origin`, then `git merge origin/main --no-edit` on the head `7323a68`: clean, `docs/open-questions.md` merged by itself. The merge commit is `949c16b`; it brings task 233 (main `1249a80`).
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before any other test command: 1 passed.
- `scripts/check.sh`: green, `all checks passed`. 73 lines `test result: ok.`, 3577 tests passed in sum, none failed.
- The swap lines of the target `platform_mode` in that run:
  - `platform_mode: case 23: 2 of 2 rounds passed; the numbers of the reader: 175569 calls returned, 2009 moves, 5690 times Ok, 169879 times the refusal, 0 times not found`
  - `platform_mode: case 24: 2 of 2 rounds passed; the numbers of the reader: 133594 calls returned, 2011 moves, 22607 times Ok, 110987 times the refusal, 0 times not found`
  - `platform_mode: case 50: 2 of 2 rounds passed; the numbers of the reader: 55509 calls returned, 2018 moves, 33971 times Ok, 21424 times the refusal, 114 times not found`
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: no warning.
- `cargo build --workspace --locked`: finished.
- The freeze: `git diff --exit-code ce6e17d HEAD -- tests/acceptance/tests/platform_mode/` exits 0, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists the 11 files of `tests/acceptance/tests/platform_mode/`, all added, and nothing else.
- `ls -d ~/.pero` before the merge: no such file or directory.

Leftovers: the logs of this step under `target/publish-018/`, which Git ignores.

## Development 2

Development, iteration 2, on the head `fc98422`, to close code review 1 (`code-review-1.md`). Only tests and one comment changed: no line of code outside a test module, so the behaviour of the function is as in iteration 1. Files: `crates/pero-platform/src/sys/proc_fd.rs`, `src/sys/macos.rs`, `src/mode.rs`, and this section. Nothing under `tests/acceptance/`.

### The findings

| # | Level | What was done |
| --- | --- | --- |
| F1 | P2 | **Closed.** In the tests of `src/sys/proc_fd.rs` the helper `open_file` now sets the mode of its file `h` to the constant `HANDLE_FILE_MODE` (`0o644`) and reads it back, and unit case 27 compares the mode of the handle’s file with that constant after the call. What the case asserts is kept: the socket has `0o600`, and the file behind the handle is untouched |
| F2 | P3 | **Taken.** The comment of `SocketModeError::Io` in `src/mode.rs` now names the third cause of E6: on a volume that is not APFS, seen on HFS+, the answer can come for a socket that still has a name, while another name of it is being replaced or moved; and that nothing was changed. The `#[error]` text is untouched |
| F3 | P3 | **Taken.** New test `sys::macos::tests::an_error_of_the_change_that_is_not_not_found_is_io`: a regular file stands in the place of `<vol_root>/<device>`, the change fails with `NotADirectory`, and the answer must be `Io`. A function that went to the look at `@` for every error would answer `NoVol` |
| F4 | P3 | **Taken.** New test `sys::macos::tests::a_root_with_a_nul_byte_and_a_mode_that_does_not_fit_are_invalid_input`: `change_by_number` with a root that holds a NUL byte, and with the mode `mode_t::MAX + 1`, is `Io` with `InvalidInput` and no number of the system each time, and the socket keeps `0o755` |
| F5 | P3 | **Left**, as told: the design decided it (reading; a seam one level up is for a designer) |
| F6 | P3 | **Left**, as told: command case 46 of the integration tester holds it. There is still no second look at the path and no change by the path |

### The same dependence in the other tests of this task

Every test that I wrote in iteration 1 was read again for a mode that it compares without having set it.

- `src/sys/proc_fd.rs`, case 27: the one of F1, fixed. The socket there was set to `0o755` before already. The cases 28 and 29 compare no mode.
- `src/sys/macos.rs`, **case 51: one more, found and fixed.** The test asked for `0o600` and asserted first that the new link had another mode. The mode of a new symbolic link on macOS is `0o777` without the bits of the mask, and `std` cannot set it. Under a mask that leaves a link with exactly `0o600` the test would have failed at that assertion. The mode that is asked for is now chosen after reading the link: `0o600`, or `0o640` when the link has `0o600` already; both differ from the `0o644` of `v`. No mask that the reviewer or I ran reaches this (022, 002, 027 and 077 give a link `0o755`, `0o775`, `0o750` and `0o700`), so it was latent, not red.
- `src/sys/macos.rs`, cases 31, 32 and 33: every mode that is compared is set with the helper `set`, which reads it back. The socket of case 32 has the mode of the mask and is never compared.
- `src/mode.rs`: both tests compare no mode of an entry.
- The two new tests: the first compares no mode; the second sets the socket with `set`.

Case 51 was checked again against its purpose after the change: with the fourth argument of `fchmodat` as `0` in the working tree, `cargo test -p pero-platform --locked --lib sys::macos` gave `5 passed; 1 failed`, the failure being case 51, “the target of the link got the mode”, `left: 384, right: 420`; the argument was put back before anything else ran (`target/dev2-018/logs/unit-51-noflag.log`).

### The runs under the masks

Each as one command, `sh -c 'umask <mask>; exec cargo test -p pero-platform --locked'`, on the Mac with the output in `target/dev2-018/logs/umask-<mask>.log`; the mask of my own shell was never changed.

| Mask | Mac | Linux container, `TMPDIR=/t` |
| --- | --- | --- |
| 022 | 85 passed, 0 failed | 79 passed, 0 failed |
| 002 | 85 passed, 0 failed | 79 passed, 0 failed |
| 027 | 85 passed, 0 failed | not asked |
| 077 | 85 passed, 0 failed | 79 passed, 0 failed |

85 is 83 and the two new tests; on Linux the count stays 79, because the six tests of `sys::macos` are not compiled there. In review 1 the masks 002, 027 and 077 each gave one failure.

One run more, which nobody asked for and which shows nothing: the mask 177, tried for case 51. It takes the search bit from every folder that a test makes, so 32 tests of the crate failed at their first step, old ones and new ones alike (`umask-177.log`). No temporary folder was left by it in `$TMPDIR` or `/tmp`. It is not a finding against anything.

### Commands and results

On the Mac (macOS 27.3.1, arm64, user id 502, APFS). Logs in `target/dev2-018/logs/`.

| Command | Result |
| --- | --- |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0. `clippy-linux.log` |
| `cargo test -p pero-acceptance --locked --test platform_mode -- --nocapture`, three runs | Each `27 passed; 0 failed`. `acc-mac-1.log` to `acc-mac-3.log` |
| `scripts/check.sh`, limit 30 minutes | Exit 0, `==> all checks passed`, 72 lines `test result: ok`, none failed. `check.log` |

The swap lines on the Mac, all `2 of 2 rounds passed` (calls; Ok; refusal; not found):

| Run | Case 23 | Case 24 | Case 50 |
| --- | --- | --- | --- |
| 1 | 214 981; 5 259; 209 722; 0 | 170 795; 25 122; 145 673; 0 | 61 206; 38 485; 22 597; 124 |
| 2 | 221 629; 5 281; 216 348; 0 | 169 639; 24 886; 144 753; 0 | 62 205; 39 105; 22 958; 142 |
| 3 | 218 480; 5 206; 213 274; 0 | 170 207; 25 148; 145 059; 0 | 60 513; 38 152; 22 238; 123 |
| In the check | 233 468; 5 269; 228 199; 0 | 180 195; 25 761; 154 434; 0 | 62 217; 39 462; 22 637; 118 |

**Linux**, one container, `pero-linux-dev2-018-run1`, `docker run --rm`, `ubuntu:26.04`, kernel 7.0.12-linuxkit on aarch64, 12 processors, Rust 1.101.0, the user `pero` (1001), its own mask 022. The worktree read-only at `/src`, `target/dev2-018/out` at `/out`, the build in `/tgt/dev2`. No `--privileged`, no `--cap-add`, no host network. Script `target/dev2-018/out/run1.sh`, output `run1.log` with the log of every run beside it. The SHA-256 that it printed for `mode.rs` (`36fed893…7f35fa0`), `sys/macos.rs` (`a94b182f…6483323`) and `sys/proc_fd.rs` (`a5451ea5…92921a5`) are those of the commit.

| Temporary folder | `cargo test -p pero-platform --locked` | `platform_mode`, three runs |
| --- | --- | --- |
| ext4, `/e/dev2-018` | 79 passed, 0 failed | Each 27 passed, 0 failed |
| tmpfs, `/t` | 79 passed, 0 failed | Each 27 passed, 0 failed |

All 18 swap lines say `20 of 20 rounds passed`, `400000 calls returned` and `0 times not found`. Times Ok; times the refusal:

| Place and run | Case 23 | Case 24 | Case 50 |
| --- | --- | --- | --- |
| ext4, 1 | 204 492; 195 508 | 190 056; 209 944 | 151 485; 248 515 |
| ext4, 2 | 203 786; 196 214 | 189 564; 210 436 | 150 801; 249 199 |
| ext4, 3 | 204 275; 195 725 | 190 566; 209 434 | 153 850; 246 150 |
| tmpfs, 1 | 215 335; 184 665 | 246 940; 153 060 | 129 715; 270 285 |
| tmpfs, 2 | 212 284; 187 716 | 241 434; 158 566 | 128 850; 271 150 |
| tmpfs, 3 | 210 729; 189 271 | 247 472; 152 528 | 128 483; 271 517 |

No swap case failed and none was rerun. No line with `did not check` or `did not run`.

### What did not run

As in “Development 1”: the user id 0 and a second user, x86_64 for real, a volume that is not APFS, the command cases 46 and 47. The two new tests are macOS tests and did not run on Linux. The fault that F3 names was not seeded again here; the reviewer ran this very test against it.

### Leftovers

Nothing was removed with `rm`, no deletion ran in a script, `cargo clean` was not run, no process was sent a signal. The container ran with `--rm` and ended by itself.

- `target/dev2-018/` in the worktree, ignored by git: `logs/` and `out/`. `target/dev1-018/` is as it was.
- In the Docker volume `pero-linux-target-018`: `/tgt/dev2`, beside `/tgt/dev1`.
- In the Docker volume `pero-linux-ext4`: the folder `/e/dev2-018`, empty, beside the empty `/e/dev1-018`. No deletion ran in the container; the listing at the end of `run1.log` shows the folder empty.

## Development 1

Development, iteration 1, on the frozen tests of `ce6e17d`. There is no code review and no integration report yet, so no finding was to close.

### What was built

`pero_platform::set_socket_mode` and `pero_platform::SocketModeError`, as sections 4, 5 and 9 of the specification give them. Only `crates/pero-platform/src` and this section were changed.

| File | Change |
| --- | --- |
| `src/mode.rs` | New (R1): the error with its six values and texts, the function, which checks the nine bits first (B1) and then calls the system part, and the private `error_of`, which adds the path and turns a file type into `RegularFile` or `NotASocket` through `EntryKind::of`. Unit case 30, and one more test of B1 and M1 without a socket |
| `src/sys/mod.rs` | R2: `SocketModeFailure` with its four values, `NoProc` and `NoVol` each under `#[allow(dead_code, reason = …)]`; `set_socket_mode`, which chooses by system; the module `proc_fd` under `cfg(any(target_os = "linux", test))` |
| `src/sys/linux.rs` | R3: the handle with `libc::O_PATH \| libc::O_NOFOLLOW`, the kind from `handle.metadata()`, the change through `proc_fd::set_mode(Path::new("/proc"), &handle, mode)`. No `unsafe` |
| `src/sys/proc_fd.rs` | New (R4): `set_mode(proc_root, handle, mode)`, `std::fs::set_permissions` on `<proc_root>/self/fd/<n>`; `NotFound` and `NotADirectory` are `NoProc`, everything else `Io`. Unit cases 27, 28 and 29 |
| `src/sys/macos.rs` | R5: the look with `symlink_metadata`, then `change_by_number(vol_root, device, number, mode)`: `libc::fchmodat(libc::AT_FDCWD, <vol_root>/<device>/<number>, mode, libc::AT_SYMLINK_NOFOLLOW)` in the one new `unsafe` block, repeated only for `Interrupted`; after `NotFound` one look at `<vol_root>/<device>/@`, `Io` when it is there and `NoVol` when not. `/.vol` is written once, as the constant `VOL_ROOT`. Unit cases 31, 32, 33 and 51 |
| `src/open.rs` | The thirteen lines of section 8 in the comment of `open_regular`; `pub(crate)` on `EntryKind::of` (R6). Nothing else |
| `src/lib.rs` | `mod mode;`, the two names at the root, and the function in the sentence of the crate documentation (W5) |

There is no second look at the path on macOS and no change by the path anywhere: after the look the path that was given is not used again.

### Departures from the specification

None in the function, its interface, its errors or its files. Four small things that the specification does not spell out, for the reviewer:

- The summary of the main session says “a handle opened with `O_PATH | O_NOFOLLOW`”; the code also calls `.read(true)` on the `OpenOptions`, as R3, step 1, writes it. `std` needs an access mode to open at all, and the system ignores it for `O_PATH`.
- R5, step 3, asks for two conversions that are not unwrapped; both give `Io` with `InvalidInput`. Neither can fail after the look and B1, so no test reaches them.
- `src/mode.rs` has one unit test beyond case 30 (a mode beyond the nine bits for a path that names nothing, and the nine bits themselves reaching the system). It is not in `test-cases.md`.
- The documentation comment of `SocketModeError::NoVol` and of `Io` says a little more than the one line of section 4 (the remedy, and what `NotFound` means on macOS); the `#[error]` texts are those of the table.

No dependency, no manifest and no `Cargo.lock` changed. No question went to `docs/open-questions.md`.

### How unit case 51 was checked

The test `sys::macos::tests::the_change_by_the_number_of_a_link_changes_the_link_itself_and_not_its_target` gives `change_by_number` the two numbers of a symbolic link and expects the link itself at `0o600` and the file `v` at `0o644`. To see that it holds the flag, the fourth argument of the call was changed in the working tree from `libc::AT_SYMLINK_NOFOLLOW` to `0`, `cargo test -p pero-platform --locked --lib sys::macos` was run, and the argument was put back before anything else ran. With the flag left out: `3 passed; 1 failed`, the failure being this test, `assertion left == right failed: the target of the link got the mode, left: 384, right: 420` (`0o600` against `0o644`); the unit cases 31, 32 and 33 passed. The log is `target/dev1-018/logs/unit-51-noflag.log`. With the flag: all pass. The file with `0` was never committed and never ran in any other command.

### Commands and results

On the Mac: macOS 27.3.1, arm64, the user id 502, `df -Y "$TMPDIR" /tmp` names `apfs` for both. Logs are under `target/dev1-018/logs/`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-platform --locked` | `83 passed; 0 failed` (79 on Linux: the four tests of `sys::macos` are not compiled there). `unit-1.log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning. `clippy-linux-1.log` |
| `cargo test -p pero-acceptance --locked --test platform_mode -- --nocapture`, three times, one after the other | Each `27 passed; 0 failed`, about 1.9 seconds. `acc-mac-1.log` to `acc-mac-3.log` |
| `scripts/check.sh`, under a limit of 30 minutes | Exit 0, `==> all checks passed`; 72 lines `test result: ok`, none failed. It ran the target `platform_mode` a fourth time. `check-1.log` |
| `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members tests/acceptance/tests/platform_open` (case 45, the first half) | Prints nothing. `git diff --stat ce6e17d -- tests/acceptance` prints nothing either |

The swap lines on the Mac, all `2 of 2 rounds passed`:

| Run | Case 23: calls, Ok, refusal, not found | Case 24 | Case 50 |
| --- | --- | --- | --- |
| 1 | 225 835; 5 297; 220 538; 0 | 174 920; 25 433; 149 487; 0 | 62 259; 39 053; 23 074; 132 |
| 2 | 221 179; 5 327; 215 852; 0 | 169 268; 25 084; 144 184; 0 | 62 010; 38 931; 22 965; 114 |
| 3 | 227 834; 5 452; 222 382; 0 | 174 210; 25 260; 148 950; 0 | 62 964; 39 394; 23 422; 148 |
| In the check | 234 772; 5 381; 229 391; 0 | 176 995; 25 694; 151 301; 0 | 63 238; 39 955; 23 164; 119 |

So the lines of the cases 23 and 24 end with `0 times not found` in all four runs, which is what the bound of case 46 asks on APFS. Case 46 itself, 20 runs, is the integration tester’s and was not run here. No line with `did not check` or `did not run`. No swap case failed and none was rerun.

**Linux**, one container, `pero-linux-dev1-018-run1`, `docker run --rm`, `ubuntu:26.04`, kernel 7.0.12-linuxkit on aarch64, 12 processors, Rust 1.101.0, as the user `pero` (1001), 1 024 open files. The worktree was mounted read-only at `/src`, `target/dev1-018/out` at `/out`, the build went to `/tgt/dev1`. No `--privileged`, no `--cap-add`, no host network. The script is `target/dev1-018/out/run1.sh` and its output `run1.log`, with the log of every run beside it. The container printed the SHA-256 of the sources it built; `mode.rs` is `59760f7b…b6379f` and `sys/linux.rs` `c872194f…771e46`, which are those of the commit.

| Temporary folder | `cargo test -p pero-platform --locked` | `cargo test -p pero-acceptance --test platform_mode --locked -- --nocapture`, three runs |
| --- | --- | --- |
| ext4, `/e/dev1-018` | `79 passed; 0 failed` | Each `27 passed; 0 failed`, about 2.0 seconds |
| tmpfs, `/t` | `79 passed; 0 failed` | Each `27 passed; 0 failed`, about 1.8 seconds |

All 18 swap lines say `20 of 20 rounds passed`, `400000 calls returned` and `0 times not found`. Times Ok and times the refusal, run by run:

| Place and run | Case 23 | Case 24 | Case 50 |
| --- | --- | --- | --- |
| ext4, 1 | 196 688; 203 312 | 184 905; 215 095 | 147 551; 252 449 |
| ext4, 2 | 198 943; 201 057 | 184 713; 215 287 | 150 996; 249 004 |
| ext4, 3 | 200 602; 199 398 | 185 619; 214 381 | 149 950; 250 050 |
| tmpfs, 1 | 214 379; 185 621 | 251 549; 148 451 | 133 675; 266 325 |
| tmpfs, 2 | 215 952; 184 048 | 244 323; 155 677 | 130 085; 269 915 |
| tmpfs, 3 | 213 791; 186 209 | 247 241; 152 759 | 131 612; 268 388 |

The unit tests of `proc_fd` take their folder below `/tmp`, which is the overlay of the container in both rows; the acceptance cases take theirs from `TMPDIR`.

### Rules of the code

No `unwrap`, `expect` or `panic` outside the test modules; nothing prints; no time is read and nothing sleeps; the error texts are those of the table of section 4, in lower case, without a full stop, naming the path. One new `unsafe` block (`grep -c "unsafe {"` of `src/sys/macos.rs`: 7, against 6 at `ce6e17d`), under `#[allow(unsafe_code)]` with its `// SAFETY:` comment. `src/mode.rs` and `src/sys/proc_fd.rs` hold none of `unsafe`, `target_os` and `libc::`.

### What did not run

- The user id 0, on either system; a second user.
- x86_64 for real: the Linux code was linted for `x86_64-unknown-linux-gnu` on the Mac and ran on aarch64 in the container. The pull request check is its first run on x86_64 (case 49).
- A volume of macOS that is not APFS; a macOS other than 27.3.1; a kernel other than 7.0.12; overlayfs as the temporary folder of the acceptance cases.
- `NoProc` and `NoVol` from the public function itself (specification, section 7): the unit cases 28, 29 and 33 drive the private parts.
- The command cases 46 (20 runs), 47 (four at once) and the second half of 45 as a command of its own; the three older targets ran inside `scripts/check.sh`.
- The seeded faults of the acceptance author, other than the one of case 51.

### Leftovers

Nothing was removed with `rm`, no deletion ran in a script, `cargo clean` was not run, no process was ended with a signal, no image was built or pulled and no disk image was made. The container ran with `--rm` and ended by itself.

- `target/dev1-018/` in the worktree, ignored by git: `logs/` with eight logs and `out/` with `run1.sh`, `run1.log` and the logs of the container’s runs.
- `target/debug/` in the worktree grew by the builds of this step; `target/x86_64-unknown-linux-gnu/` is the output of the Linux lint.
- In the Docker volume `pero-linux-target-018`: the folder `/tgt/dev1`, the build output on Linux.
- In the Docker volume `pero-linux-ext4`: the folder `/e/dev1-018`, **empty**. The rule of the main session was to empty it inside the container; no deletion was needed and none was run, because every test removed its own temporary folder, and the listing at the end of `run1.log` shows the folder empty. The empty folder itself stays.

### For the code reviewer

- Case 36: `change_by_number` builds the path of the volume once, `<vol_root>/<device>`, and joins the number for the change and `@` for the look after `NotFound`.
- Case 38: the `allow`s that are new are the one `unsafe_code` and the two `dead_code` of `SocketModeFailure`. `NoProc` is built on macOS by the test build of `proc_fd.rs` only, `NoVol` on Linux by the test of `mode.rs` only, so each is an `allow` and not an `expect`.
- The swap lines above show that on this Mac “not found” never came in the cases 23 and 24: there is no second look.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 3 approved them, before the code. The branch was first updated with main `b72afad` (merge commit `e26c751`, no conflict). No implementation code of the task was read: there is none. Of `pero-platform` only what a user of the crate sees was read, `EntryKind`, `Platform` and `current_uid`. The tests were typed from the documents; the prototypes under `target/design3-018/` and `target/dr3-018/` were opened only for the form of their container scripts.

### Files

All eleven are new, in the new target `platform_mode`. No file under `tests/acceptance/` that existed on main was changed, the manifest `tests/acceptance/Cargo.toml` included: Cargo finds the target by its folder, and everything the target uses (`pero-platform`, `tempfile`, the harness) is in the manifest already. No frozen test of another task was changed.

| File | What it holds |
| --- | --- |
| `tests/acceptance/tests/platform_mode/main.rs` | The rules T1 to T12 of the target and the list of modules |
| `tests/acceptance/tests/platform_mode/support.rs` | The conventions of `test-cases.md`: `t` with the short path of T3, `sock`, `file`, `folder`, `link`, `hard`, `pipe`, `mode`, `set`, the guard of a mode, `call`, `threaded`, `rel`, `me`, `as_user_0`, and the comparisons `Ok`, `Mode`, `File`, `Not` and `Io`, which compare the path byte for byte |
| `tests/acceptance/tests/platform_mode/support/swap.rs` | “The swap” and “The swap of case 50”: the round, the swapper, the reader with its judge of every answer, the floors, the rounds by system, the line of a case and the lines of a round that fails |
| `tests/acceptance/tests/platform_mode/interface.rs` | Cases 1 and 2 |
| `tests/acceptance/tests/platform_mode/socket.rs` | Cases 3 to 9 |
| `tests/acceptance/tests/platform_mode/kinds.rs` | Cases 10 to 13 |
| `tests/acceptance/tests/platform_mode/links.rs` | Cases 14 to 20 |
| `tests/acceptance/tests/platform_mode/mode_bits.rs` | Case 21 |
| `tests/acceptance/tests/platform_mode/source.rs` | Cases 22 and 25 |
| `tests/acceptance/tests/platform_mode/swapped.rs` | Cases 23, 24 and 50 |
| `tests/acceptance/tests/platform_mode/relative.rs` | Case 26 |

The eleven files are 2 348 lines, of which 829 are the swap and 401 the other conventions. The specification estimated about 700.

### Tests

27 tests, one for each case of kind A. None is left out. The other 24 cases are not of this step: the unit cases 27 to 33 and 51, the nine by reading, the six commands and the one integration case.

| Case | Test |
| --- | --- |
| 1 | `case_01_the_interface_is_reached_from_the_crate_root_with_its_signature_and_its_six_values` |
| 2 | `case_02_the_texts_and_the_sources_of_the_six_values` |
| 3 | `case_03_a_socket_gets_exactly_the_mode_and_nothing_beside_it_changes` |
| 4 | `case_04_the_bits_above_the_nine_are_cleared` |
| 5 | `case_05_a_socket_file_without_a_listener_is_a_socket` |
| 6 | `case_06_a_listener_goes_on_and_a_new_connection_is_judged_by_the_new_mode` |
| 7 | `case_07_links_and_dots_above_the_last_component_are_resolved_by_the_system` |
| 8 | `case_08_a_folder_that_may_not_be_written_does_not_stop_the_change` |
| 9 | `case_09_a_second_name_of_a_socket_is_the_socket` |
| 10 | `case_10_a_regular_file_is_refused_and_keeps_its_mode` |
| 11 | `case_11_a_folder_is_refused_and_keeps_its_mode` |
| 12 | `case_12_a_named_pipe_that_nothing_has_open_is_refused_at_once` |
| 13 | `case_13_dev_null_is_a_device_and_is_asked_for_the_mode_that_it_has` |
| 14 | `case_14_a_link_at_the_last_component_is_refused_whatever_it_leads_to` |
| 15 | `case_15_a_path_that_ends_in_a_slash_or_a_dot_is_resolved_by_the_system` |
| 16 | `case_16_a_path_that_names_nothing_is_not_found` |
| 17 | `case_17_a_regular_file_where_a_folder_is_expected_is_not_a_directory` |
| 18 | `case_18_a_path_with_a_nul_byte_is_invalid_input_and_the_system_is_not_asked` |
| 19 | `case_19_a_folder_that_may_not_be_searched_refuses_the_call` |
| 20 | `case_20_a_circle_of_links_above_is_the_error_of_the_system_with_its_number` |
| 21 | `case_21_a_mode_beyond_the_nine_bits_is_refused_before_the_system_is_asked` |
| 22 | `case_22_the_source_of_the_function_has_no_unsafe_no_choice_by_system_and_no_libc` |
| 23 | `case_23_a_socket_and_a_link_under_one_name_never_give_the_mode_to_what_the_link_leads_to` |
| 24 | `case_24_a_socket_and_a_file_itself_under_one_name_never_give_the_mode_to_the_file` |
| 25 | `case_25_the_comment_of_open_regular_holds_the_new_third_limit` |
| 26 | `case_26_a_relative_path_is_resolved_from_the_working_directory` |
| 50 | `case_50_a_socket_that_loses_its_only_name_never_gives_the_mode_to_the_file` |

### The names the developer must provide

Two, at the root of `pero-platform`, as section 4 of the specification gives them: the function `set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError>` and the enum `SocketModeError` with its six values `Mode { path, mode }`, `RegularFile { path }`, `NotASocket { path, kind }`, `NoProc { path, source }`, `NoVol { path, source }` and `Io { path, source }`. Until they exist the target does not compile, so `scripts/check.sh` is red on this branch, and that is the state the developer starts from.

`cargo clippy -p pero-acceptance --test platform_mode --locked -- -D warnings` in the worktree ends with the exit code 101, exactly three errors and no warning. All three are `error[E0432]: unresolved imports pero_platform::SocketModeError, pero_platform::set_socket_mode`, at the one line of each file that imports the two names: `tests/acceptance/tests/platform_mode/interface.rs:10:32`, `support.rs:18:32` and `support/swap.rs:64:42`. The last line is `error: could not compile pero-acceptance (test "platform_mode") due to 3 previous errors`. Everything else the target uses is on main already: `pero_platform::{EntryKind, Platform, current_uid}` and `pero_acceptance::wait_for`. `cargo fmt --all -- --check` is clean with the new files.

### What was verified, and how

The tests could not run against the code of the task, so they ran against a stand-in of my own, written from sections 4 and 5 of the specification: a scratch workspace under `target/acc-018/ws/`, never committed, that mirrors the layout of the repository, so that the cases 22 and 25 find `crates/pero-platform/src` two folders up. Its package with the library name `pero_platform` gives back `EntryKind`, `Platform` and `current_uid` of the real crate and adds the function, in a `mode.rs` and a `sys.rs` with the Linux way (R3, R4) and the macOS way (R5), and an `open.rs` with the new comment of section 8. Its acceptance package takes the eleven committed files by path and the real `wait.rs` of the harness. The environment variable `ACC018_FAULT` makes the stand-in faulty in one way at a time. No line of the stand-in is in a committed file. The second and the third container printed the SHA-256 of the eleven test files that they ran, read one after the other (`*.rs`, then `support/*.rs`): `9abb0c1e…890bb895`, which is that of the committed files. The first container built its test program after the last edit of a test file. On the Mac everything below was run again with the test program built from the final files, and the numbers are those of that second pass; the first pass, before the last two edits (the form of one import in `interface.rs` and one sentence of a failing round in `swap.rs`), gave the same cases.

- *Lints.* `cargo clippy --offline --locked --all-targets -- -D warnings` in the scratch workspace, with the `clippy.toml` of this worktree and the lint table of `tests/acceptance/Cargo.toml`, passes on macOS and on Linux, on the same test files. That the linter reads the test files there was checked by asking for more lints once, which gave warnings in them.
- *The correct stand-in on macOS* (macOS 27.3.1, Darwin 27.3.0 on arm64, 12 processors, an ordinary user; `df -Y "$TMPDIR" /tmp` names `apfs` for both): 18 runs, each `27 passed; 0 failed`: 10 alone, about 1.9 seconds each, and 8 as two groups of four at once, 6.2 to 6.4 seconds each. Each wrote the three lines of the swap cases with `2 of 2 rounds passed` and no other line of the target. Summed over the 18: case 23, 3 458 154 calls and 36 229 moves, `0 times not found` in every line; case 24, 2 781 326 calls and 36 163 moves, `0 times not found` in every line; case 50, 1 206 687 calls and 36 213 moves, between 58 and 146 times not found in a line, 1 955 in all. One line, as written: `platform_mode: case 50: 2 of 2 rounds passed; the numbers of the reader: 61031 calls returned, 2014 moves, 38734 times Ok, 22164 times the refusal, 133 times not found`. The first pass was 19 more runs with the same result, and the same zeros in the lines of the cases 23 and 24.
- *The correct stand-in on Linux* (containers of `ubuntu:26.04`, kernel 7.0.12-linuxkit on arm64, 12 processors, Rust 1.101.0, the user `pero` with the id 1001, 1 024 open files): 59 runs in two containers, each `27 passed; 0 failed`: 8 alone on ext4, 8 alone on tmpfs, 2 on the overlay of the container, 20 as five groups of four at once on ext4, 20 the same on tmpfs, and one with a temporary folder of the system whose path has 95 bytes, where T3 takes `/tmp`. In the second container a run alone took 1.8 to 2.1 seconds and one of four at once 3.1 to 3.7; the first did not record the times. All 177 lines of the swap cases say `20 of 20 rounds passed` and end with `0 times not found`. A case is about 400 000 calls a run, 20 000 a round; summed over the 59 runs each case made 23.6 million calls, with 14.8 million moves in case 23, 17.7 million in case 24 and 10.4 million in case 50. No run wrote a line with `did not check` or `did not run`.
- *Linux on two processors,* for finding M: a third container with `--cpuset-cpus 0-1`, the same test program, 23 more runs, each `27 passed; 0 failed`: 3 alone on ext4, 3 alone on tmpfs, 8 as two groups of four at once on ext4, 8 the same on tmpfs, and the long path of T3. A run alone took 2.9 to 3.5 seconds, one of four at once 9.4 to 10.2: a run is 60 rounds, so a round is far below the watchdog of 60 seconds. All 69 lines say `20 of 20 rounds passed` and end with `0 times not found`. The watchdog and the counts of the rounds are those of the specification.
- *The cases 22 and 25 against wrong sources.* Both pass on the stand-in. Case 25 fails on the `open.rs` of this branch as it is today (it names the first line that is missing), on the ten lines when they do not follow one another, when one of them differs, and when a text of the old limit stays. Case 22 fails for `libc::`, `target_os` and `unsafe` in a comment of `mode.rs`, and for `pub mod mode;` in the place of `mod mode;`. The ten lines in `source.rs` were compared by a script with the new text of section 8 and are equal.
- *The seeded faults.* Each row is a run of the whole target. “5 of 5” and “6 of 6” are the runs in which the named cases failed, for the faults that need the swap to hit a moment; the other rows are one run a system. On Linux the six runs are three on ext4 and three on tmpfs.

  | # | Fault of the stand-in | Failed on macOS | Failed on Linux |
  | --- | --- | --- | --- |
  | 1 | The look and the change both by the path, the change without following a link | 24, 50, in 5 of 5; never 23 | 23, 24, 50, in 6 of 6 |
  | 2 | The look and the change both by the path, the change following a link | 23, 24, 50, in 5 of 5 | 23, 24, 50, in 6 of 6 |
  | 3 | macOS: a change by the path when the change by number found nothing | 50, in 5 of 5, by `v` with the mode `0o600` after `Ok`, at a call between 25 and 2 128 | - |
  | 4 | macOS: `AT_SYMLINK_NOFOLLOW` left out of the change by number | **none**, in 5 of 5 | - |
  | 5 | macOS: a second look at the path, and “not found” when the name has gone | **none**, in 5 of 5; the lines of the cases 23 and 24 showed 48 to 79 times not found | - |
  | 6 | Linux: the handle is judged and the path is changed, following a link | - | 23, 24, 50, in 6 of 6 |
  | 7 | Linux: the handle is judged and the path is changed, without following a link | - | 23, 24, 50, in 6 of 6 |
  | 8 | Linux: the handle outlives the call | - | 23, 24, 50, by `Io` with “too many open files” near call 900 |
  | 9 | `Ok` without a change | 3 to 9, 23, 24, 26, and 50 by the watchdog | 3 to 9, 23, 24, 26; not 50 |
  | 10 | The look follows a link at the last component | 14, 23, 26 | 14, 23, 26 |
  | 11 | A link is answered as `Io` with the error of the system for too many links | 14, 23, 26 | 14, 23, 26 |
  | 12 | A regular file is answered as `NotASocket` | 10, 24, 50 | 10, 24, 50 |
  | 13 | A folder is answered as `NotASocket` with another kind | 11, 15 | 11, 15 |
  | 14 | The twelve bits of a mode are accepted | 21 | 21 |
  | 15 | Every mode is accepted | 21 | 21 |
  | 16 | The system is asked before the mode is checked | 21 | 21 |
  | 17 | The three bits above the nine are kept and not cleared | 4 | 4 |
  | 18 | The path of an error is put together again from its components | 15 | 15 |
  | 19 | The path of an error is made absolute | 16, 26 | 16, 26 |
  | 20 | The path is cut at its NUL byte | 18 | 18 |
  | 21 | A NUL byte is answered with a number of the system | 18 | 18 |
  | 22 | The mode is changed by the path before the entry is judged | 10, 11, 12, 14, 15, 24, 26, 50 | 10, 11, 12, 15, 24, 50 |
  | 23 | The entry is opened for reading | 12, by the watchdog of 60 seconds | 12, by the watchdog |

  **Caught: 21 of 23.** On macOS 18 of the 20 that apply there, on Linux 20 of 20. The seven kinds that the main session named are all among them: the look and the change by the path (1, 2), the path after “not found” (3), the flag left out (4), the handle judged and the path changed (6, 7), `Ok` without a change (9), the wrong error for a link, a regular file and a folder (11, 12, 13), and a mode beyond the nine bits (14, 15).

  **The two gaps,** which no acceptance case can close, as the specification says at the end of section 2.6:
  - *Row 4* is held by the unit case 51 alone. The developer must write it so that it fails without the flag.
  - *Row 5* is held by nothing but the bound of the command case 46, `0 times not found` in the lines of the cases 23 and 24 on a Mac with APFS. No frozen case and no unit case fails it.

  And four places where a fault is caught by fewer cases than one might expect:
  - Row 1 on macOS is never seen by case 23: a change without following a link changes the link, and `v` stays. The cases 24 and 50 see it.
  - Row 9 on Linux is not seen by case 50, which reads no socket at the end. The cases 3 to 9, 23, 24 and 26 see it. On macOS case 50 ends by the watchdog, because the answer of E6 never comes from a function that does not change.
  - Row 8 is caught only because 20 000 calls a round are more than the open files a process may have. With a limit above 400 000 it would pass; M6 is a case by reading.
  - Row 22 on Linux is not seen by the cases 14 and 26: the system refuses to change the mode of a link there.

### How to run it again

Everything is under `target/acc-018/` of the task worktree, which git ignores.

- On the Mac: `mac-build.sh` builds the scratch workspace and writes the path of the test program to `out/mac-bin.txt`; `mac-honest.sh` runs the correct stand-in alone and four at once; `run-faults.sh` runs the faults; `source-negative.sh` runs the cases 22 and 25 against wrong sources and puts the three files back. Every test program runs under `perl -e 'alarm shift; exec @ARGV' 600`.
- On Linux, one container a run, with `W` the task worktree:

  ```sh
  docker run --rm --name pero-linux-acc-018-run2 -v "${W}:/src:ro" -v "${W}/target/acc-018:/src/target/acc-018" \
    -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-018:/tgt --tmpfs /t:exec,mode=1777 \
    ubuntu:26.04 timeout 2400 bash /src/target/acc-018/linux-run2.sh run2
  ```

  `linux-run.sh run1` is the first run: the correct stand-in and all faults but row 8. `linux-run2.sh run2` is the lint, more runs of the correct stand-in, the long path of T3 and row 8. `linux-run3.sh run3`, started with `--cpuset-cpus 0-1` in addition, is the run on two processors. No `--cap-add` and no `--privileged`. The scripts hold no command that deletes.
- The output: `out/mac-honest-b.log`, `out/mac-faults-b1.log`, `out/mac-faults-b2.log`, `out/source-negative-b.log` (the second pass; the first is in `mac-honest-a.log`, `mac-faults-1.log`, `mac-faults-2.log` and `source-negative.log`) and `out/real-clippy-2.log` on the Mac, and `out-linux/run1.log`, `run2.log` and `run3.log` of the containers, each with the files of its single runs beside it.

### What was not verified

- Nothing ran against the code of 018, which does not exist yet, and the real target was never linted as a whole: only in the scratch workspace.
- Nothing ran as the user id 0: the branches of the cases 6 and 19 for that user were only read.
- The third branch of T3, where the folder below `/tmp` is too long as well, was only read. The second branch ran once, on Linux.
- No volume of macOS that is not APFS, no x86_64, not the runner of the pull request check, no kernel other than 7.0.12.
- `NoProc`, `NoVol` and `EntryKind::Other` are reached by no acceptance case; case 2 only builds the values and reads their texts. They belong to the unit cases 27 to 33.
- The stand-in is mine, written from the same specification as the tests. It shows that the tests agree with one reading of the specification and that they catch the faults above; it cannot show that the reading is the designer’s.

### For the designer: what the documents leave open

None of these stopped the work, and none is settled here. Where a test needed a decision, it is the smallest one I found.

1. *The lines of a round that fails.* The convention says what they hold and not how they start. Each starts with `platform_mode: case N, a round failed:`, with a comma after the number, so that no such line starts as the line of a case does and “exactly one line that starts with `platform_mode: case 23:`” of case 46 holds in a failing run too. They are, in this order: the numbers; each floor with `reached` or `not reached`; `the swap was not seen` for (a) or (b) at zero; `no socket was met without its name` for (c) at zero in case 50 on macOS; how the swapper ended, with its error (finding L); and one line that says which failure of T11 this is. Below the floors the lines for a count at zero add that the round may have stopped early.
2. *The file `v` after an answer that is not allowed.* The convention reads `v` “after every call, whatever the answer” and ends the reader at an answer that is not allowed. The reader reads `v` first and then ends: the message names the answer, and adds the mode of `v` when that changed as well.
3. *A file `v` whose mode cannot be read* is in no list of T10. It fails the round as a finding against the test support, with the error.
4. *A mode in a message* is written as Rust writes it, `0o600`. The convention says “`M` in octal”.
5. *Case 19 as the user id 0* writes its line and returns. The row expects both the answer and the mode of the socket “for an ordinary user”, so nothing is left to assert.
6. *Case 16 and T2.* The empty path names nothing inside the folder of the test, and the paths of case 26 start at the working directory. T2 says that `/dev/null` is the one path outside the folder that is given to the function. I read T2 as a rule about entries that a call could change, which both keep.
7. *Case 50 on Linux cannot see `Ok` without a change* (row 9 above), by its design: it reads nothing at the end. The other cases see it.
8. *Case 50 on macOS and a function that never gives the answer of E6.* It ends by the watchdog with (c) at zero, which T11 calls a finding. That is right for a faulty function and for a volume where E6 never comes (specification, section 16); the lines say which count is zero, and nothing in them can tell the two apart.
9. *The size.* 2 348 lines against the estimate of about 700 (first table above). The swap, with the texts of T11 and of the findings K and L, is a third of it.
10. *A round that fails when the process has no handle left* (row 8) leaves its temporary folder, because removing a folder needs a handle. Only a faulty function gets there. One such folder is among the leftovers.

### For the developer

- The two names are imported from the crate root, `pero_platform::{SocketModeError, set_socket_mode}`. The tests take the six values apart with one `match` that has no wildcard, so a seventh value, a missing one or another field name does not compile.
- `src/lib.rs` must hold the line `mod mode;` exactly: `pub mod mode;` fails case 22. `src/mode.rs` must not hold the texts `unsafe`, `target_os` and `libc::` anywhere, in a comment or a documentation comment either.
- Case 25 wants the first ten lines of the new comment of section 8 as ten lines one after the other, with the line breaks of the specification. Leave `rustfmt` no reason to wrap them, and remove both old texts.
- The path in every error is the path that was given, byte for byte: a `/` or a `/.` at the end stays (case 15), a relative path stays relative (case 26), the empty path stays empty (case 16). Do not build it again from `components()`.
- A path with a NUL byte is `Io` with the kind `InvalidInput` and **no** number of the system: `raw_os_error()` is `None` (case 18).
- The mode is checked before the system is asked: case 21 gives eleven modes beyond the nine bits, each with a socket, with a path that names nothing and with a link, and expects `Mode` every time, with the path and the mode as they were given.
- The entry is never opened in a way that waits: case 12 ends by the watchdog otherwise.
- A failure of case 23, 24 or 50 that names an answer or a mode is a finding and is not rerun (T11). The message says so, and the lines `platform_mode: case N, a round failed: …` on standard error give the numbers.
- Unit cases that the acceptance cases need beside them: 51 for the flag (row 4); and nothing but case 46 holds row 5, so do not add a second look at the path on macOS. `NoProc`, `NoVol` and `EntryKind::Other` are yours alone.

### Leftovers

Nothing was removed with `rm`, no command of this step deleted anything but what the tests remove themselves, no process was ended with a signal, and `cargo clean` was not run. No container of this step runs or is left: each ran with `--rm` and a time limit inside and ended by itself. No image was built or pulled, and no disk image was made or attached.

- `target/acc-018/` in the task worktree, ignored by git, 294 MB, of which 292 MB are the build output `ws/target`: the scratch workspace, the scripts, `keep/` and `open-old.rs` (copies for the source checks), `out/` and `out-linux/` with the output of the runs, and an empty `tmp/`.
- `target/debug/` and `target/tmp/` in the task worktree, 204 MB: build output of the lint of the real target. `cargo clean` in the worktree would remove both, and with them everything else under `target/`, the folders of this step and of the design among it.
- In the Docker volume `pero-linux-target-018`: the folder `/tgt/acc`, the build output of the scratch workspace on Linux.
- In the Docker volume `pero-linux-ext4`: the folder `/e/acc-018`, and in it **one folder that a test did not remove**, `/e/acc-018/.tmpMJXJNe`, with the two names `p` and `v` of one file of 6 bytes. It is the folder of the round of case 50 that failed under the fault of row 8 (point 10 above). It can only be removed with `rm`, so it stays for the person.
- The temporary folder of the Mac and `/tmp` hold no folder of these runs: none there is newer than the first build of this step.
- `target/design1-018/`, `target/design2-018/`, `target/design3-018/` and the reviewers’ `target/dr1-018/`, `target/dr2-018/` and `target/dr3-018/` are as they were.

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
