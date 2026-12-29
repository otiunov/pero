# 017-platform-group-members: test cases

Design iteration 1. The statement numbers refer to `spec.md`: G, A, M, B, MA, LX, C and W to its section 4, N to section 5, Y to section 6, R to section 8, K to section 11.

Kinds:

- **A**: acceptance test, written before development from the specification alone, in the new target `tests/acceptance/tests/platform_group_members/`, with a `main.rs` that lists its modules. Frozen.
- **U**: unit test next to the code, written by the developer. It runs on both systems and starts no process (Y6).
- **R**: checked by the code reviewer by reading the local diff between main and the task branch, `git diff main...HEAD` in the task worktree. No automated test.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. Case 42 is also run by the developer and by the code reviewer.
- **I**: integration: what must hold beyond this crate, on the pull request check and for the end-to-end tests of the workspace.

Cases 3 to 13 were written out as tests and run on macOS against the prototype of the design, with `sh` and with `/bin/dash` in the place of `sh` (`notes.md`). Nothing ran on Linux: where a case expects something of Linux, the expectation comes from the documentation and from reading, and the pull request check is its first run. These are listed at the end.

## Safety rules for every test

Section 6 of the specification binds every case here. In short:

- No test sends a signal by any means: no `send_signal`, no `Child::kill`, no `kill`, `pkill` or `killall` in a command (Y1).
- A test looks only at the group of a child it started, at its own group, at a group whose id one of its children printed, and at 2 147 483 647 (Y3).
- Every process that a test starts ends when the test lets go of a pipe, and when the test process dies (Y4). Every process is started through the one helper `start` (Y5).
- A test waits only for an event, through `pero_acceptance::wait_for` (Y7).
- After a run, the three looks of Y11 find nothing. A session never runs `kill`, `pkill` or `killall` (Y10).

## Conventions for the acceptance tests

They are the helpers of the support module of the new target. The acceptance crate forbids `unsafe` and uses no `cfg(target_os)`.

- `HUGE` is 2 147 483 647. `pid(raw)` is `Pid::new(raw)`, which must succeed.
- `start(command)` starts a `std::process::Command` and gives the `Child`. `output(command)` runs one to its end and gives its standard output. Both hold one lock of the target, a `static` `Mutex`, for the time of the start (Y5). No test starts a process in any other way.
- `waiter(name)` is the command `sh -c 'read line' <name>`, with its standard input in a pipe and its standard output and standard error on `/dev/null`. It runs until its standard input ends. The name is `$0` of the script; it only marks the process for `pgrep`.
- `script(text, name)` is the command `sh -c <text> <name>`, with its standard input and its standard output in pipes and its standard error on `/dev/null`.
- “In its own group” means `.process_group(0)`. “Into the group G” means `.process_group(G)`, with the id of the leader as the system returned it for the child.
- `let_go(child)` drops the standard input handle of the child, which ends the pipe.
- `ended(id)` waits, with `wait_for`, until `process_start(id)` is `Ok(None)`. An `Err` fails the test.
- `look(group)` is `process_group_has_members(group)`. When the answer is `Err(ProcessGroupError::Unsettled { .. })`, it asks again, at most 20 times; the 20th such answer in a row fails the test. Every other answer is given back as it is. “→” below is the value of `look`. Case 10 calls the function directly.
- `empty(group)` waits, with `wait_for`, until `look(group)` is `Ok(false)`. An `Err` fails the test.
- `report(case, reason)` writes the line `platform_group_members: case <case> did not run: <reason>` and a line feed to `std::io::stderr()`, with `write_all` on the locked handle and not with a print macro (specification, section 7). The case then lets go of what it started and returns, which is a pass.
- A child is collected with `child.wait()` after it was let go. A test that fails drops its handles, which ends every pipe.
- Root files are found from `env!("CARGO_MANIFEST_DIR")` of the acceptance crate, two folders up. Files that a test writes are in a `tempfile::tempdir()`.

## Interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports `process_group_has_members`, `ProcessGroupError` and `Pid` from the crate root. It assigns the function to a variable of the type `fn(Pid) -> Result<bool, ProcessGroupError>`, and calls a function with the bound `E: std::error::Error + Send + Sync + 'static` for `ProcessGroupError` | It compiles | G1, G3, section 3 | A |
| 2 | `group = pid(4242)`; a cause `std::io::Error::other("cause")` | Build every variant by hand and print it: `Read` with the path `/proc/4243/stat` and the cause; `Malformed` with `/proc/4243/stat`; `Foreign` with `/proc/self`; `Os` with the cause; `Unsettled` with `lists: 16` | The texts, in that order: `cannot read /proc/4243/stat to look at process group 4242`; `cannot parse /proc/4243/stat to look at process group 4242`; `cannot look at process group 4242: /proc/self does not show the calling process`; `the system cannot describe process group 4242`; `cannot tell whether process group 4242 has members: the processes kept changing during 16 lists`. `source()` is `Some` for `Read` and `Os` and `None` for the other three. No text contains `cause` | G3 | A |

## Real groups

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | None | `look(pid(HUGE))`, twice | `Ok(false)` both times | A4, G4 | A |
| 4 | `leader` = `start(waiter("pero-017-leader"))` in its own group; G is its id | (a) `look(G)`, twice. (b) `let_go(leader)`; `ended(G)`; `look(G)`, twice. (c) `leader.wait()`; `look(G)` | (a) `Ok(true)` twice: the leader runs. (b) `Ok(false)` twice: the leader has ended and the test holds it, and it does not keep its group alive. (c) `Ok(false)`: the group is gone | A1, A2, M1, M3, A4, B8, G4 | A |
| 5 | `leader` = `start(script("exec 3<&0; sh -c 'read line <&3' pero-017-member & echo $!", "pero-017-leader"))` in its own group; G is its id. The shell starts a member that reads the pipe of the test through descriptor 3, prints the id of that member and ends | Read the first line of the output and parse it as the id `m`. `ended(G)`. `process_start(m)`. (a) `look(G)`. (b) `let_go(leader)`; `ended(m)`; `look(G)`. (c) `leader.wait()`; `look(G)` | `process_start(m)` is `Ok(Some(_))`. (a) `Ok(true)`: **the leader has ended and is held while another member runs**. (b) `Ok(false)`. (c) `Ok(false)` | M1, M3, A1, N4; finding F18 (a) of 120 | A |
| 6 | `child` = `start(waiter("pero-017-plain"))`, not in a group of its own: it is in the group of the test; `p` is its id | `look(p)`; then `let_go(child)`, `child.wait()` | `Ok(false)`: a running process whose id names no group | A4, M1 | A |
| 7 | A helper test that does nothing unless the variable `PERO_017_LEAVE` is set. With it, the helper starts `sh -c 'read line' pero-017-leaver` in its own group, with its standard input inherited and its output on `/dev/null`, prints `leaver=` and the id of that child with `println!`, and returns without waiting. `leader` = the test executable itself (`std::env::current_exe()`) with the arguments `--exact <the full name of the helper test> --nocapture --test-threads=1` and that variable set, its standard input and standard output in pipes, its standard error on `/dev/null`, in its own group; G is its id | Read lines of the output until one contains `leaver=`; L is the number after the last `leaver=` of that line (the test harness writes its own text before it on the same line). `ended(G)`. `process_start(L)`. (a) `look(G)`. (b) `look(L)`. (c) `let_go(leader)`; `ended(L)`; `look(L)`; `leader.wait()` | `process_start(L)` is `Ok(Some(_))`. (a) `Ok(false)`: a process that the leader started and that left the group is no member. (b) `Ok(true)`: it leads a group of its own. (c) `Ok(false)` | M4, M1, N4 | A |
| 8 | G = the trimmed output of `output(ps -o pgid= -p <the id of the test process>)`, parsed as a number. When `ps` cannot be started or prints no number: `report(8, …)` | `look(G)` | `Ok(true)`: the caller is a member of its own group | M6 | A |
| 9 | `leader` = `start(waiter("pero-017-leader"))` in its own group; G is its id. Then 69 members, each `start(waiter("pero-017-member"))` into the group G, each with a pipe of its own | (a) `look(G)`. (b) Keep one member aside. `let_go` the leader and the other 68; `ended` for each of these 69. `look(G)`. (c) `let_go` the last member; `ended` for it; `look(G)`. (d) `wait()` for all 70; `look(G)` | (a) `Ok(true)`. (b) `Ok(true)`: the leader and 68 members have ended and are held, and one member runs. The group has more processes than the first list buffer of macOS holds. (c) `Ok(false)`: seventy processes that have ended and are held. (d) `Ok(false)` | M1, M3, MA1, B4, B5; finding F18 (a) | A |
| 12 | `leader` = `start(waiter("pero-017-leader"))` in its own group; G is its id | `let_go(leader)`; `ended(G)`; (a) `look(G)`. Then start `waiter("pero-017-member")` into the group G. When the start fails: `report(12, "the system refused the join: <the error>")` after `leader.wait()`. Otherwise (b) `look(G)`; (c) `let_go` the member; `ended` for it; `look(G)`; `wait()` for both | (a) `Ok(false)`. (b) `Ok(true)`: a process that joined the group counts, whoever started it. An empty group whose ended leader is still held can get a member this way. (c) `Ok(false)` | M1, N10 | A |
| 13 | `leader` = `start(waiter("pero-017-leader"))` in its own group; G is its id | Four threads, each 200 times: `look(G)` and `look(pid(HUGE))`. Join them. Then `let_go(leader)`; `ended(G)`; `look(G)`; `leader.wait()` | Every `look(G)` of the threads is `Ok(true)` and every `look(pid(HUGE))` is `Ok(false)`. The last `look(G)` is `Ok(false)` | G4, G6, MA1 | A |

