//! The commands that change a run: the option `--param` of `pero run`, and `pero rerun`,
//! `pero resume` and `pero cancel` (167-cli-run-changes).
//!
//! A run is named by its space, its workflow and its whole run id. No command waits for the
//! run, asks the caller anything or repeats a request. The daemon is the one judge of a
//! parameter: the command line only refuses what cannot be written into a request at all.

use std::collections::BTreeMap;
use std::io::Write;
use std::str::FromStr;

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{ArgMatches, Args, FromArgMatches};
use pero_contracts::api::{
    RunCancelRequest, RunRerunRequest, RunResumeRequest, WorkflowShowRequest,
};
use pero_contracts::workflow::{ParamName, ParamNameError, ParamType, ParamValue};
use pero_contracts::{RunId, SpaceName, StepId, WorkflowName};

use super::text::json_line;
use super::{CliError, OutputArgs, ask, emit};
use crate::client::Client;

/// The values of `--param`, by the name of the parameter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParamArgs {
    /// For each `--param NAME=VALUE` the text behind its first `=`, by the name in front of it.
    pub values: BTreeMap<ParamName, String>,
}

/// One `--param NAME=VALUE`, split at its first `=`. Nothing of it is trimmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Param {
    /// The text in front of the first `=`.
    pub(crate) name: ParamName,
    /// The text behind the first `=`, character for character.
    pub(crate) value: String,
}

/// Why an argument of `--param` is no parameter. `clap` writes the text behind the argument.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum ParamError {
    /// The argument has no `=`, so it holds no value.
    #[error("the parameter {argument:?} has no '=': a parameter is given as NAME=VALUE")]
    NoEquals {
        /// The whole argument.
        argument: String,
    },

    /// The text in front of the first `=` is no parameter name.
    #[error(transparent)]
    Name(#[from] ParamNameError),
}

impl FromStr for Param {
    type Err = ParamError;

    fn from_str(argument: &str) -> Result<Param, ParamError> {
        let Some((name, value)) = argument.split_once('=') else {
            return Err(ParamError::NoEquals {
                argument: argument.to_owned(),
            });
        };
        Ok(Param {
            name: ParamName::new(name)?,
            value: value.to_owned(),
        })
    }
}

// The option as `clap` sees it. `ParamArgs` hands the building of the option to this type and
// collects what it read. It has no doc comment of its own: only the line of the option is a
// help text.
#[derive(Debug, clap::Args)]
struct Occurrences {
    /// Give a parameter a value, once for each parameter. Not for a secret: the process list shows it.
    #[arg(long = "param", value_name = "NAME=VALUE")]
    params: Vec<Param>,
}

impl Occurrences {
    /// The occurrences by name. A name that stands twice is a wrong usage, also with equal
    /// values: the request has one place for a name.
    ///
    /// The error names the parameter and never a value. It carries no usage: the binary adds
    /// the usage of the command to an error without one.
    fn collect(self) -> Result<ParamArgs, clap::Error> {
        let mut values = BTreeMap::new();
        for param in self.params {
            if values.contains_key(&param.name) {
                let argument = format!("--param {}=<VALUE>", param.name);
                let mut error = clap::Error::new(ErrorKind::ArgumentConflict);
                error.insert(
                    ContextKind::InvalidArg,
                    ContextValue::String(argument.clone()),
                );
                error.insert(ContextKind::PriorArg, ContextValue::String(argument));
                return Err(error);
            }
            values.insert(param.name, param.value);
        }
        Ok(ParamArgs { values })
    }
}

impl Args for ParamArgs {
    fn augment_args(command: clap::Command) -> clap::Command {
        Occurrences::augment_args(command)
    }

    fn augment_args_for_update(command: clap::Command) -> clap::Command {
        Occurrences::augment_args_for_update(command)
    }
}

impl FromArgMatches for ParamArgs {
    fn from_arg_matches(matches: &ArgMatches) -> Result<ParamArgs, clap::Error> {
        Occurrences::from_arg_matches(matches)?.collect()
    }

    fn from_arg_matches_mut(matches: &mut ArgMatches) -> Result<ParamArgs, clap::Error> {
        Occurrences::from_arg_matches_mut(matches)?.collect()
    }

    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), clap::Error> {
        *self = ParamArgs::from_arg_matches(matches)?;
        Ok(())
    }

    fn update_from_arg_matches_mut(&mut self, matches: &mut ArgMatches) -> Result<(), clap::Error> {
        *self = ParamArgs::from_arg_matches_mut(matches)?;
        Ok(())
    }
}

