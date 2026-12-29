//! The public items and the messages of the errors: the cases 1 to 6.

use std::error::Error;
use std::io::ErrorKind;

use pero_config::{
    FileStamp, MAX_SCAN_ENTRIES, ScanEntryError, ScanError, SpaceScan, WORKFLOWS_FOLDER,
    WorkdirError, WorkflowFile, WorkflowFileError, resolve_workdir, scan_space,
};

use crate::support::{assert_one_plain_line, chain};

/// The signature of `resolve_workdir`, as section 5.2 of the specification has it.
type Lookup = fn(Option<&str>, &[String], Option<&str>) -> Result<String, WorkdirError>;

/// The cause that a test gives an error that it builds itself.
fn made_up(kind: ErrorKind) -> std::io::Error {
    std::io::Error::new(kind, "made up")
}

/// Checks one row of the list “Messages”: the text, G2 for it, and whether there is a cause.
fn assert_message(what: &str, error: &dyn Error, text: &str, has_cause: bool) {
    assert_eq!(error.to_string(), text, "{what}: the text");
    assert_one_plain_line(what, &error.to_string());
    match error.source() {
        Some(cause) => {
            assert!(has_cause, "{what}: source() is {cause:?}, expected none");
            assert_eq!(cause.to_string(), "made up", "{what}: the cause");
            assert_eq!(
                chain(error),
                format!("{text}: made up"),
                "{what}: the chain"
            );
        }
        None => {
            assert!(!has_cause, "{what}: source() is None, expected the cause");
            assert_eq!(chain(error), text, "{what}: the chain");
        }
    }
}

#[test]
fn case_01_the_crate_root_exports_the_items_and_the_two_constants() {
    fn named<T>() -> &'static str {
        std::any::type_name::<T>()
    }

    // The two functions.
    let _ = scan_space;
    let _ = resolve_workdir;

    // The three types and the four error enums.
    for name in [
        named::<SpaceScan>(),
        named::<WorkflowFile>(),
        named::<FileStamp>(),
        named::<ScanError>(),
        named::<ScanEntryError>(),
        named::<WorkflowFileError>(),
        named::<WorkdirError>(),
    ] {
        assert!(!name.is_empty());
    }

    // The two constants, with their types.
    let folder: &str = WORKFLOWS_FOLDER;
    assert_eq!(folder, "pero");
    let limit: usize = MAX_SCAN_ENTRIES;
    assert_eq!(limit, 10_000);
}

#[test]
fn case_02_the_types_have_the_traits_and_the_functions_the_signatures_of_the_specification() {
    fn debug_send_sync_static<T: std::fmt::Debug + Send + Sync + 'static>() {}
    fn clone_eq<T: Clone + PartialEq + Eq>() {}
    fn copy_hash<T: Copy + std::hash::Hash>() {}
    fn error_send_sync_static<T: Error + Send + Sync + 'static>() {}

    debug_send_sync_static::<SpaceScan>();
    debug_send_sync_static::<WorkflowFile>();
    debug_send_sync_static::<FileStamp>();

    clone_eq::<WorkflowFile>();
    clone_eq::<FileStamp>();
    copy_hash::<FileStamp>();

    error_send_sync_static::<ScanError>();
    error_send_sync_static::<ScanEntryError>();
    error_send_sync_static::<WorkflowFileError>();
    error_send_sync_static::<WorkdirError>();

    let _: fn(&str) -> Result<SpaceScan, ScanError> = scan_space;
    let _: Lookup = resolve_workdir;

    let _: fn(&SpaceScan) -> &[String] = SpaceScan::sources;
    let _: fn(&SpaceScan) -> &[WorkflowFile] = SpaceScan::files;
    let _: fn(&SpaceScan) -> &[ScanEntryError] = SpaceScan::faults;
    let _: fn(&SpaceScan, &str) -> bool = SpaceScan::hides;
    let _: fn(&SpaceScan, &SpaceScan) -> bool = SpaceScan::same_as;

    let _: fn(&WorkflowFile) -> &str = WorkflowFile::path;
    let _: fn(&WorkflowFile) -> &str = WorkflowFile::source_root;
    let _: fn(&WorkflowFile) -> FileStamp = WorkflowFile::stamp;
    let _: fn(&WorkflowFile, usize) -> Result<Vec<u8>, WorkflowFileError> = WorkflowFile::read;

    let _: fn(&FileStamp) -> u64 = FileStamp::size;

    let _: fn(&ScanEntryError) -> &str = ScanEntryError::path;
}

