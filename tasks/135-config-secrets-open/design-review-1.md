Verdict: changes requested

# 135-config-secrets-open: design review 1

Reviewed at 551668c (one commit on main 5fd30e1): `spec.md`, `test-cases.md`, `notes.md` and the section `## 135-config-secrets-open` of `docs/open-questions.md`, against `docs/concept.md` (“Layout on disk and configuration”, “Platforms”, “Access to spaces”, “Secrets”, the build plan), `CLAUDE.md`, `docs/later.md` (searched; nothing there bears on this task), the specifications of 132 (with code review 1), 134 (with design review 1), 112 (D12, FI1, FI2, A5, A6, section 12) and 014 (L1 to L6, W1 to W5), the merged code of `crates/pero-platform` and of the reads in `crates/pero-config` and `crates/pero-state`, the frozen source checks (010 case 81, 014 cases 76 and 77), the frozen targets `config_secrets` and `config_sources`, the harness (`wait_for`), `clippy.toml`, the role file of the acceptance test author, the board (branch `board`, read only) and the designer's prototype with its outputs.

Open: 0 P0, 0 P1, 2 P2, 9 P3.

**What this review covers.** Sections 1 to 9 and 11 to 15 of the specification and the cases 1 to 42. Section 10 and the cases 101 to 116 are the first draft of 136-config-open, which gets a design step and a design review of its own: they are neither approved nor rejected here. They were read for one question, whether part 2 can be built on the interface of part 1 without changing it later. It can. What I saw in them is under “Notes for the design of 136”, without a level.

**In short.** The design is right and I would build it as it stands: open first, without waiting, then ask the handle. It closes both halves of the window of 132, code review 1, finding 3, it needs no `unsafe`, no `cfg(target_os)` and no new dependency, and it contradicts neither the concept nor a rule of `CLAUDE.md`. I wrote the function again as section 8 binds it and ran it on macOS: 5.2 million calls under a swap gave no answer that the cases 24 and 25 do not allow, and every wrong shape that I tried was failed by at least one of the two cases in every round. The two blocking findings are about what is frozen with it. Nothing automated holds the one promise of `LastLink::Refuse` against the look-then-open shape that the task exists to remove (finding 1). And the two files that would be approved hold a specification and eight kind A cases of another task (finding 2). Both are closed by text; no decision of the design changes.

## Findings

No P0 and no P1 finding.

### P2

