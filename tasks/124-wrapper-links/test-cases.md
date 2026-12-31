# 124-wrapper-links: test cases

Design iteration 1. The statements are those of `spec.md`: section 5 (NF, NG, NS, NK, NY) and section 8 (XN). “121 G2” is a statement of the 121 specification, “123 CE6” one of the 123 specification, “014 AW3” one of the 014 specification.

**Read section 8 of `spec.md`, and section 6 of the 120 specification, before you run anything.** No test sends a signal, and on a tree with unfinished code only the four commands of XN3 may be run.

Kinds:

- **A**: acceptance test, written by the acceptance test author from this file and frozen before development. Cases 1 to 17 are the new target `tests/acceptance/tests/wrapper_links_pure/` and start no `pero` process. Cases 20 to 28 are the new target `tests/acceptance/tests/wrapper_links/` and start a real `pero wrapper` through the launcher of the harness.
- **U**: unit test, written by the developer in `crates/pero-wrapper/src/tests/`.
- **R**: checked by the code reviewer by reading.
- **C**: a command that the developer runs, in the order given, and that the code reviewer may repeat.
- **I**: run by the integration tester.

The numbers 18, 19, 29 to 39, 48, 49, 58, 59 and 69 are not used.

Which cases fail on main, at 6f11752, is said under each table. A case that passes there is a guard: it holds a behaviour that this task must keep.

## Safety rules for every test

Section 6 of the 120 specification, section 7 of the 121 specification, section 6 of the 122 specification, section 8 of the 123 specification and section 8 of this one bind every case here. In short:

- No test calls `pero_platform::send_signal`, and no test and no test command runs `kill`, `pkill` or `killall`. No case sets a timeout, makes a stop request or calls a `Stopper` (XN1).
- Cases 1 to 17 start no `pero` process and name neither `Launcher`, `launcher`, `Sandbox::start_daemon` nor `pero_exe` (XN2). They and the unit tests outside `real` are the only tests of this task that may be run on a tree with unfinished code (XN3).
- The five commands below end by themselves, at once, also when the test fails or the product does nothing, and leave no process behind (XN4). None writes more than 20 000 bytes to one stream (XN5). No wrapper of a case waits on the clock (XN6).
- A real wrapper is started only through `pero_acceptance::launcher` and awaited only through `pero_acceptance::wait_wrapper` (120 X10).
- A named pipe is used in case 6 and in case 41 only, never with a real wrapper and never in front of a drop. The test makes it with the command `mkfifo`, holds it open itself for reading and writing from before the code under test runs until the test ends, lets that code write at most 100 bytes, and never reads from it (XN7).
- A test looks at a name with `std::fs::symlink_metadata` before it reads it, and fails when the name does not hold what the case expects (XN8).
- Every link leads into a folder that the test made, and no test needs root, a second user, or a folder whose mode it changed (XN9).
- A case that cannot stage what it needs fails with a message that says so: a link, a hard link or a named pipe that cannot be made is a failure of the case and never a reason to leave it out.
- The output of a test run goes to a file, a session never interrupts a running test binary of a wrapper target, and after a run the session looks for leftovers as case 64 says (XN10, XN11).

## Conventions of all acceptance cases

- T0 is the `Timestamp` `2026-12-25T03:00:00.000Z`. `HEADER` is the 11 bytes `pero-log 1` + line feed. `SMALL` is 65 536, which is `MIN_LOG_CAP`.
- **`entry(i, n)`**, **`note(i, bytes, lines)`** and **`header(g)`** are those of the test cases of 123 (“Conventions of cases 1 to 22”), written anew in each target: `entry(i, n)` is a line of output of exactly `n` bytes with its line feed, what `pero_contracts::step_log::encode_line` appends for the time T0 + i ms, the stream `Out` when i is even and `Err` when it is odd, `continued` false, and a text of `n − 30` bytes of the lower-case letter with the number `i mod 26`; `note(i, bytes, lines)` is what `LogEntry::Gap(LogGap { at: T0 + i ms, bytes, lines }).encode` appends; `header(g)` is what `LogHeader { gap_at: Some(LogPosition::new(g)) }.encode` appends. “The entries i to j” are `entry(i, 1000)` to `entry(j, 1000)`, each appended with a call of its own.
- **`BEFORE`** is `HEADER` and the entries 0 to 64: 65 011 bytes. **`AFTER`** is `header(16000)` (21 bytes), the entries 0 to 15, `note(65, 34000, 34)` (50 bytes), the entries 50 to 64 and the entry 65: 32 071 bytes. They are the file of case 6 of 123 before and after its first drop.
- **The folder `outside`** holds, at the start of every case, exactly: the file `victim-log.txt` with 100 bytes of `v`; the file `victim-result.txt` with 100 bytes of `w`; the folder `vault` with the file `vault/keep.txt`, the 5 bytes `keep` + line feed. Nothing has the names `outside/absent-log.txt` and `outside/absent-result.txt`.
- **The picture of `outside`** is a list, sorted by path, of every entry below `outside`, found without following a link: its path, its kind (file, folder, symbolic link, other), and for a file its bytes and its number of names (`std::os::unix::fs::MetadataExt::nlink`), for a symbolic link the text that it holds. The test takes it once, after it has filled `outside` and before it stages anything, and takes it again at the end of the case. **“The picture is unchanged”** means that the two lists are equal. So a file of `outside` that got a second name from the test or from a test command must have one name again at the end, a file there must have its bytes, and no name may be new, such as `absent-log.txt`.
- **To stage** an entry at a name N of the attempt folder is one of these, by its letter:

  | Letter | The entry | Made with |
  | --- | --- | --- |
  | Z | A leftover: a regular file with 100 bytes of `z` | `std::fs::write(N, …)` |
  | S | A symbolic link to a file | `std::os::unix::fs::symlink(T, N)` with `T` = `outside/victim-log.txt`, or `outside/victim-result.txt` when N is a name of the result |
  | D | A symbolic link that leads nowhere | `symlink(T, N)` with `T` = `outside/absent-log.txt`, or `outside/absent-result.txt` when N is a name of the result |
  | F | A symbolic link to a folder | `symlink(outside/vault, N)` |
  | H | A second name of a file (a hard link) | `std::fs::hard_link(T, N)` with `T` as for S |
  | P | A named pipe | The command `mkfifo N`, run to its end with `std::process::Command`, standard input from `/dev/null`; it must end with success |
  | DIR | A folder with a file in it | `create_dir(N)`, then `N/inner.txt` with the 5 bytes `inner` |

  Every path that a link holds is absolute.
