Verdict: approved

# 102-workflow-cron: design review 1

Reviewed at 04c895f, one commit on main 2ffd336: `spec.md`, `test-cases.md`, `notes.md`, the section `## 102-workflow-cron` of `docs/open-questions.md` and the hunks of that commit outside the task folder. Read with them: the concept (“Preflight check”, “Intervals and memory between runs”, “Time zones”), `docs/later.md`, `CLAUDE.md`, the specifications of 010 (D10 and its note for 102), of 101 and of 131 (K2), the reviews of 101, the merged code of `crates/pero-workflow/`, `Schedule`, `Timestamp` and `Interval` of `pero-contracts`, the frozen tests of 101, and the sources of `croner` 5.1.2 and `jiff` 1.1.1 in the local registry.

No P0, P1 or P2 finding is open. There are nine P3 findings, for the backlog. Four questions go to the person; the loop does not wait for them. The design is exact: a reference that I wrote from section 5 alone gives every value that the specification prints.

## What was run

Everything is under `target/dr1-102/` in the worktree and is not committed. Nothing was run on Linux, and `scripts/check.sh` was not run, because this step changes no code.

| What | Result |
| --- | --- |
| A reference in Python, written from section 5 alone: its own reader of the dialect and a walk over UTC with the zone rules of Python’s `zoneinfo`. Compared with section 6.1 (29 rows), 6.2 (82 rows with the variant, the fields and the `Display` text), 6.4 (79 windows, 1,118 fire times, with the columns of the local time and of the distance), 6.5 (PT1 to PT75), the cron texts of 6.6, test cases 2 and 5, and the bounds of M3 on values built by hand | 0 differences |
| By hand, from the rules of the zones: the changes of 2024 in Warsaw, Kyiv, London and New York, the two half-hour changes of Lord Howe (2024-04-06 15:00 UTC and 2024-10-05 15:30 UTC), the day that Apia skipped (2011-12-30 10:00 UTC), Sao Paulo 2018-11-04 and 2019-02-17, Monrovia before 1972. Rows LHI-1 to LHI-8, APIA-1, APIA-2, APIA-4, APIA-5, WAW-1, KYIV-1, KYIV-6 and SAO-2 | They agree |
| A Rust probe against `croner` 5.1.2 on `jiff` 1.1.1, `named`: the examples of point 1 under each of the three settings of `croner`, forwards and backwards, beside a walk of my own for the rule of the specification and for the two sentences of the concept taken for every expression | Point 1 |
| `sweep`: the same comparison over every change of offset from 1990 to 2025 in 26 zones and 36 expressions: 1,386 changes, 49,896 windows, 1,536,133 fire times | Point 1 |
| `flip`: the windows of section 6.4 under the literal rule and under `croner` with the setting chosen by the kind of the schedule (76 of the 79; MON-1 and the two windows that end at year 4000 are outside what this probe can walk, and both rules are equal there) | The literal rule changes 13 windows; `croner` by kind changes 2 |
| `texts`: what `croner` and `jiff` say about the texts of 6.1, 6.2 and 6.3; the database `TimeZoneDatabase::none()`; `following` and `preceding` at the moment of a change | Points 1, 8 and 9 |
| `civil`, built with debug assertions: the two calls the design keeps of `croner`, on 4,000 random expressions that name a date: 308,000 calls, 130,279 of them checked minute by minute, the chain backwards against the chain forwards, the edges 1969-12-30 and 3999-12-31 | 0 wrong, no panic, no canonical text refused |
| Three small programs for the size, `cargo tree -i chrono`, the lock file of the probe, the build folder | Point 1 |
| `named` again with `TZ=Asia/Tokyo` and with a `TZ` that names nothing; `texts` again with `TZDIR` set to a missing folder and to an empty one | The same output, byte for byte |
| The frozen tests of 101, read | Point 4 |

## Findings

All are P3.

