//! Cases 34 to 46: the timestamp (specification, T1 to T11, G2 and G5).

use pero_contracts::{Duration, Timestamp, TimestampError};
use schemars::JsonSchema;

use crate::support::{TIMESTAMP_PATTERN, json_error, keywords, schema_root, secs, t0, ts};

const MAX_MILLIS: i64 = 253_370_764_799_999;

fn parse(text: &str) -> Result<Timestamp, TimestampError> {
    text.parse::<Timestamp>()
}

#[test]
fn case_34_parsing_reads_both_shapes_as_milliseconds_since_1970() {
    let cases = [
        ("2026-12-25T03:00:00Z", 1_798_167_600_000),
        ("2026-12-25T03:00:00.123Z", 1_798_167_600_123),
        ("2026-12-25T03:00:00.000Z", 1_798_167_600_000),
        ("2024-02-29T12:00:00Z", 1_709_208_000_000),
        ("1970-01-01T00:00:00Z", 0),
        ("9998-12-31T23:59:59.999Z", MAX_MILLIS),
    ];

    for (text, millis) in cases {
        assert_eq!(
            parse(text).map(Timestamp::as_unix_millis),
            Ok(millis),
            "{text}"
        );
    }
    assert_eq!(parse("9998-12-31T23:59:59.999Z"), Ok(Timestamp::MAX));
    assert_eq!(parse("1970-01-01T00:00:00Z"), Ok(Timestamp::UNIX_EPOCH));
}

#[test]
fn case_35_display_always_writes_three_digits_of_milliseconds() {
    let from_millis = |millis: i64| Timestamp::from_unix_millis(millis).unwrap().to_string();
    let texts = [
        (from_millis(1_798_167_600_000), "2026-12-25T03:00:00.000Z"),
        (from_millis(1_798_167_600_123), "2026-12-25T03:00:00.123Z"),
        (from_millis(7), "1970-01-01T00:00:00.007Z"),
        (
            Timestamp::UNIX_EPOCH.to_string(),
            "1970-01-01T00:00:00.000Z",
        ),
        (Timestamp::MAX.to_string(), "9998-12-31T23:59:59.999Z"),
    ];

    for (text, expected) in texts {
        assert_eq!(text, expected);
        assert_eq!(text.len(), 24);
    }
}

#[test]
fn case_36_from_unix_millis_accepts_only_the_range() {
    assert_eq!(Timestamp::from_unix_millis(0), Ok(Timestamp::UNIX_EPOCH));
    assert_eq!(Timestamp::from_unix_millis(MAX_MILLIS), Ok(Timestamp::MAX));
    assert_eq!(Timestamp::UNIX_EPOCH.as_unix_millis(), 0);
    assert_eq!(Timestamp::MAX.as_unix_millis(), MAX_MILLIS);

    for millis in [-1, MAX_MILLIS + 1, i64::MIN, i64::MAX] {
        assert_eq!(
            Timestamp::from_unix_millis(millis),
            Err(TimestampError::MillisOutOfRange { millis })
        );
    }
}