#[test]
fn case_03_the_messages_of_scan_error() {
    let rows: Vec<(ScanError, &str, bool)> = vec![
        (
            ScanError::NotAbsolute {
                folder: "spaces/prod".to_owned(),
            },
            "the space folder \"spaces/prod\" is not an absolute path",
            false,
        ),
        (
            ScanError::NotAbsolute {
                folder: "a\nb".to_owned(),
            },
            "the space folder \"a\\nb\" is not an absolute path",
            false,
        ),
        (
            ScanError::Missing {
                folder: "/srv/spaces/prod".to_owned(),
            },
            "the space folder /srv/spaces/prod does not exist",
            false,
        ),
        (
            ScanError::NotAFolder {
                folder: "/srv/spaces/prod".to_owned(),
            },
            "the space folder /srv/spaces/prod is not a folder",
            false,
        ),
        (
            ScanError::Read {
                path: "/srv/spaces/prod/pero".to_owned(),
                source: made_up(ErrorKind::PermissionDenied),
            },
            "cannot read /srv/spaces/prod/pero",
            true,
        ),
        (
            ScanError::Read {
                path: "/srv/spaces/a\nb".to_owned(),
                source: made_up(ErrorKind::PermissionDenied),
            },
            "cannot read /srv/spaces/a\u{fffd}b",
            true,
        ),
        (
            ScanError::TooManyEntries {
                folder: "/srv/spaces/prod".to_owned(),
                limit: 10_000,
            },
            "the space folder /srv/spaces/prod and the pero folders of its sources hold more \
             than 10000 entries",
            false,
        ),
    ];

    for (index, (error, text, has_cause)) in rows.iter().enumerate() {
        assert_message(
            &format!("case 3, row {}", index + 1),
            error,
            text,
            *has_cause,
        );
    }

    // The fields hold the texts unchanged: the line feed is still there.
    match &rows[1].0 {
        ScanError::NotAbsolute { folder } => assert_eq!(folder, "a\nb"),
        other => panic!("case 3: row 2 is {other:?}"),
    }
    match &rows[5].0 {
        ScanError::Read { path, source } => {
            assert_eq!(path, "/srv/spaces/a\nb");
            assert_eq!(source.kind(), ErrorKind::PermissionDenied);
        }
        other => panic!("case 3: row 6 is {other:?}"),
    }
}

#[test]
fn case_04_the_messages_of_scan_entry_error_and_its_path() {
    let rows: Vec<(ScanEntryError, &str, bool, &str)> = vec![
        (
            ScanEntryError::Read {
                path: "/srv/spaces/prod/billing/pero".to_owned(),
                source: made_up(ErrorKind::PermissionDenied),
            },
            "cannot read /srv/spaces/prod/billing/pero",
            true,
            "/srv/spaces/prod/billing/pero",
        ),
        (
            ScanEntryError::NotAFile {
                path: "/srv/spaces/prod/pero/export.yaml".to_owned(),
            },
            "the entry /srv/spaces/prod/pero/export.yaml has the name of a workflow file and is \
             not a regular file",
            false,
            "/srv/spaces/prod/pero/export.yaml",
        ),
        (
            ScanEntryError::NotUtf8 {
                path: "/srv/spaces/prod/pero/bad\u{fffd}.yaml".to_owned(),
            },
            "the entry /srv/spaces/prod/pero/bad\u{fffd}.yaml has a name that is not valid UTF-8",
            false,
            "/srv/spaces/prod/pero/bad\u{fffd}.yaml",
        ),
        (
            ScanEntryError::ControlCharacter {
                path: "/srv/spaces/prod/pero/a\nb.yaml".to_owned(),
            },
            "the entry /srv/spaces/prod/pero/a\u{fffd}b.yaml has a name that holds a control \
             character",
            false,
            // `path()` is the field, unchanged: it holds the line feed.
            "/srv/spaces/prod/pero/a\nb.yaml",
        ),
    ];

    for (index, (error, text, has_cause, path)) in rows.iter().enumerate() {
        let what = format!("case 4, row {}", index + 1);
        assert_message(&what, error, text, *has_cause);
        assert_eq!(error.path(), *path, "{what}: path()");
    }
}

