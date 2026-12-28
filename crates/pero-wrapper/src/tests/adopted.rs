//! A step of an earlier daemon: cases 57 to 62.
//!
//! The stop request runs with a recorder and a scripted answer of the liveness look. The
//! ids are 0, 1, the id of the test process in the refusal cases, and 2147483647.

use std::cell::{Cell, RefCell};
use std::error::Error;

use pero_contracts::state::ProcessRef;
use pero_platform::{Pid, ProcessError, ProcessStart};

use crate::adopted::request_stop_with;
use crate::{ProcessRefError, StopError, StopRequest, wrapper_is_alive};

use super::support::{Answer, P, Recorder, terminate_process};

fn process(pid: u32, start: &str) -> ProcessRef {
    ProcessRef {
        pid,
        start: start.to_owned(),
    }
}

/// A liveness look that must not be asked.
fn no_look(pid: Pid, _start: &ProcessStart) -> Result<bool, ProcessError> {
    panic!("the liveness look was asked for {pid}")
}

/// Case 57 (L3, L4, X4).
#[test]
fn the_id_zero_is_no_process_id() {
    let recorder = Recorder::new();
    let error =
        request_stop_with(&process(0, "macos:1"), &recorder.sender(), &no_look).unwrap_err();
    assert!(matches!(
        error,
        StopError::Process(ProcessRefError::Pid { pid: 0, .. })
    ));
    assert_eq!(error.to_string(), "cannot find the wrapper process to stop");
    let source = error.source().unwrap();
    assert_eq!(
        source.to_string(),
        "the process id 0 of the step is not valid"
    );
    assert!(source.source().is_some());
    assert!(recorder.records().is_empty());
}

/// Case 58 (L3, L4, X4).
#[test]
fn process_one_and_the_own_process_are_refused() {
    let own = std::process::id();
    for pid in [1, own] {
        for start in ["macos:1", "Not A Start"] {
            let recorder = Recorder::new();
            let error =
                request_stop_with(&process(pid, start), &recorder.sender(), &no_look).unwrap_err();
            match &error {
                StopError::Refused { pid: refused } => assert_eq!(*refused, pid),
                other => panic!("expected Refused, found {other:?}"),
            }
            assert_eq!(
                error.to_string(),
                format!("refusing to signal process {pid}: it is not a wrapper")
            );
            assert!(error.source().is_none());
            assert!(recorder.records().is_empty());
        }
    }
}

/// Case 59 (L3, L4).
#[test]
fn a_start_that_cannot_be_read_is_an_error() {
    let recorder = Recorder::new();
    let error =
        request_stop_with(&process(P, "Not A Start"), &recorder.sender(), &no_look).unwrap_err();
    match &error {
        StopError::Process(ProcessRefError::Start { start, .. }) => {
            assert_eq!(start, "Not A Start");
        }
        other => panic!("expected Start, found {other:?}"),
    }
    assert_eq!(error.to_string(), "cannot find the wrapper process to stop");
    let source = error.source().unwrap();
    assert_eq!(
        source.to_string(),
        "the process start \"Not A Start\" of the step is not valid"
    );
    assert!(source.source().is_some());
    assert!(recorder.records().is_empty());
}

/// Case 60 (L3, L4, X4).
#[test]
fn a_process_that_does_not_run_or_cannot_be_looked_at_is_not_signalled() {
    let recorder = Recorder::new();
    let asked = RefCell::new(Vec::new());

    let gone = |pid: Pid, start: &ProcessStart| {
        asked.borrow_mut().push((pid.get(), start.to_string()));
        Ok(false)
    };
    let request = request_stop_with(&process(P, "macos:1"), &recorder.sender(), &gone);
    assert_eq!(request.unwrap(), StopRequest::NotSent);
    assert!(recorder.records().is_empty());
    // The look was asked for the id and the start of the step state.
    assert_eq!(*asked.borrow(), [(P, "macos:1".to_owned())]);

    let unknown = |pid: Pid, _start: &ProcessStart| Err(ProcessError::NotPermitted { pid });
    let error =
        request_stop_with(&process(P, "macos:1"), &recorder.sender(), &unknown).unwrap_err();
    assert!(matches!(
        error,
        StopError::Process(ProcessRefError::Liveness { pid: P, .. })
    ));
    assert_eq!(error.to_string(), "cannot find the wrapper process to stop");
    let source = error.source().unwrap();
    assert_eq!(
        source.to_string(),
        format!("cannot tell whether the wrapper process {P} runs")
    );
    assert!(source.source().is_some());
    assert!(recorder.records().is_empty());
}

/// Case 61 (L3, L5).
#[test]
fn a_process_that_runs_gets_the_termination_signal_and_nothing_else() {
    let recorder = Recorder::new().then(&[Answer::Sent, Answer::NoSuchProcess, Answer::Error]);
    let looks = Cell::new(0);
    let alive = |_pid: Pid, _start: &ProcessStart| {
        looks.set(looks.get() + 1);
        Ok(true)
    };
    let step = process(P, "macos:1");

    let request = request_stop_with(&step, &recorder.sender(), &alive);
    assert_eq!(request.unwrap(), StopRequest::Sent);
    assert_eq!(recorder.records(), [terminate_process(P)]);

    let request = request_stop_with(&step, &recorder.sender(), &alive);
    assert_eq!(request.unwrap(), StopRequest::NotSent);
    assert_eq!(
        recorder.records(),
        [terminate_process(P), terminate_process(P)]
    );

    let error = request_stop_with(&step, &recorder.sender(), &alive).unwrap_err();
    match &error {
        StopError::Signal { pid, .. } => assert_eq!(*pid, P),
        other => panic!("expected Signal, found {other:?}"),
    }
    assert_eq!(
        error.to_string(),
        format!("cannot ask the wrapper process {P} to stop")
    );
    assert!(error.source().is_some());
    assert_eq!(
        recorder.records(),
        [
            terminate_process(P),
            terminate_process(P),
            terminate_process(P)
        ]
    );
    // One look for each request, before its signal.
    assert_eq!(looks.get(), 3);
}

/// Case 62 (L1, L2): `wrapper_is_alive` only reads.
#[test]
fn liveness_is_the_same_id_with_the_same_start() {
    let error = wrapper_is_alive(&process(0, "macos:1")).unwrap_err();
    assert!(matches!(error, ProcessRefError::Pid { pid: 0, .. }));
    assert_eq!(
        error.to_string(),
        "the process id 0 of the step is not valid"
    );
    assert!(error.source().is_some());

    // The id comes first: both are wrong here.
    let error = wrapper_is_alive(&process(0, "Not A Start")).unwrap_err();
    assert!(matches!(error, ProcessRefError::Pid { .. }));

    let error = wrapper_is_alive(&process(P, "Not A Start")).unwrap_err();
    assert!(matches!(error, ProcessRefError::Start { .. }));
    assert_eq!(
        error.to_string(),
        "the process start \"Not A Start\" of the step is not valid"
    );
    assert!(error.source().is_some());

    let own = Pid::current();
    let start = pero_platform::process_start(own).unwrap().unwrap();
    assert!(wrapper_is_alive(&process(own.get(), start.as_str())).unwrap());
    assert!(!wrapper_is_alive(&process(own.get(), "macos:1")).unwrap());
    assert!(!wrapper_is_alive(&process(P, "macos:1")).unwrap());
}
