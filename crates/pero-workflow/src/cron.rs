//! The cron dialect of Pero: five fields of numbers, lists, ranges and steps.
//!
//! The reader here decides alone whether a text is a cron expression. An expression is its
//! five sets of values; the cron library gets a text that this module writes from the sets,
//! and it is used for the search in the calendar only. No function here calls itself.

use std::fmt;

use croner::Cron;
use croner::parser::{CronParser, Seconds, Year};

use crate::error::quoted;

/// One of the five fields of a cron expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CronField {
    /// The first field: the minute of the hour.
    Minute,
    /// The second field: the hour of the day.
    Hour,
    /// The third field: the day of the month.
    DayOfMonth,
    /// The fourth field: the month, where 1 is January.
    Month,
    /// The fifth field: the day of the week, where 0 is Sunday and 6 is Saturday.
    DayOfWeek,
}

impl CronField {
    /// The five fields in the order of an expression.
    pub const ALL: [CronField; 5] = [
        CronField::Minute,
        CronField::Hour,
        CronField::DayOfMonth,
        CronField::Month,
        CronField::DayOfWeek,
    ];

    /// `minute`, `hour`, `day of month`, `month` or `day of week`.
    pub const fn as_str(self) -> &'static str {
        match self {
            CronField::Minute => "minute",
            CronField::Hour => "hour",
            CronField::DayOfMonth => "day of month",
            CronField::Month => "month",
            CronField::DayOfWeek => "day of week",
        }
    }

    /// The least value of the field: 0, 0, 1, 1, 0.
    pub const fn min(self) -> u8 {
        match self {
            CronField::Minute | CronField::Hour | CronField::DayOfWeek => 0,
            CronField::DayOfMonth | CronField::Month => 1,
        }
    }

    /// The greatest value of the field: 59, 23, 31, 12, 6.
    pub const fn max(self) -> u8 {
        match self {
            CronField::Minute => 59,
            CronField::Hour => 23,
            CronField::DayOfMonth => 31,
            CronField::Month => 12,
            CronField::DayOfWeek => 6,
        }
    }

    /// The place of the field in an expression, from 0.
    const fn position(self) -> usize {
        match self {
            CronField::Minute => 0,
            CronField::Hour => 1,
            CronField::DayOfMonth => 2,
            CronField::Month => 3,
            CronField::DayOfWeek => 4,
        }
    }

    /// The set that holds every value of the field.
    const fn full(self) -> u64 {
        range_bits(self.min() as u32, self.max() as u32, 1)
    }
}

impl fmt::Display for CronField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a text is no cron expression of the dialect. `cron` is the whole text, as it was given.
///
/// The fields hold the texts in full; the `Display` text repeats at most 64 characters of
/// each, in quotes and in the debug form, so it holds no control character. No variant has a
/// source.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CronError {
    /// The text has another number of fields than five.
    #[error(
        "the cron expression {} must have 5 fields (minute, hour, day of month, month, day of week) and has {found}",
        quoted(.cron)
    )]
    FieldCount {
        /// The whole text.
        cron: String,
        /// The number of its fields.
        found: usize,
    },
    /// An entry of a field has no form of the dialect. `entry` is the entry as written.
    #[error(
        "the cron expression {} has {} in the {field} field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15",
        quoted(.cron),
        quoted(.entry)
    )]
    Entry {
        /// The whole text.
        cron: String,
        /// The field of the entry.
        field: CronField,
        /// The entry as written.
        entry: String,
    },
    /// A number is outside the range of its field. `value` is the number as written.
    #[error(
        "the cron expression {} has {} in the {field} field, which takes {}",
        quoted(.cron),
        quoted(.value),
        range_text(*.field)
    )]
    OutOfRange {
        /// The whole text.
        cron: String,
        /// The field of the number.
        field: CronField,
        /// The number as written, with its leading zeros.
        value: String,
    },
    /// A range ends before it starts. `entry` is the entry as written.
    #[error(
        "the cron expression {} has the range {} in the {field} field, which ends before it starts",
        quoted(.cron),
        quoted(.entry)
    )]
    Backwards {
        /// The whole text.
        cron: String,
        /// The field of the range.
        field: CronField,
        /// The entry as written.
        entry: String,
    },
    /// A step is 0 or larger than the distance between the ends of its range.
    #[error(
        "the cron expression {} has {} in the {field} field, whose step is 0 or larger than the distance between the ends of its range",
        quoted(.cron),
        quoted(.entry)
    )]
    Step {
        /// The whole text.
        cron: String,
        /// The field of the step.
        field: CronField,
        /// The entry as written.
        entry: String,
    },
    /// The expression names no date that exists.
    #[error(
        "the cron expression {} names no date that exists, so it would never run",
        quoted(.cron)
    )]
    NoDate {
        /// The whole text.
        cron: String,
    },
    /// The cron library refuses the expression. Never returned with the pinned library.
    #[error(
        "the cron expression {} cannot be scheduled: the cron library refuses it",
        quoted(.cron)
    )]
    Unsupported {
        /// The whole text.
        cron: String,
    },
}