## A group that changes during the look

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | A temporary folder with the file `chain.sh`, whose four lines are: `if [ "$1" -gt 0 ]; then`, two spaces and `"$2" "$0" $(($1 - 1)) "$2" pero-017-chain &`, `fi`, `exit 0`. Each process of the chain starts the next one in the background and ends. `leader` = `start` of `sh -c 'read line; exec "$2" "$1" 300 "$2" pero-017-chain' pero-017-leader <the path of chain.sh> sh`, with its standard input and standard output in pipes and its standard error on `/dev/null`, in its own group; G is its id | (1) `look(G)`. (2) A thread reads the output of the leader to its end and then sets a flag: every process of the chain holds the writing end, so the output ends when the last one ends. (3) Write `go` and a line feed to the standard input of the leader and drop it. (4) Call `process_group_has_members(G)` over and over and note every answer, until the flag is set. This runs inside `wait_for`: one probe makes at most 200 calls and reports when the flag is set. (5) With `wait_for`, call until an answer is `Ok(false)`. (6) Call 100 more times. (7) Join the thread; `leader.wait()`; `look(G)` | (1) `Ok(true)`: the leader waits for its line. Every answer of (4) to (6) is `Ok(true)`, `Ok(false)` or `Err(ProcessGroupError::Unsettled { .. })`; any other error fails the test. **No `Ok(true)` comes after the first `Ok(false)`**: the chain has a member at every moment until its last process ends, and an empty group gets no member, so an `Ok(false)` that is followed by an `Ok(true)` is a look that missed a member. (7) `Ok(false)`. On macOS the prototype gave about 23 000 times `Ok(true)`, never `Unsettled`, and then only `Ok(false)` | B1 to B6, A3, N5, N6, N7; finding F18 (b) of 120 | A |

## A program whose first thread has ended

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 11 | The program text, seven lines: `import ctypes, os, sys, threading`; `def hold():`; four spaces and `os.read(0, 1)`; `threading.Thread(target=hold).start()`; `sys.stdout.write('ready\n')`; `sys.stdout.flush()`; `ctypes.CDLL(None).pthread_exit(None)`. Its first thread ends itself while a second one waits for the end of the standard input. `leader` = `start` of `python3 -c <the text> pero-017-threads`, with its standard input and standard output in pipes and its standard error on `/dev/null`, in its own group; G is its id. When the start fails: `report(11, "python3 cannot be started")`. When the first line of the output is not `ready`: `report(11, "the helper did not get ready")` | The witness that the first thread has ended, by `Platform::current()`. **Linux**: with `wait_for`, read `/proc/<G>/stat` in the test until the first field after its last `)` is `Z`, or until the file cannot be read; then `leader.try_wait()` must be `Ok(None)`: the system does not hand a process to its parent while one of its threads runs. **macOS**: with `wait_for`, run `output(ps -M -p <G>)` until it prints exactly one line after its header, or none. When the file cannot be read, `try_wait` gives a status, or `ps` prints no line for the process: `report(11, "the helper ended with its first thread")`. Then (a) `look(G)`. (b) `let_go(leader)`; `empty(G)`; `leader.wait()` | (a) `Ok(true)`: the program counts as a member although its first thread has ended. (b) `empty` returns: once the last thread has ended, the answer turns to `Ok(false)` | M5, LX5; K-L8 of 120 | A |

