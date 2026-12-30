//! The document between the two ends: cases 49 to 52, and cases 80 to 82 of
//! 121-wrapper-logs.

use crate::command::run_with;
use crate::document::Document;
use crate::signals::{Install, ListenFor, Listener};
use crate::{StepStart, WrapperError};

use super::support::{Folders, Recorder, document, manual_clock, names, secs};

fn written(step: &StepStart) -> serde_json::Value {
    serde_json::from_slice(&document(step)).unwrap()
}

/// Case 49 (4.1, 4.6).
#[test]
fn a_step_without_timeout_and_grace_writes_no_timeout_and_the_default_grace() {
    let folders = Folders::new();
    let value = written(&folders.step("exit 0"));
    assert!(value.get("timeout").is_none(), "{value}");
    assert_eq!(value["grace"], "1m");
}

/// Case 50 (4.1, 4.6).
#[test]
fn the_timeout_and_the_grace_are_written_and_the_last_call_wins() {
    let folders = Folders::new();
    let step = folders.step("exit 0").timeout(secs(600)).grace(secs(0));
    let value = written(&step);
    assert_eq!(value["timeout"], "10m");
    assert_eq!(value["grace"], "0s");
    let read: Document = serde_json::from_slice(&document(&step)).unwrap();
    assert_eq!(read, step.document);
    assert_eq!(read.timeout, Some(secs(600)));
    assert_eq!(read.grace, secs(0));

    let step = folders
        .step("exit 0")
        .timeout(secs(60))
        .timeout(secs(120))
        .grace(secs(5))
        .grace(secs(7));
    let value = written(&step);
    assert_eq!(value["timeout"], "2m");
    assert_eq!(value["grace"], "7s");
}

/// Case 51 (4.6).
#[test]
fn a_document_of_the_020_form_is_a_step_without_a_timeout_and_with_the_default_grace() {
    let folders = Folders::new();
    let mut value = written(&folders.step("exit 0").timeout(secs(5)));
    let members = value.as_object_mut().unwrap();
    members.remove("timeout").unwrap();
    members.remove("grace").unwrap();
    let read: Document = serde_json::from_value(value).unwrap();
    assert_eq!(read.timeout, None);
    assert_eq!(read.grace, secs(60));
}

/// Case 52 (4.6, 020 W6).
#[tokio::test(flavor = "local")]
async fn a_document_with_an_unknown_member_starts_nothing_and_writes_nothing() {
    let folders = Folders::new();
    // The command would leave a file if it ran.
    let mut value = written(&folders.step("echo ran > ran.txt"));
    value["extra"] = serde_json::json!(1);
    let bytes = serde_json::to_vec(&value).unwrap();

    let recorder = Recorder::new();
    let install: &Install = &|listen_for: ListenFor| -> std::io::Result<Box<dyn Listener>> {
        panic!("the installation was asked for {listen_for:?}")
    };
    let mut input = bytes.as_slice();
    let error = run_with(&manual_clock(), &mut input, recorder.sender(), install)
        .await
        .unwrap_err();
    assert!(matches!(error, WrapperError::Input(_)));
    assert_eq!(error.to_string(), "standard input does not hold a step");

    assert!(recorder.records().is_empty());
    assert!(names(&folders.work).is_empty());
    assert!(names(&folders.out).is_empty());
}

/// Case 80 of 121-wrapper-logs (B2, 4.6).
#[test]
fn the_log_file_and_the_mask_are_written_only_when_they_are_given() {
    let folders = Folders::new();
    let value = written(&folders.step("exit 0"));
    assert!(value.get("log_file").is_none(), "{value}");
    assert!(value.get("mask").is_none(), "{value}");

    let value = written(
        &folders
            .step("exit 0")
            .log_file("/x/attempt-1.log")
            .mask(["one-not-real", "two-not-real"]),
    );
    assert_eq!(value["log_file"], "/x/attempt-1.log");
    assert_eq!(
        value["mask"],
        serde_json::json!(["one-not-real", "two-not-real"])
    );

    let value = written(
        &folders
            .step("exit 0")
            .log_file("/x/attempt-1.log")
            .mask(Vec::<String>::new()),
    );
    assert_eq!(value["log_file"], "/x/attempt-1.log");
    assert!(value.get("mask").is_none(), "{value}");
}

