# 102-workflow-cron: the cron expression, the time zone, fire times and intervals

Design pass 1, iteration 1.

## 1. Scope

The board line: part “Workflow”, crate `crates/pero-workflow/`. “Cron expression and time zone: validation, fire times and intervals, the summer and winter time rules.” It depends on 101, which is merged. 210-scheduler-schedule waits for it, and the preflight tasks 220, 221 and 222 report its faults.

In scope:

1. The cron dialect of Pero: which texts are a cron expression, as a value `CronExpr`, with a typed error for every other text.
2. The time zone of a schedule: which names are accepted, as a value `Zone`, with a typed error.
3. Fire times: for an expression and a zone, the next fire time after a moment and the last fire time at or before a moment, with the rules for the change to and from summer time.
4. Intervals: the interval that a run covers, from the fire time before to the fire time itself.
5. The two faults of `schedule` in `validate` of 101, at the place that 101 kept for them, so that `check_bytes` stays the whole of layer 1.
6. Three entries of the backlog of 101 (section 12).

Out of scope, and whose it is:

- The scheduler: reading the clock, sleeping until a fire time, the last interval file, the most recent missed run at startup, the interval of a manual run as a command, pause, `enabled`, the space default for schedules and `on_overlap`. All of it is 210 and 211. This task gives them functions that take a moment and return moments.
- The variables `PERO_INTERVAL_START` and `PERO_INTERVAL_END` and the run context: 200.
- Catch-up, a run for a period and `run_after`: later waves. Nothing of them is built. The reader of 100 already refuses `catchup` and `max_catchup`, and this task does not touch the reader.
- The default time zone of a space: 131 reads and checks it (131, K2). This task takes it as a text.
- How a schedule fault travels through the API, `pero check`, `pero apply` and the reload gate: 220, 221 and 222. They get it as a finding of layer 1 from `check_bytes`, like every other fault of 101.
- Any change of `pero-contracts`. None is needed (D18).

### 1.1 Who judges what

| Question | Who answers |
| --- | --- |
| Is `schedule` a mapping with `cron` and nothing unknown? Does it hold `catchup` or `max_catchup`? | The reader of 100: such a file does not read |
| Is `schedule.cron` a cron expression of the dialect? | This task: `CronExpr::parse`, reported by `validate` |
| Does the zone that `schedule.timezone` names exist? | This task: `Zone::named`, reported by `validate` |
| Does the default zone of a space exist? | 131, when the configuration is loaded |
| Which zone has a workflow that names none? | 210 passes the zone of the space to `Timetable::of` (concept, “Time zones”: the default zone is set per space, and UTC applies if it is not set) |
| Is the schedule on: `enabled`, the pause, the space default? | 210 |
| When did the workflow last run, and which run was missed? | 210, with the last interval file |

## 2. Decisions

- D1. **The check lives in `validate`, built from three public parts.** `CronExpr::parse`, `Zone::named` and `Timetable` are public functions and types of `pero-workflow`; `validate` calls the first two and reports what they refuse. Reasons: the concept puts “a valid cron expression and time zone” into layer 1 (“Preflight check”), 101 made `check_bytes` the whole of layer 1 and kept a place for these faults (101, X1 and section 10), so 220, 221 and 222 need no second call and cannot forget one; 210 needs the same parsing to compute fire times, so the parts are public and the rule exists once.
- D2. **`validate` now reads the time zone database of the system**, when and only when `schedule.timezone` is present and is not `UTC`. This is the exception to 101, G1 and D18, that 101 design review 1, finding 5 asked for; section 5.10 gives the changed sentences. Reason: `CLAUDE.md`, “Time”, decides that zone rules come from the system’s zoneinfo database, so “does this zone exist” cannot be answered from the text alone. Everything else of this task reads nothing.
- D3. **The dialect is the five fields of POSIX `crontab` with numbers only**, parsed by Pero’s own parser: minute, hour, day of month, month, day of week; `*`, numbers, lists, ranges and steps. No seconds, no years, no nicknames (`@daily`), no names (`MON`, `JAN`), no `7` for Sunday, no `?`, `L`, `W`, `#`. Reasons: the concept shows one expression, `0 3 * * *`, and asks for nothing more; a small closed dialect is what a second implementation can match exactly; and a workflow that is valid today must stay valid when the library changes, so what `croner` accepts beyond the dialect (section 6.7) never reaches it. Assumption A1.
- D4. **An expression is its five sets of values.** Two texts that name the same sets are the same expression in every respect: `0 3 * * *`, `00 03 * * *` and `0 3 1-31 1-12 0-6` are equal. In particular the two rules that depend on “is this field restricted” (the day rule C8 and the class C10) look at the values and not at the spelling. Reason: a rule that depends on whether a person wrote `*` or `0-23` cannot be explained from the schedule it produces. Assumption A4.
- D5. **An expression that can never fire is a fault of the file**, not a schedule that silently does nothing: `0 0 30 2 *`. Reason: the concept wants layer 1 to catch what cannot work before it is deployed; it also makes every search for a fire time end with a result. Assumption A3.
- D6. **Zone names follow the rule of 131, K2**: `UTC`, which is never looked up, or a name that `jiff::tz::TimeZone::get` finds in the database of the system and that has a name. So IANA names in any case are accepted, and fixed offsets (`+02:00`), POSIX rule strings and unknown names are refused. Reason: the default zone of a space and the zone of a workflow are the same kind of value and must not have two rules (131, section 10, note for 102). Assumption A7.
- D7. **No bundled time zone database.** The features of `jiff` that carry a copy of the database inside the binary stay off; on a system without the database only `UTC` is known, and the error says so (`ZoneError::NoDatabase`). Reasons: `CLAUDE.md`, “Time” (“the zone rules of the system’s zoneinfo database”), and a second copy of the rules that ages with the binary would be a second truth. Assumption A9.
- D8. **Two kinds of schedule, one rule each.** A schedule whose hour field names all 24 hours runs *round the clock* and fires by elapsed time: at every moment whose local time is named. Every other schedule *names times of day*, and each named local time fires exactly once: at the first moment at which the clock of the zone shows that time or has passed it. Reasons: the concept, “Time zones”: “if the scheduled time does not exist, the run fires at the next valid moment, once”, “if the scheduled time occurs twice, the run fires only the first time”, “On a switch day the interval of a daily workflow lasts 23 or 25 hours”; and the task brief: an “every hour” or “every 15 minutes” schedule must fire by elapsed time, 23 or 25 times on a change day and never twice for one moment. The second rule applied to an hourly schedule would run two jobs at once after a gap and none for an hour in an overlap, so the two kinds are needed.
- D9. **The border between the two kinds is the hour field alone**: all 24 hours named, however written. `0 * * * *`, `*/15 * * * *` and `30 0-23 * * *` run round the clock; `0 3 * * *`, `0 */2 * * *`, `*/20 3 * * *` and `0 0-22 * * *` name times of day. Reason: it is the simplest test that puts “every hour or more often, all day” on one side. It follows the idea of the cron of Debian, whose manual says that jobs at a specific time or with a granularity above one hour are run right after a skipped hour and not run twice in a repeated one, while more frequent jobs are scheduled normally. Assumption A5, for the person.
- D10. **A named time in a gap fires at the first moment after the gap, whatever the date of that moment.** `0 12 30 * *` in `Pacific/Apia` fires on 2011-12-30 at 10:00 UTC, when the local clock jumps from the end of the 29th to the start of the 31st. Reason: the sentence of the concept has no exception for the date. Assumption A6.
- D11. **`croner` is used for the search in the calendar only; the zone arithmetic is Pero’s own, on `jiff`.** `croner` parses the canonical text that Pero writes from the five sets and finds the next and the previous named local date-time on `jiff::civil::DateTime`, which has no zone. Its own search on zoned date-times is not used. Reasons: that search differs from D8 and D10 in the cases of section 6.7, whichever of its three settings is chosen; and its code for gaps holds `unreachable!` and `debug_assert_eq!`, which a library crate of Pero must not be able to reach (`CLAUDE.md`, “Code rules”). This reads the decision “Cron expressions are parsed and evaluated by `croner` on top of `jiff`” (`CLAUDE.md`, “Time”) as: the library does the parsing of the text it is given and the evaluation of the calendar. Assumption A14, for the person.
- D12. **Fire times exist from `1970-01-01T00:00:00.000Z` to `4000-01-01T00:00:00.000Z`, both included.** The start is the first `Timestamp` there is. The end is far below the last year that `croner` searches (5000), so a search that starts inside the range always ends with a date and never with the library’s “search limit exceeded”. Assumption A12.
- D13. **Moments in, moments out, no clock.** Every function takes and returns `pero_contracts::Timestamp` or `Interval`, in UTC; none takes a clock, reads the system time, the zone of the machine or `TZ` (`CLAUDE.md`, “Clock”: “A function that only needs the current time takes a `Timestamp` argument and not a clock”).
- D14. **An interval is a function of the schedule and a moment**: from the fire time before to the last fire time at or before the moment. It is the same for a scheduled run, a manual run, a workflow that never ran and a schedule that was just changed. Reason: the concept, “Intervals”: “from the previous scheduled time to the current one”, and for a manual run “the same one the latest scheduled run had or would have had”. What 210 does with the last interval file is its decision. Assumption A13, for the person.
- D15. **Errors are Pero’s own, and no text of a library reaches a message.** `CronError` and `ZoneError` hold the offending text in full in their fields; their `Display` texts repeat it only through Q of 100 (the debug form, at most 64 characters), so a control character never reaches a log raw (101 design review 1, finding 9). The error texts of `jiff` and `croner` are dropped: the one of `jiff` repeats the name raw, a NUL or a line break included (measured).
- D16. **Two new variants of `ValidationError`, without a key**: `InvalidCron { error: CronError }` and `InvalidTimeZone { error: ZoneError }`, in this order, after the last fault of the parameters and before `ZeroDefaultTimeout` (101, X1). The field is named `error` and is no `#[source]`, so `source()` stays `None` for every `ValidationError` (101, G4): the message of the variant already holds the whole text of the cause.
- D17. **`schedule.cron` is judged whenever `schedule` is present, also with `enabled: false`; `schedule.timezone` only when it is written.** A file with a broken expression is a broken file even while its schedule is off. A workflow that names no zone has the zone of its space, which 131 has checked. Assumption A10.
- D18. **No change of the contracts.** `Schedule` keeps its two texts; `Timestamp` and `Interval` suffice. The end of the range is a function, `Timetable::end()`, because a constant of the type `Timestamp` cannot be built outside `pero-contracts`: `Timestamp::from_unix_millis` returns a `Result` whose error has a destructor, and the compiler refuses to drop it in a constant (E0493, tried). A constructor that returns an `Option` would allow the constant; it is a P3 note for the contracts owner (section 10) and not needed here.
- D19. **Dependencies**: `croner` and `jiff` from the workspace list, with the features that list already gives, and nothing else (section 8).
- D20. **Tests use moments of the past, written out.** Every expected fire time in a zone other than UTC lies before today, in a year whose rules are settled; moments of the future are used with `UTC` only. A test that needs a zone the machine lacks fails (section 7).
- D21. **The backlog of 101**: section 12.

## 3. The crate: files and ownership

The task owns `crates/pero-workflow/`. New modules, all private, with their public names exported from `lib.rs`:

- `cron.rs`: the dialect, `CronField`, `CronExpr`, `CronError`.
- `zone.rs`: `Zone`, `ZoneError`.
- `timetable.rs`: `Timetable`, `ScheduleError`, the fire times and the interval.

Changed files: `fault.rs` (two variants, their arms in `step()`), `validate.rs` (the two checks at the place the comment of 101 marks; the unit test `a_schedule_gives_no_fault_yet` is replaced), `lib.rs` (the exports and the crate text, which today says “Validation does not judge `schedule`”), `Cargo.toml` (two dependencies). `error.rs` is not changed: its `quoted` is Q and is used as it is, not copied. `read.rs` and `check.rs` are not changed.

Section 11 lists every file the task may touch.

## 4. Interface

All of it is exported from the root of `pero_workflow`.

```rust
use pero_contracts::workflow::Schedule;
use pero_contracts::{Interval, Timestamp};

/// One of the five fields of a cron expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CronField {
    Minute,
    Hour,
    DayOfMonth,
    Month,
    DayOfWeek,
}

impl CronField {
    /// The five fields in the order of an expression.
    pub const ALL: [CronField; 5] = [
        CronField::Minute,
        CronField::Hour,
        CronField::DayOfMonth,
        CronField::Month,
        CronField::DayOfWeek,
    ];
    /// `minute`, `hour`, `day of month`, `month` or `day of week`.
    pub const fn as_str(self) -> &'static str;
    /// The least value of the field: 0, 0, 1, 1, 0.
    pub const fn min(self) -> u8;
    /// The greatest value of the field: 59, 23, 31, 12, 6.
    pub const fn max(self) -> u8;
}

impl std::fmt::Display for CronField { /* as_str */ }

/// A cron expression of the dialect: five sets of values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronExpr { /* private */ }

impl CronExpr {
    /// Reads a text. The first fault in the order of E1 is the error.
    pub fn parse(text: &str) -> Result<CronExpr, CronError>;
    /// The values that the field names, ascending, without repeats.
    pub fn values(&self, field: CronField) -> Vec<u8>;
    /// Whether the hour field names all 24 hours (C10).
    pub fn is_round_the_clock(&self) -> bool;
}

/// Why a text is no cron expression of the dialect. `cron` is the whole text, as it was given.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CronError {
    /// The text has another number of fields than five.
    FieldCount { cron: String, found: usize },
    /// An entry of a field has no form of the dialect. `entry` is the entry as written.
    Entry { cron: String, field: CronField, entry: String },
    /// A number is outside the range of its field. `value` is the number as written.
    OutOfRange { cron: String, field: CronField, value: String },
    /// A range ends before it starts. `entry` is the entry as written.
    Backwards { cron: String, field: CronField, entry: String },
    /// A step is 0 or larger than the distance between the ends of its range.
    Step { cron: String, field: CronField, entry: String },
    /// The expression names no date that exists.
    NoDate { cron: String },
    /// The cron library refuses the expression. Never returned with the pinned library (C11).
    Unsupported { cron: String },
}

/// A time zone with its rules.
#[derive(Debug, Clone)]
pub struct Zone { /* private */ }

impl Zone {
    /// UTC. Reads nothing.
    pub fn utc() -> Zone;
    /// The zone with this name: `UTC`, or a zone of the time zone database of the system.
    pub fn named(name: &str) -> Result<Zone, ZoneError>;
    /// `UTC`, or the name as the database spells it.
    pub fn name(&self) -> &str;
}

/// Why a text names no time zone. `zone` is the whole text, as it was given.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ZoneError {
    /// The database of the system has no zone with this name.
    Unknown { zone: String },
    /// The system has no time zone database at all.
    NoDatabase { zone: String },
}

/// Why a `schedule` block gives no timetable.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScheduleError {
    #[error(transparent)]
    Cron(#[from] CronError),
    #[error(transparent)]
    Zone(#[from] ZoneError),
}

/// The fire times of one expression in one zone.
#[derive(Debug, Clone)]
pub struct Timetable { /* private */ }

impl Timetable {
    /// The last moment that can be a fire time: `4000-01-01T00:00:00.000Z`.
    pub fn end() -> Timestamp;
    pub fn new(cron: CronExpr, zone: Zone) -> Timetable;
    /// The timetable of a `schedule` block: its `cron`, in its `timezone` or, when it names
    /// none, in `default_zone`.
    pub fn of(schedule: &Schedule, default_zone: &str) -> Result<Timetable, ScheduleError>;
    pub fn cron(&self) -> &CronExpr;
    pub fn zone(&self) -> &Zone;
    /// The earliest fire time later than `after`.
    pub fn next_after(&self, after: Timestamp) -> Option<Timestamp>;
    /// The latest fire time that is not later than `at`.
    pub fn last_at_or_before(&self, at: Timestamp) -> Option<Timestamp>;
    /// The interval that ends at the latest fire time not later than `at` and starts at the
    /// fire time before that one.
    pub fn last_interval(&self, at: Timestamp) -> Option<Interval>;
}
```

`ValidationError` of 101 gains two variants; nothing else of 101 changes its signature:

```rust
pub enum ValidationError {
    // ... the variants of 101, unchanged ...
    /// `schedule.cron` is no cron expression of the dialect.
    #[error("schedule.cron is not valid: {error}")]
    InvalidCron { error: CronError },
    /// `schedule.timezone` names no time zone.
    #[error("schedule.timezone is not valid: {error}")]
    InvalidTimeZone { error: ZoneError },
}
```

The `Display` texts of `CronError` and `ZoneError` are in M1. No public signature holds a type of `jiff` or of `croner`.

## 5. Behaviour

### 5.1 General

- G1. `CronExpr::parse`, the methods of `CronExpr` and of `CronField`, `Zone::utc`, `Timetable::end`, `Timetable::new`, `Timetable::next_after`, `Timetable::last_at_or_before` and `Timetable::last_interval` are functions of their arguments alone: the same arguments give an equal result every time and on every machine. For the three functions of a timetable the rules of the zone are part of the arguments: they are inside the `Zone` (Z8).
- G2. `Zone::named` reads the time zone database of the system when its argument is not `UTC`, and so do `Timetable::of`, `validate` and `check_bytes` when the zone they look up is not `UTC` (T8, V3). No function of this task reads anything else, and none writes.
- G3. No function reads a clock, the time zone of the machine or the variable `TZ`, and none takes a clock. A moment is always an argument.
- G4. No function panics, whatever its arguments: a text with a NUL, with characters outside ASCII or of 262,144 bytes, a `Schedule` built by hand, any `Timestamp`.
- G5. No function prints or logs, and none calls itself, directly or through another.
- G6. `CronField` implements `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `std::hash::Hash` and `Display`. `CronExpr` implements `Debug`, `Clone`, `PartialEq` and `Eq`. `Zone` and `Timetable` implement `Debug` and `Clone`. The four are `Send`, `Sync` and `'static`. `CronError`, `ZoneError` and `ScheduleError` implement `std::error::Error`, `Debug`, `Clone`, `PartialEq`, `Eq`, `Send` and `Sync` and are `'static`; `std::error::Error::source` is `None` for every value of the three.

### 5.2 The dialect

- C1. **Fields.** The text is cut at spaces (U+0020) and tabs (U+0009). One or more of them in a row are one separator, and those at the start and at the end of the text are ignored. Every other character belongs to a field, also a line break and U+00A0. A cron expression has exactly five fields, in this order: minute, hour, day of month, month, day of week.
- C2. **The form of a field**, in the notation of RFC 5234:

  ```text
  field  = "*" / "*/" number / entry *( "," entry )
  entry  = number / number "-" number / number "-" number "/" number
  number = 1*DIGIT        ; the ASCII digits 0 to 9, any count of them
  ```

  So `*` and `*/n` are a whole field and never an entry of a list; a step needs a range or `*` in front of it; there is no sign, no blank inside a field and no empty entry.
- C3. **The ranges.**

  | Field | `CronField` | Least | Greatest | Meaning |
  | --- | --- | --- | --- | --- |
  | 1 | `Minute` | 0 | 59 | |
  | 2 | `Hour` | 0 | 23 | |
  | 3 | `DayOfMonth` | 1 | 31 | |
  | 4 | `Month` | 1 | 12 | 1 is January |
  | 5 | `DayOfWeek` | 0 | 6 | 0 is Sunday, 6 is Saturday |

- C4. **The values a field names.** With min and max the ends of the range of the field:
  - `*` names every value from min to max.
  - `*/s` names min, min + s, min + 2s and so on, up to max.
  - An entry `a` names a. An entry `a-b` names every value from a to b. An entry `a-b/s` names a, a + s, a + 2s and so on, up to b.
  - A list names what its entries name together. An entry may repeat or overlap another.
- C5. **What a field must keep.** Every a and b lies from min to max. In a range a is not greater than b; `5-5` is a range of one value. A step s is at least 1 and at most b − a, and for `*/s` at most max − min: so a step always names at least two values, and `*/60`, `0-10/11` and `5-5/1` are refused. A number may have leading zeros and is read as its value: `007` is 7. A number of any length is read without overflow: one that is too large for its place is out of range (for a or b) or too large a step.
- C6. **What is not in the dialect.** Each of these is refused, with the error of E1 that its form gives: a sixth or seventh field (seconds, a year); the nicknames `@yearly`, `@monthly`, `@weekly`, `@daily`, `@hourly`, `@reboot` and their kin; names of months and of days (`JAN`, `MON`); `7` for Sunday; `?`; `L`, `W` and `#`; a `+` in front of an entry; `H`; `*` or `*/n` inside a list; a single number with a step (`5/10`); a range that wraps (`22-2`); a variable in front (`TZ=UTC 0 3 * * *`).
- C7. **An expression is its five sets.** `CronExpr::parse` returns the same value for two texts that name the same values in every field: the values are equal (`==`), `values` is equal for every field, and every function of a `Timetable` gives equal results for them. `values(field)` is ascending and without repeats.
- C8. **The day rule.** A day field (day of month, day of week) is *open* when it names every value of its range, however it is written, and *restricted* otherwise. A date is named when its month is named and:
  - both day fields are open; or
  - only the day of month is restricted, and it names the day of the date; or
  - only the day of week is restricted, and it names the weekday of the date; or
  - both are restricted, and at least one of the two names the date.

  So `0 0 1 * 1` names the first of every month and every Monday, and `0 0 1-31 * 1` names the Mondays only.
