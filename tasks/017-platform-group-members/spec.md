# 017-platform-group-members: specification

Design iteration 1, 2026-12-29. Crate: `crates/pero-platform`. Depends on 014-platform (merged). 122-wrapper-grace-group waits for this task, and 300-assembly waits for 122.

Read section 6, “Process safety”, before you run anything of this task.

## 1. Scope

The board line: a function of `pero-platform` that tells whether a process group still has members, on Linux and on macOS, so that the wrapper can wait for every process of a step after the termination signal and not only for its shell. It was asked for by finding F1 of design review 1 of 120-wrapper-run; what the wrapper needs is in section 10.2 of `tasks/120-wrapper-run/spec.md`.

In scope:

- One public function, `process_group_has_members`, and its error type `ProcessGroupError`.
- Its two readings: the group list of macOS, and `/proc` on Linux.
- The statements that 122 may cite (section 5), and the answer to the two gaps of finding F18 of design review 2 of 120 (section 10).

Out of scope:

- Any change of the wrapper. 122 calls the function and decides what follows from each answer.
- Any signal. The function only reads, and this task adds no call of `kill` and changes none of the code of `send_signal`.
- A list of the members, their ids or their number. The wrapper needs yes or no.
- A change of `process_start` or `process_is_alive`. They keep limit K-L8 of 120 (section 11, K2).
- Processes that left the group, containers, and anything from `docs/later.md`.

## 2. Decisions

- D1. **One question, three answers.** `process_group_has_members(group) -> Result<bool, ProcessGroupError>`: yes, no, or an error that means “cannot tell” and never “no”. This is the shape of `process_start` (014 PS7) and what 120 asks for (10.2, “The question”). A caller tells the three apart by the type.
- D2. **The argument is `Pid`.** 014 defines it as “the id of a process, or of the process group that this process leads”, and `SignalTarget::Group(Pid)` already takes a group id in that type; 122 holds the id of the shell it started as a `Pid` and gives the same value to both. `Pid` cannot hold 0 or a negative number. It can hold 1, and that is harmless here: the function only reads, and for group 1 it answers as for any other. The refusal of id 1 belongs to the one function that signals (014 SG3) and stays there. A second id type that excludes 1 would have to be converted back for `send_signal` and would protect nothing.
- D3. **It only reads.** No signal is sent, signal 0 included, so `send_signal` stays the one place of the workspace that calls `kill` (120, 10.2 and 5.9). A read is possible on both systems, so the question “which ids can reach `kill`” does not arise. `kill(-G, 0)` could not answer anyway: it answers “exists” for a group whose only member is an ended leader that is not collected (014 SG4).
- D4. **A member** is a process whose process group is G when the system describes it and that has not ended (120, 10.2; the line of 014 PS5). The cases are statements M1 to M8. A program whose first thread has ended while another runs counts, which is what 120 asks for (K-L8).
- D5. **One look is “list, examine, list again”.** One list is not enough: a member can start a child and end between the moment a list is taken and the moment the listed process is examined, and the child is then on no list. Measured on macOS with a pause after the list, which stands for a look that the system interrupts and for the Linux pass, which takes milliseconds: a look with one list answered “no” for a group that had a member in 18 to 23 of about 40 looks and in 89 of 163; with a further list after every such process it never did, in 22 000 looks with such a pause and in 1.6 million without, of which 13 000 and 330 000 ran the rule exactly as B1 to B6 have it (`notes.md`). So whenever an examined process turns out to have been of the group, or possibly of the group, and to be no member now, the look takes another list. The rule is the same on both systems and is written once, outside `src/sys/`.
- D6. **macOS reads the group list.** `proc_listpgrppids` gives the ids of the group in one call, and `proc_pidinfo` with the flavor `PROC_PIDT_SHORTBSDINFO` describes each. The short flavor is used because the system gives it for a process of another user too (measured for 260 processes), while the flavor that `process_start` uses is refused for them (014 PS6). The list call reports a failure as 0, which is also its answer for an empty group, so `errno` is cleared before the call and read after it (measured, and read in the source of the library).
- D7. **Linux reads `/proc`.** No call lists a group there. One pass over the process folders gives the group and the state of every process (fields 5 and 3 of `/proc/<pid>/stat`), and field 20, the number of threads, tells an ended process from a program whose first thread has ended. Rejected: `kill(-G, 0)` (D3); `getpgid` for every id as a filter, which is one more foreign call per process and tells nothing about the state; making the wrapper a subreaper, which changes who collects the processes of a step and is no read; reading the last process id from `/proc/loadavg` to learn that nothing was started during the pass, which rests on a number that containers replace.
- D8. **A failure is “cannot tell”.** Whatever cannot be read or parsed is an error with the path or the cause, never `Ok(false)`: a system that cannot answer is not taken for an empty group (014 PS7). Two things are no failure: a process that ended while the look was under way, and a process that Linux hides from the caller (120, 10.2: “it does not count, and the function does not fail because of it”).
- D9. **A look is bounded.** At most 16 lists. When the processes keep changing for that long, the answer is the error `Unsettled`, which is “cannot tell”. The caller asks again at its next look.
- D10. **Synchronous, in place, and never in the daemon.** The function is a plain `fn`: it waits for nothing but the answers of the system, takes no clock and needs no runtime. On macOS a look costs some tens of microseconds. On Linux it reads one small generated file for every process of the machine, some milliseconds for a thousand processes, which is acceptable for a look that happens a few times during the stop of one step and must never become something an idle daemon does (concept, “Goal”: the lightness budget; 120, 10.2). The caller owns the thread: the wrapper calls it in place or through `spawn_blocking` (CLAUDE.md, “Async runtime”), and nothing in the daemon calls it.
- D11. **No new dependency.** `libc` is already a dependency of the crate and declares everything needed. Two foreign functions are new, both on macOS: `proc_listpgrppids`, and `__error` to clear `errno`. `proc_pidinfo` gets a second flavor. Linux needs no foreign call (CLAUDE.md, “Dependencies”, “Platform module”).
- D12. **Both branches are tested on both systems as far as that goes** (CLAUDE.md, “Platform module”; 014 L5). The rule of the look takes its two steps as arguments. The Linux reading takes the folder and the own id as arguments. The macOS classification and the growth of the list buffer are written over plain values. So every unit test runs on Linux and on macOS, and only the two real readings wait for their system.
- D13. **The tests of this task send no signal by any means.** Not `send_signal`, not `kill` in a command, not `Child::kill`. Every process that a test starts waits on a pipe that the test holds and ends when the test lets go of it or dies (section 6). This is stricter than 014, whose tests signal a child they hold, and it costs nothing: all acceptance cases were tried this way (section 7).
- D14. **Compatible with later features.** `docs/later.md` stops a container by its name, not by a process group, so nothing here stands in its way, and nothing is built for it.

