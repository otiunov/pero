//! A program word without a slash: the cases 43 to 54 (P5, P6, D13, D14, and the messages
//! M8, M10 and M11).
//!
//! The action is `check` of `W` with `run` set to the word, and with the `workdir` that the
//! case names.

use crate::support::{
    Scene, assert_no_finding, hint, nopath, nopath_of, permissions_stop_this_user, secrets, w_in,
    w_run, w_with, with_hint, y,
};

#[test]
fn case_43_a_later_entry_of_the_path() {
    let scene = Scene::new();
    scene.prog("bin2/tool");

    let answer = scene.check(&w_run("tool"));
    assert_no_finding("case 43", &answer.findings);
}

#[test]
fn case_44_a_file_without_an_execute_permission_does_not_end_the_search() {
    let scene = Scene::new();
    scene.file("bin/second");
    scene.prog("bin2/second");
    scene.file("bin/third");
    scene.file("bin/x");
    scene.file("bin2/x");

    let answer = scene.check(&w_run("second"));
    assert_no_finding("case 44, second", &answer.findings);

    let answer = scene.check(&w_run("third"));
    scene.assert_findings(
        "case 44, third",
        &answer.findings,
        &["a: run starts with the program \"third\", which has no execute permission: <t>/bin/third"],
    );

    // The first such candidate in the order of the entries.
    let answer = scene.check(&w_run("x"));
    scene.assert_findings(
        "case 44, x",
        &answer.findings,
        &["a: run starts with the program \"x\", which has no execute permission: <t>/bin/x"],
    );
}

#[test]
fn case_45_a_folder_and_links_in_the_path() {
    let scene = Scene::new();
    scene.dir("bin/fourth");
    scene.prog("own/run.sh");
    scene.link("bin/linked", &scene.at("own/run.sh"));
    scene.link("bin/dangling", &scene.at("nowhere"));

    let answer = scene.check(&w_run("fourth"));
    scene.assert_findings("case 45, fourth", &answer.findings, &[&nopath("fourth")]);

    let answer = scene.check(&w_run("linked"));
    assert_no_finding("case 45, linked", &answer.findings);

    let answer = scene.check(&w_run("dangling"));
    scene.assert_findings(
        "case 45, dangling",
        &answer.findings,
        &[&nopath("dangling")],
    );
}

#[test]
fn case_46_one_execute_permission_for_anybody_is_enough() {
    let scene = Scene::new();
    // The file is written once; then only its mode is set. Writing it again would fail after
    // a mode without the write permission.
    scene.file("bin/m");

    for mode in [0o100, 0o010, 0o001, 0o111] {
        scene.mode("bin/m", mode);
        let answer = scene.check(&w_run("m"));
        assert_no_finding(&format!("case 46, the mode {mode:04o}"), &answer.findings);
    }
    for mode in [0o644, 0o000] {
        scene.mode("bin/m", mode);
        let answer = scene.check(&w_run("m"));
        scene.assert_findings(
            &format!("case 46, the mode {mode:04o}"),
            &answer.findings,
            &["a: run starts with the program \"m\", which has no execute permission: <t>/bin/m"],
        );
    }
}

#[test]
fn case_47_an_entry_that_cannot_be_searched_is_passed_over() {
    if !permissions_stop_this_user(47) {
        return;
    }
    let mut scene = Scene::new();
    scene.prog("bin3/hidden");
    scene.prog("bin/tool");
    scene.env.path = scene.fill("<t>/bin3:<t>/bin");

    let guard = scene.lock("bin3");
    let hidden = scene.check(&w_run("hidden"));
    let tool = scene.check(&w_run("tool"));
    drop(guard);

    scene.assert_findings("case 47, hidden", &hidden.findings, &[&nopath("hidden")]);
    assert_no_finding("case 47, tool", &tool.findings);
}

#[test]
fn case_48_entries_that_name_nothing_a_file_or_end_with_a_slash() {
    let mut scene = Scene::new();
    scene.prog("bin/tool");
    scene.file("main/f");

    scene.env.path = scene.fill("<t>/gone:<t>/main/f:<t>/bin");
    let answer = scene.check(&w_run("tool"));
    assert_no_finding("case 48, three entries", &answer.findings);

    scene.env.path = scene.fill("<t>/bin/");
    let answer = scene.check(&w_run("tool"));
    assert_no_finding("case 48, an entry that ends with /", &answer.findings);
}

