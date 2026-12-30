//! Cases 18 to 20: the JSON Schemas (specification, S1 to S3).
//!
//! “Valid” means that the validator which `jsonschema::validator_for` builds from the schema
//! accepts the document.

use std::collections::BTreeSet;

use pero_contracts::state::{LogStopCause, StepResult};
use serde_json::{Value, json};

use crate::examples::{C10, C11, C12, E4, NEAR_NAMES, X1, X2, not_a_log_stop};
use crate::support::{
    json as document, schema_of, set_of, string_set, validator_of, with, without,
};

/// The seven members that a step result must name.
const REQUIRED: [&str; 7] = [
    "format",
    "run_id",
    "step",
    "attempt",
    "started_at",
    "ended_at",
    "exit",
];

#[test]
fn case_18_the_schema_of_the_step_result_has_the_property() {
    let schema = schema_of::<StepResult>();

    assert_eq!(schema["type"], "object", "{schema}");
    assert_eq!(schema["additionalProperties"], false, "{schema}");
    assert_eq!(
        string_set(&schema["required"]),
        set_of(&REQUIRED),
        "{schema}"
    );

    let Some(properties) = schema["properties"].as_object() else {
        panic!("{schema} has no properties");
    };
    let names: BTreeSet<String> = properties.keys().cloned().collect();
    let mut expected = set_of(&REQUIRED);
    expected.extend(set_of(&["stop", "log_stop"]));
    assert_eq!(expected.len(), 9);
    assert_eq!(names, expected, "{schema}");
}

#[test]
fn case_19_the_schema_accepts_and_refuses_what_the_reader_does() {
    let schema = schema_of::<StepResult>();
    let validator = validator_of(&schema);

    let valid: Vec<(String, Value)> = vec![
        ("the text of X1".to_string(), document(X1)),
        ("the text of X2".to_string(), document(X2)),
        ("E4".to_string(), document(E4)),
        ("C10".to_string(), document(C10)),
        ("C11".to_string(), document(C11)),
        ("C12".to_string(), document(C12)),
        ("X1 without log_stop".to_string(), without(X1, "log_stop")),
        (
            "X1 with log_stop set to null".to_string(),
            with(X1, "log_stop", Value::Null),
        ),
    ];
    assert_eq!(valid.len(), 8);
    for (name, input) in &valid {
        let errors: Vec<String> = validator
            .iter_errors(input)
            .map(|error| error.to_string())
            .collect();
        assert!(
            errors.is_empty(),
            "{name} is not valid: {errors:?}\n{input}"
        );
        assert!(validator.is_valid(input), "{name} is not valid: {input}");
    }

    let mut not_valid: Vec<(String, Value)> = Vec::new();
    for value in not_a_log_stop() {
        not_valid.push((
            format!("X1 with log_stop set to {value}"),
            with(X1, "log_stop", value),
        ));
    }
    for name in NEAR_NAMES {
        not_valid.push((
            format!("X1 with the member {name}"),
            with(X1, name, json!("write_failed")),
        ));
    }
    not_valid.push(("X1 without exit".to_string(), without(X1, "exit")));
    assert_eq!(not_valid.len(), 21);
    for (name, input) in &not_valid {
        assert!(!validator.is_valid(input), "{name} is valid: {input}");
    }
}

#[test]
fn case_20_the_schema_of_the_cause_names_exactly_its_text() {
    let root = schema_of::<LogStopCause>();

    // One of the two shapes: a `oneOf` list of entries, or the root itself.
    let entries: Vec<&Value> = match root.get("oneOf") {
        Some(Value::Array(entries)) => entries.iter().collect(),
        Some(other) => panic!("oneOf is not a list: {other}"),
        None => vec![&root],
    };
    assert!(!entries.is_empty(), "{root}");

    let mut found: Vec<String> = Vec::new();
    for entry in entries {
        assert_eq!(entry["type"], "string", "{root}");
        assert!(
            entry.get("enum").is_some() || entry.get("const").is_some(),
            "{entry} has neither enum nor const"
        );

        if let Some(list) = entry.get("enum") {
            let Some(items) = list.as_array() else {
                panic!("enum is not a list: {list}");
            };
            for item in items {
                match item.as_str() {
                    Some(text) => found.push(text.to_string()),
                    None => panic!("{item} is not a string"),
                }
            }
        }
        if let Some(constant) = entry.get("const") {
            match constant.as_str() {
                Some(text) => found.push(text.to_string()),
                None => panic!("{constant} is not a string"),
            }
        }
    }
    assert_eq!(found, ["write_failed"], "{root}");

    let validator = validator_of(&root);
    assert!(validator.is_valid(&json!("write_failed")), "{root}");
    assert!(!validator.is_valid(&json!("x")), "{root}");
    assert!(!validator.is_valid(&Value::Null), "{root}");
    assert!(!validator.is_valid(&json!(5)), "{root}");
}
