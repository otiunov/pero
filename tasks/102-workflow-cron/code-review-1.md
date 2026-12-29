Verdict: changes requested

# Code review 1 of 102-workflow-cron

Reviewed: the local diff `git diff origin/main...HEAD` at commit 994bdfe (code 932f681; the branch holds main 9e0a27d). For the product it is `crates/pero-workflow/src/cron.rs` (791 lines, new), `timetable.rs` (647, new), `zone.rs` (155, new), `validate.rs` (+167), `fault.rs` (+17), `lib.rs` (+40), two lines in `crates/pero-workflow/Cargo.toml` and 22 lines in `Cargo.lock`. It was held against `spec.md` (section 5 decides), `test-cases.md`, `design-review-1.md`, `notes.md`, the section of 102 in `docs/open-questions.md`, the specification of 101 and `CLAUDE.md`.

The product is right as far as I could push it. A reference of my own, written from section 5 alone, agrees with it in 280,817,167 comparisons of fire times in 44 zones, in 4,227,692 texts of the dialect and in 2,400,000 moments over the whole range. No P0 and no P1 finding.

One P2 finding is open, and it is about a test, not about the code: the unit test that was written for finding 8 of the design review passes when the fault of that finding is put back, and so does every other test (finding 1). One assertion closes it. Four P3 findings follow for the backlog.

The developer's report holds against the tree, with two corrections. “A unit test stands at the moments of three changes” (`notes.md:232`) is true and is not enough: at all three the moment is itself a fire time, the one case in which the right construction and the wrong one agree (finding 1). “A test that needs a zone fails with a text that names `tzdata` when the zone is missing” (`notes.md:274`) holds for five of the six unit tests that need a zone, not for the sixth (finding 3). The explanation of the size holds (point 3).

## Findings

### P2

1. **P2. The unit test for design review 1, finding 8 does not fail for the fault of that finding, and no other test does.** `crates/pero-workflow/src/timetable.rs:554-575` (the test `the_search_backwards_at_the_moment_of_a_change_is_in_the_new_stretch`) and `:218-224` (the construction it is for); `:414-466` (the walk of case 200). Design review 1, finding 8 (“the last change at or before t is not `preceding(t).next()`”); specification F1 (“At a moment at which the offset of the zone changes, L(t) is already the new local time”), F3, T2, section 9; test case 200; the role rule “Unit tests cover the logic”.

   Seeded fault: `let probe = from;` in place of `let probe = from.checked_add(SECOND).unwrap_or(from);` at `timetable.rs:220`. All 63 unit tests pass and all 195 frozen tests pass. The fault is not harmless. With it, in `Australia/Lord_Howe` with `0 * * * *`:

   | Call | With the fault | Right (the committed code and my reference) |
   | --- | --- | --- |
   | `last_at_or_before(1985-10-26T15:30:00.000Z)` | `1985-10-26T15:00:00.000Z` | `1985-10-26T14:30:00.000Z` |
   | `last_interval(1985-10-26T15:30:00.000Z)` | 14:30 to 15:00 | 13:30 to 14:30 |
   | `last_at_or_before(1981-02-28T14:00:00.000Z)` | `1981-02-28T13:30:00.000Z` | `1981-02-28T13:00:00.000Z` |

   15:00 UTC is no fire time: the clock of the island showed 01:30 then. The same answers come for the 999 milliseconds after the change. My sweep finds 7,740 such differences in this one zone (`target/cr1-102/out/sensitivity/sweep_T10.txt`).

   Why the test does not see it: it asks at three changes (New York twice with `0 * * * *`, Lord Howe with `30 * * * *`), and at each of them the moment of the change is itself a fire time. Then the search in the new stretch finds that moment at once, and where the stretch starts is never asked. The fault shows only when the moment of the change is not a fire time: a change that is not on the minute the expression names (Lord Howe with `0 * * * *`, run), or a change at local midnight with a restricted day field (by reading, not run: `30 * 4 11 *` in `America/Sao_Paulo` at `2018-11-04T03:00:00.000Z` would answer 02:30 UTC, when the clock showed 23:30 of 3 November). The walk of case 200 asks `last_at_or_before` at every seventh minute of its windows and never at the second of a change.

   What a regression would cost: a scheduled or manual run that is asked for in the second of a change gets an interval that ends at a moment that is no fire time (R3, R4). The committed code is right; what is missing is the test that keeps it right. To close it: in the same test, one `last_at_or_before` at the moment of a change that is not a fire time, with the value above, or the moment of each change added to the moments that the walk of case 200 asks. The frozen tests need no change.

