//! Order, the cut and the messages: the cases 81 to 89 and 113 to 116 (F1 to F5, F7, K2,
//! D19, and the rules `B` and `Q` of section 5.1).

use pero_contracts::api::CheckLayer;
use pero_contracts::workflow::Workflow;
use pero_preflight::MAX_FINDINGS;

use crate::commands::lists_scene;
use crate::support::{
    BASE, FullStop, LISTS, M19, NAMES, Scene, every_environment_answer, every_message, line_error,
    nopath_of, one_finding, pool, result_check, secrets, steps_text, texts, w_run, w_with,
    w_workdir, with_hint, y,
};

/// The scene and the workflow of case 81.
fn scene_of_case_81() -> (Scene, Workflow) {
    let scene = Scene::new();
    scene.dir("main/app");
    let workflow = w_with(|step| {
        step.workdir = Some("app".to_owned());
        step.run = "nope".to_owned();
        step.probe = Some("nope2".to_owned());
        step.secrets = secrets(&["X", "Y"]);
        step.pool = Some(pool("p"));
        step.check = result_check("", "gone.json");
    });
    (scene, workflow)
}

#[test]
fn case_81_the_order_of_the_findings_of_one_command() {
    let (scene, workflow) = scene_of_case_81();

    let answer = scene.check(&workflow);
    scene.assert_findings(
        "case 81",
        &answer.findings,
        &[
            "a: the secret X is not defined in the space archive",
            "a: the secret Y is not defined in the space archive",
            "a: the space archive has no pool p",
            &nopath_of("a", "run", "\"nope\""),
            &nopath_of("a", "probe", "\"nope2\""),
            "a: check.file is empty: it names a file, relative to the output folder of the step",
            "a: check.schema \"gone.json\" names no file: nothing is at <t>/main/app/gone.json",
        ],
    );
}

/// The two findings that a step of `STEPS(n)` gives against `ENV`.
fn pool_finding(step: &str) -> String {
    format!("{step}: the space archive has no pool p")
}

fn run_finding(step: &str) -> String {
    nopath_of(step, "run", "\"nope\"")
}

/// The findings of the steps `s0` to `s{n-1}` of `STEPS`, two each.
fn step_findings(n: usize) -> Vec<String> {
    let mut expected = Vec::new();
    for i in 0..n {
        expected.push(pool_finding(&format!("s{i}")));
        expected.push(run_finding(&format!("s{i}")));
    }
    expected
}

#[test]
fn case_82_one_hundred_findings_are_not_cut() {
    let scene = Scene::new();

    let answer = scene.check(&y(&steps_text(50)));
    assert_eq!(answer.findings.len(), 100, "case 82: the findings");
    assert_eq!(texts(&answer.findings), step_findings(50), "case 82");
    assert!(
        answer.findings.iter().all(|finding| finding.message != M19),
        "case 82: a finding has the message M19"
    );
}

#[test]
fn case_83_one_finding_more_is_cut_and_says_so_first() {
    let scene = Scene::new();

    let answer = scene.check(&y(&steps_text(51)));
    assert_eq!(answer.findings.len(), 101, "case 83: the findings");
    assert_eq!(answer.findings[0].step, None, "case 83: the first finding");
    assert_eq!(
        answer.findings[0].message, M19,
        "case 83: the first finding"
    );
    assert_eq!(
        answer.findings[0].layer,
        CheckLayer::Environment,
        "case 83: the first finding"
    );
    assert_eq!(
        texts(&answer.findings[1..]),
        step_findings(50),
        "case 83: the findings of s0 to s49"
    );
    assert_eq!(
        answer.findings[100].to_string(),
        run_finding("s49"),
        "case 83: the last finding"
    );
    assert_eq!(answer.commands.len(), 51, "case 83: the commands");
}

#[test]
fn case_84_the_general_findings_stand_before_the_cut() {
    let scene = Scene::new();

    let text = steps_text(60).replace("name: w\n", "name: w\nvars: [A, B, C]\n");
    let answer = scene.check(&y(&text));

    let mut expected = vec![
        "the space archive has no variable A".to_owned(),
        "the space archive has no variable B".to_owned(),
        "the space archive has no variable C".to_owned(),
        M19.to_owned(),
    ];
    // The first 97 findings of the steps: those of s0 to s47, and the first of s48.
    expected.extend(step_findings(48));
    expected.push(pool_finding("s48"));
    assert_eq!(expected.len(), 101);

    assert_eq!(answer.findings.len(), 101, "case 84: the findings");
    assert_eq!(texts(&answer.findings), expected, "case 84");
    assert_eq!(answer.findings[3].step, None, "case 84: M19 has no step");
    assert_eq!(
        answer.findings[4].to_string(),
        pool_finding("s0"),
        "case 84: the first finding of the steps"
    );
    assert_eq!(
        answer.findings[100].to_string(),
        pool_finding("s48"),
        "case 84: the last finding"
    );
    assert_eq!(answer.commands.len(), 60, "case 84: the commands");
}

