//! Attempts that do not start, and the working directory: the cases 33 to 44 (specification,
//! 5.3, 5.5 and 5.6).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pero_config::{WorkdirError, resolve_workdir};
use pero_contracts::state::{Attempt, FailureReason, RunStatus, StepState, StepStatus};
use pero_engine::{StepStartError, error_line};

use crate::support::{
    CHAIN, Fixture, ONE, RESERVED, SECRET, TOKEN_VALUE, assert_status, at, attempt, ended, exited,
    names, one_step_run, rid_ref, start, started, step_state, wd,
};

/// The attempt of a start failure with this detail: it ended when it started (A7).
pub fn start_failure(detail: &str) -> Attempt {
    Attempt {
        ended_at: Some(at(0)),
        reason: Some(FailureReason::StartFailed),
        detail: Some(detail.to_owned()),
        ..attempt()
    }
}

/// The state of the step `a` after a start failure of A7: `failed`, the one attempt, and no
/// invocation.
fn failed_before_a_launch(detail: &str) -> StepState {
    StepState {
        attempts: vec![start_failure(detail)],
        ..step_state("a", StepStatus::Failed)
    }
}

/// The detail of a start failure whose working directory the lookup refused.
fn workdir_detail(error: WorkdirError) -> String {
    error_line(&StepStartError::Workdir(Box::new(error)))
}

/// What `resolve_workdir` refuses the working directory `x` of the fixture with, without a
/// source root.
fn refusal(fx: &Fixture, x: &str) -> WorkdirError {
    match resolve_workdir(Some(x), &fx.apps_roots(), None) {
        Ok(found) => panic!("the lookup finds the working directory {x}: {found}"),
        Err(error) => error,
    }
}

#[tokio::test(flavor = "local")]
async fn case_33_a_working_directory_that_does_not_exist() {
    let fx = Fixture::new(&wd("nope")).await;

    let run = started(&fx.engine(), start()).await;
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a failed",
            "b not_run",
            "run failed"
        ])
    );
    let detail = workdir_detail(refusal(&fx, "nope"));
    assert!(
        detail.starts_with("cannot find the working directory: "),
        "{detail}"
    );
    assert_eq!(fx.stored_step("a").await, failed_before_a_launch(&detail));
}

#[tokio::test(flavor = "local")]
async fn case_34_a_working_directory_in_the_apps_root() {
    let fx = Fixture::new(&wd("jobs/export")).await;
    let folder = fx.folder("apps/jobs/export");

    let _run = started(&fx.engine(), start()).await;
    fx.seen("start a").await;

    assert_eq!(folder, format!("{}/apps/jobs/export", fx.root));
    assert_eq!(fx.launch("a").workdir, folder);
    let (held, _) = fx.at_launch("a");
    let invocation = held.and_then(|state| state.invocation);
    assert_eq!(
        invocation.map(|invocation| invocation.workdir),
        Some(folder)
    );
}

#[tokio::test(flavor = "local")]
async fn case_35_a_working_directory_in_the_source_of_the_workflow() {
    let fx = Fixture::bare();
    let clone = fx.folder("clone");
    let scripts = fx.folder("clone/scripts");
    fx.accept(&wd("./scripts"), Some(&clone)).await;

    let _run = started(&fx.engine(), start()).await;
    fx.seen("start a").await;

    assert_eq!(scripts, format!("{}/clone/scripts", fx.root));
    assert_eq!(fx.launch("a").workdir, scripts);
    let (held, _) = fx.at_launch("a");
    let invocation = held.and_then(|state| state.invocation);
    assert_eq!(
        invocation.map(|invocation| invocation.workdir),
        Some(scripts)
    );
    assert_eq!(fx.stored_context(&rid_ref()).await.source_root, Some(clone));
}

#[tokio::test(flavor = "local")]
async fn case_36_a_working_directory_in_the_source_and_no_source_root() {
    let fx = Fixture::new(&wd("./scripts")).await;

    let run = started(&fx.engine(), start()).await;
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    let error = refusal(&fx, "./scripts");
    assert!(
        matches!(error, WorkdirError::NoSourceRoot { .. }),
        "{error:?}"
    );
    assert_eq!(
        fx.stored_step("a").await,
        failed_before_a_launch(&workdir_detail(error))
    );
    assert_eq!(fx.stored_context(&rid_ref()).await.source_root, None);
}

