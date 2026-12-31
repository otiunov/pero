# 159-api-stub-run-changes: notes

## Design 1

Written by the designer, step 1, iteration 1. The result is `spec.md`, `test-cases.md` and the section `159-api-stub-run-changes` of `docs/open-questions.md`.

### The decisions in short

- The four commands record what the daemon records on accepting them, and nothing happens after: a start and a rerun add one run, a resume and a cancel add one request (`spec.md`, D1).
- A created run is `queued`, has its two documents and its copy, no step state and no `source_root` (D2, D3, D10).
- The run id is `RunId::new(now, entropy)`: the clock is read once, the entropy comes from the new `Seed::entropy` and counts up; after `RUN_ID_TRIES` (16) taken addresses the answer is `internal` (D4, D5).
- The interval of a started run is the empty interval at its creation, for every workflow (D6). The limit on parallel runs is a count of unfinished runs (D7). A finished run is the base of a rerun, and a rerun gets the defaults of the parameters (D8, D9). These three are models of what 210, 211 and 203 own: *shown*, with *default* points for the seeds of clients.
- A resume and a cancel follow the letter of 013 (D12). No variant of `SeedError`, no dependency, no split (D16, D18, D21).
- Unit case 44 of 151 is extended in this task (D20; `spec.md`, UT5).

### Unmerged work

- 032 was merged on main (723da82) while this design was written. The task branch is still at dcafbb5. The design is written on the contract of 723da82; the branch has to be updated with main before step 2a. This session did not merge and did not switch a branch.
- 200 (`task/200-engine-core`, e8d493b) was read, not needed: `spec.md`, section 7 lists where the stub does less than it.

### What was run

All of it in the task worktree or in the scratch copy below it. Nothing ran in the main checkout.

- `ls -d ~/.pero` at the start and at the end: no such directory, both times.
- `df -h` of the data volume before the build: 58 GB free.
- A scratch copy of main 723da82: `git archive --format=tar origin/main` into `target/design1-159/main.tar`, unpacked into `target/design1-159/copy/`. One file was added there, `crates/pero-api/src/tests/proto159.rs`, with one `mod` line in `tests.rs` of the copy.
- `cargo test -p pero-api --lib proto159 -- --nocapture` in the copy, twice (the second time for the test `proto159_more`); both passed. The outputs are `target/design1-159/proto-run-1.txt` and `proto-run-2.txt`. What the prototype did:
  - printed `RunId::new` for the entropies of the cases (0, 1, 2, 15, 16, 35, 36, 942 734 gives `k7f2`, 1 679 616 gives `0000` again, `u32::MAX` gives `41z3`);
  - put every workflow text of `test-cases.md` through `pero_workflow::parse` and `pero_workflow::check_bytes`: each reads, has no finding, and has the size, the hash, the limit and the parameters that the file states;
  - called `ParamDef::check_value` for the values of the cases: the two messages of `ParamValueError` are those of unit case 46, a NUL in a text value is accepted by it, and `2.5` is accepted for a number;
  - built every run that the cases expect through the builders of 151 and printed `RunSummary::new` and `RunDetail::new` of each: the texts and the formulas of “Values” are those outputs;
  - put every body of case 5 through `decode_request`: each is refused with the status 400, and the bodies that the other cases send read;
  - printed `size_of::<SeedError>()`: 112.
- `cargo clean` in the copy, at the end: 640.6 MiB removed.
- Searches with `grep` over `tests/acceptance/tests/` for the names of the four commands, `does not serve`, `unavailable`, `503`, `entropy`, `SeedError::` and `COMMANDS` (`spec.md`, section 10), and `git diff --stat dcafbb5 origin/main` for what 032 changed.

### What was only read

- The four commands themselves were not prototyped: no code of them was written or run. The model of `spec.md`, section 6 was walked by hand for every case of `test-cases.md`.
- That the search of the source counts five places that read the clock (UT3) follows from the structure that the specification asks for, not from a run.
- 200, 032, 151, 154, 155, 156, 158, 013, 016, 012, 020, 101, 110, 140 and the concept were read; `docs/later.md` only for the two lines that name a run for a period and `run_after`.
- The values of the vars of `sandbox` in a created run (`VS` of `test-cases.md`) follow 154, Q8 and the run `Q1` of 151; no stub computed them in the prototype.

### One command that went wrong

