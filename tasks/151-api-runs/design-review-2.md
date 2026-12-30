Verdict: approved

# 151-api-runs: design review 2

Reviewed: the change `git diff bdfa944 HEAD` (design 2, commit 9ff2fd0: four files, 195 lines added and 42 removed) and `spec.md`, `test-cases.md`, `notes.md` and the section `151-api-runs` of `docs/open-questions.md` as they now stand. Iteration 2 of at most 3.

Both P2 findings of review 1 are closed, and so are the three P3. The change opened nothing at P0, P1 or P2. Two P3 findings are new and go to the backlog. The two clauses for the board lines of 158 and 159 may be copied as they stand.

## The findings of review 1

**1. P2, unusable addresses outside the scope of a request: closed.** `spec.md`, RL10 (new), RC3 and the rows of sections 4 and 7; `test-cases.md`, the seed `OUT`, case 58 and the bound of `walk`.

- The statement is there and says what was missing: an address outside the scope, a run or an unusable address, is no candidate and never a `next`. It agrees with RL2, RL4 and RL6: `after` is a value of the request and is still compared by the order alone, and both ends of RL6 that give a `next` give an address of the scope.
- The values of case 58 are right. My model gives every answer of its eleven requests as the case states it, for the slack 0, 1, 2, 3, 5 and 32, and so does a second implementation that I wrote for this review. Every `next` is an address of the scope of its request.
- The case can fail. The two wrong stubs of review 1 now fail it at each of the six values: the one that counts the unusable addresses of every space in ten of the eleven requests, the one that forgets the workflow in four. The five wrong answers that the last paragraph of the case names are the answers that these stubs give.
- `walk` has the bound of RL8. The 101 expectations of review 1 hold under it, and the bound is exact where it is tightest: `dave` sends one request and is allowed one.

**2. P2, the notes addressed to “151”: closed.** `spec.md`, 12.1, the notes of section 12, D17 and A12; `docs/open-questions.md`, A12 and point 2 for the person.

- The five notes that review 1 named are in the table, each with an owner: 113, section 12; 150, section 12 with A11, and with it finding 8 of design review 1 of 110; 112, N7 and the entry of its open questions; the NUL rule of 101; the two log notes of 013 and 015.
- No further note is missing. My own search for “151” finds 272 lines under `tasks/` outside this task’s folder and 29 in `docs/open-questions.md`. I read each, and every note among them is a row. Two have no row of their own and are carried by the row of 021: finding 11 of design review 2 of 112 is in note 151.3, and finding 10 of design review 2 of 114 is in note 151.4.
- The owners are right. Where a note is about the stub, it goes to the task that serves the command; where it is about a backend over the state store, it goes to 300; where the note names another task beside 151, that task stays named. The two notes that must be read together, 110 on `ReadStateError` and 113 on `CopyMissing`, are together in the note for 300.
- The table has 33 rows, and A12 names seven specifications, as the designer reports. Every section number that the table and the two clauses cite is the section that holds the note.

**3. P3, a mark replaced by a run: closed.** Case 7 compares the two seeds as whole values, and case 12, step 6 compares the snapshot with `mid.run(R_DEAD)`.

**4. P3, two checks that pass when they did not run: closed.** Cases 51 and 52 state the expected status, fail on the status 2, and have controls that must find something. On the tree of today the search of case 51 exits with 1, its control prints five lines and exits with 0, and a path that does not exist gives 2. The controls of case 52 hold only once the code and the tests exist, which is when the check is run.

**5. P3, `set_run` and 154, V3: closed.** `spec.md`, 5.4 asks for the sentence in the doc comment of `Stub::snapshot`, section 10 lists the comment, and case 56 reads it.

## New findings

### P3

**6. Three narrower wrong stubs still pass every case.** `spec.md`, RL10 (“a run or an unusable address”) and 5.7 (the value of the constant may change); `test-cases.md`, case 58 and the seed `OUT`; 013, B5; the role check that a plausible wrong stub is caught.

I ran 36 wrong stubs of the scope against the cases: twelve rules for which addresses are candidates, each always, only with `active` true and only without it. With the cases and the bound of design 1 all 36 pass at the slack of today. Now 31 fail a case of kind A. The five that pass are of three kinds:

| The stub | What catches it |
| --- | --- |
| For a request that names a workflow, counts the unusable addresses of that workflow name in another space | Nothing, at any value: no seed has an unusable address under a workflow name that a request names in another space |
| Examines the runs of another workflow of the space that the request names: they count toward the window and give nothing | At the slack of today one request of case 58, `walk(alice, {"space":"team","workflow":"old-import","limit":1})`, because four runs of `team` stand before `E4`. With a constant of 3 or more, nothing. When the stub does so only with `active` true, nothing at any value |
| Only with `active` true and a space named: counts the unusable addresses of the caller’s other spaces, of the workflow of the request when it names one | Nothing: no request of the case names a space without a workflow together with `active`. Without `active`, the walk of `bob` for `sandbox` catches it |

Why this does not block. The gap of review 1 is closed: a stub that forgets the space, the workflow or both for unusable addresses fails at least one request with `active` and three or more without, at each of the six values, and so does the stub that looks at the scope only when it decides whether an address gives a run. The first stub of the table needs a branch of its own for a request with a workflow, which drops the space for unusable addresses only; a rule shared with the runs fails case 18, which asks for `adhoc-report` in `team`. The second fails today and passes only after a task raises the constant, or in a path of its own for `active`. The third needs such a path too.

The cheapest way to close all three is a sentence in case 53, read by the code reviewer: one place decides whether an address is in the scope, for runs and for unusable addresses alike and before the window is counted, and `active` changes only which runs of the scope are candidates. A group of unusable addresses under a workflow name that a request names in another space would close the first by a test.

**7. Small things in 12.1 and in case 58.** `spec.md`, 12.1 and the note for 158; `test-cases.md`, case 58; `spec.md`, FS1.

- The row “011, D10” names 159 alone. The daemon checks an override at the start too, and the row of 101 beside it names 300 for the same call. Add 300.
- The row “156, code review 1” gives the doubled estimate for tests to 158, 159 and 155. The note for 159 has the sentence and the note for 158 has not.
- Two walks of case 58 with `active` rest on the points 1 and 2 of 5.7, as case 28 does. FS1 allows it; the head of case 58 does not name them where the head of case 28 does.

## The clauses for the board lines of 158 and 159

**Both may be copied as they stand, each whole and with its pointer in brackets.**

- Every reference in them is right: 013, section 11; 015, section 10; 013, design review 2, finding 22; 112, N2, N3, N6 and N7, the entry of its open questions and A8; 150, section 12 and A11; 101, section 10; 011, D10; 110, section 12; 020, A19; 140, section 1; 156, section 12; 154, Q10; 021, note 151.7.
- Each is a summary of the notes about behaviour, not the whole list. The rows of 12.1 that name 158 or 159 for another reason reach them through the pointer: the search `" "` of 013, code review 1, finding 5 and 112, N4 for 158; and for both, the bounded waits of RU2, the search of the source of RU3, the estimate of 156, code review 1 and 154, N1 for their own commands. Each of these is in the note for its task in section 12 or in its row of 12.1, and the pointer names both places.
- The line of 158 on the board now ends with “takes the log notes that design review 1 of 151 lists (P2-2)”. The clause says the same and more, so it can take the place of those words.
- Nothing of design 2 moves anything between 151, 158 and 159. The split stands as review 1 agreed.

## The two differences from the seed that review 1 named

Both are right, and both make the case stronger than my seed did.

- **The group of `system` between `S1` and `PB`.** Between `XR` and `Q1` there are 27 whole seconds, so my place for the group held only for a constant below 27. The order that “Seeds” states for `OUT` holds in my model up to a constant of 52 199 and breaks at 52 200, where `far(S)` reaches `PB`. “Below 50 000” is true.
- **`S + 2` addresses in `team`.** With `S + 1`, the stub that forgets the workflow differs from the right one only for `portal-export`, as `carol` and as `alice`. With `S + 2` the group fills a window alone, and the requests for `alpha-wf` with `active` and for `old-import` differ too.

## A correction of review 1

Two section numbers in review 1 were wrong, and the designer is right: the notes of 101 are in its section 10, and those of 015 in its section 10, where review 1 says 12 for both. The note of 013 on the message of B13 is finding 22 of its design review 2.

