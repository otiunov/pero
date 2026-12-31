//! An open for reading that never waits and hands out only a regular file.
//!
//! The path is opened first and the opened handle is asked what it is, so the kind, the mode,
//! the owner and the size are those of the very file that is read afterwards, whatever the
//! path comes to name meanwhile. The flags of the open come from `crate::sys::open_flags`;
//! everything else is `std`.

use std::fmt;
use std::fs::{File, FileType, Metadata, OpenOptions};
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use crate::sys;

/// The twelve permission bits of a mode.
const PERMISSION_BITS: u32 = 0o7777;

/// What [`open_regular`] does with a symbolic link at the last component of the path.
///
/// Links in the folders above the last component are followed by the system in both cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastLink {
    /// The link is followed: what it leads to is opened.
    Follow,
    /// The link is not followed: the call fails with [`EntryKind::Link`]. A path that ends in
    /// `/` or `/.` does not have the link as its last component; the system resolves it.
    Refuse,
}

/// What a path names when it is not a regular file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A directory.
    Folder,
    /// A named pipe (FIFO).
    NamedPipe,
    /// A socket.
    Socket,
    /// A character device or a block device.
    Device,
    /// A symbolic link. Only [`LastLink::Refuse`] answers it.
    Link,
    /// Anything else that the system does not call a regular file.
    Other,
}

impl EntryKind {
    /// The kind of an entry that is not a regular file, from what the system calls it.
    pub(crate) fn of(file_type: FileType) -> Self {
        if file_type.is_dir() {
            Self::Folder
        } else if file_type.is_fifo() {
            Self::NamedPipe
        } else if file_type.is_socket() {
            Self::Socket
        } else if file_type.is_char_device() || file_type.is_block_device() {
            Self::Device
        } else if file_type.is_symlink() {
            Self::Link
        } else {
            Self::Other
        }
    }
}

/// The texts: `a folder`, `a named pipe`, `a socket`, `a device`, `a symbolic link`,
/// `an entry of another kind`.
impl fmt::Display for EntryKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Folder => "a folder",
            Self::NamedPipe => "a named pipe",
            Self::Socket => "a socket",
            Self::Device => "a device",
            Self::Link => "a symbolic link",
            Self::Other => "an entry of another kind",
        })
    }
}

/// A regular file that is open for reading, with what the system said about it when it was
/// opened.
///
/// The three values were asked of the opened handle, once, right after the open. They are
/// those of the very file that [`OpenedFile::into_file`] reads, whatever the path names
/// later, and the methods ask the system nothing.
#[derive(Debug)]
pub struct OpenedFile {
    file: File,
    mode: u32,
    owner: u32,
    size: u64,
}

impl OpenedFile {
    /// The twelve permission bits of the file, `st_mode & 0o7777`, as they were when the
    /// handle was asked, right after the open. The owner of the file can change them at any
    /// time, before the open, between the open and the question, and afterwards. So they say
    /// who may read the file only together with [`OpenedFile::owner`]: a file of an owner
    /// that the caller does not trust may have been open to all when it was opened.
    pub fn mode(&self) -> u32 {
        self.mode
    }

    /// The user id of the owner of the file.
    pub fn owner(&self) -> u32 {
        self.owner
    }

    /// The size of the file in bytes when the handle was asked, right after the open. It
    /// bounds nothing: the file can grow or be cut afterwards, and a read gets what the file
    /// holds when it reads.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The open file, at its first byte. Nothing was read from it. The handle still does not
    /// wait: a read that would have to wait for data fails with
    /// [`std::io::ErrorKind::WouldBlock`], which no regular file on a disk gives.
    pub fn into_file(self) -> File {
        self.file
    }
}

/// Why [`open_regular`] gave no file.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    /// The system refused the open, or did not say what was opened.
    #[error("cannot open {} for reading", path.display())]
    Io {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the open, or of the question to the opened handle.
        #[source]
        source: std::io::Error,
    },
    /// The path names something that is not a regular file.
    #[error("{} is {kind}, not a regular file", path.display())]
    NotRegular {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// What the path names.
        kind: EntryKind,
    },
}

