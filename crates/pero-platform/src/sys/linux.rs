//! What is different on Linux: the start of a process is read from `/proc`, without a foreign
//! call, the group list holds group ids, and the members of a process group are found in
//! `/proc` too. The mode of a socket file is changed through a handle that opens nothing, by
//! the name of the handle in `/proc`, without a foreign call.

use std::fs::OpenOptions;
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
