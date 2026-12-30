//! General rules: the cases 97 to 100 (G1, G2, V2, K1, and the rule `J` of section 5.1).

use crate::commands::lists_scene;
use crate::passing::full_scene;
use crate::support::{FULL, LISTS, Scene, assert_no_finding, record, w, w_run, w_with, y};

#[test]
fn case_97_no_workflow_value_makes_the_check_panic() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    // No steps: a value that would not pass layer 1.
    let mut workflow = w();
    workflow.steps.clear();
    let answer = scene.check(&workflow);
    assert_no_finding("case 97, no steps", &answer.findings);
    assert!(
        answer.commands.is_empty(),
        "case 97, no steps: the commands {:?}",
        answer.commands
    );

    // Two steps that share an id.
    let mut workflow = w();
    let step = workflow.steps[0].clone();
    workflow.steps.push(step);
    let answer = scene.check(&workflow);
    assert_no_finding("case 97, a step twice", &answer.findings);
    scene.assert_commands(
        "case 97, a step twice",
        &answer.commands,
        &[("a", "<t>/own"), ("a", "<t>/own")],
    );

    // 1,500 copies of the step: more than layer 1 accepts.
    let mut workflow = w();
    let step = workflow.steps[0].clone();
    workflow.steps = vec![step; 1500];
    let answer = scene.check(&workflow);
    assert_no_finding("case 97, 1,500 steps", &answer.findings);
    assert_eq!(
        answer.commands.len(),
        1500,
        "case 97, 1,500 steps: the commands"
    );

    // An empty `run`.
    let answer = scene.check(&w_run(""));
    assert_no_finding("case 97, an empty run", &answer.findings);

    // A NUL in the texts.
    let answer = scene.check(&w_with(|step| {
        step.workdir = Some("a\0b".to_owned());
        step.run = "to\0ol".to_owned();
        step.probe = Some("   ".to_owned());
    }));
    scene.assert_findings(
        "case 97, a NUL",
        &answer.findings,
        &["a: the working directory \"a\\0b\" holds a control character"],
    );
    scene.assert_commands("case 97, a NUL", &answer.commands, &[("a", "-")]);
}

#[test]
fn case_98_a_root_that_is_not_absolute_is_a_value_like_any_other() {
    let mut scene = Scene::new();
    scene.prog("bin/tool");
    let apps_roots = scene.env.apps_roots.clone();

    scene.env.apps_roots = vec!["relative".to_owned()];
    let answer = scene.check(&w());
    scene.assert_findings(
        "case 98, an apps root",
        &answer.findings,
        &["a: the root \"relative\" is not an absolute path"],
    );
    scene.assert_commands("case 98, an apps root", &answer.commands, &[("a", "-")]);

    // The other two parts change the source root of `ENV` and nothing else.
    scene.env.apps_roots = apps_roots;
    let workflow = w_with(|step| step.workdir = Some("./x".to_owned()));

    scene.env.source_root = Some("src".to_owned());
    let answer = scene.check(&workflow);
    scene.assert_findings(
        "case 98, the source root src",
        &answer.findings,
        &["a: the root \"src\" is not an absolute path"],
    );
    scene.assert_commands(
        "case 98, the source root src",
        &answer.commands,
        &[("a", "-")],
    );

    scene.env.source_root = Some(String::new());
    let answer = scene.check(&workflow);
    scene.assert_findings(
        "case 98, an empty source root",
        &answer.findings,
        &["a: the root \"\" is not an absolute path"],
    );
    scene.assert_commands(
        "case 98, an empty source root",
        &answer.commands,
        &[("a", "-")],
    );
}

#[test]
fn case_99_a_folder_that_ends_with_a_slash_gets_no_second_one() {
    let mut scene = Scene::new();
    scene.env.apps_roots = vec!["/".to_owned()];
    scene.env.path = "/bin".to_owned();

    // `/bin/sh` exists on Linux and on macOS as a program. Nothing is written there.
    let workflow = y("\
format: 1
name: w
steps:
  - id: a
    timeout: 1m
    run: bin/sh
  - id: b
    timeout: 1m
    workdir: bin
    run: ./sh
  - id: c
    timeout: 1m
    run: sh
");
    let answer = scene.check(&workflow);
    assert_no_finding("case 99", &answer.findings);
    scene.assert_commands(
        "case 99",
        &answer.commands,
        &[("a", "/"), ("b", "/bin"), ("c", "/")],
    );
}

#[test]
fn case_100_the_check_changes_nothing_on_the_disk() {
    // The scene of case 6.
    let scene = full_scene();
    let before = record(scene.t());
    assert!(
        before.len() >= 11,
        "case 100: the scene of case 6 has too few entries: {before:?}"
    );
    let answer = scene.check(&y(FULL));
    assert_no_finding("case 100, the scene of case 6", &answer.findings);
    let report = scene.check_file(FULL.as_bytes());
    assert!(report.workflow.is_some(), "case 100: FULL passes layer 1");
    assert_eq!(
        record(scene.t()),
        before,
        "case 100: the entries under the case folder of the scene of case 6"
    );

    // The scene of case 8, whose answer has findings.
    let scene = lists_scene();
    let before = record(scene.t());
    let answer = scene.check(&y(LISTS));
    assert_eq!(answer.findings.len(), 4, "case 100, the scene of case 8");
    let report = scene.check_file(LISTS.as_bytes());
    assert!(report.workflow.is_some(), "case 100: LISTS passes layer 1");
    assert_eq!(
        record(scene.t()),
        before,
        "case 100: the entries under the case folder of the scene of case 8"
    );
}
