# 026-platform-open-swap-answer: the answer `Folder` in the swap cases of `open_regular` on Linux

> **Work in progress, not ready for review.** Design iteration 1 was paused by the person on
> 2026-12-30 before this file was finished. What is written here is settled unless a line says
> "draft" or "not yet written". The sections 6 and 8 are incomplete: the exact list of frozen
> lines is still a diff file (`draft-frozen-change.diff` in this folder) and the exact texts of
> the amendments of 135 are not written. `notes.md`, section "Work in progress (paused)", says
> what is open and the next steps in order.

Design iteration 1 (draft).

**The cause is not established.** Nothing in this loop runs Linux, and the logs of the failing
run do not print the kernel, the file system of `/tmp` or the number of processors. What is
known rules out the test support and makes a fault of the function very unlikely; what the
system did is inferred, not shown. The decision below rests on that inference and says where it
does. Section 13 lists what the person could provide to settle it.

## 1. Scope

The line of the board: a top-priority fix task. The frozen acceptance tests of
135-config-secrets-open, target `platform_open`, failed in the Linux check of a pull request of
another task: the swap cases 24 and 25 got `NotRegular { kind: Folder }` for a name under which
no folder ever is. By the standing rule of design review 2 of 135 (finding 4) such a failure is
a fault of the function or, on Linux, a wrong expectation, never "flaky". This task says which
of the two it is and fixes that one.

In scope:

- The verdict on the cause, with what is known, inferred and unknown (section 3).
- A change of the frozen expectation of the cases 24 and 25, a new strict case 44, and rounds
  that make a rare answer visible in one run (section 6).
- The documentation comment of `pero_platform::open_regular` (section 5).
- Amendments of the closed specification and test cases of 135, holding from the merge of 026
  (section 8).

Out of scope:

- Any change of the behaviour of `open_regular` (decision D2).
- The config part that will build on `open_regular` (136), the wrapper (018), the state store
  (115): they get notes (section 10), not code.
- Printing the kernel and the file system in the check job: a separate small task of the main
  session (section 13).

## 2. What happened

Run 52703623407, attempt 1, of the check on Linux, on a branch that changes neither
`pero-platform` nor `tests/acceptance/tests/platform_open/`:

- Case 24 (two regular files under one name, each by a symbolic link): call 13 330 of the
  reader gave `NotRegular { path: "/tmp/.tmpo5TmBa/p", kind: Folder }`. Numbers: 13 330 calls,
  4 379 moves, 6 196 times (a), 7 133 times (b).
- Case 25 (a regular file and a named pipe under one name, each by a symbolic link): call
  14 897 gave `NotRegular { path: "/tmp/.tmpnotOX7/p", kind: Folder }`. Numbers: 14 897 calls,
  4 052 moves, 6 418 times (a), 8 478 times (b).
- Case 43 (`Refuse`; a hard link of a file and a symbolic link in turn) passed.
- The six Linux runs before it on the same day passed 27 of 27. On macOS about 11 million
  calls in the reviews of 135, and 240 more rounds in this design, never gave the answer.

What the three logs under `target/evidence-026/` say about the runner (to be rechecked against
the logs when this text is made final): all three name the image `ubuntu-26.04`, version
`20261214.36.1`, Ubuntu 26.04.1 LTS, and the provisioner "Hosted Compute Agent" 20261207.648.
The failing run ran in Azure westus; the two passing runs in AWS us-east-1 (52702606265) and
Azure westus3 (52698762829). No log prints the kernel, the file system of `/tmp` or the number
of processors. The failing runner was the slowest of the three: clippy, build and test build
took 9.89, 8.50 and 44.71 s, against 6.93, 6.59, 31.55 s and 9.67, 8.90, 38.58 s;
`platform_group_members` took 1.68 s against 1.17 and 1.21 s. A passing `platform_open` takes
0.11 to 0.12 s there, so one round of 20 000 calls is about 0.1 s on Linux.

## 3. The cause: known, inferred, unknown

### 3.1 Where the answer can arise in the function

`EntryKind::Folder` comes only from `EntryKind::of(file_type)` when `file_type.is_dir()`. In
`open_regular` (`crates/pero-platform/src/open.rs`) that happens in two places:

- **Place A, the handle.** The open succeeded and `look` asked the handle (`file.metadata()`),
  and the system said the handle is a directory. So the open of `t/p` opened a directory.
- **Place B, the one path question after a failed open (O7).** The open failed, and
  `std::fs::metadata(t/p)` (for `Follow`) said the path is a directory.

