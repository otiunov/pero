//! The calls to the operating system.
//!
//! This folder is the only place of the workspace that holds `unsafe` and that chooses by
//! system. Every function it gives to the rest of the crate is safe. Every `unsafe` block
//! makes one foreign call, or reads what one foreign call has just filled in.
//!
//! Three conditions hold for every foreign call below:
//!
//! - Every pointer that a call is given points into a local value that lives until the call
//!   has returned. No such pointer, and no pointer that a call has given back, is kept after
//!   the function that made the call returns.
//! - A buffer of bytes or of group ids that a call fills is filled with zeros before the call,
//!   so it is read afterwards as an ordinary slice, and a length that the system reports can
//!   never make the code read beyond the buffer.//! - Every call may be made from any thread. The two lookups are the forms with `_r`, which
//!   write only into the memory of the caller.

use std::ffi::{CStr, CString};
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::MaybeUninit;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

use crate::group::{Membership, ProcessGroupError};
use crate::process::{Pid, ProcessError, ProcessStart};
use crate::signal::{Signal, SignalTarget};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as imp;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as imp;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("Pero supports Linux and macOS only");

#[cfg(any(target_os = "linux", test))]
mod procfs;

#[cfg(any(target_os = "linux", test))]
mod group_proc;

#[cfg(any(target_os = "macos", test))]
mod group_list;

#[cfg(any(target_os = "linux", test))]
mod proc_fd;

/// The system this crate was compiled for.
pub(crate) const PLATFORM: crate::os::Platform = imp::PLATFORM;

/// The first size of the text buffer of a lookup, in bytes.
const LOOKUP_BUFFER_START: usize = 1024;
/// The largest text buffer of a lookup: 1 MiB.
const LOOKUP_BUFFER_MAX: usize = 1024 * 1024;
/// The first size of the group list, in entries.
const GROUP_LIST_START: usize = 32;
/// The largest group list, in entries.
const GROUP_LIST_MAX: usize = 65_536;
/// Longer than the longest host name of either system, which is 255 bytes.
const HOST_NAME_BUFFER: usize = 256;

/// The start of the process with this id; `None` when no such process is running.
pub(crate) fn process_start(pid: Pid) -> Result<Option<ProcessStart>, ProcessError> {
    imp::process_start(pid)
}

/// The process ids of one round of a look at process group `group`: on macOS the ids that the
/// system lists for the group, on Linux those of every process that the system shows. `first`
/// says whether this is the first list of the look.
pub(crate) fn list_group(group: Pid, first: bool) -> Result<Vec<Pid>, ProcessGroupError> {
    imp::list_group(group, first)
}

/// What the system says about process `pid` and the process group `group`.
pub(crate) fn examine_group_process(pid: Pid, group: Pid) -> Result<Membership, ProcessGroupError> {
    imp::examine_group_process(pid, group)
}

/// What the system answered to a signal.
#[derive(Debug)]
pub(crate) enum KillAnswer {
    /// The system took the signal for at least one process.
    Taken,
    /// There is no such process or process group (`ESRCH`).
    NoSuchProcess,
    /// The caller may not signal the target (`EPERM`).
    NotPermitted,
    /// The target is one that is never signalled; the system was not called.
    Refused,
    /// Any other answer.
    Other(io::Error),
}

/// The number that `kill` is given for this target: the id for a process and its negation for
/// a group. `None` for the id 1, and for an id that does not fit, so the number is never 0,
/// -1 or 1: these mean "my own group", "every process" and the first process.
fn kill_argument(target: SignalTarget) -> Option<libc::pid_t> {
    let id = libc::pid_t::try_from(target.pid().get()).ok()?;
    if id <= 1 {
        return None;
    }
    match target {
        SignalTarget::Process(_) => Some(id),
        // `id` is at least 2 and at most the largest `pid_t`, so the negation cannot overflow.
        SignalTarget::Group(_) => id.checked_neg(),
    }
}

