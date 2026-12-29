Verdict: approved

# 017-platform-group-members: code review 1

Reviewed: the local diff `git diff origin/main...HEAD` at head 07375d6 (main 76ec104, merged into the branch as 6f554e2; code 8de5ad8), against `spec.md` and `test-cases.md` of design iteration 2, both design reviews, `notes.md`, the section of this task in `docs/open-questions.md`, the rules L1 to L6 and W5 of 014, section 6 of 120, and `CLAUDE.md`.

No P0, P1 or P2 finding. Six P3 findings follow (F1 to F6); none blocks, and none needs the person.

The code does what the specification says, statement by statement. The four `unsafe` blocks are sound and I measured the two calls again myself. The rule of the look agrees with B1 to B7 over 400 000 generated scripts and misses no member in a model of my own. Of 47 faults that I seeded in the three new files, 43 are caught; of the other four, two change no behaviour and two are small gaps in the unit tests (F1, F2). Nothing in the diff sends a signal or can.

Nothing ran on Linux against a real `/proc`. Everything I say about the Linux branch is from reading and from the unit tests over folders; the first real run is the pull request check.

## Findings

### F1 (P3). The class of a failed read has no unit test for `ESRCH`

Where: `crates/pero-platform/src/sys/group_proc.rs:103-121`, the arm of line 108. Statement: LX3; test cases 25 and 39.

The decision “which error of the read is gone, which is outside, which is an error” sits inside the function that reads the file, and a folder of a test cannot make a read answer `ESRCH`, nor `EPERM`, the number of `hidepid=1`. My fault p9, the `ESRCH` arm removed, passes all 39 unit tests. The arm is right as it stands, by reading. A function over the `std::io::Error` alone would be tested on both systems with `io::Error::from_raw_os_error`, for both numbers that case 39 now covers by reading only.

### F2 (P3). No test holds “before the first list” for a folder that is missing

Where: `crates/pero-platform/src/sys/group_proc.rs:22-32` and its test at lines 641 to 671. Statement: LX1, “this is the answer on a system without `/proc`”.

My fault p14 checks the own view after the first list and not before it, and every unit test passes: case 27 (f) calls `check_own_view` directly, and the tests of `list_round` use a folder that can be listed. With that fault a system without `/proc` would answer `Read` with the path `/proc` and not `/proc/self`. One assertion closes it: `list_round(<a folder that does not exist>, .., true)` is `Read` with `<folder>/self`. The code is right as it stands.

### F3 (P3). A list that holds an id twice is not handled as B1 reads

Where: `crates/pero-platform/src/group.rs:155-157`. Statement: B1, “except those that an earlier round of the same call found outside”; reading 9 of the developer in `notes.md`.

For an id that one list names twice, the code skips the second occurrence when the first was found outside in the same round; the letter of B1 skips only what an earlier round found outside. Of 200 000 generated scripts with a repeated id, 23 273 differ from the letter in their examinations and 675 in their answer. Neither system gives such a list. The only way to one is assumption D2, with a folder that holds both `42` and `0042`, which a real `/proc` never does. Nothing has to change for the merge; the notes name only the gone case, and a sentence there, or a list without repeated ids, would close it.

### F4 (P3). Two statements without effect

Where: `crates/pero-platform/src/group.rs:161` (`gone.remove(&id)`) and `crates/pero-platform/src/sys/group_proc.rs:77-79` (the check for a leading `-`). Statements: B4, LX2.

Both can be taken out without any change of behaviour (my faults g3 and p22, and by reading): an id that is in the set of the outside ones is skipped before the other set is asked, and a name with a minus fails at `u32::try_from` or at `Pid::new` anyway. Harmless; they may stay.

### F5 (P3). The module documentation of `src/sys/mod.rs` still states L2 without the exception of W2

Where: `crates/pero-platform/src/sys/mod.rs:3-5`, against `crates/pero-platform/src/sys/macos.rs:106-113`. Statement: W2; section 8, the row of `src/sys/mod.rs`.

