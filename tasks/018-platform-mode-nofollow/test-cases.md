# 018-platform-mode-nofollow: test cases

Design iteration 3. Against iteration 2: the cases 1 to 49 keep their numbers, and their rows are unchanged but for the cases 39, 46, 48 and 49. Two cases are new and are numbered after the others: 50, of kind A, and 51, of kind U (design review 2, findings E and F). The convention “The swap” names case 50, the times of iteration 3 and, in its last rule, the counts that a round waits for. The statement numbers refer to `spec.md`: M, K, L, P, B, E, S and W to its section 5, T to section 7, C to section 8, R to section 9, D to section 3 and Q to section 2.

Task 037-platform-mode-slash-macos-26 changed no case of this file. Statement L2, which case 15 holds, got a second half, and the new statement L5 says that a path that asks for a folder changes no mode. Case 15 is unchanged and still passes: its seven answers are those of L5. The other cases of L5 are the cases 2 to 5 and 7 to 11 of `tasks/037-platform-mode-slash-macos-26/test-cases.md`, in the target `platform_mode_slash` and in the unit tests of `src/mode.rs`; one new row of the coverage table names them. The old and the new text stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

Kinds, as 135 and 017 use them:

- **A**: acceptance test, written before development from the specification alone. Frozen. The cases 1 to 26 and 50. In the new target `tests/acceptance/tests/platform_mode/`, with a `main.rs` that lists its modules (T1). No file of the targets `platform`, `platform_group_members` and `platform_open` is changed.
- **U**: unit test next to the code, written by the developer. The cases 27 to 30 run on both systems; the cases 31 to 33 and 51 are in `src/sys/macos.rs` and run on macOS.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch. No automated test.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. The cases 43 and 44 are also run by the developer and by the code reviewer.
- **I**: integration: what must hold on the pull request check.

The prototype of the design ran the calls of the cases 2 to 21, 23, 24 and 26 as tests of its own, and the unit cases 30 to 33, on macOS and in a Linux container on ext4, tmpfs and overlayfs, as an ordinary user, and their answers are the ones expected here (specification, section 2.6; `notes.md`). In iteration 3 it ran case 50 on both systems and the unit case 51 on macOS as well, and five seeded faults against the cases (the end of that section). The cases 1, 22 and 25 read types and source text. Nothing ran as the user id 0, and nothing ran on x86_64; section 16 of the specification lists what the pull request check runs first.

## Rules for every acceptance test

Section 7 of the specification, T1 to T12, binds every case of kind A. In short:

- A test works in a new temporary folder with a short path (T3). Outside it, one case gives `/dev/null` to the function, with the mode that it has (T2).
- No test sleeps, reads the time, sets a timeout of its own or asserts how long something took. The call of case 12 and the reader of a swap run on a thread that is never joined, and the test waits with `pero_acceptance::wait_for` (T4).
- Both systems run every case with the same expectation; the three exceptions are the number of the error in case 20, a third answer that the swaps allow on macOS and that case 50 waits for there, and the number of rounds of a swap. The acceptance crate has no `cfg(target_os)` and no `unsafe`; a test asks `pero_platform::Platform::current()` (T5).
- A case that cannot establish what it needs fails with a message that says what is missing. The cases 6 and 19 give their verdict for an ordinary user (T6).
- The only process that a test starts is `mkfifo` (T8).
- No case passes by counting: every case asserts what its row expects, on both systems, and no line that a case writes counts something that the case did not check (T12).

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
- `NotFound`, in a swap on macOS only: `Io(NotFound)`.
- `rel(x)`, for an absolute path `x`: `n` times `../`, followed by `x` without its first `/`, where `n` is the number of the components of `std::env::current_dir()` that are names (`std::path::Component::Normal`). The test reads the working directory and never changes it; when it cannot be read, the case fails and says so. The system resolves `rel(x)` to `x`: the `..` lead from the working directory to `/`, and one more `..` at `/` stays there.
- `me` is `pero_platform::current_uid()`. “An ordinary user” is every `me` but 0.
- `as_user_0(N, what)`: when `me` is 0, the case writes the line `platform_mode: case N, run as the user id 0, did not check: <what>` directly to `std::io::stderr()`, with `writeln!` and not with `eprintln!`, whose output the test runner holds back for a passing test. Then the case goes on and asserts nothing about the answer that its row names for an ordinary user. For an ordinary user nothing is written.
- `threaded(call)`: the call runs on a new thread, which sends the result through a channel; the test polls the channel with `wait_for`, one `try_recv` a poll. The thread is never joined. A channel that closes without a result fails the test at once.
- “With the guard”: a mode that takes a permission from a folder is given back by a guard, also when the test fails; the result of the call is kept, the mode given back, and only then is the result checked (T7).
- **The swap** of the cases 23 and 24, between the socket and another entry under the name `t/p` (T9 to T12). Case 50 uses it with the four differences of the next point:
  - *A round* has a `t` of its own, with `sock(t/s)`, which is kept for the round, `set(t/s, 0o755)` and `file(t/v, "victim", 0o644)`. At the start `t/p` is the socket itself: `std::fs::hard_link(t/s, t/p)`.
  - *The swapper* is a thread that, until a flag tells it to stop, does these two steps in turn, first for the other entry and then for the socket: it makes `t/n`, then `std::fs::rename(t/n, t/p)`; after each rename it adds 1 to a counter, the moves. For the socket, `t/n` is a new hard link of it, `std::fs::hard_link(t/s, t/n)`. For the other entry it is `std::os::unix::fs::symlink(t/v, t/n)` in case 23 and `std::fs::hard_link(t/v, t/n)` in case 24. So the name is at every moment one of two entries: the socket itself, and a symbolic link to `v` (case 23) or the file `v` itself (case 24). A rename puts the new entry in the place of the old one in one step. When a step fails, the swapper ends and keeps the error.
  - *The reader* is a thread that makes `call(t/p, 0o600)` again and again. It decides for every answer at once whether it is allowed. Allowed are (a) `Ok`, (b) the refusal that the case names, and, when `pero_platform::Platform::current()` is `Platform::Macos`, (c) `NotFound`, the answer of E6. After every call, whatever the answer, it reads the mode of `v`, `std::fs::metadata(t/v)` with `mode() & 0o7777`. It counts its calls and each of the three answers, in numbers that the test can read at any time.
  - *The file `v` is checked after every call, in every swap case and on both systems.* A mode of `v` other than `0o644` ends the reader, which keeps the text `call N: the file v has the mode M after the answer A`, with `M` in octal.
  - *The reader ends* at the first of these: (1) an answer is not allowed, and it keeps that answer as a text with the number of the call, `call N: the answer A is not allowed`; (2) `v` was changed; (3) the swapper has ended; (4) it has made at least 20 000 calls, the moves are at least 1 000, and it has seen each of the answers (a) and (b) at least once. Then it sends what it kept through a channel.
  - The test waits for the reader with `wait_for`, then sets the flag and joins the swapper. A guard sets the flag also when the test fails. The reader is never joined.
  - *When the reader ended by (4)* and the swapper ended without an error, the test reads `mode(t/s)`: the answer (a) was seen, so the socket has the mode `0o600`. Another mode fails the round with the text `the socket has the mode M at the end of the round`.
  - *The round fails* when the reader reports (1) or (2), when the swapper ended with an error or before the reader, and when the socket does not have the mode at the end. It fails by the watchdog when the reader does not end. That has two reasons: a call that never returns, and a reader that never sees one of the answers (a) and (b), which means that the swap was not seen.
  - Whenever the round fails, its output names the numbers of the reader at that moment: the calls, the moves and the count of each answer. A guard of the test writes them to standard error when it is dropped while the test is failing, and when the count of (a) or of (b) is 0 it adds that the swap was not seen. So the two reasons of the watchdog can be told apart: calls that stopped, or an answer that never came.
  - *A case* is `rounds_of_a_case()` rounds, one after the other: 20 when `pero_platform::Platform::current()` is `Platform::Linux` and 2 when it is `Platform::Macos`. The first round that fails fails the case. When the case ends, by passing or by a round that fails, and at least one round has passed, it writes one line directly to `std::io::stderr()`, with one write of the whole line: `platform_mode: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times Ok, K times the refusal, K times not found`, with the sums over the rounds that passed. Every number of the line is a number of answers that the case allowed and checked; on Linux the last one is 0.
  - Nothing in the swap sleeps or reads the time, and no case asserts how long a round takes. Measured by the design: a round took at most 0.09 seconds on Linux and 0.59 on macOS, and 1.47 seconds on macOS with four copies at once; in iteration 3, on a machine that other work loaded, up to 0.71 seconds on Linux and 1.29 on macOS, and 4.62 on macOS with four copies at once.
  - *A failure is not rerun* (T11). A failure that names an answer, a mode of `v` or a mode of the socket is a finding and goes back to design with the output. The one failure that may be rerun once, and is recorded, is a watchdog whose output shows that a floor was not reached and that none of the counts which the round waits for is zero: the calls, the moves, the answers (a) and (b), and in case 50 on macOS the answer (c). A watchdog with one of these at zero is an answer that never came, and it is a finding.
