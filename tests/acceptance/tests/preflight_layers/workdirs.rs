//! Working directories: the cases 22 to 36 (W1 to W3, and the message M5).
//!
//! In every case: `prog(bin/tool)`, `dir(own/a)`, `dir(main/a)`, `dir(main/b)`,
//! `dir(src/loader)`, `file(main/f)`. The action is `check` of `W` with `workdir` set as the
//! case says, absent when it says “none”.

use std::error::Error;

use pero_config::resolve_workdir;
use pero_contracts::workflow::Workflow;

use crate::support::{
    Scene, assert_no_finding, assert_with_cause, one_finding, permissions_stop_this_user, w,
    w_workdir,
};

fn workdir_scene() -> Scene {
    let scene = Scene::new();
    scene.prog("bin/tool");
    scene.dir("own/a");
    scene.dir("main/a");
    scene.dir("main/b");
    scene.dir("src/loader");
    scene.file("main/f");
    scene
}

/// `W` with this `workdir`, or `W` itself for “none”.
fn with(workdir: Option<&str>) -> Workflow {
    match workdir {
        Some(workdir) => w_workdir(workdir),
        None => w(),
    }
}

/// A row that expects no finding and the folder of `a`.
fn resolves(what: &str, scene: &Scene, workdir: Option<&str>, folder: &str) {
    let answer = scene.check(&with(workdir));
    assert_no_finding(what, &answer.findings);
    scene.assert_commands(what, &answer.commands, &[("a", folder)]);
}

/// A row that expects one finding and no folder of `a`.
fn refused(what: &str, scene: &Scene, workdir: Option<&str>, finding: &str) {
    let answer = scene.check(&with(workdir));
    scene.assert_findings(what, &answer.findings, &[finding]);
    scene.assert_commands(what, &answer.commands, &[("a", "-")]);
}

#[test]
fn case_22_no_working_directory_is_the_first_apps_root_that_exists() {
    resolves("case 22", &workdir_scene(), None, "<t>/own");
}

#[test]
fn case_23_a_folder_of_the_first_apps_root() {
    resolves("case 23", &workdir_scene(), Some("a"), "<t>/own/a");
}

#[test]
fn case_24_a_folder_of_the_second_apps_root() {
    resolves("case 24", &workdir_scene(), Some("b"), "<t>/main/b");
}

#[test]
fn case_25_a_folder_of_no_apps_root() {
    refused(
        "case 25",
        &workdir_scene(),
        Some("c"),
        "a: the working directory \"c\" is not found: nothing is at <t>/own/c, <t>/main/c",
    );
}

#[test]
fn case_26_a_folder_of_the_source() {
    resolves(
        "case 26",
        &workdir_scene(),
        Some("./loader"),
        "<t>/src/loader",
    );
}

#[test]
fn case_27_a_folder_that_the_source_does_not_have() {
    refused(
        "case 27",
        &workdir_scene(),
        Some("./gone"),
        "a: the working directory \"./gone\" is not found: nothing is at <t>/src/gone",
    );
}

#[test]
fn case_28_a_dot_is_the_source_root() {
    resolves("case 28", &workdir_scene(), Some("."), "<t>/src");
}

#[test]
fn case_29_an_absolute_path_is_refused() {
    refused(
        "case 29",
        &workdir_scene(),
        Some("/etc"),
        "a: the working directory \"/etc\" is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./",
    );
}

#[test]
fn case_30_what_resolve_workdir_refuses_is_a_finding() {
    let scene = workdir_scene();

    refused(
        "case 30, a/../b",
        &scene,
        Some("a/../b"),
        "a: the working directory \"a/../b\" holds the path component \"..\"",
    );
    refused(
        "case 30, the empty text",
        &scene,
        Some(""),
        "a: the working directory is empty: leave it out to run in the apps root itself",
    );
    refused(
        "case 30, a<TAB>b",
        &scene,
        Some("a\tb"),
        "a: the working directory \"a\\tb\" holds a control character",
    );
    refused(
        "case 30, f",
        &scene,
        Some("f"),
        "a: the working directory \"f\" leads to <t>/main/f, which is not a folder",
    );
}

#[test]
fn case_31_a_folder_that_cannot_be_entered() {
    if !permissions_stop_this_user(31) {
        return;
    }
    let scene = workdir_scene();
    scene.dir("main/locked");

    let guard = scene.lock("main/locked");
    let answer = scene.check(&w_workdir("locked"));
    drop(guard);

    let finding = one_finding("case 31", &answer.findings);
    assert_with_cause(
        "case 31",
        &finding.to_string(),
        &scene.fill(
            "a: cannot enter the folder <t>/main/locked, where the working directory \"locked\" leads: ",
        ),
        "",
    );
    scene.assert_commands("case 31", &answer.commands, &[("a", "-")]);
}

#[test]
fn case_32_a_source_path_without_a_source_root() {
    let mut scene = workdir_scene();
    scene.env.source_root = None;
    refused(
        "case 32",
        &scene,
        Some("./loader"),
        "a: the working directory \"./loader\" is relative to the source of the workflow, and the workflow has no source root",
    );
}

#[test]
fn case_33_no_apps_root() {
    let mut scene = workdir_scene();
    scene.env.apps_roots = Vec::new();
    refused(
        "case 33",
        &scene,
        Some("a"),
        "a: the working directory \"a\" is not found: there is no apps root to look in",
    );
}

#[test]
fn case_34_no_apps_root_that_exists() {
    let mut scene = workdir_scene();
    scene.env.apps_roots = vec![scene.at("gone1"), scene.at("gone2")];
    refused(
        "case 34",
        &scene,
        None,
        "a: the working directory of a command that names none is not found: nothing is at <t>/gone1, <t>/gone2",
    );
}

#[test]
fn case_35_a_link_is_followed_and_not_resolved_in_the_text() {
    let scene = workdir_scene();
    scene.link("main/l", &scene.at("main/b"));
    resolves("case 35", &scene, Some("l"), "<t>/main/l");
}

/// The chain of an error: its text and the texts of its causes, joined by `: `.
fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text.push_str(": ");
        text.push_str(&error.to_string());
        cause = error.source();
    }
    text
}

#[test]
fn case_36_the_answer_is_the_answer_of_resolve_workdir() {
    let scene = workdir_scene();

    for workdir in [
        None,
        Some("a"),
        Some("c"),
        Some("./gone"),
        Some("/etc"),
        Some("f"),
    ] {
        let what = format!("case 36, {workdir:?}");
        let answer = scene.check(&with(workdir));
        let looked = resolve_workdir(
            workdir,
            &scene.env.apps_roots,
            scene.env.source_root.as_deref(),
        );
        assert_eq!(answer.commands.len(), 1, "{what}: the commands");
        assert_eq!(answer.commands[0].step.to_string(), "a", "{what}: the key");
        match looked {
            Ok(folder) => {
                assert_eq!(
                    answer.commands[0].workdir,
                    Some(folder),
                    "{what}: the folder"
                );
                assert_no_finding(&what, &answer.findings);
            }
            Err(error) => {
                assert_eq!(answer.commands[0].workdir, None, "{what}: the folder");
                let finding = one_finding(&what, &answer.findings);
                assert_eq!(finding.message, chain(&error), "{what}: the message");
                assert_eq!(
                    finding.step.as_ref().map(ToString::to_string),
                    Some("a".to_owned()),
                    "{what}: the key of the finding"
                );
            }
        }
    }
}