## 3. Interface

Public, reached from the crate root as `pero_platform::process_group_has_members` and `pero_platform::ProcessGroupError`. The crate keeps no public module. Derives are listed in full.

```rust
/// Whether the process group with this id has a member that has not ended.
///
/// One look at the system: `Ok(true)` when a member was seen during the call, `Ok(false)` when
/// none was found, and an error when the system could not tell. An error never means "no".
/// The function only reads: it sends no signal and changes nothing.
pub fn process_group_has_members(group: Pid) -> Result<bool, ProcessGroupError>;

#[derive(Debug, thiserror::Error)]
pub enum ProcessGroupError {
    /// Linux: a file or a folder of `/proc` cannot be read.
    #[error("cannot read {} to look at process group {group}", path.display())]
    Read { group: Pid, path: std::path::PathBuf, #[source] source: std::io::Error },
    /// Linux: a file of `/proc` does not hold what is expected.
    #[error("cannot parse {} to look at process group {group}", path.display())]
    Malformed { group: Pid, path: std::path::PathBuf },
    /// Linux: `/proc` is not the list of the processes that the caller lives among.
    #[error("cannot look at process group {group}: {} does not show the calling process", path.display())]
    Foreign { group: Pid, path: std::path::PathBuf },
    /// macOS: the system refused to list the group or to describe a process of it.
    #[error("the system cannot describe process group {group}")]
    Os { group: Pid, #[source] source: std::io::Error },
    /// The processes kept changing for as many lists as a look takes at most.
    #[error("cannot tell whether process group {group} has members: the processes kept changing during {lists} lists")]
    Unsettled { group: Pid, lists: u32 },
}
```

`Pid` is the type of 014, unchanged. The enum is not `#[non_exhaustive]` (CLAUDE.md, “Errors”). Every field is public, as the fields of an enum variant are, so a test of 122 can build any variant to script “cannot tell”.

The number of lists of one look is a private constant of the crate with the value 16.

## 4. Behaviour

G is the argument `group`. “The system describes a process” means the one read of B2 for that process.

### General

- G1. `process_group_has_members` and `ProcessGroupError` are reached from the crate root. The crate has no public module (014 G1).
- G2. The function never panics, whatever its argument and whatever the system answers (014 G2).
- G3. `ProcessGroupError` implements `std::error::Error`, `Send`, `Sync` and `'static`. Its `Display` text is the one of section 3, with the path written by `Path::display()`. `Error::source()` is `Some` for `Read` and `Os` and `None` for the other three, and the message does not repeat the source.
- G4. Nothing is remembered between calls: every call asks the system again (014 G4). The function has no state, so calls on several threads at the same time do not disturb each other.
- G5. The function only reads. It sends no signal, the signal 0 included, changes the state of no process and writes no file. After this task the crate still calls `kill` at one place, the function of `src/sys/mod.rs` that `send_signal` uses.
- G6. The function is synchronous. It reads no clock, does not sleep and needs no runtime. It returns after at most 16 lists (B6).

### The answers

- A1. `Ok(true)`: during the call the system showed a member of G (M1).
- A2. `Ok(false)`: the look ended by B5 without a member.
- A3. `Err(_)`: the function cannot tell. No failure of the system, no source that cannot be read or parsed, and no look that did not settle is ever answered with `Ok(false)`.
- A4. For an id that no process group has, the answer is `Ok(false)`. That holds for 2 147 483 647, which neither system gives out, and for the id of a running process that leads no group.

### Who is a member

- M1. A member of G is a process whose process group id is G at the moment the system describes it, and that has not ended. Who started it, who its parent is now, and whether the process with the id G still exists play no part.
- M2. A process counts whatever it is doing: running, sleeping, blocked, or stopped by a stop signal or by a tracer.
- M3. A process that has ended and waits to be collected by its parent is no member. That holds for the leader, the process with the id G, as for any other: a group whose only process is an ended leader that its parent holds has no member.
- M4. A process that is in another group is no member, whoever started it: one that left G with `setsid`, `setpgid` or job control, and every process it starts afterwards.
- M5. A program whose first thread has ended while another of its threads runs is a member.
- M6. The calling process is a member of its own group.
- M7. A process of another user counts wherever the system shows the caller which group it is in. On macOS it also counts when the system lists it for G and refuses to describe it. On Linux a process that `/proc` hides from the caller (mount option `hidepid`) does not count, and the function does not fail because of it.
- M8. On Linux every id is the one that the `/proc` of the caller shows, which is the view of the caller’s process id namespace. A process in a namespace below it counts when that view shows it in G.

