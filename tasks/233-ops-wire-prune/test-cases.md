# 233-ops-wire-prune: test cases

Design pass 1, iteration 1. The statements are those of `spec.md`: section 7 (WC, WS, WX, WO, WL, WW), section 6 (WR for the code, WH for the helper, WT for the tests) and section 5.

There are 57 cases. Kind A: 1 to 37. Kind U: 38 to 49. Kind C: 50 to 55. Kind R: 56 and 57. That is 37 of kind A, 12 of kind U, 6 of kind C and 2 of kind R.

Kinds:

- **A**: acceptance test, in the new target `tests/acceptance/tests/ops_wire_prune/`, written from this file and the specification before development. Every case that starts a process starts the real `pero` binary through `pero_acceptance::PruneSandbox`, which the acceptance test author writes first, from section 6 of the specification. The target has its own `main.rs` and `support.rs` and changes no file of another target. The number in a test name is the number of its case; a case with variants “on a fresh start for each” is one test that makes a new sandbox for every variant.
- **U**: unit test in `crates/pero`, written by the developer.
- **C**: a command that the integration tester runs.
- **R**: a point that the code reviewer checks by reading.

## Removal safety of the tests

Section 6 of the specification is binding. In short: a test starts `pero prune` only through `PruneSandbox`; the environment of the process is cleared; every path of a call lies below the test’s own temporary folder, `HOME` included; a call without `--step` names its configuration; a configuration file is one that the helper wrote, with its three roots in the temporary folder; no case names a real path, and the refused data roots are a path of the temporary folder at which nothing is or at which a file is; every case compares the whole output and looks at the whole temporary folder; no test calls `pero_ops::prune` in its own process; nothing runs as the user 0; no `rm`.

Nobody runs `pero prune` from a shell for this task, with whatever arguments. The commands that may be run are those of the cases 50 to 55.

## Conventions for the tests

- `S` is the `PruneSandbox::new()` of the case. `TMP` is `S.root()`, `ROOT` is `S.data_root()`, `HOME` is `S.home()`, `OTHER` is `S.below("other")`. `<X>` in a text stands for the path `X` as a text.
- `T0` is `2026-12-10T03:00:00Z`. `NOW` is `T0` plus 100 days, `2027-03-20T03:00:00.000Z`. Every case sets the clock with `S.clock().set(NOW)` before its first call, unless it names another time. A sandbox starts at `pero_acceptance::t0()`, which is another time.
- `store(root)` is `pero_state::FileStore::new(root)`. `ready(future)` polls the future once with `Waker::noop()` and fails the test when it is not ready.
- `r(d)` is the address of the run `RunId::new(T0 + d days, 0)` of the workflow `portal-export` in the space `team`. `fetch` is the step key of the step `fetch`. `YAML`, `LOG`, `state(r, status)` and `context(r)` are those of the test cases of 230: `started_at` is the start of the run id, and `ended_at` is that plus 7 minutes when the status is finished and absent otherwise.
- `full(root, r, status)` makes a run through `store(root)`, as in the test cases of 230: `create_run` with `state(r, Queued)`, `context(r)`, `YAML` and the step `fetch` waiting; `write_step_state` of that step with one ended attempt; by hand the log of the attempt at `attempt_files(&r, &fetch, 1).log_file` with the bytes `LOG`; then `write_run_state(&state(r, status))` when the status is not `Queued`. The target has these helpers in its own `support.rs`; it copies what it needs and does not include the file of another target.
- `BASE(root)` is `full(root, r(0), Success)`, `full(root, r(20), Failed)`, `full(root, r(70), Success)` and `full(root, r(80), Success)`. A case names no path below a data root itself: `DIR(root, r)` is `store(root).run_files(&r).dir` and `LOGOF(root, r)` is `store(root).attempt_files(&r, &fetch, 1).log_file`.
- `AGE` is the two lines `keep_logs = "30d"` and `keep_runs = "90d"`, each with its line feed. `F` is `S.write_config("pero.toml", ROOT, AGE)` unless a case gives other lines. `F2` is `S.write_config("other.toml", OTHER, "keep_runs = \"1d\"\n")`.
- A call is written as its command line, with its variables beside it: `pero --config F prune --step` is `S.call().front(&["--config", F]).behind(&["--step"]).run()`. `HOME` and the test clock are those of the helper unless the case says otherwise.
- `MAC` is `pero_platform::Platform::current() == Platform::Macos`. `LOGLINE` is the line `daemon log: none` when `MAC`, and no line otherwise.
- `SWEPT0` is the line `swept: parked=0 temporary=0 freed=0 failed=0`. `HEAD(root, time, l, k, s)` is the two lines `cleanup of <root> at <time>` and `rules: keep_logs=<l> keep_runs=<k> max_size_bytes=<s>`. `AGED(v, k, l)` is the line `by age: visited=<v> runs=<k> logs=<l> freed=<n> active=0 unfinished=0 blocked=0 unusable=0`, where `<n>` is one or more decimal digits, and `0` when `k` and `l` are 0.
- “The report is exactly …” names every line of standard output in order; standard output ends with a line feed. Where a report has `<n>` in a line `by age` and in its last line, the two are the same number. `<b>` is one or more decimal digits, the same number wherever a case writes it twice.
- `REPORT(root)` is the report `HEAD(root, NOW, 30d, 90d, none)`, `LOGLINE`, `SWEPT0`, `AGED(3, 1, 1)`, `freed: <n> bytes`. `CLEANED(root)` means: the exit code is 0, standard error is empty, the report is exactly `REPORT(root)`, and `changed(&[DIR(root, r(0)), LOGOF(root, r(20))], &[])` holds. It is what `AGE` does to `BASE` at `NOW`.
- “Fails with `E`” means: the exit code is 1, standard output is empty, and standard error is exactly `pero: `, `E` and a line feed. “Fails with a line that begins with `E`” is the same for a standard error of one line that begins with `pero: ` and `E` and ends with a line feed: the cause that the system names follows and is not compared.
- “Wrong usage” means: the exit code is 2, standard output is empty, and standard error contains `Usage`.
- “Unchanged” is `Pruned::unchanged()`. “Exactly X is gone” is `Pruned::changed(&X, &[])`.
- `LINES(n)` is the text of the test cases of 230: `n` lines of 40 bytes, each `line <number, 9 digits> of the daemon log `, filled with `.` to 39 bytes, and a line feed. `NOISE(n)` is `n` bytes that do not compress, the output of the fixed generator of the tests of 230.
- No test sleeps, uses the network, reads a clock or sets a variable of its own process.

