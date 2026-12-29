# 102-workflow-cron: test cases

Design pass 1, iteration 1. The statements are those of `spec.md`, section 5; the tables and the files are those of its section 6.

## Conventions

- The starting state of every case is the texts that the case names. Nothing else exists: no daemon, no clock, no folder, no network, and no variable of the environment is set or read by a test. The time zone database of the machine is there, in the release 2022b or a later one (specification, section 7).
- Kind **A** is an acceptance test, in the new test binary `tests/acceptance/tests/workflow_cron/` (a `main.rs` and the modules the author likes), written from the specification and through the public interface, and frozen. It needs no line in `tests/acceptance/Cargo.toml`, which already lists `pero-workflow` and `pero-contracts`, and the author does not change `Cargo.lock`. No frozen file of another task changes. Kind **U** is a unit test of the developer inside `crates/pero-workflow`. Kind **C** is a command that the integration tester runs, with the result it must give. Kind **R** is a point that the code reviewer checks by reading. Kind **I** is the integration step with `scripts/check.sh`.
- A moment is written in the text form of `Timestamp` and read with `str::parse`. “t − 1 ms” is the moment one millisecond before t, built with `Timestamp::from_unix_millis(t.as_unix_millis() - 1)`.
- `tt(expression, zone)` is `Timetable::new(CronExpr::parse(expression), zone(name))`, where both must succeed. `zone(name)` is the one helper that makes a zone: `Zone::named(name)`, and when that is an error for a name of section 6.3 of the specification, the test fails with a text that names the zone and says that the tests need the IANA time zone database, 2022b or newer. No case skips, and none prints when it passes.
- A `Schedule` and a `Workflow` come from `pero_workflow::parse` on a text, never from a struct literal. `F(top, extra)` is the file of 101, section 6.1.
- **The check of an error.** Every `CronError`, `ZoneError`, `ScheduleError` and `ValidationError` that a case of kind A meets is also checked by one helper against M3, M4 and G6: its `Display` text has at most 320 characters for a `CronError`, 168 for a `ZoneError`, 348 for `InvalidCron` and 200 for `InvalidTimeZone`; it holds no control character and no U+2028 or U+2029; it starts with a lower-case ASCII letter and does not end with a full stop; `std::error::Error::source` is `None`.
- **The check of both functions.** For every file of the cases 177 to 194 one helper also calls `check_bytes(file.as_bytes())` and checks, as the helper of 101 does: `hash` is `ContentHash::of` of the bytes; `result` is `Ok` of the workflow that `parse` gave when the list is empty, and `Err(FileError::Invalid(list))` otherwise; `findings()` is the `finding()` of every fault, in order, each with the layer `CheckLayer::File`; for a fault of this task the `step` of the finding is `None` and its `message` is the `Display` text.
- **The recipe of a window.** For a window of section 6.4 with the expression, the zone, the moments S and U and the rows r1 to rn, with T = `tt(expression, zone)`:
  1. `T.next_after(S)` is `Some(r1)`, and `T.next_after(ri)` is `Some` of the next row for every row but the last;
  2. `T.next_after(rn)` is `None` or later than U;
  3. `T.last_at_or_before(ri)` is `Some(ri)` for every row, and `T.last_at_or_before(U)` is `Some(rn)`;
  4. `T.last_at_or_before(ri − 1 ms)` is `Some` of the row before, for every row from the second;
  5. `T.last_interval(ri)` is `Some` of the interval that starts at the row before and ends at ri, for every row from the second;
  6. the rows are strictly ascending, each has the milliseconds 000, and their number is the number in the heading of the window.

  A row “a to b: each m minutes after the one before” stands for the rows a to b, each exactly m minutes later than the row before it; the test builds them from the written rows and that distance.
- What a test must not do: read the system time, the zone of the machine or `TZ`; set a variable of the environment; use a type of `jiff` or of `croner`; match on `ValidationError` without a `_` arm; write `Schedule`, `Workflow`, `Step` or `Hook` as a struct literal; measure time.

