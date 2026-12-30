# 021-contracts-run-list-next: specification

Design pass 1, iteration 2. What changed after design review 1 is listed in `notes.md`, under “Design 2”.

This is a contracts task. It changes words of the API contract and nothing else: four documentation comments in `crates/pero-contracts/` and nine places of `tasks/013-contracts-api/spec.md`, the approved specification of a closed task. This task is the specification review for that edit. The texts are given exactly, so that the developer copies them and the reviewers compare them.

## 1. Scope

The board line: part “Contracts”, crate `crates/pero-contracts/` and the rules of the API contract in `tasks/013-contracts-api/spec.md`. Two halves, both wording: no type and no byte of the wire changes.

1. **The run list** (proposed by the design of 114, confirmed by its design review 1, finding 1 and section 4). Reword rule B11 of 013 and the comments of `RunListResponse::next` and `RunListRequest::after`, so that the answer of `run_list` may be a *cut page*: a `next` with no run, or a `next` that is not the last run of the answer. It rests on assumption A2 of 114.
2. **The step log** (added by design review 1 of 112, ruling on A1, confirmed in its review 2). Reword B15 of 013 and the comments of `more` and `next` of `RunLogResponse`, for a read with `after` that the scan bound of the store cut. A cut read from the end is never sent, as the board line says; section 4.3, point 1, names the one such answer that is exact all the same and may be sent. It rests on assumption A1 of 112.

Both assumptions are with the person, who may refuse either. Each half is therefore written so that it can be dropped alone: sections 3 and 4 do not depend on each other, and sections 3.4 and 4.4 list the sentences that are taken back.

In scope:

| Item | Half | Where | What |
| --- | --- | --- | --- |
| RL1 | run list | 013, section 7, rule B11 | The rule, reworded |
| RL2 | run list | 013, section 5.8, and `src/api/requests.rs` | The comment of `RunListRequest::after` |
| RL3 | run list | 013, section 5.8, and `src/api/requests.rs` | The comment of `RunListResponse::next` |
| RL4 | run list | 013, section 2, decision D13 | One word: “the run” becomes “the address” |
| SL1 | step log | 013, section 7, rule B15 | The rule, reworded |
| SL2 | step log | 013, section 7, rule B17 | Two places: three words in the first sentence, and the last sentence |
| SL3 | step log | 013, section 5.9, and `src/api/log.rs` | The comment of `RunLogResponse::next` |
| SL4 | step log | 013, section 5.9, and `src/api/log.rs` | The comment of `RunLogResponse::more` |
| NT1 | neither | 013, section 11, the note for 110 and 111 | The number of files of the largest page: 1 002, not 1 000 |

And the marks of section 6, which show a reader of 013 what this task changed.

Out of scope:

- Every type, member, attribute, constant, function and test of `pero-contracts`. The wire format, the JSON examples `Ex1` to `Ex12` of 013 and the structure of every schema stay byte for byte.
- A member that tells a client that an answer was cut (decision D2).
- The numbers of the two bounds. They are constants of `pero-state` (`RUN_LIST_SLACK` of 114, `LOG_SCAN_LIMIT` of 112) and stay there (decision D3).
- The store. `HistoryStore::list_runs` and `LogStore::read_log` return what they return today; their statements and frozen tests do not change.
- The command `run_list` and the command `run_log` themselves: 151 builds them. Section 12 has the notes for it.
- The three additions to the rules of 016 that design review 1 of 134 handed to the contracts owner (section 10): they become a contracts task of their own.
- The module documentation of `pero_contracts::api` (decision D9), the comment of `RunLogResponse::ended`, every comment of `RunLogRequest`, and the rules B9, B10, B12 to B14, B16 and B18 to B20 of 013: none is changed.

## 2. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | Words only. The diff of `crates/` holds added and removed `///` lines in two files and nothing else | The board line; 114, section 12 “Contracts”; 112, section 12 “Contracts” |
| D2 | No member and no value tells a client that an answer was cut, and the contract does not ask a client to find out. A cut answer is an ordinary answer: the client reads on, until `next` is absent for the run list and while `more` is true for the log. Sometimes a client can see a cut (a `next` with no run, `more` true with no entry), sometimes it cannot (a cut page whose last examined address is a run of the list looks like a full page), and it never needs to | The board line (“no type and no byte of the wire changes”); `CLAUDE.md`, “Design rules” (thin clients of one API). Assumption A1 |
| D3 | The contract names neither bound by its number. B11 and B15 say that the backend has a bound of its own and name the task that sets it | `CLAUDE.md`, “Contracts” (data types and interfaces only); 013 does the same for damaged lines in B19 (“is decided by 112”). Assumption A2 |
| D4 | A backend may shorten an answer only by a cut, and may cut only for the cause that the rule names. The rule does not become “any short answer is allowed”: an answer with `next` that is not cut holds exactly the limit | The board line (“when run folders are damaged”); 114, HO4 and HO6; 112, FW5 and SC2. Assumption A5 |
| D5 | Progress is part of the rules. Run list: `next` follows `after`. Log: `next` is above `after` whenever `more` is true. A cut answer can hold nothing, so the moved position is the one thing that a client is sure to get from it | 114, HS4 and HO8; 112, FW5 and FW6; 013, B19. Assumption A3 |
| D6 | B11 says that a run which the backend cannot use is no run of the list: it is in no answer and is no failure of the command. The rule needs the term to say what a page holds; 013 did not say it, and 114 decided it for the store. It does not rest on A2 of 114: the store leaves such a run out with either answer of the person, so one sentence for it stays when the run list half is taken back (section 3.4) | 114, decision D9, HU2, assumption A4. Assumption A4 of this task |
| D7 | The answer of a cut read without `after` stays forbidden. B14 and the third sentence of B17 are not touched, and the reworded B15 says in a sentence of its own that only an answer with `after` ends at the bound. The rules speak of the answer and not of the flag of the store: a cut read whose answer is the exact one all the same may be sent, and a command can see that in one case (section 4.3, point 1) | 112, design review 1, ruling “No task 022”; 112, SC4 and A13 |
| D8 | The rule of the walk stands in the description of `RunListRequest::after` too, and not only in the answer: the request schema is what a client is given. No comment of `RunLogRequest` changes: the flag `more` is in every answer | `CLAUDE.md`, “JSON Schema” (the inputs of API and MCP commands are published); 013, section 11, note for 153. Assumption A6 |
| D9 | The module documentation of `pero_contracts::api` is not changed. Its paragraph “The run commands” says nothing of `next` of the run list, and what it says of the log (“has the whole log when an answer has `ended` true and `more` false”) stays true | 013, X6 (“in short”). Assumption A7 |
| D10 | 013 holds the new text in place. One pointer line under its “Design pass” line names every changed statement and this specification, and each changed place carries a short mark. The new text holds from the merge of 021 | The board line (“in the way 102 marked its changes of 101”): a pointer line under the “Design pass” line. It differs from 102 in one thing. 102 left the old sentences in 101, corrected one number there and listed its changes in its own specification; here the new text replaces the old in place, because 151, 152, 153 and 161 read section 7 of 013 as the contract and should find one text, and the old text stands in this specification. “Holds from the merge” is the wording that design review 1 of 102 asked for. Assumption A9 |
| D11 | Each half can be dropped alone, before development or after the merge. Every item and every test case carries its half | The board line; 114, A2; 112, A1 |
| D12 | The three additions to the rules of 016 are not in this task. Proposed: `023-contracts-reload-faults` | 134, design review 1, finding 3; section 10 below. Assumption A8 |
| D13 | The note of 013 for 110 and 111 gets the number that 114 measured, with either answer of the person | 114, section 12 (“In passing”), assumption A12. Assumption A10 |
| D14 | No acceptance test and no unit test is added or changed. The cases are of kind R (reading) and C (a command) | 013, `test-cases.md` (“The rules of section 7 … have no case here”); sections 8 and 9 below |
| D15 | No sentence of the specifications of 112 and 114 is edited. They say what holds “until 021 is merged” and what holds after it, so they stay right. One comment of `pero-state` becomes too narrow and is passed on (section 12) | `CLAUDE.md`, “Roles and the loop” (work inside the crate the task owns) |
| D16 | A walk is not a picture of one moment, and B11 says so. For a run that starts during a walk the rule promises only what a backend can keep without knowing when a walk began: the run is in at most one answer, and in none whose `after` its address does not follow. It does not say that such a run is absent from the later answers, and it does not say that it is present | `CLAUDE.md`, “Design rules” (a run id starts with the UTC start time, to the second) and “Randomness” (the suffix is random); 013, B9 and V1 (the order is that of the addresses); design review 1, finding 1. Assumption A11 |

