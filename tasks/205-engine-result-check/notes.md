# 205-engine-result-check: notes

## Design, iteration 1

### What was read

`CLAUDE.md`; the role file of the designer; `docs/concept.md`, the sections on the result of a step, reliability, the failure reasons and the build plan; `tasks/201-engine-retries-check/for-205.md`, whole; the specification of 201 with its sections 5.5 to 5.11, 7 and 8, its test cases and its two design reviews; the specifications and test cases of 200 and 202; the merged engine in `crates/pero-engine/src/`; the contract types `ResultCheck`, `Attempt`, `FailureReason`, `Clock` and `ManualClock`; `crates/pero-platform/src/walk.rs`; the frozen support file `tests/acceptance/tests/engine_core/support.rs`; `crates/pero-workflow/src/validate.rs` for what the check of a workflow file does with the two texts of a `check`; the root `Cargo.toml` and `Cargo.lock`. `docs/later.md` was not needed.

The design of 203 is not on this branch and was not read. 204 is not designed.

### The scratch program

Everything that was measured for section 2.1 of the specification was run by a small program outside the tree, `probe205`. It lies under `target/design1-205/` of the task worktree, which git ignores, and is not part of the commit:

- `probe/`: the crate, a workspace of its own, with `jsonschema` 0.67.0 without a feature, `serde_json` 1.0.157 and `libc`. It has a counting allocator (peak of live bytes, and a cap that ends the process), a watchdog thread that ends the process at a time limit, and the generators of the shapes.
- Its modes: `run` makes one check in the process, on a thread with a given stack; `batch` runs every line of a file as `run` in a process of its own and records how that process ended; `spawn` starts a run many times and gives the mean time and the largest resident size of a child; `pairs` judges every line `id @@ schema @@ result` of a file in the order of CR1.
- `batches/`: the inputs (`f1`, `f2`, `shapes`, `wide`, `bounds`, `limit`, `stack`, `debug`, `pairs`).
- `out/`: the outputs, one file per batch and system (`mac-*.txt`, `linux.txt`), and the build logs.
- `linux-root.sh` and `linux-user.sh`: what ran inside the container.
- `vendor/`: the sources of the library and its dependencies, copied there by `cargo vendor` so that they could be read inside the worktree.
- `board-copy.md`: a copy of the board, to read the row of this task.

### What was run

- **On the Mac** (macOS on arm64, an ordinary user): a release build and a debug build of the program, offline and locked. In release the batches `f1`, `f2`, `shapes`, `wide`, `bounds`, `stack` and `limit` (the last with an address-space limit and with a data limit, both refused by the system), and `spawn`. In debug the batches `debug`, `stack` and `pairs`. Every line of a batch ran in a process of its own with a time limit and a cap on its heap; several ended with signal 6 (a stack overflow) or at their time limit, and those are the results that section 2.1 reports. The batch `pairs` ran as one process with a watchdog of 60 s.
- **On Linux**: one run of a container of `ubuntu:26.04` on arm64 (kernel 7.0.12-linuxkit, rustc 1.101.0), named `pero-linux-design1-205`, started with `docker run --rm --init`, with the cargo volume, the build volume, the tmpfs and the read-only scratch folder that the task message names. Inside, as the user `tester` under `timeout`: a release build, the batches `f1`, `shapes`, `f2`, `wide` and `bounds`, the batch `limit` with an address-space limit of 512 MiB, `spawn`, a debug build, the batch `debug`, `spawn`, and `cargo clean` of `/tgt/u205/t`.
- `cargo tree --workspace -e features -i jsonschema --offline --locked` in the worktree, to see the form of its output for command case 62. It builds nothing.
- `ls -d ~/.pero` at the start, in the middle and at the end: it does not exist. `df -h /System/Volumes/Data` before every build and before the container: 71 to 77 GiB free.

### What was not run

