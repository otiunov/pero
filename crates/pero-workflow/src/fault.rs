//! The fault of a workflow that was read, its key and its message.

use std::fmt;

use pero_contracts::StepId;
use pero_contracts::api::{CheckFinding, CheckLayer};
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{ParamName, ParamType, ParamValue, SecretName, VarName};

use crate::cron::CronError;
use crate::error::quoted;
use crate::validate::{MAX_FAULTS, MAX_LIST_COMMANDS, MAX_STEPS};
use crate::zone::ZoneError;

/// The most step ids that the message of a cycle shows before it closes the cycle.
const CYCLE_IDS: usize = 3;

/// A text of a command that is handed to the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextField {
    /// `workdir` of a step or of a command of a list.
    Workdir,
    /// `run` of a step or of a command of a list.
    Run,
    /// `probe` of a step.
    Probe,
    /// `check.file` of a step.
    CheckFile,
    /// `check.schema` of a step.
    CheckSchema,
}

impl TextField {
    /// `workdir`, `run`, `probe`, `check.file` or `check.schema`.
    pub const fn as_str(self) -> &'static str {
        match self {
            TextField::Workdir => "workdir",
            TextField::Run => "run",
            TextField::Probe => "probe",
            TextField::CheckFile => "check.file",
            TextField::CheckSchema => "check.schema",
        }
    }
}

