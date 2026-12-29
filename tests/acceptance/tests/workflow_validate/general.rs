//! Test cases, section 1: general (cases 1 to 9), and case 164 of section 14.

use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;

use pero_contracts::ContentHash;
use pero_contracts::api::CheckLayer;
use pero_workflow::{
    FileCheck, FileError, MAX_FAULTS, MAX_LIST_COMMANDS, MAX_STEPS, ParseError, TextField,
    ValidationError, check_bytes, parse_bytes, validate,
};

use crate::support::{
    FULL, HELLO, ORDER, assert_none, check_fault, f, g, list, many, p, ring, s, shown, unk, vars,
};
use crate::values::built_by_hand;

#[test]
fn case_001_hello_has_no_fault() {
    assert_none(HELLO);
}

#[test]
fn case_002_full_has_no_fault() {
    assert_none(FULL);
}

#[test]
fn case_003_small_workflows_without_a_fault() {
    let files = [
        f("", ""),
        g(&["a", "b: a", "c: a b", "d: c"]),
        g(&["b: a", "a"]),
        "format: 1\nname: w\ndefaults:\n  timeout: 10m\nsteps:\n  - id: a\n    run: echo\n"
            .to_string(),
        f(
            "concurrency: {}\nnotify: {}\ndefaults: {}\nvars: []\nparams: {}\non_success: []\n",
            "",
        ),
        f("notify: {mode: replace}\n", ""),
        f(
            "",
            "    grace: 0s\n    retries: {attempts: 2, delay: 0s, backoff: 1}\n",
        ),
        f("", "    needs: []\n"),
        f("description: \"\"\n", ""),
        s("{id: a, run: echo, timeout: 1s}"),
        g(&["always", "on_success: always"]),
    ];
    for file in &files {
        assert_none(file);
    }
}

#[test]
fn case_004_the_shape_of_a_path_is_not_judged() {
    let files = [
        f("", "    workdir: /etc\n"),
        f("", "    workdir: ../x\n"),
        f("", "    workdir: \"\"\n"),
        f("", "    check: {file: /etc/passwd, schema: ../s.json}\n"),
        f("", "    check: {file: \"\", schema: \" \"}\n"),
    ];
    for file in &files {
        assert_none(file);
    }
}

#[test]
fn case_005_the_three_limits_have_their_values() {
    let steps: usize = MAX_STEPS;
    let commands: usize = MAX_LIST_COMMANDS;
    let faults: usize = MAX_FAULTS;
    assert_eq!(steps, 1_000);
    assert_eq!(commands, 100);
    assert_eq!(faults, 100);
}

fn is_an_error<T>()
where
    T: Error + Debug + Clone + PartialEq + Eq + Send + Sync + 'static,
{
}

fn is_a_text_field<T>()
where
    T: Debug + Clone + Copy + PartialEq + Eq + Hash + Display,
{
}

fn is_a_file_check<T>()
where
    T: Debug + Clone + PartialEq + Eq,
{
}

#[test]
fn case_006_the_types_have_the_traits_of_the_interface() {
    is_an_error::<ValidationError>();
    is_an_error::<FileError>();
    is_a_text_field::<TextField>();
    is_a_file_check::<FileCheck>();
}

#[test]
fn case_007_no_fault_and_no_file_error_has_a_source() {
    let values = built_by_hand();
    assert!(values.len() >= 10);
    for (value, _, _) in &values {
        assert!(value.source().is_none(), "source() of {value:?}");
    }
    let unread = FileError::Read(ParseError::Empty);
    assert!(unread.source().is_none(), "source() of {unread:?}");
    let invalid = FileError::Invalid(vec![ValidationError::NoSteps]);
    assert!(invalid.source().is_none(), "source() of {invalid:?}");
}

/// Both functions twice on the same bytes: the results are equal (G1).
fn twice(bytes: &[u8]) {
    let check = check_bytes(bytes);
    assert_eq!(check_bytes(bytes), check, "{}", shown(bytes));
    if let Ok(workflow) = parse_bytes(bytes) {
        let faults = validate(&workflow);
        assert_eq!(validate(&workflow), faults, "{}", shown(bytes));
    }
}

