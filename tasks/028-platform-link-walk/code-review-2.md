Verdict: approved

# Code review 2 of 028-platform-link-walk

Reviewed: the difference `5dbc296..b530a5c` (development 2, one commit) against `spec.md` and `test-cases.md`, on the head `b530a5c`. The merge of main between review 1 (`78a17fc`) and `5dbc296` brought the tasks 139 and 032 and no line under `crates/pero-platform/`: `git diff --stat 78a17fc b530a5c -- crates/pero-platform` names only `src/sys/mod.rs` (+33 −2) and `src/walk.rs` (+87), both inside `mod tests`. The frozen target is unchanged: `git diff --exit-code eaad36b HEAD -- tests/acceptance/tests/platform_walk/` exits 0. No product line, no manifest, no lock file, `spec.md` and `test-cases.md` are untouched.

## Earlier findings

Review 1 left no P0, P1 or P2 open. Its eight P3 findings stand as they were; development 2 touched none of them. Finding 2 of review 1 comes back below as finding 1.

The P1 of this round is the red unit case 53 in run 53032967790 of `check-macos` on macOS 26.7.3 (V4: no merge). It is closed as far as this Mac and Linux can show: with a stand-in that makes a handle refuse its text once its name went to another link, the old last line of case 53 fails with the error of the runner, word for word (`Os { code: 22, kind: InvalidInput, message: "Invalid argument" }`), and case 53 as it is now passes, with the whole unit suite. On macOS 26 itself it is closed only by a run there (point 5).

## Findings

No P0, P1 or P2.

### P3

1. **P3. `crates/pero-platform/src/sys/mod.rs:259` (`hold_link`), with `crates/pero-platform/src/sys/mod.rs:874` (the new test).** D18 ("A hold that gave nothing is a new open, and not a second question to the same handle"; "It is never read as 'no link'"), L1. Two seeded faults in `hold_link` pass every unit test on macOS 27 and on Linux: the hold asks the same handle for its text sixteen more times before it gives nothing, and the hold answers "no link" when the text gives no answer. The new test holds `grown_text` alone, so its name says more than it reaches. Neither fault can give a third file: the walk reads "no link" from a hold as out of date (`crates/pero-platform/src/walk.rs:758`). On a system that refuses the text (the stand-in) unit case 86 catches the second fault at once and nothing catches the first. This is the rest of finding 2 of review 1: a seam for the questions of the hold, as `grown_text` has one, would let a unit test with built answers hold all four `InvalidInput` arms.

2. **P3. `crates/pero-platform/src/walk.rs:2892` (the new test) and `crates/pero-platform/src/walk.rs:2873` (its double).** D18, N2 ("Nothing is asked a second time unless the system gave no answer"). The name says that a handle "is never asked again", but the double opens the link, replaces it and drops the handle itself (lines 2878 to 2882), so the test cannot see a question to a handle; what it holds, and holds well, is L1 on a real tree: the entry is opened again by its name, sixteen holds a step, two attempts, `Changed`, nothing opened and no handle left. Part (d) is the mechanism of case 42 with a replacement added. That no kept handle is asked is held by the form of the code and by reading, not by a test (point 2).

3. **P3. `crates/pero-platform/src/sys/mod.rs:858` (case 53).** Row 87 of `test-cases.md` ("The kept handle gives its own number every time"), S4. The new form of case 53 also takes no answer from the kept handle about itself, which no statement allows and which case 87 fails on (`crates/pero-platform/src/sys/mod.rs:1096`); on the runner the handle gave its number 20 000 times of 20 000. The two cases run together, so nothing is lost; the arm is wider than its ground.

## Answers to the five points

### 1. The classification

The developer's classification is right: it was a fault of the test, and no statement of `spec.md` and no row of `test-cases.md` was shown false by the run.

- Row 53 ends with "Each of the 1 000 later holds gives the text `y`, and none has the device and file number of the kept hold". It does not ask the kept handle a second time. The panic on the runner stood behind that loop (`crates/pero-platform/src/sys/mod.rs:854` of `5dbc296`), so everything the row lists had passed on macOS 26.
- The failed line asserted M2 ("the held handle still gave the old text on both systems"), which is a measurement on macOS 27 and Linux and no expected result of a row. D18 says the opposite may be: "a handle on a link whose name has gone to another may refuse its text for as long as it is held". Row 87 says it of the same question: "the text `first` or no answer (`InvalidInput`), which is counted and fails nothing: the walk asks a handle for its text once, at the hold". S3 allows both answers and "never another text".
- What the run says of the premise: S1 held (premise 1: 1 000 000 times a symbolic link, 0 times no answer), S2 and S3 held (premise 2: only the texts `a` and `b`; premise 3: 0 changes of the held link), S4 held (0 new links with the held number), S5 held (premise 4: 0 times no answer), S6 held in that run (at most 14 holds in a row; point 4), and H2 with T5 held (no `Changed` in 500 000 reads of the cases 20 to 22, 25 and 28 of `platform_walk`, 24 passed).
- My own miss: review 1 read that last line and approved it. It asserted more than its row.

