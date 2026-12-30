//! A program word with a slash: the cases 55 to 64 (P4, D13, and the messages M6 to M9).
//!
//! In every case: `prog(own/app/run.sh)`, `file(own/app/plain.sh)`, `dir(own/app/sub)`,
//! `prog(own/app/sub/run.sh)`; the `workdir` is `app`, so the resolved folder is
//! `<t>/own/app`. The action is `check` of `W` with `run` set to the text.

use pero_preflight::{EnvironmentCheck, check_environment};

use crate::support::{
    Env, FullStop, Scene, assert_no_finding, assert_with_cause, every_environment_answer,
    on_a_thread, one_finding, permissions_stop_this_user, w_in, w_run,
};

fn slash_scene() -> Scene {
    let scene = Scene::new();
    scene.prog("own/app/run.sh");
    scene.file("own/app/plain.sh");
    scene.dir("own/app/sub");
    scene.prog("own/app/sub/run.sh");
    scene
}

/// `check` of `W` with the `workdir` `app` and `run` set to the text.
fn check_in_app(scene: &Scene, run: &str) -> EnvironmentCheck {
    scene.check(&w_in("app", run))
}

#[test]
fn case_55_a_file_with_an_execute_permission_under_the_working_directory() {
    let scene = slash_scene();

    for run in ["./run.sh", "sub/run.sh --go", ".//sub/./run.sh"] {
        let answer = check_in_app(&scene, run);
        assert_no_finding(&format!("case 55, {run:?}"), &answer.findings);
    }
}

#[test]
fn case_56_nothing_is_at_the_candidate() {
    let scene = slash_scene();

    let answer = check_in_app(&scene, "./gone.sh");
    scene.assert_findings(
        "case 56, ./gone.sh",
        &answer.findings,
        &["a: run starts with the program \"./gone.sh\", and nothing is at <t>/own/app/gone.sh"],
    );

    let answer = check_in_app(&scene, ".//sub/./gone.sh");
    scene.assert_findings(
        "case 56, .//sub/./gone.sh",
        &answer.findings,
        &["a: run starts with the program \".//sub/./gone.sh\", and nothing is at <t>/own/app/sub/gone.sh"],
    );
}

#[test]
fn case_57_a_file_without_an_execute_permission() {
    let scene = slash_scene();

    let answer = check_in_app(&scene, "./plain.sh");
    scene.assert_findings(
        "case 57",
        &answer.findings,
        &["a: run starts with the program \"./plain.sh\", which has no execute permission: <t>/own/app/plain.sh"],
    );
}

#[test]
fn case_58_a_folder_is_not_a_regular_file() {
    let scene = slash_scene();

    let answer = check_in_app(&scene, "./sub");
    scene.assert_findings(
        "case 58, ./sub",
        &answer.findings,
        &["a: run starts with the program \"./sub\", which is not a regular file: <t>/own/app/sub"],
    );

    let answer = check_in_app(&scene, "sub/");
    scene.assert_findings(
        "case 58, sub/",
        &answer.findings,
        &["a: run starts with the program \"sub/\", which is not a regular file: <t>/own/app/sub"],
    );

    let answer = check_in_app(&scene, "./");
    scene.assert_findings(
        "case 58, ./",
        &answer.findings,
        &["a: run starts with the program \"./\", which is not a regular file: <t>/own/app"],
    );
}

#[test]
fn case_59_a_path_below_a_regular_file_cannot_be_looked_at() {
    let scene = slash_scene();

    // The system answers "not a directory" here, which is not the kind `NotFound`.
    let answer = check_in_app(&scene, "./plain.sh/x");
    let finding = one_finding("case 59", &answer.findings);
    assert_with_cause(
        "case 59",
        &finding.to_string(),
        "a: run starts with the program \"./plain.sh/x\", which the daemon cannot look at: ",
        &scene.fill(": <t>/own/app/plain.sh/x"),
    );
}

