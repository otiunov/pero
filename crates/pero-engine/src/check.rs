//! The result check itself: a result file against a JSON Schema.
//!
//! [`check_result`] reads two files, parses them, builds a validator and judges. It sets no
//! limit on its time or on its stack, so nothing that runs for an engine calls it: the
//! engine asks its checker (the module `checker` of the crate) and waits for the answer.
//!
//! This is the only module that names the schema library. A validator is built in one
//! place, with a retriever that gives no document, and it is asked in one place, whether
//! the result is valid. No error of this module holds a byte of either file: of an error of
//! the JSON parser it takes the category, the line and the column, and of an error of the
//! schema library the variant of its kind, and never a text of either.

use std::io::Read;

use jsonschema::error::ValidationErrorKind;
use pero_contracts::workflow::ResultCheck;
use pero_platform::WalkError;

use crate::environment::error_line;

/// The most bytes that a result check reads of the result file.
pub const MAX_RESULT_BYTES: u64 = 262_144;

/// The most bytes that a result check reads of the schema file.
pub const MAX_SCHEMA_BYTES: u64 = 65_536;

/// The most characters of a line that `check_detail` keeps.
pub const MAX_CHECK_DETAIL_CHARS: usize = 1_024;

/// What follows a line that was cut.
const CUT_MARK: &str = "...";

/// One of the two files of a result check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckField {
    /// `check.file`: the result.
    File,
    /// `check.schema`: the schema.
    Schema,
}

impl CheckField {
    /// `check.file` or `check.schema`.
    pub fn name(self) -> &'static str {
        match self {
            CheckField::File => "check.file",
            CheckField::Schema => "check.schema",
        }
    }

    /// `result` or `schema`.
    pub fn what(self) -> &'static str {
        match self {
            CheckField::File => "result",
            CheckField::Schema => "schema",
        }
    }

    /// `MAX_RESULT_BYTES` or `MAX_SCHEMA_BYTES`.
    pub fn limit(self) -> u64 {
        match self {
            CheckField::File => MAX_RESULT_BYTES,
            CheckField::Schema => MAX_SCHEMA_BYTES,
        }
    }
}

/// Why a text is no JSON document. `Display`: `a syntax error`, `the text ends too early`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonFault {
    /// The text is no JSON, or more than one document, or nested too deep.
    Syntax,
    /// The text ends inside a document, or holds none.
    Eof,
}

impl std::fmt::Display for JsonFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            JsonFault::Syntax => "a syntax error",
            JsonFault::Eof => "the text ends too early",
        })
    }
}

/// Why a result check failed. No member holds anything that was read from the result file
/// or from the schema file.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    /// A text of the check is empty.
    #[error("{} is empty", .field.name())]
    EmptyPath {
        /// Which of the two texts.
        field: CheckField,
    },
    /// A text of the check holds a control character.
    #[error("{} {text:?} holds a control character", .field.name())]
    ControlCharacter {
        /// Which of the two texts.
        field: CheckField,
        /// The text of the workflow.
        text: String,
    },
    /// A text of the check starts with `/`.
    #[error("{} {text:?} is an absolute path", .field.name())]
    AbsolutePath {
        /// Which of the two texts.
        field: CheckField,
        /// The text of the workflow.
        text: String,
    },
    /// A part of a text of the check is `..`.
    #[error("{} {text:?} holds the path component \"..\"", .field.name())]
    ParentComponent {
        /// Which of the two texts.
        field: CheckField,
        /// The text of the workflow.
        text: String,
    },
    /// A file could not be opened: nothing is there, it is no regular file, or the walk of
    /// its path was refused.
    #[error("cannot open the {} file", .field.what())]
    Open {
        /// Which of the two files.
        field: CheckField,
        /// The error of the walk, which names the path.
        #[source]
        source: Box<WalkError>,
    },
    /// A read of an open file failed.
    #[error("cannot read the {} file {path}", .field.what())]
    Read {
        /// Which of the two files.
        field: CheckField,
        /// The path that was opened.
        path: String,
        /// The error of the read.
        #[source]
        source: std::io::Error,
    },
    /// A file is larger than its bound.
    #[error("the {} file {path} is larger than {limit} bytes", .field.what())]
    TooLarge {
        /// Which of the two files.
        field: CheckField,
        /// The path that was opened.
        path: String,
        /// The bound of the file.
        limit: u64,
    },
    /// A file is not one JSON document.
    #[error("the {} file {path} is not JSON: {fault} at line {line}, column {column}", .field.what())]
    NotJson {
        /// Which of the two files.
        field: CheckField,
        /// The path that was opened.
        path: String,
        /// The kind of the fault.
        fault: JsonFault,
        /// The line of the fault, counted from 1.
        line: usize,
        /// The column of the fault.
        column: usize,
    },
    /// The schema file holds JSON that is no JSON Schema.
    #[error("the schema file {path} is not a JSON Schema")]
    NotSchema {
        /// The path that was opened.
        path: String,
    },
    /// The schema names something outside its own file, or a part that it lacks.
    #[error(
        "the schema file {path} refers to a document, a part or a meta-schema that it does not hold"
    )]
    SchemaReference {
        /// The path that was opened.
        path: String,
    },
    /// The result does not match the schema.
    #[error("the result file {file} does not match the schema file {schema}")]
    Mismatch {
        /// The path of the result file that was opened.
        file: String,
        /// The path of the schema file that was opened.
        schema: String,
    },
}

