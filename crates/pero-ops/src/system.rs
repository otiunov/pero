//! The built-in system space: the embedded cleanup workflow, what the daemon gives the
//! space, and the one call that writes the definition.
//!
//! Nothing here reads a file, a clock or the environment, and nothing logs: the functions
//! return what they found, and the daemon logs it.

#[cfg(test)]
mod tests;

use pero_config::Config;
use pero_contracts::api::{CheckLayer, CheckReport};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor};
use pero_contracts::workflow::{Hook, VarName};
use pero_contracts::{ContentHash, SpaceName, Timestamp, WorkflowName};
use pero_state::{ChangeWorkflowError, NewVersion, ReadWorkflowError, WorkflowStore};

use crate::prune::step_vars;

/// The text of the built-in cleanup workflow.
pub const PRUNE_WORKFLOW_YAML: &str = include_str!("system/prune.yaml");

/// The name of the built-in cleanup workflow in the system space.
pub const PRUNE_WORKFLOW_NAME: &str = "prune";

/// The key of the variable of the system space that holds the path of the executable of
/// the daemon. A step sees it as `PERO_VAR_PERO_EXE`.
pub const PERO_EXE_VAR: &str = "PERO_EXE";

/// The keys of the main file that begin with this text belong to the daemon in the system
/// space: the cleanup reads every variable with this prefix, and refuses one it does not
/// know. With `STEP_VAR_PREFIX` in front it is the prefix that the settings of the cleanup
/// reserve in the environment of a step.
const DAEMON_KEY_PREFIX: &str = "PRUNE_";

/// The variables that the daemon gives the system space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemVars {
    /// The key of each variable, without `PERO_VAR_`, and its value: first `PERO_EXE_VAR`
    /// with the path of the executable, then the pairs of `step_vars(config)` in their
    /// order, then the `[vars]` of the main file that the system space takes, in the
    /// order of their keys. Every key comes once.
    pub pairs: Vec<(String, String)>,
    /// The keys of the `[vars]` of the main file that the system space does not take, in
    /// their order: `PERO_EXE_VAR`, and every key that begins with `PRUNE_`.
    pub reserved: Vec<VarName>,
}

/// Why a text is not taken as the path of the executable of the daemon.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SystemVarsError {
    /// The text is empty.
    #[error("the path of the executable is empty")]
    Empty,
    /// The text holds a control character.
    #[error("the path of the executable {value:?} holds a control character")]
    ControlCharacter {
        /// The text that was given.
        value: String,
    },
    /// The text does not start with `/`.
    #[error("the path of the executable {value:?} is not absolute")]
    NotAbsolute {
        /// The text that was given.
        value: String,
    },
}

/// The variables of the system space for this configuration and this path of the
/// executable of the daemon.
///
/// The path is looked at as a text only: nothing is asked of the file system.
pub fn system_vars(config: &Config, executable: &str) -> Result<SystemVars, SystemVarsError> {
    if executable.is_empty() {
        return Err(SystemVarsError::Empty);
    }
    if executable.chars().any(char::is_control) {
        return Err(SystemVarsError::ControlCharacter {
            value: executable.to_owned(),
        });
    }
    if !executable.starts_with('/') {
        return Err(SystemVarsError::NotAbsolute {
            value: executable.to_owned(),
        });
    }
    let mut pairs = vec![(PERO_EXE_VAR.to_owned(), executable.to_owned())];
    pairs.extend(
        step_vars(config)
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value)),
    );
    let mut reserved = Vec::new();
    for (key, value) in config.vars() {
        if key.as_str() == PERO_EXE_VAR || key.as_str().starts_with(DAEMON_KEY_PREFIX) {
            reserved.push(key.clone());
        } else {
            pairs.push((key.as_str().to_owned(), value.clone()));
        }
    }
    Ok(SystemVars { pairs, reserved })
}

/// The default notification commands that the daemon gives the system space for one
/// event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemNotify {
    /// The commands that the system space takes: those that name no secret, in their
    /// order.
    pub commands: Vec<Hook>,
    /// The places, counted from 0, of the commands that it does not take: each names a
    /// secret.
    pub with_secrets: Vec<usize>,
}

/// Which commands of one default notification list of the daemon the system space takes.
///
/// The system space has no secrets, so a command that names one could never be started
/// there.
pub fn system_notify(commands: &[Hook]) -> SystemNotify {
    let mut taken = Vec::new();
    let mut with_secrets = Vec::new();
    for (place, command) in commands.iter().enumerate() {
        if command.secrets.is_empty() {
            taken.push(command.clone());
        } else {
            with_secrets.push(place);
        }
    }
    SystemNotify {
        commands: taken,
        with_secrets,
    }
}

