# 036-platform-walk-bound-macos-26: specification

Design iteration 1. The task is a top-priority fix: a unit test of merged code failed on a runner with macOS 26.

The task, as the main session gave it to this design (the board is on its own branch and was not read): the unit test of the link walk of 028 that asks the system for one hold of a link under a replacement failed on macOS 26 with sixteen holds in a row that gave nothing; say whether the walk or the test is wrong, and repair it. The main session put seven questions with it, which come from code review 2 of 028 (its point 4) and from the failure; `notes.md` lists them with the place of each answer.

**The answer in short.** The test is wrong, and so is the statement S6 of 028 that it held; the walk is right and its code does not change. On macOS 26 a handle on a link gives no text once the name of the link was replaced, so a hold of a link loses its text whenever a replacement falls between the open and the question for the text. How many holds in a row lose is then the outcome of a race between two threads, and no bound on it is a property of a system. The walk answers that race with a second attempt and then with `WalkError::Changed`, never with a file that the path named at no moment. So this task restates S6 as what the walk really rests on (every hold without an answer has a replacement of its own), makes the unit cases 85, 86 and 88 count and print the runs and fail by that rule instead of by a length, gives the swapper of the frozen swap cases a limit on macOS so that no such race can fail them, narrows H2 of 028 for such a system, and corrects four documentation comments. `MAX_ASKS` stays 16.

References: “028 D18” is a decision, “028 H2” a statement, “028 M25” a measurement and “028 V5” a point of `tasks/028-platform-link-walk/spec.md`; “case 86 of 028” is a row of its `test-cases.md`; “035, section 13” is of `tasks/035-platform-open-slash-macos-26/spec.md`. E1 to E12 are the facts of section 4.

## 1. Scope

In scope:

- The answer to the seven questions of the task, in sections 3 to 6, 10 and 12.
- The unit cases 85, 86 and 88 of 028, in `crates/pero-platform/src/sys/mod.rs` and `crates/pero-platform/src/walk.rs`: what they fail for, what they print, and two new unit tests that give their rules built answers (section 7.3).
- Four documentation comments of `crates/pero-platform/src/walk.rs` (section 7.2).
- A change of the frozen acceptance target `platform_walk` of 028: a swapper with a limit on macOS, and one new case (sections 7.4 and 9; `frozen-change.diff` in this folder).
- Amendments of the two documents of 028 (section 10).
- The merge condition for a system that no machine of the loop has (section 12).

Out of scope:

- Any change of what the walk does. `MAX_ASKS`, the two attempts, the hold and every answer of `open_walked` and `walk_path` stay as 028 has them (D3).
- `pero-config`. Its walk of 136, 137 and 139 is its own code, it does not call the walk of this crate, and no statement of those tasks changes (section 13).
- A walk that never answers `Changed` under a replacer that never pauses on macOS 26. Section 6 names the ways and their prices; it is a question for the person (section 16).
- 033 and 138, which are not started. Section 13 says what they may rely on.

## 2. What happened

The runner `macos-latest` of GitHub is macOS 26.7.3, build 25G342, with 3 processors. The Mac of this loop is macOS 27.3.1 with 12 processors, and no machine of the loop runs macOS 26. Three runs of the workflow `check-macos` held the walk of 028; their logs were read for this design.

| Run | Head | Case 86, the line of premise 2 | Result of the unit tests of `pero-platform` |
| --- | --- | --- | --- |
| 53032967790 | 5dbc296, branch of 028 | `4 of 4 rounds passed; 400000 holds, 58239 moves, 179552 times the text a, 180445 times the text b; no answer: 0 times the open, 0 times the handle about itself, 40003 times the text, 0 times the flags, at most 14 holds in a row` | passed |
| 53044055998 | fb60a2f, branch of 028 | `4 of 4 rounds passed; 400000 holds, 59217 moves, 179504 times the text a, 178502 times the text b; no answer: 0 times the open, 0 times the handle about itself, 41994 times the text, 0 times the flags, at most 9 holds in a row` | passed |
| 53061345296 | dc35e44, branch of 035, which holds main 3746d9f | `2 of 4 rounds passed; 212533 holds, 31443 moves, 96843 times the text a, 93123 times the text b; no answer: 0 times the open, 0 times the handle about itself, 22567 times the text, 0 times the flags, at most 16 holds in a row` | `FAILED. 121 passed; 1 failed` |

The failure of the third run, word for word: `sys::tests::case_86_premise_2_one_hold_of_a_link_that_is_replaced` panicked at `crates/pero-platform/src/sys/mod.rs:1065:13` with `round 3, call 12533: premise 2: sixteen holds in a row gave nothing. This failure names an answer: it is never flaky and is never run again`. It was the only target of that run that failed (`-p pero-platform --lib`).

The other lines of the same three runs:

- Premise 3 (case 87), in every run: `20000 replacements, 0 new links with the held number, 0 changes of the held link, 20000 times no answer for its text`. A held handle of a link never gave its text once the name had a new link.
- Premise 1 (case 85): 1 000 000 calls, 34 035, 35 719 and 31 885 moves, `0 times no answer`. Premise 4 (case 88): 400 000 calls, 62 016, 57 914 and 59 245 moves, 0 questions and 0 opens without an answer.
- The swap cases of `platform_walk`, 5 of 5 rounds in every run: the cases 20, 21, 22, 25 and 28 made 100 000 calls each with 70 166 to 130 492 moves and no `Changed`, 1 500 000 calls in all. Case 23 answered `Changed` 384, 111 and 300 times, which it allows; case 24 never. The paced cases 26 and 27 made 102 054 to 184 168 calls with 10 876 to 21 650 moves, 92 848 moves in all, and no `Changed`.
- `config_link_premise`, case 1 (139; the text by the path, which the walk of `pero-config` asks): 800 000 calls, 24 339 to 24 857 moves, 12 134 to 13 086 questions without a text, at most 2, 3 and 2 of them in one call.

So the longest run of holds without a text was 14, 9 and 16 in three runs, against a bound of 16 that fails the case. Every run on macOS 26 draws again, the nightly run on main included, and a night run that ran and failed is a red main (`CLAUDE.md`, “Tests”).

## 3. What the walk does with it, from the code

Read in `crates/pero-platform/src/walk.rs` and `src/sys/mod.rs` at main 07828a7.

1. *One hold* (`sys::hold_link`) opens the entry itself without following a link, asks the handle what it is, then asks it for its text, then, on Linux, for the flags of its mount. An error of the kind `InvalidInput` from any of the four is `Hold::Nothing`, with the call that gave it; it is never an `Err` and never “no link”.
2. *One step of a walk* (`walk::hold`) makes the hold again by the name while it is `Nothing`, at most `MAX_ASKS` = 16 holds, each with a new open. When the sixteenth gave nothing, the attempt ends with `Halt::OutOfDate`. No other end of the loop is reached by a hold without an answer.
3. *One call* (`walk::call`) makes a second attempt when the first ended out of date (`second_attempt`), from the path as given, and never a third. A second attempt that is out of date is `WalkError::Changed` (`refusal`).
4. So a caller that meets sixteen holds in a row without a text gets **no answer yet**: the call walks once more. It gets `Changed` only when the second attempt loses sixteen holds in a row too, after exactly 32 holds of that link. Unit case 89 of 028, part (h), holds this with built answers: `Changed`, after exactly two attempts, with exactly 32 holds, no `Io`, and the link never taken for a part of the path.
5. *It can never be a wrong file.* A hold without an answer adds nothing to the walked path and opens nothing; an attempt that is out of date hands out nothing; `Changed` carries the path as given and no handle. When a hold answers, its text is of the one handle that was opened (028 H4), so the call answers for the old target or for the new one, as 028 H2 says.
6. *Who calls it.* No crate outside `pero-platform` calls `open_walked` or `walk_path` today: `pero-config` reads through its own walk (`crates/pero-config/src/links.rs`), which asks the text by the path and has its own bound, `MAX_TEXT_ASKS` = 16. The first callers come with 033 and 138. What the four readers of `pero-config` do today with the same kind of refusal from their own walk, read in the code: the read of a secrets file and the read of a workflow file get `Refused::Io` with the text `a symbolic link took the place of a part of the path while it was read` and pass it on as their error; the scan of a space folder and the lookup of a working directory get an error with the text `a symbolic link changed during each of the two attempts to read it`. None of them tries again by itself. So a workflow folder that was refused is read again at the next reload or periodic check, and a secrets file or a working directory at the next start of a step that asks for it, which that time is refused; the code of the daemon that makes those calls is not built yet. `Changed` says by its variant alone that the path was changing (028 N5), so a caller may try again on it and on nothing else.

The unit case 86, in contrast, fails at the first sixteen holds in a row: it is stricter than the walk by one whole attempt, and it judges an answer that the walk handles as specified. And by 028 V5, row four, a unit case that fails with sixteen in a row is “a finding, P1, against D18 and the bound”: this task is the resolution of that finding.

## 4. The race, the model and the numbers

**The facts.**

