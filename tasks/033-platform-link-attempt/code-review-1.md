Verdict: approved

# Code review 1 of 033-platform-link-attempt

Reviewed: the branch `task/033-platform-link-attempt` at `19b8694` (development 1), as the local diff `origin/main...HEAD`. The developer's commit changes `crates/pero-platform/src/attempt.rs` (new), `lib.rs`, `sys/mod.rs`, `walk.rs` and `notes.md`. Nothing was pushed.

No P0, P1 or P2 finding is open. Five P3 findings go to the backlog; three of them are seeded faults that no test of the branch notices. `scripts/check.sh` is green in the worktree on macOS 27, and the Linux lint and the platform targets are green in a container. The freeze holds: `git diff --exit-code b8d2526 HEAD -- tests/acceptance/tests/platform_attempt` is empty, and the branch changes nothing else under `tests/acceptance/`.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. `crates/pero-platform/src/sys/mod.rs:278` and `:279`, `crates/pero-platform/src/walk.rs:429`.** K1, R3 (case 2), C2, H4, D6; section 13, the first limit. No test holds that the change date of a hold is the change date of the link. The seeded faults `s-ctime-const` (every hold gives the date 0) and `s-ctime-nanos-0` (the nanoseconds are dropped) pass all 154 unit tests, every fixed case of `platform_attempt` and of `platform_walk` on ext4, tmpfs and APFS, and every swap case: unit cases 46, 49 and 60 hold the comparison through the double, and unit case 53 of `sys::tests` asserts every other field of a hold but not the two new ones. On ext4 the frozen case 26 then counts 957 and 1 307 mixes in 40 000 calls and passes, because a mix is a counted answer there; the branch as it is counted 0 in 3 000 000 calls. So the value works today, by measurement, and a later change that loses it reaches main unseen and gives the rule “number and text” that D6 gave up. One assertion beside case 53 (the two fields against `ctime()` and `ctime_nsec()` of the test's own `symlink_metadata` of a link at rest) would hold it.

2. **P3. `crates/pero-platform/src/attempt.rs:449`, `:480` and `:508`.** R3 (“the device and the file number”), unit cases 45 and 46. The seeded fault `id-number-only` (a record is found by its file number alone, the device ignored) passes every unit test, every fixed case and every swap case on the three file systems: no case gives one file number on two devices to one attempt. With the fault a link on a second volume that has the number of a held record is answered with the text of the other link, and the attempt never holds.

3. **P3. `crates/pero-platform/src/walk.rs:30`.** K4 (“what the attempt shares … may be made visible inside the crate”). `MAX_ASKS` became `pub(crate)`, and nothing outside `walk.rs` names it: `attempt.rs` and its tests do not use it. A visibility that no statement asks for.

4. **P3. `crates/pero-platform/src/attempt.rs:1605` (case 51) and `:2461` (case 66).** R2 (“counts among the sixteen”), X1; `notes.md`, “The test double is shared”. Under the seeded fault `w-hold-late-uncounted` (a late hold that is made again is not counted towards the sixteen holds of a step) these two unit cases do not end: each ran into my limit of 10 seconds, alone, because the last answer of their script repeats. Case 60 fails by its assertion, so the fault is caught, but the run of the crate would only end by the 30 minutes of the pull request check. The sentence of the notes that “a broken rule cannot make a unit test wait” is too wide.

5. **P3. `tasks/033-platform-link-attempt/notes.md:611`, `:614` and `:618`.** Three statements of “Development 1” are not what the code or the runs say. Line 618: the crate has 154 unit tests on Linux and 157 on macOS, not 154 on every system. Line 611: a hold that finds no symbolic link is `Halt::OutOfDate` from the shared `hold` (`walk.rs:880`); `Halt::NotRegular` is made only by the open of `open_walked` (`walk.rs:606` and `:1029`), which an attempt never calls, so the arm at `attempt.rs:638` cannot be reached. The comment in the code says it rightly. Line 614: see finding 4.

## The nine points

### 1. `walk.rs`

I read the difference of the file line by line, the part made by a program included (the wider visibility of the test double and its listing). Every change is one that K4 allows:

- visibility: `PERMISSION_BITS`, `Id`, `Kind`, `About`, `Seen`, `Held`, `Ask`, `System`, `Part`, `parts`, `Halt`, `open_with`, `walk_with`, `as_path`, `owned_path`, `with_name`, `question`, `look`, and the test module with its double, each to `pub(crate)`; `MAX_ASKS` too, which nothing needs (finding 3);
- new values: `About` carries the size and the two dates, `Seen` the change date, both read from the answer that was already there;
- the listing: `Ask::list`, the type `Names` over `std::fs::read_dir`, and `System::list`. The walk of one path never calls it;
- the trait `Links`, with the walk's own `Kept` as its first implementation, whose three methods are the three places where `step` touched `Kept` before;
- `cross`, which is the tail of `step` moved into a function, statement for statement and in the same order: the record, the rule of the sticky folder at the last part, the count, the empty text, the absolute text, the parts;
- `hold` with the condition `nothing`, which the walk of one path gives as `|_| false`, so that its new arm is never taken there.

The names of the functions of `main` are all still there, and the 23 unit tests of `walk::tests` have their names and their assertions; the test module changes only in its double, which got the listing, and where a built value got the new fields. So `open_walked` and `walk_path` answer as before in every case, by the reading. Two faults show that the tests would notice the two ways in which the split could have changed them: `w-walk-late-again` (the walk of one path makes a late hold again) fails unit case 61 of the attempt and, on ext4, five swap cases of the frozen `platform_walk`, which name `Changed`; and the faults in `cross` and in `Links for Kept` fail cases of `walk::tests` and of `platform_walk` (the table). Nothing in the difference is there that no statement asks for, but the visibility of finding 3.

### 2. The rules of the attempt

Read against the specification statement by statement; each holds.

- *The first 40 held, the rest not (R4, B1).* `attempt.rs:500`: the handle is kept when the index of the new record is below 40. Unit case 44 asserts the border after every link (40 alive, never more than 41, none after the check and after a drop); the faults `hold-39`, `hold-41` and `hold-all` each fail it.
- *The end check (C1 to C6).* `attempt.rs:524` to `:550`: the kept paths in the order in which they were kept; a held record by one question, a symbolic link with its device and number; a record that is not held by one hold, with the number, the text, the change date and a link count above 0; the first failure ends it; nothing is asked twice. An attempt that is out of date asks nothing (`:817`), a full one is checked.
- *A late hold (R2, D16, D19) and G4.* `attempt.rs:446` to `:472`: a hold with the link count 0 is the answer when its number is that of a held record, or when the link is new and fewer than 40 records exist; it is made again in every other case, inside the sixteen holds of the step. The link count of a question is read nowhere in `attempt.rs`. Unit case 66 has the three parts of G4, case 60 the part whose question counted 0, case 49 both kinds of record at the end check, case 43 the two assertions on the record of the last link.
- *The second path of a held link (R3, case 1).* The record answers, the path is kept and counts for the bound, the new handle is closed, and neither text nor date nor link count is compared; 028 L2 is judged before (`:474`).
- *The mark of a place (Q8).* One `static AtomicU64`, and no other static, thread-local value or cache in the file. `OtherAttempt` comes after the state and before the name (Q5), and asks nothing.
- *X1 and the two states.* Out of date and full are set in one place (`attempt.rs:627` to `:658`) and read first by every call; every other error leaves the attempt open and its records kept.
- *The listing (Q3).* An item that is an error is handed on as `AttemptError::Io` with the walked path of the place, and the items behind it still come.
- *`#[must_use]`.* On the type and on `holds`, with the two texts of section 4. The ten messages are those of section 4, word for word.

### 3. Handles

Every handle of a link is either moved into a record or dropped before the function that made it returns: a hold that is made again is closed before the next open, a hold on a mount with `nosymfollow` and one that makes the attempt out of date are closed by scope, the handle of a second path of a held link lives until `make` returns and is the forty-first, and the hold of the end check is closed before the next path is asked. `holds` clears the records, and a drop of the attempt drops them. So an attempt has at most 41 descriptors for links on every path, and a low limit cannot be passed by the attempt itself. When the process has none left, a hold answers `Io` (an answer, X3) and the end check of a link that is not held is false; nothing leaks. On Linux with the limit 1024 the frozen case 12 (10 000 links) passes, and fails with the fault `hold-all`.

No question of the attempt is given a path with a link that it has not read, inside the premise: the question and the hold do not follow the last part, and every part before it is walked. The two calls that would follow a link which took the place of a walked folder meanwhile are the listing and `enter` (the path with `/.`); both are what Q3 and Q4 ask, and the premise excludes that replacement.

### 4. `unsafe`

None is added, directly or through a call. The difference of the branch holds no `unsafe` and no `allow(`. `sys/mod.rs` gets two fields and two reads of the `Metadata` that `hold_link` already had. `attempt.rs` reaches the system through `std::fs::symlink_metadata`, the hold of `src/sys/` and `std::fs::read_dir`, and through nothing else; it has no foreign call, no clock, no sleep, no lock and no read of the environment (rows 70 and 71).

### 5. Platform differences

`attempt.rs` holds none of `target_os`, `libc::` and `unsafe`; no other crate changed. Both branches of `src/sys/` are as they were, and the same tests ran on macOS and on Linux.

The new code rests on two values of the handle of a link that earlier tasks did not use for a decision: its link count (already read by 028) and its change date. Nothing of that is one of the known differences of macOS 26. The known ones are met on the cautious side: a question that gives `InvalidInput` is asked again sixteen times in a walk and is “does not hold” at the end check, and a handle that gives no text after its name was replaced is a hold that gave nothing, so at the end check the path does not hold. The walked path of a place has no link at its last part, so `enter` does not build the path with a slash behind a link. Not verified: macOS 26 itself. If a link at rest counted 0 there (G4), the frozen cases 4, 8, 12 and 13 would name `OutOfDate` in the run of `check-macos`.

### 6. Errors and code rules

`AttemptError` is a `thiserror` enum with the failing value in every variant and the cause as `#[source]` in `Io`; no message holds a secret, each starts in lower case and ends without a full stop. Outside the tests the file has no `unwrap`, `expect`, `panic!`, `todo!` or `unreachable!`; the two places where an index could not be found return out of date. No time, no printing, no new dependency, no manifest changed. The lint is clean on macOS and on Linux.

### 7. The unit tests

27 tests, one for each unit case of `test-cases.md`, and each does what its row says. They assert counts of questions by kind and path, the handles that are alive, and the answers; none reads a private rule back from the code it tests. One remark: the sentence of row 49 “also when the script has replaced the link twice in between” has no staging of its own, because a double cannot tell it from a hold with the same three values. No test waits for time, uses the network or leaves the temporary folder. With the code of the branch no test can wait: a path that no script names fails at once, and every loop is bounded by sixteen. With that bound broken for late holds, cases 51 and 66 do not end (finding 4).

I seeded 73 faults in a scratch copy, switched by an environment variable, and ran each against the unit tests and the frozen targets. 69 fail a unit test or a fixed case; `w-hold-late-uncounted` fails case 60; three fail nothing (findings 1 and 2). The twelve faults of the developer's table fail exactly the unit cases that his table names, on macOS and on Linux. The two that he did not try against the frozen tests: `hold-all` fails the frozen case 12 on Linux under the limit of 1 024 descriptors and passes it on macOS; `late-all` fails the frozen case 24 on ext4, which names two calls in a row that were out of date, and passes it on tmpfs and on APFS.

### 8. The developer's readings

- *A hold that is made again.* The three cases of R2 with D16 and D19, as written. A reading that the specification allows, and the only one.
- *The bound before the link is opened.* R6 and the comment of `new` in section 4 say it. Not a reading.
- *The order of the end check.* C2: the order in which the paths were kept. Not a reading.
- *The map by number.* How the records are found; no statement is touched.
- *`holds` clears the book.* R7 and B1. The value is consumed, so the handles would be closed by the drop as well; the clearing lets the unit tests see it.
- *A hold that is no symbolic link.* The behaviour is right (out of date), the description in the notes is not (finding 5).
- *The order of Q5.* The statement itself.
- *Case 42 counts the target twice.* Row 42 lists “the part of the text and the look”, which are two questions about one path, as `walk_path` asks them (K4), and ends with “Nothing is asked twice”. The developer read that sentence for the entry and the folder. It is the reading that agrees with the list of the row and with 028; the wording of the row could be made plain at a specification review, and nothing waits for it.
- *The shared double.* Section 7 and K4 allow it; it exists in test builds only.

No reading is a decision that the specification did not take.

### 9. Size and shape

`attempt.rs` has 823 lines before the tests, of which about half are the doc comments and the error type that section 4 prescribes. The logic is two types: `Book` (the records, the rule of a hold, the end check; about 110 lines) and `Attempt` (the states and the five calls; about 230 lines), over the walk of 028, which is shared and not copied. It reads in one sitting. Nothing of another row is built: no file handle (039), no caller in another crate (138), nothing of the second or third wave.

## The seeded faults

The unit cases are of `attempt::tests` (a) and `walk::tests` (w). The fixed cases are the cases 1 to 14 of `platform_attempt` on Linux, as they fail on ext4; on tmpfs the same fail, but the cases 10 and 13, which do not run there. “none” is a fault that the column does not notice.

| Fault | What it breaks | Unit cases that fail | Fixed cases that fail |
| --- | --- | --- | --- |
| `late-used` | A late hold is never made again | a51, a60, a65, a66 | none |
| `old-condition` | A hold is late only when the question had counted above 0 | a49, a60, a65, a66 | none |
| `end-late-ok` | A late hold holds at the end check | a49 | none |
| `unheld-number-only` | The end check of a link that is not held, by the number alone | a49 | none |
| `no-ctime` | The change date is compared nowhere | a46, a49, a60 | none |
| `r3-skip` | A known number of a record that is not held is taken without text and date | a46, a51, a60 | none |
| `hold-41` | 41 links are held | a43, a44, a46, a49, a51, a60, a65, a66 | none |
| `second-path-unkept` | The second path of a held link is not kept | a45, a50, a65 | none |
| `x1-not-sticky` | Out of date does not stay | a46, a51, a54, a56, a60, a66 | none |
| `item-error-dropped` | An item of a listing that is an error is left out | a56 | none |
| `hold-all` | Every link is held | a43, a44, a46, a49, a51, a59, a60, a65, a66 | 12 (Linux; not on macOS) |
| `late-all` | Every late hold is made again, also of a held link | a65, a66 | none; swap case 24 on ext4 |
| `hold-39` | 39 links are held | a44, a46, a51, a65, a66 | none |
| `late-held-again` | A late hold with the number of a held record is made again | a65, a66 | none |
| `late-unheld-used` | A late hold with the number of a record that is not held is used | a60 | none |
| `late-new-again` | A late hold of a new link is made again below 40 records too | a65, a66 | none |
| `late-new-over-40-used` | A late hold of a new link is used after 40 records too | a51, a60, a65, a66 | none |
| `bound+1` | The bound lets one path more in | a45, a52 | 11, 12, 14 |
| `kept-refused` | A full attempt does not answer a kept path | a45, a52 | 11 |
| `bound-after-open` | The bound is checked after the hold | a45, a52 | none |
| `nofollow-late-skipped` | The mount is not judged for a late hold that is used | a65 | none |
| `nofollow-after-record` | The record is kept before the mount is judged | a54 | none |
| `r3-held-compares-text` | The text is compared for a held record | a45, a50, a65 | none |
| `id-number-only` | A record is found by the number without the device | none | none |
| `no-end-check` | `holds` is true without a check | 13 cases | 7, 8, 10, 11, 13 |
| `end-path-order` | The end check in the order of the bytes of the paths | a46, a49, a50, a65, a66 | none |
| `held-unchecked` | A held record is not asked at the end | 12 cases | 7, 8, 10, 11 |
| `end-retry` | The end check asks a held path again after no answer | a48 | none |
| `end-held-any-kind` | A held path may name any kind with the number | a48 | none |
| `end-held-late-fails` | The link count of the question is read for a held link | a48, a49, a65, a66 | none |
| `unheld-unchecked` | A record that is not held is not asked at the end | a43, a44, a46, a49, a65, a66 | 8, 13 |
| `end-unheld-no-id` | The number is not compared at the end for such a record | a43, a49 | none |
| `end-unheld-no-text` | The text is not compared at the end for such a record | a49 | none |
| `end-no-stop` | The end check goes on after the first path that fails | a48 | none |
| `mark-same` | Every attempt has one mark | a64 | 14 |
| `other-place` | A place of another attempt is taken | a64 | 14 |
| `error-records-dropped` | An error that is an answer forgets the records | a43, a53, a54, a58, a62 | 7 |
| `full-not-sticky` | Full does not stay | a52 | 11, 14 |
| `walk-no-state` | `walk` does not read the state | a46, a51, a52, a56, a66 | 11 |
| `abs-unchecked` | A text without `/` in front is walked | a55 | 2 |
| `nul-unchecked` | A text with a NUL byte is walked | fails; the name was not read from the log | 2 |
| `names-ok` | `entry` takes every name | a55 | 3 |
| `place-after-name` | The name is judged before the place | a51, a52, a56, a64, a66 | 14 |
| `state-after-place` | The place is judged before the state | a51, a52, a56, a66 | none |
| `entry-kept-asks` | `entry` asks about a kept path | a40, a41, a43, a62 | none |
| `entry-asks-twice` | `entry` asks the entry twice | a41, a42, a47, a54, a62 | none |
| `entry-count-0` | A place carries no count of links | 19 cases | 1, 3, 4, 5, 7, 8, 10, 11, 12, 13 |
| `list-no-state` | `list` does not read the state | a51, a52, a56, a66 | 11 |
| `list-no-mark` | `list` does not read the mark | a64 | 14 |
| `enter-no-state` | `enter` does not read the state | a51, a52, a56, a66 | 11, 14 |
| `enter-no-mark` | `enter` does not read the mark | a64 | 14 |
| `enter-ok` | `enter` asks nothing | a56 | 6 |
| `enter-no-dot` | `enter` asks the path without `/.` | a56 | 6 |
| `enter-no-retry` | `enter` does not ask again after no answer | a56 | none |
| `end-state-ignored` | An attempt that is out of date is checked | a46, a51, a56, a66 | none |
| `full-end-false` | A full attempt does not hold | a52 | 11, 12 |
| `holds-no-clear` | The records outlive the check | a44, a49 | none |
| `mode-raw` | `mode` has more than the twelve bits | a41, a58 | 1 |
| `item-path-empty` | The error of an item has no path | a56 | none |
| `w-about-size-0` | The size of an answer is 0 | a58 | 1, 3 |
| `w-about-dates-swapped` | The two dates of an answer are swapped | none | 1 |
| `w-names-full-path` | A listing gives paths | a58 | 5, 12 |
| `s-ctime-nanos-0` | The change date of a hold without nanoseconds | none | none |
| `s-ctime-const` | The change date of a hold is 0 | none | none |
| `w-walk-kept-none` | The walk of one path finds no kept record | w42, w43, w51, w55 and one more of `walk::tests` | none |
| `w-walk-link-owner` | The walk of one path gets a wrong owner of a link | w46 | `platform_walk` 8 |
| `w-step-kept-ignored` | `step` asks no record | a40, a43, a45, a46, a52, a62, w42, w43, w51, w55 and one more | 11 |
| `w-cross-no-foreign` | `cross` without the rule of the sticky folder | a42, a47, a62, w46 | none |
| `w-cross-max-off` | `cross` refuses the fortieth link | a43, w51, w52 | 4; `platform_walk` 3 |
| `w-cross-text-late` | An absolute text does not start again at `/` | w44 | 1; `platform_walk` 2, 6, 8 |
| `w-walk-late-again` | The walk of one path makes a late hold again | a61 | none; swap cases 22, 25 to 28 of `platform_walk` on ext4 |
| `w-hold-late-outofdate` | A late hold that gave nothing ends the step | a51, a60, a65, a66 | none |
| `w-hold-late-uncounted` | A late hold does not count towards the sixteen | a60; a51 and a66 do not end | not run |

The swap cases of `platform_attempt` on ext4, 20 rounds each, with a fault (kernel 7.0.12, load about 2):

| Fault | Result | The mix of case 26 in 40 000 calls |
| --- | --- | --- |
| none (the scratch copy) | 7 passed | 0 |
| `late-all` | case 24 fails in round 19 and names two calls in a row that were out of date; 6 passed | 0 |
| `hold-all`, `late-used`, `old-condition`, `end-late-ok`, `r3-skip`, `id-number-only` | 7 passed each | 0 each |
| `unheld-number-only` | 7 passed | 1 166 |
| `no-ctime` | 7 passed | 1 667 |
| `s-ctime-nanos-0` | 7 passed | 1 307 |
| `s-ctime-const` | 7 passed | 957 |

Case 25 counted no mix in any of these runs. On tmpfs `late-all` and `late-used` pass the swap cases. On macOS the whole of `platform_attempt`, with its swap cases, passes with `s-ctime-const`, with `id-number-only` and with `late-all`. On macOS 26 of the faults were run against the unit tests and the fixed cases (the twelve named ones, the thirteen of the walk, and `id-number-only`); the unit cases that fail are those of the Linux table.

## What I ran

**macOS** (27.3.1, build 26C91, APFS, 12 processors; load average about 4 at the start).

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh` in the worktree: green, 95 test programs, none failed. `pero-platform` 157 unit tests; `platform_attempt` 21 passed; `platform_walk` 25 passed. The only extra line of `platform_attempt`: `case 5 did not check: the volume takes no name that is not UTF-8`. No `did not run`, no watchdog, no mix named. Every swap case passed 5 of 5 rounds. Calls; moves; the answers in the order of the test's line; out of date:

| Case | In the check |
| --- | --- |
| 20 | 50000; 27333; 20899, 20995; 8106 |
| 21 | 50000; 44939; 4241, 13726, 9026; 23007 |
| 22 | 50000; 58876; 2701, 2714; 44585 |
| 23 | 50000; 59675; 2764, 2797; 44439 |
| 24 | 50000; 17466; 11705, 23664, 11994; 2637 |
| 25 | 10000; 103588; 48, 980, 90; 8882 |
| 26 | 10000; 105306; 95, 100; 9805 |

  The swap cases of `platform_walk` passed 5 of 5 rounds each; its cases 23 and 24 answered `Changed` 0 times.
- The scratch copy without a fault: 157 unit tests, and the fixed cases of both targets, green. Then the fault runs above.

**Linux** (a container of `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, an ordinary user, 1 024 descriptors; the temporary folder on the ext4 volume that is mounted twice, and on tmpfs).

