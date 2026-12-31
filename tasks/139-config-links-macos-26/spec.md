# 139-config-links-macos-26: a link whose text the system does not give is still a link

Design iteration 2. Part “Config and spaces”, crate `crates/pero-config/`. A top-priority fix task: the nightly check on macOS ran on main and failed, which `CLAUDE.md`, “Tests”, calls a red main.

Iteration 2 answers `design-review-1.md`. The rule K1, the bound of 16, the owner crate and the premise target stand as iteration 1 had them. What changed: one of the seven unit tests keeps its expectation by a staged answer and a second one gets a part more (section 9, with a 21st and a 22nd change in section 8); the run on the runner says when a run counts, what follows a run that did not run, and what follows a red run (section 11, written on the decisions that the main session took after the review); and nine smaller corrections. `notes.md`, “Design 2”, lists each finding with its place.

Board line, in short: “TOP PRIORITY FIX, RED MAIN. The nightly macOS run of 2026-12-31 on main 40cd2fb (runner image macos-26-arm64) ran and failed in the frozen swap tests of 137, target `config_links`, 16 passed and 4 failed, each naming an answer. […] The design says for each failure whether it is the product, the test or macOS 26, the smallest fix, its relation to 028, 033 and 138, and how the fix is run on the macOS 26 runner.” Depends on 137, which is merged.

The words of 136 and of 137 are used as they stand there. A statement of another task is cited with its number in front: “136 X3”, “137 E2”. A statement without a number in front is of this file: F is a fact of section 2, B a behaviour of the system that section 2 names, N a thing that is not known, D a decision of section 4, K, Q and W are statements of section 6, T of section 7, V of section 11, A an assumption of section 15.

## 1. Scope

In scope:

- The verdict for each of the four failures (section 3).
- One change of the walk in `crates/pero-config/src/links.rs`: an error of the kind `InvalidInput` from the question for the text of a link is no longer proof that the entry is no link (K1 to K9). The two reads of 136 and the scan and the lookup of 137 share that walk, so all four get it.
- The unit tests of the change, and the seven unit tests of 136 and 137 whose counts of questions it changes, two of them also in what they stage (section 9).
- One new acceptance target, `config_link_premise`, which asks the system the questions that the change rests on, on every system on which the check runs, and writes what it counted (Q1 to Q7).
- Marked changes of the specifications of 136 and 137 (section 8).
- How the fix is run on the runner with macOS 26, and what the main session is asked to do for it (section 11).

Out of scope:

- Every frozen acceptance test. No line under `tests/acceptance/` that another task froze changes (section 9).
- `pero-platform`. Its function `open_regular` with `LastLink::Follow` lets the system follow a link, and the frozen target `platform_open` has two swap cases for that. They did not run on the runner. Section 13 has the task for them, to be opened only when a run shows a failure.
- The walk of 028 (`open_walked`, `walk_path`), the attempt of 033 and the swap of 138. Section 12 says what they take from here.
- `scripts/check.sh` and the workflow files. They are the main session’s; section 11 says exactly what is asked.
- A support for macOS 26 that differs from the one for macOS 27. The change has no branch by system (D4).

## 2. What happened, and what is known

### 2.1 The facts

- **F1. The run.** Workflow `check-macos`, the scheduled run of 2026-12-31 on main 40cd2fb. The head of its log names the system: macOS 26.7.3, build 25G342, image `macos-26-arm64`, version 20261215.0569.1. `scripts/check.sh` ended with the exit code 101 in the acceptance target `config_links`: 16 passed, 4 failed. `cargo test` stops at the first target that fails, so every target that follows `config_links` in the order of the names, `config_main` to `wrapper_run`, which are 39 by the folders of `tests/acceptance/tests` at 40cd2fb, and every package that Cargo tests after `pero-acceptance`, did not run there. Among them are `config_open`, `platform_open`, `wrapper_links` and the unit tests of `pero-config` and of `pero-platform`. Whether they pass on that system is not known.
- **F2. The four answers.** Each failure names an answer, at `tests/acceptance/tests/config_links/support/swap.rs:708`. `<t>` stands for the temporary folder of the case:
  - Case 27, round 1, call 14250: `Err(Read { workdir: Some("app"), path: "<t>/cur/apps/app", source: Os { code: 22, kind: InvalidInput, message: "Invalid argument" } })`.
  - Case 20, round 1, call 12: a scan with the sources `<t>/cur/space/b` and `<t>/cur/space/c`, the one file `<t>/cur/space/c/pero/x.yaml:2`, and two faults: `Read { path: "<t>/cur/space/b/pero/x.yaml", source: Os { code: 22, kind: InvalidInput, … } }` and `Read { path: "<t>/cur/space/b/pero/z.yaml", source: Os { code: 2, kind: NotFound, … } }`.
  - Case 23, round 2, call 681: a scan with `<t>/space/app/pero/a.yaml:2` and `<t>/space/app/pero/b.yaml:1` and no fault.
  - Case 30, round 2, call 12530: `Err(Read { space: SpaceName("prod"), file: "<t>/k/prod.env", source: Custom { kind: Other, error: "a symbolic link took the place of a part of the path while it was read" } })`.
- **F3. What passed in the same run.** The seven other swap cases: 21, 22 and 24 (6 000 scans each, 13 708, 14 359 and 21 818 moves), 25 and 26 (6 000 scans each, paced), 28 (100 000 lookups, 51 301 moves, 358 refusals) and 29 (40 000 lookups, paced). In 21, 22, 24 and 28 the link that is replaced is the last part of a question, and the first question about it is `std::fs::symlink_metadata` (137 P6) or is followed by one (137 P5). The swapper of the runner made about eight times as many moves for one call as the swapper of the Mac of the loop does.
- **F4. The rule of the merged walk.** 136 X3, first point: “The answer is an error of the kind `InvalidInput`: the entry is there and is no symbolic link. The part is added to the walked path.” It is `walk_from` in `crates/pero-config/src/links.rs`; every walk of the two reads, of the scan and of the lookup goes through it. A part that was added so is later named in questions of which it is not the last part, and there the system follows it if it is a link after all.
- **F5. The source of the kernel.** The source of XNU that Apple publishes, files `bsd/vfs/vfs_syscalls.c` and `bsd/vfs/vfs_lookup.c`, as its public repository had them on the day of this design, says this. `readlink(2)` looks the name up without following it and then answers `EINVAL` in two cases only: the entry it found is no symbolic link, or the routine of the file system that reads the text of a link (`VNOP_READLINK`) returned that error. A path lookup that comes to a link calls the same routine for it and returns its error as the error of the whole lookup. `lstat(2)` does not call it. The file system of the runner, APFS, is not published.
- **F6. The probe on macOS 27.3.1** (`probe/race.rs`, `probe/out/`; a Mac with 12 processors, APFS). Readers ask `read_link` and `symlink_metadata` for a name that swappers replace by a rename, and `symlink_metadata` for a path through such a name. Three runs, up to 24 readers and 6 swappers, 818 000 moves: 35 800 000 times `read_link`, every answer one of the two texts; every `symlink_metadata` of the name said “a symbolic link”; every question through the name answered for one of the two trees. No error of any kind.
- **F7. The prototype** (section 16 says what it is). The change of K1 to K4, in a scratch copy of main 40cd2fb. On macOS 27.3.1: the unit tests of `pero-config`, 101 passed and 7 failed, and the seven are tests that count questions (section 9); the frozen targets `config_links` (20), `config_open` (31), `config_secrets` (64), `config_sources` (60) and `preflight_layers` (105) passed. On Linux, in a container on ext4, kernel 7.0.12, 12 processors: the same seven unit tests failed and no other, and `config_links` and `config_open` passed, each of their 24 swap cases with 20 of 20 rounds (`notes.md`, “Design 1”). The prototype stopped each of the seven at its first failed assertion, which is a count. Design review 1 went on from there, on macOS 27.3.1: with the counts of the seven changed, six passed and one still failed, on a result; section 9 has it.

### 2.2 What follows from them

Three behaviours of the system of the runner are named here. Each has its ground beside it.

- **B1. The question for the text of a link that is being replaced by a rename answered, some of the time, with `InvalidInput` and no text.** *Deduced from the code and the log, for case 30.* The refusal of F2 is built in one place, when the second attempt of a read ends as out of date (136 X8), and a first attempt must have ended so too, or with `NotFound`, which nothing in that layout gives. An attempt of that read is out of date only when the look or the open step meets a symbolic link at the walked path (136 X6, X7; 136 X13 needs a folder with the sticky bit, which the layout has not). The walked path ends in a link only when the walk added a link as a part, and the walk adds a part only after `InvalidInput` (F4). The one link of the layout that changes is `k/prod.env`, which the swapper replaces by a rename, so that the name is a link at every moment. So in one call, twice, `read_link` said `InvalidInput` for that name, and right after it `symlink_metadata` or the open said “a symbolic link”.
- **B2. A question that lets the system follow such a link answered, some of the time, with `InvalidInput`.** *Inferred for the cases 27 and 20.* An `Os { code: 22 }` can leave the walk only as the answer of a `symlink_metadata`, because `InvalidInput` from `read_link` is taken for “no link” and never returned. A walked path in which every part is no link names folders and files that nobody moves, and no reason is known why the system should refuse such a path. A walked path that holds `cur` as a part, after B1, is followed through `cur` by the system. F5 gives the two the same root: the lookup through a link calls the routine that `readlink` calls.
- **B3. The question about the entry itself told the truth in that moment.** *Deduced for case 30* (above: “a symbolic link”, twice), *and supported by F3:* in the cases 21, 22 and 24 a `symlink_metadata` that had called the replaced link anything else, or had failed, would have given an answer that those cases do not allow, and none came in 18 000 scans under 49 885 moves; nor in the 100 000 lookups of case 28. F5 fits: `lstat` does not read the text.