- E1. On macOS 26 a handle on a link gives no text once the name of the link holds another link: 20 000 of 20 000 in each of three runs (premise 3). On macOS 27 and on Linux it gives its own text every time (028 M1 to M3; this design, 20 000 of 20 000 on macOS 27).
- E2. So on macOS 26 a hold loses its text exactly when a replacement falls between its open and its question for the text. Nothing else gave no answer there: not the open, not the handle about itself, not the question about an entry (premise 1), not the question and the open of a regular file (premise 4).
- E3. *Every lost hold is paid by a replacement of its own.* Each hold opens the name anew, and holds follow one another, so two lost holds need two replacements. In the three runs the holds without a text were 0.687, 0.709 and 0.718 of the moves: 104 564 of 148 899 in all, never more than the moves.
- E4. Under a swapper that never pauses, one hold in ten lost its text (10.0, 10.5 and 10.6 per cent), and the losses come in runs: the longest was 14, 9 and 16. Were the losses independent at that rate, a run of nine or more would come 0.0013 times in the 1 012 533 holds of the three runs; it came three times at least. So a run is not a chain of unlucky holds. It is a stretch in which the reader is slower than the swapper, and how long such a stretch lasts is decided by the scheduler of a machine with three processors that runs other test programs beside the case.
- E5. *The stand-in* (section 11): on macOS 27, a hold that says “nothing, the text” when its handle has no name left after the text was read. With free processors it lost 44 491 of 400 000 holds with 60 801 moves, 11.1 per cent of the holds and 0.73 of the moves, which is the share of macOS 26, and at most 2 in a row. With 24 threads that only spin beside the case: at most 13 in a row; with 48: at most 7. With a reader that spins between its open and its questions: 399 983 of 400 000 holds lost, at most 107 961 in a row, with 1 980 230 moves. The length of a run followed the load and the speed of the reader, and nothing else.
- E6. 028 M25 and AA4 had already measured the same race for another way of asking (the text by the path, checked against the handle): at most 3 in a row on APFS, 17 on ext4, 110 on tmpfs, and `Changed` in 7 to 10 of 10 000 reads on tmpfs. 028 wrote of it: “S6 is no longer a statement about a rare answer of a system: it is a race that the bound of 16 must win”. On macOS 26 that is true of the way that the walk has.
- E7. A swapper that moves at most once during a call never made a call refuse on macOS 26: 92 848 paced moves in the cases 26 and 27 of three runs, no `Changed`. Under the stand-in with the slow reader the paced case 27 passed too: 100 000 calls, 49 974 moves.
- E8. The frozen cases 20, 21, 22, 25 and 28 fail at one `Changed` (`read_until_done` of the support decides every answer at once). Under the stand-in with the slow reader, case 20 as main has it failed at call 1 with `Changed` after 99 moves; under a stand-in in which every lost hold is followed by 31 more, seven cases failed at their first `Changed`. On macOS 26 itself none of them has answered `Changed` in 1 500 000 calls.

**The estimate.** Only the longest run of each run is printed today, so the distribution is not known; this task makes the cases print it (P5). With what there is: one run of 16 or more in 1 012 533 holds is 0.40 for a run of the case, 400 000 holds. Let the count of runs of `n` or more fall by a factor `q` for every hold more. The three longest runs (three of 9 or more, two of 14 or more, one of 16) give `q` between 0.71 and 0.86; the stand-in under load gives about 0.55; 0.92 is taken as a heavy tail. Then the expected count of runs of `n` holds or more in 400 000 holds is `0.40 × q^(n − 16)`:

| `n` | `q` = 0.55 | `q` = 0.71 | `q` = 0.86 | `q` = 0.92 |
| --- | --- | --- | --- | --- |
| 16 | 0.40 | 0.40 | 0.40 | 0.40 |
| 32 | 0.000 03 | 0.001 7 | 0.036 | 0.105 |
| 64 | 1 in 10^13 | 3 in 10^8 | 0.000 3 | 0.007 |
| 128 | below 10^-20 | below 10^-15 | 2 in 10^8 | 0.000 04 |
| 256 | below 10^-20 | below 10^-20 | below 10^-15 | below 10^-9 |

The row 16 is what case 86 does today: it fails about one run in three. The row 32 is both a test that would fail at 32 in a row and the walk answering `Changed` to a reader of the kind of case 86, because the second attempt holds the same link directly after the first: somewhere between one run of the case in 30 000 and one in ten. It is an extrapolation from three maxima and must not be read as more.

**What follows.**

- *No bound makes the race impossible, and none can be measured by this loop.* Under a replacer that never pauses, a reader that is slow enough loses every hold (E5), whatever the bound.
- *For a deploy that replaces a link once, the answer is not a number.* One replacement costs one hold at most (E3), so a call during which the link is replaced `k` times loses at most `k` holds in all, and `Changed` by this cause needs sixteen in one step of each attempt: thirty-two replacements during one call. A deploy that replaces `current` once, or a few times, cannot come near it at any bound above the count of its replacements. “Rare enough” for that use is “never”, and 16 gives it (E7).
- *A test that fails on a length of a run judges its own two threads, not the system.* That is what failed.

## 5. Decisions

- **D1. The failure is a fault of the test and of the statement S6 of 028; the walk did what 028 specifies, and that is right.** From section 3: at sixteen holds in a row the walk makes its second attempt, at thirty-two it answers `Changed`, and it never hands out a third file. The case fails one attempt earlier, on an outcome of a race between its own threads (E4). Reference: 028 D18, L1, A3, N5; `CLAUDE.md`, “Tests and time” (a test never depends on how long something takes).
- **D2. macOS 26 is a system that Pero supports** (assumption A1, as 139 A1, 034 A7 and 035 A8). The concept says “Linux and macOS are supported” and names no release.
- **D3. `MAX_ASKS` stays 16, nothing pauses, and the walk asks as it asks.** No bound removes the race and the loop can measure none (section 4); a larger bound makes the price of an entry that gives no answer at rest larger (028 N2; G1, 12) without a fact that asks for it. A pause would be a sleep outside the clock in a function that has no clock and may not wait (028 N3; `CLAUDE.md`, “Clock”), and `std::thread::yield_now` promises nothing that a test could hold. Section 6 has every way that was weighed.
- **D4. S6 is restated as what the walk rests on:** a question, a hold or an open gives no answer only while the entry that it asks is being replaced; every one that gives none has a replacement of its own, and one that no replacement meets answers (E1 to E3). This is the statement from which “one replacement never gives `Changed`” follows, which is what a caller needs.
- **D5. The unit cases 85, 86 and 88 count every run and print the runs by their length; no length fails them. They fail by the rule of D4:** when more calls gave no answer than the second thread made moves. The rule reads two counts after both threads have ended, so it depends on nothing that a scheduler decides, and a system that gives no answer without a replacement fails it (section 11: 200 000 against 25 521). Reference: `CLAUDE.md`, “Tests and time”; 028 T9, “no answer is not a failure in these cases”.
- **D6. On macOS the swapper of every frozen swap case that is not paced gets a limit: at most eight moves while no call of the reader returns** (`frozen-change.diff`). A call then sees nine replacements at most, fewer than the sixteen of one attempt, so holds without a text cannot make a call refuse there, and the cases 20, 21, 22, 25 and 28 keep their two answers and stay strict on both systems. Linux keeps the swapper that never pauses: there a handle gives its text whatever happens to the name, and the numbers of 028 T6 were measured with that swapper. The other way, to allow `Changed` in those five cases on macOS, was dropped: it would widen the cases by a prediction, since no such `Changed` was seen (034 D3 widened a frozen case only as far as a run had shown), and it would weaken them on every Mac, where a `Changed` for a link under one walked path is a fault that they exist to catch. Reference: 028 T5; `CLAUDE.md`, “Tests” (a frozen test changes through specification review).
- **D7. H2 of 028 is narrowed to what holds:** no `Changed` for one link under one walked path on a system whose holds always answer, and on a system that gives a hold no answer when its link is replaced during that hold, none while the link is replaced fewer than sixteen times during an attempt. N5, T5, T9, V5 and section 14 of 028 follow (section 10).
- **D8. The decision of case 86 about one hold becomes a function that a test can give built answers,** and a new unit test gives it sixteen, seventeen and forty holds in a row without an answer. That is the stand-in for a system that the loop does not have: it holds on every machine and in every run that the change of D5 is in place. Reference: section 12, “How many runs”.
- **D9. None of the changed comments names a release of a system** (028, section 8: “neither comment names a version that a later run could prove wrong”). The comments say “a system that gives no answer for a link that is replaced during a hold” and “as a macOS was seen to” do.
- **D10. The merge condition has the form of 035, section 13:** one run of `check-macos` on the pushed branch, read by a list, at most three starts. It is judged by the tests that this task changes, by name (section 12).
- **D11. No split and no new dependency** (section 14).

## 6. The remedies that were weighed

