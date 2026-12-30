# 018-platform-mode-nofollow: test cases

Design iteration 1. The statement numbers refer to `spec.md`: M, K, L, P, B, E, S and W to its section 5, T to section 7, C to section 8, R to section 9, D to section 3 and Q to section 2.

Kinds, as 135 and 017 use them:

- **A**: acceptance test, written before development from the specification alone. Frozen. In the new target `tests/acceptance/tests/platform_mode/`, with a `main.rs` that lists its modules (T1). No file of the targets `platform`, `platform_group_members` and `platform_open` is changed.
- **U**: unit test next to the code, written by the developer. It runs on both systems.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch. No automated test.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. The cases 39 and 40 are also run by the developer and by the code reviewer. Case 45 is run by the session that publishes the task.
- **I**: integration: what must hold on the pull request check.

The prototype of the design ran the calls of the cases 2 to 21, 23 and 24 as tests of its own, on macOS and in a Linux container on ext4, tmpfs and overlayfs, as an ordinary user, and their answers are the ones expected here (specification, section 2.3; `notes.md`). The cases 1, 22 and 25 read types and source text. Nothing ran as the user id 0, and nothing ran on x86_64; section 16 of the specification lists what the pull request check runs first.

## Rules for every acceptance test

Section 7 of the specification, T1 to T12, binds every case of kind A. In short:

- A test works in a new temporary folder with a short path (T3). Outside it, one case gives `/dev/null` to the function, with the mode that it has (T2).
- No test sleeps, reads the time, sets a timeout of its own or asserts how long something took. The call of case 12 and the reader of a swap run on a thread that is never joined, and the test waits with `pero_acceptance::wait_for` (T4).
- Both systems run every case with the same expectation; the three exceptions are named in the cases 20 and 24 and in the number of rounds of a swap. The acceptance crate has no `cfg(target_os)` and no `unsafe`; a test asks `pero_platform::Platform::current()` (T5).
- A case that cannot establish what it needs fails with a message that says what is missing. The cases 6 and 19 give their verdict for an ordinary user (T6).
- The only process that a test starts is `mkfifo` (T8).

## Conventions

They are the helpers of the support module of the target `platform_mode`.

