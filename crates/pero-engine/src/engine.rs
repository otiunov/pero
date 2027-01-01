//! The engine value and the creation of a run.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pero_config::{SecretProvider, Spaces};
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{
    Actor, RunContext, RunState, RunStatus, StateFile, StepKey, StepState, StepStatus, Trigger,
};
use pero_contracts::workflow::{ParamName, ParamValue, Workflow};
use pero_contracts::{
    ContentHash, Interval, RunId, SharedClock, SpaceName, Timestamp, WorkflowName,
};
use pero_state::{CreateRunError, HistoryStore, NewRun, RunStore, WorkflowStore};
use tokio::task::JoinHandle;

use crate::checker::{NoChecker, ResultChecker};
use crate::error::{RunError, StartRunError};
use crate::gate::{Gate, Unlimited};
use crate::held::{HeldRuns, Hold};
use crate::launch::StepLauncher;
use crate::notify::NoHistory;
use crate::run::{Plan, drive};

/// How many run ids `start_run` tries.
pub const RUN_ID_TRIES: u32 = 16;

/// What the engine needs of the machine.
#[derive(Debug, Clone)]
pub struct EngineSettings {
    pub(crate) path: String,
    pub(crate) machine: String,
}

impl EngineSettings {
    /// `path` is the `PATH` of every step (`pero_config::Config::path()`), `machine` the host name.
    pub fn new(path: impl Into<String>, machine: impl Into<String>) -> EngineSettings {
        EngineSettings {
            path: path.into(),
            machine: machine.into(),
        }
    }
}

/// The start of one run.
#[derive(Debug, Clone)]
pub struct RunStart {
    space: SpaceName,
    workflow: WorkflowName,
    trigger: Trigger,
    started_by: Actor,
    interval: Interval,
    entropy: u32,
    params: BTreeMap<ParamName, ParamValue>,
}

impl RunStart {
    /// A run that a caller starts: `Trigger::Manual`.
    pub fn manual(
        space: SpaceName,
        workflow: WorkflowName,
        started_by: Actor,
        interval: Interval,
        entropy: u32,
    ) -> RunStart {
        RunStart {
            space,
            workflow,
            trigger: Trigger::Manual,
            started_by,
            interval,
            entropy,
            params: BTreeMap::new(),
        }
    }

    /// A run of the schedule: `Trigger::Schedule { scheduled_for }`, started by `Actor::Daemon`.
    pub fn scheduled(
        space: SpaceName,
        workflow: WorkflowName,
        scheduled_for: Timestamp,
        interval: Interval,
        entropy: u32,
    ) -> RunStart {
        RunStart {
            space,
            workflow,
            trigger: Trigger::Schedule { scheduled_for },
            started_by: Actor::Daemon,
            interval,
            entropy,
            params: BTreeMap::new(),
        }
    }

    /// The parameter values that the caller gave. The last call wins.
    pub fn params(mut self, params: BTreeMap<ParamName, ParamValue>) -> RunStart {
        self.params = params;
        self
    }
}

/// A run that the engine drives: one that it created, or one that it adopted. Dropping it
/// changes nothing: the run goes on.
#[derive(Debug)]
pub struct StartedRun {
    pub(crate) summary: RunSummary,
    pub(crate) task: JoinHandle<Result<RunStatus, RunError>>,
}

impl StartedRun {
    /// The run as it was created, with the status `queued`; for an adopted run, the run as
    /// `Engine::adopt` read it.
    pub fn summary(&self) -> &RunSummary {
        &self.summary
    }

    /// `summary().run_ref()`.
    pub fn run_ref(&self) -> RunRef {
        self.summary.run_ref()
    }

    /// Completes when the engine has stopped driving the run, with the status it left.
    pub async fn end(self) -> Result<RunStatus, RunError> {
        let run = self.run_ref();
        match self.task.await {
            Ok(answer) => answer,
            // The run task panicked, or the runtime was dropped under it.
            Err(_) => Err(RunError::Gone { run }),
        }
    }
}

