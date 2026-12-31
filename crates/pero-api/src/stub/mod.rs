//! The stub engine of the tasks 154-api-stub, 156-api-stub-apply, 151-api-runs,
//! 158-api-stub-run-log and 155-api-stub-reload: a [`Backend`](pero_contracts::api::Backend) in
//! memory, for the tests of the clients.
//!
//! A test builds a [`Seed`] through its functions, gives it to [`Stub::new`], serves the stub
//! with `Commands::new(stub)` and reads back with [`Stub::snapshot`] what a command changed.
//! The stub is no part of the daemon: nothing outside this module and outside test code names
//! it, so the binary holds none of it.
//!
//! Its code starts no task, no thread and no process, reads and writes no file, reads no
//! environment variable, and takes the time only from the clock that `Stub::new` was given. The
//! one exception is inside the one call that layer 1 of a check is,
//! `pero_workflow::check_bytes`: for a text that names a time zone other than `UTC` that function
//! reads the time zone database of the system. A caller passes `pero_access::admit`, with the
//! users, the administrators and the grants of the seed.
//!
//! Fifteen commands are served: `workflow_list`, `workflow_show`, `workflow_schema`,
//! `workflow_check`, `workflow_apply`, `workflow_delete`, `workflow_pause`, `workflow_resume`,
//! `daemon_status`, `daemon_reload`, `secret_names`, `space_vars`, `run_list`, `run_show` and
//! `run_log`. The check is in the module `check`, the apply and the delete in the module
//! `change`, the reload in the module `reload`, the list and the view of runs in the module
//! `list`, the log of an attempt in the module `log`. The other four, `run_start`,
//! `run_rerun`, `run_resume` and `run_cancel`, are answered `unavailable` until the task 159
//! serves them.
//!
//! Runs do not execute. A run is a set of documents that a test stated through the builders of
//! the module `runs` ([`RunSeed`], [`StepSeed`], [`AttemptSeed`]), with the text of the workflow
//! file that it started from and, for every attempt, the entries of its log. Nothing changes a
//! run but [`Stub::set_run`], which stands in for everything that a daemon does to a run by
//! itself, a command that writes on to its log among it; no time that passes on the clock
//! does. `pero_workflow::parse` reads the copy of a run in `Stub::new` and in `set_run`, and
//! nothing but its argument.
//!
//! Layer 1 of a check is the code of the daemon. Layers 2 and 3 are a model over the seed: the
//! names of the variables, the secrets and the pools of the space, the working directory as a
//! text under one apps root, and probes that end as the seed says. For the stub every folder
//! exists, and programs and schema files are not looked at.
//!
//! A reload is the four steps of the contract over the folder of a space, which a test states
//! with a [`FolderSeed`] (the module `folder`) and replaces with [`Stub::set_folder`]. Layer 1
//! of a file is again the code of the daemon, through the same one call. The rest is a model
//! over the seed: the files and the unreadable paths are those that the folder states, the
//! rest of layer 2 is the check above without probes, and a folder-managed space whose folder
//! the seed does not state is answered as a space that the reload cannot read. The stub reads
//! no folder and has no periodic check: a folder changes only when a test replaces it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pero_access::{
    AccessMap, AccessMapError, Admitted, AuthenticationError, Authenticator, Grants, Identity,
    Subject, admit,
};
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, Command, DaemonStatus, DaemonStatusRequest, ErrorCode, Handle,
    ManagedBy, RunCancelRequest, RunRef, RunRerunRequest, RunResumeRequest, RunStartRequest,
    SecretNamesRequest, SecretNamesResponse, SpaceStatus, SpaceVarsRequest, SpaceVarsResponse,
    StepLoad, WorkflowDetail, WorkflowListRequest, WorkflowListResponse, WorkflowPauseRequest,
    WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowSchemaResponse, WorkflowShowRequest,
    WorkflowSummary,
};
use pero_contracts::state::{AcceptedWorkflow, PausedState};
use pero_contracts::workflow::{PoolName, SecretName, VarName, Workflow};
use pero_contracts::{
    ContentHash, FormatVersion, RunId, SharedClock, SpaceName, StepId, WorkflowName,
};

use crate::server::workflow_schema_response;

mod change;
mod check;
mod folder;
mod list;
mod log;
mod reload;
mod runs;

pub use folder::FolderSeed;
pub use log::SeedLogError;
pub use runs::{AttemptSeed, RunSeed, StepSeed};

/// The version text of a seed that sets none: the version of this build of `pero-api`.
pub const DEFAULT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The global load of a seed that sets none.
pub const DEFAULT_STEPS: StepLoad = StepLoad {
    limit: 8,
    running: 0,
    waiting: 0,
};

/// The time zone of a space that has none and inherits none.
pub const DEFAULT_TIMEZONE: &str = "UTC";

/// How many addresses of one answer of `run_list` may give no run before the stub cuts the
/// answer: one answer examines at most `effective_limit() + 1 + RUN_LIST_SLACK` addresses.
pub const RUN_LIST_SLACK: u32 = 2;

/// How many lines one answer of `run_log` with `after` may pass over before the stub cuts
/// the answer: one answer examines at most `limit() + 1 + RUN_LOG_SLACK` entries, where
/// `limit()` is that of `LogBudget::of(&request)`.
pub const RUN_LOG_SLACK: u32 = 2;

