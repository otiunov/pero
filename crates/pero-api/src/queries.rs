//! The run queries of the daemon: `run_list`, `run_show` and `run_log` over a state store
//! (task 303-daemon-run-queries).
//!
//! [`RunQueries`] implements the seam of the API for the three commands. Each command checks
//! its request, admits the caller through the authentication and authorization interfaces,
//! and only then asks the store. The value keeps nothing between two requests, changes
//! nothing, and reaches the state only through the store interfaces: it knows no file and no
//! path. What fails inside is written to the daemon's log with its chain of causes; an answer
//! holds a message that is built from the request and from numbers of the store's answer
//! alone, so no answer holds a path of the data root.

use std::error::Error;
use std::fmt;
use std::rc::Rc;

use pero_access::{Admitted, Authenticator, Authorizer};
use pero_contracts::api::{
    ApiError, Caller, Command, ErrorCode, Handle, LogBudget, RunDetail, RunListRequest,
    RunListResponse, RunLogRequest, RunLogResponse, RunRef, RunShowRequest,
};
use pero_contracts::state::{RunContext, StepState};
use pero_contracts::step_log::LogPosition;
use pero_contracts::workflow::Workflow;
use pero_state::{
    HistoryStore, LogRead, LogStore, ReadLogError, ReadStateError, RunPage, RunQuery, RunScope,
    RunStore,
};

/// The run queries of the daemon: `run_list`, `run_show` and `run_log` over a state store.
pub struct RunQueries<S, N, Z> {
    store: Rc<S>,
    authenticator: Rc<N>,
    authorizer: Rc<Z>,
}

impl<S, N, Z> RunQueries<S, N, Z> {
    /// The queries over this store, for the callers that the two interfaces admit.
    pub fn new(store: Rc<S>, authenticator: Rc<N>, authorizer: Rc<Z>) -> RunQueries<S, N, Z> {
        RunQueries {
            store,
            authenticator,
            authorizer,
        }
    }
}

/// The clone shares the three parts.
impl<S, N, Z> Clone for RunQueries<S, N, Z> {
    fn clone(&self) -> RunQueries<S, N, Z> {
        RunQueries {
            store: Rc::clone(&self.store),
            authenticator: Rc::clone(&self.authenticator),
            authorizer: Rc::clone(&self.authorizer),
        }
    }
}

/// Writes `RunQueries { .. }` and nothing of the parts.
impl<S, N, Z> fmt::Debug for RunQueries<S, N, Z> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RunQueries").finish_non_exhaustive()
    }
}

impl<S, N, Z> RunQueries<S, N, Z>
where
    N: Authenticator,
    Z: Authorizer,
{
    /// The one access check of a command (C1 to C3): a refusal is the error of the access
    /// crate, and one whose code is `internal` is logged with its chain.
    async fn admit<C: Command>(&self, caller: &Caller, request: &C) -> Result<Admitted, ApiError> {
        match pero_access::admit(&*self.authenticator, &*self.authorizer, caller, request).await {
            Ok(admitted) => Ok(admitted),
            Err(error) => {
                if error.code() == ErrorCode::Internal {
                    log::error!("{} could not admit the caller: {}", C::NAME, chain(&error));
                }
                Err(ApiError::from(error))
            }
        }
    }
}

impl<S, N, Z> Handle<RunListRequest> for RunQueries<S, N, Z>
where
    S: HistoryStore,
    N: Authenticator,
    Z: Authorizer,
{
    async fn handle(
        &self,
        caller: &Caller,
        request: RunListRequest,
    ) -> Result<RunListResponse, ApiError> {
        request.validate()?;
        let admitted = self.admit(caller, &request).await?;

        let active_only = request.active_only();
        let limit = request.effective_limit();
        let scope = match (request.space, request.workflow) {
            (Some(space), Some(workflow)) => RunScope::Workflow { space, workflow },
            (Some(space), None) => RunScope::Spaces([space].into_iter().collect()),
            (None, _) => RunScope::Spaces(admitted.scope.levels().keys().cloned().collect()),
        };
        let query = RunQuery {
            scope,
            active_only,
            after: request.after,
            limit,
        };

        match self.store.list_runs(&query).await {
            Ok(page) => {
                log_page(&page);
                Ok(page.answer)
            }
            Err(error) => {
                log::error!("run_list failed: {}", chain(&error));
                Err(ApiError::new(
                    ErrorCode::Internal,
                    "the run list could not be read",
                ))
            }
        }
    }
}

