//! What a command of a notice is told: the environment that the cases expect.
//!
//! The targets `engine_notice` and `engine_notice_real` both take this file in, so the two
//! defaults of the specification that the person may still change are written once, here:
//!
//! - **A2**, the name of the variable that carries the text: [`MESSAGE_VAR`].
//! - **A3**, that the variables of a run are absent and `PERO_WORKFLOW` is always set:
//!   [`notice_env`], which has no entry for a variable of a run, and
//!   [`assert_nothing_of_a_run`].
//!
//! No test writes the name of that variable or the list of those variables itself.

use std::collections::BTreeMap;

/// The name of the variable that carries the text of a notice (specification, XV1; A2).
pub const MESSAGE_VAR: &str = "PERO_MESSAGE";

/// `TEXT` of the test cases.
pub const TEXT: &str = "the workflow file pero/w.yaml is rejected";

/// The variables that only a command of a run gets (specification, XV3; A3).
const RUN_VARS: [&str; 9] = [
    "PERO_RUN_ID",
    "PERO_RUN_DIR",
    "PERO_RUN_STATUS",
    "PERO_FAILED_STEP",
    "PERO_OUTPUT_DIR",
    "PERO_INPUTS_DIR",
    "PERO_INTERVAL_START",
    "PERO_INTERVAL_END",
    "PERO_CONTEXT_FILE",
];

/// `ENV(W, M)` of the test cases with this `PATH`, written by hand: the environment of a
/// command of a notice for the space `demo`, the workflow text `workflow` (the empty text
/// when the notice names none) and the message `message`, without a variable of the space
/// and without a secret. Nothing else is in it.
pub fn notice_env(path: &str, workflow: &str, message: &str) -> BTreeMap<String, String> {
    [
        ("PATH", path),
        ("PERO_EVENT", "notify_failed"),
        (MESSAGE_VAR, message),
        ("PERO_SPACE", "demo"),
        ("PERO_WORKFLOW", workflow),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect()
}

/// Fails if these variables hold one of a run: one of the nine names of XV3, or a name that
/// begins with `PERO_PARAM_`.
pub fn assert_nothing_of_a_run(env: &BTreeMap<String, String>) {
    for name in RUN_VARS {
        assert!(
            !env.contains_key(name),
            "the command of a notice got the variable {name} of a run"
        );
    }
    for name in env.keys() {
        assert!(
            !name.starts_with("PERO_PARAM_"),
            "the command of a notice got the parameter variable {name}"
        );
    }
}
