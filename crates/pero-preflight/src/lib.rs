//! Preflight and apply: layer 2 of `pero check`, the environment, and the report of layers 1
//! and 2 for the bytes of one workflow file.
//!
//! [`check_environment`] holds one workflow against the environment of one space;
//! [`check_file`] runs layer 1 (`pero_workflow::check_bytes`) and, when that found nothing,
//! layer 2. Both are plain functions over values: they block for as long as the file system
//! takes, so a caller on the runtime puts every call on a thread of its blocking pool.
//!
//! # What a report without findings says
//!
//! At the moment of the check the file is a valid workflow, the space has every variable,
//! secret and pool that it names, every working directory names a folder that the user of
//! the daemon may enter, the first word of every command, where it plainly names a program,
//! names a regular file with an execute permission, and every schema path names a regular
//! file.
//!
//! # What it does not say
//!
//! It does not say that the workflow will run.
//!
//! - Only the first word of a command is looked at, and only when it plainly names a
//!   program: a word of plain characters that stands alone and is no word of the shell.
//!   Programs after a pipe, in a later line, behind `exec`, `env`, `cd … &&` or a variable,
//!   and a script that is the argument of an interpreter are not looked for.
//! - A program is found when one execute permission is set for anybody. Whether the user of
//!   the daemon may run it, or read a schema file, is not tested.
//! - No file is opened: a schema file that is no JSON Schema passes, and so does a program
//!   that is no program. `check.file` is not looked for, because it exists only after a run.
//! - Only names are compared: no value of a secret or of a variable is read.
//! - The limit of a pool, the schedule, other files of the space and the application itself
//!   are not judged here. Whether a program can reach its database is the probe, layer 3.
//! - The check is a picture of one moment.
//!
//! # What this layer never does
//!
//! Nothing of this layer runs a command: no program, hook, notification or probe of a
//! workflow is started, and no process at all. The functions ask the file system for the
//! kind and the mode of paths and nothing else. They open, list, create, change and remove
//! nothing, read nothing of the process (no environment, no current directory, no clock),
//! write no log and keep nothing after a call.
//!
//! # The two commands
//!
//! [`apply_workflow`] and [`delete_workflow`] are the daemon's side of `workflow_apply` and
//! `workflow_delete`, the two commands that change the workflows of an API-managed space.
//! Both are called with the `Admitted` of the access crate and with a [`TargetSpace`], one
//! space as owned values. An apply puts its one call of [`check_file`] on a thread of the
//! blocking pool itself and writes nothing before the answer is there; then the state store
//! gives the file its version, stores the accepted copy, compares the base version and
//! writes the audit record. A delete removes the workflow and forgets its paused state and
//! its last interval. The store calls of one command follow each other with nothing else
//! awaited between them. The functions read and write no file themselves, and they write
//! one log line: the warning that an apply got past a damaged file.

mod apply;
mod environment;
mod text;
mod word;

use std::collections::{BTreeMap, BTreeSet};

use pero_config::{Config, Pool, SecretsError, Space};
use pero_contracts::api::{CheckFinding, CheckLayer, CheckReport, CheckedCommand};
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName, Workflow};
use pero_contracts::{ContentHash, SpaceName};

pub use apply::{Applied, ApplyError, DeleteError, TargetSpace, apply_workflow, delete_workflow};
pub use environment::check_environment;

/// The most findings of layer 2 in one answer, not counting the one that reports the cut.
pub const MAX_FINDINGS: usize = 100;

/// The most characters of a message of layer 2 before it is cut.
pub const MESSAGE_CHARS: usize = 300;

/// What layer 2 checks a workflow against: the environment of one space, as values.
#[derive(Debug, Clone, Copy)]
pub struct CheckEnvironment<'a> {
    /// The space. Only its name is used, in messages.
    pub space: &'a SpaceName,
    /// The variables that a step of the space receives. Only the names are used.
    pub vars: &'a BTreeMap<VarName, String>,
    /// The pools that a step of the space may name. Only the names are used.
    pub pools: &'a BTreeMap<PoolName, Pool>,
    /// The names of the secrets that a step of the space may name, or why they could not
    /// be read: the answer of `SecretProvider::names` for the space.
    pub secrets: Result<&'a BTreeSet<SecretName>, &'a SecretsError>,
    /// The apps roots of the space in their search order.
    pub apps_roots: &'a [String],
    /// The `PATH` that a step gets: the setting `path`.
    pub path: &'a str,
    /// The default commands of the space for the notification that a workflow failed.
    pub notify_failed: &'a [Hook],
    /// The default commands of the space for the notification that a workflow recovered.
    pub notify_recovered: &'a [Hook],
    /// The root of the source that the workflow belongs to, absent when it has none.
    pub source_root: Option<&'a str>,
}

impl<'a> CheckEnvironment<'a> {
    /// The environment of `space` as the configuration gives it.
    ///
    /// It reads nothing but the two values and asks nothing of the file system.
    pub fn of(
        config: &'a Config,
        space: &'a Space,
        secrets: Result<&'a BTreeSet<SecretName>, &'a SecretsError>,
        source_root: Option<&'a str>,
    ) -> CheckEnvironment<'a> {
        CheckEnvironment {
            space: space.name(),
            vars: space.vars(),
            pools: space.pools(),
            secrets,
            apps_roots: space.apps_roots(),
            path: config.path(),
            notify_failed: space.notify_failed(),
            notify_recovered: space.notify_recovered(),
            source_root,
        }
    }
}

/// What layer 2 found for one workflow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentCheck {
    /// What is wrong: first the findings about no single command, then those of the
    /// commands in the order of `commands`. Every finding has the layer `environment`.
    pub findings: Vec<CheckFinding>,
    /// Every command of the workflow with the folder it resolved to: the steps, then
    /// `on_success`, `on_failure`, `always`, then the two notification lists as they would
    /// run in the space.
    pub commands: Vec<CheckedCommand>,
}

impl EnvironmentCheck {
    /// True when `findings` is empty.
    pub fn passed(&self) -> bool {
        self.findings.is_empty()
    }
}

/// What layers 1 and 2 found for the bytes of one workflow file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReport {
    /// `ContentHash::of` of the bytes.
    pub hash: ContentHash,
    /// The workflow, exactly when the bytes passed layer 1.
    pub workflow: Option<Workflow>,
    /// The layers that were run, the findings of the last of them, and the commands.
    pub report: CheckReport,
}

/// Layers 1 and 2 for the bytes of one workflow file.
///
/// Layer 2 runs only when layer 1 found nothing; a file that fails layer 1 is not held
/// against the environment, and nothing is asked of the file system for it. The report never
/// has the probe layer.
pub fn check_file(bytes: &[u8], environment: &CheckEnvironment<'_>) -> FileReport {
    let file = pero_workflow::check_bytes(bytes);
    let hash = file.hash;
    match file.result {
        Ok(workflow) => {
            let check = check_environment(&workflow, environment);
            FileReport {
                hash,
                workflow: Some(workflow),
                report: CheckReport {
                    layers: vec![CheckLayer::File, CheckLayer::Environment],
                    findings: check.findings,
                    commands: check.commands,
                },
            }
        }
        Err(error) => FileReport {
            hash,
            workflow: None,
            report: CheckReport {
                layers: vec![CheckLayer::File],
                findings: error.findings(),
                commands: Vec::new(),
            },
        },
    }
}
