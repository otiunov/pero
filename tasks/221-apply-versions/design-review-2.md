Verdict: approved

# 221-apply-versions: design review 2

Reviewed at 7a6c876: the changes since fd7b722 in `spec.md`, `test-cases.md`, `notes.md` (“Answers to design review 1”) and the section `## 221-apply-versions` of `docs/open-questions.md` (A1 to A17), against `design-review-1.md`, `CLAUDE.md` of this worktree, 016 (Q13, B29 to B32), 111 (GN3, SD5, SD6, RM3 and finding 11 of its design review 2), 130 (V2), 220 (T1 to T4, its `B`), 013 (B6), 140 (section 12) and the merged code and tests of `pero-state`. The designer's second prototype, `target/design2-221/proto/`, was read (its library only) and not changed.

Open: 0 P0, 0 P1, 0 P2, 2 P3.

The one blocking finding of review 1 is resolved, and I checked it by running, not by reading: I typed the recording store with its poll numbers and its failing methods, and the changed cases, from `test-cases.md` alone, and ran them against the designer's library and the real crates on macOS and on Linux with 12 and with 2 processors, with and without busy threads. Every expected value came out as the document writes it, in every round, and each of the five seeded yields makes its case fail in every round on every system. The nine P3 findings are answered. The design itself did not change. Two new P3 findings do not block.

## The findings of review 1

1. **P2, the cases 65 and 89 depended on scheduling: closed.** The cases now count polls and compare nothing that the system decides. ST4, DL2 and D11 state what they check. The runs are in “The poll numbers on both systems” below: no round of 2,900 without a fault gave another answer than the document, and the faults of review 1 are seen in every round. What a case does not fix is the number itself, which is right: it varies (51 or 52 in 65 (a), 1 or 2 in 65 (b)).
2. **P3, a check with a partial environment: closed.** Case 49 (c) to (e) gives the values of the document. With the designer's fault (no pools, an empty `path`, no default command) on Linux, (c) with `GPU` answers the refusal in the place of `created`, and (d) and (e) answer `created` in the place of the refusal: all three parts fail.
3. **P3, A1 and the pause that is forgotten without a delete: closed.** A1 in the specification and in `docs/open-questions.md` names the case, and the note for 302 carries it to the README.
4. **P3, the order of the text of `DamagedRecord`: closed.** The way out stands before the path. Case 27 with a path of 5,000 letters: both messages are exactly 512 characters, and the second still holds `an apply without a base version replaces the file /aaa`.
5. **P3, a source root with control characters: closed as a decision that is passed on** (D22, A17, the question for 016 Q13, the notes for 152, 153, 161, 200 and 300). The rating is in point 2 below.
6. **P3, X1 and G4 of 220: closed.** Section 3 says that both end with this task and that no frozen test holds either.
7. **P3, a failed delete that removed the workflow: closed.** `DeleteError::removed()` with ER7; it gives the right answer for all ten values of the cases 20 to 25 and for the errors of the real calls of the cases 95 and 97. Note 3 for 300 and the note for 231 ask the method and name no variant. Both error types are still 88 bytes.
8. **P3, a tombstone that cannot be used: closed.** DM5, a sentence in D14, and case 110, which gives the three answers, the calls and the files of the document.
9. **P3, the configuration of case 4: closed.** `LAB` stands in the document; `TargetSpace::of` gives `LAB_VALUE`, and case 5 compares member by member.
10. **P3, “root included”: closed.** The five cases no longer ask the system for a refusal, and the head of `test-cases.md` says what the cases rest on. Point 3 below.

## New findings

1. **P3. Nothing says that an apply answers in the poll of its last store call, and no case sees an await there.** Specification ST4 (“between the start of the first store call and the answer of the last”), against DL2, which says for a delete “not before the first and not after the last”; section 13, note 2 (“hand `applied` to the scheduler before anything else is awaited”) and note 6 (“after it nothing is awaited that can be interrupted (CK3, ST4)”, which is more than ST4 says); cases 65 and 68. I seeded a sixth fault, one `tokio::task::yield_now().await` after `accept_workflow` has answered and before the function returns. The cases 65 (a), 65 (b) and 89 hold in 200 of 200 rounds with it, on macOS and on Linux, and case 68 as it is worded does not cover the place. With the fault a delete of the same name that runs in that gap answers `deleted` before the apply answers `created`, and the workflow does not exist afterwards; a handler that follows note 2 then gives the scheduler a workflow that is gone, after the word that it is gone. Without the fault the apply answers in the poll of its calls (poll 2 for calls at poll 2), and the gap does not exist. It is rated P3 because nothing after the last store call needs an await (the answer is built and one log line is written, AN1, LG1), so the fault is not one that a developer meets by accident, and its effect needs two commands for one name in the same instant. What resolves it: one clause in ST4, as DL2 has it (nothing is awaited after the last store call, so the future is complete in the poll of its store calls), and one comparison in case 65 (when the awaited action is complete, the counter equals the poll number of its calls). Until then: the developer awaits nothing after `accept_workflow`, as note 6 already asks, and the code reviewer reads case 68 up to the return of the function.
2. **P3. “The function follows the contract without a change” holds, but one frozen case does not.** Specification, section 12 (the question for 016 Q13) and D22; `notes.md`, answer 5 (“a contract that later refuses it changes no test of this task”); case 42 (d). The question that is passed on names both halves of 130 V2, no control character and no `..`. A clause against control characters changes no frozen case of 221. A clause against `..` changes case 42 (d), which freezes that `/a/../b/` is accepted and recorded as written, and it changes the list of accepted texts that 016 Q13 itself gives, with the frozen cases of 016. Whoever takes the question should know that the two halves do not cost the same; one sentence in section 12 would say it.

