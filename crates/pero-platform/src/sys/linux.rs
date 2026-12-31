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
    #[allow(
        clippy::useless_conversion,
        reason = "the field has the width of a pointer: on a processor with 32 bits the conversion widens it"
    )]
    let flags = u64::from(answer.f_flag);
    Ok(flags)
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

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::fs::symlink;

    use super::super::{HeldLink, Hold, hold_link};
    use super::*;

    /// The variable that names a folder on a mount with the option `nosymfollow`.
    const NOSYMFOLLOW_ENV: &str = "PERO_TEST_NOSYMFOLLOW";

    /// The mounts of the process, in the order of `/proc/self/mountinfo`: the mount point,
    /// which is the fifth field of a line, and the options of the mount, the sixth.
    fn mounts() -> Vec<(String, Vec<String>)> {
        std::fs::read_to_string("/proc/self/mountinfo")
            .unwrap()
            .lines()
            .filter_map(|line| {
                let mut fields = line.split(' ');
                let point = fields.nth(4)?.to_owned();
                let options = fields.next()?.split(',').map(str::to_owned).collect();
                Some((point, options))
            })
            .collect()
    }

    /// The options of the mount whose mount point is the longest one that `path` lies below.
    fn options_of(path: &str) -> Vec<String> {
        let mut best: Option<(String, Vec<String>)> = None;
        for (point, options) in mounts() {
            let below = point == "/" || path == point || path.starts_with(&format!("{point}/"));
            if below
                && best
                    .as_ref()
                    .is_none_or(|(kept, _)| point.len() >= kept.len())
            {
                best = Some((point, options));
            }
        }
        best.unwrap().1
    }

    fn held(path: &Path) -> HeldLink {
        match hold_link(path).unwrap() {
            Hold::Link(link) => link,
            other => panic!("the hold of {} is {other:?}", path.display()),
        }
    }

    fn say(line: &str) {
        let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
    }

    // Case 54 of 028, part (a) (L2, D6, T7): the question reaches the mount of the link, and
    // the right field is read, for three bits that are set on a real mount.
    #[test]
    fn case_54a_the_flags_of_the_handle_of_proc_self_agree_with_the_options_of_its_mount() {
        let link = held(Path::new("/proc/self"));
        let flags = mount_flags(&link.file).unwrap();
        let options = mounts()
            .into_iter()
            .rev()
            .find(|(point, _)| point == "/proc")
            .expect("no mount at /proc")
            .1;
        for (bit, word) in [(0x2_u64, "nosuid"), (0x4, "nodev"), (0x8, "noexec")] {
            assert_eq!(
                flags & bit != 0,
                options.iter().any(|option| option == word),
                "the bit {bit:#x} of the flags {flags:#x} against the word {word} of the options {options:?}"
            );
        }
    }

    // Case 54 of 028, part (b): with the variable set, a real link on a mount with the
    // option is seen with the flag, and a link in the ordinary temporary folder without it.
    #[test]
    fn case_54b_a_link_on_a_real_mount_with_nosymfollow_has_the_flag() {
        let named = std::env::var_os(NOSYMFOLLOW_ENV).filter(|value| !value.is_empty());
        let Some(named) = named else {
            say(
                "pero-platform: unit case 54 did not see a mount with nosymfollow: PERO_TEST_NOSYMFOLLOW is not set",
            );
            return;
        };
        // The variable is set: the part must run, and it first checks what the variable
        // promises.
        let s = named
            .to_str()
            .unwrap_or_else(|| panic!("{NOSYMFOLLOW_ENV} is not UTF-8"));
        assert!(
            s.starts_with('/'),
            "{NOSYMFOLLOW_ENV}={s} is no absolute path"
        );
        for above in Path::new(s).ancestors() {
            let about = std::fs::symlink_metadata(above).unwrap_or_else(|error| {
                panic!("{NOSYMFOLLOW_ENV}={s}: {}: {error}", above.display())
            });
            assert!(
                !about.file_type().is_symlink(),
                "{NOSYMFOLLOW_ENV}={s}: {} is a symbolic link",
                above.display()
            );
        }
        assert!(Path::new(s).is_dir(), "{NOSYMFOLLOW_ENV}={s} is no folder");
        let options = options_of(s);
        assert!(
            options.iter().any(|option| option == "nosymfollow"),
            "{NOSYMFOLLOW_ENV}={s}: its mount has not the option nosymfollow: {options:?}"
        );
        let there = tempfile::tempdir_in(s).unwrap_or_else(|error| {
            panic!("{NOSYMFOLLOW_ENV}={s}: no folder can be made there: {error}")
        });
        let ordinary = tempfile::tempdir().unwrap();

        let on_the_mount = there.path().join("l");
        symlink("x", &on_the_mount).unwrap();
        let elsewhere = ordinary.path().join("l");
        symlink("x", &elsewhere).unwrap();

        assert!(
            held(&on_the_mount).no_follow_mount,
            "the hold of a link on the mount of {s} does not have the flag"
        );
        assert!(
            !held(&elsewhere).no_follow_mount,
            "the hold of a link in the ordinary temporary folder has the flag"
        );
        say("pero-platform: unit case 54 saw the flag of nosymfollow on a real mount");
    }

    // Case 54 of 028, part (c): how the answer of the question for the flags is read.
    #[test]
    fn case_54c_the_answer_of_the_question_for_the_flags() {
        assert!(no_follow_answer(Ok(ST_NOSYMFOLLOW)).unwrap());
        assert!(no_follow_answer(Ok(0x1006 | ST_NOSYMFOLLOW)).unwrap());
        assert!(!no_follow_answer(Ok(0)).unwrap());
        assert!(!no_follow_answer(Ok(0x100e)).unwrap());
        assert!(!no_follow_answer(Ok(!ST_NOSYMFOLLOW)).unwrap());
        assert!(!no_follow_answer(Err(io::Error::from_raw_os_error(libc::EBADF))).unwrap());
        let other = no_follow_answer(Err(io::Error::from_raw_os_error(libc::EIO))).unwrap_err();
        assert_eq!(other.raw_os_error(), Some(libc::EIO));
        let denied = no_follow_answer(Err(io::Error::from_raw_os_error(libc::EACCES))).unwrap_err();
        assert_eq!(denied.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(ST_NOSYMFOLLOW, 8192);
    }
}
