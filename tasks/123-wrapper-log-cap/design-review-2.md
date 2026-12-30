Verdict: approved

# 123-wrapper-log-cap: design review 2

Reviewed: the difference between bb90e50 and 05d8134, which is `spec.md` (21 lines), `test-cases.md` (24 lines), the section `## 123-wrapper-log-cap` of `docs/open-questions.md` (6 lines) and the section “Design 2” of `notes.md`. Read against it: the acceptance tests as they were written at bb90e50, all 14 files of `tests/acceptance/tests/wrapper_log_cap_pure/` and `tests/acceptance/tests/wrapper_log_cap/` in full, and the section “Acceptance tests” of `notes.md`. The difference changes no file under `tests/` or `crates/`.

No P0, no P1 and no P2 finding. Six P3 findings for the backlog. **The freeze can be bb90e50**: no frozen line has to change.

## The findings of design review 1

Review 1 had no P0, P1 or P2 finding. Its nine P3 findings:

| Finding | State |
| --- | --- |
| F1, the grep of case 66 | Resolved. Run as the file has it: six lines, all under `src/tests/` |
| F2, `git diff main` in cases 65 and 72 | Resolved, and case 59 with them. One remark, G3 below |
| F3, two generators | Resolved. The convention now says what the frozen generator does: the whole draw modulo m |
| F4, case 10 | Resolved. The sentence says what the frozen test does |
| F5, CD10 is an assumption | Resolved: CA15, in section 13 and in `docs/open-questions.md`. One remark, G6 below |
| F6, a `+` behind the note | Resolved as I worded it. My wording was not exact: G4 below |
| F7, “extended” | Resolved: the three texts are named |
| F8, the reader of the store against this writer | Open, P3, left to the backlog, which is right: it is a new case of kind A |
| F9, two inexact texts | Resolved: `UnexpectedEof` in CR2, CE5 and case 52; CU1 and the entry of `docs/open-questions.md` |

## Findings

### G1 (P3). The comment at the head of `step.rs` describes the text of design 1

`tests/acceptance/tests/wrapper_log_cap_pure/step.rs`, lines 5 to 8; `test-cases.md`, case 22 and the paragraph under it.

The comment says “The case lists `.timeout(…)` among the calls” and “the two texts were not brought together by this test”. The first is no longer true of the case. The comment asserts nothing, it names the rule that holds (XC1), and the paragraph under case 22 says in so many words that the comment speaks of design 1, so a reader who follows either pointer is not misled. It may stay.

To resolve: when the file is changed through a specification review for another reason, the acceptance test author brings the comment up to date. No change is asked for now.

### G2 (P3). The entry for the person says that frozen tests hold CK2 next to `timeout`; they do not

`docs/open-questions.md`, the entry “Question, from the acceptance test author (design 2)”: “held by reading (review case 55) and by the frozen tests of 120 and 122, which set timeouts and run unchanged”. `spec.md`, CK2; `test-cases.md`, cases 40 and 55.

The frozen tests of 120 and 122 never call `log_cap`, which did not exist when they were frozen. They hold that a step without a cap keeps its timeout on a build with the cap, and nothing about the two calls on one step. The unit tests of 120 to 122 in `crates/pero-wrapper/src/tests/document.rs` set a timeout and compare single members of the document, or two documents that were built by the same calls with each other, and never a whole document with what it must be, so they do not hold it either. That `log_cap` leaves a timeout as it was, and `timeout` the cap, rests on review case 55 alone. The paragraph under case 22 says exactly that (“by reading, in case 55, and by no test”); the entry for the person says more.

To resolve: let the entry say what the paragraph says. And unit case 40 can hold half of it inside XC1: when it compares the whole document of the step with `.log_cap(65_536)` with the document of 121 and the one member more, a `log_cap` that sets or changes any other member, a timeout among them, fails it, and no test sets a timeout for that.

### G3 (P3). The command of cases 59, 65 and 72 now reads the commit and not the working tree

`test-cases.md`, cases 59, 65 and 72; CY1, CY6, section 9.4. The form is the one I proposed in F2.

