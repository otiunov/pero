//! Test cases, “Zones” (cases 8 to 12): which names are a time zone, the name of the zone
//! that was found, and the error of every other text.
//!
//! The lookups read the time zone database of the system, through the product. A machine
//! without the database, or with one older than the release 2022b, fails the cases 9 to 11
//! with a text that says so.

use pero_workflow::{Timetable, Zone, ZoneError};

use crate::support::{check_zone_error, cron, database_is_there, ts, zone};
use crate::table_6_3::{ZONES_ACCEPTED, ZONES_REFUSED};

/// The error of a text that must name no zone on a system that has a database. The system
/// must have one: without it every name is refused with `NoDatabase`, and the test says what
/// the machine lacks.
fn unknown(text: &str) -> ZoneError {
    match Zone::named(text) {
        Ok(zone) => panic!(
            "{text:?} is accepted as a time zone, with the name {:?}",
            zone.name()
        ),
        Err(error) => {
            database_is_there(&error, "Zone::named");
            error
        }
    }
}

/// Case 8: `Zone::utc()` and `Zone::named("UTC")` are UTC, with the name `UTC` (Z1, Z2). That
/// the offset of both is zero is shown by the first row of the window UTC-1 of section 6.4.
#[test]
fn case_008_utc_is_a_zone_with_the_name_utc() {
    assert_eq!(Zone::utc().name(), "UTC", "case 8: Zone::utc()");
    let named = match Zone::named("UTC") {
        Ok(zone) => zone,
        Err(error) => panic!("case 8: Zone::named(\"UTC\") is refused: {error:?}"),
    };
    assert_eq!(named.name(), "UTC", "case 8: Zone::named(\"UTC\")");

    for (how, zone) in [
        ("Zone::utc()", Zone::utc()),
        ("Zone::named(\"UTC\")", named),
    ] {
        let timetable = Timetable::new(cron("0 3 * * *"), zone);
        assert_eq!(
            timetable.next_after(ts("2026-12-23T03:00:00.000Z")),
            Some(ts("2026-12-24T03:00:00.000Z")),
            "case 8: 03:00 in {how} is 03:00 UTC"
        );
    }
}

/// Case 9: every text of the first table of section 6.3 names a zone, in any case of its
/// letters, and `name()` is the name as the database spells it (Z3 to Z5).
#[test]
fn case_009_every_name_of_section_6_3_is_found_with_the_spelling_of_the_database() {
    assert_eq!(ZONES_ACCEPTED.len(), 16, "the first table of section 6.3");
    for (index, (text, name)) in ZONES_ACCEPTED.iter().enumerate() {
        assert_eq!(
            zone(text).name(),
            *name,
            "case 9, row {} of the first table of section 6.3: the name of {text:?}",
            index + 1
        );
    }
}

/// Case 10: every text of the second table of section 6.3 is refused with `Unknown`, whose
/// `zone` is the text and whose `Display` text is the second column (Z4, Z7, M1, M2).
#[test]
fn case_010_every_other_text_of_section_6_3_is_refused_as_unknown() {
    assert_eq!(ZONES_REFUSED.len(), 29, "the second table of section 6.3");
    for (index, (text, display)) in ZONES_REFUSED.iter().enumerate() {
        let at = format!(
            "case 10, row {} of the second table of section 6.3, {text:?}",
            index + 1
        );
        let error = unknown(text);
        assert_eq!(
            error,
            ZoneError::Unknown {
                zone: (*text).to_owned()
            },
            "{at}"
        );
        assert_eq!(error.to_string(), *display, "{at}");
        check_zone_error(&error);
    }
}

/// Case 11: a name of 10,000 characters is kept in whole in the error and cut in its text
/// (Z7, M3).
#[test]
fn case_011_a_name_of_10_000_characters_is_kept_in_the_error_and_cut_in_its_text() {
    let name = "x".repeat(10_000);
    let error = unknown(&name);
    assert_eq!(error, ZoneError::Unknown { zone: name }, "case 11");
    let text = error.to_string();
    assert_eq!(
        text,
        format!(
            "the time zone \"{}\"... is not in the time zone database of the system",
            "x".repeat(64)
        ),
        "case 11"
    );
    assert_eq!(text.chars().count(), 130, "case 11: the length of the text");
    check_zone_error(&error);
}

/// Case 12: the text of `NoDatabase`, on values built by hand: a machine with a database
/// cannot be made to return it (M1, M3, M4).
#[test]
fn case_012_the_text_of_a_missing_database() {
    // (a)
    let error = ZoneError::NoDatabase {
        zone: "Europe/Kyiv".to_owned(),
    };
    assert_eq!(
        error.to_string(),
        r#"the time zone "Europe/Kyiv" cannot be looked up, because the system has no time zone database: only UTC is known"#,
        "case 12 (a)"
    );
    check_zone_error(&error);

    // (b)
    let error = ZoneError::NoDatabase {
        zone: "\"".repeat(10_000),
    };
    check_zone_error(&error);
}