/// The run engine. A clone is the same engine.
///
/// An engine that drives no run and holds no run at rest has no task, no timer and no
/// thread, and holds nothing but the values it was built with. A run that rests in needs
/// attention costs one entry of a private list: its address and its run permit, which the
/// engine keeps until it is dropped.
pub struct Engine<S, P, L, G = Unlimited, H = NoHistory, C = NoChecker> {
    pub(crate) store: Rc<S>,
    pub(crate) spaces: Rc<Spaces>,
    pub(crate) secrets: Rc<P>,
    pub(crate) launcher: Rc<L>,
    pub(crate) gate: Rc<G>,
    /// The run history that the notifications read.
    pub(crate) history: Rc<H>,
    /// Who makes the result checks. The engine holds it as a value and starts nothing for it.
    pub(crate) checker: Rc<C>,
    pub(crate) clock: SharedClock,
    pub(crate) settings: Rc<EngineSettings>,
    /// The runs that this engine drives, adopts or holds at rest.
    pub(crate) held: Rc<HeldRuns>,
}

impl<S, P, L, G, H, C> Clone for Engine<S, P, L, G, H, C> {
    fn clone(&self) -> Engine<S, P, L, G, H, C> {
        Engine {
            store: Rc::clone(&self.store),
            spaces: Rc::clone(&self.spaces),
            secrets: Rc::clone(&self.secrets),
            launcher: Rc::clone(&self.launcher),
            gate: Rc::clone(&self.gate),
            history: Rc::clone(&self.history),
            checker: Rc::clone(&self.checker),
            clock: SharedClock::clone(&self.clock),
            settings: Rc::clone(&self.settings),
            held: Rc::clone(&self.held),
        }
    }
}

impl<S, P, L> Engine<S, P, L, Unlimited, NoHistory, NoChecker>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
{
    /// An engine with the gate that admits everything, the history that knows no run and
    /// no result checker: every result check of such an engine fails, and says why.
    pub fn new(
        store: Rc<S>,
        spaces: Rc<Spaces>,
        secrets: Rc<P>,
        launcher: Rc<L>,
        clock: SharedClock,
        settings: EngineSettings,
    ) -> Engine<S, P, L, Unlimited, NoHistory, NoChecker> {
        Engine {
            store,
            spaces,
            secrets,
            launcher,
            gate: Rc::new(Unlimited),
            history: Rc::new(NoHistory),
            checker: Rc::new(NoChecker),
            clock,
            settings: Rc::new(settings),
            held: Rc::default(),
        }
    }
}

