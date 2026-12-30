//! Layer 2: one workflow against the environment of one space.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;

use pero_config::resolve_workdir;
use pero_contracts::api::{CheckFinding, CheckLayer, CheckedCommand};
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{Hook, NotifyMode, SecretName, Step, Workflow};

use crate::text::{bounded, chain, has_parent_component, join, quoted, rest};
use crate::word::program_word;
use crate::{CheckEnvironment, EnvironmentCheck, MAX_FINDINGS};

/// The name of the secret that could replace the `PATH` of a step.
const PATH_SECRET: &str = "PATH";

/// The three execute permissions of a mode.
const EXECUTE_BITS: u32 = 0o111;

/// One command of a workflow: a step, or an entry of one of the five lists of commands.
struct Command<'a> {
    key: StepKey,
    workdir: Option<&'a str>,
    run: &'a str,
    secrets: &'a [SecretName],
    /// The step, for what only a step has: `pool`, `probe` and `check`.
    step: Option<&'a Step>,
}

/// The commands of a workflow in their order: the steps, the three lists of hooks, then
/// the two notification lists, in which the commands of the workflow stand before the
/// default commands of the space. The default commands count only in the mode `extend`.
fn commands<'a>(workflow: &'a Workflow, environment: &CheckEnvironment<'a>) -> Vec<Command<'a>> {
    let mut commands: Vec<Command<'a>> = workflow
        .steps
        .iter()
        .map(|step| Command {
            key: StepKey::Step(step.id.clone()),
            workdir: step.workdir.as_deref(),
            run: &step.run,
            secrets: &step.secrets,
            step: Some(step),
        })
        .collect();

    let extend = workflow.notify_mode() == NotifyMode::Extend;
    let (own_failed, own_recovered): (&[Hook], &[Hook]) = match &workflow.notify {
        Some(notify) => (&notify.failed, &notify.recovered),
        None => (&[], &[]),
    };
    let (space_failed, space_recovered): (&[Hook], &[Hook]) = if extend {
        (environment.notify_failed, environment.notify_recovered)
    } else {
        (&[], &[])
    };
    let empty: &[Hook] = &[];
    let lists = [
        (
            CommandList::OnSuccess,
            workflow.on_success.as_slice(),
            empty,
        ),
        (
            CommandList::OnFailure,
            workflow.on_failure.as_slice(),
            empty,
        ),
        (CommandList::Always, workflow.always.as_slice(), empty),
        (CommandList::NotifyFailed, own_failed, space_failed),
        (CommandList::NotifyRecovered, own_recovered, space_recovered),
    ];
    for (list, own, defaults) in lists {
        for (index, hook) in own.iter().chain(defaults).enumerate() {
            commands.push(Command {
                key: StepKey::Entry {
                    list,
                    // A list longer than `u32::MAX` does not fit into memory.
                    index: u32::try_from(index).unwrap_or(u32::MAX),
                },
                workdir: hook.workdir.as_deref(),
                run: &hook.run,
                secrets: &hook.secrets,
                step: None,
            });
        }
    }
    commands
}

/// A finding of this layer, with its message bounded.
fn finding(step: Option<&StepKey>, message: &str) -> CheckFinding {
    CheckFinding {
        layer: CheckLayer::Environment,
        step: step.cloned(),
        message: bounded(message),
    }
}

