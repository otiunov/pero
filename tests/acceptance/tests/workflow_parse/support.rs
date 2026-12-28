//! WORK IN PROGRESS, NOT FROZEN: step 2a of task 100 was paused before this file was compiled
//! or run. See `tasks/100-workflow-parse/notes.md`.
//!
//! Helpers shared by the test modules of this task: the files of the specification, section 7,
//! the lists of K1, the forms Q and C of M3, the text of M1 and the message rules of the test
//! cases.

use std::fmt::Debug;

use pero_contracts::FormatVersionError;
use pero_contracts::workflow::Workflow;
use pero_workflow::{MAX_WORKFLOW_BYTES, ParseError, Place, parse_bytes};

/// `HELLO` of the specification, section 7: the file of 020.
pub const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";

/// `head` of the test cases, section 9: the smallest file that reads.
pub const HEAD: &str = "format: 1\nname: w\nsteps: []\n";

/// `{WF}`: the fields of the workflow, in the order of K1.
pub const WF: [&str; 13] = [
    "format",
    "name",
    "description",
    "vars",
    "params",
    "schedule",
    "concurrency",
    "defaults",
    "steps",
    "on_success",
    "on_failure",
    "always",
    "notify",
];

/// `{ST}`: the fields of a step, in the order of K1.
pub const ST: [&str; 12] = [
    "id",
    "needs",
    "workdir",
    "run",
    "timeout",
    "retries",
    "grace",
    "secrets",
    "pool",
    "probe",
    "check",
    "safe_to_restart",
];

/// The fields of `schedule` (K1).
pub const SCHEDULE: [&str; 3] = ["cron", "timezone", "enabled"];

/// The fields of `concurrency` (K1).
pub const CONCURRENCY: [&str; 2] = ["max_runs", "on_overlap"];

/// The fields of `defaults` (K1).
pub const DEFAULTS: [&str; 2] = ["timeout", "retries"];

/// The fields of `retries` (K1).
pub const RETRIES: [&str; 3] = ["attempts", "delay", "backoff"];

/// The fields of `check` (K1).
pub const CHECK: [&str; 2] = ["file", "schema"];

/// The fields of a command of a hook or of a notification (K1).
pub const COMMAND: [&str; 4] = ["workdir", "run", "timeout", "secrets"];

/// The fields of `notify` (K1).
pub const NOTIFY: [&str; 3] = ["mode", "failed", "recovered"];

/// The fields of a parameter (K1).
pub const PARAM: [&str; 4] = ["type", "choices", "default", "description"];

/// The message of V1 for a text.
pub const NULL_TEXT: &str = "a text is expected here, and the value is empty or null";

/// The messages of V7.
pub const A_MAPPING: &str = "a mapping is expected here";
pub const A_LIST: &str = "a list is expected here";
pub const A_SINGLE_VALUE: &str = "a single value is expected here, not a list or a mapping";

/// `W(top, step)` of the specification, section 7. `W("", "")` has five lines, a `top` starts
/// on line 3 and a `step` on line 6.
pub fn w(top: &str, step: &str) -> String {
    format!("format: 1\nname: w\n{top}steps:\n  - id: a\n    run: echo\n{step}")
}

/// `at(l, c)` of the specification.
pub fn at(line: u32, column: u32) -> Place {
    Place { line, column }
}

/// Q(v) of M3: the debug form of the longest start of `value` whose form has at most 64
/// characters between its quotes, followed by `...` when that start is not the whole value.
pub fn q(value: &str) -> String {
    let mut end = 0;
    let mut used = 0;
    for (index, character) in value.char_indices() {
        let mut buffer = [0u8; 4];
        let one: &str = character.encode_utf8(&mut buffer);
        let length = format!("{one:?}").chars().count() - 2;
        if used + length > 64 {
            break;
        }
        used += length;
        end = index + character.len_utf8();
    }
    let start = &value[..end];
    let form = format!("{start:?}");
    assert_eq!(form.chars().count(), used + 2, "the form of {start:?}");
    if end == value.len() {
        form
    } else {
        format!("{form}...")
    }
}

