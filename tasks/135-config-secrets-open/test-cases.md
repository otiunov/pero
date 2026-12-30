# 135-config-secrets-open: test cases

Design iteration 1. The statement numbers refer to `spec.md`: O, K, L, V, H, N, E and W to its section 5, C to section 6, T to section 7, R to section 8, D to section 3, and CD, CS and CW to section 10.

The cases 1 to 42 are those of this task, part 1: the open in `pero-platform`. The cases 101 to 116 are those of part 2, the proposed task `136-config-open`; they are here because part 1 was designed against them, and they move to the folder of 136 with section 10 of the specification.

Kinds, as 017 and 134 use them:

- **A**: acceptance test, written before development from the specification alone. Frozen. For part 1 in the new target `tests/acceptance/tests/platform_open/`, with a `main.rs` that lists its modules; for part 2 in the new target `tests/acceptance/tests/config_open/`.
- **U**: unit test next to the code, written by the developer. It runs on both systems.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch. No automated test.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. Case 38 is also run by the developer and by the code reviewer.
- **I**: integration: what must hold on the pull request check.

The prototype of the design made the calls of the cases 3 to 25 on macOS, as an ordinary user, as calls of its own function and not as these tests, and their answers are the ones expected here (`notes.md`). It did not run what the cases expect of the user 0, and it made 50 000 calls in the cases 24 and 25. Nothing ran on Linux; section 14 of the specification lists what the pull request check runs first.

## Rules for every acceptance test

Section 7 of the specification, T1 to T7, binds every case of kind A. In short:

- A test works in a new temporary folder. Outside it, it opens `/dev/null` and `/bin/sh` through the function under test and reads no byte of them (T1).
- No test opens a named pipe itself or writes to one; the only process that a test starts is `mkfifo` (T2).
- No test sleeps, reads the time or asserts how long something took. A call whose path names or may name a named pipe runs on a thread that is never joined, and the test waits with `pero_acceptance::wait_for`, whose watchdog only ends a failing test (T3).
- Both systems run every case; no case expects different things of them, and the acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
- A case that cannot establish what it needs fails with a message that says what is missing. Only the cases 22, 23, 101, 102 and 104 depend on who runs them, and for the user id 0 each has an expected result of its own (T5).

## Conventions of part 1

They are the helpers of the support module of the target `platform_open`.

