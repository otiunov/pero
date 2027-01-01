//! The definition: the cases 1 to 6, 54 and 55 (specification, sections 4 and 6.1, W1 to W5,
//! W10 and W11). No process is started: the text is read by layer 1 and checked by layer 2
//! against an environment that the test fills by hand.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use pero_contracts::api::{CheckFinding, CheckLayer, CheckedCommand};
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{
    Concurrency, NotifyMode, OnOverlap, Schedule, Step, WORKFLOW_FORMAT, Workflow,
};
use pero_contracts::{ContentHash, Duration, StepId, WorkflowName};
use pero_ops::{PERO_EXE_VAR, PRUNE_WORKFLOW_NAME, PRUNE_WORKFLOW_YAML, STEP_VAR_PREFIX};

use crate::support::{
    BOTH, COMMAND, EXPECTED, FILE_AND_ENVIRONMENT, HASH, NO_CHAT_TOKEN, NO_PATH, TEXT, Tmp, chat,
    env, envn, prune, prune_step, tell, var,
};

/// The one step of a number, which is not 0.
fn nz(number: u32) -> NonZeroU32 {
    match NonZeroU32::new(number) {
        Some(number) => number,
        None => panic!("the test names the number 0"),
    }
}

/// The command at the place `index` of a default notification list.
fn entry(list: CommandList, index: u32) -> StepKey {
    StepKey::Entry { list, index }
}

/// The one finding of a list that must have exactly one.
#[track_caller]
fn one_finding<'a>(what: &str, findings: &'a [CheckFinding]) -> &'a CheckFinding {
    match findings {
        [finding] => finding,
        _ => panic!("{what}: expected exactly one finding, got {findings:?}"),
    }
}

#[test]
fn case_01_the_text_is_the_text_of_the_specification() {
    assert_eq!(TEXT, PRUNE_WORKFLOW_YAML);
    assert_eq!(TEXT, EXPECTED);

    let bytes = TEXT.as_bytes();
    assert_eq!(bytes.len(), 566, "the length of the text");
    assert!(TEXT.is_ascii(), "the text holds a byte that is not ASCII");
    assert!(!bytes.contains(&b'\r'), "the text holds a carriage return");
    assert_eq!(bytes.last(), Some(&b'\n'), "the last byte");
    assert_ne!(
        bytes.get(bytes.len() - 2),
        Some(&b'\n'),
        "the byte before the last one"
    );
    assert_eq!(ContentHash::of(bytes).to_string(), HASH);

    assert_eq!(PRUNE_WORKFLOW_NAME, "prune");
    match WorkflowName::new(PRUNE_WORKFLOW_NAME) {
        Ok(name) => assert_eq!(name, prune()),
        Err(error) => panic!("PRUNE_WORKFLOW_NAME is no workflow name: {error}"),
    }
}

#[test]
fn case_02_layer_1_reads_the_workflow_of_the_specification() {
    let check = pero_workflow::check_bytes(TEXT.as_bytes());

    assert_eq!(check.hash.to_string(), HASH);
    let found = match check.result {
        Ok(workflow) => workflow,
        Err(error) => panic!("the definition does not pass layer 1: {error}"),
    };

    // A value that the test builds: a member that W2 does not name is absent or empty.
    let step = Step {
        id: match StepId::new("prune") {
            Ok(id) => id,
            Err(error) => panic!("\"prune\" is no step id: {error}"),
        },
        needs: Vec::new(),
        workdir: None,
        run: COMMAND.to_owned(),
        timeout: Some(Duration::from_secs(3 * 60 * 60)),
        retries: None,
        grace: None,
        secrets: Vec::new(),
        pool: None,
        probe: None,
        check: None,
        safe_to_restart: Some(true),
    };
    let expected = Workflow {
        format: WORKFLOW_FORMAT,
        name: prune(),
        description: Some("Deletes old runs and logs".to_owned()),
        vars: vec![var("PERO_EXE"), var("PRUNE_DATA_ROOT")],
        params: BTreeMap::new(),
        schedule: Some(Schedule {
            cron: "30 4 * * *".to_owned(),
            timezone: None,
            enabled: None,
        }),
        concurrency: Some(Concurrency {
            max_runs: Some(nz(1)),
            on_overlap: Some(OnOverlap::Skip),
        }),
        defaults: None,
        steps: vec![step],
        on_success: Vec::new(),
        on_failure: Vec::new(),
        always: Vec::new(),
        notify: None,
    };
    assert_eq!(found, expected);
    assert_eq!(found.format.get(), 1, "format");

    // What the members mean (D9, D10): one run at a time, the default notifications of the
    // space extended, and one attempt of 3 hours that may be started again.
    assert_eq!(found.max_runs(), nz(1));
    assert_eq!(found.on_overlap(), OnOverlap::Skip);
    assert_eq!(found.notify_mode(), NotifyMode::Extend);
    let settings = found.step_settings(&found.steps[0]);
    assert_eq!(settings.timeout, Some(Duration::from_secs(10_800)));
    assert_eq!(settings.attempts, nz(1));
    assert!(settings.safe_to_restart);

    // W6: the name that the command reads is the prefix of a step followed by the key.
    assert_eq!(
        found.steps[0].run,
        format!("exec \"${STEP_VAR_PREFIX}{PERO_EXE_VAR}\" prune --step")
    );
    assert_eq!(found.vars[0].as_str(), PERO_EXE_VAR);
}