### 2. No product path asks a held handle a second time

Verified by reading and by search, not from the report.

- The only product caller of `link_text` is `hold_link` (`crates/pero-platform/src/sys/mod.rs:259`), once, on the handle it has just opened. `freadlink` stands only in `src/sys/macos.rs` and `readlinkat` only in `src/sys/linux.rs`, both behind `imp::link_text`. `grown_text` (line 289) makes its call again only after an answer that filled the buffer; an error returns at once (line 294).
- A hold that gave nothing returns from `hold_link` without its handle, so the handle is closed there. The walk then holds the entry again by its name (`crates/pero-platform/src/walk.rs:753`), at most `MAX_ASKS` = 16 holds a step; then the attempt is out of date; a call makes at most two attempts (line 524); then `WalkError::Changed`.
- The handle of a record is the field `_handle` (lines 622 and 831) and is never read. The private trait `Ask` has four questions (about, hold, open, user) and none takes a handle, so the walk has no way to ask one. A second crossing of a kept link is answered by the record (line 684).
- So when the text never comes after a replacement: a hold whose text came gives the number, the owner and the text of one handle, which is the old link or the new one; a hold whose text did not come gives nothing and says nothing of the entry. The call answers with the old file, the new file or `Changed`. It cannot answer for a third file, and it ends: at most 16 holds a step, 40 links, 2 attempts.
- What the runs add: with the stand-in on this Mac `platform_walk` passed (24), every swap case 5 of 5 rounds with the two allowed answers and no `Changed`. With the stand-in on Linux, which is harsher than macOS 26 (point 4), calls answered `Changed`; in every run only the two allowed answers and `Changed` came, and every run ended.

### 3. The seeded faults

Seeded in a scratch copy of `b530a5c` only, switched by an environment variable. "Caught" names the tests that failed. The outcomes on Linux (tmpfs, and ext4 where named) were the same as on the Mac for every fault.

| Fault | Where | Result |
| --- | --- | --- |
| A second crossing of a kept link holds the link again | walk | Caught: the new walk test (2 holds for 1), cases 42, 43, 51, 55 |
| A second crossing takes the text of a new hold | walk | Caught: the new walk test (`r2a` for `r1a`), cases 42, 43, 44, 51, 55, and the test of the folder of a record |
| A hold that gave nothing is read as "no link" and the walk goes on | walk | Caught: the new walk test, cases 47, 89 |
| A hold that gave nothing is out of date at once | walk | Caught: the new walk test, cases 47, 89 |
| A hold that gave nothing ends the call as an `Io` | walk | Caught: the new walk test, cases 47, 89 |
| 17 holds a step | walk | Caught: the new walk test (34 for 32), cases 47, 89 |
| 15 holds a step | walk | Caught: the new walk test, cases 47, 89 |
| A third attempt | walk | Caught: the new walk test (48 for 32), cases 41, 44, 47, 49, 50, 51, 89 |
| No bound on the holds of a step | walk | The new walk test does not end ("has been running for over 60 seconds"); I stopped it. Mac only |
| `grown_text` makes its call 16 more times on no answer | sys | Caught by the new sys test alone (asked 17 for 1) |
| `hold_link` asks the same handle 16 more times for its text | sys | **Survives** everywhere, with the stand-in too. P3, finding 1 |
| `hold_link` answers "no link" when the text gives no answer | sys | **Survives** on macOS 27 and on Linux. With the stand-in unit case 86 catches it (Mac: call 15; ext4: call 14). P3, finding 1 |
| A kept handle whose name was replaced gives another text | the system, built | Caught by case 53 in its new form |
| A kept handle whose name was replaced gives `NotFound` | the system, built | Caught by case 53 in its new form |

So the new tests fail when the walk would ask again at a second crossing, would read no answer as "no link", or would not stop at the bound; and the new last lines of case 53 are live. The two survivors are both inside `hold_link`. My seeding ends at `hold_link`, `link_text`, `grown_text` and at `call`, `step`, `record` and `hold` of the walk; I seeded nothing in `src/sys/linux.rs` or `src/sys/macos.rs` this round.

