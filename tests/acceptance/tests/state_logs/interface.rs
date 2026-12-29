//! Case 1: the interface (specification, sections 5.1 to 5.3, GA1).

use std::error::Error;
use std::fmt::Debug;

use pero_contracts::FormatVersionError;
use pero_contracts::api::{RunLogRequest, RunLogResponse, RunRef};
use pero_contracts::state::StepKey;
use pero_contracts::step_log::LogPosition;
use pero_state::{
    DamagedLines, FileStore, LOG_SCAN_LIMIT, LogRead, LogStore, ReadLogError, ReadStateError,
    RunStore, StorageError,
};
use tokio::task::JoinError;

use crate::support::{Scene, assert_read, case_2, file_e2, ready, req};

/// A value of section 5.1 that can be printed, cloned and compared.
fn a_value<T: Debug + Clone + PartialEq + Eq>() {}

/// A value that can also be copied and has a default.
fn a_small_value<T: Debug + Clone + Copy + PartialEq + Eq + Default>() {}

/// The error enum of section 5.3.
fn an_error<T: Error + Send + 'static>() {}

/// An implementation of the interface for step logs.
fn a_log_store<S: LogStore>() {}

/// The call through the interface alone.
async fn through_the_interface<S: LogStore>(
    store: &S,
    request: &RunLogRequest,
) -> Result<LogRead, ReadLogError> {
    store.read_log(request).await
}

/// The call through a value that is a run store and a log store.
async fn through_both_interfaces<S: RunStore + LogStore>(
    store: &S,
    request: &RunLogRequest,
) -> Result<LogRead, ReadLogError> {
    let run = RunRef {
        space: request.space.clone(),
        workflow: request.workflow.clone(),
        run_id: request.run_id.clone(),
    };
    // The run store of the same value gives the place of the log that the call reads.
    let _: String = store.attempt_files(&run, &request.step, 1).log_file;
    store.read_log(request).await
}

/// The name of the variant of an error. Every variant is named, with the types of its
/// members, and there is no wildcard: one more or one less does not compile.
fn variant(error: &ReadLogError) -> &'static str {
    match error {
        ReadLogError::NoStepState { path } => {
            let _: &String = path;
            "NoStepState"
        }
        ReadLogError::NoAttempt { run, step, attempt } => {
            let _: (&RunRef, &StepKey, &Option<u32>) = (run, step, attempt);
            "NoAttempt"
        }
        ReadLogError::NoLog { path } => {
            let _: &String = path;
            "NoLog"
        }
        ReadLogError::NotAPosition { path, after } => {
            let _: (&String, &LogPosition) = (path, after);
            "NotAPosition"
        }
        ReadLogError::NotAFile { path } => {
            let _: &String = path;
            "NotAFile"
        }
        ReadLogError::NotALog { path } => {
            let _: &String = path;
            "NotALog"
        }
        ReadLogError::Unsupported { path, source } => {
            let _: (&String, &FormatVersionError) = (path, source);
            "Unsupported"
        }
        ReadLogError::NoNote { path, at } => {
            let _: (&String, &LogPosition) = (path, at);
            "NoNote"
        }
        ReadLogError::NoLineEnd { path } => {
            let _: &String = path;
            "NoLineEnd"
        }
        ReadLogError::State(error) => {
            let _: &ReadStateError = error;
            "State"
        }
        ReadLogError::Worker { source } => {
            let _: &JoinError = source;
            "Worker"
        }
        ReadLogError::Storage(error) => {
            let _: &StorageError = error;
            "Storage"
        }
    }
}

#[test]
fn case_01_the_names_of_section_5_are_exported_with_their_members_and_variants() {
    a_log_store::<FileStore>();
    a_value::<LogRead>();
    a_small_value::<DamagedLines>();
    an_error::<ReadLogError>();

    let limit: u64 = LOG_SCAN_LIMIT;
    assert_eq!(limit, 67_108_864);

    let none = DamagedLines::default();
    assert_eq!(none.count, 0);
    assert_eq!(none.first, None);
    assert_eq!(
        none,
        DamagedLines {
            count: 0,
            first: None
        }
    );

    let read = LogRead {
        answer: RunLogResponse {
            attempt: 2,
            entries: Vec::new(),
            next: LogPosition::new(45),
            more: true,
            ended: false,
        },
        cut: true,
        damaged: DamagedLines {
            count: 3,
            first: Some(LogPosition::new(7)),
        },
    };
    assert_eq!(read, read.clone());
    assert_eq!(read.answer.next, LogPosition::new(45));
    assert!(read.cut);
    assert_eq!(read.damaged.count, 3);
    assert_eq!(read.damaged.first, Some(LogPosition::new(7)));
    assert_ne!(
        read,
        LogRead {
            cut: false,
            ..read.clone()
        }
    );
    assert_ne!(
        read,
        LogRead {
            damaged: DamagedLines::default(),
            ..read.clone()
        }
    );

    // The variants, built by naming their members where a test can build them.
    let path = || "/d/x".to_owned();
    let run = crate::support::run();
    let step = crate::support::step();
    let errors = [
        (ReadLogError::NoStepState { path: path() }, "NoStepState"),
        (
            ReadLogError::NoAttempt {
                run: run.clone(),
                step: step.clone(),
                attempt: Some(4),
            },
            "NoAttempt",
        ),
        (ReadLogError::NoLog { path: path() }, "NoLog"),
        (
            ReadLogError::NotAPosition {
                path: path(),
                after: LogPosition::new(1),
            },
            "NotAPosition",
        ),
        (ReadLogError::NotAFile { path: path() }, "NotAFile"),
        (ReadLogError::NotALog { path: path() }, "NotALog"),
        (
            ReadLogError::Unsupported {
                path: path(),
                source: FormatVersionError::Unsupported {
                    found: 2,
                    newest: 1,
                },
            },
            "Unsupported",
        ),
        (
            ReadLogError::NoNote {
                path: path(),
                at: LogPosition::new(45),
            },
            "NoNote",
        ),
        (ReadLogError::NoLineEnd { path: path() }, "NoLineEnd"),
        (
            ReadLogError::State(ReadStateError::Misplaced {
                path: path(),
                kind: "step state",
            }),
            "State",
        ),
        (
            ReadLogError::Storage(StorageError::Read {
                path: path(),
                source: std::io::Error::other("boom"),
            }),
            "Storage",
        ),
    ];
    for (error, name) in &errors {
        assert_eq!(variant(error), *name);
    }

    // The two conversions that section 5.3 declares.
    let error = ReadLogError::from(ReadStateError::CopyMissing { path: path() });
    assert_eq!(variant(&error), "State");
    let error = ReadLogError::from(StorageError::Inspect {
        path: path(),
        source: std::io::Error::other("boom"),
    });
    assert_eq!(variant(&error), "Storage");

    // The call, through the interface alone and through both interfaces of one value.
    let scene = Scene::one(&file_e2());
    let store = scene.tmp.store();
    let first = ready(through_the_interface(&store, &req())).unwrap();
    assert_read("case 1, through LogStore", &first, &case_2());
    let second = ready(through_both_interfaces(&store, &req())).unwrap();
    assert_read("case 1, through RunStore + LogStore", &second, &case_2());
}
