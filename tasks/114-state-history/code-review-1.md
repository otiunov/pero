Verdict: approved

# Code review 1 of 114-state-history

Reviewed: `git diff origin/main...HEAD` at d68b1a2 (main and origin/main are 030dc41, the merge base), against `spec.md` (approved in design review 2), `test-cases.md`, the two design reviews, `notes.md`, the section of 114 in `docs/open-questions.md`, the rules L1 to L5 and G3 of 110, and `CLAUDE.md`.

No P0, no P1 and no P2 is open. Four P3 findings go to the backlog; all four are about tests and text, none about the behaviour of the listing.

The code does what section 7 says, statement by statement. That is not taken from the report: a naive implementation of my own, written from sections 6 and 7 and not from the product code, gave the same page as the product for 29 041 queries over 112 generated data roots, each asked outside a runtime and on one (58 082 calls, no difference), and the scenes that a static root cannot show were staged between the pass and the examination of one call.

## 1. Findings

### P3, for the backlog

**1. P3. The test that carries “gone at the read” in its name never reaches the read.**

- Where: `crates/pero-state/src/file/history/tests.rs`, line 650, `a_document_that_is_gone_at_the_read_is_taken_as_nothing_there`; the branch it is named for is `crates/pero-state/src/file/history.rs`, lines 469 to 471.
- Against: HE2 (“or the file is gone at the read”), HE5 (“or a file that is gone at the read”); `notes.md`, “The unit tests”, which lists the test for reading 4.
- What is wrong: the test calls the document reader on a path at which nothing is, so the look already answers and the read is never made; its own comment says that the scene cannot be staged with the switch. No test executes the three lines that take a file which went between the look and the read as “nothing there”.
- Shown by: seeded fault M12 (that branch returns `NotAFile`): 64 of 64 unit tests and 62 of 62 frozen tests pass. By reading the branch is right in both modes.
- What resolves it: a name that says what the test checks, or a way for the test build to make one read find nothing after its look.

**2. P3. HF4 gets its verdict only on Linux, and the log of the Linux check cannot show that it did.**

- Where: `crates/pero-state/src/file/history/tests.rs`, lines 495 to 516 (case 53) and 564 to 577 (`a_name_that_is_not_utf_8_is_written_with_the_replacement_character`); `crates/pero-state/src/file/io.rs`, line 264.
- Against: HF4; case 53 of `test-cases.md` (“its first verdict is the Linux check of the pull request”); design review 1, finding 4, which asked for a case that gives the name conversion of the helper its bytes without a file.
- What is wrong, in two parts. (a) The comment of case 53 says “it is no silent pass”, but the line `case 53 DID NOT RUN and gives no verdict` is printed by a passing test, and Cargo shows the output of a passing test only with `--nocapture`: in `scripts/check.sh` the test is one more `... ok`, here and on Linux, so a green check does not say whether the case ran. (b) The second test checks `OsStr::to_string_lossy` of the standard library and the name rules of the layout on texts that are already converted; it calls nothing of the helper, so on the Mac no test executes what the product does with such a name.
- Shown by: `cargo test -p pero-state case_53` prints `ok` and no such line (`target/cr1-114/case53-default.log`); with `-- --nocapture` the line is there. Seeded fault M13 (`each_entry` leaves out a name that is not UTF-8, as the helper `list` of 110 does): 64 unit tests and 62 frozen tests pass on the Mac.
- What resolves it: let case 53 fail, not return, when `pero_platform::Platform::current()` is Linux and the file system refuses the name, so that a green Linux check is a verdict; and give the conversion a private function of its own that a test can hand bytes to. By reading, the expected values of case 53 follow from the code, also those that the test adds to the case: the same page asked of the space, a workflow folder with such a name (the count 2, the least path first) and a marker with such a name.

**3. P3. One unit test builds a current-thread runtime by hand.**

