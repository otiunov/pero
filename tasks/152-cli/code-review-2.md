Verdict: approved

# Code review 2 of 152-cli

Reviewed: the branch `task/152-cli` at `6a0c237`, on top of code review 1 at `d58fc1a`; main is `e354354`. Development 2 changes three files: `crates/pero-api/src/tests/cli_commands.rs` (145 added lines, five unit tests), one empty line in `docs/open-questions.md`, and the section “Development 2” of the notes.

No product line changed: `git diff --exit-code d58fc1a 6a0c237` over `crates/pero-api/src/cli`, `crates/pero-api/src/client.rs`, `crates/pero-api/src/lib.rs`, `crates/pero-api/src/tests.rs`, the manifests, the lock file, `crates/pero` and `tests/acceptance` exits 0, and so does `git diff --exit-code 1f4546d 6a0c237 -- tests/acceptance`. So everything that code review 1 ruled on the product code stands, and this review is about the one blocking finding and the new lines.

## The findings of code review 1

**P2-1 is closed.** I seeded my own seven faults again, each alone, in the form of review 1 (six through the switch of my scratch copy, 132 through an edit and a rebuild), against the new test file. Each time 123 of the 124 unit tests of `pero-api` passed and exactly one failed: the new test that the developer names.

| Fault | The form of review 1 | The one test that fails | What the test saw |
| --- | --- | --- | --- |
| 112 | An administrator does not count for `R`. | `a_reload_without_entries_by_an_administrator_says_that_nothing_changed` | Without a named space, the line `no space was reloaded: you are a member of no space that is managed through its folder` in the place of `nothing changed: …`. |
| 72 | Only the pools of the first space that has one are written. | `the_status_keeps_the_order_of_the_answer_and_writes_the_pools_of_every_space` | The second table ends after the row of `zeta`; the two rows of `alpha` are missing. |
| 73 | The spaces that have pools are written in the opposite order. | the same test | The first table is right; in the second the rows of `alpha` stand before the row of `zeta`. |
| 67 | The rows of both tables are sorted by the name of the space. | the same test | `alpha` stands before `zeta` in both tables. |
| 44 | The versions count as equal when the text of the daemon starts with `VERSION`. | `a_version_that_differs_only_at_its_end_is_another_version` | For a daemon that names `0.1.00`: `Unreadable` in the place of `OtherVersion`. |
| 119 | `no accepted version` also for an accepted or removed entry that names a workflow and has no version. | `only_a_rejected_entry_says_that_it_has_no_accepted_version` | The words `, no accepted version` behind the accepted and the removed entry. |
| 132 | `VERSION` is the text `0.0.0-cr1`. | `the_version_of_the_client_is_the_version_of_the_package` | `0.0.0-cr1` against `0.1.0`. |

**P3-4 is closed:** the empty line before `## 036-platform-walk-bound-macos-26` in `docs/open-questions.md` is there.

**P3-1, P3-2 and P3-3 stay on the backlog** as code review 1 wrote them; the new commit touches none of them.

## Findings

None. No P0, P1 or P2 is open, and the 145 added lines give no new finding of any level.

## Rulings

### 1. Each new test and the statement it rests on

Each rests on the statement that review 1 named, and none pins a behaviour that the specification leaves open.

- **`the_version_of_the_client_is_the_version_of_the_package`** (`crates/pero-api/src/tests/cli_commands.rs:588`). `spec.md`, 5.1: the constant is `env!("CARGO_PKG_VERSION")`. Inside the unit tests of the crate that macro is the version of `pero-api`, which is what 5.1 means. The second assertion, that the text is not empty, follows from the first, because a package has a version; it keeps the slice of the next test from failing for another reason.
- **`a_version_that_differs_only_at_its_end_is_another_version`** (line 596). `spec.md`, V2 and V3 (“not equal to `VERSION`, as texts”), the text of 5.2, and G2 (nothing written). It asks both directions: a daemon that names `VERSION` and one more digit, and one that names `VERSION` without its last character. The second direction is not in my fault 44; it holds the mirror fault, which I seeded as 145 and which the test catches.
- **`the_status_keeps_the_order_of_the_answer_and_writes_the_pools_of_every_space`** (line 636). `spec.md`, 5.5, parts 1 to 5, with the table of 5.4; I checked the expected text against the rule of the widths cell by cell. The body names `zeta` before `alpha`, both with pools, and gives the pools of `alpha` as `db` and then `cpu`, so the order of the names of the pools is held too.
- **`a_reload_without_entries_by_an_administrator_says_that_nothing_changed`** (line 673). `spec.md`, 5.7 and RL5, with the requests of RL1. It runs without a named space and with the space named. Seeded apart (148: an administrator does not count when a space is named; 149: when none is named), each half is caught.
- **`only_a_rejected_entry_says_that_it_has_no_accepted_version`** (line 704). `spec.md`, 5.7, part 4, last sentence, with RL4 and RL8. It has an accepted, a removed and a rejected entry, each with a workflow and without a version. Seeded apart (146: the words for the accepted entry alone; 147: for the removed entry alone), each row is caught.

