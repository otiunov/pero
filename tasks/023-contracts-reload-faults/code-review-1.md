Verdict: approved

# 023-contracts-reload-faults: code review 1

Reviewed: the branch `task/023-contracts-reload-faults` at eee9508 (the change is 4bf4b67, its notes eee9508), as the local diff `git diff origin/main...HEAD`; merge base 29ab853, main 18f3b9d. Read: `CLAUDE.md`, `.claude/agents/code-reviewer.md`, `spec.md` (approved in design review 1, unchanged since 3f877b0), `test-cases.md`, `design-review-1.md`, `notes.md`, section 7 and the code block of section 5.6 of 016 as amended, with D43, A41, A46 to A48 and section 11, the kind B cases of its `test-cases.md`, the two sources and `check.rs`, `docs/concept.md` (“Spaces and sources”, “Workflow version”, “How the daemon learns about changes”, “Preflight check”, “Notifications”) and `docs/open-questions.md`.

The review was paused once by the person and saved as `code-review-1-wip.md` in ea5bb03; that file is removed with this commit, and its content is here. Nothing of the reviewed change moved in between: ea5bb03 differs from eee9508 in that one file.

Open: 0 P0, 0 P1, 0 P2, 2 P3.

The change is what the specification asks for and nothing else. Applied to the four files of the merge base, the texts of sections 4 to 6 give the files of the head byte for byte. The two sources are byte for byte the same before and after once their comments are stripped. The generated schemas differ in the six `description` texts of section 10 and in nothing else. A model of my own gives every expected value of the cases 205 to 221, and the cases 174 to 204 of 016 unchanged under both texts. `scripts/check.sh` is green. Both findings are about texts that sections 4 to 6 do not hold, so the developer could not have closed them; they go to the backlog of the contracts owner.

## Findings

No P0, P1 or P2 finding.

1. **P3. Two comments of the check types say less than the rules now.** `crates/pero-contracts/src/api/check.rs`, line 61 (`CheckFinding`: “One thing that the preflight check found wrong with a workflow file”) and lines 34 to 35 (`CheckLayer::File`: “Layer 1, the file: the syntax, unknown fields, the dependencies between the steps, the schedule and the parameters”); the same two comments in the code block of section 5.4 of 016, lines 354 and 337. Specification D6, D13, A4, Z13 and section 5.1 (“Not changed, because they stay true word for word”); 016, B38, B39 step 1 and B40 as amended. By the amended rules a finding with the layer `file` also says why a folder, or the folder of a space, could not be read, and B38 says of such a path that it “is no workflow file”. Both comments are `description` texts in the answer schema of `daemon_reload` (`$defs.CheckFinding`, `$defs.CheckLayer`), beside the six that were reworded, and D6 fixes the layer because “a client reads the layer”. Section 5.1 lists only comments of `daemon.rs` as unchanged, and neither the specification nor design review 1 names `check.rs`. A gap of the design, not of the development: one clause in each comment, in the next contracts task that touches the module.
2. **P3. The old removal rule stands in two more places than finding 2 of design review 1 names.** `docs/open-questions.md`, section `## 016-contracts-api-workflows-daemon`, line 198 (A48: “a workflow is removed exactly when no workflow file of the space names it and the file that its record names was not rejected by this reload”) and line 191 (A41, which says less); `tasks/016-contracts-api-workflows-daemon/test-cases.md`, line 206 (case 176), whose column “Checks” quotes “a rejected file changes nothing”, a sentence that B39 no longer has in those words (RR7: “A rejected path, be it a workflow file or an unreadable path, changes nothing”). Specification D14, A9, RM1 and section 11, which lets the task touch only its own section of `docs/open-questions.md` and one pointer line of those test cases; `CLAUDE.md`, “Source of truth” (assumptions are recorded in `docs/open-questions.md`). With a `pero` folder that cannot be listed, the sentence of line 198 removes the workflow and step 4 keeps it. Nothing binds on these lines, since B38 to B41 hold; a reader of the open questions still meets the old rule without a pointer to 023. To be closed together with finding 2 of design review 1.

## The backlog of design review 1

Its six P3 findings (backlog order 2, 1, 3, 5, 4, 6) are still open and are not reported again. The developer left them open rightly: sections 4 to 6 hold none of their texts. **The applied texts make none of them worse**; each stands as that review described it.

