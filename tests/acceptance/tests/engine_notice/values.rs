//! The values of the interface: case 24 (specification, 4.2, 4.3, XE6).

use std::error::Error;
use std::fmt::Debug;

use pero_contracts::state::{Attempt, FailureReason};
use pero_engine::{
    NOTICE_ID_TRIES, NOTICE_TEXT_MAX, Notice, NoticeCommand, NoticeCommandError, NoticeError,
    NoticeReport,
};
use pero_state::CommandError;

use crate::kit::{id, key, note, opened};
use crate::support::{at, demo, space, w};
use crate::told::TEXT;

/// Compiles only for a type that is `Clone` and `Debug`.
fn clone_and_debug<T: Clone + Debug>(value: &T) -> (T, String) {
    (value.clone(), format!("{value:?}"))
}

#[test]
fn case_24_the_constants() {
    assert_eq!(NOTICE_ID_TRIES, 16);
    assert_eq!(NOTICE_TEXT_MAX, 4096);
}

#[test]
fn case_24_a_command_of_a_report() {
    let exited_3 = Attempt {
        ended_at: Some(at(5)),
        exit_code: Some(3),
        ..opened(0)
    };
    let command = NoticeCommand::new(key(1), exited_3.clone());
    assert_eq!(command.key, key(1));
    assert_eq!(command.attempt, exited_3);
    // Without a reason the command succeeded, whatever its exit code says.
    assert!(command.succeeded());

    let lost = Attempt {
        ended_at: Some(at(5)),
        reason: Some(FailureReason::Lost),
        ..opened(0)
    };
    assert!(!NoticeCommand::new(key(0), lost).succeeded());
    assert!(NoticeCommand::new(key(0), opened(0)).succeeded());
}

#[test]
fn case_24_a_report() {
    let commands = vec![
        NoticeCommand::new(key(1), opened(1)),
        NoticeCommand::new(key(0), opened(0)),
    ];

    let report = NoticeReport::new(commands.clone());

    assert_eq!(report.commands, commands);
}

#[test]
fn case_24_a_notice() {
    let plain = Notice::new(demo(), TEXT, 7);

    // Two notices that are built alike are equal.
    assert_eq!(plain, Notice::new(demo(), TEXT, 7));
    assert_eq!(note(), note());
    assert_eq!(
        plain.clone().workflow(w()).source_root("/src"),
        plain.clone().workflow(w()).source_root("/src")
    );
    // A notice differs from one with another space, another text, another entropy, a
    // workflow, or a source root.
    assert_ne!(plain, Notice::new(space("other"), TEXT, 7));
    assert_ne!(plain, Notice::new(demo(), "another text", 7));
    assert_ne!(plain, Notice::new(demo(), TEXT, 8));
    assert_ne!(plain, plain.clone().workflow(w()));
    assert_ne!(plain, plain.clone().source_root("/src"));
    // A notice is `Clone` and `Debug`.
    let (copy, debug) = clone_and_debug(&plain);
    assert_eq!(copy, plain);
    assert!(!debug.is_empty());
}

#[test]
fn case_24_the_texts_of_the_errors() {
    assert_eq!(
        NoticeError::UnknownSpace { space: demo() }.to_string(),
        "the space demo is not known"
    );
    assert_eq!(
        NoticeError::Gone { space: demo() }.to_string(),
        "the task of the notification of the space demo ended without an answer"
    );
    assert_eq!(
        NoticeCommandError::IdsTaken { tried: 16 }.to_string(),
        "no free command id after 16 tries"
    );
    let foreign = NoticeCommandError::ForeignResult {
        step: key(1),
        attempt: 2,
    };
    assert_eq!(
        foreign.to_string(),
        "the result is of the command notify_failed.1, attempt 2"
    );
    let place = NoticeCommandError::Place(Box::new(CommandError::NotOwned { command: id(0, 0) }));
    assert_eq!(place.to_string(), "cannot make the place of the command");
    assert!(place.source().is_some(), "Place has no source");
}
