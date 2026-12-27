//! The time types of the contracts: a moment, a configured length of time and an interval.
//!
//! Everything is UTC. The text forms are strict and do not change with a library.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, Deserialize, Deserializer, Visitor};
use serde::ser::{Serialize, Serializer};

const MILLIS_PER_SECOND: i64 = 1000;
const NANOS_PER_MILLI: i128 = 1_000_000;
const MAX_MILLIS: i64 = 253_370_764_799_999;

const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_HOUR: u64 = 3600;
const SECONDS_PER_DAY: u64 = 86_400;

const TIMESTAMP_PATTERN: &str =
    r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]{3})?Z$";

/// Reads a value from one string, with the checks of its `FromStr`.
///
/// Anything but a string is rejected. When the check fails, the message of the serde error
/// holds the text of the typed error.
pub(crate) fn deserialize_text<'de, D, T>(
    deserializer: D,
    expecting: &'static str,
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: fmt::Display,
{
    struct TextVisitor<T> {
        expecting: &'static str,
        value: PhantomData<T>,
    }

    impl<T> Visitor<'_> for TextVisitor<T>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.expecting)
        }

        fn visit_str<E: de::Error>(self, text: &str) -> Result<T, E> {
            text.parse().map_err(E::custom)
        }
    }

    deserializer.deserialize_str(TextVisitor {
        expecting,
        value: PhantomData,
    })
}

/// The schema of a value that is written as one string with this pattern.
pub(crate) fn string_schema(pattern: &'static str) -> Schema {
    json_schema!({
        "type": "string",
        "pattern": pattern,
    })
}

/// Whether `bytes` has the shape of `template`: an ASCII digit where the template has `d`,
/// and the byte of the template everywhere else.
pub(crate) fn has_shape(bytes: &[u8], template: &[u8]) -> bool {
    bytes.len() == template.len()
        && bytes
            .iter()
            .zip(template)
            .all(|(byte, expected)| match expected {
                b'd' => byte.is_ascii_digit(),
                _ => byte == expected,
            })
}

/// The number that the ASCII digits at `start..start + len` write, or 0 outside the text.
fn number_at(bytes: &[u8], start: usize, len: usize) -> u32 {
    bytes.iter().skip(start).take(len).fold(0, |number, digit| {
        number * 10 + u32::from(digit.wrapping_sub(b'0'))
    })
}

/// A moment in UTC, to the millisecond.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(i64);

impl Timestamp {
    /// 1970-01-01T00:00:00.000Z, the earliest value.
    pub const UNIX_EPOCH: Timestamp = Timestamp(0);

    /// 9998-12-31T23:59:59.999Z, the latest value.
    pub const MAX: Timestamp = Timestamp(MAX_MILLIS);

    /// The moment this many milliseconds after 1970-01-01T00:00:00Z.
    pub const fn from_unix_millis(millis: i64) -> Result<Timestamp, TimestampError> {
        if millis < 0 || millis > MAX_MILLIS {
            Err(TimestampError::MillisOutOfRange { millis })
        } else {
            Ok(Timestamp(millis))
        }
    }

    /// The milliseconds since 1970-01-01T00:00:00Z.
    pub const fn as_unix_millis(self) -> i64 {
        self.0
    }

    /// The moment `duration` later, or `None` when it would pass [`Timestamp::MAX`].
    pub fn checked_add(self, duration: Duration) -> Option<Timestamp> {
        let millis = self.0.checked_add(duration.as_millis()?)?;
        Timestamp::from_unix_millis(millis).ok()
    }

    /// The moment `duration` earlier, or `None` when it would be before
    /// [`Timestamp::UNIX_EPOCH`].
    pub fn checked_sub(self, duration: Duration) -> Option<Timestamp> {
        let millis = self.0.checked_sub(duration.as_millis()?)?;
        Timestamp::from_unix_millis(millis).ok()
    }

    /// The moment `duration` later, or [`Timestamp::MAX`] when it would pass it.
    pub fn saturating_add(self, duration: Duration) -> Timestamp {
        self.checked_add(duration).unwrap_or(Timestamp::MAX)
    }