- Nothing of the design was built into the engine: the sixth type parameter, the seam and the end sequence were not compiled.
- No case was run as a test. No `pero` binary was started, no acceptance test and no unit test of the workspace, and `scripts/check.sh` was not run: the commit holds documents only.
- Nothing ran on x86-64.
- The batches `stack` and `pairs` ran on the Mac only. What `pairs` shows are answers of the two libraries, which do not depend on the system; the stack sizes of `stack` do.
- The `pero` binary with the schema library in it was never measured. The numbers for a process per check are those of the scratch program.

### No `frozen-change.diff`

No frozen test changes (`spec.md`, section 13): no workflow of the frozen targets of 200, 201 and 202 has a `check`, and the sixth type parameter of `Engine` has a default, so the types that their support files name stay the same. The three cases of 201 and the one of 202 that this task replaces are a unit case and reading cases, which are not frozen.

### Things the main session should know

- **Network at the setup of the container.** The root of the container ran `apt-get update` and `apt-get install` of `build-essential` and `procps`, which open connections; the container was started without `--network none`. The build and every measurement ran offline and locked, as an ordinary user. Earlier tasks set their containers up in the same way; the rule “no network” of the task message names measurements and tests, and this is reported in case it was meant more widely.
- The command line of the `docker run` was typed and is not kept in a file; the two scripts are.
- `target/design1-205/out/vendor.txt` and the build logs hold paths of the machine. They are scratch files and are not committed. No committed file holds a machine path or a user name.
- No command was refused by the permission check.
- **The row of the check process was renamed after the first commit.** The design proposed it with the number 209; on the word of the main session it is `214-engine-check-process`, because the board gave the number 209 to the unit bench row that design review 1 of 203 proposed while this design was written. Only the number changed, in `spec.md` and in the section of this task in `docs/open-questions.md`; no statement and no case changed. The row `213-engine-wire-check` keeps its number.

### Left on disk

Nothing could be removed without `rm`, so these stay until the person removes them:

- `target/design1-205/` in the worktree of this task, about 57 MB: the program, the batches, the outputs, the two scripts, a copy of `rust-toolchain.toml`, `vendor/` (55 MB) and `board-copy.md`. Its build folder `target/design1-205/build/` (640 MiB) is gone: `cargo clean` removed it.
- `target/.rustc_info.json` in the worktree, 2 KB: a cache file that `cargo tree` wrote. Nothing else of the worktree's own `target/` was made or touched, and it was not cleaned.
- In the Docker volume `pero-linux-target-137`: the folder `u205`, empty after `cargo clean`.

## Design, iteration 2

After `design-review-1.md`: changes requested, one P2 finding (F1) and ten P3 findings (F2 to F11). Changed: `spec.md`, `test-cases.md`, this file and the section of this task in `docs/open-questions.md`. The review file was not edited.

Not reopened, as the review ruled: the check never runs in the process of the daemon; the split into 205, 214 and 213; the sixth type parameter; sections 5, 6.1 and 6.2. No constant, no public item and no statement of 6.1 and 6.2 changed. No expected value of one of the 66 cases changed; one acceptance case was added.

### The findings, and what was done with each

