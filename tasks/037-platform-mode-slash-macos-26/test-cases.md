# 037-platform-mode-slash-macos-26: test cases

Design iteration 1. The statements (G, N, Q, M, P, W, V) are in `spec.md`.

Kinds: **A** an acceptance test, frozen, in the new target `tests/acceptance/tests/platform_mode_slash/`; **U** a unit test of the crate, in `crates/pero-platform/src/mode.rs` or `crates/pero-platform/src/fs.rs`; **R** a point of the code review, by reading, and in case 19 by a run in a scratch copy; **C** a command of the integration tester; **I** integration, on GitHub.

No frozen test of another task changes. The frozen targets `platform`, `platform_mode`, `platform_open`, `platform_open_slash` and `platform_walk` run as they are (case 22).

## Conventions

- `t` is a temporary folder of the case, made as Q2 says; `t/<rest>` is its path, a `/` and `rest`, joined as bytes (Q3).
- `call(p, m)` is `pero_platform::set_socket_mode(p, m)`.
- `sock(p)` makes a socket file: `std::os::unix::net::UnixListener::bind(p)`, the listener dropped at once; then the mode of `p` is set to `0o755` and read back.
- `mode(p)` is `std::fs::symlink_metadata(p)`, its `mode() & 0o7777`.
- The five tails are `/`, `//`, `/.`, `/./` and `/..`.
- A file “with `body`” is a regular file with the four bytes `body`; “with `old`” and so on likewise.
- A link “to `x`” is a symbolic link whose text is the absolute path of `x`, as the temporary folder is named; a link “with the text `x`” has exactly that text.
- “The text of G8” is `the path asks for a folder and the entry is not a folder`.
- “`Io(NotADirectory)` for `p`” means: `Err(SocketModeError::Io { path, source })`, where the bytes of `path` are the bytes of `p`, `source.kind()` is `std::io::ErrorKind::NotADirectory`, and, when `source.raw_os_error()` is `None`, `source.to_string()` is the text of G8 (Q3, Q4). “`Io(NotFound)` for `p`” is the same with the kind `NotFound` and nothing asked of the text.
- “`Folder` for `p`” means: `Err(SocketModeError::NotASocket { path, kind })`, where the bytes of `path` are the bytes of `p` and `kind` is `EntryKind::Folder`. “`Link` for `p`” is the same with `EntryKind::Link`.
- “`Mode(m)` for `p`” means: `Err(SocketModeError::Mode { path, mode })` with the bytes of `p` and `mode == m`.
- “The made `Io` for `p`”, in the unit cases, means: `SocketModeError::Io { path, source }` with the bytes of `p`, `source.kind()` `NotADirectory`, `source.raw_os_error()` `None`, and `source.to_string()` equal to the constant `NOT_A_FOLDER`.
- A failure names the call and the answer, with `{:?}` of the answer (Q5).

## The new target