/// R of the messages: the range of a field in words.
fn range_text(field: CronField) -> &'static str {
    match field {
        CronField::Minute => "0 to 59",
        CronField::Hour => "0 to 23",
        CronField::DayOfMonth => "1 to 31",
        CronField::Month => "1 to 12",
        CronField::DayOfWeek => "0 to 6 (0 is Sunday)",
    }
}

/// A cron expression of the dialect: five sets of values.
///
/// Two texts that name the same values in every field give equal expressions.
#[derive(Debug, Clone)]
pub struct CronExpr {
    /// The values of each field, in the order of [`CronField::ALL`]: bit v is set when the
    /// field names the value v.
    sets: [u64; 5],
    /// The same five sets as the cron library holds them, for the search in the calendar.
    calendar: Cron,
}

impl PartialEq for CronExpr {
    fn eq(&self, other: &CronExpr) -> bool {
        // `calendar` is made from the sets alone.
        self.sets == other.sets
    }
}

impl Eq for CronExpr {}

impl CronExpr {
    /// Reads a text. The first fault in the fixed order is the error: the number of fields,
    /// then the fields from left to right and in each its entries from left to right (the
    /// form of an entry, its two numbers, their order, its step), then an expression that
    /// names no date.
    pub fn parse(text: &str) -> Result<CronExpr, CronError> {
        let mut fields = [""; 5];
        let mut found = 0usize;
        for part in text.split([' ', '\t']).filter(|part| !part.is_empty()) {
            if let Some(slot) = fields.get_mut(found) {
                *slot = part;
            }
            found = found.saturating_add(1);
        }
        if found != fields.len() {
            return Err(CronError::FieldCount {
                cron: text.to_owned(),
                found,
            });
        }

        let mut sets = [0u64; 5];
        for ((field, written), set) in CronField::ALL.into_iter().zip(fields).zip(&mut sets) {
            *set = read_field(field, written).map_err(|fault| fault.into_error(text, field))?;
        }

        if !names_a_date(&sets) {
            return Err(CronError::NoDate {
                cron: text.to_owned(),
            });
        }

        let parser = CronParser::builder()
            .seconds(Seconds::Disallowed)
            .year(Year::Disallowed)
            .build();
        match parser.parse(&canonical(&sets)) {
            Ok(calendar) => Ok(CronExpr { sets, calendar }),
            // What the library says is dropped: the text of the file is in the error.
            Err(_) => Err(CronError::Unsupported {
                cron: text.to_owned(),
            }),
        }
    }

    /// The values that the field names, ascending, without repeats.
    pub fn values(&self, field: CronField) -> Vec<u8> {
        let set = self.set(field);
        (field.min()..=field.max())
            .filter(|&value| set & (1u64 << value) != 0)
            .collect()
    }

    /// Whether the hour field names all 24 hours, however it is written. The minute and the
    /// day fields play no part.
    pub fn is_round_the_clock(&self) -> bool {
        self.set(CronField::Hour) == CronField::Hour.full()
    }

    /// The expression as the cron library holds it.
    pub(crate) fn calendar(&self) -> &Cron {
        &self.calendar
    }

    fn set(&self, field: CronField) -> u64 {
        self.sets.get(field.position()).copied().unwrap_or(0)
    }
}

