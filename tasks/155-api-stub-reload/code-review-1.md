Verdict: approved

# Code review 1 of 155-api-stub-reload

Reviewed: the local diff `origin/main...HEAD` of the branch `task/155-api-stub-reload` at `f83adf7` (main `040a26c`, already merged into the branch), against `spec.md`, `test-cases.md`, rules B38 to B41 and M4 of `tasks/016-contracts-api-workflows-daemon/spec.md`, the faults of `tasks/023-contracts-reload-faults/spec.md`, and `CLAUDE.md`. The developer's commit changes eight files of `crates/pero-api/src/` and `notes.md`, and nothing else.

No P0, P1 or P2 finding is open. Eight P3 findings go to the backlog.

## Findings

### P3

1. **P3. `crates/pero-api/src/stub/mod.rs:985-987`, SF3.** The second paragraph of the doc comment of `Stub::snapshot` still says that the snapshot equals the seed "as long as no command and no call of `set_run` has changed the state". A call of `set_folder` changes it too, as SF3 says and as the first paragraph of the same comment already names.

2. **P3. `crates/pero-api/src/stub/reload.rs:199-230`, RL13 with RL8 (c).** A file whose workflow has the version 4294967295 and which also fails the rest of layer 2 is rejected with the findings of layer 2, not with the "one finding" of RL13, because the code runs layer 2 first, in the order of RL8 (c). RL13 read alone asks for the other order, and no test holds either one (the fault `rl13-first` survives every test). The statement is *shown*, and it is point 3 of the proposed contracts task 030; the order should be fixed there and then held by a unit case.

3. **P3. `crates/pero-api/src/tests/stub.rs:1414` and `1432-1441`, UT2 and RL17.** The search of the source does not see `pero_workflow::parse_bytes(`: it counts `check_bytes(` and `parse(` and forbids `validate(`, and none of the three matches that name. A scratch `reload.rs` with one call of `pero_workflow::parse_bytes(bytes)` passes the test, so "layer 1 is read through the one place" is held for `check_bytes` only. The gap stands on main as well and UT2 allowed the developer two changes and no other, so it is a note for the task that next touches the search.

4. **P3. `crates/pero-api/src/stub/reload.rs:224-227` and `crates/pero-api/src/stub/change.rs:48`, spec 5.4 and section 10.** The text "the workflow … has the version …, and there is no next one" is written twice, once for the reload and once for the apply. Section 10 lets this task touch `change.rs` only for the function that makes a record follow its file, so the developer could not merge them; 163 changes what an apply answers there (section 12) and is the place to settle it.

5. **P3. `crates/pero-api/src/stub/reload.rs:268-270`, D8 and A4.** The branch of step 4 for a record without a `source_file` has no test, and it cannot have one through the public interface (see "The record without a `source_file`" below). It must be read again together with check 7 of SC2 when the contracts task 030 settles point 1: today it would keep such a workflow and list nothing, which is no answer that B41 allows.

6. **P3. Tests, RL3 and 016, B38.** No test reloads a named parent space that has a folder-managed child with something to report: the fault `named-with-children` (a named reload that also deals with every space whose parent is the named one) survives the 83 acceptance tests and the unit tests. Why P3: the neighbours are caught (`all-spaces` by 6 tests, `all-spaces-unnamed` by 5, `named-with-parent` by case 63), the code takes its spaces whole from `pero_access::admit` (`reload.rs:358`), whose scope for a named space is that one space (`crates/pero-access/src/map.rs:181`), and `reload.rs` names no parent anywhere. A unit case with a parent and a child that both have a changed file would close it.

7. **P3. Tests, RL15 and A9.** No test holds that a removal by the reload leaves the paused states of the *other* workflows of the space alone: the fault `remove-clears-other-paused` survives. Case 88 seeds a paused state for the removed workflow only, and `a_reload_that_accepts_a_file_keeps_every_paused_state` has no removal. Why P3: the reload removes through `State::remove` of 156, which this task does not change, and `reload.rs` never names a paused state.

8. **P3. Tests, 016, M4 and spec section 12, point 5.** No row has entries below both `P/` and a sibling whose name continues `P` with a character that sorts before `/` (`portal/…` and `portal-eu/…` in one answer), so an order by path components instead of by the text of `file` survives (the fault `sort-as-paths`). Why P3: the stub sorts nowhere itself and builds every answer with `DaemonReloadResponse::new` (`reload.rs:365`); the test of that function belongs to the contracts crate, as point 5 of section 12 already says.