The file says “Every `unsafe` block makes one foreign call, or reads what one foreign call has just filled in”, and the block of `__error` now writes through a pointer. The developer was right not to touch the sentence: section 8 allows no change in what the file holds today. It is a leftover of the specification for the next task that changes the file, together with the “seven foreign functions” of 014 that section 10 already names.

### F6 (P3). One line of documentation is 104 columns wide

Where: `crates/pero-platform/src/lib.rs:8`. The other lines of that comment end by column 100. `cargo fmt` does not wrap comments, so the check is green.

## The nine points of the main session

### 1. The unsafe code

Sound. No finding.

- **Declarations.** `Cargo.lock` has `libc` 0.2.192. Read in its `src/unix/bsd/apple/mod.rs`: `proc_listpgrppids(pgrpid: pid_t, buffer: *mut c_void, buffersize: c_int) -> c_int`, `proc_pidinfo(pid: c_int, flavor: c_int, arg: u64, buffer: *mut c_void, buffersize: c_int) -> c_int`, `__error() -> *mut c_int`, `PROC_PIDT_SHORTBSDINFO` 13, `SZOMB: u32` 5, and `proc_bsdshortinfo` with twelve fields of 32 bits and one array of 16 bytes, 64 bytes, its last field a `Padding<u32>`. They agree with `libproc.h`, `sys/proc_info.h` and `sys/proc.h` of the SDK of this Mac, argument for argument and field for field. Nothing is declared by hand.
- **The list call** (`macos.rs:101-124`). The pointer is `buffer.entries_mut().as_mut_ptr()`, the size is `buffer.bytes()`, both of the same `ListBuffer`. That value is made only by `ListBuffer::zeroed` in `group_list.rs`, which computes the bytes as entries times `size_of::<i32>()`, checked, into the `i32` that the call takes; its fields are private to that file and `entries_mut` gives a slice, so `macos.rs` cannot make the two disagree. The unit is bytes, which is the developer's open point of case 38: see the measurement below. The return value counts ids. `after_list` gives `Done(n)` only for n below the number of entries, and `list_ids` reads with `.iter().take(n)` from the `Vec`, so no return value can make the code read beyond the buffer.
- **The cut list.** A return value at or above the number of entries asks again with twice the entries, 64 to 131 072 in twelve calls, each with a new zeroed buffer made before `errno` is cleared; the largest buffer full is `Err(Os)`. A full buffer is never taken for the whole list.
- **`errno`.** `bytes` and `pointer` are taken first. Then come the block that writes 0 through `__error()`, the call, and `io::Error::last_os_error()`, with no statement between them, all on the calling thread. `last_os_error` reads `errno` and nothing else.
- **The description** (`macos.rs:127-175`). `MaybeUninit::<proc_bsdshortinfo>::zeroed()`, the pointer from `as_mut_ptr()`, the size `size_of` of the structure as a `c_int`, `arg` 0. `assume_init` only under `written == size`; otherwise nothing of the value is read and the class rests on the return value and `errno`. No reference to memory that is not initialised exists at any point: the value is zeroed, and all bits zero is valid for it. A structure of another size than the system has cannot be overrun either way: a smaller one is refused by the system, and a larger one gives a return value that is not the size, which is `Err(Os)`.
- **Form.** Four new blocks, all in `macos.rs` (lines 110, 120, 141, 158), each directly under `#[allow(unsafe_code)]` with a `// SAFETY:` comment that names the conditions of its row in section 9. The three new files hold no `unsafe`. The foreign functions of the crate are the seven of 014 with `proc_listpgrppids` and `__error`: counted, nine.
- **Measured again**, without a signal, by `target/cr1-017/probe.py` (output `probe-1.txt`): six `sh -c 'read line'` in a group of the probe, each on a pipe that the probe holds. `proc_listpgrppids` into a buffer filled with a marker, with 0 to 256 bytes offered: 0 with `errno` 12 below 4 bytes; 1 id for 4 to 7 bytes, 2 for 8 to 11, 5 for 20 to 23, 6 for 24 and more; never a byte written beyond the size offered; the entries after the count untouched. So the size is in bytes and the return value is a number of ids. For 2 147 483 647 and for the group after all were collected: 0 with `errno` 0. `proc_pidinfo` with the short flavor: 0 with `errno` 12 for the sizes 0, 1 and 63; 64 for 64, 65 and 128, with exactly 64 bytes written. An ended member that is not collected: listed, `ESRCH` with `arg` 0, the status 5 with `arg` 1.