/// C(text) of M3: the text without the full stops at its end, with every control character and
/// U+2028 and U+2029 written as `char::escape_default` writes it, cut to its first 300
/// characters, with `...` after them when it was longer.
pub fn c(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.trim_end_matches('.').chars() {
        if character.is_control() || character == '\u{2028}' || character == '\u{2029}' {
            escaped.extend(character.escape_default());
        } else {
            escaped.push(character);
        }
    }
    match escaped.char_indices().nth(300) {
        Some((cut, _)) => format!("{}...", &escaped[..cut]),
        None => escaped,
    }
}

/// C of the `Display` text of the error that `text.parse::<T>()` gives: the message of V6.
pub fn contract_message<T>(text: &str) -> String
where
    T: std::str::FromStr + Debug,
    T::Err: std::fmt::Display,
{
    match text.parse::<T>() {
        Ok(value) => panic!("{text:?} was read as {value:?}, expected an error"),
        Err(error) => c(&error.to_string()),
    }
}

/// The `Display` text that M1 gives a fault. The match names every variant and every field,
/// so a variant or a field more or less does not compile.
pub fn display_of(error: &ParseError) -> String {
    match error {
        ParseError::TooLarge { bytes } => {
            format!("the workflow file has {bytes} bytes, and a workflow file has at most 262144")
        }
        ParseError::NotUtf8 { offset } => format!(
            "the workflow file is not UTF-8 text: the first byte that is not valid is at offset {offset}"
        ),
        ParseError::Empty => "the workflow file is empty: it has no fields".to_string(),
        ParseError::Syntax { place, message } => format!("{place}: invalid YAML: {message}"),
        ParseError::SeveralDocuments { place } => {
            format!("{place}: a second YAML document starts here, and a workflow file holds one")
        }
        ParseError::Anchor { place } => format!(
            "{place}: a value that starts with & must be in quotes: a workflow file has no anchors"
        ),
        ParseError::Alias { place } => format!(
            "{place}: a value that starts with * must be in quotes: a workflow file has no aliases"
        ),
        ParseError::Tag { place, tag } => format!(
            "{place}: the tag {} is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes",
            q(tag)
        ),
        ParseError::MergeKey { place } => {
            format!("{place}: the merge key << is not allowed: a workflow file has no merge keys")
        }
        ParseError::UnsupportedFormat { place, found } => {
            let fault = if *found == 0 {
                FormatVersionError::Zero
            } else {
                FormatVersionError::Unsupported {
                    found: *found,
                    newest: 1,
                }
            };
            format!("{place}: {fault}")
        }
        ParseError::UnknownField {
            place,
            field,
            allowed,
        } => format!(
            "{place}: unknown field {}: the fields here are {}",
            q(field),
            allowed.join(", ")
        ),
        ParseError::LaterField {
            place,
            field,
            feature,
        } => format!(
            "{place}: the field {field} belongs to {feature}, which this version of Pero does not have"
        ),
        ParseError::MissingField { place, field } => {
            format!("{place}: the field {field} is missing")
        }
        ParseError::DuplicateKey { place, key } => {
            format!("{place}: the key {} is written twice", q(key))
        }
        ParseError::InvalidValue { place, message } => format!("{place}: {message}"),
    }
}

/// The place that M2 gives a fault: none for `TooLarge`, `NotUtf8` and `Empty`, and the field
/// `place` for every other variant.
fn place_of(error: &ParseError) -> Option<Place> {
    match error {
        ParseError::TooLarge { bytes: _ }
        | ParseError::NotUtf8 { offset: _ }
        | ParseError::Empty => None,
        ParseError::Syntax { place, message: _ }
        | ParseError::SeveralDocuments { place }
        | ParseError::Anchor { place }
        | ParseError::Alias { place }
        | ParseError::Tag { place, tag: _ }
        | ParseError::MergeKey { place }
        | ParseError::UnsupportedFormat { place, found: _ }
        | ParseError::UnknownField {
            place,
            field: _,
            allowed: _,
        }
        | ParseError::LaterField {
            place,
            field: _,
            feature: _,
        }
        | ParseError::MissingField { place, field: _ }
        | ParseError::DuplicateKey { place, key: _ }
        | ParseError::InvalidValue { place, message: _ } => Some(*place),
    }
}

