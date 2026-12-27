# 014-platform: test cases

Design pass 1, iteration 1. The statement numbers refer to `spec.md`, section 6, and L1 to L5 to section 4.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/platform/` from the specification. The folder is one test target, `platform`, with a `main.rs` that lists its modules, as `contracts_foundation` is.
- **U**: unit test next to the code, written by the developer. It runs on both systems.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. A scratch file that a command needs goes under `target/` of the worktree, which git ignores, or into the system temp directory. Nothing is deleted with `rm`.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree. There is no pull request at that step.

Every expected value of kind A and U below was checked on macOS against a throwaway implementation of the interface. No Linux machine was at hand. Where a case expects something else on Linux, the Linux expectation comes from the documentation of the kernel and the C library and is first checked by GitHub Actions when the task is published; these cases are marked “Linux branch” and listed at the end.

## Conventions for the tests

- `ts("…")` stands for `"…".parse::<Timestamp>().unwrap()`, and `T0` for `ts("2026-12-25T03:00:00Z")`.
- **No real time.** A test never sleeps and never reads the system time; clippy rejects both in the acceptance crate too. A test that needs the current time takes it from `SystemClock::new().now()`.
- **Polling by hand.** A sleep is polled with `sleep.as_mut().poll(&mut Context::from_waker(&waker))`, where the waker is built from a type that implements `std::task::Wake` and counts its wake-ups. “Woken” below is that count.
- **Paused.** A case marked “paused” runs under `#[tokio::test(flavor = "local", start_paused = true)]`. `advance(d)` stands for `tokio::time::advance(d).await`. A test never awaits a sleep or a task that the implementation would have to wake: it advances the timer and then checks a count or a flag, so a wrong implementation fails an assertion and does not hang.
- **Replacing a file.** The test writes the new content to another name in the same folder and renames it over the file, with `std`, not with `write_atomic`.
- **Processes.** `HUGE` is 2 147 483 647, an id that no process has on either system. `other(start)` is `format!("{start}0").parse::<ProcessStart>().unwrap()`, a valid value that differs from `start`. A child is started with `std::process::Command`; “in its own group” means `.process_group(0)`. `run(program, args)` runs a command and gives its standard output without the surrounding whitespace, or nothing when the command cannot be started or does not exit with 0.
- **Waiting for an event.** `ended(pid)` polls `process_start(pid)` until it is `Ok(None)`, with `std::thread::yield_now()` between the rounds and at most ten million rounds; more rounds fail the test. Every helper process ends by itself after 30 seconds at the latest.
- **Signals for a group.** A test signals a group only after it has read the line that the script prints after its last `&` (SG4).
- **Two systems.** The acceptance crate uses no `cfg(target_os)`. A case that expects different things branches on `Platform::current()`. “Not root” means that the case returns at once, and passes, when `current_uid() == 0`.
- Root files are found from `env!("CARGO_MANIFEST_DIR")` of the acceptance crate, two folders up. Every file that a test writes is in a `tempfile::tempdir()`.