- C9. **No date.** An expression is refused with `NoDate` when it names no date that exists in any year: its day of week is open, and no month that it names has a day that it names, February counted with 29 days. `0 0 30 2 *` and `0 0 31 4,6,9,11 *` are refused; `0 0 29 2 *`, `0 0 31 2,3 *` and `0 0 30 2 1` are accepted. Every accepted expression names a date at least once in eight years.
- C10. **Round the clock.** `is_round_the_clock()` is true exactly when the hour field names all 24 hours, however it is written. The minute and the day fields play no part.
- C11. **The library does not decide.** Whether a text is accepted is decided by C1 to C9 alone. `Unsupported` is returned only if the cron library refuses the canonical form of an expression that C1 to C9 accept; with `croner` 5.1.2 that happens for no text. The variant exists so that such a refusal by a later version is an error and never a panic.

### 5.3 The errors of an expression

- E1. `CronExpr::parse` returns the first fault in this order:
  1. The number of fields is not five: `FieldCount`, with `found` the number of fields. The empty text and a text of spaces have 0 fields.
  2. The fields from left to right, in each field the entries from left to right (the parts between commas; a field that is `*` alone has no fault), and for each entry:
     1. its form is none of C2: `Entry`, with the entry as written. This includes an entry that is `*` or `*/n` in a list, an empty entry, and a step that is not a number;
     2. a or b is outside the range of the field, a before b: `OutOfRange`, with the number as written;
     3. a is greater than b: `Backwards`, with the entry as written;
     4. the step breaks C5: `Step`, with the entry as written.
  3. `NoDate` (C9).
  4. `Unsupported` (C11).
- E2. `cron` of every variant is the text exactly as it was given, with its spaces. `entry` and `value` are the characters of the entry or of the number exactly as written, so `value` keeps leading zeros.
- E3. The `Display` texts are those of M1.

### 5.4 Zones

- Z1. `Zone::utc()` is UTC: its offset is zero at every moment. Its `name()` is `UTC`.
- Z2. `Zone::named("UTC")`, the three characters exactly, is `Zone::utc()` and reads nothing.
- Z3. Every other text is looked up with `jiff::tz::TimeZone::get`, in the time zone database of the system (Z6). The text names a zone when the lookup finds one and the zone it finds has a name (`iana_name()` is `Some`). This is the rule of 131, K2.
- Z4. The lookup does not look at upper and lower case of ASCII letters and takes the text as it is otherwise: no space is trimmed, and nothing but a name of the database is understood. So a fixed offset (`+02:00`, `UTC+2`), a rule string of POSIX (`EST5EDT,M3.2.0,M11.1.0`), a path, a name with a space or a control character and `Etc/Unknown` name no zone (section 6.3). `utc` in any case is found and is UTC.
- Z5. `name()` of a zone that was looked up is the name as the database spells it: `Zone::named("europe/kyiv")` has the name `Europe/Kyiv`.
- Z6. **Where the database is.** `jiff` looks for it once in a process: in the folder that the variable `TZDIR` names, and, when that variable is not set or its folder holds no zone, in `/usr/share/zoneinfo`, `/usr/share/lib/zoneinfo` and `/etc/zoneinfo`, the first that holds one. (Where none does, it also tries the one-file database of Android, through `ANDROID_ROOT` and `ANDROID_DATA`; no system that Pero supports has it.) It keeps what it read and looks again at a zone file when the zone is asked for and five minutes have passed since it last looked; that timer is the library’s own and decides only how soon a changed file is seen.
- Z7. **Errors.** When the system has a database and the text names no zone in it: `ZoneError::Unknown`. When the system has no database at all (`jiff::tz::db().is_definitively_empty()`): `ZoneError::NoDatabase`, for every text but `UTC`. `zone` is the text exactly as given. No copy of the database is inside the binary (D7).
- Z8. **A `Zone` keeps its rules.** The rules are read when the zone is made and never change in that value, whatever happens to the database later. Two calls of `Zone::named` with one name can give different rules when the database changed between them.
- Z9. **What the folder holds is what is accepted.** Besides the IANA names a system folder usually holds old names and links (`Europe/Kiev`, `US/Eastern`, `EST`, `EST5EDT`, `Etc/GMT-2`), and they are accepted where the system has them. The tests of this task use only the names of section 6.3.

### 5.5 Fire times

A timetable is an expression and a zone. These statements define its fire times; the functions of section 5.6 only look them up.

- F1. **Local date-time.** L(t) is the date and the time of day that a clock in the zone shows at the moment t, by the rules of the zone. At a moment at which the offset of the zone changes, L(t) is already the new local time.
- F2. **Named.** The expression names a local date-time X when the second of X is 0, the minute of X is in the minute set, its hour in the hour set, and its date is named (C8).
- F3. **A schedule round the clock** (C10). A moment t is a fire time exactly when L(t) is named. So:
  - a named local time that a change to summer time skips has no fire time;
  - a named local time that happens twice, at a change to winter time, has two fire times, one in each pass;
  - the fire times follow the elapsed time. Where the clock changes by one hour, `0 * * * *` fires every 60 minutes, 23 times on the local day that loses the hour and 25 times on the one that gains it, and `*/15 * * * *` fires every 15 minutes, 92 and 100 times. `Australia/Lord_Howe`, where the clock changes by 30 minutes, shows the other case (LHI-3 to LHI-8).
- F4. **A schedule of times of day** (every other expression). Each named local date-time X has one moment M(X): the earliest moment t with L(t) at or after X, which is the first moment at which the clock of the zone shows X or has passed it. A moment is a fire time exactly when it is M(X) of a named X.
- F5. What F4 gives:
  - X happens exactly once: M(X) is that moment.
  - X happens twice: M(X) is the first of the two moments, and the second has no fire time for X (concept: “the run fires only the first time”).
  - X does not exist: M(X) is the first moment after the gap (concept: “the run fires at the next valid moment, once”). That moment is a fire time whatever its own local time and date are, also when the expression does not name them (D10).
  - Several named X in one gap have the same moment and give one fire time, not several.
  - A later X never has an earlier moment, so the fire times come in the order of the named times.
- F6. **No moment is a fire time twice.** The fire times of a timetable are a set of moments: a function of section 5.6 never returns the same moment for two runs.
- F7. **Whole seconds.** Every fire time is a whole second: its milliseconds are 000. In a zone whose offset is a whole number of minutes it is a whole minute; `Africa/Monrovia` before 1972, 44 minutes and 30 seconds behind UTC, shows the other case (MON-1).
- F8. **The range.** Only a moment from `Timestamp::UNIX_EPOCH` to `Timetable::end()`, both included, is a fire time. A named local time whose moment by F3 or F4 lies outside has no fire time.
- F9. **UTC.** In `UTC`, and in every zone during a stretch without a change of offset, both kinds of schedule say the same: a moment is a fire time exactly when its local date-time is named.
- F10. **The day of a change, for a daily schedule.** A schedule that names one time of day has one fire time on every local day, also on the day of a change, so the distance between two fire times is 23, 24 or 25 hours where the change is one hour (concept: “On a switch day the interval of a daily workflow lasts 23 or 25 hours”).

### 5.6 The functions of a timetable

- T1. `next_after(after)` is the earliest fire time that is later than `after`, and `None` when there is none. It is never `after` itself.
- T2. `last_at_or_before(at)` is the latest fire time that is not later than `at`, and `None` when there is none.
- T3. `last_interval(at)`: let P be `last_at_or_before(at)` and S the latest fire time that is earlier than P. When both exist the result is the interval with `start()` S and `end()` P, and otherwise `None`. The interval is never empty.
- T4. What T1 to T3 give together, for two fire times f and g with no fire time between them and every moment t from f up to, but not including, g:
  - `next_after(t)` is g, `last_at_or_before(t)` is f, and `last_at_or_before(g)` is g;
  - `last_interval(t)` is `last_interval(f)`, and `last_interval(g)` starts at f and ends at g;
  - so the intervals of the fire times lie end to start: none overlaps another and no moment between two fire times is left out.
- T5. **Milliseconds.** An argument may have milliseconds; a result never has. For a fire time f: `next_after(f − 1 ms)` is f, `next_after(f)` is not f, `last_at_or_before(f + 999 ms)` is f and `last_at_or_before(f − 1 ms)` is the fire time before f.
- T6. **`None`.** `next_after` is `None` exactly when no fire time lies after `after` up to `Timetable::end()`; for an `after` at or after `Timetable::end()` it is always `None`. `last_at_or_before(at)` for an `at` after `Timetable::end()` is `last_at_or_before(Timetable::end())`, and it is `None` exactly when `at` is earlier than the first fire time, which lies in the first years after 1970. Every accepted expression names a date at least once in eight years (C9), so, with the time zone database as it is today, `next_after` is `Some` for every moment before the year 3990, and `last_at_or_before` and `last_interval` are `Some` for every moment from the year 1990 on.
- T7. `Timetable::new(cron, zone)` keeps both: `cron()` is equal to the expression and `zone().name()` to the name of the zone.
- T8. `Timetable::of(schedule, default_zone)`: the expression is `CronExpr::parse(&schedule.cron)`, and a fault of it is returned as `ScheduleError::Cron`. Then the zone is `Zone::named` of `schedule.timezone` when that is present and of `default_zone` otherwise, and a fault of it is returned as `ScheduleError::Zone`. `schedule.enabled` plays no part.
- T9. `Timetable::end()` is `4000-01-01T00:00:00.000Z`. It is itself a fire time of an expression that names midnight of 1 January, in UTC.

### 5.7 Bounds

- B1. `CronExpr::parse` takes time in proportion to the length of the text and no stack in proportion to it.
- B2. One call of `next_after` or of `last_at_or_before` makes a bounded number of searches in the calendar and steps through no minutes, hours or days in a loop of its own. For a schedule of times of day it is one search, and one more for each named local time inside a repeated stretch of local time around the argument: at most 60 for each repeated hour. For a schedule round the clock it is one search for each change of offset between the argument and the result, and one more: at most 17 in the eight years between two 29 Februaries, in a zone with two changes a year.
- B3. `last_interval` is two calls of the kind of `last_at_or_before`.
- B4. Measured by the prototype, in a release build on the design machine, not a limit of a test: a usual call 0.2 to 1.2 µs; `0 0 29 2 *` across eight years 14 µs; `* * 29 2 *` in `Europe/Kyiv` across eight years 105 µs; `* 1 * * *` in the second pass of an overlap 5 µs. A `Timetable` takes about half a kilobyte, and the rules of a zone are shared by every `Zone` of that name.

### 5.8 The faults of `schedule` in `validate`

- V1. A workflow without `schedule` has no fault of this task, and `validate` reads no time zone database for it.
- V2. When `schedule` is present and `CronExpr::parse(&schedule.cron)` is `Err(error)`, `validate` reports `ValidationError::InvalidCron { error }`.
- V3. When `schedule.timezone` is present and `Zone::named` of it is `Err(error)`, `validate` reports `ValidationError::InvalidTimeZone { error }`. When `schedule.timezone` is absent, nothing is looked up and nothing is reported: the zone of the space is not known to layer 1.
- V4. **Order.** In the order of 101, O1 the two stand after the last fault of the parameters and before `ZeroDefaultTimeout`, `InvalidCron` first. They are faults about no single command: `step()` is `None`, and `message()` is the `Display` text. They count toward the cut of 101, O3 and O4 like every other fault.
- V5. The two are independent: a fault of the expression does not hide a fault of the zone, and none of them hides or changes another fault of 101.
- V6. `schedule.enabled` plays no part: the two are reported also for `enabled: false`.
- V7. `check_bytes` returns them as it returns every fault of `validate` (101, F1 to F3): in `FileError::Invalid`, and as findings of the layer `file` without a step, whose message is the `Display` text.
- V8. `std::error::Error::source` is `None` for both, as for every `ValidationError` (101, G4).

### 5.9 Messages