impl fmt::Display for TextField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One fault of a workflow.
///
/// The `Display` text is the whole finding, one sentence of at most 400 characters without a
/// control character. For a fault about one command it starts with the key of the command, a
/// colon and a blank; [`ValidationError::message`] is the text without that start. No variant
/// has a source. The fields hold the offending values in full; only the text is bounded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    /// `vars` names a variable more than once.
    #[error("vars names the variable {name} more than once")]
    DuplicateVar {
        /// The name that stands again.
        name: VarName,
    },
    /// A parameter of another type than `choice` has choices.
    #[error(
        "the parameter {param} has choices, and its type is {kind}: only a parameter of the type choice has choices"
    )]
    ChoicesNotAllowed {
        /// The parameter.
        param: ParamName,
        /// Its type.
        kind: ParamType,
    },
    /// A parameter of the type `choice` has no choices.
    #[error("the parameter {param} has the type choice and no choices")]
    NoChoices {
        /// The parameter.
        param: ParamName,
    },
    /// A choice holds a NUL character.
    #[error(
        "the parameter {param} lists the choice {}, which holds a NUL character (U+0000) and cannot be passed to a step",
        quoted(.choice)
    )]
    NulInChoice {
        /// The parameter.
        param: ParamName,
        /// The choice, in full.
        choice: String,
    },
    /// A choice stands more than once.
    #[error("the parameter {param} lists the choice {} more than once", quoted(.choice))]
    DuplicateChoice {
        /// The parameter.
        param: ParamName,
        /// The choice, in full.
        choice: String,
    },
    /// A default that is a text holds a NUL character.
    #[error(
        "the default of the parameter {param} is the text {}, which holds a NUL character (U+0000) and cannot be passed to a step",
        quoted(.default)
    )]
    NulInDefault {
        /// The parameter.
        param: ParamName,
        /// The default, in full.
        default: String,
    },
    /// A default is of another kind than the type of its parameter.
    #[error(
        "the default of the parameter {param} is {}, and its type is {expected}{}",
        shown(.default),
        hint(*.expected)
    )]
    DefaultWrongType {
        /// The parameter.
        param: ParamName,
        /// The type of the parameter.
        expected: ParamType,
        /// The default as it was read.
        default: ParamValue,
    },
    /// The default of a parameter of the type `choice` is not one of its choices.
    #[error(
        "the default of the parameter {param} is the text {}, which is not one of its choices",
        quoted(.default)
    )]
    DefaultNotAChoice {
        /// The parameter.
        param: ParamName,
        /// The default, in full.
        default: String,
    },
    /// `schedule.cron` is no cron expression of the dialect.
    #[error("schedule.cron is not valid: {error}")]
    InvalidCron {
        /// Why it is none. The text above holds the whole text of this cause, so it is a
        /// field and no source.
        error: CronError,
    },
    /// `schedule.timezone` names no time zone.
    #[error("schedule.timezone is not valid: {error}")]
    InvalidTimeZone {
        /// Why it names none. A field and no source, as in `InvalidCron`.
        error: ZoneError,
    },
    /// `defaults.timeout` is `0s`.
    #[error("defaults.timeout is 0s, and a timeout is at least 1s")]
    ZeroDefaultTimeout,
    /// `steps` is empty.
    #[error("the workflow has no steps")]
    NoSteps,
    /// The workflow has more than [`MAX_STEPS`] steps.
    #[error("the workflow has {count} steps, and a workflow has at most {MAX_STEPS}")]
    TooManySteps {
        /// The number of steps.
        count: usize,
    },
    /// More than one step has this id.
    #[error("the step id {id} is used by {count} steps, and a step id is unique in a workflow")]
    DuplicateStepId {
        /// The id.
        id: StepId,
        /// The number of steps that have it.
        count: usize,
    },
    /// Steps need each other in a cycle.
    #[error(
        "the steps need each other in a cycle of {} steps: {} (each needs the next)",
        .steps.len(),
        chain(.steps)
    )]
    Cycle {
        /// The steps of the cycle: each needs the next and the last needs the first. The
        /// first is the step of the cycle that stands first in the file.
        steps: Vec<StepId>,
    },
    /// A list of hook or notification commands has more than [`MAX_LIST_COMMANDS`] commands.
    #[error(
        "{} has {count} commands, and a list of commands has at most {MAX_LIST_COMMANDS}",
        list_path(*.list)
    )]
    TooManyCommands {
        /// The list.
        list: CommandList,
        /// The number of its commands.
        count: usize,
    },
    /// The workflow has more than [`MAX_FAULTS`] faults, and the list was cut.
    #[error("more than {MAX_FAULTS} faults were found, and only the first {MAX_FAULTS} are listed")]
    TooManyFaults,
    /// `needs` of a step names the step itself.
    #[error("{step}: needs names the step itself")]
    SelfNeed {
        /// The step.
        step: StepId,
    },
    /// `needs` of a step names an id that no step has.
    #[error("{step}: needs names {need}, and the workflow has no step with that id")]
    UnknownNeed {
        /// The step that has the list.
        step: StepId,
        /// The entry.
        need: StepId,
    },
    /// `needs` of a step names an id more than once.
    #[error("{step}: needs names the step {need} more than once")]
    DuplicateNeed {
        /// The step that has the list.
        step: StepId,
        /// The entry.
        need: StepId,
    },
    /// A text of a command holds a NUL character.
    #[error(
        "{step}: {field} holds a NUL character (U+0000), which cannot be passed to the operating system"
    )]
    NulCharacter {
        /// The command.
        step: StepKey,
        /// The text.
        field: TextField,
    },
    /// `run` of a command is empty or holds only white space.
    #[error("{step}: run has no command: it is empty or holds only white space")]
    BlankRun {
        /// The command.
        step: StepKey,
    },
    /// A command sets no timeout, and the workflow sets no `defaults.timeout`.
    #[error(
        "{step}: no timeout is set: set timeout here, or defaults.timeout for the whole workflow"
    )]
    MissingTimeout {
        /// The command.
        step: StepKey,
    },
    /// The timeout of a command is `0s`.
    #[error("{step}: timeout is 0s, and a timeout is at least 1s")]
    ZeroTimeout {
        /// The command.
        step: StepKey,
    },
    /// `secrets` of a command names a secret more than once.
    #[error("{step}: secrets names the secret {name} more than once")]
    DuplicateSecret {
        /// The command.
        step: StepKey,
        /// The name that stands again.
        name: SecretName,
    },
    /// `probe` of a step is empty or holds only white space.
    #[error("{step}: probe has no command: it is empty or holds only white space")]
    BlankProbe {
        /// The step.
        step: StepId,
    },
}

