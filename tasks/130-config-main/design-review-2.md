Verdict: approved

# 130-config-main: design review 2

Reviewed at 3b21044: the difference `git diff 1c36910 3b21044` in `spec.md`, `test-cases.md`, `notes.md` and the section `## 130-config-main` of `docs/open-questions.md`, against `docs/concept.md`, `CLAUDE.md` of this worktree, the specification, the harness and the frozen tests of 020, the contracts crate on this branch, and the specification of 016 on main.

Open: 0 P0, 0 P1, 0 P2, 6 P3.

All ten findings of design review 1 are closed, in the statements, the examples and the test cases alike. What iteration 2 added is sound: the socket against the roots, the refusal of `..`, the main file as a regular file with a bound, the replaced control characters, and the access keys left to 133. The six findings below are minor and go to the backlog. None of them asks for another expected value in a test case.

## The findings of design review 1

1. **P2, the socket in the roots: closed.** Statement O4, decision D23, assumption A14 (in `docs/open-questions.md` too), `ConfigError::SocketOverlap`, step 7 of G1, and O2 and O3 reworded. The line in section 7 equals the message of section 5.5 and of case 3. Case 41 lost the socket `/s`; cases 68 and 69 and the fourth load of case 42 are new. The sixteen settings that case 68 expects were derived again from O4 by hand and run against the prototype: all agree.
2. **P3, the departure from “Errors”: closed.** Assumption A17 in section 11 and in `docs/open-questions.md`, worded for the person, and one sentence in D15.
3. **P3, `..` and links: closed.** V2, R2, D24, A15 and `ValueError::ParentComponent`; cases 6, 7, 28 and 42 changed and case 70 is new; the note for 131 passes the rules of “The roots” on, and the note for 300 asks for the comparison of the canonical paths. What is left of the wording is finding 3 below.
4. **P3, which of several faults: closed.** One sentence in step 2 of G1 and a convention of the test cases.
5. **P3, “contains” or “starts with”: closed.** “Starts with” in F3, in section 7 and in cases 21, 22 and 25.
6. **P3, the one-line rule: closed.** The paragraph of section 5.5 about `{file}`, `{path}` and `{variable}`; G5 without its condition; cases 3 and 74.
7. **P3, the main file has no bound: closed.** P6, P7, D25, A16, `MAX_FILE_BYTES`, `NotAFile`, `FileTooLarge`, and P5, G2, G4 and I2 changed; cases 1, 3, 19 and 64 changed and cases 71, 72, 73 and 75 are new. Finding 2 below is about its edge.
8. **P3, the retention settings: closed.** The known limit in R1, D13 and A9; A18 and the notes for 230 with 231 and for 232.
9. **P3, the notes: closed**, all five sentences: the names for every later task of the crate, the place of `--config`, the log level of a client, `pero wrapper`, and the length of the default socket path with the mode of the folder of the data root.
10. **P3, the strict choices for the person: closed.** A fourth and a fifth note. Finding 1 below asks the same for the choices that are new in iteration 2.

## Answers to the points of the main session

1. **O4 and `SocketOverlap`: sound, and “holds a root” stays.**
   - The comparison is that of O1: the components of `std::path::Path::components`, not the texts. So `/d2` and `/s2` next to the roots `/d` and `/s` are accepted (case 41), and `/d/` and `/srv//d/.` are the data roots `/d` and `/srv/d/` (case 68, loads 4 and 5). The error keeps both texts as they were given.
   - “Holds a root” refuses nothing that can work. The root lies inside the path of the socket, so that one path would have to be a socket file and a folder. It is the third case of “overlap” in O1, found by the same comparison and reported by the same variant.
   - The default socket is never refused, as O4 says. If `<data root>/pero.sock` were the spaces root or the apps root, lay inside it or held it, the data root itself would overlap that root, and O1 refuses that first.
   - The order is defined and tested: the roots before the socket (step 7 of G1, case 69), and the spaces root, the apps root, the data root (case 68, loads 11 to 13 and 16).
   - It stays compatible with 020. A sandbox has its socket next to the three roots and uses a canonical path, so O4 and the rule for `..` accept it. Every load of the cases of iteration 1 that must succeed still succeeds: checked by hand for all of them, and run for cases 6, 8, 9, 10, 14, 28, 45 and 49.
