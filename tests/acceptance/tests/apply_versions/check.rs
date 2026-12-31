//! Apply, the check, its thread and the time: the cases 43 to 50 (CK1 to CK3, CK5, GN4,
//! GN5, ST1, TS3, LG2, and T1 of 220).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::pin::pin;

use pero_config::{Pool, PoolOwner};
use pero_contracts::api::{ApplyOutcome, CheckLayer, CheckReport, ErrorCode};
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName};
use pero_contracts::{ManualClock, SharedClock};
use pero_preflight::{ApplyError, TargetSpace, apply_workflow, check_file};

use crate::support::{
    CREATE_CALLS, Counting, FRAME, NO_CALLS, NOTYAML, NOVAR, NUL, Names, POOLED, SECRET, Scene, Y1,
    acc_apply, alice, assert_api, assert_outcome, dev, duration, four_o_clock, h1, hold_pool, ok,
    own_runtime, polled, refused, request, t, write_file,
};

/// The report of `check_file` in place, for a text in a space without secrets and without
/// a source root.
fn in_place(target: &TargetSpace, text: &str) -> CheckReport {
    let empty: BTreeSet<SecretName> = BTreeSet::new();
    check_file(text.as_bytes(), &target.environment(Ok(&empty), None)).report
}

#[test]
fn case_43_the_check_runs_on_the_blocking_pool_and_nothing_is_done_before_it_returns() {
    own_runtime(async {
        let scene = Scene::new();
        let rec = scene.rec();
        let names = Names::none();
        let count = Counting::new(t(0));
        let alice = alice();
        let pool = hold_pool();

        let mut action = pin!(apply_workflow(
            &rec,
            &names,
            &count.clock,
            &alice,
            &scene.dev,
            request(&dev(), Y1, None, None),
        ));
        polled(action.as_mut(), 200, "the apply of Y1", || {}).await;

        // While the pool is held.
        assert_eq!(
            rec.calls(),
            NO_CALLS,
            "the store calls while the pool is held"
        );
        assert_eq!(
            names.asked(),
            [dev()],
            "names was called once, for the space"
        );
        assert_eq!(count.nows(), 0, "now was not called while the pool is held");
        assert!(
            !scene.tmp.data_exists(),
            "DATA does not exist while the pool is held"
        );

        pool.open().await;
        let applied = ok(action.await, "the apply after the gate");

        assert_outcome(
            &applied,
            ApplyOutcome::Created,
            1,
            "the apply after the gate",
        );
        assert_eq!(rec.calls(), CREATE_CALLS, "the store calls after the gate");
        assert_eq!(count.nows(), 1, "now was called once");
        assert_eq!(names.calls(), 1, "names was called once");
    });
}

#[test]
fn case_44_the_time_of_an_acceptance_is_read_when_the_check_has_returned() {
    own_runtime(async {
        let scene = Scene::new();
        let rec = scene.rec();
        let names = Names::none();
        let manual = ManualClock::new(t(0));
        let clock: SharedClock = std::sync::Arc::new(manual.clone());
        let alice = alice();
        let pool = hold_pool();

        let mut action = pin!(apply_workflow(
            &rec,
            &names,
            &clock,
            &alice,
            &scene.dev,
            request(&dev(), Y1, None, None),
        ));
        polled(action.as_mut(), 50, "the apply of Y1", || {}).await;

        manual.set(four_o_clock());
        pool.open().await;
        let applied = ok(action.await, "the apply after the gate");

        assert_eq!(
            applied.response.accepted.accepted_at,
            four_o_clock(),
            "accepted.accepted_at"
        );
        assert_eq!(
            scene.trail().await,
            [acc_apply(1, h1(), four_o_clock(), "alice")],
            "the trail"
        );
    });
}

#[test]
fn case_45_a_call_that_is_dropped_while_it_waits_has_changed_nothing() {
    own_runtime(async {
        let scene = Scene::new();
        let rec = scene.rec();
        let names = Names::none();
        let count = Counting::new(t(0));
        let alice = alice();
        let pool = hold_pool();

        let mut action = Box::pin(apply_workflow(
            &rec,
            &names,
            &count.clock,
            &alice,
            &scene.dev,
            request(&dev(), Y1, None, None),
        ));
        polled(action.as_mut(), 50, "the apply of Y1", || {}).await;
        drop(action);

        pool.open().await;
        // The pool has one thread: this closure runs after the check of the dropped call.
        if let Err(error) = tokio::task::spawn_blocking(|| ()).await {
            panic!("the closure after the gate did not return: {error}");
        }

        assert!(
            !scene.tmp.data_exists(),
            "DATA does not exist after the dropped call"
        );
        assert_eq!(rec.calls(), NO_CALLS, "the dropped call made no store call");
    });
}