- `t` is the path of a new temporary folder, by T3: `tempfile::tempdir()`; when its path has more than 80 bytes, that folder is dropped and `tempfile::tempdir_in("/tmp")` is taken; when that path has more than 80 bytes too, the case fails with a message that names the length. The path is used as it is and not made canonical. Where a case says “for each” or “new”, each value and each round gets a `t` of its own.
- `sock(p)` is `std::os::unix::net::UnixListener::bind(p)`, which must succeed. The listener is kept until the end of the case, unless the case drops it by name.
- `file(p, bytes, m)` creates the file `p` with these bytes and then does `set(p, m)`. `folder(p)` creates a folder. `link(p, target)` is `std::os::unix::fs::symlink(target, p)`. `pipe(p)` runs the command `mkfifo` with `p` through `std::process::Command` and checks that it succeeded.
- `mode(p)` is `std::fs::symlink_metadata(p)`, its `mode() & 0o7777`: the mode of the entry itself, also of a link.
- `set(p, m)` is `std::fs::set_permissions(p, Permissions::from_mode(m))`, after which `mode(p)` is read and the case fails when it is not `m`: the volume does not keep modes. It is used for entries that are no links.
- `call(p, m)` is `pero_platform::set_socket_mode(Path::new(p), m)`. A path that a case writes with a `/`, a `/.` or a NUL byte in it is given to the function with exactly these bytes.
- `Ok`: the result is `Ok(())`.
- `Mode(m)`: the result is `Err(SocketModeError::Mode { path, mode })` with `path` equal to the path that was given and `mode == m`.
- `File`: the result is `Err(SocketModeError::RegularFile { path })` with `path` equal to the path that was given.
- `Not(k)`: the result is `Err(SocketModeError::NotASocket { path, kind })` with `path` equal to the path that was given and `kind == EntryKind::k`.
- `Io(kind)`: the result is `Err(SocketModeError::Io { path, source })` with `path` equal to the path that was given and `source.kind() == std::io::ErrorKind::kind`.
- “Equal to the path that was given” compares the bytes, `as_os_str()` of both: two values of `Path` that differ only in a `/` at the end or in a `.` are equal for `==`, and E1 says byte for byte.
- `me` is `pero_platform::current_uid()`. “An ordinary user” is every `me` but 0.
- `as_user_0(N, what)`: when `me` is 0, the case writes the line `platform_mode: case N, run as the user id 0, did not check: <what>` directly to `std::io::stderr()`, with `writeln!` and not with `eprintln!`, whose output the test runner holds back for a passing test. Then the case goes on and asserts nothing about the answer that its row names for an ordinary user. For an ordinary user nothing is written.
- `threaded(call)`: the call runs on a new thread, which sends the result through a channel; the test polls the channel with `wait_for`, one `try_recv` a poll. The thread is never joined. A channel that closes without a result fails the test at once.
- “With the guard”: a mode that takes a permission from a folder is given back by a guard, also when the test fails; the result of the call is kept, the mode given back, and only then is the result checked (T7).
- **The swap** of the cases 23 and 24, between the socket and another entry under the name `t/p` (T9 to T12):
  - *A round* has a `t` of its own, with `sock(t/s)`, which is kept for the round, `set(t/s, 0o755)` and `file(t/v, "victim", 0o644)`. At the start `t/p` is the socket itself: `std::fs::hard_link(t/s, t/p)`.
  - *The swapper* is a thread that, until a flag tells it to stop, does these two steps in turn, first for the other entry and then for the socket: it makes `t/n`, then `std::fs::rename(t/n, t/p)`; after each rename it adds 1 to a counter, the moves. For the socket, `t/n` is a new hard link of it, `std::fs::hard_link(t/s, t/n)`. For the other entry it is `std::os::unix::fs::symlink(t/v, t/n)` in case 23 and `std::fs::hard_link(t/v, t/n)` in case 24. So the name is at every moment one of two entries: the socket itself, and a symbolic link to `v` (case 23) or the file `v` itself (case 24). A rename puts the new entry in the place of the old one in one step. When a step fails, the swapper ends and keeps the error.
  - *The reader* is a thread that makes `call(t/p, 0o600)` again and again. It decides for every answer at once whether it is one of the two allowed answers of the case, (a) and (b). After every call it reads the mode of `v`, `std::fs::metadata(t/v)` with `mode() & 0o7777`. It counts its calls, each allowed answer and how often `v` did not have the mode `0o644`, in numbers that the test can read at any time.
  - *Where `v` is checked*, which is case 23 on both systems and case 24 on Linux, a mode of `v` other than `0o644` ends the reader, which keeps the text `call N: the file v has the mode M after the answer A`, with `M` in octal. *Where it is not*, which is case 24 on macOS, the reader adds 1 to its count and gives the mode back with `std::fs::set_permissions(t/v, 0o644)` (T12).
  - *The reader ends* at the first of these: (1) an answer is not allowed, and it keeps that answer as a text with the number of the call, `call N: the answer A is not allowed`; (2) `v` was changed where it is checked; (3) the swapper has ended; (4) it has made at least 20 000 calls, the moves are at least 1 000, and it has seen each of the answers (a) and (b) at least once. Then it sends what it kept through a channel.
  - The test waits for the reader with `wait_for`, then sets the flag and joins the swapper. A guard sets the flag also when the test fails. The reader is never joined.
  - *The round fails* when the reader reports (1) or (2), and when the swapper ended with an error or before the reader. It fails by the watchdog when the reader does not end. That has two reasons: a call that never returns, and a reader that never sees one of the answers (a) and (b), which means that the swap was not seen.
  - Whenever the round fails, its output names the numbers of the reader at that moment: the calls, the moves, the count of each allowed answer and the count for `v`. A guard of the test writes them to standard error when it is dropped while the test is failing, and when the count of (a) or of (b) is 0 it adds that the swap was not seen. So the two reasons of the watchdog can be told apart: calls that stopped, or an answer that never came.
  - *A case* is `rounds_of_a_case()` rounds, one after the other: 20 when `pero_platform::Platform::current()` is `Platform::Linux` and 2 when it is `Platform::Macos`. The first round that fails fails the case. When the case ends, by passing or by a round that fails, and at least one round has passed, it writes one line directly to `std::io::stderr()`, with one write of the whole line: `platform_mode: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times Ok, K times the refusal, the file v changed X times`, with the sums over the rounds that passed.
  - Nothing in the swap sleeps or reads the time, and no case asserts how long a round takes. Measured by the design: a round took at most 0.09 seconds on Linux and 0.59 on macOS, and 1.47 seconds on macOS with four copies at once.
  - *A failure is not rerun* (T11). A failure that names an answer or a mode of `v` is a finding and goes back to design with the output. The one failure that may be rerun once, and is recorded, is a watchdog whose output shows every number still rising.

## Interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Compile: `let _: fn(&Path, u32) -> Result<(), SocketModeError> = pero_platform::set_socket_mode;`. Bounds, through a generic function: `SocketModeError: std::error::Error + Send + Sync + 'static + Debug`. Each of the five values is built from its fields, with the types `PathBuf`, `u32`, `EntryKind` and `std::io::Error`, and taken apart again by one `match` without a wildcard arm: `Mode { path, mode }`, `RegularFile { path }`, `NotASocket { path, kind }`, `NoProc { path, source }`, `Io { path, source }`. Both names come from the root of `pero_platform` | It compiles | Section 4 | A |
| 2 | Values built by the test, with the path `/a/b` | `to_string()` and `source()` of: `Mode` with the mode `0o1232`; `RegularFile`; `NotASocket` with each of `Folder`, `NamedPipe`, `Device`, `Link` and `Other`; `NoProc` and `Io`, each with a source built from `ErrorKind::NotFound` | `cannot set the mode 0o1232 on the socket /a/b: a mode holds only the nine permission bits`; `/a/b is a regular file, not a socket`; `/a/b is a folder, not a socket`, `/a/b is a named pipe, not a socket`, `/a/b is a device, not a socket`, `/a/b is a symbolic link, not a socket`, `/a/b is an entry of another kind, not a socket`; `cannot change the mode of the socket /a/b: /proc is not available`; `cannot change the mode of the socket /a/b`. The first seven have no source. The last two have one, and it is a `std::io::Error` of the kind `NotFound` | E4 | A |

## A socket

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | `sock(t/s)`; `sock(t/o)` and `set(t/o, 0o755)`; `file(t/f, "x", 0o644)` | For each pair of a mode before and a mode asked for, in this order: (`0o755`, `0o600`), (`0o600`, `0o666`), (`0o666`, `0o600`), (`0o000`, `0o600`), (`0o600`, `0o000`), (`0o000`, `0o777`), (`0o777`, `0o640`), (`0o640`, `0o640`): `set(t/s, before)`; `call(t/s, asked)` | Every call is `Ok`, and after it `mode(t/s)` is the mode asked for, `mode(t/o)` is `0o755` and `mode(t/f)` is `0o644` | M2, M3, B2, K1 | A |
| 4 | `sock(t/s)` | For each `before` of `0o4755`, `0o1755` and `0o5777`: `set(t/s, before)`; `call(t/s, 0o600)`. The set-group-id bit is in none of the three: whether a user may set it depends on the group of the entry, which on macOS is the group of its folder | `Ok`, and `mode(t/s)` is `0o600` each time | M2 | A |
| 5 | `drop(sock(t/s))`: the listener is dropped and the file stays. The test checks that `std::fs::symlink_metadata(t/s)` names a socket. `set(t/s, 0o755)` | `call(t/s, 0o600)` | `Ok`; `mode(t/s)` is `0o600` | K1, M2 | A |
| 6 | `l = sock(t/s)` | In this order. `call(t/s, 0o600)`. `c = UnixStream::connect(t/s)`; `l.set_nonblocking(true)`; `a = l.accept()`, and `a` is set back to blocking. `call(t/s, 0o000)`. `c` writes the byte `k`, and `a` reads one byte. `r = UnixStream::connect(t/s)`; `as_user_0(6, "that a socket file with the mode 0o000 refuses a connection")`. `call(t/s, 0o600)`. `UnixStream::connect(t/s)` and `l.accept()` | The three calls are `Ok`. The first connection and the `accept` succeed. `a` reads `k`: the connection that stood goes on. For an ordinary user `r` is an error of the kind `PermissionDenied`. The last connection and its `accept` succeed | M3, B2, Q11 | A |
| 7 | `folder(t/d)`; `sock(t/d/s)`; `set(t/d/s, 0o755)`; `set(t/d, 0o755)`; `link(t/ld, t/d)`; `lm = mode(t/ld)` | In this order: `call(t/ld/s, 0o600)`; `call(t/d/../d/s, 0o640)`; `call(t/d/./s, 0o660)`; `call(t/ld/../d/s, 0o600)` | Every call is `Ok`, and after it `mode(t/d/s)` is the mode asked for. At the end `mode(t/d)` is `0o755`, `mode(t/ld)` is `lm` and `std::fs::read_link(t/ld)` is `t/d` | L3, M3 | A |
| 8 | `folder(t/d)`; `sock(t/d/s)`; `set(t/d/s, 0o755)`. With the guard: `set(t/d, 0o500)` | `r = call(t/d/s, 0o600)`; `m = mode(t/d/s)`; then the folder gets `0o700` back | `r` is `Ok` and `m` is `0o600` | P5 | A |
| 9 | `sock(t/s)`; `std::fs::hard_link(t/s, t/h)`; `set(t/s, 0o755)` | `call(t/h, 0o600)` | `Ok`; `mode(t/s)` and `mode(t/h)` are both `0o600` | K5 | A |