/// The workflow of case 37: `WD(./scripts)` in which `b` has the working directory of `a`
/// as well, and this command.
///
/// `WD(x)` as `test-cases.md` writes it gives `b` no working directory, so `b` would run in
/// the apps root and its launch would say nothing about the source root. The case expects
/// the launch of `b` in `<ROOT>/one/scripts`, which holds only for a `b` with a `./` working
/// directory; `notes.md` records the difference.
fn both_in_scripts(command_of_b: &str) -> String {
    format!(
        "steps:\n  - {{id: a, run: echo a, workdir: ./scripts}}\n  - {{id: b, run: {command_of_b}, workdir: ./scripts, needs: [a]}}\n"
    )
}

#[tokio::test(flavor = "local")]
async fn case_37_a_run_keeps_its_source_root_and_its_workflow() {
    let fx = Fixture::bare();
    let one = fx.folder("one");
    let two = fx.folder("two");
    fx.folder("one/scripts");
    fx.folder("two/scripts");
    fx.accept(&both_in_scripts("echo b"), Some(&one)).await;

    let run = started(&fx.engine(), start()).await;
    let record_reads = fx.store.record_reads_at_create();
    assert!(
        record_reads > 0,
        "no read of the accepted workflow before `create_run`"
    );
    fx.launched("a").await;

    // A second version of `w`, with another source root and another command for `b`.
    let acceptance = fx
        .accept(&both_in_scripts("echo changed"), Some(&two))
        .await;
    assert_eq!(acceptance.accepted.version, 2);
    assert_eq!(acceptance.accepted.source_root, Some(two));
    let first = fx.stored_context(&rid_ref()).await;

    fx.end("a", 5, exited(0));
    fx.launched("b").await;
    fx.end("b", 6, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
    let second = fx.stored_context(&rid_ref()).await;

    assert_eq!(fx.launch("a").workdir, format!("{one}/scripts"));
    let b = fx.launch("b");
    assert_eq!(b.workdir, format!("{one}/scripts"));
    assert_eq!(b.command, "echo b");
    for context in [first, second] {
        assert_eq!(context.source_root, Some(one.clone()));
        assert_eq!(context.workflow_version, 1);
    }
    // R11: for a run that exists the engine never reads the workflow record again, so the
    // count stands where it stood when `create_run` was called.
    assert_eq!(fx.store.record_reads(), record_reads);
}

/// Gives a folder its mode back when the test ends, also when it fails.
struct Unlocked<'a> {
    folder: &'a str,
}

impl Drop for Unlocked<'_> {
    fn drop(&mut self) {
        // Nothing can be done about a failure here: the folder of the test stays behind.
        let _ = fs::set_permissions(self.folder, fs::Permissions::from_mode(0o755));
    }
}