/// Layer 2 for one workflow that passed layer 1.
///
/// It reports every secret, variable and pool that the space does not have, every working
/// directory that names no folder, every program word that is not found, every schema file
/// that is not there and every path of a result check that is not a relative path, and it
/// gives every command with the folder it resolved to. At most [`MAX_FINDINGS`] findings are
/// listed, and one more that says so when there were more; the list of commands is never cut.
///
/// The function blocks for as long as the file system takes. It runs nothing, opens nothing
/// and writes nothing.
pub fn check_environment(
    workflow: &Workflow,
    environment: &CheckEnvironment<'_>,
) -> EnvironmentCheck {
    let commands = commands(workflow, environment);
    let space = environment.space;

    let mut general = Vec::new();
    if let Err(error) = environment.secrets
        && commands.iter().any(|command| !command.secrets.is_empty())
    {
        general.push(finding(None, &chain(error)));
    }
    for name in &workflow.vars {
        if !environment.vars.contains_key(name) {
            general.push(finding(
                None,
                &format!("the space {space} has no variable {name}"),
            ));
        }
    }

    let mut found = Vec::new();
    let mut checked = Vec::with_capacity(commands.len());
    for command in &commands {
        let key = Some(&command.key);
        if let Ok(names) = environment.secrets {
            for name in command.secrets {
                if !names.contains(name) {
                    found.push(finding(
                        key,
                        &format!("the secret {name} is not defined in the space {space}"),
                    ));
                }
            }
        }
        if let Some(pool) = command.step.and_then(|step| step.pool.as_ref())
            && !environment.pools.contains_key(pool)
        {
            found.push(finding(
                key,
                &format!("the space {space} has no pool {pool}"),
            ));
        }

        let folder = match resolve_workdir(
            command.workdir,
            environment.apps_roots,
            environment.source_root,
        ) {
            Ok(folder) => Some(folder),
            Err(error) => {
                found.push(finding(key, &chain(&error)));
                None
            }
        };

        if let Some(folder) = &folder {
            let probe = command.step.and_then(|step| step.probe.as_deref());
            for (field, text) in [("run", Some(command.run)), ("probe", probe)] {
                let Some(word) = text.and_then(program_word) else {
                    continue;
                };
                if let Some(message) = program(field, word, folder, command, environment.path) {
                    found.push(finding(key, &message));
                }
            }
        }

        if let Some(check) = command.step.and_then(|step| step.check.as_ref()) {
            if let Some(message) =
                path_shape("check.file", &check.file, "the output folder of the step")
            {
                found.push(finding(key, &message));
            }
            match path_shape(
                "check.schema",
                &check.schema,
                "the working directory of the step",
            ) {
                Some(message) => found.push(finding(key, &message)),
                None => {
                    if let Some(message) = folder
                        .as_deref()
                        .and_then(|folder| schema(&check.schema, folder))
                    {
                        found.push(finding(key, &message));
                    }
                }
            }
        }

        checked.push(CheckedCommand {
            step: command.key.clone(),
            workdir: folder,
        });
    }

    EnvironmentCheck {
        findings: cut(general, found),
        commands: checked,
    }
}

/// The findings of an answer: all of them when they are at most [`MAX_FINDINGS`]; otherwise
/// the first general findings, the finding that reports the cut, and command findings up to
/// the bound.
fn cut(mut general: Vec<CheckFinding>, mut found: Vec<CheckFinding>) -> Vec<CheckFinding> {
    if general.len() + found.len() > MAX_FINDINGS {
        general.truncate(MAX_FINDINGS);
        found.truncate(MAX_FINDINGS - general.len());
        general.push(finding(
            None,
            &format!(
                "more than {MAX_FINDINGS} faults were found in the environment, and only the first {MAX_FINDINGS} are listed"
            ),
        ));
    }
    general.append(&mut found);
    general
}

/// What one question about a path found, for a program.
enum Kind {
    /// A regular file with an execute permission.
    Program,
    /// A regular file without one.
    NotExecutable,
    /// Something that is not a regular file.
    NotRegular,
    /// The question failed.
    Failed(io::Error),
}

/// One question: the kind and the mode of what `path` names, links followed. The path is
/// not opened.
fn ask(path: &str) -> Kind {
    match fs::metadata(path) {
        Err(error) => Kind::Failed(error),
        Ok(metadata) if !metadata.is_file() => Kind::NotRegular,
        Ok(metadata) if metadata.permissions().mode() & EXECUTE_BITS == 0 => Kind::NotExecutable,
        Ok(_) => Kind::Program,
    }
}

