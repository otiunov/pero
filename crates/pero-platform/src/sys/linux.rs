//! What is different on Linux: the start of a process is read from `/proc`, without a foreign
//! call, the group list holds group ids, and the members of a process group are found in
//! `/proc` too.

use std::path::Path;

use crate::group::{Membership, ProcessGroupError};
use crate::os::Platform;
use crate::process::{Pid, ProcessError, ProcessStart};

use super::{group_proc, procfs};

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