### P3

2. **P3. No test holds the order of E1 between the range of the second number and `Backwards`.** `crates/pero-workflow/src/cron.rs:366-367`; the unit tests at `cron.rs:468-791`; specification E1, step 2 (“a or b is outside the range of the field, a before b: `OutOfRange`”, then “a is greater than b: `Backwards`”), section 6.2 (“The last eleven rows show the order of E1”). Seeded fault: `Backwards` judged before the range of b. `* * 5-0 * *` then gives `Backwards` with `5-0` where E1 asks `OutOfRange` with `0`. 63 unit tests and 195 frozen tests pass. No row of 6.2 has a range whose second number is out of range and smaller than the first. The committed code is right (2,918 differences in my dialect run with the fault, 0 without). A unit case closes it now; a row of 6.2 is for the next review of the specification.

3. **P3. One unit test that needs a zone fails without a text that names `tzdata`.** `crates/pero-workflow/src/validate.rs:851-860` (`the_example_with_its_schedule_has_no_fault`); `tasks/102-workflow-cron/notes.md:274`; specification, section 7 (“A zone that the machine lacks fails the test”, with a text that names the zone and the package `tzdata`), which is written for the frozen tests and which the unit tests follow everywhere else. With `TZDIR` set to a folder that holds only `Europe/Kyiv` the test fails with `left: [InvalidTimeZone { error: Unknown { zone: "Europe/Warsaw" } }]` and nothing else. The five other unit tests that need a zone name it and `tzdata`. On a CI image without the package this one failure would read as a fault of the product.

4. **P3. Nothing observes that only the three characters `UTC` skip the lookup.** `crates/pero-workflow/src/zone.rs:59` and the test at `:101-132`; specification Z2 (“the three characters exactly”), Z7 (“for every text but `UTC`”), X1; test case 199. Seeded fault: `name.eq_ignore_ascii_case(UTC)`. Every test passes: case 199 asks the private `lookup` for `utc`, and the comparison sits in `named`, which reads the database of the process. On a system with a database the answer is the same value. It differs only on a system without one, where `utc` must be `NoDatabase`. A private function that takes the database and holds the comparison would let case 199 see it.

5. **P3, for the owner of the specification and for the tasks 210 and 220: the cost in bytes is about five times the figure of the specification.** `tasks/102-workflow-cron/spec.md:1472` and assumption A14 at `:1588` (“`croner` adds 97 KB to the binary”); `CLAUDE.md`, “a new dependency only when it clearly earns its place”. The 97 KB is `croner` on top of a program that already holds the zone code of `jiff`. The binary of today holds neither. Measured, release, macOS arm64, not stripped (point 3): a program that calls `check_bytes` grows by 207,744 bytes from main to the branch, and one that also calls the three functions of a timetable is 506,000 bytes larger than the program of main. `pero` itself (5.8 MB) will grow by about 0.2 MB with the first caller of `check_bytes` and by about 0.5 MB with the scheduler. No rule is broken: the budget of `CLAUDE.md` counts memory, CPU and start time. The number belongs to A14, which is already marked for the person.

## What was run

All on macOS (aarch64), Rust 1.101.0, time zone database 2026f, every program under an alarm, the output under `target/cr1-102/out/`. The harness is a scratch crate under `target/cr1-102/harness/` that depends on `pero-workflow` and `pero-contracts` by path. It holds my own reading of section 5: calendar arithmetic of its own with a self-test, a reader of the dialect, the day rule of C8, the texts of M1, and the fire times by F3, F4 and F8 over tables of offset changes. The tables come from Python's `zoneinfo`, not from `jiff`, and are checked against the transitions in the zone files read by hand. It uses neither `croner` nor `jiff` for its answers.

