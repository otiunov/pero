//! What is different on macOS: the start of a process comes from `proc_pidinfo`, the group
//! list holds signed integers, and the members of a process group come from the list that the
//! system keeps of the group. The mode of a socket file is changed by the number of the entry,
//! because this system has no handle on a socket file.

use std::ffi::CString;
use std::fs::File;
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::Path;

use crate::group::{Membership, ProcessGroupError};
use crate::os::Platform;
use crate::process::{Pid, ProcessError, ProcessStart};

use super::SocketModeFailure;
use super::group_list::{self, ListBuffer, ListCall};

pub(super) const PLATFORM: Platform = Platform::Macos;

/// The type of one entry of the group list of `getgrouplist`, and of its primary group.
pub(super) type GroupListEntry = libc::c_int;

/// A group id as `getgrouplist` takes it: the same 32 bits, read as a signed number.
pub(super) fn group_list_entry(gid: u32) -> GroupListEntry {
    GroupListEntry::from_ne_bytes(gid.to_ne_bytes())
}

/// The group id of one entry of the group list: the same 32 bits, read as an unsigned number.
pub(super) fn gid_of_entry(entry: GroupListEntry) -> u32 {
    u32::from_ne_bytes(entry.to_ne_bytes())
}

pub(super) fn process_start(pid: Pid) -> Result<Option<ProcessStart>, ProcessError> {
    let os_error = |source: io::Error| ProcessError::Os { pid, source };
    let raw = libc::c_int::try_from(pid.get())
        .map_err(|error| os_error(io::Error::new(io::ErrorKind::InvalidInput, error)))?;
    let size = libc::c_int::try_from(size_of::<libc::proc_bsdinfo>())
        .map_err(|error| os_error(io::Error::new(io::ErrorKind::InvalidInput, error)))?;

    // All bits zero is a valid `proc_bsdinfo`: it holds only integers and arrays of them.
    let mut info = MaybeUninit::<libc::proc_bsdinfo>::zeroed();
    // SAFETY: the pointer and the size describe memory for one `proc_bsdinfo` that the call
    // may write: the local value above, which lives until the call has returned.
    #[allow(unsafe_code)]
    let written = unsafe {
        libc::proc_pidinfo(
            raw,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        )
    };
    if written != size {
        // The error is in `errno` and is taken directly after the call.
        let error = io::Error::last_os_error();
        if written > 0 {
            return Err(os_error(io::Error::other(format!(
                "the system wrote {written} of {size} bytes"
            ))));
        }
        return match error.raw_os_error() {
            Some(libc::ESRCH) => Ok(None),
            Some(libc::EPERM) => Err(ProcessError::NotPermitted { pid }),
            _ => Err(os_error(error)),
        };
    }
    // SAFETY: the return value equals the size of the structure, and only then has the system
    // written all of it. The memory was zeroed before the call, and every bit pattern is a
    // valid value of this structure of integers.
    #[allow(unsafe_code)]
    let info = unsafe { info.assume_init() };

    // A process that has ended and only waits to be collected is not running.
    if info.pbi_status == libc::SZOMB {
        return Ok(None);
    }
    let micros = info
        .pbi_start_tvsec
        .saturating_mul(1_000_000)
        .saturating_add(info.pbi_start_tvusec);
    format!("macos:{micros}")
        .parse::<ProcessStart>()
        .map(Some)
        .map_err(|error| os_error(io::Error::new(io::ErrorKind::InvalidData, error)))
}

// The status of an ended process is written by hand in `group_list.rs`, which is compiled for
// the tests on Linux too. The two numbers cannot drift apart without a build that fails here.
const _: () = assert!(group_list::STATUS_ENDED == libc::SZOMB);

/// The list of one round of a look at a process group: the ids that the system lists for the
/// group. Nothing is checked before the first list on this system.
pub(super) fn list_group(group: Pid, _first: bool) -> Result<Vec<Pid>, ProcessGroupError> {
    let os_error = |source: io::Error| ProcessGroupError::Os { group, source };
    let raw = libc::pid_t::try_from(group.get())
        .map_err(|error| os_error(io::Error::new(io::ErrorKind::InvalidInput, error)))?;
    group_list::list_ids(|buffer| list_call(raw, buffer)).map_err(os_error)
}

