//! The unit tests of the engine: what the acceptance tests cannot reach from outside, and
//! the rules that the acceptance test author asked a unit test for (`notes.md` of the task).

mod broken;
mod cancel;
mod checks;
mod closing;
mod ends;
mod halted;
mod notice;
mod order;
mod rerun;
mod resume;
mod retries;
mod starting;
// The bench is also used by the unit tests that stand next to their code.
pub(crate) mod support;
mod texts;