/// Sends the signal to the process or to the process group. The id 1 is refused here a second
/// time, after `send_signal`, so that no caller inside the crate can signal "everything".
pub(crate) fn kill(target: SignalTarget, signal: Signal) -> KillAnswer {
    let Some(number) = kill_argument(target) else {
        return KillAnswer::Refused;
    };
    // The guard is repeated on the number itself: nothing below 2 in size reaches the system.
    if (-1..=1).contains(&number) {
        return KillAnswer::Refused;
    }
    let signal = match signal {
        Signal::Terminate => libc::SIGTERM,
        Signal::Kill => libc::SIGKILL,
    };
    // SAFETY: `kill` takes two integers and no pointer, so no value makes it unsound. Which
    // numbers reach it is a matter of behaviour, kept by `kill_argument` and the check above.
    // Only the return value is read.
    #[allow(unsafe_code)]
    let result = unsafe { libc::kill(number, signal) };
    if result == 0 {
        return KillAnswer::Taken;
    }
    let error = io::Error::last_os_error();
    match error.raw_os_error() {
        Some(libc::ESRCH) => KillAnswer::NoSuchProcess,
        Some(libc::EPERM) => KillAnswer::NotPermitted,
        _ => KillAnswer::Other(error),
    }
}

/// The effective user id of the calling process.
pub(crate) fn effective_uid() -> u32 {
    // SAFETY: `geteuid` takes nothing and cannot fail. Only the return value is read.
    #[allow(unsafe_code)]
    let uid = unsafe { libc::geteuid() };
    uid
}

/// The flags of an open for reading that does not wait, beyond what `std` sets itself: the
/// open does not wait for another process, and a terminal that is opened does not become the
/// controlling terminal. With `refuse_last_link` a symbolic link at the last component of the
/// path is not followed. The three constants have the same names on both systems and
/// different numbers, so no number is written here or anywhere else.
pub(crate) fn open_flags(refuse_last_link: bool) -> i32 {
    let flags = libc::O_NONBLOCK | libc::O_NOCTTY;
    if refuse_last_link {
        flags | libc::O_NOFOLLOW
    } else {
        flags
    }
}

/// The first size of the buffer for the text of a symbolic link, in bytes.
const LINK_TEXT_START: usize = 1024;
/// The largest buffer for the text of a symbolic link: 1 MiB. No file system of either system
/// keeps a text that long.
const LINK_TEXT_MAX: usize = 1024 * 1024;

/// A symbolic link that is held open, and what its handle said. Dropping it closes the handle.
///
/// While the handle is open, the system gives the file number of the link to no other file, so
/// the device and the number name this one link for as long as the value lives.
#[derive(Debug)]
pub(crate) struct HeldLink {
    /// The handle on the link itself. It is kept only to keep the link.
    pub(crate) file: File,
    /// The device of the link.
    pub(crate) device: u64,
    /// The file number of the link.
    pub(crate) number: u64,
    /// The user id of the owner of the link.
    pub(crate) owner: u32,
    /// The link count of the link: above 1 when it has a second name.
    pub(crate) names: u64,
    /// The text of the link, as bytes.
    pub(crate) text: Vec<u8>,
    /// Whether the mount of the link has the option `nosymfollow`. Never true on macOS.
    pub(crate) no_follow_mount: bool,
}

/// What one hold of an entry gave.
#[derive(Debug)]
pub(crate) enum Hold {
    /// The handle is a symbolic link and gave its text.
    Link(HeldLink),
    /// The handle is no symbolic link. It is closed.
    NotALink,
    /// The open, or a question to the handle, answered `InvalidInput`: no answer. It says
    /// nothing about the entry. The handle, if there was one, is closed. It names the call,
    /// for the unit tests that count them.
    Nothing(
        #[allow(
            dead_code,
            reason = "the walk treats every call without an answer alike: only the tests that count them read which call it was"
        )]
        NoAnswer,
    ),
    /// The open failed with an error of another kind. Nothing was asked of a handle.
    NotOpened(io::Error),
}

/// The call of a hold that gave no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NoAnswer {
    /// The open of the entry.
    Open,
    /// The question to the handle about itself.
    Itself,
    /// The question to the handle for its text.
    Text,
    /// The question to the handle for the flags of its mount. Linux only.
    Flags,
}

