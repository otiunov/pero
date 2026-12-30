# 136-config-open: test cases

Design iteration 1. The statement numbers refer to `spec.md`: X, S, Y, G and W are statements of its section 5, T of its section 6, D is a decision of its section 3, M a row of its section 2, and “132 F2” is a statement of another task.

Kinds, as 134 and 135 use them:

- **A**: acceptance test, written before development from the specification alone. Frozen. In the new target `tests/acceptance/tests/config_open/`, with a `main.rs` that lists its modules. The tests call `pero-config` in process, on temporary folders that they make themselves, without a clock, without a runtime and without the network. None starts `pero`; of the harness of 020 they use one function, `wait_for`.
- **U**: unit test next to the code, written by the developer. It runs on both systems.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch. No automated test.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **I**: integration: what must hold on the pull request check.

The numbers have gaps on purpose: 1 to 15 are the fixed cases of kind A, 30 to 38 the swap cases, 40 to 46 unit tests, 50 to 55 readings, 60 to 65 commands, and 70 the pull request check.

What was run: the probe of this design ran the reads of the specification, as a program of its own and not as these tests, on 62 fixed paths and under every swap that the cases 30 to 38 stage, on Linux (ext4, tmpfs, overlayfs) and on macOS, as an ordinary user (specification, section 2; `notes.md`). The cases themselves were not written out as tests. So an expected value below follows from the statements and from the probe, and step 2a is the first time that the cases meet a compiler. Nothing ran as the user 0.

No value in a test is a real secret: every one is plainly made up, such as `made-up-one`.

## Rules for every acceptance test

Section 6 of the specification, T1 to T7, binds every case of kind A. In short:

- A test works in a new temporary folder. Outside it, it names `/bin/sh` and `/dev/null`: it gives them to the functions under test, and it asks `std` for the owner, the mode and the bytes of `/bin/sh` to know what to expect. On Linux the support of the swap cases reads two texts of the system about itself, once in a run, for one line of its output (T1).
- No test sleeps, reads the time or asserts how long something took. A call whose path names or may name a named pipe runs on a thread that is never joined, and the test waits with `pero_acceptance::wait_for`, whose watchdog only ends a failing test (T1, T2).
- The only process that a test starts is `mkfifo`. A named pipe is opened by a test in two cases only, 8 and 15, by threads that wait for a reader and by the control at the end of the case.
- Both systems run every case, and no case expects different answers of them. The number of rounds of a swap case is the one thing that depends on the system. The acceptance crate has no `cfg(target_os)` and no `unsafe` (T3).
- A swap case that fails names an answer. **Such a failure is never flaky and is never run again** (T4).
- A case that depends on who runs it gives its verdict for an ordinary user. As the user id 0 it says on standard error what it did not check, and then checks what its row names for that user (T7).
- No test reads or changes the environment or the current directory of its process.

## Conventions

They are the helpers of the support module of the target `config_open`. Test targets share no code: what is the same as in `config_secrets`, `config_sources` and `platform_open` is a copy.

**Folders and entries.**

- `t` is the path of a new `tempfile::tempdir()`, as a text, used as it is and not made canonical: on macOS it leads through a link, so every read there walks at least one link. `c` is `std::fs::canonicalize(t)`, as a text, asked once when the folder is new and nothing moves: a text without a link. A case uses `t` unless it says `c`. Every case, and every part of a case that says “new”, has a `t` of its own.
- `dir(p)` creates the folder `p` with the folders above it. `file(p, bytes, m)` creates the file `p` with these bytes and the folders above it, sets its mode to `m` with `std::fs::set_permissions`, reads the mode back and fails when it is not `m`. `link(p, text)` is `std::os::unix::fs::symlink(text, p)`, with the folders above `p` created; the text is used exactly as the case writes it, so `r1` stays a relative text. `hard(p, entry)` is `std::fs::hard_link(entry, p)`. `pipe(p)` runs the command `mkfifo` with `p` through `std::process::Command`, checks that it succeeded and sets the mode `0o600`.
- `put(p, text)` replaces what is at `p` by a symbolic link in one step: `link(p.next, text)` and then `std::fs::rename(p.next, p)`.
- **The tree** of a `t` is the list of every entry below it, each with its path, its kind, its mode, and for a link its text. “The tree is unchanged” compares two such lists.
- “With the guard”: a mode that takes a permission away is given back by a guard, also when the test fails; the result is kept, the mode given back, and only then is the result checked.

**The secrets read.**

- A *case folder* is a `t` with the file `<t>/pero.toml`, whose text is empty, and the empty folder `<t>/spaces`. The secrets files of the cases lie below `<t>/k`, which is outside the spaces root.
- `named(x, p)` writes the file `<t>/spaces.d/x.toml` with the one line `secrets_file = '<p>'`, the path in single quotes, and creates `<t>/spaces.d` first when it is not there. Every space of a case is made this way before the provider is built.
- `provider()` stands for `EnvFileSecrets::new(&s)`, where `s` is `Spaces::load(&c)` and `c` is `Config::load(Some("<t>/pero.toml"), &Environment::new(ROOTS))`, both of which must succeed. `ROOTS` is the four pairs `PERO_DAEMON_SPACES_ROOT=<t>/spaces`, `PERO_DAEMON_APPS_ROOT=/x/apps`, `PERO_DAEMON_DATA_ROOT=/x/data` and `PERO_DAEMON_SOCKET=/x/pero.sock`; nothing looks at the three paths below `/x`.
- `names(x)` stands for `ready(provider().names(&SpaceName::new("x").unwrap()))` and `fetch(x, [N, …])` for `ready(provider().fetch(…))` with the names built by `SecretName::new`. Each builds a new provider, unless a case says “one provider”. `ready(future)` polls the future once, with a context made of `std::task::Waker::noop()`, and returns its output; it fails the test when the future is pending. There is no runtime, and every call of the provider in every case goes through `ready`, so every case checks S7.
- The texts of the secrets files: `ONE` is `A=made-up-one<LF>`, `TWO` is `A=made-up-two<LF>`, `GOOD` is `A=made-up-good<LF>` and `WIDE` is `A=made-up-wide<LF>`, where `<LF>` is a line feed. “Gives `v`” means that `fetch(x, [A])` is `Ok`, that its one key is `A`, and that `expose()` of the value is `v`. “The name `A`” means that `names(x)` is `Ok` and holds exactly `A`.
- Errors. `Read(x, p, K)` stands for `SecretsError::Read` with the space `x`, the file `p` and a source whose `kind()` is `std::io::ErrorKind::K`; the text of such a source is never compared. `ReadText(x, p, text)` is the same variant with a source whose kind is `Other` and whose `to_string()` is exactly the text. `NotAFile(x, p)`, `OpenToOthers(x, p, m)` and `ForeignOwner(x, p, o, d)` are the variants with the space, the file, and the mode or the two user ids. `p` is always the path that the space file names, as a text, and never a path without links.
- `TOO_MANY` is the text `more than 40 symbolic links on the path`.

