//! Test cases, “The dialect” (cases 1 to 7): which texts are a cron expression, the values
//! they name, and the error of every other text.

use pero_workflow::{CronError, CronExpr, CronField};

use crate::support::{check_cron_error, cron};
use crate::table_6_1::{ACCEPTED, Accepted, Values};
use crate::table_6_2::{Fault, REFUSED, Refused};

/// The error that a row of section 6.2 names: the variant with its fields, and `cron` equal
/// to the text.
fn error_of(row: &Refused) -> CronError {
    let cron = row.text.to_owned();
    match row.fault {
        Fault::FieldCount { found } => CronError::FieldCount { cron, found },
        Fault::Entry { field, entry } => CronError::Entry {
            cron,
            field,
            entry: entry.to_owned(),
        },
        Fault::OutOfRange { field, value } => CronError::OutOfRange {
            cron,
            field,
            value: value.to_owned(),
        },
        Fault::Backwards { field, entry } => CronError::Backwards {
            cron,
            field,
            entry: entry.to_owned(),
        },
        Fault::Step { field, entry } => CronError::Step {
            cron,
            field,
            entry: entry.to_owned(),
        },
        Fault::NoDate => CronError::NoDate { cron },
    }
}

/// The values that a row of section 6.1 gives each of the five fields, in the order of
/// `CronField::ALL`. “all” is every value from `field.min()` to `field.max()`.
fn values_of(row: &Accepted) -> [(CronField, Vec<u8>); 5] {
    let cells = [
        (CronField::Minute, &row.minute),
        (CronField::Hour, &row.hour),
        (CronField::DayOfMonth, &row.day_of_month),
        (CronField::Month, &row.month),
        (CronField::DayOfWeek, &row.day_of_week),
    ];
    cells.map(|(field, cell)| {
        let values = match cell {
            Values::All => (field.min()..=field.max()).collect(),
            Values::Of(values) => values.to_vec(),
        };
        (field, values)
    })
}

/// The error of a text that must be refused.
fn refused(text: &str) -> CronError {
    match CronExpr::parse(text) {
        Err(error) => error,
        Ok(expression) => panic!("{text:?} is accepted as a cron expression: {expression:?}"),
    }
}

/// Case 1: every text of section 6.1 is an expression with the values of its row (C1 to C5),
/// ascending and without repeats, and the last column is `is_round_the_clock()` (C10). The
/// same text gives an equal value every time (G1).
#[test]
fn case_001_every_text_of_section_6_1_is_an_expression_with_the_values_of_its_row() {
    assert_eq!(ACCEPTED.len(), 29, "the rows of section 6.1");
    for (index, row) in ACCEPTED.iter().enumerate() {
        let at = format!("case 1, row {} of section 6.1, {:?}", index + 1, row.text);
        let expression = match CronExpr::parse(row.text) {
            Ok(expression) => expression,
            Err(error) => panic!("{at}: refused with {error:?}: {error}"),
        };
        assert_eq!(CronExpr::parse(row.text), Ok(expression.clone()), "{at}");

        for (field, expected) in values_of(row) {
            let values = expression.values(field);
            assert_eq!(values, expected, "{at}: the values of the {field} field");
            assert!(
                values.windows(2).all(|pair| pair[0] < pair[1]),
                "{at}: the values of the {field} field are not ascending without repeats: \
                 {values:?}"
            );
            assert_eq!(expression.values(field), values, "{at}: the {field} field");
        }
        assert_eq!(
            expression.is_round_the_clock(),
            row.round_the_clock,
            "{at}: round the clock"
        );
    }
}

