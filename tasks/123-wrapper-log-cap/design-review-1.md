Verdict: approved

# 123-wrapper-log-cap: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` (“Design 1”) and the section `## 123-wrapper-log-cap` of `docs/open-questions.md`, at 01e2665. Read against: the concept (“Logs”, “Layout on disk and configuration”, “State files”, “Process tracking”, “Investigation commands”, “Secrets”, the lightness budget), `CLAUDE.md`, the specifications of 015, 019 (with its design review 1), 021, 112, 113, 120, 121, 122 and 130, and the code of `crates/pero-wrapper` and of the acceptance harness.

No P0, no P1 and no P2 finding. Nine P3 findings for the backlog; F1 and F2 are worth reading before development, because they are about commands that the developer runs.

## Findings

### F1 (P3). The command of case 66 finds nothing as it is written

`test-cases.md`, case 66; it checks CY2, CY3, CY6, CR4 and CR5.

The command is `grep -rnE "std::thread\|spawn_blocking\|…"`. With `-E` a `\|` is a bar to be found in the text, not a choice, so the command looks for one long text that no file holds. Run here on the tree as it is, with the grep of macOS (BSD grep 2.6.0), it prints 0 lines, also not the six lines under `src/tests/` that it must print; GNU grep 3.12 in the Linux container treats the pattern the same way. Without `-E`, which is the form of case 129 of 121, and with `-E` and a plain bar, it prints the six lines. So the case passes on every tree, also on one with `sync_all` or `set_len` in `logfile.rs`.

To resolve: take the `E` out, as case 129 of 121 has it. Until the text is corrected, the developer and the code reviewer run it without `-E`. The five statements are also held by the review cases 52 and 54, which is why this does not block.

### F2 (P3). The command of cases 65 and 72 reports changes of main as changes of the task

`test-cases.md`, cases 65 and 72; they check CY1, CY6 and section 9.4.

`git diff --exit-code main -- …` compares the working tree with the place where the local main stands. The branch is based on b48bcf7 and main is at 462ada2, and the command already reports four files today that this task has not touched: `Cargo.lock`, `tests/acceptance/Cargo.toml`, `tests/acceptance/src/lib.rs` and `tests/acceptance/src/ui.rs`. The same command with `main...HEAD`, which compares with the common ancestor, reports nothing.

To resolve: write `git diff --exit-code main...HEAD -- …`, or say that the command is run after the branch was updated with main. Case 126 of 121 and case 51 of 122 have the same form, so this is a habit of the crate and not a slip of this design.

### F3 (P3). The conventions name two generators

`test-cases.md`, “Conventions of cases 1 to 22”, the point “Generated”; cases 10 and 17 to 19.

The text says that the entries “come from the generator of 121” and that `d` is “the next draw modulo 100”. The frozen generator of 121 (`wrapper_logs_pure/support.rs`, `below`) takes its number from the upper half of a draw, `(draw >> 32) % n`; the model of the design (`generated.py`) takes the whole draw modulo `n`. The two give different entries. I recounted both with a model of my own: every bound that a case asserts holds for both (case 17: 96, 81 and 62 drops against 96, 69 and 63, asserted at least 50; case 18 with the cap 1 048 576: 19 against 18, asserted at least 8, with heads and tails above 230 000 bytes in both; case 19: 148 against 102; case 10: 967 against 810 in 20 000 entries, asserted more than 400). So no frozen assertion depends on the reading.

To resolve: say “the whole draw modulo n”, and drop “of 121” or say that only the three shifts are taken from it.

### F4 (P3). Case 10 can hold several hundred megabytes, and it is the one case that depends on scheduling

`test-cases.md`, case 10 and the convention “The reference”; CR6, CV1, CV6.

The reference “keeps every entry that was appended, in a list”, and case 10 goes on until the reader has made 2 000 reads, at most to 400 000 entries. A generated entry has 1 855 bytes on average (37 090 564 bytes in 20 000 entries), so the list can reach about 740 MB when the reader is slow. Case 10 needs the bytes of the reference once, after the join.

To resolve: let the reference of case 10 keep the number and the length of each entry and build the bytes when it compares, which the entries allow because each is a function of its number and its length. And say in the case that a run which ends at the 400 000 entries with fewer than 2 000 reads has met its own bound and not a fault of the product: it is the only case of the task whose result can depend on how two threads were scheduled. By my estimate the margin is wide (the reader needs well under a second of processor time, the writer several seconds for 400 000 entries).

