Verdict: approved

# Code review 2 of 018-platform-mode-nofollow

Reviewed: the diff `fc98422..34374e3`, which is the developer’s one commit of iteration 2, and the whole change `origin/main...HEAD` at the head `34374e3`. Against: `code-review-1.md`, the section “Development 2” of `notes.md`, `spec.md`, `test-cases.md` and `CLAUDE.md`. Nothing was fixed and no tracked file but this one was written.

## Summary

The one blocking finding of review 1 is closed, and I confirmed it by my own runs under the masks that had failed. The three small findings that the developer took are taken rightly: each new test fails under the fault it is for. No P0, P1 or P2 finding is open and there is no new finding.

The commit changes tests and one comment. Outside a test module it changes three comment lines of `src/mode.rs` and nothing else, so the function is the one that review 1 judged, and that judgement stands.

| # of review 1 | Level | State |
| --- | --- | --- |
| F1 | P2 | **Closed.** `crates/pero-platform/src/sys/proc_fd.rs:63` to `69`: `open_file` sets the mode of `h` and reads it back; the assertion at line 92 is kept |
| F2 | P3 | Taken. `crates/pero-platform/src/mode.rs:64` to `68` names the third cause of E6 and says that nothing was changed |
| F3 | P3 | Taken. `crates/pero-platform/src/sys/macos.rs:392`: a new test that the fault `m_any_error_at_look` fails |
| F4 | P3 | Taken. `crates/pero-platform/src/sys/macos.rs:407`: a new test of both conversions; four faults seeded for it fail it |
| F5 | P3 | Open, as the design decided. Not made worse |
| F6 | P3 | Open, as the design decided: command case 46 is its only holder. Not made worse |

## The findings of review 1

### F1: closed

`open_file` now does `fs::set_permissions(&path, Permissions::from_mode(HANDLE_FILE_MODE))` and asserts the mode that it reads back, and case 27 compares the file of the handle with the same constant after the call. A change of a mode is not touched by the mask, so the test no longer depends on it. The committed test programs, built under the usual mask and run under another:

| Mask | Mac: unit tests of `pero-platform` | Mac: `platform_mode` | Container: unit tests | Container: `platform_mode` |
| --- | --- | --- | --- | --- |
| 022 | 85 passed | 27 passed | 79 passed | 27 passed |
| 002 | 85 passed | 27 passed | 79 passed | 27 passed |
| 027 | 85 passed | 27 passed | 79 passed | 27 passed |
| 077 | 85 passed | 27 passed | 79 passed | 27 passed |
| 000 | 85 passed | 27 passed | 79 passed | 27 passed |

In review 1 the masks 002, 027 and 077 each gave one failure on the Mac, and 002 and 077 in the container. `cargo test --workspace --locked --no-fail-fast` on the Mac now ends with exit 0 and 72 result lines `ok` under the mask 002 and under 077; in review 1 it was 71 and one `FAILED` under 002.

The assertion that F1 asked to keep is alive. A fault seeded for it, `l_also_handle`, gives the mode to the file of the handle as well as to the name below the root; it fails case 27 at that assertion and nowhere else (`left: 384, right: 420`), on the Mac and in the container.

### F2, F3 and F4: taken

- F2. The comment of `SocketModeError::Io` now ends: “On a volume that is not APFS, seen on HFS+, the answer can also come for a socket that still has a name, while another name of it is being replaced or moved. Nothing was changed.” That is E6 with L-4. `src/mode.rs` still holds none of the texts `unsafe`, `target_os` and `libc::` (W2), and the `#[error]` text is untouched.
- F3. `an_error_of_the_change_that_is_not_not_found_is_io` puts a regular file in the place of `<vol_root>/<device>` and expects `Io` with `NotADirectory`. With `m_any_error_at_look` it fails: `a file in the place of the volume gave Err(NoVol(Os { code: 20, kind: NotADirectory, … }))`. The fault survived every test in review 1.
- F4. `a_root_with_a_nul_byte_and_a_mode_that_does_not_fit_are_invalid_input` gives `change_by_number` a root with a NUL byte, and the mode `mode_t::MAX + 1` with the real root and the numbers of a socket, expects `Io` with `InvalidInput` and no number of the system both times, and reads the mode of the socket at the end. Review 1 had a scratch test for F4 and no fault, so I seeded four now. Each fails this test and no other:

  | Fault | What it does | How the test fails |
  | --- | --- | --- |
  | `m_conv_nul_cut` | A path with a NUL byte is cut there and given to the system | `a root with a NUL byte gave Err(NoVol(… NotFound …))` |
  | `m_conv_nul_novol` | A path that is no C string is `NoVol` | `a root with a NUL byte gave Err(NoVol(… InvalidInput …))` |
  | `m_conv_kind_other` | A conversion that fails has another kind | `left: Other, right: InvalidInput` |
  | `m_conv_mode_wraps` | A mode that does not fit loses its upper bits and is given to the system | `a mode that does not fit gave Ok(())` |

