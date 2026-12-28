//! The one logger of the binary: lines on a writer, with the time taken from the clock.
//!
//! Minimal in task 020-skeleton: the level is fixed at `info`. Task 300 decides the final
//! form of the daemon log, and task 130 names the setting of the log level.

use std::io::Write;
use std::sync::{Mutex, PoisonError};

use log::{Level, LevelFilter, Log, Metadata, Record};
use pero_contracts::SharedClock;

/// The lowest level that is written.
const LEVEL: Level = Level::Info;

/// Writes every record of the level `info`, `warn` or `error` as one line: the time of the
/// clock when the record is written, the level, the message.
pub(crate) struct Logger<W> {
    clock: SharedClock,
    out: Mutex<W>,
}

impl<W: Write + Send> Logger<W> {
    pub(crate) fn new(clock: SharedClock, out: W) -> Logger<W> {
        Logger {
            clock,
            out: Mutex::new(out),
        }
    }
}

impl<W: Write + Send> Log for Logger<W> {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= LEVEL
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let level = match record.level() {
            Level::Error => "ERROR",
            Level::Warn => "WARN",
            Level::Info => "INFO",
            Level::Debug | Level::Trace => return,
        };
        // The line is written with one call, so lines of the daemon and of a wrapper that
        // shares its standard error do not mix. A log that cannot be written is given up.
        let line = format!("{} {level} {}\n", self.clock.now(), record.args());
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = out.write_all(line.as_bytes());
        let _ = out.flush();
    }

    fn flush(&self) {
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = out.flush();
    }
}

/// Installs the logger of the process: lines on standard error. Called once, by `main`.
pub(crate) fn install(clock: SharedClock) {
    let logger = Logger::new(clock, std::io::stderr());
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use pero_contracts::{ManualClock, Timestamp};

    use super::*;

    /// A writer that a test can read back.
    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);

    impl Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// Case 68 (M7).
    #[test]
    fn a_record_is_one_line_with_the_clock_time_and_debug_is_not_written() {
        let t0: Timestamp = "2026-12-25T03:00:00.000Z".parse().unwrap();
        let clock = ManualClock::new(t0);
        let buffer = Buffer::default();
        let logger = Logger::new(Arc::new(clock.clone()), buffer.clone());
        let write = |level: Level| {
            logger.log(
                &Record::builder()
                    .level(level)
                    .args(format_args!("listening on the socket {}", "/tmp/p.sock"))
                    .build(),
            );
        };

        for level in [
            Level::Error,
            Level::Warn,
            Level::Info,
            Level::Debug,
            Level::Trace,
        ] {
            write(level);
        }
        clock.set("2026-12-25T03:00:01.500Z".parse().unwrap());
        write(Level::Info);

        let text = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert_eq!(
            text,
            "2026-12-25T03:00:00.000Z ERROR listening on the socket /tmp/p.sock\n\
             2026-12-25T03:00:00.000Z WARN listening on the socket /tmp/p.sock\n\
             2026-12-25T03:00:00.000Z INFO listening on the socket /tmp/p.sock\n\
             2026-12-25T03:00:01.500Z INFO listening on the socket /tmp/p.sock\n"
        );
    }
}
