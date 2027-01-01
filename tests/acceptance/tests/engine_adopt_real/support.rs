//! The fixture of the target `engine_core_real` (`test-cases.md`, "Acceptance cases,
//! `engine_core_real`"): a sandbox, the engine in the test process, and a real `pero wrapper`
//! for every attempt.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use pero_acceptance::{STEP_PATH, Sandbox, launcher, t0, within};
use pero_config::{Config, Environment, SecretProvider, SecretValue, SecretsError, Spaces};
use pero_contracts::api::{LogItem, RunLogRequest, RunRef};
use pero_contracts::state::{
    AcceptedThrough, Actor, RunContext, RunStatus, StepKey, StepResult, StepState,
};
use pero_contracts::step_log::LogEntry;
use pero_contracts::workflow::{ParamName, ParamValue, SecretName};
use pero_contracts::{
    Duration, Interval, ManualClock, RunId, SharedClock, SpaceName, StepId, WorkflowName,
};
use pero_engine::{Engine, EngineSettings, RunError, RunStart, StartedRun};
use pero_state::{FileStore, LogStore, NewVersion, RunFiles, RunStore, StepFiles, WorkflowStore};

/// `HEAD` of the test cases.
pub const HEAD: &str = "format: 1\nname: w\ndefaults: {timeout: 1m}\n";

/// The text of `RID`.
pub const RID: &str = "2026-12-25T03-00-00Z_0007";

/// The secret value of the cases. It is made up.
pub const TOKEN_VALUE: &str = "tok-200-not-real";

/// The engine of this target: the real launcher, and the gate `Unlimited`.
pub type RealEngine = Engine<FileStore, Table, pero_wrapper::Launcher>;

/// The provider of the specification, section 9.3, as this target needs it: it answers from
/// a table and counts its calls.
#[derive(Default)]
pub struct Table {
    secrets: RefCell<BTreeMap<String, String>>,
    fetches: RefCell<Vec<Vec<SecretName>>>,
}

impl Table {
    /// Gives the provider this secret.
    pub fn set(&self, name: &str, value: &str) {
        self.secrets
            .borrow_mut()
            .insert(name.to_owned(), value.to_owned());
    }

    /// The names of every `fetch`, in the order of the calls.
    pub fn fetches(&self) -> Vec<Vec<SecretName>> {
        self.fetches.borrow().clone()
    }
}

impl SecretProvider for Table {
    async fn names(&self, _space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        Ok(self
            .secrets
            .borrow()
            .keys()
            .map(|name| secret_name(name))
            .collect())
    }

    async fn fetch(
        &self,
        _space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        self.fetches.borrow_mut().push(names.to_vec());
        let secrets = self.secrets.borrow();
        let mut answer = BTreeMap::new();
        for name in names {
            let Some(value) = secrets.get(name.as_str()) else {
                panic!("the table of the provider has no secret {name}");
            };
            answer.insert(name.clone(), SecretValue::new(value.clone()));
        }
        Ok(answer)
    }
}

/// A secret name.
pub fn secret_name(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(secret) => secret,
        Err(error) => panic!("{name:?} is no secret name: {error}"),
    }
}

/// The space `demo`.
pub fn demo() -> SpaceName {
    match SpaceName::new("demo") {
        Ok(space) => space,
        Err(error) => panic!("\"demo\" is no space name: {error}"),
    }
}

/// The workflow `w`.
pub fn w() -> WorkflowName {
    match WorkflowName::new("w") {
        Ok(workflow) => workflow,
        Err(error) => panic!("\"w\" is no workflow name: {error}"),
    }
}

/// The id of the step `x`.
pub fn step_id(x: &str) -> StepId {
    match StepId::new(x) {
        Ok(id) => id,
        Err(error) => panic!("{x:?} is no step id: {error}"),
    }
}

/// The key of the step `x`.
pub fn key(x: &str) -> StepKey {
    StepKey::Step(step_id(x))
}

/// The address of the run `RID`.
pub fn rid_ref() -> RunRef {
    let run_id: RunId = match RID.parse() {
        Ok(id) => id,
        Err(error) => panic!("{RID:?} is no run id: {error}"),
    };
    RunRef {
        space: demo(),
        workflow: w(),
        run_id,
    }
}

/// A path as text.
fn utf8(path: &Path) -> String {
    match path.to_str() {
        Some(text) => text.to_owned(),
        None => panic!("the path {} is not UTF-8", path.display()),
    }
}