- **The swap of case 50** is the swap above for a socket that has no second name. It differs in four points and in nothing else:
  - *A round* has no `t/s`. At the start `t/p` is a socket file of its own: `drop(sock(t/p))`, the listener is dropped and the file stays, as in case 5. `file(t/v, "victim", 0o644)` as above.
  - *The swapper,* for the socket: `t/n` is a new socket, `drop(std::os::unix::net::UnixListener::bind(t/n)?)`, and a bind that fails ends the swapper as a step that fails does. For the other entry `t/n` is `std::fs::hard_link(t/v, t/n)`, as in case 24. So the name is at every moment one of two entries, a socket or the file `v` itself, and every move for the other entry takes the only name of a socket away: that socket is gone.
  - *The reader ends by (4)* only when, in addition, `pero_platform::Platform::current()` is `Platform::Linux` or it has seen the answer (c) at least once. On macOS that answer comes when the look saw a socket whose only name was taken before the change (E6). On Linux (c) is not allowed, as above.
  - *Nothing is read when the round ends:* the socket that got the mode at an `Ok` may have no name any more. So the round cannot fail by the mode of a socket. What the case checks at an `Ok` is what it checks at every answer, the file `v` after the call.

  The floors of 20 000 calls and 1 000 moves, the check of `v`, the other ends of the reader, what fails the round, the output of a round that fails, the rounds of a case and the line of the case are those of the swap above. When the round fails on macOS with the count of (c) at 0, the guard adds that no socket was met without its name. Measured by the design, in 80 rounds on macOS and 340 on Linux: on macOS (c) came at least 35 times in every round, for the first time at call 7 138 at the latest; a round took at most 0.17 seconds on Linux and 0.87 on macOS, and with four copies at once 0.66 seconds on Linux and 3.01 on macOS.

## Interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Compile: `let _: fn(&Path, u32) -> Result<(), SocketModeError> = pero_platform::set_socket_mode;`. Bounds, through a generic function: `SocketModeError: std::error::Error + Send + Sync + 'static + Debug`. Each of the six values is built from its fields, with the types `PathBuf`, `u32`, `EntryKind` and `std::io::Error`, and taken apart again by one `match` without a wildcard arm: `Mode { path, mode }`, `RegularFile { path }`, `NotASocket { path, kind }`, `NoProc { path, source }`, `NoVol { path, source }`, `Io { path, source }`. Both names come from the root of `pero_platform` | It compiles | Section 4 | A |
| 2 | Values built by the test, with the path `/a/b` | `to_string()` and `source()` of: `Mode` with the mode `0o1232`; `RegularFile`; `NotASocket` with each of `Folder`, `NamedPipe`, `Device`, `Link` and `Other`; `NoProc`, `NoVol` and `Io`, each with a source built from `ErrorKind::NotFound` | `cannot set the mode 0o1232 on the socket /a/b: a mode holds only the nine permission bits`; `/a/b is a regular file, not a socket`; `/a/b is a folder, not a socket`, `/a/b is a named pipe, not a socket`, `/a/b is a device, not a socket`, `/a/b is a symbolic link, not a socket`, `/a/b is an entry of another kind, not a socket`; `cannot change the mode of the socket /a/b: /proc is not available`; `cannot change the mode of the socket /a/b: /.vol is not available for its volume`; `cannot change the mode of the socket /a/b`. The first seven have no source. The last three have one, and it is a `std::io::Error` of the kind `NotFound` | E4 | A |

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