The five P3 findings of design review 1 (the wording of `NoFinding` among them) and the assumptions A1 to A9 stand as that review left them; the code does not change the picture for any of them.

## What was checked, and the result

### The specification and the contract

Read rule by rule against `reload.rs`, `folder.rs` and the diff of `mod.rs` and `check.rs`.

- RL1, RL2: one `self.admit(caller, &request).await?` (`reload.rs:350`) at the level `member`, then one read of the clock, then the lock, held across no `await`. The command has no error of its own. The plan of every space is computed on the unchanged state and the answer is built before the first change, so an answer with an error has changed nothing.
- RL3: the spaces are the keys of the scope of `admit`, filtered by `folder_managed`; an API-managed space is neither read nor listed.
- RL4, RL5: a folder that the seed does not state answers one `rejected` entry under `SPACES_ROOT/<space>`; a folder marked `cannot_be_read` answers one entry under its own path with one finding for every seeded message, and none of the four steps runs.
- RL6 to RL9, RL11: the four steps as B39 has them. Layer 1 is `layer_1` of `check.rs`, the one place that calls `check_bytes`. Several files that name one workflow are all rejected, each with one finding for every other file in the order of the paths. Step 3 has the three cases (a), (b), (c) with the root of the file. Step 4 keeps a workflow that a file names or whose record's file is a rejected path or lies below one, and "below" compares whole path segments.
- RL10: the rest of layer 2 is `State::layer_2` with the root of the file, without probes.
- RL12 to RL14: `accepted_at` and `accepted_by` from the one read of the clock and the admitted identity; a `rejected` entry speaks of the records after the reload; every `rejected` entry has findings; every `file` is an absolute path in every state that the interface can reach; the entries go through `DaemonReloadResponse::new`.
- RL15, RL16: nothing but records and accepted copies changes; a second reload of an unchanged folder changes nothing and answers the `rejected` entries of the first.
- RL17: see "The search of the source".
- SC1 to SC4, FO1 to FO7, SF1 to SF3: the seven checks in their order, after the checks of the seed and of the runs in `Stub::new`; `set_folder` checks the space, then the folder against the records that the state holds now, and a refused call changes nothing.
- The accepted copy is `String::from_utf8_lossy` of the bytes (`reload.rs:244`). It is exact, because a file that passed layer 1 is UTF-8 (`pero_workflow::parse_bytes` rejects anything else).

### The split of `State::check`

`check.rs` now has `layer_1(bytes)`, which holds the one call of `check_bytes`, and `State::layer_2(space, definition, source_root)`. `State::check` keeps its signature and, read side by side with main, gives the same answer for every input: the same call, the same order, the same findings and commands. The frozen targets of 154, 156, 151 and 158 pass. The check and the reload share both functions, so they can differ for the same bytes only where the contract says so (step 2, step 3 (a), no probes) and for the shown RL13.

### The seed checks and `SeedError`

The seven variants carry the texts of 5.3 word for word: lower case, no full stop, the offending value. `size_of::<SeedError>()` is 112 and the test that pins it, and the one that holds it below 128, are unchanged. A folder-managed space without a stated folder is answered as a space that cannot be read. No frozen seed of 154, 156, 158, 151 or the dashboard calls `folder`, so none is checked by a new step: `api_stub` 59, `api_stub_apply` 38, `api_stub_runs` 40, `api_stub_log` 42, `dashboard_ui` 49 pass.

### The record without a `source_file`

The specification calls the state unreachable (D8, A4) and says nothing on what the reload does in it. The code leaves such a record alone in step 4.

- **It cannot be reached through the public interface.** `Stub::new` and `set_folder` both run check 7 against the records of the space, and `set_folder` against the records that the state holds at that moment. Apply and delete answer `conflict` in a folder-managed space before anything else. The management mode of a space cannot change after `Stub::new`. A snapshot that is given to `Stub::new` is checked again. The reload writes only absolute `source_file` values. A folder-managed space without a stated folder may hold such a record, and there the reload reads and changes nothing (RL4).
- **If it were reached**, the reload would keep the workflow and list nothing for it. That is an answer without a `rejected` entry while a workflow exists that no file names, which B41 does not allow. The contract has no entry for the removal either, because `ReloadedFile::file` is required and absolute (B40). So no valid answer exists, and the code invents no `file`. This is finding 5: revisit with task 030.

