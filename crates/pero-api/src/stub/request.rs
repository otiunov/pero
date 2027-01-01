//! `run_resume` and `run_cancel` of the stub, in memory (task 159-api-stub-run-changes).
//!
//! Both record what a daemon records on accepting the command, one request at the end of the
//! requests of the run, and nothing happens after: the status of the run stays, no step is
//! stopped and none is run again. Neither needs a record of the workflow, so a run of a
//! deleted workflow is resumed and cancelled.
//!
//! A resume is recorded whenever the run needs attention, a second time too. A cancel is
//! recorded for every run that is not finished; one that has a cancel request already is
//! answered with success, and nothing is recorded and no time is read.

use pero_access::Admitted;
use pero_contracts::api::{
    ApiError, Caller, ErrorCode, Handle, RunCancelRequest, RunRef, RunResponse, RunResumeRequest,
    RunSummary,
};
use pero_contracts::state::{RunRequestKind, RunStatus};

use super::list::no_run;
use super::{RunSeed, RunSlot, Stub, run_key};

/// The answer of both commands: the summary of the run as it is now.
fn answer(run: &RunSeed) -> RunResponse {
    RunResponse {
        run: RunSummary::new(run.state(), run.context()),
    }
}

impl Stub {
    /// Records a request of the caller at the end of the requests of the run, with the one
    /// read of the clock of a command that records.
    fn record(&self, run: &mut RunSeed, kind: RunRequestKind, admitted: &Admitted) {
        run.record(kind, admitted.identity.actor(), self.inner.clock.now());
    }
}

impl Handle<RunResumeRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunResumeRequest,
    ) -> Result<RunResponse, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        let address = RunRef {
            space: request.space,
            workflow: request.workflow,
            run_id: request.run_id,
        };
        let mut state = self.state();
        let Some(RunSlot::Run(run)) = state.seed.runs.get_mut(&run_key(&address)) else {
            return Err(no_run(&address));
        };
        if run.state().status != RunStatus::NeedsAttention {
            return Err(ApiError::new(
                ErrorCode::Conflict,
                format!(
                    "the run {} of the workflow {} does not need attention and cannot be resumed",
                    address.run_id, address.workflow
                ),
            ));
        }
        self.record(run, RunRequestKind::Resume, &admitted);
        Ok(answer(run))
    }
}

impl Handle<RunCancelRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunCancelRequest,
    ) -> Result<RunResponse, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        let address = RunRef {
            space: request.space,
            workflow: request.workflow,
            run_id: request.run_id,
        };
        let mut state = self.state();
        let Some(RunSlot::Run(run)) = state.seed.runs.get_mut(&run_key(&address)) else {
            return Err(no_run(&address));
        };
        // A finished run comes first, also when it has a cancel request.
        if run.state().status.is_finished() {
            return Err(ApiError::new(
                ErrorCode::Conflict,
                format!(
                    "the run {} of the workflow {} is finished and cannot be cancelled",
                    address.run_id, address.workflow
                ),
            ));
        }
        let asked = run
            .state()
            .requests
            .iter()
            .any(|request| request.kind == RunRequestKind::Cancel);
        if !asked {
            self.record(run, RunRequestKind::Cancel, &admitted);
        }
        Ok(answer(run))
    }
}