- M1. The `Display` texts. Q(v) is the function of 100, M3, as 101 uses it: the text in double quotes in the debug form of Rust, cut to at most 64 characters between the quotes, with `...` after the closing quote when it was cut. `{field}` is `CronField::as_str`. R(field) is `0 to 59`, `0 to 23`, `1 to 31`, `1 to 12` or `0 to 6 (0 is Sunday)`.

  | Value | `Display` text |
  | --- | --- |
  | `CronError::FieldCount` | `the cron expression ` + Q(`cron`) + ` must have 5 fields (minute, hour, day of month, month, day of week) and has {found}` |
  | `CronError::Entry` | `the cron expression ` + Q(`cron`) + ` has ` + Q(`entry`) + ` in the {field} field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
  | `CronError::OutOfRange` | `the cron expression ` + Q(`cron`) + ` has ` + Q(`value`) + ` in the {field} field, which takes ` + R(field) |
  | `CronError::Backwards` | `the cron expression ` + Q(`cron`) + ` has the range ` + Q(`entry`) + ` in the {field} field, which ends before it starts` |
  | `CronError::Step` | `the cron expression ` + Q(`cron`) + ` has ` + Q(`entry`) + ` in the {field} field, whose step is 0 or larger than the distance between the ends of its range` |
  | `CronError::NoDate` | `the cron expression ` + Q(`cron`) + ` names no date that exists, so it would never run` |
  | `CronError::Unsupported` | `the cron expression ` + Q(`cron`) + ` cannot be scheduled: the cron library refuses it` |
  | `ZoneError::Unknown` | `the time zone ` + Q(`zone`) + ` is not in the time zone database of the system` |
  | `ZoneError::NoDatabase` | `the time zone ` + Q(`zone`) + ` cannot be looked up, because the system has no time zone database: only UTC is known` |
  | `ScheduleError::Cron(e)`, `ScheduleError::Zone(e)` | the `Display` text of e |
  | `ValidationError::InvalidCron` | `schedule.cron is not valid: ` + the `Display` text of `error` |
  | `ValidationError::InvalidTimeZone` | `schedule.timezone is not valid: ` + the `Display` text of `error` |

- M2. A message repeats a text of the file only through Q. No text that `jiff` or `croner` wrote is part of a message.
- M3. No `Display` text of a `CronError` has more than 320 characters, none of a `ZoneError` more than 168, none of `InvalidCron` more than 348 and none of `InvalidTimeZone` more than 200, for every value of the types, also one built by hand. So 101, M4 holds: at most 400.
- M4. No `Display` text holds a line break, another control character, U+2028 or U+2029. Every one starts with a lower-case letter and does not end with a full stop (101, M5 and M6).

### 5.10 The statements of 101 that change

A change of an approved statement of 101 is approved with this specification. No signature of 101 changes, no variant, no message, no key and no order of its own faults, and no file under `tests/acceptance/tests/workflow_validate/` (checked: no file there whose faults are compared holds a `schedule` block, and its one `match` on `ValidationError` has a `_` arm).

- X1. 101, G1 reads: “`validate` and `check_bytes` are functions of their argument and of the time zone database of the system, which they read only for a workflow whose `schedule.timezone` is present and is not `UTC`. The same argument gives an equal result every time while that database holds the same zones.”
- X2. 101, D18 reads: “`validate` and `check_bytes` read no clock, and they print and log nothing. The one thing they read is the time zone database of the system, for the lookup of `schedule.timezone`; the library finds it through the variable `TZDIR` or in the standard folders (102, Z6).”
- X3. 101, G5: the rules that `validate` reports are those of 101, sections 5.2 to 5.6, and of section 5.8 of this specification. Its last clause, “and neither does `schedule` until 102”, is replaced by: “`schedule.enabled` plays no part; `schedule.cron` and `schedule.timezone` are judged by 102, V1 to V6.”
- X4. 101, O1: “the place of 102 (section 5.12)” is replaced by “`InvalidCron`, then `InvalidTimeZone` (102, V4)”.
- X5. 101, M1 gains the two rows of M1 for `InvalidCron` and `InvalidTimeZone`, both with the key “none”.
- X6. 101, M3 gains: “and, through Q, at most 64 characters each of `schedule.cron`, of one entry or one number of it and of `schedule.timezone`”.
- X7. 101, M4: the number 346 is corrected to 349 (101 design review 1, finding 2, and code review 1, finding 4: a `Cycle` of more than three steps with ids of 64 characters has 349 characters). It stays the longest text that `validate` makes: the longest of this task has 348 (M3).
- X8. 101, section 5.11 gains W8: “For a workflow with a `schedule`, `CronExpr::parse(&schedule.cron)` is `Ok`. When `schedule.timezone` is present, `Zone::named` of it was `Ok` on the machine and at the moment of the check; it can fail on another machine or after a change of the time zone database (102, R2).”
- X9. 101, X1 and X2 are fulfilled by V4 and M1 to M4. 101, X3 ends: its first sentence, “Until 102 is merged, `validate` gives no fault for any `schedule`”, holds no longer; its second, that no frozen file of 101 changes, holds.
- X10. 101, section 7, last bullet: “and that `schedule` gives no fault yet” is dropped, with the unit test `a_schedule_gives_no_fault_yet`; the unit cases of this task take its place. Case 163 of the test cases of 101 is replaced by the cases of section “Validation” of the test cases of this task.
- X11. Everything else of 101 holds as it is and covers the two new faults: G2 (no panic), G3, G4, O2 to O4, M2, M5, M6 and F1 to F3.

### 5.11 What other tasks may rely on

- R1. (210, 220, 221, 222) Layer 1 is still one call, `check_bytes`. A fault of the expression or of the zone is a finding of the layer `file` without a step. Nothing else has to be called to judge a `schedule`.
- R2. (210) For a workflow that the daemon accepted, `Timetable::of(&schedule, zone_of_the_space)` cannot fail with `ScheduleError::Cron`: the expression was judged by a function of the text alone (W8). It can fail with `ScheduleError::Zone`: the accepted copy was judged on another machine or before the database changed, or the workflow names no zone and the zone of the space is unknown to this machine. 210 then has no timetable for that workflow: it reports the fault and schedules nothing for it; it never falls back to UTC, which would fire at other moments, and never panics.
- R3. (210) The run that fires at a fire time f covers `last_interval(f)`: it starts at the fire time before f and ends at f (T3, T4). The interval of a manual run at the moment `now` is `last_interval(now)`: “the last completed interval, the same one the latest scheduled run had or would have had” (concept, “Intervals”).
- R4. (210) The most recent scheduled moment at startup is `last_at_or_before(now)`, and the moment to sleep until is `next_after(now)`. Both are whole seconds (F7).
- R5. (210) All three functions take the moment as an argument, so 210 reads its clock once and passes the same moment to each call it makes for one decision.
- R6. (210) `None` of `next_after` means that the range has ended, in the year 3990 at the earliest (T6): no further run. `None` of `last_at_or_before` and of `last_interval` cannot occur for a moment from the year 1990 on.
- R7. (210) The intervals of consecutive fire times lie end to start (T4), in UTC, and are 23, 24 or 25 hours long for a daily schedule around a change of one hour (F10). An interval is at least one minute long in a zone with offsets of whole minutes.
- R8. (210) A `Zone` keeps the rules it was made with (Z8). To follow an update of the time zone database without a restart, 210 builds its timetables again, for example at each reload and periodic check; `Zone::named` sees a changed zone file once five minutes have passed since the library last looked at it (Z6).
- R9. (210) A `Timetable` is small (B4) and is all that 210 needs to keep of a workflow to schedule it; it need not keep the `Workflow` value (101 design review 1, finding 4).
- R10. (220, 221, 222) The zone of a workflow is judged against the database of the machine that runs the check, which is the machine of the daemon for `pero check`, `pero apply` and the reload gate. A workflow is therefore never accepted by a daemon that cannot schedule it at that moment.
- R11. (222) The gate judges changed files. An accepted workflow whose zone disappears later from the database keeps its accepted version; it is 210 that meets the fault (R2).
- R12. (every task that prints) `CronError`, `ZoneError` and the two new faults hold the texts of the file in full in their fields; only their `Display` texts are bounded and free of control characters (M2 to M4). Whoever prints a field escapes it.

## 6. Examples

Every table of this section came out of a run of the design prototype (`notes.md`), was not typed by hand, and is part of the specification: a row is a statement. The fire times were computed twice, by the construction of section 9 and by a brute force walk over every minute of UTC that uses nothing but the local time of each minute, and the two agreed for every row.

### 6.1 Texts that are expressions

Texts are written as Rust string literals. “all” stands for every value of the range of the field.

| Text | Minute | Hour | Day of month | Month | Day of week | Round the clock |
| --- | --- | --- | --- | --- | --- | --- |
| `"0 3 * * *"` | 0 | 3 | all | all | all | no |
| `"*/15 * * * *"` | 0, 15, 30, 45 | all | all | all | all | yes |
| `"0 9-17 * * 1-5"` | 0 | 9, 10, 11, 12, 13, 14, 15, 16, 17 | all | all | 1, 2, 3, 4, 5 | no |
| `"0,30 8-18/2 1,15 1-6 0"` | 0, 30 | 8, 10, 12, 14, 16, 18 | 1, 15 | 1, 2, 3, 4, 5, 6 | 0 | no |
| `"00 03 * * *"` | 0 | 3 | all | all | all | no |
| `"007 3 * * *"` | 7 | 3 | all | all | all | no |
| `"  0   3 *\t* *  "` | 0 | 3 | all | all | all | no |
| `"30 2 29 2 *"` | 30 | 2 | 29 | 2 | all | no |
| `"59 23 31 12 6"` | 59 | 23 | 31 | 12 | 6 | no |
| `"*/59 */23 */30 */11 */6"` | 0, 59 | 0, 23 | 1, 31 | 1, 12 | 0, 6 | no |
| `"0-59 0-23 1-31 1-12 0-6"` | all | all | all | all | all | yes |
| `"*/1 */1 */1 */1 */1"` | all | all | all | all | all | yes |
| `"5-5 * * * *"` | 5 | all | all | all | all | yes |
| `"5,5,5 * * * *"` | 5 | all | all | all | all | yes |
| `"50-59/3,0-9/3 * * * *"` | 0, 3, 6, 9, 50, 53, 56, 59 | all | all | all | all | yes |
| `"0 0-23/1 * * *"` | 0 | all | all | all | all | yes |
| `"0 0-22 * * *"` | 0 | 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22 | all | all | all | no |
| `"0 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23 * * *"` | 0 | all | all | all | all | yes |
| `"0 */2 * * *"` | 0 | 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22 | all | all | all | no |
| `"0 0 */10 * *"` | 0 | 0 | 1, 11, 21, 31 | all | all | no |
| `"0 0 1 */3 *"` | 0 | 0 | 1 | 1, 4, 7, 10 | all | no |
| `"0 0 * * */2"` | 0 | 0 | all | all | 0, 2, 4, 6 | no |
| `"0 0 1 * 1"` | 0 | 0 | 1 | all | 1 | no |
| `"0 0 1-31 * 1"` | 0 | 0 | all | all | 1 | no |
| `"0 0 1 * 0-6"` | 0 | 0 | 1 | all | all | no |
| `"0 0 29-31 2 *"` | 0 | 0 | 29, 30, 31 | 2 | all | no |
| `"0 0 30 2 1"` | 0 | 0 | 30 | 2 | 1 | no |
| `"0 0 31 2,3 *"` | 0 | 0 | 31 | 2, 3 | all | no |
| `"0 0 30 4,6,9,11 *"` | 0 | 0 | 30 | 4, 6, 9, 11 | all | no |

### 6.2 Texts that are refused

The error is the variant with the fields shown and `cron` equal to the text. The last eleven rows show the order of E1.

| Text | Variant and fields besides `cron` | `Display` |
| --- | --- | --- |
| `""` | `FieldCount { found: 0 }` | `the cron expression "" must have 5 fields (minute, hour, day of month, month, day of week) and has 0` |
| `"   "` | `FieldCount { found: 0 }` | `the cron expression "   " must have 5 fields (minute, hour, day of month, month, day of week) and has 0` |
| `"0 3 * *"` | `FieldCount { found: 4 }` | `the cron expression "0 3 * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 4` |
| `"0 0 3 * * *"` | `FieldCount { found: 6 }` | `the cron expression "0 0 3 * * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 6` |
| `"0 0 3 * * * 2027"` | `FieldCount { found: 7 }` | `the cron expression "0 0 3 * * * 2027" must have 5 fields (minute, hour, day of month, month, day of week) and has 7` |
| `"@daily"` | `FieldCount { found: 1 }` | `the cron expression "@daily" must have 5 fields (minute, hour, day of month, month, day of week) and has 1` |
| `"@hourly"` | `FieldCount { found: 1 }` | `the cron expression "@hourly" must have 5 fields (minute, hour, day of month, month, day of week) and has 1` |
| `"@reboot"` | `FieldCount { found: 1 }` | `the cron expression "@reboot" must have 5 fields (minute, hour, day of month, month, day of week) and has 1` |
| `"TZ=UTC 0 3 * * *"` | `FieldCount { found: 6 }` | `the cron expression "TZ=UTC 0 3 * * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 6` |
| `"0\u{a0}3 * * *"` | `FieldCount { found: 4 }` | `the cron expression "0\u{a0}3 * * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 4` |
| `"0 3 * * MON"` | `Entry { field: DayOfWeek, entry: "MON" }` | `the cron expression "0 3 * * MON" has "MON" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 * * mon-fri"` | `Entry { field: DayOfWeek, entry: "mon-fri" }` | `the cron expression "0 3 * * mon-fri" has "mon-fri" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 * JAN *"` | `Entry { field: Month, entry: "JAN" }` | `the cron expression "0 3 * JAN *" has "JAN" in the month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 ? * *"` | `Entry { field: DayOfMonth, entry: "?" }` | `the cron expression "0 3 ? * *" has "?" in the day of month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 * * ?"` | `Entry { field: DayOfWeek, entry: "?" }` | `the cron expression "0 3 * * ?" has "?" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 L * *"` | `Entry { field: DayOfMonth, entry: "L" }` | `the cron expression "0 3 L * *" has "L" in the day of month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 15W * *"` | `Entry { field: DayOfMonth, entry: "15W" }` | `the cron expression "0 3 15W * *" has "15W" in the day of month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 * * 1#2"` | `Entry { field: DayOfWeek, entry: "1#2" }` | `the cron expression "0 3 * * 1#2" has "1#2" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 * * 5L"` | `Entry { field: DayOfWeek, entry: "5L" }` | `the cron expression "0 3 * * 5L" has "5L" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 1 * +1"` | `Entry { field: DayOfWeek, entry: "+1" }` | `the cron expression "0 3 1 * +1" has "+1" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"H * * * *"` | `Entry { field: Minute, entry: "H" }` | `the cron expression "H * * * *" has "H" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"*,5 * * * *"` | `Entry { field: Minute, entry: "*" }` | `the cron expression "*,5 * * * *" has "*" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"5,* * * * *"` | `Entry { field: Minute, entry: "*" }` | `the cron expression "5,* * * * *" has "*" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"*/15,7 * * * *"` | `Entry { field: Minute, entry: "*/15" }` | `the cron expression "*/15,7 * * * *" has "*/15" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"5/10 * * * *"` | `Entry { field: Minute, entry: "5/10" }` | `the cron expression "5/10 * * * *" has "5/10" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"/10 * * * *"` | `Entry { field: Minute, entry: "/10" }` | `the cron expression "/10 * * * *" has "/10" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"*/ * * * *"` | `Entry { field: Minute, entry: "*/" }` | `the cron expression "*/ * * * *" has "*/" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"1-5/ * * * *"` | `Entry { field: Minute, entry: "1-5/" }` | `the cron expression "1-5/ * * * *" has "1-5/" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"*/x * * * *"` | `Entry { field: Minute, entry: "*/x" }` | `the cron expression "*/x * * * *" has "*/x" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"*/5/2 * * * *"` | `Entry { field: Minute, entry: "*/5/2" }` | `the cron expression "*/5/2 * * * *" has "*/5/2" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"** * * * *"` | `Entry { field: Minute, entry: "**" }` | `the cron expression "** * * * *" has "**" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"-1 * * * *"` | `Entry { field: Minute, entry: "-1" }` | `the cron expression "-1 * * * *" has "-1" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"1- * * * *"` | `Entry { field: Minute, entry: "1-" }` | `the cron expression "1- * * * *" has "1-" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"1-2-3 * * * *"` | `Entry { field: Minute, entry: "1-2-3" }` | `the cron expression "1-2-3 * * * *" has "1-2-3" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"1,,2 * * * *"` | `Entry { field: Minute, entry: "" }` | `the cron expression "1,,2 * * * *" has "" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"1, * * * *"` | `Entry { field: Minute, entry: "" }` | `the cron expression "1, * * * *" has "" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `",1 * * * *"` | `Entry { field: Minute, entry: "" }` | `the cron expression ",1 * * * *" has "" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"+5 * * * *"` | `Entry { field: Minute, entry: "+5" }` | `the cron expression "+5 * * * *" has "+5" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0x10 * * * *"` | `Entry { field: Minute, entry: "0x10" }` | `the cron expression "0x10 * * * *" has "0x10" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"1.5 * * * *"` | `Entry { field: Minute, entry: "1.5" }` | `the cron expression "1.5 * * * *" has "1.5" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"٣ * * * *"` | `Entry { field: Minute, entry: "٣" }` | `the cron expression "٣ * * * *" has "٣" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 * * *\n"` | `Entry { field: DayOfWeek, entry: "*\n" }` | `the cron expression "0 3 * * *\n" has "*\n" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"0 3 * * 7"` | `OutOfRange { field: DayOfWeek, value: "7" }` | `the cron expression "0 3 * * 7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)` |
| `"0 3 * * 1-7"` | `OutOfRange { field: DayOfWeek, value: "7" }` | `the cron expression "0 3 * * 1-7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)` |
| `"0 3 * * 0,7"` | `OutOfRange { field: DayOfWeek, value: "7" }` | `the cron expression "0 3 * * 0,7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)` |
| `"60 * * * *"` | `OutOfRange { field: Minute, value: "60" }` | `the cron expression "60 * * * *" has "60" in the minute field, which takes 0 to 59` |
| `"0 24 * * *"` | `OutOfRange { field: Hour, value: "24" }` | `the cron expression "0 24 * * *" has "24" in the hour field, which takes 0 to 23` |
| `"0 0 0 * *"` | `OutOfRange { field: DayOfMonth, value: "0" }` | `the cron expression "0 0 0 * *" has "0" in the day of month field, which takes 1 to 31` |
| `"0 0 32 * *"` | `OutOfRange { field: DayOfMonth, value: "32" }` | `the cron expression "0 0 32 * *" has "32" in the day of month field, which takes 1 to 31` |
| `"0 0 1 0 *"` | `OutOfRange { field: Month, value: "0" }` | `the cron expression "0 0 1 0 *" has "0" in the month field, which takes 1 to 12` |
| `"0 0 1 13 *"` | `OutOfRange { field: Month, value: "13" }` | `the cron expression "0 0 1 13 *" has "13" in the month field, which takes 1 to 12` |
| `"0 0 1 1 8"` | `OutOfRange { field: DayOfWeek, value: "8" }` | `the cron expression "0 0 1 1 8" has "8" in the day of week field, which takes 0 to 6 (0 is Sunday)` |
| `"99999999999999999999999 * * * *"` | `OutOfRange { field: Minute, value: "99999999999999999999999" }` | `the cron expression "99999999999999999999999 * * * *" has "99999999999999999999999" in the minute field, which takes 0 to 59` |
| `"30-10 * * * *"` | `Backwards { field: Minute, entry: "30-10" }` | `the cron expression "30-10 * * * *" has the range "30-10" in the minute field, which ends before it starts` |
| `"0 22-2 * * *"` | `Backwards { field: Hour, entry: "22-2" }` | `the cron expression "0 22-2 * * *" has the range "22-2" in the hour field, which ends before it starts` |
| `"0 0 * * 5-1"` | `Backwards { field: DayOfWeek, entry: "5-1" }` | `the cron expression "0 0 * * 5-1" has the range "5-1" in the day of week field, which ends before it starts` |
| `"*/0 * * * *"` | `Step { field: Minute, entry: "*/0" }` | `the cron expression "*/0 * * * *" has "*/0" in the minute field, whose step is 0 or larger than the distance between the ends of its range` |
| `"*/60 * * * *"` | `Step { field: Minute, entry: "*/60" }` | `the cron expression "*/60 * * * *" has "*/60" in the minute field, whose step is 0 or larger than the distance between the ends of its range` |
| `"*/90 * * * *"` | `Step { field: Minute, entry: "*/90" }` | `the cron expression "*/90 * * * *" has "*/90" in the minute field, whose step is 0 or larger than the distance between the ends of its range` |
| `"0-10/11 * * * *"` | `Step { field: Minute, entry: "0-10/11" }` | `the cron expression "0-10/11 * * * *" has "0-10/11" in the minute field, whose step is 0 or larger than the distance between the ends of its range` |
| `"5-5/1 * * * *"` | `Step { field: Minute, entry: "5-5/1" }` | `the cron expression "5-5/1 * * * *" has "5-5/1" in the minute field, whose step is 0 or larger than the distance between the ends of its range` |
| `"0 */24 * * *"` | `Step { field: Hour, entry: "*/24" }` | `the cron expression "0 */24 * * *" has "*/24" in the hour field, whose step is 0 or larger than the distance between the ends of its range` |
| `"0 0 */31 * *"` | `Step { field: DayOfMonth, entry: "*/31" }` | `the cron expression "0 0 */31 * *" has "*/31" in the day of month field, whose step is 0 or larger than the distance between the ends of its range` |
| `"0 0 1 */12 *"` | `Step { field: Month, entry: "*/12" }` | `the cron expression "0 0 1 */12 *" has "*/12" in the month field, whose step is 0 or larger than the distance between the ends of its range` |
| `"0 0 * * */7"` | `Step { field: DayOfWeek, entry: "*/7" }` | `the cron expression "0 0 * * */7" has "*/7" in the day of week field, whose step is 0 or larger than the distance between the ends of its range` |
| `"0 0 * * 1-5/99999999999999999999999"` | `Step { field: DayOfWeek, entry: "1-5/99999999999999999999999" }` | `the cron expression "0 0 * * 1-5/99999999999999999999999" has "1-5/99999999999999999999999" in the day of week field, whose step is 0 or larger than the distance between the ends of its range` |
| `"0 0 30 2 *"` | `NoDate` | `the cron expression "0 0 30 2 *" names no date that exists, so it would never run` |
| `"0 0 31 2 *"` | `NoDate` | `the cron expression "0 0 31 2 *" names no date that exists, so it would never run` |
| `"0 0 30-31 2 *"` | `NoDate` | `the cron expression "0 0 30-31 2 *" names no date that exists, so it would never run` |
| `"0 0 31 4,6,9,11 *"` | `NoDate` | `the cron expression "0 0 31 4,6,9,11 *" names no date that exists, so it would never run` |
| `"0 0 31 2,4 *"` | `NoDate` | `the cron expression "0 0 31 2,4 *" names no date that exists, so it would never run` |
| `"60 24 * *"` | `FieldCount { found: 4 }` | `the cron expression "60 24 * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 4` |
| `"60 24 * * *"` | `OutOfRange { field: Minute, value: "60" }` | `the cron expression "60 24 * * *" has "60" in the minute field, which takes 0 to 59` |
| `"0 x 60 * *"` | `Entry { field: Hour, entry: "x" }` | `the cron expression "0 x 60 * *" has "x" in the hour field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"5-1/0 * * * *"` | `Backwards { field: Minute, entry: "5-1/0" }` | `the cron expression "5-1/0 * * * *" has the range "5-1/0" in the minute field, which ends before it starts` |
| `"70-80 * * * *"` | `OutOfRange { field: Minute, value: "70" }` | `the cron expression "70-80 * * * *" has "70" in the minute field, which takes 0 to 59` |
| `"80-70 * * * *"` | `OutOfRange { field: Minute, value: "80" }` | `the cron expression "80-70 * * * *" has "80" in the minute field, which takes 0 to 59` |
| `"1-70/0 * * * *"` | `OutOfRange { field: Minute, value: "70" }` | `the cron expression "1-70/0 * * * *" has "70" in the minute field, which takes 0 to 59` |
| `"0 0 30 2 7"` | `OutOfRange { field: DayOfWeek, value: "7" }` | `the cron expression "0 0 30 2 7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)` |
| `"*/0 0 30 2 *"` | `Step { field: Minute, entry: "*/0" }` | `the cron expression "*/0 0 30 2 *" has "*/0" in the minute field, whose step is 0 or larger than the distance between the ends of its range` |
| `"a,60 * * * *"` | `Entry { field: Minute, entry: "a" }` | `the cron expression "a,60 * * * *" has "a" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| `"60,a * * * *"` | `OutOfRange { field: Minute, value: "60" }` | `the cron expression "60,a * * * *" has "60" in the minute field, which takes 0 to 59` |

A text of more than 64 characters is cut by Q: `"9".repeat(100)` followed by ` * * * *` gives `OutOfRange` with the hundred digits as `value`, and its `Display` text is `the cron expression "` + 64 times `9` + `"... has "` + 64 times `9` + `"... in the minute field, which takes 0 to 59`.

### 6.3 Zone names

On a system with the IANA time zone database of the release 2022b or a later one, these are accepted, with this `name()`:

| Text | `name()` |
| --- | --- |
| `"UTC"` | `"UTC"` |
| `"utc"` | `"UTC"` |
| `"Utc"` | `"UTC"` |
| `"Etc/UTC"` | `"Etc/UTC"` |
| `"Europe/Kyiv"` | `"Europe/Kyiv"` |
| `"europe/kyiv"` | `"Europe/Kyiv"` |
| `"EUROPE/KYIV"` | `"Europe/Kyiv"` |
| `"Europe/London"` | `"Europe/London"` |
| `"Europe/Warsaw"` | `"Europe/Warsaw"` |
| `"America/New_York"` | `"America/New_York"` |
| `"america/new_york"` | `"America/New_York"` |
| `"Australia/Lord_Howe"` | `"Australia/Lord_Howe"` |
| `"America/Sao_Paulo"` | `"America/Sao_Paulo"` |
| `"Asia/Kolkata"` | `"Asia/Kolkata"` |
| `"Pacific/Apia"` | `"Pacific/Apia"` |
| `"Africa/Monrovia"` | `"Africa/Monrovia"` |

`UTC` is not looked up (Z2). These are refused with `ZoneError::Unknown`, whose `zone` is the text, on every system that has a database:

| Text | `Display` |
| --- | --- |
| `""` | `the time zone "" is not in the time zone database of the system` |
| `" "` | `the time zone " " is not in the time zone database of the system` |
| `"Europe/Kyiv "` | `the time zone "Europe/Kyiv " is not in the time zone database of the system` |
| `" Europe/Kyiv"` | `the time zone " Europe/Kyiv" is not in the time zone database of the system` |
| `"Europe/ Kyiv"` | `the time zone "Europe/ Kyiv" is not in the time zone database of the system` |
| `"Europe/Kyiv\n"` | `the time zone "Europe/Kyiv\n" is not in the time zone database of the system` |
| `"Europe/Kyiv\0"` | `the time zone "Europe/Kyiv\0" is not in the time zone database of the system` |
| `"a\0b"` | `the time zone "a\0b" is not in the time zone database of the system` |
| `"\u{2028}"` | `the time zone "\u{2028}" is not in the time zone database of the system` |
| `"+02:00"` | `the time zone "+02:00" is not in the time zone database of the system` |
| `"-05:00"` | `the time zone "-05:00" is not in the time zone database of the system` |
| `"+0200"` | `the time zone "+0200" is not in the time zone database of the system` |
| `"UTC+2"` | `the time zone "UTC+2" is not in the time zone database of the system` |
| `"UTC+02:00"` | `the time zone "UTC+02:00" is not in the time zone database of the system` |
| `"GMT+2"` | `the time zone "GMT+2" is not in the time zone database of the system` |
| `"Z"` | `the time zone "Z" is not in the time zone database of the system` |
| `"EST5EDT,M3.2.0,M11.1.0"` | `the time zone "EST5EDT,M3.2.0,M11.1.0" is not in the time zone database of the system` |
| `"<+03>-3"` | `the time zone "<+03>-3" is not in the time zone database of the system` |
| `"Mars/Olympus"` | `the time zone "Mars/Olympus" is not in the time zone database of the system` |
| `"Nowhere/None"` | `the time zone "Nowhere/None" is not in the time zone database of the system` |
| `"Etc/Unknown"` | `the time zone "Etc/Unknown" is not in the time zone database of the system` |
| `"etc/unknown"` | `the time zone "etc/unknown" is not in the time zone database of the system` |
| `"Europe"` | `the time zone "Europe" is not in the time zone database of the system` |
| `"../../../etc/passwd"` | `the time zone "../../../etc/passwd" is not in the time zone database of the system` |
| `"/usr/share/zoneinfo/Europe/Kyiv"` | `the time zone "/usr/share/zoneinfo/Europe/Kyiv" is not in the time zone database of the system` |
| `"Europe/../Europe/Kyiv"` | `the time zone "Europe/../Europe/Kyiv" is not in the time zone database of the system` |
| `"./Europe/Kyiv"` | `the time zone "./Europe/Kyiv" is not in the time zone database of the system` |
| `"Europe//Kyiv"` | `the time zone "Europe//Kyiv" is not in the time zone database of the system` |
| `"Europe\\Kyiv"` | `the time zone "Europe\\Kyiv" is not in the time zone database of the system` |

A name of 10,000 times `x` gives the text `the time zone "` + 64 times `x` + `"... is not in the time zone database of the system`, 130 characters.

Seen on the design machine (macOS, database 2026f) and not part of what a test may hold, because it depends on the system: `Europe/Kiev`, `Asia/Calcutta`, `US/Eastern`, `Japan`, `EST`, `EST5EDT`, `CET`, `GMT`, `Zulu`, `Etc/GMT-2`, `Factory` and `posixrules` are found; `localtime`, `posix/Europe/Kyiv`, `right/Europe/Kyiv`, `zone.tab`, `tzdata.zi`, `leapseconds` and `+VERSION` are not. With `TZDIR` set to an empty or missing folder the answers are the same, from `/usr/share/zoneinfo`; with `TZDIR` set to a folder that holds only `Europe/Kyiv`, that zone and `UTC` are found and `America/New_York` is not.

### 6.4 Fire times: windows

A window is an expression, a zone and two moments, “after S up to U”. Its table holds every fire time f of the timetable with S < f ≤ U, in order, and the timetable has no other fire time in that span. A row such as “2 to 22: each 60 minutes after the one before” stands for the rows 2 to 22, each exactly that much later than the row before it. The columns “Local time and offset” and “After the one before” explain the row and follow from it.

The changes of offset behind the tables: `Europe/Warsaw` 2024-03-31, from 02:00 to 03:00 at 01:00 UTC, and 2024-10-27, from 03:00 back to 02:00 at 01:00 UTC. `Europe/Kyiv` 2024-03-31, from 03:00 to 04:00 at 01:00 UTC, and 2024-10-27, from 04:00 back to 03:00 at 01:00 UTC. `Europe/London` 2024-03-31, from 01:00 to 02:00 at 01:00 UTC, and 2024-10-27, from 02:00 back to 01:00 at 01:00 UTC. `America/New_York` 2024-03-10, from 02:00 to 03:00 at 07:00 UTC, and 2024-11-03, from 02:00 back to 01:00 at 06:00 UTC. `Australia/Lord_Howe`, where the change is 30 minutes: 2024-04-07, from 02:00 back to 01:30 at 15:00 UTC of the day before, and 2024-10-06, from 02:00 to 02:30 at 15:30 UTC of the day before. `America/Sao_Paulo`: the last changes were 2018-11-04, from 00:00 to 01:00 at 03:00 UTC, and 2019-02-17, from 00:00 back to 23:00 at 02:00 UTC; none since. `Asia/Kolkata`: five and a half hours ahead of UTC, no change. `Pacific/Apia`: at 2011-12-30 10:00 UTC the clock went from the end of 29 December to the start of 31 December. `Africa/Monrovia` before 1972-01-07: 44 minutes and 30 seconds behind UTC.

**UTC-1.** `0 3 * * *` in `UTC`, after `2026-12-23T03:00:00.000Z` up to `2026-12-26T03:00:00.000Z`: every day at 03:00; the start is not in the list, the end is. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2026-12-24T03:00:00.000Z` | 2026-12-24 03:00:00 +00 |  |
| 2 | `2026-12-25T03:00:00.000Z` | 2026-12-25 03:00:00 +00 | 24 h |
| 3 | `2026-12-26T03:00:00.000Z` | 2026-12-26 03:00:00 +00 | 24 h |

