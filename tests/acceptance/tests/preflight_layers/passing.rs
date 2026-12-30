//! A workflow that passes, and the example of the specification: the cases 5 to 7.

use pero_contracts::api::CheckLayer;

use crate::support::{FULL, Scene, assert_no_finding, w, y};

#[test]
fn case_5_the_base_workflow_passes() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    let answer = scene.check(&w());
    assert_no_finding("case 5", &answer.findings);
    scene.assert_commands("case 5", &answer.commands, &[("a", "<t>/own")]);
}

/// The scene of case 6: the files of `FULL` and the names that it needs.
pub fn full_scene() -> Scene {
    let mut scene = Scene::new();
    scene.prog("bin2/uv");
    scene.dir("main/tasks/portal");
    scene.file("main/tasks/portal/schemas/fetch.schema.json");
    scene.prog("src/loader/load.sh");
    scene.prog("own/quarantine_files.sh");
    scene.prog("main/hooks/notify_slack.sh");
    scene.env.set_vars(&["PORTAL_API_URL"]);
    scene.env.set_pools(&["db"]);
    scene.env.set_secrets(&["PORTAL_TOKEN", "SLACK_WEBHOOK"]);
    scene
}

#[test]
fn case_6_a_workflow_that_uses_everything_passes() {
    let scene = full_scene();

    let answer = scene.check(&y(FULL));
    assert_no_finding("case 6", &answer.findings);
    scene.assert_commands(
        "case 6",
        &answer.commands,
        &[
            ("fetch", "<t>/main/tasks/portal"),
            ("load", "<t>/src/loader"),
            ("on_failure.0", "<t>/own"),
            ("notify_failed.0", "<t>/main/hooks"),
        ],
    );
}

/// The workflow of section 9 of the specification.
const EXAMPLE: &str = "\
format: 1
name: portal-export
vars: [PORTAL_API_URL]
defaults:
  timeout: 10m
steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check
    check:
      file: result.json
      schema: schemas/fetch.schema.json
  - id: load
    needs: [fetch]
    workdir: ./loader
    run: ./load.sh
on_failure:
  - run: ./quarantine_files.sh
notify:
  failed:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
";

#[test]
fn case_7_the_example_of_the_specification() {
    // The scene of section 9, built under `t`: `<t>` stands in the place of `/srv/pero` and
    // of `/home/bob`, and `<t>/tools` in the place of `/opt/tools/bin`.
    let mut scene = Scene::new();
    scene.env.apps_roots = vec![scene.at("apps-archive"), scene.at("apps")];
    scene.env.path = scene.at("tools");
    scene.env.source_root = Some(scene.at("portal"));
    scene.env.set_secrets(&["SLACK_WEBHOOK"]);
    scene.prog("tools/uv");
    scene.dir("apps-archive");
    scene.dir("apps/tasks/portal");
    scene.dir("apps/hooks");
    scene.dir("portal");
    scene.prog("apps/quarantine_files.sh");
    scene.file("apps/hooks/notify_slack.sh");

    let answer = scene.check_file(EXAMPLE.as_bytes());

    assert_eq!(
        answer.report.layers,
        [CheckLayer::File, CheckLayer::Environment],
        "case 7: the layers"
    );
    assert!(answer.workflow.is_some(), "case 7: the workflow");
    scene.assert_findings(
        "case 7",
        &answer.report.findings,
        &[
            "the space archive has no variable PORTAL_API_URL",
            "fetch: the secret PORTAL_TOKEN is not defined in the space archive",
            "fetch: check.schema \"schemas/fetch.schema.json\" names no file: nothing is at <t>/apps/tasks/portal/schemas/fetch.schema.json",
            "load: the working directory \"./loader\" is not found: nothing is at <t>/portal/loader",
            "on_failure.0: run starts with the program \"./quarantine_files.sh\", and nothing is at <t>/apps-archive/quarantine_files.sh",
            "notify_failed.0: run starts with the program \"./notify_slack.sh\", which has no execute permission: <t>/apps/hooks/notify_slack.sh",
        ],
    );
    for finding in &answer.report.findings {
        assert_eq!(
            finding.layer,
            CheckLayer::Environment,
            "case 7: the layer of {finding:?}"
        );
    }
    scene.assert_commands(
        "case 7",
        &answer.report.commands,
        &[
            ("fetch", "<t>/apps/tasks/portal"),
            ("load", "-"),
            ("on_failure.0", "<t>/apps-archive"),
            ("notify_failed.0", "<t>/apps/hooks"),
        ],
    );
    match answer.report.refusal() {
        Some(refusal) => assert_eq!(
            refusal.message,
            "the workflow file fails the preflight check, finding 1 of 6: the space archive \
             has no variable PORTAL_API_URL",
            "case 7: the message of refusal()"
        ),
        None => panic!("case 7: refusal() is None for a report with findings"),
    }
}
