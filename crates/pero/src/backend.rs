//! The backend of the daemon: the checks of `run_start`, the answer of `workflow_schema`,
//! and `unavailable` for the other seventeen commands.
//!
//! A stub of task 020-skeleton: it is no interface. It admits every caller that the socket
//! lets in and checks no level, so the daemon binds its socket for its own user alone; it
//! reads the workflow from the space folder when the run starts, with the version 1; and it
//! runs only a workflow with one plain step. It is served through `Commands` of `pero-api`,
//! so every command reads its request before anything else. Task 140
//! builds the access check, task 151 the run commands inside `pero-api`, tasks 111, 221 and
//! 222 the accepted copy of a workflow, and task 300 removes this module.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pero_api::server::workflow_schema_response;
use pero_contracts::api::{
    ApiError, Caller, Command, DaemonReloadRequest, DaemonStatusRequest, ErrorCode, Handle,
    RunCancelRequest, RunListRequest, RunLogRequest, RunRerunRequest, RunResponse,
    RunResumeRequest, RunShowRequest, RunStartRequest, RunSummary, SecretNamesRequest,
    SpaceVarsRequest, WorkflowApplyRequest, WorkflowCheckRequest, WorkflowDeleteRequest,
    WorkflowListRequest, WorkflowPauseRequest, WorkflowResumeRequest, WorkflowSchemaRequest,
    WorkflowSchemaResponse, WorkflowShowRequest,
};
use pero_contracts::state::{
    Actor, RunContext, RunState, RunStatus, StateFile, StepKey, StepState, StepStatus, Trigger,
};
use pero_contracts::workflow::Workflow;
use pero_contracts::{ContentHash, Interval, RunId, SharedClock, StepId, Timestamp};

use crate::chain;
use crate::engine::{Engine, NewRun};
use crate::store::{self, RunPaths, StoreError};

/// How often a run id is drawn before the backend gives up.
const RUN_ID_DRAWS: u32 = 16;
/// The version of every workflow, until the daemon keeps accepted versions.
const WORKFLOW_VERSION: u32 = 1;

/// The source of the random part of a run id.
pub(crate) type Entropy = Box<dyn FnMut() -> Result<u32, getrandom::Error>>;

/// The backend of the skeleton.
pub(crate) struct Backend {
    spaces_root: String,
    data_root: String,
    clock: SharedClock,
    entropy: RefCell<Entropy>,
    engine: Rc<Engine>,
    /// The task of the run that was started last, for the tests that let it finish.
    #[cfg(test)]
    pub(crate) last_run: RefCell<Option<tokio::task::JoinHandle<()>>>,
}

impl Backend {
    pub(crate) fn new(
        spaces_root: String,
        data_root: String,
        clock: SharedClock,
        entropy: Entropy,
        engine: Engine,
    ) -> Backend {
        Backend {
            spaces_root,
            data_root,
            clock,
            entropy: RefCell::new(entropy),
            engine: Rc::new(engine),
            #[cfg(test)]
            last_run: RefCell::new(None),
        }
    }

    /// Creates the folder of a new run with a run id that no run of the workflow has.
    fn new_run_dir(
        &self,
        request: &RunStartRequest,
        now: Timestamp,
    ) -> Result<(RunId, RunPaths), ApiError> {
        for _ in 0..RUN_ID_DRAWS {
            let entropy = (self.entropy.borrow_mut())().map_err(|error| {
                internal(format!("cannot read random bytes for a run id: {error}"))
            })?;
            let run_id = RunId::new(now, entropy);
            let paths = RunPaths::new(&self.data_root, &request.space, &request.workflow, &run_id);
            if store::create_run_dir(&paths).map_err(|error| store_failed(&error))? {
                return Ok((run_id, paths));
            }
        }
        Err(internal(format!(
            "no free run id was found for the workflow {} in {RUN_ID_DRAWS} draws",
            request.workflow
        )))
    }
}