How each system shows these states is in the two tables of “macOS” and “Linux” below.

### One look

- B1. A look is a sequence of rounds, at most 16. A round takes one list of process ids from the system (MA1, LX2) and then examines, in the order of the list, every listed id that no earlier round of the same call has examined. An id is examined at most once in a call.
- B2. An examination is one read of the system for one id (MA3, LX3). It gives one of three classes:
  - **member**: a member of G by M1 to M8.
  - **outside**: the system described the process with another group, or hides it (M7). It is never part of the answer.
  - **gone**: the process was of G, or may have been, and is no member now. That is a process of G that has ended; a process that could not be described because it ended or was collected after it was listed, whose group can no longer be known; and, on macOS, a process that was listed for G and is described with another group.
- B3. The first member ends the call with `Ok(true)`. Nothing is listed or examined after it.
- B4. A round in which at least one examined id was gone is followed by another round.
- B5. A round in which no examined id was gone ends the call with `Ok(false)`. That includes a round whose list is empty and a round whose list holds no id that was not examined before.
- B6. When the 16th round ends by B4, the result is `Err(ProcessGroupError::Unsettled { group, lists: 16 })`.
- B7. An error of a list or of an examination ends the call with that error at once.
- B8. What follows. A look that meets no gone process takes one list: on macOS for a group that does not exist, on Linux when the group has no process and no process of the machine ended during the pass. A group whose only process is the ended leader that the caller holds takes two lists: the leader is gone in the first round, and the second list brings nothing new. A group with a member is answered in the round that first examines a member.

### macOS

- MA1. **The list** is what `proc_listpgrppids(G, buffer, size)` writes: `buffer` holds entries of 32 bits, all zero before the call, and `size` is the length of the buffer in bytes. The first buffer has 64 entries. `errno` is set to 0 directly before the call, and nothing runs between that, the call and the reading of `errno`. With r the return value:
  - r < 0: `Err(Os { group, source })` with the error of `errno`.
  - r = 0 and `errno` is 0: the list is empty.
  - r = 0 and `errno` is not 0: `Err(Os { group, source })` with that error. The library reports every failure of the system call this way.
  - 0 < r < the number of entries of the buffer: the list is the first r entries.
  - r ≥ the number of entries: the list may be cut, so the call is made again with a buffer of twice the size. A full buffer is never taken for the whole list. When a buffer of 131 072 entries is full too, the result is `Err(Os { group, source })` with a source that says that the system lists that many processes or more.
- MA2. Of the entries, those from 1 to 2 147 483 647 are the ids of the list, in the order of the buffer; any other entry is skipped. The order of the entries means nothing.
- MA3. **The examination** of an id is `proc_pidinfo(id, PROC_PIDT_SHORTBSDINFO, 0, &mut info, size)` for one `proc_bsdshortinfo`. With w the return value:
  - w equals the size of the structure, `pbsi_pgid` is G and `pbsi_status` is not `SZOMB`: member.
  - w equals the size, `pbsi_pgid` is G and `pbsi_status` is `SZOMB`: gone.
  - w equals the size and `pbsi_pgid` is not G: gone. The process was listed for G and has left it.
  - w ≤ 0 and `errno` is `ESRCH`: gone. This is what the system answers for a process that has ended and is not collected, and for one that is gone.
  - w ≤ 0 and `errno` is `EPERM`: member (M7).
  - w ≤ 0 with any other error, or 0 < w < the size: `Err(Os { group, source })`.
- MA4. The macOS reading uses nothing else: no `/proc`, no `sysctl` and no signal. It gives no `Read`, `Malformed` or `Foreign` error.

| A process whose group is G | What macOS shows | Class |
| --- | --- | --- |
| Runs or sleeps | Listed; status `SRUN` (2) | member |
| Stopped by a stop signal | Listed; status `SSTOP` (4) | member |
| Its first thread has ended, another runs | Listed; status `SRUN`; one thread | member |
| Ended, not collected | Listed; `ESRCH` | gone |
| Ended and collected | Not listed | none |
| Left the group | Not listed for G | none |

The first four rows and the last two were measured (`notes.md`); that a process of another user is listed for a group it is in was read in the source of the system and not measured.

### Linux

`root` is `/proc`. The reading is written against a folder that is given to it (section 8), so everything below except the word `/proc` itself is tested on both systems.

- LX1. **Before the first list**, once in a call, `root/self` is read as a symbolic link. When that fails, the result is `Err(Read { group, path, source })` with `path` = `root/self`: this is the answer on a system without `/proc`. When the target of the link is not the decimal text of the id of the calling process, the result is `Err(Foreign { group, path })` with the same path: this `/proc` shows other processes than the ones the caller lives among, for example the `/proc` of another process id namespace.
- LX2. **The list** is the names of the entries of `root` that consist of 1 to 10 ASCII digits and whose number is from 1 to 2 147 483 647, as ids, in the order in which the folder gives them. Every other name is skipped and nothing of it is opened. The folder is read to its end before any id is examined. When the folder cannot be opened or an entry cannot be read, the result is `Err(Read { group, path, source })` with `path` = `root`.
- LX3. **The examination** of an id reads the file `root/<id>/stat` whole, as bytes:
  - The file or its folder does not exist, or the read reports “no such process” (`ESRCH`): gone.
  - Permission is denied: outside (M7).
  - Any other failure: `Err(Read { group, path, source })` with the path of the file.
