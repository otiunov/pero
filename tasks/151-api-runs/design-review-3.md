Verdict: approved

# 151-api-runs: design review 3

Reviewed: the change `git diff 17479f8 HEAD` (design 3, commit cbdc0de: three files of the task folder, 107 lines added and 10 removed), for the one point that the acceptance test author found, and the written tests at 17479f8 against it. Iteration 3 of 3.

The answer of the designer holds. With the cause of `RunCopy` behind a `Box`, `SeedError` has 112 bytes for macOS and for Linux, and the linter names no function that returns it, the frozen line of 154 among them. Nothing is open at P0, P1 or P2. One P3 finding is new and goes to the backlog. The tests at 17479f8 can be frozen as they stand.

## The measurement

By a scratch workspace of my own, `target/dr3-151/standin/`, not by the designer’s. Its crate `pero-api` is a copy of `crates/pero-api/src` at this head (equal by `diff -r` before my patch) with the two variants of 5.4 added to `SeedError`, and with the 34 signatures of the code blocks of 5.1 to 5.4 in a module whose bodies panic; a script compared the signatures with those of the specification, and they are equal. A feature chooses the shape of the enum. A second crate, `sizes`, holds the size by a constant assertion and has a function that returns `Result<Stub, SeedError>`.

| The enum | macOS, `aarch64-apple-darwin` | Linux, `x86_64-unknown-linux-gnu` |
| --- | --- | --- |
| As the head has it, seven variants | 112 | 112 |
| With `RunCopy { …, source: pero_workflow::ParseError }`, design 2 | 128 | 128 |
| With `RunCopy { …, source: Box<pero_workflow::ParseError> }`, design 3 | 112 | 112 |
| Design 3 and a variant of five names, 120 bytes of members | 120 | 120 |
| Design 3 and a variant of 120 bytes of members without a niche | 128 | 128 |

- For macOS the sizes are printed by `std::mem::size_of` in a test that ran; the first row is held by the constant alone. For Linux no program runs on this machine, so each size is held by `const _: () = assert!(size_of::<SeedError>() == N);`, which `cargo check --target x86_64-unknown-linux-gnu` evaluates. The control, the same line with `N + 8`, does not compile for either target (E0080).
- The parts, for both targets: `pero_workflow::ParseError` 56 and its `Box` 8; `SpaceName`, `WorkflowName` and `RunId` 24 each; `ContentHash` 32; `pero_access::AccessMapError` 56. The members of the variants, printed on macOS: `RunCopy` 80 with the `Box` and 128 without, `RunName` 96, `Workflow` 104, `Hash` 112.
- So every number of D19, of RU5 and of the table in `notes.md`, “Design 3”, is the number that I get, and the measurement of the acceptance test author holds: 128 bytes with the shape of design 2.

## The linter

`cargo clippy --offline --workspace --all-targets -- -D warnings`, with `CLIPPY_CONF_DIR` set to the worktree, for the host and with `--target x86_64-unknown-linux-gnu`; clippy 0.1.101 of the pinned toolchain. The two targets gave the same result in every row. The other crates are linted against the real files: the scratch crate `pero-acceptance` builds `tests/acceptance/src/lib.rs` and the `main.rs` of `api_stub_runs`, `api_stub` and `api_stub_apply` where they stand, and the dependency files of the build name the 13, 10 and 9 files of the three targets.

| The enum | In the crate that defines it | In the other crates |
| --- | --- | --- |
| Design 3, 112 bytes | Clean | Clean: exit 0 for the whole workspace, the 40 written tests and the targets of 154 and 156 included |
| Design 2, 128 bytes | Reported at `Stub::new`, at the private `check` and at `set_run`: “the largest variant contains at least 128 bytes” | Reported at `tests/acceptance/tests/api_stub/support.rs:313` and at my function: “the `Err`-variant is at least 128 bytes” |
| 120 bytes | Clean | Clean |
| 128 bytes with 120 bytes of members | Clean | Reported at the same two lines |

- The three functions and the line of 154 are those that D19 names. By a search, they are all: no other function under `crates/` or `tests/acceptance/` returns `Result<_, SeedError>`.
- The last row is the sentence of RU5 about the two measures of the lint. It holds, so bounding the size of the type is the right bound: the members of a variant cannot be larger than the type.
- `clippy.toml` of the worktree is read: a call of `std::time::Instant::now` in the scratch crate is refused with the reason that the file gives, for both targets.
- Case 59 as it states the test, `size_of::<SeedError>() < 128` with its message, passes at 112 and at 120 and fails for both shapes of 128 bytes.