The three cases follow the convention “The swap”, and each checks the file `v` after every call on both systems. The cases 23 and 24 are the cases that tell this design from the ways that section 2 of the specification measured and refused: a change that follows a link fails case 23 on both systems (Q13, Q14); a look at the path before a change by the path, or a change without a look, fails case 24 on both systems (Q15, Q16, Q17, Q27). On macOS the way of iteration 1 failed case 24 in 5 of 5 runs of design review 1. Case 50 is there for the answer of E6: it is the one case in which the public function is seen to give it, and the one case that fails a function which changes by the path when the change by number found nothing, 11 times in 11 runs of the prototype (specification, section 2.6).

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 23 | The swap between the socket and a symbolic link to `v` | The reader of the swap | Every answer is allowed: (a) `Ok`; (b) `Not(Link)` with the path `t/p`; on macOS also (c) `NotFound`. After every call `v` has the mode `0o644`. At the end of each round `mode(t/s)` is `0o600` | S1, S2, S3, L1, E6, D3 | A |
| 24 | The swap between the socket and the file `v` itself, by a hard link | The reader of the swap | Every answer is allowed: (a) `Ok`; (b) `File` with the path `t/p`; on macOS also (c) `NotFound`. After every call `v` has the mode `0o644`. At the end of each round `mode(t/s)` is `0o600` | S2, S3, K2, E6 | A |
| 50 | The swap of case 50: between a socket that has no second name, bound anew for every turn, and the file `v` itself, by a hard link | The reader of the swap | Every answer is allowed: (a) `Ok`; (b) `File` with the path `t/p`; on macOS also (c) `NotFound`, and there a round ends only when (c) was seen at least once. After every call `v` has the mode `0o644` | S2, S3, E6, K2, M4 | A |

## The comment of `open_regular`

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 25 | `crates/pero-platform/src/open.rs`, found as in case 22 | The test reads the file and compares its lines, each without the white space at its start and its end, with the first ten lines of the new text of section 8 of the specification, from `/// - On Linux, a symbolic link on the path that is replaced by another during the call can` to `///   without a symbolic link meets none of this, and neither does replacing the file itself`, each without that white space too | The ten lines stand in the file, one after the other and in this order. The file contains neither the text `Not seen, and` nor the text `replacing or removing no link on its path`. The last three lines of the new text are not compared: 028 will change them (specification, section 8), and case 40 reads them | C1 | A |

## A relative path

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 26 | `sock(t/s)`, `set(t/s, 0o755)`; `link(t/l, t/s)`, `lm = mode(t/l)`. The test checks that `rel(t/s)` is a relative path | In this order: `call(rel(t/s), 0o600)`; `call(x, 0o640)`, where `x` is `../../` followed by `rel(t/s)`, two more `..` than the working directory is deep; `call(rel(t/l), 0o666)` | The first is `Ok`, and `mode(t/s)` is `0o600`. The second is `Ok`, and `mode(t/s)` is `0o640`. The third is `Not(Link)` whose `path` is `rel(t/l)` byte for byte; after it `mode(t/s)` is `0o640` and `mode(t/l)` is `lm` | P6, E1, L1 | A |

## Unit tests