One cause explains all four answers; section 3 walks through each.

### 2.3 What is not known

- **N1. Why.** The likely mechanism, by F5: a reader has found the old link, the rename removes it, and the file system then refuses to read the text of the removed link. Nobody here can read APFS or run macOS 26, so this is a reading and not a finding.
- **N2. Whether it is the version of macOS.** The runner differs from the Mac of the loop in the version (26.7.3 against 27.3.1), in the machine (a virtual one, with fewer processors), and in whatever else GitHub sets up. F6 says that this Mac does not show B1 in 35 800 000 questions. It does not say that macOS 26 on this Mac would.
- **N3. How often, and how long.** The log counts no `InvalidInput`. Case 30 needed it twice within one call and met that once in 32 530 calls; case 20 failed at its twelfth call. Whether B1 can hold for many questions in a row for one name is not known; K2 is written for the case that it can.
- **N4. Whether the system of the runner gives other answers that 136 and 137 did not foresee:** an error from `symlink_metadata` for a link that is being replaced, an empty text, or `NotFound` for a name that is there at every moment. Nothing in the log asks for any of them.
- **N5. What the targets do that did not run** (F1).

### 2.4 What would prove or refute it on a system with macOS 26

- The target `config_link_premise` runs on every system on which the check runs. Its case 1 counts, for a name that is a link at every moment, the questions for the text that gave no text. A count above zero on the runner proves B1 directly. A count of zero in its 800 000 calls, with the frozen cases still failing there, refutes N1 as the trigger and leaves B1 standing as F2 forces it; that is the sixth row of V5.
- Its case 3 counts the answers of a question through a link that is being replaced. `InvalidInput` among them proves B2.
- Its case 2 asks the entry itself 800 000 times. One answer that is not “a symbolic link” refutes B3, and with it the change of this task: the case fails and names the answer.
- `probe/race.rs` is one file without dependencies. On any Mac with macOS 26 and a Rust compiler, `rustc --edition 2024 -O race.rs` and `./race <a folder> 4 2000000 2` give in a minute what F6 gave here.
- With the change, the cases 20, 23, 27 and 30 pass on the runner. That is the test of the fix, and nothing short of a run there replaces it.

## 3. The verdicts

| Failure | Verdict | How the answer arose, by the merged code | With K1 to K4 |
| --- | --- | --- | --- |
| Case 30 (`config_links`, a secrets read) | A behaviour of the system of the runner that 136 did not foresee (B1), met by a rule of the product that was written for the systems that 136 measured (F4). The frozen case is right: the name is a link at every moment, so no attempt is out of date and a refusal names nothing true | Section 2.2, B1 | The text is asked again until it comes; the link is followed; the read answers for `own.env` or for `/bin/sh` |
| Case 27 (`config_links`, a lookup) | The same. The frozen case is right: neither tree gives `InvalidInput` | `read_link` for `<t>/cur` gave `InvalidInput`; `cur` became a part of the walked path, and no text was kept for it; the look asked `symlink_metadata` for `<t>/cur/apps/app`, the system followed `cur` in the moment of a rename and failed (B2); the end check had nothing to ask for `cur`, so it held, and the error was returned. On the runner the temporary folder lies behind the link `/var`, so the attempt had kept that one text, and the end check asked that one question, about a link that nobody changes | `cur` is never a part of a walked path; no question goes through it |
| Case 20 (`config_links`, a scan) | The same. The frozen case is right: the answer has the sources of the second tree, one file of it, and two errors that neither tree gives | `read_link` for `<t>/cur` gave `InvalidInput`; every later question of the attempt named a path through `cur` and was followed by the system at its own moment: the listing in the second tree, `b/pero/x.yaml` in the moment of a rename (B2), `b/pero/z.yaml` in the first tree, where it is not; no text was kept for `cur`, so the end check, which asked only for the link `/var` above the temporary folder, held | The same |
| Case 23 (`config_links`, a scan) | The same. The frozen case is right: `a.yaml:2` with `b.yaml:1` is a mix of two trees | The walk of the text of one of the two files got `InvalidInput` for `cur` and let the system follow it, to one tree; the walk of the other got a text for `cur`, kept it, and went to the other tree; at the end the link had the kept text, so the end check held | Both walks have the one kept text of `cur`, and the end check asks for it |

**Each verdict rests on** F2 and F4 and on reading the merged code along the layout of the frozen case. For case 30 that reading leaves no other way. For the other three it leaves no other way that does without a wrong answer of the system for a path without links. Design review 1 walked the same code and puts case 23 beside case 30: two files that both lead through `cur` come out of one attempt in two trees only when their two walks used two texts of `cur`; a kept text is used again, so one of the two walks kept none, and a walk keeps none only on the arm for `InvalidInput`. So case 23 follows from B1 alone, and only the cases 27 and 20 need B2. All four rest on one premise that the log cannot show: the system answers rightly about entries that nobody changes.

**Case 23 is outside the limits that 137 was published with.** 137 H4 lists eight ways to a result of two states. Its design review named two of them as the limits for a link that is replaced by a rename: two links that each go there and back within one attempt (point 5), and one link under two walked paths that is moved twice (point 7). Case 23 has one link that moves, `cur`, under one walked path; the two files are links that nobody moves, and nothing else changes. 137 H1 promises one tree for that, however often the link goes back and forth, and the case holds it to that. The mix is the fault of F4 and no limit of the design of 137.

**No frozen expectation is wrong or too narrow.** Each of the four answers is what the case exists to catch.

**The fault is in the product.** A system may answer `EINVAL` for a `readlink` that it could not carry out; nothing in POSIX says that the error is kept for an entry that is no link. The crate and the function are `pero-config`, `walk_from` in `src/links.rs`; the statement is 136 X3.

**If the runner gives yet another answer.** A failure of a swap case that names an answer is never run again to make it pass (137 T3). The lines of `config_link_premise` in the same log say which premise did not hold, and V5 says what follows for each.

## 4. Decisions

- **D1. An error from the question for the text is never proof that an entry is no link.** After `InvalidInput` the walk asks the entry itself, with `std::fs::symlink_metadata`, and adds the part only when that says so (K1). *Reason:* F4 and B1; 136 G3 and 137 H1, which hold only while no link on the way is followed by the system; the decision of the person of 2026-12-30, that a read behind a link that is replaced gives the old file, the new file or a named refusal.
- **D2. A link whose text did not come is asked again in place, and only after sixteen questions is the attempt out of date.** *Reason:* the frozen cases that allow no refusal. Case 30 of `config_links`, and the cases of `config_open` with a link that is replaced, hold that a read behind a name which is a link at every moment never refuses. Ending the attempt at the first question without a text would turn B1, met twice in a call, into the refusal of 136 X8, which is the very answer of F2. A question that is asked again finds the link that the rename put there. The bound keeps a walk finite on a system or under a writer that never gives the text. Its number is an assumption (A2): N3.
- **D3. After the bound the attempt is out of date, and no error variant and no error text is added.** 136 X8 and 137 E3 and E4 lead it to a second attempt and then to the refusals that exist. *Reason:* `CLAUDE.md`, “Errors”: a new variant breaks every `match`; and a caller can do nothing else with it than with the refusal it has. Design review 1 of 028 asks the same of 028 (its finding 1).
- **D4. One behaviour on both systems, and no branch by system.** The second question is asked on Linux too, where no `InvalidInput` for a link was ever seen (136 M11, 12 000 000 questions on ext4). *Reason:* `CLAUDE.md`, “Platform module”: only `pero-platform` may branch by system, and a rule that holds on every system needs no branch; N2: the cause is not known to be the version, so nothing can be said about which systems are free of it.
- **D5. The order of the questions stays: the text first, the entry after it.** The other order, the entry first and the text only for a link, would cost one question for a part that is no link where this costs two. *Reason for the dearer order:* it adds a question only where the merged walk decided on an error, so on a system that answers as 136 measured, every answer of every walk stays what it was, and the hooks of the unit tests of 136 and 137 fire at the moments they fire at now; and the walk goes wrong only when both questions are wrong one after the other, where the other order rests on `symlink_metadata` alone. The price is in section 9: one `symlink_metadata` for every part of a path, some microseconds for a scan. The code lives until 138 replaces `src/links.rs` by the walk of 028, which has neither order: it holds the entry open.
- **D6. The end check of 137 E2 stays as it is.** A kept link that answers with any error at the end makes the attempt out of date, without a second question. *Reason:* it errs to the safe side, a second attempt, and no frozen case is hurt by it: where the refusal is not allowed the swapper is paced, and an attempt that begins after the one move of a call meets no rename.
- **D7. The questions for a folder’s own entry `.` stay as they are** (136 X4, 137 P8): there `InvalidInput` says that the walked path names a folder that may be searched. *Reason:* the entry `.` of a folder is no link on any system, and the walked path in front of it holds no link.
- **D8. The premises are tested where the check runs, by a target of their own.** *Reason:* the change rests on B1 to B3, which nothing on the machines of the loop shows (F6). A target that asks the system itself turns every run of the check, and first of all the run on the runner, into a measurement, and says in the log which premise failed when a swap case fails. Design review 1 of 028 asks for the same for the primitives of 028.
- **D9. No frozen test changes, and the rounds of the frozen cases on macOS stay 2.** *Reason:* the cases are right (section 3). With the fault, case 20 failed at its twelfth call of 6 000, so the two rounds catch this fault on the runner; what two rounds cannot show, a rare remainder, the 800 000 calls of each premise case and the run of every night add to.
- **D10. The fix is in `pero-config` and is not left to 028.** 028 is in design, 033 and 138 follow it, and main is red now. What this task adds to `src/links.rs` goes when 138 removes the file; section 12 says what stays.

