# 010-contracts-foundation: test cases

Design pass 1, iteration 2. The statement numbers refer to `spec.md`, section 6, and K1 to K5 to section 4.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/` from the specification.
- **U**: unit test next to the code, written by the developer.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. A scratch file that a command needs goes under `target/` of the worktree, which git ignores, or into the system temp directory, never elsewhere in the source tree. Nothing is deleted with `rm`.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree. There is no pull request at that step.

Every expected value below was checked against a throwaway implementation of the interface.

Conventions for the tests: `ts("…")` stands for `"…".parse::<Timestamp>().unwrap()`, and `T0` for `ts("2026-12-25T03:00:00Z")`. A future is polled by hand with a `std::task::Context` built from a waker that counts its wake-ups (a type that implements `std::task::Wake`); no async runtime is needed. Root files are found from `env!("CARGO_MANIFEST_DIR")` of the acceptance crate, two folders up.

## Skeleton

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports from the crate root `Clock`, `ManualClock`, `SharedClock`, `Sleep`, `FormatVersion`, `FormatVersionError`, `ContentHash`, `ContentHashError`, `NameError`, `RunId`, `RunIdError`, `SpaceName`, `StepId`, `WorkflowName`, `check_name`, `Duration`, `DurationError`, `Interval`, `IntervalError`, `Timestamp`, `TimestampError`, and the modules `api`, `state`, `workflow`; it reads `pero_contracts::ids::MAX_NAME_LEN` | It compiles, and `MAX_NAME_LEN == 64` | K4 | A |
| 2 | The local diff between main and the task branch (`git diff main...HEAD`) | Read `src/workflow/mod.rs`, `src/state/mod.rs`, `src/api/mod.rs`, and `src/lib.rs` with its crate documentation | Each placeholder holds one documentation comment that names its owning task and nothing else; the crate documentation states rules K1 to K3; `src/lib.rs` declares the eight modules in the order of K4 and re-exports exactly the names of K4 | K1, K2, K3, K4, K5 | R |

## Format version

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | None | `FormatVersion::new(0)`, `new(1)`, `new(u32::MAX)` | `Err(FormatVersionError::Zero)`; `Ok` equal to `V1` with `get() == 1`; `Ok` with `get() == u32::MAX` | F1, F2 | A |
| 4 | `v2 = new(2)` | `V1.check_supported(V1)`, `V1.check_supported(v2)`, `v2.check_supported(V1)` | `Ok(())`, `Ok(())`, `Err(Unsupported { found: 2, newest: 1 })` | F3 | A |
| 5 | None | Compare `new(1)` and `new(2)`; print `V1` and `new(u32::MAX)` | `new(1) < new(2)`; `"1"` and `"4294967295"` | F4 | A |
| 6 | None | `serde_json::to_string(&V1)`; `serde_json::from_str::<FormatVersion>` of `1` and `7` | The text `1`, a JSON number without quotes; `V1`; a version with `get() == 7` | F5 | A |
| 7 | None | `serde_json::from_str::<FormatVersion>` of `0`, `-1`, `1.0`, `4294967296`, `"1"`, `null`, `true` | Each is an error; for `0` the message contains `format version 0 is not valid: versions start at 1` | F5 | A |
| 8 | A struct with `#[serde(deny_unknown_fields)]` and one field `format: FormatVersion` | `serde_saphyr::from_str` of `format: 1` and of `format: 0` | The first reads `V1`; the second is an error whose message contains `format version 0 is not valid` | F5 | A |
| 9 | None | `schemars::schema_for!(FormatVersion)` | The root has `type` `integer`, `minimum` 1, `maximum` 4294967295 and `title` `FormatVersion` | G5 | A |

## Names

