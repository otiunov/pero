//! The log file of one attempt: created with its header through a temporary name and one
//! rename, and then only appended to, through the one handle that created it.
//!
//! Nothing here asks the system to write its buffers out, nothing moves the place of
//! writing, and no byte that is in the file is ever changed or removed.

use std::ffi::OsString;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use pero_contracts::step_log::LogHeader;

/// The log file of one attempt, open for appending. It has one writer: this value.
#[derive(Debug)]
pub struct LogFile {
    /// The handle that wrote the header. It stands at the end of the file, and nothing
    /// else writes to the file.
    file: File,
    /// The path that was given to `create`.
    path: PathBuf,
}

impl LogFile {
    /// Creates the log file at `path` with its header and nothing else: the file is
    /// written under the name `.` + file name + `.tmp` in the same folder and then gets the
    /// name `path` by one rename, so that name always leads to a file with a complete
    /// header. A file that had the name before is replaced and never changed. No folder is
    /// created.
    pub fn create(path: &Path) -> Result<LogFile, LogFileError> {
        let failed = |source: std::io::Error| LogFileError::Create {
            path: path.to_path_buf(),
            source,
        };
        let Some(name) = path.file_name() else {
            return Err(failed(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "the path of a log file has no file name",
            )));
        };
        let mut temporary_name = OsString::from(".");
        temporary_name.push(name);
        temporary_name.push(".tmp");
        let temporary = path.with_file_name(temporary_name);

        // Creates the temporary file, or empties one that was left behind.
        let mut file = File::create(&temporary).map_err(failed)?;
        let mut header = Vec::new();
        LogHeader::default().encode(&mut header);
        let written = file
            .write_all(&header)
            .and_then(|()| std::fs::rename(&temporary, path));
        if let Err(source) = written {
            // The error that is reported is the first one, also when the removal fails and
            // the temporary file stays behind.
            let _ = std::fs::remove_file(&temporary);
            return Err(failed(source));
        }
        Ok(LogFile {
            file,
            path: path.to_path_buf(),
        })
    }

    /// Appends `entries`, which are whole encoded entries as `LogEncoder` writes them, at
    /// the end of the file. It returns when the system has taken all the bytes. After a
    /// failure the file holds some beginning of `entries`, perhaps none of it.
    pub fn append(&mut self, entries: &[u8]) -> Result<(), LogFileError> {
        if entries.is_empty() {
            return Ok(());
        }
        // `write_all` goes on with the rest when the system took only a part of the bytes.
        self.file
            .write_all(entries)
            .map_err(|source| LogFileError::Append {
                path: self.path.clone(),
                source,
            })
    }
}

/// Why a log file could not be created or written.
#[derive(Debug, thiserror::Error)]
pub enum LogFileError {
    /// The log file could not be created. `path` is the path that was given.
    #[error("cannot create the log file {}", path.display())]
    Create {
        /// The path that was given to `create`.
        path: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The bytes could not be appended. `path` is the path that was given to `create`.
    #[error("cannot write to the log file {}", path.display())]
    Append {
        /// The path that was given to `create`.
        path: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
}