/// Opens the regular file at `path` for reading, without waiting.
///
/// The path is given to the system as it is and opened once, for reading only. The open asks
/// the system not to wait, so a named pipe that nobody writes to does not hold the call; a
/// terminal that is opened does not become the controlling terminal of the process; and with
/// [`LastLink::Refuse`] a symbolic link at the last component is not followed. Nothing is
/// asked about the path before the open. The opened handle is then asked once what it is,
/// and only a regular file is handed out, with its mode, its owner and its size from that
/// answer.
///
/// Anything else is [`OpenError::NotRegular`] with its kind. After an open that failed, the
/// path is asked once what it names, only to choose the error: an entry that is not a
/// regular file is `NotRegular`, and everything else is [`OpenError::Io`] with the error of
/// the open. When the path comes to name another entry during the call, the kind of an error
/// may be that of either entry, and with `Refuse` a link can then be an `Io`. A file that is
/// handed out is always the file that the system opened, with the values and the bytes of
/// that one file. For a symbolic link on the path that is replaced during the call, the
/// third limit below applies on Linux, to the error and to the file that is opened, and the
/// fourth on macOS, to the error.
///
/// The call checks no mode, no owner and no folder above the file, reads no byte and may be
/// called on the thread of the daemon. Four limits:
///
/// - It takes the time of the file system: finding the path, the open and one question. On a
///   volume that hangs, the call hangs with it.
/// - An entry that is not a regular file is opened for a moment, for reading and without
///   waiting, and closed at once. What the entry itself does at an open and at the last
///   close still happens: a writer that waited for a reader of a named pipe goes on, and a
///   device does what its driver does.
/// - On Linux, a symbolic link on the path that is replaced by another during the call can
///   lead the system astray for that one call. Seen, on ext4: when the last part of the path
///   is such a link and is followed, the call can be `NotRegular` with [`EntryKind::Folder`]
///   although the path names no folder before or after; nothing is handed out then. And when
///   such a link stands for a folder above the last part, the system can look the rest of
///   the path up from the folder that holds the link or from `/`, and the call is then an
///   `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name
///   there. Read from the sources of Linux and not seen: a link that is removed does the
///   same. The function cannot tell: it reports the file that the system opened. A path
///   without a symbolic link meets none of this, and neither does replacing the file itself
///   by a rename. A caller that must read through a link that is replaced calls
///   [`open_walked`](crate::open_walked), which reads every link itself and gives the system
///   a path that holds none; its comment says what that rests on in the system.
/// - On macOS, a symbolic link on the path that is replaced by another during the call can
///   make the system refuse that one call. Seen, on one release of macOS and not on the next:
///   when the last part of the path is such a link and is followed, the call can be an `Io`
///   whose source is an error of the system of the kind `InvalidInput`, although the link
///   leads to a regular file before and after; nothing is handed out then. Read from the
///   sources of the system, and not asked of this function by a test: a link that stands for
///   a folder above the last part can do the same, with either [`LastLink`]. The function
///   opens once and does not open again, and it cannot tell this error from another of that
///   kind: a caller that reads through such a link may call again. Not seen for a path
///   without a symbolic link, nor for a link at the last part that is not followed.
pub fn open_regular(path: &Path, last_link: LastLink) -> Result<OpenedFile, OpenError> {
    let refuse = matches!(last_link, LastLink::Refuse);
    match OpenOptions::new()
        .read(true)
        .custom_flags(sys::open_flags(refuse))
        .open(path)
    {
        Ok(file) => look(file, path),
        Err(source) => {
            // The one question about the path. Its answer only chooses the error.
            let named = if refuse {
                std::fs::symlink_metadata(path)
            } else {
                std::fs::metadata(path)
            };
            match named.ok().and_then(|metadata| not_regular(&metadata)) {
                Some(kind) => Err(OpenError::NotRegular {
                    path: path.to_path_buf(),
                    kind,
                }),
                None => Err(OpenError::Io {
                    path: path.to_path_buf(),
                    source,
                }),
            }
        }
    }
}

/// The kind of what an answer of the system describes, or `None` for a regular file.
fn not_regular(metadata: &Metadata) -> Option<EntryKind> {
    let file_type = metadata.file_type();
    if file_type.is_file() {
        None
    } else {
        Some(EntryKind::of(file_type))
    }
}

/// Asks an opened handle once what it is. The only place that builds an [`OpenedFile`];
/// `path` only fills an error. A handle that is not a regular file is closed here.
fn look(file: File, path: &Path) -> Result<OpenedFile, OpenError> {
    let metadata = file.metadata().map_err(|source| OpenError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    match not_regular(&metadata) {
        Some(kind) => Err(OpenError::NotRegular {
            path: path.to_path_buf(),
            kind,
        }),
        None => Ok(OpenedFile {
            mode: metadata.mode() & PERMISSION_BITS,
            owner: metadata.uid(),
            size: metadata.len(),
            file,
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Read;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn file_with_mode(path: &Path, bytes: &[u8], mode: u32) {
        fs::write(path, bytes).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        let kept = fs::metadata(path).unwrap().mode() & PERMISSION_BITS;
        assert_eq!(kept, mode, "the volume does not keep modes");
    }

    // Case 27 (V4, R3): the values and the bytes are those of the handle, not of the path.
    #[test]
    fn look_answers_for_the_handle_when_the_path_names_another_file() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("f");
        let g = dir.path().join("g");
        file_with_mode(&f, b"first", 0o600);
        file_with_mode(&g, b"second!", 0o644);
        let handle = File::open(&f).unwrap();
        fs::rename(&g, &f).unwrap();
        assert_eq!(fs::metadata(&f).unwrap().len(), 7);

        let opened = look(handle, &f).unwrap();
        assert_eq!(opened.mode(), 0o600);
        assert_eq!(opened.size(), 5);
        assert_eq!(opened.owner(), crate::current_uid());
        let mut bytes = Vec::new();
        opened.into_file().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"first");
    }

    // Case 28 (O6, V4, R3): the kind is that of the handle, not of the path.
    #[test]
    fn look_refuses_a_folder_handle_when_the_path_names_a_regular_file() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().join("d");
        fs::create_dir(&d).unwrap();
        let handle = File::open(&d).unwrap();
        fs::remove_dir(&d).unwrap();
        fs::write(&d, b"x").unwrap();
        assert!(fs::metadata(&d).unwrap().is_file());

        match look(handle, &d) {
            Err(OpenError::NotRegular { path, kind }) => {
                assert_eq!(path, d);
                assert_eq!(kind, EntryKind::Folder);
            }
            other => panic!("{other:?}"),
        }
    }

    // K2, as far as a test can make the entries: the kinds of the question about a path.
    #[test]
    fn the_kind_of_a_folder_and_of_a_link_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let link = dir.path().join("l");
        std::os::unix::fs::symlink(dir.path(), &link).unwrap();
        let followed = fs::metadata(&link).unwrap();
        assert_eq!(not_regular(&followed), Some(EntryKind::Folder));
        let itself = fs::symlink_metadata(&link).unwrap();
        assert_eq!(not_regular(&itself), Some(EntryKind::Link));
        let file = dir.path().join("f");
        fs::write(&file, b"x").unwrap();
        assert_eq!(not_regular(&fs::metadata(&file).unwrap()), None);
    }
}
