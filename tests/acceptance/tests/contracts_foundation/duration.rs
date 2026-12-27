//! Cases 47 to 53: the duration (specification, D1 to D5, G1, G2 and G5).

use pero_contracts::{Duration, DurationError};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::support::{json_error, keywords, schema_root, yaml_error};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    timeout: Duration,
}

fn parse(text: &str) -> Result<Duration, DurationError> {
    text.parse::<Duration>()
}

#[test]
fn case_47_parsing_reads_a_whole_number_and_one_unit() {
    let cases = [
        ("30s", 30),
        ("10m", 600),
        ("3h", 10_800),
        ("1d", 86_400),
        ("60s", 60),
        ("010m", 600),
        ("18446744073709551615s", u64::MAX),
    ];
    for (text, seconds) in cases {
        assert_eq!(parse(text).map(Duration::as_secs), Ok(seconds), "{text}");
    }

    for text in ["0s", "0m", "0h", "0d"] {
        assert_eq!(parse(text), Ok(Duration::ZERO), "{text}");
        assert_eq!(parse(text).map(Duration::as_secs), Ok(0), "{text}");
    }
}

#[test]
fn case_48_parsing_rejects_every_other_shape() {
    let inputs = [
        "",
        "10",
        "m",
        "10 m",
        " 10m",
        "10m ",
        "1.5h",
        "-5s",
        "+5s",
        "10M",
        "1h30m",
        "10ms",
        "10w",
        "１０m",
        "99999999999999999999999x",
    ];

    for input in inputs {
        assert_eq!(
            parse(input),
            Err(DurationError::Malformed {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_49_parsing_rejects_more_seconds_than_fit() {
    let inputs = [
        "18446744073709551616s",
        "18446744073709551615m",
        "999999999999999999999d",
    ];

    for input in inputs {
        assert_eq!(
            parse(input),
            Err(DurationError::TooLarge {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_50_display_uses_the_largest_unit_that_divides_the_length() {
    let cases = [
        ("0m", "0s"),
        ("60s", "1m"),
        ("90s", "90s"),
        ("90m", "90m"),
        ("120m", "2h"),
        ("3600s", "1h"),
        ("24h", "1d"),
        ("36h", "36h"),
        ("1d", "1d"),
        ("48h", "2d"),
    ];

    for (text, printed) in cases {
        let duration = parse(text).unwrap();
        assert_eq!(duration.to_string(), printed, "{text}");
        assert_eq!(parse(printed), Ok(duration), "{text}");
    }
    assert_eq!(parse("60s"), parse("1m"));
}

#[test]
fn case_51_constants_order_and_the_standard_duration() {
    assert_eq!(Duration::ZERO.as_secs(), 0);
    assert_eq!(Duration::default(), Duration::ZERO);
    assert!(Duration::ZERO.is_zero());
    assert!(Duration::from_secs(0).is_zero());
    assert!(!Duration::from_secs(1).is_zero());

    assert!(Duration::from_secs(59) < Duration::from_secs(60));

    let expected = std::time::Duration::from_secs(90);
    assert_eq!(Duration::from_secs(90).to_std(), expected);
    assert_eq!(std::time::Duration::from(Duration::from_secs(90)), expected);
}

#[test]
fn case_52_json_and_yaml_read_and_write_one_checked_string() {
    let minute = parse("60s").unwrap();
    assert_eq!(serde_json::to_string(&minute).unwrap(), "\"1m\"");
    assert_eq!(
        serde_json::from_str::<Duration>("\"10m\"")
            .unwrap()
            .as_secs(),
        600
    );

    let malformed = DurationError::Malformed {
        value: "30".to_string(),
    }
    .to_string();

    assert!(serde_json::from_str::<Duration>("30").is_err());
    let message = json_error::<Duration>("\"30\"");
    assert!(message.contains(&malformed), "{message}");

    let settings: Settings = serde_saphyr::from_str("timeout: 10m\n").unwrap();
    assert_eq!(settings.timeout.as_secs(), 600);
    let message = yaml_error::<Settings>("timeout: 30\n");
    assert!(message.contains(&malformed), "{message}");
}

#[test]
fn case_53_the_schema_is_a_string_with_the_duration_pattern() {
    let root = schema_root::<Duration>();

    assert_eq!(keywords(&root), ["pattern", "title", "type"]);
    assert_eq!(root["type"], "string");
    assert_eq!(root["pattern"], "^[0-9]+[smhd]$");
    assert_eq!(root["title"], "Duration");

    assert!(Duration::inline_schema());
}
