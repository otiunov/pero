//! Cases 23 to 26: the JSON Schemas (specification, S1 to S3).
//!
//! “Valid” means that the validator which `jsonschema::validator_for` builds from the schema
//! accepts the document. The shape of `properties.log_stop` and every `description` are not
//! contract (012, S5) and are compared nowhere.

use pero_contracts::api::RunDetail;
use pero_contracts::state::{Attempt, StepState};
use serde_json::{Value, json};

use crate::examples::not_a_log_stop;
use crate::support::{
    assert_validates, in_attempt, json as document, out_of_attempt, property_names, schema_of,
    set_of, string_set, validator_of, with,
};
use crate::values::{A1, A2, E3, NEAR_NAMES, NINE_NAMES, Y1, Y1_LINE, Y2_LINE};

/// S1: a closed object that requires `number` and `started_at` and has the nine names.
#[track_caller]
fn is_the_schema_of_an_attempt(what: &str, schema: &Value) {
    assert_eq!(schema["type"], "object", "{what}: {schema}");
    assert_eq!(schema["additionalProperties"], false, "{what}: {schema}");
    assert_eq!(
        string_set(&schema["required"]),
        set_of(&["number", "started_at"]),
        "{what}: {schema}"
    );
    let expected = set_of(&NINE_NAMES);
    assert_eq!(expected.len(), 9);
    assert_eq!(property_names(schema), expected, "{what}: {schema}");
}

#[test]
fn case_23_the_schema_of_an_attempt_has_the_property() {
    is_the_schema_of_an_attempt("the schema of Attempt", &schema_of::<Attempt>());
}

#[test]
fn case_24_the_schema_of_the_step_state_admits_what_the_reader_admits() {
    let validator = validator_of(&schema_of::<StepState>());

    let valid: Vec<(String, Value)> = vec![
        ("the text of Y1".to_string(), document(Y1)),
        ("the line of Y1".to_string(), document(Y1_LINE)),
        ("the line of Y2".to_string(), document(Y2_LINE)),
        ("the text of E3".to_string(), document(E3)),
        (
            "Y1 without the member".to_string(),
            out_of_attempt(Y1, "log_stop"),
        ),
        (
            "Y1 with null for the member".to_string(),
            in_attempt(Y1, "log_stop", Value::Null),
        ),
    ];
    assert_eq!(valid.len(), 6);

    let mut not_valid: Vec<(String, Value)> = Vec::new();
    for value in not_a_log_stop() {
        not_valid.push((
            format!("Y1 with {value} for the member"),
            in_attempt(Y1, "log_stop", value),
        ));
    }
    for name in NEAR_NAMES {
        not_valid.push((
            format!("Y1 with the member {name}"),
            in_attempt(Y1, name, json!("write_failed")),
        ));
    }
    not_valid.push((
        "Y1 without started_at in its attempt".to_string(),
        out_of_attempt(Y1, "started_at"),
    ));
    assert_eq!(not_valid.len(), 21);

    assert_validates(&validator, &valid, &not_valid);
}

#[test]
fn case_25_the_schema_of_an_attempt_admits_what_the_reader_admits() {
    let validator = validator_of(&schema_of::<Attempt>());

    let valid = [
        ("A1".to_string(), document(A1)),
        ("A2".to_string(), document(A2)),
    ];
    let not_valid = [(
        "A1 with capped for the member".to_string(),
        with(document(A1), "log_stop", json!("capped")),
    )];
    assert_validates(&validator, &valid, &not_valid);
}

#[test]
fn case_26_the_schemas_of_the_step_state_and_of_the_answer_hold_the_attempt() {
    let step_state = schema_of::<StepState>();
    is_the_schema_of_an_attempt(
        "$defs.Attempt of the schema of StepState",
        &step_state["$defs"]["Attempt"],
    );

    let run_detail = schema_of::<RunDetail>();
    is_the_schema_of_an_attempt(
        "$defs.Attempt of the schema of RunDetail",
        &run_detail["$defs"]["Attempt"],
    );
}
