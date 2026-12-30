Verdict: changes requested

# 156-api-stub-apply: design review 1

Reviewed: `spec.md` and `test-cases.md` at `ccfad9d` (one commit on main `5fd30e1`), with `notes.md` and the section `156-api-stub-apply` of `docs/open-questions.md`. Read against the concept (“Preflight check”, “Spaces and sources”, “Workflow version”, “Pausing a workflow”, “Access to spaces”), `CLAUDE.md`, the specifications of 013, 016 (with its design review 2), 154 (whole, with its reviews), 101, 102, 111 (with its design review 2), 134 and 012, and the merged code of `pero-api`, `pero-contracts` and `pero-workflow`.

The design is sound and close to approval. The line between *frozen* and *shown* is drawn where the contract draws it, the order of the answers of the three commands matches 013 and 016 word for word, and the prototype’s output is reproducible. Two things stop the approval, and both are closed by changes of wording, with no change of what the stub does:

- two acceptance cases compare `conflict` answers byte for byte, which the design’s own rule F2 forbids and 016, B24 does not fix (finding 1);
- GE6 restates 154, M3 as holding, and it does not: layer 1 reads the time zone database of the system (finding 2).

Ten P3 findings follow. None blocks.

## Findings

### P2

**1. P2. Cases 20 and 30 freeze the bytes of a `conflict` message, and AP1 says “the same” where 016 says “`conflict` also”.**
`spec.md`: AP1, DL1, F2, D2, 5.4 (“every text of this table is *shown*”). `test-cases.md`: cases 20 and 30. Rule: 016, B24; `CLAUDE.md`, “Tests” (a frozen test changes only through specification review).

- Case 30: “`delete(alice, team, ghost)`, a workflow that does not exist, has the same bytes” as the delete of `portal-export`. No statement says that. DL1 says `conflict`, whether or not the workflow exists, with a message that names the space. B24 says that the workflow is not looked for, and gives the wording “for example”. A daemon that names the requested workflow in the refusal (`the workflow ghost cannot be deleted: the space team is managed through its folder …`) keeps B24 and fails this case. The wording is 221’s.
- Case 20: `apply(carol, team, NIGHTLY, root=ROOT)` “has the bytes of that first answer”, which was given to `alice` without a source root. No statement says that the answer is the same for another caller and another source root; AP1 speaks of the text and of `base_version` only.
- Case 20, the requests with `UNREAD` and with `base=99`, follow AP1 (“the answer is the same for a text with faults, for a text without, and with any `base_version`”), which is tagged `[frozen: 016, B24]`. B24 says less: “the answer is `conflict` also for a file with faults and for a workflow that does not exist”.

All four are comparisons of a `conflict` message with “a value that only the model gives”, which F2 excludes by name. They are the only places among the 38 cases where a text of 5.4 is held by a frozen test, here through the back door of an equality.

Resolves it: in cases 20 and 30 each of these requests is “→ conflict naming `team`”, and nothing is compared with the first answer; AP1 takes the words of B24 (“the answer is `conflict` also for a text with faults and with any `base_version`”); F2 gets one more item: two answers of the model are compared with each other only where a contract says that they are equal (016, B26 for a report, 154, V4 for a stub and its copy). The equality itself is already held where it belongs, in unit case 43.

**2. P2. GE6 is false as written: layer 1 reads the time zone database of the system, and the design restates 154, M3 without that exception.**
`spec.md`: GE6, D1, section 2 (the bullet on `resolve_workdir`), section 10 (the last paragraph), section 12 (the notes for 152, 153 and 155). `test-cases.md`: “Safety and waiting” (the fifth bullet), cases 5, 21 and 58. Rules: 154, M3; 102, D2, G2, X1, X2 and Z6; `CLAUDE.md`, “Time”.

GE6, tagged `[frozen: 154, M3]`: the stub “reads and writes no file …; reads no environment variable; … and takes the time only from its clock”. By D1 layer 1 is `pero_workflow::check_bytes`, and by 102, G2 and X2 that function reads the time zone database of the system whenever the checked text writes a `schedule.timezone` other than `UTC`: the library finds it through the variable `TZDIR` or in `/usr/share/zoneinfo` and two more folders, and keeps a timer of its own for reading a zone file again (Z6). So a `workflow_check` or a `workflow_apply` of such a text makes the stub read files outside every temporary folder, an environment variable, and a time that is not the clock’s. Cases 5 and 21 do exactly this with `NOZONE`.

