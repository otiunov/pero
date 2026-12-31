//! The creation of a run and the start of an attempt: the retry of a run id, the version
//! of the workflow, a step without a timeout, the order of the checks, the output folder.

use std::collections::BTreeMap;

use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_contracts::workflow::Workflow;

use super::support::{Bench, at, demo, names, rid, run_of, start, t0};
use crate::attempt::ensure_output_dir;
use crate::{RUN_ID_TRIES, StartRunError, StepStartError};

const ONE: &str = "steps:\n  - {id: a, run: echo a}\n";

/// Case 76 (R7): the clock moves between two tries of a run id. The second id has the
/// later time and the next entropy, and `started_at` of both documents is that time.
#[tokio::test(flavor = "local")]
async fn case_76_a_second_try_of_a_run_id_has_the_time_of_its_own_moment() {
    let bench = Bench::new(ONE).await;
    bench.store.take_ids(1);
    let run = bench.engine().start_run(start()).await.unwrap();

    let second = run_of("2026-12-25T03-00-02Z_0008");
    assert_eq!(run.run_ref(), second);
    assert_eq!(run.summary().started_at, at(2));
    assert_eq!(run.summary().status, RunStatus::Queued);

    let created = bench.store.created.borrow().clone();
    assert_eq!(created.len(), 2);
    assert_eq!(created[0].run_ref(), rid());
    assert_eq!(created[0].state.started_at, t0());
    assert_eq!(created[0].context.started_at, t0());
    assert_eq!(created[1].run_ref(), second);
    assert_eq!(created[1].state.started_at, at(2));
    assert_eq!(created[1].context.started_at, at(2));
    assert_eq!(created[1].context.run_id, second.run_id);
    assert!(
        created[1]
            .steps
            .iter()
            .all(|step| step.run_id == second.run_id)
    );
    // Nothing else differs between the two tries.
    assert_eq!(created[0].workflow, created[1].workflow);
    assert_eq!(
        created[0].context.workflow_hash,
        created[1].context.workflow_hash
    );

    assert_eq!(bench.context(&second).await.started_at, at(2));
    assert_eq!(bench.files_active().await, [second]);
}

/// R7: after `RUN_ID_TRIES` taken ids the start fails, and the store was asked that often.
#[tokio::test(flavor = "local")]
async fn a_start_gives_up_after_the_tries_of_a_run_id() {
    let bench = Bench::new(ONE).await;
    bench.store.take_ids(RUN_ID_TRIES);
    let error = bench.engine().start_run(start()).await.unwrap_err();
    assert!(matches!(error, StartRunError::IdsTaken { tried: 16, .. }));
    assert_eq!(bench.events.count("create"), 16);
    assert_eq!(bench.events.names().len(), 16);
}

/// R5: a run of a workflow whose record has the version 2 writes `workflow_version` 2.
#[tokio::test(flavor = "local")]
async fn a_run_of_the_second_version_names_the_version_2() {
    let bench = Bench::new(ONE).await;
    bench
        .accept("steps:\n  - {id: a, run: echo changed}\n")
        .await;
    bench.launcher.auto(&[]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.summary().workflow_version, 2);
    assert_eq!(bench.store.created.borrow()[0].context.workflow_version, 2);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.context(&rid()).await.workflow_version, 2);
    assert_eq!(bench.launcher.launch("a").command, "echo changed");
}

/// Case 97 (A2, A7, D23): a step without a timeout does not start. The workflow value is
/// one that the check of the format refuses, handed to the run task as it is. The check
/// for the timeout is the first: the step also names a reserved secret and a working
/// directory that does not exist, and neither is looked at.
#[tokio::test(flavor = "local")]
async fn case_97_a_step_without_a_timeout_does_not_start() {
    let plain = r#"{"format":1,"name":"w","steps":[{"id":"a","run":"echo a"}]}"#;
    let loaded = r#"{"format":1,"name":"w","steps":[{"id":"a","run":"echo a","workdir":"nope","secrets":["PERO_X"]}]}"#;
    for json in [plain, loaded] {
        assert!(pero_workflow::check_bytes(json.as_bytes()).result.is_err());
        let workflow: Workflow = serde_json::from_str(json).unwrap();
        assert_eq!(workflow.step_settings(&workflow.steps[0]).timeout, None);

        let bench = Bench::bare();
        let accepted = Bench::unchecked(json, workflow);
        let run = bench
            .engine()
            .create(start(), BTreeMap::new(), accepted)
            .await
            .unwrap();
        assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

        // No state `running`, no fetch, no launch.
        assert_eq!(
            bench.events.names(),
            names(&["create", "run running", "a failed", "run failed"])
        );
        let state = bench.step("a").await;
        assert_eq!(state.status, StepStatus::Failed);
        assert_eq!(state.invocation, None);
        assert_eq!(state.attempts.len(), 1);
        let attempt = &state.attempts[0];
        assert_eq!(attempt.number, 1);
        assert_eq!(attempt.started_at, t0());
        assert_eq!(attempt.ended_at, Some(t0()));
        assert_eq!(attempt.reason, Some(FailureReason::StartFailed));
        assert_eq!(attempt.detail.as_deref(), Some("the step a has no timeout"));
        assert_eq!(attempt.process, None);
    }
}

