//! The result check: the cases 69 to 80 (S1 to S3, D13, G2, and the messages M12 to M18).
//!
//! In every case: `prog(bin/tool)`, `file(main/app/schemas/out.json)`; the `workdir` is
//! `app`, so the resolved folder is `<t>/main/app`. The action is `check` of `W` with `check`
//! set to the two texts. `OUT` is `the output folder of the step` and `WD` is `the working
//! directory of the step`.

use pero_contracts::workflow::Workflow;
use pero_preflight::{EnvironmentCheck, check_environment};

use crate::support::{
    Env, FullStop, Scene, assert_no_finding, assert_with_cause, every_environment_answer,
    on_a_thread, one_finding, result_check, w_with,
};

fn check_scene() -> Scene {
    let scene = Scene::new();
    scene.prog("bin/tool");
    scene.file("main/app/schemas/out.json");
    scene
}

/// `W` with the `workdir` `app` and `check` set to the two texts.
fn with_check(file: &str, schema: &str) -> Workflow {
    w_with(|step| {
        step.workdir = Some("app".to_owned());
        step.check = result_check(file, schema);
    })
}

fn checked(scene: &Scene, file: &str, schema: &str) -> EnvironmentCheck {
    scene.check(&with_check(file, schema))
}

#[test]
fn case_69_a_schema_that_is_a_regular_file() {
    let scene = check_scene();

    let answer = checked(&scene, "result.json", "schemas/out.json");
    assert_no_finding("case 69, the first pair", &answer.findings);

    let answer = checked(&scene, "./result.json", "./schemas//out.json");
    assert_no_finding("case 69, the second pair", &answer.findings);
}

#[test]
fn case_70_a_schema_that_is_not_there() {
    let scene = check_scene();

    let answer = checked(&scene, "result.json", "schemas/gone.json");
    scene.assert_findings(
        "case 70",
        &answer.findings,
        &["a: check.schema \"schemas/gone.json\" names no file: nothing is at <t>/main/app/schemas/gone.json"],
    );
}

#[test]
fn case_71_a_schema_that_is_a_folder() {
    let scene = check_scene();

    let answer = checked(&scene, "result.json", "schemas");
    scene.assert_findings(
        "case 71, schemas",
        &answer.findings,
        &["a: check.schema \"schemas\" names something that is not a regular file: <t>/main/app/schemas"],
    );

    let answer = checked(&scene, "result.json", ".");
    scene.assert_findings(
        "case 71, a dot",
        &answer.findings,
        &["a: check.schema \".\" names something that is not a regular file: <t>/main/app"],
    );
}

#[test]
fn case_72_a_schema_below_a_regular_file_cannot_be_looked_at() {
    let scene = check_scene();

    let answer = checked(&scene, "result.json", "schemas/out.json/x");
    let finding = one_finding("case 72", &answer.findings);
    assert_with_cause(
        "case 72",
        &finding.to_string(),
        "a: check.schema \"schemas/out.json/x\" names a path that the daemon cannot look at: ",
        &scene.fill(": <t>/main/app/schemas/out.json/x"),
    );
}

const FILE_IS_EMPTY: &str =
    "a: check.file is empty: it names a file, relative to the output folder of the step";

#[test]
fn case_73_an_empty_path() {
    let scene = check_scene();

    let answer = checked(&scene, "", "schemas/out.json");
    scene.assert_findings("case 73, the file", &answer.findings, &[FILE_IS_EMPTY]);

    let answer = checked(&scene, "", "");
    scene.assert_findings(
        "case 73, both",
        &answer.findings,
        &[
            FILE_IS_EMPTY,
            "a: check.schema is empty: it names a file, relative to the working directory of the step",
        ],
    );
}

#[test]
fn case_74_an_absolute_path() {
    let scene = check_scene();

    let answer = checked(&scene, "/etc/passwd", "/etc/passwd");
    scene.assert_findings(
        "case 74",
        &answer.findings,
        &[
            "a: check.file \"/etc/passwd\" is an absolute path: it is relative to the output folder of the step",
            "a: check.schema \"/etc/passwd\" is an absolute path: it is relative to the working directory of the step",
        ],
    );
}

#[test]
fn case_75_a_parent_component_is_a_whole_part_of_the_path() {
    let scene = check_scene();

    let answer = checked(&scene, "../x", "../x");
    scene.assert_findings(
        "case 75, the first pair",
        &answer.findings,
        &[
            "a: check.file \"../x\" holds the path component \"..\"",
            "a: check.schema \"../x\" holds the path component \"..\"",
        ],
    );

    let answer = checked(&scene, "..", "a/../b");
    scene.assert_findings(
        "case 75, the second pair",
        &answer.findings,
        &[
            "a: check.file \"..\" holds the path component \"..\"",
            "a: check.schema \"a/../b\" holds the path component \"..\"",
        ],
    );

    // The expected text ends with a path that ends with a full stop, and a message that ends
    // with a value ends as the value ends (F5): the last check of "Every answer" is left out.
    let answer = scene.check_ending_with_a_value(&with_check("..x", "x.."));
    scene.assert_findings(
        "case 75, the third pair",
        &answer.findings,
        &["a: check.schema \"x..\" names no file: nothing is at <t>/main/app/x.."],
    );

    let answer = checked(&scene, "...", "schemas/out.json");
    assert_no_finding("case 75, the fourth pair", &answer.findings);
}

