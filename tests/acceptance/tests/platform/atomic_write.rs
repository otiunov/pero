//! Cases 61 to 72 and 84: writing a file through a temporary file and a rename
//! (specification, AW1 to AW9 and AW11).
//!
//! `dir` is a temporary folder, and “the names in `dir`” is the sorted list of its entries.

use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;

use pero_platform::{AtomicWriteError, write_atomic};

use crate::support::{Started, helper_child, is_root, names_in};

/// The length of the content that cases 72 and 84 write: 65 536 bytes.
const BLOCK: usize = 65_536;

/// `write_atomic` when it must succeed.
fn written(path: &Path, bytes: &[u8]) {
    if let Err(error) = write_atomic(path, bytes) {
        panic!("write_atomic to {} failed: {error}", path.display());
    }
}

/// The error of a `write_atomic` that must fail.
fn refused(path: &Path, bytes: &[u8]) -> AtomicWriteError {
    match write_atomic(path, bytes) {
        Ok(()) => panic!("write_atomic to {} succeeded", path.display()),
        Err(error) => error,
    }
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn case_61_the_file_holds_exactly_the_bytes_and_no_temporary_file_is_left() {
    let dir = tempfile::tempdir().unwrap();
    let all: Vec<u8> = (0..=255).collect();

    written(&dir.path().join("state.json"), b"{\"a\":1}");
    written(&dir.path().join("bytes"), &all);
    written(&dir.path().join("empty"), b"");

    assert_eq!(
        fs::read(dir.path().join("state.json")).unwrap(),
        b"{\"a\":1}"
    );
    assert_eq!(fs::read(dir.path().join("bytes")).unwrap(), all);
    assert_eq!(fs::read(dir.path().join("empty")).unwrap(), b"");
    assert_eq!(names_in(dir.path()), ["bytes", "empty", "state.json"]);
}

#[test]
fn case_62_the_old_content_stays_in_every_other_name_of_the_old_file() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.json");
    let keep = dir.path().join("keep");
    fs::write(&state, "old").unwrap();
    fs::hard_link(&state, &keep).unwrap();
    let inode = fs::metadata(&state).unwrap().ino();

    written(&state, b"new");

    assert_eq!(fs::read(&state).unwrap(), b"new");
    assert_eq!(fs::read(&keep).unwrap(), b"old");
    assert_ne!(fs::metadata(&state).unwrap().ino(), inode);
    assert_eq!(names_in(dir.path()), ["keep", "state.json"]);
}

#[test]
fn case_63_a_temporary_file_of_an_interrupted_write_does_not_stand_in_the_way() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.json");
    fs::write(dir.path().join(".state.json.tmp"), "half").unwrap();
    fs::write(&state, "old").unwrap();

    written(&state, b"new");

    assert_eq!(fs::read(&state).unwrap(), b"new");
    assert_eq!(names_in(dir.path()), ["state.json"]);
}

#[test]
fn case_64_a_symbolic_link_is_replaced_and_its_target_is_not_changed() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    let link = dir.path().join("link");
    fs::write(&target, "target").unwrap();
    symlink(&target, &link).unwrap();

    written(&link, b"through");

    assert_eq!(fs::read(&target).unwrap(), b"target");
    assert!(
        !fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read(&link).unwrap(), b"through");
}

#[test]
fn case_65_the_written_file_has_the_permissions_of_a_new_file() {
    let dir = tempfile::tempdir().unwrap();
    let fresh = dir.path().join("fresh");
    let state = dir.path().join("state");
    fs::write(&fresh, "fresh").unwrap();
    let usual = mode_of(&fresh);

    written(&state, b"1");
    assert_eq!(mode_of(&state), usual);

    // Also when it replaces a file with other permissions.
    set_mode(&state, 0o600);
    written(&state, b"2");
    assert_eq!(mode_of(&state), usual);
}

#[test]
fn case_66_a_path_without_a_file_name_is_refused_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let paths = [
        PathBuf::from("/"),
        PathBuf::from(".."),
        PathBuf::new(),
        dir.path().join(".."),
    ];

    for given in &paths {
        match refused(given, b"x") {
            AtomicWriteError::NoFileName { path } => assert_eq!(&path, given),
            other => panic!("expected AtomicWriteError::NoFileName, got {other:?}"),
        }
    }

    assert_eq!(
        refused(Path::new("/"), b"x").to_string(),
        "cannot write to /: the path has no file name"
    );
    assert!(names_in(dir.path()).is_empty());
}

