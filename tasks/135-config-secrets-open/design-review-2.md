Verdict: approved

# 135-config-secrets-open: design review 2

Reviewed at a19a3fd (one commit on 717419b, the commit of design review 1): `spec.md`, `test-cases.md`, the new `draft-136.md`, the section “Design 2” of `notes.md` and the section `## 135-config-secrets-open` of `docs/open-questions.md`, with `git diff 717419b a19a3fd` and `git diff 551668c a19a3fd`. Read again for this round: `tests/acceptance/src/wait.rs`, `.github/workflows/check.yml` and `check-macos.yml`, `tests/acceptance/Cargo.toml`, the board (branch `board`, read only), and the outputs of the designer's probe under `target/design2-135/`.

Open: 0 P0, 0 P1, 0 P2, 4 P3.

**In short.** Both blocking findings of review 1 are closed, and so are its nine P3 findings. The revision brings no new fault of a blocking level. Case 43 is the case that finding 1 asked for, and the function of the specification passed it here in 40 rounds while the shape it is for failed it in 10 of 10. The end rule of the three swap cases cannot hold a correct function: in 120 rounds here the reader had seen both entries by call 454 at the latest, and the slowest round took 7.8 seconds with 96 busy threads on 12 processors. Four small things are left for the backlog, two of them with a word for the acceptance test author. Nothing ran on Linux and nothing as the user id 0; that is unchanged and is listed below.

## The findings of review 1

| # | Level | Ruling | What I checked |
| --- | --- | --- | --- |
| 1 | P2 | Closed | Case 43 is as the finding asked: the name is in turn the file `y` itself, by a hard link, and a symbolic link to `x`; three answers are allowed and an `Ok` of `x` never; the number of the third answer is learned as case 18 does; a floor of its own, 2 000 moves. K5 has the sentence, D8 and section 7 (point 3 and the paragraph after it) name the case, the coverage rows of L2, K5, O2, O3, O7 and V4 and the count are changed, and section 14 has the row. Run here: below |
| 2 | P2 | Closed | `spec.md` and `test-cases.md` hold the task 135 alone. I compared the five moved blocks of `draft-136.md` with the files at 551668c with `cmp`: 172 lines, no difference. The heads of both files, section 1, the table and the last bullet of section 2, sections 10, 11, 13 and 15 are changed as asked. The draft is headed as no specification and says that no test is written from it |
| 3 | P3 | Closed | W1 names the section of `docs/open-questions.md`. The cases 34 and 35 search only the lines added below `crates/pero-platform/src`, and the third text is `cfg(target_os`. W2 and R1 say the same to the developer |
| 4 | P3 | Closed | Floors of 3 000 moves (2 000 in case 43); the reader ends only when it has seen both entries; a failing round prints the numbers of the reader; section 7 has the sentence on one processor. Point 3 below judges the rule; finding 1 below is what is left of it |
| 5 | P3 | Closed | The cases 6, 22 and 23, and also 11 and 12 (b), write a line directly to `std::io::stderr()` and then check their row; K4 is reworded; T5 says whose run gives the verdict. Point 4 below |
| 6 | P3 | Closed | N1 says what is asked of the system and what the tests show; D4 and D12 follow it. H5 is new, C1 and the comment of `mode()` name it, and the cases 30 and 36 hold it |
| 7 | P3 | Closed | Three rows in K1, a sentence in L2, a clause in E2. The designer added calls to the cases 15, 16, 20 and 21, which the finding did not ask for; their answers are the ones I measured on macOS in review 1, and section 14 lists them for Linux. Finding 3 below is a remainder |
| 8 | P3 | Closed | N2, O4 and O8 name case 30; O3 names the three swap cases by number and case 30 by reading |
| 9 | P3 | Closed | The note for 115 in section 11 has both points |
| 10 | P3 | Closed | The first known limit and the entry for the person name the writer of a named pipe, the serial line, the rewinding tape and the watchdog device |
| 11 | P3 | Closed | Section 14 has the rows of Linux and a second table of what no run has shown on either system |

## New findings

No P0, no P1 and no P2 finding.

### P3

1. **P3. The convention names two reasons for a failure by the watchdog; there are three, and the hint “the swap was not seen” can name the wrong one.** `test-cases.md`, the convention “The swap” (the two lines on how a case fails); specification section 7 (“One processor”), T5. The reader ends by itself only when three things hold: 20 000 calls, the floor of moves, both entries seen. So a round that the watchdog ends lacks one of the three, and the third reason is missing in the text: a machine so slow that the calls or the moves are below their floor after 60 seconds. And the count of (a) or of (b) can be 0 because a call did not return, not because the swap was not seen. Measured here: a look followed by an open that waits was held in case 25 at its fifth call, having seen the file four times and the pipe never, while the moves ran on to 47 294. By the text the output of that round says that the swap was not seen. The numbers are printed, so the truth can be read from them; the sentence beside them misleads. Resolved by: the output of a round that the watchdog ended says which of the three conditions was not met, and “the swap was not seen” is written only when the calls and the moves are at their floors. **Acceptance test author, on the word of the review,** until the text is changed: besides what the convention asks, the output names for each of the three conditions whether it was met.