- LX4. **The fields** are counted after the last `)` of the content, because the second field is the command name in parentheses and may itself hold spaces and parentheses (014 PS8). They are separated by ASCII whitespace. Three are used: the first after the `)`, which is the state, field 3; the third, the process group, field 5; and the eighteenth, the number of threads, field 20. The process group and the number of threads must each be an optional `-` followed by 1 to 10 ASCII digits, which always fits a signed number of 64 bits. A content without `)`, with fewer than eighteen fields after it, or with other characters in one of the two numbers gives `Err(Malformed { group, path })` with the path of the file. This holds for the file of every process, not only for those of G.
- LX5. **The class**, by the first rule that fits:
  1. The process group is negative: gone. The system writes -1 for a process that it is removing, and its group can no longer be known.
  2. The process group is not G: outside.
  3. The state is `X` or `x`: gone.
  4. The state is `Z`: member when the number of threads is 2 or more (M5), gone otherwise (M3).
  5. Any other state: member.
- LX6. The Linux reading uses nothing else: no other file of `/proc`, no foreign call and no signal. It gives no `Os` error.

| A process whose group is G | What `/proc/<id>/stat` shows | Class |
| --- | --- | --- |
| Runs, sleeps or is blocked | State `R`, `S`, `D`, `I` | member |
| Stopped by a stop signal or a tracer | State `T`, `t` | member |
| Its first thread has ended, another runs | State `Z`, 2 threads or more | member |
| Ended, not collected | State `Z`, 1 thread | gone |
| Being removed | State `X` or `x`, or the group -1 | gone |
| Ended and collected | No folder | gone, when it was listed |
| Left the group | Another group | outside |
| Hidden from the caller | Not listed, or permission denied | outside |

Every row of this table comes from the documentation of `proc(5)` and from reading the source of the kernel. Nothing of it was run (section 13).

### Cost

- C1. macOS, measured on the machine of this loop with about 700 processes: 21 to 22 microseconds for a group with a running member, 39 to 42 for a group whose only process is the ended, held leader, which takes two lists. The cost does not depend on the number of processes of the machine.
- C2. Linux, per call: one link read; per round one read of the folder `/proc`; one open, read and close of a `stat` file for every process of the machine in the first round, and in a later round only for the ids that are new. Estimated at about 10 microseconds for a process, so some milliseconds for a thousand processes and some tens of milliseconds for ten thousand. Not measured.
- C3. Memory: the ids examined in this call and one list, a few bytes for each process of the machine, freed when the call returns.
- C4. The function is for a look that a wrapper takes a few times while it stops one step. Nothing that runs in the daemon calls it, and nothing calls it on a timer of an idle process. This task adds no caller at all.

### Workspace

- W1. No manifest changes: not the one of the crate, not the root `Cargo.toml`, not `tests/acceptance/Cargo.toml`. `Cargo.lock` does not change. The frozen cases 76 and 77 of 014 keep passing.
- W2. The source keeps rules L1 to L6 of 014 and the rules of section 8.
- W3. `scripts/check.sh` passes on Linux and on macOS.
- W4. The lint of the whole workspace passes for the other system too, with the command and the three roles of 014 W5 (test case 42).

## 5. What 122 may rely on

N1 to N8 are statements that 122 may cite. N9 to N12 say what it may not rely on.

- N1. **Three answers** (A1 to A3). An error is “unknown”. What the wrapper does then is 122’s decision; 120 proposes the behaviour it has today (its S9).
- N2. **The call is safe for any `Pid`.** It reads (G5). It can be called before, between and after signals, on any thread.
- N3. **A look is a look at one moment.** `Ok(true)` says that a member was seen during the call; it may have ended since. `Ok(false)` says that none was found; N4 to N7 say what that is worth.
- N4. **The ended leader that the caller holds does not keep its group alive** (M3), on both systems. A process that left the group does not either (M4), and the wrapper does not wait for it (120, K-L2).
- N5. **`Ok(false)` on macOS is exact.** The list is one snapshot that the system takes of the group. Unless a process id was given out twice during the call, and unless a process joined the group from outside (N10), the group had no member at the moment of the last list and has none when the call returns.
- N6. **`Ok(false)` on Linux is exact but for one narrow case.** The pass over `/proc` is not one moment, and the rule of B4 closes the gap that this leaves, with one exception: a member starts a child that gets a lower process id than its own, and that member then ends and is collected, all within the part of a single pass in which the folder read moves from the one id to the other, well under a millisecond for a thousand processes. A child has a lower id than its parent only after the id counter of the system has wrapped around. The proof is in section 10.
- N7. **A group without a member stays without one** as long as nobody joins it from outside: only a member can add a member, by starting a process. So after `Ok(false)` under N5, no later look can find a member, on either system, unless N10 happens.
- N8. **The cost** is C1 and C2, and the call blocks its thread for that long and no longer (G6). On Linux it is milliseconds: a few looks during one stop, one a second as 120 proposes, are what it is made for.
- N9. **Not: the id after the leader is collected.** While the caller holds the ended leader, the id G cannot be given to another process or group. After the leader is collected and the last member has ended, the system may give G to a new process, and a later look would answer for that one. 122 asks only while it holds the shell (120, D2).
- N10. **Not: that nobody joins.** A process of the same session may move itself into G with `setpgid` for as long as the group exists, and the group exists while its ended leader is held: measured on macOS, where a process that the test started into such a group was accepted, and the look turned from `Ok(false)` to `Ok(true)`; the same is expected on Linux from reading. Every step of one daemon is in the session of that daemon unless it calls `setsid`. No ordinary program joins a foreign group; a look cannot exclude it.
- N11. **Not: a process that changes its group during the call on Linux.** A member that starts a child and then leaves G, between the pass and its own examination, is seen as outside, and the child is on no list. On macOS the same process is gone by MA3, and the next list brings the child.
- N12. **Not: an answer under every load.** When processes end during each of 16 lists, the answer is `Unsettled` (B6). On macOS only processes of G count for that; on Linux any process of the machine does, because the group of a process that is gone cannot be known. With the looks of 122 a second apart this passes by itself; the grace bounds the wait in any case.

