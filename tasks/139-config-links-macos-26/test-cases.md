# 139-config-links-macos-26: test cases

Design iteration 1. The statements are those of `spec.md`: K, Q and W of its section 6, T of section 7, V of section 11.

## Kinds

| Kind | What it is | Who writes or runs it |
| --- | --- | --- |
| A | An acceptance test, frozen, in the new target `tests/acceptance/tests/config_link_premise/` | The acceptance test author, from the specification |
| U | A unit test in the test module of `crates/pero-config/src/links.rs` | The developer |
| R | A reading of the diff | The code reviewer |
| C | A command and its result | The developer and the integration tester |
| I | A run on a named system | The integration tester (case 52); the publish (case 53) |

There are 28 cases: A 3, U 13, R 7, C 3, I 2. No number is used twice.

## Rules for every case

- No test sleeps, reads the time, uses the network or asserts how long something took (T5). A test works in a new temporary folder that it removes itself.
- `c` is a new temporary folder whose text is canonical: `std::fs::canonicalize` of it is the same text. `link(a, t)` makes a symbolic link at `a` with the text `t`. “Replaces by a rename” means: a new link is made under a spare name in the same folder and renamed over the name, so the name is a link at every moment.
- A swap case of kind A has the form of 137 T3 and T4, with what Q4 says: 4 rounds on both systems; a round ends when the reader has made 200 000 calls, the swapper 2 000 moves, and the reader has seen both of its two answers; a watchdog (`pero_acceptance::wait_for`) only ends a round that does not get there, and that round fails. Every answer is judged when it comes. **A failure that names an answer is never flaky and is never run again.** The cases of the target take turns, one at a time.
- A unit case uses a double of the private trait `Ask` (137, section 4.4). *A counting double* asks the system and records every question in its order. *A staged double* gives, for the questions that the case names, the answer that the case names, asks the system for every other question, and records all of them. Where a case says “the text of `x` gives no text `k` times”, the first `k` questions for the text of the entry `x` are answered with an error of the kind `InvalidInput`, and every later one by the system. The question about an entry (`about`) is answered by the system unless the case stages it.
- “The merged walk” in the column of the expected result is the walk of main 40cd2fb, in which `InvalidInput` from the question for the text adds the part (F4). What it gives is written down so that the reviewer can see that the case tells the two apart; no test runs the merged walk.

## The premise target (A)

These cases call no function of `pero-config`. They pass on main as it is (T3).

| No | Starting state | Action | Expected result | Statements | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | In a new temporary folder: `link(p, "one")`. A swapper that replaces `p` by a rename, in turn with the texts `two` and `one` | The reader calls, again and again: `std::fs::read_link(p)`; after an error of the kind `InvalidInput`, `std::fs::symlink_metadata(p)` and then `read_link(p)` again, until a text comes | Every call ends with the text `one` or `two`. Every `symlink_metadata` says “a symbolic link”. No call needs a sixteenth question that gives no text. The case fails, and names the answer, the round and the call, for: another text; an error of another kind from `read_link`; an error or another kind of entry from `symlink_metadata`; a call whose sixteenth question gave no text. It writes the first line of Q5 | Q1, Q4, Q5, K9 | A |
| 2 | The layout and the swapper of case 1 | The reader calls, again and again: `std::fs::symlink_metadata(p)`, and then `std::fs::read_link(p)` once | Every `symlink_metadata` says “a symbolic link”; any other answer fails the case and is named. The answer of `read_link` is counted as `one`, `two`, no text or anything else, and never judged; the two texts are what tells that the swap was seen. It writes the second line of Q5 | Q2, Q4, Q5, K9 | A |
| 3 | In a new temporary folder: `r1/f` with 1 byte, `r2/f` with 2 bytes, `link(cur, "r1")`. A swapper that replaces `cur` by a rename, in turn with the texts `r2` and `r1` | The reader calls, again and again: `std::fs::symlink_metadata` for `cur/f` | Every answer is counted in one of the five classes of Q3. No class fails the case. The round ends by Q4 when both sizes were seen; a round that does not see both is ended by the watchdog and fails. It writes the third line of Q5, with the first answer of the class “anything else” when there was one | Q3, Q4, Q5 | A |

## The walk (U)