impl ValidationError {
    /// The command that the fault is about: the key of the step for a fault that holds a step
    /// id, the key itself for a fault that holds one, and `None` for a fault about no single
    /// command.
    pub fn step(&self) -> Option<StepKey> {
        match self {
            ValidationError::SelfNeed { step }
            | ValidationError::UnknownNeed { step, .. }
            | ValidationError::DuplicateNeed { step, .. }
            | ValidationError::BlankProbe { step } => Some(StepKey::Step(step.clone())),
            ValidationError::NulCharacter { step, .. }
            | ValidationError::BlankRun { step }
            | ValidationError::MissingTimeout { step }
            | ValidationError::ZeroTimeout { step }
            | ValidationError::DuplicateSecret { step, .. } => Some(step.clone()),
            ValidationError::DuplicateVar { .. }
            | ValidationError::ChoicesNotAllowed { .. }
            | ValidationError::NoChoices { .. }
            | ValidationError::NulInChoice { .. }
            | ValidationError::DuplicateChoice { .. }
            | ValidationError::NulInDefault { .. }
            | ValidationError::DefaultWrongType { .. }
            | ValidationError::DefaultNotAChoice { .. }
            | ValidationError::InvalidCron { .. }
            | ValidationError::InvalidTimeZone { .. }
            | ValidationError::ZeroDefaultTimeout
            | ValidationError::NoSteps
            | ValidationError::TooManySteps { .. }
            | ValidationError::DuplicateStepId { .. }
            | ValidationError::Cycle { .. }
            | ValidationError::TooManyCommands { .. }
            | ValidationError::TooManyFaults => None,
        }
    }

    /// The message of the fault, without the key of the command.
    ///
    /// The `Display` text is the one place that writes the key and the message; this takes
    /// the key off its start.
    pub fn message(&self) -> String {
        let text = self.to_string();
        match self.step() {
            Some(key) => match text.strip_prefix(&format!("{key}: ")) {
                Some(message) => message.to_owned(),
                None => text,
            },
            None => text,
        }
    }

    /// The fault as a finding of layer 1 of the preflight check.
    pub fn finding(&self) -> CheckFinding {
        CheckFinding {
            layer: CheckLayer::File,
            step: self.step(),
            message: self.message(),
        }
    }
}

/// V of the messages: a default with the word for its kind.
fn shown(default: &ParamValue) -> String {
    match default {
        ParamValue::String(text) => format!("the text {}", quoted(text)),
        ParamValue::Number(number) => format!("the number {number}"),
        ParamValue::Bool(flag) => format!("the boolean {flag}"),
    }
}

/// H of the messages: how to write a default of the expected type.
fn hint(expected: ParamType) -> &'static str {
    match expected {
        ParamType::String | ParamType::Choice => ": put the value in quotes to make it a text",
        ParamType::Bool => ": a boolean is written true or false, without quotes",
        ParamType::Number => "",
    }
}

/// C of the messages: at most the first three ids of a cycle, `...` when there are more, and
/// the first id again. Empty for an empty list.
fn chain(steps: &[StepId]) -> String {
    let Some(first) = steps.first() else {
        return String::new();
    };
    let mut text = String::new();
    for id in steps.iter().take(CYCLE_IDS) {
        text.push_str(id.as_str());
        text.push_str(" -> ");
    }
    if steps.len() > CYCLE_IDS {
        text.push_str("... -> ");
    }
    text.push_str(first.as_str());
    text
}

