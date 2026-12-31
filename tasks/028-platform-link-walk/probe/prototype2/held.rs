//! Prototype of the design of 028-platform-link-walk, in a scratch copy: a handle on a
//! symbolic link, with what the handle says about the link. Not product code.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

/// A symbolic link that is held open, and what its handle said.
#[derive(Debug)]
pub struct HeldLink {
    /// The handle. While it is open the file number of the link is not given to another file.
    pub file: File,
    /// The device of the link.
    pub device: u64,
    /// The file number of the link.
    pub number: u64,
    /// The owner of the link.
    pub owner: u32,
    /// The text of the link.
    pub text: Vec<u8>,
    /// Whether the mount of the link forbids following symbolic links. Always false on macOS.
    pub no_follow_mount: bool,
}

#[cfg(target_os = "linux")]
fn link_flags() -> i32 {
    libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC
}

#[cfg(target_os = "macos")]
fn link_flags() -> i32 {
    libc::O_SYMLINK | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC
}

#[cfg(target_os = "linux")]
fn text_of(link: &File) -> io::Result<Vec<u8>> {
    let mut buffer = vec![0_u8; 4097];
    // SAFETY: prototype; the buffer lives until the call has returned.
    #[allow(unsafe_code)]
    let n = unsafe {
        libc::readlinkat(
            link.as_raw_fd(),
            c"".as_ptr(),
            buffer.as_mut_ptr().cast(),
            buffer.len(),
        )
    };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    buffer.truncate(usize::try_from(n).unwrap_or(0));
    Ok(buffer)
}

#[cfg(target_os = "macos")]
fn text_of(link: &File) -> io::Result<Vec<u8>> {
    let mut buffer = vec![0_u8; 1025];
    // SAFETY: prototype; the buffer lives until the call has returned.
    #[allow(unsafe_code)]
    let n = unsafe { libc::freadlink(link.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    buffer.truncate(usize::try_from(n).unwrap_or(0));
    Ok(buffer)
}

#[cfg(target_os = "linux")]
fn no_follow_mount(link: &File) -> io::Result<bool> {
    /// `ST_NOSYMFOLLOW` of include/linux/statfs.h.
    const ST_NOSYMFOLLOW: u64 = 0x2000;
    let mut answer = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: prototype; the structure lives until the call has returned.
    #[allow(unsafe_code)]
    let result = unsafe { libc::fstatvfs(link.as_raw_fd(), answer.as_mut_ptr()) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: prototype; the call succeeded and filled the structure, which was zeroed.
    #[allow(unsafe_code)]
    let flags = unsafe { answer.assume_init() }.f_flag;
    #[allow(clippy::unnecessary_cast, clippy::cast_sign_loss)]
    Ok(flags as u64 & ST_NOSYMFOLLOW != 0)
}

#[cfg(target_os = "macos")]
#[allow(clippy::unnecessary_wraps)]
fn no_follow_mount(_link: &File) -> io::Result<bool> {
    Ok(false)
}

/// Opens the entry at `path` itself, without following a link at its last part, and says
/// what the handle is. `None` when the entry is no symbolic link.
pub fn hold_link(path: &Path) -> io::Result<Option<HeldLink>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(link_flags())
        .open(path)?;
    let about = file.metadata()?;
    if !about.file_type().is_symlink() {
        return Ok(None);
    }
    let text = text_of(&file)?;
    let no_follow_mount = no_follow_mount(&file)?;
    Ok(Some(HeldLink {
        device: about.dev(),
        number: about.ino(),
        owner: about.uid(),
        text,
        no_follow_mount,
        file,
    }))
}