#[test]
fn case_67_a_missing_folder_is_not_created() {
    let dir = tempfile::tempdir().unwrap();
    let expected = dir.path().join("missing").join(".state.json.tmp");

    let error = refused(&dir.path().join("missing").join("state.json"), b"x");

    assert_eq!(
        error.to_string(),
        format!("cannot create the temporary file {}", expected.display())
    );
    assert!(error.source().is_some());
    match error {
        AtomicWriteError::Create { temp, .. } => assert_eq!(temp, expected),
        other => panic!("expected AtomicWriteError::Create, got {other:?}"),
    }
    assert!(names_in(dir.path()).is_empty());
}

#[test]
fn case_68_a_folder_that_holds_the_temporary_name_stays_with_what_is_in_it() {
    let dir = tempfile::tempdir().unwrap();
    let blocking = dir.path().join(".blocked.tmp");
    fs::create_dir(&blocking).unwrap();
    fs::write(blocking.join("inside"), "kept").unwrap();

    match refused(&dir.path().join("blocked"), b"x") {
        AtomicWriteError::Create { temp, .. } => assert_eq!(temp, blocking),
        other => panic!("expected AtomicWriteError::Create, got {other:?}"),
    }

    assert!(!dir.path().join("blocked").exists());
    assert_eq!(fs::read(blocking.join("inside")).unwrap(), b"kept");
}

#[test]
fn case_69_a_folder_that_may_not_be_written_keeps_the_old_file() {
    if is_root() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let locked = dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::write(locked.join("state"), "old").unwrap();
    set_mode(&locked, 0o555);

    let result = write_atomic(&locked.join("state"), b"new");

    // First the permissions go back, so that the folder can be removed whatever happened.
    set_mode(&locked, 0o755);
    match result {
        Err(AtomicWriteError::Create { temp, .. }) => {
            assert_eq!(temp, locked.join(".state.tmp"));
        }
        other => panic!("expected AtomicWriteError::Create, got {other:?}"),
    }
    assert_eq!(fs::read(locked.join("state")).unwrap(), b"old");
    assert_eq!(names_in(&locked), ["state"]);
}

#[test]
fn case_70_a_folder_at_the_path_fails_the_rename_and_stays_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("folder");
    let empty = dir.path().join("empty");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("inside"), "kept").unwrap();
    fs::create_dir(&empty).unwrap();

    let error = refused(&folder, b"x");
    let expected_temp = dir.path().join(".folder.tmp");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot rename {} to {}",
            expected_temp.display(),
            folder.display()
        )
    );
    match error {
        AtomicWriteError::Rename { temp, path, .. } => {
            assert_eq!(temp, expected_temp);
            assert_eq!(path, folder);
        }
        other => panic!("expected AtomicWriteError::Rename, got {other:?}"),
    }

    match refused(&empty, b"x") {
        AtomicWriteError::Rename { temp, path, .. } => {
            assert_eq!(temp, dir.path().join(".empty.tmp"));
            assert_eq!(path, empty);
        }
        other => panic!("expected AtomicWriteError::Rename, got {other:?}"),
    }

    assert_eq!(fs::read(folder.join("inside")).unwrap(), b"kept");
    assert!(fs::metadata(&empty).unwrap().is_dir());
    // Neither temporary file is left.
    assert_eq!(names_in(dir.path()), ["empty", "folder"]);
}

#[test]
fn case_71_a_file_name_that_leaves_no_room_for_the_temporary_name_cannot_be_written() {
    let dir = tempfile::tempdir().unwrap();
    let longest = dir.path().join("n".repeat(255));
    if fs::write(&longest, "plain").is_err() {
        // The file system has a shorter limit for a name.
        return;
    }

    match refused(&longest, b"1") {
        AtomicWriteError::Create { .. } => {}
        other => panic!("expected AtomicWriteError::Create, got {other:?}"),
    }
    assert_eq!(fs::read(&longest).unwrap(), b"plain");

    // With the five bytes of the temporary name this is the longest name that fits.
    let fits = dir.path().join("n".repeat(250));
    written(&fits, b"1");
    assert_eq!(fs::read(&fits).unwrap(), b"1");
}