### F5 (P3). CD10 reads a workspace rule and is not among the assumptions

`spec.md`, CD10 and CL2; `CLAUDE.md`, “Async runtime”: “Work that blocks for long, such as reading a large log, goes to `tokio::task::spawn_blocking`”.

A drop reads and writes up to 26.2 MB of a log in place, 32 MiB at the largest cap, in the one future of the wrapper. I agree with the decision: 121 D5 and Y1, which are merged, keep the wrapper to one thread because the first look for a stop request rests on it; nothing but the stop sequence and the same log waits in that process; and the copy is short. I measured 8 to 13 milliseconds per drop on Linux (below). But it is a reading of “for long” in a rule of the whole workspace, and the person sees such readings in `docs/open-questions.md`, where this one is missing.

To resolve: add it as an assumption next to CA6, with the limit CL2 and with what was not measured (CU2).

### F6 (P3). The note for the clients does not say that a line must not be joined across the note

`spec.md`, section 11, the note for 151, 152, 153, 158 and 161; CL7; CF11; 015 F6.7 and its note for 151 to 153 (“Joining an entry with the entries that continue it gives the line back”).

After a drop the first entry behind the note can carry `+` and continue an entry that was dropped. A client that joins it with the entry in front of the note shows one line that the command never wrote in one piece; CL7 says what the two pieces can be. The text of 015 already allows such an entry, but the note of this task for the clients is the place where the cap is explained to them.

To resolve: one sentence in that note: an entry with `+` directly behind the note continues a dropped entry and is shown on its own.

### F7 (P3). Three merged statements are replaced in their letter, and 7.2 calls them extended

`spec.md`, section 7.2 (“the others are extended by statements of this specification”); 121 Y5, G1 and section 3 with O8.

Y5 of 121 says “`LogFile` uses only `std::fs` and `std::io`”; with CD9 it also uses `std::os::unix::fs::FileExt`. G1 says that the value “appends to that very file”; after a drop it appends to another. Section 3 and O8 bound what the wrapper holds in memory; a drop adds a block. All three are in the table of 7.2 with what holds now, and the pointer paragraph of 7.1 (a) sends a reader of 121 there, so nothing is hidden.

To resolve: say “extended or replaced” in the sentence above the table.

### F8 (P3). No case lets the reader of the store meet a log of this writer

`spec.md`, section 11, the note for 300 and 301 (“no test of this task goes through the store”); 112 FW7, VR3; 015 F8.

The acceptance crate holds both crates: case 1 already uses `pero_state`, and case 51 of 112 writes its log with `LogFile`. One case of kind A in the pure target that follows a log with `read_log` while `LogFile::with_cap` drops its middle twice would bring the first meeting of the two forward from 301. It does not block: the contract between them is 015, the reader is held to it by cases 38, 39 and 43 to 45 of 112 with files made by hand, and the writer by cases 17 to 19 here with the same procedure.

### F9 (P3). Two small inexact texts

- `spec.md`, CR2 and CE5: a read that gives fewer bytes than the file must hold “fails the drop” with “the first error of the system”, but the system gives no error for a short read. Name the kind, `UnexpectedEof`, as 112 VR4 does. No test can provoke it.
- `spec.md`, CU1: “A different error there would fail cases 13, 14 and 31 … by their kind alone.” Case 31 asserts no kind; it needs only that the drop fails. With the probe below CU1 is settled, and the entry “Not verified, for the main session” of `docs/open-questions.md` can say so.

## The points of the main session

**1. A setting of the cap.** The concept does not ask for one. Its sentence is “The log size of one attempt is capped, for example at 50 MB”, and the cap is not in its list of settings (“the socket path, the global limit on concurrent steps, retention rules, the PATH for steps, and later the network port and TLS”) nor among the settings of a space. 130 D21 and A13, which are merged, decided that it is no setting and passed the value to the wrapper. A constant is within the concept, and so is 52 428 800 bytes for “for example at 50 MB”: 121 A14 and 112 D8 already speak of 50 MiB. No finding. If the person wants a setting, it is a task of `pero-config` (the proposed 137: one row of the settings table of 130, range 64 KiB to 64 MiB) and one call of `StepStart::log_cap` in 200; nothing of this crate changes.