1. **P3. F10 and R7 say more than F4 gives.** Specification: F10, R7; against F4, F5 and the tables WAW-3 and APIA-1; concept, “Time zones”, last bullet. A daily time inside a gap moves to the end of the gap, so WAW-3 prints 23 h 30 min twice, not 23 and 24 hours; and where a gap crosses midnight a local day has no fire time and the next has two (APIA-1, PT50: 12 hours). “One fire time on every local day” and “23, 24 or 25 hours where the change is one hour” hold only for a time of day that the change does not skip. No case tests the wrong sentences: the cases listed for F10 are rows and hold as printed. To resolve: word F10 and R7 as what F4 gives (the two distances around a gap of one hour add up to 47 hours; around an overlap to 49), and tell 210 so.
2. **P3. D8 gives a reason that F5 and F6 refute, and A5 does not say what it departs from.** Specification: D8, last sentence; A5; concept, “Time zones”; 010, D10 and its note for 102. The times-of-day rule taken for an hourly schedule does not “run two jobs at once after a gap”: several named times in one gap are one fire time. What it does is shown under point 2. A5 should say that it narrows two sentences that the concept writes without a condition, and that 010 recorded the other reading (“`FixedTimeRule::All` gives the concept’s rule for every expression”).
3. **P3. D11, section 6.7 and A14 leave out what the person needs to decide A14.** Specification: D11, section 6.7 (“So no setting gives the rule”), A14 (“and can panic”); `CLAUDE.md`, “Time”. No single setting gives the rule, but the setting chosen by the kind of the schedule does, in all but the windows of D10: point 1. The `unreachable!` of `croner` (`lib.rs:660`) is an arm that its own loop can never enter, and the other (`time/mod.rs:98`) needs a month outside 1 to 12; neither is a reason. What Pero’s own zone arithmetic buys is D10 alone, and the record should say so.
4. **P3. Z6: the sentence about Android is not true for this workspace.** Specification: Z6; root `Cargo.toml`, the features of `jiff` (`std`, `tzdb-zoneinfo`). The one-file database is behind the feature `tzdb-concatenated`, which is off, so that code is not built. Drop the sentence.
5. **P3. The line added at the top of the specification of 101 says “hold from the approval of that specification”.** `tasks/101-workflow-validate/spec.md`, line 5; specification, section 5.10. The merged code follows the old statements until 102 is merged (`a_schedule_gives_no_fault_yet`). The line reaches main with the pull request of 102, so nothing is wrong in main; “from the merge of 102” is the true wording.
6. **P3. `localtime`, `posixrules` and `Factory` are accepted where the folder holds them.** Specification: Z9, A8, section 10; 131, K2; concept, “Time zones” (“UTC applies, not the machine’s zone”). `posixrules` and `Factory` are found on the Mac of the loop; `localtime` is not, and its acceptance on Debian and Ubuntu follows from the source of `jiff` (a link in the folder is listed as a name) and was not tried. Refusing in 102 alone would make two rules for one kind of value, which D6 rightly avoids. To resolve: one follow-up task for `pero-config` and `pero-workflow` together, which also tries the names on the Linux runner.
7. **P3. The zone rule now exists twice**, in `pero-config` (131, K2) and in `pero-workflow` (Z2, Z3), with different errors for the empty text and for a control character. Nothing differs in what is accepted. A later task could let `pero-config` call `Zone::named`, if the build plan lets it depend on `pero-workflow`.
8. **P3. Section 9, the search backwards for a schedule round the clock.** `TimeZone::preceding(t)` and `TimeZone::following(t)` both leave out a change at t itself (probe: at the change of 2024-03-10 07:00 UTC in New York they give 2023-11-05 and 2024-11-03). So “the last change at or before t” is not `preceding(t).next()`. The loop forwards is right as written. Advice for the developer, no statement changes.
9. **P3. G5, “none calls itself”, is given to case 214**, which cannot show it: no lint finds recursion. It belongs to case 208, a point of the code review.

## The nine points

### 1. The decision “Time” of `CLAUDE.md`

**Ruling: the design is inside the wording of the decision and outside the reason that 010 recorded for it. It is not a P1 of this task. It is a case for the contracts owner and the person (A14), and 102 does not wait for it.**