/// The value that a start request carries for the text of one `--param`. `kind` is the type
/// that the workflow declares for the name, or `None` when it declares no such parameter.
///
/// It refuses nothing: a text that is no value of the type is sent as a text, and the daemon
/// judges it.
pub(crate) fn value_of(kind: Option<ParamType>, text: String) -> ParamValue {
    match kind {
        Some(ParamType::Bool) => match text.as_str() {
            "true" => ParamValue::Bool(true),
            "false" => ParamValue::Bool(false),
            _ => ParamValue::String(text),
        },
        Some(ParamType::Number) => match number_of(&text) {
            Some(number) => ParamValue::Number(number),
            None => ParamValue::String(text),
        },
        Some(ParamType::String | ParamType::Choice) | None => ParamValue::String(text),
    }
}

/// The number that the text is, when it is a JSON number from its first character to its
/// last. `serde_json` alone also takes white space around a number, so the two ends are
/// checked first.
fn number_of(text: &str) -> Option<serde_json::Number> {
    let first = text.chars().next()?;
    let last = text.chars().next_back()?;
    if !(first == '-' || first.is_ascii_digit()) || !last.is_ascii_digit() {
        return None;
    }
    serde_json::from_str(text).ok()
}

/// The parameters of a start request for the values of `--param`.
///
/// Without a value it asks nothing and returns no parameter. With one it asks `workflow_show`
/// for the definitions and gives each value the type that its definition names. Of the answer
/// it reads the definitions of the parameters and nothing else.
pub(super) async fn typed(
    client: &Client,
    space: &SpaceName,
    workflow: &WorkflowName,
    params: ParamArgs,
) -> Result<BTreeMap<ParamName, ParamValue>, CliError> {
    if params.values.is_empty() {
        return Ok(BTreeMap::new());
    }
    let request = WorkflowShowRequest {
        space: space.clone(),
        workflow: workflow.clone(),
    };
    let shown = ask(client, &request).await?;
    let definitions = &shown.definition.params;
    Ok(params
        .values
        .into_iter()
        .map(|(name, text)| {
            let kind = definitions.get(&name).map(|definition| definition.kind);
            (name, value_of(kind, text))
        })
        .collect())
}

/// The arguments of `pero rerun`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct RerunArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run id of the earlier run.
    pub run_id: RunId,
    /// The first step that runs again. The steps before it are not run: the new run reuses their results.
    #[arg(long, value_name = "STEP")]
    pub from: StepId,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero resume`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct ResumeArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run id of the run that needs attention.
    pub run_id: RunId,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero cancel`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct CancelArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run id of the run to stop.
    pub run_id: RunId,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The command `pero rerun`.
///
/// It calls `run_rerun` once and does not wait for the new run. For a person it writes the
/// run id of the answer, which is the id of the new run, and a line feed, and with `--json`
/// the answer.
pub async fn rerun(args: RerunArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError> {
    let request = RunRerunRequest {
        space: args.space,
        workflow: args.workflow,
        run_id: args.run_id,
        from_step: args.from,
    };
    let response = ask(client, &request).await?;
    let text = if args.output.json {
        json_line::<RunRerunRequest>(&response)?
    } else {
        format!("{}\n", response.run.run_id)
    };
    emit(out, &text)
}

/// The command `pero resume`.
///
/// It calls `run_resume` once. The daemon carries the request out later, so the text for a
/// person says that it was requested and names the run of the answer, with no status; with
/// `--json` it writes the answer.
pub async fn resume(
    args: ResumeArgs,
    client: &Client,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let request = RunResumeRequest {
        space: args.space,
        workflow: args.workflow,
        run_id: args.run_id,
    };
    let response = ask(client, &request).await?;
    let text = if args.output.json {
        json_line::<RunResumeRequest>(&response)?
    } else {
        format!("resume requested for the run {}\n", response.run.run_id)
    };
    emit(out, &text)
}

/// The command `pero cancel`.
///
/// It calls `run_cancel` once, and every success of the daemon is a success of the command,
/// also for a run that already has a cancel request. The text for a person says that the
/// cancel was requested and names the run of the answer, with no status; with `--json` it
/// writes the answer.
pub async fn cancel(
    args: CancelArgs,
    client: &Client,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let request = RunCancelRequest {
        space: args.space,
        workflow: args.workflow,
        run_id: args.run_id,
    };
    let response = ask(client, &request).await?;
    let text = if args.output.json {
        json_line::<RunCancelRequest>(&response)?
    } else {
        format!("cancel requested for the run {}\n", response.run.run_id)
    };
    emit(out, &text)
}