The behaviour is right: 154 itself asks for `check_bytes` (its note for 156), and 102 names this consequence in its note for 156. The design knows of the database where it keeps its own cases off it (D3, and the sixth bullet of “Safety and waiting”). What is wrong is that it states the opposite in four places:

- GE6 restates M3 without the exception, and section 10 says that two sentences of 154 are taken over (N1 and N2, V3). M3 is the third, and unlike the other two no sentence of 154 arranges it.
- Section 2 gives “the stub reads no file (154, M3)” as the reason not to call `resolve_workdir`, in the paragraph after the one that makes `check_bytes` the whole of layer 1.
- `test-cases.md`: “No test writes or reads a file”, while cases 5 and 21 make the process look `Mars/Olympus` up in the database.
- Case 58 lets the code reviewer confirm GE6 by reading the module of the stub for `std::fs` and `std::env::var`. That finds nothing and proves nothing: the read is inside the call that D1 orders. A reviewer who knows 102 is left to choose between passing a statement that is false and raising a finding against a developer who did what the design says.

It also reaches the client tasks. The example file of 016, `YML`, names `Europe/Warsaw`. A test of 152 or 153 that checks or applies it against the stub passes only on a machine with the database (102, A9 and A11). The design keeps its own cases off this (no text that is meant to pass names a zone), and tells 152 and 153 nothing.

Resolves it: GE6 names the exception (the one thing the stub reads beyond its state is the time zone database of the system, through `check_bytes`, for a text whose `schedule.timezone` is written and is not `UTC`: 102, X2 and Z6; the stub’s own code reads no file, no variable and no time but the clock’s), with a tag that says so; section 10 lists M3 as the third sentence of 154 that is read with this task, by 154’s note for 156 and 102, X2; section 2 and the bullet of “Safety and waiting” are worded accordingly; case 58 says “the code of the module itself” and names `check_bytes` as the one call that leaves it; and the notes for 152, 153 and 155 say that a text which a test means to pass names no zone or `UTC`, unless the test is meant to depend on the database of the machine.

### P3

**3. P3. Cases 13 and 14 freeze a reading of layer 3: every probe is run, and each that fails gives exactly one finding.**
`spec.md`: CK7, `[frozen: 016, B25, B26 and B28; the interface of this task]`. `test-cases.md`: cases 13 (“exactly one finding”) and 14 (two findings, `fetch` and `load`, where `load` needs `fetch`). Rule: 016, section 7, the row of `workflow_check` (“with its probes, and answers when they have ended”), B28.
I accept the reading: the row speaks of all the probes, B28 of one finding that says how a probe ended, and a probe is independent of the step before it. But 016 does not say in so many words that a failed probe does not stop the others, and 220 is not designed. Resolves it: the note for 220 in section 12 names these two points as frozen here, so that 220 raises it with the contracts owner before it decides otherwise.

**4. P3. Three statements tagged *shown* are what frozen cases rest on, and 5.6 does not promise them.**
`spec.md`: 5.6 (the third bullet), CK2 (the second sentence), CK5, SE4; `test-cases.md`, the last section. Rule: `spec.md`, F1 and F2.
- CK5 (a program, a schema file and the zone of the space are never a finding): every case that expects no finding of layer 2 for a file whose programs nobody installed rests on it (6 to 8, 11 to 14, 16 to 19, 24 to 27 and 35 to 37).
- CK2, second sentence (a space of the stub has no default notifications): cases 6, 8, 9, 10 and 13 assert the whole list `keys(R)`.
- SE4 (`Stub::new` accepts a code for a workflow that has no record): cases 13 to 15 seed a code for `nightly-load`, which no seed holds, and need `Ok`.
- First-poll completion with probes (GE4) is frozen, and so is “a probe passes unless the seed says otherwise”; the latter is in 5.6, the former is not.
Resolves it: 5.6 lists all of them as kept for a seed that calls only the functions of 154 and `probe_exit`; SE4 is split, with the sentence that cases 13 to 15 need tagged as the interface of this task; the last section of `test-cases.md` names programs, schema files and default notifications beside folders.