They are written by the developer, next to the code. The cases 27 to 29 run on both systems, because `src/sys/proc_fd.rs` is compiled for tests on macOS too (R4); the folder that stands for `/proc` is made by the test. The cases 31 to 33 and 51 are tests of `change_by_number` in `src/sys/macos.rs` (R5) and run on macOS; their temporary folder is `tempfile::tempdir_in("/tmp")`, for a short path.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 27 | A temporary folder with a short path. A socket file `s` in it, with the mode `0o755`. A folder `root` with `root/self/fd/`, and in it a symbolic link named as the number of the descriptor of a file `h` that the test has open, leading to `s` | `proc_fd::set_mode(root, &h, 0o600)` | `Ok(())`; the mode of `s` is `0o600`. The path that was changed is `<root>/self/fd/<n>` for the descriptor `<n>` of the handle that was given | R4 | U |
| 28 | (a) A `root` that does not exist. (b) A `root` that is an empty folder. (c) A `root` with `root/self/fd/` and no entry in it | `proc_fd::set_mode(root, &h, 0o600)` for a file `h` that the test has open | Each is `SocketModeFailure::NoProc` with an error of the kind `NotFound` | R4, E3 | U |
| 29 | (a) A `root` in which `self` is a regular file. (b) A `root` with `root/self/fd/<n>` a symbolic link to itself; the test learns the number of the error from `std::fs::metadata` of that path | The same call | (a) `NoProc` with the kind `NotADirectory`. (b) `SocketModeFailure::Io` with the number that the test learned: an error that does not say that `/proc` is missing stays `Io` | R4, E3, E2 | U |
| 30 | Values of `SocketModeFailure` built by the test, with the path `/a/b`: `Io`, `NoProc` and `NoVol` with a source of the kind `PermissionDenied`; `NotASocket` with the file type of a regular file, of a folder and of a symbolic link, each taken with `std::fs::symlink_metadata` from an entry that the test made | The function of `src/mode.rs` that turns a failure into the error (R1) | `Io`, `NoProc` and `NoVol` keep the source and get the path, each as the value of its own name; the regular file is `RegularFile`; the folder is `NotASocket` with `Folder` and the link with `Link`. The path is `/a/b` in each | R1, E1, K2, K3 | U |
| 31 | macOS. A listening socket `s` with the mode `0o755` and a file `v` with the mode `0o644`. The test takes `dev()` and `ino()` of `symlink_metadata(s)`. Then `rename(s, q)` and `hard_link(v, s)`: the socket has another name, and the file stands under the old one | `change_by_number("/.vol", device, number, 0o600)` | `Ok(())`. The mode of `q`, the socket, is `0o600`; the mode of `v` is `0o644` | R5, S3 | U |
| 32 | macOS. A listening socket `s` and a file `v` with the mode `0o644`. The test takes the two numbers of `s`. Then `rename(v, s)`: the socket has no name left, and its listener is kept | `change_by_number("/.vol", device, number, 0o666)` | `SocketModeFailure::Io` with an error of the kind `NotFound`. The mode of `s`, which is the file now, is `0o644` | R5, E6, M4 | U |
| 33 | macOS. A listening socket `s` with the mode `0o755`, and its two numbers. An empty folder `e` of the test | (a) `change_by_number(e, device, number, 0o600)`: a folder that answers for no volume stands in the place of `/.vol`. (b) `change_by_number("/.vol", 0, number, 0o600)`: the device number 0, which no volume has | Each is `SocketModeFailure::NoVol` with an error of the kind `NotFound`. The mode of `s` is `0o755` | R5, E5, M4 | U |
| 51 | macOS. A file `v` with the mode `0o644` and a symbolic link `l` to it. The test takes `dev()` and `ino()` of `symlink_metadata(l)`: the two numbers of the link itself | `change_by_number("/.vol", device, number, 0o600)` | `Ok(())`. The mode of `v` is `0o644`, and the mode of the link itself, by `symlink_metadata(l)`, is `0o600`: the call by number follows no link. A call without `AT_SYMLINK_NOFOLLOW` gives the mode to `v` and fails here, 5 times in 5 runs of the prototype, where no acceptance case can fail it | R5, S1 | U |

