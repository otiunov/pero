# 135-config-secrets-open: test cases

Design iteration 2. The statement numbers refer to `spec.md`: O, K, L, V, H, N, E and W to its section 5, C to section 6, T to section 7, R to section 8 and D to section 3.

Task 026-platform-open-swap-answer changed cases of this file after the first failure of the target `platform_open` on Linux: the sentence on the cases of kind A below, the short forms of T1 and of T4, the convention “The swap”, the paragraph under “A path that is given to another entry while it is opened”, the cases 24 and 25, a new case 44 of kind A, case 39, and the sections “What only one system can check”, “Coverage” and “Count”. The old and the new text of each stand in section 8 of `tasks/026-platform-open-swap-answer/spec.md`. This file holds the new text, and it holds from the merge of 026.

Task 136-config-open changed one row of this file, the row of K5 in the section “Coverage”. The old and the new text stand in section 8 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case changed.

Task 034-platform-open-macos-26 changed cases of this file after the first failure of the target `platform_open` on a runner with macOS 26: the short form of T4, one sentence of the convention “The swap”, the paragraph under “A path that is given to another entry while it is opened”, the cases 24 and 25, and the sections “What only one system can check”, “Coverage” and “Count”. The old and the new text of each stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 034.

Task 035-platform-open-slash-macos-26 changed two rows of this file, after the frozen case 15 failed on a runner with macOS 26 and the function was changed: the reading case 30, and one new row in the section “Coverage”. No case of kind A changed. The old and the new text stand in section 11 of `tasks/035-platform-open-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 035.

These are the cases of the task 135, the open in `pero-platform`, and of no other task. They keep the numbers of iteration 1. Case 43 was added in iteration 2 and case 44 by 026, and both are of kind A, so the cases of kind A are 1 to 26, 43 and 44. The cases that iteration 1 wrote for the callers in `pero-config`, 101 to 116, are not here: they are in `draft-136.md`, which is a draft for the designer of 136 and no source of tests.

Kinds, as 017 and 134 use them:

- **A**: acceptance test, written before development from the specification alone. Frozen. In the new target `tests/acceptance/tests/platform_open/`, with a `main.rs` that lists its modules.
- **U**: unit test next to the code, written by the developer. It runs on both systems.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch. No automated test.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. Case 38 is also run by the developer and by the code reviewer.
- **I**: integration: what must hold on the pull request check.

The prototype of iteration 1 made the calls of the cases 3 to 25 on macOS, as an ordinary user, as calls of its own function and not as these tests, and their answers are the ones expected here (`notes.md`). The probe of design review 1 made the calls that iteration 2 added to the cases 15, 16, 20 and 21, and the probe of iteration 2 ran the rounds of the cases 24, 25 and 43 with the rule of the convention “The swap”. Nothing ran as the user 0, and nothing ran on Linux; section 14 of the specification lists what the pull request check runs first.

## Rules for every acceptance test

Section 7 of the specification, T1 to T7, binds every case of kind A. In short:

- A test works in a new temporary folder. Outside it, it opens `/dev/null` and `/bin/sh` through the function under test and reads no byte of them. On Linux the support of the swap cases reads two texts of the system about itself, once in a run, for one line of its output (T1; the last sentence is of 026).
- No test opens a named pipe itself or writes to one; the only process that a test starts is `mkfifo` (T2).
- No test sleeps, reads the time or asserts how long something took. A call whose path names or may name a named pipe runs on a thread that is never joined, and the test waits with `pero_acceptance::wait_for`, whose watchdog only ends a failing test (T3).
- Both systems run every case; no case expects different things of them, with the one exception of T4, which is of 026: the answer of Linux and, since 034, the answer of macOS in the cases 24 and 25, and the number of rounds of a swap case. The acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
- A case that cannot establish what it needs fails with a message that says what is missing. The cases 6, 11, 12 (b), 22 and 23 depend on who runs them: they give their verdict for an ordinary user. As the user id 0 each of them says on standard error what it did not check, and then checks what its row names for that user (T5).

## Conventions

They are the helpers of the support module of the target `platform_open`.

- `t` is the path of a new `tempfile::tempdir()`, used as it is and not made canonical. Where a case says “for each” or “new”, each value and each part gets a `t` of its own.
- `file(p, bytes, m)` creates the file `p` with these bytes, sets its mode to `m` with `std::fs::set_permissions`, reads the mode back with `std::fs::metadata` (`& 0o7777`) and fails when it is not `m`: the volume does not keep modes.
- `pipe(p)` runs the command `mkfifo` with `p` through `std::process::Command` and checks that it succeeded. `link(p, target)` is `std::os::unix::fs::symlink(target, p)`. `folder(p)` creates a folder.
- `F` is `LastLink::Follow`, `R` is `LastLink::Refuse`, and `open(p, l)` is `pero_platform::open_regular(Path::new(p), l)`.
- A path that a case writes with a `/`, a `/.` or a NUL byte in it is given to the function with exactly these bytes.
- `me` is `pero_platform::current_uid()`. “An ordinary user” is every `me` but 0.
- `as_user_0(N, what)`: when `me` is 0, the case writes the line `platform_open: case N, run as the user id 0, did not check: <what>` directly to `std::io::stderr()`, with `writeln!` and not with `eprintln!`, whose output the test runner holds back for a passing test. Then the case goes on and checks what its row names for the user 0. For an ordinary user nothing is written.
- `Ok(m, o, s)`: the result is `Ok(x)` with `x.mode() == m`, `x.owner() == o` and `x.size() == s`. `bytes(x)` is everything that `read_to_end` reads from `x.into_file()`.
- `NotRegular(k)`: the result is `Err(OpenError::NotRegular { path, kind })` with `path` equal to the path that was given and `kind == EntryKind::k`.
- `Io(kind)`: the result is `Err(OpenError::Io { path, source })` with `path` equal to the path that was given and `source.kind() == std::io::ErrorKind::kind`.
- “Equal to the path that was given” compares the bytes, `as_os_str()` of both: two values of `Path` that differ only in a `/` at the end or in a `.` are equal for `==`, and E1 says unchanged.
- `threaded(call)`: the call runs on a new thread, which sends the result through a channel; the test polls the channel with `wait_for`, one `try_recv` a poll. The thread is never joined. A channel that closes without a result fails the test at once.
- “With the guard”: a mode that takes a permission away is given back by a guard, also when the test fails; the result is kept, the mode given back, and only then is the result checked (T6).
- **The swap** of the cases 24, 25, 43 and 44, between two entries `one` and `other` under the name `t/p` (the text of 026 in this convention: case 44, how a round starts, the sentence on what the system opens through a link, and the point on the rounds):
  - At the start `t/p` is `other`, brought under the name as the swapper brings it: by a symbolic link, and in case 44 by a hard link.
  - The swapper is a thread that, until a flag tells it to stop, does these two steps in turn, first for `one` and then for `other`: it makes `t/next`, then `rename(t/next, t/p)`; after each rename it adds 1 to a counter, the moves. `t/next` is a new symbolic link to the entry, `symlink(entry, t/next)`. For `one` of case 43 and for both entries of case 44 it is a new hard link of the entry, `std::fs::hard_link(entry, t/next)`, so that the name is the file itself. So the name is `one` and `other` in turn, and at every moment one of the two: a rename puts the new entry in the place of the old one in one step. What the system opens through a symbolic link in the instant in which it is replaced is another matter (specification, K5): that is why the cases 24 and 25 allow one answer more on Linux and, since 034, another one more on macOS, and case 44 none. The name never goes from one hard link of a file to another hard link of the same file, which a rename leaves undone. When a step fails, the swapper ends and keeps the error.
  - The reader is a thread that makes the call of the case again and again: `open(t/p, F)` in the cases 24, 25 and 44, `open(t/p, R)` in case 43. It decides for every answer at once whether it is one of the allowed answers of the case; for an `Ok` it reads the file through `take(64)` first. It counts its calls and each allowed answer, in numbers that the test can read at any time.
  - The reader ends at the first of these: (1) an answer is not allowed, and it keeps that answer as a text with the number of the call; (2) the swapper has ended; (3) it has made at least 20 000 calls, the moves are at least the floor of the case, and it has seen each of the two answers that the case marks (a) and (b) at least once. The floor is 3 000 moves in the cases 24 and 25, 2 000 in case 43, where a hard link is slow to make, and 1 000 in case 44, where every move needs one. Then it sends what it kept through a channel.
  - The test waits for the reader with `wait_for`, then sets the flag and joins the swapper. A guard sets the flag also when the test fails. The reader is never joined.
  - The case fails when the reader reports an answer that is not allowed, and when the swapper ended with an error or before the reader. It fails by the watchdog when the reader does not end. That has two reasons: a call that never returns, and a reader that never sees one of the answers (a) and (b), which means that the swap was not seen.
  - Whenever the case fails, its output names the numbers of the reader at that moment: the calls, the moves and the count of each allowed answer. A guard of the test writes them to standard error when it is dropped while the test is failing, and when the count of (a) or of (b) is 0 it adds that the swap was not seen. So the two reasons of the watchdog can be told apart: calls that stopped, or an answer that never came.
  - A case is `rounds_of_a_case()` rounds of this kind, one after the other: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says. Each round has a `t`, entries and a wait of its own, and the first round that fails fails the case. When the case ends, by passing or by a round that fails, and at least one round has passed, it writes one line directly to `std::io::stderr()`, with one write: `platform_open: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times <answer>, …`, with the sums over the rounds that passed and one count for each allowed answer of the case. On Linux the first round of a run of the target writes one line more before it starts, `platform_open: the system: kernel …; processors …; the folder of a round …; its mount …`, from `/proc/sys/kernel/osrelease`, `std::thread::available_parallelism()` and `/proc/self/mountinfo`; what cannot be read is written as its error, and no verdict depends on the line.
  - Nothing in the swap sleeps or reads the time, and no case asserts how long a round takes. The specification, section 7, has what was measured: under a second alone, and at most 8.9 seconds under a heavy load.

## Interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Compile: `let _: fn(&Path, LastLink) -> Result<OpenedFile, OpenError> = pero_platform::open_regular;`. `OpenedFile::mode` and `OpenedFile::owner` as `fn(&OpenedFile) -> u32`, `OpenedFile::size` as `fn(&OpenedFile) -> u64`, `OpenedFile::into_file` as `fn(OpenedFile) -> std::fs::File`. Bounds, each through a generic function: `LastLink: Copy + Eq + Debug`; `EntryKind: Copy + Eq + Debug + Display`; `OpenedFile: Debug + Send`; `OpenError: std::error::Error + Send + Sync + 'static`. All five names come from the root of `pero_platform` | It compiles. `LastLink::Follow != LastLink::Refuse`, and the six values of `EntryKind` are all different | Section 4 | A |
| 2 | Values built by the test, with the path `/a/b` | `to_string()` of the six values of `EntryKind`; of `OpenError::Io` with a source built from `ErrorKind::NotFound`, and its `source()`; of `OpenError::NotRegular` with each of the six kinds, and its `source()` | `a folder`, `a named pipe`, `a socket`, `a device`, `a symbolic link`, `an entry of another kind`. `cannot open /a/b for reading`, and the source is there with the kind `NotFound`. `/a/b is a folder, not a regular file`, and so on for each kind, with no source | E3 | A |