Cases 10 to 19 run for `WorkflowName`, `StepId` and `SpaceName` unless a row names one type. Their `what` texts are `workflow name`, `step id` and `space name`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | None | `new` with `portal-export`, `a`, `0`, `a_b-c`, `9lives`, `system`, and 64 times `a` | Each is `Ok`, and `as_str()` equals the input | N1, N3, N4 | A |
| 11 | None | `new("")` | `Err(NameError::Empty { what })` with the `what` of the type | N2, N3 | A |
| 12 | None | `new` with 65 times `a`; 65 times `A`; 65 times `é`; 33 times `é` | `TooLong` for the first three, with `value` equal to the input; `InvalidCharacter { character: 'é', position: 0, .. }` for the last, which is 66 bytes but 33 characters | N2 | A |
| 13 | None | `new` with `Fetch`, `-a`, `_a`, `a.b`, `a b`, `a/b`, `abé`, `portal export`, `..`, and `a` followed by a line feed | `InvalidCharacter` with `('F', 0)`, `('-', 0)`, `('_', 0)`, `('.', 1)`, `(' ', 1)`, `('/', 1)`, `('é', 2)`, `(' ', 6)`, `('.', 0)`, `('\n', 1)`, each with `value` equal to the input | N1, N2 | A |
| 14 | None | `check_name("pool name", "")`, `check_name("pool name", "browsers")`, `check_name("pool name", "Browsers")` | `Err(Empty { what: "pool name" })`; `Ok(())`; `Err(InvalidCharacter { what: "pool name", character: 'B', position: 0, .. })` | N2 | A |
| 15 | `n = new("portal-export")` | `n.to_string()`, `"portal-export".parse()`, `n.as_ref()`, `n.clone().into_string()`; compare `new("a")` with `new("b")` and `new("a")` with `new("a-")` | `portal-export`; a value equal to `n`; `portal-export`; `portal-export`; `a < b` and `a < a-` | N4, G1 | A |
| 16 | None | `serde_json::to_string` of `new("portal-export")`; `serde_json::from_str` of `"portal-export"`, `"Bad"`, `5`, `true`, `null`, `[]`, `{}` | `"portal-export"` with the quotes; an equal value; an error whose message contains the `Display` text of the matching `NameError`; errors for the other five | G2 | A |
| 17 | A `BTreeMap<StepId, u8>` with `fetch` → 1 and `decide` → 2 | `serde_json::to_string`; read it back; `get("fetch")`; read `{"Fetch":1}`; `serde_saphyr::from_str` of a mapping with `fetch: 1` and `decide: 2` | `{"decide":2,"fetch":1}`; an equal map; `Some(&1)`; an error; a map equal to the first | G3 | A |
| 18 | None | `schemars::schema_for!` of the three types | The root has `type` `string` and `pattern` `^[a-z0-9][a-z0-9_-]{0,63}$`, and `title` equal to the type name | G5 | A |
| 19 | None | `StepId::new("Fetch").unwrap_err().to_string()` | `the step id "Fetch" has the character 'F' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit` | N2 | A |

## Run id

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | None | `RunId::new(T0, 942_734).to_string()` | `2026-12-25T03-00-00Z_k7f2`, 25 characters | R1, R2 | A |
| 21 | None | `RunId::new(Timestamp::UNIX_EPOCH, e).suffix()` for `e` = 0, 35, 36, 1_679_615, 1_679_616, `u32::MAX` | `0000`, `000z`, `0010`, `zzzz`, `0000`, `41z3` | R2 | A |
| 22 | None | `id = RunId::new(ts("2026-12-25T03:00:00.999Z"), 0)` | `id.as_str()` is `2026-12-25T03-00-00Z_0000`; `id.start() == T0` | R2, R4 | A |
| 23 | None | `RunId::new(Timestamp::UNIX_EPOCH, 0)` and `RunId::new(Timestamp::MAX, 0)` | `1970-01-01T00-00-00Z_0000` and `9998-12-31T23-59-59Z_0000` | R2 | A |
| 24 | None | `id = "2026-12-25T03-00-00Z_k7f2".parse::<RunId>()` | `Ok`; `start() == T0`; `suffix()` is `k7f2`; `as_str()`, `as_ref()` and `to_string()` give the input; it equals `RunId::new(T0, 942_734)` | R3, R4, G1 | A |
| 25 | None | Parse the empty string; `2026-12-25T03:00:00Z_k7f2`; `2026-12-25T03-00-00Z_K7F2`; `2026-12-25T03-00-00Z_k7f`; `2026-12-25T03-00-00Z_k7f22`; `2026-12-25T03-00-00Z-k7f2`; `2026-12-25T03-00-00_k7f2`; `2026-12-25t03-00-00z_k7f2`; `2026-12-25T03-00-00Z_k7f2` with a space in front; `../../../etc/passwd_______` | Each is `Err(RunIdError::Malformed { value })` with `value` equal to the input | R3 | A |
| 26 | None | Parse `2026-02-30T03-00-00Z_k7f2`, `2026-13-01T03-00-00Z_k7f2`, `2026-12-25T24-00-00Z_k7f2`, `2026-12-25T03-00-60Z_k7f2`, `1969-12-31T23-59-59Z_k7f2`, `9999-01-01T00-00-00Z_k7f2` | Each is `Err(RunIdError::InvalidTime { value })` with `value` equal to the input | R3 | A |
| 27 | Ids `2026-12-25T03-00-00Z_zzzz`, `2026-12-25T03-00-01Z_0000`, `2026-12-25T03-00-01Z_000a` | Sort them | The order as listed | R5 | A |
| 28 | `id` of case 24 | `serde_json::to_string(&id)`; read it back; read `"2026-12-25T03:00:00Z_k7f2"` and `7`; read `{"2026-12-25T03-00-00Z_k7f2":1}` as `BTreeMap<RunId, u8>`; `schemars::schema_for!(RunId)` | The text in quotes; an equal id; two errors, the first with a message that contains the `Display` text of `RunIdError::Malformed`; a map with one entry; `type` `string` and the `pattern` of G5 | G2, G3, G5 | A |
| 29 | None | Parse eleven times `é` followed by `_k7` (25 bytes, 14 characters) as `RunId` | `Err(Malformed)`, no panic | G4, R3 | A |