**UTC-2.** `*/15 * * * *` in `UTC`, after `2026-12-25T02:50:00.000Z` up to `2026-12-25T04:00:00.000Z`: every 15 minutes. 5 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2026-12-25T03:00:00.000Z` | 2026-12-25 03:00:00 +00 |  |
| 2 | `2026-12-25T03:15:00.000Z` | 2026-12-25 03:15:00 +00 | 15 min |
| 3 | `2026-12-25T03:30:00.000Z` | 2026-12-25 03:30:00 +00 | 15 min |
| 4 | `2026-12-25T03:45:00.000Z` | 2026-12-25 03:45:00 +00 | 15 min |
| 5 | `2026-12-25T04:00:00.000Z` | 2026-12-25 04:00:00 +00 | 15 min |

**UTC-3.** `0 9-17/4 * * 1-5` in `UTC`, after `2024-01-05T00:00:00.000Z` up to `2024-01-09T00:00:00.000Z`: 09:00, 13:00 and 17:00 from Monday to Friday; 2024-01-05 is a Friday. 6 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-01-05T09:00:00.000Z` | 2024-01-05 09:00:00 +00 |  |
| 2 | `2024-01-05T13:00:00.000Z` | 2024-01-05 13:00:00 +00 | 4 h |
| 3 | `2024-01-05T17:00:00.000Z` | 2024-01-05 17:00:00 +00 | 4 h |
| 4 | `2024-01-08T09:00:00.000Z` | 2024-01-08 09:00:00 +00 | 64 h |
| 5 | `2024-01-08T13:00:00.000Z` | 2024-01-08 13:00:00 +00 | 4 h |
| 6 | `2024-01-08T17:00:00.000Z` | 2024-01-08 17:00:00 +00 | 4 h |

**UTC-4.** `0 0 1 * 1` in `UTC`, after `2023-12-31T00:00:00.000Z` up to `2024-02-06T00:00:00.000Z`: both day fields restricted: the first of a month or a Monday. 7 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-01-01T00:00:00.000Z` | 2024-01-01 00:00:00 +00 |  |
| 2 | `2024-01-08T00:00:00.000Z` | 2024-01-08 00:00:00 +00 | 168 h |
| 3 | `2024-01-15T00:00:00.000Z` | 2024-01-15 00:00:00 +00 | 168 h |
| 4 | `2024-01-22T00:00:00.000Z` | 2024-01-22 00:00:00 +00 | 168 h |
| 5 | `2024-01-29T00:00:00.000Z` | 2024-01-29 00:00:00 +00 | 168 h |
| 6 | `2024-02-01T00:00:00.000Z` | 2024-02-01 00:00:00 +00 | 72 h |
| 7 | `2024-02-05T00:00:00.000Z` | 2024-02-05 00:00:00 +00 | 96 h |

**UTC-5.** `0 0 1-31 * 1` in `UTC`, after `2023-12-31T00:00:00.000Z` up to `2024-01-23T00:00:00.000Z`: the day of month field names every day, so only the day of week counts: Mondays. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-01-01T00:00:00.000Z` | 2024-01-01 00:00:00 +00 |  |
| 2 | `2024-01-08T00:00:00.000Z` | 2024-01-08 00:00:00 +00 | 168 h |
| 3 | `2024-01-15T00:00:00.000Z` | 2024-01-15 00:00:00 +00 | 168 h |
| 4 | `2024-01-22T00:00:00.000Z` | 2024-01-22 00:00:00 +00 | 168 h |

**UTC-6.** `0 0 1 * 0-6` in `UTC`, after `2023-12-31T00:00:00.000Z` up to `2024-03-02T00:00:00.000Z`: the day of week field names every day, so only the day of month counts. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-01-01T00:00:00.000Z` | 2024-01-01 00:00:00 +00 |  |
| 2 | `2024-02-01T00:00:00.000Z` | 2024-02-01 00:00:00 +00 | 744 h |
| 3 | `2024-03-01T00:00:00.000Z` | 2024-03-01 00:00:00 +00 | 696 h |

**UTC-7.** `0 0 */10 * 5` in `UTC`, after `2024-01-31T00:00:00.000Z` up to `2024-02-22T00:00:00.000Z`: a step in the day of month restricts it: the 1st, 11th, 21st and 31st, or a Friday. 6 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-02-01T00:00:00.000Z` | 2024-02-01 00:00:00 +00 |  |
| 2 | `2024-02-02T00:00:00.000Z` | 2024-02-02 00:00:00 +00 | 24 h |
| 3 | `2024-02-09T00:00:00.000Z` | 2024-02-09 00:00:00 +00 | 168 h |
| 4 | `2024-02-11T00:00:00.000Z` | 2024-02-11 00:00:00 +00 | 48 h |
| 5 | `2024-02-16T00:00:00.000Z` | 2024-02-16 00:00:00 +00 | 120 h |
| 6 | `2024-02-21T00:00:00.000Z` | 2024-02-21 00:00:00 +00 | 120 h |

**UTC-8.** `0 0 31 * *` in `UTC`, after `2024-01-01T00:00:00.000Z` up to `2024-09-01T00:00:00.000Z`: only the months that have a 31st. 5 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-01-31T00:00:00.000Z` | 2024-01-31 00:00:00 +00 |  |
| 2 | `2024-03-31T00:00:00.000Z` | 2024-03-31 00:00:00 +00 | 1440 h |
| 3 | `2024-05-31T00:00:00.000Z` | 2024-05-31 00:00:00 +00 | 1464 h |
| 4 | `2024-07-31T00:00:00.000Z` | 2024-07-31 00:00:00 +00 | 1464 h |
| 5 | `2024-08-31T00:00:00.000Z` | 2024-08-31 00:00:00 +00 | 744 h |

**UTC-9.** `0 0 29 2 *` in `UTC`, after `2023-01-01T00:00:00.000Z` up to `2033-01-01T00:00:00.000Z`: 29 February. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-02-29T00:00:00.000Z` | 2024-02-29 00:00:00 +00 |  |
| 2 | `2028-02-29T00:00:00.000Z` | 2028-02-29 00:00:00 +00 | 35064 h |
| 3 | `2032-02-29T00:00:00.000Z` | 2032-02-29 00:00:00 +00 | 35064 h |

**UTC-10.** `0 0 29 2 *` in `UTC`, after `2096-01-01T00:00:00.000Z` up to `2109-01-01T00:00:00.000Z`: 2100 is not a leap year: eight years between two fire times. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2096-02-29T00:00:00.000Z` | 2096-02-29 00:00:00 +00 |  |
| 2 | `2104-02-29T00:00:00.000Z` | 2104-02-29 00:00:00 +00 | 70104 h |
| 3 | `2108-02-29T00:00:00.000Z` | 2108-02-29 00:00:00 +00 | 35064 h |

**UTC-11.** `59 23 31 12 *` in `UTC`, after `2023-06-01T00:00:00.000Z` up to `2026-01-01T00:00:00.000Z`: once a year. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2023-12-31T23:59:00.000Z` | 2023-12-31 23:59:00 +00 |  |
| 2 | `2024-12-31T23:59:00.000Z` | 2024-12-31 23:59:00 +00 | 8784 h |
| 3 | `2025-12-31T23:59:00.000Z` | 2025-12-31 23:59:00 +00 | 8760 h |

**UTC-12.** `30 6 * 3 5` in `UTC`, after `2024-01-01T00:00:00.000Z` up to `2025-03-08T00:00:00.000Z`: the Fridays of March. 6 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-01T06:30:00.000Z` | 2024-03-01 06:30:00 +00 |  |
| 2 | `2024-03-08T06:30:00.000Z` | 2024-03-08 06:30:00 +00 | 168 h |
| 3 | `2024-03-15T06:30:00.000Z` | 2024-03-15 06:30:00 +00 | 168 h |
| 4 | `2024-03-22T06:30:00.000Z` | 2024-03-22 06:30:00 +00 | 168 h |
| 5 | `2024-03-29T06:30:00.000Z` | 2024-03-29 06:30:00 +00 | 168 h |
| 6 | `2025-03-07T06:30:00.000Z` | 2025-03-07 06:30:00 +00 | 8232 h |

**UTC-13.** `0 12 * * 0` in `UTC`, after `2024-02-24T00:00:00.000Z` up to `2024-03-18T00:00:00.000Z`: 0 is Sunday. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-02-25T12:00:00.000Z` | 2024-02-25 12:00:00 +00 |  |
| 2 | `2024-03-03T12:00:00.000Z` | 2024-03-03 12:00:00 +00 | 168 h |
| 3 | `2024-03-10T12:00:00.000Z` | 2024-03-10 12:00:00 +00 | 168 h |
| 4 | `2024-03-17T12:00:00.000Z` | 2024-03-17 12:00:00 +00 | 168 h |

**UTC-14.** `0,30 22-23 28-29 2 *` in `UTC`, after `2023-02-27T00:00:00.000Z` up to `2024-03-01T00:00:00.000Z`: lists and ranges; 2023 has no 29 February. 12 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2023-02-28T22:00:00.000Z` | 2023-02-28 22:00:00 +00 |  |
| 2 | `2023-02-28T22:30:00.000Z` | 2023-02-28 22:30:00 +00 | 30 min |
| 3 | `2023-02-28T23:00:00.000Z` | 2023-02-28 23:00:00 +00 | 30 min |
| 4 | `2023-02-28T23:30:00.000Z` | 2023-02-28 23:30:00 +00 | 30 min |
| 5 | `2024-02-28T22:00:00.000Z` | 2024-02-28 22:00:00 +00 | 8758 h 30 min |
| 6 | `2024-02-28T22:30:00.000Z` | 2024-02-28 22:30:00 +00 | 30 min |
| 7 | `2024-02-28T23:00:00.000Z` | 2024-02-28 23:00:00 +00 | 30 min |
| 8 | `2024-02-28T23:30:00.000Z` | 2024-02-28 23:30:00 +00 | 30 min |
| 9 | `2024-02-29T22:00:00.000Z` | 2024-02-29 22:00:00 +00 | 22 h 30 min |
| 10 | `2024-02-29T22:30:00.000Z` | 2024-02-29 22:30:00 +00 | 30 min |
| 11 | `2024-02-29T23:00:00.000Z` | 2024-02-29 23:00:00 +00 | 30 min |
| 12 | `2024-02-29T23:30:00.000Z` | 2024-02-29 23:30:00 +00 | 30 min |

**UTC-15.** `0 0 30 2 1` in `UTC`, after `2024-01-31T00:00:00.000Z` up to `2024-03-01T00:00:00.000Z`: both day fields restricted, and the 30th of February never comes: the Mondays of February. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-02-05T00:00:00.000Z` | 2024-02-05 00:00:00 +00 |  |
| 2 | `2024-02-12T00:00:00.000Z` | 2024-02-12 00:00:00 +00 | 168 h |
| 3 | `2024-02-19T00:00:00.000Z` | 2024-02-19 00:00:00 +00 | 168 h |
| 4 | `2024-02-26T00:00:00.000Z` | 2024-02-26 00:00:00 +00 | 168 h |