### State after a reload

Versions: (c) takes one more than the accepted version or than the last version of a removed name, (b) and (a) keep the number, a rejected file never replaces the accepted copy, a removed workflow has no record and no copy and keeps its last version. Paused states are kept by an accept, a follow and a removal. `accepted_by` is the caller and `accepted_at` the one value of the clock, in every space of the command. Each of these is held by at least one test (see the table).

### Access

The scope comes only from `pero_access::admit`. A caller that the seed lacks is `unauthenticated`, a space that the caller may not use and a level below `member` are refused by `admit` before the clock is read, and nothing of a space outside the scope is read, so nothing of it can reach an answer. The stub has no refusal text of its own.

### The search of the source

The change of `the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock` is exactly UT2: the list of files gained `folder.rs` and `reload.rs`, the counts of `.now()` and `clock.now()` are 3, and the comments name the three places. Every other number and every forbidden word is as on main. Six probes in a scratch `reload.rs`:

| Probe | Result |
| --- | --- |
| a second `pero_workflow::check_bytes(` | fails, `stub.rs:1432` (2 against 1) |
| a second `.await` | fails, `stub.rs:1447` (17 against 16) |
| `std::fs::read` | fails, "reload.rs names std::fs" |
| a second `clock.now()` | fails, `stub.rs:1423` (4 against 3) |
| `std::time::SystemTime::now()` | fails, "reload.rs names std::time" |
| `pero_workflow::parse_bytes(bytes)` | passes: finding 3 |

### Code rules and scope

No `unwrap`, `expect` or `panic` outside tests in the new code, no print, typed errors, `BTreeMap` and `BTreeSet` throughout, no `unsafe`. No manifest and no `Cargo.lock` change, no new dependency. Only `pero-api` changed; the contracts crate is untouched. `git diff --stat 7930be0 HEAD -- tests/acceptance` prints nothing, so the freeze holds. `stub/` holds exactly the eight files that the search lists. `pub mod stub;` has no `cfg`, no file of the crate `pero` names the stub, and the binary that the check built has no symbol of `pero_api::stub`. The new unit tests use `ManualClock`, poll once, and use no socket, no file and no real time.

## Seeded faults

All in a scratch copy of the workspace under `target/cr1-155/ws/`, with a switch read from the environment, built into the scratch copy's own `target/`. No file of the worktree was changed. Each run: the 83 tests of `api_stub_reload` and the 63 stub unit tests of `pero-api`. Without a switch all 146 pass. 47 faults, 42 caught, 5 survive.

