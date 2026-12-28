//! The test clock file (H2): the time of every `pero` process of a sandbox.

use std::path::{Path, PathBuf};

use pero_contracts::{Duration, Timestamp};
use pero_platform::write_atomic;

/// The time every sandbox starts at: `2026-12-25T03:00:00.000Z`.
pub fn t0() -> Timestamp {
    match "2026-12-25T03:00:00.000Z".parse() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("the start time of a sandbox is not a timestamp: {error}"),
    }
}

/// A test clock file.
pub struct TestClock {
    path: PathBuf,
}

impl TestClock {
    /// Creates the file with this time. `path` is absolute.
    pub fn create(path: impl Into<PathBuf>, now: Timestamp) -> TestClock {
        let path = path.into();
        assert!(
            path.is_absolute(),
            "the path of a test clock file must be absolute: {}",
            path.display()
        );
        let clock = TestClock { path };
        clock.set(now);
        clock
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The time the file holds.
    pub fn now(&self) -> Timestamp {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) => panic!(
                "cannot read the test clock file {}: {error}",
                self.path.display()
            ),
        };
        match text.trim().parse() {
            Ok(timestamp) => timestamp,
            Err(error) => panic!(
                "the test clock file {} does not hold a timestamp: {error}",
                self.path.display()
            ),
        }
    }

    /// Replaces the file with one that holds this time.
    pub fn set(&self, now: Timestamp) {
        // Through a temporary file and a rename, so a process that reads the file at this
        // moment sees the old time or the new one.
        if let Err(error) = write_atomic(&self.path, now.to_string().as_bytes()) {
            panic!(
                "cannot write the test clock file {}: {error}",
                self.path.display()
            );
        }
    }

    /// `set(now() + by)`; returns the new time.
    pub fn advance(&self, by: Duration) -> Timestamp {
        let now = self.now();
        let Some(next) = now.checked_add(by) else {
            panic!("the test clock cannot be moved from {now} by {by}: the time is out of range");
        };
        self.set(next);
        next
    }
}
