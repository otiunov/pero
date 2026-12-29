//! What is different on macOS: the start of a process comes from `proc_pidinfo`, the group
//! list holds signed integers, and the members of a process group come from the list that the
//! system keeps of the group.

use std::io;
use std::mem::MaybeUninit;

use crate::group::{Membership, ProcessGroupError};
use crate::os::Platform;
use crate::process::{Pid, ProcessError, ProcessStart};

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