## The command line

Every case of this section starts from `BASE(ROOT)` and `F`, so a process that ran the cleanup would be seen in the folder.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | `BASE(ROOT)`, `F` | (a) `pero --config F --help prune`. (b) `pero --config F prune --help`. (c) `pero --config F help prune` | Each: the exit code 0, standard error empty, unchanged. (a): standard output contains `daemon`, `run`, `prune`, `Removes what the retention rules no longer keep` and `--config <FILE>`, and does not contain `wrapper`. (b) and (c): standard output contains `Usage: pero prune [OPTIONS]`, `--step` and `--config <FILE>` | WC1 | A |
| 2 | `BASE(ROOT)`, `F` | `pero --config F prune extra`; `pero --config F prune --frob`; `pero --config F prune --step=yes`; `pero prune --step --step` with `PERO_VAR_PRUNE_DATA_ROOT` `<ROOT>` and `PERO_VAR_PRUNE_KEEP_RUNS` `90d` | Each: wrong usage; unchanged | WC3, WR4 | A |
| 3 | `BASE(ROOT)`, `F` | `pero prune --config`; `pero prune --config ""`, the second argument being the empty text | Each: wrong usage, so standard error contains `Usage`; unchanged | WC3, WC9 | A |
| 4 | `BASE(ROOT)`, `F` | With `PERO_VAR_PRUNE_DATA_ROOT` `<ROOT>`, `PERO_VAR_PRUNE_KEEP_LOGS` `30d` and `PERO_VAR_PRUNE_KEEP_RUNS` `90d` in each: `pero --config F prune --step`; `pero prune --step --config F`; `pero prune --config=<F> --step` | Each: wrong usage, and standard error contains `the argument '--config <FILE>' cannot be used with '--step': a step takes its settings from its variables`; unchanged | WC6 | A |
| 5 | `BASE(ROOT)`, `BASE(OTHER)`, `F`, and `F3`, which is `S.write_config("three.toml", OTHER, AGE)` | `pero --config F prune --config F3`; `pero --config=<F3> prune --config=<F>`; `pero --config F --config F3 prune`; `pero prune --config F --config F3` | Each: wrong usage, and standard error contains `the argument '--config <FILE>' cannot be used multiple times`; unchanged, so neither data root was cleaned | WC4, WC3 | A |
| 6 | `BASE(ROOT)`, `F`. Nothing is at `S.below("no-clock")` | `pero --config F prune extra` with `clock_file(S.below("no-clock"))` | Wrong usage: the exit code is 2 and not 1. Unchanged | WC8, WR4 | A |

## The report

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 7 | `BASE(ROOT)`, `F` | `pero --config F prune`; then the same call again | The first: `CLEANED(ROOT)`. The second: the exit code 0, standard error empty, the report is exactly `HEAD(ROOT, NOW, 30d, 90d, none)`, `LOGLINE`, `SWEPT0`, `AGED(2, 0, 0)`, `freed: 0 bytes`; unchanged | WC2, WS1, WX2, WX3, WX5, WO1, WO4 | A |
| 8 | `BASE(ROOT)`, `F`, on a fresh start for each | `pero prune --config F`; `pero --config=<F> prune`; `pero prune --config=<F>` | Each: `CLEANED(ROOT)` | WC2 | A |
| 9 | `BASE(ROOT)`, `F`. The clock is set to `T0` plus 21 days | `pero --config F prune`. Then the clock is set to `T0` plus 50 days, and the same call is made again | The first: the exit code 0, standard error empty, the report is exactly `HEAD(ROOT, 2026-12-31T03:00:00.000Z, 30d, 90d, none)`, `LOGLINE`, `SWEPT0`, `AGED(0, 0, 0)`, `freed: 0 bytes`; unchanged. The second: the exit code 0, standard error empty, the report is exactly `HEAD(ROOT, 2027-01-29T03:00:00.000Z, 30d, 90d, none)`, `LOGLINE`, `SWEPT0`, `AGED(2, 0, 1)`, `freed: <n> bytes`; exactly `LOGOF(ROOT, r(0))` is gone | WX3 | A |
| 10 | `ROOT` is an empty folder, made by hand. `F` is `S.write_config("pero.toml", ROOT, "")` | `pero --config F prune` | The exit code 0, standard error empty, the report is exactly `HEAD(ROOT, NOW, none, none, none)`, `LOGLINE`, `SWEPT0`, `freed: 0 bytes`; unchanged | WO1 | A |