**The read of a workflow file.**

- `scan(f)` stands for `scan_space(f)`, which must return `Ok`. `kept(s, p)` is a clone of the `WorkflowFile` of the scan `s` whose `path()` is the text `p`; the test fails when there is none. A source of a case is the folder `src`, so the workflow files of the space folder `f` lie in `<f>/src/pero`.
- `WRead(p, K)` stands for `WorkflowFileError::Read` with the path `p` and a source of the kind `K`; `WReadText(p, text)` for one with the kind `Other` and exactly that text; `WNotAFile(p)` and `WTooLarge(p, n)` for the variants with the path, and the limit `n`.

**Errors, users, threads.**

- A test names the variant it expects and treats every other result as a failure with a wildcard arm; it never matches an error enum of the crate exhaustively.
- `me` is `pero_platform::current_uid()`. “An ordinary user” is every `me` but 0.
- `as_user_0(N, what)`: when `me` is 0, the case writes the line `config_open: case N, run as the user id 0, did not check: <what>` directly to `std::io::stderr()`, with `writeln!` and not with `eprintln!`, whose output the test runner holds back for a passing test. Then the case goes on and checks what its row names for the user 0. For an ordinary user nothing is written.
- `threaded(call)`: the call runs on a new thread, which sends the result through a `std::sync::mpsc` channel; the test polls the channel with `wait_for`, one `try_recv` a poll. The thread is never joined. A channel that closes without a result fails the test at once.

**A writer on a pipe** (the cases 8 and 15). The case has two named pipes of the same age in one folder: the *tested* pipe, which the read under test is given, and the *witness*, which it is never given.

1. For each pipe a thread, never joined: it sets its flag `started`, calls `std::fs::OpenOptions::new().write(true).open(pipe)`, which waits until something opens the pipe for reading, sets its flag `through` when the call returns, and drops the handle. The test goes on when both `started` flags are set; it waits for that with `std::thread::yield_now`.
2. `threaded`: one thread makes the 2 000 calls of the case on the tested pipe and then 2 000 calls on a regular file, and sends the first answer that is not the expected one, with the number of the call, or that all were as expected. An answer that is not expected fails the case.
3. Then the test reads the flag `through` of the tested pipe.
   - It is not set: the read did not open the pipe. Go to 4.
   - It is set: something opened the tested pipe. The test waits with `wait_for` for the flag `through` of the witness. When it is set, another program opens the new entries of the folder, and the case cannot tell: it writes the line `config_open: case N did not run: another program opened the witness pipe, so an open of the tested pipe proves nothing` directly to `std::io::stderr()`, and ends as passed. When the watchdog ends the wait, the case has failed, and the text of the wait says so: `the writer of the witness pipe to come through; if it never does, the read under test opened the named pipe, and nothing else did`.
4. *The control.* The test calls `pero_platform::open_regular(pipe, LastLink::Follow)` for both pipes, each of which must be `NotRegular` with `EntryKind::NamedPipe`, again and again, one call for each pipe in every poll of a `wait_for`, until both `through` flags are set. This shows that both writers were waiting and that an open lets a writer through, so step 3 could have seen one; and it ends the two threads. When the watchdog ends this wait, the case fails as one that could not run.

A read that opens the pipe is caught by number and not for certain: its writer must have been waiting during one of the 2 000 calls and must have set its flag before step 3. The probe saw it in 24 of 24 runs (M22). A correct read cannot fail the case.

**The swap** (the cases 30 to 38). A swap case is rounds of one kind, one after the other: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says. Each round has a `t`, entries, threads and a wait of its own, and the first round that fails fails the case.

- *The name* is the entry that is replaced; the case says which it is and what its *first* and its *second* entry are. At the start of a round the name is the first entry, brought there as the swapper brings it.
- *A move* puts the other entry under the name: the swapper makes it under the spare name `<name>.next`, by `link` or, where the case says “by hard links”, by `hard`, and then calls `std::fs::rename(<name>.next, <name>)`. After each rename it adds 1 to a counter, the moves. The moves take the second entry and the first in turn. A rename puts the new entry in the place of the old one in one step, so the name is at every moment one of the two.
- *A move of the cases 32 and 37* has two steps more, and the swapper of these cases is *paced*; the cases say how.
- The swapper is a thread that makes moves until a flag tells it to stop. When a step fails, it ends and keeps the error with the step.
- The reader is a thread that makes the call of the case again and again, with one provider or one kept `WorkflowFile` for the whole round. It decides for every answer at once whether it is the first or the second allowed answer of the case. It counts the calls that have returned and each allowed answer, in numbers that the test and the swapper can read at any time.
- The reader ends at the first of these: (1) an answer is not allowed, and it keeps that answer as a text, written with `{:?}`, with the number of the call; (2) the swapper has ended; (3) it has made at least the *floor of calls*, the moves are at least the *floor of moves*, and it has seen each of the two allowed answers at least once. Then it sends what it kept through a channel. The floors are in the table of the cases.
- The test waits for the reader with `wait_for`, then sets the flag and joins the swapper. A guard sets the flag also when the test fails. The reader is never joined.
- The case fails when the reader reports an answer that is not allowed, and when the swapper ended with an error or before the reader. It fails by the watchdog when the reader does not end, which has two reasons: a call that never returns, and a reader that never sees one of the two answers, which means that the swap was not seen. Whenever the case fails, a guard of the test writes the numbers of the reader at that moment to standard error: the calls, the moves and the count of each allowed answer; when one of the two counts is 0, it adds that the swap was not seen.
- When the case ends, by passing or by a round that fails, it writes one line directly to `std::io::stderr()`, with one write: `config_open: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times <first answer>, K times <second answer>`, with the sums over the rounds that passed.
- On Linux the first round of a run of the target writes one line more before it starts, `config_open: the system: kernel …; processors …; the folder of a round …; its mount …`, from `/proc/sys/kernel/osrelease`, `std::thread::available_parallelism()` and the line of `/proc/self/mountinfo` whose mount point is the longest one that the folder lies below, with its file system type and its source. What cannot be read is written as its error, and no verdict depends on the line. It is the line that tells whether a run was on ext4 (T6).
- Nothing in the swap sleeps or reads the time, and no case asserts how long a round takes.