- 010, D10 chose `croner` because “with five fields and its `FixedTimeRule::All` option” it gives “the concept’s rule”, and because “writing our own would repeat tested code”; it left “the dialect and the options” to 102. The design keeps `croner` on `jiff`, lets it parse a text that Pero writes and search the calendar, and does the rest itself. That keeps the sentence and empties most of it, and the designer says so (D11, A14).
- A reader in front of `croner` is needed for any dialect narrower than its own: with five fields and its other options at their defaults it takes 34 of the 82 texts of section 6.2, among them `@daily`, `MON`, `7`, `?`, `L`, `15W`, `1#2`, `+1`, `*,5`, `*/60`, a trailing line break, U+00A0 as a separator and `0 0 30 2 *`. No option switches these off.
- The named examples, forwards (backwards gives the same lists):

  | Expression, zone, window | Specification | `SingleValue` (default) | `NoWildcard` | `All` |
  | --- | --- | --- | --- | --- |
  | `0 2,14 * * *`, New York, 2024-03-10 | 4, with 03:00 EDT for 02:00 | 3: the run is lost | equal | equal |
  | `0 2,14 * * *`, Warsaw, 2024-10-27 | 3 | 4: both 02:00 | equal | equal |
  | `0 */2 * * *`, New York, 2024-03-10 | 5 | 4: the run is lost | 4: lost | equal |
  | `0 */2 * * *`, Warsaw, 2024-10-27 | 4 | 5: both 02:00 | 5 | equal |
  | `0 12 30 * *`, Apia, November 2011 to January 2012 | 3, with 2011-12-30T10:00Z | 2 | 2 | 2 |
  | `30 23 30 3 *` and `30 23 * * 6`, Nuuk, 2024-03-30 | 3 each, with 2024-03-31T01:00Z | 2 | 2 | 2 |
  | `0 * * * *` and `30 * * * *`, New York, 2024-11-03 and 2024-03-10 | by elapsed time | equal | equal | once in the overlap, one more run at 03:00 |
  | `0 3 * * *` in March and `30 2 * * *` in March and October, Warsaw, 2024 | 3 each | equal | equal | equal |

  So what section 6.7 says is true as far as it goes.
- What it does not say, from the sweep:
  - `All` gives the two sentences of the concept, taken for every expression, in all but 10 of the 49,896 windows. So the note of 010 was nearly right.
  - The setting chosen by the kind of the schedule, `All` for times of day and `SingleValue` for round the clock, gives the rule of the specification in all but the same 10 windows. Pero knows the kind (`is_round_the_clock`).
  - The 10 windows are all D10: the first moment after a gap lies on a date that the expression does not name, and `croner` drops the run. They are the skipped days of Apia (2011), Kiritimati (1994) and Kwajalein (1993), and the spring change of Nuuk (since 2024) and of Scoresbysund (since 2025), where the clock goes from Saturday 23:00 to Sunday 00:00.
  - Under every setting the chain backwards equals the chain forwards, and no call returned an error.
- So `croner` cannot give the behaviour the concept asks for, in that one corner, and no restriction of the dialect removes the corner: it depends on the zone and on a day field, not on a form of the text. The concept’s sentence has no exception for the date, so D10 is right, and with D10 the designer had no way to do what 010 expected.
- `croner`’s panic sites cannot be reached through the two calls the design keeps: on `jiff::civil::DateTime` every time resolves as existing once, so the code for gaps never runs. The `debug_assert_eq!` on that path held in 308,000 calls of a debug build.
- **`chrono`: true.** It is an optional dependency of `croner` with its default features off. The workspace turns on `std` and `jiff` only; `std` holds the weak feature `chrono?/std`, and that alone puts the package into the lock file. `cargo tree -i chrono` prints that there is nothing to print, and the build folder holds no `chrono`. The workspace lock already has `num-traits` and `autocfg`, so it gains two packages, as section 8 says.
- **The cost.** Release builds on macOS for arm64, of programs of my own: `jiff` alone 888,352 bytes; with the parser of `croner` and its search on civil date-times 985,392 (+97 KB, the designer’s figure); with its search on zoned date-times 1,022,384 (+37 KB more). It costs no memory and no CPU at idle and is small against the budget.
- **The smallest honest path** is the design as it stands, and beside it a small contracts task that rewords the sentence of `CLAUDE.md` to what is true after 102 and decides whether `croner` stays. That task need not come first: no type of `croner` is in a signature and no test depends on the library, so dropping it later changes about 80 lines and no frozen test.