## The other checks of the role

- **Concept, rules and waves.** The change adds one statement, one case, one table and sentences in five cases. Nothing of the second or third wave, no new dependency, no file outside the task folder and the open questions.
- **Assumptions.** No assumption changed. `spec.md` and `docs/open-questions.md` have A1 to A13 with the same numbers. The points for the person are as before: the split (A1), who builds the run commands of the daemon (A12), and A8 on A2 of 114. The three places that name the cases to change if A2 of 114 is refused all say “parts of 23, 29 and 58”.
- **Counts.** 49 statements, 18 decisions, 58 cases with each number once: 40 A, 8 U, 5 C, 4 R, 1 I. Nothing is renumbered. RL10 and case 58 are in the table of cells and in the table of statements.
- **Merged work and the tasks beside.** `main` is still 18f3b9d, so the check of review 1 stands. No frozen line of another task is touched; case 58 is in the new target.

## What was run

All in the task worktree, each under a time limit. Scratch is under `target/dr2-151/`.

- **The search for the notes.** `grep -rnE "(^|[^0-9A-Za-z.])151([^0-9A-Za-z]|$)"` over the `.md` files under `tasks/` without this task’s folder, and over `docs/open-questions.md`. A second search for ranges such as “150 to 153” found scope lines only. A script printed the heading above every cited line, for the section numbers.
- **Six rows against the reviews they cite**: 013, code review 1, finding 5 (nine places); 150, code review 1 (`until`, `rest`, `exchange`); 156, code review 1 and code review 2, finding 13; 013, design review 2, finding 22; 110, design review 1, finding 8. Each says what its row says.
- **The model**, `target/dr2-151/model/case58.py`, with the output in `target/dr2-151/case58-out1.txt`; exit code 0 and nothing on standard error. It imports the model of review 1 unchanged and adds a second implementation in which a wrong stub is a rule for candidates.
  - The order of `OUT` for the slack 0, 1, 2, 3, 5, 26, 27, 28, 32, 1 000, 49 999 and 52 199.
  - The 101 expectations of review 1 with the new bound of `walk`, for six values of the slack, in both implementations: none fails.
  - 140 592 single answers on `OUT`: six callers, one of them a user id that the seed has not, 29 scopes, with and without `active`, four limits, and as the cursor every address of the seed for a slack up to 5 and thirteen chosen ones for 32. The two implementations agree, no answer breaks 013, B11, points 1 to 5, and every `next` is in the scope.
  - Case 58: none of the eleven requests differs from the stated values, for six values, in both implementations.
  - 1 164 walks of the right model ended within the bound.
  - The 36 wrong stubs of finding 6, with the bound of `walk` of design 1 and with the new one (`oldbound.py`, output in `oldbound-out1.txt`; exit code 0). At the slack of today the new bound alone makes six of them fail, at case 29, and case 58 brings the number to 31. At the values 3, 5 and 32 seven pass, the five of today and two more of the second kind of finding 6.
  - The 25 wrong stubs of review 1: all now fail a case at each of the six values, the two that passed in review 1 through case 58.
- **The designer’s prototype** was not run. I read its last output, `target/design2-151/proto-out3.txt`: its eleven walks at the slack 2, and its lists of the requests in which each wrong stub differs at the six values, are those of my model.
- **The commands of cases 51 and 52** that can run today, with their statuses.
- **The counts**, by `grep` over the two documents.

## What was not run

- No Rust program. Design 2 changes no JSON text, and review 1 rebuilt those of design 1. The order that my model uses is the one of `RunRef::list_order`, which review 1 confirmed with the contract and which I read again at the head: the run id as a text, the later first, then the space, then the workflow.
- `scripts/check.sh` and every build: the change touches no file under `crates/` or `tests/`.
- The controls of case 52 that need the code of the task and its acceptance target.

## Leftovers

`target/dr2-151/` (about 870 KB: the model, its output and the texts of the searches) and `target/dr1-151/` (748 KB) stay in the worktree, both ignored by git and without build output. `cargo clean` in the worktree clears them. No process of this session is left: `pgrep -fl "dr2-151|dr1-151"` finds none. Nothing was removed, and the designer’s scratch was not touched.
