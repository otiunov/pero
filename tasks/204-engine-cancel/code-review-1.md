Verdict: approved

# Code review 1 of 204-engine-cancel

Reviewed: the local diff `git diff main...HEAD` of the branch `task/204-engine-cancel` at c6e8c91 (code in c89e3a2, notes in c6e8c91; main at d379afc is merged in). The developer changed only `crates/pero-engine/` and `tasks/204-engine-cancel/notes.md`; nothing under `tests/acceptance/` changed since the freeze commit 0ba1b90, and `Cargo.lock` and the root manifest are unchanged.

No finding of the levels P0, P1 or P2 is open. Six P3 findings go to the backlog.

`scripts/check.sh` is green on macOS in the worktree: `==> all checks passed`, 103 lines `test result: ok`, no `FAILED`, no `panicked at`.

## Findings

### P0, P1, P2

None.

### P3, for the backlog

1. **P3. A `cancel` whose future is dropped gives the run permit of a resting run back.** `crates/pero-engine/src/cancel.rs:116-125` and `170-203`; CA5, CA7, 203 RG4. `take` keeps the `Hold` and the kept permit as plain locals across the store calls of `taken`. When the caller drops the future of `Engine::cancel` there, both are dropped: the run leaves the list and its run permit goes back, although the run still rests on disk and may already hold the request. Nothing is lost, because a later `cancel` or `adopt` takes the run up and asks `Gate::run_again`; the specification says nothing about a call that is dropped. The fix is either a guard in `take` or one sentence for 304 that the call is awaited to its end.
2. **P3. No unit case holds the look before the write of `needs_attention`.** `crates/pero-engine/src/run.rs:626-629`; RQ6, D7; `test-cases.md` case 69. The look is there and is made under the order of the writes. Seeded fault 9 (the look removed) survives every test, because no store of a test gives way at that place; case 69 has three forms and none for this write. A fourth form with the store of case 68 would hold it.
3. **P3. The log line of a notification can name a list that does not run.** `crates/pero-engine/src/run/close.rs:125-132`; HK3, LG. The line `the notification ... fires with N commands` is written before `run_list`, which starts nothing when the request was recorded while the history was read. Only a history store that gives way reaches it; the file store does not.
4. **P3, in the files of the designer, through specification review. Two sentences are wider than the rest of the specification.** `tasks/204-engine-cancel/spec.md`, HO2 (first sentence) and ST2.3. By their letter a step that waits for its restart after a loss (`waiting_for_retry`, last attempt `lost`, found in the documents) must be asked to stop and settled. ST2.4, HO1 (last sentence), MK1, RS4, table 6.1 and the frozen case 30 say the opposite, and they are right: 203 LS1 and LS2 restart a step only after a loss that is certain. HO2 and ST2.3 should name a command with the status `lost`. See the ruling on reading 1 below.
5. **P3, in the files of the designer. A loss that the time rule ended is treated in two ways.** `spec.md` HO2, `crates/pero-engine/src/run.rs:134-139`. A loss that this run task recorded at the end of a watch is not settled and not asked to stop, also when the watch ended because its time was up and not because the wrapper was gone; the same loss found in the documents by a later run task is asked to stop and settled. The code follows the letter of HO2. Section 15 could name it, or HO2 could say `a watch that saw the wrapper gone`.
6. **P3. The unit tests that drive an engine hang when the engine is wrong.** `crates/pero-engine/src/tests/cancel.rs`; role file, `Unit tests cover the logic`. With the gross fault seeded, `case_68`, `case_70`, `case_76` and `mk3_a_broken_run_makes_the_stops_and_no_mark` did not fail: they ran until the time limit of the command ended them. The frozen in-process kit fails such a test by itself. This is how the unit tests of the crate were before this task, and the job on GitHub has a limit of 30 minutes, so nothing is blocked; a bound for these tests is a backlog item.

## The five readings of the developer