- `t` is the path of a new `tempfile::tempdir()`, used as it is and not made canonical. Where a case says “for each” or “new”, each value and each part gets a `t` of its own.
- `file(p, bytes, m)` creates the file `p` with these bytes, sets its mode to `m` with `std::fs::set_permissions`, reads the mode back with `std::fs::metadata` (`& 0o7777`) and fails when it is not `m`: the volume does not keep modes.
- `pipe(p)` runs the command `mkfifo` with `p` through `std::process::Command` and checks that it succeeded. `link(p, target)` is `std::os::unix::fs::symlink(target, p)`. `folder(p)` creates a folder.
- `F` is `LastLink::Follow`, `R` is `LastLink::Refuse`, and `open(p, l)` is `pero_platform::open_regular(Path::new(p), l)`.
- `me` is `pero_platform::current_uid()`. “An ordinary user” is every `me` but 0.
- `Ok(m, o, s)`: the result is `Ok(x)` with `x.mode() == m`, `x.owner() == o` and `x.size() == s`. `bytes(x)` is everything that `read_to_end` reads from `x.into_file()`.
- `NotRegular(k)`: the result is `Err(OpenError::NotRegular { path, kind })` with `path` equal to the path that was given and `kind == EntryKind::k`.
- `Io(kind)`: the result is `Err(OpenError::Io { path, source })` with `path` equal to the path that was given and `source.kind() == std::io::ErrorKind::kind`.
- `threaded(call)`: the call runs on a new thread, which sends the result through a channel; the test polls the channel with `wait_for`, one `try_recv` a poll. The thread is never joined. A channel that closes without a result fails the test at once.
- “With the guard”: a mode that takes a permission away is given back by a guard, also when the test fails; the result is kept, the mode given back, and only then is the result checked (T6).
- **The swap** of the cases 24 and 25, between two entries `one` and `other` under the name `t/p`:
  - At the start `t/p` is a symbolic link to `other`.
  - The swapper is a thread that, until a flag tells it to stop, does these two steps in turn, first for `one` and then for `other`: `symlink(target, t/next)`, then `rename(t/next, t/p)`; after each rename it adds 1 to a counter. So the name leads to `one` and to `other` in turn, and at every moment to one of the two: a rename puts the new link in the place of the old one in one step.
  - The reader is a thread that calls `open(t/p, F)` again and again, until it has made at least 20 000 calls and the counter is at least 500, or until the swapper has ended. For every answer it decides at once whether it is one of the allowed answers of the case; for an `Ok` it reads the file through `take(64)` first. It keeps the number of each allowed answer and the first answer that is not allowed, as a text, and sends them through a channel.
  - The test waits for the reader with `wait_for`, then sets the flag and joins the swapper. A guard sets the flag also when the test fails. The reader is never joined.
  - The case fails when the reader reports an answer that is not allowed, and when the swapper ended before the reader.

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
| 6 | The test asks `std::fs::metadata("/bin/sh")` and fails unless it names a regular file whose `uid()` is 0. `m` is its mode `& 0o7777` and `s` its `len()` | `open("/bin/sh", F)`; the result is dropped and nothing is read | `Ok(m, 0, s)` | V2, V4, L1 | A |
| 7 | (a) `file(t/f, "first file<LF>", 0o600)`; `x = open(t/f, F)`, which is `Ok`; then `file(t/g, "another, longer file<LF>", 0o644)` and `std::fs::rename(t/g, t/f)`; the test checks that `std::fs::metadata(t/f)` now has the mode `0o644`. (b) The same file; `x = open(t/f, F)`; then `std::fs::remove_file(t/f)` | `x.mode()`, `x.size()`, `bytes(x)` | In both: `0o600`, 11, `first file<LF>` | V4, V5, H1, C1 | A |
| 8 | `file(t/f, "0123456789", 0o600)`; `x = open(t/f, F)`. (a) Then the test appends `abcde` to `t/f`. (b) New: then the test cuts `t/f` to no bytes. (c) New: then the test sets the mode of `t/f` to `0o644` | (a), (b): `x.size()`, `bytes(x)`. (c): `x.mode()` | (a) 10, and `0123456789abcde`. (b) 10, and no bytes. (c) `0o600` | H4, V5, C2 | A |
| 9 | `folder(t/a)`; `file(t/f, "x", 0o600)` | `open(t/a/../f, F)`; `open(t/./f, F)`; `open(t/missing/../f, F)` | The first two are `Ok(0o600, me, 1)`. The third is `Io(NotFound)`, and its `path` is the text `t/missing/../f` unchanged: the system resolves the path, and a path made shorter by its text would have found `t/f` | O1, E1 | A |

## What is not a regular file

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | `pipe(t/p)`. Nothing has the pipe open, before or during the test | `threaded(open(t/p, F))`; then `threaded(open(t/p, R))` | Both `NotRegular(NamedPipe)`. A function that waits in the open never answers, and the watchdog ends the test | N1, O2, O6, K1 | A |
| 11 | `pipe(t/p)`; the mode of `t/p` set to `0o000`, with the guard | `threaded(open(t/p, F))` | `NotRegular(NamedPipe)`, for an ordinary user and for the user 0 | O7, K1 | A |
| 12 | (a) `folder(t/d)`. (b) New: `folder(t/d)` with the mode `0o000`, with the guard | (a) `open(t/d, F)`; `open(t/d, R)`. (b) `open(t/d, F)` | All `NotRegular(Folder)` | O6, O7, K1, K2 | A |
| 13 | Nothing | `open("/dev/null", F)`; `open("/dev/null", R)` | Both `NotRegular(Device)` | O6, K2 | A |
| 14 | `t/s` is a Unix socket, made with `std::os::unix::net::UnixListener::bind` and held until the end of the test; nothing connects to it | `open(t/s, F)`; `open(t/s, R)` | Both `NotRegular(Socket)` | O7, K1, D6 | A |