## The boxed cause, the rules and the cases

- **CLAUDE.md, “Errors”.** The cause stays under `#[source]`, it is the typed error of `pero-workflow` and not a `Box<dyn Error>`, the three names stay in the fields, and the enum keeps its derives; `SeedError` is still `Error + Send + Sync + 'static`. The message does not repeat the cause.
- **The ways not taken.** A `large-error-threshold` is a decision of the workspace (CLAUDE.md, “Technical decisions shared by the whole workspace are taken once”). D19 quotes code review 1 of 110 correctly: its point 5 names `#[source] source: Box<…>` for a crate that keeps an error of another crate and asks that the lint attribute of `pero-state` is not copied, and its finding 2 leaves the threshold to a contracts task. A lint line in `tests/acceptance/Cargo.toml` would not reach the three functions of the crate, as the second row of the table shows.
- **What a reader gets**, by a test that ran with both shapes: `Error::source()` is present and its text is the text of the `ParseError`; `source.to_string()` of the member is the same text; the chain that `chain` of `api_stub_runs/support.rs` builds is the message, a colon and the cause, with no level doubled; `let cause: &pero_workflow::ParseError = source;` compiles on the borrowed member and gives the value; a downcast of `Error::source()` names `Box<pero_workflow::ParseError>` with the `Box` and `pero_workflow::ParseError` without it. These are the four points of 5.4, and each is true.
- **The cases.** Case 9 asks for the text of the member and for `Error::source()` to be present, RU4 with case 42 for `source()` present for `RunCopy` and absent for `RunName`, and RS9 step 7 now says “in a `Box`”. All hold with the `Box`, and nothing in the two documents still describes the member without it.
- **RU5 and case 59.** The statement can be tested, the case tests it, and it fails for the shape that caused the point. It follows what the workspace already does: `crates/pero-state/src/file/workflows/tests.rs`, lines 1013 to 1015, holds three errors below 128 the same way. The room of 16 bytes also rests on `ParseError`, which `Workflow` of 154 holds without a `Box`; `pero-workflow` bounds it at 64 bytes by a test of its own (`crates/pero-workflow/src/error.rs`, line 336), and at 64 bytes `Workflow` would have 112 bytes of members, by arithmetic and not by a run.

## The written tests

- **Unchanged.** `git diff --exit-code 17479f8 HEAD -- tests/acceptance crates` exits with 0: the 13 files of `tests/acceptance/tests/api_stub_runs/` are at the head as the author committed them.
- **They compile against the boxed shape as they are.** `cargo check --workspace --all-targets` of the scratch workspace exits with 0 for the host and for Linux, with the real files of the new target and of the targets of 154 and 156. They compile against the shape of design 2 as well, so they are written the same for both.
- **The lines that name the variant.** `seed.rs`, lines 168 to 178, binds the four members and reads `source.to_string()`, and line 181 asks for `error.source().is_some()`; `value.rs`, lines 235 to 245 and 267, skips the member. No test builds a value of the variant, none makes a downcast, and none compares the member with a `ParseError`. The line numbers in `notes.md`, “Design 3”, are right.
- **No test disagrees with the specification as changed.** The change gives case 9 one sentence and no new expectation, and adds a unit case, which is the developer’s. `spec.md` and `test-cases.md` at 17479f8 are the documents that review 2 approved: between 4cc2577 and 17479f8 only `notes.md` of the task folder changed. So every test stands to the specification as it did when it was written.
- **The linter and the formatting.** The new target is clean under `-D warnings` for both targets, against my stand-in. `cargo fmt --all -- --check` in the worktree exits with 0.

What this does not say: I did not compare the 40 tests with the 40 cases line by line, and they have run against no implementation, only against the stand-in of their author. The nine readings in `notes.md`, “Where I read the specification one way”, are outside this change, and none of them concerns the two variants. I looked at one, the bound of a walk: the helper allows one request more than the scope has addresses, which is RL8.

## The change touched nothing else

