//! `check_result` called directly: the cases 26 to 36, 38, 39 and 42 (specification, 6.2 and
//! 6.3). No engine runs here, and every test is a plain test.
//!
//! The fixture of these cases: `D` is the canonical path of a temporary folder with the two
//! folders `D/o` and `D/w`; `R` is `<D>/o/result.json` and `W` is `<D>/w/schema.json`.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;

use pero_contracts::workflow::ResultCheck;
use pero_engine::{
    CheckError, CheckField, JsonFault, MAX_RESULT_BYTES, MAX_SCHEMA_BYTES, check_detail,
    check_result, error_line,
};
use pero_platform::WalkError;
use tempfile::TempDir;

use crate::kit::{S, bytes, check, put};

/// The result of the fixture.
const GOOD: &str = r#"{"rows":3}"#;

/// `ROWS` of case 35.
const ROWS: &str = r##"{"$defs":{"row":{"type":"object","properties":{"id":{"type":"integer"}}}},"type":"object","properties":{"rows":{"type":"array","items":{"$ref":"#/$defs/row"}}}}"##;

/// The folder `D` of a case.
struct Dir {
    d: String,
    // Dropping it removes the folder, so it comes last.
    _folder: TempDir,
}

impl Dir {
    /// `D` with the two folders `D/o` and `D/w`, both empty.
    fn empty() -> Dir {
        let folder = match tempfile::tempdir() {
            Ok(folder) => folder,
            Err(error) => panic!("cannot create the temporary folder of the case: {error}"),
        };
        let d = match folder.path().canonicalize() {
            Ok(d) => d,
            Err(error) => panic!("cannot resolve the temporary folder: {error}"),
        };
        let Some(d) = d.to_str().map(str::to_owned) else {
            panic!("the temporary folder {} is not UTF-8", d.display());
        };
        let dir = Dir { d, _folder: folder };
        dir.folder("o");
        dir.folder("w");
        dir
    }

    /// `D` with these two texts in `D/w/schema.json` and `D/o/result.json`.
    fn with(schema: &str, result: &str) -> Dir {
        let dir = Dir::empty();
        dir.schema(schema.as_bytes());
        dir.result(result.as_bytes());
        dir
    }

    /// The fixture of the cases: `S` and `{"rows":3}`.
    fn fixture() -> Dir {
        Dir::with(S, GOOD)
    }

    /// Creates the folder `D/<relative>`.
    fn folder(&self, relative: &str) -> String {
        let path = format!("{}/{relative}", self.d);
        if let Err(error) = fs::create_dir_all(&path) {
            panic!("cannot create the folder {path}: {error}");
        }
        path
    }

    /// `<D>/o`.
    fn o(&self) -> String {
        format!("{}/o", self.d)
    }

    /// `<D>/w`.
    fn w(&self) -> String {
        format!("{}/w", self.d)
    }

    /// `R`.
    fn r(&self) -> String {
        format!("{}/o/result.json", self.d)
    }

    /// `W`.
    fn s(&self) -> String {
        format!("{}/w/schema.json", self.d)
    }

    /// Writes or replaces `D/o/result.json`.
    fn result(&self, bytes: &[u8]) {
        put(&self.r(), bytes);
    }

    /// Writes or replaces `D/w/schema.json`.
    fn schema(&self, bytes: &[u8]) {
        put(&self.s(), bytes);
    }

    /// The one call of the fixture: `check_result("<D>/o", "<D>/w", &check)`.
    fn judge(&self) -> Result<(), CheckError> {
        check_result(&self.o(), &self.w(), &check())
    }

    /// The same call with other texts of the check.
    fn judge_texts(&self, file: &str, schema: &str) -> Result<(), CheckError> {
        let check = ResultCheck {
            file: file.to_owned(),
            schema: schema.to_owned(),
        };
        check_result(&self.o(), &self.w(), &check)
    }
}

/// What a row expects of a schema and a result that can both be read.
#[derive(Debug, Clone, Copy)]
enum Judged {
    /// `Ok(())`.
    Passes,
    /// `Err(CheckError::Mismatch { file: R, schema: W })`.
    Mismatch,
}

use Judged::{Mismatch, Passes};

/// Fails unless `answer` is what the row expects for the two files of `dir`.
fn assert_judged(dir: &Dir, answer: Result<(), CheckError>, expected: Judged, row: &str) {
    match (expected, answer) {
        (Passes, Ok(())) => {}
        (Mismatch, Err(CheckError::Mismatch { file, schema })) => {
            assert_eq!(file, dir.r(), "{row}");
            assert_eq!(schema, dir.s(), "{row}");
        }
        (expected, answer) => panic!("{row}: not {expected:?} but {answer:?}"),
    }
}

/// Judges every row of a table of schemas and results.
fn judge_rows(rows: &[(&str, &str, Judged)]) {
    for (schema, result, expected) in rows {
        let dir = Dir::with(schema, result);
        let row = format!("the schema {schema} and the result {result}");
        assert_judged(&dir, dir.judge(), *expected, &row);
    }
}