/// Case 2: two texts that name the same values in every field are the same expression (C7).
#[test]
fn case_002_texts_that_name_the_same_values_are_equal_expressions() {
    let groups: [&[&str]; 3] = [
        &[
            "0 3 * * *",
            "00 03 * * *",
            "0 3 1-31 1-12 0-6",
            "  0   3 *\t* *  ",
            "0 3 */1 */1 */1",
            "0,0 3-3 * * *",
        ],
        &[
            "*/15 * * * *",
            "0,15,30,45 * * * *",
            "0-45/15 * * * *",
            "45,30,15,0,0 * * * *",
            "0-59/15 * * * *",
        ],
        &[
            "0 * * * *",
            "0 0-23 * * *",
            "0 */1 * * *",
            "0 0-11,12-23 * * *",
        ],
    ];
    for (number, group) in groups.iter().enumerate() {
        let letter = ["a", "b", "c"][number];
        let first = cron(group[0]);
        for text in group.iter() {
            let other = cron(text);
            assert_eq!(
                other, first,
                "case 2 ({letter}): {text:?} and {:?} are equal",
                group[0]
            );
            assert!(
                first == other,
                "case 2 ({letter}): {:?} == {text:?}",
                group[0]
            );
            for field in CronField::ALL {
                assert_eq!(
                    other.values(field),
                    first.values(field),
                    "case 2 ({letter}): the {field} field of {text:?} and of {:?}",
                    group[0]
                );
            }
        }
    }

    let unequal = [
        ("0 3 * * *", "0 4 * * *"),
        ("0 0 1 * 1", "0 0 1-31 * 1"),
        ("*/15 * * * *", "*/20 * * * *"),
    ];
    for (one, other) in unequal {
        assert_ne!(
            cron(one),
            cron(other),
            "case 2: {one:?} and {other:?} are not equal"
        );
        assert_ne!(
            cron(other),
            cron(one),
            "case 2: {other:?} and {one:?} are not equal"
        );
    }

    // An expression is its five sets (D4, C7), every field among them: two texts of section
    // 6.1 are equal expressions exactly when the table gives them the same values in every
    // field.
    for (index, one) in ACCEPTED.iter().enumerate() {
        for other in ACCEPTED.iter().skip(index + 1) {
            let same_values = values_of(one) == values_of(other);
            assert_eq!(
                cron(one.text) == cron(other.text),
                same_values,
                "case 2: {:?} and {:?} of section 6.1 name {} values, and `==` says otherwise",
                one.text,
                other.text,
                if same_values { "the same" } else { "other" }
            );
        }
    }
}

/// Case 3: every text of section 6.2 is refused with the variant and the fields of its row,
/// `cron` equal to the text, and the `Display` text of the last column (E1 to E3, C6, M1).
#[test]
fn case_003_every_text_of_section_6_2_is_refused_with_the_error_of_its_row() {
    assert_eq!(REFUSED.len(), 82, "the rows of section 6.2");
    for (index, row) in REFUSED.iter().enumerate() {
        let at = format!("case 3, row {} of section 6.2, {:?}", index + 1, row.text);
        let result = CronExpr::parse(row.text);
        assert_eq!(result, Err(error_of(row)), "{at}");
        assert_eq!(refused(row.text).to_string(), row.display, "{at}");
        assert_eq!(CronExpr::parse(row.text), result, "{at}");
    }
}

/// Case 4: each error of case 3 passes the check of an error (M3, M4, G6).
#[test]
fn case_004_the_errors_of_section_6_2_keep_the_rules_of_a_message() {
    for row in REFUSED {
        check_cron_error(&refused(row.text));
        check_cron_error(&error_of(row));
    }
}

/// Case 5: long and odd texts are read without a panic, in whole and without overflow (B1,
/// C5, E2, G4, M2, M3).
#[test]
fn case_005_long_and_odd_texts_are_read_in_whole() {
    // (a) A hundred digits: out of range, and Q cuts the text and the number.
    let digits = "9".repeat(100);
    let text = format!("{digits} * * * *");
    let error = refused(&text);
    assert_eq!(
        error,
        CronError::OutOfRange {
            cron: text.clone(),
            field: CronField::Minute,
            value: digits,
        },
        "case 5 (a)"
    );
    let cut = "9".repeat(64);
    assert_eq!(
        error.to_string(),
        format!(
            "the cron expression \"{cut}\"... has \"{cut}\"... in the minute field, which \
             takes 0 to 59"
        ),
        "case 5 (a)"
    );
    check_cron_error(&error);

    // (b) A list of 131,068 entries, 262,143 characters.
    let text = "5,".repeat(131_067) + "5 * * * *";
    assert_eq!(text.len(), 262_143, "case 5 (b)");
    match CronExpr::parse(&text) {
        Ok(expression) => assert_eq!(
            expression.values(CronField::Minute),
            [5],
            "case 5 (b): the minute values"
        ),
        Err(error) => panic!("case 5 (b): the list is refused: {error}"),
    }

    // (c) A step of 100,000 digits.
    let field = "*/".to_owned() + &"9".repeat(100_000);
    let text = format!("{field} * * * *");
    let error = refused(&text);
    assert_eq!(
        error,
        CronError::Step {
            cron: text.clone(),
            field: CronField::Minute,
            entry: field,
        },
        "case 5 (c)"
    );
    let length = error.to_string().chars().count();
    assert!(
        length <= 264,
        "case 5 (c): the text has {length} characters"
    );
    check_cron_error(&error);

    // (d) A step with a thousand leading zeros.
    let text = "1-5/".to_owned() + &"0".repeat(1_000) + "2 * * * *";
    match CronExpr::parse(&text) {
        Ok(expression) => assert_eq!(
            expression.values(CronField::Minute),
            [1, 3, 5],
            "case 5 (d): the minute values"
        ),
        Err(error) => panic!("case 5 (d): the text is refused: {error}"),
    }

    // (e) A number with a thousand leading zeros.
    let text = "0".repeat(1_000) + "7 3 * * *";
    match CronExpr::parse(&text) {
        Ok(expression) => {
            assert_eq!(
                expression.values(CronField::Minute),
                [7],
                "case 5 (e): the minute values"
            );
            assert_eq!(
                expression.values(CronField::Hour),
                [3],
                "case 5 (e): the hour values"
            );
        }
        Err(error) => panic!("case 5 (e): the text is refused: {error}"),
    }

    // (f) A NUL inside a field.
    let text = "a\0b 1 2 3 4";
    let error = refused(text);
    assert_eq!(
        error,
        CronError::Entry {
            cron: text.to_owned(),
            field: CronField::Minute,
            entry: "a\0b".to_owned(),
        },
        "case 5 (f)"
    );
    assert_eq!(
        error.to_string(),
        r#"the cron expression "a\0b 1 2 3 4" has "a\0b" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
        "case 5 (f)"
    );
    check_cron_error(&error);
}