/// The apps root of the stub: the folder under which a working directory is looked for
/// that is not relative to the source of its workflow.
pub(crate) const APPS_ROOT: &str = "/srv/pero/apps";

/// The folder under which the stub puts the folder of a space that a seed does not state.
pub(crate) const SPACES_ROOT: &str = "/srv/pero/spaces";

/// The key of a workflow: its space, then its name, which is the order of a list.
type WorkflowKey = (SpaceName, WorkflowName);

/// The key of the probe of a step: the space, the name of the workflow and the id of the step.
type ProbeKey = (SpaceName, WorkflowName, StepId);

/// The key of a run: its space, then its workflow, then its run id, which is the order in
/// which the copies of the runs of a seed are checked. It is not the order of a list.
type RunKey = (SpaceName, WorkflowName, RunId);

/// The key of an address.
fn run_key(run: &RunRef) -> RunKey {
    (run.space.clone(), run.workflow.clone(), run.run_id.clone())
}

/// What a seed holds at an address that it names.
#[derive(Debug, Clone, PartialEq, Eq)]
enum RunSlot {
    /// A run.
    Run(Box<RunSeed>),
    /// A mark: no run can be used at this address.
    Unusable,
}

/// What a seed holds for one space that it names.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SpaceSeed {
    /// The management mode, once `space` has defined the space.
    managed_by: Option<ManagedBy>,
    parent: Option<SpaceName>,
    timezone: Option<String>,
    schedules_on: bool,
    /// The level of the user of a name.
    grants: BTreeMap<String, AccessLevel>,
    vars: BTreeMap<VarName, String>,
    /// Names only: a seed has no value of a secret.
    secrets: BTreeSet<SecretName>,
    pools: BTreeMap<PoolName, StepLoad>,
    /// The folder of the space, when the seed states it.
    folder: Option<FolderSeed>,
}

impl Default for SpaceSeed {
    fn default() -> SpaceSeed {
        SpaceSeed {
            managed_by: None,
            parent: None,
            timezone: None,
            schedules_on: true,
            grants: BTreeMap::new(),
            vars: BTreeMap::new(),
            secrets: BTreeSet::new(),
            pools: BTreeMap::new(),
            folder: None,
        }
    }
}

/// A workflow of a seed: the record and the text of the accepted copy.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WorkflowSeed {
    record: AcceptedWorkflow,
    yaml: String,
}

/// What a test gives to a stub, and what it reads back from it.
///
/// A seed is built through its functions and never as a literal. A function only records: a
/// later call with the same key takes the place of the earlier one, the order of the calls
/// does not matter, and [`Stub::new`] checks the whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seed {
    version: String,
    steps: StepLoad,
    daemon_vars: BTreeMap<VarName, String>,
    daemon_pools: BTreeMap<PoolName, StepLoad>,
    users: BTreeMap<u32, String>,
    administrators: BTreeSet<String>,
    /// Every space that a function named as its first argument. A space that only `parent`
    /// named as a parent, or only a record or a paused state named, has no entry.
    spaces: BTreeMap<SpaceName, SpaceSeed>,
    workflows: BTreeMap<WorkflowKey, WorkflowSeed>,
    paused: BTreeMap<WorkflowKey, PausedState>,
    /// The exit code with which the probe of a step ends. Naming a space here does not make
    /// it a space that the seed names.
    probes: BTreeMap<ProbeKey, i32>,
    /// The last version of a workflow that was removed. Naming a space here does not make it
    /// a space that the seed names either.
    removed: BTreeMap<WorkflowKey, u32>,
    /// A run or a mark at every address that `run` or `unusable_run` named. Naming a space
    /// here does not make it a space that the seed names: the space of a run is looked at
    /// after the checks of everything else.
    runs: BTreeMap<RunKey, RunSlot>,
}

impl Default for Seed {
    fn default() -> Seed {
        Seed::new()
    }
}

impl Seed {
    /// The seed with the version `DEFAULT_VERSION`, the global load `DEFAULT_STEPS` and
    /// nothing else.
    pub fn new() -> Seed {
        Seed {
            version: DEFAULT_VERSION.to_owned(),
            steps: DEFAULT_STEPS,
            daemon_vars: BTreeMap::new(),
            daemon_pools: BTreeMap::new(),
            users: BTreeMap::new(),
            administrators: BTreeSet::new(),
            spaces: BTreeMap::new(),
            workflows: BTreeMap::new(),
            paused: BTreeMap::new(),
            probes: BTreeMap::new(),
            removed: BTreeMap::new(),
            runs: BTreeMap::new(),
        }
    }

    /// The values of a space, made when a function names the space for the first time.
    fn in_space(&mut self, space: &SpaceName) -> &mut SpaceSeed {
        self.spaces.entry(space.clone()).or_default()
    }

    /// The text that `daemon_status` gives as `version`.
    #[must_use]
    pub fn version(mut self, version: impl Into<String>) -> Seed {
        self.version = version.into();
        self
    }

    /// The global load that `daemon_status` gives as `steps`.
    #[must_use]
    pub fn steps(mut self, load: StepLoad) -> Seed {
        self.steps = load;
        self
    }

    /// A variable set for all spaces.
    #[must_use]
    pub fn daemon_var(mut self, name: VarName, value: impl Into<String>) -> Seed {
        self.daemon_vars.insert(name, value.into());
        self
    }