### 2. One test for the faults 72, 73 and 67

It tells them apart. The test compares the whole text, and the three faults give three different texts, none of them the expected one: under 72 the second table loses the rows of `alpha`; under 73 only the second table changes its order; under 67 both tables do. So the test does not fail for one common reason.

Each part of the statement is also held on its own. I seeded three more faults that break one part each: 140 sorts only the first table by name, 141 sorts only the table of the pools by name, and 142 writes only the pools of the last space that has one. The test fails for each, with a text of its own for 140 and for 142. With two spaces, 141 gives the same text as 73, because sorting and reversing two rows are the same; both are wrong orders of the second table and both are caught, so a third space would add nothing that a statement asks for.

### 3. The 145 added lines

- The tests use the helpers that the module already has: the server on a socket in a temporary folder, the wait that is bounded by a count of passes, the writer that counts. No test waits for time, uses the network, or prints; a test that cannot go on uses `panic!`.
- Formatting and the linter are clean for the crate with its tests, for macOS and for the Linux target.
- Nothing in them reads as behaviour that the specification does not ask for.

## What I ran

All on macOS, at `6a0c237`.

- In the worktree: `cargo fmt --all -- --check`, clean; `cargo clippy -p pero-api --all-targets --locked -- -D warnings`, clean; the same with `--target x86_64-unknown-linux-gnu`, clean; `cargo test -p pero-api --locked --lib`, 124 passed, none failed.
- In the scratch copy of review 1, `target/cr1-152/copy`, brought to the new head by copying the one changed file of the crate, `crates/pero-api/src/tests/cli_commands.rs`, with a build folder of its own, `target/cr2-152/build`, offline, and only `-p pero-api`: the unit tests without a fault, 124 passed; then one run for each of the seven faults of P2-1 and for each of the eight faults that I added for this review (140, 141, 142, 145, 146, 147, 148, 149). In every one of the fifteen runs exactly one test failed, the one named above, and 123 passed.
- The two `git diff --exit-code` commands named at the top.
- The folder `.pero` in the home folder did not exist before and does not exist after.

No command was chained with `;`.

## What I did not verify

- **The whole `scripts/check.sh` at `6a0c237`.** The main session asked for no whole run for a change of one test file unless I found a reason, and I found none: the commit changes one file that is compiled only into the unit test program of `pero-api`, and I ran the three parts of the check that such a change can turn red (formatting, the linter, the tests of that program). The developer reports the whole check green with 4376 tests, which is the 4371 of my run in review 1 and the five new ones. The integration step and the publish step run it whole again.
- **The frozen target `cli`.** Neither the product code nor the frozen tests changed since my runs of review 1, so I did not run it again.
- **The developer's own forms of the seven faults.** I ran mine; the outputs under `target/dev2-152/` were not read.
- **Linux itself.** Only the lint for the Linux target, as before.
- Everything that code review 1 lists under point 8 stays unknown until 166.

## Left under `target/`

All ignored by git, none in the source tree; only `rm` removes them.

- `target/cr2-152/out/`: the output of the runs of this review, about 250 kB.
- `target/cr1-152/`, as code review 1 left it, about 60 MB, with two changes in `target/cr1-152/copy/`: the test file of the new head, and eight more faults behind the switch in `crates/pero-api/src/cli/daemon.rs` and `crates/pero-api/src/cli/mod.rs`. All faults are switched off.

The build folder `target/cr2-152/build/` was cleared with `cargo clean` (3076 files, 664.5 MiB) and is gone. `cargo clean` was not run on the worktree's own `target`; the two lint runs for `pero-api` alone added check output there.