/// One call of `proc_listpgrppids` with this buffer: its return value, and `errno` as it is
/// directly after the call, having been cleared directly before it. The call reports a
/// failure as 0, which is also its answer for an empty group, so only `errno` tells them
/// apart.
fn list_call(group: libc::pid_t, buffer: &mut ListBuffer) -> ListCall {
    // Everything the call needs is ready before `errno` is cleared, so that nothing runs
    // between the clearing, the call and the reading of `errno`.
    let bytes: libc::c_int = buffer.bytes();
    let pointer: *mut libc::c_void = buffer.entries_mut().as_mut_ptr().cast();
    // SAFETY: `__error` takes nothing and returns the address of the `errno` of the calling
    // thread, which is valid for as long as that thread lives. One `c_int`, the value 0, is
    // written through the pointer at once, in this block; the pointer is not kept and not
    // read. There is no other way to clear `errno`.
    #[allow(unsafe_code)]
    unsafe {
        *libc::__error() = 0;
    }
    // SAFETY: the first argument is an integer. The pointer and the size describe the one
    // buffer of `buffer`: entries of 32 bits, all zero, which lives until the call has
    // returned; `bytes` is the length of that buffer in bytes, which `ListBuffer` computes
    // from its number of entries where it is made and which fits a `c_int`. Only the return
    // value is read here; the entries are read afterwards from the buffer as a slice, and no
    // more of them than the buffer has.
    #[allow(unsafe_code)]
    let returned = unsafe { libc::proc_listpgrppids(group, pointer, bytes) };
    let errno = io::Error::last_os_error().raw_os_error().unwrap_or(0);
    ListCall { returned, errno }
}

/// What the system says about process `pid`, which it listed for the process group `group`.
pub(super) fn examine_group_process(pid: Pid, group: Pid) -> Result<Membership, ProcessGroupError> {
    let os_error = |source: io::Error| ProcessGroupError::Os { group, source };
    let raw = libc::c_int::try_from(pid.get())
        .map_err(|error| os_error(io::Error::new(io::ErrorKind::InvalidInput, error)))?;
    let structure_bytes = size_of::<libc::proc_bsdshortinfo>();
    let size = libc::c_int::try_from(structure_bytes)
        .map_err(|error| os_error(io::Error::new(io::ErrorKind::InvalidInput, error)))?;

    // All bits zero is a valid `proc_bsdshortinfo`: it holds only integers and an array of
    // them.
    let mut info = MaybeUninit::<libc::proc_bsdshortinfo>::zeroed();
    // SAFETY: the first three arguments are integers, and `arg` is 0. The pointer and the
    // size describe memory for one `proc_bsdshortinfo` that the call may write: the local
    // value above, zeroed before the call, which lives until the call has returned.
    #[allow(unsafe_code)]
    let written = unsafe {
        libc::proc_pidinfo(
            raw,
            libc::PROC_PIDT_SHORTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        )
    };
    // The error is in `errno` and is taken directly after the call. It counts only when the
    // return value is 0 or less.
    let errno = io::Error::last_os_error().raw_os_error().unwrap_or(0);
    let (group_of_process, status) = if written == size {
        // SAFETY: the return value equals the size of the structure, and only then has the
        // system written all of it. The memory was zeroed before the call, and every bit
        // pattern is a valid value of this structure of integers.
        #[allow(unsafe_code)]
        let info = unsafe { info.assume_init() };
        (info.pbsi_pgid, info.pbsi_status)
    } else {
        // Nothing is read of a description that was not written whole; the class then rests
        // on the return value and on `errno` alone.
        (0, 0)
    };
    group_list::class_of(
        written,
        structure_bytes,
        group_of_process,
        status,
        errno,
        group.get(),
    )
    .map_err(os_error)
}