| Check | Result |
| --- | --- |
| `scripts/check.sh`, whole, on the committed tree | exit 0, “all checks passed”, 57 result lines, 2,460 passed, 0 failed, 0 ignored |
| `cargo test -p pero-workflow` (no `TZ`, no `TZDIR`) | 63 passed, 0 doc-tests |
| `workflow_cron`, `workflow_parse`, `workflow_validate`, `api_stub`, `skeleton` | 195, 196, 161, 59, 43 passed |
| `workflow_cron` with `TZ=Pacific/Apia`; the unit tests with `TZ=Asia/Kathmandu` | 195 passed; 63 passed |
| `workflow_cron` with `TZDIR` = an empty folder | 195 passed (see “For the main session”) |
| `workflow_cron` with `TZDIR` = a folder that holds only `Europe/Kyiv` | 117 passed, 78 failed, each of the 78 texts names its zone and `tzdata`; ended in 0.04 s, no hang |
| The unit tests with that folder | 57 passed, 6 failed (finding 3); `workflow_validate` with it: 161 passed |
| `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked --offline` | exit 0; no build asked for the network |
| `git diff --exit-code 6f3bca4465cf2236ed41baabd5a12da15edb6632 HEAD -- tests/acceptance/tests/workflow_cron` | empty, exit 0 |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | the 15 files of `workflow_cron/`, all added, nothing else |
| Sweep (point 1), release, 66 s | 280,817,167 comparisons, 0 differences |
| Fuzz with debug assertions and overflow checks (point 2) | 7,860,000 calls, 0 panics, 0 differences on whole seconds |
| Dialect (point 4) | 4,227,692 texts, 0 differences, 0 panics |
| Zones (point 5) | 599 zone files in four spellings, 2,396 of 2,396 as Z5 says; the refused forms refused |
| 45 seeded faults, one at a time (point 9) | 35 caught by the unit tests, 7 only by the frozen tests, 3 by nobody |
| After the last fault, on the restored tree | 63 unit tests and 195 frozen tests pass; `git status --porcelain` empty |

## The ten points

### 1. A reference of my own against the product

44 zones, among them `Australia/Lord_Howe`, `Pacific/Apia`, `Africa/Monrovia`, `America/Nuuk`, `America/Scoresbysund`, `Europe/Kyiv`, `America/Sao_Paulo`, `Antarctica/Casey`, `Africa/Casablanca`, `Asia/Kathmandu` and `Pacific/Chatham`. Every change of offset from 1972 to 2037: 2,970 moments. 22 windows far from a change in each zone. 47 expressions a zone: 13 fixed ones round the clock, 24 fixed ones of times of day (restricted day of month, day of week and both, steps, lists) and 10 random ones.

| | Count |
| --- | --- |
| Windows | 185,086 |
| Fire times in the chains | 93,404,549 |
| Comparisons with the reference | 280,817,167 |
| Differences | 0 |
| Checks of the three functions against each other | 238,187,850, none failed |
| Answers the reference could not give | 11,820 (its tables end in 2040 and at 4001) |

Compared in every window: the chain of `next_after` forwards, the chain of `last_at_or_before` backwards, `last_interval` at every fire time, and all three functions at the change ± 1 ms, 1 s, 1 min, 30 min, 1 h and 3 h, at every fire time ± 1 ms, 999 ms and 1 s, and at random moments.

The three functions against each other, at every moment asked: `last_at_or_before(next_after(t))` is `next_after(t)`; `next_after(next_after(t) − 1 ms)` is `next_after(t)`; `next_after(last_at_or_before(t) − 1 ms)` is `last_at_or_before(t)`; `next_after(last_at_or_before(t))` is `next_after(t)`; `last_at_or_before(f + 999 ms)` is f; `last_interval(t)` is (`last_at_or_before(last − 1 ms)`, last) and is never empty.