- Where: `crates/pero-state/src/file/history/tests.rs`, line 1059, `the_page_is_the_same_on_a_runtime_and_outside_one`.
- Against: `CLAUDE.md`, “Async runtime” (“Async tests use `#[tokio::test(flavor = "local")]`”; the binary runs on one `LocalRuntime`).
- What is wrong: the test drives `list_runs` with `tokio::runtime::Builder::new_current_thread()`, which is not the runtime of the product. The reason is plain, it needs a call outside a runtime and one on a runtime in one body, and what it shows holds on both kinds; the frozen case 76 covers HT6 on the local flavor. A `LocalRuntime` built by hand would keep the test and the decision.

**4. P3. No empty line between the last entry of 114 and the next heading.**

- Where: `docs/open-questions.md`, line 420: `## 121-wrapper-logs` follows the entry DV2 directly. The merge of main (46aff83) left it so; the two entries of the developer were added above it. Every other section of the file is set off by an empty line.

## 2. The ten points of the main session

1. **Nothing is written or removed (HG5).** Sound. `history.rs` calls three helpers and no other: `Io::inspect` (five places), `Io::each_entry` (three) and `Io::read` (one); it has no call of `std::fs`. The added lines of `io.rs` are `each_entry`, which calls `fs::read_dir`, `DirEntry::file_type` and `DirEntry::file_name` and nothing else, and the test-only `calls()`. The added lines of `layout.rs` build texts. The one read of the listing is in `listed_document`, which is called with `RUN(r)` and `CONTEXT(r)` only: no marker is opened, its name is read from the listing. Probed: a picture of every generated root, with the kind, the bytes, the mode and the modification time of every entry, the folders included, was the same before and after all calls on it, for 112 roots.
2. **No link is followed below the data root (HF5).** Sound. By reading: every listing follows a look (`symlink_metadata`) or the kind of an entry of a listing of the same call, and every read follows a look that gave a regular file. Probed in `target/cr1-114/roots/links` (`links.log`): a link in place of a space folder, of a workflow folder, of a run folder, of `run.json` and of `context.json`, each leading out of the data root to documents that name the very address and would be listed if the link were followed; a marker that is a link; a link that leads to itself at a run folder, in a workflow folder, at a space folder, at `runs` and at `active`; a dangling link; a link to `/`; `runs` and `active` as links to folders. No run behind a link was listed in either mode or scope, and every page agreed with my reference. The generated roots hold the same kinds of links. The data root itself behind a link is listed (110, F2).
   - One thing to know, inside HF5: a run folder that is swapped for a link after the pass and before the examination is followed (scene R6), because in the history mode the run folder is known from the listing and not looked at again (section 6). HF5 says that such a swap is not noticed; the window is the length of the pass, not of two system calls.
3. **Order and paging.** Sound. `after` is exclusive and compared by `list_order` alone, `next` is exact, a full page reports only the unlisted candidates that do not follow `next`, a cut page names the last member of the window and can hold exactly the limit. The differential run (`diff-final.log`): 29 041 queries over 112 roots, scopes of one workflow and of sets of spaces, both modes, limits 0, 1, 2, 3, 10, 50, 500, 501 and `u32::MAX`, cursors that name a run, no run, and an address outside the scope; 3 402 full pages, 137 cut pages, 24 427 last pages and 1 075 errors of the call; 2 324 walks with mixed limits, in which the pages together held every listed run and every unlisted candidate once and in order and every page reported the same `foreign` (HO8, HF2). Run ids repeat across workflows and spaces in the roots, so page boundaries fall inside runs of one start time. Staged between the pass and the examination of one call, on a runtime (`races-final.log`): run folders renamed away, also to a dot name as 113 is told to do (passed over, HC2); a run state and a context taken away while the folder stays (`NoRunState`, `NoRunContext`, HC3); a run made after the pass (not in the page, in the next call); in the active mode a run folder gone (unlisted), a run finished (passed over) and a marker gone; 34 runs of one window gone, which cuts a page in a root without damage and lets the walk go on (D7).
4. **`unlisted` and `foreign`, DV1 and DV2.** Sound. The generated roots hold twenty kinds of damaged run, among them every one that sections 5.3 and 7 name, and each came back with the reason, the path and the kind of document that the reference expects; no damaged run failed a call or hid a sound one.
   - DV1 is the simplest decision: the helper hands a name on as text only, and `first` is “the least by the order of the bytes of the path”, which is that text.
   - DV2 contradicts nothing: it is HR1 read to the letter for the two things no test can stage. What a folder that may not be read does is not DV2 but D15 and A11, and it is what the specification asks for. Probed with modes (`links.log`, scenes P1 to P6): a workflow folder that may not be listed fails the listing of its own workflow and of every set of spaces that holds its space, with `ListFolder` and its path; another workflow of the same space, asked for alone, and another space are listed; in the active mode nothing fails, the run is unlisted with `Storage(Inspect)`. A run folder or a document that may not be read makes one run unlisted. A11 is marked for the person.
   - One difference between file systems, inside HR1 and HE6: a workflow folder that may be listed and not entered (mode 0444) is listed on APFS, where the kind comes with the name, and each of its runs is unlisted; on a file system that gives no kind with the name the question for the kind is refused and, by DV2, the call fails with `ListFolder`.
