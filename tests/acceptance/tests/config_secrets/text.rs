//! Cases 33 to 50: the text of a secrets file: lines, comments, `export`, names, the three
//! forms of a value, the checks of a value and the order of the faults (specification, E1 to
//! E13, D10 to D13).
//!
//! In every case the space file is `keyed(prod, "")`. A text of a secrets file is written
//! here as a Rust literal: where a backslash of the file matters, the literal is a raw one,
//! so that a backslash and the letter n are those two characters.

use pero_config::SecretLineError;
use pero_contracts::workflow::SecretName;

use crate::support::{CaseFolder, assert_gives, assert_names, case_folder, exposed, secret};

/// The name `A` of the lines under test.
fn a() -> SecretName {
    secret("A")
}

/// A case folder with `keyed(prod, "")`.
fn prod() -> CaseFolder {
    let case = case_folder();
    case.keyed("prod", "");
    case
}

/// “A line under test”, accepted: the line is the third line of a file with good lines
/// around it, `names(prod)` is `GOOD`, `LATER` and the name, and `fetch(prod, [name])` gives
/// the name with the value.
fn assert_accepted(case_number: u32, rows: &[(&str, &str, &str)]) {
    let case = prod();
    for (row, (line, name, value)) in rows.iter().enumerate() {
        let what = format!("case {case_number}, row {}, the line {line:?}", row + 1);
        case.secrets(
            "prod",
            format!("# c\nGOOD=made-up-0\n{line}\nLATER=made-up-9\n"),
        );
        assert_names(&what, case.names("prod"), &["GOOD", "LATER", name]);
        assert_gives(&what, case.fetch("prod", &[name]), &[(name, value)]);
    }
}

/// “A line under test”, accepted, with the name `A`.
fn assert_accepted_as_a(case_number: u32, rows: &[(&str, &str)]) {
    let rows: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|(line, value)| (*line, "A", *value))
        .collect();
    assert_accepted(case_number, &rows);
}

/// “A line under test”, refused: the line is the third line of the same file, and both
/// `names(prod)` and `fetch(prod, [GOOD])` are `Line(prod, 3, why)`: the good lines around a
/// refused one give nothing (E12).
fn assert_refused(case_number: u32, rows: &[&str], why: &SecretLineError) {
    let case = prod();
    for (row, line) in rows.iter().enumerate() {
        let what = format!("case {case_number}, row {}, the line {line:?}", row + 1);
        case.secrets(
            "prod",
            format!("# c\nGOOD=made-up-0\n{line}\nLATER=made-up-9\n"),
        );
        case.assert_line(
            &format!("{what}, names"),
            case.names("prod"),
            "prod",
            3,
            why.clone(),
        );
        case.assert_line(
            &format!("{what}, fetch"),
            case.fetch("prod", &["GOOD"]),
            "prod",
            3,
            why.clone(),
        );
    }
}

#[test]
fn case_33_blank_lines_and_comments_define_nothing() {
    let case = prod();
    let texts = [
        "",
        "\n",
        "\n\n\n",
        "# only a comment",
        "# a\n\t # b\n   \n\t\n",
        "\u{feff}",
        "\u{feff}# c\n",
        "\r\n\r\n",
        "#A=made-up-1\n",
        "  #A=made-up-1\n",
    ];
    for (row, text) in texts.iter().enumerate() {
        case.secrets("prod", text);
        assert_names(
            &format!("case 33, row {}, the text {text:?}", row + 1),
            case.names("prod"),
            &[],
        );
    }
}

#[test]
fn case_34_the_ends_of_lines_and_the_byte_order_mark_do_not_change_what_a_file_defines() {
    let case = prod();
    let texts = [
        "A=made-up-1\nB=made-up-2\n",
        "A=made-up-1\nB=made-up-2",
        "A=made-up-1\r\nB=made-up-2\r\n",
        "A=made-up-1\r\nB=made-up-2",
        "A=made-up-1\r\nB=made-up-2\r",
        "\u{feff}A=made-up-1\nB=made-up-2\n",
        "\n\nA=made-up-1\n\n# c\nB=made-up-2\n\n",
        "A=made-up-1\n\r\nB='made-up-2'\r\n",
        "# a comment with \0 and \u{7} in it\nA=made-up-1\nB=made-up-2\n",
    ];
    for (row, text) in texts.iter().enumerate() {
        case.secrets("prod", text);
        assert_gives(
            &format!("case 34, row {}, the text {text:?}", row + 1),
            case.fetch("prod", &["A", "B"]),
            &[("A", "made-up-1"), ("B", "made-up-2")],
        );
    }
}