## Skeleton

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports from the crate root `Platform`, `TEST_CLOCK_ENV`, `SystemClock`, `FileClock`, `clock_from_env`, `ClockError`, `Pid`, `PidError`, `ProcessStart`, `ProcessStartError`, `process_start`, `process_is_alive`, `ProcessError`, `Signal`, `SignalTarget`, `SignalOutcome`, `send_signal`, `SignalError`, `User`, `current_uid`, `user_by_uid`, `UserError`, `host_name`, `HostNameError`, `write_atomic`, `AtomicWriteError`; it reads the four constants | It compiles; `TEST_CLOCK_ENV == "PERO_TEST_CLOCK"`, `SystemClock::MAX_TIMER_WAIT` is 30 seconds, `FileClock::POLL_INTERVAL` is 10 milliseconds, `ProcessStart::MAX_LEN == 80` | G1, CE1 | A |
| 2 | None | A function with the bound `T: Send + Sync + 'static` is called for `Platform`, `SystemClock`, `FileClock`, `Pid`, `ProcessStart`, `Signal`, `SignalTarget`, `SignalOutcome`, `User`. Three constants are declared: `Platform::current()`, `Pid::new(1)` and `SystemClock::new()`. A `HashSet` takes tuples of `Platform`, `Pid`, `Signal`, `SignalTarget` and `SignalOutcome`. A `User` is built from its three fields, cloned and compared. A function with the bound `C: Clock` takes a `SystemClock`, a `FileClock` and `SystemClock::default()`; `Arc::new(SystemClock::new())` is assigned to a `SharedClock` | It compiles; the clone of the user equals the user | Section 5 | A |
| 3 | `pid = Pid::new(7)`; a cause `std::io::Error::other("cause")`; the paths `/proc/7/stat`, `/d/.f.tmp` and `/d/f` | Build every variant of every error enum by hand, and print it. The variants and what they print, in the order of section 5: `ClockError::Read` with `/d/f`; `ClockError::Malformed` with `/d/f` and the error of `"soon".parse::<Timestamp>()`; `PidError::OutOfRange { raw: 0 }`; `ProcessStartError::Malformed { value: "A b" }`; `ProcessError::NotPermitted`, `Read`, `Malformed`, `Os` for process 7; `SignalError::Protected` for `Process(1)`, `NotPermitted` for `Group(7)`, `Os` for `Process(7)`; `UserError::Lookup { uid: 501 }`, `NameNotUtf8 { uid: 501, name: "a\u{fffd}" }`, `Groups { name: "ada" }`; `HostNameError::Os`, `NotUtf8 { name: "h\u{fffd}" }`; `AtomicWriteError::NoFileName` with `/`, `Create` and `Write` with `/d/.f.tmp`, `Rename` with both paths | Each is accepted by a function with the bound `E: std::error::Error + Send + Sync + 'static`. The texts: `cannot read the test clock file /d/f`; `the test clock file /d/f does not hold a timestamp`; `process id 0 is not valid: a process id is a number from 1 to 2147483647`; `process start "A b" is malformed: expected 1 to 80 characters from a to z, 0 to 9, ':' and '-'`; `not permitted to look at process 7`; `cannot read /proc/7/stat to look at process 7`; `cannot parse /proc/7/stat to look at process 7`; `the system cannot describe process 7`; `refusing to signal process 1: process 1 and its group are never signalled`; `not permitted to signal process group 7`; `cannot signal process 7`; `cannot look up the user with id 501`; `the name "a\u{fffd}" of the user with id 501 is not valid UTF-8`, with the character U+FFFD itself between the quotes; `cannot look up the groups of the user "ada"`; `cannot read the host name`; `the host name "h\u{fffd}" is not valid UTF-8`, likewise; `cannot write to /: the path has no file name`; `cannot create the temporary file /d/.f.tmp`; `cannot write the temporary file /d/.f.tmp`; `cannot rename /d/.f.tmp to /d/f`. `source()` is `Some` exactly for the variants that have a `source` field | G3 | A |
| 4 | The local diff between main and the task branch | Read `src/lib.rs` | No module is public; the names re-exported are exactly those of section 5; the crate documentation says what the crate is for and that `unsafe` lives only in `src/sys/` | G1, L1 | R |

## The system

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 5 | None | `Platform::current()`, and `run("uname", ["-s"])` | `Platform::Linux` when the command prints `Linux`, `Platform::Macos` when it prints `Darwin`; any other output fails the test | O1 | A |
| 6 | The diff | Read `src/sys/mod.rs` | For a system other than Linux and macOS it holds a `compile_error!` with the text `Pero supports Linux and macOS only` | O2 | R |

## System clock

`clock` is `SystemClock::new()`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 7 | An empty temporary folder | `before = clock.now()`; write a file; read the time of its last change, `m`, in whole milliseconds since 1970; `after = clock.now()` | `before.as_unix_millis() - 2000 <= m` and `m <= after.as_unix_millis() + 2000` | SC1 | A |
| 8 | A plain `#[test]`, no runtime | Poll once each of `clock.sleep_until(Timestamp::UNIX_EPOCH)`, `clock.sleep_until(ts("2026-12-01T00:00:00Z"))` and `clock.sleep(Duration::ZERO)` | Each is `Ready` at that poll; nothing panics; woken is 0 | SC2, SC6 | A |
| 9 | Paused. `sleep = clock.sleep_until(Timestamp::MAX)` | Poll; `advance(MAX_TIMER_WAIT - 1 s)`; `advance(2 s)`; poll; `advance(MAX_TIMER_WAIT - 1 s)`; `advance(2 s)`; poll | The first poll is `Pending` and woken is 0. After the first advance woken is still 0; after the second it is 1. The second poll is `Pending`. After the third advance woken is still 1; after the fourth it is 2. The last poll is `Pending` | SC3, SC5 | A |
| 10 | Paused. The same sleep, and two wakers, `a` and `b` | Poll with `a`; `advance(20 s)`; poll with `b`; `advance(9 s)`; `advance(2 s)` | Both polls are `Pending`. After `advance(9 s)` neither waker was woken: the timer of the first poll is kept and is not set again. After `advance(2 s)`, `a` was not woken and `b` was woken once | SC3 | A |
| 11 | Paused. `sleep = clock.sleep(Duration::from_secs(10))` | Poll; `advance(11 s)` | The poll is `Pending` and woken is 0; after the advance woken is at least 1: the timer was set for the time that was left, not for 30 seconds | SC3, SC5, SC6 | A |
| 12 | Paused | Poll once each of `clock.sleep(Duration::from_secs(u64::MAX))` and `clock.sleep_until(Timestamp::MAX)` | Both are `Pending`; nothing panics | SC6 | A |
| 13 | Paused. The waiting loop of L5 with a time source that the test sets, at `T0`; the longest wait is 30 seconds; the deadline is `T0` plus 100 seconds | (a) Poll; set the time to the deadline; poll. (b) A new loop: poll; set the time to the deadline; do not poll; `advance(29 s)`; `advance(2 s)`; poll | (a) `Pending`, then `Ready` without any advance. (b) Woken is 0 after 29 seconds and 1 after 31; the poll is `Ready` | SC2, SC5 | U |
| 14 | Paused. The same loop, the deadline `T0` plus 10 seconds | Poll; set the time to `T0` minus 1 hour; `advance(11 s)`; poll; `advance(31 s)`; poll; set the time to the deadline; `advance(31 s)`; poll | `Pending`, `Pending`, `Pending`, then `Ready`: a clock that is set back keeps the sleep waiting | SC5 | U |
| 15 | Paused. The same loop, the deadline `T0` plus 10 seconds | Poll; `advance(9 s)`; set the time to the deadline; `advance(2 s)`; poll | Woken is 0 after 9 seconds and 1 after 11; the poll is `Ready`: the timer was set for the 10 seconds that were left, so a clock that runs evenly completes the sleep after 10 seconds and not after 30 | SC3, SC5 | U |
| 16 | The conversion of L5 | Give it `UNIX_EPOCH` minus 1 second, `UNIX_EPOCH`, `UNIX_EPOCH` plus 1 999 microseconds, the system time of `T0`, and `UNIX_EPOCH` plus 400 000 000 000 seconds | `Timestamp::UNIX_EPOCH`, `Timestamp::UNIX_EPOCH`, 1 millisecond after it, `T0`, `Timestamp::MAX` | SC1 | U |
| 17 | The diff | Read `src/clock.rs` | The documentation of both clocks states the precondition of SC4. A sleep starts no task and no thread and holds nothing but its deadline, its time source and its timer. The system time is read and the Tokio timer is used only in this file, under `#[allow(clippy::disallowed_methods, reason = "…")]` with the reason written out. The sleep is a future with a `poll` written by hand, which reads the time before it looks at its timer | SC2, SC4, SC7, L4 | R |