5. **Tokio.** Sound. `tokio::` is named in product code in `file/blocking.rs` (`Handle`, `JoinError`) and in the field of `ListRunsError::Worker`, nowhere else. The helper takes `Handle::try_current()` and calls `spawn_blocking` on that handle; without a runtime it runs the work in place. The closure owns a copy of the layout and of the query; the `Send` bound is on that closure, not on a caller, and the future of `list_runs` is not `Send`. Features: `rt` for the crate, `macros` and `rt` for its tests (`cargo tree -p pero-state -e features`, `tree.log`); `cargo tree --locked -p pero-state --edges normal --depth 1` gives the four lines of case 82; the lock gained the one line `"tokio",`. A panic of the task is a `JoinError` (unit test); a runtime that was shut down gives `Err(Worker)` with a cancelled cause at the first poll, no panic and no wait (scene R8); 200 futures dropped after their first poll changed nothing and the next call gave its page (R7). On a runtime the first poll is pending and the poll after the pass has finished is ready: nothing waits after the pass (HT2).
6. **Cost.** Sound. The counts of the cases 66 to 72 hold. One folder of 100 000 run folders, the newest 600 with documents (`target/cr1-114/big`, `big-time.log`, release build, warm cache, five calls outside a runtime and five on one for each query, on a machine that other sessions kept busy): a page with the limit 50 took 58 to 67 ms, with one call of 140 ms, and a page with the limit 1 took 54 to 70 ms, so beside the names only the documents of the page are read; the same page asked of the whole space took 57 to 63 ms, with one call of 128 ms; the limit 500 took 81 to 209 ms; the active mode 13 to 72 microseconds. The whole process, with all fifty calls, had a peak resident size of 3.5 MB: nothing grows with the names.
   - The selection is a sorted vector: an address that enters costs a shift of up to the window. In the order that APFS lists a folder few addresses enter. On a file system that lists a folder oldest first every entry enters at the front: timed on a copy of the selection (`selection.log`), 100 000 offers cost 16 to 20 ms for the windows of the limits 1 and 50 and 61 ms for the largest window, against 0.3 ms newest first and 1 to 8 ms scattered. It runs on the blocking thread and is linear in the entries, as HB5 says; a heap would take it away if 301 ever shows it.
7. **Nothing public of 110 and 111 changed (HX5).** Sound. `lib.rs` re-exports every name it did and adds the nine of section 5; `error.rs` has one added hunk at its end; `store.rs`, `workflow_store.rs`, `file/workflows.rs` and its tests and `file/tests.rs` are not in the diff; `file.rs` gained two module lines and `FileStore` no member. `Layout: Clone`, `each_entry`, `calls`, the three paths and the three name functions are `pub(crate)`.
8. **Code rules.** Sound. No `unwrap`, `expect`, `panic`, `todo!`, `unimplemented!`, `unreachable!`, no index, no slice and no plain arithmetic in the new product code: the two additions saturate, `unwrap_or` stands for a conversion that cannot fail. The two enums have the variants, fields, messages and sources of section 5.3 and are not `#[non_exhaustive]`. No clock, no `cfg(target_os)`, no `unsafe`.
   - The two `eprintln!` calls: there is no `allow` for them, in the crate or anywhere. `clippy::print_stderr` is denied for the workspace in the root `Cargo.toml`, and `clippy.toml` sets `allow-print-in-tests = true` for every test of the workspace; both files date from the setup and from 010 and are not in this diff, and tests of `pero-api` and of the acceptance crate print in the same way. “Library crates never print” is kept: `tests.rs` is compiled only under `cfg(test)`. What the two lines are worth is finding 2.