One `grep` call had a pattern with backticks inside double quotes, so the shell ran the words between the backticks as commands. Five were not found. The sixth, `PP`, is a program that the system has on its path: it ran without arguments, printed `No input files specified` and changed nothing. The search was repeated with the pattern in single quotes.

### Leftovers

- `target/design1-159/` in the task worktree: `main.tar`, the unpacked `copy/` with the prototype file, and the two output files. It is under `target/`, which git ignores, and nothing of it is committed. `cargo clean` in the worktree removes it with the rest of `target/`; this session ran no `rm`.
- A file that the harness of the session wrote outside the repository for a long command output is not under the control of this session.

### For the design reviewer

- The points for the person are at the end of the section of `docs/open-questions.md`: the interval of a manual run, the parameters of a rerun, the limit and a run that needs attention, `internal` from the stub, and 032.
- No row of the board is asked for: no split and no contracts task.

## Design review 1

Written by the design reviewer, step 2, iteration 1. The result is `design-review-1.md`, which also says what was run.

### Leftovers

- `target/dr1-159/` in the task worktree: `main.tar` (main at 5390cdd), the unpacked `copy/` with the scratch test `crates/pero-api/src/tests/dr159.rs` and its `mod` line, `200-spec.md`, `forward.rs` and `unit-stub.rs` (files read from other branches with `git show`), and `test-1.txt` (the output of the one test run). The build output of the copy was removed with `cargo clean`. The folder is under `target/`, which git ignores, and nothing of it is committed. `cargo clean` in the worktree removes it with the rest of `target/`; this session ran no `rm`.

## Acceptance tests

Written by the acceptance test author, step 2a, from `spec.md` and `test-cases.md` as approved by design review 1. Before the tests, main (f0ba9cf) was merged into the task branch: the merge commit is 03f0e8f, and it was clean.

No file under `crates/pero-api/src/` was read, apart from the `pub mod` lines of `lib.rs`. The contracts crate, the specifications of merged tasks and the frozen stub targets `api_stub_runs` and `api_stub_log` were read.

### Files

All new, all under `tests/acceptance/tests/api_stub_run_changes/`. No existing file under `tests/acceptance/` is changed: no manifest line, no harness addition, no `#[path]` to another target. Cargo finds the target by its folder.

| File | Holds |
| --- | --- |
| `main.rs` | The rules of the target and the list of modules |
| `support.rs` | The user ids, the calls in the test process, the clock, the assertions |
| `seeds.rs` | `BASE`, `CH` and the other seeds, the runs and the created runs of the test cases |
| `values.rs` | The YAML texts, the hashes, the records and the expected JSON texts |
| `seed.rs` | Case 1 |
| `callers.rs` | Cases 2 to 5 |
| `start.rs` | Cases 6 to 9, 18 and 19 |
| `ids.rs` | Cases 10 and 11 |
| `start_errors.rs` | Cases 12 and 13 |
| `limit.rs` | Cases 14 to 17 |
| `rerun.rs` | Cases 20 to 25 and the test of finding F6 |
| `resume.rs` | Cases 26 to 29 |
| `cancel.rs` | Cases 30 to 34 |
| `every.rs` | Cases 35 to 37 |
| `socket.rs` | Cases 38 and 39 |

### The tests

Forty tests: one for each of the 39 acceptance cases, named `case_NN_…` after its case, and one more for finding F6 of design review 1.