## Where the settings come from

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 11 | `BASE(ROOT)`, `BASE(OTHER)`, `F`, `F2` | `pero --config F prune` with `PERO_CONFIG` `<F2>` | `CLEANED(ROOT)`: the option wins, and nothing below `OTHER` changed | WS1 | A |
| 12 | `BASE(ROOT)`, `BASE(OTHER)`, `F`, `F2` | `pero prune` with `PERO_CONFIG` `<F2>` and `PERO_DAEMON_KEEP_RUNS` `95d` | The exit code 0, standard error empty, the report is exactly `HEAD(OTHER, NOW, none, 95d, none)`, `LOGLINE`, `SWEPT0`, `AGED(1, 1, 0)`, `freed: <n> bytes`; exactly `DIR(OTHER, r(0))` is gone | WS1 | A |
| 13 | `BASE(ROOT)`; no configuration file | `pero prune` with `PERO_DAEMON_SPACES_ROOT` `<TMP>/spaces`, `PERO_DAEMON_APPS_ROOT` `<TMP>/apps`, `PERO_DAEMON_DATA_ROOT` `<ROOT>` and `PERO_DAEMON_KEEP_LOGS` `30d` | The exit code 0, standard error empty, the report is exactly `HEAD(ROOT, NOW, 30d, none, none)`, `LOGLINE`, `SWEPT0`, `AGED(3, 0, 2)`, `freed: <n> bytes`; exactly `LOGOF(ROOT, r(0))` and `LOGOF(ROOT, r(20))` are gone | WS1 | A |
| 14 | `BASE(ROOT)`, `BASE(OTHER)`, `F` | `pero --config F prune` with `PERO_DAEMON_DATA_ROOT` `<OTHER>` | `CLEANED(OTHER)`: the variable overrides the file, and nothing below `ROOT` changed | WS1 | A |
| 15 | `BASE(ROOT)`, `F` | `pero --config pero.toml prune`: the file is named by its name alone | `CLEANED(ROOT)`: the working directory of the process is `TMP` | WS1, WH4 | A |
| 16 | `BASE(ROOT)`, `BASE(OTHER)`, `F` | `pero --config F prune` with `PERO_VAR_PRUNE_DATA_ROOT` `<OTHER>`, `PERO_VAR_PRUNE_KEEP_RUNS` `1s` and `PERO_VAR_PRUNE_FROB` `1` | `CLEANED(ROOT)`: without `--step` the variables of a step change nothing, and nothing below `OTHER` changed | WS2 | A |
| 17 | On a fresh start for each: (a) `BASE(ROOT)`, `F`; (b) `BASE(ROOT)` | With the variable `PERO_JUNK` whose value is the two bytes `0x61 0xFF` in each: (a) `pero --config F prune`; (b) the call of case 18 | (a): `CLEANED(ROOT)`. (b): what case 18 expects | WS5 | A |

## The step

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 18 | `BASE(ROOT)` | `pero prune --step` with `PERO_VAR_PRUNE_DATA_ROOT` `<ROOT>`, `PERO_VAR_PRUNE_KEEP_LOGS` `30d`, `PERO_VAR_PRUNE_KEEP_RUNS` `90d` and `PERO_VAR_PRUNE_MAX_SIZE_MB` `100` | The exit code 0, standard error empty, the report is exactly `HEAD(ROOT, NOW, 30d, 90d, 104857600)`, `LOGLINE`, `SWEPT0`, `AGED(3, 1, 1)`, `by size: limit=104857600 before=<b> visited=0 runs=0 freed=0 after=<b> met=yes active=0 unfinished=0 blocked=0 unusable=0`, `freed: <n> bytes`; exactly `DIR(ROOT, r(0))` and `LOGOF(ROOT, r(20))` are gone | WS3, WO1 | A |
| 19 | `BASE(ROOT)`, `BASE(OTHER)`. Nothing is at `S.below("missing.toml")` | `pero prune --step` with `PERO_VAR_PRUNE_DATA_ROOT` `<OTHER>`, `PERO_VAR_PRUNE_KEEP_LOGS` `30d`, `PERO_VAR_PRUNE_KEEP_RUNS` `90d`, `PERO_CONFIG` `<TMP>/missing.toml`, `PERO_DAEMON_DATA_ROOT` `<ROOT>`, `PERO_DAEMON_FROB` `1` and `PERO_VAR_REGION` `eu` | `CLEANED(OTHER)`: no configuration was loaded, and nothing below `ROOT` changed | WS3 | A |
| 20 | `BASE(ROOT)` | `pero prune --step` with `PERO_VAR_PRUNE_DATA_ROOT` `<ROOT>` alone | The exit code 0, standard error empty, the report is exactly `HEAD(ROOT, NOW, none, none, none)`, `LOGLINE`, `SWEPT0`, `freed: 0 bytes`; unchanged | WS3 | A |
| 21 | `BASE(ROOT)`, `F` | (a) `pero prune --step` with `PERO_CONFIG` `<F>` and no variable of a step. (b) `pero prune --step` with `PERO_VAR_PRUNE_KEEP_LOGS` `30d`, `PERO_VAR_PRUNE_KEEP_RUNS` `90d`, `PERO_VAR_PRUNE_MAX_SIZE_MB` `100` and `PERO_DAEMON_DATA_ROOT` `<ROOT>` | Each: fails with `the step variable PERO_VAR_PRUNE_DATA_ROOT is not set: pero prune --step runs only as a step of the built-in cleanup workflow`; unchanged: the command did not fall back to the configuration | WS4, WR2, WO3 | A |
| 22 | `BASE(ROOT)` | `pero prune --step` with `PERO_VAR_PRUNE_DATA_ROOT` `<ROOT>`, `PERO_VAR_PRUNE_KEEP_RUNS` `90d` and one more pair, which replaces the pair of the same name: (a) `PERO_VAR_PRUNE_FROB` `1`. (b) `PERO_VAR_PRUNE_KEEP_LOGS` with the empty value. (c) `PERO_VAR_PRUNE_KEEP_LOGS` `soon`. (d) `PERO_VAR_PRUNE_KEEP_RUNS` `0s`. (e) `PERO_VAR_PRUNE_MAX_SIZE_MB` `0`. (f) `PERO_VAR_PRUNE_KEEP_LOGS` with the one byte `0xFF` | Each fails, and is unchanged. (a) with `the step variable "PERO_VAR_PRUNE_FROB" is none of the variables of pero prune`. (b) with `the step variable PERO_VAR_PRUNE_KEEP_LOGS is set and empty: a rule that is not set has no variable`. (c) with `the value of the step variable PERO_VAR_PRUNE_KEEP_LOGS is not a duration: duration "soon" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d`. (d) with `the value "0s" of the step variable PERO_VAR_PRUNE_KEEP_RUNS is a duration of zero: a rule that is not set has no variable`. (e) with `the value "0" of the step variable PERO_VAR_PRUNE_MAX_SIZE_MB is not a whole number from 1 to 4294967295`. (f) with `the value of the step variable PERO_VAR_PRUNE_KEEP_LOGS is not valid UTF-8` | WS4, WO3 | A |