## Test clock

`path` is a file `clock` in a temporary folder that holds `2026-12-25T03:00:00Z`, and `clock` is `FileClock::open(&path).unwrap()`, unless the row says otherwise.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 18 | The file ends with a line feed | `clock.now()`; then, each time after replacing the file, `clock.now()` again: `2026-12-25T04:00:00.250Z`; a space, a tab, `2026-12-25T02:00:00Z`, a carriage return and a line feed; `2026-12-25T05:00:00.000Z` | `T0`; `ts("2026-12-25T04:00:00.250Z")`; `ts("2026-12-25T02:00:00Z")`, which is earlier than the time before; `ts("2026-12-25T05:00:00Z")` | FC1, FC3 | A |
| 19 | `clock.now()` was `T0` | Replace the file with `soon`, then with an empty file, then remove it, and call `clock.now()` after each step; write `2026-12-25T05:00:00Z` to the path again; `clock.now()` | `T0` three times, then `ts("2026-12-25T05:00:00Z")` | FC3 | A |
| 20 | `a = clock`, `b = a.clone()` | Replace the file with `2026-12-25T04:00:00Z`; `a.now()`; remove the file; `b.now()`. Then write `2026-12-25T05:00:00Z`; `c = FileClock::open(&path)`; write `2026-12-25T06:00:00Z`; `a.now()`; remove the file; `c.now()`; `b.now()` | `a` gives 04:00 and `b`, which never read that time itself, gives 04:00 too. Then `a` gives 06:00; `c`, a clock of its own, gives 05:00; `b` gives 06:00 | FC3, FC4 | A |
| 21 | A temporary folder | `FileClock::open` of: (a) a path that does not exist; (b) the folder itself; (c) a file with the bytes `0xff 0xfe 0x0a`; (d) a file with `2026-12-25 03:00:00`; (e) an empty file; (f) a file with `2026-12-25T03:00:00z`; (g) a file with a space, `2026-12-25T03:00:00Zx`, a space and a line feed | (a), (b), (c): `ClockError::Read` whose `path` is the path given; for (a) the text is `cannot read the test clock file ` followed by the path. (d) to (g): `ClockError::Malformed` whose `path` is the path given; for (d) the text is `the test clock file ` + the path + ` does not hold a timestamp` and `source()` is `Some`; for (g) the `source` field equals `TimestampError::Malformed { value: "2026-12-25T03:00:00Zx".to_owned() }` | FC1, FC2 | A |
| 22 | A plain `#[test]`, no runtime | Poll once each of `clock.sleep_until(T0)`, `clock.sleep_until(ts("2026-12-25T02:59:59Z"))` and `clock.sleep(Duration::ZERO)`. Then `sleep = clock.sleep_until(ts("2026-12-25T03:00:10Z"))`; replace the file with `2026-12-25T03:00:10Z`; poll `sleep` for the first time | Each is `Ready`, the last one too: the file is read at the poll and not when the sleep is created. Nothing panics | FC5 | A |
| 23 | Paused. `sleep = clock.sleep_until(ts("2026-12-25T03:00:10Z"))` | Poll; `advance(3600 s)`; poll; replace the file with `2026-12-25T03:00:09.999Z`; poll; replace it with `2026-12-25T03:00:10Z`; poll, without any advance | `Pending`, `Pending`, `Pending`, `Ready`: real time alone completes nothing, and the file is read at every poll | FC5, FC6 | A |
| 24 | Paused. The same sleep | Poll; `advance(POLL_INTERVAL * 2)`; poll; replace the file with `2026-12-25T03:00:10Z`; do not poll; `advance(POLL_INTERVAL * 2)`; poll | The first poll is `Pending` and woken is 0. After the first advance woken is at least 1. The second poll is `Pending`. After the second advance woken is greater than before it. The last poll is `Ready` | FC6 | A |
| 25 | Paused. `sleep = clock.sleep(Duration::from_secs(20))`, not polled yet | Replace the file with `2026-12-25T03:00:10Z`; poll; replace it with `2026-12-25T03:00:19.999Z`; poll; replace it with `2026-12-25T03:00:20Z`; poll | `Pending`, `Pending`, `Ready`: the deadline is `T0` plus 20 seconds, fixed when `sleep` was called | FC7 | A |
| 26 | Paused. `task = tokio::task::spawn_local(clock.sleep_until(ts("2026-12-25T03:00:10Z")))` | `tokio::task::yield_now().await`; `advance(POLL_INTERVAL * 5)`; `yield_now().await`; replace the file with `2026-12-25T03:00:10Z`; `advance(POLL_INTERVAL * 2)`; `yield_now().await`. Read `task.is_finished()` after each `yield_now` | `false`, `false`, `true`. The test does not await the task | FC5, FC6 | A |
| 27 | Paused. The file holds `9998-12-31T23:59:59.998Z` | Poll once `clock.sleep(Duration::from_secs(u64::MAX))`; replace the file with `9998-12-31T23:59:59.999Z`; poll once a new `clock.sleep(Duration::from_secs(u64::MAX))` | `Pending`, then `Ready`; nothing panics | FC7 | A |

