Verdict: approved

# 158-api-stub-run-log: design review 2

Reviewed at `ce4bec4` (design 2, on top of review 1 at `32a8a1a`; the branch is on main `462ada2`, main is at `a3b1d79`): the whole diff `32a8a1a..ce4bec4` of `spec.md`, `test-cases.md`, `notes.md` and the section `158-api-stub-run-log` of `docs/open-questions.md`, and `notes.md`, “Design 2”. Read beside them again: 015 (L16, the type `LogGap`), 151 (RS9, RS10, RV2, 5.7, its code review 1), 121 (D4, V4), 123 as it stands on main (CD11, CV8), the board line of 159, and `tests/acceptance/tests/dashboard_ui/forward.rs`.

The P2 of review 1 is resolved, and so are its nine P3. No P0, no P1 and no P2 is open. Four new P3 go to the backlog: three about wording and one about what a check claims. None changes an expected value. Every new and every replaced expected answer agrees with my model, with `pero_state::FileStore::read_log` and, where the stub of today can answer, with the stub of today.

## The findings of review 1

| Finding | State | How it was checked |
| --- | --- | --- |
| P2-1, case 54 cannot pass | Resolved | Run on the tree, with the `grep` of the shell and with `/usr/bin/grep`: the search of `Cargo.toml` prints nothing, status 1; the search of `src` prints the one line of `stub/change.rs`, and with the filter nothing; the two controls print 1 and three lines of code. With seeded lines the case fails. Below, “Case 54” |
| P3-1, three clauses without a case | Resolved | `REUSE` in case 31, `REQ` in case 38, a log of `notify_failed.0` in unit case 47. The two seeds are accepted by the stub of today, and the five answers are those of my model and of the store. Below, “The new answers” |
| P3-2, A1 of 112 is closed | Resolved | D6, sections 12 and 13 of `spec.md`, the first paragraph and A6 of the section in `docs/open-questions.md`, and `notes.md` say that the person closed it on 2026-12-30 and that A6 waits for nothing |
| P3-3, the notes on the writer | Resolved | The times of `g3` and `g4` against 123, CD11; `HELD1`, `HELD2` and `e5` after `e4` against 121, D4 and V4; the cut against 123, CV8. Each sentence agrees with the specification that it names. No fixture changed |
| P3-4, the list that ends LS5 | Resolved, and taken further | Below, “The ruling on LS5” |
| P3-5, “invalid naming `v`” | Resolved | Case 10: 5 lies inside `e1` (0 to 44). Case 34: a log with no entry has the one position 0. Case 41: 5 lies inside `s1` (0 to 40). Each is `invalid` by my model and by the store. I then held every value of the file that a case looks for in a message against the five messages of 5.6 and the message of 151, 5.5: each stands once. One wording point, P3-1 below |
| P3-6, the rule leaves out case 13 | Resolved | The rule names case 13 as its second exception |
| P3-7, the backlog of 151 | Resolved | Finding 1: case 5, point 7 has the call with both faults, and the stub of today answers it `NoSpace` with `ghost` and changes nothing. Finding 2 is passed to 159. Below, “The owner of finding 2” |
| P3-8, the estimate | Resolved | D17 and section 11 say 4 500 to 5 000 lines. My ruling stays: no split. One number is off, P3-2 below |
| P3-9, a fourth frozen target | Resolved | `grep -rl "pero_api::stub\|stub::" tests/acceptance` names files of four folders, on this branch and at `a3b1d79`; of `dashboard_ui` only `forward.rs`, whose case 30 builds `Seed::new().user(current_uid(), "me").administrator("me")` and asks for `daemon_status`, `workflow_list` and `run_list`. Main changes no file of `crates/pero-api` since `462ada2`. Case 61 runs `--test dashboard_ui` |

## New findings

### P3