The edges, in every zone and for every expression: the epoch and the smallest `Timestamp` (no fire time before the first one, no interval that ends at the first one, `next_after(epoch)` is the first fire time or the second when the epoch is one); `Timetable::end()` ± 1 ms, the end plus a day and `Timestamp::MAX` (`next_after` is `None`, the searches backwards are those of the end); the chain into the end from tables of the years 3989 to 4001; T6 (`Some` before 3990 and from 1990 on).

The reference notices faults: with `>` for `>=` at `timetable.rs:207` it reports 3,622 differences in Lord Howe alone, with the fault of finding 1 7,740.

### 2. `croner`

- **What is called.** `CronParser::builder().seconds(Seconds::Disallowed).year(Year::Disallowed).build().parse(..)` at `cron.rs:251-255`, and `Cron::find_next_occurrence` and `Cron::find_previous_occurrence` at `timetable.rs:127` and `:135`. Nothing else. Both searches get a `jiff::civil::DateTime`, never a zoned value. An `Err` becomes `CronError::Unsupported` or `None`.
- **Which text.** Not the text of the file. `canonical` (`cron.rs:443`) builds it from the five sets: `*` for a full set, and the values in rising order with commas otherwise. So `croner` never sees a name, `7`, `?`, a step, a range, a nickname or a sixth field, and it cannot read a text of the file differently from Pero, because it reads none.
- **The day rule.** `croner` takes a day field as open when it is `*`, and matches either field when both are restricted. The canonical text writes `*` exactly when the set is full, which is C8 by values. Run (b) below asks `croner` itself with Pero's settings and the canonical text and compares with my reading of the five sets: 0 differences. A canonical text that never writes `*` for the day of week fails 20 frozen tests and 2 unit tests (seeded fault C4).
- **Panics.** Outside its tests `croner` 5.1.2 has `debug_assert_eq!` at `lib.rs:487` and `:501`, `unreachable!` at `lib.rs:660` (the edge of a gap) and at `time/mod.rs:98` (a month outside 1 to 12). For a civil date-time, `resolve_civil` (`time/jiff_impl.rs:115-117`) always answers `Resolution::Single`, so the branches for a time that happens twice and for a gap, with `:501` and `:660`, are never entered. The assertion at `:487` compares a civil date-time with itself through a conversion that keeps it. The month comes from a valid date. The developer's sentence “its gap code is never entered” holds.
- **Fuzz**, dev profile, debug assertions and overflow checks on, 20,000 random expressions:

  | Run | Calls | Result |
  | --- | --- | --- |
  | (a) the product in UTC over the whole range, against the reference | 2,400,000 | 0 differences, 0 panics |
  | (b) `croner` itself on civil date-times from 1900 to 4100 | 4,800,000 | 0 refused, 0 errors, 0 panics, 0 differences on whole seconds |
  | (c) the product in 44 zones over the whole range of `Timestamp` | 660,000 | 0 failed properties, 0 panics |

- **One thing to know.** `croner` ignores the fraction of a second of its argument: asked for the next time at or after 00:00:00.7 it answers 00:00:00 (3,772 such answers in run (b)). Pero cuts every moment to a whole second before it asks (`timetable.rs:81-93`, `:238-240`), so nothing of it reaches a result. Whoever calls `croner` elsewhere must do the same.

No finding.

### 3. `Cargo.lock`, the manifests and the size

