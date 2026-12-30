//! The probe, and what is never run: the cases 65 to 68 (P1, P7, P8, G2, D5, D18, S4).

use crate::support::{BASE, Scene, assert_no_finding, nopath, nopath_of, result_check, w_with};

#[test]
fn case_65_the_program_of_a_probe_is_checked_like_that_of_run() {
    let scene = Scene::new();

    let answer = scene.check(&w_with(|step| {
        step.run = "nope".to_owned();
        step.probe = Some("nope2 --check".to_owned());
    }));
    scene.assert_findings(
        "case 65",
        &answer.findings,
        &[&nopath("nope"), &nopath_of("a", "probe", "\"nope2\"")],
    );
}

#[test]
fn case_66_the_first_word_of_a_probe() {
    let scene = Scene::new();
    scene.prog("bin/tool");
    scene.dir("main/app");
    let with_probe = |probe: &str| {
        scene.check(&w_with(|step| {
            step.workdir = Some("app".to_owned());
            step.probe = Some(probe.to_owned());
        }))
    };

    let answer = with_probe("./check.sh");
    scene.assert_findings(
        "case 66, ./check.sh",
        &answer.findings,
        &["a: probe starts with the program \"./check.sh\", and nothing is at <t>/main/app/check.sh"],
    );

    for probe in ["   ", "exec nope", "$X"] {
        let answer = with_probe(probe);
        assert_no_finding(&format!("case 66, {probe:?}"), &answer.findings);
    }

    let answer = with_probe("nope --check");
    scene.assert_findings(
        "case 66, nope --check",
        &answer.findings,
        &[&nopath_of("a", "probe", "\"nope\"")],
    );
}

#[test]
fn case_67_nothing_of_a_workflow_is_ever_run() {
    let scene = Scene::new();
    // A program that would leave a trace: a run of it creates the file `<t>/ran`.
    let script = scene.fill("#!/bin/sh\ntouch <t>/ran\n");
    scene.write("bin/marker", script.as_bytes(), 0o755);

    let answer = scene.check(&w_with(|step| {
        step.run = "marker".to_owned();
        step.probe = Some("marker --check".to_owned());
    }));
    assert_no_finding("case 67, check_environment", &answer.findings);
    assert!(
        !scene.exists("ran"),
        "case 67: check_environment ran a program of the workflow: {} is there",
        scene.at("ran")
    );

    let text = format!(
        "{}    probe: marker --check\n",
        BASE.replace("run: tool\n", "run: marker\n")
    );
    let answer = scene.check_file(text.as_bytes());
    assert!(
        answer.workflow.is_some(),
        "case 67: the text of the case does not pass layer 1: {:?}",
        answer.report.findings
    );
    assert_no_finding("case 67, check_file", &answer.report.findings);
    assert!(
        !scene.exists("ran"),
        "case 67: check_file ran a program of the workflow: {} is there",
        scene.at("ran")
    );
}

#[test]
fn case_68_what_depends_on_a_folder_that_is_not_there_is_not_looked_at() {
    let scene = Scene::new();

    let answer = scene.check(&w_with(|step| {
        step.workdir = Some("gone".to_owned());
        step.run = "nope".to_owned();
        step.probe = Some("nope2".to_owned());
        step.check = result_check("", "schemas/out.json");
    }));
    scene.assert_findings(
        "case 68",
        &answer.findings,
        &[
            "a: the working directory \"gone\" is not found: nothing is at <t>/own/gone, <t>/main/gone",
            "a: check.file is empty: it names a file, relative to the output folder of the step",
        ],
    );
    scene.assert_commands("case 68", &answer.commands, &[("a", "-")]);
}