#[test]
fn case_05_the_messages_of_workflow_file_error() {
    let rows: Vec<(WorkflowFileError, &str, bool)> = vec![
        (
            WorkflowFileError::Read {
                path: "/srv/spaces/prod/pero/export.yaml".to_owned(),
                source: made_up(ErrorKind::NotFound),
            },
            "cannot read the workflow file /srv/spaces/prod/pero/export.yaml",
            true,
        ),
        (
            WorkflowFileError::NotAFile {
                path: "/srv/spaces/prod/pero/export.yaml".to_owned(),
            },
            "the workflow file /srv/spaces/prod/pero/export.yaml is not a regular file",
            false,
        ),
        (
            WorkflowFileError::TooLarge {
                path: "/srv/spaces/prod/pero/export.yaml".to_owned(),
                limit: 262_144,
            },
            "the workflow file /srv/spaces/prod/pero/export.yaml has more than 262144 bytes",
            false,
        ),
        (
            WorkflowFileError::TooLarge {
                path: "/srv/spaces/prod/pero/a\tb.yaml".to_owned(),
                limit: 0,
            },
            "the workflow file /srv/spaces/prod/pero/a\u{fffd}b.yaml has more than 0 bytes",
            false,
        ),
    ];

    for (index, (error, text, has_cause)) in rows.iter().enumerate() {
        assert_message(
            &format!("case 5, row {}", index + 1),
            error,
            text,
            *has_cause,
        );
    }

    match &rows[0].0 {
        WorkflowFileError::Read { source, .. } => assert_eq!(source.kind(), ErrorKind::NotFound),
        other => panic!("case 5: row 1 is {other:?}"),
    }
}