| Remedy | Verdict | Why |
| --- | --- | --- |
| The cases count and print, and fail by “no answer without a replacement” (D5) | **Taken** | It holds what the walk rests on and depends on no race |
| A limit for the swapper of the frozen cases on macOS (D6) | **Taken** | The cases stay strict; the race cannot fail them |
| A larger `MAX_ASKS`: 32, 64, 128, 256 | Not taken | Section 4: every bound is lost to a reader that is slow enough; which bound is “enough” cannot be measured here; and the unit case would still fail at the new length with the chance of its row |
| A pause between two holds | Not taken | The functions are synchronous, have no clock and promise to wait for nothing (028 N3); a sleep outside the clock is forbidden; `yield_now` cannot be held by a test that does not measure time |
| The text by the path, checked against the handle (028, Appendix A) | Not taken | It has the same window, between the open and the second question, on every system (028 M25: up to 110 in a row on tmpfs) |
| The text first, and what the handle is afterwards | Not taken | It narrows the window and does not close it, and a handle that is no link then answers the question for a text with the very error that means “no answer” |
| Holds without a count while the handle proves a replacement (its link count is 0) | Not taken; for the person | It would end `Changed` by this cause, and it removes the bound of 028 N2: under a replacer that never pauses a call could hold a thread of the daemon without end. It cannot be run on the Mac of the loop |
| `Changed` allowed in the five frozen cases on macOS | Not taken | D6 |
| The case left out on macOS, or its failure turned into a line | Not taken | The other ends of the case (another text, no link, a changed number) hold S2 and S3, and a fault there is a third file |
| macOS 26 declared unsupported | For the person | D2 is the default |

## 7. The interface

### 7.1 Public: unchanged

No public item of `pero-platform` changes: `open_walked`, `walk_path`, `WalkedPath`, `WalkError` with its variants and messages, `open_regular`, `OpenedFile`, `LastLink`, `EntryKind`, `OpenError`, `Platform`. No private function outside `#[cfg(test)]` code changes, and no constant: `MAX_ASKS` is 16 and `MAX_LINKS` is 40.

### 7.2 The documentation comments

Four texts of `crates/pero-platform/src/walk.rs` change. The words are bound; the line breaks are the developer’s, with no line longer than the file has today. Each old text stands once in the file at main 07828a7.

**K1.** In the comment of `open_walked`, the sixth behaviour. Old:

```text
/// 6. No question, no hold and no open gives no answer sixteen times in a row.
```

New:

```text
/// 6. A question, a hold or an open gives no answer only while the entry that it asks is
///    being replaced: every one that gives none has a replacement of its own, and one that
///    no replacement meets answers.
```

**K2.** In the same comment, the paragraph on “no answer”. Old:

```text
/// out of date. So an entry for which a system gives that error when nothing moves is
/// `Changed`.
```

New:

```text
/// out of date. So an entry for which a system gives that error when nothing moves is
/// `Changed`. And where a system gives a hold no answer when its link is replaced during
/// that hold, as a macOS was seen to give the text of such a link none, a link that is
/// replaced during sixteen holds in a row puts an attempt out of date.
```

**K3.** In the same comment, the paragraph “What it gives when the path changes during the call”. Old:

```text
/// be [`WalkError::Changed`]. When the old target of a replaced link is removed, the call
/// walks once more and answers for the new target.
```

New:

```text
/// be [`WalkError::Changed`]. It can be too on a system that gives no answer for a link that
/// is replaced during a hold (the sixth behaviour below): there a link that is replaced at
/// least sixteen times during each of the two attempts can be answered so, and one
/// replacement during a call never is. When the old target of a replaced link is removed,
/// the call walks once more and answers for the new target.
```

**K4.** The comment of the variant `WalkError::Changed`. Old:

```text
    /// sixteen times in a row. The last cause is the one that need not be a change: an entry
    /// for which a system gives that error when nothing moves is answered so too, and trying
    /// again does not help there.
```

New:

```text
    /// sixteen times in a row. Under a replacement the last cause is a change too: the link
    /// was replaced at least sixteen times during each attempt, and a caller may try again
    /// later. It is also the one cause that need not be a change: an entry for which a system
    /// gives that error when nothing moves is answered so too, and trying again does not help
    /// there.
```

The comment of `Halt::OutOfDate` and of the three functions `question`, `hold` and `open` stay as they are: they describe the bound, which does not change.

### 7.3 Private: the support of the unit cases

All of it is `#[cfg(test)]` code. Names and signatures are bound, because the unit tests of this specification name them.

In the module `premise` of `crates/pero-platform/src/sys/mod.rs`:

```rust
/// The calls of one question or one open that gave no answer, with the lengths of their
/// runs. A run is calls in a row without an answer. How long a run gets is the outcome of
/// a race between the case and its second thread, so no length of a run fails a case.
#[derive(Default)]
pub(crate) struct NoAnswers {
    /// How many calls gave no answer.
    pub(crate) times: u64,
    /// The most of them in a row.
    pub(crate) most: u64,
    row: u64,
    /// How many runs that have ended had each length.
    ended: std::collections::BTreeMap<u64, u64>,
}

impl NoAnswers {
    /// A call gave no answer.
    pub(crate) fn none(&mut self);
    /// A call gave an answer.
    pub(crate) fn answered(&mut self);
    /// The runs by their length: `none`, or `<length>: <count>` for every length that a
    /// run had, in rising order, joined with `, `. A run that has not ended counts with
    /// the length it has.
    pub(crate) fn runs(&self) -> String;
}

/// The rule of S6: no more calls gave no answer than the second thread made moves.
/// `moves` is the count after the second thread has ended.
pub(crate) fn paid(premise: &str, none: u64, moves: u64) -> Result<(), String>;
```

`none` no longer returns a `Result`. The constant `IN_A_ROW` is removed. `Swapper`, `Rounds`, `rounds`, `turn`, `say`, `ROUNDS`, `MOVES_FLOOR` and `NAMES_AN_ANSWER` are unchanged.

The text of the `Err` of `paid`, with `{premise}`, `{none}` and `{moves}` as given:

```text
{premise}: {none} calls gave no answer and the name was replaced {moves} times: a call gave no answer without a replacement of its own. This failure names an answer: it is never flaky and is never run again
```

In the module `tests` of the same file:

```rust
/// What case 86 counts, and what it decides for one hold.
#[derive(Default)]
struct HoldTally {
    text_a: u64,
    text_b: u64,
    open: u64,
    itself: u64,
    text: u64,
    flags: u64,
    none: NoAnswers,
}

impl HoldTally {
    /// One hold of the name. An `Err` names an answer that the premise does not allow.
    /// A hold that gave nothing is counted and is never a failure, however many came in
    /// a row.
    fn hold(&mut self, hold: io::Result<Hold>) -> Result<(), String>;
    /// The line of case 86.
    fn line(&self, passed: u32, holds: u64, moves: u64) -> String;
}
```

The two new unit tests, in the same module:

- `sys::tests::a_run_of_holds_without_an_answer_is_counted_and_fails_nothing`
- `sys::tests::calls_without_an_answer_are_paid_by_replacements`

The three lines (P5), with `R` the text of `NoAnswers::runs`:

```text
pero-platform: premise 1 (the question about an entry): P of 4 rounds passed; C calls, M moves, K times a symbolic link, K times no answer, at most K in a row; the runs by their length: R
pero-platform: premise 2 (one hold of a link): P of 4 rounds passed; C holds, M moves, K times the text a, K times the text b; no answer: K times the open, K times the handle about itself, K times the text, K times the flags, at most K holds in a row; the runs by their length: R
pero-platform: premise 4 (a file whose name is replaced): P of 4 rounds passed; C calls, M moves; the question: K times a regular file, K times no answer, at most K in a row, the runs by their length: R; the open: K times the file x, K times the file yy, K times no answer, at most K in a row, the runs by their length: R
```

Each is the line of 028 with the runs added, so what reads the old lines still finds every number where it was.

### 7.4 The frozen target `platform_walk`

The change is `frozen-change.diff` in this folder, a unified diff against main 07828a7 that `git apply --check` accepts from the root of the repository. The acceptance test author applies it as it is. What it adds to `tests/acceptance/tests/platform_walk/support/swap.rs`:

```rust
/// The most moves that a swapper with a limit makes while no call of the reader returns.
pub const MOVES_A_CALL: u64 = 8;

/// How the swapper of a round spaces its moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace { Free, Limited, Paced }

impl Pace {
    /// The pace of a case whose swapper is not paced: free on Linux, with a limit on macOS.
    pub fn not_paced_on(platform: Platform) -> Pace;
}

/// What a swapper with a limit keeps.
#[derive(Debug, Default)]
pub struct Limit { /* private */ }

impl Limit {
    /// Whether the swapper may make a move, now that `calls` calls have returned.
    pub fn allows(&mut self, calls: u64) -> bool;
    /// The swapper has made a move.
    pub fn moved(&mut self);
}

/// For case 29: a swapper with a limit and no reader; the moves at each of its waits.
pub fn moves_at_each_wait(name: &str, first: &str, second: &str, times: u64) -> Vec<u64>;
```

`Plan::paced: bool` becomes `Plan::pace: Pace`. In `swapped.rs` the helper `not_paced` gives `Pace::not_paced_on(Platform::current())`, the helper `paced` gives `Pace::Paced`, and one test is new: `swapped::case_29_a_swapper_with_a_limit_makes_eight_moves_and_waits_for_a_call`. Section 9 has every hunk with its reason.

## 8. Statements

### The walk

- W1. No line of `crates/pero-platform/src/` changes outside documentation comments and `#[cfg(test)]` code. `MAX_ASKS` is 16.
- W2. A hold that gave nothing is made again by the name, at most 16 holds in one step; then the attempt is out of date; a call whose two attempts are out of date answers `WalkError::Changed` after exactly 32 holds and has opened no file (028 L1, A3, D18). Unchanged, and held by unit case 89 of 028, which is unchanged.
- W3. No public item of the crate changes (7.1).

### The system (S6, as D4 has it)