Both need the system to resolve `t/p` to a directory. A needs one wrong resolution; B needs a
failed open and then a wrong resolution. The message of the test cannot tell them apart; A is
the simpler.

### 3.2 The three suspects

**The function.** It has no `cfg`: the same code runs on macOS, where the answer never came.
It asks no question about the path before the open, and the kind of an error after a
successful open is of the handle. For the function to give `Folder` the system must have
called a handle or the path a directory. Ruled out by reading as the origin of the wrong
answer; not ruled out by a run on Linux.

**The test support.** Read line by line (`support/swap.rs`, `swapped.rs`, `support.rs`):

- Nothing ever makes a directory at `t/p` or `t/next`; the swapper makes a new symbolic link
  `t/next` with a fixed absolute target (`t/x`, `t/y` or `t/q`, none a directory) and renames
  it over `t/p`.
- The temporary folder is the round's own; a reuse of its name by another test in the same
  instant is astronomically unlikely, and no other test of the target writes into it.
- A confusion of descriptor numbers would need some code to close a descriptor it does not
  own: the acceptance crate has no `unsafe`, and no thread opens a directory at that moment.

Ruled out by reading.

**The system.** What remains: Linux resolved the name `t/p`, a symbolic link that was being
replaced by a rename at that instant, to a directory.

### 3.3 Known

- The function answers `Folder` only when the system reports a directory, for the handle or
  for the path.
- The test never puts a directory at or behind the name.
- Both failing cases follow a symbolic link that is being replaced (`Follow`, two links).
- Case 43, which never follows the last link (`O_NOFOLLOW`, and `symlink_metadata` after a
  failed open), passed in the same run.
- Both failures came in one run of seven that day, on the slowest of the three runners whose
  logs were read.

### 3.4 Inferred, not shown

- That the answer is a wrong expectation on Linux and not a fault of the function: by
  elimination (3.2), not by a reproduction.
- That it was place A: the open succeeded on a directory above the target of the link.
- A mechanism, **from memory of the kernel sources, not checked** (no network, no Linux, no
  kernel sources on this machine): the lockless path walk reads the body of a symbolic link
  (`inode->i_link`) after it has validated the directory entry. For a short ("fast") link of
  ext4 the body lives in the inode, and when the replaced link's inode is evicted
  `ext4_evict_inode` erases it. A reader that is delayed between the validation and the read
  sees an empty or a cut body. An empty body resolves to the folder of the link; a body cut at
  a `/` resolves to a folder above the target; a body cut inside a name misses the cache and
  falls back to the careful walk, which is right. So the only wrong outcome is a handle on a
  folder, which is what was seen. The mechanism also fits the rest: it needs the reader to be
  delayed in a window of nanoseconds (rare, and likelier on a slow or noisy host); it cannot
  touch case 43; it would not exist on a file system that frees the body only after a grace
  period.

### 3.5 Unknown

- The file system of `/tmp` on the runner, the kernel and its preemption model.
- Whether it was place A or place B, and which folder was opened.
- Whether the answer is a chance of every run or a property of the host a run gets: both
  failures were in the same run.
- Whether `Folder` is the only wrong answer. If the mechanism is right, a link whose target is
  a prefix of another file's path could in principle resolve to that other regular file. Not
  observed; no open in user space can exclude it other than by refusing links.
- Whether the answer can come without any symbolic link on the path. Case 44 watches this
  (section 6).

## 4. Decisions

- **D1. The verdict: a wrong expectation on Linux, not a fault of the function.** The row of
  section 14 of the 135 specification, "A symbolic link, and a hard link, can be renamed over
  another entry in one step, and a lookup of the name never fails meanwhile", was marked there
  as not verified for Linux. Run 52703623407 falsified it for a symbolic link that is followed.
  Rests on 3.2 and 3.3; stays an assumption (A1) until a Linux machine shows the mechanism.
- **D2. The behaviour of `open_regular` does not change.** Rejected: opening a second time
  when the handle is a folder (breaks O8 of 135, "one open"; encodes an unproven cause; only
  lowers the chance and can promise nothing; a caller that names a real folder would pay for
  it); comparing the handle with a question about the path (the question a swap can turn into
  a wrong grant, which 135 removed); resolving links in user space (a new feature, and a new
  place for the same race). What a caller sees stays as 135 has it: V4 (the values and the
  bytes are of the handle), N1 (never held by a named pipe), O7 (the one path question only
  chooses an error). `NotRegular(Folder)` is a refusal: no file is handed out, so no wrong
  grant follows from it. (CLAUDE.md, "Platform module"; 135, V4, N1, O7, O8.)
