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