#[test]
fn case_35_a_mark_or_a_carriage_return_in_another_place_is_a_character_of_the_line() {
    let case = prod();
    let control = || SecretLineError::ControlCharacter { name: a() };
    let rows: [(&str, &str, usize, SecretLineError); 7] = [
        (
            "(a)",
            "A=made-up-1\n\u{feff}B=made-up-2\n",
            2,
            SecretLineError::NotAName,
        ),
        (
            "(b)",
            "\u{feff}\u{feff}A=made-up-1\n",
            1,
            SecretLineError::NotAName,
        ),
        ("(c)", "A=made\rup\n", 1, control()),
        ("(d)", "A=made-up-1\r\r\n", 1, control()),
        ("(e)", "A=made-up-1\rB=made-up-2\n", 1, control()),
        ("(f)", "\rA=made-up-1\n", 1, SecretLineError::NotAName),
        ("(g)", "A=made\0up\n", 1, control()),
    ];
    for (part, text, line, why) in rows {
        case.secrets("prod", text);
        case.assert_line(
            &format!("case 35 {part}"),
            case.names("prod"),
            "prod",
            line,
            why,
        );
    }
}

#[test]
fn case_36_a_bare_value_is_taken_as_it_is_written() {
    assert_accepted(
        36,
        &[
            ("A=made-up-1", "A", "made-up-1"),
            ("  A=made-up-1", "A", "made-up-1"),
            ("\t A=made-up-1", "A", "made-up-1"),
            ("A=made-up-1  \t", "A", "made-up-1"),
            ("A= \t made-up-1", "A", "made-up-1"),
            ("A1_B=x", "A1_B", "x"),
            ("A=a=b==", "A", "a=b=="),
            ("A==", "A", "="),
            ("A=a#b", "A", "a#b"),
            ("A=#made-up", "A", "#made-up"),
            ("A=~/made-up", "A", "~/made-up"),
            (
                "A=$HOME/${USER}/$(id)/`id`",
                "A",
                "$HOME/${USER}/$(id)/`id`",
            ),
            (r"A=a\nb\\c\", "A", r"a\nb\\c\"),
            (r#"A=it's"made"up"#, "A", r#"it's"made"up"#),
            ("A=made'", "A", "made'"),
            (r#"A={"k":"it's"}"#, "A", r#"{"k":"it's"}"#),
            ("A=dünï-\u{a0}-\u{2028}-✓", "A", "dünï-\u{a0}-\u{2028}-✓"),
        ],
    );
}

#[test]
fn case_37_a_value_in_single_quotes_is_the_text_between_them() {
    assert_accepted_as_a(
        37,
        &[
            ("A='made up 1'", "made up 1"),
            ("A=' made up '", " made up "),
            (r#"A='a"b\n$X # c'"#, r#"a"b\n$X # c"#),
            ("A= 'x' \t", "x"),
            (r#"A='"'"#, "\""),
            ("export A='x'", "x"),
        ],
    );
}

#[test]
fn case_38_a_value_in_double_quotes_has_two_escapes() {
    assert_accepted_as_a(
        38,
        &[
            (r#"A="made up 1""#, "made up 1"),
            (r#"A=" made up ""#, " made up "),
            (r#"A="it's $X `y` # c""#, "it's $X `y` # c"),
            (r#"A="a\"b\\c""#, r#"a"b\c"#),
            (r#"A="\\""#, r"\"),
            (r#"A="\"""#, "\""),
            (r#"A="'""#, "'"),
        ],
    );
}

#[test]
fn case_39_export_is_passed_over_and_a_name_is_a_secret_name() {
    let longest = "N".repeat(64);
    let longest_line = format!("{longest}=x");
    assert_accepted(
        39,
        &[
            ("export A=made-up-1", "A", "made-up-1"),
            ("export \t  A=made-up-1", "A", "made-up-1"),
            ("  export A=made-up-1", "A", "made-up-1"),
            (longest_line.as_str(), longest.as_str(), "x"),
            ("EXPORT=x", "EXPORT", "x"),
            ("PATH=x", "PATH", "x"),
            ("PERO_RUN_ID=x", "PERO_RUN_ID", "x"),
        ],
    );
}

#[test]
fn case_40_a_line_without_an_equals_sign_is_refused() {
    assert_refused(
        40,
        &[
            "made-up-value-1",
            "A",
            "export A",
            "export",
            "export ",
            "A: made-up-1",
            "-----BEGIN MADE UP KEY-----",
            "; a comment of another format",
        ],
        &SecretLineError::NoEquals,
    );
}

#[test]
fn case_41_a_text_in_front_of_the_equals_sign_that_is_no_secret_name_is_refused() {
    let too_long = format!("{}=x", "N".repeat(65));
    assert_refused(
        41,
        &[
            "=made-up-1",
            "a=made-up-1",
            "Token=made-up-1",
            "1A=made-up-1",
            "_A=made-up-1",
            "A B=made-up-1",
            "A =made-up-1",
            "A\t=made-up-1",
            "A-B=made-up-1",
            "A.B=made-up-1",
            "Ä=made-up-1",
            "'A'=made-up-1",
            "\"A\"=made-up-1",
            "export=made-up-1",
            "exportA=made-up-1",
            "export export A=made-up-1",
            "EXPORT A=made-up-1",
            "export =made-up-1",
            "set A=made-up-1",
            "declare -x A=made-up-1",
            "made-up-value-1==",
            too_long.as_str(),
        ],
        &SecretLineError::NotAName,
    );
}

#[test]
fn case_42_a_space_or_a_tab_in_a_bare_value_is_refused() {
    assert_refused(
        42,
        &[
            "A=made up 1",
            "A=made-up-1 # a comment",
            "A=made\tup",
            "A=a 'b'",
        ],
        &SecretLineError::Space { name: a() },
    );
}

#[test]
fn case_43_a_quote_that_nothing_closes_is_refused() {
    assert_refused(
        43,
        &[
            "A='made-up-1",
            r#"A="made-up-1"#,
            "A='",
            r#"A=""#,
            r#"A="made-up-1'"#,
            r#"A='made-up-1""#,
            r#"A="made-up-1\""#,
            r#"A="-----BEGIN MADE UP KEY-----"#,
        ],
        &SecretLineError::Unclosed { name: a() },
    );
}

#[test]
fn case_44_a_text_after_the_closing_quote_is_refused() {
    assert_refused(
        44,
        &[
            "A='made'up'",
            "A='made-up-1' # a comment",
            r#"A="made-up-1" # a comment"#,
            r#"A="made"up""#,
            "A='made''up'",
            "A=''x",
            r#"A=""""#,
        ],
        &SecretLineError::AfterQuote { name: a() },
    );
}

#[test]
fn case_45_an_escape_other_than_the_two_is_refused() {
    assert_refused(
        45,
        &[
            r#"A="line1\nline2""#,
            r#"A="made\tup""#,
            r#"A="made\$up""#,
            r#"A="made\'up""#,
            r#"A="made-up\"#,
            r#"A="made\u0041""#,
            r#"A="a\nb"#,
        ],
        &SecretLineError::Escape { name: a() },
    );
}

#[test]
fn case_46_a_control_character_in_a_value_is_refused() {
    assert_refused(
        46,
        &[
            "A=made\u{7}up",
            "A='made\tup'",
            "A=\"made\tup\"",
            "A=made\u{85}up",
            "A=made\u{7f}up",
            "A=\u{1b}[0m",
        ],
        &SecretLineError::ControlCharacter { name: a() },
    );
}

#[test]
fn case_47_an_empty_value_is_refused() {
    assert_refused(
        47,
        &["A=", "A=   \t", "A=''", "A=\"\"", "export A="],
        &SecretLineError::Empty { name: a() },
    );
}

/// The one value of `fetch(prod, [A])`, which must succeed with exactly that name.
fn value_of_a(what: &str, case: &CaseFolder) -> String {
    let mut values = exposed(what, case.fetch("prod", &["A"]));
    let keys: Vec<&str> = values.keys().map(String::as_str).collect();
    assert_eq!(keys, ["A"], "{what}: the names of the answer");
    values.remove("A").unwrap_or_default()
}

/// Compares two long values without printing them.
fn assert_long_value(what: &str, found: &str, expected: &str) {
    assert_eq!(found.len(), expected.len(), "{what}: the number of bytes");
    assert!(
        found == expected,
        "{what}: the value has the expected length and another text"
    );
}

#[test]
fn case_48_a_value_has_at_most_32768_bytes_counted_as_what_it_stands_for() {
    let case = prod();
    let v = "v".repeat(32_768);
    let w = "v".repeat(32_769);
    let u = "ü".repeat(16_384);
    let b = "\\".repeat(65_536);
    let too_long = || SecretLineError::TooLong { name: a() };

    // (a) Exactly the bound, in the three forms and with blanks around it.
    for (form, text) in [
        ("bare", format!("A={v}\n")),
        ("single quotes", format!("A='{v}'\n")),
        ("double quotes", format!("A=\"{v}\"\n")),
        ("blanks", format!("A=  {v}  \n")),
    ] {
        let what = format!("case 48 (a), {form}");
        case.secrets("prod", text);
        let found = value_of_a(&what, &case);
        assert_eq!(found.len(), 32_768, "{what}");
        assert_long_value(&what, &found, &v);
    }

    // (b) One byte more.
    for (form, text) in [
        ("bare", format!("A={w}\n")),
        ("single quotes", format!("A='{w}'\n")),
        ("double quotes", format!("A=\"{w}\"\n")),
    ] {
        let what = format!("case 48 (b), {form}");
        case.secrets("prod", text);
        case.assert_line(
            &format!("{what}, names"),
            case.names("prod"),
            "prod",
            1,
            too_long(),
        );
        case.assert_line(
            &format!("{what}, fetch"),
            case.fetch("prod", &["A"]),
            "prod",
            1,
            too_long(),
        );
    }

    // (c) Exactly the bound in characters of two bytes.
    case.secrets("prod", format!("A={u}\n"));
    let found = value_of_a("case 48 (c)", &case);
    assert_eq!(found.len(), 32_768, "case 48 (c)");
    assert_long_value("case 48 (c)", &found, &u);

    // (d) Bytes count, not characters.
    case.secrets("prod", format!("A={u}ü\n"));
    case.assert_line(
        "case 48 (d), names",
        case.names("prod"),
        "prod",
        1,
        too_long(),
    );
    case.assert_line(
        "case 48 (d), fetch",
        case.fetch("prod", &["A"]),
        "prod",
        1,
        too_long(),
    );

    // (e) An escape counts as what it stands for.
    case.secrets("prod", format!("A=\"{b}\"\n"));
    let found = value_of_a("case 48 (e)", &case);
    assert_long_value("case 48 (e)", &found, &"\\".repeat(32_768));
}

#[test]
fn case_49_a_name_that_is_defined_twice_is_refused_before_its_value_is_looked_at() {
    let case = prod();
    let rows: [(&str, &str, usize, usize); 4] = [
        ("(a)", "A=made-up-1\nB=made-up-2\n\nA=made-up-1\n", 4, 1),
        ("(b)", "# c\nA=made-up-1\nexport A='made-up-3'\nA=x\n", 3, 2),
        ("(c)", "A=made-up-1\nA=\n", 2, 1),
        ("(d)", "A=made-up-1\nA=made up\n", 2, 1),
    ];
    for (part, text, line, first_line) in rows {
        case.secrets("prod", text);
        case.assert_line(
            &format!("case 49 {part}"),
            case.names("prod"),
            "prod",
            line,
            SecretLineError::Duplicate {
                name: a(),
                first_line,
            },
        );
    }
}

#[test]
fn case_50_the_first_fault_in_reading_order_is_the_one_reported() {
    let case = prod();
    let long_with_a_bell = format!("A='{}\u{7}'\n", "v".repeat(32_768));
    let rows: [(&str, &str, usize, SecretLineError); 8] = [
        (
            "(a)",
            "A=made-up-1\nB=\nC=made up\n",
            2,
            SecretLineError::Empty { name: secret("B") },
        ),
        (
            "(b)",
            "A=made-up-1\nC=made up\nB=\n",
            2,
            SecretLineError::Space { name: secret("C") },
        ),
        (
            "(c)",
            "A=\"made\\nup\" x\n",
            1,
            SecretLineError::Escape { name: a() },
        ),
        (
            "(d)",
            "A=\"made up\" \\n\n",
            1,
            SecretLineError::AfterQuote { name: a() },
        ),
        (
            "(e)",
            "A=made up\u{7}\n",
            1,
            SecretLineError::Space { name: a() },
        ),
        (
            "(f)",
            long_with_a_bell.as_str(),
            1,
            SecretLineError::ControlCharacter { name: a() },
        ),
        ("(g)", "a b\n", 1, SecretLineError::NoEquals),
        ("(h)", "a b=\n", 1, SecretLineError::NotAName),
    ];
    for (part, text, line, why) in rows {
        case.secrets("prod", text);
        case.assert_line(
            &format!("case 50 {part}"),
            case.names("prod"),
            "prod",
            line,
            why,
        );
    }
}