## What the code reviewer reads

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 34 | The diff | Read the files against sections 9 and 10 | `src/mode.rs` holds the error and the function and nothing of a system (R1). `src/sys/mod.rs` holds `SocketModeFailure`, with its four values, and the function that chooses by system (R2). `EntryKind::of` is `pub(crate)`, and `EntryKind` has its six values as before (R6, D9). No file outside the table of section 10 is changed | R1, R2, R6, W2, section 10 | R |
| 35 | The diff | Search it for `unsafe` | Exactly one new block, in `src/sys/macos.rs`, directly under `#[allow(unsafe_code)]`, making the one call `libc::fchmodat`. Its `// SAFETY:` comment names the conditions of the row of section 9, and the code keeps them: the pointer comes from a local `CString` that lives until the call has returned, and only the return value is read | W3, section 9 | R |
| 36 | `src/sys/macos.rs` | Read it against R5 | The look is `symlink_metadata` of the path that was given, and that path is not used again after it. The change goes to `<vol_root>/<device>/<number>`, with the two numbers of that one look and with the root `/.vol`, named once as a constant. The two conversions are not unwrapped. The call is repeated only for an error of the kind `Interrupted`, and the error is taken from `errno` directly after the call. The fourth argument is `libc::AT_SYMLINK_NOFOLLOW` and nothing else. Only an error of the kind `NotFound` leads to the look at `<vol_root>/<device>/@`; `Io` when that look succeeds and `NoVol` when it fails, each with the error of the change. There is no second way that changes by the path | R5, S1, S3, E5, E6 | R |
| 37 | `src/sys/linux.rs` and `src/sys/proc_fd.rs` | Read them against R3 and R4 | The handle is opened with `libc::O_PATH \| libc::O_NOFOLLOW` and no other flag of the task. Nothing else is opened: no entry is opened for reading or for writing. The kind is asked of the handle and not of the path. The change is made through the handle while the handle is alive, with the root `/proc`. Only `NotFound` and `NotADirectory` become `NoProc`. Neither file holds `unsafe`. An entry that is none of the named kinds becomes `EntryKind::Other` through `EntryKind::of` | R3, R4, S2, E3, K3, M3 | R |
| 38 | The diff | Search it for numbers of flags and for `allow` | No number of a flag or of an error is written; the four constants are named through `libc` (R7). The only new `allow` besides that of case 35 is `dead_code` on the variants `NoProc` and `NoVol` of `SocketModeFailure`, each with a reason (R2) | R7, R2 | R |
| 39 | The diff | Read the documentation comments | They say what W5 lists: among it that on macOS the change goes to the number of the entry that was judged, that this holds by measurement and not by a promise of the system, that the function does not look at where the socket lies and that on macOS it depends on that place, which is the caller’s, whether another user could use what the measurement leaves open, and what `NoVol` means. No comment says that the function closes S4, that condition 4 of 140 does, or that the place of the socket does, and none says of macOS that the promise holds by construction. The crate documentation names the function | W5, S3, S4 | R |
| 40 | `src/open.rs` in the diff | Compare the third limit of the comment of `open_regular` with the new text of section 8, all thirteen lines | They are equal, line for line. Nothing else of the file is changed but the word `pub(crate)` of R6 | C1, C2 | R |
| 41 | `src/mode.rs` and `src/sys/` in the diff | Read for what outlives the call | No thread and no process is started, nothing is kept in a static, and the handle of Linux is closed on every way out of the function, the errors included. On macOS no descriptor is opened at all. M6 is held by this reading alone: no test counts descriptors | M5, M6 | R |
| 42 | The diff | `git diff --stat main` | No `Cargo.toml`, no `Cargo.lock`, no `CLAUDE.md`, no file of `pero-contracts` or `pero-api`, and no file of another acceptance target is in it | W1, section 10 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 43 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W4 | C |
| 44 | The same. The target of the other system is `x86_64-unknown-linux-gnu` on a Mac and `aarch64-apple-darwin` on a Linux machine | `cargo clippy --workspace --all-targets --locked --target <the target of the other system> -- -D warnings`, by the three roles and with the one exception that case 83 of 014 names | It exits with 0. On a Mac this is the only check of `src/sys/linux.rs` by the compiler before case 48 | W4 | C |
| 45 | The same | `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members tests/acceptance/tests/platform_open`; then `cargo test -p pero-acceptance --test platform --test platform_group_members --test platform_open` | The diff prints nothing. The three targets pass | W1, W4 | C |
| 46 | The same, as an ordinary user | `cargo test -p pero-acceptance --test platform_mode -- --nocapture`, 20 times in a row | Every run passes. Every output has exactly one line that starts with `platform_mode: case 23:`, one that starts with `platform_mode: case 24:` and one that starts with `platform_mode: case 50:`, each with all its rounds passed: `2 of 2` on a Mac, `20 of 20` on Linux. *The bound on the third answer.* On Linux each of the three lines ends with `0 times not found`. On a Mac whose folders for the tests are on APFS, which is so when `df -Y "$TMPDIR" /tmp` names the type `apfs` for both, the lines of the cases 23 and 24 end with `0 times not found` in every run: the socket of these cases keeps a name, and E6 is no answer for it there. The line of case 50 shows at least 2 on a Mac, one for each round, which the case itself asserts. A line that breaks the bound fails this case, is reported with the output and is not rerun (T11). On a Mac where one of the two folders is not on APFS the bound is not asked, and the report says so. No output has a line with `did not check` or `did not run`: as an ordinary user every case checks everything that its row expects (T12), on a Mac too. A failure of case 23, 24 or 50 is reported with its message and its output and is not rerun (T11) | T9 to T12, E6 | C |
| 47 | The same | The command of case 46, four copies at once | All four pass, with the lines of case 46 | T4, T9 | C |
| 48 | The same, in a Linux container, as an ordinary user and with the temporary folder on ext4, by the rules for containers that the main session gives | `cargo test -p pero-platform` and `cargo test -p pero-acceptance --test platform_mode -- --nocapture` | Both pass. The lines of the cases 23, 24 and 50 show 20 of 20 rounds and 0 times not found. This is the only run of the Linux way before the push; without it the pull request check is its first run | S2, R3, W4 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 49 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. It is the first run of the target `platform_mode` on x86_64 and on the runner of GitHub; its log has the lines of the cases 23, 24 and 50 with 20 of 20 rounds and 0 times not found. A failure of a swap case that names an answer, a mode of `v` or a mode of the socket is a finding against S1 or S2 and is not rerun | Section 16 | I |