**P3-1. The clause that explains the new rule of FS3 is narrower than the rule and than the cases.** `spec.md`, FS3; `test-cases.md`, “Conventions”, the entry on “naming `v`”. The rule is right: a value is named only when “its text stands nowhere else in the message”. The clause after it says that a position “has digits that are neither in the run id of the request nor its attempt number”. Read by its letter that holds for 5, 44 and 7 only: 46, 96, 213, 215, 132, 175, 245, 87, 100, 16384 and 18446744073709551615 each share a digit with the run id or with the attempt number, and each still stands once in its message. The loose wording is that of my finding P3-5 of review 1. Say “whose text is no part of the run id of the request and is not its attempt number”. No case changes, and case 58 already asks for the rule and not for the clause.

**P3-2. D17 counts 39 acceptance cases for 151; there are 40.** `spec.md`, D17 (“where 151 needed 5 007 lines for 39 cases”); `tasks/151-api-runs/test-cases.md`, line 13 (“40 A”), and the 40 tests of `api_stub_runs`. The estimate and the ruling do not move.

**P3-3. Case 54 says more than it holds alone.** `test-cases.md`, case 54 (“without the dependency no code of the crate can name `pero_state`”; “A build that calls the state store fails both searches”); `spec.md`, LG7 and D13. A dependency that is renamed in the root `Cargo.toml` (`store = { package = "pero-state", … }` under `[workspace.dependencies]`, `store = { workspace = true }` in the crate, `use store::…` in the code) has neither text in `crates/pero-api/Cargo.toml` or in `src`, and passes both searches. Case 53 catches it, because the root `Cargo.toml`, `Cargo.lock` and `crates/pero-api/Cargo.toml` must not change; so the two cases together hold LG7, and case 54 should say that it rests on case 53. A search that needs no second case and passes today: `cargo tree -p pero-api -e normal,build,dev --prefix none | grep -c "^pero-state"` prints `0`.

**P3-4. One reason for passing finding 2 of 151 to 159 says too much.** `spec.md`, section 12, the note for the main session and the note for 159 (“`ended_at` of a run and the status of a step, which … the commands of 159 write”). By its board line 159 records “what the daemon records on accepting each, nothing after”: `run_cancel` and `run_resume` add a request and end no run, and no command of 159 sets the status of a step from an attempt. Of the three builders only `rerun` is clearly written by a command of 159. The owner is right all the same, for the two other reasons (below); the sentence can say that 159 is the next task that states runs through these builders.

## What the main session asked

### Case 54

The case passes on the tree, and it fails for a build that calls the state store. In a scratch copy of `stub/list.rs` and of the manifest (`target/dr2-158/seeded/`, not in the source tree) I added thirteen lines. The filter keeps, and so the check fails for: `use pero_state::LogStore;`; a line of code with a `//` comment at its end; `use ::pero_state as store;`; and two lines with a `/* … */` comment, which fail on the safe side. It takes out an indented `//` comment, one after a tab, a `///` line, a `//!` line and a line of a doc test. The search of the manifest finds `store = { package = "pero-state", … }`, so a renamed dependency of the crate itself fails too. `/usr/bin/grep` (BSD) gives the same output as the `grep` of the shell.

Can a build that calls the state store still pass? Not cases 53 and 54 together:

- A new dependency of any name in the crate’s manifest has the text `pero-state` there, in every section, and fails the first search.
- A dependency renamed in the root manifest passes case 54 and fails case 53 (P3-3 above). I did not run this one, because it needs a change of a tracked file; it follows from the two commands.
- No crate that `pero-api` depends on leads to `pero-state`: `cargo tree -p pero-api -e normal,build,dev` names `pero-access`, `pero-contracts`, `pero-platform` and `pero-workflow` and no `pero-state`, and case 53 lets none of them change.
- The filter is blind in one made-up place: a line that starts with `//` and closes a block comment that the line before opened (`// */ use pero_state::…`). It needs the dependency, so the points above catch it.

### The new answers