## The dialect

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 1 | Every text of section 6.1: `CronExpr::parse(text)` | `Ok`. For each of the five fields `values(field)` is the list of the row, where “all” is every value from `field.min()` to `field.max()`; the list is ascending and has no repeats. `is_round_the_clock()` is the last column | C1 to C5, C10, G1 | A |
| 2 | Three groups of texts, each parsed: (a) `"0 3 * * *"`, `"00 03 * * *"`, `"0 3 1-31 1-12 0-6"`, `"  0   3 *\t* *  "`, `"0 3 */1 */1 */1"`, `"0,0 3-3 * * *"`; (b) `"*/15 * * * *"`, `"0,15,30,45 * * * *"`, `"0-45/15 * * * *"`, `"45,30,15,0,0 * * * *"`, `"0-59/15 * * * *"`; (c) `"0 * * * *"`, `"0 0-23 * * *"`, `"0 */1 * * *"`, `"0 0-11,12-23 * * *"` | Inside a group all values are equal with `==` and have equal `values` for every field. Not equal: `"0 3 * * *"` and `"0 4 * * *"`; `"0 0 1 * 1"` and `"0 0 1-31 * 1"`; `"*/15 * * * *"` and `"*/20 * * * *"` | C7 | A |
| 3 | Every text of section 6.2: `CronExpr::parse(text)` | `Err` of the variant of the row, with the fields of the row and `cron` equal to the text; its `Display` text is the last column | E1 to E3, C6, M1 | A |
| 4 | The errors of case 3 | Each passes the check of an error | M3, M4, G6 | A |
| 5 | Long and odd texts, each parsed: (a) `"9".repeat(100) + " * * * *"`; (b) `"5,".repeat(131_067) + "5 * * * *"`, 262,143 characters; (c) `"*/" + &"9".repeat(100_000) + " * * * *"`; (d) `"1-5/" + &"0".repeat(1_000) + "2 * * * *"`; (e) `"0".repeat(1_000) + "7 3 * * *"`; (f) `"a\0b 1 2 3 4"` | (a) `OutOfRange` with the field `Minute` and `value` the hundred digits; the `Display` text is `the cron expression "` + 64 times `9` + `"... has "` + 64 times `9` + `"... in the minute field, which takes 0 to 59`. (b) `Ok`, the minute values are `[5]`. (c) `Step` with the field `Minute` and the whole first field as `entry`; the text has at most 264 characters. (d) `Ok`, the minute values are `[1, 3, 5]`. (e) `Ok`, the minute values are `[7]` and the hour values `[3]`. (f) `Entry` with the field `Minute` and the entry `a`, NUL, `b`; the `Display` text is `the cron expression "a\0b 1 2 3 4" has "a\0b" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15`. No call panics | B1, C5, E2, G4, M2, M3 | A |
| 6 | Errors built by hand: (a) `CronError::Unsupported { cron: "0 3 * * *".to_owned() }`; (b) each of the seven variants with `cron` of 10,000 double quotes, `entry` or `value` of 10,000 times U+2028, the field `DayOfMonth` and `found` of `usize::MAX` | (a) `the cron expression "0 3 * * *" cannot be scheduled: the cron library refuses it`. (b) Each passes the check of an error; the text of `Entry` has at most 320 characters | M1, M3, M4 | A |
| 7 | `CronField::ALL`, and for each field `as_str()`, `to_string()`, `min()`, `max()` | The five fields in the order `Minute`, `Hour`, `DayOfMonth`, `Month`, `DayOfWeek`; the names `minute`, `hour`, `day of month`, `month`, `day of week`, the same from `to_string()`; the least values 0, 0, 1, 1, 0 and the greatest 59, 23, 31, 12, 6 | Section 4, C3 | A |

## Zones

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 8 | `Zone::utc()` and `Zone::named("UTC")` | The second is `Ok`; `name()` of both is `UTC` | Z1, Z2 | A |
| 9 | Every text of the first table of section 6.3: `Zone::named(text)` | `Ok`, and `name()` is the second column. An error fails the test with the text of the helper `zone` | Z3 to Z5 | A |
| 10 | Every text of the second table of section 6.3: `Zone::named(text)` | `Err(ZoneError::Unknown { zone })` with `zone` equal to the text; its `Display` text is the second column; it passes the check of an error | Z4, Z7, M1, M2 | A |
| 11 | `Zone::named(&"x".repeat(10_000))` | `Err(ZoneError::Unknown { zone })` with all 10,000 characters in `zone`; the `Display` text is `the time zone "` + 64 times `x` + `"... is not in the time zone database of the system`, 130 characters | Z7, M3 | A |
| 12 | Built by hand: (a) `ZoneError::NoDatabase { zone: "Europe/Kyiv".to_owned() }`; (b) the same variant with a zone of 10,000 double quotes | (a) `the time zone "Europe/Kyiv" cannot be looked up, because the system has no time zone database: only UTC is known`. (b) It passes the check of an error | M1, M3, M4 | A |