## Regular files

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | `file(t/f, "A=1<LF>", 0o600)` | `open(t/f, F)`; `open(t/f, R)`; `bytes` of each | Both `Ok(0o600, me, 4)`; both give `A=1<LF>` | O5, V1, V2, V3, H1 | A |
| 4 | For each `m` of `0o600`, `0o400`, `0o640`, `0o644`, `0o666`, `0o700`, `0o777` and `0o4600`: `file(t/f, "x", m)` | `open(t/f, F)` | `Ok(m, me, 1)`. The last mode has a bit above `0o777` | V1 | A |
| 5 | For each `n` of 0, 1 and 65 537: `file(t/f, b, 0o600)`, where `b` has `n` bytes and byte `i` is `i % 251` | `x = open(t/f, F)`; `bytes(x)` | `Ok(0o600, me, n)`; the bytes are `b`, and for 0 there are none | V3, H1 | A |
| 6 | The test asks `std::fs::metadata("/bin/sh")` and fails unless it names a regular file whose `uid()` is 0. `m` is its mode `& 0o7777` and `s` its `len()` | `as_user_0(6, "that owner() is the owner of the file and not the user of the process")`; `open("/bin/sh", F)`; the result is dropped and nothing is read | `Ok(m, 0, s)`. For an ordinary user this shows that `owner()` is the owner of the file and not the user of the process; as the user 0 it cannot show that | V2, V4, L1 | A |
| 7 | (a) `file(t/f, "first file<LF>", 0o600)`; `x = open(t/f, F)`, which is `Ok`; then `file(t/g, "another, longer file<LF>", 0o644)` and `std::fs::rename(t/g, t/f)`; the test checks that `std::fs::metadata(t/f)` now has the mode `0o644`. (b) The same file; `x = open(t/f, F)`; then `std::fs::remove_file(t/f)` | `x.mode()`, `x.size()`, `bytes(x)` | In both: `0o600`, 11, `first file<LF>` | V4, V5, H1, C1 | A |
| 8 | `file(t/f, "0123456789", 0o600)`; `x = open(t/f, F)`. (a) Then the test appends `abcde` to `t/f`. (b) New: then the test cuts `t/f` to no bytes. (c) New: then the test sets the mode of `t/f` to `0o644` | (a), (b): `x.size()`, `bytes(x)`. (c): `x.mode()` | (a) 10, and `0123456789abcde`. (b) 10, and no bytes. (c) `0o600` | H4, V5, C2 | A |
| 9 | `folder(t/a)`; `file(t/f, "x", 0o600)` | `open(t/a/../f, F)`; `open(t/./f, F)`; `open(t/missing/../f, F)` | The first two are `Ok(0o600, me, 1)`. The third is `Io(NotFound)`, and its `path` is the text `t/missing/../f` unchanged: the system resolves the path, and a path made shorter by its text would have found `t/f` | O1, E1 | A |