## The owner and the mode

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | `SecretsError::ForeignOwner` built by the test with the space `prod`, the file `/etc/pero/secrets/prod.env`, the owner 0 and the daemon 501; a second one with the file `/e/a<LF>b.env`. A check with a generic function that `SecretsError` is `std::error::Error + Send + Sync + 'static` | `to_string()` and `source()` of each; the field `file` of the second | `the secrets file /etc/pero/secrets/prod.env of the space prod belongs to the user with the id 0, not to the user with the id 501 that the daemon runs as`. `source()` is `None`. The message of the second has `/e/a�b.env`, where `�` is U+FFFD, and its field still holds the line feed. The fields are a `SpaceName`, a `String` and two `u32`, which the test shows by building the value | Section 4, S5 | A |
| 2 | A case folder; `named(prod, "/bin/sh")`. The test asks `std::fs::metadata("/bin/sh")`, which follows links, and fails unless it names a regular file with a permission for others; `o` is its `uid()` and `m` its mode `& 0o7777` | When `me` equals `o`: `as_user_0(2, "the owner check: the user of the tests owns /bin/sh")`. Then `names(prod)`, `fetch(prod, [A])` and `fetch(prod, [])` | An ordinary user: the first two are `ForeignOwner(prod, "/bin/sh", o, me)`, although the user can read the file, and before its mode is looked at; the third gives an empty map (132 P4). When `me` equals `o`: the first two are `OpenToOthers(prod, "/bin/sh", m)` | S1, S2, D8, D9, T7 | A |
| 3 | (a) A case folder; `file(<t>/k/prod.env, ONE, 0o600)`; `named(prod, <t>/k/prod.env)`. (b) New: `link(<t>/k/prod.env, "/bin/sh")`; `named(prod, <t>/k/prod.env)`; `o` and `m` as in case 2 | (a) `names(prod)`; `fetch(prod, [A])`. (b) `as_user_0` as in case 2; `names(prod)`; the chain of the error, built from `Display` and `source()` with `: ` between the texts | (a) The name `A`; gives `made-up-one`: a file that the user of the tests made passes the owner check. (b) An ordinary user: `ForeignOwner(prod, <t>/k/prod.env, o, me)`: the owner is that of what the link leads to, and the file is the path of the link. The chain is the one text `the secrets file <t>/k/prod.env of the space prod belongs to the user with the id <o>, not to the user with the id <me> that the daemon runs as`. When `me` equals `o`: `OpenToOthers(prod, <t>/k/prod.env, m)` | S1, S3, S5, D8 | A |
| 4 | A case folder; `file(<t>/k/prod.env, ONE, 0o600)`; `named(prod, <t>/k/prod.env)`; one provider for the whole case. For each `m` of `0o044`, `0o004`, `0o040` and `0o066`: the mode of the file set to `m`, with the guard. At the end the mode `0o600` | For each mode the test first calls `std::fs::read` of the file itself; when that succeeds for the first mode, the user is not stopped by a mode: `as_user_0(4, "a secrets file that its owner may not read")`. Then `names(prod)` and `fetch(prod, [A])`. At the end `names(prod)` | A user who is stopped: both are `Read(prod, <t>/k/prod.env, PermissionDenied)` for each mode, although each mode gives a permission to the group or to others: no handle can be had, so no mode is taken (D11). A user who is not stopped: both are `OpenToOthers(prod, <t>/k/prod.env, m)`. At the end the name `A`: the same provider answers again | S1, D11, A5, T7 | A |