## Types and timetables

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 13 | The types of section 4, checked by functions with trait bounds that the compiler must accept | `CronField`: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Display`. `CronExpr`: `Debug`, `Clone`, `PartialEq`, `Eq`. `Zone` and `Timetable`: `Debug`, `Clone`. The four: `Send`, `Sync`, `'static`. `CronError`, `ZoneError`, `ScheduleError`: `std::error::Error`, `Debug`, `Clone`, `PartialEq`, `Eq`, `Send`, `Sync`, `'static` | G6 | A |
| 14 | `Timetable::end()` | `4000-01-01T00:00:00.000Z` | T9 | A |
| 15 | `Timetable::new(e.clone(), zone("Europe/Kyiv"))` with e = `CronExpr::parse("0 3 * * *")` | `cron()` is equal to e, and `zone().name()` is `Europe/Kyiv` | T7 | A |
| 16 | `Timetable::of(&schedule, default)`, the schedule read from a file: (a) DOC-1, default `UTC`; (b) `F("schedule: {cron: \"0 3 * * *\"}\n", "")`, default `Europe/Warsaw`; (c) the file of (b), default `UTC`; (d) DOC-1, default `America/New_York`; (e) DOC-1, default `Mars/Olympus`; (f) `F("schedule: {cron: \"0 3 * * *\", enabled: false}\n", "")`, default `UTC`; (g) DOC-4, default `UTC` | All are `Ok`. `zone().name()`: (a) `Europe/Warsaw`, (b) `Europe/Warsaw`, (c) `UTC`, (d) `Europe/Warsaw`, (e) `Europe/Warsaw`, (f) `UTC`, (g) `Europe/Warsaw`. For (a), (b), (d), (e) and (g) `next_after(2024-03-29T12:00:00.000Z)` is `2024-03-30T02:00:00.000Z` (WAW-1); for (c) and (f) `next_after(2026-12-23T03:00:00.000Z)` is `2026-12-24T03:00:00.000Z` (UTC-1) | T8, V6 | A |
| 17 | `Timetable::of(&schedule, default)`: (a) DOC-6, default `UTC`; (b) DOC-8, default `UTC`; (c) DOC-2, default `Mars/Olympus`; (d) DOC-7, default `UTC` | (a) `Err(ScheduleError::Cron(CronError::FieldCount { cron: "not a cron", found: 3 }))`: the expression is judged first. (b) `Err(ScheduleError::Zone(ZoneError::Unknown { zone: "+02:00" }))`. (c) `Err(ScheduleError::Zone(ZoneError::Unknown { zone: "Mars/Olympus" }))`. (d) `Err(ScheduleError::Cron(CronError::OutOfRange { cron: "0 3 * * 7", field: DayOfWeek, value: "7" }))`. The `Display` text of each is the text of the error inside; each passes the check of an error | T8, M1, G6 | A |
| 18 | T = `tt("30 1 * * *", "America/New_York")` and a clone of it; each call of PT28 to PT32 made twice on T and once on the clone | The three results of a call are equal, and equal to the row | G1 | A |
| 19 | (a) `tt("0 0 * * 1", "UTC")`, with the moments and rows of UTC-5; (b) `tt("0 0-23 * * *", "Europe/Kyiv")` and `tt("0 * * * *", "Europe/Kyiv")`, with the moments and rows of KYIV-18 | The recipe of a window holds for each: equal expressions have equal fire times | C7, C8, C10 | A |
| 20 | T = `tt("0 3 * * *", "Europe/Kyiv")`, with e = `2024-10-26T00:00:00.000Z`, f = `2024-10-27T00:00:00.000Z` and g = `2024-10-28T01:00:00.000Z` (KYIV-4), and t each of f, f + 1 ms, `2024-10-27T01:00:00.000Z` and g − 1 ms | For every t: `next_after(t)` is g, `last_at_or_before(t)` is f, and `last_interval(t)` starts at e and ends at f. `last_at_or_before(g)` is g, and `last_interval(g)` starts at f and ends at g | T4, T5 | A |

## Fire times: the windows

Each case is the recipe of a window on one window of section 6.4.

| # | Window | Expression and zone | Fire times | Statement | Kind |
| --- | --- | --- | --- | --- | --- |
| 21 | UTC-1 | `0 3 * * *` in `UTC` | 3 | F2, F9, T1 to T3 | A |
| 22 | UTC-2 | `*/15 * * * *` in `UTC` | 5 | F3, F9, T1 to T3 | A |
| 23 | UTC-3 | `0 9-17/4 * * 1-5` in `UTC` | 6 | C4, F2, T1 to T3 | A |
| 24 | UTC-4 | `0 0 1 * 1` in `UTC` | 7 | C8, T1 to T3 | A |
| 25 | UTC-5 | `0 0 1-31 * 1` in `UTC` | 4 | C7, C8, T1 to T3 | A |
| 26 | UTC-6 | `0 0 1 * 0-6` in `UTC` | 3 | C8, T1 to T3 | A |
| 27 | UTC-7 | `0 0 */10 * 5` in `UTC` | 6 | C4, C8, T1 to T3 | A |
| 28 | UTC-8 | `0 0 31 * *` in `UTC` | 5 | C8, F2, T1 to T3 | A |
| 29 | UTC-9 | `0 0 29 2 *` in `UTC` | 3 | C9, B2, T1 to T3 | A |
| 30 | UTC-10 | `0 0 29 2 *` in `UTC` | 3 | C9, B2, T1 to T3 | A |
| 31 | UTC-11 | `59 23 31 12 *` in `UTC` | 3 | F2, T1 to T3 | A |
| 32 | UTC-12 | `30 6 * 3 5` in `UTC` | 6 | C8, T1 to T3 | A |
| 33 | UTC-13 | `0 12 * * 0` in `UTC` | 4 | C3, T1 to T3 | A |
| 34 | UTC-14 | `0,30 22-23 28-29 2 *` in `UTC` | 12 | C4, T1 to T3 | A |
| 35 | UTC-15 | `0 0 30 2 1` in `UTC` | 4 | C8, C9, T1 to T3 | A |
| 36 | UTC-16 | `0 0 29-31 2 *` in `UTC` | 2 | C9, T1 to T3 | A |
| 37 | UTC-17 | `0 0 31 2,3 *` in `UTC` | 2 | C9, T1 to T3 | A |
| 38 | WAW-1 | `0 3 * * *` in `Europe/Warsaw` | 3 | F4, F10, T1 to T3 | A |
| 39 | WAW-2 | `0 3 * * *` in `Europe/Warsaw` | 3 | F4, F10, T1 to T3 | A |
| 40 | WAW-3 | `30 2 * * *` in `Europe/Warsaw` | 3 | F5, T1 to T3 | A |
| 41 | WAW-4 | `30 2 * * *` in `Europe/Warsaw` | 3 | F5, T1 to T3 | A |
| 42 | KYIV-1 | `0 3 * * *` in `Europe/Kyiv` | 3 | F5, T1 to T3 | A |
| 43 | KYIV-2 | `30 3 * * *` in `Europe/Kyiv` | 3 | F5, T1 to T3 | A |
| 44 | KYIV-3 | `0 4 * * *` in `Europe/Kyiv` | 3 | F4, T1 to T3 | A |
| 45 | KYIV-4 | `0 3 * * *` in `Europe/Kyiv` | 3 | F5, F10, T1 to T3 | A |
| 46 | KYIV-5 | `30 3 * * *` in `Europe/Kyiv` | 3 | F5, T1 to T3 | A |
| 47 | KYIV-6 | `0 4 * * *` in `Europe/Kyiv` | 3 | F4, T1 to T3 | A |
| 48 | KYIV-7 | `0 * * * *` in `Europe/Kyiv` | 23 | F3, T1 to T3 | A |
| 49 | KYIV-8 | `0 * * * *` in `Europe/Kyiv` | 25 | F3, T1 to T3 | A |
| 50 | KYIV-9 | `*/15 * * * *` in `Europe/Kyiv` | 92 | F3, T1 to T3 | A |
| 51 | KYIV-10 | `*/15 * * * *` in `Europe/Kyiv` | 100 | F3, T1 to T3 | A |
| 52 | KYIV-11 | `30 * * * *` in `Europe/Kyiv` | 23 | F3, T1 to T3 | A |
| 53 | KYIV-12 | `30 * * * *` in `Europe/Kyiv` | 25 | F3, T1 to T3 | A |
| 54 | KYIV-13 | `0 3,15 * * *` in `Europe/Kyiv` | 5 | C10, F5, T1 to T3 | A |
| 55 | KYIV-14 | `0 3,15 * * *` in `Europe/Kyiv` | 3 | C10, F5, T1 to T3 | A |
| 56 | KYIV-15 | `*/20 3 * * *` in `Europe/Kyiv` | 4 | F5, F6, T1 to T3 | A |
| 57 | KYIV-16 | `*/20 3 * * *` in `Europe/Kyiv` | 6 | F5, T1 to T3 | A |
| 58 | KYIV-17 | `0 0-22 * * *` in `Europe/Kyiv` | 4 | C10, F5, T1 to T3 | A |
| 59 | KYIV-18 | `0 0-23 * * *` in `Europe/Kyiv` | 5 | C10, F3, T1 to T3 | A |
| 60 | KYIV-19 | `0 3 31 3 *` in `Europe/Kyiv` | 3 | F5, T1 to T3 | A |
| 61 | LON-1 | `30 1 * * *` in `Europe/London` | 3 | F5, T1 to T3 | A |
| 62 | LON-2 | `30 1 * * *` in `Europe/London` | 3 | F5, T1 to T3 | A |
| 63 | LON-3 | `0 1 * * *` in `Europe/London` | 3 | F5, T1 to T3 | A |
| 64 | LON-4 | `0 * * * *` in `Europe/London` | 23 | F3, T1 to T3 | A |
| 65 | LON-5 | `0 * * * *` in `Europe/London` | 25 | F3, T1 to T3 | A |
| 66 | NY-1 | `30 2 * * *` in `America/New_York` | 3 | F5, T1 to T3 | A |
| 67 | NY-2 | `30 1 * * *` in `America/New_York` | 3 | F5, T1 to T3 | A |
| 68 | NY-3 | `0 2,14 * * *` in `America/New_York` | 4 | C10, F5, T1 to T3 | A |
| 69 | NY-4 | `0 */2 * * *` in `America/New_York` | 5 | C10, F5, T1 to T3 | A |
| 70 | NY-5 | `0 * * * *` in `America/New_York` | 23 | F3, T1 to T3 | A |
| 71 | NY-6 | `0 * * * *` in `America/New_York` | 25 | F3, T1 to T3 | A |
| 72 | NY-7 | `*/15 * * * *` in `America/New_York` | 92 | F3, T1 to T3 | A |
| 73 | NY-8 | `*/15 * * * *` in `America/New_York` | 100 | F3, T1 to T3 | A |
| 74 | NY-9 | `30 * * * *` in `America/New_York` | 4 | F3, T1 to T3 | A |
| 75 | NY-10 | `30 * * * *` in `America/New_York` | 4 | F3, T1 to T3 | A |
| 76 | NY-11 | `0 0 * * *` in `America/New_York` | 4 | F10, T1 to T3 | A |
| 77 | LHI-1 | `15 2 * * *` in `Australia/Lord_Howe` | 3 | F5, T1 to T3 | A |
| 78 | LHI-2 | `45 1 * * *` in `Australia/Lord_Howe` | 3 | F5, T1 to T3 | A |
| 79 | LHI-3 | `0 * * * *` in `Australia/Lord_Howe` | 23 | F3, T1 to T3 | A |
| 80 | LHI-4 | `0 * * * *` in `Australia/Lord_Howe` | 24 | F3, T1 to T3 | A |
| 81 | LHI-5 | `30 * * * *` in `Australia/Lord_Howe` | 25 | F3, T1 to T3 | A |
| 82 | LHI-6 | `30 * * * *` in `Australia/Lord_Howe` | 24 | F3, T1 to T3 | A |
| 83 | LHI-7 | `*/15 * * * *` in `Australia/Lord_Howe` | 94 | F3, T1 to T3 | A |
| 84 | LHI-8 | `*/15 * * * *` in `Australia/Lord_Howe` | 98 | F3, T1 to T3 | A |
| 85 | SAO-1 | `0 0 * * *` in `America/Sao_Paulo` | 3 | F5, T1 to T3 | A |
| 86 | SAO-2 | `30 23 * * *` in `America/Sao_Paulo` | 3 | F5, T1 to T3 | A |
| 87 | SAO-3 | `0 0 * * *` in `America/Sao_Paulo` | 4 | F4, T1 to T3 | A |
| 88 | SAO-4 | `0 * * * *` in `America/Sao_Paulo` | 24 | F3, T1 to T3 | A |
| 89 | KOL-1 | `0 3 * * *` in `Asia/Kolkata` | 3 | F1, F4, T1 to T3 | A |
| 90 | KOL-2 | `0 * * * *` in `Asia/Kolkata` | 4 | F3, T1 to T3 | A |
| 91 | KOL-3 | `0 0 1 1 *` in `Asia/Kolkata` | 3 | F4, T1 to T3 | A |
| 92 | APIA-1 | `0 12 * * *` in `Pacific/Apia` | 6 | F5, T1 to T3 | A |
| 93 | APIA-2 | `0 12 30 * *` in `Pacific/Apia` | 3 | F5, T1 to T3 | A |
| 94 | APIA-3 | `0 12 31 12 *` in `Pacific/Apia` | 3 | F4, T1 to T3 | A |
| 95 | APIA-4 | `0 * * * *` in `Pacific/Apia` | 7 | F3, T1 to T3 | A |
| 96 | APIA-5 | `0 0 * * 5` in `Pacific/Apia` | 4 | F5, T1 to T3 | A |
| 97 | MON-1 | `0 3 * * *` in `Africa/Monrovia` | 2 | F7, T1 to T3 | A |
| 98 | END-1 | `0 0 1 1 *` in `UTC` | 3 | F8, T6, T9, T1 to T3 | A |
| 99 | END-2 | `0 3 * * *` in `UTC` | 2 | F8, T6, T1 to T3 | A |

## Fire times: single calls

Each case is one row of section 6.5: the call on `tt(expression, zone)` gives the result. An interval is compared by its `start()` and its `end()`.

| # | Rows | What they show | Statement | Kind |
| --- | --- | --- | --- | --- |
| 100 to 105 | PT1 to PT6 | An argument one millisecond before, at and after a fire time | T1, T2, T5 | A |
| 106 to 108 | PT7 to PT9 | The interval of a scheduled run and of a manual run | T3, R3 | A |
| 109 to 111 | PT10 to PT12 | An argument between two fire times | T1 to T3 | A |
| 112 to 114 | PT13 to PT15 | Eight years between two fire times | B2, C9, T3 | A |
| 115 to 120 | PT16 to PT21 | A time of day in a gap | F5, F10, T3 | A |
| 121 to 126 | PT22 to PT27 | A time of day that happens twice | F5, F10, T4 | A |
| 127 to 131 | PT28 to PT32 | Both passes of an overlap | F5 | A |
| 132 to 138 | PT33 to PT39 | Round the clock, in an overlap and in a gap | F3 | A |
| 139 to 142 | PT40 to PT43 | Every minute of a repeated hour; a time of day in a gap | F5, B2 | A |
| 143 to 145 | PT44 to PT46 | A change of 30 minutes | F5, T3 | A |
| 146 to 149 | PT47 to PT50 | A day that does not exist | F5, T3 | A |
| 150 | PT51 | An offset of five and a half hours | F1, T3 | A |
| 151 to 153 | PT52 to PT54 | The example of the concept: 24, 23 and 25 hours | F10, T3 | A |
| 154 to 155 | PT55 to PT56 | The zone of the example of the concept, in a gap and in an overlap | F5 | A |
| 156 to 165 | PT57 to PT66 | The start of the range | F8, T6 | A |
| 166 to 174 | PT67 to PT75 | The end of the range | F8, T6, T9 | A |

## Intervals and order

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 175 | The rows of WAW-1, WAW-2, NY-9 and LHI-5, each with its timetable: `last_interval` of every row from the second | The start of the interval of a row is the end of the interval of the row before, from the third row on; the lengths in WAW-1 are 23 and 24 hours and in WAW-2 25 and 24 hours | T4, F10, R7 | A |
| 176 | KYIV-15: `tt("*/20 3 * * *", "Europe/Kyiv")` | `next_after(2024-03-30T12:00:00.000Z)` is `2024-03-31T01:00:00.000Z`, and `next_after` of that is `2024-04-01T00:00:00.000Z`: the three named times in the gap give one fire time | F5, F6 | A |

## Validation

For every file the action is `pero_workflow::validate(&w)` with `w` from `pero_workflow::parse(file)`, which must be `Ok`. Expected is the list of the `Display` texts, compared in full and in order; the check of both functions and the check of an error apply.

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 177 to 189 | DOC-1 to DOC-13 of section 6.6, one case each | The faults of the row | V1 to V3, V5, V6, V7, M1, M2 | A |
| 190 | `ORDER-S` | Its six faults, in order | V4, V5 | A |
| 191 | `CUT-A` | Its 101 entries | V4 | A |
| 192 | `CUT-B(100)`, `CUT-B(99)` and `CUT-B(98)` | The 101 entries of each | V4 | A |
| 193 | DOC-6, the values | The list is equal to `[ValidationError::InvalidCron { error: CronError::FieldCount { cron: "not a cron", found: 3 } }, ValidationError::InvalidTimeZone { error: ZoneError::Unknown { zone: "Nowhere/None" } }]`. For both `step()` is `None`, `message()` is the `Display` text, and `finding()` has the layer `CheckLayer::File`, no step and that message | V2 to V4, V7, V8 | A |
| 194 | `F("", "")`, a file without `schedule` | none | V1 | A |
| 195 | Built by hand: (a) `ValidationError::InvalidTimeZone { error: ZoneError::NoDatabase { zone: "Europe/Kyiv".to_owned() } }`; (b) `ValidationError::InvalidCron` with the `Entry` of case 6 (b); (c) `ValidationError::InvalidTimeZone` with the error of case 12 (b) | (a) `schedule.timezone is not valid: the time zone "Europe/Kyiv" cannot be looked up, because the system has no time zone database: only UTC is known`. (b) At most 348 characters. (c) At most 200 characters. Each passes the check of an error; `step()` is `None` | M1, M3, V4, V8 | A |

## Unit tests

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 196 | In place of `a_schedule_gives_no_fault_yet`: a `Workflow` whose `schedule` is built by hand, with (a) `cron` of 300,000 characters `x` and `timezone` `Some(String::new())`; (b) `cron` `"0 3 * * *"` and `timezone` `None`; (c) no `schedule` | (a) `InvalidCron` with `FieldCount` and `found` 1, then `InvalidTimeZone` with `Unknown` and the empty zone; no panic. (b) and (c) none | V1 to V3, G4 | U |
| 197 | The backlog of 101, code review 1, finding 1: `defaults: {timeout: 1m}`, 101 steps `{id: u<i>, run: echo, needs: [nope]}`, `on_success` with one command `{run: x}` and `on_failure` with 101 of them | 101 entries: `on_failure has 101 commands, and a list of commands has at most 100`, then `more than 100 faults were found, and only the first 100 are listed`, then `u<i>: needs names nope, and the workflow has no step with that id` for i from 0 to 98 | 101, O1 and O4; section 12 | U |
| 198 | Every text of section 6.1 | The cron library takes the canonical form: no `Unsupported` | C11 | U |
| 199 | The private lookup of a zone with `jiff::tz::TimeZoneDatabase::none()`: the names `Europe/Kyiv` and `utc`; and `Zone::named("UTC")` | `ZoneError::NoDatabase` with the name, for both; `UTC` is `Ok` without a lookup | Z2, Z7 | U |
| 200 | The brute force comparison of section 9: the nine zones of section 7, the two days around each of their changes of offset in 2024, around 2011-12-30 10:00 UTC in `Pacific/Apia` and around the changes of 2018-11-04 and 2019-02-17 in `America/Sao_Paulo`; the expressions `0 3 * * *`, `30 2 * * *`, `0 */2 * * *`, `*/20 1-3 * * *`, `* 0-22 * * *`, `0 * * * *`, `*/15 * * * *`, `30 * * * *`, `0 12 30 * *` and `0 0 * * 5` | The chain of `next_after` over the window is the list of the brute force walk, and `last_at_or_before` of every seventh minute of the window is the latest entry of that list at or before it | F3 to F6, T1, T2 | U |

## Commands of the integration step

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 201 | `TZ=Pacific/Apia cargo test -p pero-acceptance --test workflow_cron`, and the same with `TZ=America/New_York` | Every test passes, as without the variable | G3 | C |
| 202 | `mkdir -p target/it-102/empty` and `TZDIR=$PWD/target/it-102/empty cargo test -p pero-acceptance --test workflow_cron` | Every test passes: the library falls back to the folder of the system | Z6 | C |
| 203 | `cargo tree -p pero-workflow --depth 1` and `cargo tree --workspace -i chrono` | The first names `croner`, `jiff`, `pero-contracts`, `serde-saphyr` and `thiserror`; the second names no crate of the workspace (it prints only that there is nothing to print) | Section 8 | C |
| 204 | `git diff main...HEAD --stat`, and `git diff main...HEAD -- Cargo.lock` | Only files of section 11 of the specification. In `Cargo.lock`: the two new packages `croner` and `chrono` and the two new lines `croner` and `jiff` in the entry of `pero-workflow`, nothing else | Sections 8 and 11 | C |
| 205 | `cargo doc -p pero-workflow --no-deps --document-private-items` | No warning; in particular none about `validate` | Section 12 | C |
| 206 | `git diff main...HEAD -- tests/acceptance/tests/workflow_validate` | Empty | Section 5.10 | C |

## Points of the code review

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 207 | `cron.rs`, `zone.rs` and `timetable.rs`, read | No call that reads a clock, the zone of the machine or the environment: no `jiff::tz::TimeZone::system`, no `Zoned::now` or `Timestamp::now`, no `std::env`, no `SystemTime` or `Instant`. The time zone database is reached only through the lookup of `Zone::named` | G2, G3 | R |
| 208 | The code of the fire times, read | Its only loops are those of section 9: over the named times of a repeated stretch and over the changes of offset. No loop steps through minutes, hours or days | B2 | R |
| 209 | Every use of `croner`, read | The search is called with `jiff::civil::DateTime` only, never with a zoned date-time; the parser is built with seconds and years disallowed; an `Err` of the library becomes a variant or `None`, never a panic | D11, C11, G4 | R |
| 210 | Every place that makes a `CronError` or a `ZoneError`, read | No text that `jiff` or `croner` wrote is kept or shown; the fields hold the text of the file | M2 | R |
| 211 | `fault.rs` and `error.rs`, read | Q is the one function `quoted` of 100, used and not copied; the field `error` of the two new variants carries no `#[source]` and no `#[from]`; `step()` has an arm for both and still no `_` arm | D15, D16, V8 | R |
| 212 | `lib.rs`, read | The crate text describes the check of `schedule`, the fire times and the interval, and no longer says that validation does not judge `schedule`; it exports the names of section 4; the link to the function is written `validate()` | Sections 3 and 12 | R |
| 213 | The acceptance tests of the task, read | They keep the rules of “What a test must not do”; a missing zone fails; no case is skipped | Section 7 | R |

