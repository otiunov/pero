//! The notifications of a run: which change of state fires one, the list that runs, and
//! the look-back that finds what the workflow said before.
//!
//! Nothing here is kept: the state before is read from the run history when a close needs
//! it, and forgotten with the answer.

use pero_contracts::StepId;
use pero_contracts::api::{RunListResponse, RunRef};
use pero_contracts::state::{CommandList, RunStatus, StepState, StepStatus};
use pero_contracts::workflow::{Hook, NotifyMode, Workflow};
use pero_state::{ForeignEntries, HistoryStore, ListRunsError, RunPage, RunQuery, RunScope};

/// How many pages of the run history one look-back reads at most.
pub const NOTIFY_LOOK_BACK: u32 = 16;

/// The history that knows no run: every page is empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoHistory;

impl HistoryStore for NoHistory {
    /// The empty page: no run, no `next`, not cut, nothing unlisted, nothing foreign.
    async fn list_runs(&self, _query: &RunQuery) -> Result<RunPage, ListRunsError> {
        Ok(RunPage {
            answer: RunListResponse {
                runs: Vec::new(),
                next: None,
            },
            cut: false,
            unlisted: Vec::new(),
            foreign: ForeignEntries::default(),
        })
    }
}

/// What a run says about its workflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    /// The run succeeded.
    Ok,
    /// The run failed or needs attention.
    Failing,
}

impl Health {
    /// What a run with this status says, if it says anything.
    pub fn of(status: RunStatus) -> Option<Health> {
        match status {
            RunStatus::Success => Some(Health::Ok),
            RunStatus::Failed | RunStatus::NeedsAttention => Some(Health::Failing),
            RunStatus::Queued | RunStatus::Running | RunStatus::Cancelled => None,
        }
    }
}

/// An event of the `notify` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyEvent {
    /// The workflow failed and was not failing before.
    Failed,
    /// The workflow succeeded and was failing before.
    Recovered,
}

impl NotifyEvent {
    /// `CommandList::NotifyFailed` or `CommandList::NotifyRecovered`.
    pub fn list(self) -> CommandList {
        match self {
            NotifyEvent::Failed => CommandList::NotifyFailed,
            NotifyEvent::Recovered => CommandList::NotifyRecovered,
        }
    }

    /// The event that can fire for a run that says `now`.
    pub(crate) fn of(now: Health) -> NotifyEvent {
        match now {
            Health::Failing => NotifyEvent::Failed,
            Health::Ok => NotifyEvent::Recovered,
        }
    }
}

/// The event that fires when a run says `now` and the newest earlier run of its workflow
/// that says anything said `before`; `None` for `before` when there is no such run.
pub fn notify_event(before: Option<Health>, now: Health) -> Option<NotifyEvent> {
    match (before, now) {
        (None | Some(Health::Ok), Health::Failing) => Some(NotifyEvent::Failed),
        (Some(Health::Failing), Health::Ok) => Some(NotifyEvent::Recovered),
        (Some(Health::Failing), Health::Failing) | (None | Some(Health::Ok), Health::Ok) => None,
    }
}

/// The commands of one event as they run: those of the workflow, and after them, unless
/// the workflow replaces the defaults, `defaults`, the default commands of the space.
pub fn notify_commands(workflow: &Workflow, event: NotifyEvent, defaults: &[Hook]) -> Vec<Hook> {
    let mut commands: Vec<Hook> = match (&workflow.notify, event) {
        (Some(notify), NotifyEvent::Failed) => notify.failed.clone(),
        (Some(notify), NotifyEvent::Recovered) => notify.recovered.clone(),
        (None, _) => Vec::new(),
    };
    match workflow.notify_mode() {
        NotifyMode::Extend => commands.extend_from_slice(defaults),
        NotifyMode::Replace => {}
    }
    commands
}

/// How a look-back ended.
#[derive(Debug)]
pub(crate) enum LookBack {
    /// The history answered: what the newest earlier run that says anything said, or
    /// `None` when the list ended without such a run.
    Before(Option<Health>),
    /// `NOTIFY_LOOK_BACK` pages held no run that says anything.
    Bound,
    /// A call of the history failed.
    Failed(ListRunsError),
}

/// Looks for what the workflow of `run` said before that run: one page of one run per
/// call, from the address of the run itself, along `next`.
///
/// Only the first run of a page and its `next` are read. A run that says nothing, a page
/// without a run, a page that was cut and a page that names an unlisted run are so passed
/// over in the same way: the next call follows `next`.
pub(crate) async fn look_back<H: HistoryStore>(history: &H, run: &RunRef) -> LookBack {
    let mut after = run.clone();
    for _ in 0..NOTIFY_LOOK_BACK {
        let query = RunQuery {
            scope: RunScope::Workflow {
                space: run.space.clone(),
                workflow: run.workflow.clone(),
            },
            active_only: false,
            after: Some(after),
            limit: 1,
        };
        let page = match history.list_runs(&query).await {
            Ok(page) => page,
            Err(error) => return LookBack::Failed(error),
        };
        let said = page
            .answer
            .runs
            .first()
            .and_then(|found| Health::of(found.status));
        if said.is_some() {
            return LookBack::Before(said);
        }
        match page.answer.next {
            Some(next) => after = next,
            None => return LookBack::Before(None),
        }
    }
    LookBack::Bound
}

/// The step that a command of a close is told as the failed one: the first lost step in
/// the order of `steps`, which is that of the workflow file; when none is lost, the first
/// failed step; `None` when there is neither.
pub(crate) fn failed_step(steps: &[StepState]) -> Option<StepId> {
    let first = |status: StepStatus| {
        steps
            .iter()
            .find(|state| state.status == status)
            .and_then(|state| state.step.as_step())
            .cloned()
    };
    first(StepStatus::Lost).or_else(|| first(StepStatus::Failed))
}