    /// A pool of the daemon, with its load: the pool of that name for every space that has no
    /// nearer one.
    #[must_use]
    pub fn daemon_pool(mut self, name: PoolName, load: StepLoad) -> Seed {
        self.daemon_pools.insert(name, load);
        self
    }

    /// The name of the user with this user id.
    #[must_use]
    pub fn user(mut self, uid: u32, name: impl Into<String>) -> Seed {
        self.users.insert(uid, name.into());
        self
    }

    /// The user of this name is an administrator.
    #[must_use]
    pub fn administrator(mut self, name: impl Into<String>) -> Seed {
        self.administrators.insert(name.into());
        self
    }

    /// The space exists, with this management mode. Its other values stay.
    #[must_use]
    pub fn space(mut self, space: &SpaceName, managed_by: ManagedBy) -> Seed {
        self.in_space(space).managed_by = Some(managed_by);
        self
    }

    /// The parent of the space.
    #[must_use]
    pub fn parent(mut self, space: &SpaceName, parent: &SpaceName) -> Seed {
        self.in_space(space).parent = Some(parent.clone());
        self
    }

    /// The own time zone of the space. The text is not checked.
    #[must_use]
    pub fn timezone(mut self, space: &SpaceName, zone: impl Into<String>) -> Seed {
        self.in_space(space).timezone = Some(zone.into());
        self
    }

    /// The default for schedules of the space; `true` when never set.
    #[must_use]
    pub fn schedules_on(mut self, space: &SpaceName, on: bool) -> Seed {
        self.in_space(space).schedules_on = on;
        self
    }

    /// The level of the user of this name in the space.
    #[must_use]
    pub fn grant(mut self, space: &SpaceName, name: impl Into<String>, level: AccessLevel) -> Seed {
        self.in_space(space).grants.insert(name.into(), level);
        self
    }

    /// An own variable of the space.
    #[must_use]
    pub fn var(mut self, space: &SpaceName, name: VarName, value: impl Into<String>) -> Seed {
        self.in_space(space).vars.insert(name, value.into());
        self
    }

    /// The space has an own secret of this name. A seed holds no value of a secret.
    #[must_use]
    pub fn secret(mut self, space: &SpaceName, name: SecretName) -> Seed {
        self.in_space(space).secrets.insert(name);
        self
    }

    /// An own pool of the space, with its load.
    #[must_use]
    pub fn pool(mut self, space: &SpaceName, name: PoolName, load: StepLoad) -> Seed {
        self.in_space(space).pools.insert(name, load);
        self
    }

    /// The folder of a space.
    #[must_use]
    pub fn folder(mut self, space: &SpaceName, folder: FolderSeed) -> Seed {
        self.in_space(space).folder = Some(folder);
        self
    }

    /// The record of an accepted workflow and the text of its accepted copy.
    #[must_use]
    pub fn workflow(mut self, record: AcceptedWorkflow, yaml: impl Into<String>) -> Seed {
        let key = (record.space.clone(), record.workflow.clone());
        let yaml = yaml.into();
        self.workflows.insert(key, WorkflowSeed { record, yaml });
        self
    }

    /// The paused state of a workflow.
    #[must_use]
    pub fn paused(mut self, state: PausedState) -> Seed {
        let key = (state.space.clone(), state.workflow.clone());
        self.paused.insert(key, state);
        self
    }

    /// How the probe of one step ends when `workflow_check` runs layer 3.
    #[must_use]
    pub fn probe_exit(
        mut self,
        space: &SpaceName,
        workflow: &WorkflowName,
        step: &StepId,
        code: i32,
    ) -> Seed {
        let key = (space.clone(), workflow.clone(), step.clone());
        self.probes.insert(key, code);
        self
    }

    /// A run. A later call with a run of the same address takes its place.
    #[must_use]
    pub fn run(mut self, run: RunSeed) -> Seed {
        self.runs
            .insert(run_key(&run.run_ref()), RunSlot::Run(Box::new(run)));
        self
    }

    /// An address at which no run can be used. It takes the place of a run of that address.
    #[must_use]
    pub fn unusable_run(mut self, run: &RunRef) -> Seed {
        self.runs.insert(run_key(run), RunSlot::Unusable);
        self
    }