- `Cargo.lock`: the package `chrono` 0.4.46 (dependency `num-traits`), the package `croner` 5.1.2 (dependencies `chrono`, `jiff`, `serde`) and the two lines `croner` and `jiff` in the entry of `pero-workflow`. Nothing else. The root `Cargo.toml` is not in the diff, so `[workspace.dependencies]` is untouched. `crates/pero-workflow/Cargo.toml` gains `croner` and `jiff` with `workspace = true` and no feature.
- `cargo tree -i chrono`: nothing to print. `chrono` is a lock entry of an optional dependency of `croner` and is never built. `croner` is not among the users of `serde`: the same. `num-traits` is not new: main's lock has it through `jsonschema`.
- Features: `croner` with `jiff` and `std`; `jiff` with `alloc`, `std` and `tzdb-zoneinfo`. No `jiff-tzdb` in the lock or in the tree, so no copy of the database is in the binary (Z7). The task turned no feature on.
- Without a database: `Zone::named` answers `NoDatabase` for every text but `UTC` (case 199, by `TimeZoneDatabase::none()`, and by reading; no such machine was at hand).
- **Size**, release, macOS arm64, not stripped:

  | Program | main | branch | Difference |
  | --- | --- | --- | --- |
  | `pero` | 5,801,056 | 5,802,192 | +1,136 (the same bytes on a second build) |
  | scratch, calls `parse_bytes` only | 2,196,016 | 2,197,920 | +1,904 |
  | scratch, calls `check_bytes` | 2,278,512 | 2,486,256 | +207,744 |
  | scratch, `check_bytes` and the three functions of a `Timetable` | | 2,784,512 | +298,256 more |

  Neither `pero` binary holds the text `/usr/share/zoneinfo` or a text of `croner`. The developer's explanation holds: today's binary reaches the crate only through `parse`, and the linker drops the rest. The figure of the specification does not hold for `pero` (finding 5).

### 4. The dialect

4,227,692 texts against my own reader: 1,500,000 of random characters of every class, 1,500,000 made from valid texts by changing them, every character from U+0000 to U+3000 and the characters of 6.2 in 16 places (196,768), every number in every place of every field with leading zeros, signs and hundreds of digits (648,050), and the dates (382,812).

- 0 differences in the result: accepted or not, the five sets, `is_round_the_clock`, the variant, the field, the entry or the value, and the `Display` text against my own M1. 0 panics. `Unsupported` never.
- The longest message has exactly 320 characters (M3). No message holds a control character, U+2028 or U+2029.
- `NoDate`: 32,612 texts refused. All 31 × 12 pairs of a day and a month, each with seven forms of the day of week and three forms of the day field: refused exactly when my reading says the date never exists and the day of week is open. Every accepted one fires within eight years.
- Equality (C7): 200,000 different sets, equal exactly when the five sets are.
- Length: texts of 4 MB and 16 MB of twelve shapes (digits, zeros, lists, spaces, stars, commas, slashes, dashes, NUL bytes) take 0.01 to 0.05 s at 16 MB, in proportion to the length. A number is cut off at 1,000 while it is read (`cron.rs:382-398`), so no number of digits overflows. No recursion.

No finding in the code. The one hole of the tests is finding 2.

### 5. Zones

- `UTC` is answered at `zone.rs:59` before anything is read. `utc` and `Utc` are looked up and found, with the name `UTC` (Z4). `Etc/UTC` keeps its name.
- The folder of this Mac holds 604 files, 599 of them zone files. Each is accepted as written, in lower case, in upper case and in mixed case, and `name()` is the spelling of the folder: 2,396 of 2,396. The 5 other files are refused.
- Refused, all with `Unknown` and a message within M1 to M4: the empty text, spaces, `UTC ` with a space, `+02:00`, `UTC+2`, `EST5EDT,M3.2.0,M11.1.0`, `:Europe/Kyiv`, `./Europe/Kyiv`, `../zoneinfo/Europe/Kyiv`, `/usr/share/zoneinfo/Europe/Kyiv`, `../../../../etc/passwd`, a name with a NUL, with a line break, with U+2028, look-alikes outside ASCII, `Etc/Unknown`, `posix/Europe/Kyiv`, `right/Europe/Kyiv`, and names of 5,000 and 11,000 bytes.
- The lookup reads only the database. `jiff` walks the folder once and keeps a list of names. A text is compared with that list without regard to case and is never joined to a path, so no text opens a file outside the folder.
- `localtime`, `posixrules`, `Factory`: on this Mac `posixrules` and `Factory` are in the folder and are accepted under these names, and `localtime` is not there and is `Unknown`. On Debian and Ubuntu `/usr/share/zoneinfo/localtime` is a link to `/etc/localtime`, and `jiff` reads a link as a file (`src/tz/db/zoneinfo/enabled.rs:797`), so it would be accepted there as a zone named `localtime`. This is Z9 and assumption A8, design review finding 6, already with the person. Not run on Ubuntu.
- `TZ`: the output of the zone run is the same byte for byte without `TZ`, with `TZ=Pacific/Apia` and with `TZ=:/nonexistent`. `jiff` reads `TZ` only in `TimeZone::system()`, which the crate never calls.
- `TZDIR`: it chooses the database (shown with two folders that each hold one zone under a name of its own). A folder without a zone falls through to the system folders. A folder with part of a database makes every other zone `Unknown`. This is what Z6 says, and it is acceptable: the variable belongs to the environment of the daemon, which the administrator sets, and a workflow cannot reach it, because a step gets a built environment and the daemon's own is never changed by a workflow. For the task that builds `pero install`: the service should not inherit a stray `TZDIR`.