| No | Starting state | Action | Expected result | Statements | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | In `c`: the file `r1/f`; `link(<c>/cur, "r1")`. A staged double: the text of `<c>/cur` gives no text `k` times | The walk of `<c>/cur/f`, with `k` = 1 and with `k` = 15, each with a new double | The walked path `<c>/r1/f` and the count 1, both times, from the one walk. The text of `<c>/cur` was asked `k` + 1 times and the entry `<c>/cur` was asked about `k` times. No question names a path in which `cur` is a part that is not the last. The merged walk returns the walked path `<c>/cur/f` and the count 0 | K1, K2, K4, K6 | U |
| 21 | In `c`: the file `k/own` with bytes of the test; `link(<c>/k/prod, "own")`. A staged double: the text of `<c>/k/prod` gives no text 2 times | `open_file` of `<c>/k/prod` through the double | The file `own`, with its bytes, after one attempt: the text of the link was asked 3 times and the entry was asked about 2 times. The merged walk ends both attempts as out of date and returns the error `a symbolic link took the place of a part of the path while it was read`, which is the answer of case 30 of `config_links` in the run of F1. A walk that ends the attempt at the first question without a text returns the same error | K1, D2, K3 | U |
| 22 | In `c`: the folders `r1/apps/app`, `r2/apps` and `main/app`; `link(<c>/cur, "r1")`. A staged double: the text of `<c>/cur` gives no text 1 time | The lookup of `app` with the roots `<c>/cur/apps` and `<c>/main` | `Ok(<c>/cur/apps/app)`. The text of `<c>/cur` was asked 3 times: without a text, with one, and at the end check. No question of the record names a path in which `cur` is a part that is not the last. The merged walk asks `read_link` for `<c>/cur/apps` and `symlink_metadata` for `<c>/cur/apps/app`, the question that failed in case 27 of `config_links` in the run of F1 | K1, K6, 137 E2 | U |
| 23 | In `c`: the two trees of the unit tests of 137 below `r1` and `r2` (the sources `a` and `b` with three files of 1 byte; the sources `b` and `c` with three files of 2 bytes); `link(<c>/cur, "r1")`. A staged double: the text of `<c>/cur` gives no text 1 time; a hook replaces the link by one with the text `r2`, by a rename, directly after the first listing of the space folder | The scan of `<c>/cur/space` | Exactly the result of the second tree, with no fault. The space folder was listed twice: the first attempt read the first tree by the kept text and was thrown away by its end check. The merged walk keeps nothing, lists the first tree, asks every entry through the link in the second tree, and returns that mix from one attempt, as case 20 of `config_links` got one in the run of F1 | K1, K6, 137 E2, 137 H1 | U |
| 24 | In `c`: `r1/a` and `r1/b` with 1 byte each, `r2/a` and `r2/b` with 2 bytes each; `link(<c>/cur, "r1")`; a space folder `space` with one source `app` whose workflows folder holds `a.yaml`, a link with the text `../../../cur/a`, and `b.yaml`, a link with the text `../../../cur/b`. A function of the test in the place of the question for the text: for `<c>/cur` its first answer is an error of the kind `InvalidInput`; at its second question for `<c>/cur` it replaces the link by one with the text `r2`, by a rename, and then answers from the system | The scan of `<c>/space` | `a.yaml` and `b.yaml`, both of the size 2, no fault, one attempt. The text of `<c>/cur` was asked 3 times: without a text, with `r2`, and at the end check. The merged walk returns the two files with two sizes and no fault, the mix of case 23 of `config_links` in the run of F1 | K1, K4, 137 P3, 137 H1 | U |
| 25 | In `c`: the layouts of the cases 20, 21, 22 and 23, each with a staged double in which the text of the one link gives no text at every question; the entry is a link, so the question about it says so | (a) The walk of `<c>/cur/f`. (b) `open_file` of `<c>/k/prod`. (c) The scan of `<c>/cur/space`. (d) The lookup of `app` with the roots `<c>/cur/apps` and `<c>/main` | Each returns. (a) The walk ends as out of date after exactly 16 questions for the text of `<c>/cur` and 16 questions about it, and asks nothing after them. (b) An error of the kind `Other` with exactly the text `a symbolic link took the place of a part of the path while it was read`, after 32 and 32 questions; nothing was opened. (c) `ScanError::Read` with the folder as given and a source of the kind `Other` with exactly the text `a symbolic link changed during each of the two attempts to read it`; no folder was listed. (d) `WorkdirError::Read` with the working directory `app`, the candidate of the first root as its path and that same source; nothing below `<c>/main` was asked | K2, K3, 137 E3, 137 E4 | U |
| 26 | (a) In `c`: a regular file `f`; a counting double with a hook that removes `f` directly after the first question for its text. (b) A regular file `g`; a staged double whose question about `<c>/g` answers with an error of the kind `PermissionDenied` | (a) The walk of `<c>/f`. (b) The walk of `<c>/g` | (a) The walk ends with an error of the kind `NotFound`: the error of the question about the entry. The text was asked once and the entry once. (b) The walk ends with that `PermissionDenied`, and the part was not added | K1 | U |
| 27 | In `c`: a regular file `f` and a chain of 40 links that ends at it; a second chain of 41. A staged double in which the text of every link gives no text 1 time | The walk of the head of each chain | 40 links: the walked path of `f` and the count 40. 41 links: an error of the kind `Other` with exactly the text `more than 40 symbolic links on the path`. A question without a text counts nothing | K4, 136 X9 | U |
| 28 | The layout of case 48 of 136: in `c`, `r1/a`, `r2/b`, `r1/b`, `r2/a`; `link(<c>/r1/s, "../cur/a")`, `link(<c>/r2/s, "../cur/b")`, `link(<c>/cur, "r1")`. A staged double: the text of `<c>/cur` gives no text 1 time; directly after its second question for `<c>/cur`, which gives the text, a hook replaces that link by one with the text `r2`, by a rename | The walk of `<c>/cur/s` | The walked path `<c>/r1/a` and the count 3. The text of `<c>/cur` was asked exactly 2 times and the entry once: when the walk came to `cur` the second time, it took the kept text and asked neither question | K4, 136 X12, K1 | U |
| 29 | (a) In `c`: a folder `d` with a file `f`. A counting double. (b) A double that answers from built values, as case 47 of 137 has it: a folder of the mode `0o1777` of the user 0; in it a link of the user 501 to a file, whose text comes at the second question; and a link whose first question for the text gives `InvalidInput`, whose second gives `PermissionDenied`, and which the question about the entry calls a link. The user is 502 | (a) The walk of `<c>/d/../d/f`, the walk of `<c>/d/`, and the lookup of `d` with the root `<c>`. (b) The walk of the path of each link | (a) The record holds no question about an entry for a path that ends with `/.`, and each question for the text of such a path was asked once. (b) The first: the error of 136 X13, of the kind `PermissionDenied`, with the walked path of the link and the id 501. The second: the error of 136 X14, `the symbolic link <link> may not be read by the user of the daemon` | K4, D7, 136 X4, 136 X13, 136 X14, 137 P8 | U |
| 30 | In `c`: a folder `d`. The path `<c>/d/n<NUL>n/x/y`, where `<NUL>` is the byte 0; a counting double | `open_file` of the path; the scan of it; the lookup of the working directory `app` with the path as its one root | Each ends with an error of the kind `InvalidInput`, carried as before: a refusal of the read, `ScanError::Read` with the folder as given, `WorkdirError::Read` with the candidate. The double was asked for the text and about the entry once each for the part with the byte, and nothing for the parts behind it | K5 | U |
| 31 | The unit tests that main has in `src/links.rs`, `src/sources.rs`, `src/workdir.rs` and `src/secrets.rs` | `cargo test -p pero-config` | They pass. The seven tests that section 9 of the specification names have new numbers of questions, as it says for each, and nothing that a call returns changed in them. No other test changed. `notes.md` lists each change with its statement | K8, section 9 | U |
| 32 | In `c`: the files `one` and `two`; `p`, a hard link to `one`. A counting double with a hook that replaces `p` by a link with the text `two`, by a rename, directly after the first question for the text of `p` | `open_file` of `<c>/p` through the double | The bytes of `two`, after one attempt: the question about the entry found the link, and the text was asked again. The text of `p` was asked 2 times. The merged walk needs its second attempt for the same file | K1, K8 | U |