/// The message rules of the test cases, which hold for every fault of every case (M2 to M5),
/// and the form of M1.
pub fn check_fault(error: &ParseError) {
    let text = error.to_string();
    let length = text.chars().count();
    assert!(length <= 400, "{length} characters: {text}");
    assert!(
        !text.chars().any(|character| character.is_control()
            || matches!(character, '\u{2028}' | '\u{2029}')),
        "a control character or a line separator in {text:?}"
    );
    assert!(
        text.starts_with("line ") || text.starts_with("the workflow file "),
        "the start of {text:?}"
    );
    assert!(
        !text.ends_with('.') || text.ends_with("..."),
        "a full stop at the end of {text:?}"
    );
    let place = place_of(error);
    assert_eq!(error.place(), place, "place() of {error:?}");
    match place {
        None => assert!(
            text.starts_with("the workflow file "),
            "a fault without a place: {text:?}"
        ),
        Some(place) => {
            let start = format!("line {}, column {}: ", place.line, place.column);
            assert!(
                text.starts_with(&start),
                "{text:?} does not start with {start:?}"
            );
        }
    }
    assert_eq!(text, display_of(error), "the text of M1 for {error:?}");
}

/// A short form of a file for the message of a failed assertion.
pub fn shown(file: &[u8]) -> String {
    let text = String::from_utf8_lossy(file);
    if text.chars().count() <= 400 {
        format!("{text:?}")
    } else {
        let start: String = text.chars().take(400).collect();
        format!("{start:?}... ({} bytes)", file.len())
    }
}

/// The workflow of a file that must read.
pub fn reads(file: impl AsRef<[u8]>) -> Workflow {
    let file = file.as_ref();
    match parse_bytes(file) {
        Ok(workflow) => workflow,
        Err(error) => panic!(
            "the file did not read: {error:?}\n{error}\n{}",
            shown(file)
        ),
    }
}

/// The fault of a file that must fail, checked against the message rules.
pub fn fails(file: impl AsRef<[u8]>) -> ParseError {
    let file = file.as_ref();
    match parse_bytes(file) {
        Ok(workflow) => panic!(
            "the file was read, expected a fault: {workflow:?}\n{}",
            shown(file)
        ),
        Err(error) => {
            check_fault(&error);
            error
        }
    }
}

/// Checks that the two files read, to equal values.
pub fn assert_reads_as(file: impl AsRef<[u8]>, other: impl AsRef<[u8]>) {
    let file = file.as_ref();
    assert_eq!(reads(file), reads(other), "{}", shown(file));
}

/// Checks that the file fails with exactly this fault.
pub fn assert_fault(file: impl AsRef<[u8]>, expected: &ParseError) {
    let file = file.as_ref();
    let error = fails(file);
    assert_eq!(&error, expected, "{}", shown(file));
    assert_eq!(error.place(), place_of(expected), "{}", shown(file));
}

/// Checks that the file fails with exactly this fault and this `Display` text.
pub fn assert_fault_text(file: impl AsRef<[u8]>, expected: &ParseError, text: &str) {
    let file = file.as_ref();
    assert_fault(file, expected);
    assert_eq!(expected.to_string(), text, "{}", shown(file));
}

/// Checks that the file fails with `Syntax` at this place. The words of the message belong
/// to the parser: it must not be empty, and nothing else of it is compared.
pub fn assert_syntax(file: impl AsRef<[u8]>, place: Place) {
    let file = file.as_ref();
    match fails(file) {
        ParseError::Syntax {
            place: found,
            message,
        } => {
            assert_eq!(found, place, "{}", shown(file));
            assert!(!message.is_empty(), "an empty message: {}", shown(file));
        }
        other => panic!("expected Syntax at {place}, got {other:?}\n{}", shown(file)),
    }
}

/// Checks that the file fails with `Syntax`, at whatever place.
pub fn assert_syntax_somewhere(file: impl AsRef<[u8]>) {
    let file = file.as_ref();
    match fails(file) {
        ParseError::Syntax { place: _, message } => {
            assert!(!message.is_empty(), "an empty message: {}", shown(file));
        }
        other => panic!("expected Syntax, got {other:?}\n{}", shown(file)),
    }
}

