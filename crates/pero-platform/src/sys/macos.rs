//! What is different on macOS: the start of a process comes from `proc_pidinfo`, and the group
//! list holds signed integers.

use std::io;
use std::mem::MaybeUninit;

use crate::os::Platform;
use crate::process::{Pid, ProcessError, ProcessStart};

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
