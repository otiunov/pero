//! The two commands of the daemon that change the workflows of an API-managed space:
//! `workflow_apply` and `workflow_delete`.

use std::collections::{BTreeMap, BTreeSet};

use pero_access::Admitted;
use pero_config::{Config, Pool, SecretProvider, SecretsError, Space};
use pero_contracts::api::{
    AcceptedVersion, ApiError, CheckReport, Command, ErrorCode, ManagedBy, WorkflowApplyRequest,
    WorkflowApplyResponse, WorkflowDeleteRequest, WorkflowDeleteResponse,
};
use pero_contracts::state::{AcceptedThrough, ReadError};
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName, Workflow};
use pero_contracts::{SharedClock, SpaceName, Timestamp, WorkflowName};
use pero_state::{ChangeWorkflowError, NewVersion, Removal, StorageError, WorkflowStore};

use crate::{CheckEnvironment, check_file};

/// One space as the commands of this crate see it: owned values, so that a check can run
/// on another thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetSpace {
    /// The name of the space.
    pub name: SpaceName,
    /// Who owns the workflow files of the space.
    pub managed_by: ManagedBy,
    /// The variables that a step of the space receives. Only the names are used.
    pub vars: BTreeMap<VarName, String>,
    /// The pools that a step of the space may name. Only the names are used.
    pub pools: BTreeMap<PoolName, Pool>,
    /// The apps roots of the space in their search order.
    pub apps_roots: Vec<String>,
    /// The `PATH` that a step gets: the setting `path`.
    pub path: String,
    /// The default commands of the space for the notification that a workflow failed.
    pub notify_failed: Vec<Hook>,
    /// The default commands of the space for the notification that a workflow recovered.
    pub notify_recovered: Vec<Hook>,
}

impl TargetSpace {
    /// The space as the configuration gives it. It reads nothing but the two values.
    pub fn of(config: &Config, space: &Space) -> TargetSpace {
        TargetSpace {
            name: space.name().clone(),
            managed_by: space.managed_by(),
            vars: space.vars().clone(),
            pools: space.pools().clone(),
            apps_roots: space.apps_roots().to_vec(),
            path: config.path().to_owned(),
            notify_failed: space.notify_failed().to_vec(),
            notify_recovered: space.notify_recovered().to_vec(),
        }
    }

    /// The environment of a check against this space.
    pub fn environment<'a>(
        &'a self,
        secrets: Result<&'a BTreeSet<SecretName>, &'a SecretsError>,
        source_root: Option<&'a str>,
    ) -> CheckEnvironment<'a> {
        CheckEnvironment {
            space: &self.name,
            vars: &self.vars,
            pools: &self.pools,
            secrets,
            apps_roots: &self.apps_roots,
            path: &self.path,
            notify_failed: &self.notify_failed,
            notify_recovered: &self.notify_recovered,
            source_root,
        }
    }
}

/// What an apply did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// The answer of `workflow_apply`.
    pub response: WorkflowApplyResponse,
    /// The workflow that the text of the request holds: what is accepted after the call.
    pub definition: Workflow,
    /// The path of a record or of a tombstone that was damaged and that the apply got
    /// past. `None` in every other call.
    pub damaged: Option<String>,
}

/// Why an apply was refused or failed.
#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    /// The admission of the caller does not cover the request.
    #[error("{command} was called for the space {space} without an admission of the caller to it")]
    NotAdmitted {
        /// The name of the command.
        command: &'static str,
        /// The space of the request.
        space: SpaceName,
    },

    /// The values of another space were given for the request.
    #[error("{command} was called for the space {space} with the values of the space {given}")]
    OtherSpace {
        /// The name of the command.
        command: &'static str,
        /// The space of the request.
        space: SpaceName,
        /// The space whose values were given.
        given: SpaceName,
    },

    /// The request breaks a rule of its command. The text and the kind are those of the
    /// inner error.
    #[error(transparent)]
    Request(ApiError),

    /// The space is folder-managed: the API changes no workflow of it.
    #[error("the space {space} is managed through its folder: its workflows are changed there")]
    FolderManaged {
        /// The space of the request.
        space: SpaceName,
    },

    /// The check did not finish on its thread.
    #[error("the check of the workflow file did not finish")]
    Worker {
        /// Why the task of the check gave no answer.
        #[source]
        source: tokio::task::JoinError,
    },

    /// Layer 1 or layer 2 found a fault. The text is the message of `report.refusal()`.
    #[error("{}", refusal_text(.report))]
    Refused {
        /// The report of the check, as `check_file` returned it.
        report: CheckReport,
    },

    /// A paused state or a last interval that an earlier workflow of the name left could
    /// not be removed.
    #[error(
        "the workflow {workflow} of the space {space} was not created: the paused state or the last interval that an earlier workflow of that name left could not be removed"
    )]
    Leftover {
        /// The space of the request.
        space: SpaceName,
        /// The workflow that the file names.
        workflow: WorkflowName,
        /// The error of the removal that failed.
        #[source]
        source: Box<StorageError>,
    },

    /// The record of the workflow is damaged, and the request has a base version. The way
    /// out stands before the path, so that a cut of the message removes the path first.
    #[error(
        "the record of the workflow {workflow} is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file {path}"
    )]
    DamagedRecord {
        /// The workflow that the file names.
        workflow: WorkflowName,
        /// The path of the damaged record.
        path: String,
        /// What is wrong with the record.
        #[source]
        source: ReadError,
    },

    /// The store refused the change. The text and the source are those of the inner error.
    #[error(transparent)]
    Store(ChangeWorkflowError),
}