## What only one system can check

- **The Linux way** (R3, R4, S2, E3) runs on Linux only. On a Mac it is compiled by case 44, its change through `/proc` is driven by the unit cases 27 to 29 with a folder in the place of `/proc`, and it runs in case 48.
- **The macOS way** (R5, S3, E5, E6) runs on macOS only: locally in every run of the loop, and in the nightly check. Its unit cases 31 to 33 and 51 run there. On Linux it is not compiled; the pull request check does not run it.
- **The cases 23, 24 and 50 are strict on both systems**: the file `v` is checked after every call. The one difference is the third answer that macOS may give (E6), and that case 50 waits for there.
- **`NoProc` and `NoVol` from the function itself** are run by no test: specification, section 7, the table at its end.

## Coverage

| Statement | Cases |
| --- | --- |
| Section 4 | 1, 2 |
| M1 | 21 |
| M2 | 3, 4, 5 |
| M3 | 3, 6, 7, 37 |
| M4 | 10, 11, 14, 19, 23, 24, 32, 33, 50 |
| M5 | 12, 41 |
| M6 | 41 (by reading alone) |
| K1 | 3, 5 |
| K2 | 10, 24, 30, 50 |
| K3 | 11, 12, 13, 30, 37 |
| K4 | 1 (the type), 30, 37 |
| K5 | 9 |
| L1 | 14, 23, 26 |
| L2 | 15 |
| L5 | 15; the cases 2 to 5 and 7 to 11 of 037 (text of 037) |
| L3 | 7 |
| L4 | 20 |
| P1 | 16 |
| P2 | 17 |
| P3 | 18 |
| P4 | 19 |
| P5 | 8 |
| P6 | 26 |
| P7 | 36 (by reading; the measurements Q24 and Q25) |
| B1 | 21 |
| B2 | 3, 6 |
| E1 | 15, 26, and every case that expects an error |
| E2 | 16, 20, 29 |
| E3 | 28, 29, 37 |
| E4 | 2 |
| E5 | 2, 33, 36 |
| E6 | 32, 36; 50 on macOS, where every round sees it; 23 and 24 allow it, and case 46 bounds it on APFS |
| S1 | 14, 23, 36, 51 |
| S2 | 23, 24, 37, 48, 50 |
| S3 | 23, 24 and 50 on macOS, 31, 36 |
| S4 | 39 (what the comments say and do not say); no test can show it |
| S5 | 39 |
| W1 | 42, 45 |
| W2 | 22, 34 |
| W3 | 35 |
| W4 | 43, 44, 45 |
| W5 | 39 |
| C1 | 25, 40 |
| C2 | 40 |
| C3 | None: it states a fact about main and asks nothing of a role |
| R1 to R7 | 27 to 38, 51 |
| T1 to T12 | The rules of the cases 1 to 26 and 50; 46, 47 |

## Count

51 cases: 27 of kind A (1 to 26, and 50), 8 of kind U (27 to 33, and 51), 9 of kind R (34 to 42), 6 of kind C (43 to 48) and 1 of kind I (49).