## The clock of a process

A test cannot set a variable of its own process without `unsafe`. The cases start a child: the test executable itself (`std::env::current_exe()`) with the arguments `--exact <name of the helper test> --nocapture --test-threads=1`, a marker variable set, and `PERO_TEST_CLOCK` set or removed as the row says. The helper test returns at once when the marker is not set; else it calls `clock_from_env()` once and prints a line feed and then one line that starts with `CHILD `, followed by `now=` and `clock.now()`, or by `error=` and the error. The line feed comes first because the test harness may have written the name of the test on the same line. “The child prints” below is that line without `CHILD `; the child must exit with 0.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 28 | A file that holds `2031-01-02T03:04:05.678Z` and a line feed | The child with `PERO_TEST_CLOCK` set to the path of the file | It prints `now=2031-01-02T03:04:05.678Z` | CE3 | A |
| 29 | A temporary folder | The child with the variable set to (a) a path in the folder that does not exist; (b) the empty value; (c) a file that holds `tomorrow` | (a) `error=cannot read the test clock file ` + the path. (b) `error=cannot read the test clock file `, which ends with the space. (c) `error=the test clock file ` + the path + ` does not hold a timestamp`. In no case a time | CE3 | A |
| 30 | None | `before = SystemClock::new().now()`; the child with the variable removed from its environment; `after = SystemClock::new().now()` | It prints `now=` and a timestamp `t` with `before - 2000 ms <= t <= after + 2000 ms` | CE2 | A |
| 31 | The diff | Read `clock_from_env` | It reads the variable with `std::env::var_os(TEST_CLOCK_ENV)` at every call and keeps nothing in a static | CE4, G4 | R |

## Process ids and the text of a process start

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 32 | None | `Pid::new` of 0, 1, `HUGE`, `HUGE + 1` and `u32::MAX` | `Err(PidError::OutOfRange { raw: 0 })`; `Ok` with `get() == 1`; `Ok` with `get() == HUGE`; `Err(OutOfRange { raw: 2147483648 })`; `Err(OutOfRange { raw: 4294967295 })` | PI1 | A |
| 33 | None | Print `Pid::new(4242)`; compare `Pid::new(9)` and `Pid::new(10)`; `Pid::current().get()` | `4242`; the first is less; `std::process::id()` | PI2, PI3 | A |
| 34 | None | Parse as `ProcessStart`: `linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345`, `macos:1798167600123456`, `a`, and 80 times `a` | Each is `Ok`; `as_str()` and `to_string()` give the text back; two values parsed from the same text are equal, and the first two differ | PS1 | A |
| 35 | None | Parse as `ProcessStart`: the empty text, 81 times `a`, `Linux:1`, `linux 1`, `linux_1`, `linux.1`, `é`, and `macos:1` followed by a line feed | Each is `Err(ProcessStartError::Malformed { value })` with `value` the whole input | PS1 | A |

