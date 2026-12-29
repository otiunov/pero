//! Workflow: YAML parsing and validation, which is layer 1 of the preflight check, and the
//! fire times of a schedule.
//!
//! This crate reads a workflow file: [`parse_bytes`] takes the bytes of a file and gives the
//! [`Workflow`](pero_contracts::workflow::Workflow) they hold, or one [`ParseError`], the first
//! fault in a fixed order. [`parse`] does the same for a text. Both are functions of their
//! argument alone: they read no file, no clock and no environment, and they print nothing.
//!
//! Reading answers one question: is this text a workflow value? Whether that value can run
//! (its steps, their needs, the timeouts, the parameters) is validation, which takes the value
//! and never the text.
//!
//! A workflow file is UTF-8, has at most [`MAX_WORKFLOW_BYTES`] bytes and holds one YAML
//! document without anchors, aliases, merge keys and tags. A [`ParseError`] names its
//! [`Place`] as a line and a column, and its `Display` text is the whole finding: one bounded
//! sentence.
//!
//! [`validate()`] takes a workflow that was read and gives every fault it has as a
//! [`ValidationError`], in a fixed order: the faults about no single command first (variables,
//! parameters, the schedule, the default timeout, the number of steps, shared step ids,
//! cycles, lists that are too long), then the faults of the commands, the steps in the order of the file and
//! after them the commands of the hook and notification lists. A workflow has at most
//! [`MAX_STEPS`] steps and each list at most [`MAX_LIST_COMMANDS`] commands, and the list of
//! faults is cut at [`MAX_FAULTS`]. A fault about a command names it by its key, and
//! [`ValidationError::finding`] gives the finding of the preflight check. Validation judges
//! nothing that needs a space: secrets, variables, pools, folders, programs and schema files
//! are layer 2.
//!
//! Of `schedule`, validation judges the expression and the zone. `schedule.cron` must be a
//! cron expression of the dialect of Pero, which [`CronExpr::parse`] reads: five fields
//! (minute, hour, day of month, month, day of week) of numbers, lists, ranges and steps, and
//! nothing else. It is judged also when the schedule is switched off. `schedule.timezone`,
//! when it is written, must be `UTC` or a name of the time zone database of the system, which
//! [`Zone::named`] looks up; that lookup is the one thing that validation reads, and it
//! happens only for a zone that is written and is not `UTC`. The zone of a workflow that
//! names none is the zone of its space and is not judged here.
//!
//! A [`Timetable`] is an expression in a zone, and it gives the fire times as moments in UTC:
//! [`Timetable::next_after`] and [`Timetable::last_at_or_before`] a moment, and
//! [`Timetable::last_interval`], the interval that a run covers, from the fire time before to
//! the fire time itself. A schedule whose hour field names all 24 hours fires by elapsed
//! time: a local time that a change of the clock skips has no fire time, and one that
//! happens twice has two. Every other schedule names times of day, and each fires once: at
//! the first moment at which the clock of the zone shows that time or has passed it, so a
//! time that does not exist fires at the first moment after the gap, and one that happens
//! twice fires the first time only. These functions take a moment and never read a clock.
//!
//! [`check_bytes`] is the whole of layer 1 for the bytes of one file: it reads them,
//! validates what was read and returns a [`FileCheck`], the content hash of exactly these
//! bytes with the workflow or a [`FileError`]. A file that does not read has one finding, the
//! fault of reading, and is not validated.

mod check;
mod cron;
mod error;
mod fault;
mod read;
mod timetable;
mod validate;
mod zone;

pub use check::{FileCheck, FileError, check_bytes};
pub use cron::{CronError, CronExpr, CronField};
pub use error::{ParseError, Place};
pub use fault::{TextField, ValidationError};
pub use read::{MAX_WORKFLOW_BYTES, parse, parse_bytes};
pub use timetable::{ScheduleError, Timetable};
pub use validate::{MAX_FAULTS, MAX_LIST_COMMANDS, MAX_STEPS, validate};
pub use zone::{Zone, ZoneError};