**UTC-16.** `0 0 29-31 2 *` in `UTC`, after `2023-01-01T00:00:00.000Z` up to `2029-01-01T00:00:00.000Z`: of the 29th, 30th and 31st of February only the 29th ever comes. 2 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-02-29T00:00:00.000Z` | 2024-02-29 00:00:00 +00 |  |
| 2 | `2028-02-29T00:00:00.000Z` | 2028-02-29 00:00:00 +00 | 35064 h |

**UTC-17.** `0 0 31 2,3 *` in `UTC`, after `2024-01-01T00:00:00.000Z` up to `2025-06-01T00:00:00.000Z`: the 31st of February and of March: only March has one. 2 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-31T00:00:00.000Z` | 2024-03-31 00:00:00 +00 |  |
| 2 | `2025-03-31T00:00:00.000Z` | 2025-03-31 00:00:00 +00 | 8760 h |

**WAW-1.** `0 3 * * *` in `Europe/Warsaw`, after `2024-03-29T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: the schedule of the example of the concept: 03:00 exists on 31 March, right after the gap, and comes 23 hours after the run before. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T02:00:00.000Z` | 2024-03-30 03:00:00 +01 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 03:00:00 +02 | 23 h |
| 3 | `2024-04-01T01:00:00.000Z` | 2024-04-01 03:00:00 +02 | 24 h |

**WAW-2.** `0 3 * * *` in `Europe/Warsaw`, after `2024-10-25T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: 03:00 happens once on 27 October, after the repeated hour, 25 hours after the run before. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T01:00:00.000Z` | 2024-10-26 03:00:00 +02 |  |
| 2 | `2024-10-27T02:00:00.000Z` | 2024-10-27 03:00:00 +01 | 25 h |
| 3 | `2024-10-28T02:00:00.000Z` | 2024-10-28 03:00:00 +01 | 24 h |

**WAW-3.** `30 2 * * *` in `Europe/Warsaw`, after `2024-03-29T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: 02:30 does not exist on 31 March. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T01:30:00.000Z` | 2024-03-30 02:30:00 +01 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 03:00:00 +02 | 23 h 30 min |
| 3 | `2024-04-01T00:30:00.000Z` | 2024-04-01 02:30:00 +02 | 23 h 30 min |

**WAW-4.** `30 2 * * *` in `Europe/Warsaw`, after `2024-10-25T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: 02:30 happens twice on 27 October. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T00:30:00.000Z` | 2024-10-26 02:30:00 +02 |  |
| 2 | `2024-10-27T00:30:00.000Z` | 2024-10-27 02:30:00 +02 | 24 h |
| 3 | `2024-10-28T01:30:00.000Z` | 2024-10-28 02:30:00 +01 | 25 h |

**KYIV-1.** `0 3 * * *` in `Europe/Kyiv`, after `2024-03-29T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: 03:00 does not exist on 31 March. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T01:00:00.000Z` | 2024-03-30 03:00:00 +02 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 04:00:00 +03 | 24 h |
| 3 | `2024-04-01T00:00:00.000Z` | 2024-04-01 03:00:00 +03 | 23 h |

**KYIV-2.** `30 3 * * *` in `Europe/Kyiv`, after `2024-03-29T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: 03:30 does not exist on 31 March. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T01:30:00.000Z` | 2024-03-30 03:30:00 +02 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 04:00:00 +03 | 23 h 30 min |
| 3 | `2024-04-01T00:30:00.000Z` | 2024-04-01 03:30:00 +03 | 23 h 30 min |

**KYIV-3.** `0 4 * * *` in `Europe/Kyiv`, after `2024-03-29T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: 04:00 is the first moment after the gap. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T02:00:00.000Z` | 2024-03-30 04:00:00 +02 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 04:00:00 +03 | 23 h |
| 3 | `2024-04-01T01:00:00.000Z` | 2024-04-01 04:00:00 +03 | 24 h |

**KYIV-4.** `0 3 * * *` in `Europe/Kyiv`, after `2024-10-25T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: 03:00 happens twice on 27 October. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T00:00:00.000Z` | 2024-10-26 03:00:00 +03 |  |
| 2 | `2024-10-27T00:00:00.000Z` | 2024-10-27 03:00:00 +03 | 24 h |
| 3 | `2024-10-28T01:00:00.000Z` | 2024-10-28 03:00:00 +02 | 25 h |

**KYIV-5.** `30 3 * * *` in `Europe/Kyiv`, after `2024-10-25T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: 03:30 happens twice on 27 October. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T00:30:00.000Z` | 2024-10-26 03:30:00 +03 |  |
| 2 | `2024-10-27T00:30:00.000Z` | 2024-10-27 03:30:00 +03 | 24 h |
| 3 | `2024-10-28T01:30:00.000Z` | 2024-10-28 03:30:00 +02 | 25 h |

**KYIV-6.** `0 4 * * *` in `Europe/Kyiv`, after `2024-10-25T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: 04:00 happens once on 27 October, after the repeated hour. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T01:00:00.000Z` | 2024-10-26 04:00:00 +03 |  |
| 2 | `2024-10-27T02:00:00.000Z` | 2024-10-27 04:00:00 +02 | 25 h |
| 3 | `2024-10-28T02:00:00.000Z` | 2024-10-28 04:00:00 +02 | 24 h |

**KYIV-7.** `0 * * * *` in `Europe/Kyiv`, after `2024-03-30T21:59:59.000Z` up to `2024-03-31T20:59:59.000Z`: every hour, the local day 31 March: 23 hours. 23 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T22:00:00.000Z` | 2024-03-31 00:00:00 +02 |  |
| 2 to 22 | each 60 minutes after the one before | | |
| 23 | `2024-03-31T20:00:00.000Z` | 2024-03-31 23:00:00 +03 | 1 h |

**KYIV-8.** `0 * * * *` in `Europe/Kyiv`, after `2024-10-26T20:59:59.000Z` up to `2024-10-27T21:59:59.000Z`: every hour, the local day 27 October: 25 hours. 25 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T21:00:00.000Z` | 2024-10-27 00:00:00 +03 |  |
| 2 to 24 | each 60 minutes after the one before | | |
| 25 | `2024-10-27T21:00:00.000Z` | 2024-10-27 23:00:00 +02 | 1 h |

**KYIV-9.** `*/15 * * * *` in `Europe/Kyiv`, after `2024-03-30T21:59:59.000Z` up to `2024-03-31T20:59:59.000Z`: every 15 minutes, the local day 31 March. 92 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T22:00:00.000Z` | 2024-03-31 00:00:00 +02 |  |
| 2 to 91 | each 15 minutes after the one before | | |
| 92 | `2024-03-31T20:45:00.000Z` | 2024-03-31 23:45:00 +03 | 15 min |

**KYIV-10.** `*/15 * * * *` in `Europe/Kyiv`, after `2024-10-26T20:59:59.000Z` up to `2024-10-27T21:59:59.000Z`: every 15 minutes, the local day 27 October. 100 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T21:00:00.000Z` | 2024-10-27 00:00:00 +03 |  |
| 2 to 99 | each 15 minutes after the one before | | |
| 100 | `2024-10-27T21:45:00.000Z` | 2024-10-27 23:45:00 +02 | 15 min |

**KYIV-11.** `30 * * * *` in `Europe/Kyiv`, after `2024-03-30T21:59:59.000Z` up to `2024-03-31T20:59:59.000Z`: every hour at half past, the local day 31 March. 23 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T22:30:00.000Z` | 2024-03-31 00:30:00 +02 |  |
| 2 to 22 | each 60 minutes after the one before | | |
| 23 | `2024-03-31T20:30:00.000Z` | 2024-03-31 23:30:00 +03 | 1 h |

**KYIV-12.** `30 * * * *` in `Europe/Kyiv`, after `2024-10-26T20:59:59.000Z` up to `2024-10-27T21:59:59.000Z`: every hour at half past, the local day 27 October. 25 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T21:30:00.000Z` | 2024-10-27 00:30:00 +03 |  |
| 2 to 24 | each 60 minutes after the one before | | |
| 25 | `2024-10-27T21:30:00.000Z` | 2024-10-27 23:30:00 +02 | 1 h |

**KYIV-13.** `0 3,15 * * *` in `Europe/Kyiv`, after `2024-03-30T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: two times of day; 03:00 does not exist on 31 March. 5 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T13:00:00.000Z` | 2024-03-30 15:00:00 +02 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 04:00:00 +03 | 12 h |
| 3 | `2024-03-31T12:00:00.000Z` | 2024-03-31 15:00:00 +03 | 11 h |
| 4 | `2024-04-01T00:00:00.000Z` | 2024-04-01 03:00:00 +03 | 12 h |
| 5 | `2024-04-01T12:00:00.000Z` | 2024-04-01 15:00:00 +03 | 12 h |

**KYIV-14.** `0 3,15 * * *` in `Europe/Kyiv`, after `2024-10-26T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: two times of day; 03:00 happens twice on 27 October. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-27T00:00:00.000Z` | 2024-10-27 03:00:00 +03 |  |
| 2 | `2024-10-27T13:00:00.000Z` | 2024-10-27 15:00:00 +02 | 13 h |
| 3 | `2024-10-28T01:00:00.000Z` | 2024-10-28 03:00:00 +02 | 12 h |

**KYIV-15.** `*/20 3 * * *` in `Europe/Kyiv`, after `2024-03-30T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: three times in the hour that does not exist on 31 March: one fire time for the three. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-31T01:00:00.000Z` | 2024-03-31 04:00:00 +03 |  |
| 2 | `2024-04-01T00:00:00.000Z` | 2024-04-01 03:00:00 +03 | 23 h |
| 3 | `2024-04-01T00:20:00.000Z` | 2024-04-01 03:20:00 +03 | 20 min |
| 4 | `2024-04-01T00:40:00.000Z` | 2024-04-01 03:40:00 +03 | 20 min |

**KYIV-16.** `*/20 3 * * *` in `Europe/Kyiv`, after `2024-10-26T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: three times in the hour that happens twice on 27 October: each once, in the first pass. 6 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-27T00:00:00.000Z` | 2024-10-27 03:00:00 +03 |  |
| 2 | `2024-10-27T00:20:00.000Z` | 2024-10-27 03:20:00 +03 | 20 min |
| 3 | `2024-10-27T00:40:00.000Z` | 2024-10-27 03:40:00 +03 | 20 min |
| 4 | `2024-10-28T01:00:00.000Z` | 2024-10-28 03:00:00 +02 | 24 h 20 min |
| 5 | `2024-10-28T01:20:00.000Z` | 2024-10-28 03:20:00 +02 | 20 min |
| 6 | `2024-10-28T01:40:00.000Z` | 2024-10-28 03:40:00 +02 | 20 min |

**KYIV-17.** `0 0-22 * * *` in `Europe/Kyiv`, after `2024-10-26T22:30:00.000Z` up to `2024-10-27T03:30:00.000Z`: every hour but 23:00 is not round the clock: 03:00 fires once on 27 October. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T23:00:00.000Z` | 2024-10-27 02:00:00 +03 |  |
| 2 | `2024-10-27T00:00:00.000Z` | 2024-10-27 03:00:00 +03 | 1 h |
| 3 | `2024-10-27T02:00:00.000Z` | 2024-10-27 04:00:00 +02 | 2 h |
| 4 | `2024-10-27T03:00:00.000Z` | 2024-10-27 05:00:00 +02 | 1 h |

**KYIV-18.** `0 0-23 * * *` in `Europe/Kyiv`, after `2024-10-26T22:30:00.000Z` up to `2024-10-27T03:30:00.000Z`: the hour field names every hour: round the clock, 03:00 fires twice. 5 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T23:00:00.000Z` | 2024-10-27 02:00:00 +03 |  |
| 2 | `2024-10-27T00:00:00.000Z` | 2024-10-27 03:00:00 +03 | 1 h |
| 3 | `2024-10-27T01:00:00.000Z` | 2024-10-27 03:00:00 +02 | 1 h |
| 4 | `2024-10-27T02:00:00.000Z` | 2024-10-27 04:00:00 +02 | 1 h |
| 5 | `2024-10-27T03:00:00.000Z` | 2024-10-27 05:00:00 +02 | 1 h |

**KYIV-19.** `0 3 31 3 *` in `Europe/Kyiv`, after `2023-01-01T00:00:00.000Z` up to `2026-01-01T00:00:00.000Z`: 03:00 on 31 March: exists in 2023 and 2025, not in 2024. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2023-03-31T00:00:00.000Z` | 2023-03-31 03:00:00 +03 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 04:00:00 +03 | 8785 h |
| 3 | `2025-03-31T00:00:00.000Z` | 2025-03-31 03:00:00 +03 | 8759 h |

**LON-1.** `30 1 * * *` in `Europe/London`, after `2024-03-29T12:00:00.000Z` up to `2024-04-01T12:00:00.000Z`: 01:30 does not exist on 31 March. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T01:30:00.000Z` | 2024-03-30 01:30:00 +00 |  |
| 2 | `2024-03-31T01:00:00.000Z` | 2024-03-31 02:00:00 +01 | 23 h 30 min |
| 3 | `2024-04-01T00:30:00.000Z` | 2024-04-01 01:30:00 +01 | 23 h 30 min |

**LON-2.** `30 1 * * *` in `Europe/London`, after `2024-10-25T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: 01:30 happens twice on 27 October. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T00:30:00.000Z` | 2024-10-26 01:30:00 +01 |  |
| 2 | `2024-10-27T00:30:00.000Z` | 2024-10-27 01:30:00 +01 | 24 h |
| 3 | `2024-10-28T01:30:00.000Z` | 2024-10-28 01:30:00 +00 | 25 h |

**LON-3.** `0 1 * * *` in `Europe/London`, after `2024-10-25T12:00:00.000Z` up to `2024-10-28T12:00:00.000Z`: 01:00 happens twice on 27 October. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T00:00:00.000Z` | 2024-10-26 01:00:00 +01 |  |
| 2 | `2024-10-27T00:00:00.000Z` | 2024-10-27 01:00:00 +01 | 24 h |
| 3 | `2024-10-28T01:00:00.000Z` | 2024-10-28 01:00:00 +00 | 25 h |

**LON-4.** `0 * * * *` in `Europe/London`, after `2024-03-30T23:59:59.000Z` up to `2024-03-31T22:59:59.000Z`: every hour, the local day 31 March: 23 hours. 23 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-31T00:00:00.000Z` | 2024-03-31 00:00:00 +00 |  |
| 2 to 22 | each 60 minutes after the one before | | |
| 23 | `2024-03-31T22:00:00.000Z` | 2024-03-31 23:00:00 +01 | 1 h |

**LON-5.** `0 * * * *` in `Europe/London`, after `2024-10-26T22:59:59.000Z` up to `2024-10-27T23:59:59.000Z`: every hour, the local day 27 October: 25 hours. 25 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-26T23:00:00.000Z` | 2024-10-27 00:00:00 +01 |  |
| 2 to 24 | each 60 minutes after the one before | | |
| 25 | `2024-10-27T23:00:00.000Z` | 2024-10-27 23:00:00 +00 | 1 h |

**NY-1.** `30 2 * * *` in `America/New_York`, after `2024-03-08T12:00:00.000Z` up to `2024-03-11T12:00:00.000Z`: 02:30 does not exist on 10 March. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-09T07:30:00.000Z` | 2024-03-09 02:30:00 -05 |  |
| 2 | `2024-03-10T07:00:00.000Z` | 2024-03-10 03:00:00 -04 | 23 h 30 min |
| 3 | `2024-03-11T06:30:00.000Z` | 2024-03-11 02:30:00 -04 | 23 h 30 min |

**NY-2.** `30 1 * * *` in `America/New_York`, after `2024-11-01T12:00:00.000Z` up to `2024-11-04T12:00:00.000Z`: 01:30 happens twice on 3 November. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-11-02T05:30:00.000Z` | 2024-11-02 01:30:00 -04 |  |
| 2 | `2024-11-03T05:30:00.000Z` | 2024-11-03 01:30:00 -04 | 24 h |
| 3 | `2024-11-04T06:30:00.000Z` | 2024-11-04 01:30:00 -05 | 25 h |

**NY-3.** `0 2,14 * * *` in `America/New_York`, after `2024-03-09T12:00:00.000Z` up to `2024-03-11T12:00:00.000Z`: 02:00 does not exist on 10 March. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-09T19:00:00.000Z` | 2024-03-09 14:00:00 -05 |  |
| 2 | `2024-03-10T07:00:00.000Z` | 2024-03-10 03:00:00 -04 | 12 h |
| 3 | `2024-03-10T18:00:00.000Z` | 2024-03-10 14:00:00 -04 | 11 h |
| 4 | `2024-03-11T06:00:00.000Z` | 2024-03-11 02:00:00 -04 | 12 h |

**NY-4.** `0 */2 * * *` in `America/New_York`, after `2024-03-10T03:30:00.000Z` up to `2024-03-10T12:30:00.000Z`: every second hour is not round the clock: 02:00 fires at the first moment after the gap. 5 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-10T05:00:00.000Z` | 2024-03-10 00:00:00 -05 |  |
| 2 | `2024-03-10T07:00:00.000Z` | 2024-03-10 03:00:00 -04 | 2 h |
| 3 | `2024-03-10T08:00:00.000Z` | 2024-03-10 04:00:00 -04 | 1 h |
| 4 | `2024-03-10T10:00:00.000Z` | 2024-03-10 06:00:00 -04 | 2 h |
| 5 | `2024-03-10T12:00:00.000Z` | 2024-03-10 08:00:00 -04 | 2 h |

**NY-5.** `0 * * * *` in `America/New_York`, after `2024-03-10T04:59:59.000Z` up to `2024-03-11T03:59:59.000Z`: every hour, the local day 10 March: 23 hours. 23 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-10T05:00:00.000Z` | 2024-03-10 00:00:00 -05 |  |
| 2 to 22 | each 60 minutes after the one before | | |
| 23 | `2024-03-11T03:00:00.000Z` | 2024-03-10 23:00:00 -04 | 1 h |

**NY-6.** `0 * * * *` in `America/New_York`, after `2024-11-03T03:59:59.000Z` up to `2024-11-04T04:59:59.000Z`: every hour, the local day 3 November: 25 hours. 25 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-11-03T04:00:00.000Z` | 2024-11-03 00:00:00 -04 |  |
| 2 to 24 | each 60 minutes after the one before | | |
| 25 | `2024-11-04T04:00:00.000Z` | 2024-11-03 23:00:00 -05 | 1 h |

**NY-7.** `*/15 * * * *` in `America/New_York`, after `2024-03-10T04:59:59.000Z` up to `2024-03-11T03:59:59.000Z`: every 15 minutes, the local day 10 March. 92 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-10T05:00:00.000Z` | 2024-03-10 00:00:00 -05 |  |
| 2 to 91 | each 15 minutes after the one before | | |
| 92 | `2024-03-11T03:45:00.000Z` | 2024-03-10 23:45:00 -04 | 15 min |