- Run 1, on the tree of the branch: `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` exit 0; the unit tests of `pero-platform` 154 passed on ext4 and 154 on tmpfs; `platform_attempt` 21 passed twice on ext4 and once on tmpfs; `platform_walk` 25, `platform` 64, `platform_open` 31 and `platform_mode` 27 passed on both. Nothing was left in a temporary folder. The load average was 9.8 at the start, from a container of another session, and 3 to 5 during the swap cases.
- The lines on ext4: cases 9 and 22 `did not run` (the volume tells case apart); cases 13, 25 and 26 `did not check` (the volume gives a file number again). Every swap case 20 of 20 rounds, in both runs:

| Case | Run 1 | Run 2 |
| --- | --- | --- |
| 20 | 200000; 542869; 1186, 2123; 196691 | 200000; 553584; 610, 561; 198829 |
| 21 | 200000; 968216; 640, 2811, 646; 195903 | 200000; 983694; 268, 1501, 396; 197835 |
| 23 | 200000; 1308297; 761, 770; 198469 | 200000; 1316259; 754, 766; 198480 |
| 24 | 200000; 99375; 25132, 75469, 49960; 49439 | 200000; 99660; 25290, 75112, 49928; 49670 |
| 25 | 40000; 2740222; 1281, 2645, 1365; mix 0; 34709 | 40000; 2739332; 1256, 2541, 1292; mix 0; 34911 |
| 26 | 40000; 2834306; 2521, 2566; mix 0; 34913 | 40000; 2835007; 2624, 2679; mix 0; 34697 |

