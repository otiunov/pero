Verdict: approved

# 026-platform-open-swap-answer: code review 1

Reviewed: the local diff `git diff main...HEAD` at the head bfadf3d, standing on main 18f3b9d (main and origin/main are the same commit). Two parts: the change of the frozen tests (7cb68e3, by the acceptance test author) and the development (bfadf3d). Everything below was established in this session, with scripts of my own under `target/cr1-026/`; the reports of the earlier sessions and their scripts were not used as evidence.

No P0, P1 or P2 finding is open. Three P3 findings go to the backlog. None of them is for the developer: each is a text of the specification or of the test cases, which the developer applied as written.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. `tasks/026-platform-open-swap-answer/spec.md:1024-1038` (section 9.3), with P2 (`spec.md:614`) and case 56 (`test-cases.md:90`). For the specification, not for the developer.** The table has no row for a run that is green while its lines are not those of P2: a line of a case that is missing or does not say `20 of 20 rounds passed`, no line of the system or more than one, or a line of the system whose mount is `not read:` or `not found`, which leaves the fourth row and the first row of 3.6 unanswered. Seven seeded forms of the support end exactly there (see “Wrong forms of the test support”), so the lines are the only thing that holds S6, S8, S11 and S12 in the one Linux run. Until a row is written I read it so: such a run is a failed case 56, and `CLAUDE.md` (“A failed integration test is a P0 or P1 finding”) applies; a mount that is `not read:` is allowed by case 56 and holds nothing.
2. **P3. `crates/pero-platform/src/open.rs:152` against `:176` and `:180`; specification section 5, F2. For the specification (the text of section 5), not for the developer, who had to apply it character for character.** One comment has two words for one thing: the first paragraph and `LastLink` (`:18`, `:20`, `:26`) say “last component”, the third limit says “last part”. The same pair stands in the specification of 135 (L1 to L3 against K5). The meaning is not in doubt.
3. **P3. `tasks/026-platform-open-swap-answer/test-cases.md:69`, `:70`, `:75` (cases 46, 47, 60). For the designer.** Three sentences of the reading cases are stricter than the texts the same design wrote. Case 46 says “line 165 says `Three limits:`”: 165 is the line of main, at the head it is line 167. Case 47 says no added line holds `cfg(target_os` or `unsafe`: the header that section 6.1 writes into `tests/acceptance/tests/platform_open/main.rs:37-38` holds both words, in prose. Case 60 says no other added line names a path outside a temporary folder: the cases 58 and 59 name `/t/p`, `/tmp/.tmpAbCdEf` and `/mnt/work/.tmpAbCdEf` as built texts and open none of them. I read each case by its meaning, and by that each holds.

Remarks without a level:

- `notes.md:448` (Development 1) counts 61 test results in the check; the output has 64 result lines (as `notes.md:378` says). The sum, 2 869 passed and 0 failed, is right.
- The known backlog of the design reviews was met again and is not made worse by the code as written: a judge that passes the index of (b) survives every test (the index is held by reading, case 49), and a choice of “the last matching line” survives case 59. Both are as the reviews judged them.

## 1. The texts (developer, bfadf3d)

`target/cr1-026/texts.py` reads the fenced blocks of the sections 5, 8.1 and 8.2 of the specification (4, 26 and 37 blocks), applies them forward to the three files as they are in main, and compares with the head. 196 checks, 0 failures (`texts.txt`):