2. **P3. In a failing round the guard sets the flag and does not join the swapper, so the temporary folder can stay behind.** `test-cases.md`, the convention “The swap” (“A guard sets the flag also when the test fails”); specification T1, T6 (“so that the temporary folder can always be removed”); `CLAUDE.md`, “Cleanup” (tests remove their own temporary folders). The swapper looks at the flag once in two moves. When the folder is removed while it still makes `t/next`, the removal of the folder can fail, and `TempDir` drops that error. Then a folder stays in the system temp directory, which no session may remove. The swapper never waits on anything, so joining it cannot hold a test. Not seen here: my probe joins the swapper before the folder is removed, and after 6 rounds with a reader that was held no folder was left. Resolved by one sentence: the guard sets the flag and joins the swapper, and it is dropped before the temporary folder. **Acceptance test author, on the word of the review:** write the guard so.

3. **P3. The `Follow` half of two new rows of K1 has no call.** Specification K1 (the two rows on a path that ends in `/` or `/.` behind a link); cases 15 and 16. Both cases call such paths with `Refuse` only. With `Follow` the answers are the same, and I measured them on macOS in review 1: `NotADirectory` behind a link to a file, `Folder` behind a link to a folder. Resolved by adding `open(t/l/, F)` to case 15 and `open(t/ld/, F)` to case 16, or by a word in the coverage row of K1 that these two halves rest on the row of the same path without a link.

4. **P3. “Cannot fail” is said without its limit, and a rare failure of a swap case must not be filed as flaky.** Specification section 7 (point 3: “A correct function cannot fail these cases, on any machine and under any load”), section 14; `test-cases.md`, the sentence over the cases 24, 25 and 43, cases 39 and 42; `CLAUDE.md`, “Tests” (a test that fails and then passes on a rerun is flaky, is rerun once and recorded as a separate task). Two things. (a) What load cannot do is produce an answer that is not allowed. It can make a round long, as the bullet “Load” says in the same section; the absolute sentence should say “gives no answer that is not allowed”. (b) These three cases catch a fault by number, so a wrong function fails them now and then, not always. A failure that names an answer is therefore never a flake: it is a fault of the function or, on Linux, where no round has run yet, a wrong expectation of the case, which is a change through specification review. One sentence in section 14 or in case 42 should say so, so that the rule on flaky tests is not applied to it. A failure by the watchdog with all numbers still rising is the one that may be rerun.

## What the main session asked

### 1. The earlier findings

All eleven are closed; the table above has the ruling for each.

### 2. The revision itself

- **Moved byte for byte.** So it is. `spec.md` at 551668c, lines 277 to 406 and 437 to 442, and `test-cases.md` at 551668c, lines 149 to 168, 213 to 227 and 233, are the lines 44 to 173, 179 to 184, 190 to 209, 217 to 231 and 235 of `draft-136.md`; `cmp` found no difference in any of the five. Not moved, as `notes.md` says: the heading and the first sentence of the old section 10 and the heading of part 2 of the test cases.
- **No kind A case needs code of 136.** Confirmed. The 27 cases of kind A (1 to 26 and 43) name `pero_platform::open_regular` with its four types, `pero_platform::current_uid` and `pero_acceptance::wait_for`, which are both merged, `std`, `tempfile` and the command `mkfifo`. `test-cases.md` names `pero-config` and the numbers 101 to 116 once, in the sentence that says they are not here. The count is right: 27 A, 3 U, 7 R, 5 C, 1 I. The acceptance crate needs no change of its manifest: its test targets are found by their folders.
- **The interface.** Unchanged but for the comments of `mode()` and `size()`. No decision changed.
- **The changed statements.** K1, K4, K5, L2, H4, H5, N1, E2, W1, W2, W5, C1, T5 and R1 agree with each other and with what was measured. The new rows of K1 are what the systems do: a path that ends in `/` makes both systems follow a link in spite of `O_NOFOLLOW` (macOS measured in review 1; Linux by its documentation, not run), and a path with a NUL byte is refused by `std` on both. The convention that a path in an error is compared by its bytes is needed and right: two values of `Path` that differ in a `/` at the end are equal for `==`.
- **Case 43.** The swap never puts one hard link of `y` over another, so the trap of `rename` does not arise; no swapper failed in 40 rounds here. The three answers are all that the function of the specification gave: in 40 rounds and 9.5 million calls the third answer came 11 599 times, and no answer outside the three. On Linux the setting `fs.protected_hardlinks` should not stand in the way, because the test owns `t/y` (by its documentation; not run).
- **The other changed cases** (6, 11, 12, 15, 16, 20, 21, 22, 23, 24, 25, 30, 34, 35, 36, 39): each expects what its row of K1 says. Nothing in them waits or reads the time.
- **T5 and the pull request check.** The job `check (ubuntu-latest)` has no `container:` key, so its steps run as the user of the runner. That this user is not the user 0 is by the documentation of GitHub, not run here. If the job is ever moved into a container, the five cases lose their verdict on Linux without a red check; that is a matter for whoever changes the workflow, not for this task.
- **The board.** The row of 115 says “waiting” and depends on 135, as the specification now says. The row of 136 still names section 10 of the specification of 135 as its first draft; it is `draft-136.md` now. That is for the main session.