    /// The moment `duration` earlier, or [`Timestamp::UNIX_EPOCH`] when it would be before it.
    pub fn saturating_sub(self, duration: Duration) -> Timestamp {
        self.checked_sub(duration).unwrap_or(Timestamp::UNIX_EPOCH)
    }

    /// `self` minus `earlier`, in milliseconds; negative when `self` is the earlier one.
    pub const fn millis_since(self, earlier: Timestamp) -> i64 {
        // Both values are between 0 and MAX, so the difference cannot overflow.
        self.0 - earlier.0
    }

    /// The same moment with the milliseconds set to zero.
    pub const fn truncated_to_seconds(self) -> Timestamp {
        Timestamp(self.0 - self.0 % MILLIS_PER_SECOND)
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let moment = jiff::Timestamp::from(*self).to_zoned_datetime(jiff::tz::TimeZone::UTC);
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
            moment.year(),
            moment.month(),
            moment.day(),
            moment.hour(),
            moment.minute(),
            moment.second(),
            moment.millisecond(),
        )
    }
}

impl fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Timestamp({self})")
    }
}

impl FromStr for Timestamp {
    type Err = TimestampError;

    fn from_str(value: &str) -> Result<Timestamp, TimestampError> {
        let bytes = value.as_bytes();
        let with_millis = has_shape(bytes, b"dddd-dd-ddTdd:dd:dd.dddZ");
        if !with_millis && !has_shape(bytes, b"dddd-dd-ddTdd:dd:ddZ") {
            return Err(TimestampError::Malformed {
                value: value.to_owned(),
            });
        }
        let invalid_date = || TimestampError::InvalidDate {
            value: value.to_owned(),
        };
        let out_of_range = || TimestampError::OutOfRange {
            value: value.to_owned(),
        };

        let year = number_at(bytes, 0, 4);
        let month = number_at(bytes, 5, 2);
        let day = number_at(bytes, 8, 2);
        let hour = number_at(bytes, 11, 2);
        let minute = number_at(bytes, 14, 2);
        let second = number_at(bytes, 17, 2);
        let millis = if with_millis {
            number_at(bytes, 20, 3)
        } else {
            0
        };

        if hour > 23 || minute > 59 || second > 59 {
            return Err(invalid_date());
        }
        // The fields have at most four digits, so the conversions below cannot fail.
        let date_time = jiff::civil::DateTime::new(
            i16::try_from(year).map_err(|_| invalid_date())?,
            i8::try_from(month).map_err(|_| invalid_date())?,
            i8::try_from(day).map_err(|_| invalid_date())?,
            i8::try_from(hour).map_err(|_| invalid_date())?,
            i8::try_from(minute).map_err(|_| invalid_date())?,
            i8::try_from(second).map_err(|_| invalid_date())?,
            i32::try_from(millis * 1_000_000).map_err(|_| invalid_date())?,
        )
        .map_err(|_| invalid_date())?;

        if !(1970..=9998).contains(&year) {
            return Err(out_of_range());
        }
        let moment = date_time
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .map_err(|_| out_of_range())?
            .timestamp();
        Timestamp::try_from(moment).map_err(|_| out_of_range())
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Timestamp, D::Error> {
        deserialize_text(
            deserializer,
            "a UTC timestamp, such as 2026-12-25T03:00:00.000Z",
        )
    }
}

impl JsonSchema for Timestamp {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Timestamp")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::time::Timestamp")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "format": "date-time",
            "pattern": TIMESTAMP_PATTERN,
        })
    }
}

impl From<Timestamp> for jiff::Timestamp {
    fn from(timestamp: Timestamp) -> jiff::Timestamp {
        // Every value of `Timestamp` is inside the range of `jiff::Timestamp`, which ends on
        // 9999-12-30, so the fallback is never taken.
        jiff::Timestamp::from_millisecond(timestamp.0).unwrap_or(jiff::Timestamp::UNIX_EPOCH)
    }
}

impl TryFrom<jiff::Timestamp> for Timestamp {
    type Error = TimestampError;