/// What `ensure_built_in` did or found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ensured {
    /// The workflow was missing, the check passed, and the text is now its accepted
    /// version.
    Created {
        /// The record that the store wrote.
        accepted: AcceptedWorkflow,
        /// `Acceptance::damaged` of the store: the path of a damaged tombstone that the
        /// version count was taken around, and `None` otherwise.
        damaged: Option<String>,
    },
    /// A version is there. Nothing was written, and the check was not called.
    Kept {
        /// The record that is there.
        accepted: AcceptedWorkflow,
        /// What that version is.
        what: Kept,
    },
}

/// What the version that was kept is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// Its text is the text of the call: the hashes are equal.
    Current,
    /// Another text, accepted through `built_in`: the definition of another binary.
    EarlierBuiltIn,
    /// Another text, accepted any other way: somebody changed the workflow.
    Changed,
}

/// Why the text is not the accepted version and no usable version was found.
#[derive(Debug, thiserror::Error)]
pub enum EnsureError {
    /// What is there cannot be read. Nothing was written, and the check was not called.
    #[error(
        "the workflow {workflow} of the space {space} cannot be read, and the built-in definition was not written over it"
    )]
    Unreadable {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
        /// What the store answered.
        #[source]
        source: Box<ReadWorkflowError>,
    },
    /// The workflow was missing and the check did not pass. Nothing was written.
    #[error(
        "the built-in definition of the workflow {workflow} of the space {space} did not pass the preflight check and was not written"
    )]
    Refused {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
        /// The report as the check returned it: with its findings, or without a finding
        /// and without one of the layers `file` and `environment`.
        report: CheckReport,
    },
    /// The workflow was missing, the check passed, and the store did not accept the text.
    #[error(
        "the built-in definition of the workflow {workflow} of the space {space} was not accepted"
    )]
    NotAccepted {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
        /// What the store answered.
        #[source]
        source: Box<ChangeWorkflowError>,
    },
}

/// Makes `yaml` the accepted version of the workflow when the workflow is missing and
/// `check` passes for its bytes, and writes nothing otherwise. `check` is called only
/// when the workflow is missing. For the daemon alone, before it serves.
///
/// A report passes when it has no finding and names both the layer `file` and the layer
/// `environment`. The text is not read as a workflow here: that is the answer of `check`.
/// The function does not guard against a second writer between its read and its write.
pub async fn ensure_built_in<S, C>(
    store: &S,
    space: &SpaceName,
    workflow: &WorkflowName,
    yaml: &str,
    now: Timestamp,
    check: C,
) -> Result<Ensured, EnsureError>
where
    S: WorkflowStore,
    C: FnOnce(&[u8]) -> CheckReport,
{
    let found = store
        .accepted_workflow(space, workflow)
        .await
        .map_err(|source| EnsureError::Unreadable {
            space: space.clone(),
            workflow: workflow.clone(),
            source: Box::new(source),
        })?;
    if let Some(copy) = found {
        let what = if copy.record.hash == ContentHash::of(yaml.as_bytes()) {
            Kept::Current
        } else if copy.record.through == AcceptedThrough::BuiltIn {
            Kept::EarlierBuiltIn
        } else {
            Kept::Changed
        };
        return Ok(Ensured::Kept {
            accepted: copy.record,
            what,
        });
    }
    let report = check(yaml.as_bytes());
    if !passes(&report) {
        return Err(EnsureError::Refused {
            space: space.clone(),
            workflow: workflow.clone(),
            report,
        });
    }
    let new = NewVersion {
        space: space.clone(),
        workflow: workflow.clone(),
        yaml: yaml.to_owned(),
        accepted_at: now,
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::BuiltIn,
        source_root: None,
        source_file: None,
    };
    let acceptance =
        store
            .accept_workflow(&new, None)
            .await
            .map_err(|source| EnsureError::NotAccepted {
                space: space.clone(),
                workflow: workflow.clone(),
                source: Box::new(source),
            })?;
    Ok(Ensured::Created {
        accepted: acceptance.accepted,
        damaged: acceptance.damaged,
    })
}

/// Whether a report lets the definition be written: no finding of any layer, and both
/// layers of a check before a write were run. A further layer does not matter.
fn passes(report: &CheckReport) -> bool {
    report.findings.is_empty()
        && report.layers.contains(&CheckLayer::File)
        && report.layers.contains(&CheckLayer::Environment)
}