## 3. The run list half

Every item of this half carries the tag RL. It rests on assumption A2 of 114.

### 3.1 The changed texts

For each item the old text and the new text stand one directly under the other. The text between the fence lines is exact, with its line breaks. In 013 a rule is one list item; the five points of the new B11 are a numbered list inside that item, indented by two spaces.

**RL1. Rule B11** (013, section 7, “The run commands”).

Old:

```text
- B11. The answer holds at most `effective_limit()` runs. `next` is present exactly when at least one more matching run follows the last run of the answer, and it is then `run_ref()` of that last run.
```

New:

```text
- B11. The answer holds at most `effective_limit()` runs, and `next` says where the list goes on. In this rule *the list* is the runs that match the request (B9), as the backend finds them while it answers. A run whose run state or run context the backend cannot use (114 says when) is not a run of the list: it is in no answer, and it is no failure of the command. (Text of 021: everything after the first clause of this rule, the five points below included.)
  1. An answer without `next` holds the list to its end: every run of the list that follows `after`, or every run of the list when the request has no `after`.
  2. An answer with `next` holds every run of the list that follows `after`, when the request has one, and does not follow `next`, and no other run. `next` follows `after`, when the request has one: `after.list_order(&next)` is `Less`. `next` is an address to read on from and promises nothing more: no run need have that address, and no run of the list need follow it.
  3. An answer with `next` is *full* or *cut*. Full: it holds `effective_limit()` runs, at least one more run of the list follows the last of them, and `next` is `run_ref()` of that last run. Cut: the backend stopped at a bound of its own on the addresses of the history that one answer examines (114 sets it); the answer holds the runs of the list that it found until then, `effective_limit()` of them, fewer or none, and `next` is the last address that it examined.
  4. The backend cuts an answer only when, among the addresses that it examined for that answer, more than its bound sets aside for them gave no run of the list: a run that it cannot use, a run that was gone when the backend came to it or, when `active_only()` is true, a run that had finished by then. A backend that meets no such address cuts no answer.
  5. A client reads the list by sending the request again with `after` set to the `next` of the answer before, until an answer has no `next`. It then has every run that was a run of the list from the first of those requests to the last, once and in the order of B9. In a history that does not change the walk ends: every `next` is an address that the history holds (point 3), every `next` follows the one before (point 2), and a history holds finitely many addresses. A walk is not a picture of the list at one moment. A run that is a run of the list for only a part of the walk, for example because it starts, is removed or, when `active_only()` is true, finishes on the way, is in one answer of the walk or in none; no run is in two, and the answers, read one after the other, are in the order of B9. A run that starts during the walk is promised to no answer, and it is in no answer whose `after` its address does not follow; it can be in a later answer all the same, because the order of B9 is one of addresses and not of the moments at which runs start. So a client may conclude neither that every run of its answers was a run of the list when the walk began, nor that a run which is in none of them did not exist while the walk went on.
```

The end of point 5, from “A walk is not a picture” on, replaces the last sentence of iteration 1, which design review 1 (finding 1) showed to be false: “A run that starts during the walk is newer than every `after` of the walk and is in no later answer.” Section 3.2, point 8, says when such a run follows the cursor, and statement W17 why every page of the store keeps the new sentences.

**RL2. The comment of `RunListRequest::after`** (013, section 5.8, and `crates/pero-contracts/src/api/requests.rs`).

Old:

```rust
    /// Only the runs that follow this one in the list: the `next` of the answer before.
```

New:

```rust
    /// Only the runs that follow this address in the list: send the `next` of the answer
    /// before to read on, until an answer has no `next`. An answer with a `next` can hold
    /// fewer runs than `limit`, also none: only an answer without `next` ends the list.
```

**RL3. The comment of `RunListResponse::next`** (013, section 5.8, and `crates/pero-contracts/src/api/requests.rs`).

Old:

```rust
    /// The last run of this answer, when more runs follow it. Send it as `after`.
```

New:

```rust
    /// The address at which this answer stopped: send it as `after` to read on. Without it
    /// the answer holds the list to its end; with it, nothing says that a run follows.
    /// It is the last run of `runs`, unless the daemon ended the answer early: then it can be
    /// another address, and `runs` can hold fewer runs than the limit, also none.
```

**RL4. Decision D13** (013, section 2, the third cell of the row D13). One clause changes; the rest of the cell stays.

Old:

```text
An answer holds at most 50 runs, or as many as the request asks for, up to 500, and names the run to continue after.
```

New:

```text
An answer holds at most 50 runs, or as many as the request asks for, up to 500, and names the address to continue after (“the address” is of 021).
```

### 3.2 What a client may rely on

Each point names the sentence of the new B11 that it rests on.

