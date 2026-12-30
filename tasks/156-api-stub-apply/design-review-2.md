Verdict: approved

# 156-api-stub-apply: design review 2

Reviewed: the revision `a472ef8` on my review `4dae9d1` (`git diff 4dae9d1 a472ef8`: `spec.md`, `test-cases.md`, `notes.md` and the section of this task in `docs/open-questions.md`). I read the three documents whole again, not only the diff, and checked them against 013 (5.3, 5.4, R2, S3, S4, B1 to B8), 016 (B21 to B33, O1, the note for 231), 150 (C1, Q4), 154 (5.5, D13, S6, S7, W5, the note for 156), 102 (D2, G2, X2, Z6) and the merged code of `pero-api`, `pero-contracts`, `pero-access` and `pero-workflow`.

Both P2 findings of review 1 are closed, and so are the ten P3. The revision brings no P0, P1 or P2. Three new P3 findings (13 to 15) go to the backlog; none of them changes what an acceptance test asserts.

## 1. The findings of review 1

| # | Level | Ruling | Where |
| --- | --- | --- | --- |
| 1 | P2 | Closed | Cases 20 and 30 check each answer for its code and for the space that its message names, and say “No answer is compared with another”. AP1 and DL1 keep the words of 016, B24 as the frozen sentence and the exact text as a second, *shown* one. F2 forbids comparing two answers of the stub outside named rules; unit case 43 holds the equality. Section 3 below is my own pass |
| 2 | P2 | Closed | GE6 names the one exception to 154, M3: `check_bytes` reads the time zone database of the system, through `TZDIR` and with the library’s timer, for a text whose `schedule.timezone` is written and is not `UTC`. That agrees with 102, D2, G2, X2 and Z6 and with `crates/pero-workflow/src/validate.rs`. Section 2, D1, D7, CK1, CK8, the row of M3 in section 7, section 10 (M3 as the third statement of 154, and the only one that 154 does not arrange), A1, “Safety and waiting” and cases 5, 58 and 59 say the same; section 12 warns 152, 153, 155 and the main session |
| 3 | P3 | Closed | CK7 states the reading and calls it one; the note for 220 and the last section of `test-cases.md` name cases 13 and 14 |
| 4 | P3 | Closed | The tag *default* with 5.6, six points; SE4 in three sentences, the middle one frozen as the interface of this task and held by cases 13 to 15 and 32 |
| 5 | P3 | Closed | The note for 152 and 153 carries F2 as a list, the corrected sentence on `refusal()`, the zone caveat, and the check by their design reviewers |
| 6 | P3 | Closed | `Seed::removed` and `APPS_ROOT` are `pub(crate)`. Section 4 below |
| 7 | P3 | Closed | AP10, CK3 (1), DL7 and F3 carry the right tags and references |
| 8 | P3 | Closed | Unit case 49 (the clock), unit case 44 (`source_file`), case 32 and unit case 45 (the probe codes), case 16 (`resume`), case 60 (UT4). One half-sentence of DL7 is left: finding 14 |
| 9 | P3 | Closed | 5.5 has the row for `too_large` and says whose the first two rows are; case 2 sends the body. A remark: finding 15 |
| 10 | P3 | Closed | D1, A1 and A2 say that the seed has no folders against the note of 154, with the reason that holds |
| 11 | P3 | Closed | Notes for 157 and for the main session |
| 12 | P3 | Closed | The sentence is a remark in D3 and no reason |

## 2. The revision itself

**What the notes call byte-identical is so.** A script of my own split both iterations into sections, statements and cases and compared them. It gives exactly the lists of `notes.md`, “Design 2”: sections 1, 4, 5.3, 8, 9 and 11 of `spec.md`; the statements D5, D8, D10 to D15, F4, SE1, SE3, GE1, GE3 to GE5, GE7, CK4, CK6, CK9, CK10, AP2 to AP9, DL3 to DL6, DL8, UT1 to UT4, A3 and A7 to A15; the sections “Seeds”, “Values”, “The stub as a value”, “Checks”, “Integration” and “The cells, case by case” of `test-cases.md`; 41 cases identical and 21 changed (A: 2, 3, 5, 7, 13, 16, 20, 21, 22, 29, 30, 31, 32, 38; U: 43, 44, 45, 49; R: 58, 59, 60). No case was added, removed or changed in kind: 38 A, 14 U, 5 C, 4 R, 1 I. “Values” is unchanged, and the sizes and hashes that I recomputed are those of review 1. The change of `docs/open-questions.md` is one hunk inside the section of this task; `notes.md` got lines and lost none.

