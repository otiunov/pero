//! The file operations of the store. Every one of them goes through a method of [`Io`], and
//! no other module calls the file system.
//!
//! In a test build, and only there, an [`Io`] can be told to fail: see [`Fault`]. There it
//! can also be given one action that it runs directly before one of its operations, which a
//! test uses to change files as another process would between two operations of one call.

use std::borrow::Cow;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::FileExt;
use std::path::Path;

use crate::error::StorageError;

/// What is at a path, or what an entry of a folder is. No link is followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A regular file.
    File,
    /// A folder.
    Folder,
    /// Anything else, a link included.
    Other,
}

impl Kind {
    fn of(file_type: fs::FileType) -> Kind {
        if file_type.is_file() {
            Kind::File
        } else if file_type.is_dir() {
            Kind::Folder
        } else {
            Kind::Other
        }
    }
}

/// One entry of a folder.
#[derive(Debug)]
pub(crate) struct Entry {
    /// The name of the entry.
    pub(crate) name: String,
    /// What the entry is.
    pub(crate) kind: Kind,
}

/// What a call that creates one folder found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Created {
    /// The folder was created by this call.
    New,
    /// Something had the name already, a folder or anything else. Nothing was changed.
    Existed,
}

/// A file that was opened for reading, with what its handle says of it.
#[derive(Debug)]
pub(crate) struct Opened {
    /// The handle. Every read goes through [`Io::read_at`].
    file: fs::File,
    /// What the handle is one of.
    pub(crate) kind: Kind,
    /// The size of the file when it was opened, in bytes.
    pub(crate) size: u64,
}

/// The name of an entry of a folder as a text: a name that is not UTF-8 is written with the
/// character U+FFFD for what is not text in it.
fn entry_name(name: &OsStr) -> Cow<'_, str> {
    name.to_string_lossy()
}

/// What a test runs directly before one file operation.
#[cfg(test)]
struct Action(Box<dyn FnOnce()>);

#[cfg(test)]
impl std::fmt::Debug for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Action")
    }
}

/// When the file operations of a test build fail. Calls are counted from 1, from the moment
/// the fault is set.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    /// The call with this number and every later one fail: what a death of the process at
    /// that call leaves.
    From(usize),
    /// The call with this number fails, and no other.
    At(usize),
}

/// The file operations of one store value.
///
/// The failure switch of a test build is a member of the value, so a test that sets it
/// disturbs no other test: nothing here is shared by the process.
#[derive(Debug, Default)]
pub(crate) struct Io {
    #[cfg(test)]
    fault: std::cell::Cell<Option<Fault>>,
    #[cfg(test)]
    calls: std::cell::Cell<usize>,
    /// The number of a call and what runs once, directly before that call.
    #[cfg(test)]
    action: std::cell::RefCell<Option<(usize, Action)>>,
}

#[cfg(test)]
impl Io {
    /// Sets or clears the failure switch and starts to count the calls again.
    pub(crate) fn set_fault(&self, fault: Option<Fault>) {
        self.fault.set(fault);
        self.calls.set(0);
    }

    /// How many calls were made since the switch was last set, the failed ones included.
    pub(crate) fn calls(&self) -> usize {
        self.calls.get()
    }

    /// Gives the action that runs once, directly before the call with the number `call`,
    /// and starts to count the calls again. The failure switch stays as it is.
    pub(crate) fn before(&self, call: usize, action: impl FnOnce() + 'static) {
        self.action.replace(Some((call, Action(Box::new(action)))));
        self.calls.set(0);
    }

    /// Counts one call, runs the action of the test when it is due, and says whether the
    /// switch makes the call fail.
    fn fails(&self) -> Option<io::Error> {
        let call = self.calls.get() + 1;
        self.calls.set(call);
        let due = self
            .action
            .borrow()
            .as_ref()
            .is_some_and(|(at, _)| *at == call);
        if due {
            // Taken out before it runs, so that it runs once and holds no borrow.
            let action = self.action.borrow_mut().take();
            if let Some((_, Action(run))) = action {
                run();
            }
        }
        let fails = match self.fault.get()? {
            Fault::From(first) => call >= first,
            Fault::At(only) => call == only,
        };
        fails.then(|| io::Error::other(format!("the test made the file operation {call} fail")))
    }
}