- The lines on tmpfs: cases 9 and 22 `did not run` (case); cases 10, 13, 23 and 26 `did not run` (no second path). Case 20: 200000; 1114025; 734, 768; 198498. Case 21: 200000; 2049658; 707, 1430, 820; 197043. Case 24: 200000; 100015; 40202, 89886, 49999; 19913. Case 25: 40000; 5605843; 2449, 4967, 2486; 30098, and no mix named.
- The second part of run 1 was meant as the fault table and had no fault in it (see the slips). What it is instead: the swap cases of `platform_attempt` 73 times more on ext4 and once more on tmpfs, and those of `platform_walk` 14 times more on ext4, all with the programs of the branch. Every run passed, every case 20 of 20 rounds, no watchdog, no answer named. With the two runs above, the mix of case 25 and the mix of case 26 were each 0 in 75 runs on ext4, which is 3 000 000 calls for each case.
- Run 2, on the scratch copy alone, with a gate that stops the run when a fault that must fail does not: the two tables of the seeded faults. 21 minutes, load average about 2.

No case named `OutOfDate` where it should not, no run of the branch named a wrong answer, and the watchdog ended no round on any system.

## What I did not run or verify

- macOS 26: no run. Point 5 says what the run of `check-macos` at publish would show.
- The whole of `scripts/check.sh` on Linux: only the lint, the unit tests of `pero-platform` and the five platform targets.
- A file system whose links count 0 at rest (G4), a kernel before 6.13, and any file system but ext4, tmpfs and APFS.
- Cases 9 and 22 of `platform_attempt` ran on macOS alone; cases 13 and 14 of `platform_walk` ran nowhere (no folder with links of another user, no mount with `nosymfollow`); case 5 of `platform_attempt` is not checked on APFS.
- On macOS 26 of the 73 faults were run, and three of them against the swap cases; the whole table is of Linux. The fault that can loop was run on Linux alone, under a time limit and a memory limit.
- `platform_attempt` 20 times on macOS (row 73) is the integration step's; I ran it once in the check and three times with a fault.