## The secrets read through links, nothing moved

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 5 | A case folder; `file(<t>/k/r1/prod.env, ONE, 0o600)`. Eight spaces, each with its links: `rel`: `link(<t>/k/cur, "r1")`, names `<t>/k/cur/prod.env`. `abs`: `link(<t>/k/abs, "<t>/k/r1")`, names `<t>/k/abs/prod.env`. `chain`: `link(<t>/k/one, "two")` and `link(<t>/k/two, "r1")`, names `<t>/k/one/prod.env`. `last`: `link(<t>/k/last.env, "r1/prod.env")`, names `<t>/k/last.env`. `dots`: `link(<t>/k/up, "r1/../r1")`, names `<t>/k/up/prod.env`. `back`: `link(<t>/k/r1/back, "..")`, names `<t>/k/r1/back/r1/prod.env`. `marks`: names `<t>/k//cur/./prod.env`. `slash`: `link(<t>/k/slash, "r1/")`, names `<t>/k/slash/prod.env` | The tree; for each space `names(x)` and `fetch(x, [A])`; the tree again. Then the mode of `<t>/k/r1/prod.env` set to `0o640`, and for each space `names(x)` | For each space the name `A`, and it gives `made-up-one`. The tree is unchanged. With the mode `0o640`, each space answers `OpenToOthers(x, p, 0o640)`, where `p` is the path that its own space file names: the mode is that of the one file behind the links, and the file of the error is the text as given | X1, X2, X3, X4, X10, X11, S3, G2, D12 | A |
| 6 | A case folder; `file(<t>/k/r1/prod.env, ONE, 0o600)`; `dir(<t>/k/r1/sub)`. Seven spaces: `mark` names `<t>/k/r1/prod.env/`, with the `/` at its end. `text`: `link(<t>/k/slash.env, "r1/prod.env/")`, names `<t>/k/slash.env`. `through`: `link(<t>/k/f, "r1/prod.env")`, names `<t>/k/f/x.env`. `folder`: `link(<t>/k/dir.env, "r1/sub")`, names `<t>/k/dir.env`. `gone`: `link(<t>/k/gone, "nowhere")`, names `<t>/k/gone/prod.env`. `device`: `link(<t>/k/d1, "d2")` and `link(<t>/k/d2, "/dev/null")`, names `<t>/k/d1`. `closed`: `file(<t>/k/shut/prod.env, ONE, 0o600)`, `link(<t>/k/c, "shut")`, names `<t>/k/c/prod.env`; then the mode of `<t>/k/shut` set to `0o000`, with the guard | For `closed` the test first tries to list `<t>/k/shut` itself; when that succeeds, `as_user_0(6, "a folder on the path that may not be searched")`. For each space `names(x)` and `fetch(x, [A])` | With `p` the path that the space file names: `mark`, `text` and `through` are `Read(x, p, NotADirectory)`. `folder` and `device` are `NotAFile(x, p)`. `gone` is `Read(x, p, NotFound)`. `closed` is `Read(x, p, PermissionDenied)` for a user who is stopped, and the name `A` for one who is not | X3, X4, X6, S1, G2 | A |
| 7 | Each part new, in `c`, with `file(<c>/k/prod.env, ONE, 0o600)`. (a) Forty links: `link(<c>/k/l1, "l2")`, and so on to `link(<c>/k/l39, "l40")`, and `link(<c>/k/l40, "prod.env")`; `named(prod, <c>/k/l1)`. (b) Forty-one: the same with one link more, so that `l41` leads to `prod.env`. (c) `link(<c>/k/a.env, "b.env")` and `link(<c>/k/b.env, "a.env")`; `named(prod, <c>/k/a.env)`. (d) `link(<c>/k/d, ".")`; `named(prod, p)`, where `p` is `<c>/k/` followed by forty times `d/` and `prod.env`. (e) The same with forty-one times `d/` | `names(prod)` and `fetch(prod, [A])` in each part; in (b) the chain of the error | (a) and (d): the name `A`; gives `made-up-one`. Forty links are read on both systems, also where the system itself refuses the path. (b), (c) and (e): `ReadText(prod, p, TOO_MANY)` with `p` the path that the space file names. The chain of (b) is `cannot read the secrets file <c>/k/l1 of the space prod: more than 40 symbolic links on the path`. The links are counted over the whole path, also when one link is met forty times | X9, D6, G2, T5 | A |
| 8 | A case folder; `pipe(<t>/k/prod.env)`, the tested pipe; `pipe(<t>/k/witness)`; `file(<t>/k/good.env, ONE, 0o600)`; `named(prod, <t>/k/prod.env)` and `named(good, <t>/k/good.env)`; one provider | “A writer on a pipe”, with the calls `fetch(prod, [A])`, 2 000 times, and then `fetch(good, [A])`, 2 000 times | Every call on the pipe is `NotAFile(prod, <t>/k/prod.env)`, and every call on the file gives `made-up-one`. The writer of the tested pipe did not come through before the control: the read did not open the pipe | X6, S1, D3, T5, 132 F2 | A |
| 9 | A case folder; `file(<t>/k/r1/prod.env, ONE, 0o600)`; `file(<t>/k/r2/prod.env, TWO, 0o600)`; `link(<t>/k/cur, "r1")`; `named(prod, <t>/k/cur/prod.env)`; one provider for the whole case | In this order, with `fetch(prod, [A])` after each step: (1) nothing; (2) `put(<t>/k/cur, "r2")`; (3) `std::fs::rename(<t>/k/r1, <t>/k/away)`; (4) `std::fs::remove_file(<t>/k/cur)`; (5) `link(<t>/k/cur, "r2")` | (1) gives `made-up-one`. (2) and (3) give `made-up-two`: the link was moved, and the folder that it left is gone. (4) is `Read(prod, <t>/k/cur/prod.env, NotFound)`: a link that is removed is gone, and the read says so. (5) gives `made-up-two`: the same provider answers again | G3, G4, G6, X8, S3 | A |

