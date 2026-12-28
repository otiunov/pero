//! Cases 50 to 54: the schemas (specification, K1 to K5).
//!
//! A schema is taken with `schemars::schema_for!` and turned into a `serde_json::Value`.
//! Where a property is a reference, `{"$ref": "#/$defs/Name"}`, the test follows it into
//! `$defs` of the same document before it looks at the property.

use pero_contracts::Timestamp;
use pero_contracts::step_log::{LogEntry, LogGap, LogLine, LogPosition, LogStream};
use schemars::JsonSchema;
use serde_json::Value;

/// The pattern of a position (specification, K1).
const POSITION_PATTERN: &str = "^(0|[1-9][0-9]{0,19})$";

/// The schema document of `T`.
fn document<T: JsonSchema>() -> Value {
    let schema = schemars::schema_for!(T);
    let document = serde_json::to_value(&schema).unwrap();
    assert!(
        document.is_object(),
        "the schema is not an object: {document}"
    );
    document
}

/// The schema itself, or what its reference into `$defs` of the document names.
fn resolve<'a>(document: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(reference) = schema.get("$ref") else {
        return schema;
    };
    let Some(name) = reference
        .as_str()
        .and_then(|reference| reference.strip_prefix("#/$defs/"))
    else {
        panic!("{reference} is not a reference into $defs");
    };
    match document.get("$defs").and_then(|defs| defs.get(name)) {
        Some(definition) => definition,
        None => panic!("the document has no definition {name}"),
    }
}

/// The property `name` of an object schema, with a reference followed.
fn property<'a>(document: &'a Value, object: &'a Value, name: &str) -> &'a Value {
    match object.get("properties").and_then(|all| all.get(name)) {
        Some(property) => resolve(document, property),
        None => panic!("{object} has no property {name}"),
    }
}

/// The names of the properties of an object schema, sorted.
fn property_names(object: &Value) -> Vec<String> {
    let Some(properties) = object.get("properties").and_then(Value::as_object) else {
        panic!("{object} has no properties");
    };
    let mut names: Vec<String> = properties.keys().cloned().collect();
    names.sort_unstable();
    names
}

/// The names of the `required` list of an object schema, sorted.
fn required_names(object: &Value) -> Vec<String> {
    let Some(required) = object.get("required").and_then(Value::as_array) else {
        panic!("{object} has no required list");
    };
    let mut names: Vec<String> = required.iter().map(text_of).collect();
    names.sort_unstable();
    names
}

fn text_of(value: &Value) -> String {
    match value.as_str() {
        Some(text) => text.to_string(),
        None => panic!("{value} is not a string"),
    }
}

fn sorted(names: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = names.iter().map(|name| (*name).to_string()).collect();
    names.sort_unstable();
    names
}

/// The texts that the schema of a stream allows, sorted: from an `enum` list, or from the
/// `const` of every entry of a `oneOf` list (specification, K2).
fn allowed_texts(schema: &Value) -> Vec<String> {
    let mut texts: Vec<String> = if let Some(list) = schema.get("enum") {
        let Some(list) = list.as_array() else {
            panic!("enum is not a list: {schema}");
        };
        list.iter().map(text_of).collect()
    } else if let Some(entries) = schema.get("oneOf").and_then(Value::as_array) {
        entries
            .iter()
            .map(|entry| {
                assert_eq!(entry.get("type"), Some(&Value::from("string")), "{entry}");
                match entry.get("const") {
                    Some(text) => text_of(text),
                    None => panic!("{entry} has no const"),
                }
            })
            .collect()
    } else {
        panic!("{schema} has neither an enum list nor a oneOf list");
    };
    texts.sort_unstable();
    texts
}

fn assert_closed_object(schema: &Value, what: &str) {
    assert_eq!(schema.get("type"), Some(&Value::from("object")), "{what}");
    assert_eq!(
        schema.get("additionalProperties"),
        Some(&Value::Bool(false)),
        "{what}"
    );
}

/// `at` has the type and the pattern of the schema of `Timestamp`.
fn assert_timestamp(schema: &Value, what: &str) {
    let timestamp = document::<Timestamp>();
    let pattern = timestamp.get("pattern");
    assert!(
        pattern.is_some_and(Value::is_string),
        "the schema of Timestamp has no pattern: {timestamp}"
    );
    assert_eq!(schema.get("type"), Some(&Value::from("string")), "{what}");
    assert_eq!(schema.get("pattern"), pattern, "{what}");
}