/// `support::faults_of` and `support::checked` call both functions twice for every file of
/// every other case and compare the results. This test does the same for the documents of the
/// specification, section 6, and for bytes that do not read.
#[test]
fn case_008_the_same_argument_gives_an_equal_result_on_every_call() {
    let backwards: Vec<String> = (1..1000)
        .rev()
        .map(|index| format!("s{index}: s{}", index - 1))
        .chain(["s0".to_string()])
        .collect();
    let files = [
        HELLO.to_string(),
        FULL.to_string(),
        ORDER.to_string(),
        f("", ""),
        f("color: blue\n", ""),
        "format: 1\nname: w\nsteps: []\n".to_string(),
        many(1000),
        many(1001),
        ring(1000),
        g(&backwards),
        g(&[
            "k", "c", "x", "a", "m", "q", "b", "z", "e", "t", "h", "d", "d", "h", "t", "e", "z",
            "b", "q", "m", "a", "x", "c", "k",
        ]),
        g(&["a: b", "b: a", "c: a d", "d: c", "e: c f", "f: e"]),
        list("notify.recovered", 101),
        f(&vars(60), &unk(60)),
        p("{type: choice, choices: [a, \"b\\0c\", \"b\\0c\", \"\\0\"], default: a}"),
    ];
    for file in &files {
        twice(file.as_bytes());
    }
    twice(b"");
    twice(&[0xff]);
    twice(&[b"\xef\xbb\xbf", HELLO.as_bytes()].concat());
}

#[test]
fn case_009_every_start_of_a_document_gives_a_result_through_check_bytes() {
    let plain = f("", "");
    for document in [HELLO, FULL, ORDER, plain.as_str()] {
        let bytes = document.as_bytes();
        for end in 0..=bytes.len() {
            let start = &bytes[..end];
            let check = check_bytes(start);
            assert_eq!(check.hash, ContentHash::of(start), "{}", shown(start));
            let read = parse_bytes(start);
            let findings = check.findings();
            match &check.result {
                Ok(workflow) => {
                    assert!(findings.is_empty(), "{}", shown(start));
                    assert!(validate(workflow).is_empty(), "{}", shown(start));
                    assert_eq!(read.as_ref(), Ok(workflow), "{}", shown(start));
                }
                Err(FileError::Read(error)) => {
                    assert_eq!(read.as_ref(), Err(error), "{}", shown(start));
                    assert_eq!(findings.len(), 1, "{}", shown(start));
                    assert_eq!(findings[0].layer, CheckLayer::File, "{}", shown(start));
                    assert_eq!(findings[0].step, None, "{}", shown(start));
                    assert_eq!(findings[0].message, error.to_string(), "{}", shown(start));
                }
                Err(FileError::Invalid(faults)) => {
                    let workflow = match &read {
                        Ok(workflow) => workflow,
                        Err(error) => panic!(
                            "check_bytes validated bytes that do not read: {error}\n{}",
                            shown(start)
                        ),
                    };
                    assert_eq!(&validate(workflow), faults, "{}", shown(start));
                    assert!(
                        (1..=101).contains(&faults.len()),
                        "{} faults: {}",
                        faults.len(),
                        shown(start)
                    );
                    for fault in faults {
                        check_fault(fault);
                    }
                    assert_eq!(findings.len(), faults.len(), "{}", shown(start));
                    for finding in &findings {
                        assert_eq!(finding.layer, CheckLayer::File, "{}", shown(start));
                    }
                }
            }
        }
    }
}

#[test]
fn case_164_the_fields_that_validation_does_not_judge() {
    assert_none(&f(
        "description: x\nconcurrency: {max_runs: 5, on_overlap: queue}\nnotify: {mode: replace}\n",
        "    retries: {attempts: 9, delay: 1d, backoff: 9}\n    grace: 0s\n    pool: nope\n    safe_to_restart: true\n",
    ));
}