## The read of a workflow file through links, nothing moved

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | `file(<t>/real/space/src/pero/a.yaml, "one", 0o644)`; `link(<t>/cur, "real")`; `file(<t>/files/b, "bee", 0o644)`; `link(<t>/real/space/src/pero/b.yaml, "<t>/files/b")`; `link(<t>/files/c1, "c2")`, `link(<t>/files/c2, "b")` and `link(<t>/real/space/src/pero/c.yaml, "../../../../files/c1")`. `s = scan(<t>/cur/space)`; with `P` the text `<t>/cur/space/src/pero`: `a = kept(s, P/a.yaml)`, `b = kept(s, P/b.yaml)`, `c = kept(s, P/c.yaml)` | The tree; `a.read(100)`, `b.read(100)`, `c.read(100)`, `a.read(2)`; the tree again | `one`, `bee`, `bee`, and `WTooLarge(P/a.yaml, 2)`. The path of each value and of the error is the text through the link `cur`, as the scan gave it: nothing of the walk shows. The tree is unchanged | Y1, Y3, X3, X10, D12, G2 | A |
| 11 | `file(<t>/r1/space/src/pero/a.yaml, "one", 0o644)`; `file(<t>/r2/space/src/pero/a.yaml, "two", 0o644)`; `link(<t>/cur, "r1")`; `s = scan(<t>/cur/space)`; `a = kept(s, <t>/cur/space/src/pero/a.yaml)`; the scan is dropped | In this order, with `a.read(100)` after each step: (1) nothing; (2) `put(<t>/cur, "r2")`; (3) `std::fs::rename(<t>/r1, <t>/away)`; (4) `std::fs::remove_file(<t>/cur)`; (5) `link(<t>/cur, "r2")` | (1) `one`. (2) and (3) `two`: the kept value walks its text anew at every call. (4) `WRead(<t>/cur/space/src/pero/a.yaml, NotFound)`. (5) `two` | Y3, G3, G4, G6, X8 | A |
| 12 | In `c`. `S` is `<c>/space`. `file(S/src/pero/N.yaml, "old", 0o644)` for each `N` of `a`, `b`, `c`, `d`, `e` and `f`; `s = scan(S)`, and the six values are kept. Then each of the six files is removed and replaced: `a.yaml`: `file(<c>/files/a, "new", 0o644)`, `link(<c>/files/a40, "a")`, `link(<c>/files/a39, "a40")` and so on to `link(<c>/files/a2, "a3")`, and `link(S/src/pero/a.yaml, "<c>/files/a2")`: forty links. `b.yaml`: the same with `b` and one link more, forty-one. `c.yaml`: `link(S/src/pero/c.yaml, "c.yaml")`. `d.yaml`: `dir(<c>/files/d)` and `link(S/src/pero/d.yaml, "<c>/files/d")`. `e.yaml`: `link(S/src/pero/e.yaml, "<c>/files/nowhere")`. `f.yaml`: `pipe(<c>/files/p)` and `link(S/src/pero/f.yaml, "<c>/files/p")` | `read(100)` of each kept value; that of `f` is `threaded` | `a`: `new`. `b` and `c`: `WReadText(S/src/pero/N.yaml, TOO_MANY)`. `d`: `WNotAFile`. `e`: `WRead(…, NotFound)`. `f`: `WNotAFile`, and the call returns: nothing waits for a writer | X6, X9, Y1, D6, G2, T5 | A |
| 13 | In `c`. `dir(<c>/x)`; `file(<c>/space/src/pero/a.yaml, "one", 0o644)`; `file(<c>/space/space/src/pero/a.yaml, "inner", 0o644)`. `s = scan(<c>/x/../space)` and `a = kept(s, <c>/x/../space/src/pero/a.yaml)`. `s2 = scan(<c>/./space)` and `a2 = kept(s2, <c>/./space/src/pero/a.yaml)` | (1) `a.read(100)` and `a2.read(100)`. (2) `<c>/x` is removed and `file(<c>/x, "x", 0o644)` made; `a.read(100)`. (3) `<c>/x` is removed and `link(<c>/x, "space/src")` made; `a.read(100)` | (1) `one`, twice: a `..` and a `.` in the text of a path are walked. (2) `WRead(<c>/x/../space/src/pero/a.yaml, NotADirectory)`: the part in front of a `..` must be a folder, as the system has it. (3) `inner`: the `..` is the folder above what the link leads to, `<c>/space`, and not the folder above the link | X1, X4, G2 | A |
| 14 | `link(<t>/space/src/pero/sh.yaml, "/bin/sh")`; `file(<t>/space/src/pero/open.yaml, "wide", 0o666)`; `s = scan(<t>/space)`; both values kept. `b` is `std::fs::read("/bin/sh")`, which must succeed and have more than 10 bytes | `read(10)` and `read(usize::MAX)` of `sh.yaml`; `read(100)` of `open.yaml` | `WTooLarge(<t>/space/src/pero/sh.yaml, 10)`; exactly the bytes `b`; `wide`. A file of another owner and a file that everybody may write are read: no owner and no mode is checked | Y1, Y2, D10 | A |
| 15 | `file(<t>/space/src/pero/d.yaml, "old", 0o644)`; `file(<t>/space/src/pero/e.yaml, "one", 0o644)`; `s = scan(<t>/space)`; both values kept. Then `d.yaml` is removed and `pipe(<t>/space/src/pero/d.yaml)` made, the tested pipe; `pipe(<t>/witness)` | “A writer on a pipe”, with the calls `read(100)` of the kept `d.yaml`, 2 000 times, and then `read(100)` of the kept `e.yaml`, 2 000 times | Every call on the pipe is `WNotAFile(<t>/space/src/pero/d.yaml)`, and every call on the file gives `one`. The writer of the tested pipe did not come through before the control | X6, Y1, D3, T5, 134 B2 | A |

## A path that changes while it is read

These nine cases cannot fail for a correct `pero-config`: only names move, every move is a rename, and a read that follows no link through the system has no third answer. What they catch is a matter of number (specification, T6). Each row gives the name, its two entries, the call of the reader, the two allowed answers and the floors. “Anything else” fails the round at once; the row names the answers that a faulty read is known to give.