## Processes

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 36 | `me = Pid::current()` | `start = process_start(me)`; `process_start(me)` again; `process_is_alive(me, &start)`; `process_is_alive(me, &other(&start))`; parse `start.as_str()` | `Ok(Some(_))`; the same value again; `Ok(true)`; `Ok(false)`; a value equal to `start` | PS1, PS2, PS3, PS9 | A |
| 37 | The same `start` | Branch on `Platform::current()`. Linux: read `/proc/sys/kernel/random/boot_id` and `/proc/self/stat` in the test; take from the second what follows the last `)`, split it at whitespace and take the piece with index 19. macOS: take what follows `macos:` in `start.as_str()` and parse it as a `u64` | Linux branch: `start.as_str()` is `linux:` + the trimmed boot id + `:` + that piece. macOS: the text starts with `macos:`, the rest is a number, and that number divided by 1000 lies between `SystemClock::new().now()` minus one day and plus two seconds, in milliseconds | PS4 | A |
| 38 | A child `sleep 30` | `start = process_start(pid)`, twice; `process_is_alive(pid, &start)`; `process_is_alive(pid, &other(&start))`; then `child.kill()` and `child.wait()`; `process_start(pid)`; `process_is_alive(pid, &start)` | `Ok(Some(_))`, the same value twice; `Ok(true)`; `Ok(false)`; after the child was collected, `Ok(None)` and `Ok(false)` | PS2, PS3, PS5, PS9 | A |
| 39 | None | `process_start(Pid::new(HUGE))`; `process_is_alive` of that id with the start of the own process | `Ok(None)`; `Ok(false)` | PS5, PS9 | A |
| 40 | A child `true`, not waited for | `ended(pid)`; `process_start(pid)`; `process_is_alive(pid, &"a".parse().unwrap())`; then `child.wait()` | `ended` returns: the process that has ended and is not collected stops counting as running. `Ok(None)`; `Ok(false)` | PS5, PS9 | A |
| 41 | Not root. `first = Pid::new(1)`; `mine` is the start of the own process | `process_is_alive(first, &mine)`; `process_start(first)` | `Ok(false)` on both systems. Linux branch: `process_start` is `Ok`. macOS: it is `Err(ProcessError::NotPermitted { pid })` with `pid == first`, and prints `not permitted to look at process 1` | PS6, PS9 | A |
| 42 | The Linux reading of L5, given a folder that the test fills: `sys/kernel/random/boot_id` holds `2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51` and a line feed; `4242/stat` holds one line in the form of `/proc/<pid>/stat`: the command `(sleep)`, the state `S`, `8412345` as field 22, and more fields after it | Read the start of process 4242 | `Ok(Some(_))` with the text `linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345`, which parses as a `ProcessStart` | PS4, PS8 | U |
| 43 | The same folder, with other stat lines | (a) The command is `(a) R (b c)` and field 22 is `77`. (b) The state is `Z`, then `X`, then `x`. (c) Process 4243, which has no folder. (d) The boot id is 40 times `a` and field 22 is 20 times `9` | (a) The text ends with `:77`. (b) `Ok(None)` each time. (c) `Ok(None)`. (d) `Ok(Some(_))` with a text of 67 characters | PS5, PS8 | U |
| 44 | The same folder | (a) No boot id file, for process 4242 and for 4243. (b) The boot id is empty, a line feed only, `2B0E`, `boot id`, or 41 times `a`. (c) The stat line has no `)`; has only six fields; has `-5`, `7x` or 21 times `9` as field 22. (d) `4242/stat` is a folder. (e) Not root: `4242/stat` has the permissions 0o000 | (a) `Err(ProcessError::Read { .. })` with the path of the boot id file, for both ids: a missing answer is not a dead process. (b) `Err(Malformed { .. })` with the path of the boot id file. (c) `Err(Malformed { .. })` with the path of the stat file. (d) `Err(Read { .. })` with the path of the stat file. (e) `Err(NotPermitted { .. })` | PS6, PS7, PS8 | U |
| 45 | The diff | Read `src/sys/macos.rs`, `src/sys/procfs.rs` and `process_is_alive` | macOS: the return value of `proc_pidinfo` is compared with the size of the structure; `ESRCH` gives `Ok(None)`, `EPERM` gives `NotPermitted`, the status `SZOMB` gives `Ok(None)`, anything else `Os`. Linux: a read that reports “no such process” gives `Ok(None)`. Only `NotPermitted` becomes `Ok(false)`; every other error is passed on. Nothing is remembered between calls | PS5, PS6, PS7, PS8, PS9, G4 | R |

