//! Cases 4 to 10: writing a document (specification, F2 to F6, F14, D2, D3 and V4).

use pero_contracts::state::{StateFile, WriteError};
use serde_json::Value;

use crate::examples::{
    Document, e1, e1_filled, e3_filled, e5, for_each_c_example, for_each_document,
    for_each_e_example,
};
use crate::support::version;
use crate::texts;

/// The output of `to_json` as text.
fn written<T: Document>(name: &str, value: &T) -> String {
    let bytes = match value.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{name} was not written: {error:?}"),
    };
    match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => panic!("{name} is not written as UTF-8: {error}"),
    }
}

#[test]
fn case_04_to_json_gives_exactly_the_bytes_of_the_example() {
    fn gives_the_bytes<T: Document>(name: &str, value: &T, text: &str) {
        assert_eq!(written(name, value), text, "{name}");
    }
    for_each_e_example!(gives_the_bytes);
}

#[test]
fn case_05_the_written_text_has_the_layout() {
    fn has_the_layout<T: Document>(name: &str, value: &T, _text: &str) {
        let text = written(name, value);

        assert!(text.starts_with("{\n  \"format\": 1,\n"), "{name}: {text}");
        assert!(text.ends_with("\n}\n"), "{name}: {text}");
        assert!(!text.ends_with("\n\n"), "{name}: {text}");
        assert!(!text.contains('\r'), "{name}: {text}");
        assert!(!text.contains('\t'), "{name}: {text}");
        for line in text.split('\n') {
            assert!(!line.ends_with(' '), "{name}: the line {line:?}");
        }
    }
    for_each_e_example!(has_the_layout);
    for_each_c_example!(has_the_layout);
}

#[test]
fn case_06_serde_json_writes_the_members_in_the_declared_order() {
    fn gives_the_line<T: Document>(name: &str, value: &T, text: &str) {
        assert_eq!(serde_json::to_string(value).unwrap(), text, "{name}");
    }
    for_each_c_example!(gives_the_line);
}

#[test]
fn case_07_maps_and_sets_are_written_in_key_order_whatever_the_insertion_order() {
    assert_eq!(written("E1", &e1_filled(true)), texts::E1);
    assert_eq!(written("E3", &e3_filled(true)), texts::E3);
}

#[test]
fn case_08_equal_values_give_equal_bytes() {
    let first = e1();
    let second = e1();
    let clone = first.clone();

    let bytes = first.to_json().unwrap();
    assert_eq!(second.to_json().unwrap(), bytes);
    assert_eq!(clone.to_json().unwrap(), bytes);
}

#[test]
fn case_09_to_json_refuses_a_value_with_another_format_version() {
    fn refuses_version_2<T: Document>() {
        let mut value = T::example();
        value.set_format(version(2));

        match value.to_json() {
            Err(WriteError::WrongFormat {
                kind,
                found: 2,
                expected: 1,
            }) => assert_eq!(kind, T::KIND),
            other => panic!(
                "expected WrongFormat with 2 and 1 for the {}, got {other:?}",
                T::KIND
            ),
        }
    }
    for_each_document!(refuses_version_2);

    let mut marker = e5();
    marker.format = version(2);
    let error = marker.to_json().unwrap_err();
    assert_eq!(
        error.to_string(),
        "the active run marker has format version 2, and this version of Pero writes 1"
    );
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn case_10_a_written_document_reads_back_equal() {
    fn reads_back<T: Document>(name: &str, value: &T, _text: &str) {
        let bytes = value.to_json().unwrap();

        match T::from_json(&bytes) {
            Ok(read) => assert_eq!(&read, value, "{name}"),
            Err(error) => panic!("{name} was not read back: {error:?}"),
        }

        let from_bytes: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(from_bytes, serde_json::to_value(value).unwrap(), "{name}");
    }
    for_each_e_example!(reads_back);
    for_each_c_example!(reads_back);
}