| # | Start | The swap and the call | Allowed, and what is not | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | A case folder; `file(<t>/k/good.env, GOOD, 0o600)`; `file(<t>/k/wide.env, WIDE, 0o644)`; `named(prod, <t>/k/p.env)` | The name is `<t>/k/p.env`: a link with the text `good.env`, then one with the text `wide.env`. The reader calls `fetch(prod, [A])`. Floors: 20 000 calls, 3 000 moves | It gives `made-up-good`, or it is `OpenToOthers(prod, <t>/k/p.env, 0o644)`. Not allowed, among everything else: a value `made-up-wide`, which is the bytes of one file under the mode of the other; `NotAFile`, which is the folder of 026; a `Read` of any kind | G1, G3, S2, D4, D16, T4 | A |
| 31 | A case folder; `file(<t>/k/r1/prod.env, ONE, 0o600)`; `file(<t>/k/r2/prod.env, TWO, 0o600)`; the decoy `dir(<t>/k/prod.env)`, a folder of the name of the file in the folder that holds the link; `named(prod, <t>/k/cur/prod.env)` | The name is `<t>/k/cur`: a link to `r1`, then one to `r2`. In the rounds 1, 3, 5 and so on the texts are `r1` and `r2`; in the rounds 2, 4, 6 and so on they are `<t>/k/r1` and `<t>/k/r2`. The reader calls `fetch(prod, [A])`. Floors: 50 000 calls, 3 000 moves | It gives `made-up-one` or `made-up-two`. Not allowed, among everything else: `NotAFile`, which is the decoy; `Read` with `NotFound`, for a file that is there at every moment | G3, D1, X5, W4, T5, T6 | A |
| 32 | A case folder; `file(<t>/k/r1/prod.env, ONE, 0o600)`; `file(<t>/park/r2/prod.env, TWO, 0o600)`; `named(prod, <t>/k/cur/prod.env)` | The name is `<t>/k/cur`: a link with the text `r1`, then one with the text `r2`. A move to `r2` is three steps: `rename(<t>/park/r2, <t>/k/r2)`; the link is replaced; `rename(<t>/k/r1, <t>/park/r1)`. A move to `r1` is the same with the two numbers exchanged. So the folder that the link has left is gone at once. The swapper is paced: after a move it reads the count of calls that have returned, `n`, and makes the next move only when that count is at least `n + 2`; it waits with `std::thread::yield_now`. The reader calls `fetch(prod, [A])`. Floors: 20 000 calls, 1 000 moves | It gives `made-up-one` or `made-up-two`. Not allowed, among everything else: `Read` with `NotFound` | G4, X8, D5, T6 | A |
| 33 | A case folder; `file(<t>/k/good.env, GOOD, 0o600)`; `file(<t>/k/wide.env, WIDE, 0o644)`; `named(prod, <t>/k/p.env)` | The name is `<t>/k/p.env`, by hard links: `good.env`, then `wide.env`. So the name is the file itself, and no link is on the path below `<t>`. The reader calls `fetch(prod, [A])`. Floors: 20 000 calls, 1 000 moves | It gives `made-up-good`, or it is `OpenToOthers(prod, <t>/k/p.env, 0o644)`. Not allowed, among everything else: a value `made-up-wide`; any `Read` | G1, G5, S2, D3, T5, T6 | A |
| 34 | A case folder; `file(<t>/k/good.env, GOOD, 0o600)`; `pipe(<t>/k/q)`; `named(prod, <t>/k/p.env)`. Nothing ever opens `q` for writing | The name is `<t>/k/p.env`, by hard links: `good.env`, then the pipe `q`. The reader calls `fetch(prod, [A])`. Floors: 20 000 calls, 1 000 moves | It gives `made-up-good`, or it is `NotAFile(prod, <t>/k/p.env)`. The reader ends: a call that waited in the open of the pipe would never return, and the watchdog ends the case | G5, X6, X7, S7, T5, T6 | A |
| 35 | `file(<t>/files/one, "one", 0o644)`; `file(<t>/files/two, "two", 0o644)`; `link(<t>/space/src/pero/a.yaml, "<t>/files/one")`; `s = scan(<t>/space)`; `a = kept(s, <t>/space/src/pero/a.yaml)` | The name is `<t>/space/src/pero/a.yaml`: a link to `<t>/files/one`, then one to `<t>/files/two`. The reader calls `a.read(100)`. Floors: 20 000 calls, 3 000 moves | `one` or `two`. Not allowed, among everything else: `WNotAFile`; a `WRead` of any kind | G3, Y1, D4, D16 | A |
| 36 | `file(<t>/r1/space/src/pero/a.yaml, "one", 0o644)`; `file(<t>/r2/space/src/pero/a.yaml, "two", 0o644)`; the decoy `dir(<t>/space/src/pero/a.yaml)`, a folder where the rest of the path leads from the folder that holds the link; `link(<t>/cur, "r1")`; `s = scan(<t>/cur/space)`; `a = kept(s, <t>/cur/space/src/pero/a.yaml)`. The scan is made before the swapper starts | The name is `<t>/cur`: a link to `r1`, then one to `r2`; relative and absolute texts by rounds, as in case 31. The reader calls `a.read(100)`. Floors: 50 000 calls, 3 000 moves | `one` or `two`. Not allowed, among everything else: `WNotAFile`, which is the decoy; `WRead` with `NotFound` | G3, D1, X5, W4, T5, T6 | A |
| 37 | `file(<t>/r1/space/src/pero/a.yaml, "one", 0o644)`; `file(<t>/park/r2/space/src/pero/a.yaml, "two", 0o644)`; `link(<t>/cur, "r1")`; `s = scan(<t>/cur/space)`; `a = kept(s, <t>/cur/space/src/pero/a.yaml)` | The name is `<t>/cur`, with the three steps and the paced swapper of case 32, between `<t>/r1`, `<t>/r2` and `<t>/park`. The reader calls `a.read(100)`. Floors: 20 000 calls, 1 000 moves | `one` or `two`. Not allowed, among everything else: `WRead` with `NotFound` | G4, X8, D5, T6 | A |
| 38 | `file(<t>/files/one, "one", 0o644)`; `pipe(<t>/files/q)`; `hard(<t>/space/src/pero/a.yaml, <t>/files/one)`; `s = scan(<t>/space)`; `a = kept(s, <t>/space/src/pero/a.yaml)`. Nothing ever opens `q` for writing | The name is `<t>/space/src/pero/a.yaml`, by hard links: `<t>/files/one`, then the pipe `q`. The reader calls `a.read(100)`. Floors: 20 000 calls, 1 000 moves | `one`, or `WNotAFile(<t>/space/src/pero/a.yaml)`. The reader ends, as in case 34 | G5, X6, X7, Y1, T6 | A |

## Unit tests

