//! The system space as apply and the preflight check see it: the cases 33 to 35
//! (specification, X3 and X4). No process is started: the check looks for a program and
//! never runs one.

use pero_acceptance::STEP_PATH;
use pero_contracts::Duration;
use pero_contracts::api::{CheckLayer, CheckedCommand, ManagedBy};
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::Hook;
use pero_preflight::{CheckEnvironment, TargetSpace, check_file};

use crate::fixture::{Fix, TEXT, names_of_the_system_space, prune_step};
use crate::support::{added, daemon_pools, hook, none, sys, system, var, var_map};

#[test]
fn case_33_the_target_space_of_apply_has_the_values_of_the_system_space() {
    let fix = Fix::new();
    let a = added(&fix.spaces, &fix.config, &fix.daemon_values());

    let target = TargetSpace::of(&fix.config, system(&a));

    let expected = TargetSpace {
        name: sys(),
        managed_by: ManagedBy::Api,
        vars: var_map(&[
            ("PERO_EXE", fix.program.as_str()),
            ("PRUNE_DATA_ROOT", fix.data().as_str()),
            ("PRUNE_KEEP_RUNS", "90d"),
            ("REGION", "eu"),
        ]),
        pools: daemon_pools(&[("db", 4)]),
        apps_roots: vec![fix.apps()],
        path: fix.config.path().to_owned(),
        notify_failed: vec![hook("tell failed")],
        notify_recovered: vec![Hook {
            workdir: None,
            run: "tell back".to_owned(),
            timeout: Some(Duration::from_secs(120)),
            secrets: Vec::new(),
        }],
    };
    assert_eq!(target, expected);
    assert_eq!(target.path, format!("{}/bin:{STEP_PATH}", fix.root));
}

#[tokio::test(flavor = "local")]
async fn case_34_the_built_in_definition_passes_the_check_against_the_system_space() {
    let fix = Fix::new();
    let a = added(&fix.spaces, &fix.config, &fix.daemon_values());
    let space = system(&a);
    let names = names_of_the_system_space(&a).await;

    let environment = CheckEnvironment::of(&fix.config, space, names.as_ref(), None);
    let report = check_file(TEXT.as_bytes(), &environment).report;

    assert_eq!(report.findings, Vec::new());
    assert_eq!(report.layers, [CheckLayer::File, CheckLayer::Environment]);
    let in_apps = |step: StepKey| CheckedCommand {
        step,
        workdir: Some(fix.apps()),
    };
    assert_eq!(
        report.commands,
        [
            in_apps(prune_step()),
            in_apps(StepKey::Entry {
                list: CommandList::NotifyFailed,
                index: 0,
            }),
            in_apps(StepKey::Entry {
                list: CommandList::NotifyRecovered,
                index: 0,
            }),
        ]
    );

    // So the command that names a secret is no command of the space, and a key of the main
    // file that begins with `PRUNE_` is no variable of it.
    assert_eq!(space.notify_failed(), [hook("tell failed")]);
    assert_eq!(space.vars().get(&var("PRUNE_EXTRA")), None);

    // The environment that apply builds gives the same report (design review 1, finding
    // F9).
    let target = TargetSpace::of(&fix.config, space);
    let of_the_target = check_file(TEXT.as_bytes(), &target.environment(names.as_ref(), None));
    assert_eq!(of_the_target.report, report);
}

#[tokio::test(flavor = "local")]
async fn case_35_without_values_the_check_names_the_two_variables_of_the_definition() {
    let fix = Fix::new();
    let b = added(&fix.spaces, &fix.config, &none());
    let space = system(&b);
    let names = names_of_the_system_space(&b).await;

    let environment = CheckEnvironment::of(&fix.config, space, names.as_ref(), None);
    let report = check_file(TEXT.as_bytes(), &environment).report;

    let findings = &report.findings;
    assert_eq!(findings.len(), 2, "{findings:?}");
    for finding in findings {
        assert_eq!(finding.layer, CheckLayer::Environment, "{finding:?}");
        assert_eq!(finding.step, None, "{finding:?}");
    }
    for name in ["PERO_EXE", "PRUNE_DATA_ROOT"] {
        let naming = findings
            .iter()
            .filter(|finding| finding.message.contains(name))
            .count();
        assert_eq!(naming, 1, "the findings that name {name}: {findings:?}");
    }

    // One command, the step: no command of the main file reached the space.
    let steps: Vec<&StepKey> = report
        .commands
        .iter()
        .map(|command| &command.step)
        .collect();
    assert_eq!(steps, [&prune_step()]);
}