| Finding | Taken | What changed, and where |
| --- | --- | --- |
| F1 (P2). The memory of a check process is not 28 MiB at the worst and is not bounded | Yes | The decision is D19: on Linux the check process limits its own address space to 512 MiB before it reads its request, through a function of `pero-platform`; on macOS there is no limit, because the system refuses one. It is the default of the reviewer, kept after the measurement below, and it is an entry for the person (A14). In `spec.md`: the header; 2.1 (the two rows of patterns, the paragraph on what no bound holds, the table of limits on Linux, the line for macOS); 2.2 (the cost of the two ways); 2.3 (the second bullet, and a new one on the limit); 2.4 (the two other answers to A14); D11 and the new D19 in section 3; 6.3 (BD9, the new BD10, and the two paragraphs after the table); section 9 (statement 5 rewritten, the new statement 10, “213”, “300”); 10.4 and 10.5 (one case more for 213); section 12 (the memory sentence of the row 214 beside statement 10); K1 and K2 rewritten; A3 and A12 corrected, A14 new; section 16 (what was run, U9 to U14). In `test-cases.md`: the last row of the closing table. In `docs/open-questions.md`: the entries A1, A3 and A12 corrected, A14 new, the lines for the main session and “Not verified” |
| F2 (P3). The guard of 300 no longer guards | Yes | `spec.md`, section 9, “300”: the two end-to-end runs that 300 owes, and why the old one shows nothing |
| F3 (P3). Four statements that section 9, “214”, does not make | Yes | `spec.md`, section 9: the new statements 11 (no descriptor but the three), 12 (a write to a child that has ended) and 13 (the request names its format); statement 7 says killed at the drop and reaped a moment later; 10.5: the case that looks for a check process polls, and the case of the parent that is gone runs with a live wrapper. Statement 14 (its tests need no `pero` binary) is point (5) of the row of 214 |
| F4 (P3). CK14 has a reading case only | Yes | The new acceptance case 67, with TC11 for its runtime and a word in 10.1; the reading case 57 names it. What it rests on was run (below) |
| F5 (P3). The margin of case 31 on the stack of a test thread | Yes, answered | TC7 and case 31: the six rows with a document of 127, 128 or 200 levels are judged on a thread of their own with a stack of 8 MiB. Measured again in a debug build on both systems: the schema of 127 objects overflows 640 KiB and passes on 768 KiB; the result of 127 arrays overflows 128 KiB and passes on 256 KiB. All six rows go to the thread and not only the two of the schema, so that the rule is one sentence; 8 MiB is ten times the largest need that was measured |
| F6 (P3). Three numbers of 2.1 | Yes | 2.1: 140 levels build on 1 MiB (23.2 MiB of heap) and 145 overflow, on both systems; the wide schema is 458 definitions, 65 441 bytes, 28.0 MiB. Statement 5 of section 9 no longer repeats the old number |
| F7 (P3). CC1 and CC4 speak of one end sequence | Yes | `spec.md`, section 8, CC1 and CC4, and K9: with several attempts that have ended, `cancelled` is held back by up to `CHECK_TIME_LIMIT` for each; the design of 204 says how long that may be |
| F8 (P3). The search for a `check` covers six folders | Yes, answered | TC10, section 13, section 9 “203”, and command case 60: the case names no six folders. It lists the engine targets of the tree after the branch was updated with main (`tests/acceptance/tests/engine_*` without `engine_check`), so `engine_adopt` and `engine_adopt_real` are in it once 203 is merged; it runs each, searches each, and compares the whole of `tests/acceptance/` outside `tests/engine_check/` with main. While writing it the search was run: see “One thing the review did not find” |
| F9 (P3). One of the two unit tests of case 33 of 201 hangs | Yes, answered | Section 13, TC9 and case 44: the developer removes both tests and adds the tests of case 44 in the same commit that puts the check into the end sequence; no commit holds the check with one of the old tests; the time limit on a run of the unit tests is needed from the first change. Case 44 says that its tests compare at the write and do not await the end of the run |
| F10 (P3). K11 names one of two ways in which a pattern is given up | Yes | K11; 2.1 has the row: one pattern with a repeat count of 200 000 is refused by the pattern engine, and the schema is `NotSchema` |
| F11 (P3). What systemd does when the kernel ends a process of the service | No | It is a note for the row 232, which the board carries, and changes nothing that 205 or 214 builds. Section 16 names it as not verified (U14) |

### The measurement behind the decision on F1

Run with the scratch program of iteration 2 (below), every row in a process of its own under a time limit and a cap on its heap, on a thread with a stack of 1 MiB, in a release build.

The schema: 2 000 members `{"pattern":"^\\w{k}z<n>$"}` under `allOf`, the result `"x"`.