No finding beyond finding 4.

### 6. `validate` and the changed sentences of 101

- X1, X2, V1, V3: a probe that switches `TZDIR` after the calls shows that `check_bytes` does not touch the database for a workflow without `schedule`, with a schedule without a zone, with the zone `UTC`, with a broken expression and no zone, and with `UTC` and `enabled: false`. It does for a named zone and for `utc` in lower case, as Z2 and Z4 say.
- X3, V2, V5, V6: `judge_schedule` (`validate.rs:188`) judges the expression always and the zone when it is written, each on its own, and never reads `enabled`.
- X4, V4: it is called at `validate.rs:45`, after the loop over the parameters and before the default timeout, `InvalidCron` first. Moved before the parameters or after the timeout, one unit test and two frozen tests fail (faults V4, V5).
- X5, V7, V8: `fault.rs` has the two variants between `DefaultNotAChoice` and `ZeroDefaultTimeout`, with the texts of M1, with arms in `step()` that give `None`, and with a field `error` that is no source.
- X6, X7, M3: the longest text of `InvalidCron` is 28 + 320 = 348 characters and of `InvalidTimeZone` 32 + 168 = 200.
- X10: `a_schedule_gives_no_fault_yet` is gone and four unit tests take its place.
- `check.rs` is not in the diff: `check_bytes` is still the whole of layer 1 (R1). No signature of 101 changed. The frozen `workflow_validate` passes with its 161 tests, also with a `TZDIR` that holds one zone.
- Other crates: only `pero_workflow::parse` is called outside the crate (`crates/pero-api/src/stub.rs:358`, `crates/pero/src/backend.rs:209`). Nothing outside calls `validate`, `check_bytes` or a timetable, and no code outside the crate and its tests names `ValidationError`. The stub of 154 maps no fault, so there is nothing to hold against the contract of 016 yet. The task that first calls `check_bytes` will do that.

No finding.

### 7. The eight gaps, A17 and A18

For each gap the statement the developer names decides it, the unit test asks the right value, and the test fails for the fault. My seeded faults here are my own wording, not the developer's.

| Gap | Statement | Unit test that fails for the fault | Frozen tests with the fault |
| --- | --- | --- | --- |
| C10 with a restricted day field | C10: the hour set alone | `round_the_clock_is_judged_by_the_hour_field_alone`, `a_restricted_day_field_does_not_change_the_kind_of_a_schedule` | pass |
| V6 for `timezone` with `enabled: false` | V6 | `the_zone_of_a_schedule_that_is_off_is_judged` | pass |
| C5, a number that wraps at 256 | C5 | `a_number_does_not_wrap` | pass |
| E2, leading zeros of `value` | E2 | `the_value_of_an_out_of_range_number_keeps_its_leading_zeros` | case 3 fails for my form of the fault |
| C1, a carriage return | C1 | `a_carriage_return_is_part_of_a_field` | pass |
| F7, round the clock with seconds in the offset | F3, F7 | `round_the_clock_fires_on_the_local_minute_where_the_offset_has_seconds` | pass |
| E1, `70-x` | E1, step 2.1 before 2.2 | `the_form_of_an_entry_is_judged_before_its_numbers` | pass |
| C5, a step equal to the distance | C5 | `a_step_equal_to_the_distance_names_both_ends` | pass |