1. **What `next` means.** It is an address to send as `after`. An answer without it holds the list to its end (point 1). An answer with it promises no run: neither at that address nor after it (point 2). So the two do not mirror each other: a cut answer can hold the last run of the list and still have a `next`, and a later request then gives an answer with no run and no `next`.
2. **When an answer is short.** An answer with `next` can hold fewer runs than the limit, also none, only when it is cut (point 3). An answer is cut only when more addresses than the backend’s bound sets aside gave no run: runs that cannot be used, runs that went away, runs that finished under `active_only()` (point 4). A history without such addresses gives full answers and a last answer without `next`, as before.
3. **The one rule of a client.** Send the `next` of each answer as `after` until an answer has no `next`. Never take a short or an empty answer for the end (point 5; the comment of `after`).
4. **Nothing is lost and nothing comes twice.** Every answer holds exactly the runs of the list between its `after` and its `next` (point 2), so the answers of a walk hold every run that stayed a run of the list through the walk, each once and in order (point 5).
5. **A walk ends.** Every answer with `next` moves the cursor forward (point 2), and in a history that does not change it moves over at least one address that the history holds (point 3). No request can come back with the `next` it was sent as `after`. This is what keeps a client out of an endless walk over a damaged data root: the store examines up to its bound of addresses per call and reports the last one, so a history with `n` addresses is walked in at most `n + 1` answers, and in far fewer in practice: 114 examines the limit plus 33 addresses per call.
6. **A client cannot always tell a cut answer from a full one, and need not.** A `next` with no run, a `next` that is not the last run, or an answer with `next` and fewer runs than the limit is a cut answer. A cut answer whose last examined address is its last run and that holds exactly the limit looks like a full one; the only difference is that no further run is promised. Point 3 of this list covers both.
7. **A run that cannot be used is not shown.** The answer has no place for it; the daemon’s log has it (151). A client cannot learn from `run_list` that such a run exists (assumption A4).
8. **A walk is not a picture of one moment.** The order of the list is one of addresses (B9, and V1 of 013): a greater run id first, then the space, then the workflow. A run id holds the start time to the second and a random suffix, and it is unique only within its workflow. So a run that starts during a walk can get an address that follows the cursor, in three ways: it starts in the second of the address at the cursor and gets a lower suffix; it gets the run id of that address in a space or a workflow that the order puts later; or the clock was set back and it starts in an earlier second. Under a clock that stands, as for a `pero` process under `PERO_TEST_CLOCK`, every run of a test starts in one second unless the test moves the clock, and the first way is then common. Such a run is in a later answer when the backend finds it. Point 5 does not promise that to a client. It promises only that the run is in at most one answer, and in none whose `after` its address does not follow (the end of the point, from “A walk is not a picture” on); so a run that starts at an address which does not follow the cursor is in no answer of the walk. Point 2 speaks of the list as the backend finds it while it answers, and a run that is created while the call that covers its address is at work is found or not; the one promise that does not hang on what the backend finds is the second sentence of point 5, for a run that is there from the first request of the walk to the last. A client that wants the runs that started since its walk began asks again without `after`. A walk over a history that changes still cannot loop and shows no run twice, because the cursor only moves forward (point 2). It is longer only by the runs that start behind the cursor, and under a clock that does not go back a run can start there only while the second of the address at the cursor is not before the current second (assumption A11).

### 3.3 What stays forbidden

No answer of `run_list` may be any of these, cut or not; the sentence that keeps each out is named.

1. More runs than `effective_limit()` (the head of B11).
2. A short answer with `next` that is not cut: fewer runs than the limit although no bound was reached (point 3: such an answer is full or cut).
3. A cut without its cause: the backend met no address that gave no run of the list, or no more of them than its bound sets aside (point 4).
4. A `next` that does not follow `after`, the `after` itself included (point 2).
5. A run of the list between `after` and `next` that is left out, or a run outside that range (point 2); so no run in two answers of a walk.
6. An answer without `next` that does not reach the end of the list (point 1).
7. The error `internal` because one run cannot be used (the head). A folder that the system refuses to list is another matter: that is a failure of the daemon, `internal` by B7 of 013, and 114 decides it (its assumption A11).

### 3.4 If the person refuses A2 of 114

Then 151 keeps the old B11 itself: it joins pages of the store up to a bound of its own and answers `internal` beyond it (section 12, note 151.4). Taken back, and nothing else:

- RL1: B11 returns to its two old sentences, without the five points. One sentence of the new head stays behind them, because it does not rest on A2 of 114 (decision D6): the store leaves a run that it cannot use out of every page with either answer of the person (114, D9 and HU2), and without the sentence the contract would again not say whether such a run is in an answer. B11 then reads:

```text
- B11. The answer holds at most `effective_limit()` runs. `next` is present exactly when at least one more matching run follows the last run of the answer, and it is then `run_ref()` of that last run. A run whose run state or run context the backend cannot use (114 says when) is no matching run and is in no answer. (The last sentence is of 021.)
```

  The sentence does not go on, as the new head does, to say that such a run is no failure of the command: with a join, more of them than the bound of 151 allows end in `internal` (B7), and that is the decision of 151.
- RL2 and RL3: the two comments return to their old one-line texts, in section 5.8 of 013 and in `src/api/requests.rs`.
- RL4: “the address” returns to “the run”, without the parenthesis.
- The pointer line (section 6): its sentence “For the run list: …” becomes “For the run list: the last sentence of B11.”, and it names “sections 3.4, 4 and 5”. The mark under the code block of section 5.8 is not there.

SL1 to SL4 and NT1 stay. If the refusal comes before development, the developer makes of this half only that one edit of B11, with the pointer line in the form given here, and the cases tagged RL are not checked: case 34 takes their place, and `test-cases.md` (“A dropped half”) has the numbers of the cases tagged “all”. No new design pass is needed. If it comes after the merge, the list above is a contracts task of one small diff.

Assumption A4, whether a user of the API should learn that a run cannot be read, is not answered by the answer to A2 of 114: the store leaves such a run out in both cases. It is asked for itself (section 13).

## 4. The step log half

Every item of this half carries the tag SL. It rests on assumption A1 of 112.

### 4.1 The changed texts

**SL1. Rule B15** (013, section 7, “The log command”). The first sentence stays word for word. The second gets one clause. The third and the fourth are new. The last gets its second half.

Old:

```text
- B15. With `after`, the answer holds the entries that the procedure of section 5.9 of the 015 specification returns for that position, in order, as far as the budget takes them: the backend offers them to one `LogBudget::of(&request)` from the first one on and stops at the first that `take` refuses. `next` is the position of that refused entry and `more` is true; when no entry was refused, `next` is the end of the log and `more` is false. `next` is never below `after`.
```

New:

```text
- B15. With `after`, the answer holds the entries that the procedure of section 5.9 of the 015 specification returns for that position, in order, as far as the budget takes them: the backend offers them to one `LogBudget::of(&request)` from the first one on and stops at the first that `take` refuses. `next` is the position of that refused entry and `more` is true; when no entry was refused and the backend read the log to its end, `next` is the end of the log and `more` is false. The backend may stop before either, at a bound of its own on how much of a log one answer reads (112 sets it), when it has read that much from `after` on: the answer then holds the entries that the budget took until there, which may be none; `next` is the position after the last whole line that the backend read, from which a client reads on as from every `next` (B19); and `more` is true, although nothing says whether an entry follows `next`. Only an answer with `after` ends at that bound: B14 and B17 give an answer without `after` no such end. `next` is never below `after`, and it is above `after` whenever `more` is true. (Text of 021: the clause “and the backend read the log to its end”, the third and the fourth sentence, and the second half of the last.)
```