### 3. The end rule of the swap cases

**Can a round run without end against a correct function?** Not by the rule, and not in anything I could make this machine do.

- The three conditions are each reached by a thread that only needs processor time. The reader counts its calls, the swapper its moves, and neither waits for the other: the test has no lock between them, and a call of the reader is never held by a rename.
- “Both entries seen” needs a call while the name is each of the two. The swapper leaves the name as `one` while it makes the link for `other`, and as `other` while it makes the link for `one`, so wherever it is interrupted, both states come up. In case 43 on macOS the name is the file for the smaller part of the time, because a hard link is slow to make: the reader saw the file in about 1 call of 100, which is still 1 800 times or more in a round.
- Measured here, on macOS (12 processors: 8 fast, 4 slow), with exactly the rule of the convention. 120 rounds of the function of the specification, 11.1 million calls, no answer that is not allowed, no round that went on after its floors to see both entries. The reader had seen both by call 27 at the latest in the cases 24 and 25 and by call 454 in case 43.

  | How the round ran | Rounds of each case | Slowest round: 24, 25, 43 | Both seen by call |
  | --- | --- | --- | --- |
  | One case alone | 20 | 0.45 s, 0.47 s, 0.68 s | 8, 7, 267 |
  | The three cases at once in one process, as a test runner starts them | 10 | 0.97 s, 0.98 s, 1.11 s | 7, 7, 272 |
  | The same, beside 30 threads that only use a processor: 3 busy threads a processor | 4 | 4.0 s, 3.9 s, 4.8 s | 7, 4, 447 |
  | The same, beside 90 such threads: 8 busy threads a processor, load average 50 | 3 | 5.6 s, 5.9 s, 7.8 s | 3, 8, 261 |
  | The three cases at once at background priority (`taskpolicy -b`: the slow processors only, input and output throttled) | 3 | 3.8 s, 3.8 s, 5.5 s | 27, 14, 454 |

- The designer's numbers agree with its output files, which I read: at most 8.9 seconds a round with 18 copies that all rename on one volume, and no round that went on after its floors in 180. From one, three and 18 rounds at once (0.46 s, 1.1 s, 8.9 s) a round takes about half a second for each round that renames on the volume at the same time, so the watchdog of 60 seconds is about 120 such rounds away; a check runs three.
- A runner with two processors runs two of the three cases at once: 4 busy threads on 2 processors. The rows with 3 and with 8 busy threads a processor are beyond that, on macOS.
- **Only reasoned, not measured:** Linux, and a machine with one processor. For Linux I expect a round well under a second, because its file system calls are faster than those of macOS; no round has run there. Nothing here can be pinned to one processor.

**What ends it then.** The watchdog of `wait_for`, after 60 seconds: the test fails, the guard sets the flag, the swapper ends, and a reader that is still calling ends by its second condition. A reader that is held in a call ends with the test process. The process itself does not hang: in 6 rounds here and 12 in review 1 a reader was held in `open`, and the process ended by itself every time.

**Is a failure by the watchdog told apart from a wrong answer?** Yes. A wrong answer ends the round at once, and the case fails with the text of the answer and the number of the call. The watchdog fails with its own message, `the watchdog of 60 seconds has passed while waiting for …`, and the numbers of the reader. Which of the three reasons the watchdog had is less well told; that is finding 1.

**A case that can hang or that fails by time.** Neither is so. No case can hang, because every wait is under the watchdog. A correct function fails by time only on a machine that needs more than 60 seconds for what took 7.8 seconds here under 8 busy threads a processor. That a wrong function which waits in `open` is failed by the watchdog is the form that `CLAUDE.md` allows (“a watchdog that only ends a failing test”), and it is how the frozen case 24 of 132 and case 42 of 134 work.

