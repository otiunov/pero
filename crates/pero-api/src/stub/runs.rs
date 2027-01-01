//! The runs of a seed: the three builders through which a test states a run.
//!
//! A run of the stub is a set of documents that a test stated. A builder only records: none of
//! its functions fails, and none compares what it is given with anything. The stub derives
//! nothing from a run: no status from the steps, no end time from a status, no attempt from a
//! retry setting.
//!
//! Each state document is built in one place of this file, so that a member that a contracts
//! task adds is one line here and one setter: the run state and the run context in
//! `RunSeed::new`, the step state in `StepSeed::state`, the invocation in
//! `StepSeed::invocation`, the attempt in `AttemptSeed::new` and the process in
//! `AttemptSeed::process`.
//!
//! An attempt carries its log (task 158-api-stub-run-log): the entries that `line`, `continued`
//! and `gap` of `AttemptSeed` state, held beside the `Attempt` and never inside a state
//! document. The log moves with the attempt into a step, a run and a seed; `run_log` of the
//! module `log` reads it, and no other command does.

use std::collections::{BTreeMap, BTreeSet};

use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Actor, Attempt, FailureReason, Invocation, LogStopCause, NotRunReason, ProcessRef, RunContext,
    RunRequest, RunRequestKind, RunState, RunStatus, StepKey, StepState, StepStatus, Trigger,
};
use pero_contracts::step_log::{LogEntry, LogGap, LogLine, LogStream};
use pero_contracts::workflow::ParamValue;
use pero_contracts::{ContentHash, FormatVersion, Interval, RunId, StepId, Timestamp};

/// One attempt of a step of a seeded run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptSeed {
    attempt: Attempt,
    /// The entries of the log, in the order in which they were added; `None` when nothing is
    /// where the log would be.
    log: Option<Vec<LogEntry>>,
}

impl AttemptSeed {
    /// The attempt with this number that started at this moment, and nothing else.
    pub fn new(number: u32, started_at: Timestamp) -> AttemptSeed {
        AttemptSeed {
            attempt: Attempt {
                number,
                started_at,
                ended_at: None,
                exit_code: None,
                signal: None,
                reason: None,
                detail: None,
                process: None,
                log_stop: None,
            },
            log: Some(Vec::new()),
        }
    }

    /// When the attempt ended.
    #[must_use]
    pub fn ended_at(mut self, at: Timestamp) -> AttemptSeed {
        self.attempt.ended_at = Some(at);
        self
    }

    /// The exit code of the command.
    #[must_use]
    pub fn exit_code(mut self, code: i32) -> AttemptSeed {
        self.attempt.exit_code = Some(code);
        self
    }

    /// The number of the signal that ended the command.
    #[must_use]
    pub fn signal(mut self, number: i32) -> AttemptSeed {
        self.attempt.signal = Some(number);
        self
    }

    /// Why the attempt failed.
    #[must_use]
    pub fn reason(mut self, reason: FailureReason) -> AttemptSeed {
        self.attempt.reason = Some(reason);
        self
    }

    /// One line that says more about the failure.
    #[must_use]
    pub fn detail(mut self, text: impl Into<String>) -> AttemptSeed {
        self.attempt.detail = Some(text.into());
        self
    }

    /// The process that was started for the attempt.
    #[must_use]
    pub fn process(mut self, pid: u32, start: impl Into<String>) -> AttemptSeed {
        self.attempt.process = Some(ProcessRef {
            pid,
            start: start.into(),
        });
        self
    }

    /// Why the wrapper gave up the log of the attempt. The log of the seed stays as it is.
    #[must_use]
    pub fn log_stop(mut self, cause: LogStopCause) -> AttemptSeed {
        self.attempt.log_stop = Some(cause);
        self
    }

    /// Adds a line to the log of the attempt: an entry that starts a line of output.
    #[must_use]
    pub fn line(self, at: Timestamp, stream: LogStream, text: impl Into<String>) -> AttemptSeed {
        self.entry(LogEntry::Line(LogLine {
            at,
            stream,
            continued: false,
            text: text.into(),
        }))
    }

    /// Adds a part of a line to the log: an entry that continues the latest entry of the
    /// same stream before it.
    #[must_use]
    pub fn continued(
        self,
        at: Timestamp,
        stream: LogStream,
        text: impl Into<String>,
    ) -> AttemptSeed {
        self.entry(LogEntry::Line(LogLine {
            at,
            stream,
            continued: true,
            text: text.into(),
        }))
    }

    /// Adds the note about a dropped middle to the log: `bytes` in `lines` entries were
    /// dropped at this place.
    #[must_use]
    pub fn gap(self, at: Timestamp, bytes: u64, lines: u64) -> AttemptSeed {
        self.entry(LogEntry::Gap(LogGap { at, bytes, lines }))
    }

    /// Says that nothing is where the log of the attempt would be: it was never written, or
    /// it was removed.
    #[must_use]
    pub fn without_log(mut self) -> AttemptSeed {
        self.log = None;
        self
    }

