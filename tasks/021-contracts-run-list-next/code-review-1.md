Verdict: approved

# 021-contracts-run-list-next: code review 1

Reviewed at f589e90 (development 1; the edits are commit 8ecda80), against main 5fd30e1, which is an ancestor of the head: the local diff `git diff main...HEAD` in full, the two source files and the changed places of `tasks/013-contracts-api/spec.md`, against `spec.md`, `test-cases.md`, `notes.md`, `design-review-1.md` and `design-review-2.md` of this task, `CLAUDE.md`, the statements of the specifications of 114 and 112 that the cases name, and the merged code of `crates/pero-state/` that builds a page and the answer of a read.

No finding of level P0, P1 or P2. Three of level P3, of which two are carried over from design review 2; none is a fault of the development step. What the developer reports was measured again with scripts and a probe of my own, and it holds.

## Findings

1. **P3, carried over (design review 2, finding 11).** `tasks/021-contracts-run-list-next/test-cases.md`, line 46, case 9. Specification, section 5 (NT1) and statement W1. The case still quotes the parenthesis of NT1 of iteration 1, “(114, assumption A12; the number is of 021)”. In 013 that text stands 0 times and the parenthesis of section 5 once, so the development followed section 5, as design review 2 ruled. To correct with the next touch of `test-cases.md`.
2. **P3, carried over (design review 2, finding 12).** `tasks/021-contracts-run-list-next/spec.md`, line 55, decision D10. `CLAUDE.md`, “Main session and the board”. The row still quotes the board line for words that the board does not hold. The decision itself is carried out as written.
3. **P3, new, for the backlog.** `docs/open-questions.md`, line 151, section `013-contracts-api`, assumption A7. Specification, section 3.1 (RL4) and section 11. The entry still says “and names the run to continue after”, the clause that RL4 replaces in the row D13 of 013; the specification allows this task only its own section of that file, and the search of case 31 covers `crates` and 013 alone, so nothing shows it. No change is asked of this task: the section of 021 in the same file says what changed. For the next contracts task that touches the section of 013, or to leave as the record of the assumption as it was taken.

Seen and no finding:

- `scripts/check.sh` compiled nothing anew: the build output of development 1 is of the same tree, so the linter and the build ended in 0.2 s. Every test ran. To have a compile of my own, I built, tested and linted `pero-contracts` in build folders under `target/cr1-021/` (point 7).
- `docs/open-questions.md` has no empty line between the last entry of the section of 021 and the heading `## 102-workflow-cron`. Thirteen headings of that file on main stand the same way, and the difference to main is 16 added lines and nothing else.

## The seven points

**1. Every prescribed text, character for character.** Yes, each. `target/cr1-021/verify_texts.py` (written for this review, 164 checks, output `verify_texts.out`) takes the 22 fenced texts out of the specification and compares bytes, with the files of main read through `git show`.

- Each of the nine old texts stands once in its file on main and 0 times on the head; each of the nine new texts stands once on the head and 0 times on main. The four comments are found once in 013 and once in the source. The pointer line and the two paragraphs stand once, each as a whole line.
- The stronger form: 013 of main with the nine replacements, the pointer line and the two paragraphs put in by the script **is byte for byte 013 of the head**; `requests.rs` and `log.rs` of main with two replacements each are byte for byte those of the head. So no line of 013 or of the source differs that the specification does not prescribe.
- The places. The pointer line is line 5, between the “Design pass” line and `## 1. Scope`, with an empty line on each side. RL4 is in the row D13 of section 2 (line 69). RL2 (lines 609 to 611) and RL3 (628 to 631) are in the `rust` block of section 5.8, each directly above its member; SL3 (703, 704) and SL4 (706 to 709) in the block of section 5.9. The two paragraphs (lines 648 and 746) follow the sentences that section 6 names. RL1 is lines 934 to 939 of section 7, the head and five points indented by two spaces, after B10; SL1 is line 946 between B14 and B16, SL2 line 948 between B16 and B18. NT1 is in the note for 110 and 111 (line 1288). In the source: lines 192 to 194 and 242 to 245 of `requests.rs`, each directly above the `#[serde(…)]` attribute of its member; lines 109, 110 and 112 to 115 of `log.rs`, directly above `pub next` and `pub more`.
- Characters. The four comments are ASCII, at most 94 columns. The other new texts hold nothing above ASCII but the curly quotation marks of the specification; “1 002” is written with a plain blank, as “1 000” was. No carriage return, no tab, no blank at the end of a line; `git diff --check` is silent.
- The B11 of section 3.4, which is for a dropped half only, is not in 013.

