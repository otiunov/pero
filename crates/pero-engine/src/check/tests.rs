//! What the acceptance tests of `check_result` cannot reach from outside: the two path
//! rules, the text of every error, the retriever itself, and what the keyword `format`
//! asserts.

use jsonschema::Retrieve;
use pero_contracts::workflow::ResultCheck;
use pero_platform::WalkError;

use super::*;
use crate::checker::NoCheckerError;

/// Case 43 (CR3): the rest of a text and the path of a file.
#[test]
fn case_43_the_path_of_a_file_is_the_folder_and_the_rest_of_the_text() {
    let rows = [
        ("/d/output", "result.json", "/d/output/result.json"),
        // A folder with a `/` at its end gets no second one.
        ("/d/output/", "result.json", "/d/output/result.json"),
        ("/", "result.json", "/result.json"),
        // Parts that are `.`, and doubled `/`.
        (
            "/d/output",
            "./out//result.json",
            "/d/output/out/result.json",
        ),
        (
            "/d/output",
            "out/./result.json",
            "/d/output/out/result.json",
        ),
        ("/d/output", "out/result.json/", "/d/output/out/result.json"),
        ("/d/output/", "a///b/././c", "/d/output/a/b/c"),
        // An empty rest: the path is the folder, as it was given.
        ("/d/output", ".", "/d/output"),
        ("/d/output/", "./", "/d/output/"),
        ("/d/output", "././/.", "/d/output"),
        // A part such as `a..b` or `...` is a name.
        ("/d/output", "a..b/...", "/d/output/a..b/..."),
        // A folder that is no absolute path is passed on as it is: the open refuses it.
        ("o", "result.json", "o/result.json"),
    ];
    for (folder, text, expected) in rows {
        assert_eq!(path_of(folder, text), expected, "{folder} and {text}");
    }
}

/// CR2: the rules for a text, in their order.
#[test]
fn the_first_rule_that_applies_to_a_text_is_its_error() {
    for field in [CheckField::File, CheckField::Schema] {
        assert!(judge_text(field, "out/result.json").is_ok());
        assert!(judge_text(field, "a..b/...").is_ok());
        assert!(matches!(
            judge_text(field, ""),
            Err(CheckError::EmptyPath { field: found }) if found == field
        ));
        // A control character comes before the two rules on the path.
        assert!(matches!(
            judge_text(field, "/a/../b\u{85}"),
            Err(CheckError::ControlCharacter { field: found, text })
                if found == field && text == "/a/../b\u{85}"
        ));
        assert!(matches!(
            judge_text(field, "/../x"),
            Err(CheckError::AbsolutePath { field: found, text }) if found == field && text == "/../x"
        ));
        assert!(matches!(
            judge_text(field, "a/.."),
            Err(CheckError::ParentComponent { field: found, text })
                if found == field && text == "a/.."
        ));
    }
}