## 5. Interface

No public item changes: no signature, no type, no error variant, no error text, no constant that another crate sees. `Cargo.toml` and `Cargo.lock` do not change.

Private, in `crates/pero-config/src/links.rs`, named so that the statements and the unit tests can speak of it; the developer may shape it otherwise as long as section 6 holds:

```rust
/// The most questions for the text of one entry in one step of a walk (K2).
const MAX_TEXT_ASKS: usize = 16;
```

The border of 137, section 4.4, stays: the trait `Ask` with `text`, `about`, `user` and `list`. The second question of K1 is `Ask::about`. The developer may widen the doubles of the test module by what the unit cases of this task and the two changed tests of section 9 need, and by nothing that changes what a double answers in a test of main: an answer of `about` that a test stages for one question by its number, as a value or as an error (the double of main stages a value by the path alone); a double over built values, which case 47 of 137 has, that answers a question for the text by its number; and a count of the questions of a double, with a number above which the double fails the test (case 25).

The new acceptance target is the folder `tests/acceptance/tests/config_link_premise/`, with `main.rs` and whatever modules its author makes. Cargo finds it by its folder; no manifest changes. Its name sorts in front of `config_links`, so a run that stops at the first failing target has its lines. Its three tests are named:

```text
case_1_a_link_that_is_replaced_gives_one_of_its_texts_within_sixteen_questions
case_2_a_link_that_is_replaced_is_called_a_link_at_every_moment
case_3_what_the_system_answers_when_it_follows_a_link_that_is_replaced
```

It calls no function of `pero-config`. It uses `std`, `tempfile`, `pero_acceptance::wait_for` and `pero_platform::Platform::current()`.

## 6. Behaviour

### The walk

These statements change 136 X3, first point, and what follows from it. Everything else of 136 and of 137 holds as written.

- K1. In 136 X3, when the question for the text of an entry (`std::fs::read_link`) answers with an error of the kind `InvalidInput`, the entry is asked with `std::fs::symlink_metadata`:
  1. An error ends the walk with that error. It is an end like the error of any question: 136 X8 gives a second attempt when its kind is `NotFound` and the walk had read a link, and 137 E5 makes it a result.
  2. An entry that is no symbolic link: the part is added to the walked path, as before.
  3. A symbolic link: nothing is kept and nothing is counted, and the text of the same entry is asked again, by 136 X3 from its start: a text is kept and followed, an error of another kind is treated as 136 X3 and X14 say, and `InvalidInput` leads to this statement again.
- K2. One step of a walk asks for the text of its entry at most 16 times (`MAX_TEXT_ASKS`). When the sixteenth answer is `InvalidInput` and the entry is a symbolic link by K1, the attempt ends as out of date. So one step asks at most 16 times `read_link` and at most 16 times `symlink_metadata` by K1.
- K3. “Out of date” by K2 is what 136 X6 and X13 and 137 E3 call so. For a read of 136 the second attempt follows (136 X8), and a second attempt that ends so is the error `a symbolic link took the place of a part of the path while it was read`. For a scan and a lookup the attempt stops without its end check (137 E3), the second attempt follows (137 E4), and a second attempt that ends so is the error `a symbolic link changed during each of the two attempts to read it`. There is never a third attempt.
- K4. Unchanged, each as its statement says:
  1. 136 X12 and 137 P3: a text that the attempt keeps is the answer, and the system is asked nothing for that entry, neither question.
  2. 136 X9: only a text that is read or used again is counted. A question without a text counts nothing, so a way with 40 links is walked also when every one of them needed a second question.
  3. 136 X13: it is applied after a text came, by whichever question.
  4. 136 X14: `PermissionDenied` from any of the questions for the text is treated as it says.
  5. 136 X4 and 137 P8: the question for a walked path followed by `/.` is asked once; `InvalidInput` means that the folder may be entered, and no question about an entry follows it.
  6. 137 P5 and P6: the look, and the question about an entry of a listing, which asks `symlink_metadata` first and walks the one part only for a link.
  7. 137 E2: the end check asks every kept link once, and any error makes the attempt out of date.
- K5. A path with a NUL byte: `std` answers both questions of K1 with `InvalidInput` without asking the system, so the walk ends at the first part that holds the byte, with an error of that kind. A read, a scan and a lookup return for such a path an error of the kind `InvalidInput`, carried as before. For one shape of path that answer is new: when `..` follows the part with the byte. The merged walk added the part, took the `InvalidInput` that `std` gives for the part followed by `/.` for a folder that may be searched (136 X4), dropped the part again and read what the rest of the path names: a read of `<c>/d/n<NUL>n/../x` gave the file `<c>/d/x`, and a scan and a lookup of such a path answered for the folder without the two parts. With K1 all three refuse such a path with `InvalidInput`, which is how the system answers for it (136 G2). Design review 1 found it and ran it; the design ran it again (section 16).
- K6. 136 X5 and 137 P9 hold with one question more in the list of 136 X5: the system is asked with `read_link`, `symlink_metadata` and `read_dir` and in no other way, every question names a walked path and at most one part more, and no part is added to a walked path unless `symlink_metadata` said of the entry itself that it is no symbolic link.
- K7. The change reads no clock, sleeps nowhere, yields to no thread, starts none, and has no branch by system. `src/links.rs` gains no text `target_os` and no `unsafe`.
- K8. *A path that nobody changes.* Every read, scan and lookup returns what it returned before this task, with two differences: that of 136 G2, point 9, as section 8 adds it, and the path of K5 in which `..` follows a part with a NUL byte, which was read and is refused now. The questions differ: an entry on the way that is no link is asked twice, with `read_link` and then with `symlink_metadata`, where it was asked once. An entry of a listing that is no link is still asked once (137 P6, D7).
- K9. *A link that is replaced by a rename, on a system that answers as B1 to B3 say.* When (a) `symlink_metadata` says of an entry that is a symbolic link at every moment that it is one, (b) `read_link` for such an entry gives one of the texts that the link had during the call or fails with `InvalidInput`, and (c) it does not fail so sixteen times in a row, then 136 G3 and 137 H1 and H2 hold as they are written. When (c) fails, the call may return the refusal of K3, also where a name that is a link at every moment never gave one before. When (a) or (b) fails, nothing is promised; Q1 and Q2 fail then and say so.

### The premise target

- Q1. *Case 1, the text.* In a new temporary folder: a name `p` that is a symbolic link with the text `one`. A swapper makes a link with the other of the texts `one` and `two` under a spare name in the same folder and renames it over `p`, again and again; neither text names anything that exists. A call of the reader asks `std::fs::read_link(p)`. A text is the answer of the call: it must be `one` or `two`. After an error of the kind `InvalidInput` the reader asks `std::fs::symlink_metadata(p)`, whose answer must be a symbolic link, and asks for the text again, as K1 does. The case fails, and names the answer, for: a text that is neither; an error of another kind from `read_link`; an error, or another kind of entry, from `symlink_metadata`; and a call whose sixteenth question for the text gave none.
- Q2. *Case 2, the entry.* The layout and the swapper of Q1. A call of the reader asks `std::fs::symlink_metadata(p)`, whose answer must be a symbolic link; the case fails and names any other answer. After it the call asks `std::fs::read_link(p)` once and only counts the answer: `one`, `two`, no text, or anything else.
- Q3. *Case 3, a question through the link.* In a new temporary folder: the folders `r1` and `r2`, a file `r1/f` of 1 byte and a file `r2/f` of 2 bytes, and a name `cur` that is a symbolic link with the text `r1`. A swapper replaces `cur` by a link with the other of the texts `r1` and `r2`, as in Q1. A call of the reader asks `std::fs::symlink_metadata` for `cur/f`. The answers are counted in five classes: a regular file of 1 byte; one of 2 bytes; an error of the kind `InvalidInput`; an error of the kind `NotFound`; anything else, of which the first is kept in its `{:?}` form. No class fails the case: it is the one case that judges no answer, and it is there for its line. The product asks no such question (K6), and the line says what a system does that is asked one: B2 on the runner, and the fault of 136 M9 on ext4.
- Q4. *Rounds and floors.* A case is 4 rounds on both systems. A round ends when the reader has made 200 000 calls, the swapper 2 000 moves, and the reader has seen both texts in the cases 1 and 2, both sizes in case 3. A round in which that does not come is ended by the watchdog and fails. The swapper is not paced. The cases take turns, one at a time (137 T8).
- Q5. *The lines.* Each case writes one line when it ends, passed or failed, directly to `std::io::stderr()`, which the test runner does not capture, so the line is in the log of a run that passes:

  ```text
  config_link_premise: case 1: <rounds> of 4 rounds passed; <calls> calls, <moves> moves, <one> times the text one, <two> times the text two, <unanswered> questions without a text, at most <run> of them in one call
  config_link_premise: case 2: <rounds> of 4 rounds passed; <calls> calls, <moves> moves, <links> times a symbolic link; the text after it: <one> times one, <two> times two, <unanswered> times none, <other> times anything else
  config_link_premise: case 3: <rounds> of 4 rounds passed; <calls> calls, <moves> moves, <size1> times the file of 1 byte, <size2> times the file of 2 bytes, <invalid> times InvalidInput, <missing> times NotFound, <other> times anything else<first>
  ```

  The numbers are the sums over the rounds that ran. `<first>` is empty when `<other>` is 0, and otherwise `, the first of them: ` and that answer. A case that fails by Q1 or Q2 panics with a message that names the answer, the round and the call, and ends with the words `This failure names an answer: it is never flaky and is never run again`.