- **D3. The expectation is widened only as far as the system was seen to force it.** In the
  cases 24 and 25, and on Linux only, a third answer is allowed: `NotRegular` with `Folder`
  and the path `t/p`. It need not come. macOS keeps the two answers. Case 43 is not widened.
  (135, T4, amended: section 8.)
- **D4. A new strict case 44.** Two regular files take the name in turn by hard links, with
  `Follow`: the name is the file itself, no symbolic link is followed, and only the two
  answers are allowed on both systems. It keeps a strict check of V4 and C1 on Linux, which
  the cases 24 and 25 no longer are for the answer `Folder`, and it is the watch for "the
  answer comes without a link" (3.5).
- **D5. Every swap case is several rounds, by the system.** 20 on Linux, 2 on macOS, read
  from `pero_platform::Platform::current()`; each round has a temporary folder and a watchdog
  of its own. The count is a number of rounds, not a time: no test depends on how long
  something takes (CLAUDE.md, "Tests and time"). Why by the system: a round costs about 0.1 s
  on Linux and about 0.5 to 0.7 s on macOS, and the answer was seen only on Linux.
- **D6. Every run prints the numbers of each swap case.** One line per case on standard error,
  in passing runs too, so the one Linux run of the publish, and every later check, says how
  often each answer came.
- **D7. The start of a round uses the entry's own way under the name** (`other.put(&name)`),
  so that a case of hard links starts with a hard link.
- **D8. The amendments of 135 hold from the merge of 026**, as 021 and 019 amended closed
  tasks: a pointer under the iteration line, marks in place, and statements here that the
  closed files hold exactly the new texts.

## 5. The function

No behaviour changes; no signature changes. The crate `pero-platform`, file
`crates/pero-platform/src/open.rs`: only the documentation comment of `open_regular` gains the
limit. Draft of the text (not final; to be placed in the list of limits of that comment):

> On Linux, while a symbolic link on the path is being replaced by another, the system was
> seen to open a folder above the target of the link: the answer is then `NotRegular` with
> `Folder` although the path names no folder before or after. It is a refusal of the moment
> and the next call is right; a file that is handed out is never affected.

Existing tests already pin what the function does when the system calls a handle or a path a
folder: the unit test of case 28 of 135 and the acceptance cases 12 (b) and 16. Draft
decision: no new unit test, these are cited. (Open: confirm on resume.)

## 6. The frozen tests: what changes

**Incomplete.** The exact changes exist as a unified diff against main 18f3b9d,
`draft-frozen-change.diff` in this folder (paths in its headers: `orig-platform_open/` is
`tests/acceptance/tests/platform_open/` at 18f3b9d, `ws/acceptance/tests/platform_open/` is
the proposed state). The changed target was built from it in a scratch workspace and is clean
under `clippy -D warnings` with the workspace `clippy.toml` and under `rustfmt --check`. Still
to do: the list in the form the task asks for (file, line at 18f3b9d, old text, new text, why
it cannot be avoided).

Files: `tests/acceptance/tests/platform_open/main.rs`, `support/swap.rs`, `swapped.rs`. No
other file under `tests/acceptance/` changes. The acceptance test author makes the changes.

Summary of the changes:

`support/swap.rs`

- The header and the documentation of `Entry::HardLink` name case 44 and the answer of Linux.
- `use pero_platform::{LastLink, OpenError, Platform, open_regular};` and
  `use super::{Answer, at};` (`link` is no longer used here).
- New: `pub const ROUNDS_ON_LINUX: u64 = 20;` and `pub const ROUNDS_ON_MACOS: u64 = 2;`.
- Removed: `Entry::path` (dead after D7).
- New:

  ```rust
  pub struct Counts {
      case: u32,
      answers: &'static [&'static str],
      rounds: u64,
      calls: u64,
      moves: u64,
      times: Vec<u64>,
  }
  pub fn rounds_of_a_case() -> u64;
  pub fn rounds(one_round: impl FnMut() -> Counts);
  ```

  and a private guard whose `Drop` writes the line of D6 with `writeln!(io::stderr(), …)`,
  also while a later round fails, and nothing when no round passed:

  ```text
  platform_open: case {N}: {passed} of {rounds} rounds passed; the numbers of the reader: {calls} calls returned, {moves} moves, {k} times {answer text}, {k} times {answer text}
  ```

- `pub fn round(t: TempDir, plan: Plan)` becomes `pub fn round(t: TempDir, plan: Plan) -> Counts`.
- The start of a round: `link(&name, other.path());` becomes `other.put(&name)`, with a panic
  that names the case when it fails.

`swapped.rs`