impl<S, N, Z> Handle<RunShowRequest> for RunQueries<S, N, Z>
where
    S: RunStore,
    N: Authenticator,
    Z: Authorizer,
{
    async fn handle(
        &self,
        caller: &Caller,
        request: RunShowRequest,
    ) -> Result<RunDetail, ApiError> {
        request.validate()?;
        self.admit(caller, &request).await?;
        let run = RunRef {
            space: request.space,
            workflow: request.workflow,
            run_id: request.run_id,
        };

        let state = match self.store.run_state(&run).await {
            Ok(Some(state)) => state,
            Ok(None) => return Err(no_run(&run)),
            Err(error) => return Err(show_failed(&run, &chain(&error))),
        };
        let parts = view_parts(&*self.store, &run).await;
        // The second read of the run state: a run that a cleanup removed while it was read is
        // gone by now, and a run that is still there was there for every read between.
        match self.store.run_state(&run).await {
            Ok(Some(_)) => {}
            Ok(None) => return Err(no_run(&run)),
            Err(error) => return Err(show_failed(&run, &chain(&error))),
        }
        match parts {
            Ok((context, workflow, steps)) => {
                Ok(RunDetail::new(&state, &context, &workflow, steps))
            }
            Err(unread) => Err(show_failed(&run, &unread.what())),
        }
    }
}

impl<S, N, Z> Handle<RunLogRequest> for RunQueries<S, N, Z>
where
    S: RunStore + LogStore,
    N: Authenticator,
    Z: Authorizer,
{
    async fn handle(
        &self,
        caller: &Caller,
        request: RunLogRequest,
    ) -> Result<RunLogResponse, ApiError> {
        request.validate()?;
        self.admit(caller, &request).await?;

        let error = match self.store.read_log(&request).await {
            Ok(read) => return checked_read(&request, read),
            Err(error) => error,
        };
        let run = run_of(&request);
        match error {
            ReadLogError::NoStepState { .. } => match self.store.run_state(&run).await {
                Ok(None) => Err(no_run(&run)),
                Ok(Some(_)) | Err(_) => Err(ApiError::new(
                    ErrorCode::NotFound,
                    format!(
                        "the step {} of the run {} has no state",
                        request.step, request.run_id
                    ),
                )),
            },
            ReadLogError::NoAttempt {
                attempt: Some(number),
                ..
            } => Err(ApiError::new(
                ErrorCode::NotFound,
                format!(
                    "the step {} of the run {} has no attempt {number}",
                    request.step, request.run_id
                ),
            )),
            ReadLogError::NoAttempt { attempt: None, .. } => Err(ApiError::new(
                ErrorCode::NotFound,
                format!(
                    "the step {} of the run {} has no attempt",
                    request.step, request.run_id
                ),
            )),
            ReadLogError::NoLog { .. } => Err(ApiError::new(
                ErrorCode::NotFound,
                format!(
                    "{} of the step {} of the run {} has ended and has no log",
                    which(&request),
                    request.step,
                    request.run_id
                ),
            )),
            ReadLogError::NotAPosition { after, .. } => Err(ApiError::new(
                ErrorCode::Invalid,
                format!(
                    "{after} is not a position of the log of {} of the step {} of the run {}",
                    which(&request),
                    request.step,
                    request.run_id
                ),
            )),
            error @ (ReadLogError::NotAFile { .. }
            | ReadLogError::NotALog { .. }
            | ReadLogError::Unsupported { .. }
            | ReadLogError::NoNote { .. }
            | ReadLogError::NoLineEnd { .. }
            | ReadLogError::State(_)
            | ReadLogError::Worker { .. }
            | ReadLogError::Storage(_)) => Err(log_failed(&request, &chain(&error))),
        }
    }
}

/// What ended the reads of a view between the two reads of the run state (S2, S5).
enum Unread {
    /// The store refused a read.
    Store(ReadStateError),
    /// The workflow copy of the run is no workflow.
    Copy(pero_workflow::ParseError),
    /// The run has no run context.
    NoContext,
}

impl Unread {
    /// `<what>` of record W6.
    fn what(&self) -> String {
        match self {
            Unread::Store(error) => chain(error),
            Unread::Copy(error) => format!(
                "the workflow copy cannot be read as a workflow: {}",
                chain(error)
            ),
            Unread::NoContext => "the run has a run state and no run context".to_owned(),
        }
    }
}

/// The reads of S2, in their order: the context, the copy of the workflow, the workflow in
/// it, and the step states. The first that does not give its value ends them.
async fn view_parts<S: RunStore>(
    store: &S,
    run: &RunRef,
) -> Result<(RunContext, Workflow, Vec<StepState>), Unread> {
    let context = match store.run_context(run).await {
        Ok(Some(context)) => context,
        Ok(None) => return Err(Unread::NoContext),
        Err(error) => return Err(Unread::Store(error)),
    };
    let bytes = store.workflow_copy(&context).await.map_err(Unread::Store)?;
    let workflow = pero_workflow::parse_bytes(&bytes).map_err(Unread::Copy)?;
    let steps = store.step_states(run).await.map_err(Unread::Store)?;
    Ok((context, workflow, steps))
}