## A configuration that cannot be loaded, and a clock that cannot be created

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 23 | `BASE(ROOT)`, `F`. Nothing is at `S.below("missing.toml")` | `pero --config <TMP>/missing.toml prune` | Fails with a line that begins with `cannot read the configuration file <TMP>/missing.toml: `; unchanged | WS4, WO3 | A |
| 24 | `BASE(ROOT)`, on a fresh start for each. (a) `F` is `S.write_config("pero.toml", ROOT, "keep_runs = \"0d\"\n")`. (b) `F` is `S.write_config("pero.toml", ROOT, "colour = \"blue\"\n")` | `pero --config F prune` | (a): fails with `the setting keep_runs is not valid in the configuration file <F>, line 4, column 13: the duration "0d" is zero: leave the setting out for no rule`. (b): fails with a line that begins with ``the configuration file <F> is not valid at line 4, column 1: unknown field `colour` ``. Unchanged | WS4, WO3 | A |
| 25 | `BASE(ROOT)`, `F` | `pero --config F prune` with `PERO_DAEMON_FROB` `1` | Fails with `the environment variable PERO_DAEMON_FROB names no setting`; unchanged | WS4, WO3 | A |
| 26 | `BASE(ROOT)`; no configuration file | `pero prune` with `without_home()`, `PERO_DAEMON_DATA_ROOT` `<ROOT>` and `PERO_DAEMON_KEEP_RUNS` `90d` | Fails with `the setting spaces_root is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set spaces_root in the configuration file or with the environment variable PERO_DAEMON_SPACES_ROOT`; unchanged | WS1, WS4, WO3, WT5 | A |
| 27 | `BASE(ROOT)`, `F`. Nothing is at `S.below("no-clock")` | `pero --config F prune` with `clock_file(S.below("no-clock"))` | Fails with a line that begins with `cannot read the test clock file <TMP>/no-clock: `; unchanged | WO3, WX3 | A |

## A refused data root

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 28 | Nothing is at `ROOT`. `F` | `pero --config F prune` | Fails with `the data root <ROOT> does not exist`; unchanged, and nothing is at `ROOT` afterwards | WO2, WR1 | A |
| 29 | A file is at `ROOT`, with the bytes `a file`. `F` | `pero --config F prune` | Fails with `the data root <ROOT> is not a folder`; unchanged | WO2 | A |
| 30 | (a) `BASE(HOME)`, beside the file `keep`; `FH` is `S.write_config("pero.toml", HOME, AGE)`. (b) and (c), on one fresh start: `UP` is `S.below("up")`; `BASE(UP)`; the folder `UP/users/u` with a file `keep`; `FU` is `S.write_config("up.toml", UP, AGE)`. (d), on a fresh start: `BASE(HOME)` | (a) `pero --config FH prune`. (b) `pero --config FU prune` with `HOME` `<UP>/users/u`. (c) After (b), `pero --config FU prune` with the `HOME` of the helper. (d) `pero prune --step` with `PERO_VAR_PRUNE_DATA_ROOT` `<HOME>` and `PERO_VAR_PRUNE_KEEP_RUNS` `90d` | (a) and (d): fails with `the data root "<HOME>" is the home folder "<HOME>" or a folder above it`; unchanged. (b): fails with `the data root "<UP>" is the home folder "<UP>/users/u" or a folder above it`; unchanged. (c): `CLEANED(UP)`, so it was the home folder of (b) that refused it | WX4, WR3, WO2 | A |