- New: `const FOLDER_ON_LINUX: &str = "(c) on Linux only: NotRegular(Folder) with the path t/p";`
  and `fn folder_on_linux(seen: &Seen, name: &Path, index: usize) -> Option<usize>`, which is
  `None` unless `Platform::current() == Platform::Linux`.
- Each of the cases 24, 25, 43: the test function becomes `rounds(round_of_case_NN);` and its
  old body moves unchanged into `fn round_of_case_NN() -> Counts`.
- Case 24: `answers` gains `FOLDER_ON_LINUX`; the judge ends in `folder_on_linux(seen, name, 2)`
  where it ended in `None`.
- Case 25: `answers` gains `FOLDER_ON_LINUX`; the judge's `_ => None` becomes
  `_ => folder_on_linux(seen, name, 2)`.
- The cases 24 and 25 keep `Entry::Link` and the floor of 3 000 moves; case 43 keeps its plan.
- New: `case_44_two_files_themselves_under_one_name_give_one_file_and_no_error` with
  `round_of_case_44`: `t/x` (0600, ten bytes `x`), `t/y` (0640, twenty bytes `y`),
  `last_link: F`, `one: Entry::HardLink(y)`, `other: Entry::HardLink(x)`, `moves_floor: 1_000`,
  the answers (a) and (b) of case 24 and no other, on both systems.

`main.rs`: the header names case 44, and T4 with its one exception and
`pero_platform::Platform::current()`.

Why not otherwise (measured on macOS, in `notes.md`): moving the cases 24 and 25 to hard links
and keeping the links for a new "survey" case was tried first and rejected. A hard-link move
costs about 0.56 ms on APFS, so such a round is bound by its moves; and a wrong function shape
(look at the handle, then look at the path again, no wait) was first caught by the hard-link
form of case 25 only at call 48 871 in one of ten runs, so it would pass one round of 20 000
calls. With links the same shape is caught within the first hundred calls.

## 7. Behaviour statements

Draft numbering; the letters do not collide with those of 135.

Function:

- **F1.** `open_regular` has the signature, the types and the behaviour of 135; of
  `crates/pero-platform/src/open.rs` only the documentation comment of `open_regular` differs
  from main 18f3b9d.
- **F2.** The documentation comment of `open_regular` names the limit of section 5.

Swap cases:

- **S1.** Case 24: on macOS every answer is (a) or (b) of 135. On Linux every answer is (a),
  (b) or (c) `NotRegular { path: t/p, kind: Folder }`. A round ends by its floors only when
  (a) and (b) were both seen; (c) need not come.
- **S2.** Case 25: as S1 with its own (a) and (b); the reader of every round ends (N1).
- **S3.** Case 43: its answers and floors are those of 135 on both systems.
- **S4.** Case 44: the name is one of two regular files by a hard link, `Follow`; every answer
  is (a) `Ok(0600, me, 10)` whose file gives ten bytes `x` or (b) `Ok(0640, me, 20)` whose
  file gives twenty bytes `y`, on both systems; floors 20 000 calls, 1 000 moves, both seen.
- **S5.** Every swap case runs `rounds_of_a_case()` rounds one after the other: 20 when
  `Platform::current()` is `Linux`, 2 when it is `Macos`. Each round makes its own temporary
  folder and waits with its own watchdog. The first round that fails fails the test.
- **S6.** A swap case of which at least one round passed writes one line to standard error,
  in the format of section 6, whether the test passes or fails.
- **S7.** Nothing in the target sleeps, reads the time or asserts a duration; the acceptance
  crate has no `cfg(target_os)` and no `unsafe`.

Marks in 135 and proof (M and P statements): not yet written, see sections 8 and 9.

## 8. Amendments of 135

**Not yet written.** The developer applies exact texts from this section; the designer writes
no file of another task's folder. Planned, each with old text, new text and the mark "holds
from the merge of 026":

`tasks/135-config-secrets-open/spec.md`

- A pointer paragraph under the line "Design iteration 2." that names the changed statements
  and this specification.
- K5: a new instance. On Linux a symbolic link on the path that is replaced during the call
  can give `NotRegular` with `Folder` though neither entry is a folder; a path on which no
  link is replaced gives only the answer of the entry before or of the entry after.
- Section 7, point 3 and "What the count shows": rounds, case 44.
- T4: the one exception (the answer (c) of the cases 24 and 25 on Linux, and the number of
  rounds).
- Section 12: the limit as a bullet.
- Section 14: a mark on the row of `rename(2)`: falsified for a followed symbolic link by run
  52703623407.
- Section 11: the notes for 136 and 115.
- W5: names the new limit of the documentation comment.