#[test]
fn case_85_more_general_findings_than_the_bound() {
    let scene = Scene::new();

    let vars: Vec<String> = (0..120).map(|i| format!("V{i}")).collect();
    let text = BASE.replace("run: tool\n", "run: nope\n").replace(
        "name: w\n",
        &format!("name: w\nvars: [{}]\n", vars.join(", ")),
    );
    let answer = scene.check(&y(&text));

    let mut expected: Vec<String> = (0..100)
        .map(|i| format!("the space archive has no variable V{i}"))
        .collect();
    expected.push(M19.to_owned());
    assert_eq!(answer.findings.len(), 101, "case 85: the findings");
    assert_eq!(texts(&answer.findings), expected, "case 85");
    assert!(
        answer.findings.iter().all(|finding| finding.step.is_none()),
        "case 85: a finding has a step"
    );
}

/// The text of case 86: `BASE` with the id of 64 letters `s` in the place of `a` and the
/// line `workdir:` with 200 letters `d`, a `/` and 200 letters `e`. The folder is not made.
pub fn long_workdir_text() -> String {
    format!(
        "{}    workdir: {}/{}\n",
        BASE.replace("id: a\n", &format!("id: {}\n", "s".repeat(64))),
        "d".repeat(200),
        "e".repeat(200)
    )
}

#[test]
fn case_86_a_message_is_cut_to_303_characters() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    // The file system of the temporary folder must take a name of 200 characters in a
    // question, as APFS, ext4, tmpfs and overlayfs do.
    let answer = scene.check(&y(&long_workdir_text()));
    let finding = one_finding("case 86", &answer.findings);
    assert_eq!(
        finding.message.chars().count(),
        303,
        "case 86: the message {:?}",
        finding.message
    );
    assert!(
        finding.message.starts_with("the working directory \"ddd"),
        "case 86: the start of the message {:?}",
        finding.message
    );
    assert!(
        finding.message.ends_with("..."),
        "case 86: the end of the message {:?}",
        finding.message
    );
    assert_eq!(
        finding.to_string().chars().count(),
        369,
        "case 86: the Display text {:?}",
        finding.to_string()
    );
}

