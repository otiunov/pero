//! Helpers shared by the test modules of this task: reading and writing a run context and
//! naming the error it gives, changing the text of an example as the test cases describe it
//! (“Words”), the schemas, and the one poll of a future of the store.
//!
//! The helpers that this target shares with other targets are written again here: no file of
//! another target is included.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use jsonschema::Validator;
use pero_contracts::api::{CommandInfo, command_path, route};
use pero_contracts::state::{ReadError, RunContext, StateFile};
use pero_contracts::{FormatVersionError, Timestamp};
use schemars::JsonSchema;
use serde_json::Value;

/// The kind of a run context in errors, as the specification spells it.
pub const RUN_CONTEXT: &str = "run context";

/// The kind of a run state in errors, as the specification spells it.
pub const RUN_STATE: &str = "run state";

/// The timestamp that the text names.
#[track_caller]
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// The start of an input, for the message of a failed assertion.
pub fn shown(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.chars().count() <= 1_000 {
        return text.into_owned();
    }
    let start: String = text.chars().take(1_000).collect();
    format!("{start}… ({} bytes)", bytes.len())
}

/// The run context that `RunContext::from_json` reads from `bytes`.
#[track_caller]
pub fn read(bytes: &[u8]) -> RunContext {
    match RunContext::from_json(bytes) {
        Ok(value) => value,
        Err(error) => panic!(
            "the run context was not read: {error:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// “`Invalid(K)`” of the test cases for the document `T`: `T::from_json` gives
/// `Err(ReadError::Invalid { kind: K, .. })`, and `std::error::Error::source` of the error is
/// `Some`. Returns the error.
#[track_caller]
pub fn invalid_of<T: StateFile + Debug>(kind: &str, bytes: &[u8]) -> ReadError {
    match T::from_json(bytes) {
        Err(error @ ReadError::Invalid { .. }) => {
            assert!(
                matches!(&error, ReadError::Invalid { kind: found, .. } if *found == kind),
                "the error names another kind than {kind:?}: {error:?}\ninput: {}",
                shown(bytes)
            );
            assert!(
                std::error::Error::source(&error).is_some(),
                "the error has no source: {error:?}\ninput: {}",
                shown(bytes)
            );
            error
        }
        other => panic!(
            "expected ReadError::Invalid for the {kind}, got {other:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// “`Invalid("run context")`” of the test cases. Returns the error.
#[track_caller]
pub fn invalid(bytes: &[u8]) -> ReadError {
    invalid_of::<RunContext>(RUN_CONTEXT, bytes)
}

/// “`Err(ReadError::Unsupported { .. })`” of the test cases: `RunContext::from_json` gives the
/// variant `Unsupported`. Returns its kind and its source.
#[track_caller]
pub fn unsupported(bytes: &[u8]) -> (&'static str, FormatVersionError) {
    match RunContext::from_json(bytes) {
        Err(ReadError::Unsupported { kind, source }) => (kind, source),
        other => panic!(
            "expected ReadError::Unsupported for the run context, got {other:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// “The text of X” as the code writes it: what `to_json` gives, as a text.
#[track_caller]
pub fn written(name: &str, value: &RunContext) -> String {
    let bytes = match value.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{name} was not written: {error:?}"),
    };
    match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => panic!("{name} is not written as UTF-8: {error}"),
    }
}

/// “The line of X” as the code writes it: what `serde_json::to_string` gives.
#[track_caller]
pub fn line(name: &str, value: &RunContext) -> String {
    match serde_json::to_string(value) {
        Ok(line) => line,
        Err(error) => panic!("{name} was not written in one line: {error}"),
    }
}

/// A text of the examples, read as a JSON value.
#[track_caller]
pub fn json(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("the example is not JSON: {error}\n{text}"),
    }
}

/// The members of a JSON object, to change them.
#[track_caller]
fn members(document: &mut Value) -> &mut serde_json::Map<String, Value> {
    match document.as_object_mut() {
        Some(members) => members,
        None => panic!("not an object"),
    }
}

/// “X with V for N” and “X with the member N” of the test cases: the text or the line of X
/// read as a JSON value, with the member `name` of the root set to `value`, whether the root
/// has the member or not.
#[track_caller]
pub fn with(text: &str, name: &str, value: Value) -> Value {
    let mut document = json(text);
    members(&mut document).insert(name.to_string(), value);
    document
}

/// “X without N” of the test cases: the text or the line of X read as a JSON value, without
/// the member `name` of the root, which the text has.
#[track_caller]
pub fn without(text: &str, name: &str) -> Value {
    let mut document = json(text);
    let removed = members(&mut document).remove(name);
    assert!(removed.is_some(), "the document has no member {name}");
    document
}

/// A changed document, “written as bytes”: `serde_json::to_vec` of it.
pub fn bytes(document: &Value) -> Vec<u8> {
    serde_json::to_vec(document).unwrap()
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

/// What `schemars::schema_for!(T)` gives, as a JSON value.
pub fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).unwrap()
}

/// The validator that `jsonschema::validator_for` builds from the schema:
/// `validator.is_valid(&document)` is `is_valid` of the test cases.
#[track_caller]
pub fn validator_of(schema: &Value) -> Validator {
    match jsonschema::validator_for(schema) {
        Ok(validator) => validator,
        Err(error) => panic!("the schema is not a valid JSON Schema: {error}\n{schema}"),
    }
}

/// The validator accepts every one of these documents and refuses every one of those.
#[track_caller]
pub fn assert_validates(
    validator: &Validator,
    valid: &[(String, Value)],
    not_valid: &[(String, Value)],
) {
    for (name, input) in valid {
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
    for (name, input) in not_valid {
        assert!(!validator.is_valid(input), "{name} is valid: {input}");
    }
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

/// The names in `properties` of a schema of an object, as a set.
#[track_caller]
pub fn property_names(schema: &Value) -> BTreeSet<String> {
    let Some(properties) = schema["properties"].as_object() else {
        panic!("{schema} has no properties");
    };
    properties.keys().cloned().collect()
}

/// `route("POST", &command_path(name))`: the command of this name, which the table must have.
#[track_caller]
pub fn command_of(name: &str) -> &'static CommandInfo {
    match route("POST", &command_path(name)) {
        Ok(info) => info,
        Err(error) => panic!("{name} is no command of the table: {error}"),
    }
}

/// The request schema and the answer schema of a command, as JSON texts.
pub fn schema_texts_of(info: &CommandInfo) -> (String, String) {
    (
        serde_json::to_string(&(info.request_schema)()).unwrap(),
        serde_json::to_string(&(info.response_schema)()).unwrap(),
    )
}

/// A future of the store, “polled once”: one poll with a waker that does nothing, as the
/// frozen targets of 110 do it. A future that is not ready at its first poll is a failure, so
/// no test waits and none can hang.
#[track_caller]
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}