`tasks/135-config-secrets-open/test-cases.md`

- A pointer line; the convention "The swap"; the rows 24 and 25; a new row 44; "What only one
  system can check"; the coverage; the count (44 cases, 28 of kind A).

## 9. How the fix is proven

On macOS (done in this design, numbers in `notes.md`):

- The changed target builds, is clean under the linter and the formatter, and passed 30 of 30
  runs of the four swap cases together (240 rounds).
- It still fails wrong shapes of the function, by an answer and within the first round: a
  function that asks the path after the handle, with or without a wait, and one that asks the
  path and never looks at the handle. A shape that waits in the open of a pipe fails case 25
  by the watchdog. A shape that waits in the open but takes its values from the handle passes
  24 and 44, as it must.
- macOS cannot show the answer of Linux, and cannot show its absence there.

In the one Linux run of the publish:

- `platform_open` passes with 28 tests.
- The four lines of D6 show 20 of 20 rounds for each case and how often (c) came in the cases
  24 and 25. Case 44 passes 20 strict rounds.
- The publishing developer copies the four lines into `notes.md` and into the report.

How a rare answer becomes visible in one run: under the reading that every round has the same
chance (2 failed rounds in 14 rounds that follow a link, about 0.14 a round), 40 such rounds
show (c) at least once with a chance of about 99.8 %, and 20 strict rounds of case 44 would
catch an answer that needs no link with about 95 %. Under the other reading, that the answer
is a property of the host (1 run in 7), no number of rounds makes it visible in one run. Which
reading is right is unknown.

Unproven after the merge: the cause; that the answer needs a link (statistical only); that
`Folder` is the only wrong answer; that no wrong `Ok` exists. Who watches: every later check
prints the four lines; a failure that names an answer stays a finding by the standing rule of
135; the main session records a first sighting of (c), or of anything else, on the board.

## 10. Notes for other tasks

Notes, not scope.

- **112 (log read), the state store, `write_atomic`.** They replace regular files by a
  rename; no symbolic link is replaced. Not exposed if the cause is what section 3.4 infers;
  exposed if the answer can come without a link, which case 44 watches.
- **`pero-config`, secrets (132) and sources (134).** Exposed only when a symbolic link on the
  path is replaced at that instant: a refusal of the moment, never a grant.
- **136.** The interface does not change, so its design may start before 026 is merged; its
  acceptance tests (step 2a) only after the merge. It must treat `NotRegular(Folder)` for the
  secrets file as a refusal of that read: nothing is cached, the next read is right. Its draft
  swap cases 105 to 107 (`tasks/135-config-secrets-open/draft-136.md`) move a link with two
  strict answers: they must either allow the answer of Linux or move the files by hard link.
  Advice for the operator documentation (232, 302): replace the secrets file itself by a
  rename and do not swap a link.
- **115 (`Refuse`).** The last link is never followed, so the last component is not exposed.
  Links in the folders above are still followed; nobody replaces links above the data root.
- **018.** Do not write a strict swap test that replaces a followed link.

## 11. Files

- The acceptance test author: the three files of `tests/acceptance/tests/platform_open/` named
  in section 6.
- The developer: the documentation comment in `crates/pero-platform/src/open.rs`; the two
  documents of 135 with the texts of section 8; this task folder; this task's section of
  `docs/open-questions.md`.

## 12. Dependencies and split

No new dependency. No split: one pull request.

## 13. Assumptions and what is for the person

Planned for `docs/open-questions.md`, section `## 026-platform-open-swap-answer` (not written
there yet):

- A1. The cause is taken as inferred in 3.4.
- A2. The function does not change.
- A3. The answer (c) is allowed on Linux only, in the cases 24 and 25 only.
- A4. A new strict case 44 of hard links.
- A5. 20 rounds on Linux and 2 on macOS, and the line of numbers.
- A6. The design of 136 may start before the merge of 026; its acceptance tests may not.
- A7. The amendments of 135 hold from the merge of 026.

For the person:

1. A Linux machine, a virtual machine or a running container tool settles the cause in
   minutes: the swap on ext4 against tmpfs; links against hard links; links whose inode is
   kept alive by a second hard link; a link target longer than 59 bytes. Or one approved push
   of a throwaway branch that only measures.
2. A separate small task of the main session: the check job prints `uname -sr`, the file
   system of the temporary folder (`findmnt -T`) and `nproc`. The logs lack all three.
3. Whether the function should open again after a `Folder` answer through a link. Rejected
   here (D2); the person may decide otherwise.
4. A check of the kernel sources named in 3.4 by someone who has them.