In `crates/pero-config/src/links.rs` unless a row names another file. They work in temporary folders that are made canonical, so that a count of links is exact.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | Texts, as bytes | The parts of each | `/a//b/./c`: `a`, `b`, `c`. `/a/b/` and `/a/b/.`: `a`, `b` and the folder mark. `/`: the folder mark. `.`: the folder mark. `r1`: `r1`. `../x`: `..`, `x`. `./x`: `x`. `a/..`: `a`, `..`. `a/./`: `a` and the folder mark. `a/<0xFF>b`, with the byte FF: `a` and the two bytes `<0xFF>b`. The empty text: no part | X1 | U |
| 41 | A folder with: a regular file; a folder; a link to each, with a relative and with an absolute text; a chain of two links; a link whose text has a `..`; a link whose text ends with `/`, to the folder and to the file; a link to nothing; a named pipe and a link to it; a folder with the mode `0o000` and a file in it, with the guard | For each of these paths, and for each with `//` or `/./` put into it, with a `/` at its end, with `x/../` put in front of a part where `x` is a folder, a file or nothing, and with `/../` at its very start: `open_file(path)` and `pero_platform::open_regular(path, LastLink::Follow)`. Also `open_file` of `/dev/null`, of a path with a part of 300 bytes, and of a path with a NUL byte | Both give the same: the same bytes behind an `Ok`, or a refusal of the same kind. `open_file` says “not a file” where the other says `NotRegular`, whatever its kind, and gives the same `kind()` where the other is `Io`. `/dev/null` is “not a file”; the long part is an error of the kind `InvalidFilename`; the NUL byte is an error of the kind `InvalidInput`. The rows with the closed folder are left out when the user is not stopped by a mode | X2, X3, X4, X6, X7, G2 | U |
| 42 | A regular file `f`. A chain of 40 links that ends at `f`; one of 41; two links that lead to each other; a link `d` with the text `.` | The walk of the head of each chain; of `d/` forty times and then `f`; of `d/` forty-one times and then `f`; `open_file` of each | 40 links: the walk gives the path of `f` and the number 40, and `open_file` the file. 41 links and the circle: an error of the kind `Other` with exactly the text `more than 40 symbolic links on the path`, from the walk and from `open_file` | X2, X9, D6 | U |
| 43 | The part of `open_file` that decides on a second attempt, driven with attempts that the test builds, each with its end and its number of links, and a count of the attempts that were made | First attempt out of date, second gives a file; first `NotFound` with 1 link, second gives a file; first `NotFound` with 1 link, second `NotFound`; first `NotFound` with 0 links; first `PermissionDenied` with 3 links; first “not a file” with 2 links; first too many links; first out of date, second out of date | Two attempts and the file; two attempts and the file; two attempts and `NotFound`; one attempt and `NotFound`; one attempt and `PermissionDenied`; one attempt and “not a file”; one attempt and the error of X9; two attempts and an error of the kind `Other` with exactly the text `a symbolic link took the place of a part of the path while it was read`. Never a third attempt | X8, X9, D5 | U |
| 44 | A named pipe `p`, made with `mkfifo`, and a link `l` to it. Nothing has the pipe open | The walk and then the look, the two functions that contain no open, for `p` and for `l` | Both end as “not a file”. The test returns: the two functions open nothing, so nothing can wait or let a writer through | X5, X6, D3, T5 | U |
| 45 | The unit tests that main has in `src/secrets.rs`, `src/sources.rs` and `src/error.rs` | `cargo test -p pero-config` | They pass, and what they expect is unchanged. A test that had to change is listed in `notes.md` with the statement of this specification that asks for the change | W1, S1, Y1, D11 | U |
| 46 | In `src/secrets.rs` and `src/sources.rs`: the mapping of a refusal of `open_file`, with built values | “Not a file”; an error of the kind `NotFound` with a text of the test; the two errors that the crate builds | `SecretsError::NotAFile` and `WorkflowFileError::NotAFile`, each with the path as it was given. `Read` in both, with the error as the `source`, its kind and its text unchanged; for the two built errors the texts of section 4 of the specification | S1, Y1, X10, section 4 | U |