| Case | Test |
| --- | --- |
| 1 | `seed::case_01_the_entropy_of_a_seed_is_recorded_compared_and_held_by_the_snapshot` |
| 2 | `callers::case_02_a_caller_without_the_level_member_is_answered_by_the_access_map` |
| 3 | `callers::case_03_a_member_and_an_administrator_pass` |
| 4 | `callers::case_04_the_caller_is_decided_before_every_check_of_the_command` |
| 5 | `callers::case_05_a_body_that_is_no_request_is_answered_before_the_caller_is_looked_at` |
| 6 | `start::case_06_a_start_creates_a_queued_run_that_the_other_commands_show_at_once` |
| 7 | `start::case_07_the_run_id_and_the_interval_come_from_the_clock_and_the_entropy_of_the_seed` |
| 8 | `start::case_08_a_parameter_has_the_value_of_the_request_or_its_default` |
| 9 | `start::case_09_an_address_of_another_workflow_or_space_takes_nothing` |
| 10 | `ids::case_10_a_start_passes_the_addresses_that_are_taken` |
| 11 | `ids::case_11_a_start_answers_internal_when_every_address_that_it_tries_is_taken` |
| 12 | `start_errors::case_12_a_workflow_without_a_record_in_the_space_is_not_found` |
| 13 | `start_errors::case_13_a_parameter_that_does_not_fit_is_invalid_before_the_limit_is_looked_at` |
| 14 | `limit::case_14_one_run_at_once_by_default_and_only_an_unfinished_run_of_the_workflow_counts` |
| 15 | `limit::case_15_two_runs_at_once_without_a_queue` |
| 16 | `limit::case_16_two_runs_at_once_and_a_queue_of_one` |
| 17 | `limit::case_17_the_runs_that_the_stub_created_take_their_places` |
| 18 | `start::case_18_a_start_after_an_apply_takes_the_new_version` |
| 19 | `start::case_19_a_paused_workflow_starts_and_stays_paused` |
| 20 | `rerun::case_20_a_rerun_takes_the_interval_and_the_attempt_of_its_base_and_the_version_of_today` |
| 21 | `rerun::case_21_a_rerun_of_a_rerun_counts_the_attempt_on_and_keeps_the_first_interval` |
| 22 | `rerun::case_22_a_rerun_from_a_later_step_in_a_folder_managed_space` |
| 23 | `rerun::case_23_a_rerun_of_an_address_without_a_run_is_not_found` |
| 24 | `rerun::case_24_a_step_that_the_accepted_version_does_not_have_is_invalid` |
| 25 | `rerun::case_25_a_running_base_and_a_full_workflow_are_a_conflict` |
| 26 | `resume::case_26_a_resume_adds_one_request_and_the_run_still_needs_attention` |
| 27 | `resume::case_27_a_run_that_has_a_cancel_request_is_resumed` |
| 28 | `resume::case_28_only_a_run_that_needs_attention_is_resumed` |
| 29 | `resume::case_29_a_resume_of_an_address_without_a_run_is_not_found` |
| 30 | `cancel::case_30_a_cancel_adds_one_request_and_the_run_keeps_its_status` |
| 31 | `cancel::case_31_a_second_cancel_is_answered_with_success_and_records_nothing` |
| 32 | `cancel::case_32_every_unfinished_run_is_cancelled_and_no_finished_one` |
| 33 | `cancel::case_33_a_finished_run_that_has_a_cancel_request_is_a_conflict` |
| 34 | `cancel::case_34_a_cancel_of_an_address_without_a_run_is_not_found` |
| 35 | `every::case_35_a_stub_made_from_a_snapshot_creates_the_run_that_the_first_stub_creates` |
| 36 | `every::case_36_nothing_happens_after_a_command` |
| 37 | `every::case_37_a_command_changes_one_thing_and_nothing_else_of_the_state` |
| 38 | `socket::case_38_the_four_commands_are_served_to_the_peer_of_the_connection` |
| 39 | `socket::case_39_the_errors_of_the_four_commands_cross_the_socket` |
| Finding F6 of design review 1 | `rerun::finding_f6_of_design_review_1_a_cancelled_run_that_has_ended_is_rerun` |

The bindings of design review 1 were followed. No file of the target holds one of the nine phrases of check 54, comments and test names included. No case rests on a statement that the specification marks as *shown*: no second resume, no parameters of a rerun compared, no NUL character, no request with two faulty parameters, no start or rerun of a workflow that has a run that needs attention, no base that is `queued` or needs attention. Whole bodies are compared as JSON; case 17 compares `{"run":S_NEW(wide, i)}` for each of its three run ids. A message of section 5.5 is checked for its form and for the one value that the case names, never against a text. `RUN_ID_TRIES` is always the constant of the crate.

The assertion of finding F6, a rerun of a `cancelled` base that has `ended_at`, is a test of its own beside case 20, so that case 20 stays as approved.

### Names that the developer must provide

`cargo check -p pero-acceptance --test api_stub_run_changes` on the branch fails with 27 errors of two kinds, and no other:

- `pero_api::stub::RUN_ID_TRIES`, a `u32` constant;
- `Seed::entropy(self, u32) -> Seed`, which is part of what `==` of two seeds compares and of what `Stub::snapshot()` returns.

Until both exist, this target does not compile on the branch. Every other acceptance target still builds when it is named with `--test`, but a build of all targets, as `scripts/check.sh` does, fails. Everything else that the target names exists on main.

### What was verified, and how

