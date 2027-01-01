//! `FIX(program)` of the test cases: the fixture of the cases 25 to 29. It follows the
//! fixture of the target `engine_core_real`, which is private to that target: a sandbox, the
//! engine in the test process, and a real `pero wrapper` for the one attempt of the step.
//!
//! The program that the step starts is a shell script of the test in the folder of the
//! sandbox. The value of the variable `PERO_EXE` of the space is the path of that script, so
//! the command of the definition starts the script and nothing else (specification, T4).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use pero_acceptance::{STEP_PATH, Sandbox, launcher, t0, within};
use pero_config::{Config, Environment, SecretProvider, SecretValue, SecretsError, Spaces};
use pero_contracts::api::RunRef;
use pero_contracts::state::{RunStatus, StepResult, StepState};
use pero_contracts::workflow::SecretName;
use pero_contracts::{Duration, Interval, ManualClock, SharedClock, SpaceName};
use pero_engine::{Engine, EngineSettings, RunError, RunStart, StartedRun};
use pero_ops::{EnsureError, Ensured, ensure_built_in, system_vars};
use pero_preflight::{CheckEnvironment, check_file};
use pero_state::{FileStore, RunStore};

use crate::support::{
    TEXT, alice, created, make_folder, ops, prune, prune_step, text_of, write_file, write_program,
};

/// `RECORD(code)`: writes its arguments, its environment and its working directory next to
/// itself and ends with this exit code.
pub fn record(code: u8) -> String {
    format!(
        "#!/bin/sh\nprintf '%s\\n' \"$#\" \"$@\" > \"$0.args\"\nenv > \"$0.env\"\npwd -P > \
         \"$0.cwd\"\nexit {code}\n"
    )
}

/// `HOLD`: says that it runs and ends by itself after 25 seconds, also when the test fails.
pub const HOLD: &str = "#!/bin/sh\n: > \"$0.ready\"\nexec sleep 25\n";

/// A secret provider without secrets.
pub struct NoSecrets;

impl SecretProvider for NoSecrets {
    async fn names(&self, _space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        Ok(BTreeSet::new())
    }

    async fn fetch(
        &self,
        _space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        assert!(
            names.is_empty(),
            "the definition names no secret, and the engine asks for {names:?}"
        );
        Ok(BTreeMap::new())
    }
}

/// The engine of the fixture: the real launcher.
pub type RealEngine = Engine<FileStore, NoSecrets, pero_wrapper::Launcher>;

/// The text of a space file whose `[vars]` are these pairs, each value a basic string.
fn vars_table(pairs: &[(String, String)]) -> String {
    let mut text = String::from("[vars]\n");
    for (key, value) in pairs {
        assert!(
            !value.chars().any(char::is_control),
            "the value {value:?} of {key} holds a control character"
        );
        let value = value.replace('\\', "\\\\").replace('"', "\\\"");
        text.push_str(&format!("{key} = \"{value}\"\n"));
    }
    text
}

/// The fixture.
pub struct Fix {
    pub store: Rc<FileStore>,
    pub spaces: Rc<Spaces>,
    /// `C`.
    pub config: Config,
    /// `P`: the path of the program of the case.
    pub program: String,
    /// `VARS`: the `pairs` of `pero_ops::system_vars(&C, P)`.
    pub vars: Vec<(String, String)>,
    /// The clock of the engine, which no case moves. The wrapper takes its time from the
    /// clock file of the sandbox.
    pub clock: Arc<ManualClock>,
    // Dropping it removes the folders, so it comes last.
    pub sandbox: Sandbox,
}