/// Whether an error of the system is no answer: the kind `InvalidInput`, which a system can
/// give for an entry that is being replaced and which says nothing about the entry.
fn is_no_answer(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::InvalidInput
}

/// One hold: opens the entry at `path` itself, without following a symbolic link at its last
/// component and without waiting, and asks the handle three things, in this order: what it
/// is, its text and, on Linux, the flags of its mount. So every value of a [`HeldLink`] is of
/// the one object that was opened.
///
/// An `Err` is the error of a question to an open handle, of another kind than `InvalidInput`:
/// about itself, for its text, or for the flags of its mount.
pub(crate) fn hold_link(path: &Path) -> io::Result<Hold> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(imp::link_open_flags())
        .open(path)
    {
        Ok(file) => file,
        Err(error) if is_no_answer(&error) => return Ok(Hold::Nothing(NoAnswer::Open)),
        Err(error) => return Ok(Hold::NotOpened(error)),
    };
    let about = match file.metadata() {
        Ok(about) => about,
        Err(error) if is_no_answer(&error) => return Ok(Hold::Nothing(NoAnswer::Itself)),
        Err(error) => return Err(error),
    };
    if !about.file_type().is_symlink() {
        return Ok(Hold::NotALink);
    }
    let text = match link_text(&file) {
        Ok(text) => text,
        Err(error) if is_no_answer(&error) => return Ok(Hold::Nothing(NoAnswer::Text)),
        Err(error) => return Err(error),
    };
    let no_follow_mount = match imp::no_follow_mount(&file) {
        Ok(answer) => answer,
        Err(error) if is_no_answer(&error) => return Ok(Hold::Nothing(NoAnswer::Flags)),
        Err(error) => return Err(error),
    };
    Ok(Hold::Link(HeldLink {
        device: about.dev(),
        number: about.ino(),
        owner: about.uid(),
        names: about.nlink(),
        text,
        no_follow_mount,
        file,
    }))
}

/// The text of the symbolic link that `link` is a handle on, asked of the handle.
fn link_text(link: &File) -> io::Result<Vec<u8>> {
    grown_text(|buffer| imp::link_text(link, buffer))
}

/// Reads a text of any length through `call`, which fills the buffer it is given and says how
/// many bytes it wrote. The buffer starts at 1 024 bytes, filled with zeros. An answer that
/// fills it may have been cut, so the call is made again with a new buffer of twice the size,
/// up to 1 MiB; an answer that fills that too is an error of the kind `InvalidData`.
fn grown_text(mut call: impl FnMut(&mut [u8]) -> io::Result<usize>) -> io::Result<Vec<u8>> {
    let mut size = LINK_TEXT_START;
    loop {
        let mut buffer = vec![0_u8; size];
        // No more bytes are read than the buffer has, whatever the call says.
        let written = call(&mut buffer)?.min(buffer.len());
        if written < buffer.len() {
            buffer.truncate(written);
            return Ok(buffer);
        }
        if size >= LINK_TEXT_MAX {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the text of the symbolic link is longer than 1 MiB",
            ));
        }
        size *= 2;
    }
}

/// Why the system part did not set the mode of a socket.
#[derive(Debug)]
pub(crate) enum SocketModeFailure {
    /// The system refused the look or the change.
    Io(io::Error),
    /// The entry is not a socket; this is what the system calls it.
    NotASocket(std::fs::FileType),
    /// The change through `/proc/self/fd` found no `/proc`. Linux only.
    #[allow(
        dead_code,
        reason = "only the Linux way changes through /proc: on macOS nothing outside the tests builds this value"
    )]
    NoProc(io::Error),
    /// The change through `/.vol` found no volume with the number. macOS only.
    #[allow(
        dead_code,
        reason = "only the macOS way changes through /.vol: on Linux nothing outside the tests builds this value"
    )]
    NoVol(io::Error),
}

/// Sets the mode of the socket file at `path`, without following a symbolic link at its last
/// component. `mode` holds only permission bits; the caller has checked it. An entry that is
/// not a socket is refused with what the system calls it, and nothing is changed then.
pub(crate) fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeFailure> {
    imp::set_socket_mode(path, mode)
}