/// Checks that the file fails with `InvalidValue` at this place and with this message.
pub fn assert_invalid(file: impl AsRef<[u8]>, place: Place, message: &str) {
    let file = file.as_ref();
    let expected = ParseError::InvalidValue {
        place,
        message: message.to_string(),
    };
    assert_fault_text(file, &expected, &format!("{place}: {message}"));
}

/// The message of the `InvalidValue` that the file fails with at this place. For a message
/// whose words belong to the library: the caller compares its form, never its words.
pub fn invalid_message(file: impl AsRef<[u8]>, place: Place) -> String {
    let file = file.as_ref();
    match fails(file) {
        ParseError::InvalidValue {
            place: found,
            message,
        } => {
            assert_eq!(found, place, "{}", shown(file));
            message
        }
        other => panic!(
            "expected InvalidValue at {place}, got {other:?}\n{}",
            shown(file)
        ),
    }
}

/// An `UnknownField` fault.
pub fn unknown(place: Place, field: &str, allowed: &[&'static str]) -> ParseError {
    ParseError::UnknownField {
        place,
        field: field.to_string(),
        allowed: allowed.to_vec(),
    }
}

/// A `MissingField` fault.
pub fn missing(place: Place, field: &'static str) -> ParseError {
    ParseError::MissingField { place, field }
}

/// A `DuplicateKey` fault.
pub fn duplicate(place: Place, key: &str) -> ParseError {
    ParseError::DuplicateKey {
        place,
        key: key.to_string(),
    }
}

/// A `LaterField` fault.
pub fn later(place: Place, field: &'static str, feature: &'static str) -> ParseError {
    ParseError::LaterField {
        place,
        field,
        feature,
    }
}

/// A `Tag` fault.
pub fn tag(place: Place, tag: &str) -> ParseError {
    ParseError::Tag {
        place,
        tag: tag.to_string(),
    }
}

/// An `UnsupportedFormat` fault.
pub fn unsupported(place: Place, found: u32) -> ParseError {
    ParseError::UnsupportedFormat { place, found }
}

/// `start` “filled with” `unit`, as the test cases say in section 9: the unit is repeated as
/// long as the file stays within `limit` bytes. Gives the file and the number of repeats.
pub fn filled_up_to(start: &str, unit: &str, limit: usize) -> (String, usize) {
    assert!(start.len() <= limit && !unit.is_empty());
    let repeats = (limit - start.len()) / unit.len();
    let mut file = String::with_capacity(limit);
    file.push_str(start);
    for _ in 0..repeats {
        file.push_str(unit);
    }
    assert!(file.len() <= limit && file.len() + unit.len() > limit);
    (file, repeats)
}

/// `start` filled with `unit` up to the size limit of a workflow file.
pub fn filled(start: &str, unit: &str) -> String {
    filled_up_to(start, unit, MAX_WORKFLOW_BYTES).0
}

/// One value of each of the fifteen variants, built by hand with the place `at(4, 5)`, in the
/// order of case 173. `UnsupportedFormat` is there twice, for its two texts.
pub fn built_by_hand() -> Vec<ParseError> {
    let place = at(4, 5);
    vec![
        ParseError::TooLarge { bytes: 300_000 },
        ParseError::NotUtf8 { offset: 7 },
        ParseError::Empty,
        ParseError::Syntax {
            place,
            message: "x y".to_string(),
        },
        ParseError::SeveralDocuments { place },
        ParseError::Anchor { place },
        ParseError::Alias { place },
        ParseError::Tag {
            place,
            tag: "!a".to_string(),
        },
        ParseError::MergeKey { place },
        ParseError::UnsupportedFormat { place, found: 0 },
        ParseError::UnsupportedFormat { place, found: 3 },
        ParseError::UnknownField {
            place,
            field: "f".to_string(),
            allowed: vec!["a", "b"],
        },
        ParseError::LaterField {
            place,
            field: "when",
            feature: "branching",
        },
        ParseError::MissingField {
            place,
            field: "run",
        },
        ParseError::DuplicateKey {
            place,
            key: "k".to_string(),
        },
        ParseError::InvalidValue {
            place,
            message: "x y".to_string(),
        },
    ]
}