**The wrong shapes, with the new rule,** alone, as a check of the designer's table: a look that follows no link and then an open that follows failed case 43 in 10 of 10 rounds, with at least 24 answers that are not allowed in a round and the first between call 1 618 and call 33 014. A look and then an open that does not wait failed case 25 in 10 of 10, at least 125. A look, an open that waits and then the handle passed case 24 in 5 of 5, as it must, and was held in case 25 in 6 of 6, after 4 to 730 calls. Under load I did not run them again; the designer's output files show what its table says.

### 4. The form for the user id 0

As the user 0 each of the five cases still gives a verdict, on less, and says on what it gives none.

- The cases 22 and 23 then expect `Ok` with the mode, the owner 0 and the size, which is K4; a function that refuses such a file fails them. They do not check the rows “may not read” and “may not enter”, and their line says so.
- The cases 11 and 12 (b) expect the same answer as for an ordinary user; it then comes from the handle and not from the question of O7, and their line says so.
- Case 6 checks the three values; it cannot show that `owner()` is not the user of the process, and its line says so.

This is the accepted form: the line goes directly to `std::io::stderr()`, it names what was not checked, and T5 names whose run gives the verdict: an ordinary user, on both systems, which is every local run and the pull request check. No case passes without saying what it left out. What the five cases expect of the user 0 has never run, and section 14 says so.

### 5. What remains

Nothing that blocks. The four P3 findings go to the backlog; the findings 1 and 2 carry a word for the acceptance test author, which adds to the convention and contradicts nothing in it.

## Unproven for Linux

Unchanged in kind: nothing ran there. Section 14 of the specification has the list, and I found no row missing. The first run is the pull request check (case 42). One run of that check is three rounds of a swap, so it proves the fixed cases and says little about a rare answer of the cases 24, 25 and 43; finding 4 (b) is about what to do when one shows up later.

## Notes for the design of 136

Without a level. The list at the top of `draft-136.md` has the notes of review 1 complete, and its points 10 and 11 are right additions of the designer. Three more:

1. If 136 takes over the convention “The swap”, it takes it with the findings 1 and 2 of this review.
2. The draft is the text of iteration 1. Where it speaks of statements of 135 that iteration 2 changed (K4, K5, N1, H5, C1, T5, the swap), the specification of 135 is right, as the head of the draft says.
3. The board row of 136 should name `tasks/135-config-secrets-open/draft-136.md` as its first draft.

## For the person

Nothing new. The four questions are in `docs/open-questions.md`, each with the leaning of review 1 beside it, and none of them holds 135:

1. A look at the path in front of the open, in the callers (136). I lean to yes; then no frozen test of 132 and 134 is reworded.
2. The owner check of a secrets file (136). Keep it.
3. `LastLink::Refuse` before its caller 115 exists. Keep it; case 43 now holds it.
4. The folders on the path of a secrets file stay unchecked by the daemon, as written, for 232 and 302.

## What was run

A scratch package under `target/dr2-135/probe/`, not a member of the workspace and not committed: the function of the specification as section 8 binds it, three wrong shapes, and a round with the end rule of the convention. macOS (Darwin 27.3, arm64, 12 processors), an ordinary user, the development profile. Every temporary folder was made by the run below `target/dr2-135/tmp/` and removed by its own `TempDir`; nothing outside them was created or opened, no device, no socket, no signal, no path from an argument. Every run was started under `perl -e 'alarm shift; exec @ARGV'`; none reached its limit; `pgrep` found no process after any run, and the folder `tmp` was empty. The probe goes on after an answer that is not allowed, to count them; a test ends at the first.

The runs are the table under point 3 and the paragraph on the wrong shapes after it. The other checks were by reading and by commands that change nothing: `cmp` of the five moved blocks, the count of the kinds, a search of `test-cases.md` and `spec.md` for names of 136, the summary lines of the designer's outputs.

**Not run:** anything on Linux; anything as the user id 0; a machine with one processor; a device of any kind; the wrong shapes under load (the designer's outputs were read); `scripts/check.sh` (the task has no code yet).

## Left behind

- The tree was clean before this file; nothing but this file is changed. I ran no `rm` and wrote no deletion.
- Scratch, all below `target/dr2-135/` of the worktree, ignored by git, left for the person: `probe/` with `Cargo.toml`, `Cargo.lock` and `src/main.rs` (its build output was removed with `cargo clean` in that folder); `probe-build.txt`, `probe-clean.txt`; the outputs `out-*.txt`; `diff.txt`, `diff-oq.txt`, `diff-spec.txt`, `diff-tc.txt`; `spec-1.md`, `tc-1.md`, `oq-1.md`, `notes-1.md` and `b1a.txt` to `b5b.txt` with `moved.txt` (the files at 551668c and the compared blocks); `designer-out.txt`, `designer-load.txt`; `board.md`, `board.err`; `commit.txt`; and `tmp/`, which is empty.
- What review 1 left under `target/dr1-135/` is still there.
- Nothing in the system temp directory, and no process.