## Readings (R)

| No | What is read | Expected | Statements | Kind |
| --- | --- | --- | --- | --- |
| 40 | `walk_from` in `crates/pero-config/src/links.rs` | An error of the kind `InvalidInput` from the question for the text of an entry is read in one place. The part is added to the walked path only on the branch on which the question about the entry said that it is no symbolic link. The questions in place are counted, and the count ends the attempt as out of date at `MAX_TEXT_ASKS`, which is 16. Nothing is kept and the count of links does not move for a question without a text. No sleep, no yield, no thread, no clock, no `target_os`, no `unsafe` | K1, K2, K4, K6, K7 | R |
| 41 | The diff of `crates/` against main | Only `crates/pero-config/src/links.rs` changed. Outside its test module the only other places that read an error of `Ask::text` are the two questions for a path followed by `/.` (136 X4, 137 P8) and the end check (137 E2), and they are unchanged | W4, D6, D7, K4 | R |
| 42 | The documentation comments of the module `links` and of `walk_from` | They say what W5 asks, and no comment in the file still says that `InvalidInput` means “no link” for an entry | W5 | R |
| 43 | `tasks/136-config-open/spec.md`, `tasks/137-config-scan-links/spec.md` and `tasks/137-config-scan-links/test-cases.md` | Each of the 20 new texts of section 8 stands in its file exactly once, at its place; no old text of section 8 is left; nothing else of those files changed | W6 | R |
| 44 | The new target `tests/acceptance/tests/config_link_premise/` | It calls no function of `pero-config`. Its lines have the form of Q5 and Q6 and are written directly to `std::io::stderr()`. It has no `cfg(target_os)` and no `unsafe`, starts no process, and reads outside its temporary folders only the two files of Q6. Case 3 judges no answer, and the cases 1 and 2 judge every answer when it comes | Q3, Q5, Q6, Q7, T4 | R |
| 45 | The seven unit tests of section 9 of the specification, in the diff | Each changed only in a number of questions or in a list of questions, as section 9 says. A changed result would be a finding against the specification | Section 9, K8 | R |
| 46 | The diff as a whole | No file of `scripts/`, of `.github/`, of `crates/pero-platform/` or of another target under `tests/acceptance/` changed; no `Cargo.toml` and not `Cargo.lock` | W2, W3, W4 | R |