/// The fault of one entry, before it is put together with the text and the field.
enum Fault<'a> {
    Entry(&'a str),
    OutOfRange(&'a str),
    Backwards(&'a str),
    Step(&'a str),
}

impl Fault<'_> {
    fn into_error(self, cron: &str, field: CronField) -> CronError {
        let cron = cron.to_owned();
        match self {
            Fault::Entry(entry) => CronError::Entry {
                cron,
                field,
                entry: entry.to_owned(),
            },
            Fault::OutOfRange(value) => CronError::OutOfRange {
                cron,
                field,
                value: value.to_owned(),
            },
            Fault::Backwards(entry) => CronError::Backwards {
                cron,
                field,
                entry: entry.to_owned(),
            },
            Fault::Step(entry) => CronError::Step {
                cron,
                field,
                entry: entry.to_owned(),
            },
        }
    }
}

/// The set of values that a field names, or its first fault.
fn read_field<'a>(field: CronField, written: &'a str) -> Result<u64, Fault<'a>> {
    let (min, max) = (u32::from(field.min()), u32::from(field.max()));
    if written == "*" {
        return Ok(field.full());
    }
    // `*/n` is a whole field and never an entry of a list.
    if let Some(step) = written.strip_prefix("*/")
        && let Some(step) = number(step)
    {
        return match step {
            Some(step) if (1..=max - min).contains(&step) => Ok(range_bits(min, max, step)),
            _ => Err(Fault::Step(written)),
        };
    }

    let mut set = 0u64;
    for entry in written.split(',') {
        // The form of the whole entry comes first, then its numbers.
        let (range, step) = match entry.split_once('/') {
            None => (entry, None),
            Some((range, step)) => (range, Some(number(step).ok_or(Fault::Entry(entry))?)),
        };
        let (first, last) = match range.split_once('-') {
            None => (range, None),
            Some((first, last)) => (first, Some(last)),
        };
        let start = number(first).ok_or(Fault::Entry(entry))?;
        let end = match last {
            None => None,
            Some(last) => Some((last, number(last).ok_or(Fault::Entry(entry))?)),
        };
        // A step needs a range in front of it.
        if step.is_some() && end.is_none() {
            return Err(Fault::Entry(entry));
        }

        let start = in_range(start, min, max).ok_or(Fault::OutOfRange(first))?;
        let Some((last, end)) = end else {
            set |= range_bits(start, start, 1);
            continue;
        };
        let end = in_range(end, min, max).ok_or(Fault::OutOfRange(last))?;
        if start > end {
            return Err(Fault::Backwards(entry));
        }
        let step = match step {
            None => 1,
            Some(Some(step)) if (1..=end - start).contains(&step) => step,
            Some(_) => return Err(Fault::Step(entry)),
        };
        set |= range_bits(start, end, step);
    }
    Ok(set)
}

/// The most that a number is read up to. Every range of a field and every step that can be
/// kept lies far below it.
const NUMBER_LIMIT: u32 = 1_000;

/// A number of the dialect: one or more ASCII digits. `None` when the text is no number,
/// `Some(None)` when it is a number above [`NUMBER_LIMIT`], whatever its length, and its
/// value otherwise.
fn number(text: &str) -> Option<Option<u32>> {
    if text.is_empty() {
        return None;
    }
    let mut value = Some(0u32);
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value
            .map(|value| value * 10 + u32::from(byte - b'0'))
            .filter(|&value| value <= NUMBER_LIMIT);
    }
    Some(value)
}

/// The value of a number when it lies from `min` to `max`.
fn in_range(value: Option<u32>, min: u32, max: u32) -> Option<u32> {
    value.filter(|value| (min..=max).contains(value))
}

/// The set of `start`, `start + step`, `start + 2 * step` and so on, up to `end`. Values of
/// 64 and more and a step of 0 give no bit.
const fn range_bits(start: u32, end: u32, step: u32) -> u64 {
    let mut set = 0u64;
    if step == 0 {
        return set;
    }
    let mut value = start;
    while value <= end && value < u64::BITS {
        set |= 1u64 << value;
        value += step;
    }
    set
}