No prototype was built by the designer for design 2. Mine (`target/dr2-158/proto/`, the model of review 1 with the changes of this round) gives:

- Case 5, point 7: `set_run` of a run in the space `ghost` with the copy `UNREAD`, on the stub of today, is `Err(SeedError::NoSpace)` with `ghost`, and the snapshot is as before. `Stub::new` with the same run is `NoSpace` too.
- Case 31 with `REUSE`: the seed without its logs is accepted by the stub of today, and `run_show` is 200 for `RO` and for `RR`. `fetch` of `RO` has one attempt that has ended, so the tail is all of `E1` (0, 45, 97; next 131), ended. `fetch` of `RR` has the status `reused`, `reused_from` naming `RO` and no attempt, so both requests are `not_found` for the attempt (LR3; 112, N7). Three answers, as the file says.
- Case 38 with `REQ`: the seed without its log is accepted, `run_show` is 200, the run is `running` with the one cancel request of `carol`. The tail is all of `E2` (next 214, no more), and `attempt 1, after 97, limit 2` is `[e3@97, e4@131]`, next 176, more. Two answers, as the file says, the same as in cases 8 and 11.
- Cases 10, 34 and 41: `after 5` is `invalid` in each, by the model with the window, by the model without it and by the store.
- Unit case 47: `YL` with the `notify` block parses (317 bytes), the stub of today accepts a run with a state for `notify_failed.0`, and the store reads a log under that key. `A.e1.gap(X, 1, 2).e4` has the positions 0, 45 and 46, as the case says.

### The ruling on LS5

The designer moved two of the four items of the list under the promise of 5.8: a line whose time is earlier than the time of the line before it, and an entry earlier than the start of its attempt. That is right.

- 015, L16 says “The times in a file are not sorted, and nothing here sorts them”. The wrapper stamps an entry from the wall clock, and the daemon stamps the start of the attempt from the same clock in another process. A clock that steps back gives both logs, so each is a log of a wrapper that keeps 015, and a stub that refused it would refuse what a daemon serves.
- It does not change what 303 may refuse. The promise of 5.8 binds a later task that changes the stub; 303 is the daemon over the store of 112, and that reader compares no time. Measured: `FileStore::read_log` returns `A.e3.e1`, a line one second before the start of its attempt, and a log with both and with a note whose time goes back, entry for entry as the model, over 208 reads together with the logs below. Design 1 could be read as a leave for a later task of the stub to refuse logs that the daemon answers; design 2 takes that reading away, and takes nothing from 303.
- The two kinds that stay in the list are right too: `lines` of a note counts entries (015, the type `LogGap`), and an entry has at least 30 bytes, so no writer that keeps 015 writes fewer than 30 bytes a line; and an entry with `continued` has a first part of its stream before it unless the middle was dropped. The store reads both kinds today, so a later task of the stub that refuses them is stricter than the daemon only for logs that no writer produces.
- `EDGE` stays under the promise though no writer produces it either (more than 16 414 bytes for one entry); LS5 now says so. Frozen cases 4, 6 and 15 give it to a stub, so it has to stay.

The promise for times that go back is held by unit case 47 alone, because the logs of the acceptance cases keep a steady clock. That is enough: no frozen case rests on it.

### The owner of finding 2 of code review 1 of 151

159 is the right owner. The finding is closed by a change of unit case 44 of 151 in `crates/pero-api/src/tests/stub_runs.rs`. This task lists that file as untouched (section 10; case 53) and adds nothing to `rerun`, to `ended_at` of a run or to the status of a step. 159 is the next task of `pero-api` that states runs, its design has not started (the board has it as waiting), and its command `run_rerun` gives `run_attempt` a meaning that the fault `b-rerun-attempt-min-2` hides. A task of its own for one unit test would wait in the same queue of `pero-api`.

