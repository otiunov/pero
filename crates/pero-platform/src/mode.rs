//! The mode of a socket file, set without following a symbolic link.
//!
//! This file checks the mode, answers a path that asks for a folder by itself, and turns the
//! failure of the system part into the public error. How the entry is judged and changed
//! differs by system and lives in `crate::sys`.

use std::fs::FileType;
use std::io;
use std::path::{Path, PathBuf};

use crate::open::{EntryKind, NOT_A_FOLDER, asks_for_a_folder};
use crate::sys::{self, SocketModeFailure};

/// The nine permission bits, which are all that a mode of a socket file may hold.
const PERMISSION_BITS: u32 = 0o777;

/// Why [`set_socket_mode`] did not set the mode.
///
/// Whatever the value, the call changed no mode: every way to an error ends before the change
/// or is a change that the system refused.
#[derive(Debug, thiserror::Error)]
pub enum SocketModeError {
    /// The mode has a bit beyond the nine permission bits. The system was not asked.
    #[error("cannot set the mode {mode:#o} on the socket {}: a mode holds only the nine permission bits", path.display())]
    Mode {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The mode that was given, unchanged.
        mode: u32,
    },
    /// The path names a regular file.
    #[error("{} is a regular file, not a socket", path.display())]
    RegularFile {
        /// The path that was given, unchanged.
        path: PathBuf,
    },
    /// The path names something that is neither a socket nor a regular file.
    #[error("{} is {kind}, not a socket", path.display())]
    NotASocket {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// What the path names. Never `EntryKind::Socket`.
        kind: EntryKind,
    },
    /// On Linux only: the path names a socket, and its mode cannot be changed because the
    /// process sees no `/proc`.
    #[error("cannot change the mode of the socket {}: /proc is not available", path.display())]
    NoProc {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the change.
        #[source]
        source: std::io::Error,
    },
    /// On macOS only: the path names a socket, and its mode cannot be changed because the
    /// system does not find the volume of the socket by number, through `/.vol`. Nothing was
    /// changed. The way out is another place for the socket: a local APFS volume answers by
    /// number.
    #[error("cannot change the mode of the socket {}: /.vol is not available for its volume", path.display())]
    NoVol {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the change.
        #[source]
        source: std::io::Error,
    },
    /// The system refused the look at the entry or the change of its mode. On macOS an error
    /// of the kind `NotFound` from the change says that the socket which the look saw is not
    /// found any more: it was removed, or its only name was given to another entry. On a
    /// volume that is not APFS, seen on HFS+, the answer can also come for a socket that still
    /// has a name, while another name of it is being replaced or moved. Nothing was changed.
    ///
    /// The value is also the answer for a path that asks for a folder and names something
    /// that is not one: the source is then an error that the function makes itself, of the
    /// kind `NotADirectory` and without a number of the system. Nothing was changed.
    #[error("cannot change the mode of the socket {}", path.display())]
    Io {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the call that failed, or the error that the function makes for a
        /// path that asks for a folder and names something that is not one.
        #[source]
        source: std::io::Error,
    },
}