Nothing is left in doubt here, so I name no evidence that is still missing. Not checked: a process of another user in the group, and a sandbox, as in the design.

### 2. R3 and W2

Both hold. `macos.rs:86` has `const _: () = assert!(group_list::STATUS_ENDED == libc::SZOMB);`. Tried: with the constant changed to 4 the crate does not build on macOS (`evaluation panicked: assertion failed`). The block of `__error` makes that one call and writes one `c_int`, 0, through the pointer at once; the pointer is not kept and not read; its comment gives the reason of the specification. It is the only block beyond L2. That the block is needed and tested: with it taken out, five cases of the frozen target fail (4, 5, 7, 9, 10). See F5 for the sentence in `mod.rs`.

### 3. The rule of one look

Right. No finding but F3 and the first half of F4.

By reading: an error of a list or of an examination leaves through `?` and can never become `Ok(false)`; the first member returns at once, at a first or a later examination; an id found gone goes into a set, and only the first time asks for another round; an id found outside is skipped from then on, also one that was gone before; after 16 rounds that each asked for another the answer is `None`, which `look_at_group` maps to `Unsettled { group, lists: 16 }`. Nothing is kept between calls. The caller is not treated specially anywhere: it counts when the system shows it in the group (M6), and a unit test says so for the Linux reading.

The script interface of the unit tests cannot hide an order: the rule is deterministic, so every run of a real system is one sequence of answers, and the script gives the answers by the number of the list and by the number of the examination of each id.

My own model is `target/cr1-017/review_model.rs`, compiled for the run as a child module of `group.rs` through a `mod` declaration that was appended and taken out again with `git checkout`. It computes everything and starts nothing.

| Part | What | Result |
| --- | --- | --- |
| 1 | 400 000 generated scripts without a repeated id, the code through `look_at_group` against B1 to B7 written from the specification alone: the answer, the number of lists, the order of the examinations, the flags `first` | All agree. 60 461 yes, 303 341 no, 2 833 unsettled, 7 700 list errors, 25 665 examination errors; 3 458 scripts took 16 lists; in 256 081 an id was examined more than once |
| 1c | 100 000 scripts against the private `look` with a bound from 0 to 19 | All agree |
| 1b | 200 000 scripts with a repeated id | F3 |
| 2 | The list is one snapshot of the group (macOS); processes start, end, are collected and leave between any two steps; ids never come back | 300 000 looks: 97 742 no, none while a member was alive at the last list; 96 648 looks took more than one list. Busier worlds, 1 500 000 looks: 708 485 no, none wrong |
| 3 | The list is an ascending pass over every process (Linux), the world moves between two entries; ids only rise | 300 000 looks: 104 942 no, none wrong. Busier worlds, 1 500 000 looks: 990 825 no, none wrong |
| 3b | The same pass when a child may get an id below its parent | 0 wrong of 104 369; in busier worlds 6 wrong of 944 782. N6 allows them there; I did not check their shape |
| 4 | The same worlds under a rule with one list, to show that the check can fail | 24 197 of 98 617 no were wrong in the macOS model, 13 302 of 105 331 in the Linux model |

### 4. The Linux branch

Right by reading, LX1 to LX5. Findings F1, F2 and the second half of F4.