- Finding 2: as foreseen, 016 now holds RM1 (“where they say less than B38 to B41, the rules hold”) beside A48, which says something else; the first point of B38 names 131 where the new point names 134; and the notes for 150 and for 222 in section 11 still name the cases 174 to 204 only. Finding 2 above adds two places.
- Finding 1: B38 stands in 016 without the form of the text of an unreadable path, and with “below the folder of the space” that names no path when that folder is `/`. Point 4 of section 3.3 holds for a stub only when its seed has no unreadable path at or below another.
- Findings 3, 4 and 5 are about the entries for the person, the kind B cases and the notes for 222, which this change does not touch. For finding 4 my model agrees with every case as it stands.
- Finding 6: (a) and (b) are about the specification of 023; (c), the fifth point of RR7 that starts as a sentence, stands in 016 as approved.

Advice, no finding: findings 1 and 2 become live with the merge, because the design of 155 reads B38 and the pointer line. They are best closed before that design starts, or handed to it.

Also still open and not new: the P3 of the acceptance step (no frozen test holds the order of a text and a longer text that starts with it). My probe shows that the order holds: `team` before `team-eu`, and a folder before a path below it.

## What was established

Every script is mine, written from the specification or from the text of 016 at the head. The developer's `target/dev1-023/apply.py` was not used or read.

**1. The texts in their places (Z1 to Z4, Z6; cases 1 to 13).** `compare.py` takes every “Old” and “New” block out of `spec.md`, applies them to the four files of 29ab853, with each old text required exactly once there, and compares the result with the head: 141 checks, 0 problems.

- The four files built this way are byte for byte those of the head (159 965, 78 754, 13 804 and 16 317 bytes). So nothing else in them changed. They do not differ between 29ab853 and main 18f3b9d either.
- Each of the 23 new texts stands exactly once in its file. Each old text is gone as whole lines, with the two exceptions that the specification makes: the old point of RR3 stays as the first line of the new text, and the old sentence of RR1 stays as the start of the new line.
- For RC3 and RC4 neither of the two old texts stands in either file.
- RM1 and RM3 are line 5 of their files, RM2 follows the `AccessLevel` sentence, each with an empty line before and after it. RR1 to RR10 stand in section 7, and RC1 to RC6 inside the one code block of section 5.6.
- In `daemon.rs` each comment stands directly above the attributes of its type, or above its value or member. In `mod.rs` RD1 has 14 and 7 lines, between the points on `daemon_status` and on `secret_names`.
- The diff of the specification of 016 has 17 hunks with `-U0` and 8 by default; that of `daemon.rs` has 6.

**2. Comments only (Z5; case 14).** `strip.py` is a small lexer of Rust: line comments, nested block comments, strings, raw strings, byte strings, character literals and lifetimes. It removes every comment. A self-test shows that it sees a changed string, raw string, attribute and member type, and a comment line turned into code, and that it does not see a reworded or longer comment.

- Without comments `daemon.rs` has 7 369 bytes and `mod.rs` 1 791 bytes, at the base and at the head, byte for byte the same (`cmp`).
- Each of the 16 + 9 and 17 + 14 changed lines is a `///` or `//!` line that starts in code, in the first column or after four spaces, and not inside a string literal or a block comment.
- No line of the two files is longer than 100 columns (96 and 98); the longest new line has 94. No tab and no white space at the end of a line.

**3. The words.**