impl Fix {
    /// The fixture before the definition is written: the sandbox, the program `script` in the
    /// folder `folder` of the sandbox, the configuration, the space `ops` and the store. The
    /// space file of `ops` holds `VARS` as its `[vars]`, or nothing when `with_vars` is
    /// false.
    pub fn prepare(folder: &str, script: &str, with_vars: bool) -> Fix {
        let sandbox = Sandbox::new();
        let Some(root) = sandbox.apps_root().parent() else {
            panic!("the apps root of the sandbox has no parent");
        };
        let root = text_of(root);
        make_folder(&text_of(sandbox.apps_root()));
        make_folder(&format!("{}/ops", text_of(sandbox.spaces_root())));

        // `P`.
        make_folder(&format!("{root}/{folder}"));
        let program = format!("{root}/{folder}/program");
        write_program(&program, script);

        // `C`: an empty main file next to the roots.
        make_folder(&format!("{root}/conf/spaces.d"));
        let main_file = format!("{root}/conf/pero.toml");
        write_file(&main_file, "");
        let environment = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", text_of(sandbox.spaces_root())),
            ("PERO_DAEMON_APPS_ROOT", text_of(sandbox.apps_root())),
            ("PERO_DAEMON_DATA_ROOT", text_of(sandbox.data_root())),
            ("PERO_DAEMON_PATH", STEP_PATH.to_owned()),
            ("PERO_DAEMON_KEEP_RUNS", "90d".to_owned()),
        ]);
        let config = match Config::load(Some(Path::new(&main_file)), &environment) {
            Ok(config) => config,
            Err(error) => panic!("the configuration of the fixture is refused: {error:?}"),
        };

        // `VARS`, and the space file, which is written before the spaces are loaded.
        let vars = match system_vars(&config, &program) {
            Ok(vars) => vars.pairs,
            Err(error) => panic!("system_vars refused the program {program:?}: {error:?}"),
        };
        let space_file = if with_vars {
            vars_table(&vars)
        } else {
            String::new()
        };
        write_file(&format!("{root}/conf/spaces.d/ops.toml"), space_file);
        let spaces = match Spaces::load(&config) {
            Ok(spaces) => Rc::new(spaces),
            Err(error) => panic!("the spaces of the fixture are refused: {error:?}"),
        };

        let store = match FileStore::new(text_of(sandbox.data_root())) {
            Ok(store) => Rc::new(store),
            Err(error) => panic!("the data root of the sandbox is refused: {error:?}"),
        };

        Fix {
            store,
            spaces,
            config,
            program,
            vars,
            clock: Arc::new(ManualClock::new(t0())),
            sandbox,
        }
    }

    /// `ensure_built_in(&store, &OPS, &PRUNE, TEXT, t0(), CHECK)`, where `CHECK` is the real
    /// check against the environment that `pero-config` built for the space `ops`, with no
    /// secret and no source root.
    pub async fn ensure_with_the_real_check(&self) -> Result<Ensured, EnsureError> {
        let Some(space) = self.spaces.get(&ops()) else {
            panic!("the spaces of the fixture have no space ops");
        };
        let no_secrets = BTreeSet::new();
        let environment = CheckEnvironment::of(&self.config, space, Ok(&no_secrets), None);
        let check = |bytes: &[u8]| check_file(bytes, &environment).report;
        within(
            "the write of the definition",
            ensure_built_in(&*self.store, &ops(), &prune(), TEXT, t0(), check),
        )
        .await
    }

    /// `FIX(script)`: the program in the folder `tools`, and the definition written after the
    /// real check passed.
    pub async fn new(script: &str) -> Fix {
        Fix::in_folder("tools", script).await
    }

    /// `FIX(script)` with the program in this folder of the sandbox.
    pub async fn in_folder(folder: &str, script: &str) -> Fix {
        let fix = Fix::prepare(folder, script, true);
        let (accepted, damaged) = created(fix.ensure_with_the_real_check().await);
        assert_eq!(accepted.version, 1);
        assert_eq!(damaged, None);
        fix
    }

    /// The engine: the one attempt of the step is a real `pero wrapper`, started by the
    /// launcher of the sandbox.
    pub fn engine(&self) -> RealEngine {
        let clock: SharedClock = self.clock.clone();
        Engine::new(
            Rc::clone(&self.store),
            Rc::clone(&self.spaces),
            Rc::new(NoSecrets),
            Rc::new(launcher(&self.sandbox)),
            clock,
            EngineSettings::new(STEP_PATH, "testhost"),
        )
    }

    /// `start_run` with `RunStart::manual(OPS, PRUNE, a user, an interval, 7)`.
    pub async fn started(&self) -> StartedRun {
        let Some(day_before) = t0().checked_sub(Duration::from_secs(86_400)) else {
            panic!("T0 − 1 day is no timestamp");
        };
        let interval = match Interval::new(day_before, t0()) {
            Ok(interval) => interval,
            Err(error) => panic!("the interval of the fixture is refused: {error}"),
        };
        let start = RunStart::manual(ops(), prune(), alice(), interval, 7);
        let engine = self.engine();
        match within("the answer of start_run", engine.start_run(start)).await {
            Ok(run) => run,
            Err(error) => panic!("start_run failed: {error:?}"),
        }
    }

    /// `start_run`, then `end()`, both through `within`: the address of the run and its end.
    pub async fn run_to_its_end(&self) -> (RunRef, Result<RunStatus, RunError>) {
        let run = self.started().await;
        let address = run.run_ref();
        let end = within("the end of the run", run.end()).await;
        (address, end)
    }

    /// `P.<suffix>`: a file that the program writes next to itself.
    pub fn beside(&self, suffix: &str) -> String {
        format!("{}.{suffix}", self.program)
    }

    /// The state of the step `prune` that the store holds.
    pub async fn stored_step(&self, run: &RunRef) -> StepState {
        let step = prune_step();
        match within(
            "the step state of the store",
            self.store.step_state(run, &step),
        )
        .await
        {
            Ok(Some(state)) => state,
            other => panic!("the store has no state of the step prune: {other:?}"),
        }
    }

    /// The result of attempt 1 of the step `prune` that the store reads.
    pub async fn stored_result(&self, run: &RunRef) -> StepResult {
        let step = prune_step();
        let read = self.store.step_result(run, &step, 1);
        match within("the result of the attempt", read).await {
            Ok(Some(result)) => result,
            other => panic!("the store has no result of the step prune: {other:?}"),
        }
    }

    /// `active_runs()` of the store.
    pub async fn active(&self) -> Vec<RunRef> {
        match within("the active runs of the store", self.store.active_runs()).await {
            Ok(runs) => runs,
            Err(error) => panic!("the store cannot list its active runs: {error:?}"),
        }
    }
}