### 4. The margin: 14 of 16

**What the run measured.** On macOS 26 a handle on a link gives no text once its name went to another link: premise 3, 20 000 of 20 000. So a hold loses its text whenever a rename falls between its open and its question: premise 2, 40 003 of 400 000 holds with 58 239 moves. That is not the rare answer of a system that D18 wrote for; it is the race that AA4 describes for the way of Appendix A ("a race that the bound of 16 must win"), now in the design as built, on that system. The stand-in on this Mac gives the same picture (39 800 of 400 000 holds with 55 252 moves; premise 3: 20 000 of 20 000).

**The longest run is a draw.** A run of n needs n holds in a row with a rename inside each. With the stand-in the longest run on this Mac was 2 and 4 when the machine was quiet and 9, twice, while builds kept its processors busy; the runner, with 3 processors, had 14. M25 has 3, 4, 17 and 110 for the reader of Appendix A on four file systems. Nobody can say from one run how often the runner reaches 16.

**What a caller sees.** Sixteen in a row once: nothing; the second attempt answers. Sixteen in a row in both attempts of one call: `WalkError::Changed`, after 32 holds, with nothing opened and no handle left (part (c) of the new walk test; cases 47 and 89). N5 lists that cause, and a caller may try again on `Changed`. It is never a third file and never a wait. It needs a link that is replaced at least 32 times during one call; a deploy replaces it once, and then at most one hold loses its text and the next one answers. So a workflow scan of 033 or a lookup of 138 does not meet it; a swapper in a loop does.

**Where it does bite: the tests.** Unit case 86 fails at sixteen in a row once, which is stricter than the walk, which needs it in both attempts; and the frozen cases 20 to 22, 25 and 28 fail at one `Changed`. Every run on macOS 26 draws again: the run of V4, and after the merge every night run on main, where a run that ran and failed is a red main. What sixteen looks like I saw with the stand-in on Linux: on tmpfs unit case 86 failed ("round 1, call 1199: premise 2: sixteen holds in a row gave nothing"), and cases of `platform_walk` that allow no refusal answered `Changed` (ext4: 22, 25, 26; tmpfs: 20, 25), with no other answer. Those numbers show how the walk behaves under long runs, not how often macOS 26 makes them: on Linux a name still gives a link whose count is already 0 (M24; 48 393 of 132 187 such opens on ext4, at most 38 in a row on tmpfs), and on this Mac it never did (0 of 35 965).

**Ruling.** It is not a finding against a statement now. S6 held in the one run, section 14 names this limit ("Nobody measured how often macOS 26 gives no answer in a row"), and V5 says what follows: by its second row the counts and the longest run are a fact for the board, for 033, for 138 and for the task of `open_regular`; and the next run must show a longest run under 16 again. If a run prints sixteen, that is the fourth row: a P1 against D18 and the bound, which development cannot close, so it goes to the designer and not back to development. I do not rule that it will not happen. With the fact the board should carry the question that a designer has to answer before the night runs on main rest on this: whether row 86 should fail where the walk itself does not refuse, what the bound is on a system where the loss is the race of AA4, and what T5 allows there.

### 5. The next run of `check-macos`

For V4 the log must print:

- The lines of the system with macOS 26. On another macOS the seventh row of V5 holds: V4 is met as written, nothing is known about macOS 26, and the P1 of this round stays closed by reading and by the stand-in only.
- `sys::tests::case_53_… ok`, both new tests `ok`, and `test result: ok. 115 passed; 0 failed` for the unit tests of `pero-platform`, with `-p pero-platform --lib` absent from the failed targets.
- `test result: ok. 24 passed` for `platform_walk`, every swap case 5 of 5 rounds, and no line that names an answer.
- Premises 1, 2 and 4 with `4 of 4 rounds passed` and every "at most N in a row" at 15 or under; premise 3 with 0 new links and 0 changes. Counts of no answer above 0 are the second row of V5 and expected: premise 3 will again say 20 000.
- The step started and ended by itself. It ends with `failure` as long as `platform_open` is red there (case 15, task 035); V4 is read from the lines, not from the colour. That case gives `open` a text that ends in a slash behind a link; the walk takes that mark off itself (`crates/pero-platform/src/walk.rs:428`), and every walk case passed in the first run.

What the run cannot show:

- That later runs stay under 16 (point 4).
- Which arm of case 53 was taken; the line of premise 3 says what that system answers.
- That the product asks no kept handle: the new tests pass on every system, and the property is held by the form of `Ask` and by reading. Nor the two survivors of finding 1; case 86 would show the second one there.
- Any other macOS, the floor of macOS 13, a mount with `nosymfollow`, case 13 with a second user, and why macOS 26 refuses the text.