## Content hash

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | None | `ContentHash::of(b"abc").to_string()` and `ContentHash::of(b"").to_string()` | `sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` and `sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | H1, H2 | A |
| 31 | None | Compare `of(b"abc")` with `of(b"abc")` and with `of(b"abc\n")` | Equal; not equal | H1 | A |
| 32 | `h = of(b"abc")`, `x` = its 64 digits | Parse `h.to_string()`; parse the empty string, `sha256:`, `x` without the prefix, `SHA256:` + `x`, `md5:` + `x`, `sha256:` + `x` without its last digit, `sha256:` + `x` + `0`, `sha256:` + `x` with the first digit as `B`, `sha256:` + `x` with the last digit as `g`, a space + `sha256:` + `x` | The first is `Ok` and equal to `h`; each of the others is `Err(ContentHashError::Malformed { value })` with `value` equal to the input | H3, G1 | A |
| 33 | `h = of(b"abc")` | `serde_json::to_string(&h)`; read it back; read `"abc"` and `1`; `schemars::schema_for!(ContentHash)` | The text in quotes; an equal hash; two errors; `type` `string` and `pattern` `^sha256:[0-9a-f]{64}$` | G2, G5 | A |

## Timestamp

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 34 | None | Parse `2026-12-25T03:00:00Z`, `2026-12-25T03:00:00.123Z`, `2026-12-25T03:00:00.000Z`, `2024-02-29T12:00:00Z`, `1970-01-01T00:00:00Z`, `9998-12-31T23:59:59.999Z`; take `as_unix_millis()` | 1_798_167_600_000; 1_798_167_600_123; 1_798_167_600_000; 1_709_208_000_000; 0; 253_370_764_799_999, equal to `Timestamp::MAX` | T4, T7 | A |
| 35 | None | Print `from_unix_millis` of 1_798_167_600_000, 1_798_167_600_123 and 7, and `UNIX_EPOCH` and `MAX` | `2026-12-25T03:00:00.000Z`, `2026-12-25T03:00:00.123Z`, `1970-01-01T00:00:00.007Z`, `1970-01-01T00:00:00.000Z`, `9998-12-31T23:59:59.999Z`; each 24 characters | T3 | A |
| 36 | None | `from_unix_millis` of 0, 253_370_764_799_999, -1, 253_370_764_800_000, `i64::MIN`, `i64::MAX` | `Ok` equal to `UNIX_EPOCH`; `Ok` equal to `MAX`; `Err(MillisOutOfRange { millis })` with the input for the other four | T1, T2 | A |
| 37 | None | Parse the empty string; `2026-12-25T03:00:00`; `2026-12-25 03:00:00Z`; `2026-12-25t03:00:00z`; `2026-12-25T03:00:00+00:00`; `2026-12-25T03:00Z`; `2026-12-25T03:00:00.1Z`; `2026-12-25T03:00:00.12Z`; `2026-12-25T03:00:00.1234Z`; `2026-12-25T03:00:00,000Z`; `2026-1-25T03:00:00Z`; `2026-12-25T03:00:00Z` with a space in front; the same with a line feed at the end; `２０２６-12-25T03:00:00Z` with full-width digits | Each is `Err(TimestampError::Malformed { value })` with `value` equal to the input | T4 | A |
| 38 | None | Parse `2026-02-30T00:00:00Z`, `2026-13-01T00:00:00Z`, `2026-00-10T00:00:00Z`, `2026-01-00T00:00:00Z`, `2026-12-25T24:00:00Z`, `2026-12-25T03:60:00Z`, `2026-12-25T03:00:60Z` | Each is `Err(TimestampError::InvalidDate { value })` | T5 | A |
| 39 | None | Parse `2024-02-29T00:00:00Z`, `2000-02-29T00:00:00Z`, `2025-02-29T00:00:00Z`, `2100-02-29T00:00:00Z` | `Ok`, `Ok`, `InvalidDate`, `InvalidDate` | T5 | A |
| 40 | None | Parse `1969-12-31T23:59:59Z`, `0000-01-01T00:00:00Z`, `9999-01-01T00:00:00Z`, `9999-12-31T23:59:59Z`; then `9999-02-30T00:00:00Z` and `1969-02-30T00:00:00Z` | `Err(TimestampError::OutOfRange { value })` for the first four; `InvalidDate` for the last two, because the date check comes first | T6 | A |
| 41 | None | `T0.checked_add(Duration::from_secs(600))`; `MAX.checked_add(from_secs(1))`; `MAX.checked_add(from_secs(u64::MAX))`; `T0.checked_add(from_secs(u64::MAX))`; `MAX.saturating_add(from_secs(u64::MAX))`; `T0.checked_sub(from_secs(600))`; `UNIX_EPOCH.checked_sub(from_secs(1))`; `UNIX_EPOCH.saturating_sub(from_secs(5))`; `T0.checked_add(Duration::ZERO)` | `Some(ts("2026-12-25T03:10:00Z"))`; `None`; `None`; `None`; `MAX`; `Some(ts("2026-12-25T02:50:00Z"))`; `None`; `UNIX_EPOCH`; `Some(T0)` | T8 | A |
| 42 | `later = ts("2026-12-25T03:00:01Z")` | `later.millis_since(T0)`, `T0.millis_since(later)`, `T0.millis_since(T0)`; `ts("2026-12-25T03:00:00.999Z").truncated_to_seconds()` | 1000, -1000, 0; `T0` | T9 | A |
| 43 | None | `jiff::Timestamp::from(T0)`; convert it back with `Timestamp::try_from`; `Timestamp::try_from(jiff::Timestamp::new(1, 999_999).unwrap())`; `Timestamp::try_from(jiff::Timestamp::new(-1, 0).unwrap())`; `Timestamp::try_from(jiff::Timestamp::MAX)` | A `jiff` value with `as_millisecond() == 1_798_167_600_000`; `Ok(T0)`; `Ok` with 1000 milliseconds; `Err(MillisOutOfRange { millis: -1000 })`; `Err(MillisOutOfRange { .. })` | T10 | A |
| 44 | None | Compare `T0` with `ts("2026-12-25T03:00:00.001Z")`; format `T0` with `{:?}` | `T0` is the smaller; the text contains `2026-12-25T03:00:00.000Z` | T1, T11 | A |
| 45 | None | `serde_json::to_string(&T0)`; read `"2026-12-25T03:00:00Z"` and `"2026-12-25T03:00:00.000Z"`; read `"x"`, `1798167600000`, `null` | `"2026-12-25T03:00:00.000Z"` with the quotes; `T0` twice; three errors, the first with a message that contains the `Display` text of `TimestampError::Malformed { value: "x" }` | G2 | A |
| 46 | None | `schemars::schema_for!(Timestamp)` | `type` `string`, `format` `date-time`, and the `pattern` of G5 | G5 | A |

## Duration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 47 | None | Parse `30s`, `10m`, `3h`, `1d`, `60s`, `010m`, `0s`, `0m`, `0h`, `0d`, `18446744073709551615s`; take `as_secs()` | 30; 600; 10_800; 86_400; 60; 600; 0 four times, each equal to `Duration::ZERO`; `u64::MAX` | D2, D4 | A |
| 48 | None | Parse the empty string, `10`, `m`, `10 m`, `10m` with a space in front, `10m` with a space at the end, `1.5h`, `-5s`, `+5s`, `10M`, `1h30m`, `10ms`, `10w`, `１０m` with full-width digits, `99999999999999999999999x` | Each is `Err(DurationError::Malformed { value })` with `value` equal to the input | D3 | A |
| 49 | None | Parse `18446744073709551616s`, `18446744073709551615m`, `999999999999999999999d` | Each is `Err(DurationError::TooLarge { value })` | D4 | A |
| 50 | None | Parse and print `0m`, `60s`, `90s`, `90m`, `120m`, `3600s`, `24h`, `36h`, `1d`, `48h`; compare `"60s".parse()` with `"1m".parse()` | `0s`, `1m`, `90s`, `90m`, `2h`, `1h`, `1d`, `36h`, `1d`, `2d`; equal | D5, G1 | A |
| 51 | None | `Duration::ZERO`, `Duration::default()`, `from_secs(0).is_zero()`, `from_secs(1).is_zero()`; compare `from_secs(59)` with `from_secs(60)`; `from_secs(90).to_std()` and `std::time::Duration::from(from_secs(90))` | Zero, zero, true, false; 59 is the smaller; both are `std::time::Duration::from_secs(90)` | D1 | A |
| 52 | A struct with `#[serde(deny_unknown_fields)]` and one field `timeout: Duration` | `serde_json::to_string` of `"60s".parse::<Duration>()`; read `"10m"`; read `30` and `"30"` as JSON; `serde_saphyr::from_str` of `timeout: 10m` and of `timeout: 30` | `"1m"` with the quotes; 600 seconds; two errors, the second with a message that contains the `Display` text of `DurationError::Malformed { value: "30" }`; 600 seconds; an error whose message contains that same text | G2, D3 | A |
| 53 | None | `schemars::schema_for!(Duration)` | `type` `string` and `pattern` `^[0-9]+[smhd]$` | G5 | A |