## Links

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 15 | `file(t/real, "A=1<LF>", 0o640)`; `link(t/l, t/real)`; `link(t/ll, t/l)` | `x = open(t/l, F)`; `bytes(x)`; `open(t/ll, F)`; `open(t/l, R)`; `open(t/ll, R)` | `Ok(0o640, me, 4)` and `A=1<LF>`; `Ok(0o640, me, 4)`; `NotRegular(Link)` twice | L1, L2, K1, K3 | A |
| 16 | `link(t/n, "/dev/null")`; `folder(t/d)` and `link(t/ld, t/d)`; `pipe(t/p)` and `link(t/lp, t/p)` | For each of the three links: `open(link, F)` and `open(link, R)`; the two calls on `t/lp` are `threaded` | With `F`: `NotRegular(Device)`, `NotRegular(Folder)`, `NotRegular(NamedPipe)`. With `R`: `NotRegular(Link)` for each | K1, K3, L2 | A |
| 17 | `link(t/l, t/nowhere)`, and nothing is at `t/nowhere` | `open(t/l, F)`; `open(t/l, R)` | `Io(NotFound)`; `NotRegular(Link)` | K1, O7 | A |
| 18 | `link(t/a, t/b)`; `link(t/b, t/a)`. The test asks `std::fs::metadata(t/a)`, which must fail, and keeps `raw_os_error()` of that error as `n`; it fails when there is no number | `open(t/a, F)`; `open(t/a, R)` | The first is `Err(OpenError::Io { .. })` whose source has the number `n` and not the kind `NotFound`. The second is `NotRegular(Link)` | K1, E2 | A |
| 19 | `folder(t/real)`; `file(t/real/f, "x", 0o600)`; `link(t/linked, t/real)` | `open(t/linked/f, R)`; `open(t/linked/f, F)` | Both `Ok(0o600, me, 1)` | L3 | A |

## What cannot be opened

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | Nothing is at `t/missing` | `open(t/missing, F)`; `open(t/missing, R)`; `open("", F)` | All `Io(NotFound)`; the `path` of the last is the empty path | K1, E1, E2 | A |
| 21 | `file(t/f, "x", 0o600)` | `open(t/f/x, F)` | `Io(NotADirectory)` | K1 | A |
| 22 | For each `m` of `0o000`, `0o200` and `0o044`: `file(t/f, "x", m)`, with the guard | `open(t/f, F)` | An ordinary user: `Io(PermissionDenied)`. The user 0: `Ok(m, 0, 1)` | K1, K4 | A |
| 23 | `folder(t/d)`; `file(t/d/f, "x", 0o600)`; then the mode of `t/d` set to `0o000`, with the guard | `open(t/d/f, F)` | An ordinary user: `Io(PermissionDenied)`. The user 0: `Ok(0o600, 0, 1)` | K1, K4 | A |

## A path that is given to another entry while it is opened

