//! The listeners: case 68.

use std::cell::RefCell;

use pero_contracts::state::{Exit, StateFile, StepResult};

use crate::command::run_with;
use crate::signals::{ListenFor, Listener};

use super::support::{Folders, Notify, Recorder, document, key, manual_clock, names, run_id, t0};

/// Case 68 (R2, R4, E3, K7).
#[tokio::test(flavor = "local")]
async fn a_listener_that_cannot_be_installed_gives_not_started() {
    for (refused, error, asked_for) in [
        (
            ListenFor::Terminate,
            "cannot listen for SIGTERM: refused",
            vec![ListenFor::Terminate],
        ),
        (
            ListenFor::Child,
            "cannot listen for SIGCHLD: refused",
            vec![ListenFor::Terminate, ListenFor::Child],
        ),
    ] {
        let folders = Folders::new();
        // The command would leave a file if it ran.
        let step = folders.step("echo ran > ran.txt");
        let recorder = Recorder::new();
        let asked = RefCell::new(Vec::new());
        let install = |listen_for: ListenFor| -> std::io::Result<Box<dyn Listener>> {
            asked.borrow_mut().push(listen_for);
            if listen_for == refused {
                Err(std::io::Error::other("refused"))
            } else {
                Ok(Box::new(Notify::default()))
            }
        };

        let bytes = document(&step);
        let mut input = bytes.as_slice();
        run_with(&manual_clock(), &mut input, recorder.sender(), &install)
            .await
            .unwrap();

        assert_eq!(
            folders.result(),
            StepResult {
                format: StepResult::FORMAT,
                run_id: run_id(),
                step: key(),
                attempt: 1,
                started_at: t0(),
                ended_at: t0(),
                exit: Exit::NotStarted {
                    error: error.to_owned()
                },
                stop: None,
                log_stop: None,
            }
        );
        // The first listener is the one for SIGTERM, and nothing is installed after a
        // failure.
        assert_eq!(*asked.borrow(), asked_for);
        assert!(names(&folders.work).is_empty());
        assert!(recorder.records().is_empty());
    }
}