/// Case 45 (5.2, 5.3): the `Display` text of every variant of `CheckError`, for both
/// values of `field`, and that of `NoCheckerError::Absent`.
#[test]
fn case_45_the_text_of_every_error() {
    let walk = || {
        Box::new(WalkError::NotAbsolute {
            path: "o/r.json".to_owned(),
        })
    };
    let read = || std::io::Error::other("refused");
    let text = || "a\u{7}b".to_owned();
    let path = || "/d/p.json".to_owned();
    let rows: Vec<(CheckError, &str)> = vec![
        (
            CheckError::EmptyPath {
                field: CheckField::File,
            },
            "check.file is empty",
        ),
        (
            CheckError::EmptyPath {
                field: CheckField::Schema,
            },
            "check.schema is empty",
        ),
        (
            CheckError::ControlCharacter {
                field: CheckField::File,
                text: text(),
            },
            r#"check.file "a\u{7}b" holds a control character"#,
        ),
        (
            CheckError::ControlCharacter {
                field: CheckField::Schema,
                text: text(),
            },
            r#"check.schema "a\u{7}b" holds a control character"#,
        ),
        (
            CheckError::AbsolutePath {
                field: CheckField::File,
                text: "/etc/x.json".to_owned(),
            },
            r#"check.file "/etc/x.json" is an absolute path"#,
        ),
        (
            CheckError::AbsolutePath {
                field: CheckField::Schema,
                text: "/etc/x.json".to_owned(),
            },
            r#"check.schema "/etc/x.json" is an absolute path"#,
        ),
        (
            CheckError::ParentComponent {
                field: CheckField::File,
                text: "../x.json".to_owned(),
            },
            r#"check.file "../x.json" holds the path component "..""#,
        ),
        (
            CheckError::ParentComponent {
                field: CheckField::Schema,
                text: "../x.json".to_owned(),
            },
            r#"check.schema "../x.json" holds the path component "..""#,
        ),
        (
            CheckError::Open {
                field: CheckField::File,
                source: walk(),
            },
            "cannot open the result file",
        ),
        (
            CheckError::Open {
                field: CheckField::Schema,
                source: walk(),
            },
            "cannot open the schema file",
        ),
        (
            CheckError::Read {
                field: CheckField::File,
                path: path(),
                source: read(),
            },
            "cannot read the result file /d/p.json",
        ),
        (
            CheckError::Read {
                field: CheckField::Schema,
                path: path(),
                source: read(),
            },
            "cannot read the schema file /d/p.json",
        ),
        (
            CheckError::TooLarge {
                field: CheckField::File,
                path: path(),
                limit: MAX_RESULT_BYTES,
            },
            "the result file /d/p.json is larger than 262144 bytes",
        ),
        (
            CheckError::TooLarge {
                field: CheckField::Schema,
                path: path(),
                limit: MAX_SCHEMA_BYTES,
            },
            "the schema file /d/p.json is larger than 65536 bytes",
        ),
        (
            CheckError::NotJson {
                field: CheckField::File,
                path: path(),
                fault: JsonFault::Eof,
                line: 3,
                column: 0,
            },
            "the result file /d/p.json is not JSON: the text ends too early at line 3, column 0",
        ),
        (
            CheckError::NotJson {
                field: CheckField::Schema,
                path: path(),
                fault: JsonFault::Syntax,
                line: 1,
                column: 12,
            },
            "the schema file /d/p.json is not JSON: a syntax error at line 1, column 12",
        ),
        (
            CheckError::NotSchema { path: path() },
            "the schema file /d/p.json is not a JSON Schema",
        ),
        (
            CheckError::SchemaReference { path: path() },
            "the schema file /d/p.json refers to a document, a part or a meta-schema that it does not hold",
        ),
        (
            CheckError::Mismatch {
                file: "/o/r.json".to_owned(),
                schema: "/w/s.json".to_owned(),
            },
            "the result file /o/r.json does not match the schema file /w/s.json",
        ),
    ];
    for (error, expected) in &rows {
        assert_eq!(error.to_string(), *expected);
        assert!(expected.starts_with(char::is_lowercase), "{expected}");
        assert!(!expected.ends_with('.'), "{expected}");
    }

    // The causes follow in the line of the error.
    assert_eq!(
        error_line(&rows[8].0),
        "cannot open the result file: the path o/r.json does not start with /"
    );
    assert_eq!(
        error_line(&rows[10].0),
        "cannot read the result file /d/p.json: refused"
    );
    assert_eq!(
        NoCheckerError::Absent.to_string(),
        "this engine has no result checker"
    );
    // 200 D20, U8 of the specification: the value stays small.
    assert!(
        size_of::<CheckError>() <= 128,
        "{}",
        size_of::<CheckError>()
    );
}

/// CR13: the cut counts characters, not bytes, and leaves a text at the bound whole.
#[test]
fn the_cut_keeps_the_first_characters_and_marks_what_it_cut() {
    assert_eq!(cut(String::new()), "");
    let at_the_bound = "ü".repeat(MAX_CHECK_DETAIL_CHARS);
    assert_eq!(cut(at_the_bound.clone()), at_the_bound);
    let over = format!("{at_the_bound}x");
    assert_eq!(cut(over), format!("{at_the_bound}..."));
}