A proposal for 122, which decides: before the wrapper collects the shell after `Ok(false)`, it sends one more `Kill→Group`. On an empty group that is no event. On Linux a signal for a group cannot miss a process that is being started (014 SG4), so it closes the case of N6; on macOS the look is exact (N5). Together this closes K-L10 of 120 on both systems. The price is that the survivor of N6, if there ever is one, gets no grace.

## 6. Process safety

This task reads and signals nothing. The crate it changes holds `send_signal`, and its tests start real processes. A call of `pero_platform::send_signal`, or of `kill` in any form, with the id 0, 1, -1 or a negative id that is not a group you started yourself reaches every process of the account or a foreign group. These rules bind the acceptance test author, the developer, the reviewers and the integration tester of this task, and anyone who experiments with its code. A breach is a P0 finding. Section 6 of `tasks/120-wrapper-run/spec.md` (X1 to X11) holds here too; what follows repeats what this task needs of it and adds its own.

- Y1. **No test of this task sends a signal, by any means.** No unit test and no acceptance test calls `send_signal`, `Child::kill` or any other function that signals, and none runs `kill`, `pkill`, `killall` or a script that contains them. No command of a test contains them either.
- Y2. **The product code of this task calls nothing that signals.** The diff adds no call of `kill` and does not touch `src/signal.rs` or the functions `kill` and `kill_argument` of `src/sys/mod.rs`. The reviewer checks this by reading (case 37), and a frozen acceptance case counts the calls (case 14).
- Y3. **Which groups a test looks at.** The group of a child that the test started; the group of the test process itself; a group whose id a child of the test printed, used for looking only; and 2 147 483 647. Never group 1, and never an id that was computed.
- Y4. **Everything a test starts ends by itself.** Every process that a test starts waits for the end of a pipe whose only writing end the test holds, or ends at once. It ends when the test lets go of the pipe, and it ends when the test process dies in any way, because the system then closes the pipe. Nothing waits for a signal. The one exception is the chain of case 10, which holds no pipe that it waits on and ends after 300 short processes, in 1.2 seconds as measured. So after the end of a test process, nothing that it started is left for longer than 30 seconds, and usually for no longer than a moment.
- Y5. **One place starts processes.** In the acceptance target every process is started through one helper of its support module, which holds one lock for the time of the start. The reason: on macOS `std` makes a pipe and marks it close-on-exec in two steps, so a process that another thread starts in between would inherit the writing end of a foreign pipe, and two children could then keep each other waiting for ever. With the lock no start can fall between the two steps of another.
- Y6. **Unit tests start no process.** They drive the rule of the look with scripted lists, the Linux reading with a folder that the test fills, and the macOS helpers with plain values.
- Y7. **A test waits only for an event,** through `pero_acceptance::wait_for`, whose watchdog of 60 seconds only ends a failing test: a line that a child prints, the end of a pipe, a process that `process_start` no longer shows as running, an answer of the function under test. No test sleeps or reads the time.
- Y8. **Mutants and unfinished code.** The code of this task cannot signal, so its unit tests may run on a tree whose `src/group.rs` or whose new functions of `src/sys/` are changed by hand or by a mutation run. Nobody runs any test on a tree in which `src/signal.rs`, or the functions `kill` and `kill_argument` of `src/sys/mod.rs`, are changed: the tests of 014 and of 120 signal for real (120, X7).
- Y9. **Prototypes and experiments.** Code that anyone runs while working on this task looks only at groups that it started itself and at its own group. If it signals at all, then only a child that it started and holds, by the id that the system gave back for that child. Its children end by themselves within seconds. Its files go under `target/`.
- Y10. **In the shell: never `kill`, `pkill` or `killall`,** not with signal 0 either. To look, use `pgrep` or `ps -p`. Other sessions build and test on the same machine; their processes are left alone.
- Y11. **Leftovers.** After a run of the tests of this task, these three looks find nothing that the session started:

  ```
  pgrep -fl pero-017
  pgrep -fl platform_group_members
  pgrep -fl "/out/pero_platform-"
  ```

  The first finds every process that a test starts: each carries a name that begins with `pero-017-` in its command line. The second finds the acceptance test binary and the copy of it that case 7 starts. The third finds the unit test binary of the crate; on this toolchain test binaries lie under `target/debug/build/<package>/<hash>/out/`. A process that is left is a finding: its id and its command line go to `notes.md` or to the integration report, and it is not signalled; a person ends it. After a run in which a test failed on the watchdog, the session looks before it starts another run.

## 7. How it is tested

