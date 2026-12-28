//! Cases 11 to 15: reading a document and the order of the checks (specification, F7, F8,
//! F11, F14, D2 and D3).

use pero_contracts::FormatVersionError;
use pero_contracts::state::{ActiveRunMarker, RunContext, RunState, StateFile};
use serde_json::{Value, json};

use crate::examples::{
    Document, c3, e2, e5, for_each_c_example, for_each_document, for_each_e_example,
};
use crate::support::{edit, invalid, read, set, unsupported, without};
use crate::texts;

#[test]
fn case_11_from_json_gives_the_value_of_the_example() {
    fn reads_the_value<T: Document>(name: &str, value: &T, text: &str) {
        assert_eq!(&read::<T>(text.as_bytes()), value, "{name}");
    }
    for_each_e_example!(reads_the_value);
    for_each_c_example!(reads_the_value);
}

#[test]
fn case_12_a_newer_format_is_reported_before_the_content_is_read() {
    fn reports_the_newer_format<T: Document>() {
        let inputs: [(Vec<u8>, u32); 4] = [
            (br#"{"format":2}"#.to_vec(), 2),
            (set(T::TEXT, "format", json!(2)), 2),
            (
                set(T::TEXT, "format", json!(4_294_967_295_u32)),
                4_294_967_295,
            ),
            (br#"{"format":3,"x":[1,{"y":null}]}"#.to_vec(), 3),
        ];

        for (bytes, found) in inputs {
            assert_eq!(
                unsupported::<T>(&bytes),
                FormatVersionError::Unsupported { found, newest: 1 },
                "the {}",
                T::KIND
            );
        }
    }
    for_each_document!(reports_the_newer_format);

    let error = ActiveRunMarker::from_json(br#"{"format":2}"#).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the active run marker has a format that this version of Pero does not read"
    );
    let source = match std::error::Error::source(&error) {
        Some(source) => source,
        None => panic!("the error has no source: {error:?}"),
    };
    assert_eq!(
        source.to_string(),
        "format version 2 is newer than this version of Pero reads (up to 1)"
    );
}

#[test]
fn case_13_bytes_that_are_not_a_document_with_a_format_version_are_invalid() {
    fn is_invalid_with_a_source<T: Document>() {
        let text = T::TEXT;
        let mut inputs: Vec<Vec<u8>> = vec![
            Vec::new(),
            b"{".to_vec(),
            b"[]".to_vec(),
            b"[2]".to_vec(),
            br#""x""#.to_vec(),
            b"5".to_vec(),
            b"true".to_vec(),
            b"null".to_vec(),
            b"{}".to_vec(),
            without(text, "format"),
        ];
        let formats = [
            json!(0),
            json!(-1),
            json!(4_294_967_296_u64),
            json!(1.0),
            json!("1"),
            Value::Null,
        ];
        for format in formats {
            inputs.push(set(text, "format", format));
        }
        inputs.push(vec![0xFF, 0xFE, 0x00]);
        inputs.push([&[0xEF, 0xBB, 0xBF], text.as_bytes()].concat());
        inputs.push(format!("{text} x").into_bytes());
        inputs.push(format!("{text}{text}").into_bytes());
        assert_eq!(inputs.len(), 20);

        for bytes in &inputs {
            let error = invalid::<T>(bytes);
            assert!(
                std::error::Error::source(&error).is_some(),
                "the {}: {error:?} has no source",
                T::KIND
            );
        }
    }
    for_each_document!(is_invalid_with_a_source);

    let error = invalid::<ActiveRunMarker>(b"{}");
    assert_eq!(error.to_string(), "the active run marker is not valid");
}

#[test]
fn case_14_the_checks_run_in_the_order_of_the_specification() {
    // A list is not an object, whatever it holds.
    invalid::<ActiveRunMarker>(br#"[1,"team","portal-export","2026-12-10T03-00-02Z_k7f2"]"#);
    // A format that is no format version comes before everything else.
    invalid::<ActiveRunMarker>(br#"{"format":0,"x":1}"#);
    // A newer format comes before the unknown member.
    unsupported::<ActiveRunMarker>(br#"{"format":2,"x":1}"#);

    let with_extra = edit(texts::E5).set("extra", json!(1));
    invalid::<ActiveRunMarker>(&with_extra.bytes());
    unsupported::<ActiveRunMarker>(&with_extra.set("format", json!(2)).bytes());
}

#[test]
fn case_15_reading_accepts_what_is_valid_and_not_canonical() {
    let reordered = r#"{"run_id":"2026-12-10T03-00-02Z_k7f2","workflow":"portal-export","space":"team","format":1}"#;
    assert_eq!(read::<ActiveRunMarker>(reordered.as_bytes()), e5());

    let with_carriage_returns = texts::E5.replace('\n', "\r\n");
    assert_eq!(
        read::<ActiveRunMarker>(with_carriage_returns.as_bytes()),
        e5()
    );

    let with_space_before = format!("\n\n   {}", texts::E5);
    assert_eq!(read::<ActiveRunMarker>(with_space_before.as_bytes()), e5());

    let without_fractions = edit(texts::E2)
        .set("started_at", json!("2026-12-10T03:00:02.417Z"))
        .set("ended_at", json!("2026-12-10T03:07:11Z"))
        .set("requests[0].at", json!("2026-12-10T03:06:10Z"))
        .bytes();
    assert_eq!(read::<RunState>(&without_fractions), e2());

    let backwards = r#"{"vars":{},"overridden":[],"params":{},"run_attempt":1,"interval":{"end":"2026-12-10T03:00:00Z","start":"2026-12-09T03:00:00Z"},"started_at":"2026-12-10T03:00:02.417Z","started_by":{"name":"alice","kind":"user"},"trigger":{"kind":"manual"},"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","workflow_version":7,"workflow":"portal-export","space":"team","run_id":"2026-12-10T03-00-02Z_k7f2","format":1}"#;
    assert_eq!(read::<RunContext>(backwards.as_bytes()), c3());
}
