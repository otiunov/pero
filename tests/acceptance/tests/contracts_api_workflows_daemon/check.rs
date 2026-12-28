//! Cases 121 to 126: the check report (specification, T1 to T4).

use pero_contracts::api::{
    CheckFinding, CheckLayer, CheckReport, CheckedCommand, ErrorCode, MAX_MESSAGE_CHARS,
};

use crate::examples::{EX19_1, EX19_2, EX19_3, EX19_4, EX19_DISPLAY, EX19_REFUSALS};
use crate::support::{
    finding, key, read, rejected, report, value, value_of, written, written_pretty,
};

/// The text before the finding in the message of a refusal of a report with one finding.
const ONE_FINDING: &str = "the workflow file fails the preflight check, finding 1 of 1: ";

#[test]
fn case_121_the_three_layers_have_their_texts_and_their_order() {
    let layers = [
        (CheckLayer::File, "file"),
        (CheckLayer::Environment, "environment"),
        (CheckLayer::Probe, "probe"),
    ];
    for (layer, text) in layers {
        assert_eq!(layer.as_str(), text);
        assert_eq!(layer.to_string(), text);
        assert_eq!(value_of(&layer), serde_json::Value::from(text));
        assert_eq!(read::<CheckLayer>(&format!("\"{text}\"")), layer);
    }

    for refused in [r#""File""#, r#""layer1""#, r#""""#, "1", "null"] {
        rejected::<CheckLayer>(refused);
    }

    assert!(CheckLayer::File < CheckLayer::Environment);
    assert!(CheckLayer::Environment < CheckLayer::Probe);
    let mut sorted = [CheckLayer::Probe, CheckLayer::File, CheckLayer::Environment];
    sorted.sort();
    assert_eq!(
        sorted,
        [CheckLayer::File, CheckLayer::Environment, CheckLayer::Probe]
    );
}

#[test]
fn case_122_a_finding_is_shown_with_its_step_and_without_its_layer() {
    let shown = [
        (finding(CheckLayer::File, None, "m"), "m"),
        (
            finding(CheckLayer::Environment, Some("fetch"), "m"),
            "fetch: m",
        ),
        (
            finding(CheckLayer::Probe, Some("on_failure.0"), "m"),
            "on_failure.0: m",
        ),
        (finding(CheckLayer::File, None, ""), ""),
    ];
    for (finding, text) in shown {
        assert_eq!(finding.to_string(), text);
    }

    let second: CheckReport = read(EX19_2);
    let texts: Vec<String> = second.findings.iter().map(ToString::to_string).collect();
    assert_eq!(texts, EX19_DISPLAY);
    assert_eq!(texts[0], "the space archive has no variable PORTAL_API_URL");
    assert_eq!(
        texts[1],
        "fetch: the secret PORTAL_TOKEN is not defined in the space archive"
    );
    assert_eq!(
        texts[2],
        "load: the working directory ./loader does not exist under /home/bob/portal"
    );

    // No text names the layer.
    for text in &texts {
        assert!(!text.contains("environment"), "{text}");
    }
    // The same message with another layer is shown as the same text.
    for layer in [CheckLayer::File, CheckLayer::Environment, CheckLayer::Probe] {
        assert_eq!(finding(layer, Some("load"), "m").to_string(), "load: m");
        assert_eq!(finding(layer, None, "m").to_string(), "m");
    }
}

#[test]
fn case_123_a_report_has_passed_exactly_when_it_has_no_finding() {
    let empty = report(vec![]);
    assert!(empty.passed());
    assert_eq!(empty.refusal(), None);

    // The layers and the commands are not looked at.
    let odd = CheckReport {
        layers: vec![CheckLayer::Probe],
        findings: vec![],
        commands: vec![CheckedCommand {
            step: key("a"),
            workdir: None,
        }],
    };
    assert!(odd.passed());
    assert_eq!(odd.refusal(), None);

    let first: CheckReport = read(EX19_1);
    assert_eq!(first.layers.len(), 3);
    assert!(first.passed());
    assert_eq!(first.refusal(), None);

    for text in [EX19_2, EX19_3, EX19_4] {
        let report: CheckReport = read(text);
        assert!(!report.passed(), "{text}");
        assert!(report.refusal().is_some(), "{text}");
    }

    // A report with no layer and one finding has not passed.
    let one = report(vec![finding(CheckLayer::File, None, "m")]);
    assert!(!one.passed());
    assert!(one.refusal().is_some());
}

/// The message of the refusal of a report, which is an error with the code `invalid`.
fn refusal_of(report: &CheckReport) -> String {
    let Some(error) = report.refusal() else {
        panic!("the report has no refusal: {report:?}");
    };
    assert_eq!(error.code, ErrorCode::Invalid);
    assert_eq!(error.status(), 422);
    error.message
}

