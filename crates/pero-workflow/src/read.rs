//! The reader of a workflow file: five stages in a fixed order, and the first fault ends it.
//!
//! 1. Size: [`MAX_WORKFLOW_BYTES`].
//! 2. Encoding: UTF-8.
//! 3. YAML: one pass over the events of the parser that `serde-saphyr` is built on, over the
//!    whole file. It finds a fault of the syntax wherever it stands, and what format 1 does not
//!    have: anchors, aliases, tags, a second document. Nothing is expanded.
//! 4. Format: the field `format` of the root, noted during the same pass and judged after it,
//!    before any other field.
//! 5. Fields and values: `serde-saphyr` reads the text into the contract types, and its error
//!    is turned into a fault in the reader's own words.

use pero_contracts::workflow::{LaterField, LaterPlace, Workflow, later_field};
use serde_saphyr::granit_parser::{ErrorKind, Event, Marker, Parser, ScalarStyle, ScanError, Span};
use serde_saphyr::{DuplicateKeyPolicy, Error, MergeKeyPolicy, MessageFormatter};

use crate::error::{ParseError, Place, clipped, quoted};

/// The largest workflow file that is read, in bytes.
pub const MAX_WORKFLOW_BYTES: usize = 262_144;

const ROOT_IS_A_LIST: &str = "a workflow file is a mapping of fields, and this one is a list";
const ROOT_IS_A_SINGLE_VALUE: &str =
    "a workflow file is a mapping of fields, and this one is a single value";
const FORMAT_RULE: &str = "the format version must be a whole number such as 1";
const NULL_TEXT: &str = "a text is expected here, and the value is empty or null";
const A_MAPPING: &str = "a mapping is expected here";
const A_LIST: &str = "a list is expected here";
const A_SINGLE_VALUE: &str = "a single value is expected here, not a list or a mapping";
const A_BOOLEAN: &str = "true or false is expected here";
const A_WHOLE_NUMBER: &str = "a whole number is expected here";
const NOT_ZERO: &str = "a whole number from 1 is expected here, not 0";
const WITHOUT_QUOTES: &str = "written without quotes";
const NOT_VALID_HERE: &str = "not valid here: ";
/// For a fault of the parser or of the library that comes without any text. None is known.
const NO_DESCRIPTION: &str = "no description of the fault is known";
/// For a kind of event that a later version of the parser may add. None is known.
const UNKNOWN_ELEMENT: &str = "an element of YAML that this version of Pero does not read";

/// The names that the library has for the whole number types.
const WHOLE_NUMBER_TYPES: [&str; 12] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// The workflow that the bytes of a workflow file hold.
pub fn parse_bytes(bytes: &[u8]) -> Result<Workflow, ParseError> {
    if bytes.len() > MAX_WORKFLOW_BYTES {
        return Err(ParseError::TooLarge { bytes: bytes.len() });
    }
    let text = std::str::from_utf8(bytes).map_err(|error| ParseError::NotUtf8 {
        offset: error.valid_up_to(),
    })?;
    let root = scan(text)?;
    serde_saphyr::from_str_with_options::<Workflow>(text, reading_options())
        .map_err(|error| fault(&error, text, root))
}

/// The workflow that the text of a workflow file holds: `parse_bytes(text.as_bytes())`.
pub fn parse(text: &str) -> Result<Workflow, ParseError> {
    parse_bytes(text.as_bytes())
}

/// The options of stage 5: strict where the library lets a scalar change its kind silently.
fn reading_options() -> serde_saphyr::Options {
    let mut options = serde_saphyr::Options::default();
    options.with_snippet = false;
    options.duplicate_keys = DuplicateKeyPolicy::Error;
    options.merge_keys = MergeKeyPolicy::Error;
    options.strict_booleans = true;
    options.allow_numeric_underscores = false;
    options.leading_zero_numbers_as_strings = true;
    options
}

// ---------------------------------------------------------------------------------------------
// Stages 3 and 4
// ---------------------------------------------------------------------------------------------

/// What the pass has seen of the field `format` of the root.
enum Format {
    /// No key `format` yet.
    NotSeen,
    /// The key `format`; its value is the next node of the root.
    KeySeen,
    /// The value of the first key `format`.
    Value(Place, FormatValue),
}

