//! Cases 44 and 45: a place with a real wrapper (specification, D4, CC1, CC4, CR1, CL2, CD1).
//!
//! The wrapper is started only through the launcher of the harness, in a sandbox, on the test
//! clock of the sandbox, and waited for with the wait of the harness. Each command ends by
//! itself at once. The wrapper takes its time from the clock of the sandbox and not from `T0`
//! of the conventions, and the two cases assert no time (design review 1, finding 6).

use std::collections::BTreeMap;

use pero_acceptance::{STEP_PATH, Sandbox, launcher, wait_wrapper};
use pero_contracts::state::Exit;
use pero_contracts::step_log::{LogEntry, LogStream};
use pero_state::{CommandFiles, CommandStore, FileStore};
use pero_wrapper::StepStart;

use crate::support::{
    build, c, canonical, is_empty_folder, is_file, names_in, step_named, text_of,
};

/// The store of a case with a wrapper: over exactly the text of `sandbox.data_root()`. The
/// sandbox keeps its temporary folder to itself, so the check of RT3 is that the folder that
/// holds the data root is the folder that holds the apps root of the same sandbox, which
/// exists (design review 1, finding 4).
fn store_of(sandbox: &Sandbox) -> (FileStore, String) {
    let root = text_of(sandbox.data_root());
    let (Some(above_data), Some(above_apps)) =
        (sandbox.data_root().parent(), sandbox.apps_root().parent())
    else {
        panic!("a root of the sandbox has no folder above it");
    };
    assert_eq!(
        above_data, above_apps,
        "the data root {root} does not lie beside the apps root of its sandbox"
    );
    assert_eq!(
        canonical(above_data),
        canonical(above_apps),
        "the data root {root} does not lie beside the apps root of its sandbox"
    );
    assert!(sandbox.apps_root().is_dir(), "the sandbox has no apps root");
    (build(&root), root)
}

/// The cases 44 and 45: a place is made, the wrapper runs this command in it and ends, and
/// the result and the log are read through the store, which then removes the place.
async fn a_command_in_a_place(command: &str, code: i32, stream: LogStream, text: &str) {
    let sandbox = Sandbox::new();
    let (store, root) = store_of(&sandbox);
    let id = c(0);
    let key = step_named("probe");
    let commands = format!("{root}/commands");
    let dir = format!("{commands}/{id}");

    let files = match store.create_command(&id).await {
        Ok(files) => files,
        Err(error) => panic!("create_command failed: {error:?}"),
    };
    assert_eq!(
        files,
        CommandFiles {
            dir: dir.clone(),
            result_file: format!("{dir}/result.json"),
            log_file: format!("{dir}/output.log"),
        }
    );

    let step = StepStart::new(
        id.clone(),
        key.clone(),
        1,
        command,
        text_of(sandbox.apps_root()),
        files.result_file.clone(),
    )
    .log_file(files.log_file.clone())
    .env(BTreeMap::from([("PATH".to_owned(), STEP_PATH.to_owned())]));
    let started = match launcher(&sandbox).start(step).await {
        Ok(started) => started,
        Err(error) => panic!("the launcher did not start the step: {error:?}"),
    };
    // The wrapper ends with success, whatever the exit code of its command is.
    let status = wait_wrapper(started).await;
    assert_eq!(status.code(), Some(0), "{status:?}");

    // The place holds the two files of the wrapper and nothing else.
    assert_eq!(names_in(&dir), ["output.log", "result.json"]);
    assert!(is_file(&files.result_file));
    assert!(is_file(&files.log_file));

    let result = match store.command_result(&id).await {
        Ok(Some(result)) => result,
        other => panic!("command_result gave {other:?}"),
    };
    assert_eq!(result.run_id, id, "{result:?}");
    assert_eq!(result.step, key, "{result:?}");
    assert_eq!(result.attempt, 1, "{result:?}");
    assert_eq!(result.exit, Exit::Exited { code }, "{result:?}");
    assert_eq!(result.stop, None, "{result:?}");
    assert_eq!(result.log_stop, None, "{result:?}");

    let read = match store.command_log(&id, None, None).await {
        Ok(read) => read,
        Err(error) => panic!("command_log failed: {error:?}"),
    };
    assert_eq!(read.answer.entries.len(), 1, "{read:?}");
    match &read.answer.entries[0].entry {
        LogEntry::Line(line) => {
            assert_eq!(line.text, text, "{read:?}");
            assert_eq!(line.stream, stream, "{read:?}");
            assert!(!line.continued, "{read:?}");
        }
        LogEntry::Gap(gap) => panic!("the one entry of the log is the note {gap:?}"),
    }
    assert_eq!(read.answer.attempt, 1, "{read:?}");
    assert!(read.answer.ended, "{read:?}");

    match store.remove_command(&id).await {
        Ok(true) => {}
        other => panic!("remove_command gave {other:?}"),
    }
    assert!(
        is_empty_folder(&commands),
        "COMMANDS is no empty folder after the removal"
    );
}

#[tokio::test(flavor = "local")]
async fn case_44_a_wrapper_writes_its_result_and_its_log_into_the_place() {
    a_command_in_a_place("echo hello", 0, LogStream::Out, "hello").await;
}

#[tokio::test(flavor = "local")]
async fn case_45_a_command_that_fails_leaves_its_exit_code_and_its_standard_error() {
    a_command_in_a_place("echo oops >&2; exit 3", 3, LogStream::Err, "oops").await;
}