## A failure after the report began

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 31 | `ROOT` is a folder made by hand, with a file `runs` that holds the one byte `x`. `F` | `pero --config F prune` | The exit code 1. The report is exactly `HEAD(ROOT, NOW, 30d, 90d, none)`, `LOGLINE`, `stopped: the entry <ROOT>/runs is not a folder`, `freed: 0 bytes`. Standard error is exactly `pero: the cleanup stopped before its end: the entry <ROOT>/runs is not a folder` and a line feed. Unchanged | WO2 | A |
| 32 | `F` is `S.write_config("pero.toml", ROOT, "max_size_mb = 1\n")`. `full(ROOT, r(0), Running)`, so the run keeps its marker. By hand, in the folder `store(ROOT).step_files(&r(0), &fetch).output_dir`, the file `big.bin` with `NOISE(2 097 152)`, synced with `File::sync_all`. The case fails at this point, and says why, when the file takes less than 2 097 152 bytes on disk, 512 times its blocks | `pero --config F prune` | The exit code 1. The report is exactly `HEAD(ROOT, NOW, none, none, 1048576)`, `LOGLINE`, `SWEPT0`, `by size: limit=1048576 before=<b> visited=1 runs=0 freed=0 after=<b> met=no active=1 unfinished=0 blocked=0 unusable=0`, `freed: 0 bytes`, with `<b>` at least 2 097 152. Standard error is exactly `pero: the cleanup is not complete: the size rule is not met` and a line feed. Unchanged | WO2, WT8 | A |
| 33 | `BASE(ROOT)`, `F` | `pero --config F prune` with `closed_stdout()` | The exit code 1. Standard error is one line that begins with `pero: the cleanup stopped before its end: cannot write the report: ` and ends with a line feed. Unchanged: nothing was removed | WO5, WX5 | A |
| 34 | `ROOT` is a folder made by hand, with the file `daemon.log` that holds `LINES(419431)`, 16 777 240 bytes. `F` is `S.write_config("pero.toml", ROOT, "")` | `pero --config F prune` | When `MAC`: the exit code 0, standard error empty, the report is exactly `HEAD(ROOT, NOW, none, none, none)`, `daemon log: trimmed from 16777240 to 4194280 bytes`, `SWEPT0`, `freed: 12582960 bytes`; `changed(&[], &[<ROOT>/daemon.log])` holds, and the file holds exactly the last 4 194 280 bytes of `LINES(419431)`. Otherwise: the exit code 0, standard error empty, the report is exactly `HEAD(ROOT, NOW, none, none, none)`, `SWEPT0`, `freed: 0 bytes`; unchanged. The test writes to its standard error which of the two it compared | WX2, WO1 | A |

## The helper

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 35 | `BASE(ROOT)`, `F`, on a fresh start for each | `pero --config F prune`, and of the result, inside `std::panic::catch_unwind`: (a) `unchanged()`. (b) `changed(&[DIR(ROOT, r(0))], &[])`. (c) `changed(&[DIR(ROOT, r(0)), LOGOF(ROOT, r(20)), DIR(ROOT, r(80))], &[])`. (d) `changed(&[DIR(ROOT, r(0)), LOGOF(ROOT, r(20))], &[])` | (a), (b) and (c) panic. (d) returns an output with the exit code 0 | WH8, WT2 | A |
| 36 | `S` alone | Look at the sandbox; `S.write_config("pero.toml", ROOT, AGE)`; then `pero --config F prune`, with nothing at `ROOT` | `S.root()` is absolute and equals its own `canonicalize()`. `S.spaces_root()` is `TMP/spaces` and `S.apps_root()` is `TMP/apps`, each an empty folder. `S.data_root()` is `TMP/data`, and nothing is there. `S.home()` is `TMP/home` and holds exactly the file `keep` with the bytes `keep\n`. `S.clock().now()` is `pero_acceptance::t0()`. `S.below("a/b")` is `TMP/a/b`. `S.started()` is 0. `write_config` returns `TMP/pero.toml`, whose bytes are exactly the five lines `spaces_root = "<TMP>/spaces"`, `apps_root = "<TMP>/apps"`, `data_root = "<TMP>/data"`, `keep_logs = "30d"`, `keep_runs = "90d"`, each with its line feed. The call fails with `the data root <ROOT> does not exist`, unchanged, and `S.started()` is then 1 | WH1, WH2, WH3 | A |
| 37 | `BASE(ROOT)`, `F`. `HAND` is the file `TMP/hand.toml`, which the test writes itself with the bytes of `F`. `F4` is `S.write_config("four.toml", ROOT, "")`, to which the test then adds the line `keep_runs = "90d"` itself. `tree(TMP)` is taken | Each inside `std::panic::catch_unwind`, on the one sandbox. Calls: (a) `pero --config /nonexistent-pero-233/pero.toml prune`. (b) `pero --config=/nonexistent-pero-233/pero.toml prune`. (c) `pero --config F prune` with `PERO_DAEMON_DATA_ROOT` `/nonexistent-pero-233/data`. (d) `pero prune --step` with `PERO_VAR_PRUNE_DATA_ROOT` `<ROOT>/../data`. (e) `pero --config F prune` with `HOME` as the empty value. (f) The same with `HOME` `relative`. (g) `pero --config F prune` with `without_home()`. (h) `pero --config F prune` with `env("PERO_TEST_CLOCK", S.below("clock"))`. (i) `pero prune`, with nothing more. (j) `pero --config F prune` with `clock_file` of `/nonexistent-pero-233/clock`. (k) `pero --config F prune` with `PERO_DAEMON_DATA_ROOT` as the bytes of `/nonexistent-pero-233/` and the byte `0xFF`. (l) `pero prune --step` with `PERO_VAR_PRUNE_DATA_ROOT` `..`. (m) `pero --config HAND prune`. (n) `pero --config F4 prune`. (o) `pero prune` with `PERO_CONFIG` `<HAND>`. (p) `pero --config hand.toml prune`: the file by its name alone. Then, not calls: `S.below("/x")`; `S.below("a/../b")`; `S.write_config("a/b.toml", ROOT, "")`; `S.write_config("x.toml", Path::new("/nonexistent-pero-233/data"), "")`; `S.write_config("y.toml", <TMP>/x/../data, "")`; `S.write_config("z.toml", ROOT, "socket = \"/nonexistent-pero-233/s\"\n")` | Each of (a) to (p) panics with a message that begins with `the sandbox of pero prune refuses this call: `. Each of the six others panics, and no file is at `TMP/x.toml`, `TMP/y.toml` or `TMP/z.toml`. Afterwards `S.started()` is 0 and `tree(TMP)` is as before | WH5, WH1, WH2, WT4 | A |