/// The flags of an open that gives a handle on the entry itself: with `O_SYMLINK` a symbolic
/// link at the last component is opened and not followed. On this system a handle is an open
/// for reading, so it needs the read permission of the entry; the open does not wait, and a
/// terminal that is opened does not become the controlling terminal.
pub(super) fn link_open_flags() -> i32 {
    libc::O_SYMLINK | libc::O_NONBLOCK | libc::O_NOCTTY
}

/// Asks the handle `link` for the text of its symbolic link and writes it into `buffer`. The
/// answer is the number of bytes written, which is at most the length of the buffer. The call
/// exists from macOS 13.
pub(super) fn link_text(link: &File, buffer: &mut [u8]) -> io::Result<usize> {
    // SAFETY: the descriptor is that of `link`, which the caller holds open for the whole
    // call. The buffer pointer and the length describe the one buffer of the caller, which
    // was filled with zeros and lives until the call has returned; the system writes at most
    // that length. No pointer is kept. `libc` declares the result as a `c_int`, where the
    // system returns a count of the width of a pointer. Reading it so is sound: the function
    // returns -1 or a count that is at most the length it was given, the length is at most
    // 1 MiB, and for such values the low 32 bits of the result, which is what a `c_int`
    // reads on both processors that macOS runs on, are the value itself.
    #[allow(unsafe_code)]
    let written =
        unsafe { libc::freadlink(link.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) };
    // A negative answer is the failure; the error is in `errno` and is taken at once.
    let Ok(written) = usize::try_from(written) else {
        return Err(io::Error::last_os_error());
    };
    if written > buffer.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the system reports a link text that is longer than the buffer",
        ));
    }
    Ok(written)
}

/// Whether the mount of a symbolic link forbids following it. This system has no such option,
/// so nothing is asked. The answer has the form of the question that Linux asks.
#[allow(
    clippy::unnecessary_wraps,
    reason = "the function has the signature of its Linux form, which asks the system and can fail"
)]
pub(super) fn no_follow_mount(_link: &File) -> io::Result<bool> {
    Ok(false)
}

/// The folder through which the system finds an entry by the number of its volume and its own
/// number, whatever name the entry has.
const VOL_ROOT: &str = "/.vol";

/// Sets the mode of the socket file at `path`. One look at the path, which follows no link,
/// gives the kind and the two numbers of an entry; the change then goes to the entry with
/// these numbers and not to the path, so that an entry which takes the name after the look
/// does not get the mode by taking the name. The path is not used again after the look.
pub(super) fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeFailure> {
    let seen = std::fs::symlink_metadata(path).map_err(SocketModeFailure::Io)?;
    let file_type = seen.file_type();
    if !file_type.is_socket() {
        return Err(SocketModeFailure::NotASocket(file_type));
    }
    change_by_number(Path::new(VOL_ROOT), seen.dev(), seen.ino(), mode)
}