## Source text

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 14 | Every `.rs` file under `crates/pero-platform/src`, read as text | Count and search | The text `libc::kill` occurs exactly once in all files together, and that is in `src/sys/mod.rs`. No file contains `killpg`, `tgkill`, `pthread_kill`, `libc::raise`, `SIGSTOP` or `SIGCONT`. The file `src/group.rs` exists and contains neither `unsafe_code` nor `target_os` | G5, Y2, W2 | A |

## The rule of the look

These cases drive the private function of R1 with a scripted list and a scripted examination, and count the calls of both. `a`, `b`, `c` are ids that no process needs to have; the group is `pid(4242)`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 15 | Every list is empty | Look | No member (`Ok(false)` through the public mapping). One list, no examination | B5, B8 | U |
| 16 | Every list is `[a, b]`; both are outside | Look | No member. One list; `a` and `b` examined once each, in that order | B1, B2, B5 | U |
| 17 | The list is `[a, b, c]`: `a` is outside, `b` is a member, `c` would be gone | Look | A member. One list; `a` and `b` examined; `c` not examined, and no second list | B3 | U |
| 18 | Every list is `[a]`; `a` is gone | Look | No member, after exactly two lists. `a` examined once | B1, B4, B5, B8 | U |
| 19 | The first list is `[a]`, the second `[a, b]`; `a` is gone, `b` is a member. This is the member that started a child and ended before it was examined | Look | A member, after two lists; a look with one list would answer “none” | B4, B3; F18 (b) | U |
| 20 | The lists are `[a]`, `[b, a]`, `[a, b]`; both are gone | Look | No member, after exactly three lists; two examinations | B1, B4, B5 | U |
| 21 | (a) List number k is `[k]`, a new id every time; every id is gone. (b) The same for the lists 1 to 15, and from list 16 on the list is `[15]` | Look | (a) `Err(ProcessGroupError::Unsettled { group, lists: 16 })` with `group == pid(4242)`, after exactly 16 lists and 16 examinations. (b) No member, after exactly 16 lists: the bound is not reached one list too early | B6, B5 | U |
| 22 | (a) The first list fails. (b) The list is `[a, b]` and the examination of `a` fails. (c) The first list is `[a]`, `a` is gone, and the second list fails | Look | The error that was scripted, each time, and never “no member”. (a) No examination. (b) `b` is not examined and there is no second list. (c) Two lists | B7, A3 | U |

## The Linux reading

