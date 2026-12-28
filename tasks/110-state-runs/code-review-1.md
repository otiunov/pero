Verdict: approved

# 110-state-runs: code review 1

Reviewed at head `77c4741`: the local diff `git diff origin/main...HEAD` (merge base `17cfe88`), and in it the product code of the last commit, `git diff 9694bbe 77c4741`: `crates/pero-state/` (`Cargo.toml`, `src/lib.rs`, `store.rs`, `error.rs`, `file.rs`, `file/layout.rs`, `file/io.rs`, `file/tests.rs`), `Cargo.lock` and the notes. Read against `spec.md`, `test-cases.md`, `design-review-1.md`, `notes.md`, `CLAUDE.md`, and the code of `pero-contracts` and `pero-platform` that the crate calls.

No P0, P1 or P2 finding. Eleven P3 findings follow, for the backlog. The code does what every numbered statement of the specification says; nothing in it is bent to a test, and nothing was found that the specification does not ask for.

main is one commit ahead of the merge base (`74ca573`, task 016). A trial `git merge-tree --write-tree HEAD origin/main` reports no conflict; it changes no branch and no file. The publish step still has to merge and run the check.

## What was checked by running

All on macOS with the pinned toolchain, each with a time limit; the outputs are under `target/review-110-c1/`. Nothing ran on Linux; the Linux target was linted.