- Three files, all in `tasks/151-api-runs/`. In `spec.md`: the head, D19, 5.4, 5.7, RS9 step 7, RU5, two lines of section 10 and one point of section 12. In `test-cases.md`: the head, the counts, case 9, case 59, the row of RU in the table of statements and one point of the closing section. In `notes.md`: the section “Design 3”. Every hunk is about the one point.
- Nothing under `crates/`, `tests/`, `docs/` or `scripts/`, and no manifest. The section `151-api-runs` of `docs/open-questions.md` is equal, byte for byte, to what review 2 read; no assumption changed.
- Counts, by a script of my own: 19 decisions, each number once; 50 statements, none doubled, every one named in the head of a case; 59 cases, each number once, 40 A, 9 U, 5 C, 4 R and 1 I, as the counts line says. No number moved. RU5 is in the table with case 59, and section 10 gives its test the file that case 59 names.
- Scope and waves: nothing of the second or third wave, no dependency, no file outside the crate for the developer. No branch of 155, 157, 158 or 159 exists in this repository today, local or remote, so there is no design beside this one to compare with RU5; the point of section 12 passes the bound on to them.

## New findings

None at P0, P1 or P2.

### P3

**8. One cause in two shapes in one enum.** `spec.md`, 5.4 (the third point of what a reader of the error gets) and D19; CLAUDE.md, “Errors” (“the cause kept as `#[source]`”).

`Workflow` of 154 holds a `pero_workflow::ParseError` and `RunCopy` holds a `Box` of one. A caller that downcasts `Error::source()` therefore has to know the variant first: measured, the downcast to `ParseError` succeeds for `Workflow` and fails for `RunCopy`. It does not block: the specification says so in plain words, a caller that wants the value reads the member, and no case and no test makes a downcast. For the backlog: a later task of the crate may give `Workflow` the same `Box`. No frozen line of 154 stands in the way, because `tests/acceptance/tests/api_stub/seed.rs`, lines 361 to 368, reads `source.to_string()` alone and line 467 skips the member; the unit test that builds the variant (`crates/pero-api/src/tests/stub.rs`, line 268) would get a `Box::new`.

The P3 findings 6 and 7 of review 2 stand as they were; design 3 does not touch them.

## The points for the person

None is new. As before: the split (A1), who builds the run commands of the daemon (A12), and A8 on A2 of 114.

## What was run

All in the task worktree, each under a time limit, offline, with the build output in `target/dr3-151/build/` and the output of every command in `target/dr3-151/out/`.

- `cargo check --workspace --all-targets` of the scratch workspace: the shapes of design 3 and of design 2, each for the host and for Linux; exit 0 four times. `cargo check -p sizes --lib` with the enum of the head, for both targets: exit 0, and 101 with the control, which ran for Linux.
- `cargo clippy --workspace --all-targets -- -D warnings`, for both targets: design 3 and the 120 bytes, exit 0; design 2, exit 101 with the three reports of the crate. `cargo clippy --no-deps` for the acceptance crate and for `sizes` alone, so that the crate of the enum does not stop the run: design 2 and the 128 bytes with 120 of members, exit 101 with the one report each; design 3 and the 120 bytes, exit 0.
- The two controls, for both targets: the forbidden clock call and the wrong constant, exit 101 each, for the stated reason.
- `cargo test -p sizes` on the host for four shapes: six tests pass at 112 and at 120; at 128 the test of case 59 fails and the other five pass.
- After the last change of the stand-in, the whole linter for design 3 on both targets and the tests on the host once more: exit 0.
- Searches and counts: every `Result<_, SeedError>`, the places that name the two variants, the counts of the two documents, the signatures of the stand-in against 5.1 to 5.4, the section of the open questions against its state at review 2, `cargo fmt --all -- --check`.

## What was not run

- The 40 tests: the task has no implementation, and my stand-in has bodies that panic. `scripts/check.sh` and a build of the workspace: they stop at the items that the task adds, as the author recorded.
- Nothing ran on Linux. The Linux target was type-checked, linted and its constants evaluated on this Mac; no test of it ran.
- The frozen tests of 154 and 156 were compiled and linted against the stand-in, not run against it.
- The designer’s scratch `target/design3-151/` was not run. I read its summary after my own runs: its numbers are mine.

## Leftovers

`target/dr3-151/` (about 670 KB: the stand-in, two patch scripts, the count script and the outputs), with `target/dr2-151/` and `target/dr1-151/` of the earlier reviews, stays in the worktree, ignored by git; `cargo clean` in the worktree clears them. The build output `target/dr3-151/build/` was cleared with `cargo clean --manifest-path target/dr3-151/standin/Cargo.toml --target-dir <worktree>/target/dr3-151/build` (twice, 1.7 GiB and 982 MiB), and it is gone. Nothing was removed in another way, nothing of another session was touched, and no file under `crates/` or `tests/` was changed. No process of this session is left: `pgrep -fl dr3-151` finds none.