**SL2. Rule B17** (013, section 7). Two places change. The second and the third sentence stay word for word; the third is the one that keeps a cut search from the end out.

Old:

```text
- B17. With `search`, only the lines whose `text` contains the search text, byte for byte and within one entry, are offered to the budget; the other lines are passed over and count against no limit. The note is offered whenever the read passes it, with a search too. Without `after` the search goes from the end of the log backwards and stops when the budget refuses an entry or the start of the log is reached: the answer holds the last matching lines, and `next` and `more` are as B14 says. With `after` the search goes on until the budget refuses an entry or the log ends, and `next` and `more` are as B15 says.
```

New:

```text
- B17. With `search`, only the lines whose `text` contains the search text, byte for byte and within one entry, are offered to the budget; the other lines are passed over and count against no limit of the request. The note is offered whenever the read passes it, with a search too. Without `after` the search goes from the end of the log backwards and stops when the budget refuses an entry or the start of the log is reached: the answer holds the last matching lines, and `next` and `more` are as B14 says. With `after` the search goes on until the budget refuses an entry, the log ends or the backend stops at its bound (B15), and `next` and `more` are as B15 says. (Text of 021: “of the request” in the first sentence, and the last sentence.)
```

**SL3. The comment of `RunLogResponse::next`** (013, section 5.9, and `crates/pero-contracts/src/api/log.rs`).

Old:

```rust
    /// The position to send as `after` in order to read on.
```

New:

```rust
    /// The position to send as `after` in order to read on: the end of the log, as it was
    /// read, when `more` is false, and otherwise the position at which the answer stopped.
```

**SL4. The comment of `RunLogResponse::more`** (013, section 5.9, and `crates/pero-contracts/src/api/log.rs`).

Old:

```rust
    /// True when the log, as it was read, holds entries from `next` on: a limit ended the answer.
```

New:

```rust
    /// True when the answer stopped before the daemon had read the log to its end: read on
    /// with `next` as `after`. Either a limit of the request refused the entry at `next`, or
    /// the daemon had read as much of the log as one answer may read; the answer can then
    /// hold few entries or none, and an entry need not follow `next`.
```

The three points that section 12 of the specification of 112 handed to this design are answered here. The comment of `more` no longer says “a limit ended the answer” (SL4). The last sentence of B17 does not follow the reworded B15 without a change: its words “until the budget refuses an entry or the log ends” name two ends, and B15 now has three, so the sentence names the third (SL2). And nothing publishes the schema of an answer type today (section 9).

### 4.2 What a client may rely on

1. **What `more` means.** True: the daemon has not read the log to its end; read on with `next` as `after`. False: the answer reached the end of the log as it was read (B14, B15; the comment of `more`).
2. **`more` true promises no entry.** After a read that ended at the bound, the rest of the log can hold no line that matches the search, or no whole line at all: a client that reads on can get an answer with no entry and `more` false. Before 021, `more` true meant that an entry stood at `next`.
3. **An answer with `more` true can hold no entry.** That is new: an ordinary answer with `more` true holds at least one entry, because the budget always takes the first one. So an empty answer with `more` true is a read that ended at the bound, and the client reads on at once.
4. **What `next` means.** Always the position to send as `after`: the end of the log when `more` is false, and otherwise the position at which the answer stopped, which is the position of the refused entry or the position after the last whole line that the daemon read (B15; the comment of `next`).
5. **Following loses nothing and repeats nothing.** B19 is not changed and holds for every `next`: a client that sends back the `next` of each answer as `after`, with the `attempt` of the first answer, gets every line of the log once and in order. The store keeps it for a cut read (112, SC3 and FW7).
6. **Reading on ends.** `next` is above `after` whenever `more` is true (the last sentence of B15), so every answer that asks the client to read on has moved the position, and a log has an end. A client has the whole log when an answer has `ended` true and `more` false (B20, unchanged).
7. **The one rule of a client.** While `more` is true, ask again with `next`, also when the answer held nothing. When `more` is false and `ended` is false, the log may still grow: ask again later, as the concept describes following.
8. **A client cannot always tell a read that ended at the bound from one that a limit ended, and need not.** With no entry it can (point 3); with entries it cannot, because it does not know the size of the entry that a budget would have refused. Point 7 covers both.
9. **How often.** Without a search, a budget ends an answer long before the bound in a log whose lines decode. So an answer that ended at the bound is met with a search in a log above the bound, and on damage. Once 123 keeps the cap of a log at or below the bound (112, N13), no log that the wrapper wrote is above it.

### 4.3 What stays forbidden

1. **The answer of a cut read without `after`.** The store can produce it: the last entries of the last part of the file that it read, with `more` false (112, TL5 and SC4). Entries before that part were not looked at, so the answer is that of the log only by chance. In one case the command can see that it is: an answer that holds as many entries as the request allows, `LogBudget::of(&request).limit()`, is full by count, no entry before those could be taken, and it is the answer that B14 and B17 ask for, whatever the flag of the store says (112, A13). No command sends the answer of any other such read. Three sentences keep it out: the first sentence of B14 (the answer holds the last entries *of the log*, as far as the budget takes them from the last one backwards); the third sentence of B17 (a search from the end stops when the budget refuses an entry or *the start of the log is reached*); and the new sentence of B15 (“Only an answer with `after` ends at that bound”). Section 12, note 151.3, says what the command does in its place.
2. `more` true in an answer without `after` (B14: “`more` is false”).
3. An answer with `more` true whose `next` is not above `after` (the last sentence of B15).
4. A `next` that a later request cannot send: every `next` is a position to read on from (B15 with B19; B16 is not changed).
5. A line of the log left out or given twice on the way of a client that follows (B19).
6. A stop at the bound that hides a refused entry: when the budget refused an entry, `next` is the position of that entry (the second sentence of B15), and the bound decides `next` only when the budget refused none.
7. `invalid` for a position that the daemon itself gave as `next` (B16 with B19).

The store keeps the points 3, 4, 5 and 7 for every log but one damaged kind: a note whose length brings the positions after it to the largest number (112, assumption A8). Statement W9 names its three faces, and note 151.2 has the checks that keep the four points on the wire.

### 4.4 If the person refuses A1 of 112

Then the store reads a log without a bound, B14, B15 and B17 hold by their old letter, and 112 loses its constant, its flag and one error; that is a task of `pero-state` and not of this one. Taken back here, and nothing else:

- SL1: B15 returns to the old text of section 4.1, without the mark.
- SL2: B17 returns to the old text, without the mark.
- SL3 and SL4: the two comments return to their old one-line texts, in section 5.9 of 013 and in `src/api/log.rs`.
- The pointer line (section 6): its sentence “For the step log: …” is left out, and it names “sections 3 and 5”. The mark under the code block of section 5.9 is not there.