## Interval

`A` is `ts("2026-12-09T03:00:00Z")` and `B` is `ts("2026-12-10T03:00:00Z")`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 54 | None | `Interval::new(A, B)`, `Interval::new(A, A)`, `Interval::new(B, A)` | `Ok` with `start() == A`, `end() == B`, `is_empty()` false; `Ok` with `is_empty()` true; `Err(IntervalError::EndBeforeStart { start: B, end: A })` | I1, I2 | A |
| 55 | `i = new(A, B)`, `e = new(A, A)` | `i.contains` of `A`, of `B`, of `ts("2026-12-09T15:00:00Z")`, of `ts("2026-12-09T02:59:59.999Z")`, of `ts("2026-12-10T02:59:59.999Z")`; `e.contains(A)` | true, false, true, false, true; false | I2 | A |
| 56 | `i = new(A, B)` | `serde_json::to_string(&i)` | `{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"}` | I3 | A |
| 57 | None | Read `{"start":"2026-12-09T03:00:00Z","end":"2026-12-10T03:00:00.000Z"}`; read the same without `end`; with an added field `"x":1`; with `start` and `end` swapped; read `"2026-12-09T03:00:00Z"` | An interval equal to `new(A, B)`; four errors, and for the swapped one the message contains `interval ends at 2026-12-09T03:00:00.000Z, before it starts at 2026-12-10T03:00:00.000Z` | I4 | A |
| 58 | None | `schemars::schema_for!(Interval)` | `type` `object`; `properties.start` and `properties.end` each with `type` `string`, `format` `date-time` and the `pattern` of `Timestamp`; `required` holds `start` and `end`; `additionalProperties` is `false` | G5 | A |