- S6. A question, a hold or an open gives no answer only while the entry that it asks is being replaced: every one that gives none has a replacement of its own, and one that no replacement meets answers. So a call during which a link is replaced `k` times meets at most `k` holds without an answer, and fewer than sixteen replacements during an attempt never put it out of date by this cause.

### The unit cases

- P1. No count of calls in a row without an answer fails the case 85, 86 or 88. The crate no longer holds the texts `gave no answer sixteen times in a row` and `sixteen holds in a row gave nothing` in a failure, and no constant `IN_A_ROW`.
- P2. `NoAnswers`: `none` adds 1 to `times` and to the run that is open, and `most` is the length of the longest run so far. `answered` ends the open run and counts it under its length; it does nothing when no run is open. `runs` is `none` when no call gave no answer; otherwise `<length>: <count>` for every length, in rising order of the length, joined with `, `, and a run that is still open counts with the length it has. After two runs of 1 and an open run of 2: `times` 4, `most` 2, `runs` `1: 2, 2: 1`.
- P3. `paid(premise, none, moves)` is `Ok(())` when `none <= moves` and otherwise the `Err` with the text of 7.3. `paid("premise 2", 8, 7)` gives `premise 2: 8 calls gave no answer and the name was replaced 7 times: a call gave no answer without a replacement of its own. This failure names an answer: it is never flaky and is never run again`.
- P4. Each of the cases 85, 86 and 88 ends in this order: it reads the moves, stops its second thread and takes the count of moves that the stop returns, or the count read before when the stop failed; it writes its line, whether it passed or failed; it fails with the failure of its rounds when there is one; it fails when the second thread failed; and it fails with the `Err` of `paid`, given `premise 1`, `premise 2` or `premise 4` and the count of calls without an answer. For case 88 that count is the questions without an answer plus the opens without an answer.
- P5. The lines are those of 7.3.
- P6. `HoldTally::hold` decides for one hold as case 86 of 028 does, without the count in a row. `Ok(Hold::Link)` with the text `a` or `b` adds to `text_a` or `text_b`, ends an open run, and asks the handle once more about itself: the same device and file number is `Ok`; an error of the kind `InvalidInput` adds 1 to `itself` and is `Ok`; another number is `Err` with `premise 2: the handle changed its number from … to …`; another error is `Err` with `premise 2: the handle, asked once more about itself, failed with …`. Another text is `Err` with `premise 2: the hold gave the text "…", which is neither a nor b`. `Ok(Hold::Nothing(which))` adds 1 to `open`, `itself`, `text` or `flags` by `which` and to the run, and is `Ok`, however many came before it. `Ok(Hold::NotALink)` is `Err` with `premise 2: the hold says that the entry is no link`. `Ok(Hold::NotOpened(error))` is `Err` with `premise 2: the open of the hold failed with …`. `Err(error)` is `Err` with `premise 2: a question to the handle failed with …`. These texts are those of main.
- P7. Everything else of the cases 85 to 88 is as 028 has it: the layouts, the four rounds, the floors of calls and of 1 000 moves, the lock by which they take turns, the line of the system, what case 85 and case 88 fail for apart from the count in a row, and the whole of case 87.
- P8. `a_run_of_holds_without_an_answer_is_counted_and_fails_nothing` gives one `HoldTally` built holds and real holds of a link at rest with the text `a`: three times nothing, a real hold, seventeen times nothing, a real hold, and forty times nothing of which one names the open, one the handle about itself and one the flags. Every one of the 62 is `Ok`. Then `none.times` is 60, `none.most` is 40, `none.runs()` is `3: 1, 17: 1, 40: 1`, the counts by call are 1, 1, 57 and 1, and `line(4, 62, 60)` is `pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 62 holds, 60 moves, 2 times the text a, 0 times the text b; no answer: 1 times the open, 1 times the handle about itself, 57 times the text, 1 times the flags, at most 40 holds in a row; the runs by their length: 3: 1, 17: 1, 40: 1`. The same tally then still fails, with the texts of P6, for the hold of a regular file, of a name that does not exist, of a link with the text `c`, and for a built `Err`.
- P9. `calls_without_an_answer_are_paid_by_replacements` holds P2 and P3 by built counts: `paid` with 0 and 0, with 40 003 and 58 239, with 7 and 7, and with 8 and 7; `NoAnswers` before any call, after an `answered` alone, and with the sequence of P2.

### The swap cases

- C1. `MOVES_A_CALL` is 8. `Pace::not_paced_on(Platform::Linux)` is `Pace::Free` and `Pace::not_paced_on(Platform::Macos)` is `Pace::Limited`. The target does not build when `MOVES_A_CALL + 1 < 16` does not hold.
- C2. `Limit::allows(calls)` is true when `calls` is another count than the one that the limit saw last, from which moment the moves count from 0, and otherwise while fewer than `MOVES_A_CALL` moves were made since it first saw that count. A new `Limit` has seen the count 0 and no move.
- C3. A swapper with a limit asks `Limit::allows` with the count of returned calls before every move and tells the limit of every move. When the limit refuses, the swapper adds 1 to its count of waits, once, and then waits with `std::thread::yield_now` until the limit allows a move or the stop flag is set. So while one call of the reader is on its way, the name is replaced at most nine times: eight, and the one move that was allowed before the call before it returned.
- C4. The cases 20 to 25 and 28 have `Pace::not_paced_on(Platform::current())`: a swapper with a limit on macOS, one that never pauses on Linux. The cases 26 and 27 have `Pace::Paced` on both, as before.
- C5. What every case allows is unchanged: two answers, and `Changed` in the cases 23 and 24 alone. The rounds, the floors, the ends of the reader, the lock and the watchdog are unchanged.
- C6. The line of a case whose swapper has a limit goes on, after the numbers of the reader, with `; the swapper waited W times for a call to return`, with the sum over the rounds that passed; the report of a failed round has the same words after its numbers. The line of any other case is as before.
- C7. Case 29: the values of C1; the rule of C2 by built counts (eight moves and no ninth while no call has returned; eight more after one; a count that starts again only when the count of calls is another); and a swapper with a limit and without a reader, on a link in a new temporary folder, that has made exactly 8, 16, 24, 32 and 40 moves at its first five waits, when the test adds one returned call after each. A swapper that has made more moves than `wait × 8` before its wait number `wait` fails the case at once with `case 29: the swapper has made M moves before its wait number W, and its limit allows L`.
- C8. The target `platform_walk` has 25 tests. It has no `cfg(target_os)`, no `unsafe`, no sleep and no read of the time (028 T1, T2). Of the files under `tests/acceptance/` the task changes `tests/acceptance/tests/platform_walk/swapped.rs` and `tests/acceptance/tests/platform_walk/support/swap.rs` and no other, and after the change they are the files of main 07828a7 with `frozen-change.diff` applied.

### The comments and the documents

- K1 to K4. The four comments have the new texts of 7.2.
- K5. None of the four comments names a release of a system: a comment of the public interface says nothing that a later run could prove wrong (D9). The test code may name macOS 26 where it says why a rule exists.
- AM1. `tasks/028-platform-link-walk/spec.md` has the texts of 10.1.
- AM2. `tasks/028-platform-link-walk/test-cases.md` has the texts of 10.2.

## 9. The frozen change, hunk by hunk

`frozen-change.diff` changes two files: `support/swap.rs` with 193 lines added and 18 removed in 20 hunks, and `swapped.rs` with 86 added and 11 removed in 4 hunks. `git apply --check` accepts it at main 07828a7. The design review of this task is the specification review of this change (`CLAUDE.md`, “Tests”); the acceptance test author applies it and records it in `notes.md`, and the main session records the new commit for the two files.

`support/swap.rs`:

| Hunk (its first line in the old file) | What changes | Why |
| --- | --- | --- |
| 28 | The header of the file gets the point “A swapper with a limit” | The rule of C3 and its reason are written where the support is described |
| 48 | The description of the line of a case gets the words of C6 | C6 |
| 91 | The constant `MOVES_A_CALL` | C1 |
| 172 | The types `Pace` and `Limit` | C1, C2. The rule is a type of its own so that case 29 can hold it by built counts, on both systems |
| 219 | `Plan::paced: bool` becomes `Plan::pace: Pace` | A swapper has three kinds now |
| 234, 243, 251 | `Numbers` gets the count `waits`, a constructor and a reader of the count | C3 counts its waits; the constructor is shared with `moves_at_each_wait` |
| 297 | `Counts` gets `waits`; the new function `waits_text` | C6, in one place for the line and for the report of a failed round |
| 329, 360 | `Passed` gets `pace` and `waits`, and its line ends with `waits_text`; `rounds` takes the plan first and adds the waits | C6 |
| 471, 503, 511 | `Round` gets `pace`, and its report of a failed round has `waits_text` | C6: a failed round says whether the limit was reached |
| 571, 589 | `swap_until_stopped` takes a `Pace`, asks the limit before each move, waits when it refuses, and tells it of each move | C3. The wait ends on the stop flag, as the wait of a paced swapper does, so a reader that has ended never leaves the swapper waiting |
| 675, 683, 704 | `round` passes the pace on and builds its numbers with the constructor | Follows from the hunks above |
| 751 | `Counts` of a passed round carries the waits; the guard `StopOnDrop` and the function `moves_at_each_wait` | C7: the rule is held with a real swapper and without a reader, so that no number of the case depends on what a reader does |