### F5 and F6: as they were

Both are left as the design decided, and the code that they are about is unchanged: there is still no second look at the path and no change by the path. Their faults still pass every test (below). Case 46 of the integration tester remains the only holder of F6.

## What the developer found beside the findings: case 51

The developer reports one more dependence on the mask, in unit case 51, which review 1 did not name. It is real, and review 1 missed it: the test asserted that a new symbolic link did not have `0o600` already, and the mode of a new link on macOS is `0o777` without the bits of the mask. It was latent and not red. Only the mask 177 gives a link `0o600`, and that mask takes the search bit from every folder that a test makes: the developer’s run under it failed 32 tests of the crate at their first step, and I did not repeat it. So none of my masks reaches it, and no mask under which the tests can run at all.

The fix, `sys/macos.rs:376`: the mode that is asked for is `0o600`, or `0o640` when the link has `0o600` already. Both differ from the `0o644` of `v` and from the mode that the link starts with, so the two assertions at the end tell the same two things apart as before.

Case 51 still holds what it held. With `AT_SYMLINK_NOFOLLOW` left out (`m_noflag`), in the scratch copy:

| Mask | Without the fault | With the fault |
| --- | --- | --- |
| 022, 002, 027, 077, 000 | All unit tests and all 27 acceptance cases pass | Case 51 fails, `the target of the link got the mode`, `left: 384, right: 420`. No other committed test fails, and all 27 acceptance cases pass |

So it is still the only test that fails without the flag, as its comment says, and under every mask that I ran. The other branch, a link that has `0o600` already, cannot be reached by a mask; I ran it with a scratch test that gives the link that mode with `chmod -h` of the system and then repeats the body of case 51 word for word. It passes without the fault and fails with it, `left: 416` (`0o640`), `right: 420`.

## Other tests of the task and other properties of the process

By reading: every mode that a unit test of this task compares is set by the test first and read back (`set` in `sys/macos.rs`, `open_file` and the socket of case 27 in `sys/proc_fd.rs`), the one mode that cannot be set, that of the link of case 51, is read and never assumed, and the tests of `src/mode.rs` and the two new tests compare no mode that they did not set. The frozen acceptance cases make files with `file(p, bytes, m)` and passed under all five masks.

By running, the committed test programs on both systems, each property alone:

| Property | Mac: unit, `platform_mode` | Container: unit, `platform_mode` |
| --- | --- | --- |
| The five masks | The table of F1 | The table of F1 |
| `TMPDIR` longer than 80 bytes (167 on the Mac, 97 in the container) | 85 passed, 27 passed | 79 passed, 27 passed |
| At most 64 open files | 85 passed, 27 passed | 79 passed, 27 passed |
| One test thread | 85 passed, 27 passed | 79 passed, 27 passed |
| The working directory `/` | 85 passed, 27 passed | 79 passed, 27 passed |
| A working directory eight folders deep in the scratch folder | 85 passed, 27 passed | not run |

With the long `TMPDIR` the acceptance cases took their folders in `/tmp`, as T3 says; in the container that is the overlay, so this is also one run of the target on overlayfs. Nothing was left in the long folder. I found no test of the task that depends on the mask or on another of these properties.

## The whole change

`origin/main...HEAD` stands as review 1 judged it.

