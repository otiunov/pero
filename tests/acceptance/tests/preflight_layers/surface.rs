//! The public items: the cases 1 to 4 and 117 (section 5.2 of the specification, V1, D2, and
//! T2 of its section 13).

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::fs;
use std::path::Path;

use pero_config::{Config, Environment, SecretsError, Space, Spaces};
use pero_contracts::workflow::{SecretName, Workflow};
use pero_preflight::{
    CheckEnvironment, EnvironmentCheck, FileReport, MAX_FINDINGS, MESSAGE_CHARS, check_environment,
    check_file,
};
use tempfile::TempDir;

use crate::support::{BASE, FullStop, Scene, archive, every_message, secret, w, w_run};

#[test]
fn case_1_the_public_items_are_at_the_crate_root() {
    fn named<T: ?Sized>() {}

    named::<pero_preflight::CheckEnvironment<'static>>();
    named::<pero_preflight::EnvironmentCheck>();
    named::<pero_preflight::FileReport>();
    let _ = pero_preflight::check_environment;
    let _ = pero_preflight::check_file;

    let max_findings: usize = pero_preflight::MAX_FINDINGS;
    let message_chars: usize = pero_preflight::MESSAGE_CHARS;
    assert_eq!(max_findings, 100, "MAX_FINDINGS");
    assert_eq!(message_chars, 300, "MESSAGE_CHARS");
    assert_eq!(MAX_FINDINGS, 100);
    assert_eq!(MESSAGE_CHARS, 300);
}

#[test]
fn case_2_the_types_and_the_signatures_are_those_of_the_specification() {
    fn is_an_environment<T: Debug + Clone + Copy + Send + Sync>() {}
    fn is_an_answer<T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static>() {}

    is_an_environment::<CheckEnvironment<'static>>();
    is_an_answer::<EnvironmentCheck>();
    is_an_answer::<FileReport>();

    let _: for<'a, 'b, 'c> fn(&'a Workflow, &'b CheckEnvironment<'c>) -> EnvironmentCheck =
        check_environment;
    let _: for<'a, 'b, 'c> fn(&'a [u8], &'b CheckEnvironment<'c>) -> FileReport = check_file;
    let _: fn(&EnvironmentCheck) -> bool = EnvironmentCheck::passed;

    // A struct literal of the nine fields, and one that takes the rest from another value.
    let scene = Scene::new();
    let values = &scene.env;
    let names = BTreeSet::new();
    let env = CheckEnvironment {
        space: &values.space,
        vars: &values.vars,
        pools: &values.pools,
        secrets: Ok(&names),
        apps_roots: &values.apps_roots,
        path: &values.path,
        notify_failed: &values.notify_failed,
        notify_recovered: &values.notify_recovered,
        source_root: values.source_root.as_deref(),
    };
    let without_a_source = CheckEnvironment {
        source_root: None,
        ..env
    };
    assert_eq!(without_a_source.source_root, None);
    assert_eq!(without_a_source.path, env.path);
    // `env` is still usable: the type is `Copy`.
    assert_eq!(env.source_root, Some(scene.at("src").as_str()));
    assert_eq!(env.space, &archive());
    let copy = env;
    assert_eq!(copy.apps_roots, env.apps_roots);
}

/// The configuration of the cases 3 and 117, written into a temporary folder and loaded with
/// `Config::load` and `Spaces::load`, as the tests of 131 do: the setting `path` is
/// `/opt/x:/bin`; the space `archive` has a space file with one variable, one pool, an apps
/// root of its own and one default command for each of the two notifications. The two apps
/// roots are `<t>/apps-archive` and `<t>/apps`, which are not made; the other folders that
/// the values name do not exist either, and loading looks at none of them.
struct Loaded {
    config: Config,
    spaces: Spaces,
    t: String,
    _folder: TempDir,
}

const MAIN_FILE: &str = "path = \"/opt/x:/bin\"\n";