/// `bytes` and `lines` are whole numbers from 0.
fn assert_count(schema: &Value, what: &str) {
    assert_eq!(schema.get("type"), Some(&Value::from("integer")), "{what}");
    assert_eq!(
        schema.get("minimum").and_then(Value::as_f64),
        Some(0.0),
        "{what}"
    );
}

/// Never built: only its schema is taken.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct Continuation {
    next: LogPosition,
}

#[test]
fn case_50_the_schema_of_a_position_is_a_string_with_a_pattern_written_in_place() {
    let position = document::<LogPosition>();
    assert_eq!(position.get("type"), Some(&Value::from("string")));
    assert_eq!(
        position.get("pattern"),
        Some(&Value::from(POSITION_PATTERN))
    );

    let holder = document::<Continuation>();
    let Some(next) = holder.get("properties").and_then(|all| all.get("next")) else {
        panic!("{holder} has no property next");
    };
    assert!(next.get("$ref").is_none(), "{next}");
    assert_eq!(next.get("type"), Some(&Value::from("string")));
    assert_eq!(next.get("pattern"), Some(&Value::from(POSITION_PATTERN)));
    assert!(holder.get("$defs").is_none(), "{holder}");
}

#[test]
fn case_51_the_schema_of_a_stream_allows_exactly_the_two_texts() {
    let stream = document::<LogStream>();
    assert_eq!(allowed_texts(&stream), ["err", "out"]);
}

#[test]
fn case_52_the_schema_of_an_entry_is_one_of_a_line_and_a_note() {
    let entry = document::<LogEntry>();
    let Some(variants) = entry.get("oneOf").and_then(Value::as_array) else {
        panic!("{entry} has no oneOf list");
    };
    assert_eq!(variants.len(), 2, "{entry}");

    let line = &variants[0];
    assert_closed_object(line, "the line");
    assert_eq!(
        property(&entry, line, "kind").get("const"),
        Some(&Value::from("line"))
    );
    let members = sorted(&["kind", "at", "stream", "continued", "text"]);
    assert_eq!(required_names(line), members);
    assert_eq!(property_names(line), members);

    let continued = property(&entry, line, "continued");
    assert_eq!(continued.get("type"), Some(&Value::from("boolean")));

    let text = property(&entry, line, "text");
    assert_eq!(text.get("type"), Some(&Value::from("string")));
    assert!(text.get("maxLength").is_none(), "{text}");
    assert!(text.get("pattern").is_none(), "{text}");

    assert_eq!(
        allowed_texts(property(&entry, line, "stream")),
        ["err", "out"]
    );
    assert_timestamp(property(&entry, line, "at"), "at of the line");

    let note = &variants[1];
    assert_closed_object(note, "the note");
    assert_eq!(
        property(&entry, note, "kind").get("const"),
        Some(&Value::from("gap"))
    );
    let members = sorted(&["kind", "at", "bytes", "lines"]);
    assert_eq!(required_names(note), members);
    assert_eq!(property_names(note), members);

    assert_timestamp(property(&entry, note, "at"), "at of the note");
    assert_count(property(&entry, note, "bytes"), "bytes");
    assert_count(property(&entry, note, "lines"), "lines");
}

#[test]
fn case_53_the_schemas_of_a_line_and_of_a_note_are_closed_objects() {
    let line = document::<LogLine>();
    assert_closed_object(&line, "LogLine");
    let members = sorted(&["at", "stream", "continued", "text"]);
    assert_eq!(required_names(&line), members);
    assert_eq!(property_names(&line), members);

    let note = document::<LogGap>();
    assert_closed_object(&note, "LogGap");
    let members = sorted(&["at", "bytes", "lines"]);
    assert_eq!(required_names(&note), members);
    assert_eq!(property_names(&note), members);
}

fn has_a_schema<T: JsonSchema>() {}

#[test]
fn case_54_the_types_with_a_json_form_have_a_schema() {
    has_a_schema::<LogStream>();
    has_a_schema::<LogPosition>();
    has_a_schema::<LogLine>();
    has_a_schema::<LogGap>();
    has_a_schema::<LogEntry>();
}