impl Io {
    /// Creates a folder with every folder above it that is missing. A folder that exists is
    /// no failure; anything else of that name is one.
    pub(crate) fn create_folders(&self, path: &str) -> Result<(), StorageError> {
        let failed = |source| StorageError::CreateFolder {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        fs::create_dir_all(path).map_err(failed)
    }

    /// Creates one folder, alone: the folder above it must exist. What has the name already
    /// is not looked at and is reported as [`Created::Existed`].
    pub(crate) fn create_folder(&self, path: &str) -> Result<Created, StorageError> {
        let failed = |source| StorageError::CreateFolder {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::create_dir(path) {
            Ok(()) => Ok(Created::New),
            Err(source) if source.kind() == io::ErrorKind::AlreadyExists => Ok(Created::Existed),
            Err(source) => Err(failed(source)),
        }
    }

    /// Writes a file through a temporary file and a rename. No folder is created.
    pub(crate) fn write(&self, path: &str, bytes: &[u8]) -> Result<(), StorageError> {
        let failed = |source| StorageError::Write {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(pero_platform::AtomicWriteError::Create {
                temp: Path::new(path).to_path_buf(),
                source,
            }));
        }
        pero_platform::write_atomic(Path::new(path), bytes).map_err(failed)
    }

    /// Removes a file. A file that is already gone is no failure.
    pub(crate) fn remove_file(&self, path: &str) -> Result<(), StorageError> {
        let failed = |source| StorageError::Remove {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(source) => Err(failed(source)),
        }
    }

    /// What is at a path, or `None` when nothing is there. No link is followed.
    pub(crate) fn inspect(&self, path: &str) -> Result<Option<Kind>, StorageError> {
        let failed = |source| StorageError::Inspect {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::symlink_metadata(path) {
            Ok(found) => Ok(Some(Kind::of(found.file_type()))),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(failed(source)),
        }
    }

    /// The bytes of a file, or `None` when nothing is at the path.
    pub(crate) fn read(&self, path: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let failed = |source| StorageError::Read {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::read(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(failed(source)),
        }
    }

    /// The entries of a folder, in no order, or `None` when nothing is at the path. An entry
    /// whose name is not UTF-8 is left out: no name that the store gives is such a name.
    pub(crate) fn list(&self, path: &str) -> Result<Option<Vec<Entry>>, StorageError> {
        let failed = |source| StorageError::ListFolder {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        let reader = match fs::read_dir(path) {
            Ok(reader) => reader,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(failed(source)),
        };
        let mut entries = Vec::new();
        for entry in reader {
            let entry = entry.map_err(failed)?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            // The kind of the entry itself: a link is not followed.
            let kind = Kind::of(entry.file_type().map_err(failed)?);
            entries.push(Entry { name, kind });
        }
        Ok(Some(entries))
    }

    /// Hands every entry of a folder to `each`, one at a time and in no order, with its name
    /// and its kind, and keeps none of them. `false` when nothing is at the path, `true`
    /// for a folder, an empty one included.
    ///
    /// A name that is not UTF-8 is handed on with the character U+FFFD for what is not text
    /// in it, so its first character is a dot exactly when its first byte is one. The kind is
    /// the one of the entry itself: a link is not followed. An entry that is gone when its
    /// kind is asked is not handed on, like a folder that is gone when it is listed.
    pub(crate) fn each_entry(
        &self,
        path: &str,
        mut each: impl FnMut(&str, Kind),
    ) -> Result<bool, StorageError> {
        let failed = |source| StorageError::ListFolder {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        let reader = match fs::read_dir(path) {
            Ok(reader) => reader,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(source) => return Err(failed(source)),
        };
        for entry in reader {
            let entry = entry.map_err(failed)?;
            let kind = match entry.file_type() {
                Ok(file_type) => Kind::of(file_type),
                Err(source) if source.kind() == io::ErrorKind::NotFound => continue,
                Err(source) => return Err(failed(source)),
            };
            each(&entry_name(&entry.file_name()), kind);
        }
        Ok(true)
    }

    /// Opens a file for reading and takes its kind and its size from the opened handle, or
    /// `None` when nothing is at the path. It creates nothing and changes nothing.
    pub(crate) fn open(&self, path: &str) -> Result<Option<Opened>, StorageError> {
        let failed = |source| StorageError::Read {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        let file = match fs::File::open(path) {
            Ok(file) => file,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(failed(source)),
        };
        let found = file.metadata().map_err(failed)?;
        Ok(Some(Opened {
            kind: Kind::of(found.file_type()),
            size: found.len(),
            file,
        }))
    }

    /// Fills `buffer` with the bytes of an opened file from `offset` on. A file that ends
    /// before the buffer is full is a failure of the kind `UnexpectedEof`. `path` is the
    /// path the file was opened at, for the error alone.
    pub(crate) fn read_at(
        &self,
        path: &str,
        opened: &Opened,
        offset: u64,
        buffer: &mut [u8],
    ) -> Result<(), StorageError> {
        let failed = |source| StorageError::Read {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        opened.file.read_exact_at(buffer, offset).map_err(failed)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::ffi::OsStrExt;

    use super::*;

    /// Case 85 of 112: the conversion of a name that is not UTF-8, on bytes and without a
    /// file. `each_entry` hands on what this function gives.
    #[test]
    fn a_name_that_is_not_utf_8_is_converted_with_the_replacement_character() {
        assert_eq!(entry_name(OsStr::from_bytes(b"\xFFx")), "\u{FFFD}x");
        assert_eq!(entry_name(OsStr::from_bytes(b".\xFF")), ".\u{FFFD}");
        assert_eq!(entry_name(OsStr::from_bytes(b"plain")), "plain");
    }
}