**NY-8.** `*/15 * * * *` in `America/New_York`, after `2024-11-03T03:59:59.000Z` up to `2024-11-04T04:59:59.000Z`: every 15 minutes, the local day 3 November. 100 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-11-03T04:00:00.000Z` | 2024-11-03 00:00:00 -04 |  |
| 2 to 99 | each 15 minutes after the one before | | |
| 100 | `2024-11-04T04:45:00.000Z` | 2024-11-03 23:45:00 -05 | 15 min |

**NY-9.** `30 * * * *` in `America/New_York`, after `2024-11-03T04:00:00.000Z` up to `2024-11-03T08:00:00.000Z`: half past every hour: 01:30 fires in both passes. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-11-03T04:30:00.000Z` | 2024-11-03 00:30:00 -04 |  |
| 2 | `2024-11-03T05:30:00.000Z` | 2024-11-03 01:30:00 -04 | 1 h |
| 3 | `2024-11-03T06:30:00.000Z` | 2024-11-03 01:30:00 -05 | 1 h |
| 4 | `2024-11-03T07:30:00.000Z` | 2024-11-03 02:30:00 -05 | 1 h |

**NY-10.** `30 * * * *` in `America/New_York`, after `2024-03-10T05:00:00.000Z` up to `2024-03-10T09:00:00.000Z`: half past every hour: 02:30 does not exist and is left out. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-10T05:30:00.000Z` | 2024-03-10 00:30:00 -05 |  |
| 2 | `2024-03-10T06:30:00.000Z` | 2024-03-10 01:30:00 -05 | 1 h |
| 3 | `2024-03-10T07:30:00.000Z` | 2024-03-10 03:30:00 -04 | 1 h |
| 4 | `2024-03-10T08:30:00.000Z` | 2024-03-10 04:30:00 -04 | 1 h |

**NY-11.** `0 0 * * *` in `America/New_York`, after `2024-03-08T12:00:00.000Z` up to `2024-03-12T12:00:00.000Z`: midnight is not touched by the change: the distance is 23 hours once. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-09T05:00:00.000Z` | 2024-03-09 00:00:00 -05 |  |
| 2 | `2024-03-10T05:00:00.000Z` | 2024-03-10 00:00:00 -05 | 24 h |
| 3 | `2024-03-11T04:00:00.000Z` | 2024-03-11 00:00:00 -04 | 23 h |
| 4 | `2024-03-12T04:00:00.000Z` | 2024-03-12 00:00:00 -04 | 24 h |

**LHI-1.** `15 2 * * *` in `Australia/Lord_Howe`, after `2024-10-04T12:00:00.000Z` up to `2024-10-07T12:00:00.000Z`: 02:15 does not exist on 6 October. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-04T15:45:00.000Z` | 2024-10-05 02:15:00 +10:30 |  |
| 2 | `2024-10-05T15:30:00.000Z` | 2024-10-06 02:30:00 +11 | 23 h 45 min |
| 3 | `2024-10-06T15:15:00.000Z` | 2024-10-07 02:15:00 +11 | 23 h 45 min |

**LHI-2.** `45 1 * * *` in `Australia/Lord_Howe`, after `2024-04-05T12:00:00.000Z` up to `2024-04-08T12:00:00.000Z`: 01:45 happens twice on 7 April. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-04-05T14:45:00.000Z` | 2024-04-06 01:45:00 +11 |  |
| 2 | `2024-04-06T14:45:00.000Z` | 2024-04-07 01:45:00 +11 | 24 h |
| 3 | `2024-04-07T15:15:00.000Z` | 2024-04-08 01:45:00 +10:30 | 24 h 30 min |

**LHI-3.** `0 * * * *` in `Australia/Lord_Howe`, after `2024-10-05T13:29:59.000Z` up to `2024-10-06T12:59:59.000Z`: every hour, the local day 6 October: 23 and a half hours. 23 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-05T13:30:00.000Z` | 2024-10-06 00:00:00 +10:30 |  |
| 2 | `2024-10-05T14:30:00.000Z` | 2024-10-06 01:00:00 +10:30 | 1 h |
| 3 | `2024-10-05T16:00:00.000Z` | 2024-10-06 03:00:00 +11 | 90 min |
| 4 to 22 | each 60 minutes after the one before | | |
| 23 | `2024-10-06T12:00:00.000Z` | 2024-10-06 23:00:00 +11 | 1 h |

**LHI-4.** `0 * * * *` in `Australia/Lord_Howe`, after `2024-04-06T12:59:59.000Z` up to `2024-04-07T13:29:59.000Z`: every hour, the local day 7 April: 24 and a half hours. 24 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-04-06T13:00:00.000Z` | 2024-04-07 00:00:00 +11 |  |
| 2 | `2024-04-06T14:00:00.000Z` | 2024-04-07 01:00:00 +11 | 1 h |
| 3 | `2024-04-06T15:30:00.000Z` | 2024-04-07 02:00:00 +10:30 | 90 min |
| 4 to 23 | each 60 minutes after the one before | | |
| 24 | `2024-04-07T12:30:00.000Z` | 2024-04-07 23:00:00 +10:30 | 1 h |

**LHI-5.** `30 * * * *` in `Australia/Lord_Howe`, after `2024-04-06T12:59:59.000Z` up to `2024-04-07T13:29:59.000Z`: half past every hour, the local day 7 April: 01:30 fires twice. 25 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-04-06T13:30:00.000Z` | 2024-04-07 00:30:00 +11 |  |
| 2 | `2024-04-06T14:30:00.000Z` | 2024-04-07 01:30:00 +11 | 1 h |
| 3 | `2024-04-06T15:00:00.000Z` | 2024-04-07 01:30:00 +10:30 | 30 min |
| 4 to 24 | each 60 minutes after the one before | | |
| 25 | `2024-04-07T13:00:00.000Z` | 2024-04-07 23:30:00 +10:30 | 1 h |

**LHI-6.** `30 * * * *` in `Australia/Lord_Howe`, after `2024-10-05T13:29:59.000Z` up to `2024-10-06T12:59:59.000Z`: half past every hour, the local day 6 October: 02:30 is the first moment after the gap. 24 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-05T14:00:00.000Z` | 2024-10-06 00:30:00 +10:30 |  |
| 2 | `2024-10-05T15:00:00.000Z` | 2024-10-06 01:30:00 +10:30 | 1 h |
| 3 | `2024-10-05T15:30:00.000Z` | 2024-10-06 02:30:00 +11 | 30 min |
| 4 to 23 | each 60 minutes after the one before | | |
| 24 | `2024-10-06T12:30:00.000Z` | 2024-10-06 23:30:00 +11 | 1 h |

**LHI-7.** `*/15 * * * *` in `Australia/Lord_Howe`, after `2024-10-05T13:29:59.000Z` up to `2024-10-06T12:59:59.000Z`: every 15 minutes, the local day 6 October. 94 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-10-05T13:30:00.000Z` | 2024-10-06 00:00:00 +10:30 |  |
| 2 to 93 | each 15 minutes after the one before | | |
| 94 | `2024-10-06T12:45:00.000Z` | 2024-10-06 23:45:00 +11 | 15 min |

**LHI-8.** `*/15 * * * *` in `Australia/Lord_Howe`, after `2024-04-06T12:59:59.000Z` up to `2024-04-07T13:29:59.000Z`: every 15 minutes, the local day 7 April. 98 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-04-06T13:00:00.000Z` | 2024-04-07 00:00:00 +11 |  |
| 2 to 97 | each 15 minutes after the one before | | |
| 98 | `2024-04-07T13:15:00.000Z` | 2024-04-07 23:45:00 +10:30 | 15 min |

**SAO-1.** `0 0 * * *` in `America/Sao_Paulo`, after `2018-11-02T12:00:00.000Z` up to `2018-11-05T12:00:00.000Z`: midnight does not exist on 4 November 2018. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2018-11-03T03:00:00.000Z` | 2018-11-03 00:00:00 -03 |  |
| 2 | `2018-11-04T03:00:00.000Z` | 2018-11-04 01:00:00 -02 | 24 h |
| 3 | `2018-11-05T02:00:00.000Z` | 2018-11-05 00:00:00 -02 | 23 h |

**SAO-2.** `30 23 * * *` in `America/Sao_Paulo`, after `2019-02-15T12:00:00.000Z` up to `2019-02-18T12:00:00.000Z`: 23:30 happens twice on 16 February 2019. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2019-02-16T01:30:00.000Z` | 2019-02-15 23:30:00 -02 |  |
| 2 | `2019-02-17T01:30:00.000Z` | 2019-02-16 23:30:00 -02 | 24 h |
| 3 | `2019-02-18T02:30:00.000Z` | 2019-02-17 23:30:00 -03 | 25 h |

**SAO-3.** `0 0 * * *` in `America/Sao_Paulo`, after `2024-11-01T12:00:00.000Z` up to `2024-11-05T12:00:00.000Z`: no change any more: every 24 hours. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-11-02T03:00:00.000Z` | 2024-11-02 00:00:00 -03 |  |
| 2 | `2024-11-03T03:00:00.000Z` | 2024-11-03 00:00:00 -03 | 24 h |
| 3 | `2024-11-04T03:00:00.000Z` | 2024-11-04 00:00:00 -03 | 24 h |
| 4 | `2024-11-05T03:00:00.000Z` | 2024-11-05 00:00:00 -03 | 24 h |

**SAO-4.** `0 * * * *` in `America/Sao_Paulo`, after `2024-11-03T02:59:59.000Z` up to `2024-11-04T02:59:59.000Z`: every hour, the local day 3 November 2024: 24 hours. 24 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-11-03T03:00:00.000Z` | 2024-11-03 00:00:00 -03 |  |
| 2 to 23 | each 60 minutes after the one before | | |
| 24 | `2024-11-04T02:00:00.000Z` | 2024-11-03 23:00:00 -03 | 1 h |

**KOL-1.** `0 3 * * *` in `Asia/Kolkata`, after `2024-03-30T00:00:00.000Z` up to `2024-04-02T00:00:00.000Z`: 03:00 is 21:30 UTC of the day before. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-30T21:30:00.000Z` | 2024-03-31 03:00:00 +05:30 |  |
| 2 | `2024-03-31T21:30:00.000Z` | 2024-04-01 03:00:00 +05:30 | 24 h |
| 3 | `2024-04-01T21:30:00.000Z` | 2024-04-02 03:00:00 +05:30 | 24 h |

**KOL-2.** `0 * * * *` in `Asia/Kolkata`, after `2024-03-31T00:00:00.000Z` up to `2024-03-31T04:00:00.000Z`: every hour is at half past in UTC. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2024-03-31T00:30:00.000Z` | 2024-03-31 06:00:00 +05:30 |  |
| 2 | `2024-03-31T01:30:00.000Z` | 2024-03-31 07:00:00 +05:30 | 1 h |
| 3 | `2024-03-31T02:30:00.000Z` | 2024-03-31 08:00:00 +05:30 | 1 h |
| 4 | `2024-03-31T03:30:00.000Z` | 2024-03-31 09:00:00 +05:30 | 1 h |

**KOL-3.** `0 0 1 1 *` in `Asia/Kolkata`, after `2023-06-01T00:00:00.000Z` up to `2026-06-01T00:00:00.000Z`: the new year starts at 18:30 UTC on 31 December. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2023-12-31T18:30:00.000Z` | 2024-01-01 00:00:00 +05:30 |  |
| 2 | `2024-12-31T18:30:00.000Z` | 2025-01-01 00:00:00 +05:30 | 8784 h |
| 3 | `2025-12-31T18:30:00.000Z` | 2026-01-01 00:00:00 +05:30 | 8760 h |

**APIA-1.** `0 12 * * *` in `Pacific/Apia`, after `2011-12-28T00:00:00.000Z` up to `2012-01-02T00:00:00.000Z`: 30 December 2011 does not exist: its run fires at the first moment after the gap. 6 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2011-12-28T22:00:00.000Z` | 2011-12-28 12:00:00 -10 |  |
| 2 | `2011-12-29T22:00:00.000Z` | 2011-12-29 12:00:00 -10 | 24 h |
| 3 | `2011-12-30T10:00:00.000Z` | 2011-12-31 00:00:00 +14 | 12 h |
| 4 | `2011-12-30T22:00:00.000Z` | 2011-12-31 12:00:00 +14 | 12 h |
| 5 | `2011-12-31T22:00:00.000Z` | 2012-01-01 12:00:00 +14 | 24 h |
| 6 | `2012-01-01T22:00:00.000Z` | 2012-01-02 12:00:00 +14 | 24 h |

**APIA-2.** `0 12 30 * *` in `Pacific/Apia`, after `2011-11-01T00:00:00.000Z` up to `2012-02-01T00:00:00.000Z`: the 30th of December fires although the moment after the gap is the 31st. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2011-11-30T22:00:00.000Z` | 2011-11-30 12:00:00 -10 |  |
| 2 | `2011-12-30T10:00:00.000Z` | 2011-12-31 00:00:00 +14 | 708 h |
| 3 | `2012-01-29T22:00:00.000Z` | 2012-01-30 12:00:00 +14 | 732 h |

**APIA-3.** `0 12 31 12 *` in `Pacific/Apia`, after `2010-06-01T00:00:00.000Z` up to `2013-06-01T00:00:00.000Z`: the 31st is not touched. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2010-12-31T22:00:00.000Z` | 2010-12-31 12:00:00 -10 |  |
| 2 | `2011-12-30T22:00:00.000Z` | 2011-12-31 12:00:00 +14 | 8736 h |
| 3 | `2012-12-30T22:00:00.000Z` | 2012-12-31 12:00:00 +14 | 8784 h |