- **The stat line.** The fields are counted after the last `)` (`rposition`), split at ASCII whitespace with empty pieces dropped. The state is the first, the group the third (`nth(1)` after the first), the number of threads the eighteenth (`nth(14)` after the third): fields 3, 5 and 20. A command name with spaces, parentheses, line feeds or bytes that are no UTF-8 does not disturb it; the file is read as bytes. A content without `)`, one that ends at the `)`, fewer than eighteen fields, or a number that is not an optional `-` and 1 to 10 digits gives `None`, which is `Malformed` with the path of the file, for the line of any group: both numbers are parsed before the class is decided. A number of 10 digits with a sign always fits the `i64`. No index and no slice can panic: `get`, `checked_add`, `checked_sub`.
- **The class.** A negative group is gone; another group is outside; `X` and `x` are gone; `Z` is a member with two threads or more and gone otherwise; every other state is a member, so `T` and `t` are.
- **The pass.** The folder is read to its end into a `Vec` before anything is examined. Only the name of an entry is looked at; nothing of it is opened. A name that is no id is skipped. A folder that cannot be opened and an entry that cannot be read are `Read` with the path of the folder.
- **The examination.** `NotFound` and `ESRCH` are gone, `PermissionDenied` by its kind is outside, which covers `EPERM` and `EACCES`; anything else is `Read` with the path of the file. So an entry that disappears between the list and the read is gone and no error, exactly where LX3 says so.
- **`/proc/self`.** Read as a link, compared as bytes with the decimal text of `Pid::current()`, which is `std::process::id()`. A read that fails is `Read` with `<root>/self`; another target is `Foreign` with the same path.
- **D1: sound, and it holds LX1 as written.** `look_at_group` hands `true` to the first list of a call and `false` to every later one (held in part 1 of the model for all 400 000 scripts), and `list_round` checks the own view when the flag is set, before it lists. So the link is read once in a call, before the first list, and `src/sys/mod.rs` still gains exactly two functions. This also answers finding F17 of design review 2, which asked where “once” lives. A later list of the same look cannot miss what the first one guards unless `/proc` is mounted anew between two lists of one call, which LX1 does not ask to be seen: it says once.
- **D2: sound.** A name such as `0042` is 1 to 10 digits whose number is an id, which is what LX2 says, and the file examined is `42/stat`. A real `/proc` has no such name. See F3 for the one place where it shows.
- **D3: sound.** A negative return value, or a description that returns 0 or less, with an `errno` of 0 is `Err(Os)` with the error built from the number 0. Its text is odd (“Undefined error: 0”), and it is “cannot tell” and never “no”, which is all MA1 and MA3 ask.

None of the three contradicts the specification, and none needs the person.

`src/sys/linux.rs` adds two functions of one line each over `Path::new("/proc")` and `Pid::current()`. `src/sys/group_proc.rs` names no `/proc` path outside its tests. `src/sys/procfs.rs` is unchanged.

### 5. The `allow` on `Membership::Outside`

No finding. The sentence of `CLAUDE.md` is about the lint `async_fn_in_trait`. For other lints the crate already uses `#[allow(…, reason = "…")]` (`clock.rs`, rule L4 of 014), and this one has that form, on one variant, with a reason that is true.

It is needed. Tried: without it the lint of the crate fails on macOS (`variant Outside is never constructed`) and passes for the Linux target. So `#[expect]` cannot stand in its place: it would be unfulfilled on Linux. A condition by system may not be written in `group.rs` (L1).

A shape without the `allow` exists only when “outside” stops being a variant, for example an examination that answers an `Option` of two classes. Section 8 puts “the three classes of B2” into `group.rs`, and MA3 lets the macOS reading find nobody outside, so within what the specification binds there is none.

### 6. The texts of frozen case 14

Confirmed. `libc::kill` occurs once in the sources of the crate, in `src/sys/mod.rs`. `killpg`, `tgkill`, `pthread_kill`, `libc::raise`, `SIGSTOP` and `SIGCONT` occur nowhere. `src/group.rs`, `src/sys/group_proc.rs` and `src/sys/group_list.rs` each hold 0 times `unsafe_code`, 0 times `target_os`, 0 times `unsafe`, comments included. Each holds the text `cfg` once, in `#[cfg(test)]` of its test module. No `cfg!`, no `target_family`, no `cfg_attr` and no branch on `Platform::current()` is in them.

### 7. The code rules

They hold.