/// Case 49 (NW1, NW3, CR7): the retriever answers an error for every address, whatever
/// its scheme, and does nothing else: it has no member and calls nothing.
#[test]
fn case_49_the_retriever_refuses_every_address() {
    let addresses = [
        "https://example.invalid/other.json",
        "http://example.invalid/other.json",
        "file:///etc/hosts",
        "urn:example:other",
        // What the library makes of the relative reference `other.json`.
        "json-schema:///other.json",
        // Also the address of a meta-schema: the library answers that one from its own
        // copy and never asks the retriever for it.
        "https://json-schema.org/draft/2020-12/schema",
    ];
    assert_eq!(size_of::<Refusing>(), 0);
    for address in addresses {
        let Ok(uri) = jsonschema::Uri::parse(address.to_owned()) else {
            panic!("the test address {address} is no URI");
        };
        match Refusing.retrieve(&uri) {
            Ok(document) => panic!("the retriever gave {document} for {address}"),
            Err(error) => assert_eq!(
                error.to_string(),
                "a schema of a result check is one file, and no other document is read for it"
            ),
        }
    }
}

/// The two files of one call in a temporary folder.
fn judged(schema: &str, result: &str) -> Result<(), CheckError> {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let root = root.to_str().unwrap();
    std::fs::write(format!("{root}/schema.json"), schema).unwrap();
    std::fs::write(format!("{root}/result.json"), result).unwrap();
    let check = ResultCheck {
        file: "result.json".to_owned(),
        schema: "schema.json".to_owned(),
    };
    check_result(root, root, &check)
}

/// CR7 (“No other option of the library is set”), K11; the ruling of design review 2 on
/// the acceptance tests, B2. Without `$schema` a schema is read as draft 2020-12, where
/// the keyword `format` asserts nothing unless the library is told otherwise, and this
/// crate tells it nothing.
#[test]
fn the_keyword_format_asserts_nothing_in_a_schema_without_a_draft() {
    let answer = judged(r#"{"format":"ipv4"}"#, r#""x""#);
    assert!(answer.is_ok(), "{answer:?}");
    let answer = judged(r#"{"format":"ipv4"}"#, r#""127.0.0.1""#);
    assert!(answer.is_ok(), "{answer:?}");
}

/// This test pins a default of the schema library, version 0.67, and no statement of the
/// specification: under draft 7 the library asserts `format` by default (K11 says only
/// that the check does what the library does by default for the draft of the schema). If
/// a later version of the library changes that default, this test changes with it.
#[test]
fn under_draft_7_the_library_asserts_the_keyword_format_by_default() {
    let schema = r##"{"$schema":"http://json-schema.org/draft-07/schema#","format":"ipv4"}"##;
    let answer = judged(schema, r#""x""#);
    assert!(
        matches!(answer, Err(CheckError::Mismatch { .. })),
        "{answer:?}"
    );
    let answer = judged(schema, r#""127.0.0.1""#);
    assert!(answer.is_ok(), "{answer:?}");
}

/// CR9, SC5: a token that stands in both files reaches no text of an error, also not
/// through the build error of the library, whose own text quotes the schema.
#[test]
fn no_text_of_an_error_holds_a_token_of_either_file() {
    let rows = [
        (
            r#"{"type":5,"description":"tok-unit-not-real"}"#,
            r#""tok-unit-not-real""#,
        ),
        (r#"{"const":"tok-unit-not-real"}"#, r#""Tok-unit-not-real""#),
        (
            r##"{"$ref":"#/$defs/tok-unit-not-real"}"##,
            r#""tok-unit-not-real""#,
        ),
        (r#"{"pattern":"(tok-unit-not-real"}"#, "1"),
        (r#"{"type":"object"}"#, r#"{"tok-unit-not-real":"#),
    ];
    for (schema, result) in rows {
        let Err(error) = judged(schema, result) else {
            panic!("the schema {schema} and the result {result} pass");
        };
        for text in [
            error.to_string(),
            format!("{error:?}"),
            error_line(&error),
            check_detail(&error),
        ] {
            assert!(!text.to_lowercase().contains("unit-not-real"), "{text}");
        }
    }
}
