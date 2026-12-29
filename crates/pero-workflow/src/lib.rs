//! Workflow: YAML parsing and validation, which is layer 1 of the preflight check.
//!
//! This crate reads a workflow file: [`parse_bytes`] takes the bytes of a file and gives the
//! [`Workflow`](pero_contracts::workflow::Workflow) they hold, or one [`ParseError`], the first
//! fault in a fixed order. [`parse`] does the same for a text. Both are functions of their
//! argument alone: they read no file, no clock and no environment, and they print nothing.
//!
//! Reading answers one question: is this text a workflow value? Whether that value can run
//! (its steps, their order, the timeouts, the parameters) is validation, which takes the value
//! and never the text.
//!
//! A workflow file is UTF-8, has at most [`MAX_WORKFLOW_BYTES`] bytes and holds one YAML
//! document without anchors, aliases, merge keys and tags. A [`ParseError`] names its
//! [`Place`] as a line and a column, and its `Display` text is the whole finding: one bounded
//! sentence.

mod error;
mod read;

pub use error::{ParseError, Place};
pub use read::{MAX_WORKFLOW_BYTES, parse, parse_bytes};