2. **`..` is refused: right, also for `HOME`.**
   - With R2 every root and every socket that a load returns is a path of V2, which is what makes O1 and O4 a comparison of components. A `HOME` with `..` that were taken would give default roots outside that rule.
   - Pero does not set `HOME`, and it does not fail on it either: such a `HOME` gives no home folder, the way out is in the message (set the three roots), and R4 keeps a `HOME` that no default needs from being looked at. A `HOME` with `..` is close to non-existent in practice.
   - The message of `NoHome` says that `HOME` “does not name” the home folder, which is loose for a `HOME` that is set and refused. It was so for a relative `HOME` in iteration 1 and is not reopened.
   - The rule reaches 131 and 132 through the notes (“a folder or a file that a key of yours names is a path of V2”; the two checks are extended). The canonical comparison reaches 300. Three things are missing in the wording of that note, none in what this crate does: finding 3.
3. **The main file is a regular file of at most 1 048 576 bytes: sound.**
   - The read is bounded whatever the path names: P7 holds for every read, and case 75 has the reviewer check that no call reads the file without the bound. So a path that is replaced by `/dev/zero` between the question and the open cannot fill the process. What is left is a named pipe put in place in that moment: the open waits. P6 says that this is not fixed, and G4 says more than that: finding 2. Whoever can replace the main file can set every setting of the daemon, so this is minor.
   - A link to a regular file is read, a dangling link is `Read` with `NotFound`, a link to a folder is `NotAFile` (case 71). The question follows links, as P6 says.
   - A folder is `NotAFile` in place of `Read`: a better line than “Is a directory (os error 21)”, and no frozen test of 020 meets it.
   - **Refusing `/dev/null` is acceptable.** The file stays optional as the concept means it: without the option and without `PERO_CONFIG` no file is read. Programs need `/dev/null` as “no file” where they read a usual place by themselves, and Pero has none (A1). The one use left is to switch off a `PERO_CONFIG` that is set, for one command, and the empty value does that: `PERO_CONFIG= pero …` (E1). A narrower rule, which refuses only what waits and reads a device through the bound, would take `/dev/null` and would make `/dev/stdin` and `/dev/fd/N` behave differently on the two systems. “A regular file” is one rule with one message that names the path. It is a choice that a person meets, so it belongs among the notes for the person: finding 1.
4. **Control characters replaced by U+FFFD: sound.** Three texts are named exactly, the fields keep what was given, so `file()` and the fields can be compared and used again, and the `{:?}` form of an error still shows the escapes. Cases 3 and 74 fix the texts and that the fields are unchanged. `message` keeps its space (F3), unchanged from iteration 1.
5. **D26: fits the concept, and the note for 133 is complete as far as this task reaches.** The concept has no example of the configuration file: its two code blocks are workflow YAML. It says in prose that the daemon configuration names the administrators and lists the access to each space, and that access exists only in the space file. No name for either key exists before 133, so a main file cannot hold one that this task would have to know. Refusing is right: a key that is accepted and ignored would be an access rule that nothing enforces. No frozen test uses a name for access or for the administrators as an unknown one. One sentence is missing in the note: finding 6.
6. **Case 72 ends by itself and cannot hang a test run.**
   - Run on macOS with a load that is wrong and opens the pipe, and a watchdog of 2 seconds in place of the 60 of `wait_for`: the test fails when the watchdog ends it, the other test of the binary runs, the run ends by itself with the exit code 101 two seconds after its start, and no process is left. The thread that waits in `open` ends with the process. With `wait_for` a wrong load costs 60 seconds once, because the test fails at the first of its two loads.
   - The rules of section 10 of 020 are kept: no signal from the test and none from `mkfifo`, no sleep and no read of the time outside `wait_for`, no `pero` process. `mkfifo` is in `/usr/bin` on macOS and belongs to coreutils on the Linux runner.
   - Three things the case leaves to the author: finding 5.
7. **Nothing sound was lost.**
   - The 82 numbered decisions, statements and assumptions of iteration 1 are all there with their numbers; twelve are new: D23 to D26, P6, P7, O4, A14 to A18.
   - The 67 cases of iteration 1 are all there with their numbers; eight are new. By kind: 62 A (55 and 68 to 74), 3 U, 4 C, 6 R (5 and 75).
   - Every one of the 50 statements of section 6 has a case, the coverage table equals the “Checks” columns case by case, and every case names a statement or a section.
   - Size: about 600 lines of product code, 300 of unit tests and 1 700 of acceptance tests in one crate. It fits one pull request.
8. **The list for the person** is below. The five notes of `docs/open-questions.md` are right; three choices of iteration 2 are missing from them: finding 1.

## Findings

### 1. P3: three choices of iteration 2 are not among the notes for the person