#[test]
fn case_76_a_control_character_is_judged_before_the_other_rules() {
    let scene = check_scene();

    let answer = checked(&scene, "a\nb", "a\u{1b}b");
    scene.assert_findings(
        "case 76, the first pair",
        &answer.findings,
        &[
            "a: check.file \"a\\nb\" holds a control character",
            "a: check.schema \"a\\u{1b}b\" holds a control character",
        ],
    );

    let answer = checked(&scene, "/a\n/../b", "/../x");
    scene.assert_findings(
        "case 76, the second pair",
        &answer.findings,
        &[
            "a: check.file \"/a\\n/../b\" holds a control character",
            "a: check.schema \"/../x\" is an absolute path: it is relative to the working directory of the step",
        ],
    );

    let answer = checked(&scene, "a\n/../b", "../\u{1b}");
    scene.assert_findings(
        "case 76, the third pair",
        &answer.findings,
        &[
            "a: check.file \"a\\n/../b\" holds a control character",
            "a: check.schema \"../\\u{1b}\" holds a control character",
        ],
    );
}

#[test]
fn case_77_the_path_is_quoted_and_cut_and_a_refused_schema_is_not_looked_for() {
    let scene = check_scene();
    let absolute = |quoted: &str| {
        format!(
            "a: check.schema {quoted} is an absolute path: it is relative to the working \
             directory of the step"
        )
    };

    // `/etc/hosts` is there on every system: a schema that S1 refuses is not looked for.
    let answer = checked(&scene, "r.json", "/etc/hosts");
    scene.assert_findings(
        "case 77, /etc/hosts",
        &answer.findings,
        &[&absolute("\"/etc/hosts\"")],
    );

    let answer = checked(&scene, "r.json", &format!("/{}", "k".repeat(100)));
    scene.assert_findings(
        "case 77, 100 letters",
        &answer.findings,
        &[&absolute(&format!("\"/{}\"...", "k".repeat(63)))],
    );

    let answer = checked(&scene, "r.json", &format!("/{}", "k".repeat(63)));
    scene.assert_findings(
        "case 77, 63 letters",
        &answer.findings,
        &[&absolute(&format!("\"/{}\"", "k".repeat(63)))],
    );

    let answer = checked(&scene, "r.json", &format!("/{}", "\"".repeat(40)));
    scene.assert_findings(
        "case 77, 40 double quotes",
        &answer.findings,
        &[&absolute(&format!("\"/{}\"...", "\\\"".repeat(31)))],
    );
}

#[test]
fn case_78_the_mode_of_a_schema_and_the_result_file_are_not_looked_at() {
    let scene = check_scene();

    scene.mode("main/app/schemas/out.json", 0o000);
    let answer = checked(&scene, "result.json", "schemas/out.json");
    assert_no_finding("case 78, a schema of the mode 0o000", &answer.findings);

    scene.dir("main/app/result.json");
    let answer = checked(&scene, "result.json", "schemas/out.json");
    assert_no_finding("case 78, a folder at check.file", &answer.findings);
}

#[test]
fn case_79_links_are_followed() {
    let scene = check_scene();
    scene.link(
        "main/app/schemas/l.json",
        &scene.at("main/app/schemas/out.json"),
    );
    scene.link("main/app/schemas/d.json", &scene.at("nowhere"));

    let answer = checked(&scene, "r.json", "schemas/l.json");
    assert_no_finding("case 79, a link to the schema", &answer.findings);

    let answer = checked(&scene, "r.json", "schemas/d.json");
    scene.assert_findings(
        "case 79, a link that leads nowhere",
        &answer.findings,
        &["a: check.schema \"schemas/d.json\" names no file: nothing is at <t>/main/app/schemas/d.json"],
    );
}

#[test]
fn case_80_a_named_pipe_is_not_a_regular_file_and_is_not_opened() {
    let scene = check_scene();
    scene.pipe("main/app/pipe");

    // A function that opened the pipe would wait for a writer that never comes, and the
    // watchdog of `wait_for` would end the test as a failure.
    let workflow = with_check("r.json", "pipe");
    let env = Env::of(scene.t());
    let answer = on_a_thread("case 80: the check of a schema that is a pipe", move || {
        check_environment(&workflow, &env.get())
    });
    every_environment_answer(&answer, FullStop::Refused);
    scene.assert_findings(
        "case 80",
        &answer.findings,
        &["a: check.schema \"pipe\" names something that is not a regular file: <t>/main/app/pipe"],
    );
}