RL1 to RL4 and NT1 stay. Before development: the developer does not make these edits and the cases tagged SL are not checked; case 34 takes their place, and `test-cases.md` (“A dropped half”) has the numbers of the cases tagged “all”. After the merge: a contracts task of one small diff.

## 5. The note on the files of a page

**NT1** (013, section 11, “Notes for existing tasks”, the note for 110 and 111). It belongs to neither half and stays with either answer of the person: the store reads the same files in both cases.

Old:

```text
so the page is chosen from the names of the run folders alone, which sort by time, and only the runs of the page are read: at most 1 000 files for the largest page of 500 runs.
```

New:

```text
so the page is chosen from the names of the run folders alone, which sort by time, and only the runs of the page are read, with one run beyond them that decides `next`: at most 1 002 files for the largest page of 500 runs in a data root without foreign, unlisted and passed-over entries (114, statement HB3 and assumption A12; the number is of 021).
```

The condition is the one of 114, in its words: a run folder that gives no run costs reads too, and so does, when only active runs are asked for, the marker of a run that has just finished, without any damage. Without the condition one call reads at most 1 066 files (114, HB2).

## 6. The marks in the specification of 013

A reader of 013 sees what this task changed in three ways.

1. **The pointer line.** A new paragraph directly under the line “Design pass 1, iteration 2. …” (line 3 of the file), with an empty line before and after it. It has one sentence per half, so that a half can be taken out:

```text
Task 021-contracts-run-list-next reworded statements of this specification, without a change of a type or of the wire format. For the run list: D13, the comments of `RunListRequest::after` and of `RunListResponse::next` in section 5.8, and B11. For the step log: the comments of `RunLogResponse::next` and of `RunLogResponse::more` in section 5.9, B15 and B17. And the number of files in the note for 110 and 111 in section 11. The old and the new text of each stand in sections 3, 4 and 5 of `tasks/021-contracts-run-list-next/spec.md`. This file holds the new text, and it holds from the merge of 021.
```

   With one half dropped the line follows it. Without the log half (section 4.4) the sentence “For the step log: …” is left out and the line names “sections 3 and 5”. Without the run list half (section 3.4) the sentence “For the run list: …” reads “For the run list: the last sentence of B11.” and the line names “sections 3.4, 4 and 5”.

2. **The marks in the text.** They are part of the new texts above: the parenthesis “(Text of 021: …)” at the end of the head of B11, which says that the head after its first clause and the five points are new, the parentheses at the ends of B15 and B17, “(“the address” is of 021)” in D13 and “the number is of 021” in the note.
3. **The marks under the two code blocks.** A comment in a code block of section 5 is the text of the source and of a schema, so it carries no mark. One new paragraph follows each block, after the sentence that stands there today:
   - after “`ParamName` and `ParamValue` are those of `pero_contracts::workflow`.” in section 5.8:

```text
The comments of `after` of `RunListRequest` and of `next` of `RunListResponse` are as 021 reworded them.
```

   - after “`LogEntry` and `LogPosition` are those of `pero_contracts::step_log`.” in section 5.9:

```text
The comments of `next` and of `more` of `RunLogResponse` are as 021 reworded them.
```

**From when.** The new text holds from the merge of 021. Until then the old text holds, and nothing is built on either in between: 151, the first task that sends an answer of these two commands, starts its design after 021.

## 7. Statements

After development these hold. W1 to W5 are about the texts in their places. W6 to W13 are about what the new texts say, and a reader checks them against the specifications of 114 and 112. W14 and W15 are about schemas and tests, W16 is about the two halves, and W17 about a walk beside which runs start.

- W1. `tasks/013-contracts-api/spec.md` holds the new text of RL1, RL4, SL1, SL2 and NT1 exactly as sections 3.1, 4.1 and 5 give it, at the place of the old text, and the old text of each is no longer in the file. It holds the three marks of section 6. No other line of the file differs from main.
- W2. The code blocks of sections 5.8 and 5.9 of 013 hold the new comments of RL2, RL3, SL3 and SL4, line for line, each line indented by four spaces.
- W3. `crates/pero-contracts/src/api/requests.rs` holds the new comments of RL2 and RL3, and `crates/pero-contracts/src/api/log.rs` those of SL3 and SL4, line for line as in section 5 of 013. Each stands directly above the attributes of its member, where the old comment stood.
- W4. The diff of `crates/` between main and the task branch holds only removed and added lines that are `///` comments, in those two files: four removed lines and thirteen added ones. No type, member, attribute, constant, function, test, module documentation or manifest line changes. With one half dropped the diff holds only the file of the other half: two removed and seven added lines in `requests.rs`, or two removed and six added in `log.rs`.
- W5. No file under `tests/acceptance/` differs from main, no file of another crate does, and `scripts/check.sh` passes.
- W6. Each page that `HistoryStore::list_runs` of 114 returns, sent as it is, keeps the new B11: the full page and the last page of HO4 as they kept the old one, and the cut page too. Under the old B11 a cut page could break the letter in three ways (114, section 12): a `next` with no run in the answer, a `next` that is not the last run of the answer, and a `next` that no run follows.
- W7. The eight points of section 3.2 follow from the new B11 and from the two comments, each from the sentence that it names. No sentence of RL2 or RL3 promises what B11 does not.
- W8. No answer of the list of section 3.3 is allowed by the new B11.
- W9. Each answer that `LogStore::read_log` of 112 returns for a request with `after`, sent as it is, keeps the new B15, B16 and B17, whether the read was cut or not: FW3 is the refused entry, FW4 the end of the log, FW5 the bound. The exception is one damaged kind of log: a note whose length brings the positions after it to the largest number, `u64::MAX` (112, assumption A8). It has three faces, which design review 1 measured (finding 2): `more` true with a `next` that is not above `after`, against the last sentence of B15; the same lines again in every answer, with `more` false and `next` equal to `after`, against B19; and a `next` equal to the largest number that the store refuses when it comes back, which by B16 would be `invalid` for a position that the daemon gave. Section 12, note 151.2, gives 151 the two checks that keep the rules on the wire.
- W10. The answer of a cut read without `after` (112, TL5) is not an answer that B14 or the third sentence of B17 allows a command to send, as before this task: it holds the last entries of the part of the file that was read (112, SC4), which are those of the log only by chance. The one such answer that a command can know to be that of the log holds as many entries as the request allows (112, A13); the two sentences allow it, because they speak of the answer and not of the way to it. Both sentences are word for word those of main, and the new B15 says that only an answer with `after` ends at the bound.
- W11. The nine points of section 4.2 follow from B14, the new B15, B19, B20 and the two comments. No sentence of SL3 or SL4 promises what the rules do not. The comment of `ended` stays right beside them.
- W12. No answer of the list of section 4.3 is allowed by B14 to B19 as they stand after this task.
- W13. Neither 013 nor a comment of `pero-contracts` names the number of a bound: not 32, not 33, not 64 MiB, not 67 108 864, and no constant of `pero-state`.
- W14. The schemas that `schemars` generates differ from those of main in four `description` texts and in nothing else (section 9).
- W15. No frozen acceptance case changes (section 8).
- W16. Every changed place belongs to exactly one of the run list half, the log half and NT1. The lists of sections 3.4 and 4.4 name every place of their half, its marks included, and taking one half back needs no edit of a sentence of the other. Of the run list half one sentence of B11 stays when the half is taken back, as section 3.4 gives it, and the pointer line follows the half that is left (section 6).
- W17. The sentences of point 5 of the new B11 hold of every walk through the pages of `HistoryStore::list_runs`, sent as they are, also while runs start between its answers. No run is in two answers, and the answers, one after the other, are in the order of B9 (114, HS4 and HO5). A run that was a run of the list from the first request to the last is in an answer (114, HO8 and assumption A15). A run that starts during the walk is in no answer whose `after` its address does not follow (HS4), and it can be in a later answer, as `RunId::new` and `RunRef::list_order` make it: a run id is the start time to the second and a suffix that the caller passes in, and the order compares the run ids, then the spaces, then the workflows. No sentence of RL1 to RL4, of section 3.2 or of section 12 says or needs that run ids are ordered by the moments at which runs start.