## Unit tests

In `crates/pero`. None of them calls `pero_ops::prune`, starts a process or reads a variable of its process (WT7). `TMP` is a `tempfile::tempdir()` of the test, with its path resolved once by `canonicalize()`. “The text of the error” is `chain` of it. “Has the line `L`” speaks of the rendered text of an answer of `parse`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 38 | Nothing | `parse` of `pero prune`; `pero prune --step`; `pero --config a.toml prune`; `pero prune --config a.toml`; `pero --config=a.toml prune`; `pero prune --config=a.toml`; `pero daemon`; `pero run demo hello` | The first: `config` is `None` and the command is `Prune(PruneArgs { step: false })`. The second: `None` and `step: true`. The next four: `Some("a.toml")` and `step: false`. The last two: `None`, and the commands as before this task | WC2 | U |
| 39 | Nothing | `parse` of `pero prune extra`; `pero prune --frob`; `pero prune --step=yes`; `pero prune --step --step`; `pero prune --config`; `pero prune --config ""`; `pero --config a --config b prune`; `pero prune --config a --config b`; `pero --config`; `pero --config a` | Each is an error with the exit code 2 that uses standard error and has a line that begins with `Usage: `. For `pero prune --config` and `pero prune --config ""` the line is `Usage: pero prune [OPTIONS]`; for `pero --config` it is `Usage: pero [OPTIONS] <COMMAND>` | WC3, WC9 | U |
| 40 | Nothing | `config_count` of `pero`; `pero --config a prune`; `pero --config=a prune --config=b`; `pero prune --config --config`; `pero --config a run -- --config b`; `pero --configx --conf -config config`; and of the one argument `--config` in the place of the name of the program. Then `parse` of `pero --config a prune --config b`; `pero --config=a prune --config=b`; `pero --config a daemon --config b`; `pero --config a run demo hello --config b` | The counts: 0, 1, 2, 2, 1, 0, 0. Each `parse` is an error with the exit code 2 that uses standard error and has the line `error: the argument '--config <FILE>' cannot be used multiple times` and the usage of its command: `Usage: pero prune [OPTIONS]`, twice, `Usage: pero daemon [OPTIONS]`, `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>` | WC4, section 5.3 | U |
| 41 | Nothing | `parse` of `pero --config a daemon`; `pero daemon --config a`; `pero --config a run demo hello`; `pero run demo hello --config=a`; `pero --config a wrapper` | Each is an error with the exit code 2 that uses standard error. The first two have the lines `error: the argument '--config <FILE>' cannot be used with the command 'daemon': the command reads no configuration file` and `Usage: pero daemon [OPTIONS]`; the next two the same with `run` and `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`; the last the same with `wrapper` and a line that begins with `Usage: pero wrapper` | WC5 | U |
| 42 | Nothing | `parse` of `pero --config a prune --step`; `pero prune --step --config a`; `pero prune --config=a --step`. Then of `pero --config a prune --step --config b`; `pero --config a prune --step extra` | The first three: an error with the exit code 2 that uses standard error and has the lines `error: the argument '--config <FILE>' cannot be used with '--step': a step takes its settings from its variables` and `Usage: pero prune [OPTIONS]`. The fourth has the line of `TWICE` and not that of `STEP`. The fifth is the answer of `clap`, the text that `Cli::try_parse_from` gives | WC6, WC7 | U |
| 43 | Nothing | `parse` and `Cli::try_parse_from` of every list of the existing test of the unchanged answers, and of `pero prune extra` and `pero prune --frob`. `parse` of `pero run Demo hello`. `parse` of `pero --help`, `pero prune --help` and `pero help prune` | The two give the same text, exit code and stream for every list. The refused name has the line `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`. The helps have the exit code 0 and do not use standard error; the first contains `daemon`, `run`, `prune`, `Removes what the retention rules no longer keep` and `--config <FILE>`; the other two contain `Usage: pero prune [OPTIONS]`, `--step` and `--config <FILE>`; none contains `wrapper` | WC1, WC9 | U |
| 44 | In `TMP`: `a.toml` with the three roots `TMP/spaces`, `TMP/apps`, `TMP/data` and the lines `keep_logs = "30d"`, `keep_runs = "90d"`, `max_size_mb = 100`; `b.toml` with the same two first roots, the data root `TMP/other` and `keep_runs = "1d"`. The tree of `TMP` is taken | `settings(false, ..)` with: (a) `a.toml` and no variable. (b) No file and `PERO_CONFIG` naming `b.toml`. (c) `a.toml` and `PERO_CONFIG` naming `b.toml`. (d) `a.toml`, `PERO_DAEMON_KEEP_RUNS` `95d` and `PERO_DAEMON_DATA_ROOT` `TMP/other`. (e) `a.toml`, `PERO_VAR_PRUNE_DATA_ROOT` `TMP/other`, `PERO_VAR_PRUNE_KEEP_RUNS` `1s`, `PERO_VAR_PRUNE_FROB` `1`, and `PERO_JUNK` with the bytes `0x61 0xFF` | (a), (c) and (e): `PruneSettings { data_root: "TMP/data", keep_logs: Some(30 days), keep_runs: Some(90 days), max_size_bytes: Some(104 857 600) }`. (b): the data root `TMP/other`, `keep_runs` 1 day, the other two `None`. (d): the data root `TMP/other`, `keep_logs` 30 days, `keep_runs` 95 days, 104 857 600 bytes. The tree of `TMP` is as before | WS1, WS2, WS5 | U |
| 45 | `TMP`; nothing is at `TMP/home` or at `TMP/missing.toml` | `settings(false, ..)` with: (a) no file and `HOME` `TMP/home`. (b) No file and no variable. (c) No file and `HOME` with the empty value. (d) `TMP/missing.toml` and `HOME` `TMP/home`. (e) No file, `HOME` `TMP/home` and `PERO_DAEMON_FROB` `1` | (a): `Ok` with the data root `TMP/home/.pero/data` and three `None`. (b) and (c): an error with the text `the setting spaces_root is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set spaces_root in the configuration file or with the environment variable PERO_DAEMON_SPACES_ROOT`. (d): an error whose text begins with `cannot read the configuration file TMP/missing.toml: `. (e): an error with the text `the environment variable PERO_DAEMON_FROB names no setting`. Nothing was created in `TMP` | WS1, WS4, WT5 | U |
| 46 | `TMP` with `a.toml` of case 44; nothing is at `TMP/missing.toml` | `settings(true, ..)` with: (a) no file and `PERO_VAR_PRUNE_DATA_ROOT` `TMP/data`, `PERO_VAR_PRUNE_KEEP_LOGS` `30d`, `PERO_VAR_PRUNE_KEEP_RUNS` `90d`, `PERO_VAR_PRUNE_MAX_SIZE_MB` `100`. (b) `TMP/missing.toml`, `PERO_VAR_PRUNE_DATA_ROOT` `TMP/data`, `PERO_CONFIG` `TMP/missing.toml`, `PERO_DAEMON_FROB` `1`, `PERO_DAEMON_DATA_ROOT` `TMP/other` and `HOME` with the empty value. (c) `a.toml` and `HOME` `TMP/home`. (d) No file, `PERO_VAR_PRUNE_DATA_ROOT` `TMP/data` and `PERO_VAR_PRUNE_KEEP_LOGS` with the one byte `0xFF` | (a): the settings of case 44 (a). (b): `Ok` with the data root `TMP/data` and three `None`. (c): an error with the text `the step variable PERO_VAR_PRUNE_DATA_ROOT is not set: pero prune --step runs only as a step of the built-in cleanup workflow`. (d): an error with the text `the value of the step variable PERO_VAR_PRUNE_KEEP_LOGS is not valid UTF-8` | WS3, WS4, WR2 | U |
| 47 | Nothing | `home` of: `None`; the empty value; `/h`; `relative`; the two bytes `0x2F 0xFF` | `None`, `None`, `Some("/h")`, `Some("relative")`, `None` | WX1 | U |
| 48 | Nothing | `context(NOW, Some("/h"))` and `context(NOW, None)`, with `NOW` as `2027-03-20T03:00:00.000Z` | The first equals `PruneContext { now: NOW, platform: Platform::current(), user: pero_platform::current_uid(), home: Some("/h"), daemon_log: DaemonLogLimits::default() }`, and its `daemon_log` has `max_bytes` 16 777 216 and `keep_bytes` 4 194 304. The second differs in `home: None` alone | WX2 | U |
| 49 | Nothing | `chain` of `CommandError::from` of: `StepVarsError::Missing` for `PERO_VAR_PRUNE_DATA_ROOT`; a `CleanupError` that holds `RootError::NotOwner { path: "/d", owner: 501, user: 502 }`; the error of case 45 (b) | `the step variable PERO_VAR_PRUNE_DATA_ROOT is not set: pero prune --step runs only as a step of the built-in cleanup workflow`; `the data root /d belongs to the user 501, and the cleanup runs as the user 502: run it as the user of the daemon`; the text of case 45 (b) | Section 5.6, WO2, WO3 | U |

