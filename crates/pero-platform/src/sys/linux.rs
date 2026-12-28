//! What is different on Linux: the start of a process is read from `/proc`, without a foreign
//! call, and the group list holds group ids.

use std::path::Path;

use crate::os::Platform;
use crate::process::{Pid, ProcessError, ProcessStart};

use super::procfs;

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