1. **A step that waits for its restart after a loss is marked `failed`, and is neither asked to stop nor settled.** The reading of the specification, not a departure. `Driver::is_unsettled` (`run.rs:1076-1085`) asks for the status `lost`. Table 6.1, ST2.4, HO1, MK1 and RS4 agree, and the frozen test `found::case_30_steps_that_wait_for_a_retry` expects no sleep and the step `failed` with its lost attempt unchanged. The specification contradicts itself only in its words: HO2 (first sentence) and ST2.3 are too wide. Those two sentences have to change, and that is a matter for the specification review, not for the developer (P3, finding 4).
2. **Every loss recorded at the end of a watch counts as `wrapper ended`, also after the time rule.** The letter of HO2 (`at the end of a watch (203 WA9)`, and WA9 includes a watch whose time is up). No departure. Finding 5 is for the designer.
3. **The request found while an entry of a finish or attention close runs makes the cancel turn there and then, and the entry is then awaited.** The reading of the specification: TR2.2 names the wait for the wrapper of an entry among the looks, TR3 gives the turn to the first look that finds the request, HK1 stops the entry through its `StopFn`, and the wait is not dropped (`close.rs:309-319`: the pinned wait is awaited after the turn). No departure.
4. **N1 and N2.** Implemented as design review 2 asked. N1: `cut_short` (`close.rs:154-156`) excludes the cancel close, so that close launches its entries. N2: the take-up looks at the request first, before its first write and its first mark (`run.rs:665`, `677-681`), and ends before the waits and the requests (`run.rs:708`). Seeded fault 8 (these looks removed) is caught by `gate::case_101_a_request_before_the_take_up_of_a_run_with_a_failed_step`.
5. **Two private enums box their large member; `record_stopped_early` lives in `run.rs`.** No departure. Both enums are private to `cancel.rs`. Section 14 does not list `attempt.rs`, so `run.rs` is the right place under this specification; the function may move next to `record_lost` in a later task.

## The two points of the main session

