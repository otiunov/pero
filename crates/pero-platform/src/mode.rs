//! The mode of a socket file, set without following a symbolic link.
//!
//! This file checks the mode and turns the failure of the system part into the public error.
//! How the entry is judged and changed differs by system and lives in `crate::sys`.

use std::path::{Path, PathBuf};

use crate::open::EntryKind;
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
    #[error("cannot change the mode of the socket {}", path.display())]
    Io {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the call that failed.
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
    if mode & !PERMISSION_BITS != 0 {
        return Err(SocketModeError::Mode {
            path: path.to_path_buf(),
            mode,
        });
    }
    sys::set_socket_mode(path, mode).map_err(|failure| error_of(path, failure))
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
    use std::fs;
    use std::io;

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
}
