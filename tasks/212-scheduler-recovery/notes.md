# 212-scheduler-recovery: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section “212-scheduler-recovery” at the end of `docs/open-questions.md`. Nothing else in the repository was changed: no code, no test, no contract.

### What the design rests on

Read on main at e30dee5: the row of the task (the copy that the main session left under `target/main-session/`), `CLAUDE.md`, the concept (“Process tracking”, “Daemon supervision”, the limits and the schedule), the approved specifications, test cases, design reviews and notes of 200, 203, 204, 207, 208, 210 and 211, the code of `pero-scheduler` and `pero-engine`, the run store in `pero-state` and `pero-contracts`, and the frozen support files of the acceptance targets `engine_core`, `engine_adopt`, `engine_cancel`, `engine_resume`, `scheduler_schedule` and `scheduler_limits`.

The engine already does the whole of “finished, still alive, lost” for one run, in `Engine::adopt` and the run task of an adopted run (203, 204, 208). The gate of 211 already has the two calls that a recovery needs (`adopted`, `release`), and the schedule of 210 the one (`release`). So the task is the one function that joins them in the right order, the decision of what becomes of a failed adoption, and the acceptance tests that show the three merged parts together at a start.

### The prototype

A throwaway copy of the tracked files at e30dee5 under `target/design1-212/tree/`, built offline and locked into a build folder of its own under `target/design1-212/build/`. macOS only. It is not the implementation, and the developer does not read it.

- `crates/pero-scheduler/src/recover.rs` with the signature of the specification, section 4, the module and the exports in `lib.rs`, and the two fields of `Scheduler` made `pub(crate)`.
- A probe target `tests/acceptance/tests/probe212/` (`main.rs`, `more.rs`, `third.rs`) that takes the five frozen support files in by path under the module names of `test-cases.md`, section 1, with 46 probes: one for each acceptance case 1 to 44, and two that only print what they find, for KL5.

What ran, each as one command with a time limit, the output in a file under `target/design1-212/out/`:

| Run | Result |
| --- | --- |
| `cargo test -p pero-scheduler` with the prototype | 38 unit tests pass |
| The frozen targets `scheduler_limits` and `scheduler_schedule` with the prototype | 96 and 78 tests pass |
| `cargo clippy -p pero-scheduler --all-targets -- -D warnings` | clean |
| `cargo clippy` on the probe target | a lint in the probe code only, none in the five support files |
| The probe target, last run, after every fault was taken out | 46 pass |
| The probe target with each of the eight faults of `test-cases.md`, section 10 | the cases listed there fail, the others pass |

The two probes for KL5, with the loop of `Scheduler::run` after the recovery: a workflow of one step whose run ended while the daemon was down gets one run for the missed fire time; the same workflow with an `on_success` command gets none, and the command of the found run is launched. That is what KL5 and A8 say.

Probe and case: p01 is case 1, p09 2, p37 3, p26 4, p15 5, p07 6, p38 7, p08 8, p39 9, p40 10, p24 11, p41 12, p36 13, p45 14, p46 15, p17 16, p18 17, p02 18, p03 19, p04 20, p05 21, p29 22, p30 23, p06 24, p19 25, p31 26, p32 27, p10 28, p11 29, p44 30, p33 31, p12 32, p13 33, p14 34, p34 35, p35 36, p43 37, p20 38, p21 39, p16 40, p42 41, p22 42, p23 43, p25 44; p27 and p28 are the probes for KL5.

### What the probes corrected in the design

- A run that is created through the store of the fixture is recorded as the event `create`, not as `run queued`. The first probes counted `run queued` and so asserted nothing about new runs; they were corrected, and `test-cases.md` names `fixture.count("create")`.
- `Engine::resume` of a run that was found in needs attention answers `Ok` once the tasks have settled after the recovery, and also right after the recovery: the run task of the adoption comes to rest in its first poll, before the task of the resume runs (208 RE3). A first draft of case 37 expected `NotAtRest`; the case now settles and expects `Ok`, and `NotAtRest` is left to the frozen cases of 208.
- Under the fault F1 a case with a ready step in the newer run fails only at the reading of `is_open()` at the return. So that reading stays in the cases 20 to 23 (`test-cases.md`, section 10).
- Under the fault F7 the probe of case 7 passed while that of case 6 failed. Both read the active runs after the launch of the step of the good run. The likely reason, which no run checked, is the order: in case 7 the failing run is the later one, so its cancel need not have ended when the launch of the older run is seen. The table lists what was seen to fail, so case 7 is not in the list of F7.

### Not verified

See the specification, section 17. In short: nothing ran on Linux; `cargo fmt`, `scripts/check.sh` and the whole acceptance crate were not run on the prototype; no target with a real wrapper was started and the `pero` binary was never started; the unit cases U1 to U4 and the wording of the log lines have no probe; a store that gives way inside its calls was not tried.

### Checks around the work

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `pgrep -fl "pero wrapper"` at the end: nothing found.
- `df -h /System/Volumes/Data` before the builds: 94 GB free.
- No command was refused.

### Slips

- Once an output file under `target/design1-212/out/` was read with `grep` and not with the file reading tool. Nothing followed from it.
- The first probes held the empty assertions on `run queued` described above; they were found by a probe that failed and corrected before the cases were written down.

### Leftovers

The build folder of the prototype was cleared with `cargo clean` (19539 files, 2.7 GiB) and is gone. What is left can only be removed with `rm`, so it stays, under the ignored `target/` of the worktree, and goes with the worktree when the main session removes it:

- `target/design1-212/tree/`: the copy of the tracked files with the prototype and the probe target;
- `target/design1-212/out/`: 29 output files of the runs above.

`target/main-session/` is the main session’s and was only read.
