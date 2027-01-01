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
    /// The seconds of the date of the last change of the link itself.
    pub(crate) changed_seconds: i64,
    /// The nanoseconds of that date.
    pub(crate) changed_nanoseconds: i64,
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
        changed_seconds: about.ctime(),
        changed_nanoseconds: about.ctime_nsec(),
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

/// The support of the unit tests that ask the system itself what the link walk rests on: one
/// thing each, under a swap or beside one, with a line of what the system answered. The
/// tests are in this file and in `src/walk.rs`.
#[cfg(test)]
pub(crate) mod premise {
    use std::io::{self, Write};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
    use std::thread::JoinHandle;

    /// The rounds of a case with a second thread.
    pub(crate) const ROUNDS: u32 = 4;
    /// The moves that the second thread makes in a round at least.
    const MOVES_FLOOR: u64 = 1_000;
    /// The last sentence of a failure that names an answer.
    const NAMES_AN_ANSWER: &str =
        "This failure names an answer: it is never flaky and is never run again";

    static TURN: Mutex<()> = Mutex::new(());
    static SYSTEM_LINE: Once = Once::new();

    /// The one lock of the premise cases, so that no two of them run at the same time. A
    /// lock that a failed case left poisoned is taken all the same. The first case to take
    /// it writes the line of the system, once in a run.
    pub(crate) fn turn() -> MutexGuard<'static, ()> {
        let guard = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        SYSTEM_LINE.call_once(|| say(&system_line()));
        guard
    }

    /// Writes one line directly to standard error, with one write, so that the test harness
    /// does not keep it back.
    pub(crate) fn say(line: &str) {
        let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
    }

    /// The text of the `<string>` element that follows the key `key` in a property list
    /// that is read as text.
    fn plist_string(text: &str, key: &str) -> Option<String> {
        let after = text.split_once(&format!("<key>{key}</key>"))?.1;
        let value = after.split_once("<string>")?.1;
        Some(value.split_once("</string>")?.0.to_owned())
    }

    /// `pero-platform: system <name>, version <version>, build <build>, <n> processors`.
    fn system_line() -> String {
        let unknown = || "unknown".to_owned();
        let (name, version, build) = match super::PLATFORM {
            crate::os::Platform::Macos => {
                let plist =
                    std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist")
                        .unwrap_or_default();
                (
                    "macos",
                    plist_string(&plist, "ProductVersion").unwrap_or_else(unknown),
                    plist_string(&plist, "ProductBuildVersion").unwrap_or_else(unknown),
                )
            }
            crate::os::Platform::Linux => (
                "linux",
                std::fs::read_to_string("/proc/sys/kernel/osrelease")
                    .map_or_else(|_| unknown(), |text| text.trim().to_owned()),
                "-".to_owned(),
            ),
        };
        let processors = std::thread::available_parallelism()
            .map_or_else(|_| unknown(), |count| count.to_string());
        format!(
            "pero-platform: system {name}, version {version}, build {build}, {processors} processors"
        )
    }

    /// The second thread of a case: it makes moves as fast as it can until its flag is set.
    /// Dropping it sets the flag and waits for the thread, also when the case fails.
    pub(crate) struct Swapper {
        stop: Arc<AtomicBool>,
        moves: Arc<AtomicU64>,
        thread: Option<JoinHandle<io::Result<()>>>,
        /// How the thread ended, once it was seen to have ended before its flag was set.
        ended: Option<String>,
    }

    impl Swapper {
        /// Starts the thread. `one_move` is given the number of the move, from 0.
        pub(crate) fn start(
            mut one_move: impl FnMut(u64) -> io::Result<()> + Send + 'static,
        ) -> Swapper {
            let stop = Arc::new(AtomicBool::new(false));
            let moves = Arc::new(AtomicU64::new(0));
            let (flag, counter) = (Arc::clone(&stop), Arc::clone(&moves));
            let thread = std::thread::spawn(move || {
                let mut made = 0;
                while !flag.load(Ordering::Relaxed) {
                    one_move(made)?;
                    made += 1;
                    counter.store(made, Ordering::Relaxed);
                }
                Ok(())
            });
            Swapper {
                stop,
                moves,
                thread: Some(thread),
                ended: None,
            }
        }

        /// A thread that replaces the link `name` of `folder` by a new link, made under a
        /// spare name in the same folder and renamed over it, with the texts in turn.
        pub(crate) fn of_links(folder: &Path, name: &str, texts: [&'static str; 2]) -> Swapper {
            let link = folder.join(name);
            let spare = folder.join(format!("{name}.next"));
            Swapper::start(move |made| {
                let text = if made % 2 == 0 { texts[0] } else { texts[1] };
                std::os::unix::fs::symlink(text, &spare)?;
                std::fs::rename(&spare, &link)
            })
        }

        /// The moves that are done.
        pub(crate) fn moves(&self) -> u64 {
            self.moves.load(Ordering::Relaxed)
        }

        /// How the thread ended, when it has ended before its flag was set: a case whose
        /// second thread died would otherwise wait for moves that never come.
        fn ended(&mut self) -> Option<&str> {
            if self.ended.is_none() && self.thread.as_ref().is_some_and(JoinHandle::is_finished) {
                self.ended = Some(self.join());
            }
            self.ended.as_deref()
        }

        fn join(&mut self) -> String {
            match self.thread.take().map(JoinHandle::join) {
                Some(Ok(Ok(()))) | None => "it ended without an error".to_owned(),
                Some(Ok(Err(error))) => format!("a move failed: {error:?}"),
                Some(Err(_)) => "it panicked".to_owned(),
            }
        }

        /// Sets the flag and waits for the thread. An `Err` says how the thread failed.
        pub(crate) fn stop(mut self) -> Result<u64, String> {
            if let Some(why) = self.ended() {
                return Err(format!(
                    "the second thread ended before its flag was set: {why}"
                ));
            }
            self.stop.store(true, Ordering::Relaxed);
            match self.thread.take().map(JoinHandle::join) {
                Some(Ok(Ok(()))) | None => Ok(self.moves()),
                Some(Ok(Err(error))) => Err(format!(
                    "the second thread ended with a move that failed: {error:?}"
                )),
                Some(Err(_)) => Err("the second thread panicked".to_owned()),
            }
        }
    }

    impl Drop for Swapper {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }

    /// The calls of one question or one open that gave no answer, with the lengths of their
    /// runs. A run is calls in a row without an answer. How long a run gets is the outcome of
    /// a race between the case and its second thread, so no length of a run fails a case.
    #[derive(Default)]
    pub(crate) struct NoAnswers {
        /// How many calls gave no answer.
        pub(crate) times: u64,
        /// The most of them in a row.
        pub(crate) most: u64,
        row: u64,
        /// How many runs that have ended had each length.
        ended: std::collections::BTreeMap<u64, u64>,
    }

    impl NoAnswers {
        /// A call gave no answer.
        pub(crate) fn none(&mut self) {
            self.times += 1;
            self.row += 1;
            self.most = self.most.max(self.row);
        }

        /// A call gave an answer.
        pub(crate) fn answered(&mut self) {
            if self.row > 0 {
                *self.ended.entry(self.row).or_default() += 1;
                self.row = 0;
            }
        }

        /// The runs by their length: `none`, or `<length>: <count>` for every length that a
        /// run had, in rising order, joined with `, `. A run that has not ended counts with
        /// the length it has.
        pub(crate) fn runs(&self) -> String {
            let mut by_length = self.ended.clone();
            if self.row > 0 {
                *by_length.entry(self.row).or_default() += 1;
            }
            if by_length.is_empty() {
                return "none".to_owned();
            }
            by_length
                .iter()
                .map(|(length, count)| format!("{length}: {count}"))
                .collect::<Vec<_>>()
                .join(", ")
        }
    }

    /// The rule of S6: no more calls gave no answer than the second thread made moves.
    /// `moves` is the count after the second thread has ended.
    pub(crate) fn paid(premise: &str, none: u64, moves: u64) -> Result<(), String> {
        if none <= moves {
            Ok(())
        } else {
            Err(format!(
                "{premise}: {none} calls gave no answer and the name was replaced {moves} times: a call gave no answer without a replacement of its own. {NAMES_AN_ANSWER}"
            ))
        }
    }

    /// What the rounds of a case gave: the rounds that passed, the calls that were made, and
    /// the failure of the round that failed.
    pub(crate) struct Rounds {
        pub(crate) passed: u32,
        pub(crate) calls: u64,
        pub(crate) failure: Option<String>,
    }

    /// The rounds of a case. A round is `floor` calls of `one_call`, which is given the
    /// number of the round and of the call, and it goes on until the second thread has made
    /// its floor of moves in the round. It reads no time. A round fails at once when
    /// `one_call` names an answer, and when the second thread has ended before its flag was
    /// set, with how it ended in the failure.
    pub(crate) fn rounds(
        swapper: &mut Swapper,
        floor: u64,
        mut one_call: impl FnMut(u32, u64) -> Result<(), String>,
    ) -> Rounds {
        let mut done = Rounds {
            passed: 0,
            calls: 0,
            failure: None,
        };
        for round in 1..=ROUNDS {
            let start = swapper.moves();
            let mut call = 0;
            while call < floor || swapper.moves() - start < MOVES_FLOOR {
                if let Some(why) = swapper.ended() {
                    done.failure = Some(format!(
                        "round {round}, after {call} calls: the second thread ended before its flag was set: {why}"
                    ));
                    return done;
                }
                call += 1;
                done.calls += 1;
                if let Err(answer) = one_call(round, call) {
                    done.failure = Some(format!(
                        "round {round}, call {call}: {answer}. {NAMES_AN_ANSWER}"
                    ));
                    return done;
                }
            }
            done.passed += 1;
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::premise::{NoAnswers, ROUNDS, Swapper};
    use super::*;

    const HUGE: u32 = 2_147_483_647;

    fn id_of(path: &Path) -> (u64, u64) {
        let about = std::fs::symlink_metadata(path).unwrap();
        (about.dev(), about.ino())
    }

    /// Replaces what is at `link` by a new symbolic link, in one step.
    fn put(link: &Path, text: &str) {
        let spare = link.with_extension("next");
        symlink(text, &spare).unwrap();
        std::fs::rename(&spare, link).unwrap();
    }

    // Case 53 of 028 (L1, D5): what one hold gives, and that a held link keeps its number.
    #[test]
    fn case_53_a_hold_gives_what_the_handle_says_and_a_held_number_does_not_come_back() {
        let dir = tempfile::tempdir().unwrap();
        let (l, f, d) = (
            dir.path().join("l"),
            dir.path().join("f"),
            dir.path().join("d"),
        );
        symlink("x", &l).unwrap();
        std::fs::write(&f, b"file").unwrap();
        std::fs::create_dir(&d).unwrap();
        let before = id_of(&l);

        let kept = match hold_link(&l).unwrap() {
            Hold::Link(link) => link,
            other => panic!("the hold of a link is {other:?}"),
        };
        assert_eq!(kept.text, b"x");
        assert_eq!(kept.owner, effective_uid());
        assert_eq!(kept.names, 1);
        assert_eq!((kept.device, kept.number), before);
        assert!(!kept.no_follow_mount);

        assert!(matches!(hold_link(&f).unwrap(), Hold::NotALink));
        assert!(matches!(hold_link(&d).unwrap(), Hold::NotALink));
        match hold_link(&dir.path().join("missing")).unwrap() {
            Hold::NotOpened(error) => assert_eq!(error.kind(), io::ErrorKind::NotFound),
            other => panic!("the hold of a name that does not exist is {other:?}"),
        }

        for round in 0..1_000 {
            put(&l, "y");
            match hold_link(&l).unwrap() {
                Hold::Link(link) => {
                    assert_eq!(link.text, b"y", "round {round}");
                    assert_ne!(
                        (link.device, link.number),
                        (kept.device, kept.number),
                        "round {round}: a new link has the number of the held link"
                    );
                }
                other => panic!("round {round}: the hold of the new link is {other:?}"),
            }
        }
        // The held link is still the link that was opened: its handle gives the number that
        // the hold took. The hold took its text once, and that text is what an attempt keeps.
        // Asked for its text again, now that its name went to other links, the handle gives
        // the same text or no answer (D18, S3): macOS 26 gave no answer every time, and
        // premise 3 counts that. It never gives another text.
        match kept.file.metadata() {
            Ok(itself) => assert_eq!((itself.dev(), itself.ino()), (kept.device, kept.number)),
            Err(error) => assert!(is_no_answer(&error), "the held handle: {error:?}"),
        }
        assert_eq!(kept.text, b"x");
        match link_text(&kept.file) {
            Ok(text) => assert_eq!(text, b"x"),
            Err(error) => assert!(is_no_answer(&error), "the text of the held link: {error:?}"),
        }
    }

    // D18, L1: the question for a text is asked of one handle once. When the system gives no
    // answer, that is what the hold gets, so that it opens the entry again by its name: the
    // same handle is not asked a second time, because a handle on a link whose name went to
    // another may refuse its text for as long as it is held.
    #[test]
    fn a_text_that_does_not_come_is_not_asked_of_the_same_handle_again() {
        let mut asked = 0;
        let none = grown_text(|_| {
            asked += 1;
            Err(io::Error::from_raw_os_error(libc::EINVAL))
        });
        let error = none.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(is_no_answer(&error));
        assert_eq!(asked, 1);
        // Another error is no "no answer".
        assert!(!is_no_answer(&io::Error::from_raw_os_error(libc::ENOENT)));
    }

    // A second name of a link shows in the count of the hold (L4, step 2).
    #[test]
    fn a_hold_counts_the_names_of_a_link_with_a_hard_link() {
        let dir = tempfile::tempdir().unwrap();
        let (l, second) = (dir.path().join("l"), dir.path().join("second"));
        symlink("x", &l).unwrap();
        if std::fs::hard_link(&l, &second).is_err() {
            // A volume that makes no hard link to a symbolic link cannot show the count.
            return;
        }
        if !std::fs::symlink_metadata(&second)
            .unwrap()
            .file_type()
            .is_symlink()
        {
            // The system followed the link and made a second name for nothing of interest.
            return;
        }
        match hold_link(&l).unwrap() {
            Hold::Link(link) => assert_eq!(link.names, 2),
            other => panic!("{other:?}"),
        }
    }

    // Case 57 of 028 (section 6): the text of any length.
    #[test]
    fn case_57_the_buffer_for_a_text_doubles_up_to_one_mebibyte() {
        let short = grown_text(|buffer| {
            assert_eq!(buffer.len(), 1024);
            assert!(buffer.iter().all(|byte| *byte == 0));
            buffer[..10].fill(b'a');
            Ok(10)
        });
        assert_eq!(short.unwrap(), vec![b'a'; 10]);

        let mut sizes = Vec::new();
        let longer = grown_text(|buffer| {
            sizes.push(buffer.len());
            let written = buffer.len().min(1500);
            buffer[..written].fill(b'b');
            Ok(written)
        });
        assert_eq!(longer.unwrap(), vec![b'b'; 1500]);
        assert_eq!(sizes, [1024, 2048]);

        let mut sizes = Vec::new();
        let endless = grown_text(|buffer| {
            sizes.push(buffer.len());
            Ok(buffer.len())
        });
        assert_eq!(endless.unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert_eq!(sizes.first(), Some(&1024));
        assert_eq!(sizes.last(), Some(&(1024 * 1024)));
        assert!(sizes.windows(2).all(|pair| pair[1] == pair[0] * 2));

        // An error of the call is the error, and a count beyond the buffer reads no more
        // than the buffer has.
        let failed = grown_text(|_| Err(io::Error::from(io::ErrorKind::PermissionDenied)));
        assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert!(grown_text(|buffer| Ok(buffer.len() + 7)).is_err());
    }

    // Case 85 of 028 (S1, S6): premise 1, the question about an entry whose link is replaced.
    #[test]
    fn case_85_premise_1_the_question_about_an_entry_whose_link_is_replaced() {
        let _turn = premise::turn();
        let dir = tempfile::tempdir().unwrap();
        let l = dir.path().join("l");
        symlink("a", &l).unwrap();
        let mut swapper = Swapper::of_links(dir.path(), "l", ["b", "a"]);

        let mut links = 0_u64;
        let mut none = NoAnswers::default();
        let done = premise::rounds(&mut swapper, 250_000, |_, _| {
            match std::fs::symlink_metadata(&l) {
                Ok(about) if about.file_type().is_symlink() => {
                    links += 1;
                    none.answered();
                    Ok(())
                }
                // No answer is counted and fails nothing, however many came in a row: how
                // long a run gets is the outcome of a race with the second thread.
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                    none.none();
                    Ok(())
                }
                Ok(about) => Err(format!(
                    "premise 1: the question about the entry answered {:?}, which is no symbolic link",
                    about.file_type()
                )),
                Err(error) => Err(format!(
                    "premise 1: the question about the entry failed with {error:?}"
                )),
            }
        });
        // The moves are those that the stop returns: every move that can have met a call is
        // made when the second thread has ended. The count read before stands in only when
        // the stop failed, and that fails the case below.
        let read = swapper.moves();
        let stopped = swapper.stop();
        let moves = *stopped.as_ref().unwrap_or(&read);
        premise::say(&format!(
            "pero-platform: premise 1 (the question about an entry): {} of {ROUNDS} rounds passed; {} calls, {moves} moves, {links} times a symbolic link, {} times no answer, at most {} in a row; the runs by their length: {}",
            done.passed,
            done.calls,
            none.times,
            none.most,
            none.runs()
        ));
        if let Some(failure) = done.failure {
            panic!("{failure}");
        }
        stopped.unwrap();
        if let Err(unpaid) = premise::paid("premise 1", none.times, moves) {
            panic!("{unpaid}");
        }
    }

    /// What case 86 counts, and what it decides for one hold.
    #[derive(Default)]
    struct HoldTally {
        text_a: u64,
        text_b: u64,
        open: u64,
        itself: u64,
        text: u64,
        flags: u64,
        none: NoAnswers,
    }

    impl HoldTally {
        /// One hold of the name. An `Err` names an answer that the premise does not allow.
        /// A hold that gave nothing is counted and is never a failure, however many came in
        /// a row.
        fn hold(&mut self, hold: io::Result<Hold>) -> Result<(), String> {
            match hold {
                Ok(Hold::Link(link)) => {
                    self.none.answered();
                    match link.text.as_slice() {
                        b"a" => self.text_a += 1,
                        b"b" => self.text_b += 1,
                        other => {
                            return Err(format!(
                                "premise 2: the hold gave the text {:?}, which is neither a nor b",
                                String::from_utf8_lossy(other)
                            ));
                        }
                    }
                    // The handle is asked once more about itself, after the text was taken.
                    match link.file.metadata() {
                        Ok(again) if (again.dev(), again.ino()) == (link.device, link.number) => {
                            Ok(())
                        }
                        Ok(again) => Err(format!(
                            "premise 2: the handle changed its number from {:?} to {:?}",
                            (link.device, link.number),
                            (again.dev(), again.ino())
                        )),
                        Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                            self.itself += 1;
                            Ok(())
                        }
                        Err(error) => Err(format!(
                            "premise 2: the handle, asked once more about itself, failed with {error:?}"
                        )),
                    }
                }
                // Nothing is counted and fails nothing. On macOS 26 a hold loses its text
                // when its link is replaced during the hold, so how many holds in a row give
                // nothing is the outcome of a race with the second thread. The case fails by
                // the rule of `premise::paid`, when both threads have ended.
                Ok(Hold::Nothing(which)) => {
                    match which {
                        NoAnswer::Open => self.open += 1,
                        NoAnswer::Itself => self.itself += 1,
                        NoAnswer::Text => self.text += 1,
                        NoAnswer::Flags => self.flags += 1,
                    }
                    self.none.none();
                    Ok(())
                }
                Ok(Hold::NotALink) => {
                    Err("premise 2: the hold says that the entry is no link".to_owned())
                }
                Ok(Hold::NotOpened(error)) => Err(format!(
                    "premise 2: the open of the hold failed with {error:?}"
                )),
                Err(error) => Err(format!(
                    "premise 2: a question to the handle failed with {error:?}"
                )),
            }
        }

        /// The line of case 86.
        fn line(&self, passed: u32, holds: u64, moves: u64) -> String {
            format!(
                "pero-platform: premise 2 (one hold of a link): {passed} of {ROUNDS} rounds passed; {holds} holds, {moves} moves, {} times the text a, {} times the text b; no answer: {} times the open, {} times the handle about itself, {} times the text, {} times the flags, at most {} holds in a row; the runs by their length: {}",
                self.text_a,
                self.text_b,
                self.open,
                self.itself,
                self.text,
                self.flags,
                self.none.most,
                self.none.runs()
            )
        }
    }

    // Case 86 of 028 (S2, S3, S6): premise 2, one hold of a name whose link is replaced.
    #[test]
    fn case_86_premise_2_one_hold_of_a_link_that_is_replaced() {
        let _turn = premise::turn();
        let dir = tempfile::tempdir().unwrap();
        let l = dir.path().join("l");
        symlink("a", &l).unwrap();
        let mut swapper = Swapper::of_links(dir.path(), "l", ["b", "a"]);

        let mut tally = HoldTally::default();
        let done = premise::rounds(&mut swapper, 100_000, |_, _| tally.hold(hold_link(&l)));
        // The moves are those that the stop returns, as in case 85.
        let read = swapper.moves();
        let stopped = swapper.stop();
        let moves = *stopped.as_ref().unwrap_or(&read);
        premise::say(&tally.line(done.passed, done.calls, moves));
        if let Some(failure) = done.failure {
            panic!("{failure}");
        }
        stopped.unwrap();
        if let Err(unpaid) = premise::paid("premise 2", tally.none.times, moves) {
            panic!("{unpaid}");
        }
    }

    // P8 of 036 (P1, P5, P6, D8): the rule of case 86 for one hold, given built answers. On
    // a runner with macOS 26 the case as it was failed at sixteen holds in a row without an
    // answer; here sixteen, seventeen and forty in a row fail nothing and are counted, on
    // every machine.
    #[test]
    fn a_run_of_holds_without_an_answer_is_counted_and_fails_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let l = dir.path().join("l");
        symlink("a", &l).unwrap();
        let nothing = |which| Ok(Hold::Nothing(which));

        let mut tally = HoldTally::default();
        let mut holds = 0_u64;
        for _ in 0..3 {
            assert_eq!(tally.hold(nothing(NoAnswer::Text)), Ok(()));
            holds += 1;
        }
        assert_eq!(tally.hold(hold_link(&l)), Ok(()));
        holds += 1;
        for given in 1..=17 {
            assert_eq!(
                tally.hold(nothing(NoAnswer::Text)),
                Ok(()),
                "the hold number {given} in a row that gave nothing"
            );
            holds += 1;
        }
        assert_eq!(tally.hold(hold_link(&l)), Ok(()));
        holds += 1;
        for which in [NoAnswer::Open, NoAnswer::Itself, NoAnswer::Flags] {
            assert_eq!(tally.hold(nothing(which)), Ok(()));
            holds += 1;
        }
        for given in 4..=40 {
            assert_eq!(
                tally.hold(nothing(NoAnswer::Text)),
                Ok(()),
                "the hold number {given} in a row that gave nothing"
            );
            holds += 1;
        }

        assert_eq!(holds, 62);
        assert_eq!(tally.none.times, 60);
        assert_eq!(tally.none.most, 40);
        assert_eq!(tally.none.runs(), "3: 1, 17: 1, 40: 1");
        assert_eq!(
            (tally.open, tally.itself, tally.text, tally.flags),
            (1, 1, 57, 1)
        );
        assert_eq!((tally.text_a, tally.text_b), (2, 0));
        assert_eq!(
            tally.line(4, 62, 60),
            "pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 62 holds, 60 moves, 2 times the text a, 0 times the text b; no answer: 1 times the open, 1 times the handle about itself, 57 times the text, 1 times the flags, at most 40 holds in a row; the runs by their length: 3: 1, 17: 1, 40: 1"
        );

        // What the case fails for is still what it fails for.
        let (f, other) = (dir.path().join("f"), dir.path().join("other"));
        std::fs::write(&f, b"file").unwrap();
        symlink("c", &other).unwrap();
        assert_eq!(
            tally.hold(hold_link(&f)),
            Err("premise 2: the hold says that the entry is no link".to_owned())
        );
        let missing = tally
            .hold(hold_link(&dir.path().join("missing")))
            .unwrap_err();
        assert!(
            missing.starts_with("premise 2: the open of the hold failed with "),
            "{missing}"
        );
        assert_eq!(
            tally.hold(hold_link(&other)),
            Err("premise 2: the hold gave the text \"c\", which is neither a nor b".to_owned())
        );
        let failed = tally
            .hold(Err(io::Error::from(io::ErrorKind::PermissionDenied)))
            .unwrap_err();
        assert!(
            failed.starts_with("premise 2: a question to the handle failed with "),
            "{failed}"
        );
    }

    // P9 of 036 (P2, P3, D5): the rule of S6 and the count of the runs, by built counts.
    #[test]
    fn calls_without_an_answer_are_paid_by_replacements() {
        assert_eq!(premise::paid("premise 2", 0, 0), Ok(()));
        assert_eq!(premise::paid("premise 2", 40_003, 58_239), Ok(()));
        assert_eq!(premise::paid("premise 2", 7, 7), Ok(()));
        assert_eq!(
            premise::paid("premise 2", 8, 7),
            Err(
                "premise 2: 8 calls gave no answer and the name was replaced 7 times: a call gave no answer without a replacement of its own. This failure names an answer: it is never flaky and is never run again"
                    .to_owned()
            )
        );

        let mut none = NoAnswers::default();
        assert_eq!((none.times, none.most), (0, 0));
        assert_eq!(none.runs(), "none");
        none.answered();
        assert_eq!((none.times, none.most), (0, 0));
        assert_eq!(none.runs(), "none");
        for _ in 0..2 {
            none.none();
            none.answered();
        }
        none.none();
        none.none();
        assert_eq!((none.times, none.most), (4, 2));
        // The run that is still open counts with the length it has.
        assert_eq!(none.runs(), "1: 2, 2: 1");
    }

    // Case 87 of 028 (S3, S4): premise 3, a link that is held while its name gets new links.
    #[test]
    fn case_87_premise_3_a_link_that_is_held_keeps_its_number_and_its_text() {
        const REPLACEMENTS: u64 = 20_000;
        let _turn = premise::turn();
        let dir = tempfile::tempdir().unwrap();
        let l = dir.path().join("l");
        symlink("first", &l).unwrap();
        let kept = match hold_link(&l).unwrap() {
            Hold::Link(link) => link,
            other => panic!("premise 3: the hold of the link is {other:?}"),
        };
        let held = (kept.device, kept.number);

        let (mut same_number, mut changes, mut no_text) = (0_u64, 0_u64, 0_u64);
        let mut done = 0_u64;
        let mut failure = None;
        for step in 0..REPLACEMENTS {
            put(&l, &format!("t{step}"));
            done += 1;
            if id_of(&l) == held {
                same_number += 1;
            }
            match kept.file.metadata() {
                Ok(itself) if (itself.dev(), itself.ino()) == held => {}
                Ok(_) => changes += 1,
                Err(error) => {
                    failure = Some(format!(
                        "premise 3, replacement {step}: the held handle, asked about itself, failed with {error:?}"
                    ));
                    break;
                }
            }
            match link_text(&kept.file) {
                Ok(text) if text == b"first" => {}
                Ok(_) => changes += 1,
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => no_text += 1,
                Err(error) => {
                    failure = Some(format!(
                        "premise 3, replacement {step}: the held handle, asked for its text, failed with {error:?}"
                    ));
                    break;
                }
            }
        }
        premise::say(&format!(
            "pero-platform: premise 3 (a link that is held): {done} replacements, {same_number} new links with the held number, {changes} changes of the held link, {no_text} times no answer for its text"
        ));
        if let Some(failure) = failure {
            panic!("{failure}");
        }
        assert_eq!(
            (same_number, changes),
            (0, 0),
            "premise 3: a held link did not keep its number to itself, or changed"
        );
    }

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