## Integration

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 214 | `scripts/check.sh` on the task branch | Green: the lints find no `unwrap`, `expect`, `panic` or print in the crate; the test binary `workflow_validate` of 101 passes unchanged, with its 161 tests, and so do those of 100 and of the skeleton; `crates/pero` builds unchanged | G4, G5, section 5.10 | I |

## Counts

214 cases: 195 of kind A (cases 1 to 195), 5 of kind U (196 to 200), 6 of kind C (201 to 206), 7 of kind R (207 to 213) and 1 of kind I (214).

## Coverage

| Statement | Cases |
| --- | --- |
| G1 | 1, 18 |
| G2, G3 | 201, 207 |
| G4 | 5, 196, 209, 214 |
| G5 | 214 |
| G6 | 4, 13, 17 |
| C1 to C5 | 1, 3, 5, 23, 27, 33, 34 |
| C6 | 3 |
| C7 | 2, 19, 25 |
| C8 | 19, 24 to 28, 32, 35 |
| C9 | 3, 29, 30, 35 to 37, 112 to 114 |
| C10 | 1, 19, 54, 55, 58, 59, 68, 69 |
| C11 | 198, 209 |
| E1 to E3 | 3, 5 |
| Z1, Z2 | 8, 199 |
| Z3 to Z5 | 9, 10 |
| Z6 | 202 |
| Z7 | 10, 11, 199 |
| Z8, Z9 | not tested: they describe the database of the system |
| F1, F2 | 21, 23, 28, 31, 89, 150 |
| F3 | 22, 48 to 53, 59, 64, 65, 70 to 75, 79 to 84, 88, 90, 95, 132 to 138, 200 |
| F4, F5 | 38 to 47, 54 to 58, 60 to 63, 66 to 69, 77, 78, 85 to 87, 89, 91 to 94, 96, 115 to 131, 139 to 149, 154, 155, 176, 200 |
| F6 | 56, 176, the recipe of a window |
| F7 | 97, the recipe of a window |
| F8 | 98, 99, 156 to 174 |
| F9 | 21, 22 |
| F10 | 38, 39, 45, 76, 115 to 126, 151 to 153, 175 |
| T1 to T3 | 21 to 99, 100 to 111 |
| T4, T5 | 20, 100 to 105, 121 to 126, 175 |
| T6 | 98, 99, 156 to 174 |
| T7 | 15 |
| T8 | 16, 17 |
| T9 | 14, 98, 166 |
| B1 | 5 |
| B2 | 29, 30, 112 to 114, 139, 140, 208 |
| B3, B4 | not tested: no test measures time |
| V1 | 194, 196 |
| V2, V3 | 177 to 189, 193, 196 |
| V4 | 190 to 193, 195 |
| V5 | 182, 185 to 187, 190 |
| V6 | 16, 183 |
| V7 | 177 to 194, through the check of both functions |
| V8 | 193, 195, the check of an error |
| M1 | 3, 6, 10, 12, 17, 177 to 195 |
| M2 | 5, 10, 187, 210 |
| M3, M4 | 4 to 6, 11, 12, 195, the check of an error |
| X1 to X11 | 206, 214; 196 for X10; 197 for the backlog |
| R1 to R12 | they follow from the statements above; R8 and R11 are notes |
