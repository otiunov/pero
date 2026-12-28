//! Which system the process runs on, as a value.

use crate::sys;

/// A system that Pero runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    /// Linux.
    Linux,
    /// macOS.
    Macos,
}

impl Platform {
    /// The system this process runs on.
    pub const fn current() -> Platform {
        sys::PLATFORM
    }
}