**2. The source: only documentation comments changed.** Yes, by four proofs.

- The byte comparison of point 1.
- With every line that starts with `//` removed, `requests.rs` (221 lines left) and `log.rs` (158) are the same on main and on the head; the `//!` lines are the same.
- The token stream. A probe (`target/cr1-021/probe-src/main.rs`, built against the crate of main and against the crate of the worktree) reads all 40 source files of `pero-contracts` with `proc-macro2` 1.0.113, which turns a documentation comment into a `#[doc = "…"]` attribute. With those attributes taken out, the 63 067 tokens of the crate are the same before and after. The crate has 932 runs of documentation attributes, at the same places in both; four differ, two in `src/api/requests.rs` and two in `src/api/log.rs`: 4 lines before, 13 after.
- The tests of the crate, compiled afresh on each side: 161 unit tests with the same names, all passed, and no doc test, before and after (`test-names-*.txt`, `test-results-*.txt`, both pairs without a difference).

Do the comments describe what the merged stores do and what the rules say? Yes. `examine` in `crates/pero-state/src/file/history.rs` (from line 334 on) ends a page in three ways: full, with `next` the last run; cut, with `next` the last address examined, whatever it gave; and the end, without `next`. That is the comment of `RunListResponse::next` sentence by sentence, and points 1 to 3 of B11. `crates/pero-state/src/file/logs.rs` gives a read with `after` three ends (lines 492 to 517): the refused entry with `more` true, the end of the log with `more` false, and the bound with `more` true and `next` after the last whole line; without `after`, `next` is the end of the log and `more` is false (lines 435 to 454). That is the two comments of `RunLogResponse` and B14, B15. The comment of `ended`, the comments of `RunLogRequest` and the paragraph “The run commands” of the module documentation stay true beside them. The comment of `LogRead::answer` in `crates/pero-state/src/log_store.rs` (line 16) becomes too narrow with the merge; section 12 of the specification already passes it on to `pero-state`.

Rendering and form. `cargo doc -p pero-contracts --no-deps --locked` with `RUSTDOCFLAGS="-D warnings"` documented the crate anew and ended with 0 and no warning. In the generated pages the four texts stand whole, with 5, 3, 2 and 4 code spans and no link. They are whole sentences that end with a full stop, in comments of several lines like their neighbours (`RunLogRequest`, `ended`), and no line is longer than the 98 columns of the line that was replaced.

**3. The wire and the schemas.** Exactly four descriptions, and nothing else.

- The probe wrote 50 schemas on each side: the request and the answer of the 19 commands of `COMMANDS`, 11 types through `schema_for!`, and the workflow format. `target/cr1-021/compare_probe.py` (58 checks, `compare_probe.out`): 44 files are byte for byte the same. Six differ: the request and the answer of `run_list` and the answer of `run_log`, each once as a command and once as a type. Of the 38 command schemas that is 35 equal and three that differ, as the developer reports.
- They differ at `properties/after/description` (`RunListRequest`), `properties/next/description` (`RunListResponse`), and `properties/next/description` and `properties/more/description` (`RunLogResponse`), and at no other path. With those descriptions set aside the schemas are equal as values.
- The texts: 80 bytes and one line to 245 bytes and three lines; 74 to 325 and four; 52 to 166 and two; 90 to 315 and four. Each old description is the old comment and each new one the new comment of the specification without its `///` prefixes, the lines joined by one line feed. These are the numbers of section 9.
- Published by merged code: one schema, the workflow format, which `workflow_schema_response` of `crates/pero-api/src/server/commands.rs` serves for the stub and for the backend of the binary. It is byte for byte the same and names none of the changed types. No merged code outside tests calls `request_schema` or `response_schema`: 8 lines under `crates/`, four in `command.rs` and four in the two unit test files beside it. So none of the four descriptions is handed out today. `RunListRequest.after` is the only one in a schema of the kind that `CLAUDE.md` calls published, the input of a command; 153 will be the first to hand it out.
- No test compares a description. The ten lines under `tests/acceptance/` that take one ask for a text that is not empty, or that a workflow member has none. The unit tests of `src/api/` compare a schema with `schema_for!` of the same build. No schema is stored: `git ls-files` shows six Rust files with “schema” in their name and four JSON files, none of them a schema.
- Sample values: 13 texts read and written again by both builds, the examples `Ex6`, `Ex7`, `Ex8`, `Ex9` and `Ex10` of 013, and with them a request with `active` false, a page with no run and a `next`, a page whose `next` is not its last run, a read with `more` true and no entry, and an answer with the largest numbers. Each is written exactly as it was read, and `wire.txt` is byte for byte the same before and after.