Six tests, one for each case; the number in the name of a test is the number of its case (Q6). Q1 to Q5 hold for each.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The three stagings of Q7, one after the other: `plain`, `mode`, `name`. For `mode`, the start check of Q7: the mode of `t/x` is set to `0o700` and read back, then to `0o755` and read back | For each staging 200 rounds. A round is five steps of the staging, each followed by what Q9 names, in this order: `std::fs::symlink_metadata(t/ls/)`; `std::fs::symlink_metadata(t/ls/.)`; `std::fs::symlink_metadata(S/)`; the file `t/n` written with `new` and `std::fs::rename(t/n, t/lf/)`, after which the entries are put back; the three controls. The case calls neither `set_socket_mode` nor `write_atomic`. Each of the first three answers is counted as an error of the kind `NotADirectory`, as a socket, or as anything else; the rename as `NotADirectory`, as the file behind the link replaced, as the link replaced, or as anything else | In every round the controls hold: `t/ls` is a symbolic link, `S` is a socket with the mode `0o755`, and `std::fs::read(t/lf)` gives `body`; when one does not, the case fails with the staging and the round. The start check of `mode` reads back each mode that it set; when it does not, the case fails. No count fails the case. After each staging the case writes its line of Q11, three lines in all, to `std::io::stderr()` | Q7, Q8, Q9, Q11; section 3 | A |
| 2 | In `t`: `sock(t/s)`; the file `f` with `body`, its mode set to `0o644` and read back; the link `ls` to `t/s`; the link `lsr` with the text `s`; the link `ll` to `t/ls`; the link `lf` to `t/f`. Nothing is changed afterwards | For each of the six bases `t/s`, `t/ls`, `t/lsr`, `t/ll`, `t/f` and `t/lf`, and each of the five tails: `call(<base><tail>, 0o600)`. 30 calls | Every call is `Io(NotADirectory)` for the path that was given. After every call `mode(t/s)` is `0o755` and `mode(t/f)` is `0o644`; a failure of either names the call, its answer and the mode | G4, G7, G8, G9, G11 (a), G12 | A |
| 3 | In `t`: the folder `d`, its mode set to `0o755` and read back; the link `ld` to `t/d`; the link `ln` with the text `nowhere`, which names nothing; no entry `nothing`; the folder `closed`. `tm = mode(t)` | (a) For `t/d` and `t/ld` and each of the five tails: `call(<base><tail>, 0o600)`, 10 calls. (b) The mode of `t/closed` is set to `0o000` and read back; then `call(t/closed/, 0o600)` and `call(t/closed//, 0o600)`, whose answers are kept; then `mode(t/closed)` is read and kept; then the mode of `t/closed` is set to `0o755`; only then are the answers judged. (c) For `t/ln` and `t/nothing` and each of the five tails: `call(<base><tail>, 0o600)`, 10 calls. (d) `call(t/d/, 0o1000)`, `call(t/nothing/, 0o1000)` and `call(t/ld/., 0o1000)` | (a) Every call is `Folder` for the path that was given; afterwards `mode(t/d)` is `0o755` and `mode(t)` is `tm`. (b) Both calls are `Folder` for the path that was given, and the kept mode is `0o000`; the case fails when the mode `0o000` is not read back. (c) Every call is `Io(NotFound)` for the path that was given. (d) Every call is `Mode(0o1000)` for the path that was given: the mode is judged before the path, for a folder, for nothing and behind a link alike | G3, G6, G7, G9, G11 (b), G11 (c), G12 | A |
| 4 | In `t`: five sockets, `sock(t/<name>)` for each of the names `...`, `a.`, `.b`, `..c` and `d..` | `call(t/<name>, 0o600)` for each of the five names | Every call is `Ok(())`, and `mode(t/<name>)` is `0o600` afterwards | G2, G10 | A |
| 5 | The three stagings of Q7, one after the other: `plain`, `mode`, `name`, with the start check of `mode` as in case 1 | For each staging 200 rounds. A round is five steps of the staging, each followed by one call, in this order: `call(t/ls/, 0o600)`; `call(t/ls/., 0o600)`; `call(S/, 0o600)`; the control `call(t/ls, 0o600)`; the control `call(S, 0o640)`. After each of the first four calls `mode(S)` is read before the answer is judged. After the fifth, `mode(S)` is read, and then the mode of `S` is set to `0o755` and read back | After each of the first four calls `mode(S)` is `0o755`; when it is not, the case fails with `the socket has the mode <mode> after <answer>`. Each of the first three calls is `Io(NotADirectory)` for the path that was given, and is counted as refused by the system when its source has a number, and as refused by the function when it has none. `call(t/ls, 0o600)` is `Link` for `t/ls`. `call(S, 0o640)` is `Ok(())`, and `mode(S)` is `0o640` after it. A failure names the staging, the round, the call and the answer. After each staging the case writes its line of Q11, three lines in all | G4, G8, G9, G10, G12; Q7, Q8, Q10, Q11 | A |
| 6 | In `t`: the file `f` with `old`; the file `real` with `behind`; the link `lf` to `t/real`; the folder `d`; the link `ld` to `t/d`; the link `ln` with the text `nowhere`; no entry `new` | (a) For each of the six bases `t/f`, `t/lf`, `t/d`, `t/ld`, `t/ln` and `t/new`, and each of the five tails: `pero_platform::write_atomic(<base><tail>, b"new")`. 30 calls. (b) Then `write_atomic(t/d/<name>, b"x")` for each of the names `...`, `a.`, `.b`, `..c` and `d..` | (a) Every call is `Err(AtomicWriteError::NoFileName { path })` with the bytes of the path that was given; the error of `t/f/` prints `cannot write to ` + the path + `: the path has no file name`. After the 30 calls the names in `t` are exactly `d`, `f`, `ld`, `lf`, `ln` and `real`; `t/d` is empty; `t/f` holds `old`; `t/real` holds `behind`; `t/lf` is a symbolic link. (b) Every call is `Ok(())`, and the file holds `x` | N1, N2, N3 | A |