| k | Bytes of the schema | Heap at the peak, both systems | Resident, Mac | Resident, Linux | Time, Mac and Linux |
| --- | --- | --- | --- | --- | --- |
| 50 | 56 901 | 5.3 MiB | | | |
| 500 | 58 901 | 121.6 MiB | 133 MiB | 163 MiB | 0.14 s and 0.24 s |
| 1 000 | 60 901 | 228.5 MiB | 244 MiB | 301 MiB | 0.24 s on the Mac |
| 2 000 | 60 901 | 442.3 MiB | 456 MiB | 577 MiB | 0.45 s and 0.81 s |
| 5 000 | 60 901 | 1 083.8 MiB | 1 154 MiB | 1 400 MiB | 1.07 s and 2.3 s |
| 9 999 | 60 901 | the cap of 1 536 MiB was reached | | | after 1.5 s and 2.9 s |

The three rows of the review that were repeated (121.6 MiB, 442.3 MiB, the cap reached) came out the same.

On Linux, with a limit on the address space that the process sets for itself before it reads anything:

| Limit | Ordinary checks at the bounds of 6.3 | The schema with k = 500 | The schemas with k = 2 000 and more |
| --- | --- | --- | --- |
| None | Pass; the smallest has 10 to 12 MiB resident and 206 MiB of address space | Passes, 334 MiB of address space | Take what the table above says |
| 512 MiB | All pass | Passes | End with signal 6 after about 0.6 s: an allocation failed |
| 256 MiB | All pass | Ends after 0.36 s | End after about 0.25 s |
| 128 MiB | The smallest passes, in 30 ms where it took 1 ms; a result of 256 KiB of objects and every schema of 64 KiB but one of plain properties end | Ends | End |
| 64 MiB | Only the smallest passes | Ends | End |

On the Mac `setrlimit` for the address space answers `EINVAL`, and the schema with k = 2 000 takes its 442 MiB as without the call.

Why 512 MiB and no smaller number: the address space of a process is not its memory. The C library of Linux reserves address space for every thread that allocates, so the smallest check already has 206 MiB of it in a program of three threads, and 128 MiB breaks ordinary checks. 256 MiB held every ordinary check in the scratch program, with a margin of 50 MiB over the base; the `pero` binary may have another base. So the design takes the number that the reviewer measured, and statement 10 leaves it to 214 to confirm with the `pero` binary.

What the limit leaves: on Linux one check can still take about 300 MiB for up to ten seconds; on macOS nothing bounds it but the ten seconds.

### Where the specification differs from a row text of the board

The rows are those of “For the board” in `design-review-1.md`. The design proposes no row text of its own any more; the one-line texts that design 1 gave for 214 and 213 are withdrawn (section 12).

1. **Row 214, the memory sentence.** The row leaves it to the design of 214 to say what limits the child and names the default of the reviewer. Statement 10 of section 9 is firmer, as the main session asked: it binds 214 to that default (on Linux a limit of 512 MiB on the address space that the child sets for itself through a function of `pero-platform`; on macOS none), and leaves to the design of 214 only the number, which it confirms with the `pero` binary and may change for the measured base of that binary. The row says “at 512 MiB a small check passes and the costly ones end without an answer”; the measurement of this design adds that every ordinary check at the bounds passes at 512 and at 256 MiB, that 128 MiB breaks them, and that the base is 206 MiB. If the person answers A14 with “no limit”, statement 10 falls and the row stands as it is.
2. **Row 214, “the nine statements”.** They are the statements 1 to 9 of section 9. The points (1) to (5) of the row are now the statements 10 to 14, in the order of the row, so section 9 has fourteen. The row says of the five “each to be answered by its design”; the specification states them as what binds that design. Nothing in them goes beyond the row, except the number of statement 10.
3. **Row 203, and the same sentence for 205: “the search of 201 case 46”.** Command case 60 searches for the key `check:` alone and reads the lines that it finds; it does not run the pattern of case 46 and does not expect “nothing found”. Two reasons. The pattern of case 46 has five more keys (`on_success:`, `on_failure:`, `always:`, `notify:`, `safe_to_restart:`), and the targets of 202 hold four of them by design. And `check:` alone already finds one line in the six targets of today that is no key of a workflow (below). The row text for 203 would be right with “a search for the key `check:`, read line by line”.
4. **No row for the function of `pero-platform`.** The row of 214 says that it is opened when the design of 214 asks, so this design proposes none (section 12).
5. **One row that the board does not have.** Section 12 proposes a row for the limit of the library on one pattern (below, “One thing found late”). The id is the main session's to give.