## Clock and manual clock

`clock` is `ManualClock::new(T0)` unless a row says otherwise. “Poll” means one call of `poll` with the counting waker.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 59 | `clock` | `now()`; `set(ts("2026-12-25T04:00:00Z"))` then `now()`; `set(T0)` then `now()`; `advance(from_secs(90))` then `now()`; `advance(from_secs(u64::MAX))` then `now()` | `T0`; 04:00:00; `T0` again, so time may go back; `ts("2026-12-25T03:01:30Z")`; `Timestamp::MAX` | M1, M2 | A |
| 60 | `a = clock.clone()`, `b = clock.clone()` | `a.advance(from_secs(5))`; `b.now()`; create a sleep on `a` for `T0` + 10 s; `b.pending_sleeps()` | `T0` + 5 s; 1 | M3 | A |
| 61 | `s = clock.sleep_until(T0 + 600 s)` | Poll `s`; `advance(from_secs(599))`; read the wake count; poll; `advance(from_secs(1))`; read the wake count; poll | `Pending`; count 0; `Pending`; count at least 1; `Ready` | C1, M4, M5 | A |
| 62 | `clock` | Create `sleep_until(T0)` and `sleep_until(T0 - 1 s)`; read `pending_sleeps()`; poll each once | 0; both `Ready` | C1, M6 | A |
| 63 | `s = clock.sleep(from_secs(10))` | `advance(from_secs(5))`; `next_deadline()` | `Some(T0 + 10 s)`, not `T0` + 15 s: the deadline was fixed when `sleep` was called | C2 | A |
| 64 | `s1 = sleep_until(T0 + 10 s)`, `s2 = sleep_until(T0 + 5 s)`, neither polled | `pending_sleeps()` and `next_deadline()`; `advance(from_secs(5))`, then both again; drop `s1`, then both again | 2 and `Some(T0 + 5 s)`; 1 and `Some(T0 + 10 s)`; 0 and `None` | M6 | A |
| 65 | `s = sleep_until(T0 + 10 s)`, polled once | `advance(from_secs(10))`; poll, which gives `Ready`; `pending_sleeps()`; `set(T0)`; `pending_sleeps()` | 0 after the sleep completed, and still 0 after the time went back, because a completed sleep is no longer alive | M6 | A |
| 66 | `s = sleep_until(T0 + 10 s)`, polled once | `advance(from_secs(10))`; `pending_sleeps()`; `set(T0)` without a poll in between; `pending_sleeps()`; poll; `set(Timestamp::MAX)`; poll | 0; 1; `Pending`; `Ready` | M2, M4, M6 | A |
| 67 | `clock`, no sleeps | Poll `wait_for_pending(0)`; poll `w = wait_for_pending(1)`; read the wake count; create `s = sleep(from_secs(1))` and keep it alive to the end of the test; read the wake count; poll `w`; poll a new `wait_for_pending(1)` | `Ready`; `Pending`; count 0; count at least 1; `Ready`; `Ready` at once | M7 | A |
| 68 | `shared: SharedClock = Arc::new(clock.clone())`, and a function `fn takes<C: Clock>(c: C) -> Timestamp` that returns `c.now()` | `shared.now()`; `clock.advance(from_secs(1))` then `shared.now()`; `s = shared.sleep(from_secs(10))`, kept alive, then `clock.next_deadline()`; `takes(Arc::new(clock.clone()))`; `takes(shared)` | `T0`; `T0` + 1 s; `Some(T0 + 11 s)`; `T0` + 1 s twice | C3 | A |
| 69 | None | Functions `fn send<T: Send>(_: &T)` and `fn sync<T: Sync>(_: &T)` applied to a `ManualClock` and to a sleep (`send` only for the sleep) | It compiles | M8 | A |
| 70 | Three sleeps with the same deadline, each polled with its own counting waker | `advance` to the deadline | Each of the three wakers was woken | M5 | U |
| 71 | One sleep polled with waker 1 and then with waker 2 | `advance` to the deadline | Waker 2 was woken | M5 | U |
| 72 | One sleep polled once, with a deadline 10 s ahead | `advance(from_secs(9))`; `set` to one millisecond before the deadline | The waker was not woken | M5 | U |