## Signals

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 46 | For `Signal::Terminate`, then for `Signal::Kill`: a child `sleep 30` | `send_signal(SignalTarget::Process(pid), signal)`; `child.wait()` | `Ok(SignalOutcome::Sent)`; the child was ended by signal 15 for `Terminate` and by signal 9 for `Kill` (`ExitStatusExt::signal`) | SG1, SG2, SG4 | A |
| 47 | For each of the two signals: a child in its own group, with its standard output in a pipe: `sh -c 'sh -c "sleep 30 & echo started; wait; echo survived" & wait'` | Read the line `started`; `send_signal(SignalTarget::Group(pid), signal)`; read the output to its end; `child.wait()` | `Ok(Sent)`; the rest of the output is empty, so the inner shell and its `sleep` took the signal too: a signal for the leader alone would leave them, and `survived` would be printed; the child was ended by signal 15 or 9 | SG1, SG2 | A |
| 48 | A child in its own group, with its standard output in a pipe: `sh -c 'sleep 30 & echo $!; wait'` | Read the line and parse it as the id `member`; `send_signal(Process(leader), Terminate)`; `child.wait()`; `process_start(member)`; `send_signal(Group(leader), Kill)`; read the output to its end | `Ok(Sent)`; the leader was ended by signal 15; `Ok(Some(_))`: the member is not touched by a signal for the leader alone; `Ok(Sent)` for the group whose leader has ended; the rest of the output is empty | SG2, SG4 | A |
| 49 | `huge = Pid::new(HUGE)` | `send_signal` for `Process(huge)` and `Group(huge)`, each with both signals | `Ok(SignalOutcome::NoSuchProcess)` four times | SG5 | A |
| 50 | `first = Pid::new(1)` | `send_signal` for `Process(first)` and `Group(first)`, each with both signals; print the error for `Group(first)`; print `SignalTarget::Process(huge)` and `SignalTarget::Group(huge)`; `SignalTarget::Group(huge).pid()` | `Err(SignalError::Protected { target })` four times, with the target that was given; `refusing to signal process group 1: process 1 and its group are never signalled`; `process 2147483647` and `process group 2147483647`; `huge` | SG2, SG3 | A |
| 51 | A child `true`, not waited for; then a second child `true` in its own group, not waited for | `ended(pid)`; `send_signal(Process(pid), Kill)`; `child.wait()`. For the second: `ended(pid)`; `send_signal(Group(pid), Kill)`; `child.wait()` | Both results are `Ok`, with either outcome. On macOS the system answers “not permitted” for the group, and the result is `Ok` all the same | SG4, SG6, SG7 | A |
| 52 | Not root. `run("ps", ["-A", "-o", "pid=,ruid=,uid="])`; the case returns when that gives nothing. Of the lines whose second and third column are both `0`, take the lowest id above 1; the case returns when there is none | `send_signal(SignalTarget::Process(that id), Signal::Terminate)` | `Err(SignalError::NotPermitted { target })` with the target that was given; it prints `not permitted to signal process ` + the id | SG6 | A |
| 53 | The diff | Read `send_signal` and the function in `src/sys/` that calls `kill` | Id 1 is refused before any call. The number given to `kill` is the id for a process and its negation for a group, so it is never 0, -1 or 1. `ESRCH` gives `NoSuchProcess`. The exception of SG6 applies only when `Platform::current()` is `Platform::Macos`, only for a group, and only when `process_start` of the id is `Ok(None)`. Any other answer is `SignalError::Os` | SG3, SG5, SG6, SG8 | R |

## Users and the host name

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 54 | None | `current_uid()` | The number that `run("id", ["-u"])` prints | US1 | A |
| 55 | `uid = current_uid()`; `name = run("id", ["-un"])` | `user_by_uid(uid)`. When `name` is nothing, the system has no name for this user, and the case expects `Ok(None)`. Else also `run("id", ["-Gn", name])` and `run("id", ["-gn", name])` | `Ok(Some(user))` with `user.uid == uid` and `user.name == name`. `user.groups` is sorted and holds no name twice. The groups, joined with spaces, split at whitespace, without the pieces that are all digits, and sorted, equal the output of `id -Gn` treated the same way. When the output of `id -gn` is not all digits, `user.groups` contains it | US2, US3, US4 | A |
| 56 | None | `user_by_uid(0)`, and `run("id", ["-Gn", "root"])` | `Ok(Some(user))` with `uid` 0 and the name `root`; the groups equal the output of `id`, compared as in case 55 | US2, US3 | A |
| 57 | `run("id", ["2147483000"])` gives nothing; else the case returns | `user_by_uid(2147483000)` | `Ok(None)` | US4 | A |
| 58 | The diff | Read `src/user.rs` and the functions in `src/sys/` that it calls | A missing user is recognised in all three forms of section 9; `ERANGE` makes the buffer grow, up to 1 MiB; the group list grows up to 65 536 entries; a group id without a name, or with a name that is not UTF-8, is left out; the errors are those of US5; nothing is cached | US3, US5, US6, G4 | R |
| 59 | None | `host_name()`, and `run("uname", ["-n"])` | `Ok(name)`, not empty, equal to the output of the command | HN1 | A |
| 60 | The diff | Read `src/host.rs` and the function in `src/sys/` that it calls | The buffer is longer than the longest name of either system (255 bytes) and the name ends at the first zero byte; a failure of the call is `HostNameError::Os`; a name that is not UTF-8 is `NotUtf8` with the lossy text | HN2 | R |

## Atomic write