impl ApplyError {
    /// The error kind of the API for this failure.
    pub fn code(&self) -> ErrorCode {
        match self {
            ApplyError::Request(error) => error.code,
            ApplyError::FolderManaged { .. }
            | ApplyError::Store(ChangeWorkflowError::Conflict { .. }) => ErrorCode::Conflict,
            ApplyError::Refused { .. } => ErrorCode::Invalid,
            ApplyError::NotAdmitted { .. }
            | ApplyError::OtherSpace { .. }
            | ApplyError::Worker { .. }
            | ApplyError::Leftover { .. }
            | ApplyError::DamagedRecord { .. }
            | ApplyError::Store(_) => ErrorCode::Internal,
        }
    }
}

/// `ApiError::new(error.code(), error.to_string())`.
impl From<ApplyError> for ApiError {
    fn from(error: ApplyError) -> ApiError {
        ApiError::new(error.code(), error.to_string())
    }
}

/// Why a delete was refused or failed.
#[derive(Debug, thiserror::Error)]
pub enum DeleteError {
    /// The admission of the caller does not cover the request.
    #[error("{command} was called for the space {space} without an admission of the caller to it")]
    NotAdmitted {
        /// The name of the command.
        command: &'static str,
        /// The space of the request.
        space: SpaceName,
    },

    /// The values of another space were given for the request.
    #[error("{command} was called for the space {space} with the values of the space {given}")]
    OtherSpace {
        /// The name of the command.
        command: &'static str,
        /// The space of the request.
        space: SpaceName,
        /// The space whose values were given.
        given: SpaceName,
    },

    /// The space is folder-managed: the API changes no workflow of it.
    #[error("the space {space} is managed through its folder: its workflows are changed there")]
    FolderManaged {
        /// The space of the request.
        space: SpaceName,
    },

    /// The workflow does not exist.
    #[error("the workflow {workflow} has no accepted version in the space {space}")]
    NotFound {
        /// The space of the request.
        space: SpaceName,
        /// The workflow of the request.
        workflow: WorkflowName,
    },

    /// The workflow was removed, and its record was damaged: no answer can be built.
    #[error(
        "the workflow {workflow} of the space {space} was deleted, and its record {path} was damaged: the version that was deleted cannot be shown"
    )]
    Damaged {
        /// The space of the request.
        space: SpaceName,
        /// The workflow of the request.
        workflow: WorkflowName,
        /// The path of the damaged record.
        path: String,
        /// The last version that the surviving files of the workflow name, or 0.
        version: u32,
    },

    /// The workflow was removed, and its paused state or its last interval was not.
    #[error(
        "the workflow {workflow} of the space {space} was deleted, and its paused state or its last interval could not be removed"
    )]
    Leftover {
        /// The space of the request.
        space: SpaceName,
        /// The workflow of the request.
        workflow: WorkflowName,
        /// The error of the first removal that failed.
        #[source]
        source: Box<StorageError>,
    },

    /// The store refused the removal. The text and the source are those of the inner error.
    #[error(transparent)]
    Store(ChangeWorkflowError),
}

