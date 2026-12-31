//! The preflight check of the stub, and `workflow_check`.
//!
//! Layer 1 is `pero_workflow::check_bytes`, the code of the daemon, called in one place. Layers
//! 2 and 3 are a model over the seed that later tasks may change: the wording of the findings,
//! their order within one command and the paths are the stub's own, borrowed from the examples
//! of the contract and from the texts of `pero_config::WorkdirError`.

use pero_contracts::api::{
    ApiError, Caller, CheckFinding, CheckLayer, CheckReport, CheckedCommand, Handle,
    WorkflowCheckRequest,
};
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{Hook, PoolName, SecretName, Workflow};
use pero_contracts::{ContentHash, SpaceName};

use super::{APPS_ROOT, State, Stub};

/// A file that passed layers 1 and 2, with its report.
pub(super) struct Passed {
    /// `ContentHash::of` of the bytes of the text.
    pub(super) hash: ContentHash,
    /// What the text reads as.
    pub(super) definition: Workflow,
    /// The report, which has no finding of the layers `file` and `environment`.
    pub(super) report: CheckReport,
}

/// One command of a workflow, as layer 2 looks at it.
struct Checked<'a> {
    key: StepKey,
    workdir: Option<&'a str>,
    secrets: &'a [SecretName],
    pool: Option<&'a PoolName>,
}

/// The commands of a workflow: its steps in the order of the file, then the entries of
/// `on_success`, of `on_failure`, of `always`, of `notify.failed` and of `notify.recovered`.
/// The spaces of the stub have no default notifications, so the two last lists are those of
/// the file.
fn commands(workflow: &Workflow) -> Vec<Checked<'_>> {
    let steps = workflow.steps.iter().map(|step| Checked {
        key: StepKey::Step(step.id.clone()),
        workdir: step.workdir.as_deref(),
        secrets: &step.secrets,
        pool: step.pool.as_ref(),
    });
    let empty: &[Hook] = &[];
    let (failed, recovered) = workflow.notify.as_ref().map_or((empty, empty), |notify| {
        (notify.failed.as_slice(), notify.recovered.as_slice())
    });
    let lists = [
        (CommandList::OnSuccess, workflow.on_success.as_slice()),
        (CommandList::OnFailure, workflow.on_failure.as_slice()),
        (CommandList::Always, workflow.always.as_slice()),
        (CommandList::NotifyFailed, failed),
        (CommandList::NotifyRecovered, recovered),
    ];
    let entries = lists.into_iter().flat_map(|(list, hooks)| {
        (0_u32..).zip(hooks).map(move |(index, hook)| Checked {
            key: StepKey::Entry { list, index },
            workdir: hook.workdir.as_deref(),
            secrets: &hook.secrets,
            pool: None,
        })
    });
    steps.chain(entries).collect()
}

/// The folder of a command, or the message of the finding that says why it has none. The
/// working directory and the source root are texts: no folder is looked for, and for the stub
/// every folder exists.
fn folder(workdir: Option<&str>, source_root: Option<&str>) -> Result<String, String> {
    let text = workdir.unwrap_or(".");
    if let Some(workdir) = workdir {
        if workdir.is_empty() {
            return Err(
                "the working directory is empty: leave it out to run in the apps root itself"
                    .to_owned(),
            );
        }
        if workdir.chars().any(char::is_control) {
            return Err(format!(
                "the working directory {workdir:?} holds a control character"
            ));
        }
        if workdir.starts_with('/') {
            return Err(format!(
                "the working directory {workdir:?} is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./"
            ));
        }
        if workdir.split('/').any(|part| part == "..") {
            return Err(format!(
                "the working directory {workdir:?} holds the path component \"..\""
            ));
        }
    }
    let under_source = workdir.is_some_and(|workdir| workdir == "." || workdir.starts_with("./"));
    let root = match (under_source, source_root) {
        (false, _) => APPS_ROOT,
        (true, Some(root)) => root,
        (true, None) => {
            return Err(format!(
                "the working directory {text:?} is relative to the source of the workflow, and the workflow has no source root"
            ));
        }
    };
    let mut path = root.trim_end_matches('/').to_owned();
    for part in text.split('/') {
        if !part.is_empty() && part != "." {
            path.push('/');
            path.push_str(part);
        }
    }
    if path.is_empty() {
        path.push('/');
    }
    Ok(path)
}

/// Layer 1 of the bytes of a file: their hash and what they read as, or the findings. It is
/// the one place where the stub reads beyond its state: for a text that names a time zone other
/// than `UTC`, the call reads the time zone database of the system.
pub(super) fn layer_1(bytes: &[u8]) -> Result<(ContentHash, Workflow), Vec<CheckFinding>> {
    let file = pero_workflow::check_bytes(bytes);
    match file.result {
        Ok(definition) => Ok((file.hash, definition)),
        Err(error) => Err(error.findings()),
    }
}