These two cases cannot fail for a correct function: the entries are never changed, only the name moves, and a rename is one step. What they catch is a matter of number (specification, section 7).

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 24 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x` | The reader of the swap | Every answer is one of two: `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. No error, and no `Ok` with the mode of one file and the size or the bytes of the other | V4, C1, O3 | A |
| 25 | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; the swap between `one` = `t/q` and `other` = `t/x` | The reader of the swap | Every answer is one of two: `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or `NotRegular(NamedPipe)` with the path `t/p`. The reader ends: a call that waited in the open of the pipe would never return, and the watchdog ends the test | N1, O2, O6, V4 | A |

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
| 30 | The diff | Read `open_regular` and `look` | `open_regular` is the open and then `look`. `look` asks `file.metadata()` once and nothing else, and uses its path only in an error. The only question about a path is the one of O7, after an open that failed, and nothing of its answer reaches an `OpenedFile`. Nothing is asked before the open | O3, O4, O7, O8, V4, R3, R4, R5 | R |
| 31 | The diff | Read how the file is opened | `OpenOptions::new().read(true)` and no other setting of `OpenOptions`: no write, create, truncate or append. `custom_flags` gets `sys::open_flags`, with `true` exactly for `LastLink::Refuse` | O2, O9, L2 | R |
| 32 | The diff | Read every path through the two functions | No byte is read outside the tests. Every error path drops the handle. Nothing keeps a handle alive: no `mem::forget`, no `ManuallyDrop`, no raw descriptor. `into_file` returns the stored file and does nothing else; the three other methods return stored numbers | O6, O9, H1, H3, V5 | R |
| 33 | The diff | Read how a kind is found | Each type of the system gets the kind of K2, both device types give `Device`, and what none of the questions names is `Other`. With `Follow` the question of O7 follows links, so `Link` cannot be its answer | K2, K3 | R |
| 34 | The diff | Search for what could change the handle | Nothing clears the property of O2 (a): no foreign call and no `fcntl` anywhere in the diff | H2, W2 | R |
| 35 | The diff | `git diff main...HEAD --stat`, and a search of the added lines | Only the files of W1. No added line holds `unsafe`, `allow(unsafe_code)` or `cfg(` | W1, W2 | R |
| 36 | The diff | Read the documentation comments | Every new public item has one with the meaning of sections 4 and 5. That of `open_regular` says that the call never waits for another process, that it takes the time of the file system, and that an entry that is not a regular file is opened for a moment and closed | W5 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 37 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W4 | C |
| 38 | The same. The target of the other system is `x86_64-unknown-linux-gnu` on a Mac and `aarch64-apple-darwin` on a Linux machine | `cargo clippy --workspace --all-targets --locked --target <the target of the other system> -- -D warnings`, by the three roles and with the one exception that case 83 of 014 names | It exits with 0 | W4 | C |
| 39 | The same | `cargo test -p pero-acceptance --test platform_open`, 20 times in a row | Every run passes. A failure of case 24 or 25 is reported with its message, which shows the answer that was not allowed or that the reader did not end | Section 7 | C |
| 40 | The same | `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members`; then `cargo test -p pero-acceptance --test platform --test platform_group_members` | The diff prints nothing. Both targets pass | W1, W3 | C |
| 41 | The same | `cargo build --workspace --locked 2>&1 \| grep -c "unused"` | It prints 0. The printed number decides, not the exit code of `grep` | W4 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 42 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. It is the first run of the target `platform_open` on Linux; a failure is a finding against the row of section 14 of the specification that the failing case is named in | Section 14 | I |

## Part 2: the cases of 136-config-open

The conventions are those of the frozen targets `config_secrets` and `config_sources`, whose helpers the new target `config_open` writes again for itself: `keyed(x, more)`, `EF(x)`, `secrets(x, bytes)`, `mode(x, m)`, `names(x)`, `fetch(x, [..])`, `Read(x, kind)`, `NotAFile(x)`, `OpenToOthers(x, m)` as in the test cases of 132, and `scan`, `file_at` and `read` as in those of 134. `me`, `threaded` and the swap are as in part 1; in a swap of part 2 the name that moves is the link that the case names, and the reader makes the call that the case names.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 101 | The space file of `prod` has `secrets_file = "/bin/sh"`. The test asks `std::fs::metadata("/bin/sh")` and fails unless it names a regular file whose `uid()` is 0 and whose mode `m` (`& 0o7777`) has a bit of `0o077` | `names(prod)`; `fetch(prod, [A])`; `fetch(prod, [])` | An ordinary user: the first two are `SecretsError::ForeignOwner` with the space `prod`, the file `/bin/sh`, `owner` 0 and `daemon` `me`. The user 0: the first two are `OpenToOthers(prod, m)`. For both: the third is an empty map, because nothing is read for no names (132 P4, step 1) | CS1, CD3, CD4 | A |
| 102 | `keyed(prod, "")`; `EF(prod)` is a symbolic link to `/bin/sh`, checked as in 101 | `names(prod)` | As the first answer of 101, with the file `EF(prod)` | CS1, CS2 | A |
| 103 | The value `SecretsError::ForeignOwner` with the space `prod`, the file `/etc/pero/secrets/prod.env`, `owner` 0 and `daemon` 501, built by the test; and the same with a file text that holds a line feed | `to_string()`; `source()` | `the secrets file /etc/pero/secrets/prod.env of the space prod belongs to the user with the id 0, not to the user with the id 501 that the daemon runs as`, and no source. In the second the line feed is written as U+FFFD, as in every message of `SecretsError` | CS7 | A |
| 104 | `keyed(prod, "")`; `secrets(prod, "A=made-up-1<LF>")`; `mode(prod, 0o044)`, with the guard | `names(prod)`; `fetch(prod, [A])` | An ordinary user: both `Read(prod, PermissionDenied)`. The user 0: both `OpenToOthers(prod, 0o044)` | CS1, CD6 | A |
| 105 | `keyed(prod, "")`; the files `t/good.env` (`A=made-up-good<LF>`, mode `0o600`) and `t/wide.env` (`A=made-up-wide<LF>`, mode `0o644`); the swap of the link `EF(prod)` between `one` = `t/wide.env` and `other` = `t/good.env`; one provider for the whole case | The reader calls `fetch(prod, [A])` | Every answer is one of two: `A` = `made-up-good`, or `OpenToOthers(prod, 0o644)`. The value `made-up-wide` is never given, and there is no other error. This is the second probe of 132, code review 1, finding 3 | CS1, CS2, CS4 | A |
| 106 | The same `t/good.env`; `pipe(t/q)`; the swap of the link `EF(prod)` between `one` = `t/q` and `other` = `t/good.env` | The reader calls `names(prod)` | Every answer is one of two: the name `A`, or `NotAFile(prod)`. The reader ends. This is the first probe of the same finding | CS1, CS5 | A |
| 107 | A space with `pero/a.yaml`, which is a symbolic link to `t/small` (the bytes `small`); `scan`; the `WorkflowFile` of `a.yaml` is kept; `pipe(t/q)`; then the swap of the link `pero/a.yaml` between `one` = `t/q` and `other` = `t/small` | The reader calls `read(100)` of the kept value | Every answer is one of two: the bytes `small`, or `WorkflowFileError::NotAFile` with the path of `a.yaml`. The reader ends | CW1, CW3 | A |
| 108 | `crates/pero-config/Cargo.toml`, read with `toml` | Look at the tables | The keys of `dependencies` are exactly `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror` and `toml`, each with `workspace = true` and nothing else. The keys of `dev-dependencies` are exactly `tempfile` | CD1 | A |
| 109 | In `src/secrets.rs` and `src/sources.rs` | The unit tests of the two files that stage a kind, a mode or a size | They pass with their expected values unchanged | CS1, CW1 | U |
| 110 | The diff | Read how a secrets file is read | One call of `pero_platform::open_regular` with `LastLink::Follow`; then the owner and the mode, both from the `OpenedFile`; then one read of at most `MAX_FILE_BYTES + 1` bytes from its file. The path is given to nothing else: no `std::fs::metadata`, no `File::open`. Nothing is written, created, removed or locked. Nothing reads the environment, the current directory or the time; the effective user id is read once in a read of a file. This row replaces case 72 of 132 | CS1, CS4, CS6 | R |
| 111 | The diff | Read `WorkflowFile::read` | The three steps of CW1 in their order: the call of `open_regular` with `LastLink::Follow`, the size from the `OpenedFile`, and a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. The path is given to nothing else. Nothing is allocated from the size that the file claims without the bound. This row replaces case 69 of 134 | CW1, CW2 | R |
| 112 | The diff | Read the documentation comments that CS8 and CW3 name | They say what the specification says now: “no byte of it was read” in the place of “not opened”; one case of a wait without an end for `WorkflowFile::read`; the sentence about who may write the folder of a secrets file is still there | CS8, CW3 | R |
| 113 | The diff | `git diff main...HEAD -- tests/acceptance/tests/config_secrets tests/acceptance/tests/config_sources` | Only the lines of the table of section 10.6, with the words given there, and the lines next to them that the new words moved. No assertion, no expected value and no helper changed | CD7 | R |
| 114 | The task worktree, built | `cargo tree -p pero-config -e normal --depth 1`; `git diff main -- Cargo.lock` | Six lines below the crate: `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror`, `toml`. The lock file gained the one line `"pero-platform",` in the list of the package `pero-config` and no `[[package]]` entry. This row replaces case 69 of 132, case 50 of 133 and case 65 of 134 | CD1 | C |
| 115 | The same | `scripts/check.sh`; then `cargo test -p pero-acceptance --test config_open`, 20 times in a row; then `cargo test -p pero-acceptance --test config_secrets --test config_sources` | All exit with 0 | CD7 | C |
| 116 | The same | A search of every file below `crates/pero-config/src` for `unsafe_code`, `target_os` and `libc` | No hit: the crate still names no system and no number of one (132 W5) | CD1 | C |

## What only one system can check

Nothing. Every case runs on both systems and expects the same of both (T4). What differs is who runs the tests: the cases 22, 23, 101, 102 and 104 name what the user 0 gets.

## Coverage

| Statement | Cases |
| --- | --- |
| Section 4, the interface | 1, 2 |
| O1 | 9 |
| O2 | 10, 25, 29, 31 |
| O3, O4, O8 | 24, 30 |
| O5 | 3 |
| O6 | 10, 12, 13, 25, 28, 32 |
| O7 | 11, 12, 14, 17, 30 |
| O9 | 31, 32 |
| K1 | 10 to 23 |
| K2 | 12, 13, 33 |
| K3 | 15, 16, 33 |
| K4 | 22, 23 |
| K5 | Stated as a limit; no case |
| L1 | 6, 15 |
| L2 | 15, 16, 31 |
| L3 | 19 |
| V1, V2, V3 | 3, 4, 5, 6 |
| V4 | 6, 7, 24, 25, 27, 28, 30 |
| V5 | 7, 8, 32 |
| H1 | 3, 5, 7, 32 |
| H2 | 34 |
| H3 | 32 |
| H4 | 8 |
| N1 | 10, 25 |
| N2 | 24, 25 (two threads at once); reading for the rest |
| N3 | 36 |
| E1, E2 | 9, 18, 20 |
| E3 | 2 |
| E4 | 30 |
| W1, W2, W3 | 26, 35, 40 |
| W4 | 37, 38, 41 |
| W5 | 36 |
| C1, C2 | 7, 8, 24 |
| R1 to R5 | 26, 29, 30 |
| Section 14 | 42 |
| CS1 | 101, 102, 104, 105, 106, 109, 110 |
| CS2 | 102, 105; the frozen case 25 of 132 for the mode of what a link leads to |
| CS3 | 101 |
| CS4, CS6 | 110 |
| CS5 | 106 |
| CS7 | 103 |
| CS8, CW3 | 112 |
| CW1, CW2 | 107, 109, 111 |
| CD1 | 108, 114, 116 |
| CD3 | 101, 102 |
| CD4 | 101 for the owner before the mode; the frozen cases 23 (a) and 30 of 132 for the kind before the owner and before the mode |
| CD5 | 111 |
| CD6 | 104 |
| CD7 | 113, 115 |
| CD8, CD9 | Nothing is built; no case |

## Count

Part 1, this task: 42 cases: 26 of kind A (1 to 26), 3 of kind U (27 to 29), 7 of kind R (30 to 36), 5 of kind C (37 to 41), 1 of kind I (42).

Part 2, the proposed task 136: 16 cases: 8 of kind A (101 to 108), 1 of kind U (109), 4 of kind R (110 to 113), 3 of kind C (114 to 116).