/// Sets the mode of the socket file at `path` to `mode`, without following a symbolic link at
/// the last component of the path.
///
/// **What is changed.** Only a socket, with or without a listener. Its mode becomes exactly
/// `mode`: the set-user-id, set-group-id and sticky bits are cleared. The socket is not
/// opened, nothing is connected to it, and its owner, its group and its folder are left
/// alone. A regular file is refused with [`SocketModeError::RegularFile`]; a folder, a named
/// pipe, a device and anything else with [`SocketModeError::NotASocket`] and its kind, and
/// none of them is opened.
///
/// **Links.** A symbolic link at the last component is refused, with
/// [`SocketModeError::NotASocket`] and [`EntryKind::Link`], and is never followed: what it
/// leads to is never changed, whatever is put in the place of the entry during the call.
/// Symbolic links in the folders above the last component are followed by the system, as are
/// `.` and `..`; a path that ends in `/` or `/.` does not have the link as its last
/// component. The path is given to the system as it is.
///
/// **A path that asks for a folder** changes no mode, on either system and whatever the
/// system answers for it. A path asks for a folder when it ends in `/`, or when its last part
/// is `.` or `..`. The function then asks the system one question about the path and changes
/// nothing: a folder is refused with [`SocketModeError::NotASocket`] and
/// [`EntryKind::Folder`], a question that fails with its error, and everything else that the
/// question names, a socket included, with a [`SocketModeError::Io`] of the kind
/// `NotADirectory` that the function makes itself and that carries no number of the system.
/// The refusal does not rest on the system. One release of macOS was seen to answer the
/// question about a path that ends in `/` behind a symbolic link to a regular file with that
/// file, where a system has to refuse. Had it answered so for a link to a socket, a function
/// that trusted the answer would have given that socket the mode.
///
/// **The mode.** `mode` is the nine permission bits. A value with any other bit is refused
/// with [`SocketModeError::Mode`] before the system is asked.
///
/// **On Linux** the entry is held by a handle that opens nothing, the handle is asked for its
/// kind, and the mode is changed through that handle, by its name in `/proc/self/fd`. So the
/// kind and the change are those of one entry, whatever the path comes to name meanwhile.
/// The process must see `/proc`; without it the call fails with [`SocketModeError::NoProc`].
///
/// **On macOS** there is no handle on a socket file. One look at the path, which follows no
/// link, gives the kind and the number of an entry, and the change then goes to the entry
/// with that number on its volume, through `/.vol`, and not to the path. An entry that takes
/// the name after the look does not get the mode by taking the name: the change reaches the
/// socket that was judged, under whatever name it has by then, or finds nothing and fails
/// with [`SocketModeError::Io`] of the kind `NotFound`. That nothing but the judged socket
/// gets the mode was so in every measurement. It is a measurement and not a promise of the
/// system: the system turns the number into the path that the socket has at that moment and
/// then looks that path up, and an entry that is put under that very path between these two
/// steps of the one call would get the mode. The function does not look at where the socket
/// lies. That place is the caller's, and on macOS it depends on it whether another user
/// could use what the measurement leaves open: only who may rename an entry on the path that
/// the system builds for the socket could. [`SocketModeError::NoVol`] says that the system
/// does not find the volume of the socket by number at all; nothing is changed then, and the
/// socket has to lie elsewhere, such as on a local APFS volume.
///
/// **What the answer says.** `Ok(())` says that a socket which the path named during the
/// call has the mode. It does not say that the path still names that socket afterwards; a
/// caller that needs to know looks itself. After an `Err` no mode was changed.
///
/// The function does not wait for another process and starts none, makes a fixed number of
/// calls to the system and keeps nothing open after it returns.
pub fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError> {
    set_with(path, mode, |path| {
        std::fs::symlink_metadata(path).map(|seen| seen.file_type())
    })
}

/// [`set_socket_mode`] with the question about a path that asks for a folder given as `look`.
/// The mode is checked first. A path that asks for a folder is asked about once, with `look`,
/// and is answered by [`folder_answer`]: the system part, which changes a mode, is never
/// called for it. Every other path goes to the system part as it is, and `look` is not called.
fn set_with(
    path: &Path,
    mode: u32,
    look: impl FnOnce(&Path) -> io::Result<FileType>,
) -> Result<(), SocketModeError> {
    if mode & !PERMISSION_BITS != 0 {
        return Err(SocketModeError::Mode {
            path: path.to_path_buf(),
            mode,
        });
    }
    if asks_for_a_folder(path) {
        return Err(folder_answer(path, look(path)));
    }
    sys::set_socket_mode(path, mode).map_err(|failure| error_of(path, failure))
}

/// The error for a path that asks for a folder, from what the one question about it named: a
/// folder is `NotASocket` with the kind `Folder`, a question that failed is `Io` with its
/// error, and anything else is the `Io` that the function makes itself. Asks the system
/// nothing.
fn folder_answer(path: &Path, seen: io::Result<FileType>) -> SocketModeError {
    let path = path.to_path_buf();
    match seen {
        Ok(file_type) if file_type.is_dir() => SocketModeError::NotASocket {
            path,
            kind: EntryKind::Folder,
        },
        Ok(_) => SocketModeError::Io {
            path,
            source: io::Error::new(io::ErrorKind::NotADirectory, NOT_A_FOLDER),
        },
        Err(source) => SocketModeError::Io { path, source },
    }
}