/// L of the messages: the path of a list in the file.
fn list_path(list: CommandList) -> &'static str {
    match list {
        CommandList::OnSuccess => "on_success",
        CommandList::OnFailure => "on_failure",
        CommandList::Always => "always",
        CommandList::NotifyFailed => "notify.failed",
        CommandList::NotifyRecovered => "notify.recovered",
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    fn id(text: &str) -> StepId {
        StepId::new(text).unwrap()
    }

    fn param(text: &str) -> ParamName {
        ParamName::new(text).unwrap()
    }

    /// The message rules M2 to M6 on one fault.
    fn check(fault: &ValidationError) {
        let text = fault.to_string();
        assert!(text.chars().count() <= 400, "{text}");
        assert!(
            !text
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')),
            "{text:?}"
        );
        assert!(
            text.chars()
                .next()
                .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
            "{text:?}"
        );
        assert!(!text.ends_with('.'), "{text:?}");
        match fault.step() {
            None => assert_eq!(fault.message(), text),
            Some(key) => assert_eq!(text, format!("{key}: {}", fault.message())),
        }
        let finding = fault.finding();
        assert_eq!(finding.layer, CheckLayer::File);
        assert_eq!(finding.step, fault.step());
        assert_eq!(finding.to_string(), text);
        assert!(fault.source().is_none());
    }

    /// Case 151.
    #[test]
    fn a_text_is_bounded_for_a_value_that_no_file_holds() {
        let fault = ValidationError::NulInDefault {
            param: param(&"p".repeat(64)),
            default: "\"".repeat(10_000),
        };
        check(&fault);
        assert_eq!(fault.to_string().chars().count(), 244);

        let empty = ValidationError::Cycle { steps: Vec::new() };
        assert_eq!(
            empty.to_string(),
            "the steps need each other in a cycle of 0 steps:  (each needs the next)"
        );
        check(&empty);
    }

    #[test]
    fn a_cycle_shows_three_ids_and_closes_with_the_first() {
        let text = |ids: &[&str]| {
            let fault = ValidationError::Cycle {
                steps: ids.iter().map(|text| id(text)).collect(),
            };
            check(&fault);
            fault.message()
        };
        assert_eq!(
            text(&["a"]),
            "the steps need each other in a cycle of 1 steps: a -> a (each needs the next)"
        );
        assert_eq!(
            text(&["a", "c", "b"]),
            "the steps need each other in a cycle of 3 steps: a -> c -> b -> a (each needs the next)"
        );
        assert_eq!(
            text(&["a", "b", "c", "d", "e", "f"]),
            "the steps need each other in a cycle of 6 steps: a -> b -> c -> ... -> a (each needs the next)"
        );
    }

    #[test]
    fn the_message_of_a_keyed_fault_is_its_text_without_the_key() {
        let entry = StepKey::Entry {
            list: CommandList::NotifyFailed,
            index: u32::MAX,
        };
        let fault = ValidationError::NulCharacter {
            step: entry.clone(),
            field: TextField::CheckSchema,
        };
        check(&fault);
        assert_eq!(fault.step(), Some(entry));
        assert_eq!(
            fault.to_string(),
            "notify_failed.4294967295: check.schema holds a NUL character (U+0000), which cannot be passed to the operating system"
        );
        assert_eq!(
            fault.message(),
            "check.schema holds a NUL character (U+0000), which cannot be passed to the operating system"
        );

        // A step whose id is the start of the message keeps its message whole.
        let fault = ValidationError::SelfNeed { step: id("needs") };
        check(&fault);
        assert_eq!(fault.to_string(), "needs: needs names the step itself");
        assert_eq!(fault.message(), "needs names the step itself");
    }

    #[test]
    fn the_list_of_too_many_commands_is_written_as_its_path_in_the_file() {
        let fault = ValidationError::TooManyCommands {
            list: CommandList::NotifyRecovered,
            count: usize::MAX,
        };
        check(&fault);
        assert_eq!(fault.step(), None);
        assert_eq!(
            fault.to_string(),
            format!(
                "notify.recovered has {} commands, and a list of commands has at most 100",
                usize::MAX
            )
        );
    }

    #[test]
    fn a_default_of_the_wrong_type_is_shown_with_its_kind_and_a_hint() {
        let fault = |expected, default| {
            let fault = ValidationError::DefaultWrongType {
                param: param("p"),
                expected,
                default,
            };
            check(&fault);
            fault.to_string()
        };
        assert_eq!(
            fault(ParamType::Bool, ParamValue::String("a\0\n".to_owned())),
            "the default of the parameter p is the text \"a\\0\\n\", and its type is bool: a boolean is written true or false, without quotes"
        );
        assert_eq!(
            fault(ParamType::Number, ParamValue::Bool(false)),
            "the default of the parameter p is the boolean false, and its type is number"
        );
        assert_eq!(
            fault(ParamType::Choice, ParamValue::Bool(true)),
            "the default of the parameter p is the boolean true, and its type is choice: put the value in quotes to make it a text"
        );
    }

    #[test]
    fn a_text_field_is_written_as_its_name() {
        for (field, name) in [
            (TextField::Workdir, "workdir"),
            (TextField::Run, "run"),
            (TextField::Probe, "probe"),
            (TextField::CheckFile, "check.file"),
            (TextField::CheckSchema, "check.schema"),
        ] {
            assert_eq!(field.as_str(), name);
            assert_eq!(field.to_string(), name);
        }
    }
}