/// The value of `format`, as far as stage 4 looks at it.
enum FormatValue {
    /// Nothing after the colon.
    Nothing,
    /// A list.
    List,
    /// A mapping.
    Mapping,
    /// A scalar in quotes or a block scalar.
    Quoted,
    /// A plain scalar, with its text.
    Plain(String),
}

/// The state of the pass over the events.
struct Scan {
    /// How many collections are open.
    depth: usize,
    /// Where the root mapping starts, once it has started.
    root: Option<Place>,
    /// How many documents have started.
    documents: usize,
    /// How many nodes stand directly in the root mapping so far: keys and values in turn.
    entries: usize,
    format: Format,
    /// A fault of the root that waits for one more event: an anchor on the root is reported
    /// after the event of the root, and comes first.
    pending: Option<ParseError>,
}

/// The kind of a node, as the pass needs it.
enum Node<'event> {
    Scalar(&'event str, ScalarStyle),
    List,
    Mapping,
}

/// Stages 3 and 4: reads the whole text as YAML and judges `format`. Gives the place of the
/// root mapping.
fn scan(text: &str) -> Result<Place, ParseError> {
    let mut options = serde_saphyr::granit_parser::Options::default();
    options.emit_anchor_events = true;
    options.emit_comments = false;

    let mut scan = Scan {
        depth: 0,
        root: None,
        documents: 0,
        entries: 0,
        format: Format::NotSeen,
        pending: None,
    };
    for item in Parser::new_from_str_with_options(text, options) {
        let (event, span) = match item {
            Ok(item) => item,
            Err(error) => return Err(scan.pending.unwrap_or_else(|| scan_fault(&error, text))),
        };
        scan.event(&event, &span)?;
    }
    if let Some(pending) = scan.pending {
        return Err(pending);
    }
    let Some(root) = scan.root else {
        return Err(ParseError::Empty);
    };
    judge_format(scan.format, root)?;
    Ok(root)
}

impl Scan {
    fn event(&mut self, event: &Event<'_>, span: &Span) -> Result<(), ParseError> {
        let start = place_of_marker(&span.start);
        if let Event::Anchor { .. } = event {
            return Err(ParseError::Anchor { place: start });
        }
        if let Some(pending) = self.pending.take() {
            return Err(pending);
        }
        match event {
            Event::StreamStart { .. } | Event::StreamEnd { .. } | Event::DocumentEnd { .. } => {
                Ok(())
            }
            Event::DocumentStart { .. } => {
                self.documents += 1;
                if self.documents > 1 {
                    Err(ParseError::SeveralDocuments { place: start })
                } else {
                    Ok(())
                }
            }
            Event::Alias { .. } | Event::UnresolvedAlias { .. } => {
                Err(ParseError::Alias { place: start })
            }
            Event::Scalar {
                value, style, tag, ..
            } => {
                refuse_tag(tag.as_deref(), span)?;
                self.node(Node::Scalar(value, *style), start);
                Ok(())
            }
            Event::SequenceStart { tag, .. } => {
                refuse_tag(tag.as_deref(), span)?;
                self.node(Node::List, start);
                self.depth += 1;
                Ok(())
            }
            Event::MappingStart { tag, .. } => {
                refuse_tag(tag.as_deref(), span)?;
                self.node(Node::Mapping, start);
                self.depth += 1;
                Ok(())
            }
            Event::SequenceEnd { .. } | Event::MappingEnd { .. } => {
                self.depth = self.depth.saturating_sub(1);
                if self.depth == 1 {
                    self.entries += 1;
                }
                Ok(())
            }
            // The events of the parser are `#[non_exhaustive]`. A kind that a later version
            // adds is refused, so that nothing passes this stage unseen.
            _ => Err(ParseError::Syntax {
                place: start,
                message: UNKNOWN_ELEMENT.to_string(),
            }),
        }
    }

