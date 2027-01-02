Verdict: approved

# 208-engine-resume: design review 2

Reviewed: design 2 (head `fd86628`, on the merge of main `6495c0f`), by the changes of `spec.md`, `test-cases.md`, `notes.md` and the section `## 208-engine-resume` of `docs/open-questions.md` since design 1, against `design-review-1.md`, the concept, `CLAUDE.md` and the merged engine. No P0, P1 or P2 finding is open. Three P3 notes follow; none asks for a change of the specification before step 2a.

## The findings of review 1

| Finding | State | Where |
| --- | --- | --- |
| F1 (P2): a cancel after a resume of a step whose loss was not certain | Closed, by resolution (a) | D14 with its weighing, WD7, RC9, the parenthesis of WD4, RC2, RC4, the new row of table 6.1 and the gaps of 6.3, the rows of section 9 for 200 C7, 200 C8, 204 HO2 with ST2.3 and 204 RS4, KL15, A2 and A5 with the sentence for an operator and choice (e); cases 81 and 82, two assertions in case 28, fault F35 |
| P3-1 | Closed | WD3, first row of table 6.1 |
| P3-2 | Closed | 4.5, section 9 (159 RE4), the row of 304 |
| P3-3 | Closed | 4.5, section 9 (013), section 10, A11 |
| P3-4 | Closed | GP5, table 6.3, section 9 (202 CV2), case 87 |
| P3-5 | Closed | the words at the top, HF1 |
| P3-6 | Closed | the last paragraph of NT5, KL16, case 88, unit case 60 |
| P3-7 | Closed | KL3, KL4 |
| P3-8 | Closed | RE7, KL9, A8 |
| P3-9 (i), (ii), (iii) | Closed | cases 83, 84, 85 |
| P3-9 (iv) | Closed in another form, which I accept | RE7, case 86, unit case 58 |

F1 is closed in substance and not only in words: the statement, the changed reading of the earlier statements, the limit, the text that the person rules on and the cases all say the same thing, and the cases agree with what the merged engine does (see “What I ran”).

## The three things not taken in as asked

1. **Resolution (b) of F1.** Accepted. Review 1 offered (a) or (b) and recommended (a). (b) changes the run task of 204 and its frozen case 30, and the designer's seeded fault F35 shows that case failing. It is rightly choice (e) of A2 for the person and a task of its own.
2. **P3-9 (iv), `NotFound` for a resting run.** Accepted, and the correction is the designer's: with the file store such a run is answered `NoRunState` and rests again. My probe confirms it (s3). Case 86 pins what the daemon really answers; the branch for `NotFound` keeps a unit case with a store that loses a run. RE7 now says for which store the branch exists.
3. **P3-6, a page that was cut, as a unit form only.** Accepted. An acceptance case would need a long row of runs whose state does not read; the function form of case 60 is the right size, and the unlisted address has acceptance case 88.

That no log line was added for D14 is right: the cancel path is not touched.

## New notes (P3, none blocks)

- N1 (P3). Section 10 of the specification cites “208 design review 1, F1” in the rows of 304 and 212, where the specification now has D14 and RC9. The final texts below cite the statements. (Section 10.)
- N2 (P3). The row of 211 does not carry KL12: a run that is resumed from outside the list reads `running` and starts nothing until `Gate::run_again` answers, after `resume` has answered. The final text below adds that one clause. (KL12, PM2.)
- N3 (P3). The designer's probe of case 82 ends at its form (a), so form (b) never ran against fault F35, and F36 to F42 were not seeded. The acceptance test author or the code reviewer seeds them. (Test cases, list O.)

## Rows for the board

The texts of section 10 of the specification are those of review 1. These are the final ones. They differ from section 10 in four places and in nothing else: the two citations of N1 (304 and 212 now cite D14 and RC9); the clause with KL12 in 211 (N2); one clause with GP5 in 212; and the end of 304, which names the task of words without an id, because the main session gives it.

For the row of 304:

“From 208: run_resume calls Engine::resume with the address of the run and the actor of the admitted identity and answers RunResponse with the summary of the StartedRun for Ok, whose status is running and which holds no cancel request; ResumeError::NotFound is not_found with the message M2 of 159; NotWaiting is conflict with the message M10 of 159; CancelRequested, NotAtRest and StepAlive are conflict as well, each with a message of 304 that names its cause, and the message of NotAtRest says that the call can be repeated when nothing of the run runs any more; NotActive, Take, UnknownSpace, Read, NoRunState, NoContext, Workflow, StepState, Write and Gone are internal (208 section 4.5); every error but Write and Gone has written nothing, and after Write a lost step can already read waiting_for_retry while the run still needs attention and holds no request, which a later resume completes (208 WR5); the stub of 159 records a resume of a run that holds a cancel request (159 RE4) and the engine refuses it, so the design of 304 names the frozen cases of 159 that end with the stub and takes each change through specification review; the answer comes when the request is in the run state and waits for no step; the StartedRun may be dropped; a call that is dropped after its first poll still runs to its end, so a client that goes away has resumed the run all the same (208 DR1), while Engine::cancel is still awaited to its end (204 code review 1, P3 number 1); a cancel that follows a resume does not ask the wrapper of the attempt that was lost to stop and does not wait for it (208 D14, RC9); the engine writes no audit event, because the request in the run state names who resumed (012 A19); the workflow record is not read, so a run of a deleted workflow is resumed (159 RE2); resume is there on an engine with a gate, a history and a checker (208 DC1); no contract type changes, and the words of run_resume change in the task of words in the contracts.”

For the row of 211:

“From 208: a run that rests keeps its run permit through a resume, and no gate is asked for its place (208 PM1); a run that is resumed without having rested in this engine asks Gate::run_again once (208 PM2), and until the gate answers it reads running and nothing of it starts, although resume has answered (208 KL12); every attempt that a resumed run starts asks Gate::step once with the pool of its step, also the new attempt of a step that was lost, whose earlier permit was dropped when the loss was recorded (208 PM3); while such a step waits for its permit it reads waiting_for_retry with a retry_at that has passed; a resumed run that comes to need attention again keeps its run permit and rests again (208 PM4); a resume that is refused asks no gate, and a resting run keeps its permit through the refusal (208 PM5).”

For the designer of 211, plainly: this text has one clause more than the one in review 1 and in section 10, the one with KL12. It names nothing that 211 has to build; it is a reason for 203's rule that `Gate::run_again` answers without the wait of a new run. D14 changes nothing for 211: a cancel of a resumed run whose step waits for its step permit drops that request, which is what 204 does already (cases 28 and 81).

For the row of 212:

“From 208: the recovery never calls Engine::resume; a run found in needs attention is adopted and rests, and a later resume finds it in the list (203 RG3; 208 RE4); a run found in needs attention with a step that already reads waiting_for_retry is such a run as well: nothing of it starts, its attention close can tell its commands an empty failed step (208 GP5), a later resume completes it (208 GP1), and a cancel of it writes that step failed and asks no wrapper to stop (208 RC9); a run found running with a resume request is a run like any other, whose steps that wait for their restart start by 203 TU6 (208 GP2); a resume that arrives while a run is being adopted waits for the adoption, and answers NotAtRest while the adopted run task still watches an attempt or runs its attention close (208 RE2, RC6); a run whose adoption failed is not resumed either: resume answers UnknownSpace, NoContext, Workflow, StepState or Read for the same reason and leaves the marker (208 RE6).”

For the new task of words in the contracts (needed; words only; the main session gives the id):

“From 208: in pero-contracts the documentation of run_resume and of RunResumeRequest, and the row of run_resume in section 7 of the specification of 013, name the three further causes of conflict that the engine answers for a run whose status is needs_attention: the run holds a cancel request, the run is not at rest yet, the wrapper of a lost step still runs; nothing is recorded then. No type changes. Where these words reach a published schema or a description of an MCP tool, the stored copy of that text changes with them, and the task names the frozen cases that compare it. Depends on 208 approved. 304 does not wait for it.”

For the new backlog task (the main session gives the id):

“From 204 code review 1 (P3 number 1) and 208 DR1: the work of Engine::cancel runs in a task of its own, as that of Engine::resume does, so that a cancel call that is dropped after its first poll neither takes a resting run out of the list nor gives its run permit back; until then 304 awaits cancel to its end.”

A resume of a run that a run task still drives (KL1) gets a row only if the person picks choice (b) of A1; it needs a contracts task first.

## For the person

Each has a default that is built; none blocks the task. The full entries with their choices are in `docs/open-questions.md` under `## 208-engine-resume`.

- **A1.** A run is resumed only when nothing of it runs any more. While another step or its failure hook still runs, which can be hours, `resume` answers a conflict and the caller asks again (KL1).
- **A2, with the decision of F1.** A lost step runs again on the caller's word. The daemon refuses only when it knows that the old wrapper still runs; where it cannot ask, it starts the step unchecked. A late result of the old attempt is not read. And the word stands afterwards: a run that was resumed and then cancelled reads `cancelled` at once, while a command of the lost attempt can still be running where the daemon could not ask about it; before the resume the same cancel would have asked it to stop and waited. The same holds for a run that a failed resume left half done, whose state names nobody who resumed it (KL3, KL4, KL15; choice (e) is the other answer).
- **A3.** `on_failure` runs once more for every resume, in the next close that runs that list; not for a resumed run that succeeds (KL8, KL10).
- **A4.** A resumed run that succeeds sends `recovered` unless a later run of the workflow has spoken; one that fails again says nothing new. With more than one run of a workflow at a time `recovered` can be missed or `failed` sent twice (KL6); a failure that was never notified can be followed by `recovered` (KL7); a later run whose state does not read is passed over (KL16).