## What is not a regular file

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | `pipe(t/p)`. Nothing has the pipe open, before or during the test | `threaded(open(t/p, F))`; then `threaded(open(t/p, R))` | Both `NotRegular(NamedPipe)`. A function that waits in the open never answers, and the watchdog ends the test | N1, O2, O6, K1 | A |
| 11 | `pipe(t/p)`; the mode of `t/p` set to `0o000`, with the guard | `as_user_0(11, "the question of O7: this user can open the pipe")`; `threaded(open(t/p, F))` | `NotRegular(NamedPipe)`. For an ordinary user the open fails and the question of O7 gives the kind; as the user 0 the open succeeds and the handle gives it | O7, K1 | A |
| 12 | (a) `folder(t/d)`. (b) New: `folder(t/d)` with the mode `0o000`, with the guard | (a) `open(t/d, F)`; `open(t/d, R)`. (b) `as_user_0(12, "the question of O7: this user can open the folder")`; `open(t/d, F)` | All `NotRegular(Folder)`. In (b), for an ordinary user the open fails and the question of O7 gives the kind; as the user 0 the handle gives it | O6, O7, K1, K2 | A |
| 13 | Nothing | `open("/dev/null", F)`; `open("/dev/null", R)` | Both `NotRegular(Device)` | O6, K2 | A |
| 14 | `t/s` is a Unix socket, made with `std::os::unix::net::UnixListener::bind` and held until the end of the test; nothing connects to it | `open(t/s, F)`; `open(t/s, R)` | Both `NotRegular(Socket)` | O7, K1, D6 | A |