/// The most days that each month can have, February counted with 29.
const MONTH_DAYS: [u32; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// Whether the expression names a date that exists in some year. It names none when its day
/// of week is open and no month that it names has a day that it names.
fn names_a_date(sets: &[u64; 5]) -> bool {
    let [_, _, days, months, weekdays] = *sets;
    if weekdays != CronField::DayOfWeek.full() {
        // A weekday comes in every month.
        return true;
    }
    let first_day = days.trailing_zeros();
    (1u32..)
        .zip(MONTH_DAYS)
        .any(|(month, length)| months & (1u64 << month) != 0 && first_day <= length)
}

/// The text of the five sets for the cron library: `*` for a field that names every value,
/// which makes the library apply the day rule by the values, and the ascending list of the
/// values otherwise.
fn canonical(sets: &[u64; 5]) -> String {
    let mut text = String::new();
    for (field, &set) in CronField::ALL.into_iter().zip(sets) {
        if !text.is_empty() {
            text.push(' ');
        }
        if set == field.full() {
            text.push('*');
            continue;
        }
        let mut first = true;
        for value in field.min()..=field.max() {
            if set & (1u64 << value) != 0 {
                if !first {
                    text.push(',');
                }
                first = false;
                text.push_str(&value.to_string());
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    /// The texts of section 6.1 of the specification.
    const ACCEPTED: [&str; 29] = [
        "0 3 * * *",
        "*/15 * * * *",
        "0 9-17 * * 1-5",
        "0,30 8-18/2 1,15 1-6 0",
        "00 03 * * *",
        "007 3 * * *",
        "  0   3 *\t* *  ",
        "30 2 29 2 *",
        "59 23 31 12 6",
        "*/59 */23 */30 */11 */6",
        "0-59 0-23 1-31 1-12 0-6",
        "*/1 */1 */1 */1 */1",
        "5-5 * * * *",
        "5,5,5 * * * *",
        "50-59/3,0-9/3 * * * *",
        "0 0-23/1 * * *",
        "0 0-22 * * *",
        "0 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23 * * *",
        "0 */2 * * *",
        "0 0 */10 * *",
        "0 0 1 */3 *",
        "0 0 * * */2",
        "0 0 1 * 1",
        "0 0 1-31 * 1",
        "0 0 1 * 0-6",
        "0 0 29-31 2 *",
        "0 0 30 2 1",
        "0 0 31 2,3 *",
        "0 0 30 4,6,9,11 *",
    ];

    fn sets_of(text: &str) -> [u64; 5] {
        match CronExpr::parse(text) {
            Ok(expression) => expression.sets,
            Err(error) => panic!("{text:?} is refused: {error}"),
        }
    }

    fn error_of(text: &str) -> CronError {
        match CronExpr::parse(text) {
            Ok(expression) => panic!("{text:?} is accepted: {expression:?}"),
            Err(error) => error,
        }
    }

    /// Case 198 (C11): the cron library takes the canonical form of every text of section
    /// 6.1, so `Unsupported` is not returned.
    #[test]
    fn the_cron_library_takes_the_canonical_form_of_every_accepted_text() {
        let parser = CronParser::builder()
            .seconds(Seconds::Disallowed)
            .year(Year::Disallowed)
            .build();
        for text in ACCEPTED {
            let sets = sets_of(text);
            let written = canonical(&sets);
            assert!(
                parser.parse(&written).is_ok(),
                "{text:?} as {written:?} is refused by the cron library"
            );
            // The canonical form is a text of the dialect and names the same sets.
            assert_eq!(sets_of(&written), sets, "{text:?} as {written:?}");
            assert!(CronExpr::parse(text).is_ok());
        }
    }

    #[test]
    fn the_canonical_form_writes_a_full_set_as_a_star_and_the_others_as_lists() {
        assert_eq!(canonical(&sets_of("0 3 * * *")), "0 3 * * *");
        assert_eq!(canonical(&sets_of("*/15 * * * *")), "0,15,30,45 * * * *");
        assert_eq!(canonical(&sets_of("0-59 0-23 1-31 1-12 0-6")), "* * * * *");
        assert_eq!(
            canonical(&sets_of("50-59/3,0-9/3 */12 1-31 */6 5,1")),
            "0,3,6,9,50,53,56,59 0,12 * 1,7 1,5"
        );
    }

    /// Gap of the acceptance tests, C10: the hour field alone decides, also when a day field
    /// is restricted.
    #[test]
    fn round_the_clock_is_judged_by_the_hour_field_alone() {
        for text in [
            "0 * 1 * *",
            "0 * * * 1",
            "0 0-23 15 6 2",
            "5 */1 31 12 *",
            "* * 29 2 *",
        ] {
            assert!(
                CronExpr::parse(text).unwrap().is_round_the_clock(),
                "{text:?}"
            );
        }
        for text in ["0 0-22 * * *", "* 1-23 * * *", "* */2 * * *", "0 3 1 * *"] {
            assert!(
                !CronExpr::parse(text).unwrap().is_round_the_clock(),
                "{text:?}"
            );
        }
    }

    /// Gap of the acceptance tests, C5: a number of any length is read without overflow, so
    /// one that is a value of the field modulo 256, 65,536 or 2^32 is still out of range.
    #[test]
    fn a_number_does_not_wrap() {
        for value in [
            "256",
            "259",
            "65536",
            "65539",
            "4294967296",
            "4294967299",
            "18446744073709551616",
            "18446744073709551619",
        ] {
            let text = format!("{value} * * * *");
            assert_eq!(
                error_of(&text),
                CronError::OutOfRange {
                    cron: text.clone(),
                    field: CronField::Minute,
                    value: value.to_owned(),
                },
            );
            let text = format!("0-{value} * * * *");
            assert_eq!(
                error_of(&text),
                CronError::OutOfRange {
                    cron: text.clone(),
                    field: CronField::Minute,
                    value: value.to_owned(),
                },
            );
            // 256 + 1, 65,536 + 3 and their kin are steps that would fit when wrapped.
            for field in [format!("*/{value}"), format!("0-59/{value}")] {
                let text = format!("{field} * * * *");
                assert_eq!(
                    error_of(&text),
                    CronError::Step {
                        cron: text.clone(),
                        field: CronField::Minute,
                        entry: field.clone(),
                    },
                );
            }
        }
        assert_eq!(number("1000"), Some(Some(1_000)));
        assert_eq!(number("1001"), Some(None));
        assert_eq!(number("0000000000000000000000059"), Some(Some(59)));
        assert_eq!(number(""), None);
        assert_eq!(number("1a"), None);
        assert_eq!(number("+1"), None);
    }

    /// Gap of the acceptance tests, E2: `value` is the number as written, with its leading
    /// zeros.
    #[test]
    fn the_value_of_an_out_of_range_number_keeps_its_leading_zeros() {
        assert_eq!(
            error_of("060 * * * *"),
            CronError::OutOfRange {
                cron: "060 * * * *".to_owned(),
                field: CronField::Minute,
                value: "060".to_owned(),
            }
        );
        assert_eq!(
            error_of("0 00-0024 * * *"),
            CronError::OutOfRange {
                cron: "0 00-0024 * * *".to_owned(),
                field: CronField::Hour,
                value: "0024".to_owned(),
            }
        );
        assert_eq!(
            error_of("0 0 000 * *").to_string(),
            "the cron expression \"0 0 000 * *\" has \"000\" in the day of month field, which takes 1 to 31"
        );
    }

    /// Gap of the acceptance tests, C1: only a space and a tab separate fields; a carriage
    /// return belongs to a field, as every other character does.
    #[test]
    fn a_carriage_return_is_part_of_a_field() {
        assert_eq!(
            error_of("0 3 * * *\r"),
            CronError::Entry {
                cron: "0 3 * * *\r".to_owned(),
                field: CronField::DayOfWeek,
                entry: "*\r".to_owned(),
            }
        );
        assert_eq!(
            error_of("0\r3 * * *"),
            CronError::FieldCount {
                cron: "0\r3 * * *".to_owned(),
                found: 4,
            }
        );
        assert_eq!(
            error_of("0 3 * * *\r\n"),
            CronError::Entry {
                cron: "0 3 * * *\r\n".to_owned(),
                field: CronField::DayOfWeek,
                entry: "*\r\n".to_owned(),
            }
        );
        // The other white space of Unicode separates nothing either.
        for separator in [
            '\n', '\r', '\u{b}', '\u{c}', '\u{a0}', '\u{2028}', '\u{3000}',
        ] {
            let text = format!("0{separator}3 * * *");
            assert_eq!(
                error_of(&text),
                CronError::FieldCount {
                    cron: text.clone(),
                    found: 4
                },
                "{text:?}"
            );
        }
    }

    /// Gap of the acceptance tests, E1: the form of the whole entry is judged before the
    /// range of its first number.
    #[test]
    fn the_form_of_an_entry_is_judged_before_its_numbers() {
        for entry in [
            "70-x", "70-", "70-80-90", "70/2", "70-80/x", "70-80/", "99-5/x", "70-+1",
        ] {
            let text = format!("{entry} * * * *");
            assert_eq!(
                error_of(&text),
                CronError::Entry {
                    cron: text.clone(),
                    field: CronField::Minute,
                    entry: entry.to_owned(),
                },
            );
        }
        // Code review 1, finding 2 (E1, 2.2 before 2.3): the range of the second number is
        // judged before the order of the two.
        for (text, field, value) in [
            ("* * 5-0 * *", CronField::DayOfMonth, "0"),
            ("* * * 12-0 *", CronField::Month, "0"),
            ("* * 31-00/2 * *", CronField::DayOfMonth, "00"),
        ] {
            assert_eq!(
                error_of(text),
                CronError::OutOfRange {
                    cron: text.to_owned(),
                    field,
                    value: value.to_owned(),
                },
            );
        }
        // And the first entry with a fault decides, whatever stands after it.
        assert_eq!(
            error_of("70,x * * * *"),
            CronError::OutOfRange {
                cron: "70,x * * * *".to_owned(),
                field: CronField::Minute,
                value: "70".to_owned(),
            }
        );
    }

    /// Gap of the acceptance tests, C5: a step is at most the distance between the ends of
    /// its range, so a step equal to it is kept and names the two ends.
    #[test]
    fn a_step_equal_to_the_distance_names_both_ends() {
        let values = |text: &str, field| CronExpr::parse(text).unwrap().values(field);
        assert_eq!(values("0-10/10 * * * *", CronField::Minute), [0, 10]);
        assert_eq!(values("5-6/1 * * * *", CronField::Minute), [5, 6]);
        assert_eq!(values("0-59/59 * * * *", CronField::Minute), [0, 59]);
        assert_eq!(values("0 0 1 2-12/10 *", CronField::Month), [2, 12]);
        assert_eq!(values("0 0 * * 0-6/6", CronField::DayOfWeek), [0, 6]);
        assert_eq!(values("0 */23 * * *", CronField::Hour), [0, 23]);
        assert_eq!(
            error_of("0-10/11 * * * *"),
            CronError::Step {
                cron: "0-10/11 * * * *".to_owned(),
                field: CronField::Minute,
                entry: "0-10/11".to_owned(),
            }
        );
    }

    #[test]
    fn an_expression_without_a_date_is_refused_only_when_the_day_of_week_is_open() {
        for text in [
            "0 0 30 2 *",
            "0 0 31 2 0-6",
            "0 0 31 4,6,9,11 */1",
            "* * 30,31 2 *",
        ] {
            assert_eq!(
                error_of(text),
                CronError::NoDate {
                    cron: text.to_owned()
                }
            );
        }
        for text in [
            "0 0 29 2 *",
            "0 0 30 2 1",
            "0 0 31 2,3 *",
            "0 0 30 4,6,9,11 *",
            "0 0 31 1 *",
            "0 0 29,31 2 *",
        ] {
            assert!(CronExpr::parse(text).is_ok(), "{text:?}");
        }
    }

    #[test]
    fn an_error_has_no_source_and_a_bounded_text() {
        let long = "\u{2028}".repeat(10_000);
        let error = CronError::Entry {
            cron: "\"".repeat(10_000),
            field: CronField::DayOfMonth,
            entry: long,
        };
        let text = error.to_string();
        assert!(text.chars().count() <= 320, "{text}");
        assert!(
            !text
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        );
        assert!(error.source().is_none());
    }
}
