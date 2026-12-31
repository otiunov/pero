//! Cases 16 to 18: the JSON Schemas (specification, S1 to S3).
//!
//! “Valid against the schema of `T`” means that the validator which
//! `jsonschema::validator_for` builds from the schema that `schemars::schema_for!(T)` gives
//! accepts the document. The shape of `properties.file` and every `description` are shown in
//! section 11 of the specification for the reviewer and are compared nowhere.

use pero_contracts::api::{DaemonReloadResponse, ReloadedFile};
use serde_json::{Value, json};

use crate::support::{
    assert_not_valid, assert_valid, member_names, schema_of, set_of, string_set, validator_of,
    value, with,
};
use crate::values::{EX28, EX29, T1, T1N, T2, T3, T4};

#[test]
fn case_16_the_schema_of_an_entry_does_not_require_the_file() {
    let schema = schema_of::<ReloadedFile>();

    assert_eq!(schema["type"], "object", "{schema}");
    assert_eq!(schema["additionalProperties"], false, "{schema}");
    assert_eq!(
        string_set(&schema["required"]),
        set_of(&["space", "outcome", "findings"]),
        "{schema}"
    );
    assert_eq!(
        member_names(&schema["properties"]),
        set_of(&[
            "space", "file", "workflow", "outcome", "version", "findings"
        ]),
        "{schema}"
    );
}

#[test]
fn case_17_the_schema_of_an_entry_admits_what_the_reader_admits() {
    let validator = validator_of::<ReloadedFile>();

    for (name, text) in [("T1", T1), ("T1N", T1N), ("T2", T2), ("T3", T3), ("T4", T4)] {
        assert_valid(&validator, name, &value(text));
    }

    let no_texts: [Value; 4] = [json!(7), json!(true), json!(["/a.yaml"]), json!({})];
    for no_text in no_texts {
        let what = format!("T2 with file set to {no_text}");
        assert_not_valid(&validator, &what, &with(T2, "file", no_text));
    }
    assert_not_valid(
        &validator,
        "T1 with the member path",
        &with(T1, "path", json!("/a.yaml")),
    );
}

#[test]
fn case_18_the_schema_of_the_answer_admits_the_examples() {
    let validator = validator_of::<DaemonReloadResponse>();

    assert_valid(&validator, "Ex28", &value(EX28));
    assert_valid(&validator, "Ex29", &value(EX29));
}
