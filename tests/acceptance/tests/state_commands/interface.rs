//! Cases 1 to 3: the interface (specification, section 5, CG1, CG4, CT1, CT2, and the first
//! step of CR1, CL1, CD1 and CS1).

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Debug;
use std::io;
use std::rc::Rc;

use pero_contracts::RunId;
use pero_contracts::state::{ReadError, StateFile, StepResult};
use pero_state::{
    CommandError, CommandFiles, CommandStore, CommandSweep, FileStore, LogRead, ReadLogError,
    StorageError,
};

use crate::support::{
    Said, Tmp, assert_sweep, c, exists, folder, is_empty_folder, log, no_log, not_owned,
    outside_runtime, ready, refused, remove, result, said, swept,
};

/// A value that can be printed, copied and compared.
fn a_value<T: Debug + Clone + PartialEq + Eq>() {}

/// A value that can be printed.
fn printed<T: Debug>() {}

/// An error enum.
fn an_error<T: Error + 'static>() {}

/// An implementation of the interface for a command without a run.
fn a_command_store<S: CommandStore>() {}

/// The name of the variant of an error. Each of the ten is named, with the types of its
/// members, and there is no wildcard.
fn variant(error: &CommandError) -> &'static str {
    match error {
        CommandError::NotOwned { command } => {
            let _: &RunId = command;
            "NotOwned"
        }
        CommandError::IdTaken { command, path } => {
            let _: (&RunId, &String) = (command, path);
            "IdTaken"
        }
        CommandError::NotAFolder { path } => {
            let _: &String = path;
            "NotAFolder"
        }
        CommandError::NotAFile { path } => {
            let _: &String = path;
            "NotAFile"
        }
        CommandError::Document { path, source } => {
            let _: (&String, &ReadError) = (path, source);
            "Document"
        }
        CommandError::Misplaced { path, found } => {
            let _: (&String, &RunId) = (path, found);
            "Misplaced"
        }
        CommandError::Park { from, to, source } => {
            let _: (&String, &String, &io::Error) = (from, to, source);
            "Park"
        }
        CommandError::RemoveFolder { path, source } => {
            let _: (&String, &io::Error) = (path, source);
            "RemoveFolder"
        }
        CommandError::Log(error) => {
            let _: &ReadLogError = error;
            "Log"
        }
        CommandError::Storage(error) => {
            let _: &StorageError = error;
            "Storage"
        }
    }
}

/// An error of the operating system that the test itself makes.
fn refusal() -> io::Error {
    io::Error::other("a refusal of the test")
}

/// The error of `StepResult::from_json(b"{")`.
fn not_a_result() -> ReadError {
    match StepResult::from_json(b"{") {
        Ok(result) => panic!("one brace was read as {result:?}"),
        Err(error) => error,
    }
}

#[test]
fn case_01_the_names_the_fields_the_ten_variants_and_the_texts() {
    a_value::<CommandFiles>();
    printed::<CommandSweep>();
    an_error::<CommandError>();
    a_command_store::<FileStore>();

    let commands = "/d/commands".to_owned();
    let place = "/d/commands/x".to_owned();
    let parked = "/d/commands/.x.removed".to_owned();
    let id = c(0);
    assert_eq!(id.to_string(), "2026-12-10T03-00-00Z_0000");

    // The two values, with the fields of section 5.
    let files = CommandFiles {
        dir: place.clone(),
        result_file: format!("{place}/result.json"),
        log_file: format!("{place}/output.log"),
    };
    assert_eq!(files.clone(), files);
    let sweep = CommandSweep {
        removed: 1,
        in_use: 2,
        foreign: 3,
        failed: 4,
        first_failure: Some(CommandError::NotAFolder {
            path: parked.clone(),
        }),
    };
    let numbers: (u32, u32, u32, u32) = (sweep.removed, sweep.in_use, sweep.foreign, sweep.failed);
    assert_eq!(numbers, (1, 2, 3, 4));
    let first: Option<CommandError> = sweep.first_failure;
    assert_eq!(
        first.as_ref().map(said),
        Some(Said::NotAFolder(parked.clone()))
    );

    // The ten variants, each with its text.
    let texts = [
        (
            CommandError::NotOwned {
                command: id.clone(),
            },
            "this store value has no place for the command 2026-12-10T03-00-00Z_0000".to_owned(),
        ),
        (
            CommandError::IdTaken {
                command: id.clone(),
                path: place.clone(),
            },
            "the place /d/commands/x of the command 2026-12-10T03-00-00Z_0000 exists already"
                .to_owned(),
        ),
        (
            CommandError::NotAFolder {
                path: commands.clone(),
            },
            "the entry /d/commands is not a folder".to_owned(),
        ),
        (
            CommandError::NotAFile {
                path: place.clone(),
            },
            "the entry /d/commands/x is not a regular file".to_owned(),
        ),
        (
            CommandError::Misplaced {
                path: place.clone(),
                found: id.clone(),
            },
            "the step result in the file /d/commands/x names 2026-12-10T03-00-00Z_0000, and not the command of its place"
                .to_owned(),
        ),
        (
            CommandError::Park {
                from: place.clone(),
                to: parked.clone(),
                source: refusal(),
            },
            "cannot move the folder /d/commands/x to /d/commands/.x.removed".to_owned(),
        ),
        (
            CommandError::RemoveFolder {
                path: parked.clone(),
                source: refusal(),
            },
            "cannot remove the folder /d/commands/.x.removed".to_owned(),
        ),
        (
            CommandError::Document {
                path: place.clone(),
                source: not_a_result(),
            },
            "the file /d/commands/x cannot be used".to_owned(),
        ),
        // The texts of `Log` and of `Storage` are the texts of the errors they hold.
        (
            CommandError::Log(ReadLogError::NoLog {
                path: place.clone(),
            }),
            ReadLogError::NoLog {
                path: place.clone(),
            }
            .to_string(),
        ),
        (
            CommandError::Storage(StorageError::Inspect {
                path: place.clone(),
                source: refusal(),
            }),
            StorageError::Inspect {
                path: place.clone(),
                source: refusal(),
            }
            .to_string(),
        ),
    ];
    let mut variants = BTreeSet::new();
    for (error, text) in &texts {
        assert_eq!(&error.to_string(), text, "the text of {error:?}");
        variants.insert(variant(error));
    }
    assert_eq!(variants.len(), 10, "{variants:?}");

    // The cause is kept where section 5 marks a source.
    for (error, _) in &texts {
        let has_source = error.source().is_some();
        let marked = matches!(
            error,
            CommandError::Document { .. }
                | CommandError::Park { .. }
                | CommandError::RemoveFolder { .. }
        );
        if marked {
            assert!(has_source, "{error:?} has no source");
        }
    }
}