#[test]
fn case_60_a_word_that_starts_with_a_slash_is_looked_at_as_it_is_written() {
    let scene = slash_scene();

    let answer = check_in_app(&scene, "/nonexistent-220/tool x");
    scene.assert_findings(
        "case 60, /nonexistent-220/tool x",
        &answer.findings,
        &["a: run starts with the program \"/nonexistent-220/tool\", and nothing is at /nonexistent-220/tool"],
    );

    let answer = check_in_app(&scene, "/bin/sh -c true");
    assert_no_finding("case 60, /bin/sh -c true", &answer.findings);

    let answer = check_in_app(&scene, "/usr");
    scene.assert_findings(
        "case 60, /usr",
        &answer.findings,
        &["a: run starts with the program \"/usr\", which is not a regular file: /usr"],
    );

    let answer = check_in_app(&scene, &scene.fill("<t>/own/app/sub/run.sh --go"));
    assert_no_finding("case 60, <t>/own/app/sub/run.sh --go", &answer.findings);
}

#[test]
fn case_61_links_are_followed() {
    let scene = slash_scene();
    scene.link("own/app/l.sh", &scene.at("own/app/run.sh"));
    scene.link("own/app/d.sh", &scene.at("nowhere"));
    scene.link("own/app/out.sh", "/bin/sh");

    let answer = check_in_app(&scene, "./l.sh");
    assert_no_finding("case 61, ./l.sh", &answer.findings);

    let answer = check_in_app(&scene, "./d.sh");
    scene.assert_findings(
        "case 61, ./d.sh",
        &answer.findings,
        &["a: run starts with the program \"./d.sh\", and nothing is at <t>/own/app/d.sh"],
    );

    let answer = check_in_app(&scene, "./out.sh");
    assert_no_finding("case 61, ./out.sh", &answer.findings);
}

#[test]
fn case_62_a_named_pipe_is_not_a_regular_file_and_is_not_opened() {
    let scene = slash_scene();
    scene.pipe("own/app/pipe");

    // A function that opened the pipe would wait for a writer that never comes, and the
    // watchdog of `wait_for` would end the test as a failure.
    let workflow = w_in("app", "./pipe");
    let env = Env::of(scene.t());
    let answer = on_a_thread(
        "case 62: the check of a command that names a pipe",
        move || check_environment(&workflow, &env.get()),
    );
    every_environment_answer(&answer, FullStop::Refused);
    scene.assert_findings(
        "case 62",
        &answer.findings,
        &["a: run starts with the program \"./pipe\", which is not a regular file: <t>/own/app/pipe"],
    );
}

#[test]
fn case_63_without_a_working_directory_the_first_apps_root_that_exists() {
    let scene = slash_scene();
    scene.prog("main/quarantine.sh");

    let answer = scene.check(&w_run("./quarantine.sh"));
    scene.assert_findings(
        "case 63, the file is in the main apps root only",
        &answer.findings,
        &["a: run starts with the program \"./quarantine.sh\", and nothing is at <t>/own/quarantine.sh"],
    );

    scene.prog("own/quarantine.sh");
    let answer = scene.check(&w_run("./quarantine.sh"));
    assert_no_finding(
        "case 63, the file is in the apps root of the space too",
        &answer.findings,
    );
}

#[test]
fn case_64_a_folder_that_cannot_be_searched() {
    if !permissions_stop_this_user(64) {
        return;
    }
    let scene = slash_scene();
    scene.prog("own/app/locked/run.sh");

    let guard = scene.lock("own/app/locked");
    let answer = check_in_app(&scene, "locked/run.sh");
    drop(guard);

    let finding = one_finding("case 64", &answer.findings);
    assert_with_cause(
        "case 64",
        &finding.to_string(),
        "a: run starts with the program \"locked/run.sh\", which the daemon cannot look at: ",
        &scene.fill(": <t>/own/app/locked/run.sh"),
    );
}
