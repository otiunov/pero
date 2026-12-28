//! Cases 5 to 8: the position in a log (specification, P1 to P5).

use pero_contracts::step_log::{LogPosition, LogPositionError};

use crate::support::pos;

#[test]
fn case_05_a_position_holds_its_number_orders_by_it_and_prints_it() {
    assert_eq!(LogPosition::START.get(), 0);
    assert_eq!(LogPosition::default(), LogPosition::START);
    assert_eq!(pos(131).get(), 131);
    assert_eq!(pos(u64::MAX).get(), u64::MAX);

    assert!(pos(0) < pos(1));
    assert!(pos(9) < pos(10));
    assert!(pos(131) < pos(u64::MAX));

    assert_eq!(pos(0).to_string(), "0");
    assert_eq!(pos(131).to_string(), "131");
    assert_eq!(pos(u64::MAX).to_string(), "18446744073709551615");
}

#[test]
fn case_06_from_str_accepts_what_display_writes() {
    let accepted: [(&str, u64); 5] = [
        ("0", 0),
        ("7", 7),
        ("131", 131),
        ("10000000000000000000", 10_000_000_000_000_000_000),
        ("18446744073709551615", u64::MAX),
    ];
    for (text, number) in accepted {
        let position = text.parse::<LogPosition>();
        assert_eq!(position, Ok(pos(number)), "{text:?}");
        assert_eq!(position.unwrap().to_string(), text);
    }
}

#[test]
fn case_07_from_str_rejects_every_other_text() {
    let rejected = [
        "",
        "00",
        "01",
        "0131",
        "+1",
        "-1",
        "-0",
        " 1",
        "1 ",
        "1.0",
        "1e3",
        "0x10",
        "1_000",
        "18446744073709551616",
        "99999999999999999999",
        "100000000000000000000",
        "\u{ff11}",
        "abc",
        "1\n",
    ];
    for text in rejected {
        assert_eq!(
            text.parse::<LogPosition>(),
            Err(LogPositionError::Malformed {
                value: text.to_string()
            }),
            "{text:?}"
        );
    }

    let error = "x".parse::<LogPosition>().unwrap_err();
    assert_eq!(
        error.to_string(),
        "log position \"x\" is malformed: expected a whole number from 0 to 18446744073709551615, without sign and without leading zeros"
    );
}

#[test]
fn case_08_json_writes_and_reads_a_string_of_digits() {
    assert_eq!(serde_json::to_string(&pos(131)).unwrap(), r#""131""#);
    assert_eq!(
        serde_json::to_string(&LogPosition::START).unwrap(),
        r#""0""#
    );

    assert_eq!(
        serde_json::from_str::<LogPosition>(r#""131""#).unwrap(),
        pos(131)
    );
    assert_eq!(
        serde_json::from_str::<LogPosition>(r#""18446744073709551615""#).unwrap(),
        pos(u64::MAX)
    );

    let rejected = [
        "131", "0", r#""01""#, r#""-1""#, r#""""#, r#""1.0""#, "null", "true", "[]", "{}",
        r#"["1"]"#,
    ];
    for json in rejected {
        assert!(
            serde_json::from_str::<LogPosition>(json).is_err(),
            "{json} must not be read as a position"
        );
    }

    let message = serde_json::from_str::<LogPosition>(r#""01""#)
        .unwrap_err()
        .to_string();
    assert!(
        message.contains(r#"log position "01" is malformed"#),
        "{message}"
    );
}