#[test]
fn case_49_a_word_that_is_only_in_the_working_directory() {
    let scene = Scene::new();
    scene.prog("own/app/run.sh");
    scene.file("own/app/plain.sh");
    scene.dir("own/app/sub");

    let answer = scene.check(&w_in("app", "run.sh"));
    scene.assert_findings("case 49, run.sh", &answer.findings, &[&hint("run.sh")]);

    // No hint: the file has no execute permission.
    let answer = scene.check(&w_in("app", "plain.sh"));
    scene.assert_findings(
        "case 49, plain.sh",
        &answer.findings,
        &[&nopath("plain.sh")],
    );

    let answer = scene.check(&w_in("app", "sub"));
    scene.assert_findings("case 49, sub", &answer.findings, &[&nopath("sub")]);
}

#[test]
fn case_50_entries_that_are_empty_or_not_absolute_are_the_working_directory() {
    let mut scene = Scene::new();
    scene.prog("own/app/run.sh");
    scene.prog("own/app/sub/run.sh");

    for path in [":<t>/bin", "<t>/bin::<t>/bin2", "", "sub", "::"] {
        scene.env.path = scene.fill(path);
        let answer = scene.check(&w_in("app", "run.sh"));
        assert_no_finding(&format!("case 50, the path {path:?}"), &answer.findings);
    }
}

#[test]
fn case_51_a_relative_entry_is_relative_to_the_folder_of_the_command() {
    let mut scene = Scene::new();
    scene.prog("own/app/run.sh");
    scene.prog("own/app/sub/run.sh");
    scene.env.path = "sub".to_owned();

    let answer = scene.check(&w_run("run.sh"));
    scene.assert_findings("case 51", &answer.findings, &[&nopath("run.sh")]);
}

#[test]
fn case_52_the_hint_is_for_the_folder_of_each_command() {
    let mut scene = Scene::new();
    scene.prog("own/app/run.sh");
    scene.env.path = scene.at("bin");

    let workflow = y("\
format: 1
name: w
steps:
  - id: a
    timeout: 1m
    workdir: app
    run: run.sh
  - id: b
    timeout: 1m
    run: run.sh
  - id: c
    timeout: 1m
    workdir: app
    run: run.sh
");
    let answer = scene.check(&workflow);
    scene.assert_findings(
        "case 52",
        &answer.findings,
        &[
            &hint("run.sh"),
            &nopath_of("b", "run", "\"run.sh\""),
            &with_hint(&nopath_of("c", "run", "\"run.sh\"")),
        ],
    );
}

#[test]
fn case_53_the_place_of_a_relative_entry_depends_on_the_folder() {
    let mut scene = Scene::new();
    scene.prog("own/app/sub/run.sh");
    scene.env.path = "sub".to_owned();

    let workflow = y("\
format: 1
name: w
steps:
  - id: a
    timeout: 1m
    workdir: app
    run: run.sh
  - id: b
    timeout: 1m
    run: run.sh
");
    let answer = scene.check(&workflow);
    scene.assert_findings(
        "case 53",
        &answer.findings,
        &[&nopath_of("b", "run", "\"run.sh\"")],
    );
}

#[test]
fn case_54_a_command_that_names_the_secret_path_gets_no_lookup_of_a_bare_word() {
    let mut scene = Scene::new();
    scene.env.set_secrets(&["PATH"]);
    let with_the_secret = |run: &str| {
        w_with(|step| {
            step.run = run.to_owned();
            step.secrets = secrets(&["PATH"]);
        })
    };

    let answer = scene.check(&with_the_secret("nope"));
    assert_no_finding("case 54, nope", &answer.findings);

    let answer = scene.check(&with_the_secret("./gone"));
    scene.assert_findings(
        "case 54, ./gone",
        &answer.findings,
        &["a: run starts with the program \"./gone\", and nothing is at <t>/own/gone"],
    );

    scene.env.set_secrets(&[]);
    let answer = scene.check(&with_the_secret("nope"));
    scene.assert_findings(
        "case 54, nope with no secret defined",
        &answer.findings,
        &["a: the secret PATH is not defined in the space archive"],
    );
}