- Q6. *The system line.* Once in a run of the target, before the first line of a case, directly to `std::io::stderr()`:

  ```text
  config_link_premise: system <name>, version <version>, build <build>, <n> processors
  ```

  `<name>` is `macos` or `linux`, by `pero_platform::Platform::current()`. On macOS `<version>` and `<build>` are the texts of the `<string>` elements that follow the keys `ProductVersion` and `ProductBuildVersion` in the file `/System/Library/CoreServices/SystemVersion.plist`, read as text. On Linux `<version>` is the content of `/proc/sys/kernel/osrelease` without its line end, and `<build>` is `-`. `<n>` is `std::thread::available_parallelism()`. Whatever cannot be read is written `unknown`. No verdict depends on the line.
- Q7. The target has no `cfg(target_os)` and no `unsafe`, starts no process, uses no network and no clock, and never sleeps. It waits only with `pero_acceptance::wait_for`. Outside its temporary folders it reads the two files of Q6 and nothing else.

### Workspace

- W1. `scripts/check.sh` passes in the task worktree.
- W2. `git diff --exit-code main -- tests/acceptance` names only new files, all below `tests/acceptance/tests/config_link_premise/`.
- W3. `Cargo.toml`, `Cargo.lock` and every `Cargo.toml` of a crate are unchanged. No dependency is added.
- W4. Below `crates/` the branch changes `crates/pero-config/src/links.rs` and no other file. 136 W3 and W4 and 137 W6 hold as written.
- W5. The documentation comment of the module `links` and that of `walk_from` say what K1 to K3 say: that an error from the question for the text does not make an entry a part of the path, that the entry is asked itself, that a link without a text is asked again up to the bound, and why, in one sentence that names this task.
- W6. The documents of 136 and of 137 hold the texts of section 8, each exactly once.

## 7. How it is tested

`test-cases.md` has the cases.

- T1. **The fault cannot be staged from outside.** B1 is an answer of a system that the loop does not have (F6). So no acceptance case of this task makes a link give no text. What tests the fix against the real fault is the frozen cases 20, 23, 27 and 30 of `config_links` on the runner (V1 to V5).
- T2. **Unit tests hold every statement K for certain, on both systems.** A double of `Ask` gives `InvalidInput` for the text of a link, once, fifteen times, sixteen times and always, and the tests say what the walk, a read, a scan and a lookup do then. Four of them stage the answers of F2: with the merged walk they give the refusal, the question through the link and the mix of the log, and with K1 they give one tree.
- T3. **The premise target tests the system, not the product** (D8). Its cases pass on main as it is, on the Mac of the loop and on Linux; they are frozen with the task like every acceptance test. What they hold is that the systems of the loop keep answering as the change assumes, and what they give is the count from the runner.
- T4. A case of the premise target is a swap case in the form that 137 settled (its T1, T3 and T4), with a support module of its own, because test targets share no code: rounds, counted answers, floors, a watchdog that only ends a failing test. Every answer is judged at once. **A failure that names an answer is never flaky and is never run again.**
- T5. No test sleeps, reads the time, uses the network or asserts how long something took.
- T6. *What catches what.*

  | The fault | Caught by |
  | --- | --- |
  | The merged rule: `InvalidInput` from the text makes a part (F4) | The unit cases 20 to 24, for certain, on both systems. The frozen cases 20, 23, 27 and 30 of `config_links`, on a system with B1 only |
  | The attempt ends at the first question without a text, with no question in place (against D2) | The unit cases 20, 21 and 32, for certain. The frozen case 30 of `config_links` and the cases of `config_open`, on a system with B1, by number |
  | No bound: a walk that asks for ever | The unit case 25, whose double fails the test above 1 000 questions, so that the test program does not hang |
  | A question without a text is counted as a link, or something is kept for it | The unit cases 27 and 28 |
  | The question about the entry is asked where it must not be, or its error is lost | The unit cases 26 and 29 |
  | The end check takes a link that gives no text for a link that did not change (against D6) | The unit case 33 |
  | The look no longer ends an attempt for a link that came after the walk asked (137 P5, 136 X8) | The two changed tests of section 9, with their staged answer |
  | The system answers otherwise than B1 to B3 | Q1 and Q2, by number: 800 000 calls each in a run |

  Design review 1 wrote the unit cases 20 to 30 and 32 out against the change and seeded 22 wrong rules into the walk, one at a time. Twenty of them failed at least one planned case, and one more failed two unit tests of main. The last, the rule for the end check in the table above, failed nothing; iteration 2 adds case 33 for it. Case 32 as iteration 1 had it passed under all 22; it got the one observation that shows its one attempt.

## 8. Changed statements of 136 and 137

136 and 137 are closed, and their statements stand in their own files. As 137 did for 134 and 136, the developer of this task writes the new text into those files: a pointer paragraph at the head of each specification, and the new text in the place of the old one, with a mark “(Text of 139: …)” that says what changed. Each change below has its place, its old text and its new text. An old text stands exactly once in its file; that was checked by a program, and `notes.md` says how. A change replaces the old text by the new text and touches nothing else of the line. There are 22 changes in three files: 8 in 8.1, 11 in 8.2 and 3 in 8.3; iteration 2 added 8.1 (h) and 8.3 (c) and widened the new texts of 8.1 (a) and 8.1 (c). They hold from the merge of this task. None of the files is a frozen test. In five of the changes the old text is the start of the new one and therefore still stands after the change, once: 8.1 (b), 8.1 (h), 8.2 (i), 8.2 (k) and 8.3 (c).

### 8.1 `tasks/136-config-open/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the paragraph that starts with the words below, with an empty line before and after it:

```text
Task 137-config-scan-links changed four places of this specification
```

The new paragraph:

```text
Task 139-config-links-macos-26 changed seven places of this specification, and one of them changes what the walk does: X3 no longer takes an error of the kind `InvalidInput` from `read_link` as proof that an entry is no symbolic link; it asks the entry itself and, for a link, asks for the text again. The others follow from it: the fourth finding of section 2, X5, X8, a ninth point of G2, the first sentence of G3, and the point “Time” of section 10. The reason is a run of the check on a runner with macOS 26.7.3, on which `read_link` answered with that error for a link that was being replaced. The old and the new text of each stand in section 8 of `tasks/139-config-links-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 139.
```

**(b) Section 2, the fourth finding.** The end of the line. Old:

```text
what goes astray is the lockless walk through a link, which a path without a link never enters.
```

New:

```text
what goes astray is the lockless walk through a link, which a path without a link never enters. (Text of 139: this is M11, measured on Linux; a probe of 139 saw the same on macOS 27.3.1 in 35 800 000 questions. On a runner with macOS 26.7.3 the question for a link that was being replaced did not always answer: it gave an error of the kind `InvalidInput` and no text. It gave no wrong text. X3 was changed for it.)
```

**(c) X3, the first point.** The whole point. Old:

```text
  - The answer is an error of the kind `InvalidInput`: the entry is there and is no symbolic link. The part is added to the walked path. `std` gives the same kind for a path with a NUL byte, without asking the system; such a path is walked to its end, and the look of X6 then fails with that kind, as the one question of 132 and 134 did.
```

New:

```text
  - The answer is an error of the kind `InvalidInput`: the system gave no text. That alone does not say that the entry is no symbolic link, so the entry is asked with `std::fs::symlink_metadata`. An error ends the walk with that error. An entry that is no symbolic link: the part is added to the walked path. A symbolic link: nothing is kept or counted, and the text is asked again, by this statement from its start; when the sixteenth question for the text of this part is answered so too, the attempt ends as out of date (X8). `std` gives the kind `InvalidInput` for a path with a NUL byte, to both questions and without asking the system; the walk of such a path ends at the first part that holds the byte, with that kind, as the one question of 132 and 134 did. (Text of 139: the whole point. The old one read “the entry is there and is no symbolic link. The part is added to the walked path”, and walked a path with a NUL byte to its end, where the look of X6 failed with the same kind. One answer changed with that: a path in which `..` follows the part with the byte was read as if the two parts were not there, because X4 took the `InvalidInput` that `std` gives for the part followed by `/.` for a folder that may be searched; it is refused now with that kind, as the system refuses it. On a runner with macOS 26.7.3 `read_link` gave this error for a link that was being replaced by a rename; the walk then took the link for a part, and the system followed it.)
