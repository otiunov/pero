# 010-contracts-foundation: notes

## Design, iteration 2: how the findings of design review 1 were resolved

The numbers are those of `design-review-1.md`. Both P2 findings are closed. Findings 4 and 5 are P3 and went in now, because they touch the rules the person gave after the first design: push once per task, and no `rm`. The other P3 findings stay for the backlog, except where the fix was one clause in a line that changed anyway.

| # | Level | Resolution | Where |
| --- | --- | --- | --- |
| 1 | P2 | Resolved. `async_fn_in_trait = "allow"` is added to `[workspace.lints.rust]`, with the reason in a comment: interfaces are used through generics on one thread, so no `Send` bound is wanted. The “Interfaces that wait” bullet of the `CLAUDE.md` block names the lint and says that a crate does not add an `allow` of its own. Decision D2 carries the same choice and reason. Test case 76 checks the key. | `spec.md` section 2 (D2), section 3.1, section 3.2 with a new note under the list; `test-cases.md` case 76 |
| 2 | P2 | Resolved. The “Clock” bullet names the lightness budget tests as the third place that may use the forbidden calls, so it agrees with the “Tests and time” bullet and with A2. Decision D13 lists the three places, and section 9 has a note for 301 on how its tests allow the calls. | `spec.md` section 2 (D13), section 3.1, section 9 |
| 3 | P3 | Backlog. `std::time::SystemTime::elapsed` is not added to `disallowed-methods`: it changes section 3.3, decision D13 and the count of paths in case 77. | - |
| 4 | P3 | Resolved now. Cases 2, 79 and 85 start from the local diff between main and the task branch, `git diff main...HEAD`. The description of kind R says that the reviewer reads that diff in the task worktree and that there is no pull request at that step. Case 82 starts from the task worktree. Neither file tells a role to push or to open a pull request. | `test-cases.md` kinds, cases 2, 79, 82, 85 |
| 5 | P3 | Resolved now. The probe of case 84 lives in `target/probe-clock` of the task worktree, or in the system temp directory, and nowhere else. The case ends with `cargo clean` in the probe folder; the folder is left in place and is not deleted with `rm`; a folder in the system temp directory is recorded under “Leftovers”. The description of kind C gives the same places for any scratch file. | `test-cases.md` kinds, case 84 |
| 6 | P3 | Backlog. Cases 75 and 78 stay acceptance tests; the note for 300 is unchanged. When 300 drops entries from `[workspace.dependencies]`, the change of case 75 goes through a test change review. | - |
| 7 | P3 | Backlog. G2 does not yet state how YAML plain scalars are read. | - |
| 8 | P3 | Backlog. G5 still says “exactly these keywords”; whether a published schema may carry a `description` is not decided. | - |
| 9 | P3 | Backlog. The edges of M5 and M7, and the sentence “every type is `Send + Sync`” that does not hold for `Sleep`. | - |
| 10 | P3 | Partly resolved, in two lines that were reworded for finding 4. Case 2 now also checks K4: the module order and the exact list of re-exports. Case 85 now also checks section 7: the manifest of `pero-contracts` holds exactly the listed dependencies, so no Tokio. Backlog: a case for M3 with a `set` through another clone that wakes a sleep, and a command case with `cargo tree -e features -i tokio`. | `test-cases.md` cases 2, 85, coverage table |
| 11 | P3 | Backlog. `unused_dependencies = "deny"` under `[workspace.lints.cargo]` is not added. | - |
| 12 | P3 | Backlog. No rows for `bytes` and `tempfile` in the decision table; the note on Tokio features still reads as a closed list. The binding text in the `CLAUDE.md` block forbids only `rt-multi-thread` and `full`. | - |
| 13 | P3 | Partly resolved, in the row of 014 that changed for the decision below. Its “Needed by” column now names 110 (the atomic write) and 200 (the host name), which already depend on 020. Backlog: the note for 120 on a replaced binary, and the note for 230 and 231 on the time that `pero prune` sees as a step. | `spec.md` section 9 |
| 14 | P3 | Backlog. No `checked_add_millis`; nothing in the first version needs it. | - |
| 15 | P3 | No change. A3, A4 and A7 are recorded in `docs/open-questions.md` for the person. The loose sentence in A3 about prefixes is left as it is. | - |

The open point of the review section “The split: 014-platform”, who owns the row for `pero-platform` in the crate table of `CLAUDE.md` and its entries in the root `Cargo.toml`: the main session decided that task 014 owns both. Section 9 of `spec.md` says so and adds that 014 changes nothing else in the two files, that the `members` list needs no change, and that 014 keeps the name `pero_platform::clock_from_env()`. The entry A1 in `docs/open-questions.md` carries the answer.

Checked again on the pinned toolchain 1.101.0, in a probe under `target/` of the task worktree:

- A workspace with the lint tables of section 3.2 and a public trait with one `async fn`: `cargo clippy --workspace --all-targets -- -D warnings` passes with `async_fn_in_trait = "allow"` and fails without it, with “use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified”.
- Case 84 as now written, with the probe in a folder under `target/` of the worktree and `CLIPPY_CONF_DIR` set to a folder that holds the `clippy.toml` of section 3.3: clippy fails with “use of a disallowed method `std::time::SystemTime::now`” and the note “take the time from the clock”. `cargo clean` in the probe folder removes its build output.

## Scratch files

- Design, iteration 2: `target/design-probe-010/` in the task worktree, 36 KB after `cargo clean` in its two packages: the workspace `ws`, the package `probe-clock` and the folder `conf` with the proposed `clippy.toml`. `target/` is ignored by git, so nothing is in the source tree. It is not a leftover: the next `cargo clean` in the worktree removes it.

- Design review 2: `target/design-review-2/` in the task worktree, 48 KB after `cargo clean` in its two packages: the workspace `ws` (two small crates and the lint tables of section 3.2), the package `probe-clock` of case 84, the folder `conf` with the proposed `clippy.toml`, and the file `k4.rs`. It is not a leftover: the next `cargo clean` in the worktree removes it.

## Leftovers

Paths that could not be removed without `rm`. Nothing is in the source tree.

- Design review 1: `/private/tmp/claude-502/s/192299795534/scratchpad/dr1/` in the system temp directory, about 90 KB after `cargo clean`. It holds the probe workspace `ws` (three small crates, a copy of the proposed root `Cargo.toml` and `clippy.toml`) and two copies of that `Cargo.toml`. It was used to check the claims of the specification on the pinned toolchain.