- The commit touches `src/mode.rs`, `src/sys/macos.rs`, `src/sys/proc_fd.rs` and `notes.md`. In `mode.rs` it is the three comment lines of F2; in the other two every changed line lies inside `mod tests` (from line 256 and from line 43). `src/sys/linux.rs`, `src/sys/mod.rs`, `src/open.rs` and `src/lib.rs` are as in review 1; the container printed the same SHA-256 for `sys/linux.rs` and `sys/mod.rs` as then.
- So the reading of the cases 34 to 42, the judgement of the `// SAFETY:` comment and of the window between the look and the change, and what holds `NoProc` and `NoVol` are unchanged.
- The freeze holds: `git diff --stat ce6e17d HEAD -- tests/acceptance Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml docs` prints nothing.
- The new tests wait for nothing, use no network and work in temporary folders of their own. No new `allow`, no new dependency, no `unsafe` beyond the one block.
- “Development 2” of `notes.md` agrees with what I measured: 85 on the Mac, 79 in the container, under each mask.

## Seeded faults

In a new scratch copy of the crate as it is at `34374e3`, `target/cr2-018/ws/`, with the switches of review 1 put in again and five new ones. The worktree’s files were never changed. Without a fault the copy passes as the committed code does, 3 runs on the Mac and 1 in the container.

Of the six faults that survived in review 1:

| Fault | Now |
| --- | --- |
| `m_any_error_at_look` | **Caught**, by the new test of F3 |
| `m_second_look_notfound` | Survives, 3 runs: the lines of the cases 23 and 24 show 48 to 70 times not found. Command case 46 (F6) |
| `m_fallback_path_novol` | Survives (F5) |
| `l_fallback_path_noproc` | Survives, in the container (F5) |
| `m_second_look_refuses` | Survives. No answer differs; reading, case 36 |
| `m_no_eintr_retry` | Survives. No test can interrupt the call; reading, case 36 |

New in this review: `m_conv_nul_cut`, `m_conv_nul_novol`, `m_conv_kind_other` and `m_conv_mode_wraps` are caught by the new test of F4, and `l_also_handle` by case 27.

The faults that were caught in review 1 are caught by the same tests as then. Run again on the Mac, once each: `m_look_follows` (A 14, 23, 26), `m_swapped_numbers` (A 3 to 9, 23, 24, 26, 50), `m_second_look_numbers` (A 24, 50), `m_fallback_path` (A 50), `m_ok_on_notfound` (A 50, by the watchdog), `m_swap_at` (unit 32, 33; A 50), `m_never_novol` (unit 33), `m_noflag` (unit 51), `l_noproc_all` and `l_noproc_only_notfound` (unit 29), `l_noproc_never` (unit 28, 29), `b_twelve_bits` (the unit test of B1; A 21), `b_swap_noproc_novol` and `b_named_as_io` (unit 30). In the container: `l_change_by_path` (A 23, 24, 50, `the file v has the mode 0o600 after the answer Ok(())` at call 13 to 65), `l_noproc_all`, `b_named_as_io`. Not run again: `l_no_nofollow`, `l_kind_of_path`, `l_second_look_notfound` and `l_leak`; their holders are frozen cases and `sys/linux.rs` is unchanged.

In all: 30 faults, 25 caught, 5 survive, and the 5 are those of F5, F6 and the two that cannot be tested.

## What I ran

On the Mac: macOS 27.3.1, arm64, an ordinary user, the mask 022, `/tmp` and `TMPDIR` on APFS. Logs in `target/cr2-018/logs/`.

| Command | Result |
| --- | --- |
| `scripts/check.sh`, limit 30 minutes | Exit 0, `==> all checks passed`, 72 result lines `ok`, none failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning |
| The unit tests of `pero-platform` and the target `platform_mode`, under the five masks and the five other properties | 85 passed and 27 passed, ten times |
| `cargo test --workspace --locked --no-fail-fast` under the masks 002 and 077 | Exit 0 and 72 result lines `ok`, both times |
| The scratch copy with each fault | The section above |

The target `platform_mode` ran 13 times on the committed code on the Mac. Every swap line says `2 of 2 rounds passed`; the lines of the cases 23 and 24 end with `0 times not found` in all 13 runs, and the line of case 50 shows 117 to 153. In the check: case 23 with 240 326 calls, 5 283 times Ok, 235 043 times the refusal; case 24 with 177 621, 26 004 and 151 617; case 50 with 62 615, 39 624, 22 869 and 122 times not found.

