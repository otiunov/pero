//! `check_detail`, the small types, the constants and `NoChecker`: the cases 37, 40 and 41
//! (specification, 5.2, 5.3 and CR12 to CR15). No engine runs here and no file is read.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::Duration;
use pero_contracts::workflow::ResultCheck;
use pero_engine::{
    CHECK_TIME_LIMIT, CheckError, CheckFailure, CheckField, CheckRequest, CheckVerdict,
    DETAIL_CHECK_NOT_MADE, DETAIL_CHECK_TIMED_OUT, JsonFault, MAX_CHECK_DETAIL_CHARS,
    MAX_RESULT_BYTES, MAX_SCHEMA_BYTES, NoChecker, NoCheckerError, ResultChecker, check_detail,
    error_line,
};

use crate::kit::check;

/// What a row of case 37 expects of `check_detail`.
enum Line {
    /// Equal to `error_line`, which has exactly 1 024 characters.
    Whole,
    /// The first 1 024 characters of `error_line`, then `...`: 1 027 characters.
    Cut,
    /// This text.
    Is(String),
}

#[test]
fn case_37_check_detail_check_failure_and_check_verdict() {
    assert_eq!(MAX_CHECK_DETAIL_CHARS, 1_024);
    // The test builds the errors itself. An error is built again wherever two are compared:
    // `CheckError` is no `Clone`.
    type Build = Box<dyn Fn() -> CheckError>;
    let reference = |path: String| -> Build {
        Box::new(move || CheckError::SchemaReference { path: path.clone() })
    };
    // So many `a` that the line of the error has exactly 1 024 characters.
    let without_a_path = error_line(&reference(String::new())()).chars().count();
    let fits = "a".repeat(1_024 - without_a_path);
    let rows: Vec<(&str, Build, Line)> = vec![
        (
            "a line of 1 024 characters",
            reference(fits.clone()),
            Line::Whole,
        ),
        (
            "one character more",
            reference(format!("{fits}a")),
            Line::Cut,
        ),
        (
            "a path of 2 000 times ü",
            reference("ü".repeat(2_000)),
            Line::Cut,
        ),
        (
            "a control character in a path",
            Box::new(|| CheckError::TooLarge {
                field: CheckField::File,
                path: "/d/\u{1b}x".to_owned(),
                limit: MAX_RESULT_BYTES,
            }),
            Line::Is(format!(
                "the result file /d/\u{fffd}x is larger than {MAX_RESULT_BYTES} bytes"
            )),
        ),
        (
            "a mismatch",
            Box::new(|| CheckError::Mismatch {
                file: "/o/r.json".to_owned(),
                schema: "/w/s.json".to_owned(),
            }),
            Line::Is(
                "the result file /o/r.json does not match the schema file /w/s.json".to_owned(),
            ),
        ),
    ];

    for (row, build, expected) in &rows {
        let error = build();
        let line = error_line(&error);
        let detail = check_detail(&error);
        match expected {
            Line::Whole => {
                assert_eq!(line.chars().count(), 1_024, "{row}");
                assert_eq!(detail, line, "{row}");
            }
            Line::Cut => {
                let mut cut: String = line.chars().take(1_024).collect();
                cut.push_str("...");
                assert_eq!(detail, cut, "{row}");
                assert_eq!(detail.chars().count(), 1_027, "{row}");
            }
            Line::Is(text) => assert_eq!(&detail, text, "{row}"),
        }

        assert_eq!(CheckFailure::of(&error).detail(), detail, "{row}");
        // Two failures of two equal errors are equal.
        assert_eq!(
            CheckFailure::of(&error),
            CheckFailure::of(&build()),
            "{row}"
        );
        assert_eq!(
            CheckVerdict::from(Err(error)),
            CheckVerdict::Failed(CheckFailure::of(&build())),
            "{row}"
        );
    }
    let (first, second) = ((rows[0].1)(), (rows[1].1)());
    assert_ne!(
        CheckFailure::of(&first),
        CheckFailure::of(&second),
        "the failures of the first two rows"
    );
    assert_eq!(
        CheckVerdict::from(Ok::<(), CheckError>(())),
        CheckVerdict::Passed
    );
}

#[test]
fn case_40_the_small_types_and_the_constants() {
    assert_eq!(CheckField::File.name(), "check.file");
    assert_eq!(CheckField::File.what(), "result");
    assert_eq!(CheckField::File.limit(), 262_144);
    assert_eq!(CheckField::Schema.name(), "check.schema");
    assert_eq!(CheckField::Schema.what(), "schema");
    assert_eq!(CheckField::Schema.limit(), 65_536);

    assert_eq!(JsonFault::Syntax.to_string(), "a syntax error");
    assert_eq!(JsonFault::Eof.to_string(), "the text ends too early");

    assert_eq!(MAX_RESULT_BYTES, 262_144);
    assert_eq!(MAX_SCHEMA_BYTES, 65_536);
    assert_eq!(MAX_CHECK_DETAIL_CHARS, 1_024);
    assert_eq!(CHECK_TIME_LIMIT, Duration::from_secs(10));
    assert_eq!(
        DETAIL_CHECK_TIMED_OUT,
        "the result check gave no answer within 10s"
    );
    assert_eq!(
        DETAIL_CHECK_NOT_MADE,
        "the result check could not be made: "
    );

    let (a, b) = ("/data/output".to_owned(), "/apps/jobs".to_owned());
    let c = ResultCheck {
        file: "out.json".to_owned(),
        schema: "schemas/out.json".to_owned(),
    };
    let request = CheckRequest::new(a.clone(), b.clone(), c.clone());
    assert_eq!(request.output_dir, a);
    assert_eq!(request.workdir, b);
    assert_eq!(request.check, c);
}

#[test]
fn case_41_no_checker() {
    // A request whose two folders do not exist.
    let folder = match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("cannot create the temporary folder of the case: {error}"),
    };
    let absent = folder.path().join("absent");
    let request = CheckRequest::new(
        absent.join("o").display().to_string(),
        absent.join("w").display().to_string(),
        check(),
    );

    // Polled once, with a waker that does nothing.
    let checker = NoChecker;
    let mut answer = pin!(checker.check(&request));
    let mut context = Context::from_waker(Waker::noop());
    match answer.as_mut().poll(&mut context) {
        Poll::Ready(Err(error)) => {
            assert_eq!(error, NoCheckerError::Absent);
            assert_eq!(error.to_string(), "this engine has no result checker");
        }
        Poll::Ready(Ok(verdict)) => panic!("NoChecker answered the verdict {verdict:?}"),
        Poll::Pending => panic!("NoChecker did not answer at the first poll"),
    }
}