    fn try_from(moment: jiff::Timestamp) -> Result<Timestamp, TimestampError> {
        // Euclidean division cuts towards the past, also before 1970.
        let millis = moment.as_nanosecond().div_euclid(NANOS_PER_MILLI);
        let millis = i64::try_from(millis).unwrap_or(if millis < 0 { i64::MIN } else { i64::MAX });
        Timestamp::from_unix_millis(millis)
    }
}

/// Why a text or a number is not a timestamp.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TimestampError {
    /// The text has neither of the two accepted shapes.
    #[error(
        "timestamp {value:?} is malformed: expected the form 2026-12-25T03:00:00Z or 2026-12-25T03:00:00.000Z"
    )]
    Malformed {
        /// The whole input.
        value: String,
    },
    /// The text has an accepted shape, but no such date or time of day exists.
    #[error("timestamp {value:?} names a date or a time of day that does not exist")]
    InvalidDate {
        /// The whole input.
        value: String,
    },
    /// The text names a real moment outside the range of a timestamp.
    #[error(
        "timestamp {value:?} is out of range: 1970-01-01T00:00:00Z to 9998-12-31T23:59:59.999Z"
    )]
    OutOfRange {
        /// The whole input.
        value: String,
    },
    /// The number of milliseconds is outside the range of a timestamp.
    #[error("{millis} milliseconds since 1970 is out of range for a timestamp")]
    MillisOutOfRange {
        /// The number that was given.
        millis: i64,
    },
}

/// A configured length of time, in whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Duration(u64);

impl Duration {
    /// No time at all.
    pub const ZERO: Duration = Duration(0);

    /// The length of this many seconds.
    pub const fn from_secs(secs: u64) -> Duration {
        Duration(secs)
    }

    /// The length in seconds.
    pub const fn as_secs(self) -> u64 {
        self.0
    }

    /// Whether the length is zero.
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// The same length as a duration of the standard library.
    pub const fn to_std(self) -> std::time::Duration {
        std::time::Duration::from_secs(self.0)
    }

    /// The length in milliseconds, or `None` when it does not fit.
    fn as_millis(self) -> Option<i64> {
        i64::try_from(self.0).ok()?.checked_mul(MILLIS_PER_SECOND)
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let secs = self.0;
        if secs == 0 {
            f.write_str("0s")
        } else if secs.is_multiple_of(SECONDS_PER_DAY) {
            write!(f, "{}d", secs / SECONDS_PER_DAY)
        } else if secs.is_multiple_of(SECONDS_PER_HOUR) {
            write!(f, "{}h", secs / SECONDS_PER_HOUR)
        } else if secs.is_multiple_of(SECONDS_PER_MINUTE) {
            write!(f, "{}m", secs / SECONDS_PER_MINUTE)
        } else {
            write!(f, "{secs}s")
        }
    }
}

impl FromStr for Duration {
    type Err = DurationError;

    fn from_str(value: &str) -> Result<Duration, DurationError> {
        let malformed = || DurationError::Malformed {
            value: value.to_owned(),
        };
        let too_large = || DurationError::TooLarge {
            value: value.to_owned(),
        };

        let (unit, digits) = value.as_bytes().split_last().ok_or_else(malformed)?;
        let seconds_per_unit = match unit {
            b's' => 1,
            b'm' => SECONDS_PER_MINUTE,
            b'h' => SECONDS_PER_HOUR,
            b'd' => SECONDS_PER_DAY,
            _ => return Err(malformed()),
        };
        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
            return Err(malformed());
        }
        let mut number: u64 = 0;
        for digit in digits {
            number = number
                .checked_mul(10)
                .and_then(|number| number.checked_add(u64::from(digit - b'0')))
                .ok_or_else(too_large)?;
        }
        number
            .checked_mul(seconds_per_unit)
            .map(Duration)
            .ok_or_else(too_large)
    }
}

impl From<Duration> for std::time::Duration {
    fn from(duration: Duration) -> std::time::Duration {
        duration.to_std()
    }
}

impl Serialize for Duration {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Duration {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
        deserialize_text(deserializer, "a duration, such as 30s, 10m, 3h or 1d")
    }
}