/// The message about the program word of `field`, or `None` when the program is found.
fn program(
    field: &str,
    word: &str,
    folder: &str,
    command: &Command<'_>,
    path: &str,
) -> Option<String> {
    let start = format!("{field} starts with the program {}", quoted(word));
    let no_permission =
        |candidate: &str| format!("{start}, which has no execute permission: {candidate}");

    if word.contains('/') {
        let candidate = if word.starts_with('/') {
            word.to_owned()
        } else {
            join(folder, &rest(word))
        };
        return match ask(&candidate) {
            Kind::Program => None,
            Kind::NotExecutable => Some(no_permission(&candidate)),
            Kind::NotRegular => Some(format!("{start}, which is not a regular file: {candidate}")),
            Kind::Failed(error) if error.kind() == io::ErrorKind::NotFound => {
                Some(format!("{start}, and nothing is at {candidate}"))
            }
            Kind::Failed(error) => Some(format!(
                "{start}, which the daemon cannot look at: {error}: {candidate}"
            )),
        };
    }

    // A secret of this name could replace the `PATH`, and the check never reads a value.
    if command
        .secrets
        .iter()
        .any(|name| name.as_str() == PATH_SECRET)
    {
        return None;
    }

    let mut not_executable: Option<String> = None;
    for entry in path.split(':') {
        let candidate = if entry.starts_with('/') {
            join(entry, word)
        } else {
            join(&join(folder, entry), word)
        };
        match ask(&candidate) {
            Kind::Program => return None,
            Kind::NotExecutable => {
                not_executable.get_or_insert(candidate);
            }
            Kind::NotRegular | Kind::Failed(_) => {}
        }
    }
    if let Some(candidate) = not_executable {
        return Some(no_permission(&candidate));
    }

    let mut message =
        format!("{start}, which is in no folder of the PATH that the configuration gives to steps");
    if matches!(ask(&join(folder, word)), Kind::Program) {
        message.push_str(
            "; to run the file of that name in the working directory, write ./ in front of it",
        );
    }
    Some(message)
}

/// The message about the shape of a path of the result check, or `None` when it is a
/// relative path without a `..` part and without a control character.
fn path_shape(field: &str, text: &str, base: &str) -> Option<String> {
    if text.is_empty() {
        Some(format!(
            "{field} is empty: it names a file, relative to {base}"
        ))
    } else if text.chars().any(char::is_control) {
        Some(format!(
            "{field} {} holds a control character",
            quoted(text)
        ))
    } else if text.starts_with('/') {
        Some(format!(
            "{field} {} is an absolute path: it is relative to {base}",
            quoted(text)
        ))
    } else if has_parent_component(text) {
        Some(format!(
            "{field} {} holds the path component \"..\"",
            quoted(text)
        ))
    } else {
        None
    }
}

