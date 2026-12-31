//! The Linux way to change the mode of an entry that a handle holds, written against a folder
//! that is given to it: plain `std` code with no foreign call, so its tests run on macOS too.
//! On a real system the folder is the process folder of the system.

use std::fs::{self, File, Permissions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::SocketModeFailure;

/// Sets the mode of the entry that `handle` holds, through the name of the handle below
/// `proc_root`: `<proc_root>/self/fd/<n>`.
///
/// An error that says that this name is not there, of the kind `NotFound` or `NotADirectory`,
/// means that the process sees no process folder and is `NoProc`. Every other error is `Io`.
/// `std` repeats a call that a signal interrupted.
pub(super) fn set_mode(
    proc_root: &Path,
    handle: &File,
    mode: u32,
) -> Result<(), SocketModeFailure> {
    let name = proc_root
        .join("self")
        .join("fd")
        .join(handle.as_raw_fd().to_string());
    match fs::set_permissions(&name, Permissions::from_mode(mode)) {
        Ok(()) => Ok(()),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Err(SocketModeFailure::NoProc(error))
        }
        Err(error) => Err(SocketModeFailure::Io(error)),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{MetadataExt, symlink};
    use std::os::unix::net::UnixListener;

    use super::*;

    /// A temporary folder with a short path, for the path of a socket.
    fn short_dir() -> tempfile::TempDir {
        tempfile::tempdir_in("/tmp").unwrap()
    }

    fn mode_of(path: &Path) -> u32 {
        fs::symlink_metadata(path).unwrap().mode() & 0o7777
    }

    /// The mode that the file of `open_file` is given.
    const HANDLE_FILE_MODE: u32 = 0o644;

    /// A file that the test has open, to have a descriptor with a number. Its mode is set
    /// here and read back, so that it does not depend on the mode mask of the process.
    fn open_file(dir: &Path) -> File {
        let path = dir.join("h");
        fs::write(&path, b"h").unwrap();
        fs::set_permissions(&path, Permissions::from_mode(HANDLE_FILE_MODE)).unwrap();
        assert_eq!(mode_of(&path), HANDLE_FILE_MODE);
        File::open(path).unwrap()
    }

    // Case 27 (R4): the path that is changed is `<root>/self/fd/<n>` of the handle.
    #[test]
    fn the_mode_is_changed_through_the_name_of_the_handle_below_the_root() {
        let dir = short_dir();
        let socket = dir.path().join("s");
        let _listener = UnixListener::bind(&socket).unwrap();
        fs::set_permissions(&socket, Permissions::from_mode(0o755)).unwrap();
        assert_eq!(mode_of(&socket), 0o755);

        let handle = open_file(dir.path());
        let root = dir.path().join("root");
        let fd_dir = root.join("self").join("fd");
        fs::create_dir_all(&fd_dir).unwrap();
        symlink(&socket, fd_dir.join(handle.as_raw_fd().to_string())).unwrap();

        match set_mode(&root, &handle, 0o600) {
            Ok(()) => {}
            Err(failure) => panic!("the change failed: {failure:?}"),
        }
        assert_eq!(mode_of(&socket), 0o600);
        // The file behind the handle itself was not what the root named, and is untouched.
        assert_eq!(handle.metadata().unwrap().mode() & 0o7777, HANDLE_FILE_MODE);
    }

    // Case 28 (R4, E3): a root that has no name for the handle is `NoProc`.
    #[test]
    fn a_root_without_the_name_of_the_handle_is_no_proc() {
        let dir = short_dir();
        let handle = open_file(dir.path());

        let missing = dir.path().join("missing");
        let empty = dir.path().join("empty");
        fs::create_dir(&empty).unwrap();
        let no_entry = dir.path().join("noentry");
        fs::create_dir_all(no_entry.join("self").join("fd")).unwrap();

        for root in [&missing, &empty, &no_entry] {
            match set_mode(root, &handle, 0o600) {
                Err(SocketModeFailure::NoProc(error)) => {
                    assert_eq!(error.kind(), io::ErrorKind::NotFound, "{}", root.display());
                }
                other => panic!("{} gave {other:?}", root.display()),
            }
        }
    }

    // Case 29 (R4, E3, E2): a file in the place of a folder is `NoProc` too; an error that
    // does not say that the process folder is missing stays `Io`.
    #[test]
    fn a_file_in_the_way_is_no_proc_and_another_error_stays_io() {
        let dir = short_dir();
        let handle = open_file(dir.path());
        let number = handle.as_raw_fd().to_string();

        let file_root = dir.path().join("a");
        fs::create_dir(&file_root).unwrap();
        fs::write(file_root.join("self"), b"x").unwrap();
        match set_mode(&file_root, &handle, 0o600) {
            Err(SocketModeFailure::NoProc(error)) => {
                assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
            }
            other => panic!("a file in the place of self gave {other:?}"),
        }

        let loop_root = dir.path().join("b");
        let fd_dir = loop_root.join("self").join("fd");
        fs::create_dir_all(&fd_dir).unwrap();
        let name = fd_dir.join(&number);
        symlink(&name, &name).unwrap();
        let expected = fs::metadata(&name).unwrap_err().raw_os_error();
        assert!(expected.is_some(), "the circle of links has no number");
        match set_mode(&loop_root, &handle, 0o600) {
            Err(SocketModeFailure::Io(error)) => assert_eq!(error.raw_os_error(), expected),
            other => panic!("a circle of links gave {other:?}"),
        }
    }
}