`swapped.rs`:

| Hunk | What changes | Why |
| --- | --- | --- |
| 1 | The header names the cases 20 to 29, the limit on macOS and case 29; the imports | C4, C7 |
| 47 | `not_paced` gives `Pace::not_paced_on(Platform::current())` | C4. This line is the change of the cases 20 to 25 and 28 |
| 68 | `paced` gives `Pace::Paced` | The cases 26 and 27 are unchanged in what they do |
| 361 | The new test `case_29_…` | C7 |

Removed lines: every one is a line that a hunk above replaces by its new form (the field `paced`, the parameter `paced`, the two format strings, the literal of `Numbers`, the header lines and the import lines). No expectation of a case is removed or loosened: the allowed answers, the floors and the ends of the reader are not touched by any hunk.

## 10. Amendments of 028

Each amendment gives the old text, which stands exactly once in its file at main 07828a7, and the new text that takes its place. A new paragraph or a new row is given with the text after which it stands. Marks have the form “(Text of 036: …)” or, inside a table row, “(text of 036)”. The developer applies them. No statement of 136, 137 or 139 changes (section 13).

### 10.1 `tasks/028-platform-link-walk/spec.md`

**(a)** A new paragraph after the paragraph that begins:

> Design iteration 2. `notes.md`, “Design 2”, lists how each finding

New paragraph:

