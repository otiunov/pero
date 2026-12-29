//! The checks of the kinds of value that are one text or one number. The same rules hold for
//! a value of the main file, of a space file and of a variable.

use std::str::FromStr;

use pero_contracts::Duration;

use crate::error::ValueError;
use crate::level::LogLevel;

/// A text: not empty and without a control character.
pub(crate) fn check_text(value: &str) -> Result<(), ValueError> {
    if value.is_empty() {
        return Err(ValueError::Empty);
    }
    if value.chars().any(char::is_control) {
        return Err(ValueError::ControlCharacter {
            value: value.to_owned(),
        });
    }
    Ok(())
}

/// A path: a text that starts with `/` and has no `..` among the components that the `/`
/// characters separate. Nothing is asked of the file system.
pub(crate) fn check_path(value: &str) -> Result<(), ValueError> {
    check_text(value)?;
    if !value.starts_with('/') {
        return Err(ValueError::NotAbsolute {
            value: value.to_owned(),
        });
    }
    if value.split('/').any(|component| component == "..") {
        return Err(ValueError::ParentComponent {
            value: value.to_owned(),
        });
    }
    Ok(())
}

/// A count written as a text: digits only, with a value from 1 to 4 294 967 295.
pub(crate) fn count_from_text(value: &str) -> Result<u32, ValueError> {
    let refused = || ValueError::NotACount {
        value: value.to_owned(),
    };
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(refused());
    }
    match value.parse::<u32>() {
        Ok(count) if count >= 1 => Ok(count),
        _ => Err(refused()),
    }
}

/// A count written as an integer of the main file: from 1 to 4 294 967 295.
pub(crate) fn count_from_integer(value: i64) -> Result<u32, ValueError> {
    match u32::try_from(value) {
        Ok(count) if count >= 1 => Ok(count),
        _ => Err(ValueError::NotACount {
            value: value.to_string(),
        }),
    }
}

/// A time: a duration that is not zero.
pub(crate) fn time(value: &str) -> Result<Duration, ValueError> {
    let duration = Duration::from_str(value)?;
    if duration.is_zero() {
        return Err(ValueError::ZeroDuration {
            value: value.to_owned(),
        });
    }
    Ok(duration)
}

/// A switch written as a text: exactly `true` or `false`.
pub(crate) fn switch(value: &str) -> Result<bool, ValueError> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ValueError::NotABoolean {
            value: value.to_owned(),
        }),
    }
}

/// A level: one of the five texts of a log level.
pub(crate) fn level(value: &str) -> Result<LogLevel, ValueError> {
    Ok(LogLevel::from_str(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LogLevelError;

    /// Every control character: U+0000 to U+001F, U+007F, and U+0080 to U+009F.
    fn control_characters() -> impl Iterator<Item = char> {
        (0x00..=0x1f_u32)
            .chain([0x7f])
            .chain(0x80..=0x9f)
            .filter_map(char::from_u32)
    }

    // Test case 57.
    #[test]
    fn every_control_character_is_refused_in_a_path_and_in_a_text() {
        assert_eq!(control_characters().count(), 65);
        for control in control_characters() {
            let value = format!("/a{control}b");
            let refused = Err(ValueError::ControlCharacter {
                value: value.clone(),
            });
            assert_eq!(check_path(&value), refused, "path with {control:?}");
            assert_eq!(check_text(&value), refused, "text with {control:?}");
            // The control character is reported before the missing `/`.
            let relative = format!("a{control}");
            assert_eq!(
                check_path(&relative),
                Err(ValueError::ControlCharacter { value: relative })
            );
        }
        assert_eq!(check_path("/a b/\u{a0}c"), Ok(()));
        assert_eq!(check_text(" "), Ok(()));
        assert_eq!(check_text(""), Err(ValueError::Empty));
        assert_eq!(check_path(""), Err(ValueError::Empty));
    }

    #[test]
    fn a_path_is_absolute_and_has_no_parent_component() {
        for accepted in [
            "/",
            "/x//y/./z/",
            "/a/..b",
            "/a/.../c",
            "/d/b..",
            "/r/.. /p",
        ] {
            assert_eq!(check_path(accepted), Ok(()), "{accepted}");
        }
        for relative in ["data", "~/pero", "./x", "../x"] {
            assert_eq!(
                check_path(relative),
                Err(ValueError::NotAbsolute {
                    value: relative.to_owned()
                })
            );
        }
        for parent in ["/a/../b", "/..", "/a/..", "/../a", "/a//../b"] {
            assert_eq!(
                check_path(parent),
                Err(ValueError::ParentComponent {
                    value: parent.to_owned()
                })
            );
        }
    }

    // Test case 57.
    #[test]
    fn the_limits_of_a_count_are_exact() {
        let not_a_count = |value: &str| {
            Err(ValueError::NotACount {
                value: value.to_owned(),
            })
        };

        assert_eq!(count_from_text("1"), Ok(1));
        assert_eq!(count_from_text("008"), Ok(8));
        assert_eq!(count_from_text("4294967295"), Ok(u32::MAX));
        assert_eq!(count_from_text("4294967296"), not_a_count("4294967296"));
        for refused in [
            "", "0", "000", "+8", "-1", "8 ", " 8", "1_000", "0x10", "8.0", "\u{663}",
        ] {
            assert_eq!(count_from_text(refused), not_a_count(refused));
        }

        assert_eq!(count_from_integer(1), Ok(1));
        assert_eq!(count_from_integer(i64::from(u32::MAX)), Ok(u32::MAX));
        assert_eq!(
            count_from_integer(i64::from(u32::MAX) + 1),
            not_a_count("4294967296")
        );
        assert_eq!(count_from_integer(0), not_a_count("0"));
        assert_eq!(count_from_integer(-3), not_a_count("-3"));
        assert_eq!(
            count_from_integer(i64::MIN),
            not_a_count("-9223372036854775808")
        );
        assert_eq!(
            count_from_integer(i64::MAX),
            not_a_count("9223372036854775807")
        );
    }

    #[test]
    fn a_time_is_a_duration_that_is_not_zero() {
        assert_eq!(time("36h"), Ok(Duration::from_secs(129_600)));
        assert_eq!(
            time("000m"),
            Err(ValueError::ZeroDuration {
                value: "000m".to_owned()
            })
        );
        assert!(matches!(time("1w"), Err(ValueError::Duration(_))));
    }

    #[test]
    fn a_switch_is_exactly_true_or_false() {
        assert_eq!(switch("true"), Ok(true));
        assert_eq!(switch("false"), Ok(false));
        for refused in ["TRUE", "1", "yes", "true ", ""] {
            assert_eq!(
                switch(refused),
                Err(ValueError::NotABoolean {
                    value: refused.to_owned()
                })
            );
        }
    }

    #[test]
    fn a_level_is_one_of_the_five_texts() {
        assert_eq!(level("trace"), Ok(LogLevel::Trace));
        assert_eq!(
            level("INFO"),
            Err(ValueError::LogLevel(LogLevelError::Unknown {
                value: "INFO".to_owned()
            }))
        );
    }
}
