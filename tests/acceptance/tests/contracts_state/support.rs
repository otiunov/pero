//! Helpers shared by the test modules of this task: reading a document and naming the error
//! it gives, and changing the text of an example as the test cases describe it.

use std::any::type_name;
use std::fmt::Debug;

use pero_contracts::state::{ReadError, StateFile};
use pero_contracts::{FormatVersion, FormatVersionError, Timestamp};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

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

/// The value that `from_json` reads from `bytes`.
pub fn read<T: StateFile + Debug>(bytes: &[u8]) -> T {
    match T::from_json(bytes) {
        Ok(value) => value,
        Err(error) => panic!(
            "the {} was not read: {error:?}\ninput: {}",
            T::KIND,
            shown(bytes)
        ),
    }
}

/// “`Invalid`” of the test cases: `from_json` gives `ReadError::Invalid` with the `KIND` of
/// the type. Returns the error.
pub fn invalid<T: StateFile + Debug>(bytes: &[u8]) -> ReadError {
    match T::from_json(bytes) {
        Err(error @ ReadError::Invalid { .. }) => {
            assert!(
                matches!(&error, ReadError::Invalid { kind, .. } if *kind == T::KIND),
                "the error names another kind than {:?}: {error:?}",
                T::KIND
            );
            error
        }
        other => panic!(
            "expected ReadError::Invalid for the {}, got {other:?}\ninput: {}",
            T::KIND,
            shown(bytes)
        ),
    }
}

/// The text of the source of the `Invalid` error that `from_json` gives for `bytes`.
pub fn invalid_source<T: StateFile + Debug>(bytes: &[u8]) -> String {
    match invalid::<T>(bytes) {
        ReadError::Invalid { source, .. } => source.to_string(),
        other @ ReadError::Unsupported { .. } => panic!("expected Invalid, got {other:?}"),
    }
}

/// “`Unsupported`” of the test cases: `from_json` gives `ReadError::Unsupported` with the
/// `KIND` of the type. Returns the source of the error.
pub fn unsupported<T: StateFile + Debug>(bytes: &[u8]) -> FormatVersionError {
    match T::from_json(bytes) {
        Err(ReadError::Unsupported { kind, source }) => {
            assert_eq!(kind, T::KIND, "input: {}", shown(bytes));
            source
        }
        other => panic!(
            "expected ReadError::Unsupported for the {}, got {other:?}\ninput: {}",
            T::KIND,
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

/// The text of an example, read as a `serde_json::Value` that the test changes and writes
/// back with `serde_json::to_vec`: “E2 with …” and “E2 without …” of the test cases.
pub struct Edit(Value);

/// Starts the change of the text of an example.
pub fn edit(text: &str) -> Edit {
    match serde_json::from_str(text) {
        Ok(value) => Edit(value),
        Err(error) => panic!("the example is not JSON: {error}\n{text}"),
    }
}

impl Edit {
    /// Sets the member at `path`, whether the example has it or not.
    pub fn set(mut self, path: &str, value: Value) -> Edit {
        let (object, name) = member(&mut self.0, path);
        object.insert(name.to_string(), value);
        self
    }

    /// Removes the member at `path`, which the example has.
    pub fn without(mut self, path: &str) -> Edit {
        let (object, name) = member(&mut self.0, path);
        assert!(
            object.remove(name).is_some(),
            "the example has no member {path}"
        );
        self
    }

    /// The changed document as bytes.
    pub fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(&self.0).unwrap()
    }
}

/// The text of an example with the member at `path` set to `value`.
pub fn set(text: &str, path: &str, value: Value) -> Vec<u8> {
    edit(text).set(path, value).bytes()
}

/// The text of an example without the member at `path`.
pub fn without(text: &str, path: &str) -> Vec<u8> {
    edit(text).without(path).bytes()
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

/// The object that holds the last member of `path`, and the name of that member. A path
/// names members with dots and elements of a list with brackets: `requests[0].by.name`.
fn member<'a, 'p>(root: &'a mut Value, path: &'p str) -> (&'a mut Map<String, Value>, &'p str) {
    let (parents, name) = match path.rsplit_once('.') {
        Some((parents, name)) => (parents, name),
        None => ("", path),
    };
    let mut current = root;
    for segment in parents.split('.').filter(|segment| !segment.is_empty()) {
        let (key, index) = match segment.split_once('[') {
            Some((key, rest)) => {
                let index: usize = rest.trim_end_matches(']').parse().unwrap();
                (key, Some(index))
            }
            None => (segment, None),
        };
        current = match current.get_mut(key) {
            Some(inner) => inner,
            None => panic!("{path}: the example has no member {key}"),
        };
        if let Some(index) = index {
            current = match current.get_mut(index) {
                Some(inner) => inner,
                None => panic!("{path}: {key} has no element {index}"),
            };
        }
    }
    match current.as_object_mut() {
        Some(object) => (object, name),
        None => panic!("{path}: the parent of {name} is not an object"),
    }
}