/// Case 6: the text of `Unsupported`, and the bounds of M3 and M4 for errors built by hand,
/// whatever their fields hold.
#[test]
fn case_006_errors_built_by_hand_keep_the_rules_of_a_message() {
    // (a)
    let unsupported = CronError::Unsupported {
        cron: "0 3 * * *".to_owned(),
    };
    assert_eq!(
        unsupported.to_string(),
        r#"the cron expression "0 3 * * *" cannot be scheduled: the cron library refuses it"#,
        "case 6 (a)"
    );
    check_cron_error(&unsupported);

    // (b)
    let cron = "\"".repeat(10_000);
    let part = "\u{2028}".repeat(10_000);
    let field = CronField::DayOfMonth;
    let errors = [
        CronError::FieldCount {
            cron: cron.clone(),
            found: usize::MAX,
        },
        CronError::Entry {
            cron: cron.clone(),
            field,
            entry: part.clone(),
        },
        CronError::OutOfRange {
            cron: cron.clone(),
            field,
            value: part.clone(),
        },
        CronError::Backwards {
            cron: cron.clone(),
            field,
            entry: part.clone(),
        },
        CronError::Step {
            cron: cron.clone(),
            field,
            entry: part.clone(),
        },
        CronError::NoDate { cron: cron.clone() },
        CronError::Unsupported { cron: cron.clone() },
    ];
    for error in &errors {
        check_cron_error(error);
        let length = error.to_string().chars().count();
        assert!(
            length <= 320,
            "case 6 (b): the text has {length} characters: {error}"
        );
    }
}

/// Case 7: the five fields, their order, their names and their ranges (section 4, C3).
#[test]
fn case_007_the_five_fields_have_their_order_their_names_and_their_ranges() {
    assert_eq!(
        CronField::ALL,
        [
            CronField::Minute,
            CronField::Hour,
            CronField::DayOfMonth,
            CronField::Month,
            CronField::DayOfWeek,
        ],
        "case 7: the order"
    );
    let rows: [(CronField, &str, u8, u8); 5] = [
        (CronField::Minute, "minute", 0, 59),
        (CronField::Hour, "hour", 0, 23),
        (CronField::DayOfMonth, "day of month", 1, 31),
        (CronField::Month, "month", 1, 12),
        (CronField::DayOfWeek, "day of week", 0, 6),
    ];
    for (field, name, least, greatest) in rows {
        assert_eq!(field.as_str(), name, "case 7: as_str() of {field:?}");
        assert_eq!(field.to_string(), name, "case 7: to_string() of {field:?}");
        assert_eq!(field.min(), least, "case 7: min() of {field:?}");
        assert_eq!(field.max(), greatest, "case 7: max() of {field:?}");
    }

    // Section 4 gives the list as a constant and the three functions as `const fn`.
    const FIELDS: [CronField; 5] = CronField::ALL;
    const NAME: &str = CronField::DayOfMonth.as_str();
    const LEAST: u8 = CronField::DayOfMonth.min();
    const GREATEST: u8 = CronField::DayOfMonth.max();
    assert_eq!(FIELDS.len(), 5, "case 7: ALL as a constant");
    assert_eq!(
        (NAME, LEAST, GREATEST),
        ("day of month", 1, 31),
        "case 7: as_str(), min() and max() in a constant"
    );
}