- **The rule of the look** (B1 to B8): unit tests with scripted lists and scripted classes. They count the lists and the examinations, so a rule that lists once too often or once too seldom fails.
- **The Linux reading** (LX1 to LX5): unit tests over stat lines as text, and over a folder that the test builds in a temporary directory, on both systems. The real `/proc` is used only by the last five lines of the Linux branch.
- **The macOS reading** (MA1 to MA3): the classification and the growth of the buffer as unit tests over plain values, on both systems; the two foreign calls by the acceptance tests on macOS.
- **Real processes**: acceptance tests in a new target, `tests/acceptance/tests/platform_group_members/`. They need the states that 120 names (10.2, “Its tests”) and the two of finding F18: a running leader; the ended leader that the test holds, alone; the ended, held leader with another member that runs; a group that is collected; the id 2 147 483 647; and a chain of processes in which each starts the next and ends.
- **Tried.** The eleven acceptance cases 3 to 13 were written out and run on macOS against the prototype, with `sh` and with `/bin/dash` in the place of `sh`, without any signal. After one fault of the test code itself was fixed (how case 7 reads the line of its helper), every run passed, in 1.4 to 1.5 seconds with `sh` and 0.7 to 0.8 with `dash`, and left no process (`notes.md`). The Linux reading of the prototype passed its checks over a folder on macOS and the lint for `x86_64-unknown-linux-gnu`. Not tried: the lock of Y5, and anything on Linux.
- **No real-process test for a stopped member.** Stopping a process needs a signal, and a stopped process does not end by itself (Y1, Y4). The state is covered by a unit test of the Linux reading (state `T`), by the reviewer (case 39), and by the measurement of the prototype on macOS.
- **The other system, before the push.** The developer works on macOS, and the first Linux run is the pull request check. The Linux branch is type-checked and linted on the Mac with the command of 014 W5 (case 42). What can fail only on the runner is the real `/proc`: section 13 lists it with the case that checks each point first. No case runs on one system only, so none passes on the other system without having run: every unit test runs on both, every acceptance case runs the same code on both, and case 11, the only one with a branch, has a witness for each system.
- **A case that cannot run says so.** An acceptance case that cannot establish what it needs, for example because `python3` is missing, writes one line to standard error and passes:

  ```
  platform_group_members: case <number> did not run: <reason>
  ```

  The line is written to `std::io::stderr()` directly, with `write_all` on the locked handle, and not with `eprintln!`: the test harness captures what the print macros write and shows it only for a failing test, so such a line would be a silent pass (measured on the pinned toolchain). The integration tester collects these lines (case 44), and the developer who publishes reads them in the log of the Linux job (case 46). The acceptance crate uses no `cfg(target_os)`: a case that expects different things branches on `Platform::current()`.

## 8. The crate

The files. The file `src/group.rs`, which holds the rule of the look outside `src/sys/`, and the conditions of compilation are binding; the names of private items are suggestions.

| File | Change |
| --- | --- |
| `src/group.rs`, new | `ProcessGroupError`, `process_group_has_members`, the three classes of B2, and the rule of B1 to B7 as a private function that takes the list and the examination as arguments. No `unsafe_code` and no `target_os` in it (014 L1) |
| `src/lib.rs` | The module, the two re-exports, one more clause in the crate documentation |
| `src/sys/mod.rs` | Two safe functions for `group.rs`, the list and the examination, which call the module of the system. The growth of the list buffer (MA1) and the classification of MA3, written over plain values and compiled under `cfg(any(target_os = "macos", test))` |
| `src/sys/macos.rs` | The three foreign calls of section 9 |
| `src/sys/linux.rs` | The list and the examination over `Path::new("/proc")` and `Pid::current()` |
| `src/sys/procfs.rs` | LX1 to LX5 over a folder and an own id that are given to it; the module is already compiled under `cfg(any(target_os = "linux", test))` |

Rules, in addition to L1 to L6 of 014:

- R1. The rule of the look is outside `src/sys/` and knows no system: it takes a function that lists and a function that examines, so unit tests script both.
- R2. The Linux reading takes the folder and the own id as arguments. Nothing in `src/sys/procfs.rs` names `/proc` as a path to read, outside its tests and comments.
- R3. The part of MA1 that decides from a return value, an `errno` and a buffer size what happens next, and the part of MA3 that decides the class from a description or an `errno`, are functions over plain values. They use no item that `libc` has only for macOS, so they compile for the tests on Linux.
- R4. Every function that `src/sys/` gives to the rest of the crate is safe (014 L2).

A sketch of the private shape, not binding:

```rust
// src/group.rs
pub(crate) enum Membership { Member, Outside, Gone }

fn look<E>(
    max_lists: u32,
    list: impl FnMut() -> Result<Vec<Pid>, E>,
    examine: impl FnMut(Pid) -> Result<Membership, E>,
) -> Result<Option<bool>, E>;   // None: not settled after max_lists

// src/sys/procfs.rs
pub(super) fn check_own_view(proc_root: &Path, own: Pid, group: Pid) -> Result<(), ProcessGroupError>;
pub(super) fn list_processes(proc_root: &Path, group: Pid) -> Result<Vec<Pid>, ProcessGroupError>;
pub(super) fn examine_process(proc_root: &Path, pid: Pid, group: Pid) -> Result<Membership, ProcessGroupError>;
```

Notes for the developer; the reviewer checks them by reading:

- `proc_listpgrppids` returns a number of ids, not of bytes (measured: 5 for five processes), while its size argument is in bytes. `proc_listpids` returns bytes; it is not used.
- There is no call that asks for the size first. With a null pointer for the buffer the system answers with a bound for all processes of the machine (measured: 702 to 710 with about 690 processes), not with the size of the group. A group that grows between two calls is covered by the one rule of MA1: a full buffer is asked again.
- The system writes at most as many entries as the machine has processes, plus 20 (read in its source), so the growth of MA1 ends long before 131 072.
- Both calls were made as an ordinary user, with no right beyond that: for the own groups, and with the short flavor also for processes of other users.
- The buffer of the list is allocated before `errno` is cleared, so that the allocation cannot set it.
- Use the flavor `PROC_PIDT_SHORTBSDINFO`, not `PROC_PIDTBSDINFO`: the long one is refused for a process of another user.
- On this macOS an ended process that is not collected is answered with `ESRCH` by both flavors and was never seen with the status `SZOMB` (section 11, K1). Keep both rules of MA3.
- Read `stat` with `std::fs::read`, as bytes: a command name need not be UTF-8.
- `std::fs::read_dir` gives its entries one by one; collect the ids first (LX2).
- No `unwrap`, `expect` or `panic` outside tests; conversions between integer types go through `try_from`.
- Acceptance case 14 searches the source of the crate as text. Outside the one existing call, no file under `src/` holds the text `libc::kill`, and none holds `killpg`, `tgkill`, `pthread_kill`, `libc::raise`, `SIGSTOP` or `SIGCONT`, in comments and tests included. Write “a stop signal” in a comment.