`git diff main...HEAD` compares the merge base with the commit at the head. A change that the developer has not committed yet is not seen: the command of case 65 ends with 0 while `sequence.rs` is changed in the working tree. I did not try it, because I change no tracked file; it follows from what the form compares. The code reviewer and the integration tester (case 72) read the committed branch, so the change is found there; the developer’s own run is the one that can pass by mistake.

To resolve: say that the developer runs case 65 after the commit, or write it against the working tree: `git diff --exit-code $(git merge-base main HEAD) -- …`.

### G4 (P3). The sentence for the clients about `+` is exact for one stream only

`spec.md`, section 11, the note for 151, 152, 153, 158 and 161: “An entry with `+` directly behind the note continues an entry that was dropped: it is shown on its own and never joined to the entry in front of the note”. 015 F6.7: an entry with `+` continues the latest entry *of the same stream* before it. The wording is the one I asked for in F6.

With two streams the rule a client needs is by stream. The first entry of a stream behind the note can be the second or a later entry of the tail, and when it has `+`, the entry it continues may be among the dropped ones; a client that joins it to the latest entry of its stream finds that one in the head and joins across the note. The other way round, the entry directly behind the note continues an entry of the head, and not a dropped one, when nothing of its stream was dropped. Nothing of this task’s product depends on the sentence; it is a note for other tasks.

To resolve, when 151 to 153 are designed: behind a note, the first entry of each stream is shown on its own when it has `+`, and nothing is joined across a note.

### G5 (P3). In the target with a real wrapper, a look that finds no log file is passed over at any time, not only before the log exists

`tests/acceptance/tests/wrapper_log_cap/support.rs`, `Case::look`; `test-cases.md`, the convention “A look at the log” and case 30 (“Every look at the log found a whole version”); CR6. It is the first of the readings that the test author names.

The reading is needed and right for the looks before the wrapper has created the log (121 G6), and it is the reading of the frozen target of 121. As written it also passes over a missing file after an earlier look has found the log, where CR6 says that the name leads to a whole version at every moment. No correct product is failed by it. A writer that takes the name away for a moment is caught by case 10, whose reader fails on a file that it cannot read, and by review case 51 (one rename gives the name), so nothing is left unheld.

To resolve, if the target is ever changed through a review: a look that finds no file after an earlier look found one fails the case.

### G6 (P3). Three small inexact texts

- `spec.md`, the paragraph under the title, and `notes.md`, “Design 2”: “changed … no statement of what the product does”. CR2 and CE5 now name the kind of the error for a read that gave too few bytes, `UnexpectedEof`. That is what F9 asked, and it makes a statement of the product narrower. No test can provoke it; review case 52 reads it.
- `spec.md`, CA15, and the entry in `docs/open-questions.md`: “Measured … 6 to 9 milliseconds for a drop on macOS, 8 to 13 on Linux”. Both are numbers of models of the copy, in Python by the design and in Perl by review 1, and neither is a number of the product. The entry is read by the person and should say so; CU2 and CU3 already do.
- `test-cases.md`, the paragraph on case 10: “for this case the reference may keep a generated entry as its number and its length”. The frozen target keeps every entry of the form `entry(i, n)` so, in every case. It is how the test stores its own list and changes nothing that a case asserts.

## The points of the main session

**1. Case 22 and XC1.** The contradiction is gone. A timeout is named in ten places of the two texts, and none of them is a test of this task that sets one: CK2, which is a statement of the product; XC1 and XC6; the first safety rule; case 22 and its paragraph; review cases 55 and 58; and the two paragraphs on the iteration. Case 22 has no `.timeout(…)`, and XC1, the first safety rule and review case 58 say the same thing in the same strictness.

The safety rule is whole. A step that a test only builds is covered by the letter of XC1 and of the first safety rule. In the two frozen targets the word `timeout` stands in comments only, `.grace(` stands once, in case 22, on a step that is given to nothing, and neither `kill`, `send_signal`, `request_stop`, `Stopper` nor `ProcessRef` stands in a line of code; the pure target names neither `Launcher`, `launcher`, `Sandbox::start_daemon` nor `pero_exe`. For the developer and the code reviewer: the unit tests of 120 to 122 in `src/tests/document.rs` set timeouts, and the unit cases of this task come to stand in the same files, so review case 58 is read over what this task adds, not found by a search of the folder; and a document that a unit test writes by hand (case 41) gets no `timeout` member either.