### 2. Gap and overlap

- **The half for times of day is the concept, word for word.** `30 2 * * *` in Warsaw fires on 2024-03-31 at 03:00 local time, 01:00 UTC, once (WAW-3). `0 1 * * *` in London fires on 2024-10-27 at the first 01:00, 00:00 UTC, and not at the second (LON-3). That is what a person expects.
- **The half for round the clock is not in the concept.** I rate it as a filling of what the concept leaves open and not as a contradiction: every example of the concept is a daily run (“the scheduled time”, “the run”, “the interval of a daily workflow”), and the cron of Debian, which D9 cites and whose rule reads like the two sentences, keeps that rule to jobs at a set time. But the sentences carry no condition, 010 read them for every expression, and D8 leans on the task brief, which is no source of truth. So A5 is the first question for the person.
- **What each reading does.** Under the literal one, `* * * * *` is silent for the whole repeated hour and `0 * * * *` has one distance of two hours; `30 * * * *` gets one more run at the end of a gap. Under A5 these fire by elapsed time. No data is lost either way, because the intervals lie end to start under both. 13 of the 79 windows would read differently under the literal rule: KYIV-8, 10, 11, 12 and 18, LON-5, NY-6, 8, 9 and 10, LHI-3, 5 and 8.
- **The border is sound.** It is judged by the values: `0 0-23 * * *`, `0 */1 * * *`, the list of all 24 hours and `*/30 * * * *` all run round the clock. The first two are in test case 2, equal to `0 * * * *`; the list is a row of 6.1; the last has no row of its own and is the case of `*/15 * * * *`. `0 0-22 * * *` does not, which is a step that any border has (KYIV-17 beside KYIV-18). In Lord Howe, where the change is half an hour, a schedule round the clock fires every 60 minutes of elapsed time (LHI-3 to LHI-8, checked).
- **Nothing of `docs/later.md` is closed off.** Catch-up and a run for a period walk the fire times with `next_after`; `run_after` does not touch a timetable.
- **The tables are right**: all 79 windows by the reference, and the change days of eight zones by hand, Lord Howe and Apia among them.

### 3. The interval

- The three functions are enough for 210: the moment to sleep until is `next_after(now)`; the most recent scheduled moment is `last_at_or_before(now)`; the run at f covers `last_interval(f)`; a manual run covers `last_interval(now)`, which is the concept’s “the same one the latest scheduled run had or would have had”.
- They agree at the borders: a moment that is a fire time, one millisecond on either side of it, before the first fire time, before the second, at `Timetable::end()` and after it. PT1 to PT9 and PT57 to PT75 are as the reference gives them.
- `Interval` is half open and in UTC, and an interval is never empty: right, and it is the contract type as `CLAUDE.md` asks.
- The year 4000 is arbitrary and harmless; it keeps every search below the limit of the library (5000).
- A13 closes nothing. Whether 210 joins the interval to the last interval file is one `Interval::new` of its own; the pure function is all this crate can give.

### 4. The changed sentences of 101

Each of X1 to X11 is needed, and together they are complete: I found no other sentence of 101 that the two new faults make untrue.

- X1 and X2 are the exception that finding 5 of 101’s design review asked for. The new statement is acceptable: the result depends on the argument and on the zone database only, the database is read only when `schedule.timezone` is present and is not `UTC`, and the concept puts “a valid cron expression and time zone” into layer 1. X2 names what else the library reads (`TZDIR`), and Z6 names its timer.
- X3 to X6 and X8 to X11 follow from V1 to V8. The order (X4) and the cut are right by O1 to O4 of 101: `ORDER-S`, `CUT-A` and the three `CUT-B` follow as printed. This I checked by reading, not by a run.
- X7 is a correction and not a change that 102 causes: point 5.
- **The frozen tests of 101 stay as they are.** No file there whose faults are compared holds a `schedule` block; the word stands only in three comments. The one `match` on `ValidationError` (`support.rs`, `key_of`) ends with a `_` arm. Outside the crate only that test folder calls `validate` or `check_bytes`; `pero-api`, `pero` and the other test folders call `parse` only, on the branch and on main 9e0a27d. The 346 of `cycles.rs:180` is the length for a cycle of four steps and is right.
- **Without a zone database** `check_bytes` gives the same result for every frozen file, because none names a zone. A workflow that names one then gets `InvalidTimeZone` with `NoDatabase`, which is new behaviour and is what D7 wants.
- The first lookup of a zone costs 1.7 ms on this machine, a further zone 0.2 ms and a repeated one 250 ns, so the check stays a call that is done in place.