**5. P3. The note for 152 and 153 covers the messages of 5.4 only.**
`spec.md`: section 12, F2. Rule: the board line of this task (“freezes only what 016 fixes”); `CLAUDE.md`, “Tests”.
A client test can depend on a *shown* statement as easily as a test of this task, and F2 binds only this task. Missing from the note: a whole `workdir` and `APPS_ROOT`; the number and the order of the findings of one command; the version and the paused state after a delete; the overflow answer; `Seed::removed`; that the notification commands of a space default never appear in a report (A14); the zone caveat of finding 2. And one sentence misleads: “on `invalid` the message is `refusal()` of the report, which the contract words” — the contract words the frame, and the first finding inside it is the model’s for layer 2, so a client test computes `refusal()` from the report that the stub answered, as cases 9 and 22 do, and writes no literal. Resolves it: the note carries F2 whole, and says that the design reviewers of 152 and 153 check their kind A cases against it.

**6. P3. `Seed::removed` and `APPS_ROOT` are public and *shown*.**
`spec.md`: 5.1, 5.2, F2; `test-cases.md`, case 59. Rule: `spec.md`, 5.6 (“it may change … `removed` itself”).
What keeps an acceptance test of any task off them is a reviewer who reads (case 59, and only for this target). The unit tests are inside the crate, so `pub(crate)` would do for both, and the snapshot needs only the private field for 154, V4. Resolves it: make both `pub(crate)`, or say why a test outside the crate needs them and repeat the ban in the notes for 152, 153, 155, 160 and 161.

**7. P3. Four tags or references name a rule that does not say it.**
`spec.md`: AP10, CK3 (1), DL7, F3. Rule: `spec.md`, F1.
- AP10, “it keeps no audit trail and nothing outside the state of the stub”, is tagged `[frozen: 016, section 7]`. 016 says nothing of it, and no case can see it. It is D7 and A8: *shown*.
- CK3 (1), “a command that names no working directory, and one whose working directory is plain, has a folder”, is tagged `[frozen: 016, B27]`. B27 gives the rule for a path; that the folder exists is the default of the stub (5.6).
- DL7, “the codes of `probe_exit`”, is the interface of this task, not 016, B32.
- F3 takes the form of every message from 016, B28, which is about findings. For the message of a `conflict` the rule is the one of the member `message` of `ApiError` in 013, 5.3.
Resolves it: the four tags and references are corrected.

**8. P3. Five sentences have no case.**
`spec.md`: GE4 (the *shown* sentence: only an apply that records a new version reads the clock), AP6 (*shown*: a `source_file` of the record stays), AP9 (`workflow_resume` finds an applied workflow; case 16 pauses only), DL7 (the codes of `probe_exit` after a delete), UT4 (case 60 does not name it). Rule: the role’s check “the test cases cover every behaviour statement”.
Resolves it: one unit case each for GE4 (a clock that counts its calls), AP6 (a seeded record with a `source_file`) and DL7; `resume` beside `pause` in case 16; UT4 in case 60.

**9. P3. 5.5 says “with no other code”, and `too_large` is one.**
`spec.md`: 5.5. Rule: 013, section 5 (`decode_request`); `crates/pero-api/src/server/mod.rs`, which decodes before the backend is asked.
The table lists `bad_request`, which the server gives before the stub is asked (GE2). By the same path a body above `MAX_REQUEST_BYTES` is answered `too_large`, 413, for all three commands. Resolves it: a row for it, or the sentence reads “the stub itself answers …” and the `bad_request` row says that it is the server’s too.

**10. P3. D1 leaves the folders out against the note of 154, and gives a reason that does not apply.**
`spec.md`: D1, A1, A2. Rule: 154, section 12, the note for 156 (“add … to the seed …: the apps roots and the folders that exist under them and under a source root”).
“Three need a file system; 154, M3, forbids one” does not meet that note: a folder named in the seed needs no file system. The reason that holds is the other one, that 220 is not designed, with 5.6, which lets a later task add folders while every folder exists by default. I accept the decision: every form of a report that a client can meet is still reachable (a finding with and without `step`, an entry without `workdir`). Resolves it: D1 says that it departs from the note of 154, and why.

