Verdict: approved

# Integration 2 of 028-platform-link-walk

## What was tested

The local branch `task/028-platform-link-walk`, after this session merged `origin/main` `5390cdd` (030-contracts-reload-open-points) into code review 2 (`c6a1cd3`). `git fetch origin` and then `git merge origin/main` merged cleanly; the merge commit is `b1a320e`, and every run below is of that commit. Only `docs/open-questions.md` needed an automatic merge. Main brought no line under `crates/pero-platform/` and no file under `tests/acceptance/tests/platform_walk/`. Since integration 1 (`3897ce2`), `crates/pero-platform` changed only in development 2 (`b530a5c`): `src/sys/mod.rs` (+33 −2) and `src/walk.rs` (+87), both inside `mod tests`. Nothing was pushed. No GitHub workflow was started, rerun or cancelled.

## Result

No finding. On the Mac (macOS 27.3.1, APFS) and on Linux (ext4 mounted at two places), every test of this task passed:

- the unit tests of `pero-platform`: 115 on the Mac, 112 on Linux;
- the three tests that development 2 touched;
- `platform_walk`: 24.

No swap case or premise case failed or named an answer. Every count of "no answer" was 0. `scripts/check.sh` and the whole workspace on Linux are green. `platform_open` case 15 (task 035) passed here on both systems.

## Steps and numbers

