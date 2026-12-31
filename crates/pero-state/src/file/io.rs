//! The file operations of the store. Every one of them goes through a method of [`Io`], and
//! no other module calls the file system.
//!
//! In a test build, and only there, an [`Io`] can be told to fail: see [`Fault`]. There it
//! can also be given one action that it runs directly before one of its operations, which a
//! test uses to change files as another process would between two operations of one call,
//! and it can be told which user id it answers as the user of the process.
//!
//! The cleanup has five operations of its own here: the rename of a folder, the removal of a
//! tree, the weight of a tree, a look that also gives the length, and the owner of the data
//! root. Each call of one of them is one file operation for the count of a test build and
//! for its failure switch, also when it walks a tree.
//!
//! The places of the commands without a run use the rename and the removal of a tree too,
//! and have one operation of their own: the creation of one folder with the mode `0o700`.
//! For them the rename and the removal of a tree have a second form, [`Io::rename_folder`]
//! and [`Io::remove_folder_tree`], whose failure is the answer of the system alone: the
//! cleanup goes on calling [`Io::rename`] and [`Io::remove_tree`], which do the same one
//! operation and name it in a `PruneError` as before.

use std::borrow::Cow;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt, FileExt, MetadataExt};
use std::path::{Path, PathBuf};

use crate::error::{PruneError, StorageError};
use crate::prune_store::TreeSize;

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

/// The mode of a folder that nobody but the user of the daemon may enter: `commands` and
/// the place of a command. The mode mask of the process can only take bits away from it.
const PRIVATE_FOLDER: u32 = 0o700;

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

/// The weight of what is at a path: of the entry itself, and of everything below it when
/// it is a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Weight {
    /// The entry at the path.
    pub(crate) own: TreeSize,
    /// Everything below it. Zero for what is no folder.
    pub(crate) inside: TreeSize,
}

impl Weight {
    /// The entry with everything below it.
    pub(crate) fn whole(self) -> TreeSize {
        let mut whole = self.own;
        whole.add(self.inside);
        whole
    }
}

/// How many bytes one block is in what the system reports as the blocks of an entry.
const BLOCK: u64 = 512;

/// The weight of one entry by itself, from a look that followed no link: one entry, the
/// blocks the system reports for it, and its length when it is a regular file.
fn weight_of(found: &fs::Metadata) -> TreeSize {
    TreeSize {
        bytes: if found.is_file() { found.len() } else { 0 },
        on_disk: found.blocks().saturating_mul(BLOCK),
        entries: 1,
    }
}