#[tokio::test(flavor = "local")]
async fn case_46_a_text_that_is_no_yaml_is_refused_before_the_store_and_the_clock() {
    let scene = Scene::new();
    let rec = scene.rec();
    let names = Names::none();
    let count = Counting::new(t(0));

    let result = apply_workflow(
        &rec,
        &names,
        &count.clock,
        &alice(),
        &scene.dev,
        request(&dev(), NOTYAML, None, None),
    )
    .await;

    let (report, refusal) = refused(result, "the apply of NOTYAML");
    assert_eq!(
        report,
        in_place(&scene.dev, NOTYAML),
        "the report is that of check_file in place"
    );
    assert_eq!(report.layers, [CheckLayer::File], "report.layers");
    assert_eq!(
        Some(&refusal),
        report.refusal().as_ref(),
        "api equals report.refusal()"
    );
    assert_eq!(refusal.code, ErrorCode::Invalid, "the code");
    assert!(
        refusal.message.starts_with(FRAME),
        "the message does not start with FRAME: {}",
        refusal.message
    );
    assert_eq!(rec.calls(), NO_CALLS, "the store calls");
    assert_eq!(names.calls(), 1, "names was called once");
    assert_eq!(count.nows(), 0, "now was not called");
    assert!(!scene.tmp.data_exists(), "DATA does not exist");
}