#[test]
fn case_03_layer_2_passes_in_a_space_with_the_two_variables() {
    let tmp = Tmp::new();
    let apps = tmp.apps();

    // Nothing is at the `path`: the command names no program that layer 2 looks up.
    let answer = env(&BOTH, &apps).check(TEXT.as_bytes());

    assert!(answer.workflow.is_some(), "the answer has no workflow");
    assert_eq!(answer.report.layers, FILE_AND_ENVIRONMENT);
    assert_eq!(answer.report.findings, Vec::new());
    assert_eq!(
        answer.report.commands,
        vec![CheckedCommand {
            step: prune_step(),
            workdir: Some(apps),
        }]
    );
}

#[test]
fn case_04_layer_2_passes_with_the_variables_of_the_rules_beside_the_two() {
    let tmp = Tmp::new();
    let apps = tmp.apps();
    let five = [
        "PERO_EXE",
        "PRUNE_DATA_ROOT",
        "PRUNE_KEEP_LOGS",
        "PRUNE_KEEP_RUNS",
        "PRUNE_MAX_SIZE_MB",
    ];

    let answer = env(&five, &apps).check(TEXT.as_bytes());

    assert_eq!(answer.report.layers, FILE_AND_ENVIRONMENT);
    assert_eq!(answer.report.findings, Vec::new());
}

#[test]
fn case_05_layer_2_names_a_variable_that_the_space_lacks() {
    let tmp = Tmp::new();
    let apps = tmp.apps();

    // (a), (b): one of the two is missing.
    for (there, missing) in [
        ("PRUNE_DATA_ROOT", "PERO_EXE"),
        ("PERO_EXE", "PRUNE_DATA_ROOT"),
    ] {
        let answer = env(&[there], &apps).check(TEXT.as_bytes());
        let finding = one_finding(missing, &answer.report.findings);
        assert_eq!(finding.layer, CheckLayer::Environment, "{missing}");
        assert_eq!(finding.step, None, "{missing}");
        assert!(
            finding.message.contains(missing),
            "the message does not name {missing}: {:?}",
            finding.message
        );
    }

    // (c): both are missing.
    let answer = env(&[], &apps).check(TEXT.as_bytes());
    let findings = &answer.report.findings;
    assert_eq!(findings.len(), 2, "{findings:?}");
    for finding in findings {
        assert_eq!(finding.layer, CheckLayer::Environment, "{finding:?}");
        assert_eq!(finding.step, None, "{finding:?}");
    }
    for name in BOTH {
        let naming = findings
            .iter()
            .filter(|finding| finding.message.contains(name))
            .count();
        assert_eq!(naming, 1, "the findings that name {name}: {findings:?}");
    }
}

#[test]
fn case_06_layer_2_finds_an_apps_root_at_which_nothing_is() {
    let tmp = Tmp::new();
    let none = tmp.at("none");

    let answer = env(&BOTH, &none).check(TEXT.as_bytes());

    let finding = one_finding("no apps root", &answer.report.findings);
    assert_eq!(finding.layer, CheckLayer::Environment);
    assert_eq!(finding.step, Some(prune_step()));
}

#[test]
fn case_54_the_definition_extends_the_default_notifications_of_its_space() {
    let tmp = Tmp::new();
    let apps = tmp.apps();
    let bin = tmp.bin();

    let answer = envn(&apps, &[tell()], &[tell()], &bin).check(TEXT.as_bytes());

    assert_eq!(answer.report.layers, FILE_AND_ENVIRONMENT);
    assert_eq!(answer.report.findings, Vec::new());
    let in_apps = |step: StepKey| CheckedCommand {
        step,
        workdir: Some(apps.clone()),
    };
    assert_eq!(
        answer.report.commands,
        vec![
            in_apps(prune_step()),
            in_apps(entry(CommandList::NotifyFailed, 0)),
            in_apps(entry(CommandList::NotifyRecovered, 0)),
        ]
    );
}

#[test]
fn case_55_a_default_notification_that_the_space_cannot_run_is_a_finding() {
    let tmp = Tmp::new();
    let apps = tmp.apps();
    let bin = tmp.bin();

    // (a) A command that names a secret, in a space without that secret.
    let answer = envn(&apps, &[tell(), chat()], &[], &bin).check(TEXT.as_bytes());
    let finding = one_finding("(a)", &answer.report.findings);
    assert_eq!(finding.layer, CheckLayer::Environment, "(a)");
    assert_eq!(
        finding.step,
        Some(entry(CommandList::NotifyFailed, 1)),
        "(a)"
    );
    assert_eq!(finding.message, NO_CHAT_TOKEN, "(a)");

    // (b) A command whose program is in no folder of the `path`.
    let answer = envn(&apps, &[tell()], &[], NO_PATH).check(TEXT.as_bytes());
    let finding = one_finding("(b)", &answer.report.findings);
    assert_eq!(finding.layer, CheckLayer::Environment, "(b)");
    assert_eq!(
        finding.step,
        Some(entry(CommandList::NotifyFailed, 0)),
        "(b)"
    );
}
