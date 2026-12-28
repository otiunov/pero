# Notes: 013-contracts-api

## Design, iteration 1

- The task is split: see “Split” in section 11 of `spec.md`. This task keeps the frame of the API and the run group. The workflow and the daemon groups are proposed as `016-contracts-api-workflows-daemon`, and that section lists the changes the board needs.
- The developer of this task changes two files outside the crate, exactly as section 3 of `spec.md` says: the root `Cargo.toml` (the feature `float_roundtrip` of `serde_json`) and two sentences in “Technical decisions” of `CLAUDE.md`. The designer changed neither file.
- Every value that `spec.md` and `test-cases.md` state was checked against a throwaway implementation of the whole interface, built against the contracts crate of this branch, on the pinned toolchain and without the network.
- The branch starts from main at b67fbc8. Main is now at d9aaac2, with 014 merged. That merge changes no line this design reads or changes: in the root `Cargo.toml` it adds the lines of `libc` and `pero-platform`, in `CLAUDE.md` one row of the crate table, in `tests/acceptance/Cargo.toml` three dependencies, and in `docs/open-questions.md` a section between those of 002 and 015. The section this task adds to `docs/open-questions.md` is at the end of the file; checked on scratch copies with `git merge-file`, the two changes merge without a conflict.
- The work was paused once on request of the person and then resumed; commit f6f03f4 is the state at the pause.

## Leftovers

- `target/design-013/` in this worktree: the sources of the prototype, about 140 KB (`Cargo.toml`, `Cargo.lock`, `src/`, `tests/`). Iteration 2 changed `src/lib.rs`, `Cargo.toml` and `Cargo.lock` there and added `tests/iter2.rs`. Its build output was cleared with `cargo clean` after each iteration. The folder lies inside the ignored `target/` folder and is kept for the design review; `cargo clean` at the root of the worktree removes it.
- `target/review-013/` in this worktree: the probes of design review 1, which build on the prototype by path. Iteration 2 did not touch them.
- `/private/tmp/claude-502/s/192299795534/scratchpad/`: scratch files of the design session in the system temp directory (`spec-part1.md`, `spec-part2.md`, `proto-out.txt`, `proto-out2.txt`, `dump/`, `merge-check/`). Only `rm` can delete them, so they stay in place.

## Design, iteration 2

After `design-review-1.md`: changes requested, with one P2 and seventeen P3 findings. The P2 is closed. Of the P3 findings, sixteen were taken, each as a change of wording or a note, and one is left. No decision that the review confirmed was reopened: the split into 013 and 016, the dependency changes, the engine-side access check, `not_found` for a hidden space, the log limits and `float_roundtrip` are as they were.