## 9. Dependencies and foreign calls

No dependency is added, to the crate or to the workspace, and no feature is turned on. The acceptance tests use `pero-platform`, `tempfile` and the harness of the acceptance crate (`pero_acceptance::wait_for`), all of which the acceptance crate already has. Case 11 starts `python3` when the machine has it; that is a program of the machine, not a dependency, and the case reports when it is missing.

The foreign functions of the crate were seven (014, section 9). They become nine, all from `libc`: `proc_listpgrppids` and `__error` are new, both on macOS only, and `proc_pidinfo` is called with a second flavor. The declarations, as `libc` 0.2.192 has them:

```rust
pub fn proc_listpgrppids(pgrpid: pid_t, buffer: *mut c_void, buffersize: c_int) -> c_int;
pub fn proc_pidinfo(pid: c_int, flavor: c_int, arg: u64, buffer: *mut c_void, buffersize: c_int) -> c_int;
pub fn __error() -> *mut c_int;
pub const PROC_PIDT_SHORTBSDINFO: c_int = 13;
pub const SZOMB: u32 = 5;
pub struct proc_bsdshortinfo { pub pbsi_pid: u32, pub pbsi_ppid: u32, pub pbsi_pgid: u32, pub pbsi_status: u32, /* … */ }
```

`size_of::<proc_bsdshortinfo>()` is 64 (measured).

### What makes each foreign call sound

The three conditions that 014 states for all its calls hold for these too: every pointer points into a local value that lives until the call has returned, and none is kept; a buffer that a call fills is filled with zeros before the call and read afterwards as an ordinary slice; every call may be made from any thread. The `// SAFETY:` comment of each block names the conditions of its row, and the code keeps them (014 L2). The reviewer checks both (case 38).

| Call | What holds when the call is made | What holds when its result is read |
| --- | --- | --- |
| `__error`, on macOS | It takes nothing and returns the address of the `errno` of the calling thread, which is valid for as long as that thread lives | One `c_int`, the value 0, is written through the pointer at once, in the same block. The pointer is not kept and not read |
| `proc_listpgrppids`, on macOS | The first argument is an integer. The pointer and the size describe one buffer of 32-bit entries that is filled with zeros; the size is the length of that buffer in bytes, at most 524 288, so it fits a `c_int` | The return value is looked at first. No more entries are read than the buffer has, whatever the return value says, and they are read from the buffer as a slice. A negative return value is read as a failure |
| `proc_pidinfo` with `PROC_PIDT_SHORTBSDINFO`, on macOS | The pointer and the size describe memory for one `proc_bsdshortinfo` that the call may write, zeroed before the call. All bits zero is a valid value of it: it holds only integers and an array of them | The structure is read only when the return value equals its size: only then has the system written all of it |

## 10. Notes for other tasks

- **122-wrapper-grace-group.** Section 5 is written for it. In addition:
  - The value for the call is the `Pid` of the shell that the wrapper started with `process_group(0)` and holds.
  - A unit test of 122 scripts the answers, as its other scripted stops do; every variant of `ProcessGroupError` can be built by hand for “cannot tell”. `Unsettled` is an answer to expect in such a script.
  - K-L8 of 120 ends for the wait: a program whose first thread has ended counts (M5). It does not end for `process_start`, which still answers “not running” for such a program on Linux (K2). So the wait of 122 rests on this function and on the collecting of the shell, not on `process_start` of the shell alone.
  - The call blocks for C1 or C2. In place is enough for a wrapper; `spawn_blocking` is the other choice.
- **120-wrapper-run, finding F18 of its design review 2.** Both gaps are closed here.
  - *(a) The state that the tests did not name.* “The leader has ended and is held while another member runs” must give yes. It is statement M1 with M3, it is acceptance case 5, and case 9 has it with 69 more processes. On macOS it was measured: the list holds the member and the ended leader, and the look answers yes.
  - *(b) Whether one look can miss a process that a member is creating.* With one list it can, and was seen to (D5). With the rule of B1 to B6 it cannot on macOS (N5) and can on Linux only in the case of N6. The reasoning for Linux, from the documented behaviour that the folder is read in ascending order of the ids: suppose the call answers “no” and a member M is alive when its last round has read the folder. M was never examined, or the call would have answered “yes”, so the read of the last round did not meet M: M was started after that read had passed its id. Its parent P was a member and alive at that moment. Had any round examined P, it would have found a member, which ends the call with “yes”, or, if that was in the last round and P had ended by then, a gone process, which calls for another round. So the read of the last round did not meet P either. Either P too was started after the read had passed its id, and the same holds for its parent, or P existed before and was collected before the read reached its id. The chain of parents is finite, so it reaches a process A of the second kind: A started a child after the read had passed the id of the child, and A ended and was collected before the read reached the id of A. So the child has a lower id than A, which needs a wrapped id counter, and all of it happened in the time the read took from the one id to the other. A process that left the group, a process that joined it, and an id that was given out twice during the call are outside this reasoning (N10, N11). Acceptance case 10 runs such a chain on both systems.
