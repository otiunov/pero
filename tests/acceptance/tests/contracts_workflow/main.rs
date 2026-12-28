//! Acceptance tests of task 011-contracts-workflow, written from
//! `tasks/011-contracts-workflow/spec.md` and `test-cases.md`.
//!
//! The number in a test name is the number of the test case it covers. A document is read
//! with the default options of `serde-saphyr`, as section 6 of the specification says, and
//! “passes the schema” means that `jsonschema` finds its JSON value valid against
//! `workflow_schema()`.

mod json_form;
mod later;
mod names;
mod no_panic;
mod params;
mod reading;
mod scalars;
mod schema;
mod settings;
mod skeleton;
mod support;