- **A17** (a zone file that cannot be read gives `Unknown`): sound. Z7 knows two answers, and on a system with a database every lookup that finds no zone with a name is `Unknown`. No contradiction.
- **A18** (a gap without a change after it gives `None`; the walk has no cap): sound. The walk at `timetable.rs:156-160` starts before the gap, and the change that makes the gap is the first one it meets that satisfies the test, in every zone of the database (0 differences in the sweep, at every gap from 1972 to 2037). Without a match it ends with the iterator of `jiff`, which is finite. No contradiction, nothing for the person.

### 8. Cost

Release build; reported, not asserted.

| Call | Time |
| --- | --- |
| A usual call of any of the three functions | 0.1 to 1.2 µs |
| `0 0 29 2 *` across eight years, UTC and `Europe/Kyiv` | 11 to 13 µs |
| `* * 29 2 *` in `Europe/Kyiv` across eight years (16 changes) | 107 µs, the worst single call 174 µs |
| `* 0-22 * * *` inside the three repeated hours of `Antarctica/Casey` | 7 to 9 µs |
| 2,160,000 random calls in 44 zones over the whole range | mean 3.0 µs, the slowest 276 µs |
| `check_bytes`, a usual schedule | 12 µs; the first call of a process 548 µs, which reads the folder |
| `check_bytes`, an expression of 240 KB | 0.97 ms |
| `check_bytes`, a zone name of 200 KB | 0.24 ms |
| 2,000 different unknown names | 0.4 ms in all: a miss does not walk the folder again |

The code has four loops and one `find` (`timetable.rs:156-160`, `:167-175`, `:183-188`, `:197-210`, `:216-232`). Each turn is one search in the calendar, over a named time of a repeated stretch or over a change of offset, as B2 says. None steps through minutes, hours or days. `validate` searches no calendar at all: it reads the expression, which is linear in its length, and looks the zone up. A schedule cannot make it slow.

### 9. The unit tests

45 faults of my own, one at a time, 17 in `cron.rs`, 14 in `timetable.rs`, 5 in `zone.rs`, 9 in `validate.rs`. After each the file was put back with `git checkout -- <file>` and `git status --porcelain` was empty before the next.

| Caught by | Count | Which |
| --- | --- | --- |
| Unit tests and frozen tests | 25 | |
| Unit tests only | 10 | the eight gaps but E2, the canonical text with `7` for Sunday (case 198), `NoDatabase` never returned (case 199), the cut of 101 (case 197) |
| Frozen tests only | 7 | `*/s` judged against max and not max − min; equality that ignores the day of week; an empty entry of a list passed over; `next_after` in the second pass of a repeated stretch; the end of the range no fire time; `Etc/Unknown` accepted; `name()` as given |
| Nobody | 3 | findings 1, 2 and 4 |

- The five cases of kind U each fail for a fault they are for: 196 (the schedule not judged, the two faults in the wrong order, one hiding the other), 197 (the cut of 101), 198 (the canonical text), 199 (`NoDatabase`), 200 (eight faults of the fire times).
- The branch has 24 new unit tests and drops one, which gives the 23 of the report. Each of the 24 fails for at least one seeded fault. One of them does not fail for the fault it is named for: finding 1.
- No unit test waits for time, uses the network or writes a file. None ran without end under a seeded fault.

### 10. Code rules

- No `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, print, `unsafe`, clock read or sleep in the new code outside tests; the lints of the workspace pass, also for the Linux target.
- No indexing and no slicing outside tests: `get`, `get_mut`, iterators and `split`. The arithmetic is bounded where it stands: `max - min` of constants, `end - start` after the test `start > end`, `value * 10 + digit` with a value of at most 1,000, shifts by less than 64, `checked_add` and `checked_sub` on moments.
- Errors: `CronError`, `ZoneError` and `ScheduleError` are typed, hold the failing text in full, start in lower case and end without a full stop. They have no source, as D16 and V8 decide: the text of the library is dropped on purpose (M2).
- The public interface is that of section 4, name for name. `CronExpr::calendar` and `Zone::rules` are `pub(crate)`. No public signature holds a type of `jiff` or of `croner`.
- `CronExpr` takes 408 bytes, `Zone` 32 and `Timetable` 440 (B4: “about half a kilobyte”). The four types are `Send`, `Sync` and `'static`, and so are the three errors (G6).
- Scope: the crate, its manifest, `Cargo.lock`, the task folder, the 102 section of `docs/open-questions.md`, the two pointer hunks in `tasks/101-workflow-validate/` and two empty lines before other headings of `docs/open-questions.md`. Design review 1, section 5 ruled that these hunks stay. Nothing else.