## Links

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 15 | `file(t/real, "A=1<LF>", 0o640)`; `link(t/l, t/real)`; `link(t/ll, t/l)` | `x = open(t/l, F)`; `bytes(x)`; `open(t/ll, F)`; `open(t/l, R)`; `open(t/ll, R)`; then `open(t/l/, R)` and `open(t/l/., R)` | `Ok(0o640, me, 4)` and `A=1<LF>`; `Ok(0o640, me, 4)`; `NotRegular(Link)` twice; then `Io(NotADirectory)` twice, each with its path as it was given | L1, L2, K1, K3, E1 | A |
| 16 | `link(t/n, "/dev/null")`; `folder(t/d)` and `link(t/ld, t/d)`; `pipe(t/p)` and `link(t/lp, t/p)` | For each of the three links: `open(link, F)` and `open(link, R)`; the two calls on `t/lp` are `threaded`. Then `open(t/ld/, R)` and `open(t/ld/., R)` | With `F`: `NotRegular(Device)`, `NotRegular(Folder)`, `NotRegular(NamedPipe)`. With `R`: `NotRegular(Link)` for each. The last two are `NotRegular(Folder)` and not `Link`, each with its path as it was given: the link is not the last component of such a path | K1, K3, L2, E1 | A |
| 17 | `link(t/l, t/nowhere)`, and nothing is at `t/nowhere` | `open(t/l, F)`; `open(t/l, R)` | `Io(NotFound)`; `NotRegular(Link)` | K1, O7 | A |
| 18 | `link(t/a, t/b)`; `link(t/b, t/a)`. The test asks `std::fs::metadata(t/a)`, which must fail, and keeps `raw_os_error()` of that error as `n`; it fails when there is no number | `open(t/a, F)`; `open(t/a, R)` | The first is `Err(OpenError::Io { .. })` whose source has the number `n` and not the kind `NotFound`. The second is `NotRegular(Link)` | K1, E2 | A |
| 19 | `folder(t/real)`; `file(t/real/f, "x", 0o600)`; `link(t/linked, t/real)` | `open(t/linked/f, R)`; `open(t/linked/f, F)` | Both `Ok(0o600, me, 1)` | L3 | A |