    /// The last version that a workflow had when it was removed. Only the unit tests of the
    /// crate call it: a command records the value itself, and a snapshot carries it.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn removed(
        mut self,
        space: &SpaceName,
        workflow: &WorkflowName,
        version: u32,
    ) -> Seed {
        self.removed
            .insert((space.clone(), workflow.clone()), version);
        self
    }

    /// The record that `workflow` set for this workflow of this space.
    pub fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Option<&AcceptedWorkflow> {
        self.workflows
            .get(&(space.clone(), workflow.clone()))
            .map(|seeded| &seeded.record)
    }

    /// The text that `workflow` set for this workflow of this space.
    pub fn workflow_yaml(&self, space: &SpaceName, workflow: &WorkflowName) -> Option<&str> {
        self.workflows
            .get(&(space.clone(), workflow.clone()))
            .map(|seeded| seeded.yaml.as_str())
    }

    /// The paused state of this workflow of this space, also when it has no record.
    pub fn paused_state(&self, space: &SpaceName, workflow: &WorkflowName) -> Option<&PausedState> {
        self.paused.get(&(space.clone(), workflow.clone()))
    }

    /// The folder that `folder` set for this space.
    pub fn folder_seed(&self, space: &SpaceName) -> Option<&FolderSeed> {
        self.spaces.get(space)?.folder.as_ref()
    }

    /// The run of this address, when the seed has one that can be used.
    pub fn run_seed(&self, run: &RunRef) -> Option<&RunSeed> {
        match self.runs.get(&run_key(run))? {
            RunSlot::Run(seeded) => Some(seeded),
            RunSlot::Unusable => None,
        }
    }

    /// True when `space` has defined the space.
    fn defines(&self, space: &SpaceName) -> bool {
        self.spaces
            .get(space)
            .is_some_and(|seeded| seeded.managed_by.is_some())
    }

    /// The parent of a space, when it has one.
    fn parent_of(&self, space: &SpaceName) -> Option<&SpaceName> {
        self.spaces.get(space)?.parent.as_ref()
    }

    /// The values of the parent of a space, when it has one.
    fn parent_seed(&self, space: &SpaceSeed) -> Option<&SpaceSeed> {
        self.spaces.get(space.parent.as_ref()?)
    }

    /// The checks of a seed, in their order, and what they yield: the mapping of the levels
    /// and the definition of every workflow.
    fn check(&self) -> Result<(AccessMap, BTreeMap<WorkflowKey, Workflow>), SeedError> {
        // 1. Every space that the seed names is defined.
        let named: BTreeSet<&SpaceName> = self
            .spaces
            .keys()
            .chain(self.spaces.values().filter_map(|s| s.parent.as_ref()))
            .chain(self.workflows.keys().map(|(space, _)| space))
            .chain(self.paused.keys().map(|(space, _)| space))
            .collect();
        if let Some(space) = named.into_iter().find(|space| !self.defines(space)) {
            return Err(SeedError::NoSpace {
                space: space.clone(),
            });
        }

        // 2. No space is its own parent.
        for (space, seeded) in &self.spaces {
            if seeded.parent.as_ref() == Some(space) {
                return Err(SeedError::OwnParent {
                    space: space.clone(),
                });
            }
        }

        // 3. No parent has a parent.
        for (space, seeded) in &self.spaces {
            if let Some(parent) = &seeded.parent
                && self.parent_of(parent).is_some()
            {
                return Err(SeedError::ParentHasParent {
                    space: space.clone(),
                    parent: parent.clone(),
                });
            }
        }

        // 4. The mapping accepts the administrators and the grants.
        let administrators = self.administrators.iter().map(Subject::user).collect();
        let spaces = self
            .spaces
            .iter()
            .map(|(space, seeded)| {
                let grants: Grants = seeded
                    .grants
                    .iter()
                    .map(|(name, level)| (Subject::user(name), *level))
                    .collect();
                (space.clone(), grants)
            })
            .collect();
        let map = AccessMap::new(administrators, spaces)
            .map_err(|source| SeedError::Access { source })?;

        // 5. Every file reads and fits its record; the map goes by the space, then the name.
        let mut definitions = BTreeMap::new();
        for (key, seeded) in &self.workflows {
            let (space, workflow) = key;
            let definition =
                pero_workflow::parse(&seeded.yaml).map_err(|source| SeedError::Workflow {
                    space: space.clone(),
                    workflow: workflow.clone(),
                    source,
                })?;
            let found = ContentHash::of(seeded.yaml.as_bytes());
            if found != seeded.record.hash {
                return Err(SeedError::Hash {
                    space: space.clone(),
                    workflow: workflow.clone(),
                    recorded: seeded.record.hash,
                    found,
                });
            }
            if definition.name != *workflow {
                return Err(SeedError::Name {
                    space: space.clone(),
                    workflow: workflow.clone(),
                    found: definition.name,
                });
            }
            definitions.insert(key.clone(), definition);
        }
        Ok((map, definitions))
    }

    /// The three checks of the runs, which come after those of `check`, and what they yield:
    /// the definition that the copy of every run reads as.
    fn check_runs(&self) -> Result<BTreeMap<RunKey, Workflow>, SeedError> {
        // 6. The space of every run and of every unusable address is defined. The keys go by
        // the space first, so the first that fails has the least such space.
        if let Some((space, _, _)) = self.runs.keys().find(|(space, _, _)| !self.defines(space)) {
            return Err(SeedError::NoSpace {
                space: space.clone(),
            });
        }

        // 7. The copy of every run reads and names the workflow of its address; the map goes
        // by the space, then the workflow, then the run id.
        let mut copies = BTreeMap::new();
        for (key, slot) in &self.runs {
            if let RunSlot::Run(run) = slot {
                copies.insert(key.clone(), read_copy(run)?);
            }
        }

        // 8. Every log of every run can be the log of a step, in the same order of the runs.
        // It is a pass of its own, so that a copy that does not read is found first, also
        // when the run of a refused log comes before it.
        for slot in self.runs.values() {
            if let RunSlot::Run(run) = slot {
                log::check_logs(run)?;
            }
        }
        Ok(copies)
    }

    /// The checks of the folders, which come after every other check: the seven checks of
    /// the folder of every space that has one, in the order of the spaces.
    fn check_folders(&self) -> Result<(), SeedError> {
        for (space, seeded) in &self.spaces {
            if let Some(folder) = &seeded.folder {
                self.check_folder(space, folder)?;
            }
        }
        Ok(())
    }

    /// The seven checks of one folder as the folder of this space, with the records that the
    /// seed holds for the space.
    fn check_folder(&self, space: &SpaceName, folder: &FolderSeed) -> Result<(), SeedError> {
        let folder_managed = self
            .spaces
            .get(space)
            .is_some_and(|seeded| seeded.managed_by == Some(ManagedBy::Folder));
        let records = self
            .workflows
            .iter()
            .filter(|((owner, _), _)| owner == space)
            .map(|(_, seeded)| &seeded.record);
        folder.check(space, folder_managed, records)
    }
}