Nothing else differs: the rows 205, 213, 300, 204 and 211 say what the sections 9, 10.5 and 8 say.

### One thing the review did not find

Command case 60 of design 1 expected that a search for `check:` over the six frozen engine targets finds nothing, and cited case 46 of 201 for it. Case 46 of 201 searches the two targets of 201 only. Over all six the search finds one line: `tests/acceptance/tests/engine_core/support.rs`, line 111, the text of a panic (`the workflow text of the case does not pass the check: {error}`). No workflow of the six has a `check`. Case 60 and section 13 now say that the lines are read, and name that line.

### One thing found late, and not built in: the library can limit one pattern

While section 16 was written, with the sentence “the design did not look for an option of the library”, the design looked. `jsonschema` 0.67.0 has `ValidationOptions::with_pattern_options` with `PatternOptions::fancy_regex().size_limit(n)`, which limits the compiled size of one pattern; it was read in the vendored source of iteration 1 and then run, on the Mac only, in a release build, each row in a process of its own. Heap at the peak for the 2 000 patterns of F1:

| Limit on one pattern | k = 50 | k = 500 | k = 2000 | k = 9999 |
| --- | --- | --- | --- | --- |
| None | 5.3 MiB | 121.6 MiB | 442.3 MiB | more than 1 536 MiB |
| 262 144 bytes | 27.7 MiB | 121.6 MiB | 442.3 MiB | refused, 2.3 MiB |
| 65 536 bytes | 27.7 MiB | 121.6 MiB | refused, 2.0 MiB | refused, 2.0 MiB |
| 16 384 bytes | 27.7 MiB | refused, 2.0 MiB | refused, 2.0 MiB | refused, 2.0 MiB |

A refusal is a build error that is not of the kind `Referencing`, so `check_result` would answer `NotSchema`. The schema of many different small patterns at 64 KiB takes 20.9 MiB with and without a limit.

What this means for F1: the shape that the review found can be bounded on macOS too, inside `check_result`, with no function of the platform. The design does not take it into CR7 in this iteration, and says so in the header of the specification, in 2.1, 2.4, K2, A14, U12 and section 12, for these reasons: the number decides which ordinary patterns a user may no longer write, and no pattern of a real schema was measured; any limit raised the cost of 2 000 small patterns from 5.3 to 27.7 MiB, which is not understood; the same option has a second limit, on the cache of a pattern, that was not tried; a pattern with lookaround was not tried; nothing of it ran on Linux; and it bounds patterns only, so the limit of the process stays the answer to a shape that nobody has found. It is proposed as a task of its own, with a row text in section 12. **Design review 2 should rule on it:** whether the row is right, or whether the limit belongs into 205 before its acceptance tests are frozen. Taking it into 205 would add one option to CR7, one constant to 5.2, a row to 6.3 and rows to the cases 30 and 32, and would change no case of today.

### The scratch of iteration 2

Under `target/design2-205/` of the task worktree, which git ignores; nothing of it is committed. `target/design1-205/` and `target/dr1-205/` were read and not written.

- `probe/`: a copy of the program of iteration 1 with four additions: it reads the peak of its address space from `/proc/self/status` on Linux, prints it with every result, has the shape of n patterns with a repeat count, and builds its validator with a limit on one pattern when a variable of its environment names one. The limit that the process sets for itself before anything else was in the program since iteration 1.
- `batches/`: `patterns`, `limit`, `floor`, `limit-mac`, `debug31`, `patlimit`. `out/`: the outputs and the build logs. `linux-root.sh`, `linux-user.sh` and `docker-cmd.txt`: what ran in the container and the command line that started it.
- `droprt/`: a program of 60 lines with `tokio` alone, for what case 67 rests on. Its `Cargo.lock` is a copy of the lock file of the workspace, which cargo cut down to the two packages.