They run on both systems (R2): the texts are given to the function of LX4 and LX5, and the folders are built by the test in a temporary directory. A stat line has the form of `/proc/<id>/stat`: the id, the command name in parentheses, then at least 50 fields; “state, group, threads” below are the fields 3, 5 and 20. G is 4242.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 23 | Stat lines as text | Classify each for G: (a) the states `R`, `S`, `D`, `I`, `T`, `t` with the group 4242 and 1 thread. (b) `Z`, 4242, with 1 thread, with 0, with 2, with 3. (c) `X` and `x`, 4242. (d) Any state with the group -1 and 0 threads. (e) The groups 77, 0, 424 and 42420, with the states `S`, `Z` and `X`. (f) The command name `(x) Z 1 77 1) S (y z`, state `S`, group 4242 | (a) Member, each. (b) Gone, gone, member, member. (c) Gone. (d) Gone. (e) Outside, each. (f) Member: the fields are counted after the last `)` | LX4, LX5, M2, M3, M5 | U |
| 24 | Contents that are no stat line | Classify: an empty content; one without `)`; one that ends directly after the `)`; one with 17 fields after the `)`; the group written as `x7`, `+7`, `7.0`, `-` or with 20 digits; the number of threads written as `1x`. Also a line of the group 77 whose number of threads is `1x` | `Malformed` with the path of the file, each time, also for the line of another group | LX4, A3 | U |
| 25 | A folder in the place of `/proc` | Examine: (a) the id 4243, which has no folder. (b) An id whose folder exists and holds no `stat`. (c) An id whose `stat` is a folder. (d) Not root: an id whose `stat` has the permissions 0o000. (e) An id with a stat line of the group 4242 and the state `S` | (a) Gone. (b) Gone. (c) `Err(Read { .. })` with the path of that `stat`. (d) Outside. (e) Member | LX3, M7, A3 | U |
| 26 | A folder with the entries `1`, `42`, `4242`, `2147483647`, `self`, `sys`, `thread-self`, `12a`, `a12`, `-5`, `0`, `2147483648` and `99999999999` | (a) List. (b) List a folder that does not exist. (c) List a path that is a file | (a) Exactly the ids 1, 42, 4242 and 2147483647, compared as a set. (b) and (c) `Err(Read { .. })` with the path that was given | LX2 | U |
| 27 | A folder; `own` is `pid(7)` | Check the own view: (a) `self` is a symbolic link to `7`. (b) There is no `self`. (c) `self` is a link to `4243`. (d) `self` is a link to `abc`. (e) `self` is a regular file. (f) The folder itself does not exist | (a) `Ok`. (b), (e), (f) `Err(Read { .. })` with the path `<folder>/self`. (c), (d) `Err(Foreign { .. })` with that path | LX1 | U |
| 28 | A folder with `self` linked to `7`; `7/stat` of the group 7; `100/stat` of the group 100. The whole Linux look for G, with `own` = `pid(7)` | (a) As it is. (b) With `4242/stat`: `Z`, group 4242, 1 thread. (c) With that and `4300/stat`: `T`, group 4242. (d) With only `4242/stat`: `Z`, group 4242, 2 threads. (e) As (a), with the empty folder `5000`. (f) As (b), with `5001/stat` that has no `)`. (g) As (c), without `self` | (a) `Ok(false)`. (b) `Ok(false)`: the ended leader alone. (c) `Ok(true)`: a stopped member. (d) `Ok(true)`: the first thread has ended, another runs. (e) `Ok(false)`. (f) `Err(Malformed { .. })` with the path of `5001/stat`, and not `Ok(false)`: no process is a member, so every file is read, in whatever order the folder gives them. (g) `Err(Read { .. })` with the path `<folder>/self`, although a member is there | LX1 to LX5, B1 to B5, A3, M2, M3, M5 | U |

## The macOS helpers

They run on both systems (R3): plain values in, plain values out. G is 4242.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 29 | A description, or the error number of a failed description | Classify for G: (a) the group 4242 with the status 1, 2, 3 and 4. (b) The group 4242 with the status 5. (c) The group 77 with the status 2 and with 5. (d) `ESRCH`. (e) `EPERM`. (f) `EINVAL` | (a) Member, each. (b) Gone. (c) Gone, both: listed for G and described with another group. (d) Gone. (e) Member. (f) An error that carries `EINVAL` | MA3, M2, M3, M7 | U |
| 30 | A return value r, an `errno` e and the number of entries of the buffer | Decide: (a) r = 0, e = 0. (b) r = 0, e = 12. (c) r = -1, e = 1. (d) r = 5, e = 0, 64 entries. (e) r = 64, 64 entries. (f) r = 70, 64 entries | (a) An empty list. (b) An error that carries 12. (c) An error that carries 1. (d) The first 5 entries. (e) and (f) “The buffer may be cut”: ask again with a larger one | MA1, A3 | U |
| 31 | The growth of the buffer over a scripted fill, which notes the number of entries it is given each time and checks that every entry is 0 before it writes | (a) The fill writes `9, 8, 7, 6, 5` and reports 5. (b) The first fill reports 64, the second writes 70 ids and reports 70. (c) Every fill reports as many as it was given. (d) The fill writes `9, 0, -3, 8` and reports 4. (e) The fill fails | (a) The ids 9, 8, 7, 6, 5, in that order; one fill, of 64 entries. (b) The 70 ids; two fills, of 64 and 128 entries. (c) An error after the fill of 131 072 entries; twelve fills, each twice the one before. (d) The ids 9 and 8. (e) That error, after one fill | MA1, MA2 | U |