#[tokio::test(flavor = "local")]
async fn case_47_a_file_with_a_fault_is_invalid_whatever_the_base_version_is() {
    for start in ["S0", "S2"] {
        let scene = Scene::new();
        if start == "S2" {
            scene.s2().await;
        }
        let expected = in_place(&scene.dev, NOVAR);
        for base in [None, Some(0), Some(1), Some(2)] {
            let what = format!("from {start}, apply(alice, NOVAR, -, {base:?})");
            let before = scene.tmp.tree();
            let existed = scene.tmp.data_exists();

            let result = scene.apply(&alice(), NOVAR, None, base).await;

            let (report, refusal) = refused(result, &what);
            assert_eq!(
                report.layers,
                [CheckLayer::File, CheckLayer::Environment],
                "{what}: report.layers"
            );
            assert_eq!(
                report, expected,
                "{what}: the report is that of check_file in place"
            );
            assert_api(
                &refusal,
                ErrorCode::Invalid,
                &format!("{FRAME}the space dev has no variable MISSING"),
                &what,
            );
            assert_eq!(scene.tmp.tree(), before, "{what}: the call changes nothing");
            assert_eq!(
                scene.tmp.data_exists(),
                existed,
                "{what}: the call changes nothing"
            );
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_48_the_names_of_the_secrets_are_read_once_and_go_into_the_check() {
    // (a) The space has the secret.
    let scene = Scene::new();
    let names = Names::of(&["TOKEN"]);
    let applied = ok(
        scene
            .apply_in(
                &scene.dev,
                &names,
                &alice(),
                request(&dev(), SECRET, None, None),
            )
            .await,
        "(a)",
    );
    assert_eq!(applied.response.outcome, ApplyOutcome::Created, "(a)");
    assert_eq!(names.asked(), [dev()], "(a): the calls of names");

    // (b) The space has no secret.
    let scene = Scene::new();
    let names = Names::none();
    let (_, refusal) = refused(
        scene
            .apply_in(
                &scene.dev,
                &names,
                &alice(),
                request(&dev(), SECRET, None, None),
            )
            .await,
        "(b)",
    );
    assert_api(
        &refusal,
        ErrorCode::Invalid,
        &format!("{FRAME}a: the secret TOKEN is not defined in the space dev"),
        "(b)",
    );
    assert_eq!(names.asked(), [dev()], "(b): the calls of names");

    // (c) The names cannot be read, and the file names a secret.
    let scene = Scene::new();
    let names = Names::unknown(dev());
    let (_, refusal) = refused(
        scene
            .apply_in(
                &scene.dev,
                &names,
                &alice(),
                request(&dev(), SECRET, None, None),
            )
            .await,
        "(c)",
    );
    assert_api(
        &refusal,
        ErrorCode::Invalid,
        &format!("{FRAME}there is no space dev"),
        "(c)",
    );
    assert_eq!(names.asked(), [dev()], "(c): the calls of names");

    // (d) The names cannot be read, and the file names no secret.
    let scene = Scene::new();
    let names = Names::unknown(dev());
    let applied = ok(
        scene
            .apply_in(
                &scene.dev,
                &names,
                &alice(),
                request(&dev(), Y1, None, None),
            )
            .await,
        "(d)",
    );
    assert_eq!(applied.response.outcome, ApplyOutcome::Created, "(d)");
    assert_eq!(names.asked(), [dev()], "(d): the calls of names");
}

/// An apply by `alice` in another value of the space, with `NONE`.
async fn apply_in_space(
    scene: &Scene,
    target: &TargetSpace,
    text: &str,
) -> Result<pero_preflight::Applied, ApplyError> {
    scene
        .apply_in(
            target,
            &scene.none,
            &alice(),
            request(&dev(), text, None, None),
        )
        .await
}

/// A refused apply in another value of the space: the report is that of `check_file` in
/// place with the environment of the same space, it has `findings` findings, `api` is
/// `invalid` with the message, and the call changes nothing.
async fn refused_in_space(
    what: &str,
    scene: &Scene,
    target: &TargetSpace,
    text: &str,
    findings: usize,
    message: &str,
) {
    let (report, refusal) = refused(apply_in_space(scene, target, text).await, what);
    assert_eq!(
        report,
        in_place(target, text),
        "{what}: the report is that of check_file in place"
    );
    assert_eq!(report.findings.len(), findings, "{what}: {report:?}");
    assert_api(&refusal, ErrorCode::Invalid, message, what);
    assert!(!scene.tmp.data_exists(), "{what}: the call changes nothing");
}

#[tokio::test(flavor = "local")]
async fn case_49_the_check_uses_every_value_of_the_space_it_is_given() {
    // (a) The variables.
    let scene = Scene::new();
    let missing: VarName = match "MISSING".parse() {
        Ok(name) => name,
        Err(error) => panic!("MISSING is no variable name: {error:?}"),
    };
    let with_the_variable = TargetSpace {
        vars: BTreeMap::from([(missing, "x".to_owned())]),
        ..scene.tmp.dev()
    };
    let applied = ok(
        apply_in_space(&scene, &with_the_variable, NOVAR).await,
        "(a)",
    );
    assert_eq!(applied.response.outcome, ApplyOutcome::Created, "(a)");

    // (b) The apps roots.
    let scene = Scene::new();
    let nowhere = scene.tmp.at("nowhere");
    let without_an_apps_root = TargetSpace {
        apps_roots: vec![nowhere.clone()],
        ..scene.tmp.dev()
    };
    refused_in_space(
        "(b)",
        &scene,
        &without_an_apps_root,
        Y1,
        1,
        &format!(
            "{FRAME}a: the working directory of a command that names none is not found: nothing is at {nowhere}"
        ),
    )
    .await;

    // (c) The pools and the path.
    let scene = Scene::new();
    let program = scene.tmp.at("bin/only-here-221");
    write_file(&program, b"#!/bin/sh\n");
    if let Err(error) = fs::set_permissions(&program, fs::Permissions::from_mode(0o755)) {
        panic!("cannot set the mode of {program}: {error}");
    }
    let pool: PoolName = match "gpu".parse() {
        Ok(name) => name,
        Err(error) => panic!("gpu is no pool name: {error:?}"),
    };
    let gpu = TargetSpace {
        pools: BTreeMap::from([(
            pool,
            Pool {
                owner: PoolOwner::Daemon,
                limit: 1,
            },
        )]),
        path: scene.tmp.at("bin"),
        ..scene.tmp.dev()
    };
    let applied = ok(apply_in_space(&scene, &gpu, POOLED).await, "(c) with GPU");
    assert_eq!(
        applied.response.outcome,
        ApplyOutcome::Created,
        "(c) with GPU"
    );
    let scene = Scene::new();
    refused_in_space(
        "(c) with DEV",
        &scene,
        &scene.dev,
        POOLED,
        2,
        "the workflow file fails the preflight check, finding 1 of 2: a: the space dev has no pool gpu",
    )
    .await;

    // (d) and (e) The default commands of the two notifications.
    let command = vec![Hook {
        workdir: None,
        run: "not-here-221 now".to_owned(),
        timeout: Some(duration("30s")),
        secrets: vec![],
    }];
    let scene = Scene::new();
    let with_failed = TargetSpace {
        notify_failed: command.clone(),
        ..scene.tmp.dev()
    };
    refused_in_space(
        "(d)",
        &scene,
        &with_failed,
        Y1,
        1,
        &format!(
            "{FRAME}notify_failed.0: run starts with the program \"not-here-221\", which is in no folder of the PATH that the configuration gives to steps"
        ),
    )
    .await;
    let scene = Scene::new();
    let with_recovered = TargetSpace {
        notify_recovered: command,
        ..scene.tmp.dev()
    };
    refused_in_space(
        "(e)",
        &scene,
        &with_recovered,
        Y1,
        1,
        &format!(
            "{FRAME}notify_recovered.0: run starts with the program \"not-here-221\", which is in no folder of the PATH that the configuration gives to steps"
        ),
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_50_an_empty_text_and_a_text_with_a_nul_character_are_refused_without_a_panic() {
    let scene = Scene::new();

    let (_, refusal) = refused(
        scene.apply(&alice(), "", None, None).await,
        "the empty text",
    );
    assert_api(
        &refusal,
        ErrorCode::Invalid,
        &format!("{FRAME}the workflow file is empty: it has no fields"),
        "the empty text",
    );
    assert!(
        !scene.tmp.data_exists(),
        "the empty text: the call changes nothing"
    );

    let (report, refusal) = refused(scene.apply(&alice(), NUL, None, None).await, "NUL");
    assert_eq!(
        report,
        in_place(&scene.dev, NUL),
        "NUL: the report is that of check_file in place"
    );
    assert_eq!(refusal.code, ErrorCode::Invalid, "NUL: the code");
    assert!(!scene.tmp.data_exists(), "NUL: the call changes nothing");

    scene.assert_no_log("the case");
}