```

**(d) X5.** One clause. Old:

```text
the questions of X13 and X14 are asked with `std::fs::symlink_metadata`, which follows no link at the last part.
```

New:

```text
the questions of X13 and X14, and the question about the entry in X3, are asked with `std::fs::symlink_metadata`, which follows no link at the last part. (Text of 139: the question of X3.)
```

**(e) X8.** One clause. Old:

```text
the first ended as out of date, in the walk (X13), at the look (X6) or at the open (X7);
```

New:

```text
the first ended as out of date, in the walk (X3 or X13; text of 139: X3), at the look (X6) or at the open (X7);
```

**(f) G2, a ninth point.** A new line directly under the line that starts with the words below:

```text
  8. *A folder that may not be searched, named with a `/` at its end,
```

The new line:

```text
  9. *An entry that the system calls a symbolic link and whose text it does not give.* When `read_link` answers with an error of the kind `InvalidInput` for an entry of which `symlink_metadata` says that it is a symbolic link, sixteen times in a row and in both attempts, the read is refused with the error of X8, where the read as it was merged took the entry for no link and let the system follow it. The design knows no file system on which a path that nobody changes has such an entry. (Text of 139: the whole point.)
```

**(g) G3, the first sentence.** Old:

```text
A link is read at one moment, whole: its text is the one before or the one after the rename, never a part of either and never empty (M11).
```

New:

```text
A link is read at one moment, whole: a text that the system gives is the one before or the one after the rename, never a part of either and never empty (M11). The system may give none while the link is replaced; the walk then asks again (X3). (Text of 139: “a text that the system gives” for “its text”, and the second sentence.)
```

**(h) Section 10, “Time”.** One clause; the note is added behind it, inside the point. Old:

```text
the walk asks one question for every part of the path and of every link text, and the look asks one more.
```

New:

```text
the walk asks one question for every part of the path and of every link text, and the look asks one more. (Text of 139: by X3 as 139 changed it, the walk asks a second question, `symlink_metadata`, for every part that is no link. The times of this point were measured before that and were not measured again; section 9 of the specification of 139 says what the added questions cost.)
```

### 8.2 `tasks/137-config-scan-links/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the paragraph that starts with the words below, with an empty line before and after it:

```text
The words of 134 and of 136 are used as they stand there.
```

The new paragraph:

```text
Task 139-config-links-macos-26 changed ten places of this specification. None changes a statement of the scan or of the lookup themselves; they follow from the change of 136 X3, by which a walk no longer takes an error of the kind `InvalidInput` from `read_link` as proof that an entry is no symbolic link: E3 names one more way in which an attempt is out of date, G3 and section 10 count one `symlink_metadata` more for every part of a path that is no link, and T5 says on which macOS its numbers were measured. The old and the new text of each stand in section 8 of `tasks/139-config-links-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 139.
```

**(b) E3.** The words in brackets. Old:

```text
(P5; 136 X13: an entry that was a link and is none any more)
```

New:

```text
(P5; 136 X13: an entry that was a link and is none any more; 136 X3, text of 139: an entry that the system calls a link and whose text it did not give in sixteen questions)
```

**(c) G3, the questions of one attempt.** Old:

```text
one attempt asks `p` times `read_link`, one `symlink_metadata` for the folder,
```

New:

```text
one attempt asks `p` times `read_link` and, after each of them, one `symlink_metadata` for the same part (136 X3; text of 139), one `symlink_metadata` for the folder,
```

**(d) G3, against main.** Old:

```text
Against main that is `p` questions more for a scan and none more for a file.
```

New:

```text
Against main that is `2p` questions more for a scan (text of 139: `2p` for `p`) and none more for a file.
```

**(e) G3, a link on the way.** Old:

```text
one `read_link` for the link and one for every part of its text;
```

New:

```text
one `read_link` for the link and one for every part of its text, with one `symlink_metadata` more for every part of the text that names an entry which is no link (text of 139);
```

**(f) G3, the lookup.** Old:

```text
one `read_link` for every part of the candidate, one `symlink_metadata`, and one `read_link` more for the folder that is found.
```

New:

```text
one `read_link` for every part of the candidate, one `symlink_metadata` more for every part of it that is there and is no link (text of 139), one `symlink_metadata`, and one `read_link` more for the folder that is found.
```

**(g) Section 10, “Questions, for a folder without links on its way”.** Old:

```text
A scan asks one `read_link` for every part of the text of the space folder, and nothing more than main for a source or a file: with a space folder of 5 parts, 108 questions where main asks 103 for one source with 100 workflow files, and 258 where main asks 253 for 50 sources with 2 files each.
```

New:

```text
A scan asks one `read_link` and one `symlink_metadata` for every part of the text of the space folder, and nothing more than main for a source or a file: with a space folder of 5 parts, 113 questions where main asks 103 for one source with 100 workflow files, and 263 where main asks 253 for 50 sources with 2 files each. (Text of 139: the `symlink_metadata` for every part, 113 for 108 and 263 for 258. The probe counted 108 and 258; the new numbers follow from them and from 136 X3.)
```

**(h) Section 10, “Questions, with links”.** The end of the point. Old:

```text
10 questions more for a text of 6 parts.
```

New:

```text
10 questions more for a text of 6 parts, and by the text of 139 one more for every part of the text that names an entry which is no link, 16 at most.
```

**(i) Section 10, “Time, nothing moved”.** The end of the point. Old:

```text
the lookup asks one question for every part of every candidate, where main asks one for the whole candidate.
```

New:

```text
the lookup asks one question for every part of every candidate, where main asks one for the whole candidate. (Text of 139: the times of this point were measured before 139 added the `symlink_metadata` after a `read_link` that gave no text. They were not measured again; section 9 of the specification of 139 says what the added questions cost.)
```

**(j) Section 10, “When”.** One clause. Old:

```text
therefore asks one question more for every part of the path of its space folder in half a minute, 4 to 13 in the probe, some microseconds;
```

New:

```text
therefore asks two questions more for every part of the path of its space folder in half a minute, 8 to 26 for the 4 to 13 parts of the probe, some microseconds (text of 139: two for one);
```

**(k) T5.** The end of the statement. Old:

```text
no such answer in 33 100 000 scans, 49 500 000 lookups and 9 700 000 reads.
```

New:

```text
no such answer in 33 100 000 scans, 49 500 000 lookups and 9 700 000 reads. (Text of 139: the macOS of these runs was 27. On a runner with macOS 26.7.3 the cases 20, 23, 27 and 30 each met an answer that is not allowed, in the first run of the target there; 139 has the cause, and the change of 136 X3 that answers it.)
```

### 8.3 `tasks/137-config-scan-links/test-cases.md`

**(a) Case 41, the scans.** Old:

```text
(a) `read_link` exactly `p` times, once for each part of the text; `symlink_metadata` 7 times: the space folder, its entry `pero`, and the five workflow files; `read_dir` once. (b) `read_link` `p` times; `symlink_metadata` 14 times: the space folder, its entry `pero`, three entries, their three entries `pero`, six files; `read_dir` 4 times.
```

New:

```text
(a) `read_link` exactly `p` times, once for each part of the text; `symlink_metadata` `p` + 7 times: once after the `read_link` of each part of the text (136 X3; text of 139), the space folder, its entry `pero`, and the five workflow files; `read_dir` once. (b) `read_link` `p` times; `symlink_metadata` `p` + 14 times: the `p` of (a), the space folder, its entry `pero`, three entries, their three entries `pero`, six files; `read_dir` 4 times.
```

**(b) Case 41, the lookup.** Old:

```text
one for every part of the second, one `symlink_metadata`, and one `read_link` for the folder followed by `/.`.
```

New:

```text
one for every part of the second, one `symlink_metadata` after the `read_link` of every part of a candidate that is there (text of 139), one `symlink_metadata` for the look, and one `read_link` for the folder followed by `/.`.
```

**(c) Case 42, the starting state.** The last sentence of the cell. Old:

```text
A hook that replaces the file `g` by a link directly after the `read_link` for it
```

New:

```text
A hook that replaces the file `g` by a link directly after the `read_link` for it, and a double that answers the first question about `g` with “a regular file” (text of 139: the staged answer. By 136 X3 as 139 changed it, the walk asks about an entry whose text did not come; without the staged answer the walk itself would find the link and follow it, and `path` would return the place of the file behind it. With it the walk takes `g` for a file, as it did when the hook alone was enough, and the look is the first to meet the link: the case of P5 and E3)
```

The expected result of the case does not change: “`g`: the walk found a file and the look finds a link: “out of date”, and no error”. Its words for `l`, “one `symlink_metadata`, then the walk of the one part, then one look”, hold too; the walk of the one part has one question more in it, the one of 136 X3 about the file that the text names.

## 9. The frozen tests, the unit tests that change, and the cost

**No frozen line changes** (D9, W2). The freeze of this task is the new folder `tests/acceptance/tests/config_link_premise/` and nothing else. The frozen targets that call the walk, `config_links`, `config_open`, `config_sources`, `config_secrets` and `preflight_layers`, look at results and never at the questions, and K8 leaves every result on a path that nobody changes as it was, but for its two differences, which no frozen case has. The swap cases of `config_open` in which a regular file and a link take turns under one name (its cases 22 and 23) get a link followed in the first attempt where the merged walk needed the second; both are among their allowed answers. F7: the five targets passed against the prototype on macOS 27, and the two with swap cases on Linux on ext4.

**Seven unit tests of `src/links.rs` change, and none of them in what it expects a call to return** (F7). They are the tests of 136 and 137 that list every question about an entry, or count them. Five change in numbers and lists of questions alone. Two also change in what they stage, so that what they expect stays; the two paragraphs under the table say why.

| Unit test | What changes |
| --- | --- |
| `a_scan_and_a_lookup_without_links_ask_what_is_counted_and_nothing_at_their_end` (137, case 41) | The numbers of section 8.3: `p` + 7 and `p` + 14 questions about an entry for the two scans, and 2`p` + 2 for the lookup, of which the last is the look. A question about an entry may now name a part of the text of the folder, where every one named a path below the folder |
| `the_question_about_an_entry_asks_once_for_what_is_no_link_and_walks_a_link` (137, case 42) | Its two lists of the questions for the link `l` gain one `symlink_metadata` each, for the file that the text names, in front of the look. Its last part gets one staged answer, 8.3 (c), and keeps its expectation, `Err(Halt::OutOfDate)` |
| `a_lookup_whose_link_changed_is_made_a_second_time_and_then_refused` (137, case 46) | The folder that is found is asked about twice in an attempt: by K1 and by the look |
| `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again` (136) | Its second part stages what B1 is, `InvalidInput` for the text of an entry that is a link, at every question: the error is the one it expects, after 32 questions for the text where it expected 2. Its first part, a file that is replaced by a link right after the first question, now ends in one attempt; its two expectations hold, and case 32 adds the observation of the one attempt to it. It gets a third part, below |
| `a_link_of_another_user_at_the_last_part_of_a_shared_folder_is_refused`, `an_own_link_in_a_shared_folder_is_followed`, `a_link_that_may_not_be_read_is_named_and_a_closed_folder_is_not` (136) | The list of the entries that were asked about gains the parts of the path that are no link |

**The test of case 42 of 137 keeps its expectation by one staged answer** (design review 1, finding 1). Its last part replaces the file `g` by a link directly after the question for the text of `g` and expects `Attempt::path` to end as out of date: the walk found a file, and the look finds the link. With K1 the walk asks about `g` after that question, finds the link, asks for the text again and follows it, and the call returns the place of `<c>/d/f`. That is K1, point 3, and it is right. What no longer holds is that the hook alone puts the link between the walk and the look. The review ran it: with the seven tests changed in their counts alone, 122 unit tests passed and this one failed, at that assertion. So the test gets the staging that its case now needs, and nothing of what it expects changes:

- The double answers the first question about `g` with “a regular file”: an answer of the kind of a regular file, with whatever the test likes in its other fields. Every later question about `g` is answered by the system.
- The walk therefore takes `g` for a file, as it did on main, and the look, which is the second question about `g`, meets the link: `Err(Halt::OutOfDate)`.

The staged answer stands for a link that comes under the name after the walk asked about the entry and before the look, which a hook after a question for the text can no longer place. So 137 P5 and E3, a link at the look of an attempt, keep the unit case that names them, case 42 of 137, with one clause more in its starting state (8.3 (c)). The function that decides on the second attempt has its own case, 43 of 137, which this task does not touch. Ran, by the review and again by this design: with that staging every unit test passes.

**The test of 136 gets a third part.** Its first part was the one unit test that drove a read through “the walk found a file, the look found a link, the second attempt follows it” (136 X8, case (a)) from end to end, and with K1 that part ends in one attempt. The third part drives it again, with the staging of case 42:

- In `c`: the files `one` and `two`, and `p`, a hard link to `one`. A hook replaces `p` by a link with the text `two`, by a rename, directly after the first question for the text of `p`. The double answers the first question about `p` with “a regular file”, and every later one by the system.
- `open_file` of `<c>/p` returns the bytes of `two`, after two attempts: the text of `p` was asked 2 times, once in each attempt; `p` was asked about 2 times, by the walk and by the look of the first attempt; and the entry `c`, the last part of the text of `c`, was asked for its text 2 times.

Ran by this design (section 16): the part passes with the change. On the rule of main it fails at the questions about `p`, of which main asks one.

The developer makes these changes and lists each in `notes.md` with the statement that asks for it. No expectation of a result changes in any of the seven: a number or a list of questions changes as 8.3 and the table say, and a starting state changes in the two tests named above and nowhere else. A unit test of main whose expected result would have to change, in these seven or in any other, is a finding against this specification and is not changed.

**Cost.** No dependency, no memory that outlives a step of a walk, no descriptor.

- *Questions.* One `symlink_metadata` more for every part of a walked path that is no link: for a scan, one for every part of the text of the space folder, 113 questions where 137 had 108 and main 103 for a source with 100 workflow files; for a lookup and for a read of a file, one for every part of the path. An entry of a listing that is no link costs one question, as before. A link costs what it cost, and one more for every part of its text that is no link.
- *Time.* Not measured. By the times of 137, section 10, one question costs about a third of a microsecond on ext4 and somewhat over one on APFS. A scan of 100 workflow files grows by five questions in 108. A lookup with two roots, 5.6 microseconds on ext4 and 19.4 on APFS in the probe of 137, asks about as many questions again and should come to about 10 and 35 microseconds. A lookup runs when a step starts, beside the start of a process; a scan runs every half a minute. An idle daemon makes no lookup. The lightness budget is not touched.
- *On a system with B1.* Each question without a text costs two more. At the bound, one step of a walk asks 32 questions and the call makes its second attempt.

## 10. Files and the crate

The task owns the crate `pero-config`.

The developer changes:

| File | What |
| --- | --- |
| `crates/pero-config/src/links.rs` | K1 to K7 in `walk_from`, the constant of section 5, the comments of W5, the unit tests of `test-cases.md`, and the seven unit tests of section 9 |
| `tasks/136-config-open/spec.md` | Section 8.1 |
| `tasks/137-config-scan-links/spec.md`, `test-cases.md` | Sections 8.2 and 8.3 |
| `tasks/139-config-links-macos-26/notes.md` | What was done |

The acceptance test author adds `tests/acceptance/tests/config_link_premise/` and a list of its tests in `notes.md`.

The design leaves in the task folder, beside its two files: `notes.md` with the sections “Design 1” and “Design 2”, and the folder `probe/` with the one program of F6 and its output. The program is one file without a manifest, no part of the workspace, and nobody changes it after the design. The design also adds the section `## 139-config-links-macos-26` to `docs/open-questions.md`.