/// Case 81 of 121-wrapper-logs (B4, 4.6).
#[test]
fn a_document_of_the_120_form_and_one_with_a_log_alone_are_steps() {
    let folders = Folders::new();
    let read: Document = serde_json::from_value(written(&folders.step("exit 0"))).unwrap();
    assert_eq!(read.log_file, None);
    assert!(read.mask.is_empty());

    let read: Document =
        serde_json::from_value(written(&folders.step("exit 0").log_file("/x/a.log"))).unwrap();
    assert_eq!(read.log_file.as_deref(), Some("/x/a.log"));
    assert!(read.mask.is_empty());

    let mut value = written(&folders.step("exit 0").log_file("/x/a.log"));
    value["log"] = serde_json::json!("/x/b.log");
    assert!(serde_json::from_value::<Document>(value).is_err());

    // A list is never `null`.
    let mut value = written(&folders.step("exit 0"));
    value["mask"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<Document>(value).is_err());
}

/// Case 82 of 121-wrapper-logs (B1).
#[test]
fn the_last_call_of_log_file_and_of_mask_wins_and_nothing_else_changes() {
    let folders = Folders::new();
    let env = std::collections::BTreeMap::from([("A".to_owned(), "b".to_owned())]);
    let step = folders
        .step("exit 0")
        .log_file("/a")
        .log_file("/b")
        .mask(["x"])
        .mask(["y", "z"])
        .env(env.clone())
        .timeout(secs(5))
        .grace(secs(7));
    let read: Document = serde_json::from_slice(&document(&step)).unwrap();
    assert_eq!(read, step.document);
    assert_eq!(read.log_file.as_deref(), Some("/b"));
    assert_eq!(read.mask, ["y", "z"]);
    assert_eq!(read.env, env);
    assert_eq!(read.timeout, Some(secs(5)));
    assert_eq!(read.grace, secs(7));
    assert_eq!(read.command, "exit 0");

    // The other order gives the same step.
    let other = folders
        .step("exit 0")
        .grace(secs(7))
        .timeout(secs(5))
        .env(env)
        .mask(["y", "z"])
        .log_file("/b");
    assert_eq!(other.document, step.document);
}

/// I2, Y8: `Debug` of a step and of its document shows no value.
#[test]
fn debug_of_a_step_shows_names_and_numbers_and_no_value() {
    let folders = Folders::new();
    let step = folders
        .step("echo command-not-real")
        .env(std::collections::BTreeMap::from([(
            "TOKEN".to_owned(),
            "tok-121-not-real".to_owned(),
        )]))
        .log_file("/x/attempt-1.log")
        .mask(["tok-121-not-real", "other-not-real"]);
    for text in [
        format!("{step:?}"),
        format!("{step:#?}"),
        format!("{:?}", step.document),
    ] {
        assert!(!text.contains("tok-121"), "{text}");
        assert!(!text.contains("other-not-real"), "{text}");
        assert!(!text.contains("command-not-real"), "{text}");
        assert!(text.contains("TOKEN"), "{text}");
        assert!(text.contains("mask_values: 2"), "{text}");
    }
}

/// Case 40 of 123-wrapper-log-cap (CK2, CK3, 4.4): the member of the cap is written only
/// when a cap was given, with the number that was given, and it is the only difference of
/// the document. No step of this test has a timeout.
#[test]
fn the_cap_is_written_only_when_it_is_given_and_changes_nothing_else() {
    let folders = Folders::new();
    let step = || {
        folders
            .step("exit 0")
            .env(std::collections::BTreeMap::from([(
                "A".to_owned(),
                "b".to_owned(),
            )]))
            .grace(secs(7))
            .log_file("/x/attempt-1.log")
            .mask(["one-not-real"])
    };
    // Without a cap: the document of 121.
    let without = written(&step());
    assert!(without.get("log_cap").is_none(), "{without}");
    assert_eq!(
        without.as_object().unwrap().keys().collect::<Vec<_>>(),
        [
            "attempt",
            "command",
            "env",
            "grace",
            "log_file",
            "mask",
            "result_file",
            "run_id",
            "step",
            "workdir"
        ]
    );

    // With a cap: the same document and the one member more.
    let mut expected = without.clone();
    expected["log_cap"] = serde_json::json!(65_536);
    assert_eq!(written(&step().log_cap(65_536)), expected);
    let text = String::from_utf8(document(&step().log_cap(65_536))).unwrap();
    assert!(text.contains("\"log_cap\":65536"), "{text}");

    // The last call wins, at any place among the other calls, and no bound is applied.
    let step = folders
        .step("exit 0")
        .log_cap(0)
        .env(std::collections::BTreeMap::from([(
            "A".to_owned(),
            "b".to_owned(),
        )]))
        .grace(secs(7))
        .log_cap(1)
        .log_file("/x/attempt-1.log")
        .mask(["one-not-real"])
        .log_cap(u64::MAX);
    expected["log_cap"] = serde_json::json!(u64::MAX);
    assert_eq!(written(&step), expected);
    let text = String::from_utf8(document(&step)).unwrap();
    assert!(text.contains("\"log_cap\":18446744073709551615"), "{text}");
    let read: Document = serde_json::from_slice(&document(&step)).unwrap();
    assert_eq!(read, step.document);
    assert_eq!(read.log_cap, Some(u64::MAX));
}