/// The user of a caller. Every caller that the socket lets in is admitted, and no level is
/// checked.
fn user_of(caller: &Caller) -> Result<pero_platform::User, ApiError> {
    let Caller::Local { uid } = *caller;
    match pero_platform::user_by_uid(uid) {
        Ok(Some(user)) => Ok(user),
        Ok(None) => Err(ApiError::new(
            ErrorCode::Unauthenticated,
            format!("no user has the user id {uid}"),
        )),
        Err(error) => Err(internal(chain(&error))),
    }
}

impl Handle<WorkflowSchemaRequest> for Backend {
    async fn handle(
        &self,
        caller: &Caller,
        _request: WorkflowSchemaRequest,
    ) -> Result<WorkflowSchemaResponse, ApiError> {
        user_of(caller)?;
        Ok(workflow_schema_response())
    }
}

/// The commands that the skeleton does not serve: each is answered `unavailable`, after its
/// request is read.
macro_rules! not_served {
    ($($request:ty),+ $(,)?) => {
        $(
            impl Handle<$request> for Backend {
                async fn handle(
                    &self,
                    _caller: &Caller,
                    _request: $request,
                ) -> Result<<$request as Command>::Response, ApiError> {
                    Err(ApiError::new(
                        ErrorCode::Unavailable,
                        format!(
                            "the skeleton does not serve the command {}",
                            <$request as Command>::NAME
                        ),
                    ))
                }
            }
        )+
    };
}

not_served!(
    RunRerunRequest,
    RunResumeRequest,
    RunCancelRequest,
    RunListRequest,
    RunShowRequest,
    RunLogRequest,
    WorkflowListRequest,
    WorkflowShowRequest,
    WorkflowCheckRequest,
    WorkflowApplyRequest,
    WorkflowDeleteRequest,
    WorkflowPauseRequest,
    WorkflowResumeRequest,
    DaemonStatusRequest,
    DaemonReloadRequest,
    SecretNamesRequest,
    SpaceVarsRequest,
);