/// What one read of the file of case 72 shows, or what is wrong with it.
fn whole_block(path: &Path) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|error| format!("a read failed: {error}"))?;
    if bytes.len() != BLOCK {
        return Err(format!("a read gave {} bytes", bytes.len()));
    }
    if bytes.iter().any(|byte| *byte != bytes[0]) {
        return Err("a read gave bytes of two writes".to_owned());
    }
    Ok(())
}

#[test]
fn case_72_a_reader_never_sees_a_missing_file_or_a_part_of_one() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    fs::write(&state, vec![b'a'; BLOCK]).unwrap();

    let done = Arc::new(AtomicBool::new(false));
    let (first_read, reader_runs) = mpsc::channel();
    let reader = thread::spawn({
        let state = state.clone();
        let done = Arc::clone(&done);
        // Reads again and again until the flag is set, and gives back the first read that
        // was not whole.
        move || -> Result<(), String> {
            whole_block(&state)?;
            let _ = first_read.send(());
            while !done.load(Ordering::SeqCst) {
                whole_block(&state)?;
            }
            Ok(())
        }
    });

    // The writes begin when the reader has read once, so the reader is running by then. A
    // reader that failed has dropped its end of the channel, and the wait ends then too.
    let _ = reader_runs.recv();
    let results: Vec<_> = (0..50)
        .map(|round| {
            let byte = if round % 2 == 0 { b'b' } else { b'a' };
            write_atomic(&state, &vec![byte; BLOCK])
        })
        .collect();
    done.store(true, Ordering::SeqCst);
    let read = reader.join().unwrap();

    for (round, result) in results.iter().enumerate() {
        assert!(result.is_ok(), "write {round} failed: {result:?}");
    }
    if let Err(problem) = read {
        panic!("{problem}");
    }
}

/// The child of case 84 writes only when this variable holds the path to write to.
const MARKER: &str = "PERO_ACCEPTANCE_014_WRITE_TO";

/// The name of the helper test, as `--exact` wants it.
const HELPER: &str = "atomic_write::helper_write_one_file_over_and_over";

/// Not a test case: the child of case 84. It writes the file that the marker variable names
/// 100 000 times, in turn with 65 536 times `a` and 65 536 times `b`, and prints a line feed
/// and the line `CHILD started` after the first write. Then it returns, so a child that
/// nobody kills ends by itself.
#[test]
fn helper_write_one_file_over_and_over() {
    let Some(path) = std::env::var_os(MARKER) else {
        return;
    };
    let path = PathBuf::from(path);
    let blocks = [vec![b'a'; BLOCK], vec![b'b'; BLOCK]];

    for round in 0..100_000 {
        written(&path, &blocks[round % 2]);
        if round == 0 {
            println!("\nCHILD started");
            std::io::stdout().flush().unwrap();
        }
    }
}

#[test]
fn case_84_a_writer_that_is_killed_leaves_a_whole_file() {
    for round in 0..40 {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let mut child = Started(
            helper_child(HELPER, MARKER, &state)
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );

        // The child has written the file once when it prints its line.
        let mut output = BufReader::new(child.0.stdout.take().unwrap());
        loop {
            let mut line = String::new();
            let read = output.read_line(&mut line).unwrap();
            assert!(
                read > 0,
                "round {round}: the output of the child ended before `CHILD started`"
            );
            if line.trim_end() == "CHILD started" {
                break;
            }
        }

        // The kill comes at another moment in every round.
        for _ in 0..200 * round {
            thread::yield_now();
        }
        child.0.kill().unwrap();
        let status = child.0.wait().unwrap();
        assert_eq!(status.signal(), Some(9), "round {round}: {status}");

        let content = fs::read(&state).unwrap();
        assert_eq!(content.len(), BLOCK, "round {round}");
        assert!(
            content.iter().all(|byte| *byte == b'a') || content.iter().all(|byte| *byte == b'b'),
            "round {round}: the file holds a part of a write"
        );
        let names = names_in(dir.path());
        assert!(
            names == ["state"] || names == [".state.tmp", "state"],
            "round {round}: the folder holds {names:?}"
        );

        // The next write overwrites what the killed one left.
        written(&state, b"after");
        assert_eq!(fs::read(&state).unwrap(), b"after", "round {round}");
        assert_eq!(names_in(dir.path()), ["state"], "round {round}");
    }
}