What the counts of the cases 1 and 5 are expected to be on a system without the fault, which is what the Mac of the loop and Linux showed in the prototype: in case 1, `200 NotADirectory, 0 a socket, 0 anything else` for every question of every staging, and `200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else` for the rename; in case 5, `200 refused by the system, 0 refused by the function` for every call of every staging. Neither is an expectation of a test: case 1 judges no count, and case 5 passes with any split of the 200 between the two.

Against the code of main, on a system without the fault, the cases 1 to 5 pass and case 6 fails: `write_atomic(t/f/)` is `Rename` there (measured by the design on macOS 27 and on Linux). Against the code of main on a system that answers as section 3 of the specification reads, the cases 2 and 5 fail with `Ok(())` and a changed mode (case 19).

## Unit tests

The cases 7 to 11 stand in the test module of `crates/pero-platform/src/mode.rs`, and case 12 in that of `crates/pero-platform/src/fs.rs`, so their names begin with `mode::tests::` and `fs::tests::` (V6). Each compares a path in an error with the given path by `as_os_str().as_bytes()`, because `==` of two paths does not see a `/` or a `.` at the end. A temporary folder that holds a socket is made so that the path of the socket stays below the limit of a socket path, as Q2 does it. No unit case compares a number of the system for a path that asks for a folder: on a system with the fault the function makes the error where another system gives its own.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 7 | In `t`: a socket `s`, a file `f`, a folder `d`, and a link `l` to `t/s`. The four file types are read with `std::fs::symlink_metadata` | `folder_answer(<text>, <seen>)` for each text of `a/`, `a//`, `a/.`, `a/..`, `..` and the path of the bytes `[0xff, b'/']`, and each `seen` of: `Ok` of the type of `s`, of `f`, of `l` and of `d`; `Err(std::io::Error::from_raw_os_error(n))` for `n` of 2, 13 and 20. The texts need not name the entries: the function asks the system nothing | For the types of `s`, `f` and `l`: the made `Io` for the text. For the type of `d`: `SocketModeError::NotASocket { path, kind }` with the bytes of the text and `EntryKind::Folder`. For each `Err`: `SocketModeError::Io { path, source }` with the bytes of the text and `source.raw_os_error() == Some(n)` | G6, G7, G8, G9, G12, G13 | U |
| 8 | In `t`: `sock(t/s)`; the link `ls` to `t/s`; a folder `d`. `socket` is the file type of `t/s` and `folder` that of `t/d` | (a) For each `rest` of `s/`, `s//`, `s/.`, `s/./`, `s/..`, `ls/`, `ls//` and `ls/.`: `set_with(t/<rest>, 0o600, look)`, where `look` counts its calls, compares the bytes of the path it is given with those of `t/<rest>`, and returns `Ok(socket)`. This is what a system with the fault gives the function. (b) For each of the whole paths `/`, `//`, `.`, `..`, `./`, `../`, `/.` and `/..`: `set_with(<path>, 0o600, look)` twice, with a `look` that counts and returns `Ok(folder)`, and with one that returns `Ok(socket)`. Neither `look` asks the system | (a) Every answer is `Err` of the made `Io` for the path that was given; `look` was called exactly once, with the bytes of that path; and `mode(t/s)` is `0o755` after every call. (b) With `Ok(folder)`: `Err` of `NotASocket` with the bytes of the path and `EntryKind::Folder`, and `look` was called once. With `Ok(socket)`: `Err` of the made `Io` for the path | G4, G5, G8, G11 (b), G12, G13; P1 | U |
| 9 | As case 8 | `set_with(t/ls/, m, look)` for each `m` of `0o1000`, `0o7777` and `u32::MAX`, and `set_with("/", 0o1000, look)`, where `look` counts its calls and returns `Ok(socket)` | Every answer is `Err(SocketModeError::Mode { path, mode })` with the bytes of the path that was given and the mode that was given; `look` was called 0 times; `mode(t/s)` is `0o755` | G3 | U |
| 10 | In `t`: `sock(t/s)`; `sock(t/d..)`; the link `ls` to `t/s` | With a `look` that counts its calls and returns `Err(std::io::Error::from_raw_os_error(5))`: `set_with(t/s, 0o640, look)`; `set_with(t/d.., 0o640, look)`; `set_with(t/ls, 0o600, look)`; `set_with(t/nothing, 0o600, look)` | The first two are `Ok(())`, and `mode(t/s)` and `mode(t/d..)` are `0o640`: the path went to the system part. The third is `Err` of `NotASocket` with `EntryKind::Link`, and the fourth `Err` of `Io` with the kind `NotFound`. `look` was called 0 times in all four | G10, G13 | U |
| 11 | In `t`: `sock(t/s)`; the folder `d`; the link `ls` to `t/s`; the link `ld` to `t/d`; no entry `nothing` | `pero_platform::set_socket_mode(t/<rest>, 0o600)`, the public function with the question of G5, for each `rest` of: `d/`, `d/.`, `ld/`, `ld/.`; `s/`, `s/.`, `ls/`, `ls/.`; `nothing/`, `nothing/.`; and for the path of the bytes of `t`, then `/s`, a NUL byte and `/` | The first four are `Err` of `NotASocket` with `EntryKind::Folder`. The next four are `Err` of `Io` whose `source.kind()` is `NotADirectory`; nothing else of the source is compared. The next two are `Err` of `Io` with the kind `NotFound`. The last is `Err` of `Io` with the kind `InvalidInput` and `source.raw_os_error()` `None`. Every `path` has the bytes of the path that was given. At the end `mode(t/s)` is `0o755` | G5, G6, G7, G11, G12; V6 | U |
| 12 | Two temporary folders, `t` and `away`. In `t`: the file `f` with `old`; the link `lf` to `away/real`; the folder `d`; the link `ld` to `t/d`. In `away`: the file `real` with `behind` | (a) For each of the bases `t/f`, `t/lf`, `t/d`, `t/ld` and `t/new`, and each of the five tails: `write_atomic(<base><tail>, b"new")`. (b) Then `write_atomic(t/d/<name>, b"x")` for each of the names `...`, `a.`, `.b`, `..c` and `d..` | (a) Every call is `Err(AtomicWriteError::NoFileName { path })` with the bytes of the path that was given. Afterwards the names in `t` are exactly `d`, `f`, `ld` and `lf`; the only name in `away` is `real`; `t/d` is empty; `t/f` holds `old`; `away/real` holds `behind`. (b) Every call is `Ok(())`, and the file holds `x` | N2, N3, N4; P1 | U |