    /// The entries of the log, in their order; `None` when nothing is where the log would be.
    pub fn log(&self) -> Option<&[LogEntry]> {
        self.log.as_deref()
    }

    /// Adds an entry after those that the log has; a missing log starts anew with it.
    fn entry(mut self, entry: LogEntry) -> AttemptSeed {
        self.log.get_or_insert_with(Vec::new).push(entry);
        self
    }

    /// The attempt, as the step state holds it.
    pub(super) fn attempt(&self) -> &Attempt {
        &self.attempt
    }
}

/// The state of one command of a seeded run: a step, or a command of a hook or of a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepSeed {
    step: StepKey,
    status: StepStatus,
    not_run: Option<NotRunReason>,
    reused_from: Option<RunId>,
    retry_at: Option<Timestamp>,
    invocation: Option<Invocation>,
    /// The attempts, each with its log.
    attempts: Vec<AttemptSeed>,
}

impl StepSeed {
    /// The state of this command with this status, and nothing else.
    pub fn new(step: impl Into<StepKey>, status: StepStatus) -> StepSeed {
        StepSeed {
            step: step.into(),
            status,
            not_run: None,
            reused_from: None,
            retry_at: None,
            invocation: None,
            attempts: Vec::new(),
        }
    }

    /// Why the step was not run. The status stays as it is.
    #[must_use]
    pub fn not_run(mut self, reason: NotRunReason) -> StepSeed {
        self.not_run = Some(reason);
        self
    }

    /// The run whose output the step reuses. The status stays as it is.
    #[must_use]
    pub fn reused_from(mut self, run_id: &RunId) -> StepSeed {
        self.reused_from = Some(run_id.clone());
        self
    }

    /// When the next attempt is due. The status stays as it is.
    #[must_use]
    pub fn retry_at(mut self, at: Timestamp) -> StepSeed {
        self.retry_at = Some(at);
        self
    }

    /// What the latest attempt was started with. A later pair of `env` with the same name
    /// takes the place of an earlier one, and a second call replaces the whole invocation.
    #[must_use]
    pub fn invocation(
        mut self,
        command: impl Into<String>,
        workdir: impl Into<String>,
        machine: impl Into<String>,
        env: &[(&str, &str)],
    ) -> StepSeed {
        self.invocation = Some(Invocation {
            command: command.into(),
            workdir: workdir.into(),
            machine: machine.into(),
            env: env
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
        });
        self
    }

    /// Adds an attempt after those that the step has.
    #[must_use]
    pub fn attempt(mut self, attempt: AttemptSeed) -> StepSeed {
        self.attempts.push(attempt);
        self
    }

    /// The key of the command.
    pub(super) fn key(&self) -> &StepKey {
        &self.step
    }

    /// The attempts of the command with their logs, in the order in which they were added.
    pub(super) fn attempts(&self) -> &[AttemptSeed] {
        &self.attempts
    }

    /// The step state of this command in the run of this id.
    fn state(&self, run_id: &RunId) -> StepState {
        StepState {
            format: FormatVersion::V1,
            run_id: run_id.clone(),
            step: self.step.clone(),
            status: self.status,
            not_run: self.not_run.clone(),
            reused_from: self.reused_from.clone(),
            retry_at: self.retry_at,
            invocation: self.invocation.clone(),
            attempts: self
                .attempts
                .iter()
                .map(|seeded| seeded.attempt.clone())
                .collect(),
        }
    }
}

/// One run of a seed: its address, its documents and its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSeed {
    state: RunState,
    context: RunContext,
    /// The text of the workflow file that the run started from.
    yaml: String,
    /// The state of every command that `step` set, by its key.
    steps: BTreeMap<StepKey, StepSeed>,
}

impl RunSeed {
    /// A run at this address that the schedule started for `interval`, from the version
    /// `version` of the workflow whose file has the text `yaml`, with this status.
    pub fn new(
        run: &RunRef,
        version: u32,
        yaml: impl Into<String>,
        status: RunStatus,
        interval: Interval,
    ) -> RunSeed {
        let yaml = yaml.into();
        let started_at = run.run_id.start();
        RunSeed {
            state: RunState {
                format: FormatVersion::V1,
                run_id: run.run_id.clone(),
                space: run.space.clone(),
                workflow: run.workflow.clone(),
                status,
                started_at,
                ended_at: None,
                requests: Vec::new(),
            },
            context: RunContext {
                format: FormatVersion::V1,
                run_id: run.run_id.clone(),
                space: run.space.clone(),
                workflow: run.workflow.clone(),
                workflow_version: version,
                workflow_hash: ContentHash::of(yaml.as_bytes()),
                trigger: Trigger::Schedule {
                    scheduled_for: interval.end(),
                },
                started_by: Actor::Daemon,
                started_at,
                interval,
                run_attempt: 1,
                params: BTreeMap::new(),
                overridden: BTreeSet::new(),
                vars: BTreeMap::new(),
                source_root: None,
            },
            yaml,
            steps: BTreeMap::new(),
        }
    }

