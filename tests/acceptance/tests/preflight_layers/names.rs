//! Names: the cases 14 to 21 (N1 to N4, V3, F6, and the messages M1 to M4).
//!
//! In the cases 14 to 19, `prog(bin/tool)`.

use pero_config::{Pool, PoolOwner, SecretsError};

use crate::support::{
    BASE, LINE_MESSAGE, NAMES, Scene, archive, assert_no_finding, hook_with, line_error, pool,
    read_error, var, w, y,
};

fn names_scene() -> Scene {
    let scene = Scene::new();
    scene.prog("bin/tool");
    scene
}

#[test]
fn case_14_every_name_that_the_space_does_not_have() {
    let scene = names_scene();

    let answer = scene.check(&y(NAMES));
    scene.assert_findings(
        "case 14",
        &answer.findings,
        &[
            "the space archive has no variable B_URL",
            "the space archive has no variable A_URL",
            "a: the secret TOKEN is not defined in the space archive",
            "a: the secret OTHER is not defined in the space archive",
            "a: the space archive has no pool db",
            "b: the secret TOKEN is not defined in the space archive",
            "on_failure.0: the secret HOOK_KEY is not defined in the space archive",
        ],
    );
    assert_eq!(answer.findings[0].step, None, "case 14: the first finding");
    assert_eq!(answer.findings[1].step, None, "case 14: the second finding");
}

#[test]
fn case_15_only_the_names_that_are_missing() {
    let mut scene = names_scene();
    scene.env.set_vars(&["A_URL"]);
    scene.env.set_pools(&["db"]);
    scene.env.set_secrets(&["TOKEN"]);

    let answer = scene.check(&y(NAMES));
    scene.assert_findings(
        "case 15",
        &answer.findings,
        &[
            "the space archive has no variable B_URL",
            "a: the secret OTHER is not defined in the space archive",
            "on_failure.0: the secret HOOK_KEY is not defined in the space archive",
        ],
    );
}

#[test]
fn case_16_secret_names_that_cannot_be_read_give_one_finding() {
    let mut scene = names_scene();
    scene.env.set_vars(&["A_URL"]);
    scene.env.set_pools(&["db"]);
    scene.env.secrets = Err(read_error());

    let answer = scene.check(&y(NAMES));
    // No finding about a secret: the list is these two and no other.
    scene.assert_findings(
        "case 16",
        &answer.findings,
        &[
            "cannot read the secrets file /etc/pero/spaces.d/archive.env of the space archive: made up",
            "the space archive has no variable B_URL",
        ],
    );
    assert_eq!(answer.findings[0].step, None, "case 16: the first finding");
}

#[test]
fn case_17_the_error_is_not_reported_when_no_command_names_a_secret() {
    let mut scene = names_scene();
    scene.env.secrets = Err(read_error());

    let answer = scene.check(&w());
    assert_no_finding("case 17", &answer.findings);
}

#[test]
fn case_18_the_message_is_the_chain_of_the_error() {
    let mut scene = names_scene();
    scene.env.set_vars(&["A_URL", "B_URL"]);
    scene.env.set_pools(&["db"]);

    scene.env.secrets = Err(SecretsError::UnknownSpace { space: archive() });
    let answer = scene.check(&y(NAMES));
    scene.assert_findings(
        "case 18, UnknownSpace",
        &answer.findings,
        &["there is no space archive"],
    );
    assert_eq!(answer.findings[0].step, None, "case 18, UnknownSpace");

    scene.env.secrets = Err(line_error());
    let answer = scene.check(&y(NAMES));
    scene.assert_findings("case 18, LINE", &answer.findings, &[LINE_MESSAGE]);
    assert_eq!(answer.findings[0].step, None, "case 18, LINE");
}

#[test]
fn case_19_a_default_command_counts_unless_the_mode_is_replace() {
    let mut scene = names_scene();
    scene.env.secrets = Err(line_error());
    scene.env.notify_recovered = vec![hook_with("./notify.sh", Some("./hooks"), &["SLACK"])];

    let answer = scene.check(&w());
    scene.assert_findings(
        "case 19, extend",
        &answer.findings,
        &[
            LINE_MESSAGE,
            "notify_recovered.0: the working directory \"./hooks\" is not found: nothing is at <t>/src/hooks",
        ],
    );
    assert_eq!(answer.findings[0].step, None, "case 19, extend");

    let answer = scene.check(&y(&format!("{BASE}notify:\n  mode: replace\n")));
    assert_no_finding("case 19, replace", &answer.findings);
}

#[test]
fn case_20_every_entry_of_secrets_gives_a_finding() {
    let mut scene = names_scene();
    scene.env.notify_recovered = vec![hook_with("tool", None, &["SLACK", "SLACK"])];

    let answer = scene.check(&w());
    scene.assert_findings(
        "case 20, the secret is not defined",
        &answer.findings,
        &[
            "notify_recovered.0: the secret SLACK is not defined in the space archive",
            "notify_recovered.0: the secret SLACK is not defined in the space archive",
        ],
    );

    scene.env.set_secrets(&["SLACK"]);
    let answer = scene.check(&w());
    assert_no_finding("case 20, the secret is defined", &answer.findings);
}

#[test]
fn case_21_no_value_of_a_variable_and_no_member_of_a_pool_changes_an_answer() {
    let mut scene = names_scene();
    let workflow = y(&format!(
        "{}    pool: db\n",
        BASE.replace("name: w\n", "name: w\nvars: [A_URL]\n")
    ));
    assert_eq!(workflow.vars, [var("A_URL")], "case 21: the workflow");
    assert_eq!(
        workflow.steps[0].pool,
        Some(pool("db")),
        "case 21: the workflow"
    );

    scene.env.vars = [(var("A_URL"), "hunter2-value".to_owned())].into();
    scene.env.pools = [(
        pool("db"),
        Pool {
            owner: PoolOwner::Space(archive()),
            limit: 9,
        },
    )]
    .into();
    let first = scene.check(&workflow);

    scene.env.vars = [(var("A_URL"), String::new())].into();
    scene.env.pools = [(
        pool("db"),
        Pool {
            owner: PoolOwner::Daemon,
            limit: 1,
        },
    )]
    .into();
    let second = scene.check(&workflow);

    assert_eq!(first, second, "case 21: the first two answers");
    assert_no_finding("case 21, the first answer", &first.findings);

    scene.env.vars.clear();
    scene.env.pools.clear();
    let third = scene.check(&workflow);
    scene.assert_findings(
        "case 21, with neither",
        &third.findings,
        &[
            "the space archive has no variable A_URL",
            "a: the space archive has no pool db",
        ],
    );

    // F6: no answer of the case holds the value of the variable.
    for answer in [&first, &second, &third] {
        for finding in &answer.findings {
            assert!(
                !finding.message.contains("hunter2"),
                "case 21: a message holds the value of a variable: {:?}",
                finding.message
            );
        }
    }
}
