Verdict: approved

# 010-contracts-foundation: design review 2

Reviewed at commit 6deed01: `spec.md`, `test-cases.md`, `notes.md` and the entries under `## 010-contracts-foundation` in `docs/open-questions.md`, with the changes since review 1 (`git diff e41a057 6deed01`).

Both P2 findings of review 1 are resolved, and the changes open no P0, P1 or P2 finding. The P3 findings that stay open, and three new ones, are listed for the backlog. Neither file tells a role to push, to open a pull request or to run `rm`.

## Earlier findings

The numbers are those of `design-review-1.md`.

| # | Level | Status | How it was checked |
| --- | --- | --- | --- |
| 1 | P2 | Resolved | Section 3.2 has `async_fn_in_trait = "allow"` under `[workspace.lints.rust]`, with the reason; the “Interfaces that wait” bullet names the lint and says that a crate adds no `allow` of its own; D2 carries the choice; case 76 checks the key. On the pinned toolchain the line is needed and is enough: see below. |
| 2 | P2 | Resolved | The “Clock” bullet names the lightness budget tests as the third place, so it agrees with the “Tests and time” bullet and with A2; D13 lists the same three places; section 9 has the note for 301. On the pinned toolchain the note for 301 works: see below. |
| 3 | P3 | Open, backlog | Unchanged. One addition below. |
| 4 | P3 | Resolved | Cases 2, 79 and 85 start from `git diff main...HEAD`; kind R says that there is no pull request at that step; case 82 starts from the task worktree. |
| 5 | P3 | Resolved | Case 84 names `target/probe-clock` in the worktree or the system temp directory, ends with `cargo clean` and leaves the folder in place. Run as written: see below. |
| 6 | P3 | Open, backlog | Unchanged. One addition below. |
| 7 | P3 | Open, backlog | Unchanged. |
| 8 | P3 | Open, backlog | Unchanged. |
| 9 | P3 | Open, backlog | Unchanged. One addition below. |
| 10 | P3 | Partly resolved | Case 2 checks K4, case 85 checks section 7. Open: a case for M3 with a `set` through another clone that wakes a sleep, and a command case with `cargo tree -e features -i tokio`. |
| 11 | P3 | Open, backlog | Unchanged. |
| 12 | P3 | Open, backlog | Unchanged. |
| 13 | P3 | Partly resolved | The “Needed by” column of 014 names 110 and 200. Open: the note for 120 on a replaced binary, and the note for 230 and 231 on the time that `pero prune` sees as a step. |
| 14 | P3 | Open, backlog | Unchanged. |
| 15 | P3 | Open, for the person | A3, A4 and A7 are recorded in `docs/open-questions.md`. |

## What was checked on the pinned toolchain

In a probe under `target/design-review-2/` of the task worktree, with Rust 1.101.0, the three lint tables of section 3.2 and the `clippy.toml` of section 3.3:

- A crate that inherits the workspace lints, with a public trait whose `async fn` returns a value that is not `Send`, used through generics: `cargo clippy --all-targets -- -D warnings` passes. A public trait with an `async fn` in a crate that does not inherit fails with “use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified”. So finding 1 is closed for every crate under `crates/`.
- In test code of the crate that inherits, `std::time::Instant::now()` fails with “use of a disallowed method” and passes under `#[allow(clippy::disallowed_methods, reason = "…")]`. So the workspace level `deny` leaves room for the three named places, and 301 can write its tests as its note says.
- Case 84 as written, in a folder under `target/` of the worktree: clippy fails with “use of a disallowed method `std::time::SystemTime::now`” and the note “take the time from the clock”; `cargo clean` removes the build output; `git status` of the worktree shows nothing.
- Cargo prints “unused dependency” on a warm build too, not only on the first one. So case 83 does its job when it runs after case 82.
- `rustfmt` with edition 2024 leaves the text of K4 as it is, so case 2 and `cargo fmt --all -- --check` ask for the same order.

Not checked again: what review 1 checked and iteration 2 did not change.

## Findings

### P0, P1, P2

None.

### P3, for the backlog

Additions to findings that stay open:

**3. More calls that wait in real time and pass the list.** Section 3.3, D13; `CLAUDE.md`, “Code rules” (time from the clock). Besides `SystemTime::elapsed`: `std::thread::park_timeout`, `std::sync::Condvar::wait_timeout` and `std::sync::mpsc::Receiver::recv_timeout` are not on the list. Add them when the list is next changed; until then the rule in `CLAUDE.md` binds and the reviewer checks it.