**4. The cases.** The kind R cases 1 to 27 and 36 hold; case 34 does not apply, because no half was dropped. The kind C cases give what they expect. Both tables are below.

**5. The marks in 013.** A reader of 013 cannot take an old text for current: none of the nine old texts is left in the file, the pointer line at its head names every changed statement and the specification that holds both texts, each changed rule and the row D13 end with a parenthesis that says what is of 021, and one paragraph under each code block names the comments.

Each half comes out alone. `target/cr1-021/dropped_half.py` (91 checks, `dropped_half.out`) takes each half back on copies under `target/cr1-021/dropped/`, by the lists of sections 3.4 and 4.4, and gives the values of the table “A dropped half”:

| | Both halves | Without the run list half | Without the log half |
| --- | --- | --- | --- |
| Changed places of 013 against main | 12 (12 hunks with `-U0`, 9 with the default context; 29 added, 9 removed lines) | 8 (14 added, 6 removed) | 7 (19 added, 5 removed) |
| `requests.rs` against main | 7 added, 2 removed | byte for byte main | 7 added, 2 removed |
| `log.rs` against main | 6 added, 2 removed | 6 added, 2 removed | byte for byte main |
| The pointer line | As section 6 | “For the run list: the last sentence of B11.”, “sections 3.4, 4 and 5” | No sentence for the step log, “sections 3 and 5” |
| The paragraphs under the blocks | 5.8 and 5.9 | 5.9 only | 5.8 only |

Every text to take back stands exactly once. Every line that a take-back removes is a line of its own half, the pointer line or an empty line, and the new texts of the other half and of NT1 still stand once afterwards, untouched. Without the run list half, B11 is the two sentences of main with the one sentence of section 3.4 and its mark behind them. The two take-backs can be made in either order with the same result; with both made, 013 differs from main in three places (the pointer line, the one sentence of B11 and the note) and the source is that of main.

**6. Nothing else moved.** `git diff --name-only main...HEAD` names nine files: the two source files, `docs/open-questions.md`, `tasks/013-contracts-api/spec.md` and five files of the task folder. No file under `tests/`, no manifest, no lock file, no other crate, no other specification, no file of `.github/`, `scripts/` or `.claude/`, no mode change. `docs/open-questions.md` of the head without its lines 632 to 647, the section of 021, is main. The development step itself changed the two source files, 013 and `notes.md` (8ecda80 and f589e90); its commit messages are one imperative line, one with a body, without a co-author line.

**7. What was run.** All in the task worktree, each with a time limit, none ended by it; the output is under `target/cr1-021/`.

| Command | Result |
| --- | --- |
| `scripts/check.sh`, once (`check-1.out`) | Exit code 0, “all checks passed”, 28 seconds. 2 602 tests passed in 59 test results, none failed, none ignored; the developer’s run had the same numbers |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.out`) | Exit code 0, no warning; nothing was compiled anew |
| The same for `-p pero-contracts`, for Linux and for the host, in a build folder of its own (`clippy-linux-fresh.out`, `clippy-host-fresh.out`) | Exit code 0 twice, no warning; the crate was checked anew both times |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-contracts --no-deps --locked` (`doc.out`) | Exit code 0, no warning; the crate was documented anew |
| `cargo test -p pero-contracts`, on the crate of main and on the crate of the worktree, each in a build folder of its own | 161 passed, 0 failed, 0 ignored, and 0 doc tests, on both sides |
| `cargo fmt --all -- --check` | Exit code 0 |
| The probe, built offline twice and run twice | Exit code 0 four times; 50 schemas, 13 samples, 40 source files, 63 067 tokens and 932 documentation runs on each side |
| `verify_texts.py`, `compare_probe.py`, `dropped_half.py` | 164, 58 and 91 checks, none failed |
| The seven searches of section 8 (`searches.out`) | 1: no old text in any file; “The position to send as” is found in `log.rs` alone, where the new comment begins with those words. 2: 10 lines. 3: 36 lines, read one by one. 4: none. 5: 6 paths. 6: 4 lines. 7: 8 lines. As the acceptance step found, but for the first, which is as `notes.md` foretold |