9. **The unit tests.** Each case of kind U is there and tests what it says: 41, 42 (two tests), 43, 53, 63 (two tests), 64, 66 to 73 and 75 (two tests); 34 new tests, 64 in the crate. The HE7 test fails for a store that compares the times: seeded fault M1 (the start times of the two documents) and M2 (the start time of the state against the run id), each failed exactly `he7_the_times_of_the_two_documents_and_of_the_run_id_are_not_compared`. No test sleeps, reads a clock, opens a socket, or sets anything that the process shares: the switch is a member of one store value, and each test has a temporary folder of its own. Findings 1 to 3 are what I found in them.
10. **The frozen tests and the specification.** Nothing in the code is bent toward a test: every branch of `history.rs` is a statement of section 7, and the three things in which the frozen tests assert more than their cases (the whole page, the unchanged tree, the kind of a damaged document) follow from HO4, HO5, HO7, HG5, HE2 and HE5.

## 3. The cases of kind R

| Case | Result |
| --- | --- |
| 8 | Holds: no clock, process, signal, log or print; of a run only the two documents are opened; no marker is opened; `FileStore` has no new member |
| 54 | Holds: the count is `saturating_add`; `first` is replaced only by a path that is less as a `String`, which is the order of its bytes; a foreign entry becomes a text and nothing else |
| 74 | Holds: a workflow folder is streamed, one address is reused for its entries and the selection never passes its size by more than one; every folder of the scope is listed once; the workflow names of one space are kept; a folder that is gone at `read_dir` gives no entries; an entry whose kind is asked and that is gone is passed over; the active mode lists `active` alone |
| 79 | Holds: every look and listing of the pass is inside the closure given to `off_thread`; the empty set returns before the helper; after the one `.await` there is none; `JoinError` becomes `Worker` |
| 85 | Holds: the manifest is the one of section 4; `lib.rs` has no public module, the names of section 5, and the documentation that L1 asks for |
| 86 | Holds |
| 87 | Holds: every path is built in `layout.rs`, every file operation goes through `Io`, no public signature holds a `Path` |

## 4. The seeded faults

Each fault was written into one source file, run against the unit tests of the crate, the frozen target `state_history` and my differential run over 30 roots, and taken back with `git checkout -- <file>`; the logs are in `target/cr1-114/mutants/`.

| Fault | Unit tests | Frozen tests | Differential run |
| --- | --- | --- | --- |
| M1: the start times of the two documents are compared | 1 fails (the HE7 test) | pass | 1 250 differences |
| M2: the start time of the state is compared with the run id | 1 fails (the HE7 test) | pass | 1 339 differences |
| M5: a run folder that is gone at the examination is reported | 2 fail (case 63 and the test of finding 1, whose second half checks this) | pass | none; scene R1 covers it |
| M6: the pass never leaves the calling thread | 2 fail (case 75 and the panic test) | pass | none |
| M7: one more look for every workflow folder of a space | 1 fails (case 68) | pass | none |
| M9: the selection keeps an address twice | 1 fails (case 73) | pass | none |
| M16: a folder on the way is remembered also when it is no folder | pass | 1 fails (case 31) | 353 differences |
| M12: a file that is gone at the read is reported | pass | pass | none: finding 1 |
| M13: a name that is not UTF-8 is left out | pass | pass | none: finding 2 |

## 5. The report of the developer against the tree