| Check | Result |
| --- | --- |
| `scripts/check.sh` | exit 0, “all checks passed”. 769 Rust tests passed, 0 failed: among them 76 of `state_runs`, 43 of `skeleton`, 12 unit tests of `pero-state`. No line with a warning in the Rust part, so no unused dependency |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked` | exit 0 |
| `cargo test -p pero-state --locked` | 12 passed, 0 failed |
| `cargo test -p pero-acceptance --locked --test state_runs` | 76 passed, 0 failed |
| `git diff --exit-code 9694bbe3aecbe4d75945bd42d1fbe6cf8c97607a HEAD -- tests/acceptance/` | prints nothing, exit 0 |
| `cargo tree --locked -p pero-state --edges normal --depth 1` | exactly `pero-contracts`, `pero-platform`, `thiserror` |
| `git diff origin/main...HEAD -- Cargo.lock` | 7 added lines: `"pero-state",` in the entry `pero-acceptance`, and the dependency list of the entry `pero-state` (`pero-contracts`, `pero-platform`, `tempfile`, `thiserror`). No new package, no changed version |
| `git diff --name-only origin/main...HEAD` | 26 paths, each one of section 11 of the specification or one that its section 3 gives to the acceptance test author. Commit `77c4741` touches only `crates/pero-state/**`, `Cargo.lock` and `notes.md` |
| `cargo doc -p pero-state --no-deps` | no warning; with `--document-private-items` one warning (finding 10) |

## The ten points of the main session

**1. The frozen tests.** Unchanged since `9694bbe`, and all 76 pass. The code was read against the specification first and against the tests second: where a test pins a detail (a file at `active` gives `CreateFolder` before the id is taken, case 30; a file at a step folder gives `Write`, case 49), the specification says the same (N5, N7, W10, and its section 8), and the code gets there by two different helpers, `create_folders` and `create_folder` (`file/io.rs:100`, `:114`), not by a special case.

**2. The write order.** Read side by side with N5, N7 and W4. `FileStore::create` (`file.rs:142–164`) and `write_new_run` (`file.rs:169–189`) do exactly twelve file operations for a run with two steps, in the order of N5: the workflow folder with its parents, `active`, the run folder alone, the marker, `workflow.yaml`, `context.json`, `steps`, then folder and state per step, and `run.json` last. `write_run` (`file.rs:192–215`) writes `run.json`, then removes the marker, then ends the ownership.

What the next store value finds when the process dies:

| The process dies | On disk | `active_runs` | `run_state` | `take_run` |
| --- | --- | --- | --- | --- |
| `create`: in or after the workflow folder or `active` (`:144`, `:147`) | some of `runs/<space>/<workflow>` and `active`, all empty | not listed | `None` | `NotActive` |
| after the run folder (`:149`), or inside the marker write before its rename (`:155`) | the empty run folder, at most `.<marker>.tmp` in `active`; the id is taken | not listed: the temporary name is no marker name | `None` | `NotActive` |
| after the marker, anywhere up to the rename of `run.json` (`:155` to `:188`) | the marker, the run folder with a part of its files, no `run.json`, at most one temporary file | listed | `None` | `Leftover`, and the marker goes |
| after the rename of `run.json` (`:188`) | the whole run and its marker | listed | the state | `Taken` |
| after a storage failure of a step 5 to 8, before or in the removal of the marker (`:160`), or the removal fails | as the third row | listed | `None` | `Leftover`; the store that failed does not own the run, so it clears the marker the same way |
| after that removal | no marker, the run folder with what was written; the id is taken | not listed | `None` | `NotActive` |
| `write_run`, a status that is not finished, around the rename (`:207`) | the old or the new state, the marker | listed | old or new | `Taken` |
| `write_run`, finished, before the rename | the old state, the marker | listed | old | `Taken` |
| after the rename, before the removal (`:211`) | the finished state, the marker | listed | finished | `Taken`; writing the state again removes the marker (K2) |
| after the removal | the finished state, no marker | not listed | finished | `NotActive` |
| `write_step` for a new key, after the step folder (`:238`), before the rename (`:240`) | a step folder without `state.json` | unchanged | unchanged | unchanged; `step_states` leaves the key out, `step_state` is `None` (K3) |
| `take`, between the look at `run.json` (`:340`) and the removal (`:341`) | the marker, no `run.json` | listed | `None` | `Leftover` again |

The marker is removed in three places and nowhere else: `file.rs:160`, after `write_new_run` returned an error, which it does only when an operation failed, and `run.json` is its last operation, in a folder that this call created, so there is no `run.json`; `file.rs:211`, after the finished `run.json` was written at `:207`; `file.rs:341`, when nothing is at `run.json` at `:340`. So a run that exists and is not finished cannot lose its marker, and inside one process no task sees a state in between, because no method waits. The order is also held by tests: of the deliberate faults of point 10, every one that changes an order of N5, N7 or W4 fails case 32, 33 or 84 (marker after the files, `run.json` before `steps` or first, context before the copy or after the step states, all step folders before the first state, `active` before the workflow folder, the run folder before `active`, the marker removed before the finished state, the ownership ended before the removal).

**3. The three orders without a case.** All three are as the specification says, and each has a unit test that a fault fails.

- W7, `NotOwned` before `Encode`: `file.rs:227–233`; `a_step_state_of_another_format_is_not_owned_for_a_store_that_does_not_own_the_run` calls a new store and the owner and compares the tree. The swapped order fails this test and no other.
- N3, the step states before the run state: `file.rs:127–131`; `a_step_state_of_another_format_is_reported_before_the_run_state`. The swapped order fails this test and no other. The other neighbour pair of N3, the context before the step states, is not held by any test: finding 3.
- N2, a double fault in one element: the run id is compared first, so the element gives `StepMismatch` (`file.rs:93–107`); `a_step_state_with_two_faults_is_reported_for_its_run_id`. The choice is sound and contradicts no statement. It is the order of the sentence of N2. A state that names another run is not a state of this run, so “the step has two states in the new run” would be untrue of it, while `StepMismatch` names the real fault and carries the foreign run id. A caller who repairs what is reported arrives at the same end either way (case 23 repairs the run id and then meets `DuplicateStep`). And the key of a foreign element never enters the set of seen keys. The specification should say it, with one clause in N2: finding 1, P3.

**4. The cases of kind U and the failure switch.** Each of the six named tests checks its case.

| Case | What the test asserts |
| --- | --- |
| 32 | `Fault::From(n)` for n = 1 to 12, each in a fresh folder: the error has the variant and the path of operation n, from a table of the twelve operations written by hand in the order of N5; the names below the root are exactly what the first n − 1 operations create; the marker exists exactly for n > 4; no `run.json`; nothing of the run folder without the marker. A new store: `run_state` is `None`, `take_run` is `Leftover` with a marker and `NotActive` without, the marker is gone afterwards. `From(13)` succeeds, which proves the count |
| 33 | `Fault::At(n)` for n = 5 to 12: the variant and the path of operation n; no marker; the names are those of the first n − 1 operations without the marker; no `run.json`; on the same store `take_run` is `NotActive`, `run_state` is `None`, a write is `NotOwned` |
| 50 | `From(3)` on `write_step_state` after a creation without steps: `Write` with the path of `state.json`; the step folder exists and is empty; `step_states` is empty, `step_state` is `None` |
| 84 | `From(1)`: `Write`, and a new store finds the marker and the `Queued` state. `From(2)`: `Remove` with the path of the marker, the failing store still answers `Owned`; a new store lists the run, takes it, reads the finished state, writes it again, and then the marker is gone and the run is `NotActive` |
| 85 | `At(3)` on `take_run` for a marker made by hand: `Remove` with the path of the marker, which is still there; the second call is `Leftover`, which also shows that the first one took no ownership |
| 86 | The name for two names of 64 characters has 160 bytes and reads back as its run; the name of `R1` reads as `R1`; the seven file names of case 71 read as no run. For the two names of case 71 that are a folder and a link the test asserts the opposite of the text of the case: finding 9 |

In the fault run every one of the twelve unit tests fails for at least one fault.

The switch is two `Cell` members of `Io` (`file/io.rs:71–74`), and `Io` is a member of the store value (`file.rs:32`), made by `Io::default()` in `FileStore::new`. It is not shared by the process: there is no `static` and no thread-local in the crate, and `the_failure_switch_belongs_to_one_store_value` runs two store values over one root. The two members, the type `Fault`, `set_fault` and `fails` are each under `#[cfg(test)]`, and each of the seven operations begins with one `#[cfg(test)] if let Some(source) = self.fails() { return Err(…) }` and then runs the same lines in both builds. Without `cfg(test)` the type `Io` is empty. Checked on the build: `target/debug/libpero_state.rlib`, the library the acceptance crate links, holds neither `set_fault` nor the message of the switch, and the unit test binary holds the message. The one trace in a build without `cfg(test)` is the word `Fault` in a doc comment: finding 10.

**5. The lint attribute.** One `#[expect(clippy::result_large_err, reason = …)]` on the private function `FileStore::create` (`file.rs:70–74`) is acceptable under the rules of the workspace, and it is not a finding against the developer. The sentence “a crate does not add an `allow` of its own” in `CLAUDE.md` belongs to the lint `async_fn_in_trait`. The workspace lint tables do not name `result_large_err`, no rule forbids a lint attribute with a written reason, and `pero-platform` carries such attributes where a rule names the exception. `expect` is the stricter form: when the lint stops firing, the attribute itself becomes a warning, which the check turns into an error, so it cannot outlive its reason. The claim behind it was measured in a scratch build: `size_of::<CreateRunError>()` is 136, `RunRef` 72, `ContentHash` 32, `WriteStateError` 120, and without the attribute the lint fires for the function and for the closure `encode` in it, on the macOS and, by the green Linux lint, on the Linux target.

The cause is the error type of the specification, 8 bytes over a threshold that is a rule of thumb; for a call that does a dozen file operations it costs nothing that can be measured. That is finding 2, P3, against the specification and not against the code.

What a later crate that meets `CreateRunError` should do: not copy the attribute. Through `RunStore::create_run`, an `async fn`, the lint does not fire. A crate that keeps the error wraps it in its own error enum behind a `Box` (`#[source] source: Box<CreateRunError>`), which keeps its own `Result` small and needs no attribute. If a second plain function ever has to return `CreateRunError` itself, that is the moment for one decision for the workspace, in a contracts task: shrink the variant in the specification, which changes frozen case 3, or set `large-error-threshold` in `clippy.toml`.

**6. The rules of the workspace.** All hold.

- One writer, atomic writes, no locks: the only function that writes a file is `Io::write` (`file/io.rs:131`), through `pero_platform::write_atomic`. The store writes the marker, `workflow.yaml`, `context.json`, `run.json` and `state.json`, and never a result, a log or an output folder. The only removal is `Io::remove_file`, called for a marker in the three places of point 2. No lock file, no file system event.
- No `unwrap`, `expect`, `panic`, `todo`, `unreachable` outside the tests; no `unsafe`; no `cfg(target_os)`. The `RefCell` of the owned runs is borrowed for one expression at a time, with no call back in between, so it cannot fail.
- Errors: five `thiserror` enums, no `anyhow`, no `Box<dyn Error>`, no `String` as an error, none `#[non_exhaustive]`; the failing path or run in the fields, the cause as `#[source]`, or `transparent` for the `StorageError`. The messages start in lower case, have no full stop and hold paths, names, run ids and hashes, never the content of a document.
- No printing and no logging; no clock, no time, no sleep; no process, signal, network, thread or environment variable. The owned runs are a `BTreeSet`, so not even the seed of a hash map is drawn.
- `RunStore` has no supertrait and no `Send` or `Sync` bound; no `allow` of `async_fn_in_trait`; every method of the file store works in place, with no `await`.
- After a restart: `FileStore::new` does no input or output. `Io::list` is called in two places, for `active` (`file.rs:318`) and for the folder `steps` of one run (`file.rs:298`); nothing lists `runs`, a space folder or a workflow folder (case 76).
- The interface: the trait and the values of `store.rs` are the text of section 5 of the specification, doc comments included. What is file-shaped in them is what the design decided and design review 1 accepted (D14, D16): the three path methods, which name local places, and the variants of the error enums.
- The manifest is the one of section 4. `src/lib.rs` has no public module and re-exports exactly the twelve names. No public signature holds a `Path` or a `PathBuf`. Every path is built in `file/layout.rs`; `file.rs` and `file/io.rs` build none.

**7. Paths built from names.** No value that the contract types allow can leave the data root, collide with another run or break the reading back of a marker name.

- A space name, a workflow name and a step id match `^[a-z0-9][a-z0-9_-]{0,63}$` (`pero-contracts`, `ids.rs`), their text is private, and every way to make one checks it (`new`, `FromStr`, `Deserialize`). A run id is 25 bytes of the shape `dddd-dd-ddTdd-dd-ddZ_` and four of `a` to `z` and `0` to `9`; `RunId::new` builds it from a `Timestamp`, whose years are 1970 to 9998, so it always has this shape and reads back. A step key is a step id, or one of five list names, a dot and a `u32` in its one decimal form.
- So no part holds a slash, none starts with a dot, none is empty, `.` or `..`, and all are ASCII in lower case, which also rules out two names that a file system without case would fold together.
- The marker name is three parts without a dot, joined by dots, and `.json`: it splits in one way, two runs never share one, and the ownership set, keyed by it, is keyed by the whole address. `run_of_marker_name` asks for the ending, exactly three parts, and the check of each type. The longest name is 160 bytes (case 86), its temporary name 166, below the 255 of a file name.
- A step key and its folder name are one to one, because `StepKey::from_str` accepts only the form that `Display` writes (no leading zero, no number beyond `u32`). A step named `on_failure` and the entry `on_failure.0` are two folders. A step named `output`, `steps` or `state` collides with nothing: the files of a step lie one level below its folder, and the names next to the step folders are only step keys.
- The longest parts: 64 bytes for a folder, `attempt-4294967295.result.json` with 30 for a file.

One remark that is no fault of the names: finding 11, a link put by hand at the path of a document.

**8. `Cargo.lock` and the dependencies.** As the table above says: two entries changed, no new package; `cargo tree` shows exactly the three crates.

**9. Checks.** The table above.

**10. Mutants.** A scratch workspace under `target/review-110-c1/mutants/`: a copy of the sources of the crate, the frozen target `state_runs` by path, and a script that puts one fault at a time into the copy and runs the 12 unit tests and the 76 acceptance tests against it. Nothing in `crates/` was touched, and the copy was compared with the sources before and after. No fault starts a process or sends a signal.

148 faults. 139 fail at least one test: 44 fail unit and acceptance tests, 81 only acceptance tests, 14 only unit tests. 2 do not compile. 7 pass unnoticed.

The 14 that only the unit tests catch are the points that only they can reach: `run.json` before `steps`, or first; the context before the copy, or after the step states; all step folders before the first state; the marker kept after a failed creation; the failure of that removal reported; the run folder removed after a failed creation; the ownership taken after a failed creation; `Encode` before `NotOwned` for a step state; the run state before the step states in N3; the double fault of N2 the other way; and two faults of a leftover whose marker cannot be removed.

Every case of kind A fails for at least one fault, except case 1, which the compiler checks.

The seven that pass unnoticed, with the statement each one breaks. In every one of them the code under review is right; what is missing is a test that would notice the fault.

| Fault | Breaks | Why no test notices | Finding |
| --- | --- | --- | --- |
| The step states are turned into bytes before the context | N3 | Case 22 has the context wrong with the run state, never with a step state; the unit test has a step state with the run state | 3 |
| The run ids of all step states are compared before the first key | N2, check 3 (“in their order”) | In cases 20 and 23 the foreign state comes before the duplicate | 4 |
| A store that is answered `IdTaken` owns the run | N6, D10, W1 | Case 25 asks the first store, not the second, after the answer | 5 |
| A run is owned when a run with the same run id is owned | W1, N8, D2 | No test writes a run of another workflow that has the id of an owned run | 6 |
| A step folder without a state ends the list | Q6, K3 | In case 64 the folder without a state is the last key; in case 50 it is the only one | 7 |
| A marker name may have a part after the run id | M2 | The name with four parts of cases 71 and 86 has no run id in the third place | 8 |
| A marker name need not end with `.json` | M2 | No name of cases 71 and 86 is a whole address without the ending | 8 |

The first is in a point that only a unit test of the developer covers. The other six break statements that have acceptance cases; those tests are frozen, so the gap is a finding about the tests, and each can be closed by a unit test in the crate without a change of a frozen file.

## Findings

All are P3.

1. **P3. N2 does not say which error an element with two faults gives.** `spec.md` N2, check 3; `crates/pero-state/src/file.rs:93–107`; design review 1, finding 9 (c). The code compares the run id first, so the element gives `StepMismatch`, and a unit test holds it. The choice is sound (point 3). For the designer, at the next pass over the specification: add to N2 that within one element the run id is compared before the key.

2. **P3. The error type of the specification is larger than the linter’s limit.** `spec.md` section 5.4 (`CreateRunError::HashMismatch`); `crates/pero-state/src/file.rs:70–74`; `CLAUDE.md` “Technical decisions” (a decision shared by the workspace is taken once). The type is 136 bytes and the limit of `clippy::result_large_err` is 128, so the one plain function that returns it carries an `expect` with a reason. That is acceptable here (point 5). For the backlog: record once what a crate does that meets this lint, box the error in its own enum, and decide in a contracts task whether the variant shrinks or `clippy.toml` sets the threshold, before a second attribute of this kind appears.

3. **P3. The order “context before step states” of N3 has no test.** `spec.md` N3; `crates/pero-state/src/file.rs:126–131`; `crates/pero-state/src/file/tests.rs:464`; `test-cases.md` 22. The unit test added for design review 1, finding 9 (b), holds “step states before the run state”; a creation that encodes the step states before the context passes all tests. For the developer: one more assertion with the context and a step state both at the format 2, expecting the kind `run context`.

4. **P3. “The elements, in their order” of N2 has no test.** `spec.md` N2, check 3; `crates/pero-state/src/file.rs:93–107`; `tests/acceptance/tests/state_runs/creating.rs`, cases 20 and 23, frozen. A creation that compares all run ids before the first key passes all tests. A list with a duplicate before a foreign state (`fetch`, `fetch`, then `publish` of another run) must give `DuplicateStep`; a unit test in the crate can hold it.

5. **P3. No test asks who owns a run after `IdTaken`.** `spec.md` N6, D10, W1; `crates/pero-state/src/file.rs:149–152`; `tests/acceptance/tests/state_runs/creating.rs:541`, case 25, frozen. A store that takes the ownership when it is answered `IdTaken` passes all tests. A unit test: a second store value is answered `IdTaken`, and its `write_run_state` for that run is then `NotOwned`.

6. **P3. No test holds that the ownership belongs to the whole address.** `spec.md` W1, N8, D2; `crates/pero-state/src/file.rs:57–67`; cases 27, 36 and 46, frozen. A store that looks only at the run id passes all tests. A unit test: the store owns a run and writes a run with the same id in another workflow, which nobody created, and is answered `NotOwned`.

7. **P3. “Left out” and “ends the list” are not told apart for a step folder without a state.** `spec.md` Q6, K3; `crates/pero-state/src/file.rs:308–312`; `tests/acceptance/tests/state_runs/reading.rs:523`, case 64, frozen; `crates/pero-state/src/file/tests.rs:313`, case 50. In both cases the folder without a state is the last key or the only one. A unit test: a run with the step `publish`, an empty folder `fetch` made by a failed write as in case 50, and `step_states` still returns the state of `publish`.

8. **P3. Two forms of a name that is no marker name are not tried.** `spec.md` M2, D7; `crates/pero-state/src/file/layout.rs:123–137`; cases 71 (frozen) and 86. A reader that accepts a fourth part after a valid run id, or a whole address without `.json`, passes all tests. Two more names for the unit test of case 86: `team.x.2026-12-10T03-00-02Z_k7f2.y.json` and `team.x.2026-12-10T03-00-02Z_k7f2`.

9. **P3. The text of case 86 is wrong for two names, and the notes do not say that the test departs from it.** `test-cases.md` 86 and 71; `spec.md` M2; `crates/pero-state/src/file/layout.rs:184–187`; `notes.md`, “Departures from the specification”. The case says that none of the names of case 71 reads as a run. Two of them, the folder `team.y.….json` and the link `team.z.….json`, are valid marker names that M2 leaves out by their kind, and frozen case 71 expects exactly that. The unit test asserts, correctly, that these two read as runs. For the designer: case 86 should say “the seven file names of case 71”.

10. **P3. A doc comment links to a type that exists only in a test build.** `crates/pero-state/src/file/io.rs:4`; `spec.md` L4 (nothing of the switch exists in a build without `cfg(test)`). The module documentation says “see [`Fault`]”. `cargo doc -p pero-state --no-deps --document-private-items` warns `unresolved link to Fault`; the check does not build the documentation of private items, so it stays green. For the developer: write the name as plain code text, or move the sentence into the documentation of the `cfg(test)` items.

11. **P3. A link at the path of a document is read through, but looked at as itself.** `spec.md` Q1 (“exactly when nothing exists at the path”), Q4, T1 (step 3); `crates/pero-state/src/file/io.rs:173` and `:190`. `Io::inspect` follows no link, as T1 asks for the marker, and `Io::read` follows one. A link that leads nowhere at the path of `run.json` makes `take_run` answer `Taken` while `run_state` returns `None`. The store makes no link, so only a person can build this, and the specification says nothing about links at the path of a document. For the designer: one sentence in Q1, and a line in the note for 212 that `None` after `Taken` must not be taken for impossible.

## Leftover

In the task worktree, all under the ignored folder `target/`; no `rm` was run.

- `target/review-110-c1/`, 3.8 MB: the outputs of the checks (`check.log`, `clippy-linux.log`, `build.log`, `test-state.log`, `test-accept.log`, `tree.log`, `doc.log`, `doc-private.log`) and the scratch workspace `mutants/` (two manifests, a lock file, the baseline copy and the working copy of the sources of the crate, `mutants.py` with its `__pycache__`, `results.json`, four run logs, one log per fault in `logs/`, and the size probe `accept/tests/size.rs`). Its build output, 860 MiB after the first run and about 350 MiB after each of the two later ones, was removed each time with `cargo clean --manifest-path target/review-110-c1/mutants/Cargo.toml`.
- `target/doc/`, 2.8 MB: the documentation of `pero-state`, built for finding 10.

Both go with the next `cargo clean` of the worktree or with the worktree itself. No process was left running: this review started only `cargo`, the check script, `python3` for the fault script and the test executables, which ended by themselves.
