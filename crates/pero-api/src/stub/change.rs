//! `workflow_apply` and `workflow_delete` of the stub, in memory.
//!
//! The order of an apply is the one of the contract: the refusal of a folder-managed space,
//! the check without probes, the base version, the effect. What the stub only shows, and a
//! later task may change, is the wording of the refusals, which is borrowed from the contract
//! and from `pero_state::ChangeWorkflowError`, the version of a name that returns after a
//! delete, and what a delete does with the paused state.

use pero_contracts::api::{
    AcceptedVersion, ApiError, Caller, ErrorCode, Handle, WorkflowApplyRequest,
    WorkflowApplyResponse, WorkflowDeleteRequest, WorkflowDeleteResponse,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow};
use pero_contracts::{FormatVersion, SpaceName};

use super::check::Passed;
use super::{State, Stub, WorkflowKey, no_workflow};

/// The answer of an apply and of a delete in a space that is managed through its folder. It
/// holds nothing of the request but its space.
fn folder_managed(space: &SpaceName) -> ApiError {
    ApiError::new(
        ErrorCode::Conflict,
        format!("the space {space} is managed through its folder: its workflows are changed there"),
    )
}

/// The answer of an apply whose `base_version` is not the accepted version, which is absent
/// for a workflow that does not exist.
fn not_at_version((space, workflow): &WorkflowKey, base: u32, accepted: Option<u32>) -> ApiError {
    let found = match accepted {
        Some(version) => format!("its accepted version is {version}"),
        None => "it does not exist".to_owned(),
    };
    ApiError::new(
        ErrorCode::Conflict,
        format!(
            "the workflow {workflow} of the space {space} is not at the version {base}: {found}"
        ),
    )
}

/// The answer of an apply that would need a version after the last one.
fn no_next_version((space, workflow): &WorkflowKey) -> ApiError {
    ApiError::new(
        ErrorCode::Conflict,
        format!(
            "the workflow {workflow} of the space {space} has the version {}, and there is no next one",
            u32::MAX
        ),
    )
}

impl State {
    /// The same file once more: the record of a workflow that exists takes this source root
    /// and keeps everything else, its `source_file` too. The text and the definition stay.
    fn follow(&mut self, key: &WorkflowKey, source_root: Option<String>) {
        if let Some(seeded) = self.seed.workflows.get_mut(key) {
            seeded.record.source_root = source_root;
        }
    }
}

impl Handle<WorkflowApplyRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowApplyRequest,
    ) -> Result<WorkflowApplyResponse, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        let WorkflowApplyRequest {
            space,
            yaml,
            source_root,
            base_version,
        } = request;
        let mut state = self.state();

        // A folder-managed space first: the text is not read and no workflow is looked for.
        if state.folder_managed(&space) {
            return Err(folder_managed(&space));
        }

        // Then the check, without probes, whatever the base version is.
        let Passed {
            hash, definition, ..
        } = match state.check(&space, &yaml, source_root.as_deref()) {
            Ok(passed) => passed,
            // `State::check` returns `Err` only for a report with a finding, so `refusal()`
            // is `Some` here and the text below is never answered. The type cannot say so,
            // and the code rules allow no `expect` in its place.
            Err(report) => {
                return Err(report.refusal().unwrap_or_else(|| {
                    ApiError::new(
                        ErrorCode::Invalid,
                        "the workflow file fails the preflight check",
                    )
                }));
            }
        };

        // Then the base version. The workflow is the one of the space with the name of the
        // file.
        let key = (space.clone(), definition.name.clone());
        let existing = state.seed.workflows.get(&key).map(|seeded| &seeded.record);
        let accepted = existing.map(|record| record.version);
        if let Some(base) = base_version
            && accepted != Some(base)
        {
            return Err(not_at_version(&key, base, accepted));
        }
        let previous = existing.map(AcceptedVersion::new);

        // The same file: only the source root follows the request.
        if let Some(record) = existing
            && record.hash == hash
        {
            let mut record = record.clone();
            record.source_root.clone_from(&source_root);
            let accepted = AcceptedVersion::new(&record);
            let response = WorkflowApplyResponse::new(space, key.1.clone(), previous, accepted);
            state.follow(&key, source_root);
            return Ok(response);
        }

        // A new version: one more than the accepted one, or than the last one of a name that
        // was removed, and 1 for a name that the space never had.
        let last = accepted.or_else(|| state.seed.removed.get(&key).copied());
        let Some(version) = last.unwrap_or(0).checked_add(1) else {
            return Err(no_next_version(&key));
        };
        let record = AcceptedWorkflow {
            format: FormatVersion::V1,
            space: space.clone(),
            workflow: key.1.clone(),
            version,
            hash,
            accepted_at: self.inner.clock.now(),
            accepted_by: admitted.identity.actor(),
            through: AcceptedThrough::Apply,
            source_root,
            source_file: None,
        };
        let accepted = AcceptedVersion::new(&record);
        let response = WorkflowApplyResponse::new(space, key.1, previous, accepted);
        state.put(record, yaml, definition);
        Ok(response)
    }
}

impl Handle<WorkflowDeleteRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowDeleteRequest,
    ) -> Result<WorkflowDeleteResponse, ApiError> {
        self.admit(caller, &request).await?;
        let mut state = self.state();

        // A folder-managed space first: no workflow is looked for.
        if state.folder_managed(&request.space) {
            return Err(folder_managed(&request.space));
        }

        let key = (request.space, request.workflow);
        // The accepted file is not checked: a workflow that the space would refuse today is
        // removed like any other.
        let Some(seeded) = state.seed.workflows.get(&key) else {
            return Err(no_workflow(&key));
        };
        let response = WorkflowDeleteResponse {
            space: key.0.clone(),
            workflow: key.1.clone(),
            deleted: AcceptedVersion::new(&seeded.record),
        };
        state.remove(&key);
        // A delete forgets the paused state of its workflow; a removal by itself does not.
        state.seed.paused.remove(&key);
        Ok(response)
    }
}
