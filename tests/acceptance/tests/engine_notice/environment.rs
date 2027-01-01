//! The environment of a command of a notice: the cases 5 to 7 (specification, 5.5).
//!
//! The name of the variable that carries the text and the shape of the expected map come
//! from `told` (A2, A3): no test here writes either.

use std::collections::BTreeMap;

use pero_contracts::WorkflowName;
use pero_engine::{NOTICE_TEXT_MAX, Notice, StepLaunch, base_environment, notice_environment};

use crate::kit::{
    Bench, HOOK_VALUE, K0, K1, S_TWO, START_K0, START_K1, call, commands_of, env, key, report, with,
};
use crate::support::{demo, exited, w};
use crate::told::{MESSAGE_VAR, TEXT, assert_nothing_of_a_run, notice_env};

/// The action of case 5: the call with this notice on `S_TWO`; `K0` ends with code 0 at
/// T0 + 5 s and `K1` with code 0 at T0 + 6 s; the answer is `Ok` with both commands. Returns
/// the bench and the two launches.
async fn both_launches(notice: Notice) -> (Bench, StepLaunch, StepLaunch) {
    let bench = Bench::with_space_file(S_TWO);
    bench.fx.folder("apps/jobs");
    bench.fx.provider.set(&[("HOOK_TOKEN", HOOK_VALUE)]);
    let engine = bench.engine();

    let task = call(&engine, notice);
    bench.fx.seen(START_K0).await;
    bench.ends(K0, 5, exited(0));
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    commands_of(&report, &[key(0), key(1)]);
    let (first, second) = (bench.launch(K0), bench.launch(K1));
    (bench, first, second)
}

/// The value of the variable that carries the text, in this environment.
fn message(env: &BTreeMap<String, String>) -> &str {
    match env.get(MESSAGE_VAR) {
        Some(value) => value,
        None => panic!("the environment has no {MESSAGE_VAR}: {:?}", env.keys()),
    }
}

#[tokio::test(flavor = "local")]
async fn case_05_form_1_four_variables_more_than_the_base_none_of_a_run() {
    let (bench, first, second) = both_launches(Notice::new(demo(), TEXT, 7)).await;

    // `PERO_WORKFLOW` is there with the empty text: the notice names no workflow.
    let expected = with(env("", TEXT), &[("PERO_VAR_TEAM", "data")]);
    assert_eq!(expected.len(), 6);
    assert_eq!(first.env, expected, "the environment of K0");
    assert_nothing_of_a_run(&first.env);
    let data_root = format!("{}/data", bench.fx.root);
    for (name, value) in &first.env {
        assert!(
            !value.contains(&data_root),
            "the variable {name} holds a path of the data root: {value}"
        );
    }
    assert_eq!(
        second.env,
        with(expected, &[("HOOK_TOKEN", HOOK_VALUE)]),
        "the environment of K1"
    );
    // The text of the notice is in no mask.
    assert_eq!(first.mask, Vec::<String>::new());
}

