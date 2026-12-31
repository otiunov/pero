//! Cases 25 to 27: the JSON Schemas (specification, S1 to S3).
//!
//! The shape of `properties.source_root` and every `description` are not contract (012, S5)
//! and are compared nowhere.

use pero_contracts::api::RunDetail;
use pero_contracts::state::{RunContext, RunState};
use serde_json::{Value, json};

use crate::examples::{nine_values, x3};
use crate::support::{
    assert_validates, command_of, json as document, property_names, schema_of, schema_texts_of,
    set_of, string_set, validator_of, with, without,
};
use crate::values::{C3_LINE, E1, MEMBER, NEAR_NAMES, REQUIRED, RUN_COMMANDS, X1, X2_LINE};

#[test]
fn case_25_the_schema_of_the_run_context_has_the_property_and_does_not_require_it() {
    let schema = schema_of::<RunContext>();

    assert_eq!(schema["type"], "object", "{schema}");
    assert_eq!(schema["additionalProperties"], false, "{schema}");

    let required = set_of(&REQUIRED);
    assert_eq!(required.len(), 14);
    assert!(!required.contains(MEMBER));
    let Some(listed) = schema["required"].as_array() else {
        panic!("the schema has no list of required members: {schema}");
    };
    assert_eq!(listed.len(), 14, "{schema}");
    assert_eq!(string_set(&schema["required"]), required, "{schema}");

    let mut properties = required;
    properties.insert(MEMBER.to_string());
    assert_eq!(properties.len(), 15);
    assert_eq!(property_names(&schema), properties, "{schema}");
}

#[test]
fn case_26_the_schema_admits_for_the_member_what_the_reader_admits() {
    let validator = validator_of(&schema_of::<RunContext>());

    let valid: Vec<(String, Value)> = vec![
        ("the text of E1".to_string(), document(E1)),
        ("the line of C3".to_string(), document(C3_LINE)),
        ("the text of X1".to_string(), document(X1)),
        ("the line of X2".to_string(), document(X2_LINE)),
        ("X3".to_string(), serde_json::to_value(x3()).unwrap()),
        (
            "X1 with null for the member".to_string(),
            with(X1, MEMBER, Value::Null),
        ),
        (
            "X1 with the empty text for the member".to_string(),
            with(X1, MEMBER, json!("")),
        ),
    ];
    assert_eq!(valid.len(), 7);

    let mut not_valid: Vec<(String, Value)> = Vec::new();
    for value in nine_values() {
        not_valid.push((
            format!("X1 with {value} for the member"),
            with(X1, MEMBER, value),
        ));
    }
    for name in NEAR_NAMES {
        not_valid.push((
            format!("X1 with the member {name}"),
            with(X1, name, json!("/srv/pero/spaces/team/portal")),
        ));
    }
    not_valid.push(("X1 without vars".to_string(), without(X1, "vars")));
    assert_eq!(not_valid.len(), 16);

    assert_validates(&validator, &valid, &not_valid);
}

#[test]
fn case_27_no_other_schema_of_a_run_gains_the_name() {
    let mut texts: Vec<(String, String)> = vec![
        (
            "the schema of RunState".to_string(),
            schema_of::<RunState>().to_string(),
        ),
        (
            "the schema of RunDetail".to_string(),
            schema_of::<RunDetail>().to_string(),
        ),
    ];

    assert_eq!(RUN_COMMANDS.len(), 7);
    for name in RUN_COMMANDS {
        // `route` finds each of the seven.
        let info = command_of(name);
        let (request, response) = schema_texts_of(info);
        texts.push((format!("the request schema of {name}"), request));
        texts.push((format!("the answer schema of {name}"), response));
    }
    assert_eq!(texts.len(), 16);

    for (name, text) in &texts {
        // Each is the text of a schema, not an empty text that could hold nothing.
        assert!(text.starts_with('{') && text.len() > 2, "{name}: {text}");
        assert!(!text.contains(MEMBER), "{name} names the member: {text}");
    }

    // The search finds the name where it is: the schema of the run context has it.
    assert!(schema_of::<RunContext>().to_string().contains(MEMBER));
}