CK2 next to `timeout` is held by review case 55 and by no test, and that is enough; it is not a P2 gap. The reasons: that the two calls can be written in any order is a matter of their types, which case 22 holds for `log_cap` (`fn(StepStart, u64) -> StepStart`) and the frozen tests of 120 for `timeout`. What is left is that neither call changes the member of the other. Each call of the builder assigns one member of the document (`document.rs` as it is), the cap is a `u64` and the timeout a `Duration`, so a slip that puts one into the member of the other does not compile, and case 55 now names the check. A unit case that held it would be a test of this task that sets a timeout, and XC1 would have to be narrowed for it: a weaker safety rule for a risk of this size is the worse trade. Other statements of this task are held by reading alone for the reason that no test can stage them (CR2, CE4, CY3); here the reason is that no test may. G2 has the one inexact sentence and a way to hold half of it by a unit case without a timeout.

**2. The test of case 22 against the case as it reads now.** They agree call for call: `StepStart::new(RunId::new(t0(), 7), StepKey::Step(StepId::new("s").unwrap()), 1, "true", "/w", "/x/attempt-1.result.json")`; `.env` with `PATH` = `/usr/bin:/bin` and `TOKEN` = `tok-123-not-real`; then `.log_cap(65_536)`, `.log_file("/x/attempt-1.log")`, `.mask(["tok-123-not-real"])`, `.log_cap(1_048_576)` and `.grace(Duration::from_secs(10))`, in this order, and no other call. The four texts are `{:?}` and `{:#?}` of the step and of its clone, each searched for `tok-123` and `/usr/bin`; the four traits are asked by a function; `log_cap` is taken as `fn(StepStart, u64) -> StepStart`. `t0()` of the target is `2026-12-25T03:00:00.000Z`. No frozen line must change.

The comment in lines 5 to 8 may stay (G1). The freeze is bb90e50. The other changed texts that touch cases of kind A say what the frozen tests already do: the generator of `wrapper_log_cap_pure/support.rs` takes the whole draw modulo n; the test of case 10 fails a run that reached 400 000 entries with fewer than 2 000 reads with a message that names the bound and the scheduling; and no file of either target holds a timeout.

**3. The other changed sentences.** Each says what was asked. No decision, nothing of the interface and no case of kind A but 22 changed. One statement of what the product does is narrower: CR2 with CE5 (G6).

| Sentence | Asked by | Judged |
| --- | --- | --- |
| The paragraphs on the iteration in both files | — | Right, but for “no statement of what the product does” (G6) |
| CD10, “Assumption CA15”; CA15 in section 13 and in `docs/open-questions.md` | F5 | As asked. The numbers are those of the two reports; they are of models (G6) |
| CR2, CE5, case 52: `UnexpectedEof` | F9 | As asked. `FileExt::read_exact_at` of `std` gives this kind, so the plainest code meets it |
| XC1, the first safety rule, case 22 and its paragraph, case 55, the row of CK2 | The test author | Point 1 |
| Section 7.2, the three texts that are replaced | F7 | As asked; the table has a row for each of the three |
| Section 10, the size | The main session | Right: 3 163 lines in 14 files, 1 465 of them in the two `support.rs` (counted). The task stays one pull request: the frozen tests of 220, merged, have 4 089 lines in the 15 files of one target |
| Section 11, the sentence on `+` | F6 | As I worded it; G4 |
| CU1 and the entry “Settled by design review 1” | F9, point 7 | Right. Still not run on Linux: any Rust code, as it says |
| The convention “Generated” | F3 | Right, and it is what the tests do |
| The paragraph on case 10 | F4 | Right, and it is what the test does (G6 for “this case”) |
| Cases 59 and 65, three dots | F2 | As asked, case 59 more than asked and rightly; G3 |
| Case 66, without `-E` | F1 | As asked. The added sentence matters: a rendered table shows the bars without their backslashes, and that form prints nothing |
| The entry on case 22 in `docs/open-questions.md` | The test author | The decision is right; one clause says too much (G2) |

The commands as they are written now, run here:

- Case 65: ends with 0 and prints nothing. Local main is 462ada2, which is the merge base since the merge 573430c, so today two dots would give the same; the three dots keep it right when main moves.
- Case 59: runs and prints nothing, as it must before development.
- Case 66, taken out of the file by a script and run through `/bin/sh` with the grep of macOS (BSD grep 2.6.0): six lines, all under `crates/pero-wrapper/src/tests/` (five `spawn_local` in `tests/sequence.rs` and `tests/capture.rs`, one `std::thread::yield_now` in `tests/stopping.rs`), none outside. The same command with plain bars prints nothing, and so does the form of design 1.

The table of statements still agrees with the “Checks” columns in both directions for all 67 statements of section 5, with case 55 now among the cases of CK2, and the five old texts of section 7.1 still stand exactly once each in the specification of 121 after the merge of main (script).

**4. The readings of the tests.** I found no reading that the specification does not give, and no assertion that a correct product can fail. The references of both targets are CF2 to CF4 in their letter: the head as the longest run of first entries of at most `Q` bytes, the tail from the first entry behind the head that begins at `C − Q` or later in the file as it is, with the lengths of the header and of the note counted, and the time of the note taken from the entry that did not fit. The readings that the author names:

- *A look before the log exists is no look.* Within the specification (121 G6, and the frozen target of 121 does the same). It is applied wider than needed: G5.
- *The end of the look before it is kept over all waits of a case.* Within the specification: CF12, the end of the log never moves back.
- *`stopped` of case 31 is whole entries.* Within the specification: it is what the expectation of the case says, and the test checks before it starts anything that these bytes are the file of its reference in front of the first drop, 65 533 bytes.
- *Case 33 (b) is a second sandbox.* Within the specification: folders of its own.
- *The numbers a test takes.* Within the specification: those that a case states as its expectation, and the sizes of the rounds and `S(15)` as checks of the test’s own inputs, which no product can fail. I recounted them: 17 090 and 17 290 bytes of entries in a round, 274 640 for `S(15)`.
- *Checks beyond the words of a case.* Each is a statement of the specification for the same call: the exact length after every call of case 20 (CF3; 11 + 16 414·(i + 1) up to the call 3 193, then 26 213 237 + 16 414·(i − 3 194), with no second drop before the end at 26 295 307); `tmp` and the names of the folder after cases 13 to 16 (CE1, CE2, CE5, CE6); 1 000 bytes more per entry in case 11 (CF3); in case 19 no version without a note after one with a note (CF3 with CF4 and CF11) and at most one note in a run (CF11); the end of the final log in cases 30, 32 and 36 (CF12).

Not named by the author, and within the specification too: the value of the grace in case 22, which design 2 wrote into the case; the path of the error compared in case 16 (CE7); the folder that holds only the log in case 3 (CF1 with 121 G1).

## What I ran, and what I did not

Everything under `target/dr2-123/`, each command with a time limit, output to files there. No `cargo` command, no test, no wrapper and no `pero` process was run, nothing was signalled, and no container was used.

- `git diff bb90e50 05d8134` into `design2.diff`, read whole; `git diff --stat bb90e50 05d8134 -- tests crates`, which is empty.
- The commands of cases 59 and 65 as written (`case65.out`) and of case 66 as written, with two other forms beside it (`case66.out`).
- A search of the two targets for the words of the safety rules and for the names of XC2 (`safety.out`).
- `table.py` (`table.out`): the table of statements against the “Checks” columns, and the texts of section 7.1 against the specification of 121.
- `wc -l` over the two targets: 3 163 lines in 14 files.
- Read, not run: the 14 test files against the cases and against CF2 to CF4, CE1 to CE7 and the conventions.

Not run: the two targets, which do not compile before development; GNU grep for case 66, whose basic expressions take `\|` as a choice by its documentation; anything on Linux.

## Leftovers

- Processes and containers: none.
- Files: the scratch folder `target/dr2-123/` in this worktree, ignored by git: `design2.diff`, `spec-index.txt`, `case65.out`, `case66.out`, `safety.out`, `table.py` and `table.out`. It can only be removed with `rm`, which this session does not run. `target/dr1-123/` of review 1 is as it was.