The lock files of the probes are copies of the workspace’s, cut down by Cargo: `schemars` 1.2.3, `serde` 1.0.230, `serde_json` 1.0.157, as in the workspace.

## The kind R cases

| # | Result | By what |
| --- | --- | --- |
| 1 | Holds | The new RL1 once in section 7, byte for byte: the head with its mark and five points indented by two spaces. “one more matching run follows” is found nowhere |
| 2 | Holds | The clause of RL4 once in the row D13; the rest of the row is main, by the byte comparison of point 1 |
| 3 | Holds | Three lines of RL2 and four of RL3 in the block of section 5.8, each indented by four spaces; nothing else of the block differs |
| 4 | Holds | `requests.rs` is main with the two comments; each stands directly above the `#[serde(…)]` attribute of its member |
| 5 | Holds | The new SL1 once; its first sentence is that of main; it ends with its mark |
| 6 | Holds | The new SL2 once; the second and the third sentence stand in the old and in the new text, word for word |
| 7 | Holds | Two lines of SL3 and four of SL4 in the block of section 5.9; the comment of `ended` and those of `RunLogRequest` are main |
| 8 | Holds | `log.rs` is main with the two comments |
| 9 | Holds, read against section 5 | The new NT1 once, with “at most 1 002 files” and “(114, statement HB3 and assumption A12; the number is of 021)”. The parenthesis that the case quotes is found 0 times: finding 1 |
| 10 | Holds | The pointer line is line 5, a paragraph of its own; the two paragraphs follow the two sentences |
| 11 | Holds | Twelve places: 12 hunks with `-U0`, 9 with the default context, 29 added and 9 removed lines. Everything else of 013 is main, the rules B9, B10, B12 to B14, B16 and B18 to B20, K1, X6 and the examples included |
| 12 | Holds | Two files; 4 removed and 13 added lines, every one a `///` line; `mod.rs` and no manifest in the diff |
| 13 | Holds | HO4 of 114 and `examine`: the end keeps point 1; the full page points 2 and 3; the cut page points 2 and 3, and point 4 by HO6, because a cut page has examined the limit plus 33 addresses and found at most the limit of runs. HO2 and HU2 keep the head |
| 14 | Holds | Case 55: no run, `next` `r(15)`, 35 addresses without a run. Case 56 with the limit 8: one run, `next` that run, cut. Case 57: two runs and `next` `r(10)`, which is no run. Each is allowed as a cut answer |
| 15 | Holds | Each of the eight points of section 3.2 follows from the sentence it names; the three sentences of the comment of `next` are points 1, 2 and 3, and no comment promises more |
| 16 | Holds | `after.list_order(&next)` is `Less` (point 2) and `next` is an address of the history (point 3); case 60 of 114 is such a walk in three calls |
| 17 | Holds | None of the seven answers of section 3.3 is allowed, each by the sentence named |
| 18 | Holds | The comment of `after` alone says what to send, how long, and that a short or an empty answer is not the end |
| 19 | Holds | FW3 is the first half of the second sentence of B15, FW4 its second half, FW5 the third sentence, FW6 the first half of the last; `logs.rs` sets the three ends so. SR5 and SR7 of 112 are the first and the last sentence of B17. The one exception is the damaged note of A8 of 112, which W9 names |
| 20 | Holds | `[b(67107)@67107000] next 67108000 more`, `[] next 67108000 more` and `[] next 71999000 more` are allowed by the third sentence; `next` is above `after` in each |
| 21 | Holds | `[] next 72000000` for a line before the part that was read is not “the last matching lines”; the two other cut answers of case 60 hold one entry of 200 and are not sent on the word of the store. Unit case 79 of 112 has the cut answer that is full by count |
| 22 | Holds | Each of the nine points of section 4.2 follows; the two comments say no more than B14 and B15; the comment of `ended` is still right |
| 23 | Holds | None of the seven answers of section 4.3 is allowed |
| 24 | Holds | No 32, 33, 533, “64 MiB”, “67 108 864” and no constant of `pero-state` in the new texts, in the whole of 013 or in a comment of `pero-contracts` (the one 32 of the crate is the length of a digest) |
| 25 | Holds, measured | Point 3. No `#[schemars(…)]` and no `#[serde(…)]` line is in the diff |
| 26 | Holds, tried on copies | Point 5 |
| 27 | Holds | The seven searches, with the 36 lines of the third read: member lists, the examples, `next: None` of test backends, one answer that measures a size, and plain words. No frozen case holds an old text or the old meaning |
| 34 | Does not apply | No half was dropped. On the copies of point 5 the diff of each dropped half is what the case describes |
| 36 | Holds | `RunId::new` writes the start time to the second and a suffix from a value passed in; `RunRef::list_order` compares the run ids, then the spaces, then the workflows. The suffix `0005` is below `lfls`, so that run follows the cursor, and point 5 allows it and promises nothing. No changed sentence says that run ids are in the order in which runs start |