impl JsonSchema for Duration {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Duration")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::time::Duration")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema("^[0-9]+[smhd]$")
    }
}

/// Why a text is not a duration.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DurationError {
    /// The text is not a whole number followed by one unit.
    #[error(
        "duration {value:?} is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d"
    )]
    Malformed {
        /// The whole input.
        value: String,
    },
    /// The length is more seconds than fit.
    #[error("duration {value:?} is too large")]
    TooLarge {
        /// The whole input.
        value: String,
    },
}

/// The time from `start` up to, but not including, `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "IntervalFields")]
pub struct Interval {
    start: Timestamp,
    end: Timestamp,
}

/// The fields of an interval as they are read, before the order is checked.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct IntervalFields {
    start: Timestamp,
    end: Timestamp,
}

impl TryFrom<IntervalFields> for Interval {
    type Error = IntervalError;

    fn try_from(fields: IntervalFields) -> Result<Interval, IntervalError> {
        Interval::new(fields.start, fields.end)
    }
}

impl Interval {
    /// The interval from `start` to `end`. It may be empty, but `end` is never before `start`.
    pub fn new(start: Timestamp, end: Timestamp) -> Result<Interval, IntervalError> {
        if start <= end {
            Ok(Interval { start, end })
        } else {
            Err(IntervalError::EndBeforeStart { start, end })
        }
    }

    /// The first moment of the interval.
    pub const fn start(self) -> Timestamp {
        self.start
    }

    /// The first moment after the interval.
    pub const fn end(self) -> Timestamp {
        self.end
    }

    /// Whether the interval holds no moment at all.
    pub fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// Whether `moment` is inside: the start belongs to the interval, the end does not.
    pub fn contains(self, moment: Timestamp) -> bool {
        self.start <= moment && moment < self.end
    }
}

impl JsonSchema for Interval {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Interval")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::time::Interval")
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "object",
            "properties": {
                "start": generator.subschema_for::<Timestamp>(),
                "end": generator.subschema_for::<Timestamp>(),
            },
            "required": ["start", "end"],
            "additionalProperties": false,
        })
    }
}

