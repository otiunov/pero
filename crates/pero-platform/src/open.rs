//! An open for reading that never waits and hands out only a regular file.
//!
//! The path is opened first and the opened handle is asked what it is, so the kind, the mode,
//! the owner and the size are those of the very file that is read afterwards, whatever the
//! path comes to name meanwhile. The flags of the open come from `crate::sys::open_flags`;
//! everything else is `std`.

use std::fmt;
use std::fs::{File, FileType, Metadata, OpenOptions};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use crate::sys;

/// The twelve permission bits of a mode.
const PERMISSION_BITS: u32 = 0o7777;

/// The text of the error that [`open_regular`] and [`crate::set_socket_mode`] make
/// themselves, for a path that asks for a folder when what the system opened or named is not
/// one.
pub(crate) const NOT_A_FOLDER: &str = "the path asks for a folder and the entry is not a folder";

/// What [`open_regular`] does with a symbolic link at the last component of the path.
///
/// Links in the folders above the last component are followed by the system in both cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastLink {
    /// The link is followed: what it leads to is opened.
    Follow,
    /// The link is not followed: the call fails with [`EntryKind::Link`]. A path that ends in
    /// `/` or `/.` does not have the link as its last component; the system resolves it, and
    /// [`open_regular`] gives no file for a path that asks for a folder.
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
/// A path that asks for a folder gets no file. It asks for one when its text ends in `/`, or
/// when its last part is `.` or `..`; the function reads that from the text and asks the
/// system nothing for it. When the system opens a folder for such a path, or names one after
/// an open that failed, the call is `NotRegular` with [`EntryKind::Folder`]. When the system
/// opens anything else for it, a regular file too, the handle is closed and the call is an
/// `Io` whose source the function makes itself: an error of the kind
/// [`std::io::ErrorKind::NotADirectory`] that has no number of the system. After an open
/// that failed, such a path is an `Io` with the error of the open unless it names a folder.
/// The fifth limit below says why the function does not leave this to the system.
///
/// The call checks no mode, no owner and no folder above the file, reads no byte and may be
/// called on the thread of the daemon. Five limits:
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
/// - On macOS, a path that ends in `/` can be resolved through a symbolic link as if it did
///   not end so. Seen, on one release of macOS and not on the next: for such a path behind a
///   link to a regular file the system opened that file, with [`LastLink::Refuse`] too, where
///   it has to refuse the path because the file is not a folder. So the function judges a
///   path that asks for a folder by its text, as said above, and hands the file out on no
///   system. What it cannot judge is a text that it does not read: with
///   [`LastLink::Follow`], the system follows a link at the last part, and when the text of
///   that link ends in `/` and leads on through another link, the system can, by what was
///   read of its sources, open a regular file in the same way. With [`LastLink::Refuse`] the
///   system follows no link at the last part of a path that does not ask for a folder.
pub fn open_regular(path: &Path, last_link: LastLink) -> Result<OpenedFile, OpenError> {
    let refuse = matches!(last_link, LastLink::Refuse);
    match OpenOptions::new()
        .read(true)
        .custom_flags(sys::open_flags(refuse))
        .open(path)
    {
        Ok(file) => opened_answer(file, path),
        Err(source) => {
            // The one question about the path. Its answer only chooses the error.
            let named = if refuse {
                std::fs::symlink_metadata(path)
            } else {
                std::fs::metadata(path)
            };
            let named = named.ok().and_then(|metadata| not_regular(&metadata));
            Err(failed_answer(path, named, source))
        }
    }
}

/// Whether the text of a path asks for a folder: it ends in `/`, or its last part, which is
/// the bytes behind its last `/` or the whole path when it has none, is `.` or `..`. The
/// empty path asks for none. Asks the system nothing.
pub(crate) fn asks_for_a_folder(path: &Path) -> bool {
    let bytes = path.as_os_str().as_bytes();
    match bytes.rsplit(|byte| *byte == b'/').next() {
        Some(last) => (last.is_empty() && !bytes.is_empty()) || last == b"." || last == b"..",
        None => false,
    }
}