### 5. The edits outside the task folder

**Ruling: the hunks stay, in this pull request.**

- An approved specification of a closed task may be changed in two ways, and the designer used exactly these. A change of meaning is written in the specification of the task that causes it and is approved with it (section 5.10); 101 says so itself in its section 10. In the old file only a pointer is added, and a sentence is corrected in place only when a review of that task recorded it as wrong.
- **346 to 349 is a correction of a wrong number.** 101’s design review (finding 2) and code review (finding 4) both recorded it, the merged unit test `the_longest_text_of_a_file_has_349_characters` holds 349, and the board gave the entry to 102. 102 does not cause it: its longest text has 348 characters.
- The wording of case 163 is the same kind of correction (finding 3 of the design review), in a case of kind U that no frozen file holds.
- The two empty lines in `docs/open-questions.md` are the third backlog entry. They change no content, and a trial merge with main is clean.
- A pull request of their own would cost the person one more push for six lines that this review has now read. Finding 5 is the one flaw.

### 6. Size

**Ruling: one pull request.** The code is about 400 lines in three modules and two variants. The 195 acceptance cases are rows of printed tables under one recipe, which is the shape of 100 (196 tests) and 101 (161). The designer’s reason for no split holds: a dialect frozen before anyone evaluated it would be the wrong order.

If the main session wants a split all the same: first `CronExpr`, `Zone`, their errors and the two faults (sections 5.2 to 5.4 and 5.8 to 5.10; cases 1 to 12, 177 to 199); then `Timetable` and `ScheduleError` (sections 5.5 to 5.7; cases 13 to 176 and 200), which depends on the first. 156 and the preflight tasks would wait for the first only, 210 for the second.

### 7. The questions marked for the person

| | What it is | Ruling |
| --- | --- | --- |
| A1 | The dialect | A real question. The concept shows one expression. Starting narrow is the safe default, since adding a form later breaks no workflow. The forms people will try first are names (`MON-FRI`) and `7` for Sunday; both get a clear message |
| A4 | Either day field matches; “restricted” by values | Not a question for the person. It is POSIX and follows from D4. It differs from Vixie cron only for a day field written as a full range or as `*/n` |
| A5 | Two kinds | A real question, and the first: point 2 |
| A8 | `localtime` | A consequence of 131, K2, which is merged. It does not contradict “everything inside is UTC”: a zone moves only the fire moment. It is against the spirit of “not the machine’s zone”. Not to be refused in 102 alone: finding 6 |
| A13 | The interval after a change of the schedule | Not for the person now. It belongs to the design of 210, and nothing here decides it |
| A14 | `croner` | A real question, for the contracts owner first: point 1 |

### 8. The test cases

- Every case of kind A names its input and its expected value exactly and uses only the public interface. I could write the reference without a question.
- **The zone database.** Every expected moment outside UTC lies before 2026, as section 7 says: in 1970 and 1971, from 2010 to 2013, in 2018 and 2019 and from 2023 to 2025, in nine zones. The values hold for every release from 2022b on, the first with `Europe/Kyiv`. A new release breaks a case only if it rewrites those past years. Moments after 2025 are in UTC only.
- **A zone that is missing fails the test** with a text that names it (section 7). No case skips, and no case can run on one system only, so no “did not run” line is needed. The Ubuntu runner has the database: the merged tests of 131 look up zones there.
- No test reads the system time. `TZ` is case 201 and `TZDIR` case 202, both commands of the integration step; my reruns agree with what they expect.
- The second table of 6.3 is safe on Linux by the source of `jiff`: a name is looked up in the list of names of the folder and never opened as a path. On this machine none of the 29 texts is found with a name.
- Not checked: any run on Linux. The first one is the check on GitHub when the task is published.