**11. P3. Section 12 has no note for 157, and section 8 changes files that 157 is likely to change.**
`spec.md`: sections 8, 10 and 12. Rule: `CLAUDE.md`, “Work inside the crate your task owns”, “Merge”.
UT1 to UT3 rewrite waits and the skip helper in `crates/pero-api/src/tests.rs`, `tests/server.rs` and `tests/socket.rs`, and change the signature of `skipped_for_root`. 157 is a server task of the same crate. Resolves it: a note for 157 and for the main session: whichever of the two merges second updates its branch, and a new test of 157 that cannot run as the user id 0 uses the helper of UT2.

**12. P3. Reason (1) of D3 carries less than it says.**
`spec.md`: D3, A7. Rule: 102, A9; `crates/pero-workflow/src/validate.rs`, whose tests already fail without the database (“the tests need the IANA time zone database of the system”).
The check as a whole needs the database since 102, so “the 59 cases of 154 would pass or fail by the database” adds no new condition to `scripts/check.sh`. Reasons (2) and (3), with 154, S7 and 5.6, carry the decision, and I agree with it (point 4). Resolves it: the sentence is cut or says this.

## The ten points

**1. The line between frozen and shown.** Right, with the exceptions of findings 1, 3, 4 and 7.

- Every `[frozen]` statement, read against the text of its rule: SE1, GE1 to GE5, CK1, CK2 (first sentence), CK3 (1) apart from finding 7, CK4 (1) and (2), CK6, CK7 apart from finding 3, CK8 to CK10, AP2 to AP9 (the frozen parts), AP10 (first sentence), DL1 to DL4, DL7 and DL8 say what the rule says. AP1 says more (finding 1), GE6 is false (finding 2).
- Three that I checked with most care, and confirm as frozen: AP2, “also when the text is byte for byte the accepted one” (B29 is unconditional, and B31 opens with “an apply that B24, B29 and B30 let through”); AP8, a replaced workflow stays paused (B31 lists the whole effect; the concept, “Pausing a workflow”; 111, AC11); DL2, a paused state without a record survives a delete answered `not_found` (013, B6; 111, design review 2, finding 11).
- Nothing that 016 fixes is marked *shown* to the loss of a client. CK3 (2) is marked *shown* although 134, L1 to L5 are merged; that is cautious and harmless.
- A client can come to depend on a *shown* statement in three ways: a printed message, a whole `workdir`, and the version or the paused state after a delete. F2 keeps this task’s cases off all three (apart from finding 1); for the client tasks only the note of section 12 stands, and it covers the first alone (findings 5 and 6).
- The 38 cases: apart from 20 and 30 (finding 1) and the count in 13 and 14 (finding 3), none asserts what 220, 221, 134 or 111 may still decide. Confirmed in particular: 22, second half, and 23, third request (the order B29, B30, B31); 26 and 34, a built-in workflow is replaced and deleted like any other (016, the note for 231); 28, the three bodies stay the same bytes (`DaemonStatus` counts no workflow); 35, the version after a delete is not looked at; 36, the two stubs are compared with each other and with no literal.

**2. Each command against the contract.** Agrees, word for word.

- The level is `member` for all three: `LEVEL` of the three request types in `crates/pero-contracts/src/api/`; the concept, “Access to spaces” (“Member: … run, apply, check, pause, cancel”); 016, A24 for the delete.
- The order: `bad_request` (the server), then B1, B2 (one message for a hidden and a missing space), B3, then B24, then B4. Case 1 has a reader in a folder-managed space answered `forbidden`, which is B24’s “right after B3”.
- Apply: B24, then `invalid` (B29), then `conflict` (B30, whose last sentence puts B29 first), then B31. The same-file case is B31, case 2, with the `source_root` of the request also when it has none (cases 18 and 19).
- Delete: B24, then `not_found`; never `invalid`. An error has changed nothing (013, B6; cases 29 to 31).
- Check: always 200 after the caller’s checks, in both management modes (B24, last sentence; the row of the command).
- 5.5 is complete for what the stub answers and invents one code, the *shown* overflow `conflict` (A9), which 013, B4 allows as “the state does not allow the command”. It omits `too_large` (finding 9).