/// The space file of `archive`, after the line that names its apps root.
const SPACE_FILE: &str = "
[vars]
REGION = \"eu\"

[pools]
db = 2

[[notify.failed]]
workdir = \"hooks\"
run = \"./page.sh\"
timeout = \"2m\"

[[notify.recovered]]
run = \"echo recovered\"
timeout = \"30s\"
";

fn write(path: &str, text: &str) {
    if let Err(error) = fs::write(path, text) {
        panic!("cannot write {path:?}: {error}");
    }
}

fn create_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path:?}: {error}");
    }
}

fn loaded() -> Loaded {
    let folder = match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    };
    let t = match folder.path().to_str() {
        Some(t) => t.to_owned(),
        None => panic!(
            "the temporary folder {} is not valid UTF-8",
            folder.path().display()
        ),
    };
    let main_file = format!("{t}/pero.toml");
    write(&main_file, MAIN_FILE);
    create_folder(&format!("{t}/spaces/archive"));
    create_folder(&format!("{t}/spaces.d"));
    write(
        &format!("{t}/spaces.d/archive.toml"),
        &format!("apps_root = \"{t}/apps-archive\"\n{SPACE_FILE}"),
    );

    let spaces_root = format!("{t}/spaces");
    let apps_root = format!("{t}/apps");
    let env = Environment::new([
        ("PERO_DAEMON_SPACES_ROOT", spaces_root.as_str()),
        ("PERO_DAEMON_APPS_ROOT", apps_root.as_str()),
        ("PERO_DAEMON_DATA_ROOT", "/x/data"),
        ("PERO_DAEMON_SOCKET", "/x/pero.sock"),
    ]);
    let config = match Config::load(Some(Path::new(&main_file)), &env) {
        Ok(config) => config,
        Err(error) => panic!("the main file of the case must load: {error:?}"),
    };
    let spaces = match Spaces::load(&config) {
        Ok(spaces) => spaces,
        Err(error) => panic!("the spaces of the case must load: {error:?}"),
    };
    Loaded {
        config,
        spaces,
        t,
        _folder: folder,
    }
}

impl Loaded {
    fn space(&self) -> &Space {
        match self.spaces.get(&archive()) {
            Some(space) => space,
            None => panic!("the case has no space archive"),
        }
    }
}

#[test]
fn case_3_of_takes_the_environment_of_a_space_from_the_configuration() {
    let loaded = loaded();
    let config = &loaded.config;
    let space = loaded.space();
    let names: BTreeSet<SecretName> = [secret("TOKEN")].into_iter().collect();

    // What the case rests on: the values of the space, as it says them.
    assert_eq!(config.path(), "/opt/x:/bin");
    assert_eq!(space.vars().len(), 1, "the space has one variable");
    assert_eq!(space.pools().len(), 1, "the space has one pool");
    assert_eq!(space.apps_roots().len(), 2, "the space has two apps roots");
    assert_eq!(space.notify_failed().len(), 1);
    assert_eq!(space.notify_recovered().len(), 1);

    let env = CheckEnvironment::of(config, space, Ok(&names), Some("/src"));
    assert_eq!(env.space, space.name(), "space");
    assert_eq!(env.vars, space.vars(), "vars");
    assert_eq!(env.pools, space.pools(), "pools");
    assert_eq!(env.apps_roots, space.apps_roots(), "apps_roots");
    assert_eq!(
        env.apps_roots,
        [
            format!("{}/apps-archive", loaded.t),
            format!("{}/apps", loaded.t)
        ],
        "apps_roots"
    );
    assert_eq!(env.path, "/opt/x:/bin", "path");
    assert_eq!(env.notify_failed, space.notify_failed(), "notify_failed");
    assert_eq!(env.notify_failed.len(), 1, "notify_failed");
    assert_eq!(
        env.notify_recovered,
        space.notify_recovered(),
        "notify_recovered"
    );
    assert_eq!(env.notify_recovered.len(), 1, "notify_recovered");
    match env.secrets {
        Ok(found) => assert_eq!(found, &names, "secrets"),
        Err(error) => panic!("secrets: expected Ok of the set, got {error:?}"),
    }
    assert_eq!(env.source_root, Some("/src"), "source_root");

    let error = SecretsError::UnknownSpace { space: archive() };
    let env = CheckEnvironment::of(config, space, Err(&error), None);
    match env.secrets {
        Err(found) => assert!(
            std::ptr::eq(found, &error),
            "secrets: expected the error that was given, got {found:?}"
        ),
        Ok(found) => panic!("secrets: expected the error that was given, got {found:?}"),
    }
    assert_eq!(env.source_root, None, "source_root");
    // The other seven fields do not depend on the last two arguments.
    assert_eq!(env.space, space.name());
    assert_eq!(env.vars, space.vars());
    assert_eq!(env.pools, space.pools());
    assert_eq!(env.apps_roots, space.apps_roots());
    assert_eq!(env.path, config.path());
    assert_eq!(env.notify_failed, space.notify_failed());
    assert_eq!(env.notify_recovered, space.notify_recovered());
}