### 9. The code rules

- **Panics.** None can be reached in `croner` through the calls the design keeps (point 1). The errors of the library become `Unsupported` or `None`.
- **Typed errors.** Every variant holds the failing text in full; the `Display` texts repeat it only through Q. The two new variants keep their cause in the field `error` without `#[source]`, as `FileError::Read` of 101 does, so that no text is printed twice.
- **Overflow.** `Timestamp` starts at 1970, so there is no moment below the range. An argument above the end is cut before the search. A search that starts inside the range ends by the year 4007, below the limit of the library and of `jiff`.
- **The cost of a call.** The loops of section 9 are over the changes of offset and over the named times of a repeated stretch, never over minutes. I followed both loops for times of day through a gap, both passes of an overlap and the moment of a change, and they give F4. The longest search on civil time took 0.15 ms in a debug build.
- **C9 earns its place for the cost too**: for an expression without a date the library searches to its limit, 25 to 210 ms in a debug build, before it gives an error.
- **The length of an expression** has no bound of its own and needs none. The reader of 100 stops a file at 262,144 bytes, reading is linear (B1), and a `CronExpr` keeps five sets.

## For the acceptance test author

- Take every table of section 6 as printed. All of them were computed a second time, by another program.
- Write no test from the general sentences of F10 and R7 (finding 1). Their cases are rows and hold: 38, 39, 45, 76, 115 to 126, 151 to 153 and 175.
- Z6 has no test, and neither has its sentence about Android (finding 4).
- The texts of 6.2 and 6.3 hold a NUL, a tab, a line break, U+00A0 and U+2028. Write them as the Rust literals of the tables. The second row of 6.2 is three spaces.
- END-1 and END-2 run up to `9998-12-31T23:59:59.999Z`; there step 2 of the recipe gives `None`.
- Hold no name from the last paragraph of 6.3. They depend on the system.
- In case 16 (e) the default `Mars/Olympus` must not fail the call: the schedule names its own zone.
- Nothing of this task has run on Linux yet. The text of the helper `zone` is what will explain a red run there, so make it name the zone and the package `tzdata`.

## For the person

1. **A5: do schedules without a set hour fire by elapsed time?** The design says yes, when the hour field names all 24 hours. The concept’s two sentences, taken for every expression, say that `* * * * *` is silent for the repeated hour. 13 of the 79 printed windows turn on this.
2. **A14: does `croner` stay, and for what?** Three ways, all with the same interface:
   - as designed: `croner` searches the calendar, Pero applies the zone, and every sentence of the concept holds;
   - `croner` applies the zone too, with its setting chosen by the kind of the schedule: about 200 lines less of Pero’s own, and a run whose time falls into a gap that ends on a date the expression does not name is dropped (2 of the 79 windows, APIA-2 and APIA-5, with PT47 to PT49; today that is Nuuk and Scoresbysund, between 23:00 and midnight on one Saturday a year);
   - no `croner`: about 80 lines more, 97 KB and two lock entries less.

   Whichever is chosen, the sentence of `CLAUDE.md` wants new words.
3. **A1: the dialect.** Five fields with numbers only, to start with.
4. **A8: `localtime`**, together with 131.

## For the main session

- Backlog, P3: findings 1 to 9. Findings 1 to 5 are sentences of this specification and of the pointer line; the next task in `crates/pero-workflow/` can take them, as 102 took those of 101.
- A contracts task: reword the decision “Time” (point 1). It can run beside 102.
- A follow-up task for `pero-config` and `pero-workflow`: finding 6, with finding 7.
- To 210, with section 10 of the specification: finding 1, R7 is wrong for a time inside a gap; and A13 is its own to decide.
- To the developer of 102: finding 8.

## Left under `target/`

`target/dr1-102/`, 80 MB, ignored by git: `ref/` (the reference and two small readers of the specification), `probe/` (the scratch crate with its own `target/`), `out/` (the outputs) and `empty/` (an empty folder for `TZDIR`). `cargo clean` in the worktree clears it, with the designer’s `target/design-102/` (162 MB). One run of `flip` was ended by its own alarm after 300 seconds, on the windows that end at year 4000; nothing of it is left running.
