//! What is different on Linux: the start of a process is read from `/proc`, without a foreign
//! call, the group list holds group ids, and the members of a process group are found in
//! `/proc` too. The mode of a socket file is changed through a handle that opens nothing, by
//! the name of the handle in `/proc`, without a foreign call.

use std::fs::{File, OpenOptions};
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::Path;

use crate::group::{Membership, ProcessGroupError};
use crate::os::Platform;
use crate::process::{Pid, ProcessError, ProcessStart};

use super::{SocketModeFailure, group_proc, proc_fd, procfs};

pub(super) const PLATFORM: Platform = Platform::Linux;

/// The type of one entry of the group list of `getgrouplist`, and of its primary group.
pub(super) type GroupListEntry = libc::gid_t;

/// A group id as `getgrouplist` takes it.
pub(super) fn group_list_entry(gid: u32) -> GroupListEntry {
    gid
}

/// The group id of one entry of the group list.
pub(super) fn gid_of_entry(entry: GroupListEntry) -> u32 {
    entry
}

pub(super) fn process_start(pid: Pid) -> Result<Option<ProcessStart>, ProcessError> {
    procfs::read_process_start(Path::new("/proc"), pid)
}

/// The list of one round of a look at a process group: every process that `/proc` shows.
pub(super) fn list_group(group: Pid, first: bool) -> Result<Vec<Pid>, ProcessGroupError> {
    group_proc::list_round(Path::new("/proc"), Pid::current(), group, first)
}

/// What `/proc` says about process `pid` and the process group `group`.
pub(super) fn examine_group_process(pid: Pid, group: Pid) -> Result<Membership, ProcessGroupError> {
    group_proc::examine_process(Path::new("/proc"), pid, group)
}

/// The bit of the mount option `nosymfollow` in the flags that `fstatvfs` gives. The headers of
/// Linux call it `ST_NOSYMFOLLOW` (`include/linux/statfs.h`, from Linux 5.10; in the header of
/// the C library `bits/statvfs.h` it is 8192). `libc` does not name it, so it is named here.
const ST_NOSYMFOLLOW: u64 = 0x2000;

/// The flags of an open that gives a handle on the entry itself: the handle opens nothing, so
/// no permission of the entry is needed and a named pipe or a device is not opened, and a
/// symbolic link at the last component is not followed.
pub(super) fn link_open_flags() -> i32 {
    libc::O_PATH | libc::O_NOFOLLOW
}

/// Asks the handle `link` for the text of its symbolic link and writes it into `buffer`. The
/// answer is the number of bytes written, which is at most the length of the buffer.
pub(super) fn link_text(link: &File, buffer: &mut [u8]) -> io::Result<usize> {
    // SAFETY: the descriptor is that of `link`, which the caller holds open for the whole
    // call. The path is a constant, empty, zero-terminated string, which makes the call
    // answer for the handle itself. The buffer pointer and the length describe the one buffer
    // of the caller, which was filled with zeros and lives until the call has returned; the
    // system writes at most that length. No pointer is kept.
    #[allow(unsafe_code)]
    let written = unsafe {
        libc::readlinkat(
            link.as_raw_fd(),
            c"".as_ptr(),
            buffer.as_mut_ptr().cast(),
            buffer.len(),
        )
    };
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

/// Asks the handle `link` for the flags of the mount that it lies on, with `fstatvfs`.
fn mount_flags(link: &File) -> io::Result<u64> {
    // All bits zero is a valid `statvfs`: it holds only integers.
    let mut answer = MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: the descriptor is that of `link`, which the caller holds open for the whole
    // call. The pointer describes memory for one `statvfs` that the call may write: the local
    // value above, zeroed before the call, which lives until the call has returned. No
    // pointer is kept.
    #[allow(unsafe_code)]
    let result = unsafe { libc::fstatvfs(link.as_raw_fd(), answer.as_mut_ptr()) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call returned 0, so the system has filled the structure; it was zeroed
    // before the call, it holds only integers, and every bit pattern of them is a value.
    #[allow(unsafe_code)]
    let answer = unsafe { answer.assume_init() };
    Ok(u64::from(answer.f_flag))
}

/// Reads the answer of the question for the flags: whether the mount has `nosymfollow`. A
/// kernel before 3.12 does not answer the question for a handle that opens nothing and fails
/// with "bad file descriptor"; such a kernel has no `nosymfollow`, which came with 5.10, so
/// that one error is read as "no such option". Every other error stays an error.
fn no_follow_answer(flags: io::Result<u64>) -> io::Result<bool> {
    match flags {
        Ok(flags) => Ok(flags & ST_NOSYMFOLLOW != 0),
        Err(error) if error.raw_os_error() == Some(libc::EBADF) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Whether the mount of the symbolic link behind the handle `link` has the option
/// `nosymfollow`. The flags are those of the mount on which the link lies, which is the mount
/// that the kernel judges when it follows the link.
pub(super) fn no_follow_mount(link: &File) -> io::Result<bool> {
    no_follow_answer(mount_flags(link))
}

/// Sets the mode of the socket file at `path`. The entry is held by a handle that opens
/// nothing and follows no link at the last component; the handle, not the path, is asked for
/// the kind, and the change goes through the same handle. So the entry that is judged is the
/// entry that is changed, whatever the path comes to name meanwhile. The handle is closed
/// when the function returns, on every way out.
pub(super) fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeFailure> {
    let handle = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_PATH | libc::O_NOFOLLOW)
        .open(path)
        .map_err(SocketModeFailure::Io)?;
    let file_type = handle
        .metadata()
        .map_err(SocketModeFailure::Io)?
        .file_type();
    if !file_type.is_socket() {
        return Err(SocketModeFailure::NotASocket(file_type));
    }
    proc_fd::set_mode(Path::new("/proc"), &handle, mode)
}