What nobody has verified:

- The two cases with a real wrapper (50, 51), and that the two real kits can be taken in together (TX1). Nothing with a real wrapper was prototyped or run by anybody.
- The rule of `on_failure` with R and the look ahead (HF2 to HF6, NT3 to NT6) outside the designer's prototype. I read them in both reviews and ran neither.
- Fault F35 against case 82 (b), and the faults F36 to F42 at all.
- The unit cases 53 (second form) and 55 to 63 as written; the log lines (AU2 to AU4); the answer `Gone`; an error of the history and a cut page at the look ahead.
- A resume of a run that is not in the list with a recording gate (PM2, KL12), by me; the designer's prototype ran it.
- Anything on Linux; `cargo clippy`, `cargo fmt` and `scripts/check.sh` on any prototype.
- That the run task of a resumed run reads the workflow record nowhere (case 1 asserts it at the answer only).
- The sizes of section 11, which are estimates.

## The acceptance test author

The author may write from the two documents alone. The cases give exact lists, the fixture paragraph says how sleeps, stop requests and stops are read, and every new case needs only public items of the frozen kits plus the small kit of TC4. Ruled in advance, so that none of it comes back as a question:

1. **Order at the answer (RE9).** At the answer of `resume` a test asserts the two writes of the call and nothing of the run task. Whatever follows is awaited as an event (a second `ask a`, a launch) before it is asserted.
2. **Gate events.** `ask`, `grant` and `drop` appear only in a case that names the gate by hand or the gate at once. A case that says “No gate” lists none.
3. **Sleeps.** “No new sleep” compares `Rig::sleeps` read where the case says and read again at the end. For case 82 (a) the count is zero for the whole case.
4. **Questions.** Where a case fixes a count at one moment, it holds at that moment only. In case 82 (c) the questions of P2 are 1 when the engine has looked and may be 2 at the end. In case 85 the questions of Q are 2 after the second resume (WD5); the author may assert that.
5. **The empty failed step (case 87).** `PERO_FAILED_STEP` is present with the empty text, as `HENV` with an empty third argument gives it, not absent.
6. **Helpers of the frozen kits.** `Rig::ends_cancelled` compares the stored requests with cancel requests alone, so it fits case 82 and not the cases 28, 29, 39 and 81, whose requests begin with a resume request; there the kit of the target compares the list itself. Every other assertion of a frozen helper that a case reaches by its words (“the run ends cancelled”, CANCELLED) is part of the case.
7. **Not asserted in an acceptance case:** a log line, the text of an error, the answer `Gone`, and the number of turns that the engine needs.
8. **TX1.** If the two real kits cannot be taken in together, the author takes in the one that the case names first and builds what is missing in the kit of the target from public items, records it in `notes.md`, and copies or changes no frozen file. That needs no further review. Anything else that a real case cannot do as written comes back through specification review.

## What I ran and what I only read

Ran, in process, on macOS, in a scratch copy under `target/dr2-208/` with a build folder of its own, `--locked --offline`; no process was started, no real wrapper, no container, no seeded fault:

- `ops_wire_prune` case 67 alone, first: passed.
- Four probes of the new cases, on the merged engine (main `6495c0f`) with my prototype of `resume` from review 1. Each came out as its case says:
  - case 81 (a), without its gate: the cancel is `Requested`, the run ends `cancelled`, no record of a stop, no question, the count of sleeps unchanged across the cancel, `a` is `failed` with its one lost attempt (s1);
  - case 82 (c): after the look the merged list is `run needs_attention`, `request_stop P2`, `a failed`; the questions are 0 for P1 and 1 for P2; one sleep is pending; after P2 is gone the run is `cancelled`, `a` is `failed` and `b` is still `lost` (s2);
  - case 86: `NoRunState`, no event, the marker stays, `adopt` answers `Held`, and a resume with the file back answers `Ok` (s3);
  - case 87, its first half: `PERO_FAILED_STEP` is the empty text, the status is `needs_attention`, the merged list is the five events of the case, and `a` is untouched (s4).
- From review 1, on the same code: case 82 (a) (probe a1) and the cancel of a resumed run before its step starts (probe b).