## Other kinds

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | `file(t/f, "x", 0o644)`; `file(t/g, "", 0o000)` | `call(t/f, 0o600)`; `call(t/g, 0o600)` | Both are `File`. `mode(t/f)` is `0o644` and the file still holds `x`; `mode(t/g)` is `0o000` | K2, M4 | A |
| 11 | `folder(t/d)`; `set(t/d, 0o755)` | `call(t/d, 0o600)` | `Not(Folder)`; `mode(t/d)` is `0o755` | K3, M4 | A |
| 12 | `pipe(t/p)`; `set(t/p, 0o644)`. No process has the pipe open | `threaded(call(t/p, 0o600))` | `Not(NamedPipe)`; `mode(t/p)` is `0o644`. A function that opened the pipe in a way that waits would end the case by the watchdog | K3, M5 | A |
| 13 | The test asks `std::fs::symlink_metadata("/dev/null")` and fails unless it names a character device. `has = mode("/dev/null")`; the test fails unless `has & !0o777` is 0 | `call("/dev/null", has)`: the mode that the device has, so that no answer could change it (T2) | `Not(Device)`; `mode("/dev/null")` is `has` | K3 | A |

## Links and the shape of the path

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 14 | `sock(t/s)`, `set(t/s, 0o755)`; `file(t/f, "x", 0o644)`; `folder(t/d)`, `set(t/d, 0o755)`. Six links: `link(t/ls, t/s)`; `link(t/lf, t/f)`; `link(t/ld, t/d)`; `link(t/ln, t/nothing)`, where nothing is; `link(t/lo, t/lo)`, a link to itself; `link(t/ll, t/ls)`, a link to the link to the socket | For each of the six links `x`: `before = mode(x)`; `call(x, 0o600)` | Every call is `Not(Link)`. After it `mode(x)` is `before` and `std::fs::read_link(x)` is the target that the link was made with. At the end `mode(t/s)` is `0o755`, `mode(t/f)` is `0o644` and `mode(t/d)` is `0o755` | L1, S1, M4 | A |
| 15 | `sock(t/s)`, `set(t/s, 0o755)`; `folder(t/d)`, `set(t/d, 0o755)`; `link(t/ld, t/d)`; `link(t/ls, t/s)` | `call(x, 0o600)` for each path `x`, written with exactly these bytes: `t/ld/`, `t/ld/.`, `t/d/`; `t/s/`, `t/s/.`, `t/ls/`, `t/ls/.` | The first three are `Not(Folder)`. The last four are `Io(NotADirectory)`. The `path` of each error has the `/` or the `/.` at its end. At the end `mode(t/s)` is `0o755` and `mode(t/d)` is `0o755` | L2, E1 | A |
| 16 | Nothing but `t` | `call(t/nothing, 0o600)`; `call(t/no/s, 0o600)`, where no folder `t/no` is; `call("", 0o600)`, the empty path | All three are `Io(NotFound)` | P1, E2 | A |
| 17 | `file(t/f, "x", 0o644)` | `call(t/f/s, 0o600)` | `Io(NotADirectory)`; `mode(t/f)` is `0o644` | P2 | A |
| 18 | `sock(t/s)`, `set(t/s, 0o755)`. The path `x` is the bytes of `t`, then `/s`, then a NUL byte, then `x`, made with `OsStr::from_bytes` | `call(x, 0o600)` | `Io(InvalidInput)` whose `source.raw_os_error()` is `None`. `mode(t/s)` is `0o755`: a function that cut the path at the NUL byte would have changed it | P3 | A |
| 19 | `folder(t/d)`; `sock(t/d/s)`; `set(t/d/s, 0o755)`. With the guard: `set(t/d, 0o000)` | `r = call(t/d/s, 0o600)`; then the folder gets `0o700` back; `as_user_0(19, "that a folder that may not be searched refuses the call")` | For an ordinary user: `r` is `Io(PermissionDenied)`, and `mode(t/d/s)` is `0o755` | P4, M4 | A |
| 20 | `link(t/lo, t/lo)`. The test asks `std::fs::metadata(t/lo/s)`, which must fail, and keeps `raw_os_error()` of that error as `n`; it fails when there is no number | `call(t/lo/s, 0o600)` | `Err(SocketModeError::Io { path, source })` with `path` equal to the path that was given and `source.raw_os_error() == Some(n)`. The number is that of the system for a circle of links, 40 on Linux and 62 on macOS, and the test learns it and names neither | L4, E2 | A |

