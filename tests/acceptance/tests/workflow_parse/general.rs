//! Cases 1 to 10: the statements G1 to G5 and the constant of E1.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;

use pero_contracts::FormatVersion;
use pero_contracts::workflow::{LATER_FIELDS, Workflow};
use pero_workflow::{MAX_WORKFLOW_BYTES, ParseError, Place, parse, parse_bytes};

use crate::support::{HELLO, built_by_hand, check_fault, fails, reads, shown, w};
use crate::support011::{
    EXAMPLE, FOLDED, LITERAL, MIN, NULLS, SCALARS, invalid_documents, later_documents, read, secs,
    step, unchecked_documents, valid_documents, workflow_name,
};

/// The 27 bytes of case 7.
const BYTES: [u8; 27] = [
    b'{', b'[', b']', b'}', b':', b'-', b'#', b'&', b'*', b'!', b'|', b'>', b'\'', b'"', b'%',
    b'@', b'~', b',', b'?', b'\\', b' ', b'1', b'<', b'\t', b'\n', 0x00, 0xFF,
];

/// The files of case 5, which case 6 reads twice.
fn files_of_case_5() -> Vec<String> {
    let mut files = vec![
        HELLO.to_string(),
        w("color: blue\n", ""),
        String::new(),
        "format: 2\nname: w\nsteps: []\n".to_string(),
        // The file of case 33.
        w("schedule:\n  cron: *x\n", "    workdir: \"x\n"),
    ];
    files.extend(valid_documents());
    files.extend(invalid_documents());
    files
}

/// The files of case 7.
fn files_of_case_7() -> Vec<String> {
    vec![
        HELLO.to_string(),
        EXAMPLE.to_string(),
        w("defaults: &d\n  timeout: 1m\n", "    retries: *d\n"),
        w("", "    workdir: !!str 1\n"),
        w("", "    <<: {timeout: 1m}\n"),
        "format: 1\nname: w\nparams:\n  a: {type: bool, default: yes}\n  b: {type: number, default: 0x1F}\nsteps: []\n"
            .to_string(),
        "format: 1\nname: w\ndescription: \"привет \u{1f600}\"\nsteps:\n  - {id: a, run: \"echo привет\"}\n"
            .to_string(),
    ]
}

/// One input of case 7: it gives `Ok` or a fault that passes the message rules, and a second
/// call gives an equal result.
fn read_twice(input: &[u8]) {
    let first = parse_bytes(input);
    if let Err(error) = &first {
        check_fault(error);
    }
    assert_eq!(first, parse_bytes(input), "{}", shown(input));
}

#[test]
fn case_1_hello_reads_to_its_value() {
    let mut hello = step("hello", "echo hello > hello.txt");
    hello.timeout = Some(secs(60));
    let expected = Workflow {
        format: FormatVersion::V1,
        name: workflow_name("hello"),
        description: None,
        vars: Vec::new(),
        params: BTreeMap::new(),
        schedule: None,
        concurrency: None,
        defaults: None,
        steps: vec![hello],
        on_success: Vec::new(),
        on_failure: Vec::new(),
        always: Vec::new(),
        notify: None,
    };
    assert_eq!(reads(HELLO), expected);
}

#[test]
fn case_2_the_documents_of_011_that_read_give_the_value_of_the_contract_types() {
    let valid = valid_documents();
    let unchecked = unchecked_documents();
    assert_eq!(valid.len(), 17);
    assert_eq!(unchecked.len(), 24);
    let named = [MIN, EXAMPLE, NULLS, SCALARS, LITERAL, FOLDED];
    let documents = valid
        .iter()
        .chain(&unchecked)
        .map(String::as_str)
        .chain(named);
    for document in documents {
        assert_eq!(reads(document), read(document), "{document}");
    }
}

#[test]
fn case_3_the_invalid_documents_of_011_fail_with_a_place() {
    let invalid = invalid_documents();
    assert_eq!(invalid.len(), 63);
    for document in invalid {
        let error = fails(&document);
        assert!(error.place().is_some(), "{error:?}\n{document}");
    }
}

#[test]
fn case_4_the_later_documents_of_011_fail_with_their_later_field() {
    let later = later_documents();
    assert_eq!(later.len(), 10);
    assert_eq!(LATER_FIELDS.len(), 10);
    for (document, entry) in later.iter().zip(LATER_FIELDS) {
        match fails(document) {
            ParseError::LaterField {
                place: _,
                field,
                feature,
            } => {
                assert_eq!(field, entry.name, "{document}");
                assert_eq!(feature, entry.feature, "{document}");
            }
            other => panic!("expected LaterField, got {other:?}\n{document}"),
        }
    }
}

#[test]
fn case_5_parse_is_parse_bytes_of_the_bytes_of_the_text() {
    for file in files_of_case_5() {
        let from_bytes = parse_bytes(file.as_bytes());
        if let Err(error) = &from_bytes {
            check_fault(error);
        }
        assert_eq!(parse(&file), from_bytes, "{file}");
    }
}

#[test]
fn case_6_the_same_bytes_give_an_equal_result_on_every_call() {
    for file in files_of_case_5() {
        assert_eq!(
            parse_bytes(file.as_bytes()),
            parse_bytes(file.as_bytes()),
            "{file}"
        );
    }
}

#[test]
fn case_7_every_start_of_a_file_and_every_replaced_byte_gives_a_result() {
    let mut inputs = 0usize;
    let mut short_files = 0usize;
    for file in files_of_case_7() {
        let bytes = file.as_bytes();
        for end in 0..=bytes.len() {
            read_twice(&bytes[..end]);
            inputs += 1;
        }
        if bytes.len() > 200 {
            continue;
        }
        short_files += 1;
        let mut changed = bytes.to_vec();
        for index in 0..bytes.len() {
            for byte in BYTES {
                changed[index] = byte;
                read_twice(&changed);
                inputs += 1;
            }
            changed[index] = bytes[index];
        }
    }
    // Six of the seven files have at most 200 bytes: all but `EXAMPLE` of 011.
    assert_eq!(short_files, 6);
    assert_eq!(inputs, 16_116);
}

/// The bounds of G5.
fn is_a_fault<T>()
where
    T: Error + Debug + Clone + PartialEq + Eq + Send + Sync + 'static,
{
}

/// The derives of section 5 and the `Display` of a place.
fn is_a_place<T>()
where
    T: Debug + Clone + Copy + PartialEq + Eq + PartialOrd + Ord + Hash + Display,
{
}

#[test]
fn case_8_the_fault_and_the_place_have_the_traits_of_the_interface() {
    is_a_fault::<ParseError>();
    is_a_place::<Place>();
}

#[test]
fn case_9_no_fault_has_a_source() {
    for error in built_by_hand() {
        assert!(error.source().is_none(), "{error:?}");
    }
}

#[test]
fn case_10_the_largest_workflow_file_has_262144_bytes() {
    assert_eq!(MAX_WORKFLOW_BYTES, 262_144);
}
