//! Cases 73 and 74: no public function panics (specification, G4).

use pero_contracts::{
    ContentHash, Duration, RunId, SpaceName, StepId, Timestamp, WorkflowName, check_name,
};

use crate::support::{secs, t0};

#[test]
fn case_73_parsing_hostile_text_returns_an_error_and_does_not_panic() {
    let inputs = [
        String::new(),
        "\0".to_string(),
        "a".repeat(10_000),
        "é".repeat(25),
        "𝟙𝟘m".to_string(),
        "2026-12-25T03:00:00Z\n".to_string(),
        "é".repeat(10),
        format!("{}2", "é".repeat(11)),
    ];

    for input in &inputs {
        assert!(
            input.parse::<WorkflowName>().is_err(),
            "WorkflowName from {input:?}"
        );
        assert!(input.parse::<StepId>().is_err(), "StepId from {input:?}");
        assert!(
            input.parse::<SpaceName>().is_err(),
            "SpaceName from {input:?}"
        );
        assert!(input.parse::<RunId>().is_err(), "RunId from {input:?}");
        assert!(
            input.parse::<ContentHash>().is_err(),
            "ContentHash from {input:?}"
        );
        assert!(
            input.parse::<Timestamp>().is_err(),
            "Timestamp from {input:?}"
        );
        assert!(
            input.parse::<Duration>().is_err(),
            "Duration from {input:?}"
        );
        assert!(check_name("x", input).is_err(), "check_name with {input:?}");
    }
}

#[test]
fn case_74_arithmetic_and_conversions_at_the_limits_return() {
    let longest = secs(u64::MAX);

    for start in [Timestamp::UNIX_EPOCH, t0(), Timestamp::MAX] {
        assert_eq!(start.checked_add(longest), None);
        assert_eq!(start.checked_sub(longest), None);
        assert_eq!(start.saturating_add(longest), Timestamp::MAX);
        assert_eq!(start.saturating_sub(longest), Timestamp::UNIX_EPOCH);
    }
    assert_eq!(
        Timestamp::MAX.millis_since(Timestamp::UNIX_EPOCH),
        253_370_764_799_999
    );
    assert_eq!(
        Timestamp::UNIX_EPOCH.millis_since(Timestamp::MAX),
        -253_370_764_799_999
    );

    assert!(Timestamp::try_from(jiff::Timestamp::MAX).is_err());
    assert!(Timestamp::try_from(jiff::Timestamp::MIN).is_err());
    assert!(Timestamp::try_from(jiff::Timestamp::new(-1, 0).unwrap()).is_err());
    assert!(Timestamp::try_from(jiff::Timestamp::new(1, 999_999).unwrap()).is_ok());

    let earliest = jiff::Timestamp::from(Timestamp::UNIX_EPOCH);
    assert_eq!(earliest.as_millisecond(), 0);
    let latest = jiff::Timestamp::from(Timestamp::MAX);
    assert_eq!(latest.as_millisecond(), 253_370_764_799_999);
}