## What cannot be opened

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | Nothing is at `t/missing` | `open(t/missing, F)`; `open(t/missing, R)`; `open("", F)`; then `open(t/a<NUL>b, F)` and `open(t/a<NUL>b, R)`, a path with a NUL byte | The first three are `Io(NotFound)`; the `path` of the third is the empty path. The last two are `Io(InvalidInput)` whose source has no `raw_os_error()`, each with its path as it was given | K1, E1, E2 | A |
| 21 | `file(t/f, "x", 0o600)` | `open(t/f/x, F)`; then `open(t/f/, F)` and `open(t/f/, R)` | All `Io(NotADirectory)`, each with its path as it was given | K1, E1 | A |
| 22 | For each `m` of `0o000`, `0o200` and `0o044`: `file(t/f, "x", m)`, with the guard | `as_user_0(22, "the row of K1 for a file that the user may not read")`; `open(t/f, F)` | An ordinary user: `Io(PermissionDenied)`. The user 0: `Ok(m, 0, 1)` | K1, K4 | A |
| 23 | `folder(t/d)`; `file(t/d/f, "x", 0o600)`; then the mode of `t/d` set to `0o000`, with the guard | `as_user_0(23, "the row of K1 for a folder that the user may not enter")`; `open(t/d/f, F)` | An ordinary user: `Io(PermissionDenied)`. The user 0: `Ok(0o600, 0, 1)` | K1, K4 | A |