In the Linux container: one run, `pero-linux-cr2-018-run1`, `docker run --rm`, `ubuntu:26.04`, kernel 7.0.12-linuxkit on aarch64, 12 processors, Rust 1.101.0, the user `pero` (1001), 1 024 open files, the mask 022. The worktree read-only at `/src`, `target/cr2-018` writable below it, the builds in `/tgt/cr2`. No `--privileged`, no `--cap-add`, no host network. Script `target/cr2-018/linux-run1.sh`, output `target/cr2-018/out-linux/run1.log`. The SHA-256 that it printed for `mode.rs` (`36fed893…7f35fa0`), `sys/macos.rs` (`a94b182f…6483323`) and `sys/proc_fd.rs` (`a5451ea5…92921a5`) are those of the developer’s report.

| Temporary folder | `cargo test -p pero-platform --locked` | `platform_mode`, 3 runs |
| --- | --- | --- |
| ext4, `/e/cr2-018` | 79 passed, 0 failed | Each 27 passed, 0 failed |
| tmpfs, `/t` | 79 passed, 0 failed | Each 27 passed, 0 failed |

All 18 swap lines of these runs say `20 of 20 rounds passed`, `400000 calls returned` and `0 times not found`. Times Ok and times the refusal:

| Place and run | Case 23 | Case 24 | Case 50 |
| --- | --- | --- | --- |
| ext4, 1 | 199 607; 200 393 | 184 668; 215 332 | 151 619; 248 381 |
| ext4, 2 | 197 473; 202 527 | 180 185; 219 815 | 160 543; 239 457 |
| ext4, 3 | 197 311; 202 689 | 184 403; 215 597 | 152 255; 247 745 |
| tmpfs, 1 | 221 431; 178 569 | 240 103; 159 897 | 139 280; 260 720 |
| tmpfs, 2 | 215 100; 184 900 | 235 486; 164 514 | 133 220; 266 780 |
| tmpfs, 3 | 215 694; 184 306 | 245 471; 154 529 | 132 487; 267 513 |

The nine runs under the masks and the other properties add 27 swap lines, each `20 of 20 rounds passed` and `0 times not found`.

No swap case of the committed code failed on either system, and no test was rerun to make it pass.

## What I did not run

- The user id 0, on either system; a second user.
- x86_64 for real: the lint for that target on the Mac, and aarch64 in the container.
- A volume of macOS that is not APFS; another macOS; another kernel.
- The command cases 46 (20 runs) and 47 (four copies at once), which are the integration tester’s.
- `scripts/check.sh` on Linux.
- The two new tests on Linux: they are tests of `sys/macos.rs` and are not compiled there.
- The four faults of `sys/linux.rs` named above, and every fault with the temporary folder on ext4.

## Leftovers

Nothing was removed with `rm`, no deletion ran in a script, `cargo clean` was not run, no process was sent a signal, no image was built or pulled and no disk image was made. The container ran with `--rm` and ended by itself; `docker ps -a --filter name=pero-linux-cr2-018` is empty. `target/cr1-018/` was read and not changed, and nothing was built there.

- `target/cr2-018/` in the worktree, ignored by git, about 440 MB: the scripts, `logs/`, `out/` (the patches of the fault switches, and two empty folder trees of the runs with a long `TMPDIR` and a deep working directory), `base/`, `out-linux/`, and `ws/`, the scratch workspace **with the seeded faults and one scratch test**, with the `.orig` and `.rej` files that `patch` wrote and its build output (437 MB). Nobody should use what is built there. `cargo clean` in the worktree removes it.
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` of the worktree grew by ordinary builds.
- In the Docker volume `pero-linux-target-018`: `/tgt/cr2/real`, the build of the committed code, and `/tgt/cr2/ws`, the build **with the seeded faults**, beside the two folders of review 1.
- In the Docker volume `pero-linux-ext4`: the folder `/e/cr2-018`, empty, beside the empty `/e/cr1-018`.
- No temporary folder is left on the Mac, in `/private/tmp` or in `TMPDIR`.

## For the main session and the person

- The branch is one commit behind `origin/main` (the merge of 233). That commit touches no file of `pero-platform` and no file of this task’s tests; both sides add a section to `docs/open-questions.md`. Everything above ran on the branch as it is, without that commit. The update is the publishing session’s.
- Nothing new for the person. PM3, PM13 and PM14 stand as the design left them.