impl State {
    /// Layer 2 of a file that passed layer 1, against a space: its findings, and its commands
    /// with their folders. It looks at the names that the commands of the stub show for the
    /// space, and at the working directories as texts.
    pub(super) fn layer_2(
        &self,
        space: &SpaceName,
        definition: &Workflow,
        source_root: Option<&str>,
    ) -> (Vec<CheckFinding>, Vec<CheckedCommand>) {
        let seeded = self.seed.spaces.get(space);
        let vars = seeded.map(|seeded| self.vars(seeded)).unwrap_or_default();
        let secrets = seeded
            .map(|seeded| self.secrets(seeded))
            .unwrap_or_default();
        let pools = seeded.map(|seeded| self.pools(seeded)).unwrap_or_default();
        let finding = |step: Option<StepKey>, message: String| CheckFinding {
            layer: CheckLayer::Environment,
            step,
            message,
        };

        // The findings without a step come first, in the order of `vars`.
        let mut findings: Vec<CheckFinding> = definition
            .vars
            .iter()
            .filter(|name| !vars.contains_key(*name))
            .map(|name| finding(None, format!("the space {space} has no variable {name}")))
            .collect();
        // Then those of each command: the working directory, the secrets, the pool.
        let mut checked = Vec::new();
        for command in commands(definition) {
            let key = || Some(command.key.clone());
            let workdir = match folder(command.workdir, source_root) {
                Ok(path) => Some(path),
                Err(message) => {
                    findings.push(finding(key(), message));
                    None
                }
            };
            for name in command.secrets {
                if !secrets.contains(name) {
                    let message = format!("the secret {name} is not defined in the space {space}");
                    findings.push(finding(key(), message));
                }
            }
            if let Some(name) = command.pool
                && !pools.contains_key(name)
            {
                let message = format!("the pool {name} is not defined in the space {space}");
                findings.push(finding(key(), message));
            }
            checked.push(CheckedCommand {
                step: command.key,
                workdir,
            });
        }
        (findings, checked)
    }

    /// Layers 1 and 2 of the check of a text against a space, without probes: the file that
    /// passed with its report, or the report of the first layer that has a finding. A report
    /// that is `Err` has at least one finding.
    pub(super) fn check(
        &self,
        space: &SpaceName,
        yaml: &str,
        source_root: Option<&str>,
    ) -> Result<Passed, CheckReport> {
        let (hash, definition) = match layer_1(yaml.as_bytes()) {
            Ok(read) => read,
            Err(findings) => {
                return Err(CheckReport {
                    layers: vec![CheckLayer::File],
                    findings,
                    commands: Vec::new(),
                });
            }
        };
        let (findings, commands) = self.layer_2(space, &definition, source_root);
        let report = CheckReport {
            layers: vec![CheckLayer::File, CheckLayer::Environment],
            findings,
            commands,
        };
        if report.passed() {
            Ok(Passed {
                hash,
                definition,
                report,
            })
        } else {
            Err(report)
        }
    }

    /// The whole check, with probes: layer 3 is run for a file that passed layers 1 and 2. No
    /// probe is started. The probe of a step fails when the seed holds a code other than 0
    /// for the space, the name of the file and the id of the step; every probe is looked at,
    /// and each that fails gives one finding, in the order of the steps.
    fn check_with_probes(
        &self,
        space: &SpaceName,
        yaml: &str,
        source_root: Option<&str>,
    ) -> CheckReport {
        let Passed {
            definition,
            mut report,
            ..
        } = match self.check(space, yaml, source_root) {
            Ok(passed) => passed,
            Err(report) => return report,
        };
        report.layers.push(CheckLayer::Probe);
        for step in definition.steps.iter().filter(|step| step.probe.is_some()) {
            let key = (space.clone(), definition.name.clone(), step.id.clone());
            match self.seed.probes.get(&key) {
                None | Some(0) => {}
                Some(code) => report.findings.push(CheckFinding {
                    layer: CheckLayer::Probe,
                    step: Some(StepKey::Step(step.id.clone())),
                    message: format!("the probe ended with the exit code {code}"),
                }),
            }
        }
        report
    }
}

impl Handle<WorkflowCheckRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: WorkflowCheckRequest,
    ) -> Result<CheckReport, ApiError> {
        self.admit(caller, &request).await?;
        let state = self.state();
        Ok(state.check_with_probes(
            &request.space,
            &request.yaml,
            request.source_root.as_deref(),
        ))
    }
}