- No `unwrap`, `expect` or `panic` outside tests; `unwrap_or` only. No index and no slice that can panic. The arithmetic is checked or saturating: `checked_mul` for the bytes, `saturating_mul(2)` for the growth, `checked_add` and `checked_sub` in the parse; conversions go through `try_from`.
- `ProcessGroupError` is the enum of section 3, with its derives, its five texts and `#[source]` on `Read` and `Os`. The texts start in lower case, have no full stop and do not repeat the source. The sources that the code builds itself do the same.
- Nothing prints, nothing reads the time, nothing sleeps, no thread, no runtime, no `static`.
- `src/lib.rs` adds the module, the two names and one clause; no public item of 014 changed. `src/signal.rs`, `src/process.rs` and `src/sys/procfs.rs` are untouched, and so are `kill` and `kill_argument`.
- Outside `crates/pero-platform/` the diff holds the task folder, the eight frozen files and the section of this task in `docs/open-questions.md`, with its empty line before the next heading. No manifest and no `Cargo.lock`. No other crate calls the function.

### 8. The unit tests

All 20 cases of kind U exist, each with the starts and the expectations of `test-cases.md`: 15 to 22 and 48 to 50 in `group.rs`, 23 to 28 in `group_proc.rs`, 29 to 31 in `group_list.rs`; 39 tests with the further ones. They start no process, do not read the real `/proc`, use temporary folders, no network and no time.

I did not run the developer's 21 faults again. Mine are others, 47 in the three new files, one at a time by `target/cr1-017/faults.py` (output `faults-1.txt`), the file restored with `git checkout` and the tree clean before each; only the unit tests of this task ran on a changed tree, under an alarm that never fired.

| Faults | Result |
| --- | --- |
| 12 in the rule: a member at a second examination ignored; gone and then outside not kept outside; 17 lists; the flag `first` always or never; `Unsettled` with 15 lists or with another group; gone again asks for a round; reverse order; unsettled answered yes; a round that finds nothing new goes on | 11 caught. Not caught: `gone.remove` taken out, which changes nothing (F4) |
| 12 in the macOS helpers: a negative return read as an empty list; growth by four; the largest buffer halved; a first buffer of 32; the whole buffer read; a negative entry read as an id; a description that returns 0 not read by `errno`; a return above the size taken for a description; `ESRCH` a member; a written list refused for its `errno`; an entry of 0 ends the list; the status 4 | 11 caught by tests, the status by the build (R3) |
| 23 in the Linux reading: the group from field 4 or 6; the threads from field 19 or 21; the first `)`; `x` not gone; `Z` with three threads; `T` gone; a missing file, a denied permission or `ESRCH` an error; 9 or 11 digits; the own view by its beginning; a folder that cannot be listed as empty; the own view after the list; the threads of another group not parsed; wrong paths in `Read` and `Malformed`; `Foreign` as `Read`; only -1 gone; the list cut at the first name that is no id; the minus check taken out | 20 caught. Not caught: `ESRCH` (F1), the own view after the list (F2), and the minus check, which changes nothing (F4) |

Two faults in the new functions of `macos.rs`, against the frozen target of this task only (`glue.py`, output `glue-1.txt`): `errno` not cleared fails cases 4, 5, 7, 9 and 10; the class asked for the id of the process and not for the group fails cases 5, 9 and 12. No process was left after either.

No unit case is for one system. The one part that can be left out is case 25 (d), as root; it then writes its line to `std::io::stderr()` with `write_all` and goes on. On this Mac (user id 502) it ran, and the standard error of the unit run was empty: no case did not run.

### 9. Signals

Nothing in the diff sends a signal or could. The product code calls `proc_listpgrppids`, `proc_pidinfo` and `__error` on macOS and reads files on Linux. The unit tests start no process. The acceptance tests name no `kill`, `killpg`, `raise`, `Child::kill` or `start_kill`; every `Command` is `sh -c 'read line'`, the two scripts of cases 5 and 10, `python3`, `ps` or the test executable itself, and no script holds `kill`, `pkill` or `killall`.

## The review cases 32 to 40