**APIA-4.** `0 * * * *` in `Pacific/Apia`, after `2011-12-30T06:30:00.000Z` up to `2011-12-30T13:30:00.000Z`: every hour across the missing day: by elapsed time. 7 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2011-12-30T07:00:00.000Z` | 2011-12-29 21:00:00 -10 |  |
| 2 | `2011-12-30T08:00:00.000Z` | 2011-12-29 22:00:00 -10 | 1 h |
| 3 | `2011-12-30T09:00:00.000Z` | 2011-12-29 23:00:00 -10 | 1 h |
| 4 | `2011-12-30T10:00:00.000Z` | 2011-12-31 00:00:00 +14 | 1 h |
| 5 | `2011-12-30T11:00:00.000Z` | 2011-12-31 01:00:00 +14 | 1 h |
| 6 | `2011-12-30T12:00:00.000Z` | 2011-12-31 02:00:00 +14 | 1 h |
| 7 | `2011-12-30T13:00:00.000Z` | 2011-12-31 03:00:00 +14 | 1 h |

**APIA-5.** `0 0 * * 5` in `Pacific/Apia`, after `2011-12-15T00:00:00.000Z` up to `2012-01-10T00:00:00.000Z`: Fridays: Friday 30 December 2011 does not exist and still fires once. 4 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `2011-12-16T10:00:00.000Z` | 2011-12-16 00:00:00 -10 |  |
| 2 | `2011-12-23T10:00:00.000Z` | 2011-12-23 00:00:00 -10 | 168 h |
| 3 | `2011-12-30T10:00:00.000Z` | 2011-12-31 00:00:00 +14 | 168 h |
| 4 | `2012-01-05T10:00:00.000Z` | 2012-01-06 00:00:00 +14 | 144 h |

**MON-1.** `0 3 * * *` in `Africa/Monrovia`, after `1971-06-01T00:00:00.000Z` up to `1971-06-03T00:00:00.000Z`: a fire time is a whole second, not always a whole minute. 2 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `1971-06-01T03:44:30.000Z` | 1971-06-01 03:00:00 -00:44:30 |  |
| 2 | `1971-06-02T03:44:30.000Z` | 1971-06-02 03:00:00 -00:44:30 | 24 h |

**END-1.** `0 0 1 1 *` in `UTC`, after `3997-06-01T00:00:00.000Z` up to `9998-12-31T23:59:59.999Z`: the last fire time is `Timetable::end()` itself. 3 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `3998-01-01T00:00:00.000Z` | 3998-01-01 00:00:00 +00 |  |
| 2 | `3999-01-01T00:00:00.000Z` | 3999-01-01 00:00:00 +00 | 8760 h |
| 3 | `4000-01-01T00:00:00.000Z` | 4000-01-01 00:00:00 +00 | 8760 h |

**END-2.** `0 3 * * *` in `UTC`, after `3999-12-29T12:00:00.000Z` up to `9998-12-31T23:59:59.999Z`: the fire time of 4000-01-01 03:00 is after `Timetable::end()` and does not exist. 2 fire times.

| # | Fire time | Local time and offset | After the one before |
| --- | --- | --- | --- |
| 1 | `3999-12-30T03:00:00.000Z` | 3999-12-30 03:00:00 +00 |  |
| 2 | `3999-12-31T03:00:00.000Z` | 3999-12-31 03:00:00 +00 | 24 h |
### 6.5 Fire times: single calls

Each row is one call on the timetable of the expression in the zone, and its result. An interval is written with its `start()` and its `end()`.

| # | Zone | Expression | Call | Result | Note |
| --- | --- | --- | --- | --- | --- |
| PT1 | `UTC` | `0 3 * * *` | `next_after(2026-12-25T02:59:59.999Z)` | `2026-12-25T03:00:00.000Z` | one millisecond before a fire time |
| PT2 | `UTC` | `0 3 * * *` | `next_after(2026-12-25T03:00:00.000Z)` | `2026-12-26T03:00:00.000Z` | at a fire time: strictly after |
| PT3 | `UTC` | `0 3 * * *` | `next_after(2026-12-25T03:00:00.001Z)` | `2026-12-26T03:00:00.000Z` |  |
| PT4 | `UTC` | `0 3 * * *` | `last_at_or_before(2026-12-25T03:00:00.000Z)` | `2026-12-25T03:00:00.000Z` | at a fire time: itself |
| PT5 | `UTC` | `0 3 * * *` | `last_at_or_before(2026-12-25T02:59:59.999Z)` | `2026-12-24T03:00:00.000Z` |  |
| PT6 | `UTC` | `0 3 * * *` | `last_at_or_before(2026-12-25T03:00:00.999Z)` | `2026-12-25T03:00:00.000Z` |  |
| PT7 | `UTC` | `0 3 * * *` | `last_interval(2026-12-25T03:00:00.000Z)` | from `2026-12-24T03:00:00.000Z` to `2026-12-25T03:00:00.000Z` | the interval of the run that fires at this moment |
| PT8 | `UTC` | `0 3 * * *` | `last_interval(2026-12-25T02:59:59.999Z)` | from `2026-12-23T03:00:00.000Z` to `2026-12-24T03:00:00.000Z` |  |
| PT9 | `UTC` | `0 3 * * *` | `last_interval(2026-12-25T17:45:12.345Z)` | from `2026-12-24T03:00:00.000Z` to `2026-12-25T03:00:00.000Z` | the interval of a manual run in the afternoon |
| PT10 | `UTC` | `*/15 * * * *` | `next_after(2026-12-25T03:07:30.500Z)` | `2026-12-25T03:15:00.000Z` |  |
| PT11 | `UTC` | `*/15 * * * *` | `last_at_or_before(2026-12-25T03:07:30.500Z)` | `2026-12-25T03:00:00.000Z` |  |
| PT12 | `UTC` | `*/15 * * * *` | `last_interval(2026-12-25T03:07:30.500Z)` | from `2026-12-25T02:45:00.000Z` to `2026-12-25T03:00:00.000Z` |  |
| PT13 | `UTC` | `0 0 29 2 *` | `next_after(2096-02-29T00:00:00.000Z)` | `2104-02-29T00:00:00.000Z` | eight years ahead |
| PT14 | `UTC` | `0 0 29 2 *` | `last_at_or_before(2103-12-31T23:59:59.999Z)` | `2096-02-29T00:00:00.000Z` | almost eight years back |
| PT15 | `UTC` | `0 0 29 2 *` | `last_interval(2104-02-29T00:00:00.000Z)` | from `2096-02-29T00:00:00.000Z` to `2104-02-29T00:00:00.000Z` | an interval of eight years |
| PT16 | `Europe/Kyiv` | `0 3 * * *` | `next_after(2024-03-31T00:59:59.999Z)` | `2024-03-31T01:00:00.000Z` | just before the gap |
| PT17 | `Europe/Kyiv` | `0 3 * * *` | `next_after(2024-03-31T01:00:00.000Z)` | `2024-04-01T00:00:00.000Z` | at the first moment after the gap, which is the fire time |
| PT18 | `Europe/Kyiv` | `0 3 * * *` | `last_at_or_before(2024-03-31T00:59:59.999Z)` | `2024-03-30T01:00:00.000Z` |  |
| PT19 | `Europe/Kyiv` | `0 3 * * *` | `last_at_or_before(2024-03-31T01:00:00.000Z)` | `2024-03-31T01:00:00.000Z` |  |
| PT20 | `Europe/Kyiv` | `0 3 * * *` | `last_interval(2024-03-31T01:00:00.000Z)` | from `2024-03-30T01:00:00.000Z` to `2024-03-31T01:00:00.000Z` | 24 hours |
| PT21 | `Europe/Kyiv` | `0 3 * * *` | `last_interval(2024-04-01T00:00:00.000Z)` | from `2024-03-31T01:00:00.000Z` to `2024-04-01T00:00:00.000Z` | 23 hours |
| PT22 | `Europe/Kyiv` | `0 3 * * *` | `next_after(2024-10-27T00:00:00.000Z)` | `2024-10-28T01:00:00.000Z` | at the first 03:00: the second 03:00 is no fire time |
| PT23 | `Europe/Kyiv` | `0 3 * * *` | `next_after(2024-10-27T00:59:59.999Z)` | `2024-10-28T01:00:00.000Z` |  |
| PT24 | `Europe/Kyiv` | `0 3 * * *` | `last_at_or_before(2024-10-27T01:00:00.000Z)` | `2024-10-27T00:00:00.000Z` | at the second 03:00 |
| PT25 | `Europe/Kyiv` | `0 3 * * *` | `last_at_or_before(2024-10-27T01:30:00.000Z)` | `2024-10-27T00:00:00.000Z` | in the second pass |
| PT26 | `Europe/Kyiv` | `0 3 * * *` | `last_interval(2024-10-27T00:00:00.000Z)` | from `2024-10-26T00:00:00.000Z` to `2024-10-27T00:00:00.000Z` | 24 hours |
| PT27 | `Europe/Kyiv` | `0 3 * * *` | `last_interval(2024-10-28T01:00:00.000Z)` | from `2024-10-27T00:00:00.000Z` to `2024-10-28T01:00:00.000Z` | 25 hours |
| PT28 | `America/New_York` | `30 1 * * *` | `next_after(2024-11-03T05:45:00.000Z)` | `2024-11-04T06:30:00.000Z` | in the first pass, after 01:30 |
| PT29 | `America/New_York` | `30 1 * * *` | `next_after(2024-11-03T06:15:00.000Z)` | `2024-11-04T06:30:00.000Z` | in the second pass, before the second 01:30 |
| PT30 | `America/New_York` | `30 1 * * *` | `last_at_or_before(2024-11-03T06:30:00.000Z)` | `2024-11-03T05:30:00.000Z` | at the second 01:30 |
| PT31 | `America/New_York` | `30 1 * * *` | `last_at_or_before(2024-11-03T06:10:00.000Z)` | `2024-11-03T05:30:00.000Z` | in the second pass |
| PT32 | `America/New_York` | `30 1 * * *` | `last_interval(2024-11-03T06:45:00.000Z)` | from `2024-11-02T05:30:00.000Z` to `2024-11-03T05:30:00.000Z` |  |
| PT33 | `America/New_York` | `30 * * * *` | `next_after(2024-11-03T05:30:00.000Z)` | `2024-11-03T06:30:00.000Z` | round the clock: the second 01:30 is a fire time |
| PT34 | `America/New_York` | `30 * * * *` | `last_at_or_before(2024-11-03T06:29:59.999Z)` | `2024-11-03T05:30:00.000Z` |  |
| PT35 | `America/New_York` | `30 * * * *` | `last_at_or_before(2024-11-03T06:30:00.000Z)` | `2024-11-03T06:30:00.000Z` |  |
| PT36 | `America/New_York` | `30 * * * *` | `last_interval(2024-11-03T06:30:00.000Z)` | from `2024-11-03T05:30:00.000Z` to `2024-11-03T06:30:00.000Z` | between the two 01:30 |
| PT37 | `America/New_York` | `30 * * * *` | `next_after(2024-03-10T06:30:00.000Z)` | `2024-03-10T07:30:00.000Z` | 02:30 does not exist: the next is 03:30 |
| PT38 | `America/New_York` | `30 * * * *` | `last_at_or_before(2024-03-10T07:29:59.999Z)` | `2024-03-10T06:30:00.000Z` |  |
| PT39 | `America/New_York` | `30 * * * *` | `last_interval(2024-03-10T07:30:00.000Z)` | from `2024-03-10T06:30:00.000Z` to `2024-03-10T07:30:00.000Z` |  |
| PT40 | `America/New_York` | `* 1 * * *` | `next_after(2024-11-03T06:00:00.000Z)` | `2024-11-04T06:00:00.000Z` | every minute of 01:00 to 01:59, at the start of the second pass |
| PT41 | `America/New_York` | `* 1 * * *` | `last_at_or_before(2024-11-03T06:30:00.000Z)` | `2024-11-03T05:59:00.000Z` |  |
| PT42 | `America/New_York` | `0 2 * * *` | `next_after(2024-03-10T06:59:59.999Z)` | `2024-03-10T07:00:00.000Z` |  |
| PT43 | `America/New_York` | `0 2 * * *` | `last_at_or_before(2024-03-10T07:00:00.000Z)` | `2024-03-10T07:00:00.000Z` | the run of 02:00, which does not exist, fired at this moment |
| PT44 | `Australia/Lord_Howe` | `45 1 * * *` | `next_after(2024-04-06T14:45:00.000Z)` | `2024-04-07T15:15:00.000Z` | at the first 01:45 |
| PT45 | `Australia/Lord_Howe` | `45 1 * * *` | `last_at_or_before(2024-04-06T15:15:00.000Z)` | `2024-04-06T14:45:00.000Z` | at the second 01:45 |
| PT46 | `Australia/Lord_Howe` | `15 2 * * *` | `last_interval(2024-10-05T15:30:00.000Z)` | from `2024-10-04T15:45:00.000Z` to `2024-10-05T15:30:00.000Z` | 23 hours 45 minutes |
| PT47 | `Pacific/Apia` | `0 12 30 * *` | `last_at_or_before(2011-12-30T10:00:00.000Z)` | `2011-12-30T10:00:00.000Z` |  |
| PT48 | `Pacific/Apia` | `0 12 30 * *` | `last_at_or_before(2011-12-30T09:59:59.999Z)` | `2011-11-30T22:00:00.000Z` |  |
| PT49 | `Pacific/Apia` | `0 12 30 * *` | `last_interval(2011-12-30T10:00:00.000Z)` | from `2011-11-30T22:00:00.000Z` to `2011-12-30T10:00:00.000Z` |  |
| PT50 | `Pacific/Apia` | `0 12 * * *` | `last_interval(2011-12-30T22:00:00.000Z)` | from `2011-12-30T10:00:00.000Z` to `2011-12-30T22:00:00.000Z` | 12 hours |
| PT51 | `Asia/Kolkata` | `0 3 * * *` | `last_interval(2024-03-31T00:00:00.000Z)` | from `2024-03-29T21:30:00.000Z` to `2024-03-30T21:30:00.000Z` |  |
| PT52 | `Europe/Warsaw` | `0 3 * * *` | `last_interval(2024-12-10T02:00:00.000Z)` | from `2024-12-09T02:00:00.000Z` to `2024-12-10T02:00:00.000Z` | the sentence of the concept: the run of 03:00 on the 10th gets the interval from 03:00 on the 9th |
| PT53 | `Europe/Warsaw` | `0 3 * * *` | `last_interval(2024-03-31T01:00:00.000Z)` | from `2024-03-30T02:00:00.000Z` to `2024-03-31T01:00:00.000Z` | the same schedule on the day of the change to summer time: 23 hours |
| PT54 | `Europe/Warsaw` | `0 3 * * *` | `last_interval(2024-10-27T02:00:00.000Z)` | from `2024-10-26T01:00:00.000Z` to `2024-10-27T02:00:00.000Z` | and on the day of the change to winter time: 25 hours |
| PT55 | `Europe/Warsaw` | `30 2 * * *` | `next_after(2024-03-31T00:30:00.000Z)` | `2024-03-31T01:00:00.000Z` | 02:30 does not exist on 31 March: the first moment after the gap |
| PT56 | `Europe/Warsaw` | `30 2 * * *` | `last_at_or_before(2024-10-27T01:30:00.000Z)` | `2024-10-27T00:30:00.000Z` | at the second 02:30: the fire time is the first |
| PT57 | `UTC` | `0 0 * * *` | `next_after(1970-01-01T00:00:00.000Z)` | `1970-01-02T00:00:00.000Z` |  |
| PT58 | `UTC` | `0 0 * * *` | `last_at_or_before(1970-01-01T00:00:00.000Z)` | `1970-01-01T00:00:00.000Z` | the first moment of the range is a fire time |
| PT59 | `UTC` | `0 0 * * *` | `last_interval(1970-01-01T00:00:00.000Z)` | `None` | no fire time before it |
| PT60 | `UTC` | `0 0 * * *` | `last_interval(1970-01-02T00:00:00.000Z)` | from `1970-01-01T00:00:00.000Z` to `1970-01-02T00:00:00.000Z` |  |
| PT61 | `UTC` | `0 3 * * *` | `last_at_or_before(1970-01-01T02:59:59.999Z)` | `None` |  |
| PT62 | `UTC` | `0 3 * * *` | `last_at_or_before(1970-01-01T03:00:00.000Z)` | `1970-01-01T03:00:00.000Z` |  |
| PT63 | `UTC` | `0 3 * * *` | `last_interval(1970-01-01T12:00:00.000Z)` | `None` | one fire time only |
| PT64 | `UTC` | `0 3 * * *` | `last_interval(1970-01-02T03:00:00.000Z)` | from `1970-01-01T03:00:00.000Z` to `1970-01-02T03:00:00.000Z` |  |
| PT65 | `Asia/Kolkata` | `0 2 * * *` | `last_at_or_before(1970-01-01T12:00:00.000Z)` | `None` | 02:00 of 1 January 1970 in Kolkata is 20:30 UTC of the day before, which is before the range |
| PT66 | `Asia/Kolkata` | `0 2 * * *` | `next_after(1970-01-01T00:00:00.000Z)` | `1970-01-01T20:30:00.000Z` |  |
| PT67 | `UTC` | `0 0 1 1 *` | `next_after(3999-12-31T23:59:59.999Z)` | `4000-01-01T00:00:00.000Z` | `Timetable::end()` is a fire time |
| PT68 | `UTC` | `0 0 1 1 *` | `next_after(4000-01-01T00:00:00.000Z)` | `None` |  |
| PT69 | `UTC` | `0 0 1 1 *` | `next_after(9998-12-31T23:59:59.999Z)` | `None` | `Timestamp::MAX` |
| PT70 | `UTC` | `0 0 1 1 *` | `last_at_or_before(9998-12-31T23:59:59.999Z)` | `4000-01-01T00:00:00.000Z` |  |
| PT71 | `UTC` | `0 0 1 1 *` | `last_at_or_before(4000-01-01T00:00:00.000Z)` | `4000-01-01T00:00:00.000Z` |  |
| PT72 | `UTC` | `0 0 1 1 *` | `last_interval(9998-12-31T23:59:59.999Z)` | from `3999-01-01T00:00:00.000Z` to `4000-01-01T00:00:00.000Z` |  |
| PT73 | `UTC` | `0 3 * * *` | `next_after(3999-12-31T03:00:00.000Z)` | `None` | 03:00 of 4000-01-01 is after the end |
| PT74 | `UTC` | `0 3 * * *` | `last_at_or_before(9998-12-31T23:59:59.999Z)` | `3999-12-31T03:00:00.000Z` |  |
| PT75 | `UTC` | `0 0 29 2 *` | `next_after(3996-02-29T00:00:00.000Z)` | `None` | 29 February 4000 is after the end |

### 6.6 Workflow files

`F(top, extra)` is the file of 101, section 6.1: `"format: 1\nname: w\n"` + top + `"steps:\n  - id: a\n    run: echo\n    timeout: 1m\n"` + extra. Files are written as Rust string literals. “Faults” is what `validate` returns, as `Display` texts in order; “none” is the empty list. Zones are looked up on a system with the database (section 6.3).

| # | File | Faults |
| --- | --- | --- |
| DOC-1 | `F("schedule: {cron: \"0 3 * * *\", timezone: Europe/Warsaw, enabled: true}\n", "")`, the `schedule` block of the example of the concept without the fields of catch-up | none |
| DOC-2 | `F("schedule: {cron: \"*/15 * * * *\"}\n", "")` | none: no zone is written, so none is looked up |
| DOC-3 | `F("schedule: {cron: 0 3 * * *, timezone: UTC}\n", "")` | none |
| DOC-4 | `F("schedule: {cron: \"0 3 * * *\", timezone: europe/warsaw}\n", "")` | none |
| DOC-5 | `F("schedule: {cron: \"0\\t3 * * *\"}\n", "")`, a tab between the first two fields | none |
| DOC-6 | `F("schedule: {cron: not a cron, timezone: Nowhere/None}\n", "")` | `schedule.cron is not valid: the cron expression "not a cron" must have 5 fields (minute, hour, day of month, month, day of week) and has 3`, then `schedule.timezone is not valid: the time zone "Nowhere/None" is not in the time zone database of the system` |
| DOC-7 | `F("schedule: {cron: \"0 3 * * 7\", enabled: false}\n", "")` | `schedule.cron is not valid: the cron expression "0 3 * * 7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)` |
| DOC-8 | `F("schedule: {cron: \"0 3 * * *\", timezone: \"+02:00\"}\n", "")` | `schedule.timezone is not valid: the time zone "+02:00" is not in the time zone database of the system` |
| DOC-9 | `F("schedule: {cron: \"\", timezone: \"\"}\n", "")` | `schedule.cron is not valid: the cron expression "" must have 5 fields (minute, hour, day of month, month, day of week) and has 0`, then `schedule.timezone is not valid: the time zone "" is not in the time zone database of the system` |
| DOC-10 | `F("schedule: {cron: 5, timezone: 7}\n", "")`, which the reader gives as the texts `5` and `7` | `schedule.cron is not valid: the cron expression "5" must have 5 fields (minute, hour, day of month, month, day of week) and has 1`, then `schedule.timezone is not valid: the time zone "7" is not in the time zone database of the system` |
| DOC-11 | `F("schedule: {cron: \"a\\0b 1 2 3 4\", timezone: \"x\\u2028y\"}\n", "")`, a NUL in the expression and U+2028 in the zone | `schedule.cron is not valid: the cron expression "a\0b 1 2 3 4" has "a\0b" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15`, then `schedule.timezone is not valid: the time zone "x\u{2028}y" is not in the time zone database of the system` |
| DOC-12 | `F("schedule:\n  cron: \|\n    0 3 * * *\n", "")`, a block text, which ends with a line break | `schedule.cron is not valid: the cron expression "0 3 * * *\n" has "*\n" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15` |
| DOC-13 | `F("schedule: {cron: \"0 0 30 2 *\"}\n", "")` | `schedule.cron is not valid: the cron expression "0 0 30 2 *" names no date that exists, so it would never run` |

In DOC-12 the file holds a vertical bar after `cron:`; the backslash in front of it in the table is only there to keep the table whole.

`ORDER-S` shows the place among the faults of 101. It is this file:

```yaml
format: 1
name: w
vars: [A, A]
params:
  p: {type: choice, default: x}
schedule: {cron: "0 0 30 2 *", timezone: Mars/Olympus}
defaults: {timeout: 0s}
steps:
  - id: a
    run: echo
    needs: [b]
```

Its faults, in order:

1. `vars names the variable A more than once`
2. `the parameter p has the type choice and no choices`
3. `schedule.cron is not valid: the cron expression "0 0 30 2 *" names no date that exists, so it would never run`
4. `schedule.timezone is not valid: the time zone "Mars/Olympus" is not in the time zone database of the system`
5. `defaults.timeout is 0s, and a timeout is at least 1s`
6. `a: needs names b, and the workflow has no step with that id`

The cut. `SCHED` is the line `schedule: {cron: "61 * * * *", timezone: Mars/Olympus}`, whose two faults are `schedule.cron is not valid: the cron expression "61 * * * *" has "61" in the minute field, which takes 0 to 59` and `schedule.timezone is not valid: the time zone "Mars/Olympus" is not in the time zone database of the system`.

- `CUT-A` is the text `"format: 1\nname: w\n"` + `SCHED` + `"\ndefaults: {timeout: 1m}\nsteps:\n"` + the 101 lines `"  - {id: u<i>, run: echo, needs: [nope]}\n"` for i from 0 to 100. Its faults are 101 entries: the two faults of `SCHED`, then `more than 100 faults were found, and only the first 100 are listed`, then `u<i>: needs names nope, and the workflow has no step with that id` for i from 0 to 97.
- `CUT-B(n)` is the text `"format: 1\nname: w\nparams:\n"` + the n lines `"  p<iii>: {type: choice, default: x}\n"`, where iii is the number from 0 to n − 1 in three digits, + `SCHED` + `"\ndefaults: {timeout: 0s}\nsteps:\n  - id: a\n    run: echo\n"`. Each parameter gives `the parameter p<iii> has the type choice and no choices`, and the step has no fault.
  - `CUT-B(100)` has 101 entries: the 100 faults of the parameters, then `more than 100 faults were found, and only the first 100 are listed`. The faults of `SCHED` are cut.
  - `CUT-B(99)` has 101 entries: the 99 faults of the parameters, then the fault of `schedule.cron`, then `more than 100 faults were found, and only the first 100 are listed`. The fault of the zone is cut.
  - `CUT-B(98)` has 101 entries: the 98 faults of the parameters, the two faults of `SCHED`, then `more than 100 faults were found, and only the first 100 are listed`. `defaults.timeout is 0s, and a timeout is at least 1s` is cut.

Two files do not read, which is the business of 100 and is shown only to mark the border: `F("schedule: {timezone: UTC}\n", "")` (`the field cron is missing`) and `F("schedule: {cron: \"0 3 * * *\", catchup: true}\n", "")` (`the field catchup belongs to catch-up, which this version of Pero does not have`).

### 6.7 What the library accepts and does on its own (not a statement)

