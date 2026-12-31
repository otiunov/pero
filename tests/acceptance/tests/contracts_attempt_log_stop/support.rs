//! Helpers shared by the test modules of this task: reading a step state and naming the error
//! it gives, changing the text of an example as the test cases describe it (“Words”), the
//! schemas, and a call of a command of a stub.

use std::collections::BTreeSet;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use jsonschema::Validator;
use pero_api::server::{Commands, Dispatch};
use pero_api::stub::Stub;
use pero_contracts::api::{Caller, CommandInfo, command_path, route};
use pero_contracts::state::{ReadError, StateFile, StepState};
use pero_contracts::{FormatVersionError, Timestamp};
use schemars::JsonSchema;
use serde_json::Value;

/// The kind of the document in errors, as the specification spells it.
pub const KIND: &str = "step state";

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

/// The step state that `from_json` reads from `bytes`.
#[track_caller]
pub fn read(bytes: &[u8]) -> StepState {
    match StepState::from_json(bytes) {
        Ok(value) => value,
        Err(error) => panic!(
            "the step state was not read: {error:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// “`Err(ReadError::Invalid { .. })`” of the test cases: `from_json` gives the variant
/// `Invalid`. Returns the error.
#[track_caller]
pub fn invalid(bytes: &[u8]) -> ReadError {
    match StepState::from_json(bytes) {
        Err(error @ ReadError::Invalid { .. }) => error,
        other => panic!(
            "expected ReadError::Invalid for the step state, got {other:?}\ninput: {}",
            shown(bytes)
        ),
    }
}

/// “`Err(ReadError::Invalid { kind: "step state", .. })`” of the test cases. Returns the
/// error.
#[track_caller]
pub fn invalid_step_state(bytes: &[u8]) -> ReadError {
    let error = invalid(bytes);
    assert!(
        matches!(&error, ReadError::Invalid { kind, .. } if *kind == KIND),
        "the error names another kind than {KIND:?}: {error:?}"
    );
    error
}

/// “`Err(ReadError::Unsupported { .. })`” of the test cases: `from_json` gives the variant
/// `Unsupported`. Returns its kind and its source.
#[track_caller]
pub fn unsupported(bytes: &[u8]) -> (&'static str, FormatVersionError) {
    match StepState::from_json(bytes) {
        Err(ReadError::Unsupported { kind, source }) => (kind, source),
        other => panic!(
            "expected ReadError::Unsupported for the step state, got {other:?}\ninput: {}",
            shown(bytes)
        ),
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

/// A JSON object with the member `name` set to `value`, whether it has the member or not.
#[track_caller]
pub fn with(mut document: Value, name: &str, value: Value) -> Value {
    members(&mut document).insert(name.to_string(), value);
    document
}

/// “Y1 with X for the member” and “Y1 with the member N” of the test cases: the text of a
/// step state read as a JSON value, with the member `name` of `attempts[0]` set to `value`,
/// whether the attempt has the member or not.
#[track_caller]
pub fn in_attempt(text: &str, name: &str, value: Value) -> Value {
    let mut document = json(text);
    members(&mut document["attempts"][0]).insert(name.to_string(), value);
    document
}

/// “Y1 without the member” of the test cases: the text of a step state read as a JSON value,
/// without the member `name` of `attempts[0]`, which the text has.
#[track_caller]
pub fn out_of_attempt(text: &str, name: &str) -> Value {
    let mut document = json(text);
    let removed = members(&mut document["attempts"][0]).remove(name);
    assert!(removed.is_some(), "the attempt has no member {name}");
    document
}

/// A changed document, “written as bytes again”: `serde_json::to_vec` of it.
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
/// `validator.is_valid(&document)` is “valid” of the test cases.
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

/// `route("POST", &command_path(name))`: the command of this name.
#[track_caller]
pub fn command_of(name: &str) -> &'static CommandInfo {
    match route("POST", &command_path(name)) {
        Ok(info) => info,
        Err(error) => panic!("{name} is no command of the table: {error}"),
    }
}

/// The request schema and the answer schema of a command, as JSON values.
pub fn schemas_of(info: &CommandInfo) -> (Value, Value) {
    (
        serde_json::to_value((info.request_schema)()).unwrap(),
        serde_json::to_value((info.response_schema)()).unwrap(),
    )
}

/// The status and the body of an answer.
pub type Answer = (u16, Vec<u8>);

/// An answer as a text, for a failure message.
pub fn show(answer: &Answer) -> String {
    format!("{} {}", answer.0, shown(&answer.1))
}

/// The user id of the caller of the test cases: `alice` of the seed.
pub const ALICE: u32 = 1001;

/// A command sent “as the frozen targets of 151 do it”: `route("POST", &command_path(name))`,
/// then `Commands::new(stub.clone()).dispatch(info, &Caller::Local { uid: 1001 }, body)`,
/// polled once with a waker that does nothing. A future that is not complete at its first
/// poll is a failure, so no test waits and none can hang.
#[track_caller]
pub fn call(stub: &Stub, name: &str, body: &str) -> Answer {
    let info = command_of(name);
    let commands = Commands::new(stub.clone());
    let caller = Caller::Local { uid: ALICE };
    let mut future = pin!(commands.dispatch(info, &caller, body.as_bytes()));
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(answer) => answer,
        Poll::Pending => {
            panic!("the call of {name} with {body} was not complete at its first poll")
        }
    }
}

/// “Status 200 and exactly the bytes of X” of the test cases.
#[track_caller]
pub fn assert_exactly(what: &str, answer: &Answer, body: &str) {
    let expected: Answer = (200, body.as_bytes().to_vec());
    assert!(
        answer == &expected,
        "{what}:\n  the answer is {}\n  expected      {}",
        show(answer),
        show(&expected)
    );
}