/// Case 41 of 123-wrapper-log-cap (CK5, 4.4): a document without the member and one with
/// a whole number are steps; anything else in the member is no step.
#[test]
fn a_document_of_the_121_form_and_one_with_a_cap_are_steps() {
    let folders = Folders::new();
    let value = written(&folders.step("exit 0").log_file("/x/a.log"));
    let read: Document = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(read.log_cap, None);

    let with = |cap: serde_json::Value| {
        let mut value = value.clone();
        value["log_cap"] = cap;
        serde_json::from_slice::<Document>(&serde_json::to_vec(&value).unwrap())
    };
    assert_eq!(
        with(serde_json::json!(65_536)).unwrap().log_cap,
        Some(65_536)
    );
    assert_eq!(with(serde_json::json!(0)).unwrap().log_cap, Some(0));
    assert_eq!(
        with(serde_json::json!(u64::MAX)).unwrap().log_cap,
        Some(u64::MAX)
    );
    for cap in [
        serde_json::json!("65536"),
        serde_json::json!(-1),
        serde_json::json!(1.5),
        serde_json::json!([65_536]),
    ] {
        assert!(with(cap.clone()).is_err(), "{cap}");
    }
    // `null` reads as an absent cap: the rule of `CLAUDE.md` for an `Option`, as for the
    // members `timeout` and `log_file` of this document. Nothing writes such a document.
    assert_eq!(with(serde_json::Value::Null).unwrap().log_cap, None);
    let above = String::from_utf8(serde_json::to_vec(&value).unwrap())
        .unwrap()
        .replacen('{', "{\"log_cap\":18446744073709551616,", 1);
    assert!(serde_json::from_str::<Document>(&above).is_err());

    let mut unknown = value.clone();
    unknown["log_cap"] = serde_json::json!(65_536);
    unknown["log_limit"] = serde_json::json!(65_536);
    assert!(serde_json::from_value::<Document>(unknown).is_err());
}

/// Case 45 of 123-wrapper-log-cap (CS2, CS3): the step result of a log that was given up
/// differs from the one of a log that was not by the member `log_stop` alone.
#[test]
fn the_result_names_a_log_that_was_given_up_and_nothing_else_changes() {
    use pero_contracts::state::{Exit, LogStopCause, StepResult};

    use crate::command::{Outcome, result};

    let folders = Folders::new();
    let step = folders.step("exit 0").log_file("/x/attempt-1.log");
    let outcome = Outcome {
        started_at: super::support::t0(),
        ended_at: super::support::after(4),
        exit: Exit::Exited { code: 3 },
        stop: None,
    };
    let kept = result(&step.document, &outcome, false);
    let given_up = result(&step.document, &outcome, true);
    assert_eq!(kept.log_stop, None);
    assert_eq!(given_up.log_stop, Some(LogStopCause::WriteFailed));
    assert_eq!(
        StepResult {
            log_stop: None,
            ..given_up
        },
        kept
    );
    assert_eq!(kept.exit, Exit::Exited { code: 3 });
    assert_eq!(kept.started_at, super::support::t0());
    assert_eq!(kept.ended_at, super::support::after(4));
    assert_eq!(kept.stop, None);
    assert_eq!(kept.attempt, 1);
}