The cases 13 to 23 and 36 were read against the specifications and the merged code. The measurements of the two design reviews on the stores were not run again, as design review 2 rules: the task changes no code of a store.

## The kind C cases

Run at f589e90; the output is `target/cr1-021/cases-28-33.out`.

| Case | Result |
| --- | --- |
| 28 | Nine lines: the two source files, `docs/open-questions.md`, `tasks/013-contracts-api/spec.md` and five files of the task folder. As expected |
| 29 | No output, exit code 0. As expected |
| 30 | The first command prints nothing (exit code 1); the second prints `6 2 crates/pero-contracts/src/api/log.rs` and `7 2 crates/pero-contracts/src/api/requests.rs`. As expected |
| 31 | The first command prints nothing (exit code 1); the second prints 2 for `requests.rs` and 2 for 013. As expected |
| 32 | The first command prints nothing (exit code 1); the second prints 2 for `log.rs` and 2 for 013. As expected |
| 33 | One line, `at most 1 002 files`. As expected |
| 35 | Exit code 0, “all checks passed”; 2 602 tests. As expected |

## For the integration tester

The task has no code, so there is no test to write and none of another crate to run beyond the check. Left to run, in the task worktree:

- The cases 28 to 33, with the commands of the fenced block of `test-cases.md` for 30 to 33, and case 35, `scripts/check.sh`. The expected values are in the table above; with this review added, case 28 names one more file of the task folder, `code-review-1.md`.
- The freeze check of this task is case 29 alone: `git diff --exit-code main...HEAD -- tests/acceptance` prints nothing and ends with 0. The command with a commit and a file list is not run, because the list is empty.
- In the output of the check, three lines say that a test did not try a file name that is not UTF-8 on macOS (`config_sources` case 26, a unit test of the scan of `pero-config`, and case 53). They are printed by tests that pass and are not of this task.
- Not possible here: the check on Linux. It runs in GitHub Actions when the task is published.

## What was not checked

- Anything on Linux but the lint for the Linux target.
- The whole check from an empty build folder: the check took the build output of development 1, which is of the same tree, and ran every test. Only `pero-contracts` was compiled anew, for its tests and for both lints.
- The measurements of the design reviews on the stores, as said above.
- The developer’s scripts and outputs under `target/dev1-021/` were not used for any result of this review.

## Left under `target/`

`target/cr1-021/`, 1.3 GB, ignored by git, nothing of it committed:

- `main-tree/`: the crate `pero-contracts` of main with the root `Cargo.toml`, `Cargo.lock`, `clippy.toml` and `rust-toolchain.toml`, 45 files written by `git archive main`, for the schemas and the tests of main. Its `Cargo.toml` was cut to `members = ["crates/*"]`. It is the one copy that was made; no clone and no copy of the repository.
- `probe-src/`, `probe-before/`, `probe-after/` (the probe and its two manifests with their lock files), `before/` and `after/` (50 schemas, `wire.txt`, `tokens.txt`, `docs.txt` and `summary.txt` each), `samples.tsv`.
- `probe-target/`, `main-target/`, `head-target/`: build output, 1.3 GB together.
- `dropped/`: the copies of 013 and of the two source files for main, both halves, each dropped half and neither, with their diffs.
- The scripts `verify_texts.py`, `compare_probe.py` and `dropped_half.py`, and the output files (`*.out`, `*.txt`, `check-1.start`, `check-1.exit`).

`target/dev1-021/` is as the developer left it. `cargo clean` in the worktree removes all of it. Nothing was deleted, and no tracked file but this review was changed.