The unit tests that `mode.rs` and `fs.rs` have on main stay as they are and still pass: the cases 30 and the test of B1 of 018, and the tests of `write_atomic` of 014. So do the unit tests of `open.rs`, with the cases 7 to 11 of 035.

Against a `set_with` without the rule, and against `write_atomic` of main, the cases 8 and 12 fail on every machine, also on a system without the fault (measured by the design on macOS 27: in case 8 (a) the system refuses with its number, in (b) `look` is not called, and case 12 gets `Rename`).

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 13 | The diff of `crates/pero-platform/src/mode.rs` against main | Read `set_socket_mode`, `set_with` and `folder_answer` | `set_socket_mode` is one call of `set_with` with a question that is `std::fs::symlink_metadata` of the path it is given, mapped to its file type, and nothing else. `set_with` checks the mode first; then, for a path for which `asks_for_a_folder` is true, it calls the question once and returns `Err(folder_answer(…))`; only on the way of every other path does it call `sys::set_socket_mode`, which has no other caller outside the tests. `folder_answer` asks the system nothing and has the three arms of 7.3. No way of a path that asks for a folder reaches `sys::set_socket_mode`, `/proc` or `/.vol`. The names and signatures are those of 7.3. `crates/pero-platform/src/sys/` is unchanged | G4, G5, G13 | R |
| 14 | The diffs of `mode.rs`, `open.rs` and `fs.rs` against main | Read the lines that the task adds outside the tests, and the public items | The added lines hold no `unwrap`, `expect`, `panic`, `unsafe`, `cfg(target_os` and no `libc::`. The public items of the three files, their derives, their signatures and the messages of `SocketModeError` and of `AtomicWriteError` are those of main. In `open.rs` the diff is the word `pub(crate)` in front of `const NOT_A_FOLDER` and of `fn asks_for_a_folder`, and the comment of the constant; the text of the constant and the body of the function are unchanged, and neither is copied into another file. `crates/pero-platform/src/lib.rs` is unchanged | G1, G13, G15, N1 | R |
| 15 | The same | Compare the comments with section 7.4 | The six places hold the new texts, character for character. The two new private functions of `mode.rs` have comments that say what 7.3 says of them. No other comment that the three files have on main changes. `mode.rs` and `open.rs` hold none of `unsafe`, `target_os` and `libc::`; `open.rs` holds neither `Not seen, and` nor `replacing or removing no link on its path`. No text names a release of macOS, and none says that a socket was seen to be changed | G14, N4; D14 | R |
| 16 | The diff of `crates/pero-platform/src/fs.rs` against main | Read `write_atomic` | The check of N2 is the first statement of the function: nothing is asked of the system and no name is built before it. A path for which `asks_for_a_folder` is true returns `NoFileName` there. The lines after it, the temporary name, `File::create`, the write, the rename and `remove_temporary`, are those of main | N2, N3, N4 | R |
| 17 | `git diff main -- tasks/018-platform-mode-nofollow tasks/014-platform tasks/135-config-secrets-open` | Compare with section 11 of the specification | `spec.md` of 018 holds the pointer paragraph and the eleven new texts of 11.1 (b) to (l); `test-cases.md` of 018 the pointer paragraph and the new row of 11.2; `spec.md` of 014 the pointer paragraph and the new text of 11.3; `test-cases.md` of 014 the pointer paragraph of 11.4; `spec.md` of 135 the pointer paragraph and the new text of 11.5; each character for character and at the place that section 11 names. The diff shows no other change of the five files, and no file of 035 is changed | M1, M2 | R |
| 18 | `git diff main...HEAD --stat` | Compare with W1 | Only: `crates/pero-platform/src/mode.rs`, `crates/pero-platform/src/open.rs` and `crates/pero-platform/src/fs.rs`; files below `tests/acceptance/tests/platform_mode_slash/`; the five documents of section 11; files of this task folder; `docs/open-questions.md`. In `docs/open-questions.md` only the section of this task is new | W1 | R |