> Task 036-platform-walk-bound-macos-26 changed statements of this specification after unit case 86 failed on a runner with macOS 26 (run 53061345296 of the workflow `check-macos`) with sixteen holds in a row that gave nothing. On that system a handle on a link gives no text once the name of the link was replaced, so how many holds in a row lose their text under a swapper that never pauses is the outcome of a race and no property of the system. The walk did not change, and neither did a type or a signature. Changed: S6 and the paragraph after it; H2; N5; T5; three rows of T9 and the paragraph after them; V5, which gets a note; and one limit of section 14. The old and the new text of each stand in section 10 of `tasks/036-platform-walk-bound-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 036.

**(b)** S6. Old:

> - S6. No question, no hold and no open gives no answer sixteen times in a row.

New:

> - S6. A question, a hold or an open gives no answer only while the entry that it asks is being replaced: every one that gives none has a replacement of its own, and one that no replacement meets answers. (Text of 036: the statement. Before, it said that nothing gives no answer sixteen times in a row, which no system can promise under a replacer that never pauses.)

**(c)** The paragraph after S6. Old:

> where S6 fails, a call answers `Changed` where H2 promises none. A system that breaks one fails its unit case with the name of the behaviour.

New:

> where S6 fails, one replacement can cost a call more than one hold, and a call can answer `Changed` where H2 promises none. A system that breaks one fails its unit case with the name of the behaviour. (Text of 036: what follows from S6 as it is now.)

**(d)** H2. Old:

> It never answers for a file that the path named at no moment, and it does not answer `Changed`. This holds for a link at the last part and for a link above, for a path that crosses the link once or many times, and for a link that is replaced many times during the call (M10, M21).

New:

> It never answers for a file that the path named at no moment. On a system whose holds always answer, as Linux and macOS 27 were measured, it does not answer `Changed`, however often the link is replaced during the call (M10, M19, M21). On a system that gives a hold no answer when its link is replaced during that hold, as macOS 26 gives the text of such a link none, it does not answer `Changed` while the link is replaced fewer than sixteen times during an attempt (S6); a link that is replaced during sixteen holds in a row of one step, in each of the two attempts, thirty-two times during one call at least, is answered `Changed` there (N5). This holds for a link at the last part and for a link above, and for a path that crosses the link once or many times. (Text of 036: the two kinds of system. Before, the statement promised no `Changed` for a link that is replaced many times during the call, on every system.)

**(e)** N5. Old:

> The last cause is the one that is not a change of the path for certain: under a replacement it is one (S6 does not hold on that system), and at rest it is the twelfth difference of G1. On Linux and on macOS 27 no question, hold or open gave no answer even once (M19); macOS 26 is counted by the run of section 7. How often the read of one path refuses does not change with this task for a link under one walked path: never, as with the walk of 136 (M10, M21).

New:

> The last cause is the one that is not a change of the path for certain: under a replacement it is one, because by S6 each of the thirty-two that gave no answer met a replacement of its own, and at rest it is the twelfth difference of G1. On Linux and on macOS 27 no question, hold or open gave no answer even once (M19). On macOS 26 the text of a held link did not come in one hold of ten under a swapper that never pauses, with up to sixteen such holds in a row, and nothing else gave no answer (036, section 2). How often the read of one path refuses for a link under one walked path: never on Linux and on macOS 27 (M10, M21), and on macOS 26 as H2 says. (Text of 036: the cause under a replacement, and what macOS 26 answered.)

**(f)** T5. Old:

> The cases 20 to 22, 25 and 28 allow two answers and no refusal, also with a swapper that is not paced: the read of one path has no end check (D9), what gives no answer is asked again in place (D18), and no refusal came in 22 600 000 such reads with the walk of iteration 1 (M10, M13) nor in the reads of M21 and M22 with the walk as it is now. A `Changed` in one of these cases on a system that the loop could not measure is a finding with a name: S6 does not hold there, and the lines of the unit cases 85, 86 and 88 of the same run say which question or open gave no answer, how often, and how many times in a row.

New:

> The cases 20 to 22, 25 and 28 allow two answers and no refusal: the read of one path has no end check (D9), what gives no answer is asked again in place (D18), and no refusal came in 22 600 000 such reads with the walk of iteration 1 (M10, M13) nor in the reads of M21 and M22 with the walk as it is now. On Linux their swapper never pauses. On macOS the swapper of every case that is not paced, the cases 23 and 24 among them, has a limit: it makes at most eight moves while no call of the reader returns, so a call sees nine replacements at most, fewer than the sixteen of H2, and holds without a text cannot make a call refuse; case 29 holds that limit. A `Changed` in one of these five cases is therefore a finding on every system, and the lines of the unit cases 85, 86 and 88 of the same run say which question or open gave no answer, how often, and in runs of which length. (Text of 036: the limit on macOS, and case 29. Before, the swapper of these cases never paused on either system.)

**(g)** T9, the row of case 85. Old:

> or an error of another kind; or the question gave no answer sixteen times in a row | S1, S6 |

New:

> or an error of another kind; or more calls gave no answer than the second thread made moves (text of 036) | S1, S6 |

**(h)** T9, the row of case 86. Old:

> the handle, asked again, has another number; sixteen holds in a row gave nothing | S2, S3, S6 |

New:

> the handle, asked again, has another number; more holds gave nothing than the second thread made moves (text of 036) | S2, S3, S6 |

**(i)** T9, the row of case 88. Old:

> nor an `Io` of the kind `InvalidInput`; the question or the open gave no answer sixteen times in a row | S5, S6 |

New:

> nor an `Io` of the kind `InvalidInput`; more questions and opens together gave no answer than the second thread made moves (text of 036) | S5, S6 |

**(j)** T9, the paragraph after the table. Old:

> how often it gave no answer and how many times in a row at most.

New:

> how often it gave no answer, how many times in a row at most, and how many runs of each length there were. No length of a run fails a case: how long a run gets is the outcome of a race between the two threads of the case. What fails a case is a call that gave no answer without a replacement of its own, which the case knows by two counts when both threads have ended (S6). (Text of 036: the runs by their length, and the rule.)

**(k)** V5: a new paragraph after the table, that is, after the row that begins:

> | No run ran: three starts did not run, or a start was refused |

New paragraph:

> (Text of 036.) The fourth row was met: in run 53061345296 unit case 86 failed with sixteen in a row. The finding was resolved by 036: the bound stays, S6 is restated, and the case no longer fails on a length. For every run after the merge of 036 the table of section 12 of `tasks/036-platform-walk-bound-macos-26/spec.md` is read in the place of this one. It closes two gaps of this table: a unit test of the crate other than the cases 85 to 88 that fails has a row there, and a swap case that names an answer goes to design and not to development, which cannot close it.

**(l)** Section 14. Old:

> - **A system that gives no answer sixteen times in a row for an entry that is being replaced** makes a call answer `Changed` where H2 promises none (S6). Nobody measured how often macOS 26 gives no answer in a row; the unit cases 85, 86 and 88 count it in the run of section 7.

New:

> - **A system that gives a hold no answer when its link is replaced during that hold,** as macOS 26 does for the text of the link, answers `Changed` to a call during which the link is replaced in sixteen holds in a row of each attempt (H2). Under a replacer that never pauses that is a race which a slow reader loses: the longest run of such holds was 14, 9 and 16 in three runs of unit case 86 on macOS 26 (036, section 2), and no bound removes it. A link that is replaced once, or fewer than sixteen times, during a call never gives it. (Text of 036: what was measured, and what the limit is.)

### 10.2 `tasks/028-platform-link-walk/test-cases.md`

**(a)** A new paragraph after the paragraph that begins:

> Design iteration 2. The statement numbers refer to `spec.md`:

New paragraph:

> Task 036-platform-walk-bound-macos-26 changed cases of this file after unit case 86 failed on a runner with macOS 26: the rows 85, 86 and 88, the swap of the cases 20 to 25 and 28 on macOS, and a new case 29. The old and the new text of each stand in section 10 of `tasks/036-platform-walk-bound-macos-26/spec.md`, and the change of the frozen files in `tasks/036-platform-walk-bound-macos-26/frozen-change.diff`. This file holds the new text, and it holds from the merge of 036.

**(b)** The numbering. Old:

> 20 to 28 the swap cases,

New:

> 20 to 28 the swap cases and 29 the case for the limit of their swapper (text of 036),

**(c)** The swap: a new point after the point that begins:

> - *A paced swapper* (the cases 26 and 27):

New point:

> - *A swapper with a limit* (on macOS, the cases 20 to 25 and 28; text of 036): it moves as fast as it can, but makes at most 8 moves while the count of calls that have returned stands. Before a move it reads that count; when it is the count that it saw last and 8 moves were made since it first saw it, the swapper adds 1 to its count of waits and waits with `std::thread::yield_now` until the count has changed or the flag tells it to stop. So a call of the reader sees at most nine moves: eight, and the one that was on its way when the call before it returned. On Linux the swapper of these cases never pauses. The line of a case with such a swapper ends with `; the swapper waited W times for a call to return`.

**(d)** The paragraph above the table of the swap cases. Old:

> These nine cases cannot fail for a correct walk: only names move, every move of a link is a rename of a newly made link, a tree that a link has left is changed only after the move, and a paced swapper moves at most once during a call.

New:

> The nine cases 20 to 28 cannot fail for a correct walk: only names move, every move of a link is a rename of a newly made link, a tree that a link has left is changed only after the move, a paced swapper moves at most once during a call, and on macOS a swapper that is not paced makes at most nine moves during a call. Case 29 has no reader and holds that limit. (Text of 036: the limit and case 29.)

**(e)** The row of case 85. Old:

> The case fails for any other answer, and for sixteen calls in a row without an answer; the failure names the answer, the round and the call and ends with `This failure names an answer: it is never flaky and is never run again`. When the case ends, passed or failed, it writes `pero-platform: premise 1 (the question about an entry): P of 4 rounds passed; C calls, M moves, K times a symbolic link, K times no answer, at most K in a row`

New:

> The case fails for any other answer; the failure names the answer, the round and the call and ends with `This failure names an answer: it is never flaky and is never run again`. No count of calls in a row without an answer fails it. It fails as well when, after the second thread has ended, more calls gave no answer than moves were made, with `premise 1: N calls gave no answer and the name was replaced M times: a call gave no answer without a replacement of its own` and the same last sentence (text of 036). When the case ends, passed or failed, it writes `pero-platform: premise 1 (the question about an entry): P of 4 rounds passed; C calls, M moves, K times a symbolic link, K times no answer, at most K in a row; the runs by their length: R`, where `R` is `none` or `<length>: <count>` for every length of a run, in rising order

**(f)** The row of case 86. Old:

> for another text, for a handle that changed its number, and for sixteen holds in a row that gave nothing. Its line: `pero-platform: premise 2 (one hold of a link): P of 4 rounds passed; C holds, M moves, K times the text a, K times the text b; no answer: K times the open, K times the handle about itself, K times the text, K times the flags, at most K holds in a row`

New:

> for another text, and for a handle that changed its number. No count of holds in a row that gave nothing fails it; it fails, as case 85 does, when more holds gave nothing than moves were made (text of 036). Its line: `pero-platform: premise 2 (one hold of a link): P of 4 rounds passed; C holds, M moves, K times the text a, K times the text b; no answer: K times the open, K times the handle about itself, K times the text, K times the flags, at most K holds in a row; the runs by their length: R`

**(g)** The row of case 88. Old:

> a size of one file with the bytes of the other among them, and for sixteen calls in a row in which the question, or the open, gave no answer. Its line: `pero-platform: premise 4 (a file whose name is replaced): P of 4 rounds passed; C calls, M moves; the question: K times a regular file, K times no answer, at most K in a row; the open: K times the file x, K times the file yy, K times no answer, at most K in a row`

New:

> a size of one file with the bytes of the other among them. No count in a row fails it; it fails, as case 85 does, when the questions and the opens without an answer are together more than the moves (text of 036). Its line: `pero-platform: premise 4 (a file whose name is replaced): P of 4 rounds passed; C calls, M moves; the question: K times a regular file, K times no answer, at most K in a row, the runs by their length: R; the open: K times the file x, K times the file yy, K times no answer, at most K in a row, the runs by their length: R`

**(h)** A new row in the table of the swap cases, after the row of case 28:

> | 29 | (Text of 036.) No reader. `file(<t>/x, "x")`; `file(<t>/y, "y")`; `link(<t>/p, "x")` | The values of the support: the pace of a case that is not paced, for Linux and for macOS; the limit of 8 moves. The rule of the limit, by built counts. Then a swapper with a limit on `<t>/p`, with links to `x` and to `y` in turn: the test waits with `wait_for` until the swapper waits, notes its moves and adds one returned call, five times | Free on Linux and with a limit on macOS. Eight moves and no ninth while no call has returned, and eight more after each returned call. The swapper has made exactly 8, 16, 24, 32 and 40 moves at its five waits; more than its limit allows before a wait fails the case at once | T5 | A |

## 11. How it is tested

`test-cases.md` has the cases. By kind:

- **Acceptance** (kind A): the new case 29 and the swap cases 20 to 28 with the changed support, in the frozen target `platform_walk`, which then has 25 tests.
- **Unit** (kind U): the two new tests; the cases 85, 86 and 88 as changed; the cases 87 and 89 and every other unit test of the crate, unchanged.
- **Reading** (kind R): by the code reviewer, the local diff: that no product line changed, the comments, the removed texts, the amendments, the frozen files against the diff; and, in a scratch copy, the seeded faults and the stand-in below.
- **Command** (kind C): by the integration tester: the check, the unit tests and the target on macOS 27, the same on Linux in a container, the documentation.
- **The pull request check and the macOS run** (kinds I and M): section 12.

**What is testable before the runner.** That a run of any length fails nothing and is counted and printed (P8, on every machine); that the rule of D5 fails a system that gives no answer without a replacement (P9, and the stand-in); that the limit of the swapper is exact (case 29, on both systems); that nothing of the walk changed (the unchanged tests of 028). **What is not:** what macOS 26 prints for the runs by their length, that its count of holds without a text stays below its moves in a fourth run, and how often the swapper of the frozen cases waits there. The run of section 12 is the first to say.

**What the design ran,** in a scratch copy of the tree at 07828a7 with a prototype of 7.3 and with the frozen change, on macOS 27.3.1, build 26C91, 12 processors, as an ordinary user (`notes.md` has the commands and the lines):

- The unit tests of `pero-platform` with the prototype: `ok. 124 passed`. Every count of “no answer” was 0 and every line ended with `the runs by their length: none`. The linter for the crate with `--all-targets -- -D warnings`: clean.
- *The stand-in for macOS 26* (E5): in `hold_link`, after the text was read, a handle whose link count is 0 is answered as `Hold::Nothing(NoAnswer::Text)`. Scratch only, never committed. With it the unit tests passed (124), and premise 2 printed `44491 times the text`, 60 801 moves and `the runs by their length: 1: 44489, 2: 1`. With 24 spinning threads beside case 86: `at most 13 holds in a row; the runs by their length: 1: 33069, 2: 265, 3: 33, 4: 15, 5: 9, 6: 5, 7: 1, 9: 1, 13: 1`. With a reader that spins between its open and its questions: 399 983 holds without a text, at most 107 961 in a row, 1 980 230 moves, and the case passed.
- *A seeded fault of the system:* a hold that gives nothing for every second call, whatever the entry. Case 86 failed as designed: `premise 2: 200000 calls gave no answer and the name was replaced 25521 times: a call gave no answer without a replacement of its own. This failure names an answer: it is never flaky and is never run again`.
- *The frozen target as main has it,* under the stand-in: with free processors 24 passed and no case answered `Changed`; with the slow reader case 20 failed at call 1 with `Changed`, after 99 moves, and the paced case 27 passed; with a stand-in in which every lost hold is followed by 31 more, the seven cases 20, 21, 22, 25, 26, 27 and 28 failed at their first `Changed`.
- *The frozen target with the change:* `ok. 25 passed`, twice; the lines of the cases 20 to 25 and 28 ended with `; the swapper waited W times for a call to return` with `W` from 3 to 16 in 100 000 calls, and the counts of moves were as without the limit (case 20: 48 494). Under the stand-in with the slow reader, case 20 passed: `100000 calls returned, 757164 moves, … ; the swapper waited 94317 times for a call to return`, and no `Changed`. The linter for the target: clean.
- *A seeded fault of the support:* without the line `limit.moved()` case 29 failed at once with `case 29: the swapper has made 27 moves before its wait number 1, and its limit allows 8`.

## 12. The run on macOS 26

The loop has no macOS 26. The first run of this change against that system is on the runner of GitHub, and the task is pushed once (`CLAUDE.md`, “Push once per task”). The model is section 13 of the specification of 035; this section repeats its rules so that it stands alone.

**What is on record** (139, section 11). `gh workflow run` is not among the commands that `.claude/settings.json` allows: the publish session issues it and the person approves it at the prompt, as with the push. All runs of the workflow are in one group with `cancel-in-progress`, so a new run ends one that is in progress, whichever branch either is for. The job has a limit of 30 minutes. The nightly runs were created between 10:55 and 11:18 UTC. The test step has `--no-fail-fast`, so a run goes through every target whatever fails.

**How many runs it would take, and what stands in for them.** Without this change, case 86 failed in one run of three. With a chance `p` of failing in one run, `n` runs in a row pass without the change with the chance `(1 − p)^n`. For `p` = 1/3 that is 0.67 for one run, 0.20 for four, below 0.05 from eight runs on and below 0.01 from twelve. But `p` is known from three runs only: it lies somewhere between about 0.01 and 0.9, and at 0.1 it takes 29 runs to come below 0.05. **One passing run therefore shows nothing by itself: the unchanged test passes two times in three.** Three starts cannot tell the change from its absence by counting, and the loop does not try to. Two things stand in:

1. *The built sequence* (P8). A unit test gives the rule of case 86 sixteen, seventeen and forty holds in a row without an answer, on every machine and in every run of the check. It passes with the change, and with the old rule put back in its place it fails (reading 26 of `test-cases.md`, part (a)). That the failure of run 53061345296 cannot come again is known from this test and from reading 22 (the failure text is gone from the crate), not from a count of runs.
2. *The line of the run itself.* From this task on case 86 prints the longest run and every length. A run on macOS 26 in which the line says `at most K holds in a row` with `K` of 16 or more, and the test is `ok`, has shown the change against the very answer that failed. That comes about one run in three; in the others the line still gives the first measured distribution of the runs on that system.

**V1. Before the push** everything that can be known locally is known: `scripts/check.sh` is green in the worktree on macOS 27; the integration tester has run the unit tests of `pero-platform` and the target `platform_walk` on macOS and on Linux on ext4 in a container (cases 33 to 35 of `test-cases.md`), and the lines of the unit cases 85 to 88 and of the swap cases of both systems are in `integration-N.md`.

**V2. The publish session and the run.** The session does what `CLAUDE.md` gives it: it updates the branch with main, runs the check, pushes once, opens the pull request and waits for the check on Linux. For this task the main session gives it one job more, in words, when it starts it: the run of `check-macos` for the pushed branch, by the five points below. It reports the Linux check and that run together. No other role session starts a workflow run.

1. *When a run counts.* The step that runs the check is the step `Build, formatting, linter and tests` of the job `check (macos-latest)`. A run **ran** when that step started and ended by itself: `gh run view <id> --json status,conclusion,jobs` shows it with the conclusion `success` or `failure`. A run **did not run** when that step never started: the job has no step, a step in front of it failed, or the run was cancelled before it. A run was **cut off** when the step started and did not end by itself. Where the record leaves open whether a cancelled step had started, its log decides: the script writes `==> dashboard: install` first. The conclusion of the run as a whole decides nothing.
2. *Before a start* two things hold. The time, read with `date -u`, is not between 10:30 and 12:00 UTC. And `gh run list --workflow check-macos.yml --limit 10 --json databaseId,status,event,headBranch,createdAt` shows no run whose status is other than `completed`; when it shows one, the session waits until that run is completed and looks again. It cancels no run.
3. *The start* is `gh workflow run check-macos.yml --ref task/036-platform-walk-bound-macos-26`. The command waits for the person. The session issues it once for a start; it does not rephrase it, wrap it or issue it again while it waits. A start that the person refuses is reported, and the outcome is “no run ran”.
4. *The wait.* The session finds the run with `gh run list --workflow check-macos.yml --branch task/036-platform-walk-bound-macos-26 --event workflow_dispatch --limit 1 --json databaseId,status,createdAt` and looks at it with `gh run view` until its status is `completed`. When it is not completed 45 minutes after it was created, the session stops waiting, cancels nothing, reports the id as a run that is still waiting, and makes no further start; the outcome is “no run ran”, and the main session looks at that run later.
5. *A second and a third start.* A run that did not run is no result. The session starts the workflow again, by the points 2 and 3, at most two times more: three starts in all, each approved by the person, and none at or after the first 10:30 UTC that follows the push. A run that was cut off is read first: when its log shows a failure, or the `test result` lines of the unit tests of `pero-platform` and of `platform_walk`, it is reported as a run that ran; otherwise it showed nothing and is started again within the same three starts. **A run that ran is never started again, whatever it shows:** a green run is not repeated to count it, and a red one is not repeated to make it pass. The session uses neither `gh run rerun` nor `gh run cancel`.

**V3. What is reported,** for every start: the id of the run, the commit, and which of the three kinds it was. From a run that ran, word for word:

1. The conclusion of the step, and whether the parts of the script in front of its tests passed.
2. The line `pero-platform: system …` and the line `platform_walk: the system: …` of the log: the release, the build and the processors.
3. The four lines `pero-platform: premise 1` to `premise 4`.
4. The `test …` lines of the five unit tests of V4, and the `test result` line of the unit tests of `pero-platform`.
5. The nine lines `platform_walk: case 20` to `case 28`, and the `test result` line of `platform_walk`.
6. The line `config_link_premise: case 1: …`, for the record of the other walk.
7. The list of the targets that failed, as Cargo prints it at the end of the test step, or that there is none; and for every target that failed its `test result` line and every line of it that names an answer.

The main session copies the lines of the points 2, 3 and 5 to the board, for 033 and 138.

**V4. The condition of merge.** The task is merged when the Linux check is green and one run of `check-macos` on the pushed branch ran in which both of these hold:

- each of the five unit tests that this task changes or adds is `ok`: `sys::tests::case_85_premise_1_the_question_about_an_entry_whose_link_is_replaced`, `sys::tests::case_86_premise_2_one_hold_of_a_link_that_is_replaced`, `walk::tests::case_88_premise_4_a_regular_file_whose_name_is_replaced`, `sys::tests::a_run_of_holds_without_an_answer_is_counted_and_fails_nothing` and `sys::tests::calls_without_an_answer_are_paid_by_replacements`;
- the `test result` line of `platform_walk` says `ok. 25 passed; 0 failed`.

What other tests and targets did in that run is no part of the condition (V5). When no run showed these tests either way, the task is merged on the Linux check alone: it repairs a test that makes main red about one night in three, and leaving it out repairs nothing. It then stays open on the board, and the first nightly run on main that ran decides. No run showed them when three starts did not run, a start was refused, a run is still waiting, the first 10:30 UTC after the push has come, or the run that ran failed in front of its tests.

**V5. What follows each outcome.** A run that ran is read by what its log shows. This table takes the place of 028 V5 for every run after the merge.

| Outcome | It means | What follows |
| --- | --- | --- |
| V4 holds, and the line of premise 2 says `at most K holds in a row` with `K` of 16 or more | The system gave the answer that failed run 53061345296, and the case counted it | V4 is met; the task is merged. The board says that the change was shown against that answer, with the line |
| V4 holds, and `K` is below 16 | The run did not meet a run of sixteen. Nothing is shown about the change on that system beyond that it breaks nothing | V4 is met; the task is merged, and the board says that the change holds by the unit test of P8 and was not met on the system. The next nightly runs are read for `K` and for the runs by their length |
| In a run in which V4 holds, the lines of the cases 20 to 25 or 28 count waits of the swapper above 0 | The limit of C3 was reached that many times: the reader was slower than the swapper there | Nothing for the merge. The counts go to the board, for 033 and 138 |
| Case 85, 86 or 88 failed with `a call gave no answer without a replacement of its own` | S6 as this task states it does not hold on that system: one replacement can cost more than one call, so a single replacement might make a call refuse | No merge. A finding, P1, against S6 and D4, with the line of the case. Development cannot close it: the main session decides between the one return to design and a block |
| Case 85, 86 or 88 failed with another answer: another kind of entry, another text, no link, a changed number, an error of another kind | One of S1 to S5 of 028 does not hold on that system; a call can answer for a third file | No merge. A finding, P0 or P1, against the statement that the failure names. To design, as the row above |
| One of the two new unit tests failed | The code is not as 7.3 and P8, P9 say | No merge. A finding, P1, to development |
| Another unit test of `pero-platform` failed: case 87 or 89 of 028, or any test that this task does not change | A fault of merged code on that system, which this task neither made nor repairs | The five tests of V4 are still read one by one, and when they and `platform_walk` passed, V4 is met and the task is merged. The failed test gets a top-priority task of its own with its lines (`CLAUDE.md`, “Tests”) |
| A case of `platform_walk` from 20 to 22, 25 to 28 names `Changed`; or any case from 20 to 28 names another answer | With at most nine replacements during a call, holds without a text cannot be the cause (C3). Either the walk has a fault, or the system gives no answer in a way that E2 and S6 do not describe | No merge. A finding, P0 for a third file and P1 for a refusal, with the lines of the unit cases 85 to 88 of the same run. To design, never to development alone: the code of the walk is not changed by this task, so development has nothing to close |
| Case 29 failed, or a case from 1 to 15 | Case 29: the support is not as C2 and C3 say, or the system runs it otherwise than the loop saw. A fixed case: merged code of 028 | No merge. Case 29: a finding, P1, against C7, a wrong expectation of a frozen test, to design. A fixed case: a top-priority task of its own |
| V4 holds, and another target or package failed | A fault of other merged code on that system | V4 is met; the task is merged. Each such target gets a top-priority fix task of its own |
| The run ran on another macOS than 26 | Nothing about macOS 26: the label `macos-latest` has moved | V4 is judged as written, and the board says that the change was not run on macOS 26. The main session tells the person |
| The step failed in front of its tests | Nothing about the change | No further start. For the merge it is “no run showed the tests” |
| No run ran | Nothing is known of that system | V4: the merge on the Linux check, the task open on the board, and the first nightly run on main that ran decides |
| After the merge: a nightly run on main that ran shows V4 | As the first two rows, by its line | The task is closed on the board, if it was open |
| After the merge: a nightly run on main that ran is red in one of the five unit tests or in `platform_walk` | A red main | A new top-priority task with the lines that name an answer, by the rows above; this task is closed with a pointer to it |

**V6. What the run cannot show.** That `Changed` never comes to a reader under a replacer that never pauses: this task does not claim it (H2 as amended). That the limit of the swapper keeps the frozen cases from that race: that holds by the rule (C3) and by case 29, not by a count of green runs. And whether S6 holds: a run can only fail to break it.

**V7. Until the merge.** A nightly run on main that fails in case 86 with `sixteen holds in a row gave nothing` before this task is merged is the fault that this task repairs: it opens no new task and is noted on the board with its line. The runs of `check-macos` share one group, so the main session starts no run of the workflow between the push of this task and its publish report.

## 13. Notes for other tasks

**033-platform-link-attempt and 138-config-links-platform** (not started; they build on the walk). They may rely on this, on Linux and on every macOS:

1. A call answers for the old target, for the new target, or with `WalkError::Changed`; never for a file that the path named at no moment (028 H1, H2; section 3).
2. `Changed` by holds without an answer needs a link that is replaced at least sixteen times during each of the two attempts, thirty-two times during one call. One replacement during a call costs one hold at most and never gives `Changed`; neither do fifteen.
3. They may **not** rely on “no `Changed` for one link under one walked path, however often it is replaced”: on macOS 26 that does not hold (H2 as amended). A caller that must not fail a read while a link is being replaced again and again tries again on `Changed`, which the variant allows (028 N5), and on nothing else; whether and how often it does is their design. A test of theirs that runs a swapper without a pause against the walk on macOS must either allow `Changed` or give the swapper a limit, as `platform_walk` now does.
4. The facts of macOS 26 that they need are E1 to E4 and the lines that V3 brings to the board.

**`pero-config` as merged (136, 137, 139).** It does not call the walk of this crate, so nothing of its behaviour changes and no statement of the three tasks is amended. Its own walk asks the text by the path, and on macOS 26 that question lost its text in 1.5 per cent of the calls with at most three such questions in one call (section 2), against a bound of sixteen per entry. The frozen premise case of 139 (`config_link_premise`, case 1) fails when the sixteenth question of one call gives no text: that is the same kind of rule as the one that failed here, at numbers that are far from its bound, because that question loses only when a replacement falls inside the one call to the system and not between two of them. Nothing is proposed for it. Should a nightly run ever fail there with that text, the remedy of this task is the model.

**028.** Its pull request is merged. The amendments of section 10 are applied by the developer of this task.

**For the backlog, not a row.** Code review 2 of 028 noted that `hold_link` has no seam through which a test of the crate could give the walk a system that loses holds under a real swap; the stand-in of section 11 is such a seam as a scratch change. A task for it is worth its price only if the person wants the walk run against a model of macOS 26 in every check.

## 14. Files, the crate, dependencies, split

The task owns the crate `pero-platform`.

| Who | Changes |
| --- | --- |
| The design | `spec.md`, `test-cases.md`, `notes.md` and `frozen-change.diff` in this folder; the section `## 036-platform-walk-bound-macos-26` of `docs/open-questions.md` |
| The acceptance test author | `tests/acceptance/tests/platform_walk/swapped.rs` and `tests/acceptance/tests/platform_walk/support/swap.rs`, by applying `frozen-change.diff`; the list in `notes.md`. No other file under `tests/acceptance/` |
| The developer | `crates/pero-platform/src/sys/mod.rs`: the test support and the tests of 7.3. `crates/pero-platform/src/walk.rs`: the four comments of 7.2, and case 88. `tasks/028-platform-link-walk/spec.md` and `tasks/028-platform-link-walk/test-cases.md`: section 10. `notes.md` |
| The publish session | Nothing in the tree; the run of section 12 and its report |