impl Handle<RunStartRequest> for Backend {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunStartRequest,
    ) -> Result<RunResponse, ApiError> {
        // Who is calling.
        let started_by = Actor::User {
            name: user_of(caller)?.name,
        };

        // The space.
        let space_dir = format!("{}/{}", self.spaces_root, request.space);
        if !std::path::Path::new(&space_dir).is_dir() {
            return Err(ApiError::new(
                ErrorCode::NotFound,
                format!("no space {} is visible to the caller", request.space),
            ));
        }

        // The workflow file, read from the space folder.
        let no_workflow = || {
            ApiError::new(
                ErrorCode::NotFound,
                format!(
                    "the workflow {} has no accepted version in the space {}",
                    request.workflow, request.space
                ),
            )
        };
        let file = format!("{space_dir}/pero/{}.yaml", request.workflow);
        let bytes = match store::read_optional(&file) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Err(no_workflow()),
            Err(error) => {
                return Err(internal(format!(
                    "cannot read the workflow file {file}: {error}"
                )));
            }
        };
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return Err(no_workflow());
        };
        let workflow = match pero_workflow::parse(text) {
            Ok(workflow) if workflow.name == request.workflow => workflow,
            _ => return Err(no_workflow()),
        };

        // What the stub can run.
        let step = one_plain_step(&workflow).map_err(|error| {
            internal(format!(
                "the workflow {} cannot be looked at: {error}",
                request.workflow
            ))
        })?;
        let Some((step_id, command)) = step else {
            return Err(ApiError::new(
                ErrorCode::Unavailable,
                format!(
                    "the skeleton cannot run the workflow {}: it runs one step with id, run and timeout, and nothing else",
                    request.workflow
                ),
            ));
        };

        // The parameters: such a workflow declares none.
        if let Some(name) = request.params.keys().next() {
            return Err(ApiError::new(
                ErrorCode::Invalid,
                format!("the workflow {} has no parameter {name}", request.workflow),
            ));
        }

        // The run. From here on a failure is a failure of the daemon.
        let now = self.clock.now();
        let interval = Interval::new(now, now).map_err(|error| internal(chain(&error)))?;
        let (run_id, paths) = self.new_run_dir(&request, now)?;
        let key = StepKey::Step(step_id);

        let context = RunContext {
            format: RunContext::FORMAT,
            run_id: run_id.clone(),
            space: request.space.clone(),
            workflow: request.workflow.clone(),
            workflow_version: WORKFLOW_VERSION,
            workflow_hash: ContentHash::of(&bytes),
            trigger: Trigger::Manual,
            started_by,
            started_at: now,
            interval,
            run_attempt: 1,
            params: BTreeMap::new(),
            overridden: BTreeSet::new(),
            vars: BTreeMap::new(),
            source_root: None,
        };
        let step = StepState {
            format: StepState::FORMAT,
            run_id: run_id.clone(),
            step: key.clone(),
            status: StepStatus::Waiting,
            not_run: None,
            reused_from: None,
            retry_at: None,
            invocation: None,
            attempts: Vec::new(),
        };
        let run = RunState {
            format: RunState::FORMAT,
            run_id,
            space: request.space,
            workflow: request.workflow,
            status: RunStatus::Queued,
            started_at: now,
            ended_at: None,
            requests: Vec::new(),
        };
        let written = (|| {
            store::write_bytes(&paths.workflow_file(), &bytes)?;
            store::write_state(&paths.context_file(), &context)?;
            store::create_dir_all(std::path::Path::new(&paths.step_dir(&key)))?;
            store::write_state(&paths.step_state_file(&key), &step)?;
            store::write_state(&paths.run_file(), &run)
        })();
        written.map_err(|error: StoreError| store_failed(&error))?;

        // The state is recorded; the run goes on as a task of its own.
        let response = RunResponse {
            run: RunSummary::new(&run, &context),
        };
        let engine = Rc::clone(&self.engine);
        let new = NewRun {
            paths,
            run,
            step,
            command,
        };
        let task = tokio::task::spawn_local(async move { engine.run(new).await });
        #[cfg(test)]
        self.last_run.replace(Some(task));
        #[cfg(not(test))]
        drop(task);
        Ok(response)
    }
}

/// The id and the command of the one step, when the workflow is one that the stub runs: one
/// step with `id`, `run` and `timeout`, and nothing else but a description.
fn one_plain_step(workflow: &Workflow) -> Result<Option<(StepId, String)>, serde_json::Error> {
    const WORKFLOW_MEMBERS: [&str; 4] = ["format", "name", "description", "steps"];
    const STEP_MEMBERS: [&str; 3] = ["id", "run", "timeout"];

    let value = serde_json::to_value(workflow)?;
    let Some(members) = value.as_object() else {
        return Ok(None);
    };
    if members
        .keys()
        .any(|name| !WORKFLOW_MEMBERS.contains(&name.as_str()))
    {
        return Ok(None);
    }
    let Some([step]) = members
        .get("steps")
        .and_then(|steps| steps.as_array())
        .map(Vec::as_slice)
    else {
        return Ok(None);
    };
    let Some(step_members) = step.as_object() else {
        return Ok(None);
    };
    if step_members
        .keys()
        .any(|name| !STEP_MEMBERS.contains(&name.as_str()))
        || !step_members.contains_key("timeout")
    {
        return Ok(None);
    }
    Ok(workflow
        .steps
        .first()
        .map(|step| (step.id.clone(), step.run.clone())))
}

/// The error of a failure of the daemon itself.
fn internal(message: String) -> ApiError {
    ApiError::new(ErrorCode::Internal, message)
}

/// The error of a failure to record something in the data root.
fn store_failed(error: &StoreError) -> ApiError {
    internal(chain(error))
}