/// Why the retriever of a check gives no document: a schema is one file.
#[derive(Debug, thiserror::Error)]
#[error("a schema of a result check is one file, and no other document is read for it")]
struct NoOtherDocument;

/// The retriever of every validator of this crate: it answers every request with an error
/// and touches nothing, so no file and no connection is opened for a schema.
struct Refusing;

impl jsonschema::Retrieve for Refusing {
    fn retrieve(
        &self,
        _uri: &jsonschema::Uri<String>,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
        Err(Box::new(NoOtherDocument))
    }
}

/// Judges the result of a step: the file that `check.file` names under `output_dir` against
/// the JSON Schema that `check.schema` names under `workdir`.
///
/// It blocks: it reads two files, parses them, builds a validator and judges. It keeps
/// nothing. It sets no limit on its time or on its stack: for some schemas it does not
/// return, and for some it overflows the stack of its thread, which ends the process. So it
/// is called where both are bounded from outside, and never in the process of the daemon.
pub fn check_result(
    output_dir: &str,
    workdir: &str,
    check: &ResultCheck,
) -> Result<(), CheckError> {
    judge_text(CheckField::File, &check.file)?;
    judge_text(CheckField::Schema, &check.schema)?;

    let file = path_of(output_dir, &check.file);
    let result = document(CheckField::File, &file)?;
    let schema_path = path_of(workdir, &check.schema);
    let schema = document(CheckField::Schema, &schema_path)?;

    let built = jsonschema::options()
        .with_retriever(Refusing)
        .build(&schema);
    let validator = match built {
        Ok(validator) => validator,
        // The kind alone is read: a text of the library may quote the schema.
        Err(error) => {
            return Err(match error.kind() {
                ValidationErrorKind::Referencing(_) => {
                    CheckError::SchemaReference { path: schema_path }
                }
                _ => CheckError::NotSchema { path: schema_path },
            });
        }
    };
    if validator.is_valid(&result) {
        Ok(())
    } else {
        Err(CheckError::Mismatch {
            file,
            schema: schema_path,
        })
    }
}

/// The line of a failed check: `error_line(error)`, cut after its first
/// `MAX_CHECK_DETAIL_CHARS` characters, with `...` added when it was cut.
pub fn check_detail(error: &CheckError) -> String {
    cut(error_line(error))
}

/// A text itself when it has at most `MAX_CHECK_DETAIL_CHARS` characters, and otherwise its
/// first `MAX_CHECK_DETAIL_CHARS` characters followed by `...`.
pub(crate) fn cut(text: String) -> String {
    match text.char_indices().nth(MAX_CHECK_DETAIL_CHARS) {
        None => text,
        Some((end, _)) => {
            let mut kept = text;
            kept.truncate(end);
            kept.push_str(CUT_MARK);
            kept
        }
    }
}

/// The rules for a text of the check, in their order: the first that applies is the error.
fn judge_text(field: CheckField, text: &str) -> Result<(), CheckError> {
    if text.is_empty() {
        return Err(CheckError::EmptyPath { field });
    }
    if text.chars().any(char::is_control) {
        return Err(CheckError::ControlCharacter {
            field,
            text: text.to_owned(),
        });
    }
    if text.starts_with('/') {
        return Err(CheckError::AbsolutePath {
            field,
            text: text.to_owned(),
        });
    }
    if text.split('/').any(|part| part == "..") {
        return Err(CheckError::ParentComponent {
            field,
            text: text.to_owned(),
        });
    }
    Ok(())
}

/// The path of a file of the check: the folder when the text names nothing below it, and
/// otherwise the folder, a `/` unless the folder ends with one, and the parts of the text
/// between its `/` characters, without the empty parts and the parts that are `.`.
fn path_of(folder: &str, text: &str) -> String {
    let mut path = folder.to_owned();
    for part in text
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
    {
        if !path.ends_with('/') {
            path.push('/');
        }
        path.push_str(part);
    }
    path
}

/// Opens, bounds, reads and parses one of the two files.
fn document(field: CheckField, path: &str) -> Result<serde_json::Value, CheckError> {
    let too_large = || CheckError::TooLarge {
        field,
        path: path.to_owned(),
        limit: field.limit(),
    };
    let opened = pero_platform::open_walked(path).map_err(|source| CheckError::Open {
        field,
        source: Box::new(source),
    })?;
    if opened.size() > field.limit() {
        return Err(too_large());
    }
    // The size was that of one moment: the read itself stops one byte after the bound.
    let mut bytes = Vec::new();
    opened
        .into_file()
        .take(field.limit().saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|source| CheckError::Read {
            field,
            path: path.to_owned(),
            source,
        })?;
    if u64::try_from(bytes.len()).is_ok_and(|read| read > field.limit()) {
        return Err(too_large());
    }
    serde_json::from_slice(&bytes).map_err(|error| CheckError::NotJson {
        field,
        path: path.to_owned(),
        fault: match error.classify() {
            serde_json::error::Category::Eof => JsonFault::Eof,
            _ => JsonFault::Syntax,
        },
        line: error.line(),
        column: error.column(),
    })
}

#[cfg(test)]
mod tests;
