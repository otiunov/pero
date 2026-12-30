//! The commands and their keys: the cases 8 to 13 (K1 to K3, D7).

use crate::support::{
    BASE, LISTS, Scene, assert_no_finding, hook, hook_in, hook_with, lists_r, w, y,
};

/// The start of the cases 8 to 11: `prog(bin/tool)`, `prog(main/hooks/notify.sh)`;
/// `notify_failed` is `hook("./notify.sh", "hooks", [SLACK])` and `hook("nope")`;
/// `notify_recovered` is `hook("./gone.sh", "./x")`.
pub fn lists_scene() -> Scene {
    let mut scene = Scene::new();
    scene.prog("bin/tool");
    scene.prog("main/hooks/notify.sh");
    scene.env.notify_failed = vec![
        hook_with("./notify.sh", Some("hooks"), &["SLACK"]),
        hook("nope"),
    ];
    scene.env.notify_recovered = vec![hook_in("./gone.sh", "./x")];
    scene
}

const ALWAYS_1: &str = "always.1: run starts with the program \"nope\", which is in no folder of the PATH that the configuration gives to steps";

#[test]
fn case_8_the_commands_of_an_extended_workflow_and_their_keys() {
    let scene = lists_scene();

    let answer = scene.check(&y(LISTS));
    scene.assert_commands(
        "case 8",
        &answer.commands,
        &[
            ("z", "<t>/own"),
            ("a", "<t>/own"),
            ("on_success.0", "<t>/own"),
            ("always.0", "<t>/own"),
            ("always.1", "<t>/own"),
            ("notify_failed.0", "<t>/own"),
            ("notify_failed.1", "<t>/main/hooks"),
            ("notify_failed.2", "<t>/own"),
            ("notify_recovered.0", "-"),
        ],
    );
    scene.assert_findings(
        "case 8",
        &answer.findings,
        &[
            ALWAYS_1,
            "notify_failed.1: the secret SLACK is not defined in the space archive",
            "notify_failed.2: run starts with the program \"nope\", which is in no folder of the PATH that the configuration gives to steps",
            "notify_recovered.0: the working directory \"./x\" is not found: nothing is at <t>/src/x",
        ],
    );
}

#[test]
fn case_9_in_the_mode_replace_the_default_commands_are_no_commands() {
    let scene = lists_scene();

    let answer = scene.check(&y(&lists_r()));
    scene.assert_commands(
        "case 9",
        &answer.commands,
        &[
            ("z", "<t>/own"),
            ("a", "<t>/own"),
            ("on_success.0", "<t>/own"),
            ("always.0", "<t>/own"),
            ("always.1", "<t>/own"),
            ("notify_failed.0", "<t>/own"),
        ],
    );
    scene.assert_findings("case 9", &answer.findings, &[ALWAYS_1]);
}

#[test]
fn case_10_a_workflow_without_a_notify_block_extends() {
    let scene = lists_scene();

    let answer = scene.check(&w());
    scene.assert_commands(
        "case 10",
        &answer.commands,
        &[
            ("a", "<t>/own"),
            ("notify_failed.0", "<t>/main/hooks"),
            ("notify_failed.1", "<t>/own"),
            ("notify_recovered.0", "-"),
        ],
    );
    scene.assert_findings(
        "case 10",
        &answer.findings,
        &[
            "notify_failed.0: the secret SLACK is not defined in the space archive",
            "notify_failed.1: run starts with the program \"nope\", which is in no folder of the PATH that the configuration gives to steps",
            "notify_recovered.0: the working directory \"./x\" is not found: nothing is at <t>/src/x",
        ],
    );
}

#[test]
fn case_11_replace_with_no_command_of_its_own() {
    let scene = lists_scene();

    let answer = scene.check(&y(&format!("{BASE}notify:\n  mode: replace\n")));
    assert_no_finding("case 11", &answer.findings);
    scene.assert_commands("case 11", &answer.commands, &[("a", "<t>/own")]);
}

#[test]
fn case_12_in_an_extended_list_the_commands_of_the_workflow_come_first() {
    let mut scene = Scene::new();
    scene.prog("bin/tool");
    scene.env.notify_failed = vec![hook("tool"), hook("nope")];
    scene.env.notify_recovered = vec![hook("nope2")];

    let text = format!(
        "{BASE}notify:\n  mode: extend\n  recovered:\n    - run: nope3\n      timeout: 1m\n"
    );
    let answer = scene.check(&y(&text));
    scene.assert_commands(
        "case 12",
        &answer.commands,
        &[
            ("a", "<t>/own"),
            ("notify_failed.0", "<t>/own"),
            ("notify_failed.1", "<t>/own"),
            ("notify_recovered.0", "<t>/own"),
            ("notify_recovered.1", "<t>/own"),
        ],
    );
    scene.assert_findings(
        "case 12",
        &answer.findings,
        &[
            "notify_failed.1: run starts with the program \"nope\", which is in no folder of the PATH that the configuration gives to steps",
            "notify_recovered.0: run starts with the program \"nope3\", which is in no folder of the PATH that the configuration gives to steps",
            "notify_recovered.1: run starts with the program \"nope2\", which is in no folder of the PATH that the configuration gives to steps",
        ],
    );
}

#[test]
fn case_13_a_default_command_is_looked_at_like_a_command_of_the_workflow() {
    let mut scene = Scene::new();
    scene.prog("bin/tool");
    scene.prog("src/hooks/notify.sh");
    scene.env.notify_failed = vec![hook_in("./notify.sh", "./hooks")];

    let answer = scene.check(&w());
    assert_no_finding("case 13, with a source root", &answer.findings);
    scene.assert_commands(
        "case 13, with a source root",
        &answer.commands,
        &[("a", "<t>/own"), ("notify_failed.0", "<t>/src/hooks")],
    );

    scene.env.source_root = None;
    let answer = scene.check(&w());
    scene.assert_findings(
        "case 13, without a source root",
        &answer.findings,
        &["notify_failed.0: the working directory \"./hooks\" is relative to the source of the workflow, and the workflow has no source root"],
    );
    scene.assert_commands(
        "case 13, without a source root",
        &answer.commands,
        &[("a", "<t>/own"), ("notify_failed.0", "-")],
    );
}