/// The host name as the system reports it, without the zero byte.
pub(crate) fn host_name() -> io::Result<Vec<u8>> {
    let mut buffer = vec![0_u8; HOST_NAME_BUFFER];
    // SAFETY: the pointer and the length describe the one buffer above, which is filled with
    // zeros and lives until the call has returned; the length is the length of that buffer.
    // The name is read from the buffer afterwards as a slice, never as a C string through the
    // pointer, because the system may leave no zero byte when it cuts a name.
    #[allow(unsafe_code)]
    let result = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    // The name ends at the first zero byte or, when there is none, at the end of the buffer.
    let length = buffer
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(buffer.len());
    buffer.truncate(length);
    Ok(buffer)
}

/// What the user database holds for one user.
#[derive(Debug)]
pub(crate) struct UserEntry {
    /// The name, as the bytes the system gave.
    pub(crate) name: Vec<u8>,
    /// The id of the primary group.
    pub(crate) gid: u32,
}

/// What one round of a lookup with a text buffer gave.
enum Lookup<T> {
    Found(T),
    NotFound,
    /// The text buffer was too small (`ERANGE`).
    BufferTooSmall,
}

/// Runs a lookup with a text buffer that doubles while the system says it is too small, up to
/// 1 MiB. Every round gets a new buffer filled with zeros.
fn with_growing_buffer<T>(
    mut round: impl FnMut(&mut [u8]) -> io::Result<Lookup<T>>,
) -> io::Result<Option<T>> {
    let mut size = LOOKUP_BUFFER_START;
    loop {
        let mut buffer = vec![0_u8; size];
        match round(&mut buffer)? {
            Lookup::Found(value) => return Ok(Some(value)),
            Lookup::NotFound => return Ok(None),
            Lookup::BufferTooSmall if size < LOOKUP_BUFFER_MAX => size *= 2,
            Lookup::BufferTooSmall => return Err(io::Error::from_raw_os_error(libc::ERANGE)),
        }
    }
}

/// Sorts the return value of `getpwuid_r` or `getgrgid_r`, which holds the error itself and
/// not -1, for the case that nothing was found. `None` means that an entry was written.
fn lookup_failure<T>(code: libc::c_int, result_is_null: bool) -> Option<io::Result<Lookup<T>>> {
    match code {
        0 if result_is_null => Some(Ok(Lookup::NotFound)),
        0 => None,
        // Some sources of the C library report a missing entry in these two ways.
        libc::ENOENT | libc::ESRCH => Some(Ok(Lookup::NotFound)),
        libc::ERANGE => Some(Ok(Lookup::BufferTooSmall)),
        other => Some(Err(io::Error::from_raw_os_error(other))),
    }
}

/// The entry of the user with this id; `None` when the system knows no such user.
pub(crate) fn user_entry(uid: u32) -> io::Result<Option<UserEntry>> {
    with_growing_buffer(|buffer| {
        // All bits zero is a valid `passwd`: integers and null pointers.
        let mut entry = MaybeUninit::<libc::passwd>::zeroed();
        let mut result: *mut libc::passwd = std::ptr::null_mut();
        // SAFETY: `entry` is memory for one `passwd` that the call may write, zeroed before
        // the call; the buffer pointer and the length describe the one buffer of this round,
        // which is filled with zeros; `result` is a pointer that the call may write, and it is
        // null before the call, so a library that returns without setting it is read as "not
        // found". All three live until the call has returned.
        #[allow(unsafe_code)]
        let code = unsafe {
            libc::getpwuid_r(
                uid,
                entry.as_mut_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut result,
            )
        };
        if let Some(outcome) = lookup_failure(code, result.is_null()) {
            return outcome;
        }
        // SAFETY: `result` is not null, which the system sets only when it has filled the
        // structure, and it then points to `entry`, which was zeroed before the call and is
        // still alive. Only the two fields that are used are read, through that pointer.
        #[allow(unsafe_code)]
        let (name, gid) = unsafe { ((*result).pw_name, (*result).pw_gid) };
        if name.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the user entry has no name",
            ));
        }
        // SAFETY: `pw_name` is not null and points to a zero-terminated string inside the
        // buffer of this round, which is still alive and has not been given to another call.
        // The bytes are copied into an owned value at once, before the buffer is dropped or
        // grown. No other pointer of the structure is followed.
        #[allow(unsafe_code)]
        let name = unsafe { CStr::from_ptr(name) }.to_bytes().to_vec();
        Ok(Lookup::Found(UserEntry { name, gid }))
    })
}