**The changed statements**, each read against its rule: D1 to D4, D6, D7, D9, F1 to F3, SE2, SE4, GE2, GE6, CK1 to CK3, CK5, CK7, CK8, AP1, AP10, DL1, DL2, DL7, 5.1, 5.2, 5.4, 5.5, 5.6, sections 7, 10 and 12, A1, A2, A4 to A6 and the new A16. No statement says more than its rule, and none contradicts the concept or `CLAUDE.md`.

- The second pass of the designer found one thing that I had let stand: the `not_found` of a delete was compared with the whole text of 154, 5.5. That text is fixed for `workflow_show`, `workflow_pause` and `workflow_resume` (154, W5; 154, D13 says that no contract fixes it); for the delete 016 fixes the code alone. The new form, “→ not found naming `<workflow>`”, rests on 013, 5.3 (“names the offending value”). The change is right.
- GE2 now says why case 1 compares the three refusals of a caller whole: they are the texts of `pero_access`, the code of the daemon. I compared them with `crates/pero-access/src/`: the three texts of the conventions are the ones there.
- The `too_large` part of case 2 calls `dispatch` in the test process with a body that the server itself never passes on. The answer is fixed all the same: 150, C1 makes `dispatch` the function `answer`, and 013, S4 and R2 make that `encode_error` of what `decode_request` returns. Finding 15 is about the references.
- A16 and the entry “For the person, to decide” state the two halves of the one open question fairly, with what each choice costs.

**The 21 changed cases**, each read against its statement: all agree. Case 32 seeds a code for `nightly-load`, which `TWO` does not hold, and needs `Ok` of `Stub::new`: SE4 gives it. Case 16 resumes after the pause, which 016, B33 fixes. Cases 3, 21 and 22 compare with the value of the contract where they said “the same bytes”; what they assert is unchanged.

### New findings, all P3

**13. P3. F2 counts four rules, and case 11 uses a fifth.**
`spec.md`: F2. `test-cases.md`: “What an acceptance case may check” (the second bullet), cases 11 and 59. Rule: 016, B37, B42 and B43.
Case 11 expects a finding of the check exactly when a name is missing from what `space_vars`, `secret_names` and `daemon_status` answered. That relates two answers of the stub, and it is right: the three rules of 016 say it, and the case names them. But F2 lists four rules as the only ones, and case 59 tells the code reviewer to find no comparison “outside the four rules that F2 names”. Read to the letter, the test of case 11 breaks the rule that the review enforces. Closes it: F2 and the bullet name the fifth rule (the names that layer 2 accepts are the keys that the three commands answer: 016, B37, B42 and B43; case 11), and case 59 says five. Until then the code reviewer reads case 11 as covered by its own tag.

**14. P3. One half-sentence of DL7 is tagged *frozen* and has a unit case only.**
`spec.md`: DL7 (“so do the codes of `probe_exit`, those of the deleted workflow included”), F1. `test-cases.md`: case 32, unit case 45.
Case 32 shows that a code of another workflow outlives two deletes. That the code of the deleted workflow itself stays is held by unit case 45, through the whole snapshot. F1 asks an acceptance case for a frozen sentence. Closes it: either the words “those of the deleted workflow included” go under *shown*, or a later specification review adds one step to case 32 (apply `NIGHTLY`, delete it, check it again: the finding of `fetch` is still there). Nothing is lost meanwhile.

**15. P3. The `too_large` of case 2 has its row in 5.5 and no sentence in GE2, and the row names one of two places.**
`spec.md`: 5.5 (the first row), GE2. `test-cases.md`: case 2. Rules: 013, R2, S3 and S4; 150, C1 and Q4.
The row points to GE2, which speaks of `bad_request` only. And “the server answers before the stub is asked (013, 5.4)” is one path of two: in the test process it is `decode_request` that answers, with the message of 013, R2, which is what case 2 computes; on a socket it is the connection, with the message of 150, 5.2, and `dispatch` is not called (150, Q4). Closes it: GE2 gets the sentence, with 150, C1 and 013, S4 and R2 as its rule, and the row names both paths.