**2. Readers during a drop.** Every meeting is defined by merged texts, and I found none that leaves a reader with wrong or repeated text:

| What the reader holds | What it meets after the rename | Defined by |
| --- | --- | --- |
| An open handle, in the middle of one call | The replaced file, whole and unchanged; the call never sees the new one | 112 VR1, VR3; 015 F8.1; CV2 |
| A position inside the head | The same entries; only the header is longer, and the map is made anew in every call | 015 F5, F6.2; CF5, CF12 |
| A position inside what was dropped | The note, at a position below the one sent, then the tail | 112 FW1, FW6; 013 B18; 015 F3 |
| A position at or behind the first kept entry of the tail | The entries from there on, no note | 015 M2; CF12 |
| The end of the log | Nothing new, and never `NotAPosition`: the end never moves back | 112 FW7; 015 F8.2; CF12 |
| Nothing but the name: a file that is shorter than before | No reader carries an offset or a size from one call to the next | 112 GA3, VR5 |

A line is never returned twice (015 F8.3); the note can come again with larger numbers, which 015 told the clients. `UnexpectedEof` of 112 VR4 does not arise, because this writer never makes a file shorter (CY3). The unfinished file has the temporary name, which the store never looks at (112 FI3) and 113 treats as a temporary log (its D9). The rule “one writer, a temporary file and a rename, no locks” holds: the drop is exactly that, and the appends between two drops stand on assumption A13 of 015.

**3. Secrets.** I found no way for a value to reach the file because of the cut. The mask and its held bytes are in the encoder, in front of the file (121 D2, M5); `LogFile` gets entries in which every value is already `***`; a drop removes whole entries, copies bytes that the file already held and adds one note that holds two numbers and a time. The temporary file holds nothing that the log did not hold. The error and the log line hold the path, the step key and the error of the system (CY8, unit case 48). What is left is CL7, which is limit LIM4 of 121 and not new: two pieces that the command wrote apart stay two entries, now with the note between them (F6 asks that the clients be told).

**4. Loss and crash.**

- *A kill during a drop.* The order of CR1 gives what CV6 says: until the rename the name leads to the replaced file, whole; from the rename on to the new one, whole. The temporary file of at most half the cap stays and goes with the run folder (113 D9). No test can kill a wrapper; case 10 reads the name 2 000 times across more than 400 drops, and review case 51 reads the order.
- *A crash of the machine.* Nothing is flushed (CD16), as everywhere in Pero (014 B8, 121 D14). The loss is new in kind: before this task such a log was short, and now a log that had passed its cap can be unreadable as a whole, with a header that names a note which never reached the disk (112 answers `NoNote`). CL6 says so; the entry CA6 in `docs/open-questions.md` says only “short, old or unreadable”. Consistent with the merged decisions, so no finding.
- *A full disk.* CA5 is the consistent choice: 121 already gives a log up at the first failed write, and under 015 F7.2 there is no way to keep a tail without the room for a second file. The cost is real and the specification states it (CL3): the last words are missing exactly when the disk was full, and one passing failure ends the log for good. The result says `write_failed`. For the person, as marked.
- *A step that writes for ever.* Per drop at most 26 214 519 bytes are copied, once per more than 26 197 867 bytes of output: the arithmetic of CC1 and CC2 is right, so the wrapper writes about twice what the command writes and the disk holds 75 MiB per attempt at most. In a Linux container a model of the drop took 8.8 to 12.9 ms on overlayfs and 7.6 to 10.0 ms on tmpfs per drop of 26 196 744 bytes, with the file in the cache; the appends of 200 MiB between them took about 50 ms in all. That is the designer’s number of 6 to 9 ms again, on the other system. Not measured: Rust, a cold cache, a slow or networked disk (CU2). The wrapper holds one more block of 64 KiB during a drop; the idle daemon of the lightness budget is not touched, and no dependency is added.

**5. `log_stop`.** Held, by cases that fail on a wrong build:

| A wrong build | Fails |
| --- | --- |
| Never sets the member | 31 (`Some(WriteFailed)` and the text of the result file), 45 |
| Sets it for a log that dropped its middle | 30, 32, 36 |
| Sets it and changes `exit`, `stop` or a time | 31 against 32, which assert the same three; 45 |
| Gives the log up and stops or blocks the command | 31 (`done.txt`, `exited 0`) |
| Goes on writing, or tries the drop again | 31 (the final log is exactly `stopped`; the folder at the temporary name is still empty) |
| Sets it when the log could not be created, or for a step without a log | 35, 34 |

Case 31 is the test that 019 asked for: `LogFile::append` fails in the attempt folder and the result is written in that same folder. It provokes a failed replacement and not a failed write at the end, which no test can stage on both systems; the path from a failed `append` to the member is the same for both variants (unit cases 44 and 45). The literal of `command.rs` is CY7 with review case 55. “A capped log has no `log_stop`” is what 019 asks (its D5, M3 and A3), and the board line of 024 only carries the member to `Attempt`.

**6. The test cases.** Every one of the 67 statements of section 5 has a case, and the table agrees with the “Checks” columns in both directions (checked by script). The numbers of the examples and of the cases are right: I recounted X1, X2, X3, case 5, case 20, BIG (seven drops, 45 046 bytes, a head of 191 entries and 16 316 bytes) and GIVEUP (767 entries and 65 533 bytes when given up, the line 167 of round 3; one drop with the note 32 890 and 385 and a final log of 52 632 bytes otherwise) with a model of my own.

The seven cases with a real wrapper:

- *No signal.* None sets a timeout and none makes a stop request. Inside the wrapper process the stop sequence is the only code that sends (`sequence.rs`, entered on a stop request or a passed deadline; a step without a timeout has no deadline), and on the daemon’s side only `Stopper::request_stop` and `request_stop` send, which no case calls (XC1). This task changes none of the files that signal (CY1, held by the diff of case 65). The harness functions `launcher` and `wait_wrapper` send nothing, and a failing test drops its `StartedStep`, which signals nothing. I found no way from a case, from a test command or from a prototype of the design to `kill` at all, and so none to the ids 1, 0, −1 or a foreign negative one.
- *No real time.* The tests wait only with `wait_for`, for a state of the log or the end of the wrapper. The clock file stands between the moves of a test; every round is written after the test has seen the round before, set the clock and written the gate file, so the time of every entry and of every note is fixed and the final log is one sequence of bytes whatever the reads were. No wrapper waits on the clock: the pipes end with the shell, because every `sleep` runs in the foreground.
- *Nothing blocks.* A round is at most 11 490 bytes to one stream, far below the 65 536 bytes that an empty pipe takes (121 XL3; LIM16 of 121 names the machine on which that is not so), and the next round waits for the test; after the log was given up GIVEUP writes 11 290 bytes to each stream. Both commands leave with the code 9 when their 200 rounds of a tenth of a second are used up. BIG is the frozen command of 121, word for word.
- XC3 widens the commands for unfinished code by the pure target for the reason of 121 XL2, and the reason holds: the harness builds the binary only inside `pero_exe`, which that target never names.

**7. CU1, on Linux.** Settled. In a container of `ubuntu:26.04` (Linux 7.0.12, aarch64), as the ordinary user `pero`, on overlayfs and on tmpfs: opening a folder with `O_WRONLY|O_CREAT|O_TRUNC` and with `O_RDWR|O_CREAT|O_TRUNC` fails with errno 21, `EISDIR`; renaming a file onto an empty folder and onto one that is not empty fails with errno 21; the folder at the temporary name is empty afterwards, and after the refused rename the file under the temporary name is still there and the name of the log is still a folder. A handle opened before a rename over its name goes on showing the old bytes, and the replaced file can still be read from its start through a handle opened for reading and writing. On macOS, with the pinned toolchain 1.101.0, `File::create` of a folder, `OpenOptions` with read, write, create and truncate on a folder, and `std::fs::rename` of a file onto an empty folder all give `ErrorKind::IsADirectory` with the raw error 21, and `std::io::Error::from_raw_os_error(21).kind()` is `IsADirectory`. So cases 13 and 14 hold on both systems. Not run: the Rust program on Linux, because the image has no linker; the table that turns `EISDIR` into `IsADirectory` is the same code of `std` for both systems.

