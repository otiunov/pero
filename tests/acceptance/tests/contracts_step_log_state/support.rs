//! Helpers shared by the test modules of this task: reading a step result and naming the
//! error it gives, changing the text of an example as the test cases describe it, and the
//! schemas.

use std::any::type_name;
use std::collections::BTreeSet;
use std::fmt::Debug;

use jsonschema::Validator;
use pero_contracts::state::{ReadError, StateFile, StepResult};
use pero_contracts::{FormatVersion, FormatVersionError, Timestamp};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The kind of the document in errors, as the specification spells it.
pub const KIND: &str = "step result";

/// `ts("…")` of the test cases: the timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// “Version 2” of the test cases, for any number from 1.
pub fn version(number: u32) -> FormatVersion {
    FormatVersion::new(number).unwrap()
}

/// The start of an input, for the message of a failed assertion.
fn shown(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.chars().count() <= 400 {
        return text.into_owned();
    }
    let start: String = text.chars().take(400).collect();
    format!("{start}… ({} bytes)", bytes.len())
}

/// The step result that `from_json` reads from `bytes`.
pub fn read(bytes: &[u8]) -> StepResult {
    match StepResult::from_json(bytes) {
        Ok(value) => value,
        Err(error) => panic!(
            "the step result was not read: {error:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// “`Invalid`” of the test cases: `from_json` gives `ReadError::Invalid` with the kind
/// `step result`. Returns the error.
pub fn invalid(bytes: &[u8]) -> ReadError {
    match StepResult::from_json(bytes) {
        Err(error @ ReadError::Invalid { .. }) => {
            assert!(
                matches!(&error, ReadError::Invalid { kind, .. } if *kind == KIND),
                "the error names another kind than {KIND:?}: {error:?}"
            );
            error
        }
        other => panic!(
            "expected ReadError::Invalid for the step result, got {other:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// “`Unsupported`” of the test cases: `from_json` gives `ReadError::Unsupported` with the
/// kind `step result`. Returns the source of the error.
pub fn unsupported(bytes: &[u8]) -> FormatVersionError {
    match StepResult::from_json(bytes) {
        Err(ReadError::Unsupported { kind, source }) => {
            assert_eq!(kind, KIND, "input: {}", shown(bytes));
            source
        }
        other => panic!(
            "expected ReadError::Unsupported for the step result, got {other:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// Reading `json` as a `T` with `serde_json` gives an error.
pub fn rejected<T: DeserializeOwned + Debug>(json: &str) {
    if let Ok(value) = serde_json::from_str::<T>(json) {
        panic!(
            "{json} was read as {value:?}, expected an error for {}",
            type_name::<T>()
        );
    }
}

/// A text of the examples, read as a JSON value.
pub fn json(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("the example is not JSON: {error}\n{text}"),
    }
}

/// “X1 with …” of the test cases: the text read as a JSON value, with the member `name` of
/// the document set to `value`, whether the text has the member or not.
pub fn with(text: &str, name: &str, value: Value) -> Value {
    let mut document = json(text);
    match document.as_object_mut() {
        Some(members) => members.insert(name.to_string(), value),
        None => panic!("the example is not an object: {text}"),
    };
    document
}

/// “X1 without …” of the test cases: the text read as a JSON value, without the member
/// `name`, which the text has.
pub fn without(text: &str, name: &str) -> Value {
    let mut document = json(text);
    let removed = match document.as_object_mut() {
        Some(members) => members.remove(name),
        None => panic!("the example is not an object: {text}"),
    };
    assert!(removed.is_some(), "the example has no member {name}");
    document
}

/// A changed document as the bytes that `from_json` gets: `serde_json::to_vec` of it.
pub fn bytes(document: &Value) -> Vec<u8> {
    serde_json::to_vec(document).unwrap()
}

/// A change “in the text”: `text` with its one occurrence of `from` replaced by `to`.
pub fn replaced(text: &str, from: &str, to: &str) -> String {
    assert_eq!(
        text.matches(from).count(),
        1,
        "{from} must occur once in {text}"
    );
    text.replacen(from, to, 1)
}

/// What `schemars::schema_for!(T)` gives, as a JSON value.
pub fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).unwrap()
}

/// The validator that `jsonschema::validator_for` builds from the schema:
/// `validator.is_valid(&document)` is “valid” of the test cases.
pub fn validator_of(schema: &Value) -> Validator {
    match jsonschema::validator_for(schema) {
        Ok(validator) => validator,
        Err(error) => panic!("the schema is not a valid JSON Schema: {error}\n{schema}"),
    }
}

/// The strings of a list of strings, as a set. A string that the list names twice fails.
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