- **“N is a plain file with the bytes B”** means: `symlink_metadata(N)` shows a regular file with one name (`nlink() == 1`), and then, read anew, its bytes are B. The look comes first; a name that holds anything else fails the case and is not read (XN8).
- **“Nothing has the name N”** means that `symlink_metadata(N)` fails with the kind `NotFound`.
- **“`attempt` holds exactly …”** means that the names in the folder `attempt`, read with `read_dir` and sorted, are exactly those listed.
- **“Read through a handle”** means: all the bytes that the handle gives from its start.

## Conventions of cases 1 to 17

- `dir` is a temporary folder (`tempfile::tempdir()`); `attempt` is `dir/attempt` and `outside` is `dir/outside`, both created by the test. `path` is `attempt/attempt-1.log` and `tmp` is `attempt/.attempt-1.log.tmp`. Every case, and every part of a case that says “in folders of its own”, has its own `dir`.
- “A log” is `LogFile::with_cap(path, SMALL)`, which must be `Ok`, unless the case names `LogFile::create`.
- The target has its own `support.rs` and includes nothing of another target. It names `std::process` for the `mkfifo` of case 6 only.

## Acceptance tests without a process: the creation of a log

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | (a) Z at `tmp`; `old` is a handle that the test opened for reading on `tmp`. (b) In folders of its own: the same, and after it has opened `old` the test gives the file at `tmp` the mode 0o444 | `LogFile::create(path)`; `append(entry(0, 1000))`; read through `old` | For each: both calls are `Ok`. `path` is a plain file with the bytes `HEADER` and the entry, 1 011 bytes. Nothing has the name `tmp`. `attempt` holds exactly `attempt-1.log`. Through `old`: exactly the 100 bytes of `z`, so the leftover was neither emptied nor written. The picture is unchanged | NF2, NF3, NG1, NK2 | A |
| 2 | S at `tmp` | `LogFile::create(path)`; `append(entry(0, 1000))` | Both `Ok`. `path` is a plain file with `HEADER` and the entry, 1 011 bytes. Nothing has the name `tmp`. `attempt` holds exactly `attempt-1.log`. The picture is unchanged: `victim-log.txt` has its 100 bytes of `v` | NF3, NG1, NK3, NK9 | A |
| 3 | D at `tmp` | As case 2 | As case 2. The picture is unchanged: nothing has the name `outside/absent-log.txt` | NF3, NK4, NK9 | A |
| 4 | F at `tmp` | As case 2 | As case 2. The picture is unchanged: `vault` holds `keep.txt` and nothing else | NF3, NK5, NK9 | A |
| 5 | H at `tmp` | As case 2 | As case 2. The picture is unchanged: `victim-log.txt` has its 100 bytes of `v` and one name | NF3, NK6, NK9 | A |
| 6 | P at `tmp`; then the test opens `tmp` with `OpenOptions::new().read(true).write(true)` and keeps that handle to the end of the case | `LogFile::create(path)` | `Ok`. `path` is a plain file with the bytes `HEADER`. Nothing has the name `tmp`. `attempt` holds exactly `attempt-1.log`. The test reads nothing from its handle | NF3, NK7 | A |
| 7 | (a) DIR at `tmp`. (b) In folders of its own: DIR at `tmp` | (a) `LogFile::create(path)`. (b) `LogFile::with_cap(path, SMALL)` | For each: `Err(LogFileError::Create { path: p, source })` with `p == path` and `source.kind() == std::io::ErrorKind::IsADirectory`. Its `Display` is `cannot create the log file ` + `path`. Nothing has the name `path`. `tmp` is a folder that holds exactly `inner.txt`, a plain file with the bytes `inner`. `attempt` holds exactly `.attempt-1.log.tmp`. The picture is unchanged | NF4, NG1, NK8 | A |
| 8 | For each of S, D, F and H, in folders of its own: that entry at `path` | `LogFile::create(path)`; `append(entry(0, 1000))` | For each: both `Ok`. `path` is a plain file with `HEADER` and the entry, 1 011 bytes. Nothing has the name `tmp`. `attempt` holds exactly `attempt-1.log`. The picture is unchanged | NG3, NG4, NK3 to NK6, NK9 | A |