No new dependency. No change elsewhere is needed, so no task is listed for another crate. The task depends on no unmerged task.

No split. The change is about 150 lines of test code in two files of the crate, about fifteen lines of comment, 279 lines added to two frozen files, and the texts of two documents: one pull request that a reviewer reads in one session.

**For the board.** The design proposes no new row. Two things for the main session: after step 2a the record of the frozen files of `platform_walk` moves to the commit of the acceptance test author of this task (`CLAUDE.md`, “Tests”); and the rows of 033 and 138 get the four points of section 13.

## 15. Known limits

- **On macOS 26 a call can answer `Changed` for one link under one walked path** when the link is replaced during sixteen holds in a row of each attempt. Under a replacer that never pauses that is a matter of how slow the reader is, and no bound removes it (section 4). It was not seen in 1 500 000 calls of the swap cases on that system. A link that is replaced once during a call never gives it.
- **The distribution of the runs on macOS 26 is not known.** The table of section 4 is an extrapolation from three maxima. The cases print the distribution from this task on.
- **On a Mac the frozen swap cases no longer run against a swapper that never pauses.** Their swapper pauses only when eight moves were made while no call returned: 3 to 16 times in 100 000 calls on the Mac of the loop, with the counts of moves unchanged. The number by which each case catches the faults of 028 T6 was not measured again under the limit.
- **The rule of D5 is new on a system that no machine of the loop has.** In three runs the holds without a text were 0.69 to 0.72 of the moves, and by E3 they cannot pass the moves; a system on which they do fails the case, by design, with a failure that is a finding and not a flake.
- **The tests cannot tell one release of macOS from another,** so the limit of the swapper holds on every macOS, where only macOS 26 needs it.
- **S6 cannot be shown to hold; a run can only break it.**