    /// Notes a node: the root, or a key or a value of the root.
    fn node(&mut self, node: Node<'_>, place: Place) {
        match self.depth {
            0 => self.root_node(&node, place),
            1 => {
                let is_key = self.entries.is_multiple_of(2);
                if is_key {
                    if let (Format::NotSeen, Node::Scalar("format", _)) = (&self.format, &node) {
                        self.format = Format::KeySeen;
                    }
                } else if let Format::KeySeen = self.format {
                    self.format = Format::Value(place, format_value(&node));
                }
                if let Node::Scalar(..) = node {
                    self.entries += 1;
                }
            }
            _ => {}
        }
    }

    /// Notes the root of a document. Only a mapping is a workflow.
    fn root_node(&mut self, node: &Node<'_>, place: Place) {
        if self.root.is_some() || self.pending.is_some() {
            return;
        }
        let message = match node {
            Node::Mapping => {
                self.root = Some(place);
                return;
            }
            Node::Scalar(_, ScalarStyle::Plain { implicit: true, .. }) => {
                self.pending = Some(ParseError::Empty);
                return;
            }
            Node::Scalar(..) => ROOT_IS_A_SINGLE_VALUE,
            Node::List => ROOT_IS_A_LIST,
        };
        self.pending = Some(ParseError::InvalidValue {
            place,
            message: message.to_string(),
        });
    }
}

/// A tag on a node is a fault, at the `!` that starts it.
fn refuse_tag(
    tag: Option<&serde_saphyr::granit_parser::Tag>,
    span: &Span,
) -> Result<(), ParseError> {
    match tag {
        None => Ok(()),
        Some(tag) => Err(ParseError::Tag {
            place: place_of_marker(&span.tag_start().unwrap_or(span.start)),
            tag: tag.original(),
        }),
    }
}

fn format_value(node: &Node<'_>) -> FormatValue {
    match node {
        Node::List => FormatValue::List,
        Node::Mapping => FormatValue::Mapping,
        Node::Scalar(_, ScalarStyle::Plain { implicit: true, .. }) => FormatValue::Nothing,
        Node::Scalar(text, ScalarStyle::Plain { .. }) => FormatValue::Plain((*text).to_string()),
        Node::Scalar(..) => FormatValue::Quoted,
    }
}

/// Stage 4: the format version is a plain decimal number, and this build reads version 1.
fn judge_format(format: Format, root: Place) -> Result<(), ParseError> {
    let Format::Value(place, value) = format else {
        return Err(ParseError::MissingField {
            place: root,
            field: "format",
        });
    };
    let detail = match value {
        FormatValue::Nothing => "and this field has no value".to_string(),
        FormatValue::List => "and this is a list".to_string(),
        FormatValue::Mapping => "and this is a mapping".to_string(),
        FormatValue::Quoted => WITHOUT_QUOTES.to_string(),
        FormatValue::Plain(text) => match decimal(&text) {
            Some(1) => return Ok(()),
            Some(found) => return Err(ParseError::UnsupportedFormat { place, found }),
            None => format!("and this is {}", quoted(&text)),
        },
    };
    Err(ParseError::InvalidValue {
        place,
        message: format!("{FORMAT_RULE}, {detail}"),
    })
}

/// The number that a text is in decimal digits: `0`, or digits that do not start with `0`.
fn decimal(text: &str) -> Option<u32> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if digits && !leading_zero {
        text.parse().ok()
    } else {
        None
    }
}

/// The fault for an error of the parser.
fn scan_fault(error: &ScanError, text: &str) -> ParseError {
    let marker = error.marker();
    let place = place_of_marker(marker);
    match error.kind() {
        ErrorKind::UnknownAnchor => ParseError::Alias { place },
        ErrorKind::MissingAnchorOrAliasName => match character_at(text, marker) {
            Some('&') => ParseError::Anchor { place },
            Some('*') => ParseError::Alias { place },
            _ => syntax(place, &error.info()),
        },
        _ => syntax(place, &error.info()),
    }
}

/// The character of the text that a marker of the parser points at.
fn character_at(text: &str, marker: &Marker) -> Option<char> {
    match marker.byte_offset() {
        Some(offset) => text.get(offset..)?.chars().next(),
        None => text.chars().nth(marker.index()),
    }
}

