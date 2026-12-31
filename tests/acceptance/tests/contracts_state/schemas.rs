//! Cases 44 to 49: the JSON Schemas (specification, S1 to S4 and D1).

use std::collections::BTreeSet;

use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, ActiveRunMarker, Actor, Attempt, AuditEvent, AuditRecord,
    CommandList, Exit, FailureReason, Invocation, LastInterval, NotRunReason, PausedState,
    ProcessRef, RunContext, RunRequest, RunRequestKind, RunState, RunStatus, StepKey, StepResult,
    StepState, StepStatus, StopCause, Trigger,
};
use schemars::JsonSchema;
use serde_json::Value;

use crate::examples::{Document, for_each_document};
use crate::values::{
    ACCEPTED_THROUGH, COMMAND_LISTS, FAILURE_REASONS, RUN_REQUEST_KINDS, RUN_STATUSES,
    STEP_STATUSES, STOP_CAUSES,
};

/// The pattern of a step key in a schema (statement S3).
const STEP_KEY_PATTERN: &str = r"^([a-z0-9][a-z0-9_-]{0,63}|(on_success|on_failure|always|notify_failed|notify_recovered)\.(0|[1-9][0-9]{0,9}))$";

/// What `schemars::schema_for!(T)` gives, as a JSON value.
fn schema<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).unwrap()
}

/// The strings of a list of strings, as a set.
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

/// The schema is that of an object with exactly these members and no others.
fn is_a_closed_object(schema: &Value, required: &[&str], optional: &[&str]) {
    assert_eq!(schema["type"], "object", "{schema}");
    assert_eq!(schema["additionalProperties"], false, "{schema}");
    assert_eq!(
        string_set(&schema["required"]),
        set_of(required),
        "{schema}"
    );

    let Some(properties) = schema["properties"].as_object() else {
        panic!("{schema} has no properties");
    };
    let names: BTreeSet<String> = properties.keys().cloned().collect();
    let mut expected = set_of(required);
    expected.extend(set_of(optional));
    assert_eq!(names, expected, "{schema}");
}

#[test]
fn case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1() {
    fn has_the_members<T: Document + JsonSchema>() {
        let root = schema::<T>();
        is_a_closed_object(&root, T::REQUIRED, T::OPTIONAL);

        let format = &root["properties"]["format"];
        assert_eq!(format["type"], "integer", "{format}");
        assert_eq!(format["minimum"].as_f64(), Some(1.0), "{format}");
        assert_eq!(
            format["maximum"].as_f64(),
            Some(4_294_967_295.0),
            "{format}"
        );
    }
    for_each_document!(has_the_members);
}

#[test]
fn case_45_the_schema_of_a_struct_inside_a_document_is_a_closed_object() {
    is_a_closed_object(&schema::<RunRequest>(), &["kind", "by", "at"], &[]);
    is_a_closed_object(
        &schema::<Invocation>(),
        &["command", "workdir", "machine", "env"],
        &[],
    );
    is_a_closed_object(
        &schema::<Attempt>(),
        &["number", "started_at"],
        &[
            "ended_at",
            "exit_code",
            "signal",
            "reason",
            "detail",
            "process",
            "log_stop",
        ],
    );

    let process = schema::<ProcessRef>();
    is_a_closed_object(&process, &["pid", "start"], &[]);

    // The schema of the start is as plain as the reader.
    let Some(start) = process["properties"]["start"].as_object() else {
        panic!("{process} has no schema for start");
    };
    assert_eq!(start["type"], "string");
    for keyword in ["pattern", "minLength", "maxLength"] {
        assert!(!start.contains_key(keyword), "start has {keyword}");
    }
}

#[test]
fn case_46_the_schema_of_a_step_key_is_a_string_with_the_pattern_and_is_inlined() {
    let own = schema::<StepKey>();
    assert_eq!(own["type"], "string", "{own}");
    assert_eq!(own["pattern"], STEP_KEY_PATTERN, "{own}");

    for document in [schema::<StepState>(), schema::<StepResult>()] {
        let step = &document["properties"]["step"];
        assert_eq!(step["type"], "string", "{step}");
        assert_eq!(step["pattern"], STEP_KEY_PATTERN, "{step}");
    }
}