On main: cases 1 to 5 fail. In 1 the leftover is emptied and written, so `old` gives the header, and in 1 (b) the file cannot be opened by an ordinary user; in 2 and 5 `victim-log.txt` is emptied and gets the header, and the name of the log is given to the link or to the second name; in 3 `outside/absent-log.txt` is created; in 4 the creation fails. Case 6 fails there too: the pipe is opened, gets the header and is given the name of the log. Cases 7 and 8 pass: guards.

In case 6 nothing can wait, whatever the product does: the test holds the pipe open for reading and writing, so an open of it returns at once, and a product that writes into it by mistake writes the 11 bytes of a header (XN7). A leftover at the name of the log with a handle held on it is the frozen case 039 of 121 and is not repeated here.

## Acceptance tests without a process: a drop

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | A log with the entries 0 to 64. Then Z at `tmp`, and `old` is a handle that the test opened for reading on `tmp` | `append(entry(65, 1000))`; read through `old` | `Ok`. `path` is a plain file with the bytes `AFTER`, 32 071 bytes. `attempt` holds exactly `attempt-1.log`. Through `old`: exactly the 100 bytes of `z` | NF3, NG2, NK2, 123 CR7 | A |
| 10 | A log with the entries 0 to 64. Then S at `tmp` | `append(entry(65, 1000))`; look at `path`; append the entries 66 to 70; look again | All `Ok`. At the first look `path` is a plain file with the bytes `AFTER`. At the second it is a plain file with `AFTER` and the entries 66 to 70: 37 071 bytes. Nothing has the name `tmp`, and `attempt` holds exactly `attempt-1.log`. The picture is unchanged: nothing of the new version and no later entry went into `victim-log.txt` | NF3, NG2, NG4, NK3, NK9 | A |
| 11 | As case 10 with D | As case 10 | As case 10. The picture is unchanged: nothing has the name `outside/absent-log.txt` | NF3, NG2, NK4, NK9 | A |
| 12 | As case 10 with F | As case 10 | As case 10. The picture is unchanged | NF3, NG2, NK5, NK9 | A |
| 13 | As case 10 with H | As case 10 | As case 10. The picture is unchanged: `victim-log.txt` has its bytes and one name | NF3, NG2, NK6, NK9 | A |
| 14 | A log with the entries 0 to 64. Then DIR at `tmp` | `append(entry(65, 1000))`; then `append(entry(66, 30))` | The first is `Err(LogFileError::Replace { path: p, source })` with `p == path` and `source.kind() == std::io::ErrorKind::IsADirectory`, and its `Display` is `cannot drop the middle of the log file ` + `path`. The second is `Err(LogFileError::Append { .. })`. `path` is a plain file with the bytes `BEFORE`, 65 011 bytes. `tmp` is a folder that holds exactly `inner.txt`, a plain file with the bytes `inner`. `attempt` holds exactly `.attempt-1.log.tmp` and `attempt-1.log` | NF4, NG2, NK8, 123 CE5, CE6 | A |
| 15 | A log with the entries 0 to 64. Then the test renames the file at `path` to `attempt/moved.log`, creates an empty folder at `path`, and stages S at `tmp` | `append(entry(65, 1000))` | `Err(LogFileError::Replace { path: p, source })` with `p == path` and a source of the kind `IsADirectory`. Nothing has the name `tmp`: the link is gone, and so is the file of the call. `path` is still a folder and is empty. `attempt/moved.log` is a plain file with the bytes `BEFORE`. `attempt` holds exactly `attempt-1.log` and `moved.log`. The picture is unchanged | NF3, NF6, NG3, NK8, NK9 | A |
| 16 | A log with the entries 0 to 9. Then the test renames the file at `path` to `attempt/own.log` and stages S at `path` | Append the entries 10 to 64; look; `append(entry(65, 1000))`; look | All `Ok`. At the first look: `attempt/own.log` is a plain file with the bytes `BEFORE`; `symlink_metadata(path)` still shows a symbolic link; the picture is unchanged, so no entry went through the link. At the second look: `path` is a plain file with the bytes `AFTER`; `attempt/own.log` is a plain file with the bytes `BEFORE`; nothing has the name `tmp`; `attempt` holds exactly `attempt-1.log` and `own.log`; the picture is unchanged | NG3, NG4, NK3 | A |
| 17 | A log with the entries 0 to 64. Then S at `tmp` | `append(entry(65, 1000))`; append the entries 66 to 98; stage H at `tmp`; `append(entry(99, 1000))` | All `Ok`. `path` is a plain file with `header(16000)`, the entries 0 to 15, `note(99, 68000, 68)`, the entries 84 to 98 and the entry 99: 32 071 bytes, the file of case 7 of 123. Nothing has the name `tmp`. `attempt` holds exactly `attempt-1.log`. The picture is unchanged | NF3, NG2, NK3, NK6, NK9 | A |

