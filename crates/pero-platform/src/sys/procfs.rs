//! The Linux way to read the start of a process, written against a folder that is given to
//! it: plain `std` code with no foreign call, so its tests run on macOS too.

use std::fs;
use std::io;
use std::path::Path;

use crate::process::{Pid, ProcessError, ProcessStart};

/// The longest boot id, in characters.
const BOOT_ID_MAX: usize = 40;
/// The longest start time, in digits.
const START_TIME_MAX: usize = 20;
/// The position of the start time, field 22 of the stat line, among the fields that follow
/// the command name: the state, field 3, is the first of them.
const START_TIME_INDEX: usize = 19;

/// The start of process `pid` as the folder `proc_root`, which is `/proc` on a real system,
/// shows it: `linux:` + the boot id + `:` + the start time in clock ticks since boot.
pub(super) fn read_process_start(
    proc_root: &Path,
    pid: Pid,
) -> Result<Option<ProcessStart>, ProcessError> {
    // (a) The boot id comes first: without it there is no answer, also for a missing process.
    let boot_path = proc_root.join("sys/kernel/random/boot_id");
    let boot_text = fs::read_to_string(&boot_path).map_err(|source| ProcessError::Read {
        pid,
        path: boot_path.clone(),
        source,
    })?;
    let boot_id = boot_text.trim();
    let boot_id_is_valid = (1..=BOOT_ID_MAX).contains(&boot_id.len())
        && boot_id
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f' | b'-'));
    if !boot_id_is_valid {
        return Err(ProcessError::Malformed {
            pid,
            path: boot_path,
        });
    }

    // (b) The stat line. It is read as bytes: the command name need not be UTF-8.
    let stat_path = proc_root.join(pid.get().to_string()).join("stat");
    let stat = match fs::read(&stat_path) {
        Ok(stat) => stat,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        // The process ended between the opening of the file and the read.
        Err(error) if error.raw_os_error() == Some(libc::ESRCH) => return Ok(None),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Err(ProcessError::NotPermitted { pid });
        }
        Err(source) => {
            return Err(ProcessError::Read {
                pid,
                path: stat_path,
                source,
            });
        }
    };
    let malformed = || ProcessError::Malformed {
        pid,
        path: stat_path.clone(),
    };

    // (c) The fields are counted after the last `)`: the command name, in parentheses, may
    // itself hold spaces and parentheses.
    let after_name = stat
        .iter()
        .rposition(|byte| *byte == b')')
        .and_then(|index| stat.get(index + 1..))
        .ok_or_else(malformed)?;
    let mut fields = after_name
        .split(u8::is_ascii_whitespace)
        .filter(|field| !field.is_empty());
    let state = fields.next().ok_or_else(malformed)?;
    // A process that has ended and waits to be collected, or is being removed, is not running.
    if matches!(state, b"Z" | b"X" | b"x") {
        return Ok(None);
    }

    // (d) The start time, in the digits written there. The state was the field with index 0.
    let start_time = fields.nth(START_TIME_INDEX - 1).ok_or_else(malformed)?;
    let start_time_is_valid = (1..=START_TIME_MAX).contains(&start_time.len())
        && start_time.iter().all(u8::is_ascii_digit);
    if !start_time_is_valid {
        return Err(malformed());
    }
    let start_time = std::str::from_utf8(start_time).map_err(|_| malformed())?;

    format!("linux:{boot_id}:{start_time}")
        .parse::<ProcessStart>()
        .map(Some)
        .map_err(|_| malformed())
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;

    const BOOT_ID: &str = "2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51";

    fn pid(raw: u32) -> Pid {
        Pid::new(raw).unwrap()
    }

    /// One line in the form of `/proc/<pid>/stat`: 52 fields, of which the command name, the
    /// state and field 22 are given.
    fn stat_line(command: &str, state: &str, start_time: &str) -> String {
        let mut fields = vec!["4242".to_owned(), command.to_owned(), state.to_owned()];
        // Fields 4 to 21.
        fields.extend((4..=21).map(|number| number.to_string()));
        fields.push(start_time.to_owned());
        // Fields 23 to 52.
        fields.extend((23..=52).map(|number| number.to_string()));
        format!("{}\n", fields.join(" "))
    }

    /// A folder in the shape of `/proc`.
    struct FakeProc {
        dir: TempDir,
    }

    impl FakeProc {
        fn new() -> FakeProc {
            let dir = tempfile::tempdir().unwrap();
            fs::create_dir_all(dir.path().join("sys/kernel/random")).unwrap();
            fs::create_dir_all(dir.path().join("4242")).unwrap();
            let fake = FakeProc { dir };
            fake.set_boot_id(&format!("{BOOT_ID}\n"));
            fake.set_stat(&stat_line("(sleep)", "S", "8412345"));
            fake
        }

        fn root(&self) -> &Path {
            self.dir.path()
        }

        fn boot_path(&self) -> PathBuf {
            self.root().join("sys/kernel/random/boot_id")
        }

        fn stat_path(&self) -> PathBuf {
            self.root().join("4242/stat")
        }

        fn set_boot_id(&self, content: &str) {
            fs::write(self.boot_path(), content).unwrap();
        }

        fn set_stat(&self, content: &str) {
            fs::write(self.stat_path(), content).unwrap();
        }

        fn read(&self, raw: u32) -> Result<Option<ProcessStart>, ProcessError> {
            read_process_start(self.root(), pid(raw))
        }
    }

    // Test case 42.
    #[test]
    fn case_42_the_start_is_the_boot_id_and_field_22() {
        let fake = FakeProc::new();
        let start = fake.read(4242).unwrap().unwrap();
        let expected = "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345";
        assert_eq!(start.as_str(), expected);
        assert_eq!(expected.parse::<ProcessStart>().unwrap(), start);
    }

    // Test case 43.
    #[test]
    fn case_43_other_stat_lines_that_are_read() {
        let fake = FakeProc::new();

        // (a) A command name with spaces and parentheses.
        fake.set_stat(&stat_line("(a) R (b c)", "S", "77"));
        let start = fake.read(4242).unwrap().unwrap();
        assert!(start.as_str().ends_with(":77"), "{start}");
        assert_eq!(start.as_str(), format!("linux:{BOOT_ID}:77"));

        // (b) A process that has ended.
        for state in ["Z", "X", "x"] {
            fake.set_stat(&stat_line("(sleep)", state, "8412345"));
            assert!(matches!(fake.read(4242), Ok(None)), "state {state}");
        }

        // (c) A process that has no folder.
        assert!(matches!(fake.read(4243), Ok(None)));

        // (d) The longest boot id and the longest start time.
        fake.set_boot_id(&"a".repeat(40));
        fake.set_stat(&stat_line("(sleep)", "S", &"9".repeat(20)));
        let start = fake.read(4242).unwrap().unwrap();
        assert_eq!(start.as_str().chars().count(), 67);
        assert_eq!(
            start.as_str(),
            format!("linux:{}:{}", "a".repeat(40), "9".repeat(20))
        );
    }

    // Test case 44.
    #[test]
    fn case_44_what_cannot_be_read_is_an_error_and_not_a_dead_process() {
        // (a) No boot id file: for a process that exists and for one that does not.
        let fake = FakeProc::new();
        fs::remove_file(fake.boot_path()).unwrap();
        for raw in [4242, 4243] {
            match fake.read(raw) {
                Err(ProcessError::Read {
                    pid: failed, path, ..
                }) => {
                    assert_eq!(failed, pid(raw));
                    assert_eq!(path, fake.boot_path());
                }
                other => panic!("process {raw}: {other:?}"),
            }
        }

        // (b) A boot id that is not one.
        let fake = FakeProc::new();
        let too_long = "a".repeat(41);
        for content in ["", "\n", "2B0E", "boot id", too_long.as_str()] {
            fake.set_boot_id(content);
            match fake.read(4242) {
                Err(ProcessError::Malformed { pid: failed, path }) => {
                    assert_eq!(failed, pid(4242));
                    assert_eq!(path, fake.boot_path());
                }
                other => panic!("boot id {content:?}: {other:?}"),
            }
        }

        // (c) A stat line that is not one.
        let fake = FakeProc::new();
        let too_many_digits = "9".repeat(21);
        let lines = [
            "4242 sleep S 1 2 3\n".to_owned(),
            "4242 (sleep) S 1 2 3\n".to_owned(),
            stat_line("(sleep)", "S", "-5"),
            stat_line("(sleep)", "S", "7x"),
            stat_line("(sleep)", "S", &too_many_digits),
        ];
        for line in &lines {
            fake.set_stat(line);
            match fake.read(4242) {
                Err(ProcessError::Malformed { pid: failed, path }) => {
                    assert_eq!(failed, pid(4242));
                    assert_eq!(path, fake.stat_path());
                }
                other => panic!("stat line {line:?}: {other:?}"),
            }
        }

        // (d) The stat file is a folder.
        let fake = FakeProc::new();
        fs::remove_file(fake.stat_path()).unwrap();
        fs::create_dir(fake.stat_path()).unwrap();
        match fake.read(4242) {
            Err(ProcessError::Read {
                pid: failed, path, ..
            }) => {
                assert_eq!(failed, pid(4242));
                assert_eq!(path, fake.stat_path());
            }
            other => panic!("{other:?}"),
        }

        // (e) The stat file may not be read. Root may read everything, so not as root.
        if crate::current_uid() != 0 {
            let fake = FakeProc::new();
            fs::set_permissions(fake.stat_path(), fs::Permissions::from_mode(0o000)).unwrap();
            match fake.read(4242) {
                Err(ProcessError::NotPermitted { pid: failed }) => assert_eq!(failed, pid(4242)),
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn a_stat_line_that_ends_after_the_command_name_or_the_state_is_malformed() {
        let fake = FakeProc::new();
        for line in ["4242 (sleep)", "4242 (sleep) ", "4242 (sleep) S\n"] {
            fake.set_stat(line);
            assert!(
                matches!(fake.read(4242), Err(ProcessError::Malformed { .. })),
                "{line:?}"
            );
        }
    }

    #[test]
    fn a_command_name_that_is_not_utf8_is_read() {
        let fake = FakeProc::new();
        let mut line = b"4242 (\xff\xfe) S ".to_vec();
        line.extend(
            stat_line("(x)", "S", "55")
                .bytes()
                .skip("4242 (x) S ".len()),
        );
        fs::write(fake.stat_path(), line).unwrap();
        let start = fake.read(4242).unwrap().unwrap();
        assert_eq!(start.as_str(), format!("linux:{BOOT_ID}:55"));
    }
}