/// The definition that the copy of a run reads as: the one place that reads a copy, for a run
/// of a seed and for the argument of `set_run`.
fn read_copy(run: &RunSeed) -> Result<Workflow, SeedError> {
    let RunRef {
        space,
        workflow,
        run_id,
    } = run.run_ref();
    let definition = match pero_workflow::parse(run.yaml()) {
        Ok(definition) => definition,
        Err(source) => {
            return Err(SeedError::RunCopy {
                space,
                workflow,
                run_id,
                source: Box::new(source),
            });
        }
    };
    if definition.name != workflow {
        return Err(SeedError::RunName {
            space,
            workflow,
            run_id,
            found: definition.name,
        });
    }
    Ok(definition)
}

/// Why a seed is refused.
#[derive(Debug, thiserror::Error)]
pub enum SeedError {
    /// A function names a space that `space` does not define.
    #[error("the seed names the space {space} and does not define it")]
    NoSpace {
        /// The least such space.
        space: SpaceName,
    },

    /// A space is its own parent.
    #[error("the space {space} is seeded as its own parent")]
    OwnParent {
        /// The least such space.
        space: SpaceName,
    },

    /// A parent has a parent: the stub models one level of inheritance.
    #[error("the parent {parent} of the space {space} has a parent itself")]
    ParentHasParent {
        /// The least space whose parent has a parent.
        space: SpaceName,
        /// That parent.
        parent: SpaceName,
    },

    /// The mapping of the levels refuses the administrators or the grants.
    #[error("the administrators and the grants of the seed are refused")]
    Access {
        /// The refusal of the mapping.
        #[source]
        source: AccessMapError,
    },

    /// The text of a workflow is no workflow file.
    #[error("the file seeded for the workflow {workflow} of the space {space} does not read")]
    Workflow {
        /// The space of the record.
        space: SpaceName,
        /// The workflow of the record.
        workflow: WorkflowName,
        /// Why the text does not read.
        #[source]
        source: pero_workflow::ParseError,
    },

    /// The hash of a record is not the hash of its text.
    #[error(
        "the record seeded for the workflow {workflow} of the space {space} has the hash {recorded}, and its file has the hash {found}"
    )]
    Hash {
        /// The space of the record.
        space: SpaceName,
        /// The workflow of the record.
        workflow: WorkflowName,
        /// The hash that the record holds.
        recorded: ContentHash,
        /// The hash of the text.
        found: ContentHash,
    },

    /// The text of a workflow names another workflow than its record.
    #[error(
        "the record seeded for the workflow {workflow} of the space {space} has a file that names the workflow {found}"
    )]
    Name {
        /// The space of the record.
        space: SpaceName,
        /// The workflow of the record.
        workflow: WorkflowName,
        /// The name in the file.
        found: WorkflowName,
    },

    /// The copy of a run is no workflow file.
    #[error(
        "the copy seeded for the run {run_id} of the workflow {workflow} of the space {space} does not read"
    )]
    RunCopy {
        /// The space of the address.
        space: SpaceName,
        /// The workflow of the address.
        workflow: WorkflowName,
        /// The run id of the address.
        run_id: RunId,
        /// Why the copy does not read. Behind a `Box`, so that `SeedError` keeps its size.
        #[source]
        source: Box<pero_workflow::ParseError>,
    },

    /// The log of an attempt of a run cannot be the log of a step.
    #[error(
        "the log seeded for the run {run_id} of the workflow {workflow} of the space {space} is refused"
    )]
    RunLog {
        /// The space of the address.
        space: SpaceName,
        /// The workflow of the address.
        workflow: WorkflowName,
        /// The run id of the address.
        run_id: RunId,
        /// Which log, and why. Behind a `Box`, so that `SeedError` keeps its size.
        #[source]
        source: Box<SeedLogError>,
    },

    /// The copy of a run names another workflow than its address.
    #[error(
        "the copy seeded for the run {run_id} of the workflow {workflow} of the space {space} names the workflow {found}"
    )]
    RunName {
        /// The space of the address.
        space: SpaceName,
        /// The workflow of the address.
        workflow: WorkflowName,
        /// The run id of the address.
        run_id: RunId,
        /// The name in the copy.
        found: WorkflowName,
    },

    /// The seed states a folder for a space that is not managed through its folder.
    #[error(
        "the seed states a folder for the space {space}, which is not managed through its folder"
    )]
    NotFolderManaged {
        /// The least such space.
        space: SpaceName,
    },

    /// The path of a folder is not an absolute path of names without a `/` at its end.
    #[error(
        "the folder {folder} seeded for the space {space} is not an absolute path of names without a / at its end"
    )]
    FolderPath {
        /// The space of the folder.
        space: SpaceName,
        /// The path of the folder.
        folder: String,
    },

    /// A path of a folder is not the folder followed by names.
    #[error(
        "the path {path} seeded in the folder of the space {space} is not that folder followed by names"
    )]
    FolderEntry {
        /// The space of the folder.
        space: SpaceName,
        /// The least such path.
        path: String,
    },

    /// A file of a folder does not lie in the `pero` folder of a source.
    #[error("the file {path} seeded for the space {space} is not in the pero folder of a source")]
    NoWorkflowFile {
        /// The space of the folder.
        space: SpaceName,
        /// The least such path.
        path: String,
    },

    /// An unreadable path, or a folder that cannot be read, has no finding.
    #[error("the seed marks {path} as unreadable in the space {space} and gives no finding for it")]
    NoFinding {
        /// The space of the folder.
        space: SpaceName,
        /// The path of the folder when the folder as a whole has no message, and else the
        /// least unreadable path that has none.
        path: String,
    },

    /// A path of a folder lies below a path that the folder marks as unreadable.
    #[error(
        "the path {path} seeded for the space {space} lies below {unreadable}, which the seed marks as unreadable"
    )]
    BelowUnreadable {
        /// The space of the folder.
        space: SpaceName,
        /// The least path that lies below an unreadable one.
        path: String,
        /// The unreadable path that it lies below.
        unreadable: String,
    },

    /// A record of a space whose folder is stated has no absolute `source_file`.
    #[error(
        "the record of the workflow {workflow} of the space {space} has no absolute source_file, and the seed states the folder of the space"
    )]
    NoSourceFile {
        /// The space of the folder.
        space: SpaceName,
        /// The least such workflow.
        workflow: WorkflowName,
    },
}