`dir` is a temporary folder. “The names in `dir`” is the sorted list of its entries.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 61 | `dir` is empty | `write_atomic(dir/state.json, b"{\"a\":1}")`; then `write_atomic(dir/bytes, all)`, where `all` is the 256 byte values from 0 to 255; then `write_atomic(dir/empty, b"")` | Each is `Ok(())`; each file holds exactly the bytes given, the last one none; the names in `dir` are `bytes`, `empty` and `state.json`, so no temporary file is left | AW1, AW2, AW4 | A |
| 62 | `dir/state.json` holds `old`; `dir/keep` is a hard link to it; `inode` is the inode number of `dir/state.json` | `write_atomic(dir/state.json, b"new")` | `Ok(())`; `dir/state.json` holds `new`; `dir/keep` still holds `old`; the inode number of `dir/state.json` differs from `inode`; the names in `dir` are `keep` and `state.json` | AW3, AW4 | A |
| 63 | `dir/.state.json.tmp` holds `half`; `dir/state.json` holds `old` | `write_atomic(dir/state.json, b"new")` | `Ok(())`; the file holds `new`; the only name in `dir` is `state.json` | AW2, AW4 | A |
| 64 | `dir/target` holds `target`; `dir/link` is a symbolic link to it | `write_atomic(dir/link, b"through")` | `Ok(())`; `dir/target` still holds `target`; `dir/link` is no longer a symbolic link (`symlink_metadata`) and holds `through` | AW3 | A |
| 65 | `dir/fresh` is written with `std::fs::write`, and `usual` is its permission bits (`mode() & 0o777`) | `write_atomic(dir/state, b"1")`; read its permission bits; set them to 0o600; `write_atomic(dir/state, b"2")`; read them again | `usual` both times | AW5 | A |
| 66 | `dir` is empty | `write_atomic` with `b"x"` to `/`, to `..`, to the empty path, and to `dir/..` | Each is `Err(AtomicWriteError::NoFileName { path })` with the path given; for `/` it prints `cannot write to /: the path has no file name`; `dir` is still empty | AW6 | A |
| 67 | `dir` is empty | `write_atomic(dir/missing/state.json, b"x")` | `Err(AtomicWriteError::Create { temp, .. })` with `temp == dir/missing/.state.json.tmp`; it prints `cannot create the temporary file ` + that path; `source()` is `Some`; `dir` is still empty, so no folder was created | AW7 | A |
| 68 | `dir/.blocked.tmp` is a folder that holds a file `inside` with `kept` | `write_atomic(dir/blocked, b"x")` | `Err(Create { temp, .. })` with `temp == dir/.blocked.tmp`; `dir/blocked` does not exist; `dir/.blocked.tmp/inside` still holds `kept` | AW7, AW9 | A |
| 69 | Not root. `dir/locked` is a folder that holds a file `state` with `old`; then the permissions of the folder are set to 0o555 | `result = write_atomic(dir/locked/state, b"new")`; set the permissions of the folder back to 0o755; only then look at `result` | `Err(Create { temp, .. })` with `temp == dir/locked/.state.tmp`; `state` still holds `old`; it is the only entry of the folder | AW7, AW9 | A |
| 70 | `dir/folder` is a folder that holds a file `inside` with `kept`; `dir/empty` is an empty folder | `write_atomic(dir/folder, b"x")`; `write_atomic(dir/empty, b"x")` | Both are `Err(AtomicWriteError::Rename { temp, path, .. })`, with `path` the path given and `temp` `dir/.folder.tmp` or `dir/.empty.tmp`; the first prints `cannot rename ` + `temp` + ` to ` + `path`. `inside` still holds `kept`, `dir/empty` is still a folder, and neither temporary file exists | AW8, AW9 | A |
| 71 | `dir/` + 255 times `n` is written with `std::fs::write` and holds `plain`; when that write fails, the file system has a shorter limit and the case returns | `write_atomic` of `b"1"` to that path; then to `dir/` + 250 times `n` | `Err(Create { .. })`, and the file still holds `plain`; then `Ok(())` | AW7, AW9 | A |
| 72 | `dir/state` holds 65 536 times the byte `a`. A second thread reads the file again and again with `std::fs::read`, until a flag is set, and checks every result | The first thread calls `write_atomic(dir/state, …)` 50 times, in turn with 65 536 times `b` and 65 536 times `a`; then it sets the flag and joins the reader | Every write is `Ok(())`. Every read succeeds, has 65 536 bytes, and all its bytes are equal: a reader never sees a missing file or a part of one | AW3 | A |
| 73 | The diff | Read `src/fs.rs` | `File::sync_all` is called on the temporary file before the rename, and the folder is not flushed. A failed write or flush is `AtomicWriteError::Write`. After an error the temporary file is removed, and a failure of that removal does not replace the first error; nothing is removed when the temporary file could not be opened. A path that is only a file name gives a temporary file in the current folder. No folder is created and no lock is taken | AW2, AW8, AW9, AW10 | R |