Nothing else is touched. In particular: `crates/pero-config/src/sources.rs`, `workdir.rs`, `secrets.rs` and `error.rs`; everything below `crates/pero-platform/`; every other target under `tests/acceptance/tests/` and `tests/acceptance/src/`; every `Cargo.toml` and `Cargo.lock`; `scripts/`, the workflow files, `clippy.toml` and `CLAUDE.md`.

## 11. The run on macOS 26

The loop has no macOS 26. The first run of the fix against the fault is on the runner of GitHub, and the task is pushed once (`CLAUDE.md`, “Push once per task”). These statements say when a run counts, what the publish session does on each outcome, and how a run decides. They stand on two decisions that the main session took after design review 1:

- *The flag.* The main session changes `scripts/check.sh` itself, through its own pull request, as the setup task `005-check-no-fail-fast`: the test step becomes `cargo test --workspace --locked --no-fail-fast`, for both systems. It is merged before this task is published. With it a run goes through every target and every package whatever fails, ends red when anything failed, and Cargo names the targets that failed in one list at the end of the step. Without it a premise case that fails would hide `config_links` and `config_open`, which sort behind it.
- *The start.* `gh workflow run` is not among the commands that `.claude/settings.json` allows, and nobody changes the settings for it. The publish session issues the command, and the person approves it at the prompt, as with the push.

**What is on record.** Read with `gh run list --workflow check-macos.yml` and `gh run view` on 2026-12-31, by design review 1 and again by this design. The workflow has three runs, all scheduled:

| Created, UTC | What happened |
| --- | --- |
| 2026-12-29 11:18 | It waited 10 minutes for a runner, ran, and passed |
| 2026-12-30 10:55 | It got no runner: its one job has no step and was cancelled after 15 minutes, and the run reads `failure` |
| 2026-12-31 11:15 | It ran and failed: the run of F1 |

The workflow file names 03:17 UTC for the nightly run; GitHub created the three between 10:55 and 11:18. All runs of the workflow are in one group with `cancel-in-progress`, so a new run ends one that is in progress, whichever branch either is for. The job has a limit of 30 minutes.