| Finding | Level | What was done |
| --- | --- | --- |
| 1. The sentence for “Contracts” in `CLAUDE.md` | P2 | Changed. Section 3: the insertion is now a passage of eight sentences that speaks of fields and their types and not of kinds of documents. It names two forms of a list, a set or a map, the optional and the required one, says what missing, empty and `null` give in each, says which form is for what, names `steps` of a workflow as a required list, and says that a type keeps its forms wherever it is used. Section 3 also holds the table of every member it was checked against. The third form is gone: `active` of `RunListRequest` is an `Option<bool>` (section 5.8), with the new function `active_only()`. Changed with it: D18, the “Derives” list, R7, Q1 to Q3, Q6, K4, B9, `Ex7` (wording only, the text is the same), A15 here and in `docs/open-questions.md`, X4, X5, and cases 58, 63, 80, 83 and 93 |
| 2. “A number is kept as it was written” | P3 | Changed: Q4 says what is kept, the value and the difference between a whole number and one with a fraction, and what is not, the spelling. Case 59 has an eleventh body for it |
| 3. The exact messages of P4 and P5 | P3 | Changed: P4 says that the message is what `ApiError::new` makes of the text, with the target that is cut; P5 says why its text is never cut. Cases 6 and 7 each have one more input |
| 4. No general rule for a command whose `space()` is `None` | P3 | Notes only: the comment of `Command::LEVEL` (section 5.2), the note for 140 (the access crate also gives the spaces of an identity) and the note for 016, which writes the rule |
| 5. Nothing keeps one implementation of `Handle<C>` from leaving out the check | P3 | Notes only: one clause in D7; the notes for 020 (what the backend of the skeleton does before 140 exists), 150 (a test that every entry of `COMMANDS` has an arm) and 300 (one guard, and the walk over `COMMANDS`); the rows of S1 to S6 and of B1 to B3 in the coverage table |
| 6. `ApiError` departs from the letter of the “Errors” decision | P3 | Changed: one clause in A3, here and in `docs/open-questions.md`, so that the person sees it. No sentence is added to “Errors” in `CLAUDE.md`; that is for the person to ask for |
| 7. C4 freezes the number of run commands | P3 | Changed: C4 and case 11 keep only “the first seven entries are these, in this order” |
| 8. The run views share the member types of the state documents | P3 | Changed: A8 says so, as a choice made knowingly, here and in `docs/open-questions.md` |
| 9. No rule for a log that cannot be read | P3 | Changed: B13 says that a header that cannot be read is `internal`, by B7; B19 says that it is a promise about the lines that decode; the note for 112 passes on the rest. What a damaged line gives stays with 112, where 015 put it |
| 10. B6 cannot hold for `internal` | P3 | Changed: B6 excludes `internal` and says what a client does after it |
| 11. Rules of section 7 that are not recorded as assumptions | P3 | Changed: the new assumptions A20 (the order of the checks), A21 (a second cancel) and A22 (the attempt of a log request, and a missing log file), in section 12 and in `docs/open-questions.md`, with references in B5, B12, B13 and the row of `run_cancel`. No rule changed |
| 12. A client and a daemon of different builds | P3 | Notes only: for 152 and for 016 |
| 13. The names `Command` and `Handle` | P3 | Left, and the names are kept. A crate that also uses `std::process::Command`, `tokio::process::Command` or `clap::Command` refers to the trait by its path, `api::Command`; the crates that implement or call it (the server, the access check, the assembly) seldom name the others. Backlog, if a later task finds the clash costly: a rename is a contracts task |
| 14. What one page of the run list costs | P3 | Note only: for 110 and 111 |
| 15. Three small wordings | P3 | Changed: B2 (the message is true of a hidden space and of a missing one; also A3, D6 as it was, and the note for 140), B17 (the tail with a search stops when the budget is full) and Q5 (`attempt` reads 0, as 012 does, and B12 answers it) |
| 16. Tasks that will keep rules of 016 and do not depend on it | P3 | Note only: for 016, which names 111, 131 and 132 |
| 17. Two notes of the second design review of 015 | P3 | Notes only: the three tests in the note for 112, and a new note for 151 to 153 about bytes that the mask holds back |
| 18. The edit of `CLAUDE.md` is made by a developer session | P3 | Changed: one paragraph at the start of section 3. For the main session: name the two insertions of section 3 to the person when the task is published |

Numbers. No statement, case or assumption changed its number, and no case was added or removed. New: the assumptions A20, A21 and A22. Changed in the interface: `RunListRequest::active` is an `Option<bool>` and no longer a `bool`; `RunListRequest::active_only()` is new. Cases changed: 6, 7, 11, 58, 59, 63, 80, 83 and 93; the coverage rows of E3, S1 to S6, B1 to B3 and B12 to B20.

How the new values were checked. The prototype in `target/design-013/` has the changed `active`, and `tests/iter2.rs` there has eight tests; with the 22 of iteration 1 all 30 pass, offline and with a time limit. They show:

- For every struct with a `serde` form of 011, 012, 015 and of this specification, 42 types: each member read missing, as `null` and, for a list, a set or a map, empty, and written back. Every member has one of four forms: required; an `Option`; a list or a map in the optional form; one in the required form. The members are those of the table in section 3: 11 in the optional form and 7 in the required form in the merged types, and 40 `Option` members, which is every member with a `serde` default in the crate.
- In YAML, with `serde-saphyr`: `null` for `description`, `schedule` and `notify` reads as absent; `null` for `vars`, `params`, `on_success` and `always` is an error; a workflow without `steps` and one with `steps:` and nothing after it are errors; `steps: []` reads and is written as `"steps":[]`.
- A type of its own that holds `ParamDef` in a map, as an answer of 016 will: `choices` stays left out inside it.
- `active`: `{}`, `{"active":null}`, `{"active":false}` and `{"active":true}` read and are written as cases 58 and 63 say; the schema has `"type": ["boolean","null"]` with a description; the values of case 80 are valid or not as it says.
- Numbers: `1e3`, `1.50` and `-0` are written back as `1000.0`, `1.5` and `-0.0`, and `18446744073709551616` as `1.8446744073709552e+19`.
- `route`: the text for `/v1/` and 200 characters U+10FFFF has 630 characters and the message 512, ending with `\u{`; the message for a method of 40 such characters has 213.

Seen on the way, not changed. Section 5.3 of the 011 specification says that every `Vec<_>` field carries `default` and `skip_serializing_if`, while its statements R4 and S2 and the code make `steps` a required list, which the code writes also when it is empty. The passage for `CLAUDE.md` names `steps`, so nothing depends on that sentence; it is a wording matter for the backlog of 011.

For the main session. The board needs nothing new from this iteration: the row of 016 and the dependency changes of iteration 1 are already there. The notes of section 11 that are new or longer are those for 020, 140, 150, 152, 151 to 153, 110 and 111, 112, 300 and 016.

No new leftover: nothing was written outside `target/design-013/` and the files of the task.