## 8. The frozen acceptance tests

**No frozen case changes**, of 013 (`tests/acceptance/tests/contracts_api/`), of 016 (`tests/acceptance/tests/contracts_api_workflows_daemon/`) or of any other task. This is how it was checked, on main d602b7c; `notes.md` has the commands.

1. **No test holds a text that changes.** A search of `tests/`, `crates/`, `scripts/`, `docs/` and `.github/` for six pieces of the four old comments (“The last run of this answer”, “Only the runs that follow this one”, “The position to send as”, “a limit ended the answer”, “holds entries from”, “when more runs follow”) finds them only in `crates/pero-contracts/src/api/requests.rs` and `crates/pero-contracts/src/api/log.rs`, at the four comments themselves. No unit test of the crate holds one either.
2. **No test compares a description.** Every acceptance test that takes a `description` out of a schema only asks that it is a text that is not empty: the schema cases of 013 (cases 78 to 82, `contracts_api/schemas.rs`), those of 016 (`contracts_api_workflows_daemon/schemas.rs`) and those of 011 (`contracts_workflow/schema.rs` and `params.rs`, for workflow types). The other schema cases ask for the member names, the closed objects and that the examples are valid. Every other use of the word `description` under `tests/acceptance/` is the member of a workflow. The unit tests of `src/api/` compare a schema only with `schema_for!` of the same build, and otherwise look at keywords that are no descriptions (`dependentRequired`, `minimum`, `maximum`, `minLength`). No schema text is stored in a test.
3. **No test asserts the old meaning.** Twelve files under `tests/acceptance/` name `RunListResponse` or `RunLogResponse`. In the nine of `contracts_api` and of `contracts_api_workflows_daemon` every use of `next` and of `more` was read: they check forms. These are the members and the strict reading, the examples `Ex8` and `Ex10`, test backends that answer with `next: None`, and one helper that builds an answer with `more` true and the largest positions to measure the size of its JSON (013, L7). None holds “a page shorter than the limit is the last”, “`next` is the last run”, or “`more` true means an entry at `next`”. The three of `state_history` and `state_logs` test the store, which this task does not change; their cut pages and cut reads with `after` are the answers that the new rules allow.
4. **No command is served yet.** No frozen file of `api_stub`, `api_server` or `skeleton`, and no file of the harness in `tests/acceptance/src/`, names `run_list`, `run_log` or one of the two answer types: the stub of 154 does not serve the run commands (154, assumption A4).
5. **No test reads a file that this task edits.** The cases that read files of the repository read the root `Cargo.toml` and `CLAUDE.md` (013, cases 90 and 91) and scan sources for the texts `unsafe_code` and `target_os` (010, case 81); the new comments hold neither text.

So the freeze check of the main session for this task has an empty file list: the branch must change no file under `tests/acceptance/` (statement W5).

## 9. The published schemas

**What `schemars` makes of a comment** (measured, `notes.md`): the `description` of a member is its documentation comment with the `///` and one blank removed from each line, and one line feed where the source has a line break. An empty `///` line would give two line feeds; the new comments have none. Comments of several lines are nothing new: the type `RunLogRequest` and three of its members have one, and their descriptions hold line feeds today.

**What changes, byte for byte.** Four `description` texts, and nothing else of any schema:

| Schema of | Member | Old text | New text |
| --- | --- | --- | --- |
| `RunListRequest` | `after` | 80 bytes, one line | 245 bytes, three lines |
| `RunListResponse` | `next` | 74 bytes, one line | 325 bytes, four lines |
| `RunLogResponse` | `next` | 52 bytes, one line | 166 bytes, two lines |
| `RunLogResponse` | `more` | 90 bytes, one line | 315 bytes, four lines |

Each new text is the new comment of section 3.1 or 4.1 without its `///` prefixes, its lines joined by one line feed. For each of the three types the schema generated from the new comments was compared, as a value, with the schema that main generates: with these descriptions set aside the two are equal, so no other keyword of any member or definition differs. The schema of `RunLogRequest` and of every other type is unchanged, because no comment of theirs changes.

**No file changes.** No schema is stored in the repository: `git ls-files` shows no schema file, only the code that generates schemas and the tests that check them.

**Who could notice.** `CLAUDE.md`, “JSON Schema”, names what Pero publishes: the workflow format and the inputs of API and MCP commands.

- The description of `RunListRequest::after` is in a published schema, the input schema of `run_list`. 013 gives it to the MCP tool of 153 (its section 11), through `CommandInfo::request_schema`. An agent will read the new text there, and that is the purpose (decision D8). No merged code serves the schema yet.
- The descriptions of `RunListResponse::next`, `RunLogResponse::next` and `RunLogResponse::more` are in answer schemas. `CommandInfo::response_schema` can generate them, but no merged code outside tests calls it, and nothing publishes an answer schema. This answers finding 11 of design review 2 of 114: K1 of 013 covers the request schemas only, and the sentence of 114 that calls both comments “descriptions in the published schema” holds for `after` alone.
- A consumer that compares schema texts would see four changed strings. A consumer that validates documents sees no difference: a `description` takes no part in validation.

## 10. The three additions to the rules of 016

Design review 1 of 134 (finding 3) handed three sentences “to the contracts owner”, and the board passed them on “with 021 or the next contracts task”: (a) step 4 of B39 must keep a workflow whose file lies at or below a path that the reload rejected; (b) B40 has no entry for a rejected path that is no workflow file; (c) nothing says how `daemon_reload` answers for a space whose scan failed. No type changes.

**They are not in this task.** The reasons:

1. **Other tasks wait for them.** 151 waits for 021. The reload rules are needed by 155 and 222. A finding on one of the reload sentences would hold up 151 within the three design iterations of this task, and the other way round.
2. **They are not rewordings.** Both halves of 021 let the contract say what the merged store already does. Of the three additions, (c) is a decision that no specification has taken and that the concept does not cover; (a) and (b) change what a reload does and answers, with new expected values in the table of kind B cases of 016 (cases 174 to 204) that 155 and 222 owe.
3. **Each half of 021 can be dropped on the person’s word.** The additions rest on no such assumption. Mixing them in would leave a task of which two thirds may be taken back and one third may not.
4. **Another specification.** They edit `tasks/016-contracts-api-workflows-daemon/spec.md`, the module documentation of the workflow and daemon commands and that table of cases; 021 edits 013 and two files of comments. One pull request that a reviewer reads in one session is the smaller one.

**Proposed task, for the main session:** `023-contracts-reload-faults` (the id 022 is taken by `022-contracts-time-decision`). Part “Contracts”. Scope: in the rules B38 to B41 of 016 and in its kind B cases, (a) step 4 of B39 keeps a workflow whose record’s file lies at or below a path that this reload rejected, as `hides` of 134 decides; (b) B40 gets the `rejected` entry of a path that is no workflow file, with `workflow` and `version` absent; (c) one rule for the answer of `daemon_reload` for a space whose scan failed, alone and among several spaces. No type changes. It depends on 016 and 134, both merged; 155 and 222 should depend on it. One contracts task at a time: after 021, in the order the main session chooses among 019, 022 and 023.

## 11. Ownership, files and dependencies

The task owns the wording of the API contract. It may touch these files and no other:

| File | What |
| --- | --- |
| `crates/pero-contracts/src/api/requests.rs` | The comments of `RunListRequest::after` and `RunListResponse::next` (RL2, RL3) |
| `crates/pero-contracts/src/api/log.rs` | The comments of `RunLogResponse::next` and `RunLogResponse::more` (SL3, SL4) |
| `tasks/013-contracts-api/spec.md` | RL1 to RL4, SL1 to SL4, NT1 and the marks of section 6 |
| `tasks/021-contracts-run-list-next/` | This folder |
| `docs/open-questions.md` | The section `## 021-contracts-run-list-next` only |