## Commands and runs (C, I)

| No | Where | Command or run | Expected | Statements | Kind |
| --- | --- | --- | --- | --- | --- |
| 50 | The task worktree, on the Mac of the loop | `scripts/check.sh` | It passes. The four lines of `config_link_premise` are in its output; `notes.md` quotes them | W1, Q5, Q6 | C |
| 51 | The task worktree | `git diff --exit-code main -- tests/acceptance`, and `git diff --stat main -- crates Cargo.toml Cargo.lock` | The first names only new files below `tests/acceptance/tests/config_link_premise/`. The second names `crates/pero-config/src/links.rs` and nothing else | W2, W3, W4 | C |
| 52 | Linux, in a container, with the temporary folders and the build on an ext4 volume, as case 74 of 137 was run | `cargo test -p pero-config --lib`, and the targets `config_link_premise`, `config_links` and `config_open` of `pero-acceptance`, each run once | All pass. `config_links` and `config_open` write “20 of 20 rounds passed” for every swap case. The four lines of `config_link_premise` are in `integration-N.md`; on Linux its case 1 is expected to count no question without a text, and a count above zero there is reported as a finding for the person, not as a failure | V1, T3, K8 | I |
| 53 | The runner of GitHub with macOS, after the one push | The workflow `check-macos` for the task branch, started once (V2) | `config_link_premise` passed; `config_links` passed, 20 of 20; `config_open` passed. The four lines of `config_link_premise` are reported word for word (V3). A red run is read by the table of V5 and never run again | V2, V3, V4, V5, T1, K9 | I |
| 54 | The task worktree, at step 2a, before the development | `cargo test -p pero-acceptance --test config_link_premise` | The three cases pass against main as it is, on the Mac of the loop; the acceptance test author quotes the four lines in `notes.md` | T3, Q1, Q2, Q3 | C |

## Coverage

| Statement | Cases |
| --- | --- |
| K1 | 20, 21, 22, 23, 24, 26, 28, 32, 40 |
| K2 | 20, 25, 40 |
| K3 | 21, 25 |
| K4 | 20, 24, 27, 28, 29, 40, 41 |
| K5 | 30 |
| K6 | 20, 22, 23, 40 |
| K7 | 40 |
| K8 | 31, 32, 45, 52 |
| K9 | 1, 2, 53 |
| Q1 | 1, 54 |
| Q2 | 2, 54 |
| Q3 | 3, 44, 54 |
| Q4 | 1, 2, 3 |
| Q5, Q6 | 1, 2, 3, 44, 50 |
| Q7 | 44 |
| W1 | 50 |
| W2, W3 | 46, 51 |
| W4 | 41, 46, 51 |
| W5 | 42 |
| W6 | 43 |
| T1 | 53 |
| T2 | 20 to 32 |
| T3 | 52, 54 |
| T4 | 1, 2, 3, 44 |
| T5 | The rules for every case |
| T6 | 20 to 29 |
| V1 | 52 |
| V2 to V5 | 53 |
| Section 9 (the seven unit tests) | 31, 45 |

V6 and the requests of section 11 are the main session’s and have no case here.