/// Why two moments are not an interval.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IntervalError {
    /// The end is before the start.
    #[error("interval ends at {end}, before it starts at {start}")]
    EndBeforeStart {
        /// The start that was given.
        start: Timestamp,
        /// The end that was given.
        end: Timestamp,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn malformed(text: &str) -> Result<Timestamp, TimestampError> {
        Err(TimestampError::Malformed {
            value: text.to_owned(),
        })
    }

    #[test]
    fn timestamp_parses_both_shapes() {
        for (text, millis) in [
            ("2026-12-25T03:00:00Z", 1_798_167_600_000),
            ("2026-12-25T03:00:00.123Z", 1_798_167_600_123),
            ("2024-02-29T12:00:00Z", 1_709_208_000_000),
            ("1970-01-01T00:00:00Z", 0),
            ("9998-12-31T23:59:59.999Z", MAX_MILLIS),
        ] {
            assert_eq!(ts(text).as_unix_millis(), millis, "{text}");
        }
    }

    #[test]
    fn timestamp_display_has_three_digits_of_milliseconds() {
        let moment = Timestamp::from_unix_millis(1_798_167_600_000).unwrap();
        assert_eq!(moment.to_string(), "2026-12-25T03:00:00.000Z");
        assert_eq!(
            Timestamp::UNIX_EPOCH.to_string(),
            "1970-01-01T00:00:00.000Z"
        );
        assert_eq!(Timestamp::MAX.to_string(), "9998-12-31T23:59:59.999Z");
        assert_eq!(
            ts("2026-01-02T03:04:05.006Z").to_string(),
            "2026-01-02T03:04:05.006Z"
        );
        assert!(format!("{moment:?}").contains("2026-12-25T03:00:00.000Z"));
    }

    #[test]
    fn timestamp_text_round_trips() {
        for millis in [
            0,
            1,
            999,
            1000,
            951_782_400_000,
            1_798_167_600_123,
            MAX_MILLIS,
        ] {
            let moment = Timestamp::from_unix_millis(millis).unwrap();
            assert_eq!(ts(&moment.to_string()), moment);
        }
    }

    #[test]
    fn timestamp_rejects_other_shapes() {
        for text in [
            "",
            "2026-12-25T03:00:00+00:00",
            "2026-12-25t03:00:00Z",
            "2026-12-25T03:00:00z",
            "2026-12-25 03:00:00Z",
            "2026-12-25T03:00:00",
            "2026-12-25T03:00Z",
            "2026-12-25T03:00:00.1Z",
            "2026-12-25T03:00:00.12Z",
            "2026-12-25T03:00:00.1234Z",
            " 2026-12-25T03:00:00Z",
            "2026-12-25T03:00:00Z ",
            "２０２６-12-25T03:00:00Z",
            "2026-12-25T03:00:0\u{665}Z",
        ] {
            assert_eq!(text.parse::<Timestamp>(), malformed(text), "{text:?}");
        }
    }

    #[test]
    fn timestamp_rejects_dates_that_do_not_exist() {
        for text in [
            "2026-00-10T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-01-00T00:00:00Z",
            "2026-02-30T00:00:00Z",
            "2026-02-29T00:00:00Z",
            "1900-02-29T00:00:00Z",
            "2026-12-25T24:00:00Z",
            "2026-12-25T03:60:00Z",
            "2026-12-25T03:00:60Z",
            "9999-02-30T00:00:00Z",
        ] {
            assert_eq!(
                text.parse::<Timestamp>(),
                Err(TimestampError::InvalidDate {
                    value: text.to_owned()
                }),
                "{text}"
            );
        }
        assert!("2000-02-29T00:00:00Z".parse::<Timestamp>().is_ok());
    }

    #[test]
    fn timestamp_rejects_times_out_of_range() {
        for text in [
            "1969-12-31T23:59:59Z",
            "0000-01-01T00:00:00Z",
            "9999-01-01T00:00:00Z",
            "9999-12-31T23:59:59.999Z",
        ] {
            assert_eq!(
                text.parse::<Timestamp>(),
                Err(TimestampError::OutOfRange {
                    value: text.to_owned()
                }),
                "{text}"
            );
        }
    }

    #[test]
    fn from_unix_millis_accepts_only_the_range() {
        assert_eq!(Timestamp::from_unix_millis(0), Ok(Timestamp::UNIX_EPOCH));
        assert_eq!(Timestamp::from_unix_millis(MAX_MILLIS), Ok(Timestamp::MAX));
        for millis in [-1, MAX_MILLIS + 1, i64::MIN, i64::MAX] {
            assert_eq!(
                Timestamp::from_unix_millis(millis),
                Err(TimestampError::MillisOutOfRange { millis })
            );
        }
    }

    #[test]
    fn timestamp_arithmetic_stays_in_the_range() {
        let t0 = ts("2026-12-25T03:00:00.250Z");
        assert_eq!(
            t0.checked_add(Duration::from_secs(90)),
            Some(ts("2026-12-25T03:01:30.250Z"))
        );
        assert_eq!(
            t0.checked_sub(Duration::from_secs(90)),
            Some(ts("2026-12-25T02:58:30.250Z"))
        );
        assert_eq!(Timestamp::MAX.checked_add(Duration::from_secs(1)), None);
        assert_eq!(
            Timestamp::MAX.checked_add(Duration::ZERO),
            Some(Timestamp::MAX)
        );
        assert_eq!(
            Timestamp::UNIX_EPOCH.checked_sub(Duration::from_secs(1)),
            None
        );
        let longest = Duration::from_secs(u64::MAX);
        assert_eq!(t0.checked_add(longest), None);
        assert_eq!(t0.checked_sub(longest), None);
        assert_eq!(t0.saturating_add(longest), Timestamp::MAX);
        assert_eq!(t0.saturating_sub(longest), Timestamp::UNIX_EPOCH);
        assert_eq!(t0.millis_since(ts("2026-12-25T03:00:00Z")), 250);
        assert_eq!(ts("2026-12-25T03:00:00Z").millis_since(t0), -250);
        assert_eq!(t0.truncated_to_seconds(), ts("2026-12-25T03:00:00Z"));
    }

    #[test]
    fn timestamp_converts_to_and_from_jiff() {
        let t0 = ts("2026-12-25T03:00:00.123Z");
        let moment = jiff::Timestamp::from(t0);
        assert_eq!(moment.as_millisecond(), 1_798_167_600_123);
        assert_eq!(Timestamp::try_from(moment), Ok(t0));
        assert_eq!(
            jiff::Timestamp::from(Timestamp::MAX).as_millisecond(),
            MAX_MILLIS
        );

        let finer = jiff::Timestamp::new(1, 999_999).unwrap();
        assert_eq!(Timestamp::try_from(finer).unwrap().as_unix_millis(), 1000);
        let just_before_1970 = jiff::Timestamp::new(-1, 999_999_999).unwrap();
        assert_eq!(
            Timestamp::try_from(just_before_1970),
            Err(TimestampError::MillisOutOfRange { millis: -1 })
        );
        assert!(Timestamp::try_from(jiff::Timestamp::MAX).is_err());
        assert!(Timestamp::try_from(jiff::Timestamp::MIN).is_err());
    }

    #[test]
    fn timestamp_json_is_one_checked_string() {
        let t0 = ts("2026-12-25T03:00:00Z");
        assert_eq!(
            serde_json::to_string(&t0).unwrap(),
            "\"2026-12-25T03:00:00.000Z\""
        );
        assert_eq!(
            serde_json::from_str::<Timestamp>("\"2026-12-25T03:00:00Z\"").unwrap(),
            t0
        );
        let error = serde_json::from_str::<Timestamp>("\"2026-02-30T00:00:00Z\"").unwrap_err();
        let typed = "2026-02-30T00:00:00Z".parse::<Timestamp>().unwrap_err();
        assert!(error.to_string().contains(&typed.to_string()));
        for text in ["1798167600000", "null", "true", "[]", "{}"] {
            assert!(serde_json::from_str::<Timestamp>(text).is_err(), "{text}");
        }
    }

    #[test]
    fn duration_parses_a_number_and_one_unit() {
        for (text, secs) in [
            ("30s", 30),
            ("10m", 600),
            ("3h", 10_800),
            ("1d", 86_400),
            ("010m", 600),
            ("0s", 0),
            ("0m", 0),
            ("0h", 0),
            ("0d", 0),
            ("18446744073709551615s", u64::MAX),
        ] {
            assert_eq!(
                text.parse::<Duration>(),
                Ok(Duration::from_secs(secs)),
                "{text}"
            );
        }
    }

    #[test]
    fn duration_rejects_other_shapes() {
        for text in [
            "",
            "10",
            "m",
            "10x",
            "10M",
            "10ms",
            "1h30m",
            "1.5h",
            "-1s",
            "+1s",
            " 1s",
            "1 s",
            "1s ",
            "𝟙𝟘m",
            "١٠m",
            "s1",
        ] {
            assert_eq!(
                text.parse::<Duration>(),
                Err(DurationError::Malformed {
                    value: text.to_owned()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn duration_rejects_more_seconds_than_fit() {
        for text in [
            "18446744073709551616s",
            "18446744073709551615m",
            "99999999999999999999999999999d",
        ] {
            assert_eq!(
                text.parse::<Duration>(),
                Err(DurationError::TooLarge {
                    value: text.to_owned()
                }),
                "{text}"
            );
        }
    }

    #[test]
    fn duration_display_uses_the_largest_exact_unit() {
        for (secs, text) in [
            (0, "0s"),
            (86_400, "1d"),
            (129_600, "36h"),
            (7200, "2h"),
            (5400, "90m"),
            (90, "90s"),
            (60, "1m"),
            (u64::MAX, "18446744073709551615s"),
        ] {
            let duration = Duration::from_secs(secs);
            assert_eq!(duration.to_string(), text);
            assert_eq!(text.parse::<Duration>(), Ok(duration));
        }
    }

    #[test]
    fn duration_constants_and_conversions() {
        assert_eq!(Duration::ZERO, Duration::default());
        assert!(Duration::ZERO.is_zero());
        assert!(!Duration::from_secs(1).is_zero());
        assert!(Duration::from_secs(1) < Duration::from_secs(2));
        assert_eq!(Duration::from_secs(90).as_secs(), 90);
        assert_eq!(
            Duration::from_secs(90).to_std(),
            std::time::Duration::from_secs(90)
        );
        assert_eq!(
            std::time::Duration::from(Duration::from_secs(u64::MAX)),
            std::time::Duration::from_secs(u64::MAX)
        );
    }

    #[test]
    fn duration_reads_from_json_and_yaml() {
        let ten_minutes = Duration::from_secs(600);
        assert_eq!(serde_json::to_string(&ten_minutes).unwrap(), "\"10m\"");
        assert_eq!(
            serde_json::from_str::<Duration>("\"600s\"").unwrap(),
            ten_minutes
        );
        assert_eq!(
            serde_saphyr::from_str::<Duration>("10m").unwrap(),
            ten_minutes
        );
        let error = serde_json::from_str::<Duration>("\"10\"").unwrap_err();
        let typed = "10".parse::<Duration>().unwrap_err();
        assert!(error.to_string().contains(&typed.to_string()));
        assert!(serde_json::from_str::<Duration>("10").is_err());
    }

    #[test]
    fn interval_checks_the_order() {
        let start = ts("2026-12-09T03:00:00Z");
        let end = ts("2026-12-10T03:00:00Z");
        let interval = Interval::new(start, end).unwrap();
        assert_eq!(interval.start(), start);
        assert_eq!(interval.end(), end);
        assert!(!interval.is_empty());
        assert!(interval.contains(start));
        assert!(!interval.contains(end));
        assert_eq!(
            Interval::new(end, start),
            Err(IntervalError::EndBeforeStart {
                start: end,
                end: start
            })
        );

        let empty = Interval::new(start, start).unwrap();
        assert!(empty.is_empty());
        assert!(!empty.contains(start));
    }

    #[test]
    fn interval_json_has_exactly_start_and_end() {
        let json = r#"{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"}"#;
        let interval =
            Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap();
        assert_eq!(serde_json::to_string(&interval).unwrap(), json);
        assert_eq!(serde_json::from_str::<Interval>(json).unwrap(), interval);

        assert!(serde_json::from_str::<Interval>(r#"{"start":"2026-12-09T03:00:00Z"}"#).is_err());
        assert!(
            serde_json::from_str::<Interval>(
                r#"{"start":"2026-12-09T03:00:00Z","end":"2026-12-10T03:00:00Z","x":1}"#
            )
            .is_err()
        );
        let error = serde_json::from_str::<Interval>(
            r#"{"start":"2026-12-10T03:00:00Z","end":"2026-12-09T03:00:00Z"}"#,
        )
        .unwrap_err();
        let typed =
            Interval::new(ts("2026-12-10T03:00:00Z"), ts("2026-12-09T03:00:00Z")).unwrap_err();
        assert!(error.to_string().contains(&typed.to_string()));
    }

    #[test]
    fn schemas_hold_the_patterns() {
        let timestamp = serde_json::to_value(schemars::schema_for!(Timestamp)).unwrap();
        assert_eq!(timestamp["type"], "string");
        assert_eq!(timestamp["format"], "date-time");
        assert_eq!(timestamp["pattern"], TIMESTAMP_PATTERN);

        let duration = serde_json::to_value(schemars::schema_for!(Duration)).unwrap();
        assert_eq!(duration["pattern"], "^[0-9]+[smhd]$");

        let interval = serde_json::to_value(schemars::schema_for!(Interval)).unwrap();
        assert_eq!(interval["type"], "object");
        assert_eq!(interval["additionalProperties"], false);
        assert_eq!(interval["properties"]["start"]["format"], "date-time");
        assert_eq!(interval["properties"]["end"]["pattern"], TIMESTAMP_PATTERN);
        assert_eq!(interval["title"], "Interval");
    }
}