- **Where:** `docs/open-questions.md`, the five notes “For the person” under `## 130-config-main`; assumptions A14, A15 and A16; test cases 68, 70 and 71 to 73. `CLAUDE.md`, “Source of truth”. Design review 1, finding 10.
- **What is wrong:** the acceptance tests freeze three more choices that the concept leaves open and that a person can meet: `--config /dev/null` and a process substitution are refused (A16); a root or a socket with `..` is refused, and a `HOME` with `..` gives no default roots (A15); a socket in the spaces root or in the apps root is refused (A14). Each is recorded as an assumption, and none is a note for the person, as the five others are.
- **What resolves it:** three notes, each with the other choice. The one for A16 also says how a `PERO_CONFIG` that is set is switched off for one command: with the empty value, because the option cannot name “no file”.

### 2. P3: G4 promises more than P6 keeps

- **Where:** G4, second sentence (“No path of the main file makes a load wait for another process”); P6, last sentence; G2; test cases 64 and 75 (“asked once”).
- **What is wrong:** P6 leaves open what becomes of a path that is changed between the question and the open, and G4 has no such condition. A named pipe that is put in place in that moment makes the open wait. Cases 64 and 75 allow one question about the kind, so a developer may not look again at the file that was opened, which would at least refuse a device that was put in place before it is read. Linux also has files that are regular by their kind and wait on a read, such as `trace_pipe` of the trace file system.
- **What resolves it:** G4 takes the condition of P6: “a path that names the same thing during the load”. Or P6 allows a second question on the open file, and cases 64 and 75 say “before the open, and again on the open file”. The pipe itself can only be closed by an open that does not wait, which needs a flag that differs by system and so belongs to `pero-platform`: a task of its own, if it is ever wanted.

### 3. P3: “exact for every overlap that no link hides” is not exact, and the note for 300 has three gaps

- **Where:** D10, D24, O1, A8 and A15; section 10, the note for 300, “Links”, and the note for 131. Concept, “Layout on disk and configuration” (“the daemon writes only into the data root”).
- **What is wrong:**
  - On a volume that ignores upper and lower case, which is the default on macOS, `/Srv/Pero/Data` and `/srv/pero/data/spaces` are two texts and one tree. Checked: `Config::load` of the prototype accepts the pair, and `std::fs::canonicalize` returns the name as it is stored, so the comparison that the note asks of 300 does see it. The sentences that call the comparison of texts exact up to links say too much, and the note names links only.
  - The note for 300 compares the three roots and the socket. The folders that 131 adds, a space with an explicit path and an apps root of a space, are in the note for 131 for the texts only.
  - “Once the folders exist”: the daemon creates the folder of the data root before it binds. When a link in that path leads into the spaces root, the folder is created there before anything is compared, and an empty folder in the spaces root reads as a space. And a root that does not exist when the daemon starts is never compared.
- **What resolves it:** “exact for the texts” in place of “exact for every overlap that no link hides”, as O1 already says in one place. Three sentences in the note for 300: the comparison also finds names that differ only by case; it covers the folders of 131; and the canonical path of the deepest folder of the data root path that exists is compared before the data root is created, with a word on a root that is missing at the start.

### 4. P3: two cases freeze a socket path that cannot be bound

- **Where:** V2 (“nothing is trimmed”), O2; test case 28 (`socket = "/run//p.sock/"`) and test case 41 (the socket `/d/pero.sock/`); section 10, the note for 150.
- **What is wrong:** both loads must succeed, and `bind` refuses a path that ends with `/`. Checked on macOS in a temporary folder: “No such file or directory”. The daemon then fails at its start with a line of the system that does not say what is wrong with the setting. Iteration 1 had the socket `/` in case 28, which O4 now refuses; the two new texts put the same question into frozen tests again.
- **What resolves it:** one of two. A sentence in the note for 150, next to the one about the length: this crate accepts a socket path that ends with `/`, and `bind` reports it. Or the two sockets leave the cases, so that a later task can refuse such a path without a change of frozen tests; case 68 already holds a `/` at the end for the comparison.

### 5. P3: case 72 leaves three things to the author of the test

- **Where:** test case 72; D19; 020, section 10, the note for all tasks that use the harness (“wait only through `wait_for`”), and H1. `CLAUDE.md`, “Tests and time”.
- **What is wrong:**
  - The case does not say that the thread is never joined. A scoped thread or a `join` on the failing path would wait for the `open` for ever, and the watchdog would end nothing.
  - A load that panics closes the channel, and a poll that only calls `try_recv` then waits the whole watchdog for a result that cannot come.
  - The case does not say how the end of `mkfifo` is waited for. `Command::status` waits outside `wait_for`; it ends at once, and H3 of 020 is the precedent, but the note of 020 is worded without an exception.
  - D19 calls the wait “the use that `CLAUDE.md` allows”. The rule speaks of an event of a real process, and this is a thread of the test process. It is the same kind of wait, and D19 can say so.