/// Who may call, fixed when the stub is created: the users of the seed and the mapping of
/// their levels. It stays outside the lock, so no guard lives while a caller is admitted.
struct Access {
    users: BTreeMap<u32, String>,
    map: AccessMap,
}

impl Authenticator for Access {
    /// The user that the seed has for the user id: the name, no group, never an owner.
    async fn authenticate(&self, caller: &Caller) -> Result<Identity, AuthenticationError> {
        let Caller::Local { uid } = caller;
        match self.users.get(uid) {
            Some(name) => Ok(Identity::new(name.as_str(), std::iter::empty::<String>())),
            None => Err(AuthenticationError::UnknownUser { uid: *uid }),
        }
    }
}

/// What the commands read and change, behind the lock.
struct State {
    /// The seed that was given, with what the commands have changed since.
    seed: Seed,
    /// What `pero_workflow` read from the text of every workflow of the seed: a workflow has
    /// a record, a text and a definition, or none of the three.
    definitions: BTreeMap<WorkflowKey, Workflow>,
    /// What `pero_workflow` read from the copy of every run of the seed: an address has a run
    /// and a definition, or a mark or nothing and no definition.
    copies: BTreeMap<RunKey, Workflow>,
}

impl State {
    /// Adds a workflow, or replaces the one of its space and its name: the record, the text
    /// and the definition together. `definition` is what the text reads as. Nothing else is
    /// touched: not the paused state and not a removed version.
    fn put(&mut self, record: AcceptedWorkflow, yaml: String, definition: Workflow) {
        let key = (record.space.clone(), record.workflow.clone());
        self.definitions.insert(key.clone(), definition);
        self.seed
            .workflows
            .insert(key, WorkflowSeed { record, yaml });
    }

    /// Removes a workflow: the record, the text and the definition together, and keeps the
    /// version of the record as the removed version of the name. The paused state stays; a
    /// caller that forgets it does so itself. A workflow that does not exist is left alone.
    fn remove(&mut self, key: &WorkflowKey) {
        self.definitions.remove(key);
        if let Some(seeded) = self.seed.workflows.remove(key) {
            self.seed.removed.insert(key.clone(), seeded.record.version);
        }
    }

    /// True when the space is managed through its folder, so that no command changes its
    /// workflows.
    fn folder_managed(&self, space: &SpaceName) -> bool {
        self.seed
            .spaces
            .get(space)
            .is_some_and(|seeded| seeded.managed_by == Some(ManagedBy::Folder))
    }

    /// The summary of a workflow that exists in a space, or `None`.
    fn summary(&self, key: &WorkflowKey) -> Option<WorkflowSummary> {
        let seeded = self.seed.workflows.get(key)?;
        let definition = self.definitions.get(key)?;
        Some(WorkflowSummary::new(
            &seeded.record,
            definition,
            self.seed.paused.get(key),
            self.schedules_on(&key.0),
        ))
    }

    /// The default for schedules of a space: its own, never the one of its parent.
    fn schedules_on(&self, space: &SpaceName) -> bool {
        self.seed
            .spaces
            .get(space)
            .is_none_or(|seeded| seeded.schedules_on)
    }

    /// The pools of a space: those of the daemon, then the own ones of its parent, then its
    /// own, where a later one takes the place of an earlier one of the same name.
    fn pools(&self, space: &SpaceSeed) -> BTreeMap<PoolName, StepLoad> {
        let mut pools = self.seed.daemon_pools.clone();
        if let Some(parent) = self.seed.parent_seed(space) {
            pools.extend(parent.pools.clone());
        }
        pools.extend(space.pools.clone());
        pools
    }