## The designer’s points for the person, and CA14

- **CA1, a constant and no setting.** Within the concept and decided by 130 (point 1). `StepStart::log_cap` is a small public door that only tests use in the first version; 121 proposed it, and it keeps a later setting from touching this crate. Taking a value outside the bounds as the nearest bound (CA2) is right for a builder that no user reaches; a setting would validate in `pero-config`.
- **CA3, a quarter each.** Sound, and partly forced: 015 F6.2 and F6.3 make the head the first bytes ever written and let a later drop only lengthen the dropped run, so a head that is fixed at the first drop is the only head the format allows. The tail between a quarter and three quarters of the cap is the price of one copy per half cap, which 015 asked for (“it should not happen for every line”). The end of the output is always there: with the default cap a drop keeps more than 13 074 372 bytes of it.
- **CA5, a failed drop gives the log up.** Sound and consistent with A11 of 121 (point 4). What the person should know beyond the text: the failure need not be a full disk; any refusal of the system at that moment, such as no free file handle, ends the log for the rest of the attempt, as a failed write already does.
- **CA14, J4 of 121 is reworded too.** Right, and needed. J4 says that “the result file” is what it would have been without the failure; with the member that is untrue in the same way as J5, and leaving it would set two merged statements of one specification against each other. The new text keeps `exit`, `stop` and the two times as they were and names the one member, which is what 019 M4 says. The form is the one that 019 used for 012: a pointer paragraph, the old and the new text, and a mark at each place. I checked the six changes against `tasks/121-wrapper-logs/spec.md` at the head of the branch: each old text stands exactly once, at the lines 55, 370, 371, 635 and 657; no new text is there yet; line 3 is the line the pointer paragraph follows; the five marks give the 5 of case 67. Unit case 87 of 121 is the only test near J4 and is not frozen.

## What I ran, and what I did not

Everything under `target/dr1-123/`, each command with a time limit, output to files there. Nothing of the wrapper was built or started, no test was run, no signal was sent, and nothing ran as root on the Mac.

- **`probe.pl`** in a container (`docker run --rm --name pero-linux-123-probe --network none`, image `ubuntu:26.04`, `timeout 60`, the scratch folder mounted read-only, the probe as the user `pero` made with `useradd`, its files in the container’s own `/tmp` and in a tmpfs). Output `probe.out`: point 7.
- **`kind/kind.rs`**, compiled with the pinned `rustc` and run on macOS: the error kinds of point 7. Output `kind/run.out`.
- **`droptime.pl`** in a container of the same kind (`pero-linux-123-droptime`): a model by sizes of CR1 to CR3 at the default cap, 200 MiB of entries of 16 414 bytes, six drops. Output `droptime.out`: point 4. Its first two runs were wrong, one for a missing module of the image and one for a fault of my own in the copy; the numbers above are from the third.
- **`model.py`**, pure, no file: my own model of CF2 to CF4 by sizes, for the numbers of point 6 and of F3. Output `model.out`.
- **A script over the two texts** (output `amend.out`): the old and new texts of section 7.1 against the specification of 121, and the table of statements against the cases.
- **The commands of cases 65 and 66** as they are written, on the tree as it is (F1, F2), and the grep of case 66 once more with GNU grep in a container (`pero-linux-123-grep`, output `grep.out`).
- Two looks: `pero-linux-123-look` listed the toolchain volume, mounted read-only, and the tools of the image (`look.out`); `git show board:tasks/board.md` for the lines of 123 and 024 (`board.md`).

Not run: any `cargo` command, any `pero` process, any acceptance or unit test; the Rust probe on Linux; the time of a drop in Rust, with a cold cache or on a slow disk; the cost of cases 10 and 20 in a debug build (CU3).

## Leftovers

- Processes and containers: none. Every container ran with `--rm`; `docker ps -a --filter name=pero-linux-123` lists nothing. No volume and no image was created or changed.
- Files: the scratch folder `target/dr1-123/` in this worktree, 1.0 MB, ignored by git: the programs and outputs named above, the built probe `kind/kind`, and its work folder `kind/work-1798638955/` with two empty folders and one file of four bytes. It can only be removed with `rm`, which this session does not run. The designer’s `target/design1-123/` is as it was; I read `generated.py` and `generated.out` there and changed nothing.