## The three points I was asked to look at hardest

1. **DL2, a delete that is complete at its first poll.** The developer can meet it. A delete runs no check, so T1 to T4 of 220, which bind the calls of `check_file` and `check_environment`, do not touch it. Everything before the first store call is a comparison of values (DL1), the three store calls are complete at their first poll with the `FileStore` (111 GN3; small state files are written in place, `CLAUDE.md`, “Async runtime”), and the log line is not awaited. The prototype meets it on both systems, also when the future is polled outside every runtime. It is more than finding 11 of 111 asks, which is only that nothing is awaited between the three calls, and both additions earn their place: “not after the last” is what makes the delete and the word to the scheduler one step (note 3 for 300) and what makes a dropped command safe (note 6); “not before the first” costs nothing and lets the case be one poll made by hand. It agrees with 111. What it binds: the developer of 221; 300, which passes the `FileStore` as it is, puts no store in between that yields, and tells the scheduler before it awaits anything, all three written in section 13 (notes 3, 5 and 6); 222 and 231 through their own notes. 304 calls neither function and is not bound. One consequence to know: case 89 fails as soon as a delete moves its store work to the blocking pool or the store gets a call that waits, so such a change comes back through a specification review, which is what A14 intends.
2. **D22, the source root is passed on and not refused.** “Accept what the contract accepts” is the simplest decision that does not contradict the concept, and it is the only one that does not contradict the contract: the concept sets no rule for the characters of the path (“the clone path that pero apply sent”), and 016 Q13 says in so many words that `/a/../b/` and `/ü b` are “accepted and kept as they are written, since nothing else of the path is looked at”. A refusal in this crate would be a second rule beside `validate()`, the stub of 156 would answer differently from the daemon, and contracts are changed by the contracts owner. **It is not a P1 for this task. It is a contracts matter, rated P3,** and it is on record as A17 and as the question of section 12. Two things decide the rating. A member gains no access: a step is a shell command that runs as the daemon's user (140, section 12). And the source root opens no new door: I applied three workflows whose `run` text holds an escape sequence of a terminal, U+202E, and a line break followed by a forged log line, and layer 1 accepts each (`created`, and the accepted definition holds them), as it accepts what a step prints into its log. So every client that prints a text of a workflow has to treat it as data whatever the contract says about the source root, and the notes for 152, 153, 161, 200 and 300 ask exactly that. What the functions themselves give out is clean: a finding that quotes such a source root holds U+FFFD in the place of each such character, on both systems, and LG1 holds no text of a request. If the person wants a refusal, the smallest one is in the contract: `validate()` of `WorkflowApplyRequest` and `WorkflowCheckRequest` (016 Q13) refuses a `source_root` that holds a control character (`char::is_control`, the first half of 130 V2), with the code `bad_request`. `apply_workflow` follows through FR3 without a change, and no frozen case of 221 changes. I did not run a source root with a NUL character.
3. **The scripted form of the cases 73, 74 and 95 to 97.** They test what they were there for, and more exactly than before: the variant (`Leftover`), the calls and their order, that the second removal is made although the first failed (95, 96 (b)), that the first error is the one reported, that `Leftover` goes before `Damaged` (97), `removed()`, and what is on disk afterwards (74: the paused state gone and the last interval as it was; 95: the reverse; no workflow). What they no longer hold is that the real store answers `StorageError::Remove` when the system refuses. That is statement SD6 of 111, and 111 holds it itself, in its frozen acceptance tests (`tests/acceptance/tests/state_workflows/small_documents.rs`) and in the unit tests of the store (a folder at the path). The functions put any `StorageError` of a removal into `Leftover` and never look inside it. So nothing real is lost, and no integration case has to carry it; the old form ran in review 1 on both systems as an ordinary user.

## The poll numbers on both systems

`target/dr2-221/probe/`: a copy of the designer's library with one more fault of mine, and `tests/dr2.rs`, typed from `test-cases.md` alone before I read the designer's tests, which I did not read at all. One round runs 65 (a), 65 (b) and 89 as the document writes them. Debug builds, toolchain 1.101.0, an ordinary user.