impl DeleteError {
    /// The error kind of the API for this failure.
    pub fn code(&self) -> ErrorCode {
        match self {
            DeleteError::FolderManaged { .. } => ErrorCode::Conflict,
            DeleteError::NotFound { .. } => ErrorCode::NotFound,
            DeleteError::NotAdmitted { .. }
            | DeleteError::OtherSpace { .. }
            | DeleteError::Damaged { .. }
            | DeleteError::Leftover { .. }
            | DeleteError::Store(_) => ErrorCode::Internal,
        }
    }

    /// Whether the call removed the workflow although it failed.
    pub fn removed(&self) -> bool {
        match self {
            DeleteError::Damaged { .. } | DeleteError::Leftover { .. } => true,
            DeleteError::NotAdmitted { .. }
            | DeleteError::OtherSpace { .. }
            | DeleteError::FolderManaged { .. }
            | DeleteError::NotFound { .. }
            | DeleteError::Store(_) => false,
        }
    }
}

/// `ApiError::new(error.code(), error.to_string())`.
impl From<DeleteError> for ApiError {
    fn from(error: DeleteError) -> ApiError {
        ApiError::new(error.code(), error.to_string())
    }
}

/// The message of `report.refusal()`, and a text of its own for a report without findings,
/// which `apply_workflow` never refuses.
fn refusal_text(report: &CheckReport) -> String {
    match report.refusal() {
        Some(refusal) => refusal.message,
        None => "the workflow file fails the preflight check".to_owned(),
    }
}

/// Whether the admission holds `space` with at least the level of the command `C`.
fn admits<C: Command>(admitted: &Admitted, space: &SpaceName) -> bool {
    admitted
        .scope
        .level(space)
        .is_some_and(|level| level >= C::LEVEL)
}

/// `workflow_apply` of the daemon: checks the file and makes it the accepted version of
/// the workflow that it names.
///
/// The checks in front come first and touch nothing. Then the names of the secrets are read
/// once and the file is checked on a thread of the blocking pool; until that answer is there
/// nothing is written. Then the store calls follow one after the other, with nothing else
/// awaited between them, and the call of `accept_workflow` is the last thing this function
/// awaits.
pub async fn apply_workflow<S, P>(
    store: &S,
    secrets: &P,
    clock: &SharedClock,
    admitted: &Admitted,
    space: &TargetSpace,
    request: WorkflowApplyRequest,
) -> Result<Applied, ApplyError>
where
    S: WorkflowStore,
    P: SecretProvider,
{
    const COMMAND: &str = <WorkflowApplyRequest as Command>::NAME;

    // The checks in front. No method of the store or of the provider is called, and the
    // clock is not read, until all four have passed.
    if !admits::<WorkflowApplyRequest>(admitted, &request.space) {
        return Err(ApplyError::NotAdmitted {
            command: COMMAND,
            space: request.space,
        });
    }
    if space.name != request.space {
        return Err(ApplyError::OtherSpace {
            command: COMMAND,
            space: request.space,
            given: space.name.clone(),
        });
    }
    request.validate().map_err(ApplyError::Request)?;
    if !matches!(space.managed_by, ManagedBy::Api) {
        return Err(ApplyError::FolderManaged {
            space: request.space,
        });
    }

    // The check: the names of the secrets are read here, on the calling thread, and the
    // closure owns everything that it uses. It hands the text and the source root back.
    let names = secrets.names(&request.space).await;
    let WorkflowApplyRequest {
        space: request_space,
        yaml,
        source_root,
        base_version,
    } = request;
    let target = space.clone();
    let check = tokio::task::spawn_blocking(move || {
        let file = check_file(
            yaml.as_bytes(),
            &target.environment(names.as_ref(), source_root.as_deref()),
        );
        (file, yaml, source_root)
    });
    let (file, yaml, source_root) = check
        .await
        .map_err(|source| ApplyError::Worker { source })?;
    if !file.report.passed() {
        return Err(ApplyError::Refused {
            report: file.report,
        });
    }
    // `check_file` gives the workflow exactly when layer 1 found nothing, so a report that
    // passed comes with one.
    let Some(definition) = file.workflow else {
        return Err(ApplyError::Refused {
            report: file.report,
        });
    };

    // The store. From here to the answer of `accept_workflow` nothing is awaited but the
    // store calls, so with a store whose calls are complete at their first poll they are
    // one step of the thread.
    let now = clock.now();
    let new = NewVersion {
        space: request_space,
        workflow: definition.name.clone(),
        yaml,
        accepted_at: now,
        accepted_by: admitted.identity.actor(),
        through: AcceptedThrough::Apply,
        source_root,
        source_file: None,
    };
    if base_version.is_none() {
        // Only the answer "no workflow of the name exists" has an effect: the leftovers of
        // the name are removed. Every other answer, an error included, is left to
        // `accept_workflow`, which reads the record again.
        let record = store.accepted_record(&new.space, &new.workflow).await;
        if matches!(record, Ok(None)) {
            let cleared = match store.remove_paused_state(&new.space, &new.workflow).await {
                Ok(()) => store.remove_last_interval(&new.space, &new.workflow).await,
                Err(error) => Err(error),
            };
            if let Err(source) = cleared {
                return Err(ApplyError::Leftover {
                    space: new.space,
                    workflow: new.workflow,
                    source: Box::new(source),
                });
            }
        }
    }
    let accepted = store.accept_workflow(&new, base_version).await;

    // THE LAST AWAIT of this function is the one above. Everything below is plain code that
    // runs to the return in the same poll: no store call, no yield, and a log call that does
    // not wait. A caller can therefore act on the answer in the step of the acceptance.
    let acceptance = match accepted {
        Ok(acceptance) => acceptance,
        Err(ChangeWorkflowError::Document {
            path,
            source: source @ ReadError::Invalid { .. },
        }) => {
            return Err(ApplyError::DamagedRecord {
                workflow: new.workflow,
                path,
                source,
            });
        }
        Err(error) => return Err(ApplyError::Store(error)),
    };
    let response = WorkflowApplyResponse::new(
        new.space,
        new.workflow,
        acceptance.previous.as_ref().map(AcceptedVersion::new),
        AcceptedVersion::new(&acceptance.accepted),
    );
    if let Some(path) = &acceptance.damaged {
        log::warn!(
            "the workflow {} of the space {} was accepted as the version {} over a damaged file: {}",
            response.workflow,
            response.space,
            response.accepted.version,
            path
        );
    }
    Ok(Applied {
        response,
        definition,
        damaged: acceptance.damaged,
    })
}