## The mode

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 21 | `sock(t/s)`, `set(t/s, 0o755)`; `link(t/ls, t/s)`, `lm = mode(t/ls)` | For each `m` of `0o1000`, `0o2000`, `0o4000`, `0o1666`, `0o7777`, `0o10000`, `0o100600`, `0o140600`, the decimal numbers `600` and `666`, and `u32::MAX`, and for each path of `t/s`, `t/nothing` and `t/ls`: `call(path, m)` | Every call is `Mode(m)`, with the path that was given: for the socket, for a path that names nothing and for the link alike. After every `m`, `mode(t/s)` is `0o755` and `mode(t/ls)` is `lm` | B1, M1 | A |

## The source text

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 22 | The source of the crate, `crates/pero-platform/src`, found from `CARGO_MANIFEST_DIR` of the acceptance crate, two folders up | The test reads `mode.rs` and `lib.rs`. It only reads files | `mode.rs` is a file and contains none of the three texts `unsafe`, `target_os` and `libc::`. `lib.rs` has a line that is, without the white space around it, `mod mode;` | W2 | A |

## A name that is given to another entry while the mode is changed

Both cases follow the convention “The swap”. They are the cases that tell this design from the ways that section 2.2 of the specification measured and refused: a change that follows a link fails case 23 on both systems (Q13, Q14), and on Linux a look at the path before the change, or a change without a look, fails case 24 (Q15, Q16).

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 23 | The swap between the socket and a symbolic link to `v` | The reader of the swap. `v` is checked on both systems | Every answer is one of two: (a) `Ok`; (b) `Not(Link)` with the path `t/p`. After every call `v` has the mode `0o644` | S1, S2, L1, D3 | A |
| 24 | The swap between the socket and the file `v` itself, by a hard link | The reader of the swap. `v` is checked on Linux and not on macOS, where the case counts how often `v` was changed and gives the mode back (T12) | Every answer is one of two: (a) `Ok`; (b) `File` with the path `t/p`. On Linux `v` has the mode `0o644` after every call | S2, K2; S3 and T12 for macOS | A |

## The comment of `open_regular`

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 25 | `crates/pero-platform/src/open.rs`, found as in case 22 | The test reads the file and compares its lines, each without the white space at its start and its end, with the first ten lines of the new text of section 8 of the specification, from `/// - On Linux, a symbolic link on the path that is replaced by another during the call can` to `///   without a symbolic link meets none of this, and neither does replacing the file itself`, each without that white space too | The ten lines stand in the file, one after the other and in this order. The file contains neither the text `Not seen, and` nor the text `replacing or removing no link on its path`. The last three lines of the new text are not compared: 028 will change them (specification, section 8), and case 36 reads them | C1 | A |

## Unit tests