- V1. *Before the push,* everything that can be known locally is known: `scripts/check.sh` is green in the worktree, on macOS 27; the integration tester has run `config_link_premise`, `config_links` and `config_open` and the unit tests of `pero-config` on Linux on ext4 in a container (case 52), because the swap cases of Linux catch only by number and only there (137 T7); and the lines of the premise target of both systems are in `integration-N.md`. The flag is there: after the publish session has updated the branch with main, the test step of `scripts/check.sh` has `--no-fail-fast`. When it has not, 005 is not merged yet; the session stops before the push and reports that.
- V2. *The publish session and the run.* The session does what `CLAUDE.md` gives it: it updates the branch, runs the check, pushes once, opens the pull request and waits for the check on Linux. For this task the main session gives it one job more, in words, when it starts it: the run of `check-macos` for the pushed branch, by the five points below. It reports the Linux check and that run together. No other role session starts a workflow run.
  1. *When a run counts.* The step that runs `scripts/check.sh` is the step `Build, formatting, linter and tests` of the job `check (macos-latest)`. A run **ran** when that step started and ended by itself: `gh run view <id> --json status,conclusion,jobs` shows it with the conclusion `success` or `failure`. A run **did not run** when that step never started: the job has no step, as on 30 December; a step in front of it failed, so that it is `skipped`; or the run was cancelled before it. A run was **cut off** when the step started and did not end by itself: its conclusion is neither `success` nor `failure`, as when a newer run of the group ended it or the limit of the job did. Where the record leaves open whether a cancelled step had started, its log decides: the script writes `==> dashboard: install` first, and a step without that line never started. The conclusion of the run as a whole decides nothing here: the run without a runner reads `failure`.
  2. *Before a start,* two things hold. The time, read with `date -u`, is not between 10:30 and 12:00 UTC, the hour and a half around the times at which the nightly runs were created. And `gh run list --workflow check-macos.yml --limit 10 --json databaseId,status,event,headBranch,createdAt` shows no run whose status is other than `completed`; when it shows one, the session waits until that run is completed and looks again. It cancels no run.
  3. *The start* is `gh workflow run check-macos.yml --ref task/139-config-links-macos-26`. The command waits for the person. The session issues it once for a start; it does not rephrase it, wrap it or issue it again while it waits. A start that the person refuses is reported, and the outcome is “no run ran” (V5).
  4. *The wait.* The session finds the run with `gh run list --workflow check-macos.yml --branch task/139-config-links-macos-26 --event workflow_dispatch --limit 1 --json databaseId,status,createdAt` and looks at it with `gh run view` until its status is `completed`. When it is not completed 45 minutes after it was created, which is the 15 minutes after which the run without a runner ended and the 30 minutes of the job, the session stops waiting, cancels nothing, and reports the id as a run that is still waiting. It makes no further start then, because a start would end that run; the outcome is “no run ran”, and the main session looks at that run later.
  5. *A second and a third start.* A run that did not run is no result. The session starts the workflow again, by the points 2 and 3, at most two times more: three starts in all, each approved by the person, and none at or after the first 10:30 UTC that follows the push. A run that was cut off is read first: when its log shows a failure, it is reported as a run that ran; when its log holds the three `test result` lines of V4 without a failure in front of them, it is reported as a run that ran and was cut off behind them; otherwise it showed nothing and is started again like a run that did not run, within the same three starts. A run that ran is never started again, whatever it shows: a failure that names an answer is never run again to make it pass (137 T3). The session uses neither `gh run rerun` nor `gh run cancel`.
- V3. *What is reported,* for every start: the id of the run, the commit, and which of the three kinds of V2 it was. From a run that ran:
  1. The conclusion of the step `Build, formatting, linter and tests`, and whether the steps of the script in front of its tests passed: the dashboard, the formatting, the linter and the build.
  2. The four lines of `config_link_premise` (Q5, Q6), word for word.
  3. The `test result` lines of `config_link_premise`, `config_links` and `config_open`.
  4. The list of the targets that failed, as Cargo prints it at the end of the test step, under its line `error: … failed`; or that there is none. With the flag this list is whole: the run went through every target and every package.
  5. For every target that failed: its `test result` line and every line of it that names an answer.

  The main session copies the four lines of the premise target to the board, for 028.
- V4. *The condition of merge.* The task is merged when the Linux check is green and one run of `check-macos` on the pushed branch ran with `config_link_premise`, `config_links` and `config_open` passed: each of their three `test result` lines says `ok`, with no test failed and, for `config_links`, 20 passed. What other targets did in that run is no part of the condition (V5). When no run showed the three targets either way, the task is merged on the Linux check alone. It then stays open on the board, and the first nightly run on main that ran decides: when it shows the three targets passed, the task is closed. No run showed them when three starts did not run, a start was refused, a run is still waiting, the first 10:30 UTC after the push has come, or the run that ran failed in front of its tests (V5).
- V5. *What follows each outcome.* A run that ran is read by what its log shows, and nothing is run again to make it pass. This design sends nothing back to design by itself: `CLAUDE.md`, “Findings and limits” and “Push once per task”, says what follows a finding, and the last column names the finding and what development can do about it.

  | Outcome | It means | What follows |
  | --- | --- | --- |
  | A run ran, the three targets passed, and no target failed | The fix held on that system in that run | V4 is met; the task is merged. V6 |
  | A run ran, the three targets passed, and another target or package failed | A fault of other merged code on that system, which this task leaves as it is on main; or, for a target that reads through the walk, an effect of this change | V4 is met; the task is merged. Each such target gets a top-priority fix task of its own (`CLAUDE.md`, “Tests”); section 13 has the one that is foreseen. Such a task starts by comparing with a run of `check-macos` on main from before this merge that had the flag: a target that failed there too is a fault of main as it was, and one that passed there points at this change |
  | `config_link_premise` case 2 failed: `symlink_metadata` gave something else than a link | B3 does not hold there, and the change rests on it (A3) | No merge. A finding, P1, against K9 and A3, which development cannot close: no code within this specification answers it. The main session decides between the one return to design and a block. For a designer then: the other order of D5 falls with B3 too, and what is left is not to trust a question by a path at all, which is 028 |
  | `config_link_premise` case 1 failed with a call of sixteen questions without a text | B1 can last (N3) | No merge. A finding, P1, against K2 and A2, the bound: development cannot close it, as above. The line of case 1 has the longest run of such questions |
  | `config_link_premise` case 1 failed with another text or another error | A fourth behaviour of that system (N4) | No merge. A finding, P1, against K9, with the answer: as above |
  | The premise target passed, and a case of `config_links` or `config_open` names an answer | The change as it was built does not cover that answer | No merge. A finding, P0 or P1, with the answer and the lines of the premise target; `<unanswered>` of case 1 says whether B1 was met in that run at all. It goes to development, which says whether the code does what K1 to K4 say. When it does, the specification does not cover the answer, development cannot close the finding, and the main session decides as above |
  | A run ran, and the step failed in front of its tests: in the dashboard, the formatting, the linter or the build | Nothing about the fix. The local check and the Linux check passed that part, so it is a matter of the runner | No further start. The lines of the failed part are reported. For the merge it is the next row: no run showed the three targets. When a run on main fails in that part too, that is a red main with a task of its own |
  | No run ran | Nothing is known of that system | V4: the merge on the Linux check, the task open on the board, and the first nightly run on main that ran decides |
  | After the merge: a nightly run on main that ran shows the three targets passed | The fix held there | The task is closed on the board, if it was open. V6 for the rest of that run |
  | After the merge: a nightly run on main that ran is red in one of the three targets | A red main (`CLAUDE.md`, “Tests”) | A new top-priority fix task, with the four lines of the premise target and the lines that name an answer as its facts; this task is closed with a pointer to it. A merged task has no design step to go back to. The third to the sixth row say what such a task starts from |

- V6. *Main is green on macOS again* when a run of `check-macos` on main passes as a whole. This task alone may not get there: see section 13.

**The main session and this task.** Each point is the main session’s own work, through its own pull request where a file changes; none is made by this task.

1. *Decided: the flag,* as the setup task `005-check-no-fail-fast` (above). Without it the run of F1 said nothing about 39 targets and about the unit tests of every crate after the acceptance crate, and every further fault on that system would cost one nightly run and one fix task to find. One run of `check-macos` on main, started as soon as the flag is merged, shows what else is red on macOS 26 while this task is in work. It is also the run that the second and the seventh row of V5 compare with.
2. *Decided: who starts the run* (above). The job is given to the publish session in words, with V2 to V4.
3. *Asked, optional: one step in `.github/workflows/check-macos.yml`, in front of the step that runs the check,* which prints the system: `sw_vers`, `sysctl -n hw.ncpu`, `mount` and `df -h "$TMPDIR"`. The premise target prints the version and the processors itself (Q6); the step adds the file system of the temporary folder.
4. *A thing to decide with the person:* the workflow asks for `macos-latest`, and the run of F1 got macOS 26. When GitHub moves that label to macOS 27, nothing in the loop runs macOS 26 any more, and nobody will notice. If macOS 26 is a system that Pero supports, the workflow should name it.
5. *The rows of section 13.*

## 12. What 028, 033 and 138 take from this task

Nothing is built twice. This task changes one arm of one function in a file that 138 removes; what lasts is the finding, the rule and the instrument.

**What 028 may take, as fact, as rule and as test:**

1. *The fact.* B1 is deduced from the code and the log (section 2.2), B2 is inferred, B3 is deduced for one case and supported by four; N1 to N5 are open. The reviewer of 028 reached B1 from the same log, for case 30; this design tested it against all four failures, and it explains each (section 3).
2. *The rule.* **A failed read of a link’s text never proves that an entry is no link.** Whether an entry is a link is asked of the entry itself: here with `symlink_metadata`, in 028 with what the open handle is. Where the two disagree, the walk asks again in place, and after a bound the attempt is out of date; no error variant is needed for it (D1 to D3). Statement W3 of 028 has the rule of F4 today.
3. *A consequence for a walk that holds links open.* By F5, `freadlink` on macOS calls the same routine of the file system as `readlink` does. If N1 is right, a handle on a link that a rename has replaced since may refuse its text for as long as it is held: asking the same handle again would not help, and “in place” must mean a new open by the name. This is a reading, not a measurement; 028 has to test it where it can be tested, which is the runner.
4. *The instrument.* The form of `config_link_premise`: a target that calls the primitives alone, judges each answer, writes one line for each case and one for the system, directly to standard error, and sorts by its name in front of the targets that use the primitives. 028 needs its own, for its own primitives: the open of a link without following it, the text by the handle, the question about the handle.
5. *The run.* V1 to V5: a run of `check-macos` on the pushed branch as a condition of the merge. A run that ran is read and never repeated; a run that did not run is no result and is started again, with three starts at most.