#[tokio::test(flavor = "local")]
async fn case_05_form_2_the_last_workflow_wins_and_no_workflow_is_asked_for() {
    let other = WorkflowName::new("other").expect("a workflow name");
    let notice = Notice::new(demo(), TEXT, 7).workflow(other).workflow(w());

    // Nothing is accepted in the fixture, and the call answers `Ok` all the same.
    let (_bench, first, second) = both_launches(notice).await;

    for launch in [&first, &second] {
        assert_eq!(
            launch.env.get("PERO_WORKFLOW").map(String::as_str),
            Some("w"),
            "PERO_WORKFLOW of {}",
            launch.step
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_05_form_3_a_line_feed_in_the_text_is_replaced() {
    let notice = Notice::new(demo(), "line one\nline two", 7);

    let (_bench, first, second) = both_launches(notice).await;

    for launch in [&first, &second] {
        assert_eq!(
            message(&launch.env),
            "line one\u{FFFD}line two",
            "the message of {}",
            launch.step
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_05_form_4_a_long_text_is_cut_and_is_no_error_of_the_call() {
    let notice = Notice::new(demo(), "a".repeat(5000), 7);

    let (_bench, first, second) = both_launches(notice).await;

    let expected = format!("{}...", "a".repeat(4093));
    for launch in [&first, &second] {
        assert_eq!(
            message(&launch.env),
            expected,
            "the message of {}",
            launch.step
        );
    }
}

#[test]
fn case_06_notice_environment_is_the_base_and_four_variables() {
    let vars: BTreeMap<String, String> = [("REGION", "eu"), ("TEAM", "data")]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();

    let found = notice_environment("/opt/bin:/bin", &vars, &demo(), Some(&w()), "rejected");

    let expected = with(
        notice_env("/opt/bin:/bin", "w", "rejected"),
        &[("PERO_VAR_REGION", "eu"), ("PERO_VAR_TEAM", "data")],
    );
    assert_eq!(expected.len(), 7);
    assert_eq!(found, expected);
    // It is the base with four entries more.
    let base = base_environment("/opt/bin:/bin", &vars);
    for (name, value) in &base {
        assert_eq!(
            found.get(name),
            Some(value),
            "the variable {name} of the base"
        );
    }
    assert_eq!(found.len(), base.len() + 4);

    // Without a workflow, `PERO_WORKFLOW` is a key with the empty text.
    let unnamed = notice_environment("/opt/bin:/bin", &vars, &demo(), None, "rejected");
    assert_eq!(
        unnamed.get("PERO_WORKFLOW").map(String::as_str),
        Some(""),
        "{unnamed:?}"
    );

    // With no variable of the space the answer has five keys.
    let bare = notice_environment("/opt/bin:/bin", &BTreeMap::new(), &demo(), Some(&w()), "x");
    assert_eq!(bare.len(), 5, "{bare:?}");
}

/// One row of the table of case 7: `notice_environment` with this text gives this message,
/// and the message has at most `NOTICE_TEXT_MAX` bytes.
fn assert_message(text: &str, expected: &str) {
    let found = notice_environment("/usr/bin:/bin", &BTreeMap::new(), &demo(), None, text);
    let value = message(&found);
    assert!(
        value.len() <= NOTICE_TEXT_MAX,
        "the message has {} bytes",
        value.len()
    );
    assert!(
        value == expected,
        "the message is not the one of the row: {} bytes, it begins {:?} and ends {:?}; the row expects {} bytes",
        value.len(),
        value.chars().take(12).collect::<String>(),
        value
            .chars()
            .rev()
            .take(12)
            .collect::<Vec<char>>()
            .into_iter()
            .rev()
            .collect::<String>(),
        expected.len()
    );
}

#[test]
fn case_07_row_1_the_empty_text() {
    assert_message("", "");
}

#[test]
fn case_07_row_2_control_characters_of_ascii() {
    assert_message("a\nb\tc\u{0}d\r", "a\u{FFFD}b\u{FFFD}c\u{FFFD}d\u{FFFD}");
}

#[test]
fn case_07_row_3_control_characters_beyond_the_first_32() {
    assert_message("x\u{85}y\u{7F}z", "x\u{FFFD}y\u{FFFD}z");
}

#[test]
fn case_07_row_4_the_largest_text_that_is_not_cut() {
    let text = "a".repeat(4096);
    assert_message(&text, &text);
}

#[test]
fn case_07_row_5_one_byte_more_is_cut() {
    assert_message(&"a".repeat(4097), &format!("{}...", "a".repeat(4093)));
}

#[test]
fn case_07_row_6_two_byte_characters_that_fit() {
    let text = "é".repeat(2048);
    assert_eq!(text.len(), 4096);
    assert_message(&text, &text);
}

#[test]
fn case_07_row_7_the_cut_ends_between_two_characters() {
    let text = "é".repeat(2049);
    assert_eq!(text.len(), 4098);
    let expected = format!("{}...", "é".repeat(2046));
    assert_eq!(expected.len(), 4095);
    assert_message(&text, &expected);
}

#[test]
fn case_07_row_8_a_character_across_the_cut_is_left_out() {
    let text = format!("{}é{}", "a".repeat(4092), "a".repeat(3));
    assert_eq!(text.len(), 4097);
    let expected = format!("{}...", "a".repeat(4092));
    assert_eq!(expected.len(), 4095);
    assert_message(&text, &expected);
}

#[test]
fn case_07_row_9_the_length_is_measured_after_the_replacement() {
    let text = format!("{}\n", "a".repeat(4095));
    assert_eq!(text.len(), 4096);
    assert_message(&text, &format!("{}...", "a".repeat(4093)));
}