#[tokio::test(flavor = "local")]
async fn case_38_a_folder_on_the_way_that_may_not_be_read() {
    let fx = Fixture::new(&wd("locked/x")).await;
    fx.folder("apps/locked/x");
    let locked = format!("{}/apps/locked", fx.root);
    let _unlocked = Unlocked { folder: &locked };
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000))
        .expect("the mode of the folder can be set");
    if fs::read_dir(Path::new(&locked)).is_ok() {
        eprintln!(
            "did not run: case 38 of 200-engine-core needs a folder that the test cannot list, and this user lists a folder of the mode 000"
        );
        return;
    }

    let error = refusal(&fx, "locked/x");
    assert!(matches!(error, WorkdirError::Read { .. }), "{error:?}");
    let run = started(&fx.engine(), start()).await;
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    let state = fx.stored_step("a").await;
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state, failed_before_a_launch(&workdir_detail(error)));
    assert_eq!(fx.launched_steps(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_39_a_secret_with_a_reserved_name() {
    let fx = Fixture::new(RESERVED).await;
    // With a value for every name, an engine that asks the provider all the same fails on
    // the expectation below and not inside the stand-in.
    fx.provider.set(&[
        ("TOKEN", TOKEN_VALUE),
        ("PERO_RUN_ID", "run-200-not-real"),
        ("PATH", "path-200-not-real"),
    ]);

    let run = started(&fx.engine(), start()).await;
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        fx.stored_step("a").await,
        failed_before_a_launch(
            "the secret PERO_RUN_ID has a reserved name and cannot be passed to a step"
        )
    );
    assert_eq!(fx.count("fetch"), 0);
    assert_eq!(fx.launched_steps(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_40_the_provider_refuses() {
    let fx = Fixture::new(SECRET).await;
    fx.provider.refuse();

    let run = started(&fx.engine(), start()).await;
    fx.launched("b").await;

    assert_eq!(
        fx.stored_step("a").await,
        failed_before_a_launch("cannot fetch the secrets: there is no space demo")
    );
    assert_eq!(fx.count("start a"), 0);
    // `b` is launched all the same, since it does not need `a`.
    assert_eq!(fx.launched_steps(), names(&["b"]));

    fx.end("b", 5, exited(0));
    assert_status(ended(run).await, RunStatus::Failed);
    assert_eq!(fx.count("start a"), 0);
    // N4: `b` waited when `a` failed, and a step that does not need the failed step is never
    // marked.
    assert_eq!(fx.count("b not_run"), 0);
    assert_eq!(fx.stored_step("b").await.status, StepStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_41_something_else_is_at_the_place_of_the_output_folder() {
    let fx = Fixture::new(ONE).await;

    let run = started(&fx.engine(), start()).await;
    // Before the test awaits anything: the run task has not worked yet (R9).
    let path = fx.step_files("a").output_dir;
    fs::write(&path, b"in the way").expect("a file can be written at the place of the folder");
    let source = match fs::create_dir(&path) {
        Ok(()) => panic!("a folder can be created where a file is"),
        Err(error) => error,
    };
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    let detail = error_line(&StepStartError::OutputDir {
        path: path.clone(),
        source,
    });
    assert_eq!(fx.stored_step("a").await, failed_before_a_launch(&detail));
    assert_eq!(fx.count("fetch"), 0);
    assert_eq!(fx.launched_steps(), names(&[]));
    assert!(Path::new(&path).is_file());
}

#[tokio::test(flavor = "local")]
async fn case_42_the_output_folder_exists_already() {
    let fx = Fixture::new(ONE).await;

    let run = started(&fx.engine(), start()).await;
    let path = fx.step_files("a").output_dir;
    fs::create_dir(&path).expect("the output folder can be created by the test");
    let kept = format!("{path}/kept.txt");
    fs::write(&kept, b"kept").expect("a file can be written into the output folder");
    fx.seen("start a").await;

    assert_eq!(fx.launched_steps(), names(&["a"]));
    assert_eq!(fs::read(&kept).ok(), Some(b"kept".to_vec()));

    fx.end("a", 5, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
    assert_eq!(fs::read(&kept).ok(), Some(b"kept".to_vec()));
}

#[tokio::test(flavor = "local")]
async fn case_43_the_wrapper_cannot_be_started() {
    let fx = Fixture::new(CHAIN).await;
    fx.launcher.refuse("a");

    let run = started(&fx.engine(), start()).await;
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a failed",
            "b not_run",
            "c not_run",
            "run failed",
        ])
    );
    let detail =
        "cannot start the wrapper: cannot start the wrapper /nonexistent/pero: no such program";
    assert_eq!(
        fx.step_writes("a"),
        vec![
            fx.with_attempt("a", StepStatus::Running, attempt()),
            fx.with_attempt("a", StepStatus::Failed, start_failure(detail)),
        ]
    );
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt("a", StepStatus::Failed, start_failure(detail))
    );
}

#[tokio::test(flavor = "local")]
async fn case_44_a_launcher_that_names_no_process() {
    let fx = Fixture::new(ONE).await;
    fx.launcher.without_process();

    let answer = one_step_run(&fx, &fx.engine()).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a success",
            "run success",
        ])
    );
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt(
            "a",
            StepStatus::Success,
            Attempt {
                ended_at: Some(at(5)),
                exit_code: Some(0),
                ..attempt()
            }
        )
    );
}