- **The comments and the rules say one thing.** Each sentence of RC1 to RC6 and of RD1 follows from a rule: “no workflow that was read from it or from a file below it is removed” is step 4 of B39, also in the cases 206 and 216, where the record goes to another file; “the folder of the space itself when the daemon could read nothing of the space” is the head of B40; “each with one finding for every other one” is step 2; “that is no error of the command” is B41. None names a task, a type of another crate or a number (Z13, cases 21 and 23).
- **The comments that were not changed** in `daemon.rs` stay true for an entry whose `file` is an unreadable path or the folder of a space (case 22). The two in `check.rs` are finding 1.
- **The rules among themselves.** Step 1, step 4, the paragraph after the steps, B40 and B41 use one notion of a rejected path. A space that cannot be read is kept out of the steps by the head of B39, so the “exactly when” of step 4 does not reach it. In RD1 the sentence “A workflow is removed exactly when …” is followed two sentences later by the space that “is left as it is”; the exception is said, so I do not take it as a finding.
- **Against the concept.** The three additions extend “a file that fails the check on reload therefore changes nothing: the accepted copy stays and keeps running until a valid file arrives” (“Workflow version”) and “keeps the last valid one” (“Preflight check”) to what the daemon cannot read. The concept does not speak of such a path; the decisions are recorded as A1 to A11 in `docs/open-questions.md`, three of them marked for the person. Nothing in the texts contradicts the concept or a design rule of `CLAUDE.md`.
- **Against 134 as merged.** `SpaceScan::hides` is “at this path or above it”, with a `/`, which is “neither a path that this reload rejected nor a path below one”. A6 and A7 of 134 in `docs/open-questions.md` say the same as the new rules.
- **Where the old rule still stands.** In 016: D43, A41 and A48, which D14 leaves as they are and RM1 points at; this is finding 2 of design review 1. Outside 016: the two places of finding 2 above. In the contract comments: nowhere; the search for eleven pieces of the old texts in `crates` and in the specification of 016 prints nothing.
- **Section 3.3** (Z12, case 20): the eight points follow, each from the rule it names, and none of the six forbidden answers is allowed. **Section 12** (case 28): every note is worded as a note or advice, and none takes back a rule.

**4. The cases of `test-cases.md`.**

| Cases | Kind | How | Result |
| --- | --- | --- | --- |
| 1 to 12 | R | `compare.py` | As expected |
| 13 | R | The hunks counted; the untouched places follow from the byte comparison | 18 places, 17 and 8 hunks |
| 14 | R | `strip.py` | As expected |
| 15, 17, 18, 19, 29 | R | `model.py`: a model of B38 to B41 written from section 7 of 016 at the head, expected values typed from the tables | 111 checks, 0 problems: the entries, their order and the state of each of the cases 205 to 221, the opposite order, the second reload, and the one-to-one check after the second reload of 217 and after 219. By the letter of 016 before 023 all sixteen first reloads give another result |
| 16 | R | `old_cases.py`: the cases 174 to 201 and 204 with its two further reloads, and 203, under the text of 016 and under the text of 023 | 64 runs, 219 checks, 0 problems: the table of 016 in every case, and the same answer and records under both texts in all 31 |
| 20, 21, 22, 23, 28 | R | Read | As expected; see point 3 |
| 24 | R | The probe, and read against B38 to B41 and M4 | As expected; see Z14 below |
| 25 | R | The frozen lines that section 3.5 names, read | As it says |
| 26 | R | Measured; see Z15 below | Six `description` texts and nothing else |
| 27 | R | The four searches at the head and with `git grep` on main; `crates/pero-api/src/stub.rs` read | As section 9 says: no test holds an old or a new text, twelve files under `tests/acceptance` name the reload, none of the stub, the server, the skeleton or the harness does, and the stub answers `daemon_reload` with `unavailable` |
| 30 to 35 | C | As typed | Nine file names, all allowed; no output for `tests/acceptance`; case 32 prints nothing, then 16/9 and 17/14; case 33 prints nothing, then 6 and 6, then 3; case 34 gives 35/19 and 2/0; case 35 prints nothing |
| 36 | C | `scripts/check.sh` | Green; see point 5 |

- **Z14.** `probe/` is a scratch program with a path dependency on the crate at the head and the versions of the workspace lock file (`schemars` 1.2.3, `serde_json` 1.0.157, `jsonschema` 0.67.0). It builds the four entries of section 7 by hand. The example is `to_string_pretty` of `DaemonReloadResponse::new` of them, in the order of section 7 and in the opposite order; it reads back as an equal value; it is valid against `schema_for!(DaemonReloadResponse)`, and is not valid with an unknown member or with a fourth outcome; `decode_response::<DaemonReloadRequest>` reads what `encode_response` writes.
- **Z15.** The probe wrote the request and the answer schema of the 19 commands and the workflow format, at the head and at 29ab853: 39 documents each. Two differ, the request and the answer of `daemon_reload`, in exactly six `description` values. The old and the new texts are the comments of section 5.1, with the sizes of section 10: 174 → 333, 41 → 82, 158 → 309, 162 → 206, 100 → 301 and 172 → 210 bytes.