    /// The status of the run.
    #[must_use]
    pub fn status(mut self, status: RunStatus) -> RunSeed {
        self.state.status = status;
        self
    }

    /// When the run started, in its state and in its context. The run id stays as it is.
    #[must_use]
    pub fn started_at(mut self, at: Timestamp) -> RunSeed {
        self.state.started_at = at;
        self.context.started_at = at;
        self
    }

    /// When the run ended.
    #[must_use]
    pub fn ended_at(mut self, at: Timestamp) -> RunSeed {
        self.state.ended_at = Some(at);
        self
    }

    /// A run that the user `by` started with the start command.
    #[must_use]
    pub fn manual(mut self, by: impl Into<String>) -> RunSeed {
        self.context.trigger = Trigger::Manual;
        self.context.started_by = Actor::User { name: by.into() };
        self.context.run_attempt = 1;
        self
    }

    /// A rerun that the user `by` started.
    #[must_use]
    pub fn rerun(
        mut self,
        by: impl Into<String>,
        based_on: &RunId,
        from_step: &StepId,
        run_attempt: u32,
    ) -> RunSeed {
        self.context.trigger = Trigger::Rerun {
            based_on: based_on.clone(),
            from_step: from_step.clone(),
        };
        self.context.started_by = Actor::User { name: by.into() };
        self.context.run_attempt = run_attempt;
        self
    }

    /// A parameter that has its default value.
    #[must_use]
    pub fn default_param(mut self, name: impl Into<String>, value: ParamValue) -> RunSeed {
        let name = name.into();
        self.context.overridden.remove(&name);
        self.context.params.insert(name, json_of(value));
        self
    }

    /// A parameter whose value the caller gave.
    #[must_use]
    pub fn given_param(mut self, name: impl Into<String>, value: ParamValue) -> RunSeed {
        let name = name.into();
        self.context.overridden.insert(name.clone());
        self.context.params.insert(name, json_of(value));
        self
    }

    /// A variable of the space as the run started.
    #[must_use]
    pub fn var(mut self, name: impl Into<String>, value: impl Into<String>) -> RunSeed {
        self.context.vars.insert(name.into(), value.into());
        self
    }

    /// Adds a cancel or a resume command of the user `by` after those that the run has.
    #[must_use]
    pub fn request(
        mut self,
        kind: RunRequestKind,
        by: impl Into<String>,
        at: Timestamp,
    ) -> RunSeed {
        self.record(kind, Actor::User { name: by.into() }, at);
        self
    }

    /// Adds a cancel or a resume command of this caller after those that the run has: the one
    /// place that builds a request, for a builder and for a command of the stub alike.
    pub(super) fn record(&mut self, kind: RunRequestKind, by: Actor, at: Timestamp) {
        self.state.requests.push(RunRequest { kind, by, at });
    }

    /// How a run that a command of the stub creates was started: its trigger, the caller as
    /// the access crate names it, and its run attempt.
    #[must_use]
    pub(super) fn begun(mut self, trigger: Trigger, by: Actor, run_attempt: u32) -> RunSeed {
        self.context.trigger = trigger;
        self.context.started_by = by;
        self.context.run_attempt = run_attempt;
        self
    }

    /// Sets the state of the command that `step` names.
    #[must_use]
    pub fn step(mut self, step: StepSeed) -> RunSeed {
        self.steps.insert(step.step.clone(), step);
        self
    }

    /// The address of the run.
    pub fn run_ref(&self) -> RunRef {
        RunRef {
            space: self.state.space.clone(),
            workflow: self.state.workflow.clone(),
            run_id: self.state.run_id.clone(),
        }
    }

    /// The run state.
    pub fn state(&self) -> &RunState {
        &self.state
    }

    /// The run context.
    pub fn context(&self) -> &RunContext {
        &self.context
    }

    /// The text of the workflow file that the run started from.
    pub fn yaml(&self) -> &str {
        &self.yaml
    }

    /// The state that `step` set for the command of this key, with the logs of its attempts.
    pub(super) fn step_seed(&self, step: &StepKey) -> Option<&StepSeed> {
        self.steps.get(step)
    }

    /// The commands that have a state, in the order of `StepKey`.
    pub(super) fn step_seeds(&self) -> impl Iterator<Item = &StepSeed> {
        self.steps.values()
    }

    /// The step states of the run, in the order of `StepKey`.
    pub fn step_states(&self) -> Vec<StepState> {
        self.steps
            .values()
            .map(|step| step.state(&self.state.run_id))
            .collect()
    }
}

/// The JSON value of the value of a parameter: a text, a number or a boolean, which is what
/// the value is written as.
fn json_of(value: ParamValue) -> serde_json::Value {
    match value {
        ParamValue::String(text) => serde_json::Value::String(text),
        ParamValue::Number(number) => serde_json::Value::Number(number),
        ParamValue::Bool(flag) => serde_json::Value::Bool(flag),
    }
}
