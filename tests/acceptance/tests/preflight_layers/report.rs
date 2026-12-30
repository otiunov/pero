//! The report of a file: the cases 90 to 96 (R1 to R5).
//!
//! `B1` is the bytes of `BASE`. `B2` is the bytes of `BASE` with `run: nope`. `B3` is the
//! bytes of `format: 1`, `name: w` and `steps: []`.

use pero_contracts::ContentHash;
use pero_contracts::api::{CheckLayer, MAX_MESSAGE_CHARS};

use crate::order::long_workdir_text;
use crate::support::{BASE, Scene, assert_no_finding, nopath, read_error, texts, y};

const B3: &[u8] = b"format: 1\nname: w\nsteps: []\n";

#[test]
fn case_90_a_file_that_passes_both_layers() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    let answer = scene.check_file(BASE.as_bytes());
    assert_eq!(
        answer.hash,
        ContentHash::of(BASE.as_bytes()),
        "case 90: the hash"
    );
    assert_eq!(answer.workflow, Some(y(BASE)), "case 90: the workflow");
    assert_eq!(
        answer.report.layers,
        [CheckLayer::File, CheckLayer::Environment],
        "case 90: the layers"
    );
    assert_no_finding("case 90", &answer.report.findings);
    scene.assert_commands("case 90", &answer.report.commands, &[("a", "<t>/own")]);
    assert!(answer.report.passed(), "case 90: passed()");
    assert_eq!(answer.report.refusal(), None, "case 90: refusal()");
}

#[test]
fn case_91_a_file_that_fails_layer_2() {
    let scene = Scene::new();
    let b2 = BASE.replace("run: tool\n", "run: nope\n");

    let answer = scene.check_file(b2.as_bytes());
    let Some(workflow) = &answer.workflow else {
        panic!(
            "case 91: the answer has no workflow: {:?}",
            answer.report.findings
        );
    };
    assert_eq!(
        answer.report.layers,
        [CheckLayer::File, CheckLayer::Environment],
        "case 91: the layers"
    );
    scene.assert_findings("case 91", &answer.report.findings, &[&nopath("nope")]);
    assert_eq!(
        answer.report.findings[0].layer,
        CheckLayer::Environment,
        "case 91: the layer of the finding"
    );
    assert_eq!(answer.report.commands.len(), 1, "case 91: the commands");
    match answer.report.refusal() {
        Some(refusal) => assert_eq!(
            refusal.message,
            "the workflow file fails the preflight check, finding 1 of 1: a: run starts with \
             the program \"nope\", which is in no folder of the PATH that the configuration \
             gives to steps",
            "case 91: the message of refusal()"
        ),
        None => panic!("case 91: refusal() is None for a report with a finding"),
    }

    let check = scene.check(workflow);
    assert_eq!(
        answer.report.findings, check.findings,
        "case 91: the findings are those of check_environment"
    );
    assert_eq!(
        answer.report.commands, check.commands,
        "case 91: the commands are those of check_environment"
    );
}

#[test]
fn case_92_a_file_that_fails_layer_1_is_not_held_against_the_environment() {
    let mut scene = Scene::new();

    let first = scene.check_file(B3);

    scene.env.apps_roots = vec![scene.at("gone1")];
    scene.env.path = scene.at("gone2");
    scene.env.secrets = Err(read_error());
    let second = scene.check_file(B3);

    assert_eq!(first, second, "case 92: the two answers");
    assert_eq!(first.hash, ContentHash::of(B3), "case 92: the hash");
    assert_eq!(first.workflow, None, "case 92: the workflow");
    assert_eq!(
        first.report.layers,
        [CheckLayer::File],
        "case 92: the layers"
    );
    assert_eq!(
        first.report.findings,
        pero_workflow::check_bytes(B3).findings(),
        "case 92: the findings are those of layer 1"
    );
    assert_eq!(
        texts(&first.report.findings),
        ["the workflow has no steps"],
        "case 92: the findings"
    );
    assert_eq!(
        first.report.findings[0].layer,
        CheckLayer::File,
        "case 92: the layer of the finding"
    );
    assert!(first.report.commands.is_empty(), "case 92: the commands");
}

#[test]
fn case_93_bytes_that_do_not_read() {
    let scene = Scene::new();

    for bytes in [&[0xFF_u8][..], &[][..]] {
        let what = format!("case 93, the bytes {bytes:?}");
        let answer = scene.check_file(bytes);
        assert_eq!(answer.workflow, None, "{what}: the workflow");
        assert_eq!(
            answer.report.layers,
            [CheckLayer::File],
            "{what}: the layers"
        );
        assert!(answer.report.commands.is_empty(), "{what}: the commands");
        assert_eq!(
            answer.report.findings,
            pero_workflow::check_bytes(bytes).findings(),
            "{what}: the findings are those of layer 1"
        );
    }
}

#[test]
fn case_94_layer_2_runs_only_when_layer_1_found_nothing() {
    let scene = Scene::new();
    let text = BASE
        .replace("    timeout: 1m\n", "")
        .replace("run: tool\n", "run: nope\n");
    assert!(!text.contains("timeout"), "case 94: the text of the case");

    let answer = scene.check_file(text.as_bytes());
    assert_eq!(
        answer.report.layers,
        [CheckLayer::File],
        "case 94: the layers"
    );
    assert!(
        !answer.report.findings.is_empty(),
        "case 94: layer 1 found nothing in a step without a timeout"
    );
    for finding in &answer.report.findings {
        assert_eq!(finding.layer, CheckLayer::File, "case 94: {finding:?}");
        assert!(
            !finding.message.contains("nope"),
            "case 94: a finding names the program nope: {finding:?}"
        );
    }
}

#[test]
fn case_95_the_report_never_has_the_probe_layer() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    let text = format!("{BASE}    probe: tool --check\n");
    let answer = scene.check_file(text.as_bytes());
    assert_eq!(
        answer.report.layers,
        [CheckLayer::File, CheckLayer::Environment],
        "case 95: the layers"
    );
    assert!(
        !answer.report.layers.contains(&CheckLayer::Probe),
        "case 95: the layers hold the probe layer"
    );
    assert_no_finding("case 95", &answer.report.findings);
}

#[test]
fn case_96_the_refusal_stays_under_the_bound_of_an_api_message() {
    // The scene of case 86.
    let scene = Scene::new();
    scene.prog("bin/tool");

    let answer = scene.check_file(long_workdir_text().as_bytes());
    let Some(refusal) = answer.report.refusal() else {
        panic!("case 96: refusal() is None for the file of case 86");
    };
    let chars = refusal.message.chars().count();
    assert!(
        chars <= MAX_MESSAGE_CHARS,
        "case 96: the message of refusal() has {chars} characters: {:?}",
        refusal.message
    );
}