#[test]
fn case_37_parsing_rejects_every_other_shape() {
    let inputs = [
        "",
        "2026-12-25T03:00:00",
        "2026-12-25 03:00:00Z",
        "2026-12-25t03:00:00z",
        "2026-12-25T03:00:00+00:00",
        "2026-12-25T03:00Z",
        "2026-12-25T03:00:00.1Z",
        "2026-12-25T03:00:00.12Z",
        "2026-12-25T03:00:00.1234Z",
        "2026-12-25T03:00:00,000Z",
        "2026-1-25T03:00:00Z",
        " 2026-12-25T03:00:00Z",
        "2026-12-25T03:00:00Z\n",
        "２０２６-12-25T03:00:00Z",
    ];

    for input in inputs {
        assert_eq!(
            parse(input),
            Err(TimestampError::Malformed {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_38_parsing_rejects_a_date_or_a_time_of_day_that_does_not_exist() {
    let inputs = [
        "2026-02-30T00:00:00Z",
        "2026-13-01T00:00:00Z",
        "2026-00-10T00:00:00Z",
        "2026-01-00T00:00:00Z",
        "2026-12-25T24:00:00Z",
        "2026-12-25T03:60:00Z",
        "2026-12-25T03:00:60Z",
    ];

    for input in inputs {
        assert_eq!(
            parse(input),
            Err(TimestampError::InvalidDate {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_39_29_february_exists_only_in_leap_years() {
    assert!(parse("2024-02-29T00:00:00Z").is_ok());
    assert!(parse("2000-02-29T00:00:00Z").is_ok());

    for input in ["2025-02-29T00:00:00Z", "2100-02-29T00:00:00Z"] {
        assert_eq!(
            parse(input),
            Err(TimestampError::InvalidDate {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_40_parsing_rejects_a_time_out_of_range_after_the_date_check() {
    let out_of_range = [
        "1969-12-31T23:59:59Z",
        "0000-01-01T00:00:00Z",
        "9999-01-01T00:00:00Z",
        "9999-12-31T23:59:59Z",
    ];
    for input in out_of_range {
        assert_eq!(
            parse(input),
            Err(TimestampError::OutOfRange {
                value: input.to_string()
            })
        );
    }

    // Out of range too, but the date check comes first.
    for input in ["9999-02-30T00:00:00Z", "1969-02-30T00:00:00Z"] {
        assert_eq!(
            parse(input),
            Err(TimestampError::InvalidDate {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_41_adding_and_subtracting_a_duration_stays_in_the_range() {
    let max = Timestamp::MAX;
    let epoch = Timestamp::UNIX_EPOCH;

    assert_eq!(
        t0().checked_add(secs(600)),
        Some(ts("2026-12-25T03:10:00Z"))
    );
    assert_eq!(max.checked_add(secs(1)), None);
    assert_eq!(max.checked_add(secs(u64::MAX)), None);
    assert_eq!(t0().checked_add(secs(u64::MAX)), None);
    assert_eq!(max.saturating_add(secs(u64::MAX)), max);

    assert_eq!(
        t0().checked_sub(secs(600)),
        Some(ts("2026-12-25T02:50:00Z"))
    );
    assert_eq!(epoch.checked_sub(secs(1)), None);
    assert_eq!(epoch.saturating_sub(secs(5)), epoch);

    assert_eq!(t0().checked_add(Duration::ZERO), Some(t0()));
}

#[test]
fn case_42_millis_since_and_truncated_to_seconds() {
    let later = ts("2026-12-25T03:00:01Z");

    assert_eq!(later.millis_since(t0()), 1000);
    assert_eq!(t0().millis_since(later), -1000);
    assert_eq!(t0().millis_since(t0()), 0);

    assert_eq!(ts("2026-12-25T03:00:00.999Z").truncated_to_seconds(), t0());
}

#[test]
fn case_43_converts_to_and_from_a_jiff_timestamp() {
    let converted = jiff::Timestamp::from(t0());
    assert_eq!(converted.as_millisecond(), 1_798_167_600_000);
    assert_eq!(Timestamp::try_from(converted), Ok(t0()));

    // Anything below a millisecond is cut off.
    let with_nanoseconds = jiff::Timestamp::new(1, 999_999).unwrap();
    assert_eq!(
        Timestamp::try_from(with_nanoseconds).map(Timestamp::as_unix_millis),
        Ok(1000)
    );

    let before_1970 = jiff::Timestamp::new(-1, 0).unwrap();
    assert_eq!(
        Timestamp::try_from(before_1970),
        Err(TimestampError::MillisOutOfRange { millis: -1000 })
    );

    assert!(matches!(
        Timestamp::try_from(jiff::Timestamp::MAX),
        Err(TimestampError::MillisOutOfRange { .. })
    ));
}

#[test]
fn case_44_timestamps_order_by_time_and_debug_shows_the_text() {
    assert!(t0() < ts("2026-12-25T03:00:00.001Z"));

    let debug = format!("{:?}", t0());
    assert!(debug.contains("2026-12-25T03:00:00.000Z"), "{debug}");
}

#[test]
fn case_45_json_writes_the_canonical_text_and_reads_both_shapes() {
    assert_eq!(
        serde_json::to_string(&t0()).unwrap(),
        "\"2026-12-25T03:00:00.000Z\""
    );

    for json in ["\"2026-12-25T03:00:00Z\"", "\"2026-12-25T03:00:00.000Z\""] {
        assert_eq!(serde_json::from_str::<Timestamp>(json).unwrap(), t0());
    }

    let message = json_error::<Timestamp>("\"x\"");
    let expected = TimestampError::Malformed {
        value: "x".to_string(),
    }
    .to_string();
    assert!(message.contains(&expected), "{message}");

    assert!(serde_json::from_str::<Timestamp>("1798167600000").is_err());
    assert!(serde_json::from_str::<Timestamp>("null").is_err());
}

#[test]
fn case_46_the_schema_is_a_date_time_string_with_the_pattern() {
    let root = schema_root::<Timestamp>();

    assert_eq!(keywords(&root), ["format", "pattern", "title", "type"]);
    assert_eq!(root["type"], "string");
    assert_eq!(root["format"], "date-time");
    assert_eq!(root["pattern"], TIMESTAMP_PATTERN);
    assert_eq!(root["title"], "Timestamp");

    assert!(Timestamp::inline_schema());
}
