//! The file check: the whole of layer 1 for the bytes of one workflow file.

use pero_contracts::ContentHash;
use pero_contracts::api::{CheckFinding, CheckLayer};
use pero_contracts::workflow::Workflow;

use crate::error::ParseError;
use crate::fault::ValidationError;
use crate::read::parse_bytes;
use crate::validate::validate;

/// Layer 1 for the bytes of one workflow file: reads them, validates what was read and
/// returns the content hash with the result.
///
/// A file that does not read is not validated: it has the one fault of reading.
pub fn check_bytes(bytes: &[u8]) -> FileCheck {
    let result = match parse_bytes(bytes) {
        Err(error) => Err(FileError::Read(error)),
        Ok(workflow) => {
            let faults = validate(&workflow);
            if faults.is_empty() {
                Ok(workflow)
            } else {
                Err(FileError::Invalid(faults))
            }
        }
    };
    FileCheck {
        hash: ContentHash::of(bytes),
        result,
    }
}

/// What layer 1 says about the bytes of one workflow file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileCheck {
    /// `ContentHash::of` of the bytes that were checked.
    pub hash: ContentHash,
    /// The workflow, when the bytes read and the workflow has no fault.
    pub result: Result<Workflow, FileError>,
}

impl FileCheck {
    /// The findings of layer 1: none for `Ok`, and [`FileError::findings`] otherwise.
    pub fn findings(&self) -> Vec<CheckFinding> {
        match &self.result {
            Ok(_) => Vec::new(),
            Err(error) => error.findings(),
        }
    }
}

/// Why the bytes of a file are not a workflow that can run.
///
/// Neither variant has a source: the text of `Read` is the text of the fault of reading,
/// unchanged, and the faults of `Invalid` are in its field.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    /// The bytes do not read as a workflow: the one fault of reading.
    #[error("{0}")]
    Read(ParseError),
    /// The workflow that was read has faults: the list of [`validate`], never empty.
    #[error("{}", invalid_text(.0))]
    Invalid(Vec<ValidationError>),
}

impl From<ParseError> for FileError {
    fn from(error: ParseError) -> FileError {
        FileError::Read(error)
    }
}

impl FileError {
    /// One finding for `Read`, and one for every fault of `Invalid`, in their order.
    pub fn findings(&self) -> Vec<CheckFinding> {
        match self {
            FileError::Read(error) => vec![CheckFinding {
                layer: CheckLayer::File,
                step: None,
                message: error.to_string(),
            }],
            FileError::Invalid(faults) => faults.iter().map(ValidationError::finding).collect(),
        }
    }
}

/// The text of `FileError::Invalid`: the first fault and the number of faults.
fn invalid_text(faults: &[ValidationError]) -> String {
    match faults.first() {
        Some(first) => format!("fault 1 of {}: {first}", faults.len()),
        None => "an empty list of faults".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use pero_contracts::StepId;
    use pero_contracts::state::StepKey;

    use super::*;

    /// Case 162.
    #[test]
    fn an_empty_list_of_faults_has_a_text_and_no_finding() {
        let error = FileError::Invalid(Vec::new());
        assert_eq!(error.to_string(), "an empty list of faults");
        assert!(error.findings().is_empty());
        assert!(error.source().is_none());
    }

    #[test]
    fn a_file_error_has_the_text_of_its_first_fault_and_no_source() {
        let read = FileError::from(ParseError::Empty);
        assert_eq!(read, FileError::Read(ParseError::Empty));
        assert_eq!(read.to_string(), ParseError::Empty.to_string());
        assert!(read.source().is_none());
        assert_eq!(read.findings().len(), 1);

        let step = StepKey::Step(StepId::new("a").unwrap());
        let invalid = FileError::Invalid(vec![
            ValidationError::NoSteps,
            ValidationError::BlankRun { step: step.clone() },
        ]);
        assert_eq!(
            invalid.to_string(),
            "fault 1 of 2: the workflow has no steps"
        );
        assert!(invalid.source().is_none());
        let findings = invalid.findings();
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].step, None);
        assert_eq!(findings[1].step, Some(step));
        assert_eq!(
            findings[1].to_string(),
            "a: run has no command: it is empty or holds only white space"
        );
    }

    #[test]
    fn the_check_hashes_the_bytes_it_was_given_and_validates_only_what_reads() {
        let valid = b"format: 1\nname: w\nsteps:\n  - {id: a, run: echo, timeout: 1m}\n";
        let check = check_bytes(valid);
        assert_eq!(check.hash, ContentHash::of(valid));
        assert_eq!(check.result, Ok(parse_bytes(valid).unwrap()));
        assert!(check.findings().is_empty());

        let invalid = b"format: 1\nname: w\nsteps: []\n";
        let check = check_bytes(invalid);
        assert_eq!(check.hash, ContentHash::of(invalid));
        assert_eq!(
            check.result,
            Err(FileError::Invalid(vec![ValidationError::NoSteps]))
        );
        assert_eq!(check.findings().len(), 1);

        // A fault of reading and a fault that validation would find: only the first is seen.
        let unread = b"format: 1\nname: w\nsteps: []\ncolor: blue\n";
        let check = check_bytes(unread);
        assert_eq!(check.hash, ContentHash::of(unread));
        assert!(matches!(check.result, Err(FileError::Read(_))));
        assert_eq!(check.findings().len(), 1);
        assert_eq!(check.findings()[0].step, None);
    }
}