They are written by the developer, next to the code. The cases 26 to 28 run on both systems, because `src/sys/proc_fd.rs` is compiled for tests on macOS too (R4); the folder that stands for `/proc` is made by the test.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 26 | A temporary folder with a short path. A socket file `s` in it, with the mode `0o755`. A folder `root` with `root/self/fd/`, and in it a symbolic link named as the number of the descriptor of a file `h` that the test has open, leading to `s` | `proc_fd::set_mode(root, &h, 0o600)` | `Ok(())`; the mode of `s` is `0o600`. The path that was changed is `<root>/self/fd/<n>` for the descriptor `<n>` of the handle that was given | R4 | U |
| 27 | (a) A `root` that does not exist. (b) A `root` that is an empty folder. (c) A `root` with `root/self/fd/` and no entry in it | `proc_fd::set_mode(root, &h, 0o600)` for a file `h` that the test has open | Each is `SocketModeFailure::NoProc` with an error of the kind `NotFound` | R4, E3 | U |
| 28 | (a) A `root` in which `self` is a regular file. (b) A `root` with `root/self/fd/<n>` a symbolic link to itself; the test learns the number of the error from `std::fs::metadata` of that path | The same call | (a) `NoProc` with the kind `NotADirectory`. (b) `SocketModeFailure::Io` with the number that the test learned: an error that does not say that `/proc` is missing stays `Io` | R4, E3, E2 | U |
| 29 | Values of `SocketModeFailure` built by the test, with the path `/a/b`: `Io` and `NoProc` with a source of the kind `NotFound`; `NotASocket` with the file type of a regular file, of a folder and of a symbolic link, each taken with `std::fs::symlink_metadata` from an entry that the test made | The function of `src/mode.rs` that turns a failure into the error (R1) | `Io` and `NoProc` keep the source and get the path; the regular file is `RegularFile`; the folder is `NotASocket` with `Folder` and the link with `Link`. The path is `/a/b` in each | R1, E1, K2, K3 | U |

## What the code reviewer reads

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | The diff | Read the files against sections 9 and 10 | `src/mode.rs` holds the error and the function and nothing of a system (R1). `src/sys/mod.rs` holds `SocketModeFailure` and the function that chooses by system (R2). `EntryKind::of` is `pub(crate)`, and `EntryKind` has its six values as before (R6, D9). No file outside the table of section 10 is changed | R1, R2, R6, W2, section 10 | R |
| 31 | The diff | Search it for `unsafe` | Exactly one new block, in `src/sys/macos.rs`, directly under `#[allow(unsafe_code)]`, making the one call `libc::fchmodat`. Its `// SAFETY:` comment names the conditions of the row of section 9, and the code keeps them: the pointer comes from a local `CString` that lives until the call has returned, and only the return value is read | W3, section 9 | R |
| 32 | `src/sys/macos.rs` | Read the function against R5 | The look is `symlink_metadata`, before the call. The two conversions are not unwrapped. The call is repeated only for an error of the kind `Interrupted`, and the error is taken from `errno` directly after the call. The fourth argument is `libc::AT_SYMLINK_NOFOLLOW` and nothing else | R5, S1 | R |
| 33 | `src/sys/linux.rs` and `src/sys/proc_fd.rs` | Read them against R3 and R4 | The handle is opened with `libc::O_PATH \| libc::O_NOFOLLOW` and no other flag of the task. Nothing else is opened: no entry is opened for reading or for writing. The kind is asked of the handle and not of the path. The change is made through the handle while the handle is alive, with the root `/proc`. Only `NotFound` and `NotADirectory` become `NoProc`. Neither file holds `unsafe`. An entry that is none of the named kinds becomes `EntryKind::Other` through `EntryKind::of` | R3, R4, S2, E3, K3, M3 | R |
| 34 | The diff | Search it for numbers of flags and for `allow` | No number of a flag or of an error is written; the four constants are named through `libc` (R7). The only new `allow` besides that of case 31 is `dead_code` on the variant `NoProc` of `SocketModeFailure`, with a reason (R2) | R7, R2 | R |
| 35 | The diff | Read the documentation comments | They say what W5 lists, the limit S3 of macOS and what closes it included. The crate documentation names the function | W5 | R |
| 36 | `src/open.rs` in the diff | Compare the third limit of the comment of `open_regular` with the new text of section 8, all thirteen lines | They are equal, line for line. Nothing else of the file is changed but the word `pub(crate)` of R6 | C1, C2 | R |
| 37 | `src/mode.rs` and `src/sys/` in the diff | Read for what outlives the call | No thread and no process is started, nothing is kept in a static, and the handle of Linux is closed on every way out of the function, the errors included | M5, M6 | R |
| 38 | The diff | `git diff --stat main` | No `Cargo.toml`, no `Cargo.lock`, no `CLAUDE.md`, no file of `pero-contracts` or `pero-api`, and no file of another acceptance target is in it | W1, section 10 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 39 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W4 | C |
| 40 | The same. The target of the other system is `x86_64-unknown-linux-gnu` on a Mac and `aarch64-apple-darwin` on a Linux machine | `cargo clippy --workspace --all-targets --locked --target <the target of the other system> -- -D warnings`, by the three roles and with the one exception that case 83 of 014 names | It exits with 0. On a Mac this is the only check of `src/sys/linux.rs` by the compiler before case 44 | W4 | C |
| 41 | The same | `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members tests/acceptance/tests/platform_open`; then `cargo test -p pero-acceptance --test platform --test platform_group_members --test platform_open` | The diff prints nothing. The three targets pass | W1, W4 | C |
| 42 | The same | `cargo test -p pero-acceptance --test platform_mode -- --nocapture`, 20 times in a row | Every run passes, and every output has the line of case 23 and the line of case 24, each with all its rounds passed. In the line of case 23 the file `v` changed 0 times. A failure of case 23 or 24 is reported with its message and its output and is not rerun (T11) | T9 to T12 | C |
| 43 | The same | The command of case 42, four copies at once | All four pass | T4, T9 | C |
| 44 | The same, in a Linux container, as an ordinary user and with the temporary folder on ext4, by the rules for containers that the main session gives | `cargo test -p pero-platform` and `cargo test -p pero-acceptance --test platform_mode -- --nocapture` | Both pass. The lines of the cases 23 and 24 show 20 of 20 rounds and the file `v` changed 0 times. This is the only run of the Linux way before the push; without it the pull request check is its first run | S2, R3, W4 | C |
| 45 | The task worktree, by the session that publishes, after it has updated the branch with main and before the push | `test -f tasks/136-config-open/spec.md` | It exits with 0: 136 is merged. Otherwise the task is not pushed, and the session reports that to the main session (C3) | C3 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 46 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. It is the first run of the target `platform_mode` on x86_64 and on the runner of GitHub; its log has the lines of the cases 23 and 24 with 20 of 20 rounds. A failure of a swap case that names an answer or a mode of `v` is a finding against S1 or S2 and is not rerun | Section 16 | I |