| # | Result |
| --- | --- |
| 32 | Holds. No public module; two names re-exported and nothing else. The documentation of the function says all five things |
| 33 | Holds: point 3 |
| 34 | Holds: point 7 |
| 35 | Holds. Every start goes through `start` or `output`; every process but `ps` and the copy of the test executable carries a `pero-017-` name; the groups are those of Y3; every `Child::wait` follows `ended` for that child, in case 11 `empty` too; no blocking read but the output of `ps` |
| 36 | Holds. `report` is called in case 12 and twice in case 11, both under macOS and before the witness; on Linux every path of cases 8 and 11 that cannot run ends in `panic!`; the line is written with `write_all`; no `cfg(target_os)` |
| 37 | Holds: point 9 |
| 38 | Holds: points 1 and 2 |
| 39 | Holds: point 4 for Linux. macOS: a full buffer is asked again; `EPERM` is a member and `ESRCH` gone; another group is gone and not outside; a return value that is neither the size nor a failure is an error; no reading falls back to another source; what `mod.rs`, `macos.rs` and `linux.rs` gained only calls and converts |
| 40 | Holds. `notes.md` has the result of case 42, exit 0 twice, what was run from section 6, and the three looks of Y11 |

## What was run

Machine: macOS 27.3, arm64, the pinned toolchain, under load from other sessions. Outputs are under `target/cr1-017/`. Every test binary was started under `perl -e 'alarm shift; exec @ARGV'`; no alarm fired.

| Run | Result |
| --- | --- |
| `scripts/check.sh`, whole, on the committed tree (`check-1.txt`) | Exit 0, “all checks passed”: 2 242 passed, 0 failed. Its two lines “did not run” are of 134-config-sources |
| The unit test binary of `pero-platform`, twice (`unit-all-1.txt`, `unit-all-2.txt`) | 70 passed each time, 39 of them new; standard error empty |
| `platform_group_members`, eight runs (`acc-run-1.txt` to `-8.txt`) | 15 passed each time, in 1.46 to 1.60 seconds; standard error empty, no line “did not run” |
| The frozen target `platform` of 014 (`acc-platform.txt`) | 64 passed |
| `--test skeleton` (`acc-skeleton.txt`) | 43 passed |
| Case 42: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, twice, the second time after the crate was checked anew | Exit 0 both times |
| `cargo build --workspace --locked` | Exit 0 |
| `git diff --exit-code a8573764d837d6c3902ba03e297b67e5891f3949 HEAD -- tests/acceptance/tests/platform_group_members` | Empty |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | The 8 files of that folder and no other |

The targets of 014, the skeleton and the check ran only on the committed tree.

## Not checked

- Everything of Linux against a real `/proc`: `linux.rs`, the real folder and files behind acceptance cases 3 to 13, the Linux witness of case 11, and every point of section 13 of the specification.
- A process of another user in a group, a sandbox, and group 1, which was not probed.
- The developer's 21 seeded faults were not run again.
- The shape of the six wrong answers of part 3b of the model.

## For the person

Nothing. The assumptions D1 to D3 are sound and recorded.

## Signals, processes and what is left

- No signal was sent by any means: no `send_signal`, no `libc::kill`, `killpg` or `raise`, no `Child::kill`, no `kill`, `pkill` or `killall` in a command, not with signal 0. The probe and the drivers set no time limit that ends a process; every process that could hang carried its own alarm, and none fired. The prototype of the design was not built or run.
- The probe started six `sh -c 'read line' pero-017-cr1-probe` on pipes that it held, closed the pipes and collected all six.
- After every run of a target that starts children, and at the end, `pgrep -fl 'pero-017|platform_group_members|/out/pero_platform-'` printed nothing and exited with 1.
- The source tree is at its committed state: `git diff HEAD -- crates tests` is empty.
- Left under the worktree, ignored by git, removable with `cargo clean`: `target/cr1-017/`, 884 KB, with `probe.py`, `review_model.rs`, `faults.py`, `glue.py`, `run_changed.sh` and the outputs named above. Nothing in the system temp directory, and nothing that only `rm` can delete.