/// The accepted version of a workflow that a run is created from.
pub(crate) struct Accepted {
    /// The version of the accepted record.
    pub(crate) version: u32,
    /// The source root of the accepted record, text unchanged.
    pub(crate) source_root: Option<String>,
    /// The hash of `bytes`.
    pub(crate) hash: ContentHash,
    /// The bytes of the accepted copy.
    pub(crate) bytes: Vec<u8>,
    /// The workflow that the check read from `bytes`.
    pub(crate) workflow: Workflow,
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// The same engine with another gate.
    ///
    /// Call it before the engine starts or adopts a run: the engine that it returns holds
    /// no run. It has a list of its own, which is empty, so it would adopt a run that the
    /// first engine still drives, and a run that rests in the first engine would stay
    /// there with its run permit.
    pub fn with_gate<G2: Gate + 'static>(self, gate: Rc<G2>) -> Engine<S, P, L, G2, H, C> {
        Engine {
            store: self.store,
            spaces: self.spaces,
            secrets: self.secrets,
            launcher: self.launcher,
            gate,
            history: self.history,
            checker: self.checker,
            clock: self.clock,
            settings: self.settings,
            held: Rc::default(),
        }
    }

    /// The same engine with the run history that the notifications read.
    ///
    /// Call it before the engine starts or adopts a run: the engine that it returns holds
    /// no run. It has a list of its own, which is empty, so it would adopt a run that the
    /// first engine still drives, and a run that rests in the first engine would stay
    /// there with its run permit.
    pub fn with_history<H2: HistoryStore + 'static>(
        self,
        history: Rc<H2>,
    ) -> Engine<S, P, L, G, H2, C> {
        Engine {
            store: self.store,
            spaces: self.spaces,
            secrets: self.secrets,
            launcher: self.launcher,
            gate: self.gate,
            history,
            checker: self.checker,
            clock: self.clock,
            settings: self.settings,
            held: Rc::default(),
        }
    }

    /// The same engine with the checker that makes its result checks.
    ///
    /// Call it before the engine starts or adopts a run: the engine that it returns holds
    /// no run. It has a list of its own, which is empty, so it would adopt a run that the
    /// first engine still drives, and a run that rests in the first engine would stay
    /// there with its run permit.
    pub fn with_checker<C2: ResultChecker + 'static>(
        self,
        checker: Rc<C2>,
    ) -> Engine<S, P, L, G, H, C2> {
        Engine {
            store: self.store,
            spaces: self.spaces,
            secrets: self.secrets,
            launcher: self.launcher,
            gate: self.gate,
            history: self.history,
            checker,
            clock: self.clock,
            settings: self.settings,
            held: Rc::default(),
        }
    }

    /// Starts the run task of a run and answers with its handle. `hold` is the place of
    /// the run in the list of this engine: the run leaves the list when its task ends, in
    /// whatever way, unless it ends at rest in needs attention. Then the run stays in the
    /// list, with its run permit.
    pub(crate) fn spawn(
        &self,
        plan: Plan,
        hold: Option<Hold>,
    ) -> JoinHandle<Result<RunStatus, RunError>> {
        let engine = self.clone();
        tokio::task::spawn_local(async move {
            let (answer, permit) = drive(engine, plan).await;
            match (&answer, hold) {
                (Ok(RunStatus::NeedsAttention), Some(hold)) => hold.rest(Box::new(permit)),
                (_, hold) => {
                    // The run permit goes back first, and then the run leaves the list.
                    drop(permit);
                    drop(hold);
                }
            }
            answer
        })
    }

    /// Creates a run and starts driving it. Must be called on the local runtime.
    ///
    /// The run starts from the accepted copy of the workflow in the store, which is checked
    /// again here. When this returns `Ok`, the run exists with the status `queued` and its
    /// run task has done nothing yet: no gate, no provider and no launcher has been called.
    /// A start that fails before the creation has written nothing.
    pub async fn start_run(&self, start: RunStart) -> Result<StartedRun, StartRunError> {
        let Some(space) = self.spaces.get(&start.space) else {
            return Err(StartRunError::UnknownSpace { space: start.space });
        };
        let vars: BTreeMap<String, String> = space
            .vars()
            .iter()
            .map(|(key, value)| (key.as_str().to_owned(), value.clone()))
            .collect();

        let read = self
            .store
            .accepted_workflow(&start.space, &start.workflow)
            .await;
        let copy = match read {
            Ok(Some(copy)) => copy,
            Ok(None) => {
                return Err(StartRunError::NoWorkflow {
                    space: start.space,
                    workflow: start.workflow,
                });
            }
            Err(source) => {
                return Err(StartRunError::ReadWorkflow {
                    space: start.space,
                    workflow: start.workflow,
                    source: Box::new(source),
                });
            }
        };

        let check = pero_workflow::check_bytes(copy.yaml.as_bytes());
        let workflow = match check.result {
            Ok(workflow) => workflow,
            Err(source) => {
                return Err(StartRunError::Workflow {
                    space: start.space,
                    workflow: start.workflow,
                    version: copy.record.version,
                    source: Box::new(source),
                });
            }
        };
        let accepted = Accepted {
            version: copy.record.version,
            source_root: copy.record.source_root,
            hash: check.hash,
            bytes: copy.yaml.into_bytes(),
            workflow,
        };
        self.create(start, vars, accepted).await
    }

    /// Creates the run of `start` from a workflow that is already read, and starts its run
    /// task. `vars` are the variables of the space.
    pub(crate) async fn create(
        &self,
        start: RunStart,
        vars: BTreeMap<String, String>,
        accepted: Accepted,
    ) -> Result<StartedRun, StartRunError> {
        let (params, overridden) = run_params(&start, &accepted.workflow)?;

        let now = self.clock.now();
        let run_id = RunId::new(now, start.entropy);
        let mut new = NewRun {
            state: RunState {
                format: RunState::FORMAT,
                run_id: run_id.clone(),
                space: start.space.clone(),
                workflow: start.workflow.clone(),
                status: RunStatus::Queued,
                started_at: now,
                ended_at: None,
                requests: Vec::new(),
            },
            context: RunContext {
                format: RunContext::FORMAT,
                run_id: run_id.clone(),
                space: start.space.clone(),
                workflow: start.workflow.clone(),
                workflow_version: accepted.version,
                workflow_hash: accepted.hash,
                trigger: start.trigger,
                started_by: start.started_by,
                started_at: now,
                interval: start.interval,
                run_attempt: 1,
                params,
                overridden,
                vars,
                source_root: accepted.source_root,
            },
            workflow: accepted.bytes,
            steps: accepted
                .workflow
                .steps
                .iter()
                .map(|step| StepState {
                    format: StepState::FORMAT,
                    run_id: run_id.clone(),
                    step: StepKey::Step(step.id.clone()),
                    status: StepStatus::Waiting,
                    not_run: None,
                    reused_from: None,
                    retry_at: None,
                    invocation: None,
                    attempts: Vec::new(),
                })
                .collect(),
        };

        let mut tried = 0;
        loop {
            match self.store.create_run(&new).await {
                Ok(()) => break,
                Err(CreateRunError::IdTaken { .. }) => {
                    tried += 1;
                    if tried >= RUN_ID_TRIES {
                        return Err(StartRunError::IdsTaken {
                            space: start.space,
                            workflow: start.workflow,
                            tried: RUN_ID_TRIES,
                        });
                    }
                    // The next try has the time of its own moment and the next entropy.
                    let now = self.clock.now();
                    stamp(
                        &mut new,
                        &RunId::new(now, start.entropy.wrapping_add(tried)),
                        now,
                    );
                }
                Err(source) => {
                    return Err(StartRunError::Create {
                        space: start.space,
                        workflow: start.workflow,
                        source: Box::new(source),
                    });
                }
            }
        }

        let summary = RunSummary::new(&new.state, &new.context);
        let run = new.run_ref();
        log::info!(
            "run {} of the workflow {} in the space {}: created from version {}",
            run.run_id,
            run.workflow,
            run.space,
            new.context.workflow_version
        );
        let plan = Plan {
            run,
            workflow: accepted.workflow,
            context: new.context,
            state: new.state,
            steps: new.steps,
            entries: Vec::new(),
        };
        // The run is in the list from this moment. The list cannot hold it already: the
        // store has just created the run, so no run of this address had a folder.
        let hold = Hold::take(&self.held, &plan.run);
        let task = self.spawn(plan, hold);
        Ok(StartedRun { summary, task })
    }
}