- **a. The manifest line.** No finding. `tokio = { workspace = true, features = ["macros", "rt", "sync"] }` is word for word the line that D15, section 7 and section 14 of the specification give. `sync` is used in product code (`tokio::sync::Mutex` and `Notify` in `held.rs`), and so is `macros` (`tokio::select!` in `run.rs:172`, inside `unless_requested`), so neither is a feature for tests only. `macros` brings `tokio-macros`, which the workspace builds already; `Cargo.lock` is unchanged; `rt-multi-thread`, `full`, `time`, `process` and `signal` stay off. 010 lists both features among those a crate may turn on, and 200 section 10 allows them for this crate, so no shared decision is reopened. The line under `[dev-dependencies]` is unchanged, as section 14 asks.
- **b. The four `unwrap()` of `held.rs`.** No finding. All four (lines 310, 331, 333 and 346) stand inside `#[cfg(test)] mod tests`, which begins at line 224. The product code of the changed files holds no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` or `unreachable!`.

## What the reviews gave to reading

- **GU2, only an open or a lost last attempt is asked to stop.** Holds: `cancel.rs:376-384`. The states are taken in the order of the answer of the store, an entry of `always` is passed over, an error of one request is logged and the next is made.
- **ST2, the steps before the entries.** Holds: `run.rs:1017-1027`, the steps in the order of the file, then the entries sorted by key.
- **EN5, `is_alive` is not asked for the restart decision.** Holds at both places. The question after a wait that failed is guarded by `!self.shared.requested()` (`run.rs:1459-1461`). The decision after the loss is recorded is not reached with the request (`run.rs:1550-1567` returns before `restarts_after_loss`).
- **HK3 for a finish close that the cancel cut.** Holds: `run_list` answers `false` when the request cut it (`close.rs:164`, `175`), `close` returns on that answer (`close.rs:69-71`) before the next list, before the notification is decided and before the history is read, and `finish` writes no finished state (`run.rs:1892-1897`). An entry that waits for its permit is dropped without polling the gate once the request is there (`unless_requested`, `run.rs:163-178`).
- **RQ6 and D7 after `Gate::run_again`.** Hold, see reading 4.
- **The two unit cases of the ruling** are there and assert what was asked: `rq1_a_cancel_by_another_user_records_that_caller` and `mk3_a_broken_run_makes_the_stops_and_no_mark` in `crates/pero-engine/src/tests/cancel.rs`. Seeded faults 1 and 2 fail exactly these.
- **The reading cases.** 77: `pero_wrapper::request_stop` is named once, in the body of `StepLauncher::request_stop` (`launch.rs:78`). 78: `Engine` has no new member, and the block of `cancel` has the six parameters and the bounds of `adopt`. 79: no signal, no process, no timer, no system time; the manifest line as above. 80: every write of the run state of a driven run is made under the lock of `held::Shared` from a clone of the state it guards; the looks before `running`, before the rest and before the finished write are made under it, the list is changed before it is given up (`leave` and `rest`), and nothing but the store is awaited under it. 81: the new log lines hold the address of the run, a step key, the caller and the text of an error, and no value of a `StepLaunch`. 82: `CancelRequested` is gone. 107: the branch of a kept permit of another type drops the value, logs at `error` and asks `Gate::run_again` (`run.rs:492-503`); it cannot be reached in one engine and has no test, as the case says.

## The eight points of the start message

1. **The readings**: above.
2. **Safety of the stop.** A stop of an attempt that an earlier daemon started goes only through `StepLauncher::request_stop`, whose body is `pero_wrapper::request_stop`: it compares the process id and the start time and signals only that one process (`crates/pero-wrapper/src/adopted.rs`); the window between the look and the signal is KL8. No path asks an entry of `always` through its process: not the turn and not HO4 (`run.rs:1103-1116`), not the give-up of `cancel` or of `adopt` (`cancel.rs:367-375`, shared by both). Nothing is stopped for a check: the end sequence awaits its check in place and no `select!` holds a check or an end sequence. The engine sends no signal and kills nothing.
3. **States and the one writer.** `cancelled` is written by the run task only when its set of attempts, watches and settles is empty and the cancel close has ended (`run.rs:511-515`, `1175-1184`), and by a give-up, which is the exception of GU3 and KL5. Every write goes through the store. A refused write of `cancelled` leaves the marker, answers `RunError::WriteRunState`, and the run leaves the list, so a later `cancel` takes it up (RS5).
4. **Permits.** The tie at `Gate::run` drops the permit before the marks (`run.rs:466-471`); a start that ends at TR5 drops its step permit (`run.rs:1250-1253`); the turn drops the pending requests (`run.rs:1013`); a kept run permit is used without a gate call and dropped after the last write (`leave`, `run.rs:607-611`); after an error `cancel` puts a resting run to rest again with its permit (`cancel.rs:189-199`). Every error path of the run task ends in `drive`, which calls `leave` (`run.rs:436-440`). The branch of the failed downcast is read under case 107. One leak of another kind is finding 1.
5. **A restart.** The request is in `run.json` from the write of `record` or `taken`. A run that is found with it is adopted without its space and cancelled, or given up when its documents cannot be taken up (`adopt.rs:102-131`); a finished run that kept its marker loses it. No path starts a step of such a run: the take-up ends before its waits and requests.
6. **The merged tasks.** The frozen in-process targets of 200 to 206 and their targets with real wrappers are green on macOS and on Linux. In the diff, a run without the request takes the paths it took: every new branch is behind `shared.requested()`, `cancelling` or a kept permit.
7. **The code rules.** `CancelError` is as section 4.4 gives it, typed, with the run and the source. The new public names are `Cancel`, `CancelError`, `DETAIL_STOPPED_EARLY`, `Engine::cancel` and the provided method `StepLauncher::request_stop`. Time comes from the clock; tasks are started with `spawn_local`; nothing prints.
8. **Files.** Only what section 14 allows.

## Seeded faults

Seeded in a scratch copy of the tree (`target/cr1-204/copy`, from `git archive` of the head), with its own build folder, `--locked --offline`. One build holds every fault behind a switch that an environment variable turns on, one at a time; with the switch off the copy passes as the worktree does (146, 109, 116). Each fault ran against the unit tests of `pero-engine` and the frozen targets `engine_cancel` and `engine_adopt`, in one command under a time limit of 200 seconds. No fault ran against a target with real wrappers.

The gross fault came first (the request of a driven run is never recorded): `engine_cancel` failed 65 of 109, and the unit tests failed four and hung in four more.

**52 seeded, 47 caught, 5 survived.** One more change was tried and is not counted: the request read before the check of an end sequence and not after it. It cannot change anything, because the value is used only for a lost attempt, and a lost attempt has no check.

| Fault | Statement | Result |
| --- | --- | --- |
| 1: the request names the starter, not the caller | RQ1 | caught: unit `rq1_...`, unit case 68 |
| 2: a broken run is marked at the turn | MK3 | caught: unit `mk3_...` |
| 3: a give-up asks an ended attempt to stop | GU2 | **survives**; the ruling gave it to reading (its faults 18, 19); read, holds |
| 4: the entries are stopped before the steps | ST2 | **survives**; the ruling gave it to reading (32); read, holds |
| 5: `is_alive` is asked for the restart despite the request | EN5 | **survives**; the ruling gave it to reading (47); read, holds |
| 6: a lost step is restarted despite the request | EN5 | caught: cases 17 (third form), 23, 24, 25 |
| 7: a close that the cancel cut goes on to its next list and its notification | HK3 | caught for the attention close (case 55); for a finish close it is read (the ruling, 56) |
| 8: the take-up does not look after `Gate::run_again` | RQ6, D7 | caught: cases 33, 101 (failed step) |
| 9: no look before the write of `needs_attention` | RQ6 | **survives**; part of fault 43 of the ruling; read, holds; finding 2 |
| 10: no look before the finished write | RQ5 | caught: cases 56, 57 |
| 11: no look before `running` at the tie | QR1 | caught: unit case 70 |
| 12: no look before the rest | RQ5 | caught: unit case 69 (c) |
| 13: an `always` entry is asked through its process by the run task | HK11 | caught: case 92, three forms |
| 14: an `always` entry is asked at a give-up | HK11, GU2 | caught: case 47, two forms |
| 15: every loss must be settled | HO2 | caught: 7 tests |
| 16: a loss found in the documents is not settled | HO2 | caught: 9 tests |
| 17: EN4 without the signal 15 | EN4 | caught: 10 tests, case 17 |
| 18: EN4 without the call of the `StopFn` | EN4 | caught: unit case 71 |
| 19: no look inside the start sequence of a step | TR2.4, TR5 | caught: case 15, two forms |
| 20: a retry is decided despite the request | EN3 | caught: 5 tests, case 90 |
| 21: a failed step marks its dependents despite the request | EN6 | caught: cases 20, 102 |
| 22: a step that waits for its retry is not marked | MK1 | caught: cases 18, 30 |
| 23: the turn drops no request and no wait | ST1 | caught: cases 14, 18 |
| 24: the marks before the stops | 5.4 | caught: 7 tests |
| 26: `cancel` records into a run task that has ended | RQ5, CA3 | caught: unit case 69 (a), (b) |
| 27: after an error a run that rested does not rest again | CA7 | caught: case 98 |
| 29: a finished run keeps its marker | CA6.3 | caught: case 5 |
| 30: a second request when a run is taken up | RQ2 | caught: 6 tests |
| 31: a second request for a driven run | RQ2 | caught: 7 tests, case 2 |
| 32: HK9 without the request | HK9 | caught: case 55 (second form) |
| 33: the cancel close runs without the space | HK5 | caught: cases 32, 49 |
| 34: no EN8 for an entry | EN8 | caught: case 57 |
| 35: no look inside the start sequence of an entry | HK2 | caught: 3 tests, case 57 |
| 36: no look of an entry when its permit is there | HK2 | **survives**; the ruling asks no test (its note on case 56: both outcomes are allowed by HO7); read, the look is at `close.rs:201` |
| 37: a stop handle is kept after the end of its attempt | ST2.1 | caught: 6 tests |
| 38: a watched attempt is not asked to stop | ST2.2 | caught: 7 tests |
| 39: a take-up with the request makes its waits and requests | RS3 | caught: case 30 |
| 42: a queued run is not marked | QR2 | caught: 5 tests |
| 44: a kept run permit is dropped and the gate asked again | RS1 | caught: cases 38, 98 |
| 46: `Gate::run` is asked although the request is there | QR1 | caught: cases 31, 37 |
| 47: no stop and no settle in the end sequence | HO4 | caught: cases 23, 25 |
| 50: a give-up does not ask a lost attempt | GU2 | caught: 7 tests |
| 52: a loss after a failed wait is not settled | HO2 | caught: 5 tests |
| 53: a found loss is asked to stop and not settled | HO1 | caught: 6 tests |
| 54: a found loss is settled and not asked to stop | ST2.3 | caught: 5 tests |
| 55: a command is asked twice | ST2 | caught: 3 tests, case 24 |
| 56: `retry_at` is kept by the mark | MK1 | caught: cases 18, 30 |
| 57: no cancel close | HK4 | caught: 18 tests |
| 63: the wait for the wrapper of an entry is not cut | HK1 | caught: 6 tests |
| 64: the wait for the permit of an entry is not cut | HK2 | caught: case 56 |
| 65: a run with the request needs its space at an adoption | AP3 | caught: case 32 |
| 66: a run with the request is refused for its documents | AP4 | caught: cases 34, 99 |

Of the five survivors none is a gap that blocks: three are the faults that the ruling of the design reviewer gave to reading, one is the part of its fault 43 that no store of a test can reach (finding 2, P3), and one is a form that the ruling decided not to pin.

## What was run

**macOS, in the worktree**, each run its own command under a time limit, output to a file:

| What | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, first and alone | 1 passed |
| `cargo test -p pero-engine --lib --locked` | 146 passed |
| `engine_cancel`, `engine_adopt`, `engine_core`, `engine_retries`, `engine_hooks`, `engine_check`, `engine_notice`, one command each | 109, 116, 72, 27, 64, 48, 56 passed |
| `engine_cancel_real`, alone, under ten minutes, after the above were green | 3 passed; no `pero wrapper` process afterwards |
| `scripts/check.sh`, once, under forty minutes | all checks passed; 103 lines `test result: ok` |

The other five targets with real wrappers ran on macOS only inside `scripts/check.sh`.

**macOS, in the scratch copy**: case 67 first and alone (1 passed); the baseline (146, 109, 116); the gross fault; the 52 faults and the one change that is not counted.

**Linux**, one container `pero-linux-cr1-204` (`ubuntu:26.04`, aarch64, rustc 1.101.0, an ordinary user, the source read-only), each step its own command under its own time limit:

| What | Result |
| --- | --- |
| `ops_wire_prune case_67`, first and alone | 1 passed |
| `pero-engine --lib` | 146 passed |
| `engine_cancel`, `engine_adopt`, `engine_core`, `engine_retries`, `engine_hooks`, `engine_check`, `engine_notice` | 109, 116, 72, 27, 64, 48, 56 passed |
| `engine_core_real`, `engine_retries_real`, `engine_hooks_real`, `engine_adopt_real`, `engine_notice_real`, `engine_cancel_real`, one command each | 8, 2, 3, 3, 2, 3 passed; no `pero` process after any of them |
| `cargo test --workspace --locked --offline --no-fail-fast` | six targets failed, each only because the container lacked a package; every other target passed |

The six: `workflow_cron` (125 tests), `config_system_space` (18), `config_spaces` (6) and the unit tests of `pero-workflow` (11) need the time zone database (`tzdata`); `api_server` (1) needs `curl`; `platform_group_members` (1) needs `python3`. Each failure names what it misses. Only `config_system_space` builds an engine, in its module `engine`, and the two tests of that module passed; its 18 failures are in other modules. The container had only `gcc`, `libc6-dev` and `procps`: that is a slip in my setup, and the brief gives one container run, so it was not repeated.

## What nobody has verified

- The tests of the whole workspace on Linux with this change: the six targets above did not run to an answer there. The check on GitHub is the first run that shows them.
- The other five targets with real wrappers were not run one by one on macOS in this review; they are green inside `scripts/check.sh` and one by one on Linux.
- The branch of the failed downcast of a kept permit (case 107) and the look before `needs_attention` (finding 2) are read, not run.
- The behaviour of finding 1 is read, not run.
- The integration cases 83 to 87 and 108 are the integration tester's.

## Left on disk

- `target/cr1-204/` in the worktree, ignored by git: `tree.tar`, `copy/` (the scratch tree, with the switch of the faults in `crates/pero-engine/src/`, every fault off unless the variable is set), `linux/` (two scripts) and `logs/`. Its build folder was removed with `cargo clean`. Only `rm` removes the rest.
- In the Docker volume `pero-linux-target-137`: the empty folder `u204c`. Its build output was removed with `cargo clean` inside the container (17.6 GiB). The container is gone.
- No folder `.pero` in the home folder, at the start and at the end. No `pero wrapper` process and no test program is left.

## Slips and refused commands

- No command was refused.
- The container lacked `tzdata`, `curl` and `python3`, so the run of the whole workspace on Linux shows less than it could (above).
- The first run with a fault used a time limit of 300 seconds for the unit tests, which hang under the gross fault; the limit ended them. Later runs used 200 seconds for one command that runs the three programs.
- Some independent read-only commands were sent in one message, each as its own call.
- The faults were switched by an environment variable in one build, not put in and taken out one by one; the copy therefore still holds the switch.

## For the board

- For the integration tester: every engine target, in-process and with real wrappers, is green on Linux and on macOS at c6e8c91. The tests of the whole workspace have not run to an answer on Linux with this change: a container for them needs tzdata, curl and python3 beside gcc, libc6-dev and procps.
- For the integration tester: the unit tests of pero-engine hang when the engine is wrong, so every run of them keeps its time limit.
- For 207: Engine::spawn has a third argument, the kept run permit, which is None for a new run. The function drive notes the run as driven before it returns its future. The run state of a driven run lives in held::Shared, and every write of it is made under its lock from a clone of that state, so a rerun writes no run state of a driven run from a copy of its own. The paragraph of lib.rs that lists what the crate does not do yet now names the checker process, rerun and resume, and error.rs has CancelError next to AdoptError, so 207 meets a conflict of text at both places and in run.rs around the take-up and the end of the run task.
- For 208: the take-back of a resting run is Hold::take_back in held.rs and hands the permit back without its type. A resume records through held::Shared under its lock, as cancel does.
- For 211: the rows stand as written. Read and held by seeded faults: the tie at Gate::run, the step permit of a start that ends at its look, the kept run permit, and no call of Gate::run for a queued run that has the request.
- For 212: the rows stand as written. A run with the request is adopted without its space, and given up with the answer Finished cancelled when its documents cannot be taken up.
- For 304: Engine::cancel is awaited to its end. When its future is dropped while it takes a run that rested, the run leaves the list and its run permit goes back, although the run still rests on disk. A later cancel takes the run up again.
- For the backlog, P3: a guard for a dropped cancel call, or the sentence for 304 above.
- For the backlog, P3: a fourth form of unit case 69 for the look before the write of needs_attention.
- For the backlog, P3: the log line of a notification is written before its list can be cut by a request.
- For the backlog, P3, in the files of the designer: HO2 in its first sentence and ST2.3 name every command whose last attempt is lost, and should name a command with the status lost, because a step that waits for its restart after a loss has no wrapper.
- For the backlog, P3, in the files of the designer: a loss that this run task recorded when the time of a watch was up is not asked to stop and not settled, and the same loss found by a later run task is both.
- For the backlog, P3: the unit tests that drive an engine have no bound of their own.
- For the person: the scratch folder target/cr1-204 in the worktree of 204 and the empty folder u204c in the Docker volume pero-linux-target-137 can be deleted by hand.