- The files, their sizes, the manifest, the lock and the untouched files are as reported (`git diff --stat`, point 7).
- 64 unit tests, 34 of them new; `state_history` 62 of 62 in `scripts/check.sh` and in each of the eight seeded runs whose fault it could not see; no test was seen to pass only sometimes, on a machine that other sessions kept busy the whole time.
- `scripts/check.sh`: green, “all checks passed”, 1 847 tests passed, 0 failed, 0 ignored, no warning (`target/cr1-114/check.log`).
- The freeze: `git diff --exit-code e4077e96a12caf85a6f1c62e28bde6ced52785f0 HEAD -- tests/acceptance/tests/state_history` is empty, and the branch changes exactly those 14 files under `tests/acceptance/`.
- `docs/open-questions.md`: the commit of the developer adds exactly the two entries DV1 and DV2, and their text says what the code does. The file is in section 11 of the specification under the designer; `CLAUDE.md` asks every session to record an assumption there. No finding beyond finding 4.
- Case 53 gave no verdict here, as reported: with `-- --nocapture` it prints `case 53 DID NOT RUN and gives no verdict: … (Macos) … Illegal byte sequence (os error 92)`.
- `cargo clippy -p pero-state --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.

## 6. What was run

All on macOS (Apple silicon, APFS), with the pinned toolchain, offline, long runs under an alarm, output in `target/cr1-114/`.

- `scripts/check.sh`, once, on d68b1a2.
- The two `cargo tree` commands of point 5 and the Linux-target linter for the crate.
- A scratch crate of my own, `target/cr1-114/probe/` (a workspace of its own with a copy of the lock file; it uses `pero-state` and `pero-contracts` by path), built in release into `target/cr1-114/build/`: the naive reference, the generator, the differential run, the scenes with links and modes, the staged scenes, the large folder and the timing of the selection. Its first differential run stopped on a fault of my own generator, which wrote a marker before it had chosen what sits at `active`; that says nothing about the product.
- Nine seeded faults (section 4). After the last one `git status --porcelain` and `git diff` are empty.

## 7. What was not run

- Anything on Linux, beyond the linter for that target. The Docker daemon of this machine is not running and I did not start it. So case 53 has no verdict yet (finding 2), and assumption A15 is untested on Linux, as before.
- Nothing with a cold cache, and no measurement of the daemon itself: the store is not reachable through the socket before 151.
- The two refusals of DV2 that no test can stage, and the branch of finding 1, were checked by reading only.

## 8. What is left behind

Everything is below `target/cr1-114/` in the worktree, which git ignores; it goes with `cargo clean` in the worktree or with the worktree. Nothing was deleted, by `rm` or in any other way: where a scene needed a run to go away, the probe renamed its folder into a folder beside the data root. The modes that the scenes P1 to P6 changed were put back by the probe, and I checked that.

| Path | What | Size |
| --- | --- | --- |
| `target/cr1-114/big/` | The one large tree: one workflow folder with 100 000 run folders, the newest 600 with two documents each | 4.7 MB, 101 205 entries |
| `target/cr1-114/roots/diff2/` | The 112 generated data roots, each with the folder `outside` that its links lead to | 66 MB, 28 177 entries |
| `target/cr1-114/roots/diff/` | Five roots of the first run, the last one half made | 2.6 MB |
| `target/cr1-114/roots/links/`, `roots/races/`, `roots/races-final/` | The scenes with links and modes, and the staged scenes with their parked folders | small |
| `target/cr1-114/probe/`, `mutant.sh` | The scratch crate and the script of the seeded runs | 96 KB |
| `target/cr1-114/build/` | The build output of the scratch crate | 100 MB |
| `target/cr1-114/mutants/` | The diff and the logs of each seeded fault | 51 MB |
| `target/cr1-114/*.log` | `check.log`, `tree.log`, `links.log`, `races.log`, `races-final.log`, `diff-1.log` to `diff-3.log`, `diff-reuse-clean.log`, `diff-final.log`, `big-gen.log`, `big-time.log`, `selection.log`, `clippy-linux.log`, the two logs of case 53 and the build logs of the probe | small |

The build output of the worktree in `target/debug/` and `target/x86_64-unknown-linux-gnu/` was rebuilt several times and stays for the next session. No process of mine is left: `pgrep -fl 'pero_state-|state_history-|cr1-probe'` shows none with the path of this worktree.
