//! Workflow: YAML parsing and validation, which is layer 1 of the preflight check.
//!
//! Task 020-skeleton added [`parse`] as a stub behind its final seam: it reads the text with
//! `serde-saphyr` and nothing more. Task 100 owns the growth of this crate: it replaces the
//! body of [`parse`] and the variants of [`ParseError`], and keeps the signature. A caller
//! outside the crate uses only `Display` and `source` of a [`ParseError`].

use pero_contracts::workflow::Workflow;

/// The workflow that the text of a workflow file holds.
pub fn parse(text: &str) -> Result<Workflow, ParseError> {
    serde_saphyr::from_str::<Workflow>(text).map_err(ParseError::Invalid)
}

/// Why a text is not a workflow.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    /// The text does not read as a workflow.
    #[error("the workflow file is not valid")]
    Invalid(#[source] serde_saphyr::Error),
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";
    const BAD: &str = "format: 1\nname: bad\ncolor: blue\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";

    /// Case 67 (P1).
    #[test]
    fn parse_returns_what_serde_saphyr_reads_and_wraps_its_error() {
        let expected = serde_saphyr::from_str::<Workflow>(HELLO).unwrap();
        assert_eq!(parse(HELLO).unwrap(), expected);
        assert_eq!(expected.name.as_str(), "hello");

        let expected = serde_saphyr::from_str::<Workflow>(BAD).unwrap_err();
        let error = parse(BAD).unwrap_err();
        assert!(matches!(error, ParseError::Invalid(_)));
        assert_eq!(error.to_string(), "the workflow file is not valid");
        let source = error.source().expect("the error has a source");
        assert_eq!(source.to_string(), expected.to_string());
    }
}