On main: cases 9 to 13, 15 and 17 fail. In 9 the leftover is emptied and written. In 10, 13 and 17 the new version goes into `victim-log.txt`, the name of the log is given to the link or to the second name, and every later entry follows. In 11 `outside/absent-log.txt` is created. In 12 the drop fails. In 15 the new version is written into `victim-log.txt` before the rename fails. Cases 14 and 16 pass: guards. Case 14 is the frozen case 13 of 123 with a folder that is not empty, so that “with what is in it” is seen.

In cases 15 and 16 the `LogFile` goes on reading and writing its file through its handle after the test has moved it, as in case 14 of 123.

## Conventions of cases 20 to 28

As in the test cases of 121, “Conventions of cases 51 to 74”, with these differences. The target has its own `support.rs`; it includes nothing of another target.

- `sb` is `Sandbox::new()`; T0 is `t0()`. The test is `#[tokio::test(flavor = "local")]`, and `launcher` is `pero_acceptance::launcher(&sb)`. The clock of the sandbox is never moved: it stands at T0.
- `work`, `attempt` and `outside` are the folders of these names below `sb.apps_root()`, created by the test; `outside` is filled as the conventions above say. `result` is `attempt/attempt-1.result.json`, `log` is `attempt/attempt-1.log`, `tmp_log` is `attempt/.attempt-1.log.tmp` and `tmp_result` is `attempt/.attempt-1.result.json.tmp`. Every case, and every part of a case, has a sandbox of its own.
- **“The step of COMMAND”** is `StepStart::new(RunId::new(t0(), 7), StepKey::Step(StepId::new("s").unwrap()), 1, COMMAND, <work>, <result>).env({"PATH": STEP_PATH, "A": <attempt>, "O": <outside>}).log_file(<log>)`, followed by `.log_cap(65_536)` where the case names it. The two variables `A` and `O` hold the absolute paths of the two folders.
- **“Start”** is `launcher.start(step).await`, which must be `Ok`.
- **“The end”** is `pero_acceptance::wait_wrapper(started).await`; “it ends with c” means a status with the code c. **The test waits for the end before it looks at any name in `attempt`.** It never waits for the result file by its name: in some cases the test has put a link at that name, and a link to a file that exists would look like a result.
- **“The result”**, after the end: `result` must be a plain file; its bytes are read with `StepResult::from_json` and checked for the format, the run id, the step, the attempt 1 and `started_at == T0`.
- **`line(i)`** is what `encode_line` appends for the time T0, the stream `Out`, `continued` false and the text `line ` followed by `i` as four digits with leading zeros: 39 bytes. **`HELLO_LOG`** is `HEADER` followed by what `encode_line` appends for T0, `Out`, `continued` false and the text `hello`: 46 bytes.
- **`PLANT_LOG`** is, byte for byte: `header(16380)` (21 bytes: `pero-log 1 gap=16380` and a line feed), `line(0)` to `line(419)`, what `LogEntry::Gap(LogGap { at: T0, bytes: 32799, lines: 841 }).encode` appends (51 bytes: `2026-12-25T03:00:00.000Z gap bytes=32799 lines=841` and a line feed), and `line(1261)` to `line(1999)`: 45 273 bytes. It is the log of 2 000 lines of 39 bytes under the cap 65 536: the lines 0 to 1 679 fill the file to 65 531 bytes, the line 1 680 does not fit and causes the one drop, which keeps the 420 lines of the head, drops the 841 lines from 420 to 1 260, and keeps the tail from 1 261 on.

## The commands

| Name | Command | Writes to one stream | Ends by itself after |
| --- | --- | --- | --- |
| HELLO | `echo hello` | 6 bytes | at once |
| RAN | `echo ran > ran.txt; echo hello` | 6 bytes | at once |
| PLANT-S | below | 20 000 bytes to standard output, nothing to standard error | at once |
| PLANT-D | below | The same | at once |
| PLANT-H | below | The same | at once |

PLANT-S, in one line:

```text
ln -s "$O/victim-log.txt" "$A/.attempt-1.log.tmp" || exit 7; ln -s "$O/victim-result.txt" "$A/.attempt-1.result.json.tmp" || exit 7; i=0; while [ $i -lt 2000 ]; do printf 'line %04d\n' $i; i=$((i+1)); done; [ -L "$A/.attempt-1.result.json.tmp" ] || exit 8
```

PLANT-D, in one line:

```text
ln -s "$O/absent-log.txt" "$A/.attempt-1.log.tmp" || exit 7; ln -s "$O/absent-result.txt" "$A/.attempt-1.result.json.tmp" || exit 7; i=0; while [ $i -lt 2000 ]; do printf 'line %04d\n' $i; i=$((i+1)); done; [ -L "$A/.attempt-1.result.json.tmp" ] || exit 8
```

PLANT-H, in one line:

```text
ln "$O/victim-log.txt" "$A/.attempt-1.log.tmp" || exit 7; ln "$O/victim-result.txt" "$A/.attempt-1.result.json.tmp" || exit 7; i=0; while [ $i -lt 2000 ]; do printf 'line %04d\n' $i; i=$((i+1)); done; [ -f "$A/.attempt-1.result.json.tmp" ] || exit 8
```