## No panic

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 73 | The inputs: the empty string; one NUL character; 10 000 times `a`; 25 times `é`; `𝟙𝟘m`; `2026-12-25T03:00:00Z` with a line feed at the end; ten times `é`; eleven times `é` followed by `2` | Parse each as `WorkflowName`, `StepId`, `SpaceName`, `RunId`, `ContentHash`, `Timestamp`, `Duration`, and pass each to `check_name("x", …)` | Every call returns; every result is `Err` | G4 | A |
| 74 | None | The arithmetic of case 41 with `u64::MAX` seconds and the conversions of case 43 | They return and do not panic | G4 | A |

## Workspace

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 75 | The root `Cargo.toml`, read with `toml` | Look at `workspace.dependencies` | The keys `bytes`, `clap`, `croner`, `getrandom`, `http-body-util`, `hyper`, `hyper-util`, `jiff`, `jsonschema`, `log`, `schemars`, `serde`, `serde-saphyr`, `serde_json`, `sha2`, `tempfile`, `thiserror`, `tokio`, `toml` exist, each a table with `default-features = false`; the twelve keys `pero-access` to `pero-wrapper` of section 3.2 exist, each with a `path` | W1 | A |
| 76 | The same file | Look at `workspace.lints` | `rust.unsafe_code` is `deny` and `rust.async_fn_in_trait` is `allow`; under `clippy`, each of `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `print_stdout`, `print_stderr`, `dbg_macro`, `disallowed_methods` is `deny` | W1 | A |
| 77 | `clippy.toml`, read with `toml` | Look at the keys | `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests`, `allow-print-in-tests`, `allow-dbg-in-tests` are `true`; the `path` values of `disallowed-methods` include the twelve paths of section 3.3 | W1 | A |
| 78 | `CLAUDE.md`, read as text | Find the lines `## Code rules`, `### Technical decisions` and `## Process` | Each occurs once, in this order | W1 | A |
| 79 | The local diff between main and the task branch (`git diff main...HEAD`) | Compare the block under `### Technical decisions` in `CLAUDE.md` with section 3.1, and read the diff of `CLAUDE.md`, of the root `Cargo.toml` and of `clippy.toml` | The block is the text of section 3.1, word for word; the diff of `CLAUDE.md` holds that block and nothing else; the other two files are as sections 3.2 and 3.3 say | W1 | R |
| 80 | The root `Cargo.toml`, every `crates/*/Cargo.toml` and `tests/acceptance/Cargo.toml`, read with `toml` | For every `tokio` entry under `dependencies`, `dev-dependencies`, `build-dependencies` and `workspace.dependencies`, read `features` | None holds `full` or `rt-multi-thread` | W3 | A |
| 81 | Every `.rs` file under `crates/<name>/src`, for every crate except `pero-platform` | Search the text | No file contains `unsafe_code` or `target_os` | W4 | A |
| 82 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W2 | C |
| 83 | The same | `cargo build --workspace --locked 2>&1 \| grep -c "unused"` | It prints 0 | W2 | C |
| 84 | The folder `target/probe-clock` in the task worktree, created now or left by an earlier run and written again; or a folder in the system temp directory; nowhere else. It holds a `Cargo.toml` (a package named `probe`, edition 2024, and an empty `[workspace]` table), a copy of `rust-toolchain.toml`, and a `src/lib.rs` whose one public function returns `std::time::SystemTime::now()` | In that folder: `CLIPPY_CONF_DIR=<worktree root> cargo clippy -- -D warnings`, then `cargo clean` | The first command fails with `use of a disallowed method` and the note `take the time from the clock`. `cargo clean` removes the build output of the probe; the folder itself is left in place and is not deleted with `rm`. A folder in the system temp directory is recorded under “Leftovers” in `notes.md` | W1 | C |
| 85 | The local diff between main and the task branch (`git diff main...HEAD`) | Read the diff outside `crates/pero-contracts`, and the manifest of `pero-contracts` | No crate under `crates/` other than `pero-contracts` gained a dependency or code; `Cargo.lock` gained only what `pero-contracts` and the acceptance crate use; the manifest of `pero-contracts` holds exactly the dependencies of section 7, so the crate does not depend on Tokio | Section 1, section 7, section 8 | R |

## Coverage

| Statements | Cases |
| --- | --- |
| G1 | 15, 24, 32, 50 |
| G2 | 16, 28, 33, 45, 52 |
| G3 | 17, 28 |
| G4 | 29, 73, 74 |
| G5 | 9, 18, 28, 33, 46, 53, 58 |
| F1 to F5 | 3 to 8 |
| N1 to N4 | 10 to 15, 19 |
| R1 to R5 | 20 to 27, 29 |
| H1 to H3 | 30 to 32 |
| T1 to T11 | 34 to 44 |
| D1 to D5 | 47 to 52 |
| I1 to I4 | 54 to 57 |
| C1 to C3 | 61 to 63, 68 |
| M1 to M8 | 59 to 62, 64 to 67, 69 to 72 |
| W1 to W4 | 75 to 84 |
| K1 to K5 | 1, 2 |
| Sections 1, 7 and 8 | 85 |