/// A path as the text of a report. Nothing is opened through the text.
fn report(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// Opens a folder inside a tree that is weighed, or `None` when it is gone.
fn open_folder(path: &Path) -> Result<Option<fs::ReadDir>, StorageError> {
    match fs::read_dir(path) {
        Ok(reader) => Ok(Some(reader)),
        Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(StorageError::ListFolder {
            path: report(path),
            source,
        }),
    }
}

/// The weight of everything below the folder `top`, which a look showed to be a folder.
///
/// No link is followed: every entry is looked at without following one, and only what that
/// look shows as a folder is opened. A name is taken as the system gives it, also when it is
/// not UTF-8. An entry or a folder that is gone when its turn comes is passed over. The
/// walk holds its sums and the open folders of one path from the top to the entry it is at.
fn weight_inside(top: &Path) -> Result<TreeSize, StorageError> {
    let mut inside = TreeSize::default();
    let mut open: Vec<(PathBuf, fs::ReadDir)> = Vec::new();
    if let Some(reader) = open_folder(top)? {
        open.push((top.to_path_buf(), reader));
    }
    loop {
        let Some((dir, reader)) = open.last_mut() else {
            return Ok(inside);
        };
        let entry = match reader.next() {
            None => {
                open.pop();
                continue;
            }
            Some(Err(source)) => {
                return Err(StorageError::ListFolder {
                    path: report(dir),
                    source,
                });
            }
            Some(Ok(entry)) => entry,
        };
        let path = entry.path();
        let found = match fs::symlink_metadata(&path) {
            Ok(found) => found,
            Err(source) if source.kind() == io::ErrorKind::NotFound => continue,
            Err(source) => {
                return Err(StorageError::Inspect {
                    path: report(&path),
                    source,
                });
            }
        };
        inside.add(weight_of(&found));
        if found.is_dir()
            && let Some(reader) = open_folder(&path)?
        {
            open.push((path, reader));
        }
    }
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
    /// The user id that a test told this value to answer as the user of the process.
    #[cfg(test)]
    user: std::cell::Cell<Option<u32>>,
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

    /// Tells the value which user id it answers as the user of the process, or, with `None`,
    /// to answer the real one again.
    pub(crate) fn set_user(&self, user: Option<u32>) {
        self.user.set(user);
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

    /// Creates one folder, alone, with the mode `0o700`: the folder above it must exist.
    /// What has the name already is not looked at, not followed and not changed, and is
    /// reported as [`Created::Existed`]: a folder, a file, or a link to anything or nothing.
    pub(crate) fn create_private_folder(&self, path: &str) -> Result<Created, StorageError> {
        let failed = |source| StorageError::CreateFolder {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::DirBuilder::new().mode(PRIVATE_FOLDER).create(path) {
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
        self.remove_file_found(path).map(|_| ())
    }

    /// Removes a file, and says whether one was there: `false` when it was gone already,
    /// which is no failure.
    pub(crate) fn remove_file_found(&self, path: &str) -> Result<bool, StorageError> {
        let failed = |source| StorageError::Remove {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::remove_file(path) {
            Ok(()) => Ok(true),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(false),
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

    /// Gives the folder at `from` the name `to`. `false` when nothing was at `from`, and
    /// nothing was changed then. The system decides what a rename onto an existing entry
    /// does. A link at `from` is moved as a link.
    pub(crate) fn rename(&self, from: &str, to: &str) -> Result<bool, PruneError> {
        self.rename_folder(from, to)
            .map_err(|source| PruneError::Park {
                from: from.to_owned(),
                to: to.to_owned(),
                source,
            })
    }

    /// The rename of [`Io::rename`], with the answer of the system as its failure: the
    /// caller names the two paths in its own error.
    pub(crate) fn rename_folder(&self, from: &str, to: &str) -> Result<bool, io::Error> {
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(source);
        }
        match fs::rename(from, to) {
            Ok(()) => Ok(true),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(source) => Err(source),
        }
    }

    /// Removes the folder at a path with everything below it. `false` when nothing was at
    /// the path. No link is followed: a link below the path is removed as a link, and so is
    /// a link at the path itself.
    pub(crate) fn remove_tree(&self, path: &str) -> Result<bool, PruneError> {
        self.remove_folder_tree(path)
            .map_err(|source| PruneError::RemoveFolder {
                path: path.to_owned(),
                source,
            })
    }

    /// The removal of [`Io::remove_tree`], with the answer of the system as its failure:
    /// the caller names the path in its own error.
    pub(crate) fn remove_folder_tree(&self, path: &str) -> Result<bool, io::Error> {
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(source);
        }
        match fs::remove_dir_all(path) {
            Ok(()) => Ok(true),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(source) => Err(source),
        }
    }

    /// The weight of the entry at a path, or `None` when nothing is there. No link is
    /// followed, at the path or below it, and every name is taken as the system gives it.
    /// What is gone in the middle of the walk is passed over.
    pub(crate) fn weigh(&self, path: &str) -> Result<Option<Weight>, StorageError> {
        let failed = |source| StorageError::Inspect {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        let top = match fs::symlink_metadata(path) {
            Ok(top) => top,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(failed(source)),
        };
        let inside = if top.is_dir() {
            weight_inside(Path::new(path))?
        } else {
            TreeSize::default()
        };
        Ok(Some(Weight {
            own: weight_of(&top),
            inside,
        }))
    }

    /// What is at a path, with the weight of that entry by itself, or `None` when nothing
    /// is there. No link is followed. For a regular file the weight holds its length.
    pub(crate) fn look_with_length(
        &self,
        path: &str,
    ) -> Result<Option<(Kind, TreeSize)>, StorageError> {
        let failed = |source| StorageError::Inspect {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::symlink_metadata(path) {
            Ok(found) => Ok(Some((Kind::of(found.file_type()), weight_of(&found)))),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(failed(source)),
        }
    }

    /// The user id of the owner of what is at a path, or `None` when nothing is there. A
    /// link at the path is followed: it is asked of the data root alone, which may be
    /// reached through one.
    pub(crate) fn owner(&self, path: &str) -> Result<Option<u32>, StorageError> {
        let failed = |source| StorageError::Inspect {
            path: path.to_owned(),
            source,
        };
        #[cfg(test)]
        if let Some(source) = self.fails() {
            return Err(failed(source));
        }
        match fs::metadata(path) {
            Ok(found) => Ok(Some(found.uid())),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(failed(source)),
        }
    }

    /// The effective user id of the process. It is no file operation.
    pub(crate) fn user(&self) -> u32 {
        #[cfg(test)]
        if let Some(user) = self.user.get() {
            return user;
        }
        pero_platform::current_uid()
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