fn create_folder(path: &Path) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

fn write_file(path: &Path, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {}: {error}", path.display());
    }
}

/// The fixture.
pub struct Real {
    pub store: Rc<FileStore>,
    pub spaces: Rc<Spaces>,
    pub provider: Rc<Table>,
    /// The clock of the engine. The wrappers take their time from the clock file of the
    /// sandbox.
    pub clock: Arc<ManualClock>,
    // Dropping it removes the folders, so it comes last.
    pub sandbox: Sandbox,
}

impl Real {
    /// The fixture with `HEAD` + `body` accepted as version 1 of `w`, and the configuration
    /// read without a file.
    pub async fn new(body: &str) -> Real {
        Real::build(body, None).await
    }

    /// The same with the configuration read from an empty main file in the sandbox, next to
    /// which the space file of `demo` holds this text (case 66).
    pub async fn with_space_file(body: &str, space_file: &str) -> Real {
        Real::build(body, Some(space_file)).await
    }

    async fn build(body: &str, space_file: Option<&str>) -> Real {
        let sandbox = Sandbox::new();
        create_folder(&sandbox.spaces_root().join("demo"));

        let environment = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", utf8(sandbox.spaces_root())),
            ("PERO_DAEMON_APPS_ROOT", utf8(sandbox.apps_root())),
            ("PERO_DAEMON_DATA_ROOT", utf8(sandbox.data_root())),
            ("PERO_DAEMON_PATH", STEP_PATH.to_owned()),
        ]);
        let Some(root) = sandbox.apps_root().parent() else {
            panic!("the apps root of the sandbox has no parent");
        };
        let main_file = root.join("conf").join("pero.toml");
        if let Some(space_file) = space_file {
            create_folder(&root.join("conf").join("spaces.d"));
            write_file(&main_file, b"");
            write_file(
                &root.join("conf").join("spaces.d").join("demo.toml"),
                space_file.as_bytes(),
            );
        }
        let option = space_file.map(|_| main_file.as_path());
        let config = match Config::load(option, &environment) {
            Ok(config) => config,
            Err(error) => panic!("the configuration of the fixture is refused: {error:?}"),
        };
        let spaces = match Spaces::load(&config) {
            Ok(spaces) => Rc::new(spaces),
            Err(error) => panic!("the spaces of the fixture are refused: {error:?}"),
        };
        let store = match FileStore::new(utf8(sandbox.data_root())) {
            Ok(store) => Rc::new(store),
            Err(error) => panic!("the data root of the sandbox is refused: {error:?}"),
        };

        let new = NewVersion {
            space: demo(),
            workflow: w(),
            yaml: format!("{HEAD}{body}"),
            accepted_at: t0(),
            accepted_by: Actor::Daemon,
            through: AcceptedThrough::Reload,
            source_root: None,
            source_file: None,
        };
        let accepted = within(
            "the acceptance of the workflow",
            store.accept_workflow(&new, None),
        )
        .await;
        if let Err(error) = accepted {
            panic!("the store refuses the workflow of the case: {error:?}");
        }

        Real {
            store,
            spaces,
            provider: Rc::new(Table::default()),
            clock: Arc::new(ManualClock::new(t0())),
            sandbox,
        }
    }

    /// The engine: every attempt is a real `pero wrapper`, started by the launcher of the
    /// sandbox.
    pub fn engine(&self) -> RealEngine {
        let clock: SharedClock = self.clock.clone();
        Engine::new(
            Rc::clone(&self.store),
            Rc::clone(&self.spaces),
            Rc::clone(&self.provider),
            Rc::new(launcher(&self.sandbox)),
            clock,
            EngineSettings::new(STEP_PATH, "testhost"),
        )
    }

    /// The start of the fixture: its run id is `RID`.
    pub fn start() -> RunStart {
        let Some(day_before) = t0().checked_sub(Duration::from_secs(86_400)) else {
            panic!("T0 − 1 day is no timestamp");
        };
        let interval = match Interval::new(day_before, t0()) {
            Ok(interval) => interval,
            Err(error) => panic!("the interval of the fixture is refused: {error}"),
        };
        let alice = Actor::User {
            name: "alice".to_owned(),
        };
        RunStart::manual(demo(), w(), alice, interval, 7)
    }

    /// `start_run` with the start of the fixture and these parameter values.
    pub async fn started(&self, params: BTreeMap<ParamName, ParamValue>) -> StartedRun {
        let engine = self.engine();
        let start = Real::start().params(params);
        match within("the answer of start_run", engine.start_run(start)).await {
            Ok(run) => run,
            Err(error) => panic!("start_run failed: {error:?}"),
        }
    }

    /// `start_run`, then `end()`, both through `within`.
    pub async fn run_to_its_end(&self) -> Result<RunStatus, RunError> {
        let run = self.started(BTreeMap::new()).await;
        assert_eq!(run.run_ref(), rid_ref());
        within("the end of the run", run.end()).await
    }

    /// `RUN` of the test cases.
    pub fn run_files(&self) -> RunFiles {
        self.store.run_files(&rid_ref())
    }

    /// `STEP(x)` of the test cases.
    pub fn step_files(&self, x: &str) -> StepFiles {
        self.store.step_files(&rid_ref(), &key(x))
    }

    /// The bytes of a file in the output folder of the step `x`.
    pub fn output(&self, x: &str, name: &str) -> Vec<u8> {
        let path = format!("{}/{name}", self.step_files(x).output_dir);
        match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => panic!("cannot read the output file {path}: {error}"),
        }
    }

    /// `ENV(x)` of the test cases, with `PATH` = `STEP_PATH`.
    pub fn env(&self, x: &str) -> BTreeMap<String, String> {
        let run = self.run_files();
        [
            ("PATH", STEP_PATH.to_owned()),
            ("PERO_CONTEXT_FILE", run.context_file),
            ("PERO_INPUTS_DIR", run.steps_dir),
            ("PERO_INTERVAL_END", "2026-12-25T03:00:00.000Z".to_owned()),
            ("PERO_INTERVAL_START", "2026-12-24T03:00:00.000Z".to_owned()),
            ("PERO_OUTPUT_DIR", self.step_files(x).output_dir),
            ("PERO_RUN_ID", RID.to_owned()),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
    }

    /// The state of the step `x` that the store holds.
    pub async fn stored_step(&self, x: &str) -> StepState {
        let (run, step) = (rid_ref(), key(x));
        match within(
            "a step state of the store",
            self.store.step_state(&run, &step),
        )
        .await
        {
            Ok(Some(state)) => state,
            other => panic!("the store has no state of the step {x}: {other:?}"),
        }
    }

    /// The context that the store holds.
    pub async fn stored_context(&self) -> RunContext {
        let run = rid_ref();
        match within("the run context of the store", self.store.run_context(&run)).await {
            Ok(Some(context)) => context,
            other => panic!("the store has no context of the run: {other:?}"),
        }
    }

    /// The result of attempt 1 of the step `x` that the store reads.
    pub async fn stored_result(&self, x: &str) -> StepResult {
        let (run, step) = (rid_ref(), key(x));
        let read = self.store.step_result(&run, &step, 1);
        match within("the result of the attempt", read).await {
            Ok(Some(result)) => result,
            other => panic!("the store has no result of the step {x}: {other:?}"),
        }
    }

    /// `active_runs()` of the store.
    pub async fn active(&self) -> Vec<RunRef> {
        match within("the active runs of the store", self.store.active_runs()).await {
            Ok(runs) => runs,
            Err(error) => panic!("the store cannot list its active runs: {error:?}"),
        }
    }

    /// The texts of the entries of the log of attempt 1 of the step `x`, read through the
    /// store.
    pub async fn log_texts(&self, x: &str) -> Vec<String> {
        let run = rid_ref();
        let request = RunLogRequest {
            space: run.space,
            workflow: run.workflow,
            run_id: run.run_id,
            step: key(x),
            attempt: Some(1),
            after: None,
            search: None,
            limit: None,
            max_bytes: None,
        };
        let read = match within("the log of the attempt", self.store.read_log(&request)).await {
            Ok(read) => read,
            Err(error) => panic!("the store cannot read the log of the step {x}: {error:?}"),
        };
        assert!(!read.cut, "the log of the step {x} was not read to its end");
        assert!(!read.answer.more);
        read.answer
            .entries
            .into_iter()
            .map(|LogItem { entry, .. }| match entry {
                LogEntry::Line(line) => line.text,
                LogEntry::Gap(gap) => panic!("the log of the step {x} has a gap: {gap:?}"),
            })
            .collect()
    }
}