/// Sets the mode of the entry with the number `number` on the volume `device`, found
/// through `vol_root`, which is `/.vol` on a real system.
///
/// The call follows no symbolic link: for the number of a link, the link itself gets the
/// mode. When the system finds nothing under the number, the root of the volume is asked for
/// by number once: found, the entry is gone and the answer is `Io`; not found, the system
/// does not answer by number for this volume and the answer is `NoVol`. Both carry the error
/// of the change, and nothing was changed.
fn change_by_number(
    vol_root: &Path,
    device: u64,
    number: u64,
    mode: u32,
) -> Result<(), SocketModeFailure> {
    let volume = vol_root.join(device.to_string());
    let entry =
        CString::new(volume.join(number.to_string()).as_os_str().as_bytes()).map_err(|error| {
            SocketModeFailure::Io(io::Error::new(io::ErrorKind::InvalidInput, error))
        })?;
    let mode = libc::mode_t::try_from(mode).map_err(|error| {
        SocketModeFailure::Io(io::Error::new(io::ErrorKind::InvalidInput, error))
    })?;
    let error = loop {
        // SAFETY: the second argument points to the zero-terminated string of `entry`, a
        // local `CString` made from the path by number, which lives until the call has
        // returned. The other three arguments are integers: `AT_FDCWD`, the mode and
        // `AT_SYMLINK_NOFOLLOW`. The call writes into no memory of the caller, and only its
        // return value is read.
        #[allow(unsafe_code)]
        let result = unsafe {
            libc::fchmodat(
                libc::AT_FDCWD,
                entry.as_ptr(),
                mode,
                libc::AT_SYMLINK_NOFOLLOW,
            )
        };
        if result == 0 {
            return Ok(());
        }
        // The error is in `errno` and is taken directly after the call.
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            break error;
        }
    };
    if error.kind() != io::ErrorKind::NotFound {
        return Err(SocketModeFailure::Io(error));
    }
    match std::fs::symlink_metadata(volume.join("@")) {
        Ok(_) => Err(SocketModeFailure::Io(error)),
        Err(_) => Err(SocketModeFailure::NoVol(error)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::os::unix::net::UnixListener;

    use super::*;

    /// A temporary folder with a short path, for the path of a socket.
    fn short_dir() -> tempfile::TempDir {
        tempfile::tempdir_in("/tmp").unwrap()
    }

    fn mode_of(path: &Path) -> u32 {
        fs::symlink_metadata(path).unwrap().mode() & 0o7777
    }

    fn set(path: &Path, mode: u32) {
        fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
        assert_eq!(mode_of(path), mode);
    }

    /// The device number and the number of the entry itself, also of a link.
    fn numbers_of(path: &Path) -> (u64, u64) {
        let seen = fs::symlink_metadata(path).unwrap();
        (seen.dev(), seen.ino())
    }

    fn vol() -> &'static Path {
        Path::new(VOL_ROOT)
    }

    // Case 31 (R5, S3): the change reaches the socket under its new name, and the file that
    // took the old name is untouched.
    #[test]
    fn the_change_by_number_reaches_the_socket_that_was_moved_and_not_the_file_under_its_name() {
        let dir = short_dir();
        let (s, q, v) = (
            dir.path().join("s"),
            dir.path().join("q"),
            dir.path().join("v"),
        );
        let _listener = UnixListener::bind(&s).unwrap();
        set(&s, 0o755);
        fs::write(&v, b"victim").unwrap();
        set(&v, 0o644);
        let (device, number) = numbers_of(&s);

        fs::rename(&s, &q).unwrap();
        fs::hard_link(&v, &s).unwrap();

        match change_by_number(vol(), device, number, 0o600) {
            Ok(()) => {}
            Err(failure) => panic!("the change failed: {failure:?}"),
        }
        assert_eq!(mode_of(&q), 0o600);
        assert_eq!(mode_of(&v), 0o644);
        assert_eq!(mode_of(&s), 0o644);
    }

    // Case 32 (R5, E6, M4): a socket that lost its only name is not found, and nothing is
    // changed.
    #[test]
    fn a_socket_without_a_name_is_io_not_found_and_the_file_under_its_name_is_untouched() {
        let dir = short_dir();
        let (s, v) = (dir.path().join("s"), dir.path().join("v"));
        let _listener = UnixListener::bind(&s).unwrap();
        fs::write(&v, b"victim").unwrap();
        set(&v, 0o644);
        let (device, number) = numbers_of(&s);

        fs::rename(&v, &s).unwrap();

        match change_by_number(vol(), device, number, 0o666) {
            Err(SocketModeFailure::Io(error)) => {
                assert_eq!(error.kind(), io::ErrorKind::NotFound);
            }
            other => panic!("a socket without a name gave {other:?}"),
        }
        assert_eq!(mode_of(&s), 0o644);
    }

    // Case 33 (R5, E5, M4): a folder that answers for no volume, and a device number that no
    // volume has, are `NoVol`.
    #[test]
    fn a_volume_that_is_not_found_by_number_is_no_vol() {
        let dir = short_dir();
        let (s, e) = (dir.path().join("s"), dir.path().join("e"));
        let _listener = UnixListener::bind(&s).unwrap();
        set(&s, 0o755);
        fs::create_dir(&e).unwrap();
        let (device, number) = numbers_of(&s);

        match change_by_number(&e, device, number, 0o600) {
            Err(SocketModeFailure::NoVol(error)) => {
                assert_eq!(error.kind(), io::ErrorKind::NotFound);
            }
            other => panic!("an empty folder in the place of the root gave {other:?}"),
        }
        match change_by_number(vol(), 0, number, 0o600) {
            Err(SocketModeFailure::NoVol(error)) => {
                assert_eq!(error.kind(), io::ErrorKind::NotFound);
            }
            other => panic!("the device number 0 gave {other:?}"),
        }
        assert_eq!(mode_of(&s), 0o755);
    }

    // Case 51 (R5, S1): the call by number follows no link. Given the number of a link, it
    // changes the link itself and not what the link leads to. This is the only test that
    // fails when `AT_SYMLINK_NOFOLLOW` is left out of the call.
    #[test]
    fn the_change_by_the_number_of_a_link_changes_the_link_itself_and_not_its_target() {
        let dir = short_dir();
        let (v, l) = (dir.path().join("v"), dir.path().join("l"));
        fs::write(&v, b"victim").unwrap();
        set(&v, 0o644);
        symlink(&v, &l).unwrap();
        // The mode that a new link has comes from the mode mask of the process and cannot be
        // set with `std`. So the mode that is asked for is chosen to differ from it, and from
        // the mode of `v`, under every mask.
        let asked = if mode_of(&l) == 0o600 { 0o640 } else { 0o600 };
        let (device, number) = numbers_of(&l);
        assert_ne!(number, numbers_of(&v).1);

        match change_by_number(vol(), device, number, asked) {
            Ok(()) => {}
            Err(failure) => panic!("the change failed: {failure:?}"),
        }
        assert_eq!(mode_of(&v), 0o644, "the target of the link got the mode");
        assert_eq!(mode_of(&l), asked, "the link itself did not get the mode");
    }

    // R5, step 5: an error of the change that is not `NotFound` is `Io`, without the look at
    // the root of the volume. With a regular file in the place of the volume that look would
    // fail too, and the answer would be `NoVol`.
    #[test]
    fn an_error_of_the_change_that_is_not_not_found_is_io() {
        let dir = short_dir();
        fs::write(dir.path().join("7"), b"x").unwrap();
        match change_by_number(dir.path(), 7, 1, 0o600) {
            Err(SocketModeFailure::Io(error)) => {
                assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
            }
            other => panic!("a file in the place of the volume gave {other:?}"),
        }
    }

    // R5, step 3: neither conversion is unwrapped. A root with a NUL byte, and a mode that
    // does not fit the type of the system, are `Io` with `InvalidInput` and no number of the
    // system: the system was not asked.
    #[test]
    fn a_root_with_a_nul_byte_and_a_mode_that_does_not_fit_are_invalid_input() {
        use std::ffi::OsStr;

        let dir = short_dir();
        let s = dir.path().join("s");
        let _listener = UnixListener::bind(&s).unwrap();
        set(&s, 0o755);
        let (device, number) = numbers_of(&s);

        let root = Path::new(OsStr::from_bytes(b"/root\0x"));
        match change_by_number(root, device, number, 0o600) {
            Err(SocketModeFailure::Io(error)) => {
                assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
                assert_eq!(error.raw_os_error(), None);
            }
            other => panic!("a root with a NUL byte gave {other:?}"),
        }
        let too_wide = u32::from(libc::mode_t::MAX) + 1;
        match change_by_number(vol(), device, number, too_wide) {
            Err(SocketModeFailure::Io(error)) => {
                assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
                assert_eq!(error.raw_os_error(), None);
            }
            other => panic!("a mode that does not fit gave {other:?}"),
        }
        assert_eq!(mode_of(&s), 0o755);
    }
}