## Commands

Each with a time limit, in the worktree of the task, as a user that is not root. `git grep` searches the files that are committed.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 50 | The task branch | `scripts/check.sh` | Green | `CLAUDE.md`, “Commands” | C |
| 51 | The task branch | `cargo test -p pero-acceptance --test ops_wire_prune`; `cargo test -p pero-acceptance --test skeleton`; `cargo test -p pero` | Every test passes. The tests of the cases 1 to 37 are in the first, and those of the cases 38 to 49 in the third. The second is as green as on main: the global option broke no frozen case of 020 | Section 8; M1 and M3 of 020 | C |
| 52 | The task branch | `git diff --stat main -- crates tests scripts .github Cargo.toml`, and `git diff main -- Cargo.lock` | The first names only files of section 9 of the specification, and none of `crates/pero-ops`. The second adds two lines to the entry of `pero` and no `[[package]]` | WW1, WW2 | C |
| 53 | The task branch | `git grep -nE '"prune"' -- tests/acceptance/src tests/acceptance/tests/ops_wire_prune`; `git grep -nE '(pero\|command\|args?)\(.*"prune"' -- tests/acceptance`; `git grep -n -e '"--step' -- tests/acceptance` | The first: one line, in `tests/acceptance/src/prune.rs`, where the helper puts the word between the two lists of arguments. The second: no line outside `tests/acceptance/src/prune.rs`. The third: every line is in `tests/acceptance/tests/ops_wire_prune/` or in `tests/acceptance/src/prune.rs` | WT1, WH3 | C |
| 54 | The task branch | `git grep -nE 'Command\|pero_exe\|std::env\|env::var\|\.spawn\(\|pero_ops\|[^A-Za-z_]Sandbox[^A-Za-z_]\|^Sandbox' -- tests/acceptance/tests/ops_wire_prune` | No line of code: the target starts nothing itself, uses no sandbox but `PruneSandbox`, reads no variable of its process and does not name `pero_ops`. A match in a comment is read by the reviewer | WT1, WT6 | C |
| 55 | The task branch | `git grep -n 'pero_ops::prune(' -- crates/pero`; `git grep -n 'use pero_ops' -- crates/pero`; `git grep -n 'std::env' -- crates/pero/src`; `git grep -n -e 'Command::new' -e 'process::Command' -- crates/pero/src` | The first: one line, in `crates/pero/src/main.rs`. The second: no line. The third: the three lines that main has today, in `daemon.rs` and `main.rs`, and two more in `main.rs`, with `vars_os()` and with `var_os("HOME")`; none in `prune.rs` or `tests.rs`. The fourth: no line | WW3, WW4, WT7, WL1 | C |