/// The name of the group with this id, as bytes; `None` when the group has no name.
pub(crate) fn group_name(gid: u32) -> io::Result<Option<Vec<u8>>> {
    with_growing_buffer(|buffer| {
        // All bits zero is a valid `group`: an integer and null pointers.
        let mut entry = MaybeUninit::<libc::group>::zeroed();
        let mut result: *mut libc::group = std::ptr::null_mut();
        // SAFETY: `entry` is memory for one `group` that the call may write, zeroed before the
        // call; the buffer pointer and the length describe the one buffer of this round, which
        // is filled with zeros; `result` is a pointer that the call may write, and it is null
        // before the call, so a library that returns without setting it is read as "not
        // found". All three live until the call has returned.
        #[allow(unsafe_code)]
        let code = unsafe {
            libc::getgrgid_r(
                gid,
                entry.as_mut_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut result,
            )
        };
        if let Some(outcome) = lookup_failure(code, result.is_null()) {
            return outcome;
        }
        // SAFETY: `result` is not null, which the system sets only when it has filled the
        // structure, and it then points to `entry`, which was zeroed before the call and is
        // still alive. Only the one field that is used is read, through that pointer.
        #[allow(unsafe_code)]
        let name = unsafe { (*result).gr_name };
        if name.is_null() {
            return Ok(Lookup::NotFound);
        }
        // SAFETY: `gr_name` is not null and points to a zero-terminated string inside the
        // buffer of this round, which is still alive and has not been given to another call.
        // The bytes are copied into an owned value at once, before the buffer is dropped or
        // grown. `gr_mem` and every other pointer of the structure are not followed.
        #[allow(unsafe_code)]
        let name = unsafe { CStr::from_ptr(name) }.to_bytes().to_vec();
        Ok(Lookup::Found(name))
    })
}