## Reading the diff

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 32 | The diff | Read `src/lib.rs` and the documentation of the function | No module is public. The two new names are re-exported and nothing else is. The documentation of `process_group_has_members` says: it only reads; an error means “cannot tell” and never “no”; an ended process that is not collected is no member, the leader included; the answer is a look at one moment; on Linux a call reads one file for every process of the machine, so it is not for a daemon and not for a timer of an idle process | G1, G5, A3, C4, N3 | R |
| 33 | The diff | Read `src/group.rs` | The rule of the look is there and not under `src/sys/`; it takes the list and the examination as arguments. It keeps the ids it has examined for one call only. Nothing is remembered between calls: no `static`, no cache. No clock, no sleep, no thread, no runtime. No `unwrap`, `expect` or `panic` outside tests. The number of lists is the constant 16 | R1, B1, G2, G4, G6 | R |
| 34 | The diff | Read the diff outside `crates/pero-platform` | It holds only `tests/acceptance/tests/platform_group_members/**`, `tasks/017-platform-group-members/**` and `docs/open-questions.md`. No manifest and no `Cargo.lock` changed. No other crate calls the new function | W1, C4, section 14 | R |
| 35 | The acceptance target and the unit tests of this task | Read them | No test sends a signal in any way, and no command of a test contains `kill`. The acceptance tests start every process through `start` or `output`, which hold the lock. Every process carries a name that begins with `pero-017-`, except `ps` and the copy of the test executable. A test looks only at the groups of Y3. Nothing waits but `wait_for`. No unit test starts a process or reads the real `/proc` | Y1, Y3 to Y7 | R |
| 36 | The acceptance target | Read it | A case that cannot run writes the line of section 7 to standard error directly, not with a print macro, for the cases 8, 11 and 12 and for no other. No `cfg(target_os)`; case 11 branches on `Platform::current()` | Section 7 | R |
| 37 | The diff | Search it for anything that signals | The diff adds no call of `kill` and of no other function that signals, and does not touch `src/signal.rs`, `src/process.rs` or the functions `kill` and `kill_argument` of `src/sys/mod.rs` | G5, Y2 | R |
| 38 | The diff | Read every new `unsafe` block under `src/sys/`, with the table of section 9 next to it | Each block makes one foreign call, sits directly under `#[allow(unsafe_code)]` and has a `// SAFETY:` comment that names the conditions of its row; the code keeps them. In particular: the buffer of the list is filled with zeros and allocated before `errno` is cleared; nothing runs between the clearing, the list call and the reading of `errno`; the size that is passed is the length of the buffer in bytes; no more entries are read than the buffer has; a `proc_bsdshortinfo` is read only when the return value equals its size. The foreign functions of the crate are the seven of 014 with `proc_listpgrppids` and `__error`, and no other. Every function that `src/sys/` gives to the rest of the crate is safe | Section 9, R4, 014 L2 | R |
| 39 | The diff | Read the two readings | Linux: `self` is read once in a call, before the first list. The folder is read to its end before anything is examined. A name that is no id is not opened. A read that reports `ESRCH` is gone; a denied permission is outside; a negative group and the states `X` and `x` are gone; `Z` is a member only with two threads or more; every other state is a member, so a stopped process is one. `src/sys/procfs.rs` names no `/proc` path to read outside its tests and comments. macOS: a full buffer is never taken for the whole list; `EPERM` of the description is a member, `ESRCH` is gone; a process described with another group is gone, not outside. No reading falls back to another source | LX1 to LX6, MA1 to MA4, M2, M7, R2, R3 | R |
| 40 | `notes.md` of the developer | Read it | It holds the result of case 42 for this iteration, and the list of what was run from section 6, with the result of the three looks of Y11 | W4, Y11 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 41 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W3 | C |
| 42 | The same. The target of the other system is `x86_64-unknown-linux-gnu` on a Mac | `cargo clippy --workspace --all-targets --locked --target <the target of the other system> -- -D warnings`. The developer runs it before every hand-over to code review and writes the result in `notes.md`; the code reviewer at every iteration, in `code-review-N.md`; the integration tester, in `integration-N.md` | It exits with 0. The exception of 014, case 83, for a machine without the target holds here too; the machine of this loop has the target | W4 | C |
| 43 | The same | `cargo test -p pero-acceptance --test platform_group_members`, ten times in a row; after each run `pgrep -fl pero-017` | Every run passes, and no run reports more than 20 seconds in its `finished in` line; the prototype took 1.5. `pgrep` prints nothing after any run. A run that failed on a watchdog is followed by the looks of case 45 before the next run | Y4, Y11, section 7 | C |
| 44 | The same | `cargo test -p pero-acceptance --test platform_group_members 2> target/017-stderr.txt`, then `grep "did not run" target/017-stderr.txt` | The lines that `grep` prints are copied into the integration report. On the machine of this loop none is expected: it has `ps` and `python3`, and the join of case 12 was accepted. A line is no failure; a line for a case other than 8, 11 or 12 is a finding | Section 7 | C |
| 45 | After everything else | `pgrep -fl pero-017`; `pgrep -fl platform_group_members`; `pgrep -fl "/out/pero_platform-"` | Each prints nothing that this session started. A process that is left is a finding, with its id and its command line; it is not signalled | Y11 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 46 | The task is published: the pull request check `check (ubuntu-latest)` has run | The developer session that publishes reads the log of the job for the target `platform_group_members` and for the unit tests of `pero-platform` | The job is green. This is the first run of the Linux reading against a real `/proc`: cases 3 to 13 pass there. The lines `did not run` of the log are reported to the main session with the result; a line for case 11 means that K-L8 was not checked on Linux and is reported as such. A red job is a P0 or P1 finding and sends the task back to development | W3, section 13 | I |
| 47 | The task worktree | The end-to-end tests that must pass after every task: `cargo test -p pero-acceptance --test skeleton --test wrapper_run --test wrapper_logs --test api_server` | They pass as on main: this task changes nothing that they use | W1, Y2 | I |