#[test]
fn case_124_a_refusal_names_the_first_finding_and_how_many_there_are() {
    let second: CheckReport = read(EX19_2);
    let third: CheckReport = read(EX19_3);
    let fourth: CheckReport = read(EX19_4);

    assert_eq!(refusal_of(&second), EX19_REFUSALS[0]);
    assert_eq!(refusal_of(&third), EX19_REFUSALS[1]);
    assert_eq!(refusal_of(&fourth), EX19_REFUSALS[2]);

    // Without its first finding, the second report starts with a finding about a step.
    let mut shorter = second.clone();
    shorter.findings.remove(0);
    assert_eq!(
        refusal_of(&shorter),
        "the workflow file fails the preflight check, finding 1 of 2: fetch: the secret PORTAL_TOKEN is not defined in the space archive"
    );

    let many: Vec<CheckFinding> = (0..1000)
        .map(|index| finding(CheckLayer::File, None, &format!("m{index}")))
        .collect();
    assert_eq!(
        refusal_of(&report(many)),
        "the workflow file fails the preflight check, finding 1 of 1000: m0"
    );

    // Only the first finding and the number enter the message: not the layers, not the
    // commands and not the layer of the finding.
    let mut other = second;
    other.layers.clear();
    other.commands.clear();
    other.findings[0].layer = CheckLayer::Probe;
    assert_eq!(refusal_of(&other), EX19_REFUSALS[0]);
}

#[test]
fn case_125_a_refusal_is_cut_to_the_longest_message() {
    assert_eq!(ONE_FINDING.chars().count(), 61);
    assert_eq!(MAX_MESSAGE_CHARS, 512);

    let long = "é".repeat(600);
    let message = refusal_of(&report(vec![finding(CheckLayer::File, None, &long)]));
    assert_eq!(message.chars().count(), 512);
    assert_eq!(message, format!("{ONE_FINDING}{}", "é".repeat(451)));

    let longer = "é".repeat(1_000_000);
    let message = refusal_of(&report(vec![finding(
        CheckLayer::Probe,
        Some("notify_failed.999"),
        &longer,
    )]));
    assert_eq!(message.chars().count(), 512);
    let start = format!("{ONE_FINDING}notify_failed.999: ");
    assert!(message.starts_with(&format!("{start}é")), "{message}");
    let rest = 512 - start.chars().count();
    assert_eq!(message, format!("{start}{}", "é".repeat(rest)));
}

#[test]
fn case_126_the_reports_of_ex19_are_written_as_shown() {
    let first: CheckReport = read(EX19_1);
    let second: CheckReport = read(EX19_2);
    let third: CheckReport = read(EX19_3);
    let fourth: CheckReport = read(EX19_4);

    assert_eq!(written_pretty(&first), EX19_1);
    assert_eq!(written_pretty(&second), EX19_2);
    assert_eq!(written(&third), EX19_3);
    assert_eq!(written(&fourth), EX19_4);

    // The second report, member by member: the first finding has no step and the other two
    // have one; the command `load` has no working directory and the other two have one.
    let environment = CheckLayer::Environment;
    assert_eq!(second.layers, [CheckLayer::File, environment]);
    assert_eq!(
        second.findings,
        [
            finding(
                environment,
                None,
                "the space archive has no variable PORTAL_API_URL"
            ),
            finding(
                environment,
                Some("fetch"),
                "the secret PORTAL_TOKEN is not defined in the space archive"
            ),
            finding(
                environment,
                Some("load"),
                "the working directory ./loader does not exist under /home/bob/portal"
            ),
        ]
    );
    assert_eq!(
        second.commands,
        [
            CheckedCommand {
                step: key("fetch"),
                workdir: Some("/srv/pero/apps/tasks/portal".to_string()),
            },
            CheckedCommand {
                step: key("load"),
                workdir: None,
            },
            CheckedCommand {
                step: key("on_failure.0"),
                workdir: Some("/srv/pero/apps".to_string()),
            },
        ]
    );
    let text = value(EX19_2);
    assert!(text["findings"][0].get("step").is_none());
    assert_eq!(text["findings"][1]["step"], "fetch");
    assert_eq!(text["findings"][2]["step"], "load");
    assert_eq!(
        text["commands"][0]["workdir"],
        "/srv/pero/apps/tasks/portal"
    );
    assert!(text["commands"][1].get("workdir").is_none());
    assert_eq!(text["commands"][2]["workdir"], "/srv/pero/apps");

    // The other reports, built from their members, are written as the same texts.
    let commands = vec![
        CheckedCommand {
            step: key("fetch"),
            workdir: Some("/srv/pero/apps/tasks/portal".to_string()),
        },
        CheckedCommand {
            step: key("load"),
            workdir: Some("/home/bob/portal/loader".to_string()),
        },
        CheckedCommand {
            step: key("on_failure.0"),
            workdir: Some("/srv/pero/apps".to_string()),
        },
    ];
    let all = vec![CheckLayer::File, environment, CheckLayer::Probe];
    let built_first = CheckReport {
        layers: all.clone(),
        findings: vec![],
        commands: commands.clone(),
    };
    assert_eq!(built_first, first);
    assert_eq!(written_pretty(&built_first), EX19_1);
    let built_third = CheckReport {
        layers: vec![CheckLayer::File],
        findings: vec![finding(
            CheckLayer::File,
            None,
            "line 4, column 5: unknown field timout",
        )],
        commands: vec![],
    };
    assert_eq!(built_third, third);
    assert_eq!(written(&built_third), EX19_3);
    let built_fourth = CheckReport {
        layers: all,
        findings: vec![finding(
            CheckLayer::Probe,
            Some("fetch"),
            "the probe ended with the exit code 3",
        )],
        commands,
    };
    assert_eq!(built_fourth, fourth);
    assert_eq!(written(&built_fourth), EX19_4);

    // An empty list is written.
    assert!(EX19_3.contains(r#""commands":[]"#));
    assert!(EX19_1.contains(r#""findings": []"#));
}