## 16. Assumptions, and what is for the person

The assumptions are also in `docs/open-questions.md`, section `## 036-platform-walk-bound-macos-26`.

- **A1.** The macOS of the runner, macOS 26, is a system that Pero supports (D2).
- **A2.** The failure is a fault of the test and of S6 of 028; the walk is right and does not change (D1).
- **A3.** `MAX_ASKS` stays 16; no pause and no other way of asking (D3).
- **A4.** S6 is restated: every call without an answer has a replacement of its own (D4). It rests on the reading of E1 and E2 and on three runs in which the share was 0.69 to 0.72.
- **A5.** The unit cases fail by that rule and by no length of a run (D5).
- **A6.** The frozen swap cases get a swapper with a limit on macOS and allow no new answer (D6).
- **A7.** `Changed` for a link that is replaced thirty-two times during one call, on macOS 26, is an answer that the product accepts: H2 of 028 is narrowed, and the specification of 028 is amended in place, with marks (D7).
- **A8.** The run on the runner follows the numbers of 139: three starts, 45 minutes, no start between 10:30 and 12:00 UTC; when no run shows the tests, the task is merged on the Linux check and stays open on the board (D10).

For the person:

1. **Which releases of macOS Pero supports.** The concept names none. This is the fourth fault that only the runner with macOS 26 showed (139, 034, 035, 036), and the loop runs macOS 27. Were macOS 26 not supported, this task would still be needed in part: a unit test must not fail on the outcome of a race.
2. **Whether `Changed` under a replacer that never pauses is accepted on macOS 26** (A7). The design accepts it: it needs thirty-two replacements of one link during one call, a deploy does one, and a caller can try again. If the person wants a walk that never refuses there, section 6 names the one way that would do it (holds without a count while the handle proves a replacement) and its price: a call that has no bound under such a replacer, and a rule that no machine of the loop can run. It would be a task of its own.
3. **The starts of `check-macos`** for the pushed branch need the approval of the person at the prompt, up to three (section 12).
4. **A machine with macOS 26** would settle in an hour what this design estimates from three lines: the distribution of the runs, and S6. Nothing is asked unless the person has one.

## 17. Not verified

- Nothing ran on macOS 26. What the changed cases print there, whether the holds without a text stay below the moves in a fourth run, and how often the limited swapper waits there, is first known from the run of section 12.
- That a handle on a replaced link gives no text *because* the link has no name left is a reading of the line of premise 3; the stand-in is built on it and gave the share of macOS 26 (E5), which supports it and does not prove it.
- The prototype ran on macOS 27 only. Nothing of this design ran on Linux: the changed unit cases and the changed target are first run there by the integration tester (case 35). On Linux the swapper of the frozen cases has no limit, and case 29 runs its limited swapper there too.
- `scripts/check.sh` was not run by the design; the unit tests of the crate, the target `platform_walk` and the linter for both were.
- The two new unit tests ran under other names than 7.3 gives one of them, with the same body.
- The amendments of section 10 and the comments of 7.2 were checked as texts: each old text stands exactly once in its file at 07828a7 (`notes.md`). They were not applied, and `cargo doc` was not run with the new comments.
- The number by which the swap cases catch the faults of 028 T6 under the limit on macOS was not measured.
- What 136 and 137 make of a refusal was read in their specifications and in `crates/pero-config/src/links.rs`; no caller of the walk of this crate exists to be run.