/// The public error for a failure of the system part, with the path that was given.
fn error_of(path: &Path, failure: SocketModeFailure) -> SocketModeError {
    let path = path.to_path_buf();
    match failure {
        SocketModeFailure::Io(source) => SocketModeError::Io { path, source },
        SocketModeFailure::NoProc(source) => SocketModeError::NoProc { path, source },
        SocketModeFailure::NoVol(source) => SocketModeError::NoVol { path, source },
        SocketModeFailure::NotASocket(file_type) if file_type.is_file() => {
            SocketModeError::RegularFile { path }
        }
        SocketModeFailure::NotASocket(file_type) => SocketModeError::NotASocket {
            path,
            kind: EntryKind::of(file_type),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::ffi::OsStr;
    use std::fs;
    use std::io;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
    use std::os::unix::net::UnixListener;

    use super::*;

    fn denied() -> io::Error {
        io::Error::from(io::ErrorKind::PermissionDenied)
    }

    // Case 30 (R1, E1, K2, K3): a failure of the system part becomes the error of its name.
    #[test]
    fn a_failure_of_the_system_part_becomes_the_error_of_its_own_name_with_the_path() {
        let given = Path::new("/a/b");

        match error_of(given, SocketModeFailure::Io(denied())) {
            SocketModeError::Io { path, source } => {
                assert_eq!(path.as_os_str(), given.as_os_str());
                assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
            }
            other => panic!("Io became {other:?}"),
        }
        match error_of(given, SocketModeFailure::NoProc(denied())) {
            SocketModeError::NoProc { path, source } => {
                assert_eq!(path.as_os_str(), given.as_os_str());
                assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
            }
            other => panic!("NoProc became {other:?}"),
        }
        match error_of(given, SocketModeFailure::NoVol(denied())) {
            SocketModeError::NoVol { path, source } => {
                assert_eq!(path.as_os_str(), given.as_os_str());
                assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
            }
            other => panic!("NoVol became {other:?}"),
        }

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("f");
        let folder = dir.path().join("d");
        let link = dir.path().join("l");
        fs::write(&file, b"x").unwrap();
        fs::create_dir(&folder).unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let type_of = |path: &Path| fs::symlink_metadata(path).unwrap().file_type();

        match error_of(given, SocketModeFailure::NotASocket(type_of(&file))) {
            SocketModeError::RegularFile { path } => {
                assert_eq!(path.as_os_str(), given.as_os_str());
            }
            other => panic!("a regular file became {other:?}"),
        }
        match error_of(given, SocketModeFailure::NotASocket(type_of(&folder))) {
            SocketModeError::NotASocket { path, kind } => {
                assert_eq!(path.as_os_str(), given.as_os_str());
                assert_eq!(kind, EntryKind::Folder);
            }
            other => panic!("a folder became {other:?}"),
        }
        match error_of(given, SocketModeFailure::NotASocket(type_of(&link))) {
            SocketModeError::NotASocket { path, kind } => {
                assert_eq!(path.as_os_str(), given.as_os_str());
                assert_eq!(kind, EntryKind::Link);
            }
            other => panic!("a link became {other:?}"),
        }
    }

    // B1, M1, without the system: a mode beyond the nine bits is refused for a path that
    // names nothing, and the nine bits themselves are not.
    #[test]
    fn a_mode_beyond_the_nine_bits_is_refused_before_the_system_is_asked() {
        let dir = tempfile::tempdir().unwrap();
        let nothing = dir.path().join("nothing");
        for mode in [0o1000, 0o7777, 0o100_600, 600, u32::MAX] {
            match set_socket_mode(&nothing, mode) {
                Err(SocketModeError::Mode { path, mode: kept }) => {
                    assert_eq!(path.as_os_str(), nothing.as_os_str());
                    assert_eq!(kept, mode);
                }
                other => panic!("the mode {mode:#o} gave {other:?}"),
            }
        }
        for mode in [0o000, 0o600, 0o777] {
            match set_socket_mode(&nothing, mode) {
                Err(SocketModeError::Io { source, .. }) => {
                    assert_eq!(source.kind(), io::ErrorKind::NotFound);
                }
                other => panic!("the mode {mode:#o} gave {other:?}"),
            }
        }
    }

    // The unit cases 7 to 11 of 037: a path that asks for a folder changes no mode.

    /// A temporary folder whose path leaves room for the name of a socket: a socket path has
    /// a limit of about 104 bytes.
    fn short_tempdir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        if dir.path().as_os_str().len() <= 80 {
            return dir;
        }
        drop(dir);
        let dir = tempfile::tempdir_in("/tmp").unwrap();
        let length = dir.path().as_os_str().len();
        assert!(length <= 80, "the temporary folder has {length} bytes");
        dir
    }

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

    /// A socket file with the mode `0o755`, which is read back.
    fn sock(path: &Path) {
        drop(UnixListener::bind(path).unwrap());
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(mode_of(path), 0o755, "the volume does not keep modes");
    }

    fn mode_of(path: &Path) -> u32 {
        fs::symlink_metadata(path).unwrap().mode() & 0o7777
    }

    fn type_of(path: &Path) -> FileType {
        fs::symlink_metadata(path).unwrap().file_type()
    }

    /// `==` of two paths does not see a `/` or a `.` at the end, so the bytes are compared.
    fn assert_same_bytes(path: &Path, text: &Path) {
        assert_eq!(
            path.as_os_str().as_bytes(),
            text.as_os_str().as_bytes(),
            "the path in the answer for {text:?}"
        );
    }

    /// The `Io` that the function makes itself: the kind `NotADirectory`, no number of the
    /// system, the fixed text.
    fn assert_made_io(answer: SocketModeError, text: &Path) {
        match answer {
            SocketModeError::Io { path, source } => {
                assert_same_bytes(&path, text);
                assert_eq!(source.kind(), io::ErrorKind::NotADirectory, "{text:?}");
                assert_eq!(source.raw_os_error(), None, "{text:?}");
                assert_eq!(source.to_string(), NOT_A_FOLDER, "{text:?}");
            }
            other => panic!("{text:?}: {other:?}"),
        }
    }

    fn assert_kind(answer: SocketModeError, text: &Path, expected: EntryKind) {
        match answer {
            SocketModeError::NotASocket { path, kind } => {
                assert_same_bytes(&path, text);
                assert_eq!(kind, expected, "{text:?}");
            }
            other => panic!("{text:?}: {other:?}"),
        }
    }

    fn error_of_call(answer: Result<(), SocketModeError>, text: &Path) -> SocketModeError {
        match answer {
            Err(error) => error,
            Ok(()) => panic!("{text:?}: Ok(())"),
        }
    }

    // Case 7 of 037 (G6, G7, G8, G9, G12, G13): the three answers for a path that asks for a
    // folder, from what the question named. The texts need not name the entries.
    #[test]
    fn case_7_folder_answer_names_a_folder_keeps_a_failed_question_and_refuses_the_rest() {
        let dir = short_tempdir();
        let t = dir.path();
        sock(&below(t, b"s"));
        fs::write(below(t, b"f"), b"body").unwrap();
        fs::create_dir(below(t, b"d")).unwrap();
        std::os::unix::fs::symlink(below(t, b"s"), below(t, b"l")).unwrap();
        let socket = type_of(&below(t, b"s"));
        let file = type_of(&below(t, b"f"));
        let link = type_of(&below(t, b"l"));
        let folder = type_of(&below(t, b"d"));
        assert!(socket.is_socket() && file.is_file() && link.is_symlink() && folder.is_dir());

        let texts: [&[u8]; 6] = [b"a/", b"a//", b"a/.", b"a/..", b"..", &[0xff, b'/']];
        for bytes in texts {
            let text = path_of(bytes);
            for seen in [socket, file, link] {
                assert_made_io(folder_answer(&text, Ok(seen)), &text);
            }
            assert_kind(folder_answer(&text, Ok(folder)), &text, EntryKind::Folder);
            // 2, 13 and 20: nothing there, no right, not a folder, as both systems number
            // them. The error of the question stays as it is, with its number.
            for number in [2, 13, 20] {
                let failed = Err(io::Error::from_raw_os_error(number));
                match folder_answer(&text, failed) {
                    SocketModeError::Io { path, source } => {
                        assert_same_bytes(&path, &text);
                        assert_eq!(source.raw_os_error(), Some(number), "{text:?}");
                        assert_ne!(source.to_string(), NOT_A_FOLDER, "{text:?}");
                    }
                    other => panic!("{text:?}, {number}: {other:?}"),
                }
            }
        }
    }

    // Case 8 of 037 (G4, G5, G8, G11 (b), G12, G13; P1): what a system with the fault gives
    // the function, a question that names a socket for a path that asks for a folder. No mode
    // is changed, and the question is asked once, with the path as it was given.
    #[test]
    fn case_8_a_path_that_asks_for_a_folder_changes_no_mode_when_the_question_names_a_socket() {
        let dir = short_tempdir();
        let t = dir.path();
        let s = below(t, b"s");
        sock(&s);
        std::os::unix::fs::symlink(&s, below(t, b"ls")).unwrap();
        fs::create_dir(below(t, b"d")).unwrap();
        let socket = type_of(&s);
        let folder = type_of(&below(t, b"d"));

        // (a)
        let rests: [&[u8]; 8] = [
            b"s/", b"s//", b"s/.", b"s/./", b"s/..", b"ls/", b"ls//", b"ls/.",
        ];
        for rest in rests {
            let text = below(t, rest);
            let asked = Cell::new(0);
            let answer = set_with(&text, 0o600, |path| {
                asked.set(asked.get() + 1);
                assert_same_bytes(path, &text);
                Ok(socket)
            });
            assert_made_io(error_of_call(answer, &text), &text);
            assert_eq!(asked.get(), 1, "the question was asked once for {text:?}");
            assert_eq!(mode_of(&s), 0o755, "the mode of the socket after {text:?}");
        }

        // (b) The whole paths of dots and slashes, with questions that ask nothing.
        let wholes: [&[u8]; 8] = [b"/", b"//", b".", b"..", b"./", b"../", b"/.", b"/.."];
        for bytes in wholes {
            let text = path_of(bytes);
            let asked = Cell::new(0);
            let answer = set_with(&text, 0o600, |path| {
                asked.set(asked.get() + 1);
                assert_same_bytes(path, &text);
                Ok(folder)
            });
            assert_kind(error_of_call(answer, &text), &text, EntryKind::Folder);
            assert_eq!(asked.get(), 1, "the question was asked once for {text:?}");

            let asked = Cell::new(0);
            let answer = set_with(&text, 0o600, |_| {
                asked.set(asked.get() + 1);
                Ok(socket)
            });
            assert_made_io(error_of_call(answer, &text), &text);
            assert_eq!(asked.get(), 1, "the question was asked once for {text:?}");
        }
    }

    // Case 9 of 037 (G3): the mode is judged before the path, and the question is not asked.
    #[test]
    fn case_9_the_mode_is_judged_before_a_path_that_asks_for_a_folder() {
        let dir = short_tempdir();
        let t = dir.path();
        let s = below(t, b"s");
        sock(&s);
        std::os::unix::fs::symlink(&s, below(t, b"ls")).unwrap();
        let socket = type_of(&s);

        let asked = Cell::new(0);
        let calls = [
            (below(t, b"ls/"), 0o1000),
            (below(t, b"ls/"), 0o7777),
            (below(t, b"ls/"), u32::MAX),
            (path_of(b"/"), 0o1000),
        ];
        for (text, mode) in &calls {
            let answer = set_with(text, *mode, |_| {
                asked.set(asked.get() + 1);
                Ok(socket)
            });
            match answer {
                Err(SocketModeError::Mode { path, mode: kept }) => {
                    assert_same_bytes(&path, text);
                    assert_eq!(kept, *mode);
                }
                other => panic!("{text:?}, {mode:#o}: {other:?}"),
            }
        }
        assert_eq!(asked.get(), 0, "the question was asked");
        assert_eq!(mode_of(&s), 0o755);
    }

    // Case 10 of 037 (G10, G13): a path that asks for no folder goes to the system part, and
    // the question is not asked for it.
    #[test]
    fn case_10_a_path_that_asks_for_no_folder_goes_to_the_system_part_without_the_question() {
        let dir = short_tempdir();
        let t = dir.path();
        let s = below(t, b"s");
        let dotted = below(t, b"d..");
        let ls = below(t, b"ls");
        let nothing = below(t, b"nothing");
        sock(&s);
        sock(&dotted);
        std::os::unix::fs::symlink(&s, &ls).unwrap();

        let asked = Cell::new(0);
        let look = |_: &Path| -> io::Result<FileType> {
            asked.set(asked.get() + 1);
            Err(io::Error::from_raw_os_error(5))
        };

        for socket in [&s, &dotted] {
            match set_with(socket, 0o640, look) {
                Ok(()) => assert_eq!(mode_of(socket), 0o640, "{socket:?}"),
                other => panic!("{socket:?}: {other:?}"),
            }
        }
        let answer = set_with(&ls, 0o600, look);
        assert_kind(error_of_call(answer, &ls), &ls, EntryKind::Link);
        match set_with(&nothing, 0o600, look) {
            Err(SocketModeError::Io { path, source }) => {
                assert_same_bytes(&path, &nothing);
                assert_eq!(source.kind(), io::ErrorKind::NotFound);
            }
            other => panic!("{nothing:?}: {other:?}"),
        }
        assert_eq!(asked.get(), 0, "the question was asked");
        assert_eq!(mode_of(&s), 0o640);
    }

    // Case 11 of 037 (G5, G6, G7, G11, G12; V6): the public function with the real question.
    // Of an `Io` only the kind is compared: a system that names the entry gives the made
    // error where another gives its own.
    #[test]
    fn case_11_the_public_function_answers_a_path_that_asks_for_a_folder() {
        let dir = short_tempdir();
        let t = dir.path();
        let s = below(t, b"s");
        sock(&s);
        fs::create_dir(below(t, b"d")).unwrap();
        std::os::unix::fs::symlink(&s, below(t, b"ls")).unwrap();
        std::os::unix::fs::symlink(below(t, b"d"), below(t, b"ld")).unwrap();

        let folders: [&[u8]; 4] = [b"d/", b"d/.", b"ld/", b"ld/."];
        for rest in folders {
            let text = below(t, rest);
            let answer = set_socket_mode(&text, 0o600);
            assert_kind(error_of_call(answer, &text), &text, EntryKind::Folder);
        }

        let mut nul = s.as_os_str().as_bytes().to_vec();
        nul.extend_from_slice(&[0, b'/']);
        let rows = [
            (below(t, b"s/"), io::ErrorKind::NotADirectory),
            (below(t, b"s/."), io::ErrorKind::NotADirectory),
            (below(t, b"ls/"), io::ErrorKind::NotADirectory),
            (below(t, b"ls/."), io::ErrorKind::NotADirectory),
            (below(t, b"nothing/"), io::ErrorKind::NotFound),
            (below(t, b"nothing/."), io::ErrorKind::NotFound),
            (path_of(&nul), io::ErrorKind::InvalidInput),
        ];
        for (text, kind) in &rows {
            match set_socket_mode(text, 0o600) {
                Err(SocketModeError::Io { path, source }) => {
                    assert_same_bytes(&path, text);
                    assert_eq!(source.kind(), *kind, "{text:?}");
                    if *kind == io::ErrorKind::InvalidInput {
                        assert_eq!(source.raw_os_error(), None, "{text:?}");
                    }
                }
                other => panic!("{text:?}: {other:?}"),
            }
        }
        assert_eq!(mode_of(&s), 0o755);
    }
}