In the patterns of the cases 53 and 54 the table writes `\|` for the bar of the pattern; the command has a plain `|` there.

## By reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 56 | `crates/pero/src/main.rs`, `crates/pero/src/prune.rs` | Read the arm of `prune`, `parse`, and the module | The arm is the call of section 5.5: the variables are taken once with `vars_os()`, the time once from the clock, the writer is the locked standard output with no buffer in front of it, and `pero_ops::prune` is awaited once. No path of the code reaches it after an error of `settings`, and nothing replaces settings that could not be taken. The arm opens no socket, installs no signal handler, starts no process and no thread, reads no executable path and none of the stub settings, and writes no `log` record. The three wrong usages are found in `parse`, before the clock. `src/prune.rs` reads no variable, no clock and no argument, and its documentation says so | WR1 to WR4, WX3, WX5, WO4, WL1, WL2, WW5 | R |
| 57 | `tests/acceptance/src/prune.rs`, the target `ops_wire_prune`, and the unit tests of `crates/pero` | Read how a process is started and what every test compares | The helper clears the environment before it sets a variable, sets the working directory to `TMP`, makes the six checks of WH5 before the start and the check of the user first, and takes the tree before and after; `write_config` is the one place that writes a configuration file, and it refuses a data root outside `TMP` and a line with a `/`; it holds no `Sandbox` of the harness and has one place that starts a process; its module documentation states WT1 to WT3. Every case of the target goes through it, compares the whole standard output, the whole standard error and the exit code, and ends each call with `unchanged` or `changed`. No case names a path that is not below `TMP`, but case 37 with `/nonexistent-pero-233`; no case writes a configuration file by hand, but case 37 with its two; no case makes a link. No test of the target calls the cleanup in its own process, sends a signal, sleeps or changes a mode. The unit tests never call `pero_ops::prune`, start no process, and build every value they hand to `settings` themselves | WH1 to WH8, WT1 to WT9 | R |

## Coverage

| Statements | Cases |
| --- | --- |
| WC1 | 1, 43 |
| WC2 | 7, 8, 38 |
| WC3 | 2, 3, 5, 39 |
| WC4 | 5, 40 |
| WC5 | 41 |
| WC6, WC7 | 4, 42 |
| WC8 | 6 |
| WC9 | 3, 39, 43 |
| WS1 | 7, 11 to 15, 26, 44, 45 |
| WS2 | 16, 44 |
| WS3 | 18, 19, 20, 46 |
| WS4 | 21 to 26, 45, 46 |
| WS5 | 17, 44 |
| WX1, WX2 | 7, 34, 47, 48 |
| WX3 | 7, 9, 27, 56 |
| WX4 | 30 |
| WX5 | 7, 33, 56 |
| WO1 | 7, 10, 18, 34 |
| WO2 | 28 to 32, 49 |
| WO3 | 21 to 27, 49 |
| WO4 | 7, 56 |
| WO5 | 33 |
| WO6 | 1 to 34, by their exit codes |
| WL1, WL2 | 55, 56 |
| WW1, WW2 | 52 |
| WW3, WW4 | 55 |
| WW5 | 56 |
| WR1 to WR4 | 2, 6, 21, 28, 30, 46, 56 |
| WH1 to WH8 | 15, 35, 36, 37, 57 |
| WT1 to WT9 | 26, 32, 35, 37, 45, 53, 54, 55, 57 |

WC5 has no acceptance case on purpose: 300 lifts it for `daemon` and `run`, and a frozen test would stand in its way. The user of the context (WX2) is held by every case that cleans: the checks of 230 refuse a data root whose owner is not that user, and the unit case 48 names the value. A data root of another owner, the user root and a second user cannot be made by this loop and stay with 301.