Each PLANT command first gives the two temporary names of its own attempt to links, then writes the 2 000 lines `line 0000` to `line 1999`, and then looks whether the entry that it put at the temporary name of the result is still there. It leaves with the code 7 when a link could not be made and with the code 8 when that entry is gone at its end; both fail the case, which expects the code 0. The log of the attempt is created before the command starts (121 G6), so the entry at the temporary name of the log is met by the one drop, at the line 1 680; the entry at the temporary name of the result is met when the result is written, after the command has ended. The three commands were run without a wrapper under `/bin/sh` and `/bin/dash` of macOS and under `/bin/sh` of Ubuntu: 20 000 bytes on standard output, code 0, and code 7 when the names were taken (`notes.md`). They have no `sleep` and no wait, and start `ln` twice and nothing else: `printf`, `[` and `echo` are parts of the shell.

## Acceptance tests with a real wrapper

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | For each of S, D, F, H and Z, in a sandbox of its own: that entry at `tmp_log` and that entry at `tmp_result`. For Z, `old_log` and `old_result` are handles that the test opened for reading on the two files. The step of HELLO | Start; the end; the result; for Z read through both handles | For each: it ends with 0. The result is `exited 0`, no `stop`, `log_stop` is `None`, `ended_at == T0`. `log` is a plain file with the bytes `HELLO_LOG`. `attempt` holds exactly `attempt-1.log` and `attempt-1.result.json`. The picture is unchanged. For Z: through each handle exactly the 100 bytes of `z` | NF3, NG1, NG5, NS1, NS4, NK2 to NK6, NK9 | A |
| 21 | For each of S, D, F and H, in a sandbox of its own: that entry at `log` and that entry at `result`. The step of HELLO | Start; the end; the result | As case 20 | NG3, NS3, NS4, NK3 to NK6, NK9 | A |
| 22 | The step of PLANT-S with `.log_cap(65_536)`. Nothing is staged: the command makes its links itself | Start; the end; the result | It ends with 0. The result is `exited 0`, no `stop`, `log_stop` is `None`, `ended_at == T0`. `log` is a plain file with the bytes `PLANT_LOG`, 45 273 bytes. `attempt` holds exactly `attempt-1.log` and `attempt-1.result.json`. The picture is unchanged: both victims have their bytes | NF3, NG2, NG4, NS1, NS4, NK3, NK9 | A |
| 23 | The step of PLANT-D with `.log_cap(65_536)` | As case 22 | As case 22. The picture is unchanged: nothing has the names `outside/absent-log.txt` and `outside/absent-result.txt` | NF3, NG2, NS1, NK4, NK9 | A |
| 24 | The step of PLANT-H with `.log_cap(65_536)` | As case 22 | As case 22. The picture is unchanged: both victims have their bytes and one name each | NF3, NG2, NS1, NK6, NK9 | A |
| 25 | DIR at `tmp_result`. The step of RAN | Start; the end | It ends with 1. Nothing has the name `result`. `work/ran.txt` is the 4 bytes `ran` + line feed: the command ran. `log` is a plain file with the bytes `HELLO_LOG`: the log is complete. `tmp_result` is a folder that holds exactly `inner.txt`, a plain file with the bytes `inner`. `attempt` holds exactly `.attempt-1.result.json.tmp` and `attempt-1.log`. The picture is unchanged | NF4, NS1, NS2, NK8 | A |
| 26 | An empty folder at `result`, and S at `tmp_result`. The step of HELLO | Start; the end | It ends with 1. `result` is still a folder and is empty. Nothing has the name `tmp_result`: the link is gone, and so is the file of the call. `log` is a plain file with the bytes `HELLO_LOG`. `attempt` holds exactly `attempt-1.log` and `attempt-1.result.json`. The picture is unchanged | NF3, NF6, NS1, NS2, NS3, NK8, NK9 | A |
| 27 | The step of HELLO, built with the result file `attempt/missing/attempt-1.result.json`, whose folder does not exist | Start; the end | It ends with 1. Nothing has the name `attempt/missing`. `log` is a plain file with the bytes `HELLO_LOG`. `attempt` holds exactly `attempt-1.log` | NF5, NS1, NS2 | A |
| 28 | DIR at `tmp_log`. The step of RAN | Start; the end; the result | It ends with 0. The result is `NotStarted { error }` with an `error` that begins with `cannot create the log file ` + the path of `log` + `: `; `ended_at == started_at == T0`; no `stop`; `log_stop` is `None`. Nothing has the name `work/ran.txt`: the command did not run. Nothing has the name `log`. `tmp_log` is a folder that holds exactly `inner.txt`, a plain file with the bytes `inner`. `attempt` holds exactly `.attempt-1.log.tmp` and `attempt-1.result.json` | NF4, NG1, NG5, NK8, 121 J1 | A |

On main: cases 20, 22, 23, 24 and 26 fail. In 20 and in 22 to 24 the files behind the links are emptied and written, files are created where the dangling links lead, and the names of the log and of the result are given to the links; with F in case 20 the log cannot be created and the step is not started; with Z the leftovers are emptied and written. In 26 `victim-result.txt` is emptied and written before the rename fails. Cases 21, 25, 27 and 28 pass: guards.

