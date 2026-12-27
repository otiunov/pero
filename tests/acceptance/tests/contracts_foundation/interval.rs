//! Cases 54 to 58: the interval (specification, I1 to I4 and G5).

use pero_contracts::{Interval, IntervalError, Timestamp};
use schemars::JsonSchema;

use crate::support::{TIMESTAMP_PATTERN, json_error, keywords, schema_root, ts};

/// `A` of the test cases.
fn a() -> Timestamp {
    ts("2026-12-09T03:00:00Z")
}

/// `B` of the test cases.
fn b() -> Timestamp {
    ts("2026-12-10T03:00:00Z")
}

#[test]
fn case_54_new_accepts_a_start_that_is_not_after_the_end() {
    let interval = Interval::new(a(), b()).unwrap();
    assert_eq!(interval.start(), a());
    assert_eq!(interval.end(), b());
    assert!(!interval.is_empty());

    let empty = Interval::new(a(), a()).unwrap();
    assert!(empty.is_empty());

    assert_eq!(
        Interval::new(b(), a()),
        Err(IntervalError::EndBeforeStart {
            start: b(),
            end: a()
        })
    );
}

#[test]
fn case_55_the_start_belongs_to_the_interval_and_the_end_does_not() {
    let interval = Interval::new(a(), b()).unwrap();
    let empty = Interval::new(a(), a()).unwrap();

    assert!(interval.contains(a()));
    assert!(!interval.contains(b()));
    assert!(interval.contains(ts("2026-12-09T15:00:00Z")));
    assert!(!interval.contains(ts("2026-12-09T02:59:59.999Z")));
    assert!(interval.contains(ts("2026-12-10T02:59:59.999Z")));

    assert!(!empty.contains(a()));
}

#[test]
fn case_56_json_writes_start_and_end_as_timestamps() {
    let interval = Interval::new(a(), b()).unwrap();

    assert_eq!(
        serde_json::to_string(&interval).unwrap(),
        r#"{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"}"#
    );
}

#[test]
fn case_57_json_reads_exactly_start_and_end() {
    let read: Interval = serde_json::from_str(
        r#"{"start":"2026-12-09T03:00:00Z","end":"2026-12-10T03:00:00.000Z"}"#,
    )
    .unwrap();
    assert_eq!(read, Interval::new(a(), b()).unwrap());

    let rejected = [
        r#"{"start":"2026-12-09T03:00:00Z"}"#,
        r#"{"start":"2026-12-09T03:00:00Z","end":"2026-12-10T03:00:00.000Z","x":1}"#,
        r#"{"start":"2026-12-10T03:00:00.000Z","end":"2026-12-09T03:00:00Z"}"#,
        r#""2026-12-09T03:00:00Z""#,
    ];
    for json in rejected {
        assert!(
            serde_json::from_str::<Interval>(json).is_err(),
            "{json} must not be read as an interval"
        );
    }

    let message = json_error::<Interval>(rejected[2]);
    assert!(
        message.contains(
            "interval ends at 2026-12-09T03:00:00.000Z, \
             before it starts at 2026-12-10T03:00:00.000Z"
        ),
        "{message}"
    );
}

#[test]
fn case_58_the_schema_is_an_object_with_two_required_timestamps() {
    let root = schema_root::<Interval>();

    assert_eq!(
        keywords(&root),
        [
            "additionalProperties",
            "properties",
            "required",
            "title",
            "type"
        ]
    );
    assert_eq!(root["type"], "object");
    assert_eq!(root["additionalProperties"], false);
    assert_eq!(root["title"], "Interval");

    let properties = root["properties"].as_object().unwrap();
    assert_eq!(keywords(properties), ["end", "start"]);
    for field in ["start", "end"] {
        let property = &properties[field];
        assert_eq!(property["type"], "string", "{field}");
        assert_eq!(property["format"], "date-time", "{field}");
        assert_eq!(property["pattern"], TIMESTAMP_PATTERN, "{field}");
    }

    let mut required: Vec<&str> = root["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    required.sort_unstable();
    assert_eq!(required, ["end", "start"]);

    assert!(!Interval::inline_schema());
}
