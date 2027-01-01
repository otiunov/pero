//! `FIX` of the test cases: the fixture of the cases 33 to 37, on a `pero_acceptance::Sandbox`,
//! as the fixture of the target `ops_system_space` is, which is private to that target.
//!
//! The program `P` is a shell script of the test in the folder of the sandbox. The value of
//! the variable `PERO_EXE` of the system space is the path of that script, so the command of
//! the built-in definition starts the script and nothing else (specification, T4).

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pero_acceptance::{STEP_PATH, Sandbox, within};
use pero_config::{
    Config, EnvFileSecrets, Environment, SecretProvider, SecretsError, Spaces, SystemValues,
};
use pero_contracts::state::StepKey;
use pero_contracts::workflow::SecretName;
use pero_contracts::{StepId, WorkflowName};
use pero_ops::{PRUNE_WORKFLOW_NAME, PRUNE_WORKFLOW_YAML, system_notify, system_vars};

use crate::support::{load, make_folder, sys, text_of, write_file};

/// `TEXT`: the built-in definition.
pub const TEXT: &str = PRUNE_WORKFLOW_YAML;

/// `MAIN2`: the main file of the fixture.
pub const MAIN2: &str = r#"[vars]
REGION = "eu"
PRUNE_EXTRA = "x"

[pools]
db = 4

[[notify.failed]]
run = "tell failed"
timeout = "1m"

[[notify.failed]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN"]

[[notify.recovered]]
run = "tell back"
timeout = "2m"

[administrators]
users = ["carol"]
groups = ["ops-admins"]
"#;

/// The space file of `team` in the fixture: the two `access` tables of `BASE` and nothing
/// else.
const TEAM_ACCESS: &str = r#"[access.users]
alice = "member"

[access.groups]
eng = "reader"
"#;

/// `RECORD`: writes the number of its arguments and each argument on a line of its own to
/// `P.args`, its environment to `P.env` and the output of `pwd -P` to `P.cwd`, and ends with
/// the code 0.
const RECORD: &str = "#!/bin/sh\nprintf '%s\\n' \"$#\" \"$@\" > \"$0.args\"\nenv > \
                      \"$0.env\"\npwd -P > \"$0.cwd\"\nexit 0\n";

/// `PRUNE`: the name of the built-in workflow.
pub fn prune() -> WorkflowName {
    match WorkflowName::new(PRUNE_WORKFLOW_NAME) {
        Ok(name) => name,
        Err(error) => panic!("the name of the built-in workflow is no workflow name: {error}"),
    }
}

/// The key of the one step of the definition.
pub fn prune_step() -> StepKey {
    match StepId::new("prune") {
        Ok(id) => StepKey::Step(id),
        Err(error) => panic!("\"prune\" is no step id: {error}"),
    }
}

/// Writes a file with these bytes and the mode `0o755`.
fn write_program(path: &str, bytes: &str) {
    write_file(path, bytes);
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o755)) {
        panic!("cannot set the mode of {path:?}: {error}");
    }
}

/// The answer of `names` of a provider built from these spaces, for the system space.
pub async fn names_of_the_system_space(
    spaces: &Spaces,
) -> Result<BTreeSet<SecretName>, SecretsError> {
    let provider = EnvFileSecrets::new(spaces);
    within(
        "the names of the secrets of the system space",
        provider.names(&sys()),
    )
    .await
}

/// The fixture.
pub struct Fix {
    /// `R`: the parent folder of the apps root of the sandbox.
    pub root: String,
    /// `P`: the path of the program, `R/tools/program`.
    pub program: String,
    /// `FC`.
    pub config: Config,
    /// `FS`: `LOAD(FC)`, the spaces in front of the addition.
    pub spaces: Spaces,
    // Dropping it removes the folders, so it comes last.
    pub sandbox: Sandbox,
}

impl Fix {
    /// `FIX`.
    pub fn new() -> Fix {
        let sandbox = Sandbox::new();
        let Some(root) = sandbox.apps_root().parent() else {
            panic!("the apps root of the sandbox has no parent");
        };
        let root = text_of(root);
        make_folder(&text_of(sandbox.apps_root()));

        // `R/bin/tell`, which nothing ever starts: the preflight check looks for it.
        make_folder(&format!("{root}/bin"));
        write_program(&format!("{root}/bin/tell"), "#!/bin/sh\n");

        // `P`.
        make_folder(&format!("{root}/tools"));
        let program = format!("{root}/tools/program");
        write_program(&program, RECORD);

        // `FC`, and the space file, which is written before the spaces are loaded.
        make_folder(&format!("{root}/conf/spaces.d"));
        let main_file = format!("{root}/conf/pero.toml");
        write_file(&main_file, MAIN2);
        write_file(&format!("{root}/conf/spaces.d/team.toml"), TEAM_ACCESS);
        let environment = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", text_of(sandbox.spaces_root())),
            ("PERO_DAEMON_APPS_ROOT", text_of(sandbox.apps_root())),
            ("PERO_DAEMON_DATA_ROOT", text_of(sandbox.data_root())),
            ("PERO_DAEMON_PATH", format!("{root}/bin:{STEP_PATH}")),
            ("PERO_DAEMON_KEEP_RUNS", "90d".to_owned()),
        ]);
        let config = match Config::load(Some(Path::new(&main_file)), &environment) {
            Ok(config) => config,
            Err(error) => panic!("the configuration of the fixture is refused: {error:?}"),
        };
        let spaces = load(&config);

        Fix {
            root,
            program,
            config,
            spaces,
            sandbox,
        }
    }

    /// The apps root of the sandbox, as text.
    pub fn apps(&self) -> String {
        text_of(self.sandbox.apps_root())
    }

    /// The data root of the sandbox, as text.
    pub fn data(&self) -> String {
        text_of(self.sandbox.data_root())
    }

    /// `DVALUES`: what the daemon passes (specification, section 6).
    pub fn daemon_values(&self) -> SystemValues {
        let vars = match system_vars(&self.config, &self.program) {
            Ok(vars) => vars.pairs,
            Err(error) => panic!(
                "system_vars refused the program {:?}: {error:?}",
                self.program
            ),
        };
        SystemValues {
            vars,
            notify_failed: system_notify(self.config.notify_failed()).commands,
            notify_recovered: system_notify(self.config.notify_recovered()).commands,
        }
    }

    /// `P.<suffix>`: a file that the program writes next to itself.
    pub fn beside(&self, suffix: &str) -> String {
        format!("{}.{suffix}", self.program)
    }
}
