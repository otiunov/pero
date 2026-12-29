//! The time zone of a schedule: `UTC`, or a zone of the time zone database of the system.

use jiff::tz::{TimeZone, TimeZoneDatabase};

use crate::error::quoted;

/// The one name that is never looked up.
const UTC: &str = "UTC";

/// Why a text names no time zone. `zone` is the whole text, as it was given.
///
/// The field holds the text in full; the `Display` text repeats at most 64 characters of it,
/// in quotes and in the debug form. No variant has a source: what the library says about a
/// name is dropped.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ZoneError {
    /// The database of the system has no zone with this name.
    #[error(
        "the time zone {} is not in the time zone database of the system",
        quoted(.zone)
    )]
    Unknown {
        /// The whole text.
        zone: String,
    },
    /// The system has no time zone database at all.
    #[error(
        "the time zone {} cannot be looked up, because the system has no time zone database: only UTC is known",
        quoted(.zone)
    )]
    NoDatabase {
        /// The whole text.
        zone: String,
    },
}

/// A time zone with its rules.
///
/// The rules are read when the zone is made and never change in that value, whatever happens
/// to the database later.
#[derive(Debug, Clone)]
pub struct Zone {
    name: String,
    rules: TimeZone,
}

impl Zone {
    /// UTC. Reads nothing.
    pub fn utc() -> Zone {
        Zone {
            name: UTC.to_owned(),
            rules: TimeZone::UTC,
        }
    }

    /// The zone with this name: `UTC`, which is not looked up, or a zone of the time zone
    /// database of the system, whatever the case of its ASCII letters.
    pub fn named(name: &str) -> Result<Zone, ZoneError> {
        if name == UTC {
            return Ok(Zone::utc());
        }
        lookup(jiff::tz::db(), name)
    }

    /// `UTC`, or the name as the database spells it.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The rules of the zone.
    pub(crate) fn rules(&self) -> &TimeZone {
        &self.rules
    }
}

/// The zone that `database` has under `name`. A zone counts only when it has a name of its
/// own, which a fixed offset and a rule string of POSIX do not have.
fn lookup(database: &TimeZoneDatabase, name: &str) -> Result<Zone, ZoneError> {
    if let Ok(rules) = database.get(name)
        && let Some(spelled) = rules.iana_name()
    {
        return Ok(Zone {
            name: spelled.to_owned(),
            rules,
        });
    }
    let zone = name.to_owned();
    if database.is_definitively_empty() {
        Err(ZoneError::NoDatabase { zone })
    } else {
        Err(ZoneError::Unknown { zone })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    /// Case 199 (Z2, Z7): without a database every name is refused with `NoDatabase`, `utc`
    /// in lower case included, and `UTC` is known without a lookup.
    #[test]
    fn without_a_database_only_utc_is_known() {
        let none = TimeZoneDatabase::none();
        for name in ["Europe/Kyiv", "utc"] {
            match lookup(&none, name) {
                Err(error) => {
                    assert_eq!(
                        error,
                        ZoneError::NoDatabase {
                            zone: name.to_owned()
                        }
                    );
                    assert!(error.source().is_none());
                }
                Ok(zone) => panic!("{name:?} is found without a database: {zone:?}"),
            }
        }
        assert_eq!(
            lookup(&none, "Europe/Kyiv").unwrap_err().to_string(),
            "the time zone \"Europe/Kyiv\" cannot be looked up, because the system has no time zone database: only UTC is known"
        );

        let utc = Zone::named("UTC").unwrap();
        assert_eq!(utc.name(), "UTC");
        assert_eq!(Zone::utc().name(), "UTC");
        assert_eq!(
            utc.rules().to_offset(jiff::Timestamp::UNIX_EPOCH).seconds(),
            0
        );
    }

    #[test]
    fn the_text_of_an_error_is_bounded_and_escaped() {
        for error in [
            ZoneError::Unknown {
                zone: "a\0\n\u{2028}".repeat(5_000),
            },
            ZoneError::NoDatabase {
                zone: "\"".repeat(10_000),
            },
        ] {
            let text = error.to_string();
            assert!(text.chars().count() <= 168, "{text}");
            assert!(
                !text
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')),
                "{text:?}"
            );
            assert!(error.source().is_none());
        }
    }
}