Not touched: `crates/pero-contracts/src/api/mod.rs`, every other source file, every `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, everything under `tests/acceptance/`, and the specifications of 016, 112 and 114.

**Dependencies.** None is added, removed or changed. No technical decision of `CLAUDE.md` is touched.

**Split.** None: the diff is two files of comments and one specification. Changes needed elsewhere are separate tasks: `023-contracts-reload-faults` (section 10), which the main session has put on the board, and three points of level P3 for `pero-state` (section 12, the note for `pero-state`).

**Work of the developer.** Copy the new texts of sections 3.1, 4.1 and 5 into their places, add the marks of section 6, run `scripts/check.sh`, and write in `notes.md` what was done. `cargo fmt` does not rewrap comments in this workspace; the lines stay as given, the longest has 94 columns.

## 12. Notes for other tasks

### 151-api-runs

The design of 151 starts after this task. These notes replace, for what 021 changes, the notes that 114 (section 12, items 151.1 and 151.3) and 112 (N1 and N5) wrote “until 021 is merged”.

1. **`run_list`: one call, sent as it is.** With the run list half in force, the answer of the command is `page.answer` of one call of `list_runs`, cut or not. No join and no second call. `page.cut`, `page.unlisted` and `page.foreign` go to the daemon’s log and never to the client (114, item 151.2); log a cut page as something that happens, without flooding.
2. **`run_log` with `after`: one call, sent as it is, after two checks.** With the log half in force, the answer is `LogRead::answer` of one call of `read_log`, cut or not. Before sending it:
   - **The largest number.** When `next`, or the position of an entry of the answer, is the largest number (`u64::MAX`), answer `internal`. No sound log has such a position. It is the mark of the one damaged kind of log that the store does not refuse, a note whose length brings the positions after it to the largest number (112, A8), and design review 1 (finding 2) measured three faces of it: with a small limit, `more` true and a `next` that is not above `after`, call after call; with the default limits, the same lines again in every answer, with `more` false and `next` equal to `after`, so that a follower of a running attempt prints them at every poll; and with a note a little shorter, a `next` equal to the largest number that the store refuses with `NotAPosition` when the client sends it back, which N3 of 112 makes `invalid` for a position that the daemon gave. This check catches each at the first answer that shows it. It belongs on an answer without `after` too: the `next` of a tail is where a follower starts.
   - **Progress.** When `more` is true and `next` is not above `after`, answer `internal`. That is the last sentence of B15 held on the wire, whatever the store returns.

   The store could fail a call whose positions saturate instead, and the first check would then not be needed; that is passed on to `pero-state` below. Log a cut read at `warn` (112, N5.4).
3. **`run_log` without `after`: a cut read is not sent, with one exception.** B14 and B17 exclude it for good. The exception is a cut answer that holds as many entries as the request allows, `LogBudget::of(&request).limit()`: the budget is full by count, no entry before those could be taken, and the answer is the one that B14 and B17 ask for, so 151 may send it as it is (112, A13; design review 1, finding 7, measured it with the limit 1). For every other cut read 151 answers from forward reads, as 112 describes in N5.2: from the position 0 of the attempt that the cut answer names, with the same search, keeping the last entries that one budget of its own takes from the last one backwards; within a bound of its own on the reads of one command, and `internal` beyond it. Answering `internal` for every cut tail is the choice that needs no argument; the design of 151 chooses. If it joins:
   - **The errors of a later call.** `NoStepState`, `NoAttempt` and `NoLog` from a later call are `not_found`: the run or the log was removed in between. Every other error is `internal`, `NotAPosition` included: the position was the store’s and not the client’s, so the answer is never `invalid` (112, design review 2, finding 11).
   - **B19 and several opens.** B19 says that one answer is read from one version of the log file, and a join opens the file more than once. The design of 151 says how it stands to that sentence (112, N5.3): a log only grows or is replaced as a whole, the joined answer is the one that the latest version gives, and `ended` is that of the first call, whose step state was read before every read of the log (B13). The argument that a joined log is not replaced on the way rests on N13 of 112, which 123 has yet to keep.
4. **If the person refuses A2 of 114** (section 3.4), 151 keeps the old B11 itself and joins pages: while a page is cut and the join holds fewer runs than the limit, call again with `after` set to `answer.next` and the limit lowered by the runs already held. A cut page can hold exactly the limit of runs (114, design review 2, finding 10): then one more call, with `after` set to the `next` of that page and the limit 1, only decides `next`. When it returns a run, the run is dropped and `next` is the address of the join’s own last run; when the list ends without one, there is no `next`; and that call can be cut too. All of it within a bound of 151 on the calls of one command, and `internal` beyond it. The one sentence of B11 that then stays (section 3.4) says that a run which cannot be used is no matching run. **If the person refuses A1 of 112** (section 4.4), no read is cut, and of the notes 2 and 3 only the check for the largest number stays: the damaged note of A8 of 112 does not depend on the bound.
5. **The stub.** The clients 152, 153 and 161 must be tested against cut answers, and a healthy seed never gives one. Let a seed of the stub lead to them: an answer of `run_list` with no run and a `next`, one whose `next` is not its last run, and an answer of `run_log` with `after` that has `more` true and no entry. The stub keeps B11 and B15 as reworded. For point 4 of B11 the simplest way is a seed that holds addresses of runs that cannot be used and a small bound of the stub, so that the stub cuts for the cause that the rule names.
6. **Errors.** One unusable run is never an error of `run_list` (B11); a folder that cannot be listed is `internal` (B7; 114, A11).
7. **Runs that start during a walk.** The command keeps nothing between two requests and has nothing to do here: point 5 of B11 is worded so that every page of the store keeps it. What it asks of 151 is in its tests and in the stub. No test and no seed expects a run that starts between two answers of a walk to be absent from the later answers, or to be present in them. Under `PERO_TEST_CLOCK` every run of a test starts in one second unless the test moves the clock, and such a run then follows the cursor whenever its suffix is lower than that of the address at the cursor: in the trials of this design, 1 449 of 3 645 runs that started in the second of the cursor were in a later answer (`notes.md`, “Design 2”). A test that wants a run before every cursor starts it in a later second than every address of the history, as the frozen case 61 of 114 does; for a `pero` process that means moving the clock first.

### 152-cli, 153-mcp, 161-dashboard-pages

- **The run list.** Walk until an answer has no `next`. A view that wants `n` runs asks again while it has fewer and the last answer had a `next`; it never reads a short or an empty answer as the end, and it does not expect that `next` is the last run it was given.
- **Runs that start during a walk.** A walk is not a picture of one moment (B11, point 5). A run that starts while a client pages through the list can come on a later page, and a run that is on no page can exist all the same. No client and no test expects such a run to be absent or present (note 151.7). A view that wants the newest runs asks again without `after`.
- **The log.** While `more` is true, ask again at once with `next`, also after an answer without entries. Wait between two requests only when `more` is false and `ended` is false. A search in a large log can come in several answers.
- **153.** The tool of `run_list` gets the walk rule with the description of `after`. The tool of `run_log` gets no new description: the root comment of `RunLogRequest` says how a log is followed, and `more` is in every answer. Whether a tool also publishes the schema of its answer, with the descriptions of `next` and `more`, is 153’s to decide; the contract needs no change for it.

### `pero-state`

The comment of `LogRead::answer` in `crates/pero-state/src/log_store.rs` says: “It is the answer of the command only when `cut` is `false`.” From the merge of the log half that is too narrow: the answer of a cut read with `after` is the answer of the command too. The specification of 112 already says so (its N5.1, “Once 021 is merged”); only the comment does not. One sentence, P3, for the next task that edits that file (113 or 115). The comment of `RunPage::answer` says nothing of the kind and stays.

Two more, P3, from design review 1 of this task:

- **HO9 of 114** says of a run that is created while a walk is under way that it “has the latest start time, so its address is before the cursor and it is not in the later pages”. That is the sentence that finding 1 showed to be false of the store: a run that starts in the second of the address at the cursor with a lower suffix follows the cursor and is in a later page. Its frozen case 61 starts the run at a later time, so no test changes. For the next task in `crates/pero-state/` that touches the run list: the statement should say what point 5 of B11 says.
- **A note whose length saturates the positions** (112, A8). The store could fail a call whose `LogMap` saturates, as it fails a note that is not at its place (112, FI6). The first check of note 151.2 would then not be needed. Until then 151 has the check.

### 123-wrapper-log-cap and 202-engine-hooks-notify

Nothing changes for either. N13 of 112 (the cap of a log stays at or below the bound of the store) and the note of 114 for 202 (look at `cut` and `unlisted` before taking `runs[0]`) are about the store, which is as it was.

### A later wave

An archive of old runs continues the list behind the folders (114, section 12). The reworded B11 fits it: `next` is an address, the order is total, and “a bound of its own” is the bound of whatever backend answers.

## 13. Assumptions

The task rests on two assumptions that are already with the person. They are named here and not asked again.

- **A2 of 114** (`docs/open-questions.md`, section `114-state-history`): one call of the run list examines at most the limit plus 33 addresses, and beyond that the page is cut. The run list half rests on it; section 3.4 says what is taken back if the person refuses.
- **A1 of 112** (section `112-state-logs`): one call reads at most 64 MiB of a log. The log half rests on it; section 4.4 says what is taken back.

The assumptions of this task are recorded in `docs/open-questions.md`, section `021-contracts-run-list-next`. A1 and A4 are marked there for the person. A4 is a question of its own; A1 is a consequence of the two assumptions above and needs no decision unless the person wants a member that says an answer was cut.

- A1. No member tells a client that an answer was cut, and a client need not know (decision D2). **For the person, with A2 of 114 and A1 of 112:** a client that wants a number of runs for one view may get fewer, or none, and has to ask again; a search in a log above the bound comes in several answers, of which some can be empty.
- A2. The contract names no number of a bound (decision D3). 114 and 112 can change their numbers without a contracts task.
- A3. Progress is written into both rules (decision D5). The store keeps it, but for one damaged kind of log with three faces, for which 151 gets two checks (statement W9; note 151.2).
- A4. B11 says that a run which cannot be used is in no answer and fails none (decision D6). **For the person, a question of its own:** it does not rest on A2 of 114, because the store leaves such a run out with either answer. A run whose run state or run context cannot be read is silently absent from `pero runs`, from the dashboard and from the MCP tool; only the daemon’s log names it. The design goes on with “leave it so”. The two other choices, a member in the answer of `run_list` or another place such as the daemon’s status, are contracts tasks of their own: each adds a member and takes nothing of this task back.
- A5. A backend may shorten an answer only by a cut and may cut only for the named cause (decision D4). This is stricter than the letter of the old B11, which did not say that a page with `next` is full. The merged store keeps it.
- A6. The walk rule stands in the description of `RunListRequest::after`; no comment of `RunLogRequest` changes (decision D8).
- A7. The module documentation is not changed (decision D9).
- A8. The three additions to 016 become `023-contracts-reload-faults` (decision D12). For the main session.
- A9. The form of the marks in 013, and that the new text holds from the merge of 021 (decision D10).
- A10. The note of 013 for 110 and 111 gets the number 1 002 (decision D13).
- A11. A walk is not a picture of one moment (point 5 of B11; section 3.2, point 8). The order of the list is one of addresses, so a run that starts during a walk can follow the cursor and be in a later answer. The contract promises for such a run only that it is in at most one answer, and in none whose `after` its address does not follow; a client concludes neither that a run of its answers was there when the walk began, nor that a run which is in none did not exist. Not for the person: nothing is decided that a user could want otherwise without a change of the run id or of the order, and both are the concept’s and 013’s.