/// The records of one page (L4): what could not be listed, what is no part of the layout,
/// and a page that ended at its bound, in this order.
fn log_page(page: &RunPage) {
    if let Some(first) = page.unlisted.first() {
        log::warn!(
            "run_list left out runs that cannot be listed: {}, the first is {}: {}",
            page.unlisted.len(),
            at(&first.run),
            chain(&first.error)
        );
    }
    if let Some(first) = &page.foreign.first {
        log::warn!(
            "run_list met entries that are no part of the layout: {}, the first is {first}",
            page.foreign.count
        );
    }
    if page.cut {
        log::info!("{}", cut_page(page.answer.next.as_ref()));
    }
}

/// The text of record W5.
pub(crate) fn cut_page(next: Option<&RunRef>) -> String {
    match next {
        Some(next) => format!("run_list ended a page at its bound, at {}", at(next)),
        None => "run_list ended a page at its bound".to_owned(),
    }
}

/// The text of record W8.
pub(crate) fn damaged_lines(
    request: &RunLogRequest,
    attempt: u32,
    count: u32,
    first: Option<LogPosition>,
) -> String {
    let mut text = format!(
        "the log of the attempt {attempt} of the step {} of the run {} has damaged lines: {count}",
        request.step,
        at(&run_of(request))
    );
    if let Some(first) = first {
        text.push_str(&format!(", the first is at the position {first}"));
    }
    text
}

/// The checks of R5 on a read of the store, in their order, and the answer.
fn checked_read(request: &RunLogRequest, read: LogRead) -> Result<RunLogResponse, ApiError> {
    let LogRead {
        answer,
        cut,
        damaged,
    } = read;
    if damaged.count != 0 {
        log::warn!(
            "{}",
            damaged_lines(request, answer.attempt, damaged.count, damaged.first)
        );
    }
    if cut {
        log::warn!(
            "run_log stopped at its bound in the log of the attempt {} of the step {} of the run {}",
            answer.attempt,
            request.step,
            at(&run_of(request))
        );
    }

    // The largest number: a position that has stopped there says nothing of where it is.
    let largest = LogPosition::new(u64::MAX);
    if answer.next == largest || answer.entries.iter().any(|item| item.position == largest) {
        return Err(log_failed(
            request,
            "a position of the answer is the largest number",
        ));
    }

    match request.after {
        Some(after) => {
            // Progress: an answer to a read from a position goes on.
            if answer.next < after || (answer.more && answer.next == after) {
                return Err(log_failed(
                    request,
                    &format!(
                        "the answer for the position {after} goes on at the position {}",
                        answer.next
                    ),
                ));
            }
        }
        None => {
            // The cut tail: it is the end of the log only when it is full by its count.
            let limit = LogBudget::of(request).limit();
            if cut && u32::try_from(answer.entries.len()) != Ok(limit) {
                log::error!(
                    "{}",
                    log_record(request, "the log is too large to be read from its end")
                );
                return Err(ApiError::new(
                    ErrorCode::Internal,
                    format!(
                        "the log of the attempt {} of the step {} of the run {} is too large to be read from its end",
                        answer.attempt, request.step, request.run_id
                    ),
                ));
            }
        }
    }
    Ok(answer)
}

/// The address of the run of a log request.
fn run_of(request: &RunLogRequest) -> RunRef {
    RunRef {
        space: request.space.clone(),
        workflow: request.workflow.clone(),
        run_id: request.run_id.clone(),
    }
}

/// `<which>` of the messages: the attempt that the request names, or the latest one.
fn which(request: &RunLogRequest) -> String {
    match request.attempt {
        Some(number) => format!("the attempt {number}"),
        None => "the latest attempt".to_owned(),
    }
}

/// `<at>` of the records: the address of a run.
pub(crate) fn at(run: &RunRef) -> String {
    format!(
        "{} of the workflow {} of the space {}",
        run.run_id, run.workflow, run.space
    )
}

/// `<chain>` of the records: the error, then every cause in turn after `: `.
pub(crate) fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// Message M1: there is no such run.
fn no_run(run: &RunRef) -> ApiError {
    ApiError::new(
        ErrorCode::NotFound,
        format!(
            "the workflow {} of the space {} has no run {}",
            run.workflow, run.space, run.run_id
        ),
    )
}

/// Record W6 and message M2: a run that is there and could not be read.
fn show_failed(run: &RunRef, what: &str) -> ApiError {
    log::error!("run_show of the run {} failed: {what}", at(run));
    ApiError::new(
        ErrorCode::Internal,
        format!(
            "the run {} of the workflow {} of the space {} could not be read",
            run.run_id, run.workflow, run.space
        ),
    )
}

/// The text of record W7.
fn log_record(request: &RunLogRequest, what: &str) -> String {
    format!(
        "run_log of the step {} of the run {} failed: {what}",
        request.step,
        at(&run_of(request))
    )
}

/// Record W7 and message M9: a log that could not be read.
fn log_failed(request: &RunLogRequest, what: &str) -> ApiError {
    log::error!("{}", log_record(request, what));
    ApiError::new(
        ErrorCode::Internal,
        format!(
            "the log of the step {} of the run {} could not be read",
            request.step, request.run_id
        ),
    )
}