## 3. My pass over the 38 kind A cases against F2

The question for every assertion on an answer: is the expected value fixed whole by a contract or by merged code of the daemon, or is it computed in the test by that code, or is only its code and what its message names checked? No case compares an answer where the contract fixes less.

| Cases | What is compared | Fixed by |
| --- | --- | --- |
| 1 | Three refusals of a caller, whole | `pero_access` (140), held whole by 140 and 154; GE2 |
| 2 | The error of `decode_request` for the same body, computed in the test | 013, 5.4, R2 and S4; 150, C1 |
| 3, 4, 5, 12, 15 | A report equal to `L1(text)`, computed in the test | 016, B25 and B27; `check_bytes` |
| 6, 8, 12, 13, 14, 15, 32, 37 | `layers`, the keys of `commands`, a `workdir` present and how it starts, the count and the steps of probe findings | 016, B25 to B27; CK7 as a reading (finding 3 of review 1); the defaults of 5.6 |
| 7, 10 | Two reports of the same text, same bytes | 016, B26 (F2, first rule) |
| 9, 10, 11, 12 | Which keys have findings, their order, `form` and the name inside one message | 016, B26 to B28 |
| 11 | A finding exactly when the name is missing from three other answers | 016, B37, B42 and B43 (finding 13) |
| 9, 21, 22, 38 | The error of an apply equal to `refusal()` of a report | 016, B29 and B30 (F2, second rule), or the value of the contract |
| 16, 17, 18, 28 | `CREATED`, `REPLACED`, `SAME`, `DELETED`, whole | 016, B31 and B32, `Ex20` and `Ex21`: every member is fixed |
| 16, 19, 24 to 27, 32 to 35, 37 | Single members of an answer and records of the snapshot | 016, B31 to B34; the note of 016 for 231 |
| 6, 16, 29 | `no_workflow` for `show`, `pause` and `resume` | 154, W5 |
| 20, 23, 24, 30, 35, 38 | `conflict`, and what the message names | 016, B24 and B30; 013, 5.3 |
| 29, 31, 38 | `not_found` of a delete, and the workflow in the message | 016, section 7; 013, 5.3 |
| 28 | Three answers of commands of 154 before and after a delete | 016, B32 (F2, fourth rule) |
| 29, 34 | `{"workflows":[]}`, exactly | 016, O1 and `Ex18` |
| 36 | A stub and the stub made from its snapshot | 154, V3 and V4 (F2, third rule) |

No kind A case names `Seed::removed`, `APPS_ROOT` or a path under `/srv/pero/apps`, holds a text of 5.4 for one of the three commands, counts the findings of layer 2 for one command, or looks at a version or a paused state after a delete (case 35 says so of the version). The only texts “has the same bytes” left are in cases 7, 10, 28 and 36, each under a rule above.

## 4. The `pub(crate)` change

It leaves everything that is called.

- **The acceptance target `api_stub_apply`** is outside the crate. Its 38 cases call the functions of the seed of 154, `Seed::probe_exit`, `Stub::new`, `Stub::snapshot`, the three readers and the equality of two seeds, all public. None calls `removed` or names `APPS_ROOT`; review 1 already forbade both. Case 36 needs the removed version to travel inside the snapshot, and it does: the value is part of every `Seed` in every build (5.2).
- **The frozen target `api_stub`** of 154 names neither: both are new.
- **152 and 153** are tasks of the crate `pero-api`. Their unit tests are inside the crate and still see both names; their acceptance tests are outside and do not, which is what F2 asks of them. What section 12 tells them to use is public: `Seed::space` with `ManagedBy`, `Seed::probe_exit`, a `base_version` in a request. A workflow that returns after a delete is reached by a delete and an apply, without `removed`.
- **157** is a server task and calls nothing of the stub’s new interface. What it shares with this task is the three test files of section 8, and the note for it is there.
- **155** writes product code of the crate and can call `removed`; 5.2 lets the `#[cfg(test)]` go when it does. **160 and 161** are in another crate and need neither name.

I judged 152, 153, 155 and 157 from section 12 and from the kind of each task: none has a folder on this branch.

## 5. What remains, and what closes it

Nothing that needs iteration 3. Findings 13, 14 and 15 are P3, for the backlog, each with the sentence that closes it above. None of them asks for a change of an acceptance test of this design as it is approved: 13 and 15 are wording in `spec.md` and in the text of cases 59 and 2, and 14 can be closed by a tag.