- Every old text stands exactly once in its file at main, and no new text stands there. main with the texts applied is the head, byte for byte, for `crates/pero-platform/src/open.rs`, `tasks/135-config-secrets-open/spec.md` and `tasks/135-config-secrets-open/test-cases.md`. So every pair is applied once and as written, and nothing else in the three files changed (F1, F2, M1, M2).
- Every new text stands exactly once at the head. The two pointer paragraphs stand at line 5 of their files between empty lines; the point of 8.1 (i) follows the point that (m) changed; the row 44 follows the row 43.
- `open.rs`: with the comment lines taken out the file is byte-identical to main; 15 added and 3 removed lines, each beginning with `///`, inside the documentation comment of `open_regular`; the longest added line has 94 characters; no added line holds `unsafe`, `target_os` or `libc::`.
- The old claim: “never affected”, “never touched”, “not affected”, “is affected”, “named at the open”, “never a grant”, “the next call is right”, “unaffected” and “untouched” stand nowhere outside the marks “(Text of 026: …)” in the three files (13 marks in the specification of 135, 4 in its test cases).
- The comment as it stands (`open.rs:147-184`) reads as one text. The second paragraph ends by pointing to the third limit, the list says `Three limits:` and has three points, and nothing in it is more than the code does: nothing is handed out with `NotRegular`; after a failed open the one question only chooses the error, so “an `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name there” are the three ends the code has; “it reports the file that the system opened” is what `look` does. What is read from the sources is marked as not seen. The one flaw is the pair of words of finding 2.
- `cargo doc -p pero-platform --no-deps --locked` with `RUSTDOCFLAGS="-D warnings"`: exit 0 and no warning, once in the worktree's `target/` and once from nothing in a build folder of my own. The page of `open_regular` holds `Three limits`, the link to `EntryKind::Folder` resolves, and “never affected” is gone.

## 2. The test change against section 6 (frozen, 7cb68e3)

- main with `frozen-change.diff` applied (by `patch`, into `target/cr1-026/frozen/`) is the head for the three files, by `cmp`; `git apply --check -R` of the diff against the head exits 0; `git diff --exit-code 7cb68e3 HEAD -- tests/acceptance/` prints nothing. Numbers: `main.rs` 15/7, `support/swap.rs` 205/20, `swapped.rs` 220/11.
- `target/cr1-026/section6.py`: every literal old block of section 6 stands once at main and not at the head, every literal new block the other way round. The removed lines of `swap.rs` are the changes swap-1, 2, 4, 5, 7, 8, 9, 11, 12, 13 and nothing else; `Round`, its report, the swapper and the reader are unchanged.
- The 440 added lines, read as code:
  - **The third answer is as narrow as the design says.** `folder_on_linux` (`swapped.rs:38-49`) returns `None` at once unless `Platform::current()` is `Linux`, and then `Some(index)` only for `NotRegular` with `EntryKind::Folder` and a path that `same_path` takes for the name. Its only callers are the judges of case 24 (`:86`) and case 25 (`:131`), each as the last branch and with the index 2, and `FOLDER_ON_LINUX` is the third text of both plans. The judges of case 43 (`:172-188`) and case 44 (`:222-230`) have no such branch; case 44 has two answers and no error. The seeded faults below show each of the four limits fail a test, except the absence of the branch in case 44, which only reading can hold.
  - **Each changed or new case can fail.** 24 and 25: by a wrong `Ok`, another kind, another path, an `Io`, and on macOS by (c) itself. 43: by the file behind the link and by `Folder`. 44: by `Folder`, by an `Io`, by values or bytes of the other file. 58: by five wrong judges. 59: by a wrong choice of the mount.
  - **Nothing is unbounded and nothing can hang.** `rounds` (`swap.rs:328-340`) is a loop of 20 or 2; each round waits with its own `wait_for` (60 s); `Passed::drop` (`:299-324`) and `write_the_system` (`:347-358`) have no `unwrap`, `expect` or `panic!` and ignore an error of the write; `mount_of` is one pass over the text; the flag is one `AtomicBool::swap`. `write_the_system` runs before `other.put(&name)` (`:593-595`), so it cannot disturb a round.
  - **What can fail a test without the function being at fault** is what could before: the setup of a round (a link, a hard link, `mkfifo`), the swapper, the 60 s watchdog. The change adds 19 repetitions of each on Linux and no new kind. Case 44 alternates `y` and `x` under the name, so a rename never meets two links of one file, which would do nothing and leave `next` in place.
  - The reads outside the temporary folder (`/proc/sys/kernel/osrelease`, `/proc/self/mountinfo`, `canonicalize` of the folder) are those that D11 and S12 allow; they are made with `std`, change nothing and decide no verdict.
- Rules: no `cfg(target_os)` attribute outside `pero-platform` (the hits are prose and strings); no `unsafe` added; no printing macro in the target (the writes are `io::stderr().write_all`); no sleep, no reading of the time, no new dependency; no manifest, no line of `Cargo.lock`, no `*.toml`, nothing under `.github/`, `scripts/` or `.claude/`, and not `CLAUDE.md` changed. The changed files are exactly those of W1. `draft-136.md` and every other file of the folder of 135 are unchanged. No commit of the branch has a `Co-Authored-By` line.

## 3. Seeded faults

All in a scratch workspace, `target/cr1-026/ws/`: a stand-in crate named `pero_platform` (the `open.rs` of the head with `target/cr1-026/seed.rs` appended, and a `Platform` whose answer the variable `CR026_PLATFORM` sets), and two test targets: the frozen files of the head read in place, and a scratch copy for the wrong forms of the support. Nothing in the worktree was edited. No fault touches a process id, a signal or a target of a signal. Filter `swapped::` (the cases 24, 25, 43, 44, 58, 59); every run under an alarm of 300 s; one run each. “Staged system” means: the stand-in opens the folder that holds the path on one call in a thousand, as Linux is believed to do, either for a followed link only or for every call.

Control: with the real function the six tests pass on both branches. On the Linux branch: four lines with `20 of 20 rounds passed`, (c) 0 times, exactly one line of the system (its two reads fail on macOS and stand as `not read: No such file or directory (os error 2)`); 30 to 45 s.

### Wrong shapes of `open_regular`

| Shape | macOS branch | Linux branch |
| --- | --- | --- |
| The system staged for a followed link, function correct | 24, 25 fail by `Folder`; 43, 44 pass | all pass; (c) 386 and 378 times |
| The system staged for every call, function correct | 24, 25, 43, 44 fail | 24, 25 pass ((c) 396, 404); **43 and 44 fail** by `Folder` |
| `Folder` for a regular file, always | 24, 25, 44 fail at call 1, 43 at call 4 | 43 fails at call 117, 44 at call 1; 24 and 25 fail **only by the watchdog** (60 s), since (a) and (b) never come |
| `Folder` for a regular file, one call in 1 000 | 24, 25, 43, 44 fail | 24, 25 pass ((c) 417, 175); 43 and 44 fail |
| `Folder` for a regular file, one in 1 000, only for a link that is followed | 24, 25 fail; 43, 44 pass | **survives**: all pass, (c) 386 and 191 times |
| The same, one in 100 | not run | **survives**: all pass, (c) 4 020 and 2 013 times of 400 000 calls |
| A wrong path in an error (a `/` appended) | 25, 43 fail; 24, 44 pass (no error arises there) | the same |
| The same with the system staged for a followed link | 24, 25, 43 fail (`Folder` with `t/p/` is not (c)) | the same |
| `Folder` with the path of `t`, system staged | 24, 25 fail | 24, 25 fail |
| Another kind where the system gave a folder, system staged | 24, 25 fail | 24, 25 fail |
| Follows the last link when told to refuse | 43 fails at call 1 (`Ok` of `x`) | the same |
| The values of another file (a second look at the path) | 24, 25, 43, 44 fail (calls 4 to 201) | the same (calls 3 to 178) |
| The bytes of another file | 24, 25, 43, 44 fail | the same |
| Hands out a folder as `Ok`, system staged | 24, 25 fail (`Ok` with the mode 0755) | the same |
| `Io` with `NotFound`, one call in 1 000 | 24, 25, 43, 44 fail | the same |

Survivors, and the statement behind each:

- **A function that answers `Folder` now and then for a link that is followed passes every test on the Linux branch**, at one call in 1 000 and at one in 100. This is the price of S1 and S2 and is stated in 6.4 and P4: (c) has no cap in a test, and only the count in the line of a case shows it (4 020 of 400 000 in the run above, ten times the bound of P4). On macOS the same shape fails the cases 24 and 25. Not a finding: the design chose it knowingly.
- A function that always answers `Folder` fails the cases 24 and 25 on the Linux branch only after 60 s, by the watchdog, and names no answer there; it is caught by an answer in the cases 43 and 44 (and by the other tests of the target). Not a finding.
- One run of my own was wrong and is not in the table: a first form of the seed “only for a link” asked the path before the open, and with `Refuse` that question raced with the swapper, so case 43 got a `Folder` at call 44 969 in round 5 (`out/f-folder-for-file-1000-links-linux`). It was the seed and not the function: the corrected seed acts only on a call that follows. The run showed S8 by the way: the line of the case came with `4 of 20 rounds passed` while round 5 failed.

### Wrong forms of the test support

| Form | Result |
| --- | --- |
| The judge takes any kind for `Folder` | case 58 fails on the Linux branch (“a named pipe”); passes on macOS, where the branch is not reached |
| The judge takes any path | case 58 fails on the Linux branch (“a folder with the path /t”) |
| The judge compares the path with `==` of `Path` | case 58 fails on the Linux branch (“a folder with the path /t/p/”) |
| The judge takes a folder above `t/p` | case 58 fails on the Linux branch |
| The judge allows (c) on macOS too | case 58 fails on the macOS branch; with the system staged the cases 24 and 25 then pass there with (c) 42 and 38 times, which is what case 58 prevents |
| The judge inverted (macOS only) | case 58 fails on both branches |
| The first of two mounts at one place | case 59 fails on both branches |
| The judge of case 44 allows (c) | **survives** on both branches, also with the system staged for every call. Held by reading alone (case 49): confirmed, `swapped.rs:222-230` has no such branch |
| The judges pass the index of (b) | **survives**: (c) is counted as (b). Known backlog |
| The last matching line and not the longest mount point | **survives** case 59. Known backlog |
| One round on Linux (the constant) | **survives** every test; the line says `1 of 1 rounds passed` |
| The loop runs once whatever the number | **survives**; the line says `1 of 20 rounds passed` |
| The two numbers of rounds swapped | **survives**; the lines say `2 of 2` on the Linux branch and `20 of 20` on macOS |
| The line of a case is not written | **survives**; four lines are missing |
| The line of the system is not written | **survives**; no line on the Linux branch |
| The line of the system in every round | **survives**; 80 lines in one run |
| The line of the system on macOS too | **survives**; one line on macOS |
| A round of case 44 starts with a symbolic link | fails case 44 at call 1 on the Linux branch with the system staged; **survives** on macOS |

Every survivor of the second group breaks S6, S8, S11 or S12 and is seen only in the words of the lines: on macOS by case 52 (`2 of 2`, no line of the system), on Linux by case 56 (`20 of 20`, exactly one line). The specification says so in 9.1 and in “What only one system can check”. For the head I read the lines in every run below, and on the Linux branch through the stand-in: they are right. What the table of 9.3 does with a green run whose lines are wrong is finding 1.

## 4. The one Linux run

What I read: `rounds_of_a_case` (`swap.rs:284-289`), `folder_on_linux`, `write_the_system`, `system_line`, `mount_of`, the one call at `swap.rs:593`, the four places of the target that ask `Platform::current()` (`swap.rs:285`, `:348`, `swapped.rs:39`, `:248`), and `crates/pero-platform/src/sys/linux.rs:13`, which makes it `Platform::Linux` there. On this Mac the Linux branch ran through the stand-in only: 20 rounds, the judge, the flag, the one write, and the two reads with texts in the form of Linux (below). What no Mac can show, and how likely I judge it:

- **Another answer than (c) in the cases 24 and 25: low.** I read the path walk again in the copy of the sources that design review 1 left (`target/dr1-026/kernel-v7.0/fs_namei.c`: `pick_link`, `link_path_walk`, `open_last_lookups`, `lookup_fast`, `legitimize_links`, `try_to_unlazy`). The body of the old link is erased only after the name was moved. So, while the walk still holds the old link, every step that leaves the lockless mode fails its check, and the walk starts again and gives a right answer; a name that is not in the cache of names is such a step. A walk that reaches its end without one ends where the erased text ends: at the folder that holds the link, at the temporary root, or at `/`. All three are folders, so the answer is (c), with the path that was given. A cut name of a component could give `NotFound` or another kind only if the cache of names held an entry for it, and nothing looks such a name up in the folder of a round or above it. I cannot build another answer for a link at the last part. What remains is that the cause was never reproduced: if it is another one, any answer may come, and then the sixth row of 9.3 applies (not merged, not rerun, back to design).
- **(c) in case 44, or a fourth answer in case 43: very low.** Case 44 has no symbolic link in its folder, and case 43 never reads the body of the link (`O_NOFOLLOW`); case 43 passed in the three Linux logs kept in `target/evidence-026/`, the failing run among them. If it happens, the fifth or the eighth row applies and the inference of 3.4 is refuted.
- **A time limit with 20 rounds: negligible.** The three Linux logs in `target/evidence-026/` show the whole target, 27 tests with one round a case, in 0.11 to 0.17 s. Twenty rounds are a few seconds; each round has its own 60 s, and the job has 30 minutes. A runner a hundred times slower would still pass. The floors are counts and not times, so few processors make a round longer and not different. (On macOS a round is about ten times slower, and 20 rounds took 30 to 73 s here; macOS runs 2.)
- **A read of `/proc` that is denied: very low, and it fails nothing.** The result of each read goes into the line as `not read:` with its error; shown in every run of the Linux branch here, where both reads fail, and by case 59. The cost is only that the fourth row of 9.3 cannot be answered (finding 1).
- **A line longer than a pipe write: no.** The line of the system is 211 bytes with a folder under `/tmp` and the mount of the runner image; the longest line of a case was 364 bytes; a pipe write is whole up to 4 096 bytes on Linux. Each line is one `write_all`. A mount with options of several thousand bytes could let another line fall into it and nothing more: with a text of mounts of 7.6 kB the line of 7 864 bytes came out whole through a pipe here, once, and all tests passed.
- **The real texts of `/proc`.** With an `osrelease` that ends in a line feed and a `mountinfo` in the layout of the runner image, the support wrote once: `kernel 7.0.0-1024-azure; processors 12; the folder of a round …; its mount /, type ext4, source /dev/root, options rw,relatime and rw,discard,errors=remount-ro,commit=30`. With a tmpfs mounted on the temporary root it named that mount. A layout that the parser does not match gives `not found` and fails nothing.
- **Hard links.** Case 44 links files that the user of the test owns, which `fs.protected_hardlinks` allows, and case 43 has made such links on these runners since 135.
- **What the run may show without failing:** (c) more often than once in a thousand calls (third row: merge not held, a finding and a task), or a file system other than ext4 (fourth row: the same). Both are decided in the table.

Does 9.3 say what the loop does without a rerun? For every failing outcome I could think of, yes: an answer in case 44 or 43, another error or a wrong `Ok` in 24 and 25, (c) on macOS, a round that fails in its setup, a failing case 58 or 59, and the two ends by the watchdog each have a row with what follows. Two limits. The table has no row for a green run with wrong lines (finding 1). And the two rows of the watchdog are told apart from the one report that a failing round writes: a call that was held shows as calls below their floor while the moves, which the swapper kept making for 60 s, are far above theirs; a slow machine shows both low. That report is unchanged from 135. A failure of another target of the check is outside the table and under the general rule of `CLAUDE.md`.

## 5. The amendments of 135

By the script of point 1 and by reading the amended places in their context: the specification and the test cases of 135 now say one thing with the comment of `open_regular` and with 026. K5, C1, the notes for 136 and 115, the new point of section 12, T1 and the rows of the cases 24, 25, 43 and the new row 44 each say what was seen (a folder for a link at the last part that another replaced, on Linux), mark what is read from the sources, and say that a file that is handed out is the file that the system opened. The old claims stand only inside the marks that quote them. Nothing that F1, F2 and M1 forbid was touched: no line of code, no other comment, no test of `open.rs`; no line of the two documents outside the pairs. `draft-136.md` is unchanged.

## 6. What ran

All on macOS (Darwin, 12 processors), with other sessions building beside it; every command under a time limit; outputs under `target/cr1-026/`.

- `scripts/check.sh` on the clean tree at bfadf3d: exit 0, `all checks passed`; 64 result lines, **2 869 passed, 0 failed**. In it `platform_open` ended with `30 passed; 0 failed` and wrote its four lines with `2 of 2 rounds passed`, (c) 0 times, no line of the system; the unit tests of `pero-platform` 74 passed, case 45 among them (`check-1.txt`).
- The built binary of `platform_open` under `perl -e 'alarm shift; exec @ARGV' 300`: **32 runs, 20 in a row and 3 times 4 at once, each `30 passed; 0 failed`** with exit 0, exactly four lines of the cases and no other byte on standard error. Alone 2.93 to 3.06 s; four at once 11.97 to 12.29 s. Sums over 64 rounds a case: case 24, 1 280 000 calls, 244 350 moves, 638 678 times (a), 641 322 times (b), 0 times (c); case 25, 1 280 000 calls, 243 257 moves, 626 127, 653 873, 0; case 43, 12 841 855 calls, 128 357 moves, 227 397, 12 594 445, 20 013; case 44, 1 280 000 calls, 88 960 moves, 641 061, 638 939. No answer that is not allowed, no watchdog (`runs/`).
- `cargo doc -p pero-platform --no-deps --locked` with `RUSTDOCFLAGS="-D warnings"`: exit 0, twice (see point 1).
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0 and no warning, once in the worktree's `target/` and once from nothing in a build folder of my own (102 crates checked, `pero-platform` and `pero-acceptance` among them).
- The reading cases 46 to 51 and 60: each holds, by the two scripts and by reading (with the wording of finding 3). The command cases: 53 and 54 as above; 55, both commands, as the case says; 52 by the 32 runs of the binary.
- The scratch matrix: 34 runs with shapes of the function and 38 runs with forms of the support, the controls among them (`out/`), with the results of point 3.

## 7. What did not run

- Nothing on Linux: no Linux host is here, and no container or virtual machine was started. The Linux branch ran only through the stand-in of `Platform`, on the kernel of macOS. The answer (c) of a real kernel, the 20 rounds on a runner, the two reads of a real `/proc` and case 44 as a strict case on Linux wait for the check of the pull request (cases 56 and 57).
- Nothing as the user 0.
- `cargo test -p pero-acceptance --test platform_open` twenty times through cargo, the literal command of case 52: I ran the built binary under an alarm instead, as the main session asked, and once through cargo inside the check.
- The nightly macOS workflow.

## Leftovers

- `target/cr1-026/`, ignored by git: the scripts, the outputs (`out/`, `runs/`, the text files), the scratch workspace `ws/` and the scratch copy `mut/` (restored to the text of the head). Left in place; it goes with the worktree. The two build folders of my own were cleared with `cargo clean --target-dir`. `target/doc/` of the worktree was refreshed by `cargo doc`.
- No process of mine is left (`pgrep`). Nothing was killed, no `rm` was run, and no tracked file other than this one was written.