## What only one system can check

- **Linux**, first run by GitHub Actions when the task is published: the real `/proc` behind cases 3 to 13; the Linux witness of case 11; whether the join of case 12 is accepted. Before that the Linux reading is tested on the Mac against folders (cases 23 to 28) and linted for Linux (case 42). Section 13 of the specification lists every point and its case.
- **macOS**: the two foreign calls behind cases 3 to 13; the list buffer that grows in case 9; the macOS witness of case 11.
- **Both systems, by the same code**: every case of kind U, and the test code of every case of kind A but the witness of case 11.
- **No test at all**: a stopped member as a real process; a process of another user in the group; a process that `/proc` hides; a system without `/proc`; a `/proc` of another namespace; the errors `Os` and `Read` of a real system; the narrow case of N6. The reviewer reads the code for them (cases 38 and 39), and unit cases 23, 25, 27, 28, 29 and 30 cover the decisions over plain values.

## Coverage

| Statements | Cases |
| --- | --- |
| G1, G3 | 1, 2, 32 |
| G2 | 33, 41, and every case that expects an error and not a panic |
| G4, G6 | 3, 4, 13, 33 |
| G5 | 14, 32, 37 |
| A1, A2 | 4, 5 |
| A3 | 10, 22, 24, 25, 28, 30, 32 |
| A4 | 3, 4, 6 |
| M1 to M4 | 4, 5, 6, 7, 9, 12, 23, 28, 29 |
| M5 | 11, 23, 28 |
| M6 | 8 |
| M7 | 25, 29, 39 |
| M8 | 27, 39 |
| B1 to B8 | 4, 9, 10, 15 to 22, 28 |
| MA1 to MA4 | 9, 13, 29, 30, 31, 38, 39 |
| LX1 to LX6 | 23 to 28, 39 |
| C1 to C3 | No test measures time; 43 shows the length of a run |
| C4 | 32, 34 |
| W1 to W4 | 14, 34, 41, 42 |
| N1 to N12 | N4: 4, 5, 7. N5, N6, N7: 10, 19. N10: 12. The others restate statements above |
| Y1 to Y11 | 14, 35, 37, 40, 43, 45 |
| R1 to R4 | 15 to 31, 33, 38, 39 |
| Sections 7 and 13 | 36, 44, 46 |
| Finding F18 of 120 | (a) 5, 9. (b) 10, 19 |