**6. The way out for case 75 is written in `notes.md` only.** Section 9, note for 300; test case 75; `CLAUDE.md`, “Tests” (frozen tests). `notes.md` now says that dropping entries in 300 goes through a test change review, but the designer of 300 reads the note in section 9, which still says only “drop what is then reported”. Add the half sentence there.

**9. “Never counts” in M6 against the definition of pending.** M6 and the paragraph above M1; `CLAUDE.md`, “Code rules” (the clock that tests replace). A sleep created with a deadline that is not later than `now()` and not yet polled is alive; when the time is then set back before its deadline, it is pending by the definition and “never counts” by M6. Cases 62 and 66 do not reach this. Say which one holds.

New:

**16. The acceptance crate does not inherit the workspace lints.**
Specification: section 3.1, “Interfaces that wait” (“allowed for the whole workspace”) and “Errors” (“denied by lint, in tests too”); section 3.2. Rule: `CLAUDE.md`, “Commands” (`scripts/check.sh` must pass).
`tests/acceptance/Cargo.toml` has its own `[lints.rust]` table from 000-setup, so the new `allow` does not reach it: a public trait with an `async fn` fails there under `-D warnings`, and `todo!`, `unimplemented!` and `unreachable!` are not denied there. The thirteen crates under `crates/` all inherit, so D2 holds for every interface it names, and the clock rule holds in the acceptance crate too, because `disallowed_methods` warns by default. Write “every crate under `crates/`” in the two sentences, and tell 020 to keep a harness trait with `async fn` private to the crate.

**17. The command of case 83 exits with 1 when it passes.**
Specification: test case 83; W2. Rule: `CLAUDE.md`, “Tests” (a failed integration test is a P0 or P1 finding).
`grep -c` prints 0 and exits with 1 when no line matches, so a tester who goes by the exit status reports a failure. Say that the printed number decides.

**18. Where the pause between two polls lives.**
Specification: section 3.1, “Tests and time” and “Clock”; section 9, note for 020. Rule: `CLAUDE.md`, “Code rules” (tests never wait for real time).
A test may poll for a state of a real process, and a poll loop needs a pause, which is `std::thread::sleep`. Apart from the budget tests, the only place in test code that may call it is “the watchdog”, which the text describes as what ends a failing test. Say in the note for 020 that the one helper holds both the pause between polls and the limit, so that 020 does not need a contracts task to settle it.

## The changes of iteration 2

- **D2, D13, the two bullets of the `CLAUDE.md` block, section 3.2.** They say the same thing in every place: one `allow` in the root `Cargo.toml`, three named places for the forbidden calls. A2 in `docs/open-questions.md` agrees.
- **Section 9, task 014.** The row and the two changes that 014 owns agree with the board: 014 depends on 010; 020, 120, 140, 150, 212 and 232 depend on it directly; 110 and 200 reach it through 020. Neither change breaks a frozen test of this task: case 75 asks that keys exist, so new entries pass, and case 78 looks at three headings, while the new row goes into a table. The answer is added to entry A1 and the entry stays, as the head of `docs/open-questions.md` asks.
- **Kinds C and R, cases 2, 76, 79, 82, 84 and 85, the coverage table.** They agree with the specification. The three-dot diff of case 79 stays right after the branch is updated with main for publishing: it then still shows only what the task added.

## The rules from the person

- **Push once per task.** No statement tells a role to push or to open a pull request. Kind R and cases 2, 79 and 85 use the local diff between main and the task branch; kind C and case 82 run in the task worktree. “This task stays one pull request” in section 9 is about size, not an instruction.
- **Cleanup.** No statement tells a role to run `rm`. Case 84 and kind C put scratch files under `target/` of the worktree or into the system temp directory, remove build output with `cargo clean`, leave the folder in place and record a folder in the system temp directory under “Leftovers” in `notes.md`. The acceptance tests of this task create no files.

## Other checks

- **Agreement with merged and waiting work.** The insertion point of section 3.1 and case 78 stay valid after 001-cleanup-rules and 002-push-once-rules: both put their sections after `## Process`, and the “Code rules” section on their branches is the same as on main.
- **Concept, design rules, waves.** Iteration 2 changed no behaviour statement and no interface. Nothing from the second or third wave is built.
- **Scope and size.** The task stays inside `crates/pero-contracts` and the root files that the board line gives it, and fits one pull request. No dependency was added in iteration 2.
- **Assumptions.** A1 to A15 and the open cron question are recorded; none contradicts the concept.
- **Scratch files of this review.** `target/design-review-2/` in the task worktree, 52 KB after `cargo clean` in its two packages. `target/` is ignored by git. It is not a leftover: the next `cargo clean` in the worktree removes it.