## The stand-in for the fault, in the code review

No machine of the loop has the fault, and on a system without it the acceptance cases 2 and 5 pass with and without the change. This case gives the function a system that misbehaves, in a scratch copy that is never committed. The copy stays under `target/`, as the “Cleanup” section of `CLAUDE.md` has it, and is named in the review as a leftover.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 19 | A scratch copy of the tree of the task branch under `target/`, never committed, with a build folder of its own. In the copy the function gets a stand-in for the fault: for a path whose bytes end in `/`, and whose text without the slashes at its end names a symbolic link, the question of `set_socket_mode`, the look of `src/sys/macos.rs` (on Linux the open of `src/sys/linux.rs`) and the rename of `src/fs.rs` are answered as for what the link leads to. And a switch that takes the rule out: `set_with` does not read the text of the path, and `write_atomic` has the first statement of main. How the two are made is free; the design read two environment variables in its copy. The code reviewer makes the copy and runs it: the case asks whether the tests can tell the change from its absence, which is a question of the review | (a) With the stand-in and the rule taken out: `cargo test -p pero-acceptance --test platform_mode --test platform_mode_slash`. (b) With the stand-in and the rule in place, which is the code of the task: the same command, and `cargo test -p pero-platform --lib`. Then `cargo clean` of the copy | (a) Case 15 of `platform_mode` fails with `case 15: call(t/ls/, 0o600): expected Io, got Ok(())`. Case 2 of `platform_mode_slash` fails with an `Ok(())` for `t/ls/`; case 5 fails in its first round with `the socket has the mode 0600 after Ok(())`; case 6 fails at its first path, `t/f/`, which has no link, with `Rename`. (b) Both targets pass: `platform_mode` with 27 tests and `platform_mode_slash` with 6. The lines of case 5 say `0 refused by the system, 200 refused by the function` for `call(ls/)` in each staging, and `200 refused by the system, 0 refused by the function` for `call(ls/.)` and for `call(s/)`. The unit tests pass | P4; G4, G8, N2 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | The task worktree, on the task branch, on the Mac of the loop | `cargo test -p pero-acceptance --test platform_mode_slash`, 20 times in a row | Every run ends with `test result: ok. 6 passed; 0 failed`. Every run prints the six lines of Q11. The lines of the first run, and every line of a later run whose counts differ from it, are in `integration-N.md`. A failure is reported with its message, which names the call and the answer, and is not run again to make it pass | P2, P6 | C |
| 21 | The same | `scripts/check.sh`; then the command of case 38 of 135, the lint for the target of the other system | Both exit with 0 | W2 | C |
| 22 | The same | `git diff --exit-code main -- tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_mode tests/acceptance/tests/platform_open tests/acceptance/tests/platform_open_slash tests/acceptance/tests/platform_walk`; then `git diff main...HEAD --stat -- tests/acceptance`; then `cargo test -p pero-acceptance --test platform --test platform_mode --test platform_open --test platform_open_slash --test platform_walk` | The first diff prints nothing. The second names only files below `tests/acceptance/tests/platform_mode_slash/`. The five targets pass with the numbers of tests that they have on main; at 07828a7 these are 64, 27, 31, 6 and 24 | G10, G11, G14, N3, W1; section 10 | C |
| 23 | The same | `cargo test -p pero-platform -p pero-state -p pero-wrapper -p pero`; then `cargo doc -p pero-platform --no-deps` with `RUSTDOCFLAGS="-D warnings"` | Every test passes: the unit cases 7 to 12, the unit tests of 018, 014 and 035, and the tests of the crates that write through `write_atomic` or hold a copy of it. The documentation is built without a warning | G14, N3, P1 | C |
| 24 | The tree of the task branch, read-only, in a Linux container of the loop, as an ordinary user, with `TMPDIR` on the ext4 volume | `cargo test -p pero-platform`; `cargo test -p pero-acceptance --test platform --test platform_mode --test platform_mode_slash` | Everything passes; `platform_mode_slash` with 6 tests, and its six lines are in `integration-N.md` | P3 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 25 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. It is the first run of the target `platform_mode_slash` on the Linux of GitHub; a failure of one of its cases is a finding against the statement that the case names | P3; V4 | I |
| 26 | The pushed branch of the task | One run of the workflow `check-macos` for the branch, started by the publish session, by V2. From its log the session reports what V3 lists | By V4: the run ran; the `test result` line of `platform_mode` says `ok. 27 passed; 0 failed`, and that of `platform_mode_slash` says `ok. 6 passed; 0 failed`; no unit test whose name begins with `mode::tests::`, `fs::tests::` or `open::tests::` failed (V6). The six lines of Q11, the six lines of `platform_open_slash` and the release of the system are reported word for word and go to the board. Each outcome is read by the table of V5 | P5, P6; V1 to V7 | I |