/// The ids of all groups of the user with this name and this primary group, as the group list
/// of the system gives them.
pub(crate) fn group_ids(user_name: &[u8], primary_gid: u32) -> io::Result<Vec<u32>> {
    let name = CString::new(user_name)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    let mut size = GROUP_LIST_START;
    loop {
        let mut list: Vec<imp::GroupListEntry> = vec![0; size];
        let mut count = libc::c_int::try_from(list.len())
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        // SAFETY: `name` is a zero-terminated string made from the name of the user. The list
        // pointer describes the one buffer above, filled with zeros, of entries of the type
        // the system asks for, which has 32 bits on both systems. `count` holds the number of
        // entries of that buffer and may be written by the call. All three live until the
        // call has returned.
        #[allow(unsafe_code)]
        let result = unsafe {
            libc::getgrouplist(
                name.as_ptr(),
                imp::group_list_entry(primary_gid),
                list.as_mut_ptr(),
                &mut count,
            )
        };
        // The return value is looked at first. After -1 the count is not used to read
        // anything: on Linux it then holds the number of groups the user has, which is larger
        // than the buffer.
        if result == -1 {
            if size >= GROUP_LIST_MAX {
                return Err(io::Error::other(format!(
                    "the user has more than {GROUP_LIST_MAX} groups"
                )));
            }
            size *= 2;
            continue;
        }
        // No more entries are read than the buffer has, whatever the count says, and a
        // negative count is read as none.
        let filled = usize::try_from(count).unwrap_or(0).min(list.len());
        return Ok(list
            .iter()
            .take(filled)
            .map(|entry| imp::gid_of_entry(*entry))
            .collect());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUGE: u32 = 2_147_483_647;

    fn pid(raw: u32) -> Pid {
        Pid::new(raw).unwrap()
    }

    // Case 29 of 135 (O2, R1): the flags of the open that does not wait.
    #[test]
    fn the_open_flags_ask_not_to_wait_and_follow_no_link_only_when_asked() {
        let follow = open_flags(false);
        assert_eq!(follow & libc::O_NONBLOCK, libc::O_NONBLOCK);
        assert_eq!(follow & libc::O_NOCTTY, libc::O_NOCTTY);
        assert_ne!(libc::O_NOFOLLOW, 0);
        assert_eq!(follow & libc::O_NOFOLLOW, 0);

        let refuse = open_flags(true);
        assert_eq!(refuse, follow | libc::O_NOFOLLOW);

        let never = libc::O_ACCMODE | libc::O_CREAT | libc::O_TRUNC | libc::O_APPEND;
        assert_eq!(follow & never, 0);
        assert_eq!(refuse & never, 0);
    }

    // SG3, without a call to the system: the number for `kill` does not exist for the id 1.
    #[test]
    fn the_id_one_has_no_number_for_kill() {
        assert_eq!(kill_argument(SignalTarget::Process(pid(1))), None);
        assert_eq!(kill_argument(SignalTarget::Group(pid(1))), None);
    }

    #[test]
    fn the_number_for_kill_is_the_id_or_its_negation_and_never_near_zero() {
        assert_eq!(kill_argument(SignalTarget::Process(pid(2))), Some(2));
        assert_eq!(kill_argument(SignalTarget::Group(pid(2))), Some(-2));
        assert_eq!(kill_argument(SignalTarget::Process(pid(4242))), Some(4242));
        assert_eq!(kill_argument(SignalTarget::Group(pid(4242))), Some(-4242));
        assert_eq!(
            kill_argument(SignalTarget::Process(pid(HUGE))),
            Some(libc::pid_t::MAX)
        );
        assert_eq!(
            kill_argument(SignalTarget::Group(pid(HUGE))),
            Some(-libc::pid_t::MAX)
        );
        for raw in 1..2000 {
            for target in [
                SignalTarget::Process(pid(raw)),
                SignalTarget::Group(pid(raw)),
            ] {
                if let Some(number) = kill_argument(target) {
                    assert!(!(-1..=1).contains(&number), "{target} gives {number}");
                }
            }
        }
    }

    #[test]
    fn a_return_value_of_a_lookup_is_sorted_as_the_specification_says() {
        assert!(matches!(
            lookup_failure::<()>(0, true),
            Some(Ok(Lookup::NotFound))
        ));
        assert!(lookup_failure::<()>(0, false).is_none());
        assert!(matches!(
            lookup_failure::<()>(libc::ENOENT, true),
            Some(Ok(Lookup::NotFound))
        ));
        assert!(matches!(
            lookup_failure::<()>(libc::ESRCH, false),
            Some(Ok(Lookup::NotFound))
        ));
        assert!(matches!(
            lookup_failure::<()>(libc::ERANGE, true),
            Some(Ok(Lookup::BufferTooSmall))
        ));
        match lookup_failure::<()>(libc::EIO, true) {
            Some(Err(error)) => assert_eq!(error.raw_os_error(), Some(libc::EIO)),
            _ => panic!("EIO is an error"),
        }
    }

    #[test]
    fn the_text_buffer_doubles_up_to_one_mebibyte_and_then_fails() {
        let mut sizes = Vec::new();
        let result: io::Result<Option<()>> = with_growing_buffer(|buffer| {
            assert!(buffer.iter().all(|byte| *byte == 0));
            sizes.push(buffer.len());
            Ok(Lookup::BufferTooSmall)
        });
        assert_eq!(result.unwrap_err().raw_os_error(), Some(libc::ERANGE));
        assert_eq!(sizes.first(), Some(&1024));
        assert_eq!(sizes.last(), Some(&(1024 * 1024)));
        assert!(sizes.windows(2).all(|pair| pair[1] == pair[0] * 2));

        let mut rounds = 0;
        let found = with_growing_buffer(|_| {
            rounds += 1;
            Ok(if rounds < 3 {
                Lookup::BufferTooSmall
            } else {
                Lookup::Found(rounds)
            })
        });
        assert_eq!(found.unwrap(), Some(3));
    }
}