fn syntax(place: Place, description: &str) -> ParseError {
    ParseError::Syntax {
        place,
        message: described(description),
    }
}

/// A text that is taken over, bounded, and never empty.
fn described(description: &str) -> String {
    let message = clipped(description);
    if message.trim().is_empty() {
        NO_DESCRIPTION.to_string()
    } else {
        message
    }
}

/// A marker of the parser counts lines from 1 and columns from 0, in characters.
fn place_of_marker(marker: &Marker) -> Place {
    Place {
        line: number(marker.line() as u64).max(1),
        column: number(marker.col() as u64).saturating_add(1),
    }
}

fn number(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

// ---------------------------------------------------------------------------------------------
// Stage 5
// ---------------------------------------------------------------------------------------------

/// The fault for an error of the library. `root` is the place of the root mapping, which a
/// fault has when the library names no place.
fn fault(error: &Error, text: &str, root: Place) -> ParseError {
    let location = error.location();
    let place = location.map_or(root, |location| Place {
        line: number(location.line()).max(1),
        column: number(location.column()).max(1),
    });
    // The value as the file has it: for a value in quotes the span holds the quotes.
    let written = location
        .and_then(|location| {
            let span = location.span();
            let start = usize::try_from(span.byte_offset()?).ok()?;
            let length = usize::try_from(span.byte_len()?).ok()?;
            text.get(start..start.checked_add(length)?)
        })
        .unwrap_or("");
    let in_quotes = written.starts_with('"') || written.starts_with('\'');
    let invalid = |message: String| ParseError::InvalidValue { place, message };
    let not_a = |kind: &str| {
        if in_quotes {
            invalid(format!("{kind}, {WITHOUT_QUOTES}"))
        } else {
            invalid(format!("{kind}, not {}", quoted(written)))
        }
    };

    match error.original_error() {
        Error::SerdeUnknownField {
            field, expected, ..
        } => match later_at_its_place(field, expected) {
            Some(later) => ParseError::LaterField {
                place,
                field: later.name,
                feature: later.feature,
            },
            None => ParseError::UnknownField {
                place,
                field: field.clone(),
                allowed: expected.clone(),
            },
        },
        Error::SerdeMissingField { field, .. } => ParseError::MissingField { place, field },
        Error::DuplicateMappingKey { key, .. } => ParseError::DuplicateKey {
            place,
            key: key.clone().unwrap_or_default(),
        },
        Error::MergeKeyNotAllowed { .. } => ParseError::MergeKey { place },
        // Stage 3 has read the whole file, so no file is known that reaches these four.
        Error::ExternalMessage { msg, .. } => syntax(place, msg),
        Error::MultipleDocuments { .. } => ParseError::SeveralDocuments { place },
        Error::UnknownAnchor { .. } => ParseError::Alias { place },
        Error::Message { msg, .. } => invalid(described(msg)),
        Error::NullIntoString { .. } => invalid(NULL_TEXT.to_string()),
        Error::Unexpected {
            expected: "mapping start",
            ..
        } => invalid(A_MAPPING.to_string()),
        Error::Unexpected {
            expected: "sequence start",
            ..
        } => invalid(A_LIST.to_string()),
        Error::Unexpected {
            expected: "string scalar",
            ..
        }
        | Error::ExternallyTaggedEnumExpectedScalarOrMapping { .. }
        | Error::UnexpectedValueForUnitEnumVariant { .. } => invalid(A_SINGLE_VALUE.to_string()),
        Error::InvalidBooleanStrict { .. } | Error::InvalidScalar { ty: "boolean", .. } => {
            not_a(A_BOOLEAN)
        }
        Error::InvalidScalar { ty, .. } if WHOLE_NUMBER_TYPES.contains(ty) => not_a(A_WHOLE_NUMBER),
        Error::NumericUnderscoresDisabled { .. } => not_a(A_WHOLE_NUMBER),
        Error::SerdeInvalidType { expected, .. } | Error::SerdeInvalidValue { expected, .. }
            if expected.starts_with("a nonzero ") =>
        {
            invalid(NOT_ZERO.to_string())
        }
        Error::SerdeInvalidType {
            unexpected,
            expected,
            ..
        }
        | Error::SerdeInvalidValue {
            unexpected,
            expected,
            ..
        } => {
            let unexpected = match unexpected.as_str() {
                "unit value" => "null",
                "sequence" => "a list",
                "map" => "a mapping",
                other => other,
            };
            invalid(described(&format!("expected {expected}, not {unexpected}")))
        }
        Error::SerdeUnknownVariant {
            variant, expected, ..
        } => invalid(format!(
            "{} is not one of {}",
            quoted(variant),
            expected.join(", ")
        )),
        Error::NonFiniteFloat { value, .. } => {
            let shown = if written.is_empty() { value } else { written };
            invalid(format!("the number {} is not finite", quoted(shown)))
        }
        // The errors of the library are `#[non_exhaustive]`, and most of its variants cannot
        // come from a workflow file. Such a fault keeps the text that the library has for users.
        other => {
            let description = serde_saphyr::UserMessageFormatter.format_message(other);
            invalid(format!("{NOT_VALID_HERE}{}", described(&description)))
        }
    }
}

/// The entry of the later-wave fields for a key, when the key stands in the mapping that the
/// entry names. The mapping is known by a field that only it has.
fn later_at_its_place(field: &str, expected: &[&'static str]) -> Option<&'static LaterField> {
    let later = later_field(field)?;
    let only_there = match later.place {
        LaterPlace::Workflow => "steps",
        LaterPlace::Schedule => "cron",
        LaterPlace::Step => "id",
        LaterPlace::Notify => "recovered",
    };
    expected.contains(&only_there).then_some(later)
}

#[cfg(test)]
mod tests {
    use pero_contracts::workflow::{LATER_FIELDS, OnOverlap};
    use serde_saphyr::{ExternalMessageSource, Location};

    use super::*;

    const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";

    /// `W(top, step)` of the specification, section 7.
    fn w(top: &str, step: &str) -> String {
        format!("format: 1\nname: w\n{top}steps:\n  - id: a\n    run: echo\n{step}")
    }

    fn at(line: u32, column: u32) -> Place {
        Place { line, column }
    }

    const ROOT: Place = Place { line: 2, column: 1 };
    const NOWHERE: Location = Location::UNKNOWN;

    /// The fault for an error of the library that names no place, in a file whose root
    /// mapping starts at `ROOT`.
    fn fault_of(error: &Error) -> ParseError {
        fault(error, "", ROOT)
    }

    fn invalid(message: &str) -> ParseError {
        ParseError::InvalidValue {
            place: ROOT,
            message: message.to_string(),
        }
    }

    /// Case 205: replaces the unit test of 020, case 67, which asserted the stub.
    #[test]
    fn a_file_reads_to_its_workflow_and_an_unknown_field_fails() {
        let workflow = parse(HELLO).unwrap();
        assert_eq!(workflow, serde_saphyr::from_str::<Workflow>(HELLO).unwrap());
        assert_eq!(workflow.name.as_str(), "hello");
        assert_eq!(parse_bytes(HELLO.as_bytes()).unwrap(), workflow);

        let error = parse(&w("color: blue\n", "")).unwrap_err();
        let ParseError::UnknownField {
            place,
            field,
            allowed,
        } = &error
        else {
            panic!("expected UnknownField, got {error:?}");
        };
        assert_eq!((*place, field.as_str()), (at(3, 1), "color"));
        assert_eq!(allowed.first(), Some(&"format"));
        assert!(allowed.contains(&"steps"));
        assert!(
            error
                .to_string()
                .starts_with("line 3, column 1: unknown field \"color\": the fields here are ")
        );
        assert!(std::error::Error::source(&error).is_none());
    }

    /// Case 154 (V5, assumption A8): the mapping form of a word reads as the word. It is a
    /// unit test and not a frozen one, so that the contract types can close the form later.
    #[test]
    fn the_mapping_form_of_a_word_reads_as_the_word() {
        for value in ["{skip: ~}", "{skip: }"] {
            let file = w(&format!("concurrency:\n  on_overlap: {value}\n"), "");
            let workflow = parse(&file).unwrap();
            let concurrency = workflow.concurrency.unwrap();
            assert_eq!(concurrency.on_overlap, Some(OnOverlap::Skip), "{value}");
        }
    }

    /// Case 199 (M2).
    #[test]
    fn a_fault_for_which_the_library_names_no_place_has_the_place_of_the_root() {
        let error = Error::NullIntoString { location: NOWHERE };
        assert_eq!(error.location(), None);
        assert_eq!(fault_of(&error), invalid(NULL_TEXT));
        assert_eq!(fault_of(&error).place(), Some(ROOT));

        // An error that has no location at all.
        assert_eq!(fault_of(&Error::InvalidUtf8Input).place(), Some(ROOT));
    }

    /// Case 200 (K4).
    #[test]
    fn a_duplicate_key_for_which_the_library_names_no_key_has_an_empty_key() {
        let error = Error::DuplicateMappingKey {
            key: None,
            location: NOWHERE,
        };
        assert_eq!(
            fault_of(&error),
            ParseError::DuplicateKey {
                place: ROOT,
                key: String::new()
            }
        );
        assert_eq!(
            fault_of(&error).to_string(),
            "line 2, column 1: the key \"\" is written twice"
        );
    }

    fn external_message(msg: &str) -> Error {
        let cause = ScanError::new(Marker::new(0, 1, 0), msg);
        Error::ExternalMessage {
            source: Box::new(ExternalMessageSource::Parser(cause)),
            msg: msg.to_string(),
            code: None,
            params: Vec::new(),
            location: NOWHERE,
        }
    }

    /// Case 201 (Y2, M3, M5).
    #[test]
    fn a_fault_of_the_syntax_that_only_stage_5_sees_is_one_line_without_a_full_stop() {
        let error = external_message("did not find the expected key\nwhile parsing a mapping.");
        assert_eq!(
            fault_of(&error),
            ParseError::Syntax {
                place: ROOT,
                message: "did not find the expected key\\nwhile parsing a mapping".to_string()
            }
        );
        assert_eq!(
            fault_of(&error).to_string(),
            "line 2, column 1: invalid YAML: did not find the expected key\\nwhile parsing a mapping"
        );

        // A message is never empty.
        for nothing in ["", "...", " "] {
            let ParseError::Syntax { message, .. } = fault_of(&external_message(nothing)) else {
                panic!("expected Syntax for {nothing:?}");
            };
            assert_eq!(message, NO_DESCRIPTION);
        }
    }

    /// Case 204: one error of each row of the table of the specification, section 10.
    #[test]
    fn every_error_of_the_library_has_its_fault() {
        let location = NOWHERE;
        let fields = |names: &[&'static str]| names.to_vec();

        // An unknown field, and a field of a later wave in and out of its place.
        let unknown = |field: &str, expected: &[&'static str]| {
            fault_of(&Error::SerdeUnknownField {
                field: field.to_string(),
                expected: fields(expected),
                location,
            })
        };
        assert_eq!(
            unknown("color", &["cron", "timezone"]),
            ParseError::UnknownField {
                place: ROOT,
                field: "color".to_string(),
                allowed: vec!["cron", "timezone"]
            }
        );
        let marks = |place: LaterPlace| match place {
            LaterPlace::Workflow => ["format", "steps"],
            LaterPlace::Schedule => ["cron", "enabled"],
            LaterPlace::Step => ["id", "run"],
            LaterPlace::Notify => ["mode", "recovered"],
        };
        for later in LATER_FIELDS {
            assert_eq!(
                unknown(later.name, &marks(later.place)),
                ParseError::LaterField {
                    place: ROOT,
                    field: later.name,
                    feature: later.feature
                }
            );
            // In a command, which has neither of the fields that name a place.
            assert_eq!(
                unknown(later.name, &["workdir", "run"]),
                ParseError::UnknownField {
                    place: ROOT,
                    field: later.name.to_string(),
                    allowed: vec!["workdir", "run"]
                }
            );
        }
        // The comparison of the name is exact.
        assert!(matches!(
            unknown("When", &["id", "run"]),
            ParseError::UnknownField { .. }
        ));

        assert_eq!(
            fault_of(&Error::SerdeMissingField {
                field: "run",
                location
            }),
            ParseError::MissingField {
                place: ROOT,
                field: "run"
            }
        );
        assert_eq!(
            fault_of(&Error::DuplicateMappingKey {
                key: Some("name".to_string()),
                location
            }),
            ParseError::DuplicateKey {
                place: ROOT,
                key: "name".to_string()
            }
        );
        assert_eq!(
            fault_of(&Error::MergeKeyNotAllowed { location }),
            ParseError::MergeKey { place: ROOT }
        );
        assert_eq!(
            fault_of(&external_message("unclosed quote")),
            ParseError::Syntax {
                place: ROOT,
                message: "unclosed quote".to_string()
            }
        );
        assert_eq!(
            fault_of(&Error::MultipleDocuments {
                hint: "use another function",
                location
            }),
            ParseError::SeveralDocuments { place: ROOT }
        );
        assert_eq!(
            fault_of(&Error::UnknownAnchor { location }),
            ParseError::Alias { place: ROOT }
        );
        assert_eq!(
            fault_of(&Error::Message {
                msg: "duration \"30\" is malformed.\n".to_string(),
                location
            }),
            invalid("duration \"30\" is malformed.\\n")
        );
        assert_eq!(
            fault_of(&Error::NullIntoString { location }),
            invalid(NULL_TEXT)
        );

        let unexpected =
            |expected: &'static str| fault_of(&Error::Unexpected { expected, location });
        assert_eq!(unexpected("mapping start"), invalid(A_MAPPING));
        assert_eq!(unexpected("sequence start"), invalid(A_LIST));
        assert_eq!(unexpected("string scalar"), invalid(A_SINGLE_VALUE));
        assert_eq!(
            fault_of(&Error::ExternallyTaggedEnumExpectedScalarOrMapping { location }),
            invalid(A_SINGLE_VALUE)
        );
        assert_eq!(
            fault_of(&Error::UnexpectedValueForUnitEnumVariant { location }),
            invalid(A_SINGLE_VALUE)
        );

        // Without a location there is no value as written.
        let not_a_boolean = invalid("true or false is expected here, not \"\"");
        assert_eq!(
            fault_of(&Error::InvalidBooleanStrict { location }),
            not_a_boolean
        );
        assert_eq!(
            fault_of(&Error::InvalidScalar {
                ty: "boolean",
                location
            }),
            not_a_boolean
        );
        let not_a_number = invalid("a whole number is expected here, not \"\"");
        for ty in WHOLE_NUMBER_TYPES {
            assert_eq!(
                fault_of(&Error::InvalidScalar { ty, location }),
                not_a_number
            );
        }
        assert_eq!(
            fault_of(&Error::NumericUnderscoresDisabled { location }),
            not_a_number
        );

        let serde = |unexpected: &str, expected: &str| {
            [
                fault_of(&Error::SerdeInvalidValue {
                    unexpected: unexpected.to_string(),
                    expected: expected.to_string(),
                    location,
                }),
                fault_of(&Error::SerdeInvalidType {
                    unexpected: unexpected.to_string(),
                    expected: expected.to_string(),
                    location,
                }),
            ]
        };
        for found in serde("integer `0`", "a nonzero u32") {
            assert_eq!(found, invalid(NOT_ZERO));
        }
        for (unexpected, shown) in [
            ("unit value", "null"),
            ("sequence", "a list"),
            ("map", "a mapping"),
            ("string \"x\"", "string \"x\""),
        ] {
            for found in serde(unexpected, "a parameter value") {
                assert_eq!(
                    found,
                    invalid(&format!("expected a parameter value, not {shown}"))
                );
            }
        }

        assert_eq!(
            fault_of(&Error::SerdeUnknownVariant {
                variant: "wait".to_string(),
                expected: vec!["skip", "queue"],
                location
            }),
            invalid("\"wait\" is not one of skip, queue")
        );
        assert_eq!(
            fault_of(&Error::NonFiniteFloat {
                value: ".inf".to_string(),
                location
            }),
            invalid("the number \".inf\" is not finite")
        );

        // Anything else keeps the text that the library has for users.
        for other in [
            Error::Eof { location },
            Error::InvalidUtf8Input,
            Error::InvalidScalar {
                ty: "floating point",
                location,
            },
            Error::Unexpected {
                expected: "something else",
                location,
            },
        ] {
            let ParseError::InvalidValue { place, message } = fault_of(&other) else {
                panic!("expected InvalidValue for {other:?}");
            };
            assert_eq!(place, ROOT);
            let rest = message.strip_prefix(NOT_VALID_HERE);
            assert!(rest.is_some_and(|rest| !rest.is_empty()), "{message:?}");
        }
    }

    /// The value as written comes from the place that the library names, with its quotes.
    #[test]
    fn a_fault_of_a_value_names_the_value_as_the_file_has_it() {
        let file = w("schedule:\n  cron: x\n  enabled: \"yes\"\n", "");
        assert_eq!(
            parse(&file).unwrap_err(),
            ParseError::InvalidValue {
                place: at(5, 12),
                message: "true or false is expected here, written without quotes".to_string()
            }
        );
        let file = w("concurrency:\n  max_runs: 1_0\n", "");
        assert_eq!(
            parse(&file).unwrap_err(),
            ParseError::InvalidValue {
                place: at(4, 13),
                message: "a whole number is expected here, not \"1_0\"".to_string()
            }
        );
    }

    /// O2: an anchor is reported at its `&`, also when it stands on a root that is not a
    /// mapping or that is not written at all.
    #[test]
    fn an_anchor_on_the_root_fails_as_an_anchor() {
        for file in [
            "&a hello\n",
            "&a [x]\n",
            "&a\n",
            "--- &a\n",
            "&a {format: 1}\n",
        ] {
            assert_eq!(
                parse(file).unwrap_err().to_string(),
                ParseError::Anchor {
                    place: at(1, file.find('&').map_or(0, |index| index as u32 + 1))
                }
                .to_string(),
                "{file:?}"
            );
        }
        // Without an anchor the root itself is the fault.
        assert_eq!(parse("--- hello\n").unwrap_err().place(), Some(at(1, 5)));
        assert_eq!(parse("---\n---\n").unwrap_err(), ParseError::Empty);
    }

    #[test]
    fn a_format_version_is_written_in_decimal_digits() {
        assert_eq!(decimal("0"), Some(0));
        assert_eq!(decimal("1"), Some(1));
        assert_eq!(decimal("10"), Some(10));
        assert_eq!(decimal("4294967295"), Some(u32::MAX));
        for text in [
            "",
            "01",
            "00",
            "+1",
            "-1",
            "1.0",
            "0x1",
            "1_0",
            " 1",
            "4294967296",
            "١",
        ] {
            assert_eq!(decimal(text), None, "{text:?}");
        }
    }

    /// F1: stage 4 judges the value of the first key `format` of the root, wherever it stands,
    /// and a `format` that is not a key of the root does not count.
    #[test]
    fn only_the_first_key_format_of_the_root_is_judged() {
        let judged = |file: &str| parse(file).unwrap_err();
        assert_eq!(
            judged("name: w\nsteps: [{id: format, run: format}]\nformat: 3\n"),
            ParseError::UnsupportedFormat {
                place: at(3, 9),
                found: 3
            }
        );
        assert_eq!(
            judged("name: format\ndescription: {format: 2}\nsteps: []\n"),
            ParseError::MissingField {
                place: at(1, 1),
                field: "format"
            }
        );
        assert_eq!(
            judged("[format, 2]: x\nname: w\nsteps: []\n"),
            ParseError::MissingField {
                place: at(1, 1),
                field: "format"
            }
        );
    }

    #[test]
    fn the_size_is_judged_first_and_the_encoding_second() {
        let large = vec![0xFF; MAX_WORKFLOW_BYTES + 1];
        assert_eq!(
            parse_bytes(&large).unwrap_err(),
            ParseError::TooLarge {
                bytes: MAX_WORKFLOW_BYTES + 1
            }
        );
        assert_eq!(
            parse_bytes(b"format: [\xff").unwrap_err(),
            ParseError::NotUtf8 { offset: 9 }
        );
    }
}