## For later tasks

- **039-platform-link-handle.** It rewrites the rule that finding 1 is about. The assertion on the two fields of `HeldLink` belongs there at the latest. The counts above, 957 to 1 667 mixes of case 26 in 40 000 calls without the change date against 0 in 3 000 000 with it, are what the date is worth on the kernel 7.0.12 and what the handle has to hold on a kernel before 6.13. Finding 2 (the device) belongs to the same place.
- **138.** One attempt has at most 41 descriptors for links, and each `Listing` that is kept is one more; attempts that run beside each other add up. An `Io` is an answer and counts when `holds` is true, also when it says that the process has no descriptor left, so the caller decides what such an answer means. The attempt tries nothing again (X4): the bound of new attempts is the caller's. The calls block.
- **The integration step.** A scratch copy of the tree must be built into a build folder of its own: cargo takes the programs of another tree of the same workspace for it when the two share one (the slips). A failure of case 24 names an answer and is not flaky; I saw it only with the fault `late-all`.
- **The publish step.** From the run of `check-macos` on macOS 26: the seven lines of the swap cases, whether the cases 4, 8, 12 and 13 name `OutOfDate`, and case 6. From the Linux check: the line of the system and the lines of the cases 25 and 26, as row 76 says.
- **The specification, when it is next reviewed.** Row 42 of `test-cases.md`: “Nothing is asked twice” beside “the part of the text and the look” (point 8).

