//! Cases 78 to 82: the schemas of the requests and of the answers (specification, K1 to K6).
//!
//! A schema is taken with `schemars::schema_for!` and turned into a `serde_json::Value`.
//! “Valid against the schema of `C`” means that `jsonschema::validator_for` of that value
//! accepts the document.

use std::collections::BTreeSet;
use std::fmt::Debug;

use jsonschema::Validator;
use pero_contracts::api::{
    AccessLevel, ApiError, Command, ErrorBody, ErrorCode, LogItem, RunCancelRequest, RunDetail,
    RunListRequest, RunListResponse, RunLogRequest, RunLogResponse, RunRef, RunRerunRequest,
    RunResponse, RunResumeRequest, RunShowRequest, RunStartRequest, RunSummary, StepView,
};
use schemars::JsonSchema;
use serde_json::{Value, json};

use crate::errors::CODES;
use crate::support::{
    EX1, EX2, EX3, EX4, EX5, EX6, EX7_DEFAULT, EX7_FULL, EX8_EMPTY, EX9_FULL, EX9_PLAIN, EX10,
    EX11, bad_request, ex8_full_text, ex12_text, schema_of, set, validator_of, value, without,
};

/// The strings of a list of strings, as a set. No string occurs twice.
fn string_set(list: &Value) -> BTreeSet<String> {
    let Some(items) = list.as_array() else {
        panic!("{list} is not a list");
    };
    let strings: BTreeSet<String> = items
        .iter()
        .map(|item| match item.as_str() {
            Some(text) => text.to_string(),
            None => panic!("{item} is not a string"),
        })
        .collect();
    assert_eq!(strings.len(), items.len(), "{list} names a string twice");
    strings
}

fn set_of(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// The `required` list of a schema holds exactly these names. For no names the list may be
/// missing.
fn requires_exactly(schema: &Value, required: &[&str]) {
    match schema.get("required") {
        Some(list) => assert_eq!(string_set(list), set_of(required), "{schema}"),
        None => assert!(required.is_empty(), "{schema} has no required list"),
    }
}

/// The value is a string with at least one character.
fn is_a_text(description: Option<&Value>, what: &str) {
    match description.and_then(Value::as_str) {
        Some(text) => assert!(!text.is_empty(), "the description of {what} is empty"),
        None => panic!("{what} has no description that is a string"),
    }
}

/// Statement K1 for the request type `C`, with the members of the table of Q1.
fn is_the_schema_of_a_request<C: Command>(required: &[&str], optional: &[&str]) {
    let schema = schema_of::<C>();
    let name = C::NAME;

    assert_eq!(schema["type"], "object", "{name}");
    assert_eq!(schema["additionalProperties"], false, "{name}");
    is_a_text(schema.get("description"), name);

    let Some(properties) = schema["properties"].as_object() else {
        panic!("the schema of {name} has no properties: {schema}");
    };
    let names: BTreeSet<String> = properties.keys().cloned().collect();
    let mut expected = set_of(required);
    expected.extend(set_of(optional));
    assert_eq!(names, expected, "{name}");

    for (member, property) in properties {
        is_a_text(property.get("description"), &format!("{name}.{member}"));
    }

    requires_exactly(&schema, required);
}

#[test]
fn case_78_the_schema_of_a_request_is_a_closed_object_with_descriptions() {
    is_the_schema_of_a_request::<RunStartRequest>(&["space", "workflow"], &["params"]);
    is_the_schema_of_a_request::<RunRerunRequest>(
        &["space", "workflow", "run_id", "from_step"],
        &[],
    );
    is_the_schema_of_a_request::<RunResumeRequest>(&["space", "workflow", "run_id"], &[]);
    is_the_schema_of_a_request::<RunCancelRequest>(&["space", "workflow", "run_id"], &[]);
    is_the_schema_of_a_request::<RunShowRequest>(&["space", "workflow", "run_id"], &[]);
    is_the_schema_of_a_request::<RunListRequest>(
        &[],
        &["space", "workflow", "active", "limit", "after"],
    );
    is_the_schema_of_a_request::<RunLogRequest>(
        &["space", "workflow", "run_id", "step"],
        &["attempt", "after", "search", "limit", "max_bytes"],
    );
}

/// The property has these two bounds.
fn is_bounded(property: &Value, minimum: f64, maximum: f64) {
    assert_eq!(property["minimum"].as_f64(), Some(minimum), "{property}");
    assert_eq!(property["maximum"].as_f64(), Some(maximum), "{property}");
}

#[test]
fn case_79_the_schemas_carry_the_bounds_and_the_members_that_need_another() {
    let list = schema_of::<RunListRequest>();
    let log = schema_of::<RunLogRequest>();

    is_bounded(&list["properties"]["limit"], 1.0, 4_294_967_295.0);
    is_bounded(&log["properties"]["limit"], 1.0, 4_294_967_295.0);
    is_bounded(&log["properties"]["max_bytes"], 1.0, 4_294_967_295.0);
    is_bounded(&log["properties"]["attempt"], 0.0, 4_294_967_295.0);

    let search = &log["properties"]["search"];
    assert_eq!(search["minLength"].as_f64(), Some(1.0), "{search}");

    assert_eq!(list["dependentRequired"], json!({"workflow": ["space"]}));
    assert_eq!(log["dependentRequired"], json!({"after": ["attempt"]}));
}

fn is_valid(validator: &Validator, document: &str) {
    let document = value(document);
    let errors: Vec<String> = validator
        .iter_errors(&document)
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "{document} is not valid: {errors:?}");
    assert!(validator.is_valid(&document), "{document}");
}