No case here can leave a wrapper that waits. Every command ends at once, no step has a timeout, and the clock is not used. A wrapper at fault ends with its command like any other; the test then fails at a look. A product that cannot write the result at all ends with the code 1, and `wait_wrapper` returns. In cases 22 to 24 a product that drops nothing, or that drops at another line, gives a log that is not `PLANT_LOG`, and the case fails at the comparison.

Case 20 with Z is the rerun of an attempt whose wrapper was killed: both temporary files are left, and the next wrapper for the same attempt removes them and writes its own. Case 9 is the same for a drop.

## Unit cases

Inside `crates/pero-wrapper`. The tests of 120 to 123 stay. None of these starts a process except case 41, which runs `mkfifo`, and cases 46 and 47, which are in `real`. “The opener” and “the result writer” are the two private functions of `spec.md`, section 4. `t` is a temporary name in a temporary folder of the test, and `outside` is filled as for the acceptance cases.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | For each of: nothing; Z; Z with the mode 0o444; S; D; F; H at `t` | The opener for `t`; write 3 bytes through the handle that it returns | `Ok`. By the metadata of the handle, before the write: a regular file, 0 bytes, one name. After the write `t` is a plain file with the 3 bytes. The picture is unchanged. For Z, a handle that the test opened before reads the 100 bytes of `z` | NF1, NF2, NF3, NK1 to NK6 | U |
| 41 | P at `t`, opened by the test for reading and writing and kept (XN7). The same in a second folder for the temporary name of a result path | The opener for `t`; the result writer for the result path with 100 bytes | Both `Ok`, and neither waits. `t` is a plain file with 0 bytes; the result path is a plain file with the 100 bytes, and nothing has its temporary name | NF3, NK7, NS1 | U |
| 42 | (a) DIR at `t`. (b) `t` in a folder that does not exist. (c) `t` below a path whose folder is a regular file | The opener for `t` | (a) An error of the kind `IsADirectory`; the folder and its file are as they were. (b) `NotFound`. (c) `NotADirectory`. Nothing was created and nothing removed | NF4, NF5 | U |
| 43 | A result path in a temporary folder; for each of nothing, Z, S, D, F and H at its temporary name, and for each of Z, S, D, F and H at the path itself | The result writer with 300 bytes | `Ok`. The path is a plain file with exactly the 300 bytes, and nothing has the temporary name. The picture is unchanged. A handle opened before on a Z reads the 100 bytes of `z` | NS1, NS3, NS4, NK1 to NK6, NK9 | U |
| 44 | (a) The paths `/` and the empty path. (b) DIR at the temporary name. (c) A path in a folder that does not exist. (d) An empty folder at the path itself | The result writer with 300 bytes | (a) `AtomicWriteError::NoFileName { path }` with the path given. (b) `Create { temp, source }` with `temp` the temporary path and a source of the kind `IsADirectory`; the folder and its file stay. (c) `Create` with a source of the kind `NotFound`. (d) `Rename { temp, path, source }` with both paths; nothing has the temporary name; the folder stays. For (b): `WrapperError::Write { path, source }` built from it shows `cannot write the step result file ` + the path | NS1, NS2, NF4, NF5, NF6, NK8 | U |
| 45 | `LogFile` in a temporary folder | The unit tests of 121 and 123 for `LogFile`, unchanged where they still compile; and Z at the temporary name with a handle held on it, at the creation and in front of a drop | Pass. The handle on Z reads the 100 bytes of `z` both times | NG1, NG2, NK2 | U |
| 46 | `real`: `run_wrapper` with a `ManualClock`, a document with a log file, S at both temporary names of its attempt folder, and the command `echo out` | Run | `Ok(())`. The log and the result are plain files; the picture is unchanged. The command ends at once and leaves nothing behind | NS1, NS4, NG1 | U |
| 47 | `real`: the same with DIR at the temporary name of the result | Run | `Err(WrapperError::Write { path, source: AtomicWriteError::Create { .. } })` with `path` the result path of the document and a source of the kind `IsADirectory`. Nothing has the name of the result. The log is complete | NS2, NF4 | U |

A socket and a device at a temporary name are staged by no test. The opener asks nothing about what has the name (NY4), so it treats them as it treats a named pipe, which review case 50 holds by reading; the measurement of the design covers a socket on both systems (`spec.md`, 9.4).

## Review cases

Made by the code reviewer, by reading.

