//! Test cases, section 13: the file check (cases 152 to 161).

use pero_contracts::ContentHash;
use pero_contracts::api::CheckLayer;
use pero_workflow::{
    FileError, MAX_WORKFLOW_BYTES, ParseError, ValidationError, parse, parse_bytes,
};

use crate::support::{HELLO, HELLO_HASH, TMF, checked, f, faults_of, id, key, unk};

/// The error of `parse_bytes` for bytes that must not read.
fn unread(bytes: &[u8]) -> ParseError {
    match parse_bytes(bytes) {
        Ok(workflow) => panic!("the bytes read, expected a fault: {workflow:?}"),
        Err(error) => error,
    }
}

#[test]
fn case_152_hello_through_the_file_check() {
    let check = checked(HELLO.as_bytes());
    assert_eq!(check.hash.to_string(), HELLO_HASH);
    match parse(HELLO) {
        Ok(workflow) => assert_eq!(check.result, Ok(workflow)),
        Err(error) => panic!("HELLO did not read: {error}"),
    }
    assert!(check.findings().is_empty());
}

#[test]
fn case_153_a_file_that_does_not_read_has_the_one_fault_of_reading() {
    let file = f("color: blue\n", "");
    let check = checked(file.as_bytes());
    assert_eq!(
        check.hash.to_string(),
        "sha256:88a8cddb65110aa95157e2bdfce47250048acc4b1e67056abdc75c8c14e347f9"
    );
    let fault = unread(file.as_bytes());
    assert!(
        matches!(fault, ParseError::UnknownField { .. }),
        "{fault:?}"
    );
    let text = fault.to_string();
    assert!(
        text.starts_with(r#"line 3, column 1: unknown field "color""#),
        "{text}"
    );
    let error = match &check.result {
        Ok(workflow) => panic!("the file passed the check: {workflow:?}"),
        Err(error) => error,
    };
    assert_eq!(error, &FileError::Read(fault));
    assert_eq!(error.to_string(), text);

    let findings = check.findings();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].layer, CheckLayer::File);
    assert_eq!(findings[0].step, None);
    assert_eq!(findings[0].message, text);
    let json = match serde_json::to_value(&findings[0]) {
        Ok(json) => json,
        Err(error) => panic!("the finding is not written as JSON: {error}"),
    };
    assert_eq!(json, serde_json::json!({"layer": "file", "message": text}));
}

#[test]
fn case_154_a_file_that_reads_and_has_faults() {
    let file = "format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n    needs: [b]\n";
    let check = checked(file.as_bytes());
    assert_eq!(
        check.hash.to_string(),
        "sha256:1c9e44017301c5bef8b5bca074825eb0db598117ff8214114fe4056f4ec66a6a"
    );
    let expected = FileError::Invalid(vec![
        ValidationError::UnknownNeed {
            step: id("a"),
            need: id("b"),
        },
        ValidationError::MissingTimeout { step: key("a") },
    ]);
    assert_eq!(check.result, Err(expected.clone()));
    assert_eq!(
        expected.to_string(),
        "fault 1 of 2: a: needs names b, and the workflow has no step with that id"
    );
    let written: Vec<String> = check
        .findings()
        .iter()
        .map(|finding| match serde_json::to_string(finding) {
            Ok(json) => json,
            Err(error) => panic!("the finding is not written as JSON: {error}"),
        })
        .collect();
    assert_eq!(
        written,
        [
            r#"{"layer":"file","step":"a","message":"needs names b, and the workflow has no step with that id"}"#,
            r#"{"layer":"file","step":"a","message":"no timeout is set: set timeout here, or defaults.timeout for the whole workflow"}"#,
        ]
    );
}

#[test]
fn case_155_the_empty_byte_string() {
    let check = checked(b"");
    assert_eq!(
        check.hash.to_string(),
        "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(check.result, Err(FileError::Read(ParseError::Empty)));
    assert_eq!(check.findings().len(), 1);
}

#[test]
fn case_156_a_byte_that_is_not_utf_8() {
    let bytes = [0xff];
    let check = checked(&bytes);
    assert_eq!(check.hash, ContentHash::of(&bytes));
    assert_eq!(check.result, Err(FileError::Read(unread(&bytes))));
    let findings = check.findings();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].step, None);
}

#[test]
fn case_157_a_byte_order_mark_gives_another_hash_and_the_same_workflow() {
    let plain = checked(HELLO.as_bytes());
    let marked = checked(&[b"\xef\xbb\xbf", HELLO.as_bytes()].concat());
    assert_eq!(
        marked.hash.to_string(),
        "sha256:d6a4ac7d275ee390fd0545e24f408cbf10a89a1bc21e8255b3c80e13237c7ee9"
    );
    assert_ne!(marked.hash, plain.hash);
    assert!(marked.result.is_ok(), "{:?}", marked.result);
    assert_eq!(marked.result, plain.result);
}

#[test]
fn case_158_a_file_over_the_size_limit() {
    let bytes = vec![b'#'; MAX_WORKFLOW_BYTES + 1];
    let check = checked(&bytes);
    assert_eq!(check.hash, ContentHash::of(&bytes));
    assert_eq!(
        check.result,
        Err(FileError::Read(ParseError::TooLarge { bytes: 262_145 }))
    );
}

#[test]
fn case_159_a_file_that_does_not_read_is_not_validated() {
    let check = checked(b"format: 1\nname: w\nsteps: []\ncolor: blue\n");
    assert!(
        matches!(check.result, Err(FileError::Read(_))),
        "{:?}",
        check.result
    );
    assert_eq!(check.findings().len(), 1);
}

#[test]
fn case_160_a_fault_of_reading_becomes_a_file_error() {
    let error = FileError::from(ParseError::Empty);
    assert_eq!(error, FileError::Read(ParseError::Empty));
    assert_eq!(error.to_string(), ParseError::Empty.to_string());
}

#[test]
fn case_161_the_text_and_the_findings_of_101_faults() {
    let faults = faults_of(&f("", &unk(101)));
    assert_eq!(faults.len(), 101);
    let error = FileError::Invalid(faults);
    assert_eq!(error.to_string(), format!("fault 1 of 101: {TMF}"));
    let findings = error.findings();
    assert_eq!(findings.len(), 101);
    assert_eq!(findings[0].step, None);
    for finding in &findings[1..] {
        assert_eq!(finding.step, Some(key("a")), "{finding:?}");
    }
}