#[test]
fn case_4_passed_is_true_exactly_when_there_is_no_finding() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    let answer = scene.check(&w());
    assert!(answer.passed(), "W: {:?}", answer.findings);
    assert!(answer.findings.is_empty());

    let answer = scene.check(&w_run("nope"));
    assert!(!answer.passed(), "W with run = nope");
    assert!(!answer.findings.is_empty());
}

#[test]
fn case_117_a_closure_on_another_thread_answers_as_a_call_in_place() {
    let loaded = loaded();
    let config = &loaded.config;
    let space = loaded.space();
    let names: Result<BTreeSet<SecretName>, SecretsError> =
        Err(SecretsError::UnknownSpace { space: archive() });
    let files: Vec<(String, Vec<u8>)> = vec![
        (format!("{}/a", loaded.t), BASE.as_bytes().to_vec()),
        (
            format!("{}/b", loaded.t),
            b"format: 1\nname: w\nsteps: []\n".to_vec(),
        ),
    ];

    // In place.
    let in_place: Vec<FileReport> = {
        let base = CheckEnvironment::of(config, space, names.as_ref(), None);
        files
            .iter()
            .map(|(root, bytes)| {
                check_file(
                    bytes,
                    &CheckEnvironment {
                        source_root: Some(root),
                        ..base
                    },
                )
            })
            .collect()
    };

    // The same inside a closure that owns what the environment borrows from (T2). That it
    // compiles as an argument of `std::thread::spawn` says that it is `Send + 'static` and
    // returns a value that is, which is what `tokio::task::spawn_blocking` asks of it.
    let thread = {
        let config: Config = config.clone();
        let space: Space = space.clone();
        let files = files.clone();
        std::thread::spawn(move || -> Vec<FileReport> {
            let base = CheckEnvironment::of(&config, &space, names.as_ref(), None);
            files
                .iter()
                .map(|(root, bytes)| {
                    check_file(
                        bytes,
                        &CheckEnvironment {
                            source_root: Some(root),
                            ..base
                        },
                    )
                })
                .collect()
        })
    };
    let on_a_thread = match thread.join() {
        Ok(reports) => reports,
        Err(_) => panic!("the thread of the closure panicked"),
    };

    assert_eq!(on_a_thread, in_place, "the two lists");
    assert_eq!(in_place.len(), 2, "the entries");
    assert!(
        in_place[0].workflow.is_some(),
        "the first file has a workflow"
    );
    assert!(
        in_place[1].workflow.is_none(),
        "the second file has no workflow"
    );
    for report in &in_place {
        every_message(&report.report.findings, FullStop::Refused);
    }
}