## What only one system can check

- **That the system names the socket behind a link.** Not seen on any system; for a regular file it was seen on macOS 26. No machine of the loop does it, so the way of the function that refuses what the question named runs only in the unit cases 7 and 8 and under the stand-in of case 19. On the runner, case 1 says whether the system of that run did it, and case 5 whether the function then refused and left the mode alone: case 26.
- **What a rename does with such a path on that system.** Only case 1 on the runner says it. `write_atomic` does not give the rename such a path any more, whatever the count is.
- **The staging `mode` as the user 0.** By the reading of 035 that user is asked for no cached right, so the staging stages nothing for it. Every run of the loop and of the runner is a run of an ordinary user.
- **Row (b) of case 3.** The question about `closed/` needs no right on the folder itself, for an ordinary user and for the user 0 alike. The expected answer is the same.

## Coverage

| Statement | Cases |
| --- | --- |
| G1 | 14, 18 |
| G2 | 4, 7, 8; the rule itself is held by unit case 7 of 035, which is unchanged |
| G3 | 3 (d), 9 |
| G4 | 2, 5, 8, 13, 19 |
| G5 | 8, 11, 13 |
| G6 | 3 (a, b), 7, 11 |
| G7 | 3 (c), 7, 11 |
| G8 | 2, 5, 7, 8, 19 |
| G9 | 2, 3, 5, 7 |
| G10 | 4, 5 (the two controls), 10, 22 |
| G11 | 2 (a), 3 (b, c), 8 (the paths of dots and slashes, with a question that asks nothing), 11, 22 (case 15 of `platform_mode`) |
| G12 | 2, 3, 5, 7, 8, 11 |
| G13 | 13, 14 |
| G14 | 15, 22 (the cases 22 and 25 of `platform_mode` and case 26 of `platform_open`), 23 |
| G15 | 14 |
| N1 | 6, 14 |
| N2 | 6, 12, 16, 19 |
| N3 | 6, 12, 16, 22, 23 |
| N4 | 15, 16 |
| N5 | A measurement of the design (specification, section 12); case 19 (a) and the note under the table of the new target show the answer of main |
| Q1 to Q6 | Hold for the cases 1 to 6; read by the design reviewer in this file and by the code reviewer in the target |
| Q7, Q8 | 1, 5 |
| Q9 | 1 |
| Q10 | 5 |
| Q11 | 1, 5, 20 |
| Q12 | 2, 3, 4, 6 |
| M1, M2 | 17 |
| M3 | Holds by the merge |
| P1 | 7 to 12, 23 |
| P2 | 20, 22 |
| P3 | 24, 25 |
| P4 | 19 |
| P5 | 26 |
| P6 | 20, 26 |
| W1 | 18, 22 |
| W2 | 21 |
| V1 to V7 | 26 |

## Count

26 cases: 6 acceptance (1 to 6), 6 unit (7 to 12), 7 of the code review (13 to 18 by reading, and 19 by a run in a scratch copy), 5 commands (20 to 24), 2 integration (25, 26).