#[test]
fn case_87_no_control_character_reaches_a_message() {
    let mut scene = Scene::new();
    scene.prog("bin/tool");
    scene.dir("src\nx");
    scene.env.source_root = Some(scene.at("src\nx"));

    let workflow = y("\
format: 1
name: w
steps:
  - id: a
    timeout: 1m
    workdir: ./
    run: ./gone
  - id: b
    timeout: 1m
    workdir: ./gone
    run: tool
");
    let answer = scene.check(&workflow);
    scene.assert_findings(
        "case 87",
        &answer.findings,
        &[
            "a: run starts with the program \"./gone\", and nothing is at <t>/src\u{fffd}x/gone",
            "b: the working directory \"./gone\" is not found: nothing is at <t>/src\u{fffd}x/gone",
        ],
    );
    // The folder of a command is a path as it is, with the line feed.
    scene.assert_commands(
        "case 87",
        &answer.commands,
        &[("a", "<t>/src\nx"), ("b", "-")],
    );
}

#[test]
fn case_88_every_answer_keeps_the_rules_of_a_message() {
    // The helper of "Every answer" runs in every test of this target, through `Scene::check`,
    // `support::check` and `Scene::check_file`. This test holds it against answers that
    // have a finding of every kind of text: names, a chain of 134, a chain of 132, the rows
    // of a program and of a result check, a cut message and a cut list.
    let mut scene = Scene::new();
    scene.dir("main/app");
    scene.file("main/app/plain.sh");
    scene.file("main/app/schema.json");
    scene.env.secrets = Err(line_error());

    let workflows = [
        y(NAMES),
        w_with(|step| {
            step.workdir = Some("app".to_owned());
            step.run = "./plain.sh".to_owned();
            step.probe = Some("./plain.sh/x".to_owned());
            step.check = result_check("/abs", "schema.json/x");
        }),
        w_with(|step| {
            step.workdir = Some("app".to_owned());
            step.run = "./gone".to_owned();
            step.probe = Some("./".to_owned());
            step.check = result_check("a\nb", "..");
        }),
        w_with(|step| {
            step.workdir = Some("app".to_owned());
            step.run = "plain.sh".to_owned();
            step.probe = Some("nope".to_owned());
            step.check = result_check("", "app");
        }),
        w_with(|step| {
            step.workdir = Some("app".to_owned());
            step.check = result_check("r.json", "gone\u{202e}.json");
        }),
        y(&long_workdir_text()),
        y(&steps_text(51)),
    ];
    for workflow in &workflows {
        let answer = scene.check(workflow);
        assert!(
            !answer.findings.is_empty(),
            "case 88: a scene of the case gives no finding: {workflow:?}"
        );
        every_environment_answer(&answer, FullStop::Refused);
        for finding in &answer.findings {
            assert_eq!(
                finding.layer,
                CheckLayer::Environment,
                "case 88: {finding:?}"
            );
        }
    }

    // And for the answers of `check_file`, whose findings can be those of layer 1.
    for bytes in [
        steps_text(51).into_bytes(),
        b"format: 1\nname: w\nsteps: []\n".to_vec(),
        vec![0xFF],
        Vec::new(),
    ] {
        let answer = scene.check_file(&bytes);
        assert!(
            !answer.report.findings.is_empty(),
            "case 88: a file of the case gives no finding"
        );
        every_message(&answer.report.findings, FullStop::Refused);
    }
}

#[test]
fn case_89_the_same_check_gives_the_same_answer() {
    let scene = lists_scene();
    let workflow = y(LISTS);
    assert_eq!(
        scene.check(&workflow),
        scene.check(&workflow),
        "case 89: the scene of case 8"
    );

    let scene = Scene::new();
    scene.prog("bin/tool");
    let workflow = y(NAMES);
    assert_eq!(
        scene.check(&workflow),
        scene.check(&workflow),
        "case 89: the scene of case 14"
    );

    let (scene, workflow) = scene_of_case_81();
    assert_eq!(
        scene.check(&workflow),
        scene.check(&workflow),
        "case 89: the scene of case 81"
    );
}

#[test]
fn case_113_a_message_that_ends_with_a_value_ends_as_the_value_ends() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    // The last check of "Every answer" is left out for these two answers.
    let answer = scene.check_ending_with_a_value(&w_workdir("v1."));
    scene.assert_findings(
        "case 113, the working directory",
        &answer.findings,
        &["a: the working directory \"v1.\" is not found: nothing is at <t>/own/v1., <t>/main/v1."],
    );

    let answer = scene.check_ending_with_a_value(&w_run("./run."));
    scene.assert_findings(
        "case 113, the program",
        &answer.findings,
        &["a: run starts with the program \"./run.\", and nothing is at <t>/own/run."],
    );
}