| Step | System | Result |
| --- | --- | --- |
| `ls -d ~/.pero` | Mac | Does not exist, at the start and at the end |
| `df -h /System/Volumes/Data` | Mac | 107 GiB free at the start; 103 and 96 GiB before the two container runs |
| `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and first | Mac | 1 passed |
| `scripts/check.sh`, whole, once | Mac | See "The check on the Mac" below |
| Case 72: unit tests and `platform_walk` on ext4 | Linux | See "Linux" below |
| `cargo test --workspace --locked --offline --no-fail-fast` | Linux | See "Linux" below |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Mac | Exit 0; no warning and no error line |
| Freeze: `git diff --exit-code eaad36b66cd6225a7aefaca0b6dea804bc50e8aa HEAD -- tests/acceptance/tests/platform_walk/` | — | Exit 0 |
| `git diff --name-only origin/main HEAD -- tests/acceptance/` | — | Exactly the ten files of `tests/acceptance/tests/platform_walk/` |
| `git diff --stat origin/main HEAD` outside `tasks/` | — | `crates/pero-platform/src/{lib.rs,open.rs,walk.rs,sys/mod.rs,sys/linux.rs,sys/macos.rs}` and `docs/open-questions.md`. These are the files of section 9 of the specification; no manifest or lock file |
| `grep -c -e --no-fail-fast scripts/check.sh` | — | 1 |

### The check on the Mac

macOS 27.3.1, build 26C91, 12 processors.

`scripts/check.sh` exits 0 with `==> all checks passed`: 82 lines start with `test result: `, 4065 passed, 0 failed, 0 ignored.

| Target | Result line |
| --- | --- |
| `pero-platform` (unit) | `test result: ok. 115 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.62s` |
| `platform_walk` | `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 111.37s` |
| `platform_open` | 31 passed |
| `config_links` | 20 passed |
| `config_open` | 31 passed |

The tests that iteration 2 is about, as printed:

```text
test sys::tests::case_53_a_hold_gives_what_the_handle_says_and_a_held_number_does_not_come_back ... ok
test sys::tests::a_text_that_does_not_come_is_not_asked_of_the_same_handle_again ... ok
test walk::tests::a_handle_that_gives_no_text_after_its_name_was_replaced_is_never_asked_again ... ok
test links::case_15_a_link_to_a_regular_file_is_followed_or_refused ... ok
```

The lines of `platform_walk` and of the unit cases 85 to 88, word for word. The folder of a round is left out because it is a path of this machine:

```text
platform_walk: case 13 did not run: PERO_TEST_FOREIGN_LINKS names no folder with links of another user
platform_walk: case 14 did not run: PERO_TEST_NOSYMFOLLOW names no folder on a mount with nosymfollow
platform_walk: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round <the temporary folder of the user>/.tmpSr8m6B
platform_walk: case 10 did not check: a walked path that is not UTF-8
platform_walk: case 20: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 60947 moves, 50132 times the mode 0600, the size 2 and the bytes r1, 49868 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 59404 moves, 50117 times Bytes(x), 49883 times Bytes(y)
platform_walk: case 22: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 78081 moves, 50067 times Bytes(r1a), 49933 times Bytes(r2b)
platform_walk: case 25: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 100983 moves, 50060 times Bytes(sa), 49940 times Bytes(sb)
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 102291 moves, 49982 times Bytes(r1a), 50018 times Bytes(r2b), 0 times Changed
platform_walk: case 23: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 93657 moves, 49933 times Bytes(r1a), 50054 times Bytes(r2b), 13 times Changed
platform_walk: case 26: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 21694 moves, 49127 times Bytes(file), 50873 times Bytes(two)
platform_walk: case 27: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 16460 moves, 50284 times Bytes(r1), 49716 times Bytes(r2)
platform_walk: case 28: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 37448 moves, 49611 times an Ok with is_folder() whose path() is <c>/r1/app, 50389 times an Ok with is_folder() whose path() is <c>/r2/app
pero-platform: system macos, version 27.3.1, build 26C91, 12 processors
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 11092 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 50161 moves, 199956 times the text a, 200044 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 48801 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 200201 times the file x, 199799 times the file yy, 0 times no answer, at most 0 in a row
```

The 13 `Changed` of case 23 are allowed: T5 allows `Changed` in the cases 23 and 24.

### Linux

One run, `docker run --rm --name pero-linux-it2-028-main`, image `ubuntu:26.04`:

- The kernel was 7.0.12-linuxkit, with 12 processors and Rust 1.101.0.
- Mounts: the volume `pero-linux-cargo` at `/cargo`, and `pero-linux-ext4` given twice, at `/e` and `/e2`. `/proc/self/mountinfo` shows both with the device `254:1`, the root `/docker/volumes/pero-linux-ext4/_data` and the type ext4.
- Also mounted: `pero-linux-target-137` at `/tgt`, `--tmpfs /t:exec,mode=1777`, and the worktree read-only at `/src`.
- No privilege, no `--cap-add`, no `--security-opt`, the default network, and no `mount` or `unshare` inside.
- The root of the container installed `ca-certificates build-essential git curl tzdata python3` and made the users. Every test ran as `pero` (id 1001) under `timeout`, with `TMPDIR=/e/it2-028`.
- The build went into `/tgt/u028/t`, after `cargo clean -p pero-platform -p pero-acceptance -p pero-dashboard` there.
- No mount had `nosymfollow`, and `PERO_TEST_NOSYMFOLLOW` and `PERO_TEST_FOREIGN_LINKS` were not set.
- The dashboard pages came from the Mac check of this session.

Then `-clean` ran `cargo clean` with `CARGO_TARGET_DIR=/tgt/u028/t`.

| Command | Result line |
| --- | --- |
| Unit tests of `pero-platform` (case 72) | `test result: ok. 112 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.29s` |
| `platform_walk` (case 72) | `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 53.78s` |
| `cargo test --workspace --locked --offline --no-fail-fast` | Exit 0. 82 lines start with `test result: `: 4062 passed, 0 failed. The unit tests of `pero-platform` 112, `platform_walk` 24, `platform_open` 31, `config_links` 20, `config_open` 31 |

Linux runs 112 unit tests where the Mac runs 115, because some unit tests exist on one system only. In each of the two Linux runs of the unit tests, case 53 and the two new tests were `ok`.

The workspace count is 3 lower than the Mac's (4062 against 4065). That is the same difference in the unit tests of `pero-platform`.

The lines of case 72, word for word, from the separate runs of the unit tests and of `platform_walk`:

```text
pero-platform: unit case 54 did not see a mount with nosymfollow: PERO_TEST_NOSYMFOLLOW is not set
pero-platform: system linux, version 7.0.12-linuxkit, build -, 12 processors
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 63253 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 244016 moves, 201727 times the text a, 198273 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 34158 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 196704 times the file x, 203296 times the file yy, 0 times no answer, at most 0 in a row
platform_walk: case 13 did not run: PERO_TEST_FOREIGN_LINKS names no folder with links of another user
platform_walk: case 14 did not run: PERO_TEST_NOSYMFOLLOW names no folder on a mount with nosymfollow
platform_walk: case 9 did not run: this system has no symbolic link that may not be read
platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/it2-028/.tmpZ5GzTh; its mount /e, type ext4, source /dev/vda1, options rw,relatime
platform_walk: case 23 did not run: the volume of the temporary folder tells case apart
platform_walk: case 11 did not run: this system makes no symbolic link with an empty text
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 859713 moves, 200479 times the mode 0600, the size 2 and the bytes r1, 199521 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 813526 moves, 200607 times Bytes(x), 199393 times Bytes(y)
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1243033 moves, 200626 times Bytes(r1a), 199374 times Bytes(r2b)
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1499431 moves, 199693 times Bytes(sa), 200307 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 89096 moves, 109871 times Bytes(file), 290129 times Bytes(two)
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 133102 moves, 199967 times Bytes(r1), 200033 times Bytes(r2)
platform_walk: case 24: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1656118 moves, 204126 times Bytes(r1a), 195874 times Bytes(r2b), 0 times Changed
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 672979 moves, 199233 times an Ok with is_folder() whose path() is <c>/r1/app, 200767 times an Ok with is_folder() whose path() is <c>/r2/app
```

Case 72 holds:

- Case 24 ran, 20 of 20 rounds, with 0 `Changed`.
- The "did not run" lines name 9, 11, 13, 14 and 23 and nothing else.
- The system line names ext4.

The whole-workspace run repeated both targets. `platform_walk` printed the same "did not run" lines there, with case 24 at 20 of 20, 1657661 moves and 0 `Changed`. Every swap case was again 20 of 20. Every premise line was again 4 of 4 rounds where it has rounds, with 0 times no answer.

## What bears on the failed macOS run, and what does not

The run that failed was run 53032967790 of `check-macos`, on macOS 26.7.3. It failed at the last line of unit case 53, which asked a kept handle for its text a second time and got `InvalidInput`.

**What these runs show.**
- Case 53 in its new form, and the two new tests, pass on macOS 27 and on Linux.
- The whole workspace stays green with them.
- On both systems the kept handle still gives its text: premise 3 counts 0 times no answer for its text. So here case 53 takes the arm "the text `x`". The arm "no answer", which macOS 26 needs, is not taken on any machine here.
- That arm is held only by code review 2's stand-in, which was run in its scratch copy, not here. These runs neither confirm nor refute that case 53 now passes on macOS 26.

**The margin.** The failed run showed at most 14 holds in a row without an answer, against the bound of 16 (premise 2). Here every count of "no answer" is 0, because neither system refuses the text of a held link. These runs therefore say nothing about how long such runs get on macOS 26, nor whether a run there reaches 16. Code review 2, point 4, says what a 16 would mean.

**`platform_open` case 15 (task 035).** It failed on macOS 26 and passed here on both systems (`platform_open` 31 passed on the Mac and on Linux). This is merged code of another task and does not count against 028.

## What was not run

- macOS 26, and every macOS other than 27.3.1: no machine of the loop runs one. The next `check-macos` run on the pushed branch belongs to the publish session. Code review 2, point 5, lists what that run must print: on macOS 26, `case_53 … ok`, both new tests `ok`, `115 passed; 0 failed` for `pero-platform`, `24 passed` for `platform_walk`, and premise runs of at most 15.
- A mount with `nosymfollow`: acceptance case 14 and the real mount of unit case 54b ran nowhere. The board row "`nosymfollow` was never met on a real mount (028 T7)" stays open.
- Acceptance case 13 with a second user, on either system this round. It ran on Linux in integration 1, and no file it touches has changed since.
- The ten repeated runs of `platform_walk` and the tmpfs runs of integration 1. Development 2 changed unit tests only, and `platform_walk` ran twice on Linux and once on the Mac.
- `cargo doc`: no product line or documentation comment changed since integration 1.

## Said plainly

- The container printed `fatal: not a git repository` where its script asked for the head commit: the `.git` file of the worktree names a path of the host. The tested commit is `b1a320e`, the worktree mounted read-only.
- The Linux container ran in the background while the Mac check finished and clippy ran, so at most two test programs ran at once. No other container was running when mine started.
- Each container run is one call that makes several test runs. The scripts write them out line by line without a loop. They are `target/it2-028/linux/` in the worktree, not tracked.
- No command was refused. No test was rerun.

## Leftovers

Nothing in the source tree. None of this is tracked by git.

- `target/it2-028/` in the worktree, holding the container scripts and every output. Only `rm` removes it. `target/it1-028/` of integration 1 is still there.
- An empty folder `it2-028` on the volume `pero-linux-ext4`, and the empty folder `it1-028` from integration 1.
- The folder `u028` on `pero-linux-target-137`, now empty. `cargo clean` with `CARGO_TARGET_DIR=/tgt/u028/t` printed `Removed 2225 files, 6.6GiB total`, and `du` gave 6.6G before.
- No container, no new volume and no new image is left.
