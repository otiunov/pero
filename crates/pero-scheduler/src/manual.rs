//! The interval of a manual run that is started without dates.

use pero_config::Spaces;
use pero_contracts::{Interval, SpaceName, Timestamp, WorkflowName};
use pero_state::WorkflowStore;
use pero_workflow::Timetable;

use crate::error::ManualIntervalError;

/// The interval of a manual run of the workflow that is started at `now` without dates.
///
/// For a workflow with a schedule it is the interval that ends at the latest fire time at or
/// before `now`: the one that the latest scheduled run had, or would have had. Whether the
/// schedule is switched off or paused plays no part. For a workflow without a schedule, and
/// for a schedule that has no such interval, it is the empty interval at `now`.
///
/// It reads the accepted copy once and nothing else, and it writes nothing.
pub async fn manual_interval<S: WorkflowStore>(
    store: &S,
    spaces: &Spaces,
    space: &SpaceName,
    workflow: &WorkflowName,
    now: Timestamp,
) -> Result<Interval, ManualIntervalError> {
    let Some(found) = spaces.get(space) else {
        return Err(ManualIntervalError::UnknownSpace {
            space: space.clone(),
        });
    };
    let copy = match store.accepted_workflow(space, workflow).await {
        Ok(Some(copy)) => copy,
        Ok(None) => {
            return Err(ManualIntervalError::NoWorkflow {
                space: space.clone(),
                workflow: workflow.clone(),
            });
        }
        Err(source) => {
            return Err(ManualIntervalError::Read {
                space: space.clone(),
                workflow: workflow.clone(),
                source: Box::new(source),
            });
        }
    };
    let schedule = match pero_workflow::parse(&copy.yaml) {
        Ok(parsed) => parsed.schedule,
        Err(source) => {
            return Err(ManualIntervalError::Parse {
                space: space.clone(),
                workflow: workflow.clone(),
                source,
            });
        }
    };
    let scheduled = match schedule {
        Some(schedule) => match Timetable::of(&schedule, found.timezone()) {
            Ok(timetable) => timetable.last_interval(now),
            Err(source) => {
                return Err(ManualIntervalError::Schedule {
                    space: space.clone(),
                    workflow: workflow.clone(),
                    source,
                });
            }
        },
        None => None,
    };
    match scheduled {
        Some(interval) => Ok(interval),
        None => Interval::new(now, now)
            .map_err(|source| ManualIntervalError::Interval { at: now, source }),
    }
}