| # | What is read | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 50 | The opener | It is one private function. The first call is *create new*: `OpenOptions` with `read(true)`, `write(true)` and `create_new(true)` and nothing else. Only the kind `AlreadyExists` leads on; every other error is returned as it is. Then one `remove_file`; `Ok` and `NotFound` both lead to the second creation, whose result is returned whatever it is: there is no loop, no third creation and no second removal. When the removal fails otherwise: one `symlink_metadata`; a folder gives an error of the kind `IsADirectory` that the code makes, whose text names the temporary path; anything else, a failed look included, gives the error of the removal. Nothing is asked about the name before the first creation, and nothing that had the name is opened. No test stages the second creation that fails or a removal that fails for another reason than a folder, so these lines are read with care | NF1 to NF5, NF7, NY4 | R |
| 51 | `logfile.rs` | The creation and the drop get their file from the opener and from nowhere else. A path without a file name is refused before the opener is called. The failure of the opener is `Create` at the creation and `Replace` in a drop, with the path that the caller gave. After a failed write, copy or rename the file of the call is removed by its temporary name, and the first error is returned; after a failed opener nothing more is removed. The two renames are the only calls that give a file the name of the log. Appends and the copy use the handle, never the path. The comments no longer say that a file is emptied | NG1 to NG4, NF6, NY2, NY3 | R |
| 52 | The result writer | The steps of NS1 in their order: the file name is checked first; the opener; `write_all`; the handle is closed before the rename; one rename. `NoFileName`, `Create`, `Write` and `Rename` carry the paths that NS1 names. After a failed write or rename the file of the call is removed, and the first error is returned. Nothing is flushed to disk and no folder is created. `command.rs` maps every failure to `WrapperError::Write` with the result path of the document, and calls the writer once, after the capture has ended. No test produces a failed write, so that path is read with care | NS1 to NS5, NF6 | R |
| 53 | The whole of `crates/pero-wrapper/src` outside `tests/` | One place opens a file for writing: the opener. No `File::create`, no `.create(true)`, no `.truncate(…)`, no `.append(…)` on `OpenOptions`, no `std::fs::write`, no `std::fs::copy`, no call of `write_atomic`. Three calls of `std::fs::rename`, each from a temporary name that the same call created through the opener. `remove_file` only on a temporary name. No `remove_dir`, no `remove_dir_all`, no link of either kind, no `canonicalize`, no `read_link`. One look, in the opener | NY1 to NY5 | R |
| 54 | `git diff main...HEAD -- crates/pero-wrapper`, and every `log::` line and every error that this task adds or changes | No line of the files of NY6 is changed. The new code names no signal, no process id and no sender. No thread, no task, no `unsafe`, no `cfg`, no flush to disk, no new dependency. No `log::` line is added. The made error holds the temporary path and no byte of output | NY6, NY7, NY8 | R |
| 55 | The documentation at the head of `crates/pero-wrapper/src/lib.rs` and that of `LogFile::create` | The head says that the wrapper writes only into files that it created itself under a temporary name, that what has a temporary name and is no folder is removed and never opened, and that nothing is written through a link or into a file with another name. `LogFile::create` no longer says that a temporary file is emptied | NY9 | R |
| 56 | The tests of this task | They keep section 8: no signal, no `kill`, no timeout, no stop request, no command with a wait or with a process left behind, no command that writes more than 20 000 bytes to a stream, no child outside the launcher but `mkfifo`, no named pipe with a real wrapper or in front of a drop, every pipe held open by its test, a look before every read, every link into a folder of the test; the pure target names no launcher | XN1 to XN13 | R |
| 57 | `git diff main...HEAD -- tasks/120-wrapper-run tasks/121-wrapper-logs tasks/123-wrapper-log-cap` | Exactly the ten changes of section 7.1 of the specification, each with its new text word for word: three new paragraphs and seven changed lines. The three files `test-cases.md` are unchanged | 7.1 | R |

## Commands, in this order

Run by the developer, each with its output sent to a file under `target/` (XN11).

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 60 | `cargo test -p pero-wrapper --lib -- --skip real::`, `cargo test -p pero-acceptance --test wrapper_logs_pure`, `cargo test -p pero-acceptance --test wrapper_log_cap_pure` and `cargo test -p pero-acceptance --test wrapper_links_pure` | Green. These four are run first, and they are the only tests that are run on a tree with unfinished code. The second and the third are frozen targets of 121 and 123: their green run shows that no frozen line had to change | XN3, 9.5, cases 1 to 17 | C |
| 61 | `cargo test -p pero-wrapper` | Green, `real::` included; the unit tests of 120 to 123 pass | all U | C |
| 62 | `cargo test -p pero-acceptance --test wrapper_links` | Green | cases 20 to 28 | C |
| 63 | `cargo test -p pero-acceptance --test wrapper_log_cap`, then `--test wrapper_logs`, `--test wrapper_run`, `--test wrapper_grace_group`, `--test state_logs`, `--test platform` and `--test skeleton` | Green: the frozen tests pass unchanged | 9.5 | C |
| 64 | After each of 61, 62 and 63: the looks of XN10 | Nothing that the session started. A process that is left is written down with its id and is not signalled | XN10 | C |
| 65 | `git diff --exit-code main...HEAD -- crates/pero-wrapper/src/sequence.rs crates/pero-wrapper/src/shell.rs crates/pero-wrapper/src/signals.rs crates/pero-wrapper/src/adopted.rs crates/pero-wrapper/src/launcher.rs crates/pero-wrapper/src/mask.rs crates/pero-wrapper/src/encoder.rs crates/pero-wrapper/src/capture.rs crates/pero-wrapper/src/document.rs crates/pero-wrapper/Cargo.toml crates/pero crates/pero-platform crates/pero-contracts crates/pero-state Cargo.toml Cargo.lock tests/acceptance/src tests/acceptance/Cargo.toml`; then `git diff --name-only main...HEAD -- tests/acceptance` | The first shows no difference. The second prints only paths that begin with `tests/acceptance/tests/wrapper_links_pure/` or `tests/acceptance/tests/wrapper_links/`: no existing test file is changed. The three dots compare with the commit at which the branch last took main | NY6, NY7, 9.5 | C |
| 66 | (a) `grep -rn --exclude-dir=tests "create_new" crates/pero-wrapper/src`. (b) `grep -rn --exclude-dir=tests "[^g]File::create\|\.create(true)\|\.truncate(\|\.append(true)\|write_atomic(\|fs::write\|fs::copy\|remove_dir\|canonicalize\|read_link\|hard_link\|symlink(" crates/pero-wrapper/src`. (c) `grep -rn --exclude-dir=tests "symlink_metadata\|fs::metadata\|\.metadata()\|\.exists()\|\.is_dir()\|\.is_file()\|try_exists" crates/pero-wrapper/src`. (d) `grep -rn --exclude-dir=tests "std::thread\|spawn_blocking\|spawn_local\|tokio::spawn\|sync_all\|sync_data\|set_len\|SeekFrom\|unsafe_code\|target_os" crates/pero-wrapper/src` | (a) Exactly one line of code, `.create_new(true)` in the opener. (b) No line of code. (c) One call of `symlink_metadata`, in the opener, and at most the `.is_dir()` that reads its answer. (d) Nothing. A line that (a), (b) or (c) prints beyond these is a comment, and the reviewer reads it. On the tree at 6f11752 (a) prints nothing, (b) prints three lines of code (`write_atomic(` in `command.rs`, `.create(true)` and `.truncate(true)` in `logfile.rs`), and (c) and (d) print nothing. The commands are run as this file has them, without `-E` and with a backslash in front of every bar (case 66 of 123); `--exclude-dir=tests` leaves out `src/tests/`, with the `grep` of macOS and of Linux alike. The pattern `[^g]File::create` leaves out `LogFile::create` | NY1, NY3, NY4, NY5, NY7 | C |
| 67 | `grep -c "Text of 124" tasks/121-wrapper-logs/spec.md`, then the same for `tasks/123-wrapper-log-cap/spec.md` and `tasks/120-wrapper-run/spec.md` | 1, 5 and 1 | 7.1 | C |
| 68 | `scripts/check.sh` | Green | NY7 | C |