For the board line of 159: “From code review 1 of 151, finding 2: unit case 44 of 151 (`crates/pero-api/src/tests/stub_runs.rs`) reads the members that it stated from the JSON of the answer (a `run_attempt` below 2 after `rerun`; the status `running` beside `ended_at`; the status of a step beside an attempt with an exit code other than 0), so that the faults `b-rerun-attempt-min-2`, `b-ended-sets-status` and `b-step-status-derived` fail a test. The design of 159 lists `stub_runs.rs` among the files that it changes.”

### Nothing else moved

The diff of `test-cases.md` has 17 hunks: the head line; three rules of “What an acceptance case may check” and of “Safety and waiting” (the list of LS5, case 13, the secret); the convention on “naming `v`”; the paragraph on the logs; the seeds `REUSE` and `REQ`; case 5, point 7; cases 10, 31, 34 (two rows), 38 and 41; cases 47, 54, 58 and 61; and the row LR4 of the table of statements. No entry, no log, no position and no other seed changed, and no other expected answer. The file has 61 cases: 42 A, 9 U, 5 C, 4 R, 1 I, counted from their heads. The diff of `spec.md` changes no signature, no message and no statement but FS3 and LS5; `docs/open-questions.md` changes the first paragraph, A4 and A6, in wording only.

## What I ran

All under `target/dr2-158/` in this worktree; the outputs are in `target/dr2-158/out/`.

- Case 54 on the tree, with the seeded copy, and again with `/usr/bin/grep` (`case54.txt`, `case54-seeded.txt`, `case54-bsdgrep.txt`); `cargo tree` for `pero-api`.
- The prototype (`run-1.txt`): 0 failures. 226 expected answers of cases 7 to 41 against my model with the slack 2, the model without the window and `FileStore::read_log`: the 223 of review 1 with the four replaced positions, and three new rows for `REUSE` and `REQ`. The logs of unit case 47 and of the list of LS5 through step 8, the model and the store, 208 reads. The seeds of the test cases through the stub of today, with `REUSE`, `REQ`, the call of case 5, point 7 and the run with `notify_failed.0` added. Everything of review 1 again: the tables, the faults of cases 4 and 5, the JSON texts, cases 22 to 25 for six slacks, unit case 49, the walks, the sizes, the request bodies, and the sweep of 1 186 320 reads.
- The searches of section 10 on this branch and at `a3b1d79` (`section10.txt`).

## What I did not run

- Nothing on Linux; this is a macOS run.
- `run_log` of the stub does not exist yet, so the answers of `REUSE` and `REQ` are those of my model and of the store over the same entries; the stub of today only accepted the seeds and answered `run_show`.
- The renamed workspace dependency of P3-3: it needs a change of a tracked file.
- `scripts/check.sh` and the acceptance targets: no code changed in design 2.

## For the main session

- The clause for the board line of 159 is above.
- `spec.md` and `test-cases.md` now cite 123 (CD11, CV8, CF5, CF7, CF11, CF12). The branch is on `462ada2`, where `tasks/123-wrapper-log-cap/` is not in the tree; the references resolve on main. No case depends on them, so the acceptance test author needs nothing of 123.
- The four P3 above and nothing else are for the backlog. None changes an expected value.

## Leftovers

No tracked file was changed; this file is the only one added. Nothing was deleted with `rm`. The build output of the prototype (648 MiB) was cleared with `cargo clean`. The temporary folders of the prototype were made under `target/dr2-158/tmp/` and removed by the prototype itself; the folder is empty. Nothing was written outside the worktree. What is left, all ignored by git:

- `target/dr2-158/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/expect.rs`.
- `target/dr2-158/seeded/`: the scratch copy of `Cargo.toml` and of `src/stub/list.rs` with the seeded lines.
- `target/dr2-158/out/`: the diff of design 2, the outputs named above, `build-1.txt` and `clean.txt`.
- `target/dr2-158/tmp/`: empty.
- `target/dr1-158/`, of review 1, as it was.

`target/design1-158/` and `target/design2-158/` were not touched.
