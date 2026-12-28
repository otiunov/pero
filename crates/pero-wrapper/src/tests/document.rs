//! The document between the two ends: cases 49 to 52.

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