1. **P2. No case of kind A or U holds L2, the promise of `Refuse`, against a look that is followed by an open.** Specification L2 (“no `OpenedFile` is ever what such a link leads to, whatever the path names at that moment”), O2 (d), O3, K5, D8, section 7 (point 3), assumption A13; cases 15 to 18, 24, 25, 29, 30, 31; 112 FI1, FI2, D12, A5; role file of the design reviewer (“the test cases cover every behaviour statement”). For `Follow`, section 7 holds “from the handle” three times: the unit cases 27 and 28, the reviewer, and from outside the cases 24 and 25, because look-then-open is the shape that 132 and 134 have today. For `Refuse` only the reviewer is left (cases 30 and 31). A function that asks the path without following a link, answers `Link` for a link, and otherwise opens with an open that follows links passes every case of kind A and U: the cases 15 to 18 are fixed, case 29 checks the flags function and not its use, and no swap case calls `Refuse`. That function is no invention: it is the shape of the only caller that `Refuse` is built for (`crates/pero-state/src/file/logs.rs`, lines 530 to 536, with `inspect` and `open` of `file/io.rs`, lines 225 and 327; 112 FI1 and FI2). Measured here on macOS, with the name given in turn to a symbolic link to `x` and to the file `y` itself: that shape returned `Ok` with the bytes of `x` 614 times in 4.2 million calls, in every one of 40 rounds (at least 4 in a round); the function of the specification never did, in 6.7 million calls. The same runs show what such a case has to allow, and what K5 says only in general: when the open meets the link and the question of O7 then meets the file, the call is `Io` with the error of the open, number 62 here, 11 022 times in those 6.7 million calls.

   **What closes it,** one of two:
   - (a) One more case of kind A, by number, in the form of the cases 24 and 25. Start: `file(t/x, ten bytes x, 0o600)`, `file(t/y, twenty bytes y, 0o640)`. The swap gives `t/p` in turn to the file `y` itself (`std::fs::hard_link(t/y, t/next)`, then the rename) and to a symbolic link to `t/x` (as in the convention); the name never goes from one hard link of `y` to another, so the trap that `notes.md` names does not arise, and no swapper failed here. The reader calls `open(t/p, R)`. Every answer is one of three: `Ok(0o640, me, 20)` whose file gives twenty bytes `y`; `NotRegular(Link)`; or `Err(OpenError::Io { .. })` whose source has the number `n`, which the test learns before the swap as case 18 does, from `std::fs::metadata` of a link in a circle. Both systems give a link that may not be followed the number of a circle: 62 for both on macOS (the prototype's lines “link loop, Follow” and “the open alone with O_NOFOLLOW”), `ELOOP` for both on Linux by `open(2)`, not run. Never an `Ok` with the mode, the size or the bytes of `x`. A hard link is slow to make: a round ended here at the floor of 502 swaps after about 63 000 calls, so this case needs a floor of its own, 2 000 swaps or more. With it: one sentence in K5 for the third answer, the row of L2 in the coverage table, point 3 of section 7, the count, and a row in section 14.
   - (b) Or `LastLink`, `EntryKind::Link`, O2 (d), L2, the column `Refuse` of K1 and the `Refuse` halves of the cases leave part 1 and wait for the design of 115.

   I recommend (a). The statements of `Refuse` are complete and correct (point 4 below), 112, section 12, asks them of this design, and adding the argument later changes the frozen case 1 and both callers of 136.

2. **P2. The two files that would be approved hold the specification and eight kind A cases of another task.** Specification, the head (“Section 10 is part 2 … written out far enough to be the specification of the proposed task”), section 2 (last bullet: “section 10 and the cases 101 to 116 are complete, and a design review of this task reads them. A designer of 136 moves them … and changes only what that review asked for”), section 10 (“This section is the specification of part 2”), W1; `test-cases.md`, the head, kind A (“for part 2 in the new target `tests/acceptance/tests/config_open/`”), the cases 101 to 108, the coverage rows CS, CW and CD, the count; `CLAUDE.md`, “Tests” (acceptance tests are written from the approved specification and are frozen) and “Roles and the loop” (a task owns one crate); `.claude/agents/acceptance-tester.md` (“Cover every case that `test-cases.md` marks as an acceptance test”). The main session has decided what section 2 left open: 136 gets a design step and a review of its own, and this review approves nothing of section 10. Three things follow. (a) The acceptance test author of 135 is told by the role file to cover every case marked A, and eight of them are tests of `pero-config` that cannot compile before 136 (`SecretsError::ForeignOwner`) and lie outside W1. (b) The sentence of section 2 binds the designer of 136 to a review that did not happen. (c) After the merge, main holds `tasks/135-config-secrets-open/spec.md` with a “specification of part 2” that nobody may edit any more, beside the approved one of 136, and they will differ wherever the review of 136 or the person changes something (the owner check, the rewording). **What closes it:** `spec.md` and `test-cases.md` hold part 1 only. Section 10, the cases 101 to 116 with their conventions, coverage rows and count, and the assumptions A7 to A12 of section 13 go into one file of their own in this folder, for example `draft-136.md`, headed as a draft that is no specification and that the design of 136 replaces. The heads of both files, the last bullet of section 2, the reference in section 11 and the sizes of part 2 in section 15 say so. The entries marked (136) in `docs/open-questions.md` can stay as they are.

### P3

3. **P3. Case 35 cannot be passed by any diff, and case 34 by none that contains its own text.** `test-cases.md`, cases 34 and 35; specification W1, W2, R2; cases 26, 27, 28. Case 35 searches “the added lines” of `git diff main...HEAD` for `unsafe`, `allow(unsafe_code)` and `cfg(`. The diff holds this task folder, where `unsafe` stands dozens of times; the frozen test of case 26, which must hold the texts it searches for; and `#[cfg(test)]` over the unit tests of the cases 27 and 28. “Only the files of W1” fails as well: the design commit changes `docs/open-questions.md`, which W1 does not list. Case 34 forbids `fcntl` “anywhere in the diff” and is itself in it. Resolved by: W1 names `docs/open-questions.md`; the cases 34 and 35 search the added lines under `crates/pero-platform/src`, and the third text is `cfg(target_os`. **Code reviewer, on the word of the review,** until the text is changed: read both cases so.

4. **P3. The end of a swap is counted in swaps that were made, not in swaps that the reader met; the floor of 500 is what ends case 25, and under load it leaves little.** `test-cases.md`, the convention “The swap” and the cases 24, 25 and 39; specification section 7 (point 3), T5 (“No case passes without its check”), A13. Measured here (macOS, 12 processors; “What was run” has the table). Alone, a round of either case takes under half a second and every wrong shape fails in every round. With 18 copies at once a round of the correct function took 8.0 to 8.1 seconds, 17 times as long, so the two cases run long under file system load; the watchdog of 60 seconds was still far. A function that looks first answers fast while the name is the pipe, with one question and no open, so against exactly the shapes that case 25 is for, the round ends at the floor. Alone that was at least 584 swaps and at least 17 answers that are not allowed in a round. With 18 copies of wrong shapes at once it was 502 swaps against about 45 000 calls, and the shape “look, then an open that does not wait” left as few as 1 such answer in a round (25 to 44 in six rounds). The one shape that only case 25 fails is the read of 134 today, a look, an open that waits and then the handle: case 24 passes it, because its values come from the handle, and case 10 passes it, because the look refuses the pipe. So its margin is the margin of the floor. Two changes, both cheap: (a) a floor of 3 000 swaps, which cost a correct function nothing here (it met at least 3 356 swaps in its 20 000 calls alone and at least 6 372 under load) and gives a function that looks first six times the chances; (b) the reader also reports how often it saw each of the two allowed answers, and a round in which it never saw one of them fails with a message that the swap was not seen. In all 260 rounds of the correct function here it saw both. On one processor the count of swaps says little whatever the floor: the cases then fail no correct function and may pass a wrong one; one sentence in section 7 should say so.

5. **P3. As the user id 0 three cases pass without what they are for, and say nothing; K4 is a statement about the system.** Specification K4, T5, section 14; cases 6, 22, 23; 132, design review 1, finding 9 (a); 134, design review 1, finding 10 (b). The cases 22 and 23 then check K4 and leave the rows “may not read” and “may not enter” of K1 unchecked; case 6 can no longer tell `owner()` from the user of the process, and the head of `test-cases.md` does not count it among the cases that depend on who runs them. The form that 132 and 134 settled is a line written directly to `std::io::stderr()`. Resolved by: when `me` is 0, each of the three writes such a line that names what was not checked, and then checks what its row says. K4 holds only for a user 0 with the usual rights: one without the right to pass over permissions, as in a container that dropped it, is refused, and macOS refuses some files to every user. Reword it so; such a run then fails the cases 22 and 23 with their message, which is right. No session of this loop runs as the user 0, on either system, so K4 is unverified (finding 11).

6. **P3. N1 promises more than the function can hold, and C1 lacks for the mode what H4 says for the size.** Specification N1, N3, H4, C1, C4, section 12. (a) N1: “does not wait for any other process: … not for a device to become ready, not for the holder of a lease”. What the function does is ask the system not to wait. The named pipe is measured and has cases. A device answers as its driver likes, a lease is documented and untested (section 12), and a file system that another process serves is “another process” as well, which N3 already excepts. Resolved by wording N1 as what is asked and what is shown, with the pipe as the one case that the tests hold. (b) C1: “A caller that checks `mode()`, `owner()` or `size()` and then reads has checked what it reads.” That is true of which file it is. The mode is the one of the moment of the question, and the owner of the file can change it at any time, also between the open and the question: a file that is open to all when it is opened and `0600` when the handle is asked reports `0600` (by the order of the two system calls; not run, it needs a second user). So `mode()` means something only together with `owner()`. Resolved by one statement beside H4 and one sentence in the documentation of `mode()`. It is the strongest reason for the owner check of part 2 (note 2 for 136).

7. **P3. K1 has no row for three path forms, and E2 does not hold for one of them.** Specification K1, L2, E2, O1. Measured here: (a) a path that ends in `/` or `/.` behind a link is resolved by the system in spite of `Refuse`: behind a link to a folder the answer is `NotRegular(Folder)`, not `Link`; behind a link to a regular file it is `Io` with `NotADirectory`. L2 still holds, because such a path can only reach a folder. (b) A path with a NUL byte is `Io` with the kind `InvalidInput` and no number: `std` refuses it before the system is asked, so the source is not “the error of the system” (E2). No panic. Resolved by two rows in K1 and a clause in E2. No case is needed; the callers build their paths without these forms.

8. **P3. Two rows of the coverage table name cases that do not hold the statement.** `test-cases.md`, “Coverage”. N2 names 24 and 25 for “two threads at once”: in both only the reader calls `open_regular`; the swapper renames. O4 and O8 name case 24, which holds O3 by number; a failed question to the handle and the count of questions are held by case 30 alone. Resolved by naming case 30 (and reading) for the three.

9. **P3. The note for 115 leaves out two things that its designer needs.** Specification section 11 (“115-state-log-open”), K5, section 12; 112 D12 and FI1 (“is never opened”), FI2. (a) With `open_regular` a folder or a named pipe at the place of a log is opened for a moment, so D12 and FI1 change their words, as F2 of 132 does in part 2, and the frozen name `case_26_d_a_named_pipe_at_the_place_of_the_log_is_refused_without_being_opened` of `state_logs` meets the question of 10.6. (b) In a race a link is not always `NotRegular(Link)`: it can be `Io` with the system's error for a link that may not be followed (finding 1), so 115 may map only `NotFound` to “missing” and every other `Io` to an error.

10. **P3. The first known limit names the mildest example.** Specification section 12 (first point), D5, A1; the second entry “For the person” of `docs/open-questions.md`. `O_NONBLOCK` and `O_NOCTTY` take away two effects of opening a device, the wait and, on Linux, the controlling terminal; what the driver does at the open and at the last close stays. From the documentation of the systems, not run (this review opened no device): a serial line raises its modem lines at the open and drops them at the close; the rewinding tape device rewinds at the close; and for a daemon that runs as the user 0 on Linux the watchdog device starts at the open and, closed without its stop byte, restarts the machine when its time is up. For the named pipe the limit is measured here: a writer that waited in its open went on, and its write failed with `BrokenPipe`. The conclusion of the specification stands, because none of this is a new right: who can write the folder could have it before by winning the race, and who can write a workflow file can run any command as the user of the daemon. But the person who decides A1 should read the strongest example and not “as with a tape”. Resolved by naming it there and in the entry for the person.

11. **P3. Section 14 lists what Linux must show, but not everything that no run has shown.** Specification section 14; cases 22, 23, 42. Missing: the rows of the user 0 (K4; never run on either system); N1 beyond the named pipe (no case on either system); and, with finding 1 (a), `Refuse` under a swap on Linux. The table under point 2 below can be taken over.

## The seven points

### 1. The interface against the concept, the rules and the frozen cases of 014

Sound. The concept names the secrets file as “an env file per space … readable only by the daemon’s user” and says nothing of how it is opened; the design builds nothing of a later wave.

- **Platform module.** The differing numbers are named only in `src/sys/mod.rs`, by three constants of `libc` that have the same names for both systems; `src/open.rs` is `std` alone. I built the function as R1 to R5 bind it: no `unsafe`, no `cfg`, no foreign call. It ran on macOS and passes `cargo check` for `x86_64-unknown-linux-gnu` (exit 0). `aarch64-unknown-linux-gnu`: not checked, the target is not installed.
- **Frozen cases.** Case 76 of 014 fixes the manifest of the crate: W1 leaves it, and `libc` is in it since 014. Case 77 of 014 forbids `unsafe_code` and `target_os` outside `src/sys/`: R2 is stricter. No file outside `src/sys/` holds `libc::` today, so the “as before” of R2 is true. Case 81 of 010 is about the other crates and is not touched by part 1. `tests/acceptance/Cargo.toml` needs no change: `pero-platform` and `tempfile` are under `[dependencies]`.
- **Errors.** `OpenError` is typed, named `…Error`, not `#[non_exhaustive]`, holds the path and keeps the cause as `#[source]`. The message of `NotRegular` starts with the path; messages that start with the offending value are the practice of the workspace (`pero-config`, `pero-state`).
- **Paths.** `&Path` and `PathBuf` as `write_atomic` of 014 has them; the rule on `String` is for contract types.
- **Dependencies.** None is added. Section 9 is right.
- **Tests and temporary folders.** The cases 6 and 13 open `/bin/sh` and `/dev/null` for reading and read no byte; T1 bounds it. It is the only way to a file of another owner without the user 0, and 132 has the precedent (case 23 (a)).

### 2. Does it close the window

Yes, for what it is for. One handle is opened, asked and read, so the kind, the mode, the owner, the size and the bytes are those of one file, and an open with these flags does not wait on a named pipe. What each kind of entry does, with links followed unless said:

| The path names | macOS | Linux (not run) | Effect of the open on the entry |
| --- | --- | --- | --- |
| A named pipe without a writer | Returns at once (prototype; here 2.6 million calls under the swap of case 25, none held) | `fifo(7)`: returns at once | None |
| A named pipe with a writer waiting in its open | `NotRegular(NamedPipe)` (measured here) | The same, by the standard | The writer's open returns and its write fails with `BrokenPipe` (measured here); a program that does not ignore the signal is ended by it |
| A socket | The open fails with number 102; the question of O7 names it (prototype) | `ENXIO`, `open(2)` | None; nothing connects |
| A folder | Opened and closed (prototype) | Opened and closed | None |
| A device | `/dev/null` only (prototype) | – | By its driver: finding 10 |
| A link, `Refuse` | The open fails with 62; the target is not touched | `ELOOP` | None |
| A link that leads nowhere | `NotFound`; with `Refuse` `Link` | The same | None |
| A link in a circle | 62; with `Refuse` `Link` | 40 | None |

- **`O_NONBLOCK` left on the handle.** For a regular file on a disk it changes nothing: a bounded read of 1 048 577 bytes of a file of 3 MiB through the handle gave all of them here, and the prototype read 65 537. Where the read of a file that the system calls regular can wait, as with some kernel files on Linux for the user 0, the read fails with `WouldBlock` and does not hold the thread; a daemon with one thread wants exactly that, and C3 says what a caller does with it. `std` sets `O_CLOEXEC`, so the handle never reaches a step.
- **The question by path after a failed open (O7).** It reopens no window: no `OpenedFile` comes from it, it opens nothing and so cannot wait on a pipe, and it can only turn one refusal into another. It can give an error that is not the one of the entry that the open met: K5 says so, and finding 1 has the one instance that I measured, the `Io` with number 62 for a link that was a file a moment later. Without a race there is one more, which is harmless: when the open fails for a reason that has nothing to do with the kind, such as no free descriptor, and the path names a folder, a pipe, a device or a socket, the answer is `NotRegular` and the real cause is not reported; for a regular file it is.
- **What it does not close,** and says so: a volume that hangs (N3); a file system that another process serves; and the effects of the open itself (A1, finding 10).

**Unproven for Linux.** Nothing ran there, in the design or here. Every row is first run by the check of the pull request (case 42), after code review and integration are done; a wrong expectation in a frozen test is then a change through specification review. I went through every expectation of the cases 1 to 29 against the documentation of Linux and found none that I expect to fail.

| What Linux must show | The first case |
| --- | --- |
| The open of a named pipe without a writer returns at once with these flags | 10; then 11, 16, 25 |
| A socket cannot be opened, and the question names it | 14 |
| A folder can be opened for reading with these flags | 12 |
| `O_NOFOLLOW` refuses a link at the last component, also one that leads nowhere or in a circle | 15, 16, 17, 18 |
| A link in a circle gives the open and `std::fs::metadata` the same number | 18 |
| A path through a regular file has the kind `NotADirectory` | 21 |
| The owner may set the set-user-id bit, and it is kept | 4 |
| `/bin/sh` leads to a regular file of the user 0 | 6 |
| A lookup never fails while a link is renamed over another | 24, 25 |
| The three constants exist in `libc` for the target | 38 and, on the runner, 29; checked here for x86-64 |
| `Refuse` under a swap | No case (finding 1) |
| The rows of the user 0 | No run, on either system (finding 5) |
| N1 for a device and for a lease | No case, on either system (finding 6) |

### 3. The owner check (A8) and `owner()`

The interface is right with the check and without it, so the answer of the person does not reopen 135.

- **With the check** part 2 needs `owner()` and `pero_platform::current_uid()`: both exist, both are `u32`, and nothing else is needed.
- **Without it** `owner()` stays one stored number of an answer that was fetched anyway, with case 6 behind it. D10's own reason, that nothing is added without a caller, speaks for striking it; the frozen signature of case 1 and the convention `Ok(m, o, s)` of every case speak against striking it and adding it back later. Keep it.
- The check is more than the designer claims for it. Without it the mode from the handle proves little against a user who may write the folder: that user can put a file of their own at the path, open to all while the daemon opens it and `0600` when the handle is asked (finding 6 (b)). The old code had the same hole from the other side. So of the three “cannot” of 10.8, the second and the third hold only with A8.

### 4. `LastLink::Refuse`: freeze it now, or wait for its caller

The statements are fit to be frozen; the tests are not yet (finding 1).

- K1 has the column for every row, and O2 (d), O7, L2, L3 and K3 agree with each other. My runs repeat every `Refuse` answer of the prototype and add the path forms of finding 7 and the swap of finding 1.
- It gives 115 exactly what 112 FI1 asks: nothing at the path is `Io` with `NotFound`, any link is `NotRegular(Link)` (one that leads to a log, nowhere or in a circle), the size comes from the handle, and `pero-state` already depends on `pero-platform`.
- Waiting has a cost: the argument is in the frozen signature of case 1 and in both calls of 136. Building it has one: the option has no caller in the first version, and 115 is in the backlog at P3. With the case of finding 1 (a) I would keep it.

### 5. The test cases

- **Coverage.** Every behaviour statement has a case of a fitting kind, except L2 under a swap (finding 1); the rows that are wrong are finding 8. Statements that only a reviewer can hold are marked so and cannot be held otherwise without `unsafe` in the test crates: H2, H3, O2 (b) and (c), O4, O8, `Other`.
- **Time.** No case sleeps, reads the time or asserts how long something took. The “never waits” case (10) is fixed: a function that opens the pipe with an open that waits never answers, and the watchdog fails the test after 60 seconds; nothing in it can be flaky. It does not fail a function that looks first; that is case 25.
- **The swap cases, for a correct function.** Not flaky here: 260 rounds, 5.2 million calls, 0 answers that are not allowed, alone and with 18 copies at once. They do run long under load: finding 4.
- **The swap cases, for a wrong function.** Alone, each shape was failed in every round by at least one of the two cases, with a wide margin; under load the margin of case 25 is thin: finding 4.
- **A case that cannot run.** No case belongs to one system, and T5 makes a case that cannot establish what it needs fail with a message, which is stricter than the accepted exception. The one silent form is the user 0: finding 5.

### 6. The frozen cases of 132 and 134

- **As far as it bears on part 1, the claim holds.** Each frozen answer that depends on what the open does has its row in K1 and a case of part 1: a socket (132 case 23 (b), the reason for O7; case 14), a pipe without a writer (132 case 24, 134 case 42; case 10), a link to `/dev/null` (132 case 23 (a); case 16), a folder (case 12), a path through a file (case 21), a link that leads nowhere (case 17), a file that its owner may not read (132 case 29, 134 case 28; case 22), the values of what a link leads to (case 15). I checked two things in the frozen code: all ten modes of 132 case 28 let the owner read, and the eight lines of 10.6 are at the places the table names, at 5fd30e1. The full walk belongs to the review of 136.
- **Is the rewording the smallest change? No.** (a) No change at all is possible: if the callers keep a look in front of `open_regular`, which is the choice that A1 leaves to the person, a correct `pero-config` opens a pipe only when it is swapped in, and all eight lines stay true as they stand. (b) With A1 as designed, the six comments must change: each would say the opposite of the new specification, and a reviewer who holds correct code against “not a correct provider” must fail it. The two names need not: no assertion depends on them, they are listed in the merged notes of 132 (line 95) and of 134 (line 78), and the same words stay in two more frozen names that 136 does not touch (`config_main` case 72, `state_logs` case 26 (d)). So the smallest change under A1 is six comments.
- Either way it is a change of frozen tests of two merged tasks, so the review of 136 writes a `test-change-N.md` for it, and the acceptance test author matches the lines by their text and not by their number.

### 7. The split and the order

Right. 135 depends on nothing that is not merged. 136 depends on 135. 300 depends on 136, because P8 of 132 is true only then. 018 after 135 is prudent: both change `src/lib.rs` and `src/sys/mod.rs`, and the frozen case 26 lets 018 put its foreign call into `src/sys/`. 115 depends on 135 alone. The id says `config` and the crate is `pero-platform`; W1 and the board say which crate it is, and a rename gains nothing. One thing for the main session: the draft of 136 reaches main only with the pull request of 135, so the designer of 136 starts from a main that holds it, or gets it handed over.

## Notes for the design of 136

Without a level; none shows a fault in part 1.

1. **A1 decides whether a frozen file changes at all** (point 6). With a look in front of `open_regular` in the two reads there is no rewording, F2 of 132 keeps “It is not opened” for a path that does not change, and the first known limit shrinks to the swapped case. The price is one more question per read and other words for CS4 and case 110.
2. **CD3 should carry the stronger reason for the owner check** (point 3, finding 6 (b)). “Striking it removes step 2 of CS1, the variant `ForeignOwner` and the cases 101, 102 and 103, and nothing else” is not so: it also removes the second and the third “cannot” of 10.8.
3. **The first “cannot” of 10.8 says too much.** A link to a file on a volume that the user controls, or that hangs, still holds the call (N3, section 12).
4. **The two renames** (point 6 (b)): comments only, or say what becomes of the two lists in the merged notes.
5. **Case 108 freezes the manifest of `pero-config` in a kind A case.** 132, 133 and 134 held it by commands; after 108 every later dependency of the crate is a change of a frozen test, as case 76 of 014 is for the platform crate. Say that this is meant.
6. **CD6 changes an answer of a merged statement** (the mode `0o044` was `OpenToOthers`). No frozen case has such a mode, as 10.5 says; look whether a unit test of `secrets.rs` does before case 109 promises unchanged values.
7. **The swap cases 105 to 107** inherit finding 4.
8. **`ForeignOwner` is a new variant of a public enum of a merged crate.** Confirm in that review that nothing matches `SecretsError` exhaustively.

## For the person

1. **A1: an entry that is not a regular file is opened for a moment.** As designed, a mistake in a space file can release the writer of a named pipe or touch a device (finding 10), and eight lines of frozen tests are reworded. With a look in front of the open in the callers (136) neither happens, and the hardening is the same against a user who swaps the entry. I lean to the look in front. It changes nothing in 135.
2. **A8: the owner check.** Keep it: without it the mode check can be beaten by the owner of the file (point 3). It refuses the secrets file of an installation whose daemon runs as the user 0 while the file belongs to another user. It changes nothing in 135.
3. **`LastLink::Refuse` for a task in the backlog.** Keep it, with the case of finding 1 (a).
4. **What the daemon still does not check** stays as the designer wrote it: the folders on the path of a secrets file.

## What was run

A scratch package under `target/dr1-135/probe/`, not a member of the workspace and not committed: the function of the specification as section 8 binds it, and four wrong shapes. macOS (Darwin 27.3, arm64, 12 processors), an ordinary user, the development profile. Every temporary folder was made by the run below `target/dr1-135/tmp/` and removed by its own `TempDir`; nothing outside them was created or opened, no device, no socket, no signal. Every run was started under `perl -e 'alarm shift; exec @ARGV'`; none reached its limit; `pgrep` found no process after any run. A round is one swap with the rule of the test cases: at least 20 000 calls and at least 500 swaps.

| Function under the swap | Case | Rounds | Result |
| --- | --- | --- | --- |
| The specification, `Follow`, alone | 24 | 40 | 800 000 calls, 0 not allowed; slowest round 0.47 s; at least 3 356 swaps |
| The same | 25 | 40 | 800 000 calls, 0 not allowed; slowest round 0.48 s; at least 3 406 swaps |
| The same, 18 copies at once | 24, 25 | 180 | 3.6 million calls, 0 not allowed; slowest round 8.0 to 8.1 s; load average 20 to 30 |
| Look, then an open that waits (132 today) | 24 | 40 | Failed in 40; at least 386 not allowed in a round |
| The same | 25 | 12 | The reader was held in `open` in 12, after 3 to 22 246 calls |
| Look, then an open that does not wait | 24 | 40 | Failed in 40; at least 321 |
| The same | 25 | 40 | Failed in 40; at least 17 (an `Ok` whose file gives no byte) |
| The same, 6 copies among 18 at once | 25 | 36 | Failed in 36; at least 1; 502 swaps against about 45 000 calls |
| Open without waiting, then the path is asked | 24 | 40 | Failed in 40; at least 2 741 |
| The same | 25 | 40 | Failed in 40; at least 1 370 |
| The first and the last shape, 6 copies each among 18 at once | 24 | 36 each | Failed in 36 each; at least 170 and 4 349 |
| The specification, `Refuse`; the name is a link to `x` or the file `y` | not a case | 120 | 6.7 million calls: never `Ok` of `x`; `Io` with number 62 11 022 times. A first run of 40 rounds did not list its answers and is not counted |
| A look that follows no link, then an open that follows (112 today) | not a case | 40 | `Ok` with the bytes of `x` 614 times in 4.2 million calls; in every round, at least 4 |

Fixed calls: the path forms of finding 7; the bounded read through the handle (point 2); a named pipe with a writer that waits in its open (point 2).

**Not run:** anything on Linux; anything as the user 0; a device of any kind; the designer's prototype itself (read, not run again); `scripts/check.sh` (the task has no code yet).

## Left behind

- The tree was clean before this file; nothing but this file is changed. I ran no `rm` and wrote no deletion.
- Scratch, all below `target/dr1-135/` of the worktree, ignored by git, left for the person: `board.md` and `board.err` (the board, read with `git show`); `probe/` with `Cargo.toml`, `Cargo.lock` and `src/main.rs` (its build output was removed with `cargo clean` in that folder); `probe-build.txt`, `probe-build2.txt`, `probe-build3.txt`, `probe-check-linux.txt`, `probe-check-linux-arm.txt`, `probe-clean.txt`; the outputs `out-*.txt`, `out2-*.txt`, `out3-load-*.txt`, `out4-load-*.txt` and `out5-right-refuse.txt`; and `tmp/`, which is empty.
- Nothing in the system temp directory, and no process.