## 6. For the acceptance test author

- Write “→ conflict naming” and “→ not found naming” as helpers that check the status, the code and `form(message, value)`. Compare no such answer with a text or with another answer.
- The only comparisons of one answer of the stub with another are those of the table in section 3. Case 11 is among them by 016, B37, B42 and B43, although F2 counts four rules (finding 13).
- Case 2, the body of `MAX_REQUEST_BYTES + 1` bytes: in the test process only, through `call`. Do not send it on the socket of cases 37 and 38: there the connection answers, with another message (150, Q4).
- `no_workflow` is for `show`, `pause` and `resume` (cases 6, 16, 29); never for a delete.
- “→ 200 `J`” compares JSON values. Bytes are compared only where a case says “exactly” or “the same bytes”.
- No text that a case expects to pass layer 1 gets a `timezone`. `L1(text)` is computed in the test, with the assertion that it has a finding.
- Cases 37 and 38: the user id of the test can be one that `BASE` gives another name (1001 to 1005); `user(me, "me")` takes that place, and the two cases call as `me` only.
- The acceptance crate has no `pero-access`: the three texts of case 1 are literals, as in `api_stub`.

## 7. For the developer and the code reviewer

- `Seed::removed` is `pub(crate)`, and `#[cfg(test)]` unless product code calls it; otherwise the lint for unused code fails the check. `APPS_ROOT` is `pub(crate)`.
- `check_bytes` is called in one place, on the text of a request; `Stub::new` keeps `parse`. Case 58 is a reading of the module with GE6 beside it: the exception is inside that one call.
- Case 59: the test of case 11 is covered by its own rule (finding 13).
- The words of DL7 about the codes of a deleted workflow are held by unit case 45 alone (finding 14): keep the two codes in its seed.
- Unit case 49 needs a clock of the test that counts `now`; it has to be `Send + Sync`, as every clock is.
- Section 8 changes three test files that 157 may change too: say in `notes.md` which lines moved.

## 8. What goes to the person

One question with two halves, in `docs/open-questions.md` under “For the person, to decide”: whether `workflow_delete` forgets the paused state (A6; open since 111, A5), and whether an apply that creates a workflow takes over a paused state left under its name (A16). The entry gives the choices and their cost. Neither waits for this task: either answer is one line and one unit case in the stub. The entry “for information” needs no answer.

## 9. Notes for other tasks

Section 12 of `spec.md` now carries what review 1 listed for 152, 153, 155, 157, 160, 161, 220, 221 and the main session. To add:

- **The main session.** Findings 13 to 15 for the backlog. A line for 154: its M3 is read with GE6 of this task from the merge on (`spec.md`, section 10).
- **152, 153.** Your design reviewers check the kind A cases against the list of section 12. A relation between two answers that a contract fixes, as in case 11 here, is allowed; name the rule in the case.
- **220.** Cases 13 and 14 freeze one reading of 016 (every probe is run, one finding for each that fails). Raise it with the contracts owner before you decide otherwise.

## 10. What I ran, and what I could not check

- Run: `git` for the state and the diff; a script of my own that compares sections, statements and cases of the two iterations (output as in section 2); my hash script of review 1 on the revised `test-cases.md` (output identical to review 1); searches of the merged code for `decode_request`, `answer`, `Commands`, the texts of `pero_access`, the calls of `pero_workflow` in the stub, and of 013, 016, 150, 154 and 102 for the rules named above.
- Not run, and so not counted as passed: `scripts/check.sh`, any build or test of the workspace, the prototype. The revision changes documents only, and no statement of the model changed. Nothing on Linux, nothing as root.
- Not read: 023, 152, 153, 155, 157, 160, 161, 220 and 221, which have no folder on this branch.

## 11. Leftovers under `target/`

Not tracked, and not removed, because no session runs `rm`. No process of mine is left.

- `target/dr2-156/`: `revision.diff`, `spec-1.md`, `test-cases-1.md`, `open-questions-1.md`, `blocks.py`, `blocks.txt`, `oq-156.txt`, `hashes.txt`, `a-cases.txt`. Mine, of this iteration.
- `target/dr1-156/`: mine, of review 1, unchanged.
- `target/design1-156/` and `target/design2-156/`: the designer’s, unchanged.