/// The answer for a handle that the system opened: what [`look`] says of it, but for a path
/// that asks for a folder never a file and no kind other than a folder. Whatever the system
/// opened for such a path that is not a folder was closed by `look` or is closed here, and
/// the answer is the error that the function makes itself. The only caller of `look`.
fn opened_answer(file: File, path: &Path) -> Result<OpenedFile, OpenError> {
    let answer = look(file, path);
    if !asks_for_a_folder(path) {
        return answer;
    }
    match answer {
        Ok(_)
        | Err(OpenError::NotRegular {
            kind:
                EntryKind::NamedPipe
                | EntryKind::Socket
                | EntryKind::Device
                | EntryKind::Link
                | EntryKind::Other,
            ..
        }) => Err(OpenError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(std::io::ErrorKind::NotADirectory, NOT_A_FOLDER),
        }),
        folder_or_io => folder_or_io,
    }
}

/// The error after an open that failed. `named` is the kind that the one question about the
/// path named, `None` when the question failed or named a regular file; `source` is the
/// error of the open. A path that asks for a folder is named only as a folder: the system
/// that opens a file for such a path can answer the question wrongly in the same way.
/// Asks the system nothing.
fn failed_answer(path: &Path, named: Option<EntryKind>, source: std::io::Error) -> OpenError {
    match named {
        Some(kind) if kind == EntryKind::Folder || !asks_for_a_folder(path) => {
            OpenError::NotRegular {
                path: path.to_path_buf(),
                kind,
            }
        }
        _ => OpenError::Io {
            path: path.to_path_buf(),
            source,
        },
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
    use std::ffi::OsStr;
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

    /// The number that both systems give the error "not a directory".
    const NOT_A_DIRECTORY_NUMBER: i32 = 20;

    const ALL_KINDS: [EntryKind; 6] = [
        EntryKind::Folder,
        EntryKind::NamedPipe,
        EntryKind::Socket,
        EntryKind::Device,
        EntryKind::Link,
        EntryKind::Other,
    ];

    fn path_of(bytes: &[u8]) -> PathBuf {
        PathBuf::from(OsStr::from_bytes(bytes))
    }

    /// `t/<rest>`: the path of the folder, a `/` and `rest`, joined as bytes, so that a `/`
    /// or a `.` at the end is kept.
    fn below(t: &Path, rest: &[u8]) -> PathBuf {
        let mut bytes = t.as_os_str().as_bytes().to_vec();
        bytes.push(b'/');
        bytes.extend_from_slice(rest);
        path_of(&bytes)
    }

    /// `==` of two paths does not see a `/` or a `.` at the end, so paths are compared here.
    fn assert_same_bytes(path: &Path, text: &Path) {
        assert_eq!(
            path.as_os_str().as_bytes(),
            text.as_os_str().as_bytes(),
            "the path in the answer for {text:?}"
        );
    }

    /// The error that the function makes itself (F5).
    fn assert_made_refusal(answer: Result<OpenedFile, OpenError>, text: &Path) {
        match answer {
            Err(OpenError::Io { path, source }) => {
                assert_same_bytes(&path, text);
                assert_eq!(source.kind(), std::io::ErrorKind::NotADirectory, "{text:?}");
                assert_eq!(source.raw_os_error(), None, "{text:?}");
                assert_eq!(source.to_string(), NOT_A_FOLDER, "{text:?}");
            }
            other => panic!("{text:?}: {other:?}"),
        }
    }

    fn assert_not_regular(answer: Result<OpenedFile, OpenError>, text: &Path, expected: EntryKind) {
        match answer {
            Err(OpenError::NotRegular { path, kind }) => {
                assert_same_bytes(&path, text);
                assert_eq!(kind, expected, "{text:?}");
            }
            other => panic!("{text:?}: {other:?}"),
        }
    }

    /// An `Io` whose source is the error that was given, with its number.
    fn assert_io_with_number(answer: OpenError, text: &Path, number: i32) {
        match answer {
            OpenError::Io { path, source } => {
                assert_same_bytes(&path, text);
                assert_eq!(source.raw_os_error(), Some(number), "{text:?}");
            }
            other => panic!("{text:?}: {other:?}"),
        }
    }

    // Case 7 of 035 (F2): the text rule, read from the bytes alone.
    #[test]
    fn asks_for_a_folder_reads_the_end_of_the_text() {
        let asking: [&[u8]; 17] = [
            b"/",
            b"//",
            b"a/",
            b"a//",
            b"/a/b/",
            b".",
            b"..",
            b"a/.",
            b"a/..",
            b"/.",
            b"/..",
            b"./",
            b"../",
            b"a/./",
            b"a/../",
            &[0xff, b'/'],
            &[0xff, b'/', b'.'],
        ];
        for bytes in asking {
            let text = path_of(bytes);
            assert!(asks_for_a_folder(&text), "{text:?} asks for a folder");
        }
        let not_asking: [&[u8]; 17] = [
            b"",
            b"a",
            b"/a",
            b"a/b",
            b"./a",
            b"../a",
            b"a/.b",
            b"a/b.",
            b"a/...",
            b"...",
            b".a",
            b"a.",
            b"a/..b",
            b"a/. ",
            b"a/ .",
            &[0xff],
            &[b'a', b'/', 0xff],
        ];
        for bytes in not_asking {
            let text = path_of(bytes);
            assert!(!asks_for_a_folder(&text), "{text:?} asks for no folder");
        }
    }

    // Case 8 of 035 (F3, F5, P1): what a system with the fault gives the function, a handle
    // of a regular file for a path that asks for a folder. The text need not name the file.
    // The last text is not UTF-8: the path in the error is the given one, byte for byte.
    #[test]
    fn opened_answer_refuses_a_regular_file_for_a_path_that_asks_for_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        let t = dir.path();
        let real = below(t, b"real");
        fs::write(&real, b"body").unwrap();
        let texts = [
            below(t, b"l/"),
            below(t, b"real/"),
            below(t, b"real//"),
            below(t, b"real/."),
            below(t, b"real/./"),
            below(t, b"real/.."),
            path_of(b"."),
            path_of(b".."),
            path_of(&[0xff, b'/']),
            below(t, &[0xff, b'/', b'.']),
        ];
        for text in &texts {
            let handle = File::open(&real).unwrap();
            assert_made_refusal(opened_answer(handle, text), text);
        }
    }

    // Case 9 of 035 (F4, F5): a folder handle stays a folder; any other handle that is not
    // a regular file is refused as the regular file is.
    #[test]
    fn opened_answer_names_only_a_folder_for_a_path_that_asks_for_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        let t = dir.path();
        let folders = [
            below(t, b""),
            below(t, b"."),
            below(t, b"x/.."),
            path_of(b"."),
        ];
        for text in &folders {
            let handle = File::open(t).unwrap();
            assert_not_regular(opened_answer(handle, text), text, EntryKind::Folder);
        }
        let devices = [path_of(b"/dev/null/"), below(t, b"n/.")];
        for text in &devices {
            let handle = File::open("/dev/null").unwrap();
            assert_made_refusal(opened_answer(handle, text), text);
        }
    }

    // Case 10 of 035 (F8, F11): for a path that asks for no folder the answer is that of
    // `look`, unchanged.
    #[test]
    fn opened_answer_is_the_look_for_a_path_that_asks_for_no_folder() {
        let dir = tempfile::tempdir().unwrap();
        let t = dir.path();
        let real = below(t, b"real");
        fs::write(&real, b"body").unwrap();
        let names: [&[u8]; 4] = [b"real", b"...", b"a.", b"..c"];
        for name in names {
            let text = below(t, name);
            let handle = File::open(&real).unwrap();
            match opened_answer(handle, &text) {
                Ok(opened) => assert_eq!(opened.size(), 4, "{text:?}"),
                other => panic!("{text:?}: {other:?}"),
            }
        }
        let handle = File::open(t).unwrap();
        assert_not_regular(opened_answer(handle, t), t, EntryKind::Folder);
        let null = path_of(b"/dev/null");
        let handle = File::open(&null).unwrap();
        assert_not_regular(opened_answer(handle, &null), &null, EntryKind::Device);
    }

    // Case 11 of 035 (F7, F8): after an open that failed, a path that asks for a folder is
    // named only as a folder, and every other answer is the error of the open, unchanged.
    #[test]
    fn failed_answer_names_only_a_folder_for_a_path_that_asks_for_a_folder() {
        let asking: [&[u8]; 5] = [b"a/", b"a//", b"a/.", b"a/..", b".."];
        for bytes in asking {
            let text = path_of(bytes);
            let answer = failed_answer(&text, None, std::io::Error::from_raw_os_error(13));
            assert_io_with_number(answer, &text, 13);
            for kind in ALL_KINDS {
                let source = std::io::Error::from_raw_os_error(13);
                let answer = failed_answer(&text, Some(kind), source);
                if kind == EntryKind::Folder {
                    assert_not_regular(Err(answer), &text, EntryKind::Folder);
                } else {
                    assert_io_with_number(answer, &text, 13);
                }
            }
        }
        let name = path_of(b"a");
        let answer = failed_answer(&name, None, std::io::Error::from_raw_os_error(13));
        assert_io_with_number(answer, &name, 13);
        for kind in ALL_KINDS {
            let source = std::io::Error::from_raw_os_error(13);
            assert_not_regular(Err(failed_answer(&name, Some(kind), source)), &name, kind);
        }
    }

    // A row of case 11 of 035 (F7): when the system itself refused the open with "not a
    // directory", the call has that error with its number, not the error that the function
    // makes. A caller tells the two apart by the number.
    #[test]
    fn failed_answer_keeps_a_not_a_directory_error_of_the_system() {
        let asking: [&[u8]; 6] = [b"a/", b"a//", b"a/.", b"a/..", b"..", &[0xff, b'/']];
        let named = std::iter::once(None).chain(
            ALL_KINDS
                .into_iter()
                .filter(|kind| *kind != EntryKind::Folder)
                .map(Some),
        );
        for named in named {
            for bytes in asking {
                let text = path_of(bytes);
                let source = std::io::Error::from_raw_os_error(NOT_A_DIRECTORY_NUMBER);
                assert_eq!(source.kind(), std::io::ErrorKind::NotADirectory);
                match failed_answer(&text, named, source) {
                    OpenError::Io { path, source } => {
                        assert_same_bytes(&path, &text);
                        assert_eq!(source.kind(), std::io::ErrorKind::NotADirectory);
                        assert_eq!(source.raw_os_error(), Some(NOT_A_DIRECTORY_NUMBER));
                        assert_ne!(source.to_string(), NOT_A_FOLDER, "{text:?}, {named:?}");
                    }
                    other => panic!("{text:?}, {named:?}: {other:?}"),
                }
            }
        }
    }

    // Finding 9 of the design review of 035 (L2 of 135; section 16 of 035): a link at the
    // last part whose own text ends in `/` does not ask for a folder by the text of the
    // path, and with `Refuse` the system does not follow it.
    #[test]
    fn a_link_whose_own_text_ends_in_a_slash_is_refused_as_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let t = dir.path();
        let real = below(t, b"real");
        fs::write(&real, b"body").unwrap();
        std::os::unix::fs::symlink(&real, below(t, b"l")).unwrap();
        let ls = below(t, b"ls");
        std::os::unix::fs::symlink("l/", &ls).unwrap();
        assert_eq!(fs::read_link(&ls).unwrap().as_os_str().as_bytes(), b"l/");

        assert_not_regular(open_regular(&ls, LastLink::Refuse), &ls, EntryKind::Link);
    }
}