No finding.

## The cases of kind R

| Case | Answer |
| --- | --- |
| 207 | Holds. No `TimeZone::system`, `Zoned::now`, `Timestamp::now`, `std::env`, `SystemTime` or `Instant` in `cron.rs`, `zone.rs` or `timetable.rs`. The database is reached only at `zone.rs:62` |
| 208 | Holds. The loops are those of point 8 |
| 209 | Holds. Point 2 |
| 210 | Holds. Every `CronError` and `ZoneError` is made from the text of the file; `Err(_)` at `cron.rs:258` and `.ok()` at `timetable.rs:128` and `:136` drop what the library says |
| 211 | Holds. `quoted` is the one function at `error.rs:205`, used and not copied. The field `error` has no `#[source]` and no `#[from]`. `step()` has an arm for both variants and no `_` arm |
| 212 | Holds. The crate text describes the check of `schedule`, the fire times and the interval; the exports are those of section 4; the link is written `validate()` |
| 213 | Holds. The frozen tests read no time, no zone of the machine and no variable, set none, use no type of `jiff` or `croner`, write no struct literal of the contract types, skip nothing and return early nowhere. A missing zone fails with the zone and `tzdata` in the text (78 of 78 with the one-zone folder) |

## Not checked

- Nothing ran on Linux. `clippy` for `x86_64-unknown-linux-gnu` only checks types. The crate has no code that differs by system; what differs is the folder of the database.
- The database of Ubuntu: `localtime`, `posixrules`, the release of `tzdata` on the CI image and whether it has the nine zones of section 7. The first run of `check (ubuntu-latest)` will show it. A failure there would name the zone and `tzdata`, but for finding 3.
- A machine without any time zone database: case 199 and reading only.
- Cases of kind C and I (201 to 206, 214) are the integration tester's. I ran 201 (with `Pacific/Apia` only), 202, 203, 204 and 206 in passing, and they hold.

## For the main session

- The task message expects the run with `TZDIR` at an empty folder to fail with texts that name the zone and `tzdata`. It passes, 195 of 195, and that is what the specification says: Z6 (“when that variable is not set or its folder holds no zone, in `/usr/share/zoneinfo`”) and test case 202 (“Every test passes: the library falls back to the folder of the system”). The failing mode exists and reads as wanted: with a folder that holds one zone, 78 tests fail and each text names its zone and `tzdata`.
- `scripts/check.sh` prints 57 result lines, not the 54 of the report. The sum is the reported 2,460.
- Finding 5 changes a number that the tasks 210 and 220 may plan with.

## For the person

Nothing new. A5, A8 and A14 are already marked for the person by the designer and the design reviewer; finding 5 adds measured bytes to A14.

## Left under `target/`

Everything of this review is under `target/cr1-102/` in the worktree (862 MB), which git ignores: the scripts (`bin/`), the harness and the size probe (`harness/`, `sizeprobe/`), the zone tables (`ref/`), the outputs (`out/`, `check-1.txt`), copies of binaries (`sizebin/`), four small `TZDIR` folders (`tzdir-empty`, `tzdir-one`, `tzdir-a`, `tzdir-b`) and four build folders (`tgt`, `tgt-fault`, `tgt-size-branch`, `tgt-size-main`). My runs also rebuilt `target/debug`, `target/release` and `target/x86_64-unknown-linux-gnu`. Nothing was deleted, nothing was written to the source tree, to the system temp directory or to a session scratchpad. `cargo clean` or the removal of the worktree takes all of it.

No process is left: `pgrep -fl 'workflow_cron|/out/pero_workflow-|cr1-102'` finds nothing. No run hit its time limit.