/// `workflow_delete` of the daemon: removes the workflow and forgets its paused state and
/// its last interval. `at` is the time of the command.
///
/// The function awaits nothing but its store calls: not before the first, not between them
/// and not after the last.
pub async fn delete_workflow<S>(
    store: &S,
    admitted: &Admitted,
    space: &TargetSpace,
    request: WorkflowDeleteRequest,
    at: Timestamp,
) -> Result<WorkflowDeleteResponse, DeleteError>
where
    S: WorkflowStore,
{
    const COMMAND: &str = <WorkflowDeleteRequest as Command>::NAME;

    if !admits::<WorkflowDeleteRequest>(admitted, &request.space) {
        return Err(DeleteError::NotAdmitted {
            command: COMMAND,
            space: request.space,
        });
    }
    if space.name != request.space {
        return Err(DeleteError::OtherSpace {
            command: COMMAND,
            space: request.space,
            given: space.name.clone(),
        });
    }
    if !matches!(space.managed_by, ManagedBy::Api) {
        return Err(DeleteError::FolderManaged {
            space: request.space,
        });
    }

    let WorkflowDeleteRequest { space, workflow } = request;
    let by = admitted.identity.actor();
    // What the answer will be when both removals succeed: the version that was deleted, or
    // the path and the count of a record that was damaged.
    let deleted = match store.remove_workflow(&space, &workflow, at, &by).await {
        Ok(Removal::Absent) => return Err(DeleteError::NotFound { space, workflow }),
        Ok(Removal::Removed(record)) => Ok(AcceptedVersion::new(&record)),
        Ok(Removal::RemovedDamaged { path, version }) => Err((path, version)),
        Err(error) => return Err(DeleteError::Store(error)),
    };
    // The workflow is removed. Both removals are made, also when the first of them fails,
    // and the error of the first that failed is the one that is reported.
    let paused = store.remove_paused_state(&space, &workflow).await;
    let last = store.remove_last_interval(&space, &workflow).await;

    // THE LAST AWAIT of this function is the one above.
    if let Err(source) = paused.and(last) {
        return Err(DeleteError::Leftover {
            space,
            workflow,
            source: Box::new(source),
        });
    }
    match deleted {
        Ok(deleted) => Ok(WorkflowDeleteResponse {
            space,
            workflow,
            deleted,
        }),
        Err((path, version)) => Err(DeleteError::Damaged {
            space,
            workflow,
            path,
            version,
        }),
    }
}

#[cfg(test)]
mod tests;
