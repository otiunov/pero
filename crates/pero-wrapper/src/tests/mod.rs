//! Unit tests of the wrapper.
//!
//! Process safety (specification of 120-wrapper-run, section 6). In every module but `real`
//! the product never holds the sender of the system: each path that could send gets a
//! recorder, and the only ids handed to such a path are 2147483647, the refusal ids, or the
//! id of a child that the test started and holds. The module `real` holds every test that
//! calls a public function which holds the sender of the system; its commands end at once
//! by themselves, and none sets a timeout or makes a stop request. No test sends a signal
//! itself.

mod adopted;
mod document;
mod listeners;
mod real;
mod sequence;
mod stopping;
mod support;
mod types;