- **What resolves it:** three clauses in the case: the thread is started with `std::thread::spawn` and never joined; a poll that finds the channel closed fails the test at once; `mkfifo` is run to its end with `Command::status`. And one clause in D19.

### 6. P3: one sentence is missing in the note for 133

- **Where:** section 10, the note for 133; D16; D26. Concept, “Access to spaces” (“An administrator sets this, not the user”).
- **What is wrong:** the main file is read once, at the start (D16), so a change of the administrators takes a restart of the daemon. For the access key of a space file it depends on what 131 decides about reading a space file again. Taking access away is the case where that matters, and the note does not name it.
- **What resolves it:** one sentence: 133 says when a change of the administrators and of the access to a space takes effect, with D16 for the main file and the answer of 131 for the space file.

## For the author of the acceptance tests

Finding 5 can be kept within case 72 as it is written: start the thread with `std::thread::spawn` and do not join it, let a poll fail the test when the channel is closed, and run `mkfifo` to its end with `Command::status`. Nothing else in the findings touches an input or an expected value.

## For the person

Choices of this design that the concept leaves open and that the acceptance tests will freeze. Each can be changed later only through a reviewed change of the tests.

Noted for the person in `docs/open-questions.md`:

- No usual place for the main file: it is read only when `--config` or `PERO_CONFIG` names it (A1, case 17).
- No retention by default: nothing is deleted until a rule is set, and a variable cannot remove a rule that the file sets (A9, case 5).
- The default socket is `pero.sock` in the data root, so the daemon creates the folder of the data root before it binds (A3, case 5).
- Every command stops on a `PERO_DAEMON_` variable that names no setting and on any fault of the main file, also in a setting that the command does not use (A5, A6, cases 33 and 46).
- Without a usable `HOME` the three roots have no default and must be set (A2, case 7).

Recorded as assumptions only (finding 1):

- The main file must be a regular file of at most 1 048 576 bytes: `--config /dev/null`, a process substitution and a folder are refused (A16, cases 19 and 71 to 73).
- A root or a socket with a `..` component is refused, and a `HOME` with one gives no default roots (A15, cases 42 and 70).
- The socket may lie in the data root or outside all roots; it may not be a root, hold one, or lie in the spaces root or in the apps root (A14, case 68).

Also for the person to see, and frozen by no test of its own: `ConfigError::File` keeps the fault of the TOML reader in its fields and not as a source, a departure from the letter of “Errors” in `CLAUDE.md` (A17); and until 133 a key for access or for the administrators in the main file is refused as unknown (D26).

## Checked and sound

- No decision, statement, assumption or case was removed or renumbered; the coverage table and the “Checks” columns agree.
- The 34 tests of the designer’s prototype pass again: 14, 6, 12 and 2.
- `AccessLevel` and `SpaceName` exist in the contracts; `MAX_REQUEST_BYTES` is 1 048 576, the bound that D25 takes over; `StepLoad::limit` is a `u32` in 016 on main.
- 020: M5 speaks of records “of the level `info` or above”, as the note for 300 says; `wait_for` has the signature that case 72 uses; the acceptance crate already depends on `tempfile`.
- The names that the frozen tests use as unknown are all in the list of the note “Every later task of this crate”.
- Nothing of a later wave is built, no dependency is new, and the crate still has no code that differs by system.

## How this was checked

A scratch crate, `target/review2-probe-130/` in the task worktree, which depends on the prototype of the designer in `target/design-probe-130/` and changes nothing there. It holds cases 41, 68 and 69 written out from `test-cases.md` alone, the loads of iteration 1 that must still succeed, the pair of names that differ by case, the kinds that the system reports for `/dev/null`, `/dev/stdin`, `/dev/fd/0` and `/dev/tty`, and the run of case 72 with a wrong load, under a time limit of 30 seconds. Its tests write only into temporary folders that they remove; nothing opened the pipe for writing and nothing was signalled. The check of `bind` used a temporary folder that removed itself.

Not checked: nothing ran on Linux. Case 72 and the cases with a device, a socket and file names with control characters first run there in GitHub Actions.

Leftovers. `target/review2-probe-130/`, 40 KB of sources after `cargo clean` there, is below `target/`, ignored by git, and goes with the next `cargo clean` in the worktree; the build output of the designer’s prototype, which this review built again, was removed with `cargo clean` in its folder. Three small files in the scratch folder of the session can only be removed with `rm` and stay: `/private/tmp/claude-502/s/192299795534/scratchpad/spec1.md`, `/private/tmp/claude-502/s/192299795534/scratchpad/tc1.md` and `/private/tmp/claude-502/s/192299795534/scratchpad/t0.txt`. They hold the specification and the test cases of iteration 1 and one number. They are listed in `notes.md` too.
