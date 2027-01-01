//! The environment of a command, built from nothing, and the one-line form of an error.
//!
//! Nothing here reads a variable of the process: every value is an argument.

use std::collections::BTreeMap;

use pero_contracts::StepId;
use pero_contracts::state::{CommandList, RunContext, RunStatus};
use pero_state::{RunFiles, StepFiles};

/// What a control character becomes in a text that must be one line.
const REPLACEMENT: char = '\u{FFFD}';

/// The part of the environment of a command that needs no run: `PATH`, and `PERO_VAR_<KEY>`
/// for every entry of `vars`.
pub fn base_environment(path: &str, vars: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("PATH".to_owned(), path.to_owned());
    for (key, value) in vars {
        env.insert(format!("PERO_VAR_{key}"), value.clone());
    }
    env
}

/// The environment of a command of a run, without its secrets: `base_environment` with the
/// variables of the context, and the variables of the run.
///
/// These are `PERO_RUN_ID`, `PERO_OUTPUT_DIR`, `PERO_INPUTS_DIR` (the folder that holds one
/// folder per step, so the output of the step `x` is `$PERO_INPUTS_DIR/x/output`),
/// `PERO_INTERVAL_START`, `PERO_INTERVAL_END`, `PERO_CONTEXT_FILE`, and `PERO_PARAM_<NAME>`
/// for every parameter of the context, with the name in ASCII upper case and the value as
/// `param_text` writes it. `PATH` is `path`, also when it is the empty text.
pub fn step_environment(
    path: &str,
    context: &RunContext,
    run: &RunFiles,
    step: &StepFiles,
) -> BTreeMap<String, String> {
    let mut env = base_environment(path, &context.vars);
    env.insert("PERO_RUN_ID".to_owned(), context.run_id.to_string());
    env.insert("PERO_OUTPUT_DIR".to_owned(), step.output_dir.clone());
    env.insert("PERO_INPUTS_DIR".to_owned(), run.steps_dir.clone());
    env.insert(
        "PERO_INTERVAL_START".to_owned(),
        context.interval.start().to_string(),
    );
    env.insert(
        "PERO_INTERVAL_END".to_owned(),
        context.interval.end().to_string(),
    );
    env.insert("PERO_CONTEXT_FILE".to_owned(), run.context_file.clone());
    for (name, value) in &context.params {
        env.insert(
            format!("PERO_PARAM_{}", name.to_ascii_uppercase()),
            param_text(value),
        );
    }
    env
}

/// The environment of a command of a hook or of a notification, without its secrets:
/// `step_environment` for the folder of the command itself, and six variables more.
///
/// These are `PERO_SPACE`, `PERO_WORKFLOW`, `PERO_RUN_DIR` (the folder of the run),
/// `PERO_EVENT` (the list of the command: `on_success`, `on_failure`, `always`,
/// `notify_failed` or `notify_recovered`), `PERO_RUN_STATUS` (what the run is told to be
/// while its close runs) and `PERO_FAILED_STEP`, which is the empty text for `None`.
pub fn close_environment(
    path: &str,
    context: &RunContext,
    run: &RunFiles,
    entry: &StepFiles,
    list: CommandList,
    status: RunStatus,
    failed_step: Option<&StepId>,
) -> BTreeMap<String, String> {
    let mut env = step_environment(path, context, run, entry);
    env.insert("PERO_SPACE".to_owned(), context.space.to_string());
    env.insert("PERO_WORKFLOW".to_owned(), context.workflow.to_string());
    env.insert("PERO_RUN_DIR".to_owned(), run.dir.clone());
    env.insert("PERO_EVENT".to_owned(), list.to_string());
    env.insert("PERO_RUN_STATUS".to_owned(), status.to_string());
    env.insert(
        "PERO_FAILED_STEP".to_owned(),
        failed_step.map_or_else(String::new, |step| step.as_str().to_owned()),
    );
    env
}

/// The text of a parameter value in `PERO_PARAM_<NAME>`: a JSON string as it is, without
/// quotes; every other value as its compact JSON text.
pub fn param_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Whether a secret of this name would take the place of a variable that Pero sets:
/// the name is `PATH` or starts with `PERO_`.
pub fn is_reserved(name: &str) -> bool {
    name == "PATH" || name.starts_with("PERO_")
}

/// An error and its causes in one line: the `Display` texts from the outermost to the
/// innermost, joined with `": "`, with every character for which `char::is_control` holds
/// replaced by U+FFFD.
pub fn error_line(error: &(dyn std::error::Error + 'static)) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    one_line(&text)
}

/// `text` with every control character replaced by U+FFFD.
pub(crate) fn one_line(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                REPLACEMENT
            } else {
                character
            }
        })
        .collect()
}
