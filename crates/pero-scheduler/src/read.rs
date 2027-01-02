//! Reading one workflow from the store: is it on the schedule, and with which timetable.

use std::num::NonZeroU32;

use pero_config::Space;
use pero_contracts::WorkflowName;
use pero_contracts::api::ScheduleStatus;
use pero_contracts::workflow::OnOverlap;
use pero_state::{ReadWorkflowError, WorkflowStore};
use pero_workflow::{ParseError, ScheduleError, Timetable};

/// What the scheduler keeps of a workflow that is on the schedule. The workflow itself and
/// the text of its file are dropped before this is returned.
pub(crate) struct Plan {
    pub(crate) timetable: Timetable,
    /// `schedule.cron` as the copy has it.
    pub(crate) cron: String,
    /// `schedule.timezone` as the copy has it.
    pub(crate) timezone: Option<String>,
    pub(crate) max_runs: NonZeroU32,
    pub(crate) on_overlap: OnOverlap,
}

/// What the store says about a workflow.
pub(crate) enum Found {
    /// On the schedule, and its schedule gives a timetable.
    On(Box<Plan>),
    /// Not on the schedule, or the store has no accepted version.
    Off,
}

/// Why a workflow cannot be scheduled.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadError {
    #[error("cannot read the accepted copy")]
    Copy(#[source] Box<ReadWorkflowError>),
    #[error("the accepted copy does not parse")]
    Parse(#[source] Box<ParseError>),
    #[error("cannot read the paused state")]
    Paused(#[source] Box<ReadWorkflowError>),
    #[error("the schedule gives no fire times")]
    Schedule(#[source] ScheduleError),
}

/// Reads the accepted copy of a workflow, parses it and reads its paused state. The copy is
/// not validated: it was checked when it was accepted, and the engine checks it again.
pub(crate) async fn read<S: WorkflowStore>(
    store: &S,
    space: &Space,
    workflow: &WorkflowName,
) -> Result<Found, ReadError> {
    let copy = match store.accepted_workflow(space.name(), workflow).await {
        Ok(Some(copy)) => copy,
        Ok(None) => return Ok(Found::Off),
        Err(source) => return Err(ReadError::Copy(Box::new(source))),
    };
    let (schedule, max_runs, on_overlap) = {
        let parsed = pero_workflow::parse(&copy.yaml)
            .map_err(|source| ReadError::Parse(Box::new(source)))?;
        let (max_runs, on_overlap) = (parsed.max_runs(), parsed.on_overlap());
        (parsed.schedule, max_runs, on_overlap)
    };
    // Neither the text of the file nor the workflow outlives this point.
    drop(copy);

    let paused = store
        .paused_state(space.name(), workflow)
        .await
        .map_err(|source| ReadError::Paused(Box::new(source)))?;
    let status = ScheduleStatus::new(schedule.as_ref(), paused.as_ref(), space.schedules_on());
    let Some(schedule) = schedule.filter(|_| status.active) else {
        return Ok(Found::Off);
    };
    let timetable = Timetable::of(&schedule, space.timezone()).map_err(ReadError::Schedule)?;
    Ok(Found::On(Box::new(Plan {
        timetable,
        cron: schedule.cron,
        timezone: schedule.timezone,
        max_runs,
        on_overlap,
    })))
}