/// The message about a schema path under the resolved folder of its step, or `None` when
/// a regular file is there. The file is not opened and its mode is not looked at.
fn schema(text: &str, folder: &str) -> Option<String> {
    let candidate = join(folder, &rest(text));
    let start = format!("check.schema {}", quoted(text));
    match fs::metadata(&candidate) {
        Ok(metadata) if metadata.is_file() => None,
        Ok(_) => Some(format!(
            "{start} names something that is not a regular file: {candidate}"
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Some(format!("{start} names no file: nothing is at {candidate}"))
        }
        Err(error) => Some(format!(
            "{start} names a path that the daemon cannot look at: {error}: {candidate}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use pero_config::Pool;
    use pero_contracts::SpaceName;
    use pero_contracts::workflow::{PoolName, VarName};
    use tempfile::TempDir;

    use super::*;
    use crate::check_file;

    /// The values that an environment borrows from, and the temporary folder they name.
    struct Scene {
        dir: TempDir,
        space: SpaceName,
        vars: BTreeMap<VarName, String>,
        pools: BTreeMap<PoolName, Pool>,
        secrets: BTreeSet<SecretName>,
        apps_roots: Vec<String>,
        path: String,
        notify_failed: Vec<Hook>,
    }

    impl Scene {
        /// The folders `apps` and `bin` in a new temporary folder; `apps` is the one apps
        /// root and `bin` the one entry of the `PATH`.
        fn new() -> Scene {
            let dir = TempDir::new().unwrap();
            let root = dir.path().to_str().unwrap().to_owned();
            fs::create_dir(format!("{root}/apps")).unwrap();
            fs::create_dir(format!("{root}/bin")).unwrap();
            Scene {
                dir,
                space: SpaceName::new("archive").unwrap(),
                vars: BTreeMap::new(),
                pools: BTreeMap::new(),
                secrets: BTreeSet::new(),
                apps_roots: vec![format!("{root}/apps")],
                path: format!("{root}/bin"),
                notify_failed: Vec::new(),
            }
        }

        fn at(&self, rest: &str) -> String {
            format!("{}/{rest}", self.dir.path().to_str().unwrap())
        }

        fn file(&self, rest: &str, mode: u32) {
            let path = self.at(rest);
            fs::write(&path, b"").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        }

        fn environment(&self) -> CheckEnvironment<'_> {
            CheckEnvironment {
                space: &self.space,
                vars: &self.vars,
                pools: &self.pools,
                secrets: Ok(&self.secrets),
                apps_roots: &self.apps_roots,
                path: &self.path,
                notify_failed: &self.notify_failed,
                notify_recovered: &[],
                source_root: None,
            }
        }

        fn check(&self, yaml: &str) -> EnvironmentCheck {
            check_environment(&workflow(yaml), &self.environment())
        }
    }

    fn workflow(yaml: &str) -> Workflow {
        pero_workflow::parse(yaml).unwrap()
    }

    fn texts(findings: &[CheckFinding]) -> Vec<String> {
        findings.iter().map(ToString::to_string).collect()
    }

    fn hook(run: &str) -> Hook {
        Hook {
            workdir: None,
            run: run.to_owned(),
            timeout: None,
            secrets: Vec::new(),
        }
    }

    const ONE_STEP: &str =
        "format: 1\nname: w\nsteps:\n  - id: a\n    timeout: 1m\n    run: tool x\n";

    #[test]
    fn a_program_in_the_path_passes_and_the_command_has_its_folder() {
        let scene = Scene::new();
        scene.file("bin/tool", 0o755);
        let answer = scene.check(ONE_STEP);
        assert!(answer.passed(), "{:?}", answer.findings);
        assert_eq!(answer.commands.len(), 1);
        assert_eq!(answer.commands[0].step.to_string(), "a");
        assert_eq!(answer.commands[0].workdir, Some(scene.at("apps")));
    }

    #[test]
    fn a_bare_word_that_is_found_nowhere_or_cannot_be_run() {
        let scene = Scene::new();
        let nowhere = "a: run starts with the program \"tool\", which is in no folder of the PATH that the configuration gives to steps";
        assert_eq!(texts(&scene.check(ONE_STEP).findings), [nowhere]);

        // A file of that name in the working directory, without an execute permission:
        // no advice.
        scene.file("apps/tool", 0o644);
        assert_eq!(texts(&scene.check(ONE_STEP).findings), [nowhere]);

        scene.file("apps/tool", 0o700);
        assert_eq!(
            texts(&scene.check(ONE_STEP).findings),
            [format!(
                "{nowhere}; to run the file of that name in the working directory, write ./ in front of it"
            )]
        );

        scene.file("bin/tool", 0o644);
        assert_eq!(
            texts(&scene.check(ONE_STEP).findings),
            [format!(
                "a: run starts with the program \"tool\", which has no execute permission: {}",
                scene.at("bin/tool")
            )]
        );
    }

    #[test]
    fn a_command_that_names_the_secret_path_gets_no_lookup_of_a_bare_word() {
        let mut scene = Scene::new();
        scene.secrets.insert(SecretName::new("PATH").unwrap());
        let answer = scene
            .check("format: 1\nname: w\nsteps:\n  - id: a\n    run: tool x\n    secrets: [PATH]\n");
        assert!(answer.passed(), "{:?}", answer.findings);
    }

    #[test]
    fn a_word_with_a_slash_is_looked_for_under_the_folder() {
        let scene = Scene::new();
        let yaml =
            "format: 1\nname: w\nsteps:\n  - id: a\n    run: ./run.sh\n    probe: bin/../x\n";
        assert_eq!(
            texts(&scene.check(yaml).findings),
            [format!(
                "a: run starts with the program \"./run.sh\", and nothing is at {}",
                scene.at("apps/run.sh")
            )]
        );

        fs::create_dir(scene.at("apps/run.sh")).unwrap();
        assert_eq!(
            texts(&scene.check(yaml).findings),
            [format!(
                "a: run starts with the program \"./run.sh\", which is not a regular file: {}",
                scene.at("apps/run.sh")
            )]
        );
    }

    #[test]
    fn the_findings_of_one_step_stand_in_their_order() {
        let scene = Scene::new();
        let yaml = "\
format: 1
name: w
vars: [REGION]
steps:
  - id: a
    run: nope
    secrets: [TOKEN]
    pool: db
    probe: ./probe.sh
    check:
      file: /out.json
      schema: s.json
";
        assert_eq!(
            texts(&scene.check(yaml).findings),
            [
                "the space archive has no variable REGION".to_owned(),
                "a: the secret TOKEN is not defined in the space archive".to_owned(),
                "a: the space archive has no pool db".to_owned(),
                "a: run starts with the program \"nope\", which is in no folder of the PATH that the configuration gives to steps".to_owned(),
                format!(
                    "a: probe starts with the program \"./probe.sh\", and nothing is at {}",
                    scene.at("apps/probe.sh")
                ),
                "a: check.file \"/out.json\" is an absolute path: it is relative to the output folder of the step".to_owned(),
                format!(
                    "a: check.schema \"s.json\" names no file: nothing is at {}",
                    scene.at("apps/s.json")
                ),
            ]
        );
    }

    #[test]
    fn a_folder_that_is_not_there_hides_what_depends_on_it() {
        let scene = Scene::new();
        let yaml = "\
format: 1
name: w
steps:
  - id: a
    workdir: gone
    run: nope
    check:
      file: ''
      schema: s.json
";
        let answer = scene.check(yaml);
        assert_eq!(
            texts(&answer.findings),
            [
                format!(
                    "a: the working directory \"gone\" is not found: nothing is at {}",
                    scene.at("apps/gone")
                ),
                "a: check.file is empty: it names a file, relative to the output folder of the step".to_owned(),
            ]
        );
        assert_eq!(answer.commands[0].workdir, None);
    }

    #[test]
    fn the_default_commands_follow_those_of_the_workflow_unless_the_mode_is_replace() {
        let mut scene = Scene::new();
        scene.notify_failed = vec![hook("true"), hook("true")];
        let extend = "\
format: 1
name: w
steps:
  - id: a
    run: 'true'
on_failure:
  - run: 'true'
notify:
  failed:
    - run: 'true'
";
        let keys = |answer: &EnvironmentCheck| -> Vec<String> {
            answer
                .commands
                .iter()
                .map(|command| command.step.to_string())
                .collect()
        };
        assert_eq!(
            keys(&scene.check(extend)),
            [
                "a",
                "on_failure.0",
                "notify_failed.0",
                "notify_failed.1",
                "notify_failed.2"
            ]
        );
        let replace = format!("{extend}  mode: replace\n");
        assert_eq!(
            keys(&scene.check(&replace)),
            ["a", "on_failure.0", "notify_failed.0"]
        );
    }

    #[test]
    fn the_cut_keeps_the_general_findings_first_and_says_that_it_cut() {
        let one = |step: Option<&StepKey>, text: &str| finding(step, text);
        let key = StepKey::Entry {
            list: CommandList::Always,
            index: 0,
        };
        let many = |count: usize, step: Option<&StepKey>| -> Vec<CheckFinding> {
            (0..count).map(|n| one(step, &format!("f{n}"))).collect()
        };

        assert_eq!(cut(many(3, None), many(97, Some(&key))).len(), 100);

        let answer = cut(many(3, None), many(98, Some(&key)));
        assert_eq!(answer.len(), 101);
        assert_eq!(
            answer[3].to_string(),
            "more than 100 faults were found in the environment, and only the first 100 are listed"
        );
        assert_eq!(answer[100].to_string(), "always.0: f96");

        let answer = cut(many(150, None), many(5, Some(&key)));
        assert_eq!(answer.len(), 101);
        assert_eq!(answer[99].to_string(), "f99");
        assert!(answer[100].message.starts_with("more than 100 faults"));
    }

    #[test]
    fn a_file_that_fails_layer_1_is_not_held_against_the_environment() {
        let scene = Scene::new();
        let report = check_file(b"format: 1\nname: w\nsteps: []\n", &scene.environment());
        assert_eq!(report.workflow, None);
        assert_eq!(report.report.layers, [CheckLayer::File]);
        assert!(!report.report.findings.is_empty());
        assert!(report.report.commands.is_empty());

        let report = check_file(ONE_STEP.as_bytes(), &scene.environment());
        assert!(report.workflow.is_some());
        assert_eq!(
            report.report.layers,
            [CheckLayer::File, CheckLayer::Environment]
        );
        assert_eq!(report.report.findings.len(), 1);
        assert_eq!(report.report.commands.len(), 1);
    }
}