**3. `workflow_check` in the stub.** The cut is right. The names are fixed by 016, B37, B42 and B43, so the model decides nothing there. The text rules are merged (134, L1 to L5 and L8), and 134’s own note gives them to 220. “Every folder exists” and “a probe is an exit code” are defaults of a test double that 5.6 lets a later task extend; they depart from the note of 154 (finding 10) and cost the clients nothing they need. I ran the prototype again: it gives the first and the fourth report of `Ex19` exactly, and two of the three findings of the second (the third is a folder that does not exist). “Exactly” is asserted only in unit cases 39 and 41.

**4. The time zone database.** No kind A case and no hash depends on it or on the zone of the system.

- The hashes are SHA-256 over the bytes; I computed them again from the JSON strings of `test-cases.md`, and all agree.
- No text that a case expects to pass names a zone. `NOZONE` is compared with `check_bytes` of the same process, and it has one finding with a database (`Unknown`) and without one (`NoDatabase`). `NEVER` is a fault of the expression, which reads no zone. `Stub::new` reads with `parse`.
- A7 is sound, on reasons (2) and (3) (finding 12). The consequence, a list that shows `active` for a schedule that cannot run, is a state that a daemon can be in (102, A11), and a client has to show it.
- Should the seed at least refuse what does not depend on the machine? It could: the faults are typed (`ValidationError::InvalidTimeZone` is one variant), and 154, 5.6 allows a check after the seven. I would not ask for it now. A file that today’s layer 1 refuses for a reason that no machine changes is also a state a daemon can hold, after an upgrade that added a rule, as 102 did with the schedule that never fires; a client has to show that too, and the seed is the only way to state it. And the choice stays open at no cost: SE4 is *shown*, and no seed of a kind A case of this task holds a file that layer 1 refuses for another reason than the zone database (`FAULTS` in `TWO` passes layer 1), so a later check changes unit case 48 and nothing frozen here.
- What does depend on the machine is the stub itself, for a text that names a zone: finding 2.

**5. No audit trail.** A8 is safe. The contract has nineteen commands and none reads an audit trail (016, A44; 013, A13; the `NAME` constants of `crates/pero-contracts/src/api/`). Who accepted a version is in the record and in `previous` of the answer. No client test can be wrong for it. Only the tag of the sentence is wrong (finding 7).

**6. The seed.** `probe_exit` and `removed` are additions that 154, 5.6 allows. The frozen target `api_stub` names none of the three commands and no `unavailable`, does not walk `COMMANDS`, and matches `SeedError` by variant, so no frozen case of 154 changes. A15 is safe: a wrong key is read by no command, and the test that meant it fails at its assertion. The unit cases 60 to 62 of 154 are of kind U and were written to be changed. N1, N2 and V3 are taken over as 154, N3 and 5.6 arrange. The one change of a merged statement that is not arranged is M3 (finding 2).

**7. The limits of the stub.** `source_root` and every working directory are texts and are never opened; no process, no connection, state in memory only, and nothing reaches the binary (case 55). One limit is weakened: layer 1 reads the time zone database, an environment variable and the library’s timer (finding 2).

**8. The test cases.** Each kind A case checks its statement through the public interface, as `api_stub` does. Two socket cases are enough: the transport is frozen by `api_server`, and cases 37 and 38 show one success of each command and one 409, 422 and 404 through the real server. No case is skipped on any system; the waits are those of `Served` and `http_request` under the harness watchdog; no real time. UT1 to UT4 are in scope (the same crate, test code only). The statements without a case are in finding 8.

**9. Size and order.** One pull request of about 2 400 lines, less than 154. No statement restates B38 to B41 and no kind A case calls `daemon_reload` or walks `COMMANDS`, so 023 may come before or after; I could not read 023, which has no folder on this branch, and if it changes a type that the values `CREATED`, `REPLACED`, `SAME` or `DELETED` write, they follow it. 155 gets the three private pieces of section 12, which agree with 016, B39 and 111, A5. 157 gets nothing, and should get a note (finding 11).

**10. For the person.** One real question, and consequences.