/// A2: the check of the secret names comes before the lookup of the working directory.
#[tokio::test(flavor = "local")]
async fn a_reserved_secret_is_refused_before_the_working_directory_is_looked_up() {
    let bench =
        Bench::new("steps:\n  - {id: a, run: echo a, workdir: nope, secrets: [TOKEN, PATH]}\n")
            .await;
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    assert_eq!(
        bench.step("a").await.attempts[0].detail.as_deref(),
        Some("the secret PATH has a reserved name and cannot be passed to a step")
    );
    assert_eq!(bench.events.count("fetch"), 0);
}

/// A2: the lookup of the working directory comes before the output folder. A step whose
/// working directory does not exist fails at the lookup, and its output folder was not
/// created; the output folder of a step that started is there.
#[tokio::test(flavor = "local")]
async fn the_output_folder_is_not_created_when_the_working_directory_is_refused() {
    let bench =
        Bench::new("steps:\n  - {id: a, run: echo a, workdir: nope}\n  - {id: b, run: echo b}\n")
            .await;
    bench.launcher.auto(&[]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    let a = bench.step("a").await;
    assert_eq!(a.attempts[0].reason, Some(FailureReason::StartFailed));
    assert!(!std::path::Path::new(&bench.output_dir("a")).exists());
    assert_eq!(bench.step("b").await.status, StepStatus::Success);
    assert!(std::path::Path::new(&bench.output_dir("b")).is_dir());
}

/// W3 and the design rule “a space's own apps root is searched first, then the main apps
/// root”: the lookup gets the apps roots of the run's space, whole and in their order. The
/// folder `tool` is under both roots, and the step runs in the one of the space.
#[tokio::test(flavor = "local")]
async fn a_folder_under_both_apps_roots_is_taken_from_the_root_of_the_space() {
    let bench = Bench::with_own_apps_root();
    let root = bench.root.clone();
    assert_eq!(
        bench.spaces.get(&demo()).unwrap().apps_roots(),
        [format!("{root}/apps-demo"), format!("{root}/apps")]
    );
    std::fs::create_dir_all(format!("{root}/apps-demo/tool")).unwrap();
    std::fs::create_dir_all(format!("{root}/apps/tool")).unwrap();
    bench
        .accept("steps:\n  - {id: a, run: echo a, workdir: tool}\n")
        .await;
    bench.launcher.auto(&[]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);

    let expected = format!("{root}/apps-demo/tool");
    assert_eq!(bench.launcher.launch("a").workdir, expected);
    assert_eq!(bench.step("a").await.invocation.unwrap().workdir, expected);
}

/// W3: a folder that only the main apps root has is found there, after the root of the
/// space, and a folder that only the root of the space has is found too: no root of the
/// list is left out.
#[tokio::test(flavor = "local")]
async fn a_folder_under_one_apps_root_is_found_whichever_root_has_it() {
    let bench = Bench::with_own_apps_root();
    let root = bench.root.clone();
    std::fs::create_dir_all(format!("{root}/apps-demo/own")).unwrap();
    std::fs::create_dir_all(format!("{root}/apps/shared")).unwrap();
    bench
        .accept(
            "steps:\n  - {id: a, run: echo a, workdir: own}\n  - {id: b, run: echo b, workdir: shared}\n",
        )
        .await;
    bench.launcher.auto(&[]);
    let run = bench.engine().start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);

    assert_eq!(
        bench.launcher.launch("a").workdir,
        format!("{root}/apps-demo/own")
    );
    assert_eq!(
        bench.launcher.launch("b").workdir,
        format!("{root}/apps/shared")
    );
}

/// Case 77 (A3): the output folder. A folder that is there is accepted; a symbolic link to
/// a folder, a file and a place without a parent are refused with the error of the creation.
#[test]
fn case_77_a_symbolic_link_at_the_place_of_the_output_folder_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().to_str().unwrap();

    let fresh = format!("{root}/fresh");
    ensure_output_dir(&fresh).unwrap();
    assert!(std::fs::symlink_metadata(&fresh).unwrap().is_dir());
    std::fs::write(format!("{fresh}/kept.txt"), b"kept").unwrap();
    ensure_output_dir(&fresh).unwrap();
    assert_eq!(std::fs::read(format!("{fresh}/kept.txt")).unwrap(), b"kept");

    let link = format!("{root}/link");
    std::os::unix::fs::symlink(&fresh, &link).unwrap();
    assert!(std::fs::metadata(&link).unwrap().is_dir());
    let file = format!("{root}/file");
    std::fs::write(&file, b"").unwrap();
    for path in [&link, &file] {
        let error = ensure_output_dir(path).unwrap_err();
        let StepStartError::OutputDir {
            path: named,
            source,
        } = &error
        else {
            panic!("{error:?}");
        };
        assert_eq!(named, path);
        assert_eq!(source.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(
            error.to_string(),
            format!("cannot create the output folder {path}")
        );
    }
    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());

    // A parent is never created.
    let deep = format!("{root}/no/parent");
    let error = ensure_output_dir(&deep).unwrap_err();
    assert!(matches!(
        &error,
        StepStartError::OutputDir { source, .. } if source.kind() == std::io::ErrorKind::NotFound
    ));
    assert!(!std::path::Path::new(&format!("{root}/no")).exists());
}
