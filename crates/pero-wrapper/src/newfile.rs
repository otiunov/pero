//! The one place of this crate that opens a file for writing, and the writer of the step
//! result that is built on it.
//!
//! A file that the wrapper writes is always one that the call created itself, under a
//! temporary name: `.` + the file name + `.tmp` in the folder of the file. The system is
//! asked for a file that must be new, so it follows no link at that name, creates nothing
//! where a link leads, opens nothing that exists and waits for nothing. What has the name
//! and is no folder is removed, as a name, and never opened. The final name is given by a
//! rename.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{Error, ErrorKind, Write};
use std::path::{Path, PathBuf};

use pero_platform::AtomicWriteError;

/// Creates the file with the temporary name `temporary`, for reading and writing, as a new
/// file: regular, empty and with one name.
///
/// When something has the name, the name is removed and the file is created once more.
/// What had the name is not opened, read, emptied or written, and nothing is asked about
/// it: a link is removed and not what it leads to, and a file with other names keeps them
/// and its bytes. There is no loop: when the second creation fails, the call fails with its
/// error.
///
/// A folder at the name fails the call with an error of the kind `IsADirectory`, which is
/// made here because the systems answer the removal of a folder differently, and stays as
/// it was. Every other failure is the error of the system.
pub(crate) fn open_new(temporary: &Path) -> Result<File, Error> {
    let create = || {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(temporary)
    };
    match create() {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        first => return first,
    }
    match std::fs::remove_file(temporary) {
        Ok(()) => {}
        // The entry went away in between: the name is free, as after a removal.
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(removal) => {
            // This look chooses the error and nothing else.
            let folder = std::fs::symlink_metadata(temporary).is_ok_and(|found| found.is_dir());
            return Err(if folder {
                Error::new(
                    ErrorKind::IsADirectory,
                    format!("a folder has the temporary name {}", temporary.display()),
                )
            } else {
                removal
            });
        }
    }
    create()
}

/// Writes `bytes` to `path` through a temporary file and one rename, as
/// `pero_platform::write_atomic` does and with its errors, with the temporary file created
/// by [`open_new`]. A reader of `path` sees the old file or the new one, never a part. The
/// rename replaces the entry `path` itself. Nothing is flushed to disk, and no folder is
/// created.
pub(crate) fn write_result(path: &Path, bytes: &[u8]) -> Result<(), AtomicWriteError> {
    let Some(file_name) = path.file_name() else {
        return Err(AtomicWriteError::NoFileName {
            path: path.to_path_buf(),
        });
    };
    let mut temp_name = OsString::with_capacity(file_name.len() + 5);
    temp_name.push(".");
    temp_name.push(file_name);
    temp_name.push(".tmp");
    // A path that is only a file name has an empty parent: the temporary file is then in the
    // current folder, next to the file.
    let temp = match path.parent() {
        Some(folder) => folder.join(temp_name),
        None => PathBuf::from(temp_name),
    };

    // After this error nothing more is removed: no file of this call has the name.
    let mut file = match open_new(&temp) {
        Ok(file) => file,
        Err(source) => return Err(AtomicWriteError::Create { temp, source }),
    };
    if let Err(source) = file.write_all(bytes) {
        drop(file);
        remove_temporary(&temp);
        return Err(AtomicWriteError::Write { temp, source });
    }
    drop(file);

    if let Err(source) = std::fs::rename(&temp, path) {
        remove_temporary(&temp);
        return Err(AtomicWriteError::Rename {
            temp,
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}

/// Removes the file that a call created, by its temporary name, after a later step of that
/// call failed. If the removal fails too, the file stays behind and the first error is the
/// one that the caller gets.
fn remove_temporary(temp: &Path) {
    let _ = std::fs::remove_file(temp);
}