- A real question, already open as 111, A5: does `workflow_delete` forget the paused state? *Forget* (the stub today): a workflow that was paused, deleted and applied again follows the default of its space, so it can start on its schedule. *Keep*: a pause outlives its workflow, and a workflow applied later under the name does not run until someone resumes it. Either costs one line and one unit case in the stub, and no frozen case.
- Its other half, which the person has not been asked: a paused state that is left for a name without a record becomes the state of the workflow that an apply creates under that name (AP8, *shown*). A reload removal leaves such a state by design (111, A5). 111, design review 2, finding 11 names the alternative, that the apply which creates a name clears what is left.
- A choice that needs no decision now: a seed may hold a file that layer 1 refuses (A7). The seed is a fixture of tests, so no user of `pero` sees the difference; refusing such a seed later, without the zones, stays possible and touches no frozen case (point 4).
- Consequences that need no decision: client tests show the stub’s wording until 220 and 221 decide, and a small task of `pero-api` then brings the stub into line; the stub never reports a missing folder, program or schema file, so a client test that needs one waits for 220; a text that names a zone is judged by the database of the machine (finding 2); the overflow is answered `conflict` (A9), which no user will meet.

## What goes to the person

1. The delete and the paused state, with its other half above. Open since 111, A5.
2. For information: the choice and the consequences of point 10. None waits for an answer.

## Notes for other tasks

- **152, 153.** F2 holds for your acceptance cases too: no literal message of 5.4, no whole `workdir`, no count or order of the findings of one command, no version and no paused state after a delete, no `APPS_ROOT`, no `Seed::removed`. On `invalid`, compute `refusal()` from the report that the stub answered. A text that a test means to pass names no zone or `UTC`; `YML` of 016 names `Europe/Warsaw`. A report of the stub never lists a notification command of a space default.
- **155.** The three private pieces of section 12. Layer 1 of a reload reads the time zone database for a file that names a zone, as here. Your part of unit case 50. Nothing of B38 to B41 is frozen by this task.
- **157.** 156 changes `crates/pero-api/src/tests.rs`, `tests/server.rs` and `tests/socket.rs` (section 8) and the signature of `skipped_for_root`. Whichever of the two merges second updates its branch.
- **160, 161.** Nothing new. Do not call `Seed::removed` and do not name `APPS_ROOT`.
- **220.** Frozen here, by 016: the layers and their order; a finding of a variable has no `step`, one of a secret, a pool or a working directory has the key of its command; a message holds the offending name or text; `./` without a source root is a finding of its command. Frozen here as a reading of 016 (finding 3): every probe is run, and each that fails gives one finding, in the order of the steps. Shown only: the wording, the order within one command, whole paths.
- **221.** Frozen here, by 016: the order B24, B29, B30, B31; an apply of the accepted bytes that fails the check is `invalid`; the message of a `conflict` names the space, or the workflow, `n` and the accepted version; a built-in workflow is replaced and deleted like any other. Shown only: the number after a removal, the paused state after a delete, the code of the overflow, the wording.
- **The main session.** 023 before or after (point 9). The note for 157.

## For iteration 2

Finding 1 and finding 2 close the review. Both are changes of wording in `spec.md` and `test-cases.md`; no case is added or removed, the counts stay, and the prototype needs no new run. The P3 findings are for the backlog; 4, 5 and 7 are cheap to take along, because they touch the same sentences.

## What I ran, and what I could not check

- `git status --porcelain` at the start: empty, head `ccfad9d`.
- A script of my own that reads the JSON strings of `test-cases.md` and prints the size and the SHA-256 of each: every size and every hash of the document agrees.
- The designer’s two prototype binaries, under an alarm, as built: the output is byte for byte the designer’s (`run-1.txt`, `run-2.txt`), also with `TZDIR` set to a folder that does not exist.
- Searches of the merged code: the levels and names of the nineteen commands; `decode_request` validates and gives `too_large`; `DaemonStatus` and `SpaceStatus`; `Zone::named` and the faults of `validate`; the frozen targets `api_stub` and `api_server` for the three commands.
- Not run: `scripts/check.sh`, any build or test of the workspace, anything on Linux, anything as root. The claims about Ubuntu rest on 102 and on reading, not on a run.
- Not read: 023, 152, 153, 155, 157, 160, 161, 220 and 221, which have no folder on this branch.

## Leftovers under `target/`

Not tracked, and not removed, because no session runs `rm`:

- `target/dr1-156/`: `hashes.py`, `hashes.txt`, `b-rules-idx.txt`, `proto156-rerun.txt`, `proto156-rerun.err`, `texts-rerun.txt`, `texts-rerun.err`, `proto156-tzdir.txt`, `proto156-tzdir.err`. Mine.
- `target/design1-156/`: the designer’s scratch, unchanged.