/// The schema names exactly `texts`, in one of the two shapes of statement S4.
fn names_the_texts<T: JsonSchema, V>(variants: &[(V, &str)]) {
    let root = schema::<T>();
    let entries: Vec<&Value> = match root.get("oneOf") {
        Some(Value::Array(entries)) => entries.iter().collect(),
        Some(other) => panic!("oneOf is not a list: {other}"),
        None => vec![&root],
    };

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
    found.sort();

    let mut expected: Vec<String> = variants
        .iter()
        .map(|(_, text)| (*text).to_string())
        .collect();
    expected.sort();

    assert_eq!(found, expected, "{root}");
}

#[test]
fn case_47_the_schema_of_a_plain_enum_names_exactly_its_texts() {
    names_the_texts::<RunStatus, _>(&RUN_STATUSES);
    names_the_texts::<RunRequestKind, _>(&RUN_REQUEST_KINDS);
    names_the_texts::<StepStatus, _>(&STEP_STATUSES);
    names_the_texts::<FailureReason, _>(&FAILURE_REASONS);
    names_the_texts::<StopCause, _>(&STOP_CAUSES);
    names_the_texts::<AcceptedThrough, _>(&ACCEPTED_THROUGH);
    names_the_texts::<CommandList, _>(&COMMAND_LISTS);
}

/// The schema has one closed object per variant, in the order of declaration. A variant is
/// given as its `kind` and its members.
fn has_the_variants<T: JsonSchema>(variants: &[(&str, &[&str])]) {
    let root = schema::<T>();
    let Some(entries) = root["oneOf"].as_array() else {
        panic!("{root} has no oneOf list");
    };
    assert_eq!(entries.len(), variants.len(), "{root}");

    for (entry, (kind, members)) in entries.iter().zip(variants) {
        assert_eq!(entry["type"], "object", "{entry}");
        assert_eq!(entry["additionalProperties"], false, "{entry}");
        assert_eq!(entry["properties"]["kind"]["const"], *kind, "{entry}");

        let mut required = set_of(members);
        required.insert("kind".to_string());
        assert_eq!(string_set(&entry["required"]), required, "{entry}");
    }
}

#[test]
fn case_48_the_schema_of_an_enum_with_a_tag_has_one_closed_object_per_variant() {
    has_the_variants::<Actor>(&[("daemon", &[]), ("user", &["name"])]);
    has_the_variants::<Trigger>(&[
        ("schedule", &["scheduled_for"]),
        ("manual", &[]),
        ("rerun", &["based_on", "from_step"]),
    ]);
    has_the_variants::<NotRunReason>(&[("step_failed", &["step"]), ("cancelled", &[])]);
    has_the_variants::<Exit>(&[
        ("exited", &["code"]),
        ("signaled", &["signal"]),
        ("not_started", &["error"]),
    ]);
    has_the_variants::<AuditEvent>(&[
        ("run_started", &["run_id", "trigger"]),
        ("workflow_accepted", &["version", "hash", "through"]),
        ("workflow_deleted", &["version"]),
    ]);
}

#[test]
fn case_49_every_type_of_the_module_has_a_schema() {
    fn has_a_schema<T: JsonSchema>() {}

    has_a_schema::<Actor>();
    has_a_schema::<Trigger>();
    has_a_schema::<CommandList>();
    has_a_schema::<StepKey>();
    has_a_schema::<RunStatus>();
    has_a_schema::<RunRequestKind>();
    has_a_schema::<RunRequest>();
    has_a_schema::<RunState>();
    has_a_schema::<RunContext>();
    has_a_schema::<ActiveRunMarker>();
    has_a_schema::<StepStatus>();
    has_a_schema::<FailureReason>();
    has_a_schema::<NotRunReason>();
    has_a_schema::<ProcessRef>();
    has_a_schema::<Invocation>();
    has_a_schema::<Attempt>();
    has_a_schema::<StepState>();
    has_a_schema::<Exit>();
    has_a_schema::<StopCause>();
    has_a_schema::<StepResult>();
    has_a_schema::<LastInterval>();
    has_a_schema::<PausedState>();
    has_a_schema::<AcceptedThrough>();
    has_a_schema::<AcceptedWorkflow>();
    has_a_schema::<AuditEvent>();
    has_a_schema::<AuditRecord>();
}