| System | Busy threads | Rounds each | Rounds in which 65 (a), 65 (b) and 89 hold |
| --- | --- | --- | --- |
| macOS, 12 processors | 0; 16; 48 | 200; 300; 300 | all |
| Linux, 12 processors | 0; 8; 32 | 300 | all |
| Linux, 2 processors (`--cpuset-cpus 0,1`) | 0; 1; 2; 4 | 300 | all |

On Linux with 2 processors and one busy thread the four actions of 65 (b) had the poll numbers 2, 2, 1, 1 in 257 rounds of 300 and 2, 2, 2, 2 in 39: the number moves with the load, and “one poll number” holds in every round.

| The seeded yield | 65 (a) | 65 (b) | 89 |
| --- | --- | --- | --- |
| After `accepted_record` of an apply | holds in 0 rounds | 0 | all |
| Between the two removals, in an apply and in a delete | 0 | 0 | 0 |
| Between the removals and `accept_workflow` | 0 | 0 | all |
| After `remove_workflow` of a delete | all | all | 0 |
| Before the first store call of a delete | all | all | 0 |
| After `accept_workflow` has answered (new finding 1) | all | all | all |

The first five: 200 rounds each, on macOS with 0 and 16 busy threads, on Linux with 12 processors with 0 and 16, and on Linux with 2 processors with 0, 1 and 4; the same line on every system. The sixth: 200 rounds on macOS and on Linux with 2 processors, without busy threads. The whole probe also ran with its folders on ext4 and on tmpfs: 11 of 11 tests in the container with 12 processors, 13 of 13 in the one with 2.

**Can an author write the recording store from the document alone?** Yes. “The poll number”, “`REC` with failing methods” and “A runtime of its own” say everything that I needed: a counter in a `Cell`, the calls in a `RefCell`, `counted` as a pinned future behind `std::future::poll_fn`, the note taken where the method body starts, the two errors with their paths. Three things for the author, none a fault of the document: compare what the document compares and never the number that a run shows (it is 51 or 52, and 1 or 2); case 89 needs no runtime, and it passes inside the local runtime of an async case as well; `std::task::Waker::noop()` is in the pinned toolchain.

## Notes for the person

Nothing has to be answered before development. A1, A3, A5 and A10 are as in review 1, with the same recommendations. New is **A17**: may a source root hold control characters or `..`? The reviewer recommends the small clause of point 2 for control characters, in the contract, whenever a contracts task passes by, and to leave `..` as 016 Q13 has it. Whatever the answer, the clients must escape the texts of a workflow that they print, because layer 1 accepts control characters in a command; the designs of 152, 153 and 161 should say how.

## Notes for the board

- No line changes through this review. `163-api-stub-apply-align` as review 1 wrote it (depends on 221, merged; 152 and 153 do not wait). `224` stays a proposal for the person and is not a task; the specification now says the same.
- For the contracts task that passes by: the two wordings for 016 B31 and B32, and the question of A17 for 016 Q13 with what new finding 2 says about its two halves.
- Backlog: new findings 1 and 2. Finding 1 needs no design iteration if the developer and the code reviewer are told what its last sentence says.

## What was run

- **macOS** (12 processors): the 11 tests typed from the document without a fault; the rounds of the tables; the probe of new finding 1 with and without its fault; the probe of the texts that a member chooses. Logs in `target/dr2-221/out/`.
- **Linux** (`ubuntu:26.04`, arm64, kernel 7.0.12, user id 1001), two runs of `docker run --rm`: with 12 processors, all tests on ext4 and on tmpfs, the rounds without a fault and the five yields; with 2 processors, the same with the lighter loads, the sixth yield, the two probes and the fault of finding 2 of review 1. Logs and both container scripts in `target/dr2-221/out-linux/`.

Not run: anything as the user id 0; a release build; `scripts/check.sh` (the branch changes only the task folder and `docs/open-questions.md`); the fault of finding 2 on macOS, which the designer ran; a source root with a NUL character; the cases that did not change, which review 1 covered.

## Leftovers

- `target/dr2-221/` in the task worktree, ignored by git: `probe/` (the sources), `out/` and `out-linux/` (logs and scripts), and the empty folder `tmp/`; 492 KiB. The build output of the probe on macOS (880 MiB) was cleared with `cargo clean` for that crate. `target/dr1-221/` of review 1 is as it was. Both go with `cargo clean` in the worktree or with the worktree; nothing was removed with `rm`.
- Docker: the folder `/tgt/dr2` in the volume `pero-linux-target-221` (the build output of the probe on Linux), and the folder `/e/dr2-221` with an empty `tmp` in the volume `pero-linux-ext4`. No container is left. They are recorded in `notes.md`.
- The designer's `target/design1-221/` and `target/design2-221/` are as they were.