## Reading the diff

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 50 | The diff | Read how a secrets file is read, in `src/secrets.rs`. This case takes the place of case 72 of 132 | The steps of S1 in their order: the open through `open_file`; the owner of the handle against `pero_platform::current_uid()`, asked once for a read; the mode of the handle; one read of at most `MAX_FILE_BYTES + 1` bytes from the handle; then the steps 5 to 7 of 132 F2 as they were. The owner and the mode come from `OpenedFile` and from nothing else. The path goes to `open_file` and into the errors, and nowhere else. Nothing is written, created, removed or locked, and nothing reads the environment, the current directory or the time. No access list and no folder is looked at | S1, S2, S3, S4, S6, S7, W4 | R |
| 51 | The diff | Read `WorkflowFile::read`, in `src/sources.rs`. This case takes the place of case 69 of 134 | The steps of Y1 in their order: the open through `open_file`; `size()` of the handle against `max_bytes`; a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. Nothing is allocated from the size that the file claims without the bound. No owner and no mode is looked at, and the stamp is not used. The path goes to `open_file` and into the errors, and nowhere else | Y1, Y2, Y3, W4 | R |
| 52 | The diff | Read `src/links.rs` | It calls the file system in three ways and no other: `std::fs::read_link`, `std::fs::symlink_metadata`, and `pero_platform::open_regular` with `LastLink::Refuse`. The walk and the look are functions without an open. The path as it was given is never handed to the system whole: every question names the walked path, which starts as `/`, and at most one part more (X5). An empty link text ends the walk with `NotFound`, which no test can stage. The links are counted over the whole walk, and the 41st ends it. There are at most two attempts, and no loop and no recursion without a bound. Texts are handled as bytes. The two built errors have exactly the texts of section 4. Nothing waits, writes, creates, removes or locks, and nothing reads the clock, the environment or the current directory | X1 to X11, W4, D1, D2, D4, D5, T5 | R |
| 53 | The diff | Read the documentation comments that W5 names | Each says what W5 says, and none still describes a look at the path followed by an open of the path, or a window between the two | W5 | R |
| 54 | The diff | `git diff main...HEAD -- tasks/132-config-secrets tasks/133-config-access tasks/134-config-sources tasks/135-config-secrets-open tasks/026-platform-open-swap-answer`, held against the sections 7 and 8 of the specification; `git apply --unidiff-zero --check -R tasks/136-config-open/amendments.diff`; and the list of case 45 in `notes.md` | Every change of the two sections is there, with exactly its new text, and the diff has no other change in these folders. The command succeeds and prints nothing, unless `notes.md` names a change that was made by hand because main had moved; that change is then read against its section. A unit test that changed is in the list, with a statement that asks for the change | W6, section 7, section 8 | R |
| 55 | The diff, and main | The place of `ForeignOwner` in `SecretsError`; a search of `crates` and `tests` for `SecretsError::` | The variant stands after `NotAFile` and in front of `OpenToOthers`, with the fields and the text of section 4. Nothing matches `SecretsError` without a wildcard arm, so no other crate and no frozen test has to change | Section 4, D9 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 60 | The task branch, updated with main | `git diff main...HEAD -- Cargo.toml tests/acceptance/Cargo.toml`; `git diff main...HEAD -- Cargo.lock crates/pero-config/Cargo.toml`; `cargo tree -p pero-config --edges normal --depth 1`; `cargo tree -p pero-config --edges normal`. This case takes the place of case 69 of 132, case 50 of 133 and case 65 of 134 | The first prints nothing. The second shows one added line in each file: `pero-platform = { workspace = true }`, and `"pero-platform",` in the entry of `pero-config`. The third has six lines below the crate: `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror`, `toml`. The fourth names none of `pero-workflow`, `pero-access`, `log` and `clap` | W2, D7 | C |
| 61 | The same | `scripts/check.sh`; `git diff --stat main...HEAD -- tests/acceptance` | The check passes. The second names files below `tests/acceptance/tests/config_open/` and no other: the frozen targets of 130 to 135 and of 220 are as they were, and they pass | W1, T8, D13 | C |
| 62 | The worktree, on the Mac | `cargo test -p pero-acceptance --test config_open --locked --no-run`, then the test program 20 times, with standard output and standard error of each run written to a file below `target/` | Every run passes. Each run has one line `config_open: case N: 2 of 2 rounds passed; …` for each of the cases 30 to 38, and the report quotes those of one run. The report quotes every line that holds `did not run` or `did not check`; for an ordinary user on a quiet machine there is none | T3, T4, T6 | C |
| 63 | The worktree; a container tool with the image `ubuntu:26.04`, the pinned toolchain, and a volume with an ext4 file system. `notes.md`, “Design 1”, has a model of the script | In a container, as an ordinary user and not as its root: the target is built as in case 62, and the test program runs 10 times with `TMPDIR` set to a folder on the ext4 volume | Every run passes. In each run the line `config_open: the system: …` names `ext4` as the file system of the folder of a round, and each of the cases 30 to 38 has its line with 20 of 20 rounds. No line holds `did not run` or `did not check`. The report quotes the lines of one run and the kernel. When no container tool runs, the report says so, and case 70 is then the only run on Linux (specification, section 13) | T4, T6, A12 | C |
| 64 | The worktree | `grep -rn "unsafe_code\|target_os\|libc" crates/pero-config/src`. Then, for the part of `src/secrets.rs` and of `src/links.rs` above the line `#[cfg(test)]`: a search for the texts `fs::metadata`, `.metadata()`, `File::open`, `OpenOptions`, `canonicalize`, `read_dir`, `.exists()`, `try_exists` and `LastLink::Follow` | Both print nothing. The text `symlink_metadata` is no hit: it holds neither `fs::metadata` nor `.metadata()` | W3, W4, T5 | C |
| 65 | The task branch | `git diff --stat main...HEAD` | Only the files of section 10 of the specification | Section 10 | C |

## The pull request check

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 70 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. Its log has the line `config_open: the system: …` and one line for each of the cases 30 to 38, with 20 of 20 rounds; the session that publishes the task copies them into its report, so that the file system of the runner is on record | W1, T3, T6 | I |

## Coverage

Every statement of section 5 and every rule of section 6 of the specification is held by a case; a decision is held through the statements that carry it.

| Statement | Cases |
| --- | --- |
| X1 | 5, 13, 40 |
| X2 | 5, 41, 42 |
| X3 | 5, 6, 10, 41, 52 (the empty text, which no test can stage) |
| X4 | 5, 6, 13, 41 |
| X5 | 31, 36, 44, 52 |
| X6 | 6, 8, 12, 15, 34, 38, 41, 44 |
| X7 | 34, 38, 41, 52 |
| X8 | 9, 11, 32, 37, 43 |
| X9 | 7, 12, 42, 43 |
| X10 | 5, 10, 46 |
| X11 | 5, 10 (the tree), 52 |
| S1 | 2, 3, 4, 6, 8, 45, 46, 50 |
| S2 | 2, 30, 33, 50 |
| S3 | 3, 5, 9, 50 |
| S4 | 50 |
| S5 | 1, 3 |
| S6 | 50 |
| S7 | Every case of the secrets read, through `ready`; 34 |
| Y1 | 10, 12, 14, 15, 35, 38, 45, 46, 51 |
| Y2 | 14, 51 |
| Y3 | 10, 11, 51 |
| G1 | 30, 33 |
| G2 | 5, 6, 7, 10, 12, 13, 41 |
| G3 | 9, 11, 30, 31, 35, 36 |
| G4 | 9, 11, 32, 37 |
| G5 | 33, 34, 38 |
| G6 | 9, 11 |
| G7 | None: it points to section 14 |
| W1 | 45, 61, 70 |
| W2 | 60 |
| W3 | 64 |
| W4 | 31, 36, 50, 51, 52, 64 |
| W5 | 53 |
| W6 | 54 |
| T1, T2, T3, T7 | The form of the cases 1 to 38: the rules above and the conventions |
| T4 | 30 to 38; 62, 63 |
| T5 | 7, 8, 12, 15, 31, 33, 34, 36, 38, 44, 52, 64 |
| T6 | 30 to 38; 62, 63, 70 |
| T8 | 61 |
| Section 4, the variant and the two texts | 1, 7, 12, 42, 43, 46, 55 |
| Sections 7 and 8 | 54 |
| Section 10 | 65 |

What no case holds, and why: the limits of section 14 of the specification, which are what is not promised; the first of them, a folder that gives way to a link which is replaced again within one read, cannot be staged with renames; G2 for the links of `/proc` and for a path longer than the system takes, which were not run (section 16).

## Count

| Kind | Cases | Number |
| --- | --- | --- |
| A | 1 to 15, 30 to 38 | 24 |
| U | 40 to 46 | 7 |
| R | 50 to 55 | 6 |
| C | 60 to 65 | 6 |
| I | 70 | 1 |
| All | | 44 |
