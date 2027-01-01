//! `run_list` and `run_show` of the stub, in memory.
//!
//! Both read what a test stated and derive nothing from it. `run_list` is one page of the run
//! list of the daemon, repeated over the addresses of the seed: it examines a bounded window
//! of addresses and ends an answer as full, as the end or as cut. `run_show` reads the steps
//! of a run from the copy that the run was seeded with, never from the accepted workflow.
//!
//! One place decides whether an address is in the scope of a request, `in_scope`, for runs
//! and for unusable addresses alike and before the window is counted. `active` changes only
//! which runs of the scope are candidates.

use pero_access::Admitted;
use pero_contracts::api::{
    ApiError, Caller, ErrorCode, Handle, RunDetail, RunListRequest, RunListResponse, RunRef,
    RunShowRequest, RunSummary,
};

use super::{RUN_LIST_SLACK, RunKey, RunSeed, RunSlot, Stub, run_key};

/// The address of a key.
fn address((space, workflow, run_id): &RunKey) -> RunRef {
    RunRef {
        space: space.clone(),
        workflow: workflow.clone(),
        run_id: run_id.clone(),
    }
}

/// True when the address is in the scope of the request: its space is the one of the request
/// or, without one, a space in which the caller has a level, and its workflow is the one of
/// the request when it names one. An address outside the scope has no part in the answer.
fn in_scope(admitted: &Admitted, request: &RunListRequest, (space, workflow, _): &RunKey) -> bool {
    admitted.scope.level(space).is_some()
        && request.space.as_ref().is_none_or(|named| named == space)
        && request
            .workflow
            .as_ref()
            .is_none_or(|named| named == workflow)
}

/// The answer for an address at which the state has no run, for every command that names a
/// run by its address.
pub(super) fn no_run(run: &RunRef) -> ApiError {
    ApiError::new(
        ErrorCode::NotFound,
        format!(
            "the workflow {} of the space {} has no run {}",
            run.workflow, run.space, run.run_id
        ),
    )
}

/// One page over the candidates of a request, which are in the list order: the runs of the
/// answer and its `next`. `limit` is the most runs of an answer.
fn page(candidates: &[(RunRef, Option<&RunSeed>)], limit: usize) -> RunListResponse {
    // The window: the addresses that one answer may examine. The limit is at most the
    // largest limit of the contract, so the sum does not overflow.
    let slack = usize::try_from(RUN_LIST_SLACK).unwrap_or(usize::MAX);
    let window = limit.saturating_add(1).saturating_add(slack);
    let mut found: Vec<&RunSeed> = Vec::new();
    for (_, slot) in candidates.iter().take(window) {
        // A run is found, and an unusable address gives nothing.
        let Some(run) = slot else { continue };
        if found.len() == limit {
            // Full: this is the run number `limit + 1`, so there is more after the answer.
            return RunListResponse {
                runs: summaries(&found),
                next: found.last().map(|last| last.run_ref()),
            };
        }
        found.push(run);
    }
    // End: every candidate was examined. Cut: the window is used up and candidates are left,
    // so the walk goes on from the last address that was examined, a run or not.
    let next = if candidates.len() > window {
        window
            .checked_sub(1)
            .and_then(|last| candidates.get(last))
            .map(|(last, _)| last.clone())
    } else {
        None
    };
    RunListResponse {
        runs: summaries(&found),
        next,
    }
}

/// The summaries of runs, each from the two documents that the seed states.
fn summaries(runs: &[&RunSeed]) -> Vec<RunSummary> {
    runs.iter()
        .map(|run| RunSummary::new(run.state(), run.context()))
        .collect()
}

impl Handle<RunListRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunListRequest,
    ) -> Result<RunListResponse, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        let active = request.active_only();
        let state = self.state();
        let mut candidates: Vec<(RunRef, Option<&RunSeed>)> = state
            .seed
            .runs
            .iter()
            .filter(|(key, _)| in_scope(&admitted, &request, key))
            .filter_map(|(key, slot)| match slot {
                RunSlot::Unusable => Some((address(key), None)),
                // With `active`, a finished run is no candidate.
                RunSlot::Run(run) if active && run.state().status.is_finished() => None,
                RunSlot::Run(run) => Some((address(key), Some(&**run))),
            })
            .filter(|(candidate, _)| {
                request
                    .after
                    .as_ref()
                    .is_none_or(|after| after.list_order(candidate).is_lt())
            })
            .collect();
        candidates.sort_by(|(a, _), (b, _)| a.list_order(b));
        let limit = usize::try_from(request.effective_limit()).unwrap_or(usize::MAX);
        Ok(page(&candidates, limit))
    }
}

impl Handle<RunShowRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunShowRequest,
    ) -> Result<RunDetail, ApiError> {
        self.admit(caller, &request).await?;
        let run = RunRef {
            space: request.space,
            workflow: request.workflow,
            run_id: request.run_id,
        };
        let key = run_key(&run);
        let state = self.state();
        let (Some(RunSlot::Run(seeded)), Some(definition)) =
            (state.seed.runs.get(&key), state.copies.get(&key))
        else {
            return Err(no_run(&run));
        };
        Ok(RunDetail::new(
            seeded.state(),
            seeded.context(),
            definition,
            seeded.step_states(),
        ))
    }
}