The tests cannot run against the stub before development, so they ran against a stand-in in a scratch workspace under `target/acc-159/ws/`, which is never committed. The stand-in is a crate with the name `pero-api` that gives the real crate back and wraps the real `Seed` and `Stub`: the wrapper keeps the entropy and serves the four commands as section 6 of the specification says, on top of the commands of the real stub (`workflow_show`, `run_list`, `space_vars`, `set_run`, `snapshot`). The real harness and the files of the target are built by path, unchanged.

- All 40 tests pass against the stand-in, three times in a row with the same list, once on one thread.
- With `RUN_ID_TRIES` of the stand-in set to 5 and to 40, all 40 pass too: no test depends on the number.
- `cargo fmt --all -- --check` passes in the worktree.
- `cargo clippy -p pero-acceptance --test api_stub_run_changes -- -D warnings` passes in the scratch workspace, with the `clippy.toml` of the repository.
- Check 54 prints no line for the target; `RUN_ID_TRIES` is named in five files of it.

83 faults were put into the stand-in, one at a time, switched on by an environment variable that only the stand-in reads. 76 make at least one test fail. 39 of the 40 tests catch at least one fault. The one that catches none is case 5: a body that is no request is answered by the dispatch of the server before a command of the stub is called, so no fault of the stand-in reaches it, and it passes on main already.

The faults by group, with the number of faults in each: the seed and its snapshot (3); the caller, the level and the recorded name (4); the limit (8); the search for a free run id and the entropy (11); the created run of a start, its status, times, interval, version, parameters and variables (10); the order and the codes of the errors of a start (8); the rerun (19); the resume (7); the cancel (9); the request that a resume or a cancel records, and the unusable address (3); a run that changes by itself later (1).

Seven faults survive:

| Fault in the stand-in | Why no acceptance test catches it | The unit case that must |
| --- | --- | --- |
| A run that needs attention does not count toward the limit | *Shown*, not promised | 45 |
| A text value with a NUL character is accepted | *Shown*, not promised | 47, and 46 for the message |
| A rerun of a base that is `queued` is accepted | *Shown*, not promised | 48 |
| A rerun takes the parameters of its base and not the defaults | *Shown*, not promised | 48 |
| A second resume is answered `conflict` | *Shown*, not promised | 50 |
| The entropy stops at `u32::MAX` and does not wrap | No acceptance case starts a run at the largest entropy; case 1 only builds that state | 49 |
| A resume answers with the summary of the run as it was before | Not a fault that can be seen: a `RunSummary` does not show a resume request, so the two texts are the same | None; the state is compared by cases 26 and 27 |

### What was not verified

- Nothing ran against the stub of this task: it does not exist yet. The stand-in was written from the same specification as the tests, so an error of reading that both share is not found by it.
- `scripts/check.sh` was not run: it cannot pass on the branch before development. For the same reason the test `ops_wire_prune case_67` was not run; no whole check was started in this step.
- Linux: everything ran on macOS only.
- The tests start no process, send no signal and use no network. They wait only inside `Served::start`, `Served::stop` and `http_request` of the harness, in cases 38 and 39, on a Unix socket in the temporary folder of the test.

### For the designer and the developer

- Case 3 gives answers and no state; the test compares what the case gives, and a comment names the cases that compare the state.
- Case 6 says that `N1.step_states()` is empty; the test asserts it of the run in the snapshot and of the value that the test builds.
- Cases 38 and 39 name the user id of the test itself in the seed. On a machine where that user id is one of the seeded ones, 1001 to 1005, the call of `user` replaces the name, as 154 defines, and the cases use only the name `me`.
- Nothing in the specification was too inexact to write a case from, and a search of `tests/acceptance/` found no frozen line that calls one of the four commands on the stub or expects its answer for a command that it does not serve: the other stub targets do not name them, and `dashboard_ui` turns them down itself.

### Leftovers

- `target/acc-159/` in the task worktree: `ws/` with the scratch workspace (three manifests, a copy of `Cargo.lock` and the one source file of the stand-in) and `out/` with the outputs of the builds and of the test runs. The build output of the scratch workspace was removed with `cargo clean`. The folder is under `target/`, which git ignores, and nothing of it is committed. `cargo clean` in the worktree removes it with the rest of `target/`; this session ran no `rm`.
- `cargo check` of the new target left its build output in `target/debug/` of the worktree, where the developer builds anyway.