    /// The variables of a space, in the order of the pools.
    fn vars(&self, space: &SpaceSeed) -> BTreeMap<VarName, String> {
        let mut vars = self.seed.daemon_vars.clone();
        if let Some(parent) = self.seed.parent_seed(space) {
            vars.extend(parent.vars.clone());
        }
        vars.extend(space.vars.clone());
        vars
    }

    /// The names of the secrets of a space: the own ones of its parent and its own.
    fn secrets(&self, space: &SpaceSeed) -> BTreeSet<SecretName> {
        let mut secrets = space.secrets.clone();
        if let Some(parent) = self.seed.parent_seed(space) {
            secrets.extend(parent.secrets.iter().cloned());
        }
        secrets
    }
}

struct Inner {
    access: Access,
    clock: SharedClock,
    state: Mutex<State>,
}

/// The stub engine: a `Backend` whose state is a seed. Its clones share one state.
#[derive(Clone)]
pub struct Stub {
    inner: Arc<Inner>,
}

impl fmt::Debug for Stub {
    /// The name of the type and nothing of the state.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stub").finish_non_exhaustive()
    }
}

impl Stub {
    /// Checks the seed and gives a stub whose state is the seed.
    pub fn new(seed: Seed, clock: SharedClock) -> Result<Stub, SeedError> {
        let (map, definitions) = seed.check()?;
        let copies = seed.check_runs()?;
        seed.check_folders()?;
        let access = Access {
            users: seed.users.clone(),
            map,
        };
        Ok(Stub {
            inner: Arc::new(Inner {
                access,
                clock,
                state: Mutex::new(State {
                    seed,
                    definitions,
                    copies,
                }),
            }),
        })
    }

    /// The state now, as a seed: what was given to `new`, with what the commands and the calls
    /// of [`Stub::set_run`] and of [`Stub::set_folder`] have changed since.
    ///
    /// The snapshot follows a call of `set_run` as it follows a command. So it equals the seed
    /// as long as no command and no call of `set_run` has changed the state: `set_run` is no
    /// command, and it changes the snapshot all the same.
    pub fn snapshot(&self) -> Seed {
        self.state().seed.clone()
    }

    /// Puts the run into the state, in the place of what the state holds at its address: a
    /// run, a mark of an unusable address or nothing.
    ///
    /// It is how a test does what a daemon does to a run by itself. The run is checked as a
    /// run of a seed is: its space is defined, its copy reads and names the workflow of its
    /// address, and every log of it can be the log of a step, in this order. It is compared
    /// with nothing that the state holds, a log among it, and a refused call changes
    /// nothing. No caller is admitted, nothing is waited for, and the state changes as one
    /// step, as for a command.
    pub fn set_run(&self, run: RunSeed) -> Result<(), SeedError> {
        let key = run_key(&run.run_ref());
        let mut state = self.state();
        if !state.seed.defines(&key.0) {
            return Err(SeedError::NoSpace { space: key.0 });
        }
        let definition = read_copy(&run)?;
        log::check_logs(&run)?;
        state.copies.insert(key.clone(), definition);
        state.seed.runs.insert(key, RunSlot::Run(Box::new(run)));
        Ok(())
    }

    /// Puts the folder in the place of what the state holds as the folder of the space, a
    /// folder or nothing.
    ///
    /// It is how a test does what people do to the files of a space between two commands. The
    /// call is checked first: the state has the space, and the folder passes the seven checks
    /// of a folder of a seed, with the records that the state holds for the space now. A
    /// refused call changes nothing. No caller is admitted, nothing is waited for, no reload
    /// is run, and the state changes as one step.
    pub fn set_folder(&self, space: &SpaceName, folder: FolderSeed) -> Result<(), SeedError> {
        let mut state = self.state();
        if !state.seed.defines(space) {
            return Err(SeedError::NoSpace {
                space: space.clone(),
            });
        }
        state.seed.check_folder(space, &folder)?;
        state.seed.in_space(space).folder = Some(folder);
        Ok(())
    }

    /// The state. A command takes it once, after the caller is admitted, and holds it across
    /// no `await`. A panic of another holder cannot leave it half changed: a command builds its
    /// answer and every value that it records before its first change, and the changes
    /// themselves are insertions and removals of a map, which do not fail.
    fn state(&self) -> MutexGuard<'_, State> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The caller of a served command, through both interfaces of the access crate.
    async fn admit<C: Command>(&self, caller: &Caller, request: &C) -> Result<Admitted, ApiError> {
        let access = &self.inner.access;
        admit(access, &access.map, caller, request)
            .await
            .map_err(ApiError::from)
    }