## A path that is given to another entry while it is opened

These four cases cannot fail for a correct function, apart from the one answer of Linux and the one answer of macOS that the cases 24 and 25 allow (the second is of 034): the entries are never changed, only the name moves, and a rename is one step. What they catch is a matter of number (specification, section 7). Case 43 has its number because it was added in iteration 2, and case 44 because 026 added it.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 24 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. On Linux, and only there, a third answer is allowed and need not come: (c) `NotRegular(Folder)` with the path `t/p`, the answer of the system for a link that is replaced while it is followed (K5; text of 026). On macOS, and only there, a fourth answer is allowed and need not come: (d) `Io` with the path `t/p` whose source is an error of the system, so one with a number, of the kind `InvalidInput`, the answer of that system for such a link (K5; text of 034). No other error, and no `Ok` with the mode of one file and the size or the bytes of the other | V4, C1, O3, K5 | A |
| 25 | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; the swap between `one` = `t/q` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `NotRegular(NamedPipe)` with the path `t/p`. On Linux, and only there, a third answer is allowed and need not come: (c) `NotRegular(Folder)` with the path `t/p`, as in case 24 (K5; text of 026). On macOS, and only there, a fourth answer is allowed and need not come: (d) `Io` with the path `t/p` whose source is an error of the system of the kind `InvalidInput`, as in case 24 (K5; text of 034). The reader ends: a call that waited in the open of the pipe would never return, and the watchdog ends the test | N1, O2, O3, O6, V4, K5 | A |
| 43 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`. `link(t/a, t/b)` and `link(t/b, t/a)`: the test asks `std::fs::metadata(t/a)`, which must fail, and keeps `raw_os_error()` of that error as `n`, as case 18 does; it fails when there is no number. The swap between `one` = `t/y`, which comes under the name as a hard link, so as the file itself, and `other` = `t/x`, which comes under it as a symbolic link | The reader of the swap, with `R` | Every answer is one of three: (a) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`: the name was the file; (b) `NotRegular(Link)` with the path `t/p`: the name was the link; or (c) `Err(OpenError::Io { .. })` with the path `t/p` whose source has the number `n`: the open met the link, and the question of O7 then met the file (K5). Never an `Ok` with the mode, the size or the bytes of `x`, the file behind the link, and no other error. The answer (c) need not come | L2, K5, O2, O3, O7, V4 | A |
| 44 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x`, each of which comes under the name as a hard link, so as the file itself | The reader of the swap, with `F` | Every answer is one of two, on both systems: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. No error, and no `Ok` with the mode of one file and the size or the bytes of the other. No symbolic link is followed, so the third answer of the cases 24 and 25 is not allowed (case of 026) | V4, C1, O3, K5 | A |

## Source text

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 26 | Every `.rs` file under `crates/pero-platform/src`, read as text | Search the text | `src/open.rs` is there and contains none of `unsafe`, `target_os` and `libc::`. No file outside `src/sys/` contains `libc::`. `src/sys/mod.rs` contains `libc::O_NONBLOCK`, `libc::O_NOCTTY` and `libc::O_NOFOLLOW`. `src/lib.rs` contains the line `mod open;` | R1, R2, W2 | A |

## Unit tests

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 27 | In `src/open.rs`. A temporary folder with `f` (`first`, mode `0o600`) and `g` (`second!`, mode `0o644`). `handle = std::fs::File::open(f)`; then `std::fs::rename(g, f)` | `look(handle, f)`; the bytes of its file | `Ok` with the mode `0o600`, the size 5 and the owner `current_uid()`; the bytes are `first`. A `look` that asked the path would give `0o644` and 7 | V4, R3 | U |
| 28 | In `src/open.rs`. A temporary folder with a folder `d`. `handle = std::fs::File::open(d)`; then `d` is removed and a regular file is written at `d` | `look(handle, d)` | `NotRegular` with the path `d` and the kind `Folder`. A `look` that asked the path would give `Ok` | O6, V4, R3 | U |
| 29 | In `src/sys/mod.rs` | `open_flags(false)`; `open_flags(true)` | The first has the bits of `libc::O_NONBLOCK` and of `libc::O_NOCTTY` and not that of `libc::O_NOFOLLOW`. The second is the first with `libc::O_NOFOLLOW`. Neither has a bit of `libc::O_ACCMODE`, `libc::O_CREAT`, `libc::O_TRUNC` or `libc::O_APPEND` | O2, R1 | U |

## Reading the diff

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | The diff | Read `open_regular` and `look` | `open_regular` is the open and then `opened_answer`, which is `look` and then the rule of O10 and asks the system nothing else (text of 035; R6). `look` asks `file.metadata()` once and nothing else, and uses its path only in an error. The only question about a path is the one of O7, after an open that failed, and nothing of its answer reaches an `OpenedFile`. Nothing is asked before the open, and nothing stands between the open and the question to the handle. The two functions start no thread, take no clock and keep nothing between two calls | O3, O4, O7, O8, V4, H5, N2, R3, R4, R5 | R |
| 31 | The diff | Read how the file is opened | `OpenOptions::new().read(true)` and no other setting of `OpenOptions`: no write, create, truncate or append. `custom_flags` gets `sys::open_flags`, with `true` exactly for `LastLink::Refuse` | O2, O9, L2 | R |
| 32 | The diff | Read every path through the two functions | No byte is read outside the tests. Every error path drops the handle. Nothing keeps a handle alive: no `mem::forget`, no `ManuallyDrop`, no raw descriptor. `into_file` returns the stored file and does nothing else; the three other methods return stored numbers | O6, O9, H1, H3, V5 | R |
| 33 | The diff | Read how a kind is found | Each type of the system gets the kind of K2, both device types give `Device`, and what none of the questions names is `Other`. With `Follow` the question of O7 follows links, so `Link` cannot be its answer | K2, K3 | R |
| 34 | The diff | Search the lines that the task adds below `crates/pero-platform/src` for what could change the handle | Nothing clears the property of O2 (a): no foreign call, and no `fcntl` in these lines | H2, W2 | R |
| 35 | The diff | `git diff main...HEAD --stat`, and a search of the lines that the task adds below `crates/pero-platform/src` | Only the files of W1. None of these lines holds `unsafe`, `allow(unsafe_code)` or `cfg(target_os`. The search does not go over the task folder, `docs/open-questions.md` and the acceptance target: they name these texts, because they say what is searched for | W1, W2 | R |
| 36 | The diff | Read the documentation comments | Every new public item has one with the meaning of sections 4 and 5. That of `open_regular` says that the call asks the system not to wait and is not held by a named pipe, that it takes the time of the file system, and that an entry that is not a regular file is opened for a moment and closed. That of `mode()` says that the mode is the one of the moment the handle was asked, and that it means something only together with `owner()` | W5, H5 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 37 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W4 | C |
| 38 | The same. The target of the other system is `x86_64-unknown-linux-gnu` on a Mac and `aarch64-apple-darwin` on a Linux machine | `cargo clippy --workspace --all-targets --locked --target <the target of the other system> -- -D warnings`, by the three roles and with the one exception that case 83 of 014 names | It exits with 0 | W4 | C |
| 39 | The same | `cargo test -p pero-acceptance --test platform_open`, 20 times in a row | Every run passes. A failure of case 24, 25, 43 or 44 is reported with its message and its output, which show the answer that was not allowed, or the numbers of a reader that did not end | Section 7 | C |
| 40 | The same | `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members`; then `cargo test -p pero-acceptance --test platform --test platform_group_members` | The diff prints nothing. Both targets pass | W1, W3 | C |
| 41 | The same | `cargo build --workspace --locked 2>&1 \| grep -c "unused"` | It prints 0. The printed number decides, not the exit code of `grep` | W4 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 42 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. It is the first run of the target `platform_open` on Linux; a failure is a finding against the row of section 14 of the specification that the failing case is named in | Section 14 | I |

## What only one system can check

Two answers: (c) of the cases 24 and 25 is allowed on Linux only, so only a run on Linux can meet it, and it need not come (text of 026); and (d) of the same cases is allowed on macOS only, was seen on macOS 26 and not on macOS 27, and need not come (text of 034). Apart from them every case runs on both systems and expects the same of both (T4). What differs besides is the number of rounds of a swap case, 20 on Linux and 2 on macOS, the line of the system, which only Linux writes, and who runs the tests: the cases 6, 11, 12 (b), 22 and 23 give their verdict for an ordinary user only, and say so when they are run as the user 0 (T5). Every run of this loop is a run of an ordinary user, on both systems.

## Coverage

| Statement | Cases |
| --- | --- |
| Section 4, the interface | 1, 2 |
| O1 | 9 |
| O2 | 10, 25, 29, 31, 43 |
| O3 | 24, 25, 43 and 44 by number; 30 by reading |
| O4, O8 | 30 |
| O5 | 3 |
| O6 | 10, 12, 13, 25, 28, 32 |
| O7 | 11, 12, 14, 17, 30, 43 |
| O9 | 31, 32 |
| K1 | 3 for a regular file; 10 to 23 for the other rows |
| K2 | 12, 13, 33 |
| K3 | 15, 16, 33 |
| K4 | 22, 23: for an ordinary user they hold the rows that K4 is about. What K4 says of the user 0 is what they expect of that user, and no run of this loop is one (specification, section 14) |
| K5 | 43 for the instance with `Refuse`; 24 and 25 allow the answer of Linux for a link at the last part that is replaced and, since 034, the answer of macOS for the same, and 44 holds that a path without such a link gets no answer more (026); the third instance, a replaced link above the last part, has no case here: it was seen in the probe of the design of 136 (its section 2), and the cases 31 and 36 of `tasks/136-config-open/test-cases.md` stage it against the two reads of `pero-config`, which follow no link through the system; the rest is stated as a limit (Text of 136: the words after “the last part,”, which stood as “was not seen and has no case”) |
| L1 | 6, 15 |
| L2 | 15, 16, 31; 43 under a swap |
| L3 | 19 |
| V1, V2, V3 | 3, 4, 5, 6 |
| V4 | 6, 7, 24, 25, 27, 28, 30, 43, 44 |
| V5 | 7, 8, 32 |
| H1 | 3, 5, 7, 32 |
| H2 | 34 |
| H3 | 32 |
| H4 | 8 |
| H5 | 30 for the order of the open and the question, 36 for the documentation; no test can show it (specification, section 14) |
| N1 | 10 and 25 for the named pipe; 29 and 31 for the flag |
| N2 | 30 |
| N3 | 36 |
| E1 | 9, 15, 16, 20, 21 |
| E2 | 18, 20 |
| E3 | 2 |
| E4 | 30 |
| W1, W2, W3 | 26, 35, 40 |
| W4 | 37, 38, 41 |
| W5 | 36 |
| C1, C2 | 7, 8, 24, 44 |
| R1 to R5 | 26, 29, 30 |
| O10, R6 (text of 035) | the cases of `tasks/035-platform-open-slash-macos-26/test-cases.md` |
| Section 14 | 42 |
| T5 | 6, 11, 12, 22, 23 |

## Count

44 cases: 28 of kind A (1 to 26, 43 and 44), 3 of kind U (27 to 29), 7 of kind R (30 to 36), 5 of kind C (37 to 41), 1 of kind I (42). Case 44 is of 026, whose own cases, from 45 on, are in `tasks/026-platform-open-swap-answer/test-cases.md`; two of those, 58 and 59, are tests of the target `platform_open` too, and so is case 61 of `tasks/034-platform-open-macos-26/test-cases.md`; the target so has 31 tests (text of 034: case 61 and the number).