/// What the five methods answered, in the order of the calls of `all`.
type Five = (
    Result<CommandFiles, CommandError>,
    Result<Option<StepResult>, CommandError>,
    Result<LogRead, CommandError>,
    Result<bool, CommandError>,
    Result<CommandSweep, CommandError>,
);

/// The function of case 2: the five methods through the bound `S: CommandStore` alone.
async fn all<S: CommandStore>(s: &S, command: &RunId) -> Five {
    let made = s.create_command(command).await;
    let result = s.command_result(command).await;
    let log = s.command_log(command, None, None).await;
    let removed = s.remove_command(command).await;
    let sweep = s.sweep_commands().await;
    (made, result, log, removed, sweep)
}

/// What case 2 expects of the five answers for the command `command`.
#[track_caller]
fn assert_five(tmp: &Tmp, command: &RunId, five: Five) {
    let (made, result, log, removed, sweep) = five;
    match made {
        Ok(files) => assert_eq!(files, tmp.files(command)),
        Err(error) => panic!("create_command({command}) failed: {error:?}"),
    }
    match result {
        Ok(None) => {}
        other => panic!("command_result({command}) gave {other:?}"),
    }
    assert_eq!(refused(log), no_log(tmp.log(command)));
    match removed {
        Ok(true) => {}
        other => panic!("remove_command({command}) gave {other:?}"),
    }
    match sweep {
        Ok(sweep) => assert_eq!((sweep.removed, sweep.in_use), (0, 0), "{sweep:?}"),
        Err(error) => panic!("sweep_commands() failed: {error:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_02_the_five_methods_through_the_bound_in_a_local_task_and_at_the_first_poll() {
    let tmp = Tmp::new();
    assert!(!exists(tmp.root()));

    // With a `FileStore`, through `ready`: outside a runtime every one of the five is ready
    // at its first poll, so `all` is.
    outside_runtime(|| {
        let store = tmp.store();
        let five = ready(all(&store, &c(0)));
        assert_five(&tmp, &c(0), five);
    });

    // An `Rc<FileStore>` moved into a local task: no method asks for a `Send` future.
    let store = Rc::new(tmp.store());
    let moved = Rc::clone(&store);
    let task = tokio::task::spawn_local(async move { all(&*moved, &c(1)).await });
    let five = match task.await {
        Ok(five) => five,
        Err(error) => panic!("the local task did not end: {error:?}"),
    };
    assert_five(&tmp, &c(1), five);

    // On the runtime: the four in-place methods are ready at their first poll.
    let id = c(2);
    match ready(store.create_command(&id)) {
        Ok(files) => assert_eq!(files, tmp.files(&id)),
        Err(error) => panic!("create_command({id}) failed: {error:?}"),
    }
    match ready(store.command_result(&id)) {
        Ok(None) => {}
        other => panic!("command_result({id}) gave {other:?}"),
    }
    match ready(store.remove_command(&id)) {
        Ok(true) => {}
        other => panic!("remove_command({id}) gave {other:?}"),
    }
    match ready(store.sweep_commands()) {
        Ok(sweep) => assert_eq!((sweep.removed, sweep.in_use), (0, 0), "{sweep:?}"),
        Err(error) => panic!("sweep_commands() failed: {error:?}"),
    }
}

/// The calls of case 3 on a new store value: the sweep of zeros, and three refusals for a
/// command that the value does not own.
fn sweep_and_three_refusals(tmp: &Tmp) {
    let store = tmp.store();
    let sweep = swept(&store);
    assert_sweep(&sweep, 0, 0, 0, 0);
    assert!(sweep.first_failure.is_none(), "{sweep:?}");
    assert_eq!(refused(result(&store, &c(0))), not_owned(&c(0)));
    assert_eq!(refused(log(&store, &c(0), None, None)), not_owned(&c(0)));
    assert_eq!(refused(remove(&store, &c(0))), not_owned(&c(0)));
}

#[test]
fn case_03_a_without_a_data_root_a_sweep_answers_zeros_and_nothing_is_made() {
    let tmp = Tmp::new();
    assert!(!exists(tmp.root()));
    sweep_and_three_refusals(&tmp);
    assert!(!exists(tmp.root()), "the data root was made");
}

#[test]
fn case_03_b_with_an_empty_data_root_a_sweep_answers_zeros_and_the_root_stays_empty() {
    let tmp = Tmp::new();
    folder(tmp.root());
    let before = tmp.seen();
    sweep_and_three_refusals(&tmp);
    assert!(is_empty_folder(tmp.root()), "the data root is not empty");
    tmp.assert_unchanged(&before, "the sweep and the three refused calls");
}
