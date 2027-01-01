//! A notice whose commands are real commands: the cases 27 and 28 (specification, 5.3, 5.5,
//! 5.6, 5.8, 5.9). Every command ends by itself at once.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use pero_acceptance::{STEP_PATH, tree, within};
use pero_contracts::state::{CommandList, FailureReason, StepKey};
use pero_engine::{Notice, NoticeReport};

use crate::support::{Real, demo, secret_name, w};
use crate::told::{TEXT, assert_nothing_of_a_run, notice_env};

/// The body of the workflow of both cases, after `HEAD`. No case starts a run of it.
const BODY: &str = "steps:\n  - {id: a, run: echo a}\n";

/// The space file `R_TWO` of the test cases.
const R_TWO: &str = "[vars]\nTEAM = \"data\"\n\n[[notify.failed]]\nrun = 'env > seen.txt'\ntimeout = \"30s\"\n\n[[notify.failed]]\nrun = 'test \"$HOOK_TOKEN\" = \"hook-206-not-real\" && exit 3'\ntimeout = \"30s\"\nsecrets = [\"HOOK_TOKEN\"]\n";

/// The space file `R_SRC` of the test cases.
const R_SRC: &str = "[[notify.failed]]\nrun = 'echo \"[$PERO_WORKFLOW][$PERO_EVENT]\" > where.txt'\ntimeout = \"30s\"\nworkdir = \"./ops\"\n";

/// The secret value of case 27. It is made up.
const HOOK_VALUE: &str = "hook-206-not-real";

/// The key of the command at this position of the list.
fn key(index: u32) -> StepKey {
    StepKey::Entry {
        list: CommandList::NotifyFailed,
        index,
    }
}

/// Whether `bytes` holds `part`.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

/// `notify_failed` with this notice on the engine of the fixture, awaited through `within`,
/// which the case expects to answer `Ok`.
async fn notified(real: &Real, notice: Notice) -> NoticeReport {
    let engine = real.engine();
    match within("the answer of notify_failed", engine.notify_failed(notice)).await {
        Ok(report) => report,
        Err(error) => panic!("notify_failed answered with an error: {error:?}"),
    }
}

/// `tree(DATA)`.
fn data_tree(real: &Real) -> BTreeMap<String, Option<Vec<u8>>> {
    tree(real.sandbox.data_root())
}

/// `before` and the one entry `commands`, a folder.
fn and_commands(
    mut before: BTreeMap<String, Option<Vec<u8>>>,
) -> BTreeMap<String, Option<Vec<u8>>> {
    before.insert("commands".to_owned(), None);
    before
}

/// The bytes of a file that a command wrote.
fn written(path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read the file {}: {error}", path.display()),
    }
}

/// The folder that holds the apps root of the sandbox.
fn sandbox_root(real: &Real) -> PathBuf {
    match real.sandbox.apps_root().parent() {
        Some(root) => root.to_path_buf(),
        None => panic!("the apps root of the sandbox has no parent"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_27_two_real_commands_the_environment_a_secret_a_failure_and_nothing_kept() {
    let real = Real::with_space_file(BODY, R_TWO).await;
    real.provider.set("HOOK_TOKEN", HOOK_VALUE);
    let before = data_tree(&real);

    let report = notified(&real, Notice::new(demo(), TEXT, 7).workflow(w())).await;

    let [first, second] = report.commands.as_slice() else {
        panic!("the report has not two commands: {report:?}");
    };
    assert_eq!(first.key, key(0));
    assert!(first.succeeded(), "{first:?}");
    assert_eq!(first.attempt.exit_code, Some(0));
    assert!(first.attempt.process.is_some(), "{first:?}");
    assert_eq!(second.key, key(1));
    assert_eq!(
        second.attempt.reason,
        Some(FailureReason::ExitCode),
        "{second:?}"
    );
    // The command gives 3 only when the secret arrived.
    assert_eq!(second.attempt.exit_code, Some(3), "{second:?}");

    // What the first command saw: one line `NAME=value` for every variable.
    let seen = written(&real.sandbox.apps_root().join("seen.txt"));
    let text = String::from_utf8(seen).expect("seen.txt is UTF-8");
    let mut found = BTreeMap::new();
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            panic!("a line of seen.txt is no variable: {line:?}");
        };
        let twice = found.insert(name.to_owned(), value.to_owned());
        assert_eq!(twice, None, "the variable {name} is there twice");
    }
    let mut expected = notice_env(STEP_PATH, "w", TEXT);
    expected.insert("PERO_VAR_TEAM".to_owned(), "data".to_owned());
    for (name, value) in &expected {
        assert_eq!(found.get(name), Some(value), "the variable {name}");
    }
    // Every other name is one that `sh` sets itself: so no variable of a run, no secret of
    // the other command and no variable of the test process reached the command.
    for name in found.keys() {
        assert!(
            expected.contains_key(name) || ["PWD", "OLDPWD", "SHLVL", "_"].contains(&name.as_str()),
            "the command found the variable {name}"
        );
    }
    assert_nothing_of_a_run(&found);
    assert!(!found.contains_key("HOOK_TOKEN"));

    assert_eq!(
        real.provider.fetches(),
        vec![vec![secret_name("HOOK_TOKEN")]]
    );
    let after = data_tree(&real);
    assert_eq!(after, and_commands(before));
    for (name, content) in &after {
        if let Some(bytes) = content {
            assert!(
                !holds(bytes, HOOK_VALUE.as_bytes()),
                "the file {name} holds the secret value"
            );
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_28_a_real_command_below_the_source_root_without_a_workflow() {
    let real = Real::with_space_file(BODY, R_SRC).await;
    let clone = sandbox_root(&real).join("clone");
    fs::create_dir_all(clone.join("ops")).expect("the folder clone/ops can be created");
    let source_root = clone.to_str().expect("the folder clone is UTF-8");
    let before = data_tree(&real);

    let report = notified(&real, Notice::new(demo(), TEXT, 7).source_root(source_root)).await;

    let [only] = report.commands.as_slice() else {
        panic!("the report has not one command: {report:?}");
    };
    assert!(only.succeeded(), "{only:?}");
    // No workflow: `PERO_WORKFLOW` is the empty text.
    assert_eq!(
        String::from_utf8_lossy(&written(&clone.join("ops").join("where.txt"))),
        "[][notify_failed]\n"
    );
    assert_eq!(data_tree(&real), and_commands(before));
}
