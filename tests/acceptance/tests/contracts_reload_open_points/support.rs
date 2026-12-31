//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::any::type_name;
use std::collections::BTreeSet;
use std::fmt::Debug;

use jsonschema::Validator;
use pero_contracts::api::{ReloadOutcome, ReloadedFile};
use pero_contracts::{SpaceName, WorkflowName};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

// ---------------------------------------------------------------------------------------
// The conventions of the test cases
// ---------------------------------------------------------------------------------------

/// `sp("…")` of the test cases: the space with this name.
#[track_caller]
pub fn sp(name: &str) -> SpaceName {
    match name.parse::<SpaceName>() {
        Ok(space) => space,
        Err(error) => panic!("{name:?} is not a space name: {error}"),
    }
}

/// `wn("…")` of the test cases: the workflow name with this text.
#[track_caller]
pub fn wn(name: &str) -> WorkflowName {
    match name.parse::<WorkflowName>() {
        Ok(workflow) => workflow,
        Err(error) => panic!("{name:?} is not a workflow name: {error}"),
    }
}

/// `entry(space, file, workflow, outcome, version)` of the test cases: an entry without a
/// finding. Every entry of this target but the three of case 1 is built here.
#[track_caller]
pub fn entry(
    space: &str,
    file: Option<&str>,
    workflow: Option<&str>,
    outcome: ReloadOutcome,
    version: Option<u32>,
) -> ReloadedFile {
    ReloadedFile {
        space: sp(space),
        file: file.map(str::to_string),
        workflow: workflow.map(wn),
        outcome,
        version,
        findings: vec![],
    }
}

/// `removed(space, file, workflow, version)` of the test cases.
#[track_caller]
pub fn removed(space: &str, file: Option<&str>, workflow: &str, version: u32) -> ReloadedFile {
    entry(
        space,
        file,
        Some(workflow),
        ReloadOutcome::Removed,
        Some(version),
    )
}

/// `rej(space, file)` of the test cases.
#[track_caller]
pub fn rej(space: &str, file: &str) -> ReloadedFile {
    entry(space, Some(file), None, ReloadOutcome::Rejected, None)
}

// ---------------------------------------------------------------------------------------
// Reading and writing
// ---------------------------------------------------------------------------------------

/// “Reads” of the test cases: the value that `serde_json::from_str` reads from the text.
#[track_caller]
pub fn read<T: DeserializeOwned>(json: &str) -> T {
    match serde_json::from_str::<T>(json) {
        Ok(value) => value,
        Err(error) => panic!("{json} was not read as {}: {error}", type_name::<T>()),
    }
}

/// “Is rejected” of the test cases: reading the text as a `T` with `serde_json::from_str`
/// gives an error.
#[track_caller]
pub fn rejected<T: DeserializeOwned + Debug>(json: &str) {
    if let Ok(value) = serde_json::from_str::<T>(json) {
        panic!(
            "{json} was read as {value:?}, expected an error for {}",
            type_name::<T>()
        );
    }
}

/// “Written” of the test cases: the text that `serde_json::to_string` writes.
#[track_caller]
pub fn written<T: Serialize>(value: &T) -> String {
    match serde_json::to_string(value) {
        Ok(text) => text,
        Err(error) => panic!("a {} was not written: {error}", type_name::<T>()),
    }
}

/// The text that `serde_json::to_string_pretty` writes.
#[track_caller]
pub fn written_pretty<T: Serialize>(value: &T) -> String {
    match serde_json::to_string_pretty(value) {
        Ok(text) => text,
        Err(error) => panic!("a {} was not written: {error}", type_name::<T>()),
    }
}

/// The text as a `serde_json::Value`.
#[track_caller]
pub fn value(json: &str) -> Value {
    read::<Value>(json)
}

/// The value as a `serde_json::Value`.
#[track_caller]
pub fn value_of<T: Serialize>(value: &T) -> Value {
    match serde_json::to_value(value) {
        Ok(value) => value,
        Err(error) => panic!("a {} has no JSON value: {error}", type_name::<T>()),
    }
}

// ---------------------------------------------------------------------------------------
// Changes of a text
// ---------------------------------------------------------------------------------------

/// “`T2` with `file` set to …” and “`T1` with the member … added” of the test cases: the text
/// read as a `serde_json::Value`, with the member `name` set, whether the text has it or not.
#[track_caller]
pub fn with(text: &str, name: &str, new: Value) -> Value {
    let mut root = value(text);
    let Some(members) = root.as_object_mut() else {
        panic!("{text} is not an object");
    };
    members.insert(name.to_string(), new);
    root
}

/// “`T1` without `space`” of the test cases: the text read as a `serde_json::Value`, without
/// the member `name`, which the text has.
#[track_caller]
pub fn without(text: &str, name: &str) -> Value {
    let mut root = value(text);
    let Some(members) = root.as_object_mut() else {
        panic!("{text} is not an object");
    };
    assert!(
        members.remove(name).is_some(),
        "the text has no member {name}: {text}"
    );
    root
}

/// A change “in the text”: `text` with its one occurrence of `from` replaced by `to`.
#[track_caller]
pub fn replaced(text: &str, from: &str, to: &str) -> String {
    assert_eq!(
        text.matches(from).count(),
        1,
        "{from} must occur once in {text}"
    );
    text.replacen(from, to, 1)
}

// ---------------------------------------------------------------------------------------
// Schemas
// ---------------------------------------------------------------------------------------

/// What `schemars::schema_for!(T)` gives, as a `serde_json::Value`.
#[track_caller]
pub fn schema_of<T: JsonSchema>() -> Value {
    value_of(&schemars::schema_for!(T))
}

/// The validator that `jsonschema::validator_for` builds from the schema of `T`.
#[track_caller]
pub fn validator_of<T: JsonSchema>() -> Validator {
    let schema = schema_of::<T>();
    match jsonschema::validator_for(&schema) {
        Ok(validator) => validator,
        Err(error) => panic!("the schema is not a valid JSON Schema: {error}\n{schema}"),
    }
}

/// “Valid against the schema” of the test cases: the validator accepts the document.
#[track_caller]
pub fn assert_valid(validator: &Validator, what: &str, document: &Value) {
    let errors: Vec<String> = validator
        .iter_errors(document)
        .map(|error| error.to_string())
        .collect();
    assert!(
        errors.is_empty(),
        "{what} is not valid: {errors:?}\n{document}"
    );
    assert!(
        validator.is_valid(document),
        "{what} is not valid: {document}"
    );
}

/// “Not valid” of the test cases: the validator refuses the document.
#[track_caller]
pub fn assert_not_valid(validator: &Validator, what: &str, document: &Value) {
    assert!(!validator.is_valid(document), "{what} is valid: {document}");
}

/// The strings of a list of strings, as a set. A string that the list names twice fails.
#[track_caller]
pub fn string_set(list: &Value) -> BTreeSet<String> {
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

/// The names as a set.
pub fn set_of(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// The names of the members of a JSON object, as a set.
#[track_caller]
pub fn member_names(object: &Value) -> BTreeSet<String> {
    let Some(members) = object.as_object() else {
        panic!("{object} is not an object");
    };
    members.keys().cloned().collect()
}