This section explains D3 and D11. Nothing in it is tested.

**The parser.** `croner` 5.1.2, with seconds and years switched off, still accepts `@daily`, `@hourly` and `@yearly`; `MON`, `mon-fri` and `JAN`; `7` for Sunday; `?`; `L`, `15W`, `LW`, `1#2` and `5L`; `+1`; `*,5`; `*/60`, `*/90` and `0-10/11`; `5-5/1`; an expression that never fires (`0 0 30 2 *`); a text that ends with a line break; and U+00A0 as a separator. With its default settings it also accepts six and seven fields. All of these are refused by C1 to C9 before the library is asked.

**The search on zoned date-times.** `croner` sorts an expression into “fixed time” or “interval” by one of three settings, and treats a gap and an overlap by that sort. Compared with section 5.5 over every change of offset from 1972 to 2037 in 25 zones and 22 expressions (39,930 windows, 21,955,706 fire times):

| Expression | Setting of `croner` | What its first difference from section 5.5 shows, and in how many windows it differs |
| --- | --- | --- |
| `0 2,14 * * *` | `SingleValue` (the default) | It fires in both passes of an overlap: 476 windows |
| `* 0-22 * * *`, `*/20 1-3 * * *` | `SingleValue`, `NoWildcard` | It fires in both passes of an overlap: 682 and 725 windows |
| `0 */2 * * *`, `30 0-3 * * 6,0` | `SingleValue`; the first also `NoWildcard` | It skips the run whose time is in a gap: 855 and 1,233 windows |
| `* * * * *`, `*/15 * * * *`, `0 * * * *`, `30 * * * *`, `7 * * * *`, `*/30 * 28-31 3,10 *` | `All` | It fires once in an overlap and adds a run at the end of a gap: every window with a change |
| `0 12 30 * *` in `Pacific/Apia` (2011-12-30), `45 23 31 12 *` in `Pacific/Kiritimati` (1994-12-31), `0 1 */2 * 1` in `Pacific/Kwajalein` (1993-08-21) and, in a run of its own, `30 23 30 3 *` in `America/Nuuk` (2024-03-30) | all three | It skips the run when the first moment after the gap lies on a date that the expression does not name: one window each |

So no setting gives the rule. An expression with one minute and one hour, and one that runs round the clock, come out the same under the default setting; the construction of section 9 gives them through one path with all the others. That construction and the brute force walk agreed in every one of the windows.

## 7. Tests

- The acceptance tests are one new test binary, `tests/acceptance/tests/workflow_cron/`, with a `main.rs` as the other folders have. They call the interface of section 4, `pero_workflow::validate`, `pero_workflow::check_bytes` and `pero_workflow::parse` in process. They start no `pero` process and use no clock, no temporary folder, no network and no harness of 020.
- The manifest needs no line: `tests/acceptance/Cargo.toml` already lists `pero-workflow` and `pero-contracts`, and Cargo finds the new folder by itself. The acceptance test author does not touch `Cargo.lock`. No frozen file of another task changes.
- **Moments are written out.** Every moment of a test is a text in the form of `Timestamp`, read with `str::parse`. No test reads the system time, the zone of the machine or `TZ`, and none sets a variable of the environment. A moment that is not in a table is computed from one that is, in whole milliseconds, with `Timestamp::as_unix_millis` and `Timestamp::from_unix_millis`.
- **Zones.** The tests use `UTC` and nine zones of the database: `Europe/Warsaw`, `Europe/Kyiv`, `Europe/London`, `America/New_York`, `Australia/Lord_Howe`, `America/Sao_Paulo`, `Asia/Kolkata`, `Pacific/Apia` and `Africa/Monrovia`. Every expected moment in one of the nine lies between 1970 and the end of 2025, in years whose rules are settled; moments after 2025 are used with `UTC` only. The values hold for every release of the IANA database from 2022b on, the first that has the name `Europe/Kyiv`; the design machine has 2026f.
- **A zone that the machine lacks fails the test.** One helper makes every zone of a test, and when `Zone::named` refuses a name of the list above it panics with a text that names the zone and says that the tests need the IANA time zone database, 2022b or newer (the package `tzdata` on Linux). No test skips, none returns early, and none prints when it passes. The Linux runner and the Mac of the loop have the database: the merged tests of 131 already look up `Europe/Berlin` and `America/New_York` on both.
- `ZoneError::NoDatabase` cannot be reached from outside on a machine with a database. Its `Display` text is tested on a value built by hand; that the lookup returns it is a unit test, through a private function that takes a `jiff::tz::TimeZoneDatabase` and is given `TimeZoneDatabase::none()`.
- **The windows.** For a window of section 6.4 with the rows r1 to rn, a test checks: `next_after(S)` is r1; `next_after(ri)` is the next row, and after rn it is `None` or later than U; `last_at_or_before(ri)` is ri; `last_at_or_before(ri − 1 ms)` is the row before, for i from 2; `last_at_or_before(U)` is rn; `last_interval(ri)` starts at the row before and ends at ri, for i from 2. A window with a row “a to b: each m minutes” gets its list from the rows that are written and that distance, and the test also compares the number of rows with the number in the heading.
- A test gets a `Schedule` from `pero_workflow::parse` on a text and never from a struct literal, so a new field of the contract type breaks no frozen test (101, section 7). It never matches on `ValidationError` without a `_` arm.
- Every error of every acceptance case is also checked by one helper against M3 and M4 and G6: the length, no control character, U+2028 or U+2029, a lower-case first letter, no full stop at the end, and `source()` is `None`.
- No test measures time. That a search ends is shown by its result (UTC-9, UTC-10, PT13 to PT15, the last rows of section 6.5).
- The unit tests of the crate cover what cannot be reached from outside: `NoDatabase`; that every expression of section 6.1 is taken by the cron library, so `Unsupported` is not returned; the brute force comparison of section 9 around the changes of 2024; the backlog case of 101 (section 12); and what replaces `a_schedule_gives_no_fault_yet`.

## 8. Dependencies

`crates/pero-workflow/Cargo.toml` gains two lines, both from `[workspace.dependencies]`, with the features that the list gives and no other:

```toml
croner = { workspace = true }
jiff = { workspace = true }
```

- `jiff` (workspace: 1.1, features `std` and `tzdb-zoneinfo`; 1.1.1 in the lock file): the local time of a moment, the moments of a local time, the changes of offset of a zone and the lookup of a zone in the database of the system. `pero-contracts` and `pero-config` already use it, so it adds no package.
- `croner` (workspace: 5.1, features `std` and `jiff`; 5.1.2 in the local registry): the search for the next and the previous named date-time in the calendar (D11). This task is its first user.
- `Cargo.lock` gains two packages, `croner` 5.1.2 and `chrono` 0.4.46, and the entry of `pero-workflow` gains `croner` and `jiff`. `chrono` is an optional dependency of `croner` that the lock file records and no build compiles: no crate turns the feature on, `cargo tree -i chrono` prints nothing, and the build folder of the prototype holds no `chrono`.
- The size: a release build of a small program that uses the zone functions of `jiff` grows by 97 KB when it also reads an expression with `croner` and searches the calendar in both directions (985,392 against 888,112 bytes; 85 KB when both are stripped), on macOS for arm64.
- No other crate. No copy of the time zone database (D7).

## 9. Implementation notes

These are advice; the statements of section 5 decide.

- **The dialect.** Split the text at spaces and tabs, drop empty parts, and read each field into a set of bits: 60 for the minute fit a `u64`. Read a number with a function that returns “not a number”, “a value” or “too large”, so that a hundred digits overflow nothing. The order of E1 falls out of reading the form of an entry first, then its two ends, then their order, then the step.
- **The canonical text.** For the library write each field as `*` when its set is full and as the ascending list of its values otherwise (`0,15,30,45 * * * *`), and parse it with `CronParser::builder().seconds(Seconds::Disallowed).year(Year::Disallowed).build()`. A full set written as `*` makes the library apply the day rule C8 as the dialect means it. If the library refuses the text, return `Unsupported`; do not unwrap.
- **Moments.** `pero_contracts::Timestamp` converts into `jiff::Timestamp` with `From` and back with `TryFrom`. Cut the argument to whole seconds first (`truncated_to_seconds`): every fire time is a whole second, so the cut changes no answer in either direction.
- **The search in the calendar** is `Cron::find_next_occurrence` and `Cron::find_previous_occurrence` on a `jiff::civil::DateTime`. On that type the library resolves every time as existing once, so none of its handling of gaps runs. An `Err` of the search is “no fire time”.
- **Times of day.** The moment of a named local date-time X: ask the zone for X (`TimeZone::to_ambiguous_timestamp`). When X exists once or twice, take the earlier moment. When X is in a gap, walk the changes of offset after the earlier candidate (`TimeZone::following`) and take the first change at which the local time is at or after X.

  ```rust
  fn next(&self, after: jiff::Timestamp) -> Option<jiff::Timestamp> {
      let mut x = self.zone.to_datetime(after);
      loop {
          x = self.calendar_next(x, false)?;   // the next named local date-time after x
          let moment = self.moment(x)?;
          if moment > after {
              return Some(moment);
          }
          // In the second pass of an overlap the named times of the first pass come again; pass them.
      }
  }

  fn last(&self, at: jiff::Timestamp) -> Option<jiff::Timestamp> {
      let x = self.calendar_previous(self.zone.to_datetime(at), true)?;
      let mut found = self.moment(x)?;
      // In the second pass a later local time may already have fired in the first.
      while let Some(next) = self.next(found) {
          if next > at {
              break;
          }
          found = next;
      }
      Some(found)
  }
  ```

- **Round the clock.** Between two changes of offset the local time is UTC plus one offset, so the search in the calendar can run on that stretch alone:

  ```rust
  fn next(&self, after: jiff::Timestamp) -> Option<jiff::Timestamp> {
      let (mut t, mut inclusive) = (after, false);
      loop {
          let offset = self.zone.to_offset(t);
          let end = self.zone.following(t).next().map(|change| change.timestamp());
          let x = self.calendar_next(offset.to_datetime(t), inclusive)?;
          let candidate = offset.to_timestamp(x).ok()?;
          match end {
              Some(end) if candidate >= end => (t, inclusive) = (end, true),
              _ => return Some(candidate),
          }
      }
  }
  ```

  The search backwards mirrors it with `TimeZone::preceding`: the start of the stretch of t is the last change at or before t, and a candidate before that start sends the search to the second before it.
- **The range.** Return `None` for an argument at or after the end before searching, cut an argument of the backward search to the end, and drop a result outside the range.
- **The zone.** `Zone::named`: `UTC` first; then `jiff::tz::db().get(name)`; a zone with `iana_name()` is the answer; otherwise `NoDatabase` when `jiff::tz::db().is_definitively_empty()` and `Unknown` if not. Write the lookup as a private function that takes the database, so that the unit test can pass `TimeZoneDatabase::none()`.
- **The brute force comparison** for the unit test: walk UTC in steps of one minute over the two days around a change; for a schedule round the clock a minute is a fire time when its local time is named; for a schedule of times of day keep the latest local time seen so far, and a minute is a fire time when its local time is later than that and a named local time lies after the latest seen and at or before the new one. It uses `TimeZone::to_datetime` only.
- **`validate`.** The two checks go where the comment of 101 stands, between the loop over the parameters and the default timeout. Both new variants need an arm in `step()`, which has no `_` arm; `message()` and `finding()` need no change.
- `thiserror` writes the texts of M1 with `quoted(.cron)` and the other fields, as the variants of 101 do. The field `error` of the two new variants must not be named `source` and must carry no `#[source]` or `#[from]`.

## 10. Notes for other tasks

- **210.** R1 to R9 are yours. Three more points. First, a workflow that names no zone gets the zone of its space from `pero-config` as a text; pass it to `Timetable::of`. Second, D14: the interval is a function of the schedule in force at the moment of the call. After a change of `cron` or `timezone` the next run covers the time from the previous fire time of the new schedule, which can overlap the last interval on file or leave time between them; whether you join it to the file is yours to decide and to record (A13). Third, the concept’s “most recent missed run” is the run of `last_at_or_before(now)` when the last interval file ends before that moment.
- **220, 221, 222.** R1, R10 and R11. Nothing to call beside `check_bytes`. The reload gate keeps an accepted workflow whose zone later disappears; say in your design how its fault of R2 reaches the user, since no file changed.
- **156.** Once this task is merged, `check_bytes` reports a bad `schedule`. The example file of the stub tests has `0 3 * * *` in `Europe/Warsaw`, which is valid on a system with the database.
- **131 and the person.** The zone rule is shared (D6, A7), and so is its one soft spot: on Debian and Ubuntu the folder of the database holds `localtime`, a link to the zone of the machine, and the lookup of `jiff` takes a link as a zone. So `timezone: localtime` is accepted there, in a workflow and in a space file, and means the zone of the machine (A8). Refusing it is one line in each of the two tasks.
- **The contracts owner**, P3: a `const` constructor of `Timestamp` that returns an `Option`, or a constant for a round date, would let a crate hold a `Timestamp` constant (D18). The comment of `Schedule::cron` in `pero-contracts` says “A cron expression”; it could name the dialect of this task.
- **300 and 232.** A system without the time zone database runs only schedules in `UTC` (D7). An installation on a minimal image needs the package `tzdata`; the README and `pero install` should say so.
- **Whoever upgrades `croner` or `jiff`.** The acceptance tests of this task fix the fire times, so an upgrade runs them. The dialect does not depend on `croner` (C11); `Unsupported` is how a change of its parser would show.

## 11. Files this task may touch

- `crates/pero-workflow/Cargo.toml` and `crates/pero-workflow/src/**`
- `Cargo.lock`, for the two packages and the two lines of section 8 only
- `tasks/102-workflow-cron/**`
- `docs/open-questions.md`, the section `## 102-workflow-cron` only
- By the acceptance test author: `tests/acceptance/tests/workflow_cron/**`, all new
- By the designer, done with this design (section 12): one sentence and one line at the top in each of `tasks/101-workflow-validate/spec.md` and `tasks/101-workflow-validate/test-cases.md`, and two empty lines in `docs/open-questions.md`

Nothing else is needed: no other manifest, no other crate, no contract and no frozen test.

## 12. The backlog of 101

The board asks this task to take up the four P3 findings of `tasks/101-workflow-validate/code-review-1.md`.

1. **Finding 1, a missing test.** No test fixes that a list that is too long is still reported once the group of the commands is full (`validate.rs`, the loop over the five lists). The developer of this task adds the unit test of the review: `defaults: {timeout: 1m}`, 101 steps `{id: u<i>, run: echo, needs: [nope]}`, `on_success` with one sound command and `on_failure` with 101 commands give 101 entries: `on_failure has 101 commands, and a list of commands has at most 100`, then `more than 100 faults were found, and only the first 100 are listed`, then the fault of `u0` to `u98`. The merged code gives exactly this (run in the prototype). It is a unit test, not an acceptance test, so no frozen file changes.
2. **Finding 2, the doc link.** The developer writes the link in the crate text of `lib.rs` as ``[`validate()`]``, and the crate text gets the sentences of this task in the same pass.
3. **Finding 3, the empty line** in `docs/open-questions.md`. The finding is about the end of the section of 101, which was followed directly by `## 121-wrapper-logs`, the heading that the board names. Since the review the section of 114 was put between the two. The designer added both empty lines with this design, before `## 114-state-history` and before `## 121-wrapper-logs`, since the file is open for the section of this task anyway. Twelve other headings of that file have no empty line before them either; they stand between the sections of other tasks and are left as they are (`notes.md`).
4. **Finding 4, two sentences of the documents of 101**: corrected by the designer with this design, as the designer of the same crate. M4 of the specification says 349 where it said 346 (X7), and case 163 of the test cases names `EXAMPLE` of 011 where it named the `schedule` block of the concept, and points to the cases of this task that replace it. Each of the two documents also got one line at its top that points to section 5.10 of this specification. No statement of 101 was changed in place beyond these; the changes of section 5.10 take effect with the approval of this specification.

## 13. Split

None. The task is three small modules (a parser of about 150 lines, a zone lookup of about 40 and the fire times of about 200), two variants and their tests, about as large as 101, and fits one pull request. Validation without the fire times would freeze a dialect that nobody had evaluated, so the two stay together.

## 14. Assumptions

Each is also in `docs/open-questions.md`, under `## 102-workflow-cron`. Those marked “for the person” change what a user sees and are cheap to change before the acceptance tests are frozen.

- A1, for the person. The dialect is five fields with numbers, lists, ranges and steps (C1 to C5) and nothing else: no seconds and years, no `@daily`, no names of months and days, no `7` for Sunday, no `?`, `L`, `W` and `#`. The concept shows one expression, `0 3 * * *`. Adding names or `7` later breaks no accepted workflow; taking something away would.
- A2. Inside the dialect the strict reading is taken: `*` and `*/n` are a whole field; a step needs a range and must name at least two values (`*/60` and `5/10` are refused); a range does not wrap (`22-2` is refused).
- A3. An expression that names no date that exists (`0 0 30 2 *`) is a fault of the file and not a schedule that never fires.
- A4, for the person. When the day of month and the day of week are both restricted, a date is named when either names it, as POSIX `crontab` has it; and “restricted” is judged by the values, so `0 0 1-31 * 1` means the Mondays.
- A5, for the person. A schedule fires by elapsed time exactly when its hour field names all 24 hours; every other schedule fires each named time once, moved out of a gap and not repeated in an overlap (D8, D9). The concept gives the rule for “the scheduled time” and says nothing of hourly schedules. Other borders were possible: the one of `croner` (one minute and one hour), under which `0 3,15 * * *` would lose its run in a gap, or the one of Vixie cron (a `*` in the minute or the hour field).
- A6. A named time in a gap fires at the first moment after the gap also when that moment lies on a date that the expression does not name (D10).
- A7. Zone names follow 131: `UTC` or a name of the database of the system, in any case; no offsets, no rule strings; old names and links are accepted where the system has them (Z9).
- A8, for the person. `localtime`, where the folder of the database holds it, is accepted and means the zone of the machine, here and in 131 (section 10).
- A9. No copy of the time zone database is in the binary; without the database of the system only `UTC` is known (D7).
- A10. `schedule.cron` is judged also when `enabled` is false; `schedule.timezone` is judged only when it is written (D17).
- A11. A zone is judged against the database of the machine that runs the check. A workflow that one machine accepted can be refused on another, and an accepted workflow whose zone disappears keeps its version and has no timetable until the zone is back (R2, R11).
- A12. Fire times end at `4000-01-01T00:00:00.000Z` (D12).
- A13, for the person. The interval of a run is a function of the schedule in force: after a change of the expression or of the zone the next interval starts at the previous fire time of the new schedule, and a workflow that never ran gets the interval it would have had (D14). 210 decides whether it joins that to the last interval file.
- A14, for the person. `croner` stays, as `CLAUDE.md` decides, and is used for the search in the calendar only; its own handling of time zones is not used, because it differs from the concept (section 6.7) and can panic. With the five sets at hand that search would be about 80 lines of Pero’s own, while `croner` adds 97 KB to the binary and two entries to the lock file for it. Dropping it would change a technical decision of `CLAUDE.md` and is not done here.
- A15. Only spaces and tabs separate fields. A text that ends with a line break, as a block text of YAML does, is refused (DOC-12).
- A16. The wording of the messages of M1.