#[test]
fn case_26_what_is_judged() {
    judge_rows(&[
        (S, r#"{"rows":3}"#, Passes),
        (S, "{\"rows\":3}\n", Passes),
        (r#"{"type":"null"}"#, "null", Passes),
        (r#"{"type":"integer"}"#, "3", Passes),
        (r#"{"type":"integer"}"#, "3.5", Mismatch),
        ("true", r#"{"anything":[1,2]}"#, Passes),
        ("{}", "null", Passes),
        ("false", "1", Mismatch),
        // Of a member that an object names twice, the last is judged.
        (S, r#"{"rows":0,"rows":3}"#, Passes),
        (S, r#"{"rows":3,"rows":0}"#, Mismatch),
    ]);
}

#[test]
fn case_27_the_texts_of_the_check() {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Rule {
        EmptyPath,
        ControlCharacter,
        AbsolutePath,
        ParentComponent,
    }
    let rows = [
        ("", Rule::EmptyPath),
        ("a\u{7}b", Rule::ControlCharacter),
        ("a\u{7f}b", Rule::ControlCharacter),
        // A control character outside ASCII (the ruling on these tests, B1; CR2).
        ("a\u{85}b", Rule::ControlCharacter),
        ("/etc/x.json", Rule::AbsolutePath),
        ("../x.json", Rule::ParentComponent),
        ("a/../x.json", Rule::ParentComponent),
        ("a/..", Rule::ParentComponent),
        ("/a/../b\u{7}", Rule::ControlCharacter),
        ("/../x", Rule::AbsolutePath),
    ];
    // The `Display` text of every error, by the text and the field.
    let mut shown = Vec::new();

    for (text, rule) in rows {
        for field in [CheckField::File, CheckField::Schema] {
            // `D/o` and `D/w` are empty.
            let dir = Dir::empty();
            let answer = match field {
                CheckField::File => dir.judge_texts(text, "schema.json"),
                CheckField::Schema => dir.judge_texts("result.json", text),
            };
            let Err(error) = answer else {
                panic!("the text {text:?} as {field:?} is not refused");
            };
            let (found, found_field, found_text) = match &error {
                CheckError::EmptyPath { field } => (Rule::EmptyPath, *field, None),
                CheckError::ControlCharacter { field, text } => {
                    (Rule::ControlCharacter, *field, Some(text.clone()))
                }
                CheckError::AbsolutePath { field, text } => {
                    (Rule::AbsolutePath, *field, Some(text.clone()))
                }
                CheckError::ParentComponent { field, text } => {
                    (Rule::ParentComponent, *field, Some(text.clone()))
                }
                other => panic!("the text {text:?} as {field:?}: {other:?}"),
            };
            assert_eq!(found, rule, "the text {text:?} as {field:?}");
            assert_eq!(found_field, field, "the text {text:?} as {field:?}");
            if let Some(found_text) = found_text {
                assert_eq!(found_text, text, "the text {text:?} as {field:?}");
            }
            shown.push((text, field, error.to_string()));
        }
    }

    let display = |text: &str, field: CheckField| -> String {
        let found = shown
            .iter()
            .find(|(shown_text, shown_field, _)| *shown_text == text && *shown_field == field);
        match found {
            Some((_, _, display)) => display.clone(),
            None => panic!("no row with the text {text:?} as {field:?}"),
        }
    };
    assert_eq!(display("", CheckField::File), "check.file is empty");
    assert_eq!(
        display("/etc/x.json", CheckField::Schema),
        r#"check.schema "/etc/x.json" is an absolute path"#
    );
    assert_eq!(
        display("../x.json", CheckField::File),
        r#"check.file "../x.json" holds the path component "..""#
    );
    // `\u{7}` is five characters and no control character.
    assert_eq!(
        display("a\u{7}b", CheckField::File),
        r#"check.file "a\u{7}b" holds a control character"#
    );
}

#[test]
fn case_28_which_fault_is_named() {
    use CheckField::{File, Schema};
    type Named = fn(&CheckError) -> bool;
    let too_large_result = "x".repeat(bytes(MAX_RESULT_BYTES) + 1);
    // `{"description":"` and `"}` are 18 bytes: one byte more than the bound.
    let too_large_schema = format!(
        r#"{{"description":"{}"}}"#,
        "a".repeat(bytes(MAX_SCHEMA_BYTES) + 1 - 18)
    );
    // `check.file`; `check.schema`; the result file; the schema file; the answer.
    type Row<'a> = (
        &'a str,
        &'a str,
        Option<&'a str>,
        Option<&'a str>,
        &'a str,
        Named,
    );
    let rows: Vec<Row> = vec![
        (
            "../r.json",
            "",
            None,
            None,
            "ParentComponent { field: File, .. }",
            |error| matches!(error, CheckError::ParentComponent { field: File, .. }),
        ),
        (
            "missing.json",
            "",
            None,
            None,
            "EmptyPath { field: Schema }",
            |error| matches!(error, CheckError::EmptyPath { field: Schema }),
        ),
        (
            "result.json",
            "schema.json",
            None,
            None,
            "Open { field: File, .. }",
            |error| matches!(error, CheckError::Open { field: File, .. }),
        ),
        (
            "result.json",
            "schema.json",
            Some(r#"{"rows":"#),
            Some(r#"{"type":"#),
            "NotJson { field: File, .. }",
            |error| matches!(error, CheckError::NotJson { field: File, .. }),
        ),
        (
            "result.json",
            "schema.json",
            Some(&too_large_result),
            None,
            "TooLarge { field: File, .. }",
            |error| matches!(error, CheckError::TooLarge { field: File, .. }),
        ),
        (
            "result.json",
            "schema.json",
            Some(r#"{"rows":0}"#),
            None,
            "Open { field: Schema, .. }",
            |error| matches!(error, CheckError::Open { field: Schema, .. }),
        ),
        (
            "result.json",
            "schema.json",
            Some(r#"{"rows":0}"#),
            Some(r#"{"type":"#),
            "NotJson { field: Schema, .. }",
            |error| matches!(error, CheckError::NotJson { field: Schema, .. }),
        ),
        (
            "result.json",
            "schema.json",
            Some(r#"{"rows":0}"#),
            Some(&too_large_schema),
            "TooLarge { field: Schema, .. }",
            |error| matches!(error, CheckError::TooLarge { field: Schema, .. }),
        ),
        (
            "result.json",
            "schema.json",
            Some(r#"{"rows":0}"#),
            Some(r#"{"type":5}"#),
            "NotSchema { .. }",
            |error| matches!(error, CheckError::NotSchema { .. }),
        ),
        (
            "result.json",
            "schema.json",
            Some(r#"{"rows":0}"#),
            Some(r#"{"$ref":"other.json"}"#),
            "SchemaReference { .. }",
            |error| matches!(error, CheckError::SchemaReference { .. }),
        ),
    ];

    for (file, schema, result_text, schema_text, expected, named) in rows {
        let dir = Dir::empty();
        if let Some(text) = result_text {
            dir.result(text.as_bytes());
        }
        if let Some(text) = schema_text {
            dir.schema(text.as_bytes());
        }
        match dir.judge_texts(file, schema) {
            Err(error) if named(&error) => {}
            other => panic!("not {expected} but {other:?}"),
        }
    }
}

/// What stands at the place of a file in a row of case 29.
#[derive(Debug, Clone, Copy)]
enum Place {
    Nothing,
    Folder,
    LinkToFile,
    LinkToNothing,
    LinkToFolder,
}

/// What a row of case 29 expects.
#[derive(Debug, Clone, Copy)]
enum Opened {
    Passes,
    NotFound,
    NotRegular,
}

/// Fails unless `answer` is `Open` with this field and the walk error that the row names.
fn assert_opened(answer: Result<(), CheckError>, field: CheckField, expected: Opened, row: &str) {
    match (expected, answer) {
        (Opened::Passes, Ok(())) => {}
        (
            Opened::NotFound,
            Err(CheckError::Open {
                field: found,
                source,
            }),
        ) => {
            assert_eq!(found, field, "{row}");
            let WalkError::Io { source: cause, .. } = &*source else {
                panic!("{row}: not WalkError::Io but {source:?}");
            };
            assert_eq!(cause.kind(), ErrorKind::NotFound, "{row}");
        }
        (
            Opened::NotRegular,
            Err(CheckError::Open {
                field: found,
                source,
            }),
        ) => {
            assert_eq!(found, field, "{row}");
            assert!(
                matches!(*source, WalkError::NotRegular { .. }),
                "{row}: not WalkError::NotRegular but {source:?}"
            );
        }
        (expected, answer) => panic!("{row}: not {expected:?} but {answer:?}"),
    }
}

#[test]
fn case_29_files_that_cannot_be_opened_and_links() {
    let rows = [
        (Place::Nothing, Opened::NotFound),
        (Place::Folder, Opened::NotRegular),
        (Place::LinkToFile, Opened::Passes),
        (Place::LinkToNothing, Opened::NotFound),
        (Place::LinkToFolder, Opened::NotRegular),
    ];

    for field in [CheckField::File, CheckField::Schema] {
        for (place, expected) in rows {
            let row = format!("{place:?} at the place of {field:?}");
            // The other file of the check is that of the fixture.
            let dir = Dir::empty();
            let (path, good) = match field {
                CheckField::File => {
                    dir.schema(S.as_bytes());
                    (dir.r(), GOOD)
                }
                CheckField::Schema => {
                    dir.result(GOOD.as_bytes());
                    (dir.s(), S)
                }
            };
            let elsewhere = dir.folder("elsewhere");
            let target = match place {
                Place::Nothing => None,
                Place::Folder => {
                    if let Err(error) = fs::create_dir(&path) {
                        panic!("{row}: cannot create the folder {path}: {error}");
                    }
                    None
                }
                Place::LinkToFile => {
                    let target = format!("{elsewhere}/good.json");
                    put(&target, good.as_bytes());
                    Some(target)
                }
                Place::LinkToNothing => Some(format!("{elsewhere}/missing.json")),
                Place::LinkToFolder => Some(elsewhere.clone()),
            };
            if let Some(target) = target
                && let Err(error) = symlink(&target, &path)
            {
                panic!("{row}: cannot link {path} to {target}: {error}");
            }

            let answer = dir.judge();

            if let (Place::Nothing, Err(error)) = (place, &answer) {
                let what = match field {
                    CheckField::File => "result",
                    CheckField::Schema => "schema",
                };
                let start = format!("cannot open the {what} file: cannot walk the path {path}: ");
                let line = error_line(error);
                assert!(line.starts_with(&start), "{row}: {line:?}");
            }
            assert_opened(answer, field, expected, &row);
        }
    }

    // A link at the place of the result to a file that does not match (the ruling on these
    // tests, B3; 5.2, CR3, CR4, CR8). The error names `R`, the path of the link, and not the
    // path of the file behind it.
    {
        let row = "a link to a file that does not match at the place of the result";
        let dir = Dir::empty();
        dir.schema(S.as_bytes());
        let elsewhere = dir.folder("elsewhere");
        let target = format!("{elsewhere}/bad.json");
        put(&target, br#"{"rows":0}"#);
        let link = dir.r();
        if let Err(error) = symlink(&target, &link) {
            panic!("{row}: cannot link {link} to {target}: {error}");
        }
        assert_judged(&dir, dir.judge(), Mismatch, row);
    }

    // A link to the output folder as the first argument.
    let dir = Dir::fixture();
    let lo = format!("{}/lo", dir.d);
    if let Err(error) = symlink(dir.o(), &lo) {
        panic!("cannot link {lo} to the folder {}: {error}", dir.o());
    }
    let answer = check_result(&lo, &dir.w(), &check());
    assert!(answer.is_ok(), "through the link {lo}: {answer:?}");

    // A first argument that is no absolute path.
    match check_result("o", &dir.w(), &check()) {
        Err(CheckError::Open {
            field: CheckField::File,
            source,
        }) => assert!(
            matches!(*source, WalkError::NotAbsolute { .. }),
            "not WalkError::NotAbsolute but {source:?}"
        ),
        other => panic!("not Open {{ field: File, .. }} but {other:?}"),
    }
}

/// `"`, `letters` times `a`, `"`: a JSON string of `letters` + 2 bytes.
fn string_of(letters: usize) -> String {
    format!("\"{}\"", "a".repeat(letters))
}

/// `{"description":"`, `letters` times `a`, `"}`: a schema of `letters` + 18 bytes.
fn described(letters: usize) -> String {
    format!(r#"{{"description":"{}"}}"#, "a".repeat(letters))
}

/// Fails unless `answer` is `TooLarge` with this field, this path and this limit.
fn assert_too_large(answer: Result<(), CheckError>, field: CheckField, path: &str, limit: u64) {
    match answer {
        Err(CheckError::TooLarge {
            field: found,
            path: found_path,
            limit: found_limit,
        }) => {
            assert_eq!(found, field);
            assert_eq!(found_path, path);
            assert_eq!(found_limit, limit);
        }
        other => panic!("not TooLarge {{ field: {field:?}, .. }} but {other:?}"),
    }
}

#[test]
fn case_30_the_two_bounds_on_the_size() {
    assert_eq!(MAX_RESULT_BYTES, 262_144);
    assert_eq!(MAX_SCHEMA_BYTES, 65_536);
    let (result_bound, schema_bound) = (bytes(MAX_RESULT_BYTES), bytes(MAX_SCHEMA_BYTES));
    let string = r#"{"type":"string"}"#;

    // A result of exactly its bound is read whole.
    let at_the_bound = string_of(result_bound - 2);
    assert_eq!(at_the_bound.len(), result_bound);
    let dir = Dir::with(string, &at_the_bound);
    let answer = dir.judge();
    assert!(
        answer.is_ok(),
        "a result of {result_bound} bytes: {answer:?}"
    );

    // One byte more.
    let over_the_bound = string_of(result_bound - 1);
    assert_eq!(over_the_bound.len(), result_bound + 1);
    let dir = Dir::with(string, &over_the_bound);
    let Err(error) = dir.judge() else {
        panic!("a result of {} bytes passes", result_bound + 1);
    };
    assert_eq!(
        error_line(&error),
        format!(
            "the result file {} is larger than {MAX_RESULT_BYTES} bytes",
            dir.r()
        )
    );
    assert_too_large(Err(error), CheckField::File, &dir.r(), MAX_RESULT_BYTES);

    // A result over its bound that is no JSON either: the bound is named, and not the text.
    let dir = Dir::with(S, &"x".repeat(result_bound + 1));
    assert_too_large(dir.judge(), CheckField::File, &dir.r(), MAX_RESULT_BYTES);

    // The bound of the schema is not that of the result.
    let larger_than_a_schema = string_of(schema_bound - 1);
    assert_eq!(larger_than_a_schema.len(), schema_bound + 1);
    let dir = Dir::with(string, &larger_than_a_schema);
    let answer = dir.judge();
    assert!(
        answer.is_ok(),
        "a result of {} bytes: {answer:?}",
        schema_bound + 1
    );

    // A schema of exactly its bound is read whole.
    let at_the_bound = described(schema_bound - 18);
    assert_eq!(at_the_bound.len(), schema_bound);
    let dir = Dir::with(&at_the_bound, "1");
    let answer = dir.judge();
    assert!(
        answer.is_ok(),
        "a schema of {schema_bound} bytes: {answer:?}"
    );

    // One byte more.
    let over_the_bound = described(schema_bound + 1 - 18);
    assert_eq!(over_the_bound.len(), schema_bound + 1);
    let dir = Dir::with(&over_the_bound, "1");
    let Err(error) = dir.judge() else {
        panic!("a schema of {} bytes passes", schema_bound + 1);
    };
    assert_eq!(
        error_line(&error),
        format!(
            "the schema file {} is larger than {MAX_SCHEMA_BYTES} bytes",
            dir.s()
        )
    );
    assert_too_large(Err(error), CheckField::Schema, &dir.s(), MAX_SCHEMA_BYTES);
}

/// What a row of case 31 expects.
#[derive(Debug, Clone, Copy)]
enum Parsed {
    Passes,
    Fault(JsonFault, usize, usize),
}

/// A row of case 31: the bytes of one of the two files, and the text of the other.
struct JsonRow {
    name: &'static str,
    field: CheckField,
    bytes: Vec<u8>,
    other: &'static str,
    expected: Parsed,
}

/// A row of the result file, judged by the schema `S`.
fn of_result(name: &'static str, bytes: &[u8], expected: Parsed) -> JsonRow {
    JsonRow {
        name,
        field: CheckField::File,
        bytes: bytes.to_vec(),
        other: S,
        expected,
    }
}

/// A row of the schema file, with the result `1`.
fn of_schema(name: &'static str, bytes: &[u8], expected: Parsed) -> JsonRow {
    JsonRow {
        name,
        field: CheckField::Schema,
        bytes: bytes.to_vec(),
        other: "1",
        expected,
    }
}

/// Judges one row of case 31 and fails unless the answer is that of the row.
fn judge_json(row: &JsonRow) {
    let dir = Dir::empty();
    let path = match row.field {
        CheckField::File => {
            dir.result(&row.bytes);
            dir.schema(row.other.as_bytes());
            dir.r()
        }
        CheckField::Schema => {
            dir.schema(&row.bytes);
            dir.result(row.other.as_bytes());
            dir.s()
        }
    };
    match (row.expected, dir.judge()) {
        (Parsed::Passes, Ok(())) => {}
        (
            Parsed::Fault(fault, line, column),
            Err(CheckError::NotJson {
                field,
                path: found_path,
                fault: found_fault,
                line: found_line,
                column: found_column,
            }),
        ) => {
            assert_eq!(field, row.field, "{}", row.name);
            assert_eq!(found_path, path, "{}", row.name);
            assert_eq!(
                (found_fault, found_line, found_column),
                (fault, line, column),
                "{}",
                row.name
            );
        }
        (expected, answer) => panic!("{}: not {expected:?} but {answer:?}", row.name),
    }
}

#[test]
fn case_31_texts_that_are_no_json() {
    use JsonFault::{Eof, Syntax};
    let rows = [
        of_result("an empty result", b"", Parsed::Fault(Eof, 1, 0)),
        of_result(
            "a result that is cut",
            br#"{"rows":"#,
            Parsed::Fault(Eof, 1, 8),
        ),
        of_result(
            "a result that is cut, between two line feeds",
            b"\n{\"rows\":\n",
            Parsed::Fault(Eof, 3, 0),
        ),
        of_result(
            "text after the result",
            br#"{"rows":3} x"#,
            Parsed::Fault(Syntax, 1, 12),
        ),
        of_result(
            "two documents",
            br#"{"rows":3}{"rows":3}"#,
            Parsed::Fault(Syntax, 1, 11),
        ),
        of_result(
            "a byte order mark",
            "\u{feff}{\"rows\":3}".as_bytes(),
            Parsed::Fault(Syntax, 1, 1),
        ),
        of_result(
            "a number that no float holds",
            br#"{"rows":1e999}"#,
            Parsed::Fault(Syntax, 1, 13),
        ),
        of_result(
            "bytes that are no UTF-8",
            b"\"\xff\"",
            Parsed::Fault(Syntax, 1, 2),
        ),
        of_result(
            "two line feeds after the result",
            b"{\"rows\":3}\n\n",
            Parsed::Passes,
        ),
        of_schema("an empty schema", b"", Parsed::Fault(Eof, 1, 0)),
        of_schema(
            "a schema that is cut",
            br#"{"type":"#,
            Parsed::Fault(Eof, 1, 8),
        ),
    ];
    for row in &rows {
        judge_json(row);
    }

    let dir = Dir::with(S, r#"{"rows":"#);
    let Err(error) = dir.judge() else {
        panic!("a result that is cut passes");
    };
    assert_eq!(
        error_line(&error),
        format!(
            "the result file {} is not JSON: the text ends too early at line 1, column 8",
            dir.r()
        )
    );
    let dir = Dir::with(S, r#"{"rows":3} x"#);
    let Err(error) = dir.judge() else {
        panic!("text after the result passes");
    };
    assert_eq!(
        error_line(&error),
        format!(
            "the result file {} is not JSON: a syntax error at line 1, column 12",
            dir.r()
        )
    );
}

/// `[` and `]`, `levels` times each: arrays, one in the other.
fn arrays(levels: usize) -> Vec<u8> {
    format!("{}{}", "[".repeat(levels), "]".repeat(levels)).into_bytes()
}

/// `{"type":"array"}` put `times` times into `{"items":` and `}`: `times` + 1 objects, one
/// in the other.
fn items(times: usize) -> Vec<u8> {
    format!(
        r#"{}{{"type":"array"}}{}"#,
        r#"{"items":"#.repeat(times),
        "}".repeat(times)
    )
    .into_bytes()
}

/// The six rows of case 31 whose document has 127, 128 or 200 levels. They are judged on a
/// thread of their own with a stack of 8 MiB (TC7): a test thread has 2 MiB.
#[test]
fn case_31_the_depth() {
    use JsonFault::Syntax;
    const STACK: usize = 8 * 1024 * 1024;

    let work = || {
        let rows = [
            JsonRow {
                other: "true",
                ..of_result("127 arrays, judged by `true`", &arrays(127), Parsed::Passes)
            },
            JsonRow {
                other: "{}",
                ..of_result("127 arrays, judged by `{}`", &arrays(127), Parsed::Passes)
            },
            JsonRow {
                other: "true",
                ..of_result("128 arrays", &arrays(128), Parsed::Fault(Syntax, 1, 128))
            },
            JsonRow {
                other: "true",
                ..of_result(
                    "200 arrays that are opened",
                    "[".repeat(200).as_bytes(),
                    Parsed::Fault(Syntax, 1, 128),
                )
            },
            JsonRow {
                other: "[]",
                ..of_schema("a schema of 127 objects", &items(126), Parsed::Passes)
            },
            JsonRow {
                other: "[]",
                ..of_schema(
                    "a schema of 128 objects",
                    &items(127),
                    Parsed::Fault(Syntax, 1, 1144),
                )
            },
        ];
        for row in &rows {
            judge_json(row);
        }
    };

    let thread = std::thread::Builder::new().stack_size(STACK).spawn(work);
    let thread = match thread {
        Ok(thread) => thread,
        Err(error) => panic!("cannot start the thread of the deep rows: {error}"),
    };
    if let Err(panic) = thread.join() {
        std::panic::resume_unwind(panic);
    }
}

#[test]
fn case_32_documents_that_are_no_schema() {
    let rows = [
        "5",
        r#""text""#,
        "null",
        "[]",
        r#"{"type":5}"#,
        r#"{"pattern":"("}"#,
        r#"{"properties":{"rows":{"minimum":"x"}}}"#,
    ];

    for schema in rows {
        let dir = Dir::with(schema, "1");
        match dir.judge() {
            Err(CheckError::NotSchema { path }) => assert_eq!(path, dir.s(), "{schema}"),
            other => panic!("the schema {schema}: not NotSchema but {other:?}"),
        }
    }

    let dir = Dir::with(r#"{"type":5}"#, "1");
    let Err(error) = dir.judge() else {
        panic!("the document {{\"type\":5}} passes as a schema");
    };
    assert_eq!(
        error_line(&error),
        format!("the schema file {} is not a JSON Schema", dir.s())
    );
}

#[test]
fn case_33_references() {
    /// What a row expects.
    #[derive(Debug, Clone, Copy)]
    enum Referred {
        Refused,
        Judged(Judged),
    }
    use Referred::Refused;
    let passes = Referred::Judged(Passes);
    let mismatch = Referred::Judged(Mismatch);
    // The schema, in which `<D>` stands for the folder of the case; the result; the answer.
    let rows = [
        (
            r#"{"$ref":"https://example.invalid/other.json"}"#,
            "1",
            Refused,
        ),
        (
            r#"{"$ref":"http://example.invalid/other.json"}"#,
            "1",
            Refused,
        ),
        (r#"{"$ref":"other.json"}"#, "1", Refused),
        (r#"{"$ref":"./other.json"}"#, "1", Refused),
        (
            r#"{"properties":{"a":{"$ref":"other.json"}}}"#,
            "1",
            Refused,
        ),
        (r#"{"$ref":"file://<D>/w/other.json"}"#, "1", Refused),
        (r#"{"$ref":"urn:example:other"}"#, "1", Refused),
        (r##"{"$ref":"#/$defs/none"}"##, "1", Refused),
        (r##"{"$ref":"#missing"}"##, "1", Refused),
        (
            r#"{"$schema":"https://example.invalid/my-meta"}"#,
            "1",
            Refused,
        ),
        (
            r#"{"$id":"https://example.invalid/a/s.json","$ref":"sibling.json"}"#,
            "1",
            Refused,
        ),
        (
            r##"{"properties":{"a":{"$dynamicRef":"https://example.invalid/x#y"}}}"##,
            "1",
            Refused,
        ),
        // The address of a meta-schema that the library carries is answered from its copy.
        (
            r#"{"$ref":"https://json-schema.org/draft/2020-12/schema"}"#,
            r#"{"type":"object"}"#,
            passes,
        ),
        (
            r#"{"$ref":"https://json-schema.org/draft/2020-12/schema"}"#,
            r#"{"type":5}"#,
            mismatch,
        ),
        (
            r##"{"$ref":"http://json-schema.org/draft-07/schema#"}"##,
            r#"{"type":"object"}"#,
            passes,
        ),
        (
            r##"{"$ref":"http://json-schema.org/draft-07/schema#"}"##,
            r#"{"type":5}"#,
            mismatch,
        ),
    ];

    for (schema, result, expected) in rows {
        let dir = Dir::empty();
        // The other file is there and holds `true`: a check that read it would pass.
        put(&format!("{}/other.json", dir.w()), b"true");
        dir.schema(schema.replace("<D>", &dir.d).as_bytes());
        dir.result(result.as_bytes());
        let row = format!("the schema {schema} and the result {result}");
        match (expected, dir.judge()) {
            (Refused, Err(CheckError::SchemaReference { path })) => {
                assert_eq!(path, dir.s(), "{row}");
            }
            (Refused, other) => panic!("{row}: not SchemaReference but {other:?}"),
            (Referred::Judged(judged), answer) => assert_judged(&dir, answer, judged, &row),
        }
    }

    let dir = Dir::with(r#"{"$ref":"https://example.invalid/other.json"}"#, "1");
    let Err(error) = dir.judge() else {
        panic!("a reference to an address passes");
    };
    assert_eq!(
        error_line(&error),
        format!(
            "the schema file {} refers to a document, a part or a meta-schema that it does not hold",
            dir.s()
        )
    );
}

#[test]
fn case_34_parts_of_the_same_file_drafts_the_boolean_schemas_a_schema_that_names_itself() {
    let part = r##"{"$defs":{"n":{"type":"integer"}},"$ref":"#/$defs/n"}"##;
    let anchor = r##"{"$id":"https://example.invalid/s.json","$defs":{"n":{"$anchor":"num","type":"integer"}},"$ref":"#num"}"##;
    let itself = r##"{"type":"object","additionalProperties":{"$ref":"#"}}"##;
    let draft_07 = r##"{"$schema":"http://json-schema.org/draft-07/schema#","type":"object"}"##;
    let draft_04 = r##"{"$schema":"http://json-schema.org/draft-04/schema#","type":"object"}"##;
    judge_rows(&[
        (part, "1", Passes),
        (part, r#""x""#, Mismatch),
        (anchor, "1", Passes),
        (anchor, r#""x""#, Mismatch),
        (r##"{"$ref":"#"}"##, r#"{"a":[1,{"b":null}]}"#, Passes),
        (itself, r#"{"a":{"b":{}}}"#, Passes),
        (itself, r#"{"a":{"b":1}}"#, Mismatch),
        (draft_07, "1", Mismatch),
        (draft_07, "{}", Passes),
        (draft_04, "1", Mismatch),
        (draft_04, "{}", Passes),
        (
            r##"{"$schema":"http://json-schema.org/draft-06/schema#","type":"object"}"##,
            "1",
            Mismatch,
        ),
        (
            r#"{"$schema":"https://json-schema.org/draft/2019-09/schema","type":"object"}"#,
            "1",
            Mismatch,
        ),
        (
            r#"{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object"}"#,
            "{}",
            Passes,
        ),
        ("false", "1", Mismatch),
        (r#"{"properties":{"a":false}}"#, r#"{"a":1}"#, Mismatch),
    ]);
}

#[test]
fn case_35_results_that_do_not_match() {
    let one_of = r#"{"enum":["api","file"]}"#;
    let pattern = r#"{"type":"string","pattern":"^[a-z]+$"}"#;
    judge_rows(&[
        (S, r#"{"rows":0}"#, Mismatch),
        (S, r#"{"rows":"3"}"#, Mismatch),
        (S, "{}", Mismatch),
        (S, r#"{"rows":3,"extra":1}"#, Mismatch),
        (S, "[1]", Mismatch),
        (ROWS, r#"{"rows":[{"id":1},{"id":"x"}]}"#, Mismatch),
        (ROWS, r#"{"rows":[{"id":1},{"id":2}]}"#, Passes),
        (one_of, r#""x""#, Mismatch),
        (one_of, r#""api""#, Passes),
        (pattern, r#""X""#, Mismatch),
        (pattern, r#""x""#, Passes),
    ]);

    let dir = Dir::with(S, r#"{"rows":0}"#);
    let Err(error) = dir.judge() else {
        panic!("the result {{\"rows\":0}} passes");
    };
    assert_eq!(
        error_line(&error),
        format!(
            "the result file {} does not match the schema file {}",
            dir.r(),
            dir.s()
        )
    );
}

#[test]
fn case_36_nothing_of_either_file_is_in_the_error() {
    use CheckField::{File, Schema};
    use JsonFault::{Eof, Syntax};
    type Named = fn(&CheckError) -> bool;
    let mismatch: Named = |error| matches!(error, CheckError::Mismatch { .. });
    let not_schema: Named = |error| matches!(error, CheckError::NotSchema { .. });
    let reference: Named = |error| matches!(error, CheckError::SchemaReference { .. });
    let one_of = r#"{"enum":["api","file"]}"#;
    let pattern = r#"{"type":"string","pattern":"^[a-z]+$"}"#;
    // The schema; the result; the answer.
    let rows: Vec<(&str, &str, &str, Named)> = vec![
        (
            S,
            r#"{"rows":3,"tok-205-not-real":1}"#,
            "Mismatch",
            mismatch,
        ),
        (S, r#"{"rows":"tok-205-not-real"}"#, "Mismatch", mismatch),
        (
            ROWS,
            r#"{"rows":[{"id":1},{"id":"tok-205-not-real"}]}"#,
            "Mismatch",
            mismatch,
        ),
        (one_of, r#""tok-205-not-real""#, "Mismatch", mismatch),
        (pattern, r#""TOK-205-not-real""#, "Mismatch", mismatch),
        (
            S,
            r#""tok-205-not-real"#,
            "NotJson { field: File, fault: Eof, line: 1, column: 17, .. }",
            |error| {
                matches!(
                    error,
                    CheckError::NotJson {
                        field: File,
                        fault: Eof,
                        line: 1,
                        column: 17,
                        ..
                    }
                )
            },
        ),
        (
            S,
            r#"{"rows":3} tok-205-not-real"#,
            "NotJson { field: File, fault: Syntax, line: 1, column: 12, .. }",
            |error| {
                matches!(
                    error,
                    CheckError::NotJson {
                        field: File,
                        fault: Syntax,
                        line: 1,
                        column: 12,
                        ..
                    }
                )
            },
        ),
        (
            S,
            "tok-205-not-real",
            "NotJson { field: File, fault: Syntax, line: 1, column: 2, .. }",
            |error| {
                matches!(
                    error,
                    CheckError::NotJson {
                        field: File,
                        fault: Syntax,
                        line: 1,
                        column: 2,
                        ..
                    }
                )
            },
        ),
        (r#"{"const":"key-205-not-real"}"#, "1", "Mismatch", mismatch),
        (
            r#"{"properties":{"key-205-not-real":{"type":"integer"}}}"#,
            r#"{"key-205-not-real":"x"}"#,
            "Mismatch",
            mismatch,
        ),
        (
            r#"{"type":5,"description":"key-205-not-real"}"#,
            "1",
            "NotSchema { .. }",
            not_schema,
        ),
        (
            r#"{"properties":{"key-205-not-real":{"minimum":"x"}}}"#,
            "1",
            "NotSchema { .. }",
            not_schema,
        ),
        (
            r#"{"$ref":"https://example.invalid/key-205-not-real.json"}"#,
            "1",
            "SchemaReference { .. }",
            reference,
        ),
        (
            r##"{"$ref":"#/$defs/key-205-not-real"}"##,
            "1",
            "SchemaReference { .. }",
            reference,
        ),
        (
            r#"{"description":"key-205-not-real"#,
            "1",
            "NotJson { field: Schema, fault: Eof, line: 1, column: 32, .. }",
            |error| {
                matches!(
                    error,
                    CheckError::NotJson {
                        field: Schema,
                        fault: Eof,
                        line: 1,
                        column: 32,
                        ..
                    }
                )
            },
        ),
    ];

    for (schema, result, expected, named) in rows {
        let dir = Dir::with(schema, result);
        let row = format!("the schema {schema} and the result {result}");
        let error = match dir.judge() {
            Err(error) if named(&error) => error,
            other => panic!("{row}: not {expected} but {other:?}"),
        };
        let texts = [
            ("Display", format!("{error}")),
            ("Debug", format!("{error:?}")),
            ("error_line", error_line(&error)),
            ("check_detail", check_detail(&error)),
        ];
        for (which, text) in texts {
            assert!(
                !text.to_lowercase().contains("205-not-real"),
                "{row}: the {which} text of the error holds the token: {text}"
            );
        }
    }
}

#[test]
fn case_38_nothing_is_kept_between_two_calls() {
    let dir = Dir::fixture();
    let first = dir.judge();
    assert!(first.is_ok(), "the files of the fixture: {first:?}");

    dir.schema(br#"{"type":"array"}"#);
    assert_judged(&dir, dir.judge(), Mismatch, "after the schema was replaced");

    dir.result(b"[]");
    assert_judged(&dir, dir.judge(), Passes, "after the result was replaced");

    if let Err(error) = fs::remove_file(dir.s()) {
        panic!("cannot remove the schema file {}: {error}", dir.s());
    }
    let last = dir.judge();
    assert!(
        matches!(
            last,
            Err(CheckError::Open {
                field: CheckField::Schema,
                ..
            })
        ),
        "after the schema file was removed: {last:?}"
    );
}

#[test]
fn case_39_how_the_two_paths_are_built() {
    // A folder with a `/` at its end, parts that are `.`, a doubled `/`.
    let dir = Dir::empty();
    let out = dir.folder("o/out");
    let schemas = dir.folder("w/schemas");
    put(&format!("{out}/result.json"), br#"{"rows":0}"#);
    put(&format!("{schemas}/s.json"), S.as_bytes());
    let check = ResultCheck {
        file: "./out//result.json".to_owned(),
        schema: "schemas/./s.json".to_owned(),
    };
    match check_result(&dir.o(), &format!("{}/", dir.w()), &check) {
        Err(CheckError::Mismatch { file, schema }) => {
            assert_eq!(file, format!("{}/o/out/result.json", dir.d));
            assert_eq!(schema, format!("{}/w/schemas/s.json", dir.d));
        }
        other => panic!("not Mismatch but {other:?}"),
    }

    // The text `.` names the folder itself.
    let dir = Dir::fixture();
    match dir.judge_texts(".", "schema.json") {
        Err(CheckError::Open {
            field: CheckField::File,
            source,
        }) => assert!(
            matches!(*source, WalkError::NotRegular { .. }),
            "not WalkError::NotRegular but {source:?}"
        ),
        other => panic!("the text `.`: not Open {{ field: File, .. }} but {other:?}"),
    }

    // A `/` at the end of the text.
    let answer = dir.judge_texts("result.json/", "schema.json");
    assert!(answer.is_ok(), "the text `result.json/`: {answer:?}");

    // A part such as `a..b` or `...` is a name.
    put(&format!("{}/a..b.json", dir.o()), GOOD.as_bytes());
    let answer = dir.judge_texts("a..b.json", "schema.json");
    assert!(answer.is_ok(), "the text `a..b.json`: {answer:?}");
    put(&format!("{}/...", dir.o()), GOOD.as_bytes());
    let answer = dir.judge_texts("...", "schema.json");
    assert!(answer.is_ok(), "the text `...`: {answer:?}");
}

/// `TREE` of case 42.
const TREE: &str = r##"{"$ref":"#/$defs/node","$defs":{"node":{"anyOf":[{"$ref":"#/$defs/a"},{"$ref":"#/$defs/b"}]},"a":{"type":"object","required":["kind"],"properties":{"kind":{"const":"a"},"child":{"$ref":"#/$defs/node"}}},"b":{"type":"object","required":["kind"],"properties":{"kind":{"const":"b"},"child":{"$ref":"#/$defs/node"}}}}}"##;

/// `K1` of case 42: the definitions `l0` to `l19`, each `{"anyOf":[N,N]}` with N a reference
/// to the next, and `l20`, which is `{"type":"string"}`.
fn k1() -> String {
    let mut definitions: Vec<String> = (0..20)
        .map(|k| {
            let next = format!(r##"{{"$ref":"#/$defs/l{}"}}"##, k + 1);
            format!(r#""l{k}":{{"anyOf":[{next},{next}]}}"#)
        })
        .collect();
    definitions.push(r#""l20":{"type":"string"}"#.to_owned());
    format!(
        r##"{{"$ref":"#/$defs/l0","$defs":{{{}}}}}"##,
        definitions.join(",")
    )
}

/// 15 times `{"kind":"a","child":`, then `innermost`, then 15 times `}`.
fn chain(innermost: &str) -> String {
    format!(
        "{}{innermost}{}",
        r#"{"kind":"a","child":"#.repeat(15),
        "}".repeat(15)
    )
}

#[test]
fn case_42_the_documents_of_the_review_that_are_safe_to_judge() {
    assert_eq!(TREE.len(), 314);
    let k1 = k1();
    assert_eq!(k1.len(), 1_307);
    let broken = chain(r#"{"kind":"c"}"#);
    assert_eq!(broken.len(), 327);

    judge_rows(&[
        (TREE, &broken, Mismatch),
        (TREE, &chain(r#"{"kind":"a"}"#), Passes),
        (
            TREE,
            r#"{"kind":"b","child":{"kind":"a","child":{"kind":"b"}}}"#,
            Passes,
        ),
        (&k1, "1", Mismatch),
    ]);
}