**5. The check, the documentation and the Linux lint.** See “What ran”.

**6. Nothing else changed.** `git diff --name-status origin/main...HEAD`: the two sources, `docs/open-questions.md` (17 added lines, the section of 023 only, from the design), the two files of 016 and the folder of 023. No manifest, no lock file, not `CLAUDE.md`, no other crate, no script, no test file; `git diff --name-status origin/main...HEAD -- tests/acceptance/` prints nothing. The development commit 4bf4b67 holds exactly the four files. No commit of the branch has a `Co-Authored-By` line. No dependency changed. `git merge-tree --write-tree HEAD origin/main` is clean at main 18f3b9d.

## What ran, with counts

On macOS, in the task worktree, every command under a time limit, outputs under `target/cr1-023/`. No command hit its limit.

- `scripts/check.sh` on the clean tree at eee9508: exit code 0, “all checks passed”. 59 test results, 2 602 tests passed, 0 failed, 0 ignored; `contracts_api` 85, `contracts_api_workflows_daemon` 64. The numbers are those of the developer. The formatting, the linter and the build were fresh in cargo's cache from the build that stood in `target/`; the tests ran. Run again at ea5bb03, which differs by the work-in-progress file only, after the probe below had put the two sources back: the same result and the same counts.
- `cargo doc -p pero-contracts --no-deps --locked`: exit 0, no warning. Again with `RUSTDOCFLAGS="-D warnings"`, which makes rustdoc run on the crate: exit 0. The rendered pages hold the new texts and none of the old.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning, fresh from the cache.
- The changed crate from a build of my own, in `target/cr1-023/tgt`: `cargo clippy -p pero-contracts --all-targets --locked -- -D warnings` for macOS and for `x86_64-unknown-linux-gnu`, both exit 0; `cargo test -p pero-contracts --locked`: 161 unit tests passed, and the crate has no doc test.
- `compare.py` 141 checks; `strip.py` with its self-test; `model.py` 111 checks; `old_cases.py` 219 checks in 64 runs; `schemas.py` 39 documents; the probe at the head and at the base. No problem in any.
- The kind C cases 30 to 35, the searches of section 9, `git merge-tree`.

One probe edited tracked files and put them back, as the rules ask: for the schemas of the base, `daemon.rs` and `mod.rs` were replaced by their text of 29ab853 for one build and then written back from `HEAD`, with their modification dates restored. Both have the sha256 they had before, and `git status --porcelain` printed nothing afterwards. No file of 016 and no other file was edited.

## What did not run

- `scripts/check.sh` from an empty `target/`: its Rust steps were fresh from the build that the developer left. From a build of my own only the changed crate was linted and tested.
- The check on the merge with main 18f3b9d: the publish step does it.
- Nothing on a Linux machine: the Linux lint is a cross check on macOS.
- No kind B case against a backend: neither a stub nor a daemon serves `daemon_reload`. The cases ran against my model only.
- No random folders against the model; the designer and design review 1 ran them.

## Leftovers

No `rm` was run, no script of mine deletes anything, nothing was killed, and no process is left: `pgrep -fl '023-contracts-reload-faults'` and `pgrep -fl 'target/debug/pero|pero daemon|pero wrapper'` find nothing.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/023-contracts-reload-faults/target/cr1-023/`: 1.3 MB of text under `target/`, which git ignores: the scripts (`compare.py`, `strip.py`, `model.py`, `old_cases.py`, `schemas.py`), `probe/` without its build output, the two schema folders, `built/`, `stripped/`, a draft of this file and the outputs. `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- My build output, 625 MiB in `probe/target` and 668 MiB in `tgt`, was removed with `cargo clean --target-dir` on those two folders. The main build of the worktree in `target/debug`, `target/doc` and `target/x86_64-unknown-linux-gnu` was used and not cleaned.
- `target/dev1-023/` is as I found it.
- Outside the worktree: the output files that the session keeps for its background commands; each command wrote its output under `target/cr1-023/`.

Apart from this file and the removal of `code-review-1-wip.md`, nothing differs from eee9508.