| Fault | Failing tests | Caught by |
| --- | --- | --- |
| `l2-record-root`: layer 2 gets the root of the record | 1 | the developer's `the_rest_of_layer_2_gets_the_root_of_the_file_and_not_the_root_of_the_record` |
| `l2-no-root`: layer 2 gets no root | 27 | rows and cases |
| `l2-folder-root`: layer 2 gets the folder of the space | 0 | none: the stub cannot show which root decides (section 7); 222 owes it |
| `clears-paused`: an accept clears the paused state | 2 | the developer's `a_reload_that_accepts_a_file_keeps_every_paused_state`, case 88 |
| `follow-clears-paused` | 1 | the same developer's test |
| `remove-clears-paused` | 1 | case 88 |
| `remove-clears-other-paused` | 0 | none: finding 7 |
| `remove-forgets-version` | 1 | case 88 |
| `wrap-version`: the version after the last one wraps | 1 | case 87 |
| `rl13-first`: the version limit before layer 2 | 0 | none: finding 2 |
| `cannot-read-default`: an unreadable folder under the default path | 1 | the developer's `a_folder_that_cannot_be_read_is_listed_under_its_own_path` |
| `cannot-read-reads-on` | 8 | rows and cases |
| `unstated-empty`: an unstated folder answers nothing | 3 | cases 66, 74, unit case 84 |
| `below-bare-prefix`: "below" as a bare prefix of the text | 4 | rows 42, 53, cases 59, 60 |
| `no-below`: only the path itself keeps a workflow | 8 | rows and cases |
| `unsorted`: the entries without `new` | 8 | rows and cases |
| `sort-as-paths`: order by path components | 0 | none: finding 8 |
| `removed-first`, `removed-reverse` | 3, 3 | rows 17, 25, cases 58, 69 |
| `unnamed-before`: unnamed entries before the named ones | 4 | rows 19, 34, cases 58, 59 |
| `l1-no-findings`, `unreadable-no-findings`, `l2-no-findings` | 9, 18, 12 | rows and cases |
| `unreadable-as-absent`: an unreadable path as a removed file | 19 | rows and cases |
| `unreadable-not-kept` | 10 | rows and cases |
| `named-not-kept`, `refused-no-version` | 9, 18 | rows and cases |
| `two-records-first`: two records at one path, the first is named | 5 | rows 24, 31, 38, cases 58, 59 |
| `follow-bumps-version`: a kept version incremented | 13 | rows and cases |
| `follow-keeps-file`, `removed-file-root`: the wrong `file` | 10, 20 | rows and cases |
| `follow-unchecked`: (b) without layer 2 | 4 | rows 12, 56, cases 58, 60 |
| `a-ignores-root`: (a) compares the path only | 5 | rows 55, 56, cases 60, 82, and the developer's test of the root |
| `a-checks-again`: (a) runs layer 2 | 2 | row 54, case 60 |
| `step2-self`, `step2-reverse` | 11, 3 | rows, case 58, unit case 85 |
| `through-apply`, `record-root-folder` | 27, 26 | rows and cases |
| `all-spaces`, `all-spaces-unnamed` | 6, 5 | cases 62 to 66, unit case 84 |
| `named-with-parent` | 1 | case 63 |
| `named-with-children` | 0 | none: finding 6 |
| `set-folder-no-records`, `folders-first` | 1, 1 | cases 81, 82 |
| `check4-folder-names`, `check6-bare-prefix`, `check7-any-some` | 1, 1, 1 | cases 78, 80, 81 |

The three extra unit tests of the developer test what they name: each is the only test, or one of two, that catches its fault. Of the five survivors two are no fault of the stub (`l2-folder-root`, `rl13-first`) and three are contrived neighbours of caught faults (findings 6, 7, 8).

## Commands and results

On this Mac, each with a time limit, logs under `target/cr1-155/logs/`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed |
| `scripts/check.sh` | exit 0, "all checks passed": 74 test programs, 3 671 tests, 0 failed; the tree was clean after it |
| `cargo test -p pero-api --locked` | 102 passed, 11 of them in `stub_reload` |
| `cargo test -p pero-acceptance --locked --test api_stub_reload`, three times | 83 passed each time |
| `cargo test -p pero-acceptance --locked --test api_stub --test api_stub_apply --test api_stub_runs --test api_stub_log` | 59, 38, 40, 42 passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, clean |
| cases 96 to 99 and 101 of `test-cases.md`, by `git diff --stat`, `grep` and `nm` | as the cases say |
| scratch copy: 1 run without a switch, 47 runs with one switch each, 6 probes of the search | above |

The two "did not run" lines of the check belong to other tasks (`config_sources`, case 26 part a, and one unit test of `pero-config`: names that are not UTF-8, on macOS).

## What did not run

- Nothing on Linux beyond the lint, and no Docker, as the task asks.
- The binary `pero` was never started by hand.
- After the last four switches were added to the scratch `reload.rs`, the run without a switch was not repeated; three of the four runs that followed pass all 146 tests, which shows the same thing.

## Leftovers

Under `target/cr1-155/` in the task worktree, ignored by git, to be deleted by hand:

- `target/cr1-155/ws/`: the scratch copy of the workspace sources with the fault switches, 9 MB. Its build output was removed with `cargo clean` run inside it (11 541 files, 1.9 GiB).
- `target/cr1-155/logs/`: 64 text files, 12 MB.

`target/acc-155/`, `target/design1-155/` and `target/dr1-155/`, which `notes.md` and `design-review-1.md` list as leftovers, are no longer in the worktree; `target/dev1-155/` and `target/tmp/` are.

## For the person

- The contracts task 030 that the specification proposes: its point 1 (a record without a `source_file` in a reload) and its point 3 (a file whose workflow has no next version, and with finding 2 the order of that check and layer 2). The stub refuses the first state and rejects the file in the second; both are *shown* and nothing of this task waits for the decision.