- **300-assembly.** Nothing is added to the binary’s start or to the daemon. The function is called by `pero-wrapper` only (C4); a call from the daemon would put a pass over `/proc` into the process whose idle cost the lightness budget measures.
- **014-platform.** Its section 9 says “seven foreign functions”, and its review case 78 counts them; after this task there are nine. Its note for the developer that an ended process is “reported with `pbi_status == SZOMB`” does not match what was measured here (K1). The code of 014 handles both answers, so nothing has to change.
- **A later task that changes `crates/pero-platform`** takes section 6 over where it starts real processes, and W4 as it is.

## 11. Known limits

- K1. **macOS answers `ESRCH` for an ended process that is not collected.** Measured on macOS 27.3 for a child of the caller, with both flavors of `proc_pidinfo`; the status `SZOMB` was never seen. MA3 handles both. If a later system described such a process with a status other than `SZOMB`, it would count as a member, and acceptance cases 4 and 5 would fail there.
- K2. **`process_start` keeps K-L8 of 120.** On Linux it answers “not running” for a program whose first thread has ended. Changing that is not this task; it would change what 014 and 120 have frozen.
- K3. **The narrow case of N6 on Linux**, and the two things that no look can exclude: a process that joins the group from outside (N10), and one that changes its group during the call (N11).
- K4. **A process id that is given out twice during one call** is examined once (B1), so a member that got the id of a process examined earlier in the same call is not seen. Both systems give ids out in rising order and start again only after the largest, which is 99 999 on macOS, 4 194 304 on most Linux systems of today and 32 768 on older ones; a call takes microseconds to milliseconds.
- K5. **A process of another user that Linux hides** does not count (M7). The wrapper then does not wait for it, and its signals cannot reach it either (120, K-L3).
- K6. **`Unsettled` under a storm of processes** (N12). The function does not wait and try again by itself, because it has no clock; the caller’s next look does.
- K7. **A sandbox.** A process that the system does not allow to list processes gets `Os` on macOS and `Read` on Linux for every call: “cannot tell”, never “empty”.

## 12. Assumptions

Recorded in `docs/open-questions.md` under `## 017-platform-group-members`. None of them needs an answer before development.

- A1. The answer is yes or no, with “cannot tell” as a typed error; the argument is `Pid` (D1, D2).
- A2. A process that the system hides from the caller does not count; one that macOS lists for the group and refuses to describe does (M7).
- A3. A program whose first thread has ended while another runs is a member (M5); `process_start` is not changed (K2).
- A4. A look takes at most 16 lists and then answers `Unsettled` (D9).
- A5. On Linux a `/proc` that does not show the calling process is an error, not an empty answer (LX1).
- A6. A stopped member is tested without a real process (section 7).
- A7. The tests of this task send no signal at all (D13).
- A8. For the person: the narrow case of N6, and the proposal that 122 sends one more kill for the group before it collects the shell.

## 13. Unverified

Docker is off on the machine of this loop and no session runs on Linux. Everything this specification says about Linux comes from the documentation of `proc(5)` and from reading the source of the kernel. The pull request check is the first run. Each point, with the case that checks it there first:

| Point | From | First checked by |
| --- | --- | --- |
| Fields 3, 5 and 20 of `stat` are the state, the process group and the number of threads; the fields after the last `)` | `proc(5)` | Acceptance cases 4 and 5 |
| An ended process that is not collected shows `Z` with 1 thread | Reading | Cases 4, 5 and 9: a wrong reading makes “ended and held” a member |
| A program whose first thread has ended shows `Z` with 2 threads or more, and its parent cannot collect it yet | Reading | Case 11 on the runner, which has `python3`. If the reading is wrong, the case fails there |
| A process that is being removed shows the group -1, or the state `X` | Reading | No case can produce it; unit case 23 and review case 39 |
| The folder `/proc` is read in ascending order of the ids, and ids are given out in rising order | Reading | Nothing checks the order; N6 rests on it. Case 10 checks the rule as a whole |
| `/proc/self` is a link to the id of the calling process, also on a thread other than the first | `proc(5)` | Every acceptance case: a wrong reading makes each of them an error |
| `hidepid`: permission denied for the files of a foreign process, or the process is not listed | `proc(5)` and reading | No case; unit case 25 with a file that cannot be read, and review case 39 |
| A process may join the group of an ended, held leader | Reading | Case 12, which reports when the system refuses |
| The cost of C2 | An estimate | Nothing. No test measures time |
| `python3` on the runner keeps running with one thread after `pthread_exit` in its first thread | Tried on macOS only | Case 11, which reports when the helper ends instead |

Unverified on macOS: that a process of another user is listed for a group it is in and counts (M7), which needs a second user or root; and what the system answers under a sandbox (K7). Both are from reading.

## 14. Files and size

The developer may touch:

- `crates/pero-platform/src/group.rs` (new), `src/lib.rs`, `src/sys/mod.rs`, `src/sys/macos.rs`, `src/sys/linux.rs`, `src/sys/procfs.rs`
- `tasks/017-platform-group-members/notes.md`

Not touched: `src/signal.rs`, `src/process.rs`, the functions `kill` and `kill_argument`, every manifest, `Cargo.lock`, every other crate.

The acceptance test author adds `tests/acceptance/tests/platform_group_members/` with a `main.rs` that lists its modules, as `platform/` has, and touches nothing else under `tests/acceptance/`. Cargo finds the target by its folder; no manifest changes.

No split. The task is one pull request: about 350 lines of product code, of which the three foreign calls and the Linux reading, about 150 lines, are the part to read with most care; about 450 lines of unit tests; about 450 lines of acceptance tests.