fn is_not_valid(validator: &Validator, document: &str) {
    let document = value(document);
    assert!(!validator.is_valid(&document), "{document} is valid");
}

/// The examples of the request type `C` are valid against its schema; with a member `x`,
/// and without one of the required members, they are not.
fn the_examples_are_valid<C: Command>(examples: &[&str], required: &[&str]) {
    let validator = validator_of::<C>();
    for example in examples {
        is_valid(&validator, example);
        is_not_valid(&validator, &set(example, "x", json!(1)));
        for member in required {
            is_not_valid(&validator, &without(example, member));
        }
    }
}

#[test]
fn case_80_the_schema_of_a_request_accepts_the_examples_and_refuses_what_the_reader_refuses() {
    the_examples_are_valid::<RunStartRequest>(&[EX3, EX4], &["space", "workflow"]);
    the_examples_are_valid::<RunRerunRequest>(
        &[EX5],
        &["space", "workflow", "run_id", "from_step"],
    );
    the_examples_are_valid::<RunResumeRequest>(&[EX6], &["space", "workflow", "run_id"]);
    the_examples_are_valid::<RunCancelRequest>(&[EX6], &["space", "workflow", "run_id"]);
    the_examples_are_valid::<RunShowRequest>(&[EX6], &["space", "workflow", "run_id"]);
    the_examples_are_valid::<RunListRequest>(&[EX7_DEFAULT, EX7_FULL], &[]);
    the_examples_are_valid::<RunLogRequest>(
        &[EX9_PLAIN, EX9_FULL],
        &["space", "workflow", "run_id", "step"],
    );

    let list = validator_of::<RunListRequest>();
    is_valid(&list, r#"{"space":null}"#);
    is_valid(&list, r#"{"active":null}"#);
    is_not_valid(&list, r#"{"active":"yes"}"#);
    is_not_valid(&list, r#"{"workflow":"w"}"#);
    is_not_valid(&list, r#"{"limit":0}"#);

    let log = validator_of::<RunLogRequest>();
    is_not_valid(&log, &set(EX9_PLAIN, "after", json!("0")));
    is_not_valid(&log, &set(EX9_PLAIN, "search", json!("")));
    is_not_valid(&log, &set(EX9_PLAIN, "step", json!("fetch.0")));

    let start = validator_of::<RunStartRequest>();
    is_not_valid(&start, &set(EX4, "params", json!({"Bad-Name": 1})));
    is_not_valid(&start, &set(EX4, "params", json!({"a": null})));
    is_not_valid(&start, &set(EX4, "params", Value::Null));
    is_not_valid(&start, &set(EX4, "space", json!("Team")));
}

/// The document is valid against the schema of `C`, and `decode_request::<C>` refuses it.
fn the_schema_is_wider<C: Command + Debug>(document: &str) {
    is_valid(&validator_of::<C>(), document);
    bad_request::<C>(document);
}

#[test]
fn case_81_the_schema_is_wider_than_the_reader_in_the_cases_of_k5() {
    // A `null` for the member that another one needs.
    the_schema_is_wider::<RunListRequest>(r#"{"workflow":"w","space":null}"#);
    let after_without_attempt = set(&set(EX9_PLAIN, "after", json!("0")), "attempt", Value::Null);
    the_schema_is_wider::<RunLogRequest>(&after_without_attempt);

    // A run id that has the form of one and names no real time.
    the_schema_is_wider::<RunShowRequest>(&set(EX6, "run_id", json!("2026-13-40T25-61-61Z_k7f2")));

    // A position of twenty digits above 18446744073709551615.
    the_schema_is_wider::<RunLogRequest>(&set(EX9_FULL, "after", json!("99999999999999999999")));

    // A whole number written with a zero fraction.
    the_schema_is_wider::<RunListRequest>(r#"{"limit":5.0}"#);
}

/// Statement K6 for the root of the schema of `T`.
fn is_a_closed_object<T: JsonSchema>(required: &[&str]) {
    let schema = schema_of::<T>();
    assert_eq!(schema["type"], "object", "{schema}");
    assert_eq!(schema["additionalProperties"], false, "{schema}");
    assert!(schema.get("required").is_some(), "{schema}");
    requires_exactly(&schema, required);
}

/// The document is valid against the schema of `T`, and with a member `x` at the top it is
/// not.
fn is_a_value_of<T: JsonSchema>(document: &str) {
    let validator = validator_of::<T>();
    is_valid(&validator, document);
    is_not_valid(&validator, &set(document, "x", json!(1)));
}

/// Every string under `enum` and `const` in a schema.
fn enum_texts(schema: &Value, found: &mut Vec<String>) {
    match schema {
        Value::Object(members) => {
            for (key, inner) in members {
                match (key.as_str(), inner) {
                    ("enum", Value::Array(items)) => {
                        for item in items {
                            match item.as_str() {
                                Some(text) => found.push(text.to_string()),
                                None => panic!("{item} is not a string"),
                            }
                        }
                    }
                    ("const", Value::String(text)) => found.push(text.clone()),
                    _ => enum_texts(inner, found),
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                enum_texts(item, found);
            }
        }
        _ => {}
    }
}

/// The schema of `T` names exactly these texts, each once.
fn names_the_texts<T: JsonSchema>(texts: &[&str]) {
    let schema = schema_of::<T>();
    let mut found = Vec::new();
    enum_texts(&schema, &mut found);
    found.sort();

    let mut expected: Vec<String> = texts.iter().map(|text| (*text).to_string()).collect();
    expected.sort();

    assert_eq!(found, expected, "{schema}");
}

#[test]
fn case_82_the_schemas_of_the_answers_are_closed_objects_and_accept_the_examples() {
    is_a_closed_object::<RunResponse>(&["run"]);
    is_a_closed_object::<RunListResponse>(&["runs"]);
    is_a_closed_object::<RunDetail>(&[
        "run",
        "workflow_hash",
        "run_attempt",
        "params",
        "overridden",
        "vars",
        "requests",
        "steps",
    ]);
    is_a_closed_object::<RunLogResponse>(&["attempt", "entries", "next", "more", "ended"]);
    is_a_closed_object::<RunSummary>(&[
        "space",
        "workflow",
        "run_id",
        "status",
        "started_at",
        "cancel_requested",
        "trigger",
        "started_by",
        "interval",
        "workflow_version",
    ]);
    is_a_closed_object::<StepView>(&["step", "needs", "status", "attempts"]);
    is_a_closed_object::<RunRef>(&["space", "workflow", "run_id"]);
    is_a_closed_object::<LogItem>(&["position", "entry"]);
    is_a_closed_object::<ApiError>(&["code", "message"]);
    is_a_closed_object::<ErrorBody>(&["error"]);

    is_a_value_of::<RunSummary>(EX1);
    is_a_value_of::<RunDetail>(EX2);
    is_a_value_of::<RunListResponse>(EX8_EMPTY);
    is_a_value_of::<RunListResponse>(&ex8_full_text());
    is_a_value_of::<RunLogResponse>(EX10);
    is_a_value_of::<ErrorBody>(EX11);
    is_a_value_of::<RunResponse>(&ex12_text());

    let codes: Vec<&str> = CODES.iter().map(|(_, text, _)| *text).collect();
    assert_eq!(codes.len(), 11);
    names_the_texts::<ErrorCode>(&codes);
    names_the_texts::<AccessLevel>(&["reader", "member", "administrator"]);
}