**033** builds the attempt of many walks on the walk of 028 and inherits the rule through it.

**138** replaces `src/links.rs` by calls of `pero-platform`. The unit cases of this task move with what they test or go with the file, as 138 decides; its design must keep K1 to K3 held for certain by a test of the walk it calls. The frozen cases of 136 and 137 survive the swap unchanged, and so does `config_link_premise`, until a task removes it through its own specification review: after 138 the product no longer asks `read_link` by a path.

**What main does in the meantime:** it runs the walk of 136 and 137 with K1 to K4.

## 13. Split, and tasks elsewhere

The task fits one pull request: one arm of one function, about 25 lines by the prototype, its unit tests, the numbers of seven unit tests, one small acceptance target, and marked changes of three documents. It is not split.

Tasks elsewhere, in the form of the board. The first is opened only when a run shows the failure, and its id is a suggestion; the second is the main session’s own and has its id from there.

| Id | Part | Scope | Depends on | When |
| --- | --- | --- | --- | --- |
| `031-platform-open-follow-macos-26` | Platform | `pero_platform::open_regular` with `LastLink::Follow` lets the system follow the last link. By B2 that open can fail with `InvalidInput` on a system like the runner while the link is replaced, and the frozen cases 24 and 25 of `platform_open` allow, for a link that is replaced by a rename, the first file, the second file, and on Linux a folder. They did not run on the runner (F1). No product code calls `open_regular` with `Follow` since 136: the two reads walk the path themselves and open with `Refuse`. So the task is a question of what the function promises: it widens the frozen expectation by the answer that was seen, as 026 did for Linux, or it takes `Follow` out of the function, if 028 leaves it no caller. A prediction by reading; nothing ran | 139 for the facts | Only when a run on macOS 26 shows the failure |
| `005-check-no-fail-fast` | The main session, setup | The flag `--no-fail-fast` in the test step of `scripts/check.sh` (section 11). Decided by the main session after design review 1, and its own work | Nothing | Merged before this task is published (V1) |
| (no id) | The main session | The optional step in the macOS workflow that prints the system, and the question of the runner label (section 11, points 3 and 4) | Nothing | When convenient |

Other targets that did not run on the runner (`wrapper_links`, `platform_mode` and the rest) call no walk of `pero-config`. Nothing is predicted for them; a run with the flag says what they do.

## 14. Known limits

- **The fix was never run against the fault.** It is written from a log (T1). V1 to V5 are the way to the first run.
- **A refusal is possible where none was before,** on a system on which B1 lasts for sixteen questions in a row, in both attempts of one call (K9). The frozen cases that allow no refusal fail then, and say so.
- **An entry that is always called a link and never gives its text** is refused after two attempts with the error of 136 X8 or of 137 E4, whose words speak of a link that changed (136 G2, point 9). No such file system is known.
- **The end check is not asked twice** (D6). On a system with B1 a scan or a lookup under a swapper that never rests ends with the refusal of 137 E4 somewhat more often than elsewhere.
- **Every place in the workspace that lets the system follow a link which may be replaced is as it was.** By B2 such a question can fail with `InvalidInput` on a system like the runner while a link on its path is replaced, where 136 M9 knew only the fault of Linux on ext4. None of these places is on the way of a scan, of a lookup or of the two reads, and none gets a row on the board before a run shows a failure. The list, as design review 1 completed it, for 028 and for the reader of a later log:
  - `pero_platform::open_regular` with `LastLink::Follow`, which no code of the product calls since 136 (section 13).
  - The questions of layer 2 below a working directory (137, section 11, task 224), and the wrapper until 125.
  - `crates/pero-config/src/file.rs` and `spaces.rs`: `std::fs::metadata` of the settings files and of the entries of the settings folder, which 136 left as they are.
  - `crates/pero-platform/src/mode.rs`: `set_socket_mode` of task 018 refuses a link at the last part and lets the system follow the links of the folders above the socket.
  - `crates/pero-ops/src/prune/root.rs`: `std::fs::metadata` and `std::fs::canonicalize`, in the checks of the data root before a cleanup.
  - `crates/pero-state/src/file/io.rs`: `std::fs::metadata`.
  - `crates/pero/src/backend.rs`: `Path::is_dir` of a space folder.

  The reading “`InvalidInput` means no link” is a second matter, and it lived in `walk_from` alone: `std::fs::read_link` is called in one other place of the product, for `/proc` on Linux in `pero-platform`, which is no link that anybody replaces. This task changes all of it.
- **What 136, section 14, and 137 H4 list** holds unchanged.

## 15. Assumptions, and what is for the person

The concept says “Linux and macOS only” and names no version of either. `docs/open-questions.md` has these under `## 139-config-links-macos-26`.

- **A1.** macOS 26 is a system that Pero runs on, like every macOS that the check runs on. The fix is no special case for it (D4).
- **A2.** The bound of K2 is 16. It is not measured: nothing here shows B1. It is large beside what the log lets one guess (N3) and small beside a second attempt.
- **A3.** `symlink_metadata` tells the truth about an entry that is being replaced (B3). The change rests on it, and Q2 tests it wherever the check runs.
- **A4.** The second question is asked on every system, at the price of section 9 (D4, D5).
- **A5.** The refusal after the bound uses the errors that exist (D3).
- **A6.** A target that tests the system and not the product belongs to the acceptance tests of the task whose change rests on it (D8), and one of its cases judges no answer (Q3).
- **A7.** The numbers of V2 and V4: a run counts when the step of the check started and ended by itself; three starts in all; a wait of 45 minutes for a run; no start between 10:30 and 12:00 UTC or while another run of the workflow is queued or in progress; and the merge on the Linux check when no run ran by the first 10:30 UTC after the push. `CLAUDE.md` has no rule for a run of that workflow as a condition of a merge; the main session decided that this task has one, and the numbers are read from the three runs on record and from the entry of 2026-12-28 in `docs/open-questions.md`, by which a macOS job without a runner was cancelled after 15 minutes.

**For the person:**

1. *The first real test of this fix is a run on GitHub.* The design reasons from one log; the Mac of the loop does not show the fault in 35 800 000 questions.
2. *Why the runner and not this Mac is not known* (N2). If a Mac with macOS 26 is at hand, `probe/race.rs` answers it in a minute (section 2.4).
3. *Main may stay red on macOS after this task,* because the run that failed stopped at its first failing target and 39 targets after it never ran there. A run with the flag of `005-check-no-fail-fast` shows them all at once.
4. *Is macOS 26 supported, and for how long?* Point 4 of the list at the end of section 11: the label `macos-latest` will move.
5. *The cost* is one question more for every part of a path, on every system (section 9).
6. *`open_regular` with `Follow` has no caller in the product since 136.* If the run shows its frozen cases red on macOS 26, the choice is to widen their expectation or to take `Follow` away (section 13).
7. *The start of the run on GitHub waits for an approval,* like the push: the publish session issues `gh workflow run check-macos.yml --ref task/139-config-links-macos-26`, and may issue it up to three times when a run got no runner (V2). When no start is approved, the task is merged on the Linux check and the next nightly run that ran decides (V4).

## 16. Not verified

- **Nothing ran on macOS 26.** Every statement about that system is read from one log and from the published part of its kernel.
- **The prototype is not the product code.** It is the change of K1 to K4 as about 25 lines in a scratch copy of main 40cd2fb, without the unit tests of this task and without the comments. It showed which unit tests change and that the frozen targets named in F7 pass on macOS 27 and on Linux on ext4. The other targets were not run against it.
- **The premise cases were not written out as tests.** Step 2a is the first to meet a compiler with them. The reader of the probe of F6 asks what Q1 to Q3 ask, in one loop.
- **The unit cases were written out by design review 1, not by the design,** in a scratch copy with the change: the cases 20 to 30 and 32, a case for the end check which is now case 33, and the staging of the test of case 42 of 137. Iteration 2 took that file into a scratch copy of its own, added the third part of the test of 136 (section 9), case 32 with its new observation and the paths of K5, and ran the unit tests of `pero-config` on macOS 27.3.1: every one passed with the change. With the rule of main seeded, the third part failed at its count of the questions about `p`, case 32 failed at its one attempt, and the three paths of K5 gave the file, the scan and the folder. With the rule “no text at the end check is no change” seeded, case 33 failed and no other. Not run by anybody: the unit cases on Linux, and case 25 with the count that fails above 1 000 questions.
- **The times of section 9 are estimates.**
- **The source of XNU was read on its `main` branch,** which need not be the source of build 25G342. APFS was not read: it is not published.
- **Nothing ran as the user 0,** and nothing on a network file system or on a volume that ignores case.