#[test]
fn case_114_the_cut_removes_the_end_of_a_path_and_never_the_reason() {
    let scene = Scene::new();
    let ws = "w".repeat(200);
    let vs = "v".repeat(200);
    let word = "w".repeat(100);
    // The file system of the temporary folder must take a name of 200 characters.
    scene.file(&format!("own/{ws}/{vs}"));
    scene.prog("bin/tool");
    let q1 = format!("\"./{}\"...", "w".repeat(62));
    let q2 = format!("\"{}\"...", "w".repeat(64));

    // (1) A file without an execute permission.
    let answer = scene.check(&w_run(&format!("./{ws}/{vs}")));
    let finding = one_finding("case 114 (1)", &answer.findings);
    assert_eq!(
        finding.message.chars().count(),
        303,
        "case 114 (1): the message {:?}",
        finding.message
    );
    let start = scene.fill(&format!(
        "run starts with the program {q1}, which has no execute permission: <t>/own/www"
    ));
    assert!(
        finding.message.starts_with(&start),
        "case 114 (1): the message {:?} does not start with {start:?}",
        finding.message
    );
    assert!(
        finding.message.ends_with("..."),
        "case 114 (1): the end of the message {:?}",
        finding.message
    );

    // (2) A folder.
    let answer = scene.check(&w_run(&format!("./{ws}")));
    let text = one_finding("case 114 (2)", &answer.findings).to_string();
    let start = scene.fill(&format!(
        "a: run starts with the program {q1}, which is not a regular file: <t>/own/www"
    ));
    assert!(
        text.starts_with(&start),
        "case 114 (2): the text {text:?} does not start with {start:?}"
    );

    // (3) A path below a regular file.
    let answer = scene.check(&w_run(&format!("./{ws}/{vs}/x")));
    let text = one_finding("case 114 (3)", &answer.findings).to_string();
    let start = format!("a: run starts with the program {q1}, which the daemon cannot look at: ");
    assert!(
        text.starts_with(&start),
        "case 114 (3): the text {text:?} does not start with {start:?}"
    );

    // (4) A bare word that is in no folder.
    let in_no_folder = nopath_of("a", "run", &q2);
    let answer = scene.check(&w_run(&word));
    let text = one_finding("case 114 (4)", &answer.findings).to_string();
    assert_eq!(text, in_no_folder, "case 114 (4)");

    // (5) The same word after `prog(own/WORD)`: the hint is whole.
    scene.prog(&format!("own/{word}"));
    let answer = scene.check(&w_run(&word));
    let text = one_finding("case 114 (5)", &answer.findings).to_string();
    assert_eq!(text, with_hint(&in_no_folder), "case 114 (5)");

    // (6) A schema that is a folder.
    let answer = scene.check(&w_with(|step| step.check = result_check("r.json", &ws)));
    let text = one_finding("case 114 (6)", &answer.findings).to_string();
    let start = scene.fill(&format!(
        "a: check.schema {q2} names something that is not a regular file: <t>/own/www"
    ));
    assert!(
        text.starts_with(&start),
        "case 114 (6): the text {text:?} does not start with {start:?}"
    );

    // (7) A schema below a regular file.
    let answer = scene.check(&w_with(|step| {
        step.check = result_check("r.json", &format!("{ws}/{vs}/x"));
    }));
    let text = one_finding("case 114 (7)", &answer.findings).to_string();
    let start = format!("a: check.schema {q2} names a path that the daemon cannot look at: ");
    assert!(
        text.starts_with(&start),
        "case 114 (7): the text {text:?} does not start with {start:?}"
    );
}

#[test]
fn case_115_a_format_character_that_reorders_text_is_replaced_in_a_path() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    // S1 does not refuse the character, because it is no control character; `Q` writes it as
    // an escape and `B` replaces it in the path.
    let answer = scene.check(&w_with(|step| {
        step.check = result_check("r.json", "a\u{202e}b");
    }));
    scene.assert_findings(
        "case 115, RLO",
        &answer.findings,
        &["a: check.schema \"a\\u{202e}b\" names no file: nothing is at <t>/own/a\u{fffd}b"],
    );

    let answer = scene.check(&w_with(|step| {
        step.check = result_check("r.json", "a\u{2066}b\u{2069}c");
    }));
    scene.assert_findings(
        "case 115, LRI and PDI",
        &answer.findings,
        &["a: check.schema \"a\\u{2066}b\\u{2069}c\" names no file: nothing is at <t>/own/a\u{fffd}b\u{fffd}c"],
    );
}

#[test]
fn case_116_a_cut_answer_keeps_every_command() {
    let scene = Scene::new();
    scene.prog("bin/tool");

    let mut text = String::from("format: 1\nname: w\nsteps:\n");
    for i in 0..=100 {
        text.push_str(&format!(
            "  - id: s{i}\n    timeout: 1m\n    workdir: gone\n    run: tool\n"
        ));
    }
    let answer = scene.check(&y(&text));

    let mut expected = vec![M19.to_owned()];
    for i in 0..MAX_FINDINGS {
        expected.push(scene.fill(&format!(
            "s{i}: the working directory \"gone\" is not found: nothing is at <t>/own/gone, <t>/main/gone"
        )));
    }
    assert_eq!(answer.findings.len(), 101, "case 116: the findings");
    assert_eq!(texts(&answer.findings), expected, "case 116");
    assert_eq!(answer.findings[0].step, None, "case 116: M19 has no step");

    assert_eq!(answer.commands.len(), 101, "case 116: the commands");
    for (i, command) in answer.commands.iter().enumerate() {
        assert_eq!(
            command.step.to_string(),
            format!("s{i}"),
            "case 116: the key of the command {i}"
        );
        assert_eq!(
            command.workdir, None,
            "case 116: the folder of the command {i}"
        );
    }
    assert!(
        answer.findings.iter().all(|finding| finding
            .step
            .as_ref()
            .is_none_or(|step| step.to_string() != "s100")),
        "case 116: a finding has the key s100"
    );
}