## Workspace and structure

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 74 | The root `Cargo.toml`, read with `toml` | Look at `workspace.dependencies` | `pero-platform` is a table whose `path` is `crates/pero-platform`; `libc` is a table with `default-features = false` and a `version` that starts with `0.2` | W1 | A |
| 75 | `CLAUDE.md`, read as text | Find the lines that contain `` `pero-platform` \| `` | Exactly one line of the file starts, after its indentation, with `` \| `pero-platform` \| ``; it is the line of section 3.2, and the line before it is the row of `pero-contracts` | W1 | A |
| 76 | `crates/pero-platform/Cargo.toml`, read with `toml` | Look at the tables | `lints.workspace` is `true`. The keys of `dependencies` are exactly `libc`, `pero-contracts`, `thiserror` and `tokio`, each with `workspace = true`, and the `features` of `tokio` are exactly `time`. The keys of `dev-dependencies` are exactly `tempfile` and `tokio`, and the `features` of `tokio` there are exactly `macros`, `rt` and `test-util` | W2 | A |
| 77 | Every `.rs` file under `crates/pero-platform/src`, read as text | Search the text | No file outside `src/sys/` contains `unsafe_code` or `target_os`. No file other than `src/clock.rs` contains `disallowed_methods`. `src/lib.rs` contains the line `#![deny(clippy::undocumented_unsafe_blocks)]`. The folder `src/sys/` holds at least `mod.rs`, `linux.rs`, `macos.rs` and `procfs.rs` | W3, L1, L3, L4 | A |
| 78 | The diff | Read every file under `src/sys/` | Every `unsafe` block makes one foreign call, or reads what one call has just filled in; it sits directly under `#[allow(unsafe_code)]` and has a `// SAFETY:` comment that says why this call is sound, not only what it does. The foreign functions are the seven of section 9 and no other. No function that the folder gives to the rest of the crate is `unsafe`. Pointers to character buffers are converted with `.cast()`. The Linux reading is compiled under `cfg(any(target_os = "linux", test))` and takes the folder as an argument | W3, L2, L5, G2 | R |
| 79 | The diff | Read the diff outside `crates/pero-platform` | The root `Cargo.toml` gained the two lines of section 3.1, each in its alphabetical place, and nothing else. `CLAUDE.md` gained the row of section 3.2 and nothing else. `tests/acceptance/Cargo.toml` gained the three lines of section 3.3 and nothing else. `Cargo.lock` gained only the new crate and what sections 3.1 and 3.3 name. No other crate under `crates/` changed | W1, sections 3 and 10 | R |
| 80 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W4, G2 | C |
| 81 | The same | `cargo build --workspace --locked 2>&1 \| grep -c "unused"` | It prints 0. The printed number decides, not the exit code of `grep` | W4 | C |
| 82 | The same | `cargo test -p pero-acceptance --test platform`, ten times in a row | Every run passes, and no run reports more than 10 seconds in its `finished in` line. A run of about 30 seconds means that a test waited for a `sleep 30` that a signal did not reach; that is a finding, with the name of the slow test | Section 8 | C |
| 83 | The same. On a Mac the other system is `x86_64-unknown-linux-gnu`; on Linux it is `aarch64-apple-darwin` | `cargo check --target <the other system> -p pero-platform --all-targets` | It exits with 0. When Cargo answers that the target is not installed, the case is skipped and `integration-N.md` says so: the other system is then first compiled by GitHub Actions when the task is published | W4, section 8 | C |

## What only one system can check

- **Linux branch**, first run by GitHub Actions at publish time: the Linux half of cases 37 and 41; the real `/proc` behind cases 36, 38, 39 and 40; the answer of Linux in case 51, which the documentation gives as `Sent`; the group list of glibc in cases 55 and 56; case 52 against a process of root on Linux.
- **macOS only**: the macOS half of cases 37 and 41; in case 51 the answer “not permitted” for a group of ended processes, which is the reason for the exception of SG6.
- **Both systems, by the same code**: every other case of kind A, and all cases of kind U. Cases 42 to 44 test the Linux reading on a Mac too, against a folder.
- **No test at all**: O2 (the build error), SC4 (the panic of Tokio without a timer), SC7, CE4, the `Os`, `Lookup`, `Groups`, `NameNotUtf8`, `NotUtf8` and `Write` errors, the flush before the rename, and the limit of SG6 with a process of another user. The reviewer checks them by reading, in cases 6, 17, 31, 45, 53, 58, 60 and 73.

## Coverage

| Statements | Cases |
| --- | --- |
| G1 | 1, 4 |
| G2 | 78, 80, and every case that expects an error and not a panic |
| G3 | 3, 21, 50, 66, 67, 70 |
| G4 | 31, 45, 58 |
| O1, O2 | 5, 6 |
| SC1 to SC7 | 7 to 17 |
| FC1 to FC7 | 18 to 27 |
| CE1 to CE4 | 1, 28 to 31 |
| PI1 to PI3 | 32, 33 |
| PS1 to PS9 | 34 to 45 |
| SG1 to SG8 | 46 to 53 |
| US1 to US6 | 54 to 58 |
| HN1, HN2 | 59, 60 |
| AW1 to AW10 | 61 to 73 |
| W1 to W4 | 74 to 83 |
| L1 to L5 | 4, 13 to 17, 42 to 44, 77, 78 |
| Section 5, derives and bounds | 2, 3 |
| Sections 3, 8 and 10 | 79, 82, 83 |