## Slips, and what is left

- **Container run 1, second part.** I built the scratch copy into the build folder that held the programs of the branch. Cargo found them fresh and built nothing, so every “fault run” of that part ran the programs of the branch, and for 88 minutes the container loaded the ext4 device that all sessions share for a table without a fault. I saw it in the result (every fault passed, and the build had taken seconds) and repeated the table as run 2.
- No other slip: nothing was pushed, no pull request and no workflow was touched, no `rm` was run, nothing was killed, nothing ran as root on the Mac, the `pero` binary was never started by hand, and no tracked file but this review was changed. `~/.pero` did not exist at the start and does not exist at the end.

Left in place, because only `rm` removes it:

- `target/cr1-033/` in the task worktree, 63 MB, which git ignores: the scratch copy of the tree with the fault switch (`copy/`), the logs (`logs/`, `case67.log`, `check-1.log`), the two pairs of container scripts and their two outputs (`linux/`), the difference of `walk.rs` (`diff/`) and `src.tar`. Its build folder was cleared with `cargo clean` (1.5 GiB).
- In the Docker volume `pero-linux-ext4` the empty folders `cr1-033/` and `cr1-033/tmp/`. In the volume `pero-linux-target-137` the folder `u033c/`, cleared with `cargo clean` at the end of both runs. The builds ran offline, so nothing was added to `pero-linux-cargo`. No container, image, volume or network was made or left.