## What only one system can check

- **The Linux way** (R3, R4, S2, E3) runs on Linux only. On a Mac it is compiled by case 40, its change through `/proc` is driven by the unit cases 26 to 28 with a folder in the place of `/proc`, and it runs in case 44. The cases 23 and 24 are strict on Linux.
- **The macOS way** (R5, S3) runs on macOS only: locally in every run of the loop, and in the nightly check. Case 24 reports the limit S3 there and does not check it.
- **`NoProc` from the function itself** is run by no test: specification, section 7, the table at its end.

## Coverage

| Statement | Cases |
| --- | --- |
| Section 4 | 1, 2 |
| M1 | 21 |
| M2 | 3, 4, 5 |
| M3 | 3, 6, 7, 33 |
| M4 | 10, 11, 14, 19 |
| M5 | 12, 37 |
| M6 | 37 |
| K1 | 3, 5 |
| K2 | 10, 24, 29 |
| K3 | 11, 12, 13, 29, 33 |
| K4 | 1 (the type), 29, 33 |
| K5 | 9 |
| L1 | 14, 23 |
| L2 | 15 |
| L3 | 7 |
| L4 | 20 |
| P1 | 16 |
| P2 | 17 |
| P3 | 18 |
| P4 | 19 |
| P5 | 8 |
| P6 | 33, 32 (by reading: the path is given to the system as it is) |
| B1 | 21 |
| B2 | 3, 6 |
| E1 | 15, and every case that expects an error |
| E2 | 16, 20, 28 |
| E3 | 27, 28, 33 |
| E4 | 2 |
| S1 | 14, 23, 32 |
| S2 | 23, 24, 33, 44 |
| S3 | 24 on macOS (reported), 35 |
| S4 | 35 |
| W1 | 38, 41 |
| W2 | 22, 30 |
| W3 | 31 |
| W4 | 39, 40, 41 |
| W5 | 35 |
| C1 | 25, 36 |
| C2 | 36 |
| C3 | 45 |
| R1 to R7 | 26 to 34 |
| T1 to T12 | The rules of the cases 1 to 25; 42, 43 |

## Count

46 cases: 25 of kind A (1 to 25), 4 of kind U (26 to 29), 9 of kind R (30 to 38), 7 of kind C (39 to 45) and 1 of kind I (46).