#[test]
fn case_06_the_messages_of_workdir_error() {
    fn some(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    let rows: Vec<(WorkdirError, &str, bool)> = vec![
        (
            WorkdirError::Empty,
            "the working directory is empty: leave it out to run in the apps root itself",
            false,
        ),
        (
            WorkdirError::ControlCharacter {
                workdir: "a\nb".to_owned(),
            },
            "the working directory \"a\\nb\" holds a control character",
            false,
        ),
        (
            WorkdirError::Absolute {
                workdir: "/opt/app".to_owned(),
            },
            "the working directory \"/opt/app\" is an absolute path: a working directory is \
             relative to the apps root, or to the source of the workflow when it starts with ./",
            false,
        ),
        (
            WorkdirError::ParentComponent {
                workdir: "../app".to_owned(),
            },
            "the working directory \"../app\" holds the path component \"..\"",
            false,
        ),
        (
            WorkdirError::NoSourceRoot {
                workdir: "./app".to_owned(),
            },
            "the working directory \"./app\" is relative to the source of the workflow, and the \
             workflow has no source root",
            false,
        ),
        (
            WorkdirError::RootNotAbsolute {
                root: "apps".to_owned(),
            },
            "the root \"apps\" is not an absolute path",
            false,
        ),
        (
            WorkdirError::NotFound {
                workdir: some("tasks/portal"),
                candidates: vec![
                    "/home/anna/apps/tasks/portal".to_owned(),
                    "/srv/apps/tasks/portal".to_owned(),
                ],
            },
            "the working directory \"tasks/portal\" is not found: nothing is at \
             /home/anna/apps/tasks/portal, /srv/apps/tasks/portal",
            false,
        ),
        (
            WorkdirError::NotFound {
                workdir: some("./app"),
                candidates: vec!["/srv/spaces/prod/billing/app".to_owned()],
            },
            "the working directory \"./app\" is not found: nothing is at \
             /srv/spaces/prod/billing/app",
            false,
        ),
        (
            WorkdirError::NotFound {
                workdir: None,
                candidates: vec!["/srv/apps".to_owned()],
            },
            "the working directory of a command that names none is not found: nothing is at \
             /srv/apps",
            false,
        ),
        (
            WorkdirError::NotFound {
                workdir: some("x"),
                candidates: Vec::new(),
            },
            "the working directory \"x\" is not found: there is no apps root to look in",
            false,
        ),
        (
            WorkdirError::NotFound {
                workdir: None,
                candidates: Vec::new(),
            },
            "the working directory of a command that names none is not found: there is no apps \
             root to look in",
            false,
        ),
        (
            // The working directory is the eight characters `it's "x"`. The message writes
            // it as `{:?}` does, and the candidate without quotes and without backslashes.
            WorkdirError::NotFound {
                workdir: some("it's \"x\""),
                candidates: vec!["/r/a\nb/it's \"x\"".to_owned()],
            },
            "the working directory \"it's \\\"x\\\"\" is not found: nothing is at \
             /r/a\u{fffd}b/it's \"x\"",
            false,
        ),
        (
            WorkdirError::NotAFolder {
                workdir: some("tasks/portal"),
                path: "/srv/apps/tasks/portal".to_owned(),
            },
            "the working directory \"tasks/portal\" leads to /srv/apps/tasks/portal, which is \
             not a folder",
            false,
        ),
        (
            WorkdirError::NotAFolder {
                workdir: None,
                path: "/srv/apps".to_owned(),
            },
            "the working directory of a command that names none leads to /srv/apps, which is \
             not a folder",
            false,
        ),
        (
            WorkdirError::Read {
                workdir: some("tasks/portal"),
                path: "/srv/apps/tasks/portal".to_owned(),
                source: made_up(ErrorKind::PermissionDenied),
            },
            "cannot look at /srv/apps/tasks/portal, where the working directory \
             \"tasks/portal\" leads",
            true,
        ),
        (
            WorkdirError::Read {
                workdir: None,
                path: "/srv/apps".to_owned(),
                source: made_up(ErrorKind::PermissionDenied),
            },
            "cannot look at /srv/apps, where the working directory of a command that names \
             none leads",
            true,
        ),
        (
            WorkdirError::CannotEnter {
                workdir: some("./app"),
                path: "/home/anna/clone/app".to_owned(),
                source: made_up(ErrorKind::PermissionDenied),
            },
            "cannot enter the folder /home/anna/clone/app, where the working directory \
             \"./app\" leads",
            true,
        ),
        (
            WorkdirError::CannotEnter {
                workdir: None,
                path: "/srv/apps".to_owned(),
                source: made_up(ErrorKind::PermissionDenied),
            },
            "cannot enter the folder /srv/apps, where the working directory of a command that \
             names none leads",
            true,
        ),
    ];

    for (index, (error, text, has_cause)) in rows.iter().enumerate() {
        assert_message(
            &format!("case 6, row {}", index + 1),
            error,
            text,
            *has_cause,
        );
    }

    // The fields hold the texts unchanged.
    match &rows[1].0 {
        WorkdirError::ControlCharacter { workdir } => assert_eq!(workdir, "a\nb"),
        other => panic!("case 6: row 2 is {other:?}"),
    }
    match &rows[11].0 {
        WorkdirError::NotFound {
            workdir,
            candidates,
        } => {
            assert_eq!(workdir.as_deref(), Some("it's \"x\""));
            assert_eq!(candidates, &["/r/a\nb/it's \"x\"".to_owned()]);
        }
        other => panic!("case 6: row 12 is {other:?}"),
    }
}