## Integration cases

Run by the integration tester, each with its output sent to a file.

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 70 | The commands 60, 61, 62 and 63, in that order, with the looks of 64 | Green, and nothing left | all A, all U | I |
| 71 | `cargo test -p pero-acceptance --test wrapper_links` ten times in a row, with the looks of 64 after every run that failed | Ten times green. A case that fails once and then passes is recorded as flaky, with its number | cases 20 to 28 | I |
| 72 | The command 65 | No difference, and no existing test file changed | 9.5, NY6 | I |
| 73 | `scripts/check.sh` | Green | NY7 | I |

## Statements and the cases that check them

| Statement | Cases |
| --- | --- |
| NF1 | 40, 50, 53, 66 |
| NF2 | 1, 40 |
| NF3 | 1 to 6, 9 to 13, 15, 17, 20, 22, 23, 24, 26, 40, 41, 50 |
| NF4 | 7, 14, 25, 28, 42, 44, 47, 50 |
| NF5 | 27, 42, 44, 50 |
| NF6 | 15, 26, 44, 51, 52 |
| NF7 | 50 |
| NG1 | 1, 2, 7, 20, 28, 45, 46, 51 |
| NG2 | 9 to 14, 17, 22, 23, 24, 45, 51 |
| NG3 | 8, 15, 16, 21, 51 |
| NG4 | 8, 10, 16, 22, 51 |
| NG5 | 20, 28 |
| NS1 | 20, 22 to 27, 41, 43, 44, 46, 52 |
| NS2 | 25, 26, 27, 44, 47, 52 |
| NS3 | 21, 26, 43, 52 |
| NS4 | 20, 21, 22, 43, 46, 52 |
| NS5 | 52 |
| NK1 | 40, 43, and every case in which nothing is staged |
| NK2 | 1, 9, 20, 40, 43, 45 |
| NK3 | 2, 8, 10, 16, 17, 20, 21, 22, 40, 43 |
| NK4 | 3, 8, 11, 20, 21, 23, 40, 43 |
| NK5 | 4, 8, 12, 20, 21, 40, 43 |
| NK6 | 5, 8, 13, 17, 20, 21, 24, 40, 43 |
| NK7 | 6, 41, 50 |
| NK8 | 7, 14, 15, 25, 26, 28, 42, 44 |
| NK9 | 2 to 5, 8, 10 to 13, 15, 17, 20 to 24, 26, 43 |
| NY1 | 53, 66 |
| NY2 | 51, 53 |
| NY3 | 51, 53, 66 |
| NY4 | 50, 53, 66 |
| NY5 | 53, 66 |
| NY6 | 54, 65, 72 |
| NY7 | 54, 65, 66, 68, 73 |
| NY8 | 54 |
| NY9 | 55 |
| XN1 to XN13 | 56, 60, 64 |
| 7.1, the amendments of 120, 121 and 123 | 57, 67 |
| 9.5, the frozen tests | 60, 63, 65, 72 |
| What a leftover of a killed wrapper meets: a rerun, and the next drop | 1, 20 (Z); 9 |
| A step that plants a link for its own log and its own result (finding F1 of 123 code review 1) | 22, 23, 24 |
| Finding F5 of 123 code review 1: a leftover is neither emptied nor written | 1, 9, 20 (Z) |