Two gaps in V5 for the main session: it has no row for a unit case that fails and is none of 85 to 88, which is what happened; and its sixth row sends a `Changed` in the cases 20 to 22, 25 or 28 "to development", while T5 names it "S6 does not hold there", which development cannot close.

## What I ran

On this Mac (macOS 27.3.1, 12 processors), in the worktree, head `b530a5c`:

- `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and first: 1 passed.
- `scripts/check.sh`, whole, once: exit 0, `==> all checks passed`, 81 `test result` lines, none failed. Unit tests of `pero-platform`: 115 passed, with case 53 and both new tests. `platform_walk`: 24 passed, every swap case 5 of 5 rounds; case 23 one `Changed`, case 24 none. Every count of no answer in the premise lines: 0.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- The log of run 53032967790, read myself: macOS 26.7.3, build 25G342, 3 processors; the lines agree with the section "Development 2" of `notes.md`.

On this Mac, in the scratch copy:

- Without a fault: 116 passed (115 and one scratch test with the old last line of case 53).
- Each fault of the table, without the premise cases: 112 tests a run, results as in the table.
- The stand-in, whole unit suite: 115 passed, 1 failed, the one being the scratch test with the old line. Premise 2: 39 800 times the text, at most 4 in a row; in another quiet run 37 122 and at most 2; alone under load 37 092 and 35 233, at most 9 both times.
- The stand-in, `platform_walk`: 24 passed, the cases 20 to 28 with 100 000 calls each, no `Changed`.
- A scratch count test, no fault: 400 000 opens, 48 457 moves; 35 965 handles with a link count of 0, none of them still under its name at the next question.

On Linux (Docker, `ubuntu:26.04`, kernel 7.0.12, 12 processors, an ordinary user, the worktree read-only, no mount with `nosymfollow`), two container runs:

- The branch as it is: unit tests 112 passed on ext4 and 112 on tmpfs, with case 53 and both new tests; every count of no answer 0.
- The scratch copy, unit tests: 109 a run without the premise cases; results as in the table.
- The scratch copy, `platform_walk` on ext4 without a fault: 24 passed, 20 of 20 rounds.
- The stand-in: unit tests on ext4 pass but for the scratch test (premise 2: 62 418 times the text, at most 13 in a row); on tmpfs unit case 86 fails with sixteen in a row; `platform_walk` 21 passed and 3 failed on ext4, 22 passed and 2 failed on tmpfs, each failure a `Changed` (point 4).
- The scratch count test: ext4 132 187 handles with a count of 0, 48 393 of them still under the name, at most 9 in a row; tmpfs 31 525, 99 and 38.

## What I did not run

- Anything on macOS 26 or on a macOS other than 27.3.1. No GitHub workflow.
- A mount with `nosymfollow` (acceptance case 14, unit case 54b) and case 13 with a second user.
- `platform_walk` and `platform_open` of the branch as it is on Linux this round: development 2 changed unit tests only; I ran the unit tests there, and `platform_walk` there in the scratch copy without a fault.
- `cargo doc`: no product line and no documentation comment of a public item changed.
- The fault without a bound on Linux.

## Said plainly

- The first container run built the branch and then the scratch copy into one build folder, and Cargo reused the unit test program of the branch for the scratch copy, so its seeded unit runs ran no fault at all. I saw it by the same program hash and the missing scratch test, discarded those lines, and made a second run that builds the scratch copy alone and checks that the scratch test is there. The Linux results above are from that second run; the runs of the branch and of `platform_walk` from the first run stand.
- While the run without a bound hung I looked at its output file and at its process several times. Two runs of premise 2 were made on purpose while a build ran, to see the longest run under load. Cargo commands were given as `cd <folder> && cargo …`.
- A container of another session ran on the machine at the time of mine; I did not touch it.
- No command was refused.

## Leftovers

Nothing in the tree. What only `rm` or the container tool removes:

- `target/cr2-028/` in the worktree: the archive of the head, the scratch copy with the seeded sources (its build output is cleared with `cargo clean`), four container scripts and the outputs. `target/cr1-028/` of review 1 is still there.
- One temporary folder of the test that I stopped, in the temporary folder of the user.
- On the volume `pero-linux-ext4` the empty folder `cr2-028`; on `pero-linux-target-137` the folder `u028/t`, cleared with `cargo clean`. No container, no new volume, no new image.
- `~/.pero` did not exist at the start and does not exist at the end.