/// The parameters of a run and the names that the caller gave, or the first refusal.
fn run_params(
    start: &RunStart,
    workflow: &Workflow,
) -> Result<(BTreeMap<String, serde_json::Value>, BTreeSet<String>), StartRunError> {
    if let Some(name) = start
        .params
        .keys()
        .find(|name| !workflow.params.contains_key(*name))
    {
        return Err(StartRunError::UnknownParam {
            workflow: start.workflow.clone(),
            name: name.clone(),
        });
    }
    let mut params = BTreeMap::new();
    let mut overridden = BTreeSet::new();
    for (name, definition) in &workflow.params {
        let value = match start.params.get(name) {
            Some(given) => {
                if let Err(source) = definition.check_value(given) {
                    return Err(StartRunError::ParamValue {
                        workflow: start.workflow.clone(),
                        name: name.clone(),
                        source: Box::new(source),
                    });
                }
                if matches!(given, ParamValue::String(text) if text.contains('\0')) {
                    return Err(StartRunError::ParamNul {
                        workflow: start.workflow.clone(),
                        name: name.clone(),
                    });
                }
                overridden.insert(name.as_str().to_owned());
                given
            }
            None => &definition.default,
        };
        params.insert(name.as_str().to_owned(), json_value(value));
    }
    Ok((params, overridden))
}

/// A parameter value as the JSON value of the run context.
fn json_value(value: &ParamValue) -> serde_json::Value {
    match value {
        ParamValue::String(text) => serde_json::Value::String(text.clone()),
        ParamValue::Number(number) => serde_json::Value::Number(number.clone()),
        ParamValue::Bool(flag) => serde_json::Value::Bool(*flag),
    }
}

/// Gives the documents of a run that is not created yet another id and start time.
fn stamp(new: &mut NewRun, run_id: &RunId, now: Timestamp) {
    new.state.run_id = run_id.clone();
    new.state.started_at = now;
    new.context.run_id = run_id.clone();
    new.context.started_at = now;
    for step in &mut new.steps {
        step.run_id = run_id.clone();
    }
}