    /// A pause (`paused` true) or a resume of one workflow, and its summary after it.
    fn set_paused(
        &self,
        admitted: &Admitted,
        space: SpaceName,
        workflow: WorkflowName,
        paused: bool,
    ) -> Result<WorkflowSummary, ApiError> {
        let key = (space, workflow);
        let mut state = self.state();
        if !state.seed.workflows.contains_key(&key) {
            return Err(no_workflow(&key));
        }
        let recorded = state.seed.paused.get(&key).map(|found| found.paused);
        if recorded != Some(paused) {
            let record = PausedState {
                format: FormatVersion::V1,
                space: key.0.clone(),
                workflow: key.1.clone(),
                paused,
                changed_at: self.inner.clock.now(),
                changed_by: admitted.identity.actor(),
            };
            state.seed.paused.insert(key.clone(), record);
        }
        state.summary(&key).ok_or_else(|| no_workflow(&key))
    }
}

/// The answer for a workflow that does not exist in the space of the request.
fn no_workflow((space, workflow): &WorkflowKey) -> ApiError {
    ApiError::new(
        ErrorCode::NotFound,
        format!("the workflow {workflow} has no accepted version in the space {space}"),
    )
}

/// The answer of a command that the stub does not serve.
fn not_served<C: Command>() -> ApiError {
    ApiError::new(
        ErrorCode::Unavailable,
        format!("the stub engine does not serve the command {}", C::NAME),
    )
}

/// The commands that the stub does not serve yet: the same answer to every caller. The task
/// that serves a command takes its type out of this list.
macro_rules! not_served {
    ($($request:ty),+ $(,)?) => {
        $(impl Handle<$request> for Stub {
            async fn handle(
                &self,
                _caller: &Caller,
                _request: $request,
            ) -> Result<<$request as Command>::Response, ApiError> {
                Err(not_served::<$request>())
            }
        })+
    };
}

not_served!(
    RunStartRequest,
    RunRerunRequest,
    RunResumeRequest,
    RunCancelRequest,
);

impl Handle<WorkflowListRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowListRequest,
    ) -> Result<WorkflowListResponse, ApiError> {
        // The scope is the space of the request, or every space of the caller.
        let admitted = self.admit(caller, &request).await?;
        let state = self.state();
        let summaries = state
            .seed
            .workflows
            .keys()
            .filter(|(space, _)| admitted.scope.level(space).is_some())
            .filter_map(|key| state.summary(key))
            .collect();
        Ok(WorkflowListResponse::new(summaries))
    }
}

impl Handle<WorkflowShowRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowShowRequest,
    ) -> Result<WorkflowDetail, ApiError> {
        self.admit(caller, &request).await?;
        let key = (request.space, request.workflow);
        let state = self.state();
        let (Some(seeded), Some(definition)) =
            (state.seed.workflows.get(&key), state.definitions.get(&key))
        else {
            return Err(no_workflow(&key));
        };
        Ok(WorkflowDetail::new(
            &seeded.record,
            definition,
            seeded.yaml.as_str(),
            state.seed.paused.get(&key),
            state.schedules_on(&key.0),
        ))
    }
}

impl Handle<WorkflowSchemaRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowSchemaRequest,
    ) -> Result<WorkflowSchemaResponse, ApiError> {
        self.admit(caller, &request).await?;
        Ok(workflow_schema_response())
    }
}

impl Handle<WorkflowPauseRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowPauseRequest,
    ) -> Result<WorkflowSummary, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        self.set_paused(&admitted, request.space, request.workflow, true)
    }
}

impl Handle<WorkflowResumeRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowResumeRequest,
    ) -> Result<WorkflowSummary, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        self.set_paused(&admitted, request.space, request.workflow, false)
    }
}

impl Handle<DaemonStatusRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: DaemonStatusRequest,
    ) -> Result<DaemonStatus, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        let state = self.state();
        let seed = &state.seed;
        let spaces = admitted
            .scope
            .levels()
            .iter()
            .filter_map(|(space, level)| {
                let seeded = seed.spaces.get(space)?;
                let parent = seed.parent_seed(seeded);
                let timezone = seeded
                    .timezone
                    .as_deref()
                    .or_else(|| parent.and_then(|parent| parent.timezone.as_deref()))
                    .unwrap_or(DEFAULT_TIMEZONE);
                Some(SpaceStatus {
                    space: space.clone(),
                    level: *level,
                    managed_by: seeded.managed_by?,
                    // The parent is named only to a caller that has a level in it too.
                    parent: seeded
                        .parent
                        .clone()
                        .filter(|parent| admitted.scope.level(parent).is_some()),
                    timezone: timezone.to_owned(),
                    schedules_on: seeded.schedules_on,
                    pools: state.pools(seeded),
                })
            })
            .collect();
        Ok(DaemonStatus::new(seed.version.as_str(), seed.steps, spaces))
    }
}

impl Handle<SecretNamesRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: SecretNamesRequest,
    ) -> Result<SecretNamesResponse, ApiError> {
        self.admit(caller, &request).await?;
        let state = self.state();
        let secrets = state
            .seed
            .spaces
            .get(&request.space)
            .map(|seeded| state.secrets(seeded))
            .unwrap_or_default();
        Ok(SecretNamesResponse {
            space: request.space,
            secrets,
        })
    }
}

impl Handle<SpaceVarsRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: SpaceVarsRequest,
    ) -> Result<SpaceVarsResponse, ApiError> {
        self.admit(caller, &request).await?;
        let state = self.state();
        let vars = state
            .seed
            .spaces
            .get(&request.space)
            .map(|seeded| state.vars(seeded))
            .unwrap_or_default();
        Ok(SpaceVarsResponse {
            space: request.space,
            vars,
        })
    }
}