### What was run in iteration 2

- **On the Mac**, as an ordinary user, offline: a release build of the probe, locked; the batch `patterns`; one row with the limit asked for (refused with `EINVAL`); a debug build and the batch `debug31`. Then the program `droprt` in a debug build, offline and not locked, because its lock file had to shrink: with `tokio` 1.55.1 a future that a local task awaits was polled once, and was dropped when the runtime was dropped while the handle of the task was still held outside.
- **On Linux**: one run of a container of `ubuntu:26.04` on arm64 (kernel 7.0.12-linuxkit, rustc 1.101.0), named `pero-linux-design2-205`, started with `docker run --rm --init` and a memory limit of 3 GiB, with the two volumes, the tmpfs and the read-only scratch folder of the task message. Inside, as the user `tester` under `timeout`: a release build, the batches `patterns`, `floor` and `limit` at 512, 256, 128 and 64 MiB, a debug build, the batch `debug31`, and `cargo clean` of `/tgt/u205/t`. It ended with 0.
- **On the Mac, after the container run:** a second release build of the probe, offline and locked, and the batch `patlimit` three times, with a limit on one pattern of 16 384, 65 536 and 262 144 bytes. This was not repeated on Linux.
- In the worktree: searches, among them the search of case 60 over the six frozen engine targets, and a search of the vendored source of `jsonschema` under `target/design1-205/vendor/` for the options of a pattern.
- `ls -d ~/.pero` at the start and at the end of the iteration: it does not exist. `df -h /System/Volumes/Data` before every build and before the container: 55 to 68 GiB free.

### What was not run in iteration 2

- Nothing was built into the engine and no case was run as a test, case 67 included: what was run for it is the behaviour of the runtime, not the engine. No `pero` binary, no acceptance test, no unit test of the workspace and no `scripts/check.sh`: the commit holds documents only.
- Nothing on x86-64.
- The `pero` binary under a limit on its address space, and its base.
- A schema of patterns beyond the cap of 1 536 MiB; any limit of Linux other than the one on the address space; any way to limit one process on macOS other than `setrlimit`; whether an option of the library bounds the size of one pattern; what a counting allocator costs the daemon; what the kernel and the service manager do when a check process takes all memory. Section 16 of the specification lists them as U9 to U14.

### Things the main session should know

- **Network at the setup of the container**, as in iteration 1 and in the review: the root of the container ran `apt-get update` and `apt-get install` (`gcc`, `libc6-dev`), and the container was started without `--network none`. The builds and every measurement ran offline, as an ordinary user.
- **A slip of the rules:** one typed command sent the output of a search through a pipe into `grep`, which the rules of this iteration forbid. It was a read of `docs/open-questions.md` and changed nothing. Two other typed commands sent a list through a pipe into `sort`, `tr` and `wc`. No pipe went into `head` or `tail`.
- Four searches printed long results into the session where a file would have been right.
- The build of `droprt` ran offline without `--locked`.
- The limit of the library on one pattern was found after the decision on F1 was written. It is reported and proposed as a row, not built into the design (above).
- No command was refused by the permission check.
- The scratch files hold paths of the machine (build logs). No committed file holds a machine path or a user name.

### Left on disk after iteration 2

- `target/design2-205/` in the worktree, about 250 KB: `probe/`, `droprt/`, `batches/`, `out/`, the two scripts, `docker-cmd.txt` and a copy of `rust-toolchain.toml`. Its build folder is gone: `cargo clean` removed it after the measurements (639 MiB), after `droprt` (20 MiB) and after the run with the pattern limit (180 MiB).
- In the Docker volume `pero-linux-target-137`: the folder `u205`, empty after `cargo clean` (800 MiB removed).
- What iteration 1 left is unchanged: `target/design1-205/` and `target/.rustc_info.json`. `target/dr1-205/` is the reviewer's.