Only read: everything else of design 2, namely the cases 28, 49, 81 (b), 82 (b), 83, 84, 85, 88, the unit and reading cases, section 8, and the designer's report of its runs in `notes.md`. I did not read the designer's scratch. Main has moved to `b160ce5` (210, in `pero-scheduler` only); I did not read it, and nothing of 208 touches that crate.

## Left on disk

Under the ignored `target/` of the task worktree, removable only with `rm`: `target/dr2-208/copy/` (the scratch tree with the prototype and the probes) and `target/dr2-208/logs/`. The build folder `target/dr2-208/build/` was cleared with `cargo clean`. The leftovers of review 1 under `target/dr1-208/` and `target/dr1-208-207-spec.md` are still there.

Ruling: the tests stand

## Ruling on the acceptance tests

Asked by the main session before it records the freeze, for the acceptance tests at `96f6c9a` (14 new files under `tests/acceptance/tests/engine_resume/` and `tests/acceptance/tests/engine_resume_real/`). The nine items are those of `notes.md`, “Beyond the case texts”. No test changes, and I need to see nothing again: the freeze can be recorded for the 14 files as they are.

### The nine items

1. **`active_runs` in the cases 42 (`needs_attention`), 43 (`queued`, `running`) and 88: accepted, as a ruled reading.** The fixture word cannot hold there, because the later run that the case itself made is not finished and keeps its marker (KL9; the fixture word for a later run). The ruled reading: in a case that made a later run, “the run ends S” means every part of the fixture word for the run of the case, and `active_runs` holds exactly the later runs of the case that are not finished, so none for a later run that is `success`, `failed` or `cancelled`. `kit::run_ends_beside` asserts that and nothing more; it is the stronger and the right form, since it still shows that the marker of the resumed run is gone. The text of `test-cases.md` is not changed by this ruling; a later edit of it may write the reading in (P3).
2. **A process in the second attempt (50, 51): accepted.** “A process that is not that of the first” says both that there is one and that it differs; a real wrapper always has one.
3. **The order of the queries in case 44 (a): accepted.** NT5 asks for the run list “from its newest run on”, one run a page, each query with the `next` of the answer before, so LOOK(None), then the later runs from the newest to the oldest, is what the case says, written out. Sixteen queries, as the case has it.
4. **States asserted before the action (16 (b), 19 (a), 20): accepted.** They state the start of the case and say nothing of `resume`.
5. **Awaits that keep an order (47, 13, 27): accepted.** This is advance ruling 1. “One sleep is pending” and “the run task of the cancel waits for Q” are awaited with the words that the frozen kit of 204 has for them.
6. **Whole documents for “as it was” and “unchanged” (1, 2 (b), 15, 48, 49 (b), 51, 87): accepted.** WR1 (“everything else unchanged”), WR2 (“Nothing else of it changes”) and WR3 say exactly that, and a comparison of the whole document is the only form that catches a member that was touched.
7. **Refused writes through the flag of the event (24, 25): accepted.** It is how the fixture records a refused write.
8. **“No question was asked” in case 23 as no question in the whole case up to that point: accepted.** The refusals of the case come before the question in the order of RE6, and nothing before the call asks one.
9. **Times that a case does not give: accepted.** They are chosen and compared nowhere.

### What else I looked at

A sample, read and not run: the two sections of `notes.md` on the rulings; in `engine_resume/kit.rs` the helpers `end_answers`, `run_ends` and `run_ends_beside`; in `notify.rs` the tests of the cases 42, 43 and 44; in `half_done.rs` the tests of the cases 81 (a, b) and 82 (a, b, c) and the start of 83; in `engine_resume_real/cases.rs` the assertions on the process of an attempt, by a search. In that sample nothing asserts more than its case, the fixture words and the eight rulings allow:

- The tests of 81 and 82 assert the lists, the counts of questions, the stop requests and the sleeps exactly where their cases fix them, and they agree with what I observed on the merged engine in both reviews. Case 82 (a) reads the count of sleeps as zero for the whole case, and 82 (c) reads the questions of P2 once, when the engine has looked (rulings 3 and 4). `Rig::ends_cancelled` is used in 82 (a, b) only (ruling 6).
- `run_ends` compares what follows the last write with `drop run` only when the list of the case holds `ask run`, so no case without a recording gate is asked for a gate event (ruling 2).

Not read: the other nine files in full, and the author's stand-in. I ran nothing for this ruling.

### For the main session and the code reviewer, outside the ruling

From the author's own report, none of it a reason to change a test now: case 41 (a) does not fail under fault F15 and does under F14; F19, F30 and the second half of F40 were not seeded; F12, F26, F27 and F38 were seeded in narrower forms. The code reviewer weighs these against list O of `test-cases.md` when the product code exists.
