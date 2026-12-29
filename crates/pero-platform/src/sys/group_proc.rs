//! The Linux way to tell which processes are in a process group, written against a folder and
//! an own process id that are given to it: plain `std` code with no foreign call, so its
//! tests run on macOS too. On a real system the folder is the process folder of the system.

use std::fs;
use std::io;
use std::path::Path;

use crate::group::{Membership, ProcessGroupError};
use crate::process::Pid;

/// The longest name of a process folder, and the longest number of a stat line, in digits.
const DIGITS_MAX: usize = 10;
/// The position of the process group, field 5 of the stat line, among the fields that follow
/// the command name: the state, field 3, is the first of them, with the index 0.
const GROUP_INDEX: usize = 2;
/// The position of the number of threads, field 20, among the same fields.
const THREADS_INDEX: usize = 17;

/// The list of one round of a look. Before the first list of a look, and only then, it is
/// checked that the folder shows the calling process.
pub(super) fn list_round(
    proc_root: &Path,
    own: Pid,
    group: Pid,
    first: bool,
) -> Result<Vec<Pid>, ProcessGroupError> {
    if first {
        check_own_view(proc_root, own, group)?;
    }
    list_processes(proc_root, group)
}

/// Checks that `proc_root` is the list of the processes that the caller lives among: its
/// entry `self` is a symbolic link whose target is the decimal text of `own`.
fn check_own_view(proc_root: &Path, own: Pid, group: Pid) -> Result<(), ProcessGroupError> {
    let path = proc_root.join("self");
    let target = match fs::read_link(&path) {
        Ok(target) => target,
        Err(source) => {
            return Err(ProcessGroupError::Read {
                group,
                path,
                source,
            });
        }
    };
    if target.as_os_str().as_encoded_bytes() == own.get().to_string().as_bytes() {
        Ok(())
    } else {
        Err(ProcessGroupError::Foreign { group, path })
    }
}

/// The process ids that `proc_root` holds: the names of its entries that are process ids, in
/// the order in which the folder gives them. The folder is read to its end, and nothing of
/// an entry is opened.
fn list_processes(proc_root: &Path, group: Pid) -> Result<Vec<Pid>, ProcessGroupError> {
    let read_error = |source: io::Error| ProcessGroupError::Read {
        group,
        path: proc_root.to_path_buf(),
        source,
    };
    let mut ids = Vec::new();
    for entry in fs::read_dir(proc_root).map_err(read_error)? {
        let name = entry.map_err(read_error)?.file_name();
        if let Some(id) = id_of_name(name.as_encoded_bytes()) {
            ids.push(id);
        }
    }
    Ok(ids)
}

/// The process id that the name of an entry stands for: 1 to 10 ASCII digits whose number is
/// from 1 to 2 147 483 647. `None` for every other name.
fn id_of_name(name: &[u8]) -> Option<Pid> {
    if name.first() == Some(&b'-') {
        return None;
    }
    let number = number_of(name)?;
    Pid::new(u32::try_from(number).ok()?).ok()
}

/// The number that a field holds: an optional `-` followed by 1 to 10 ASCII digits, which
/// always fits the type. `None` for anything else.
fn number_of(field: &[u8]) -> Option<i64> {
    let digits = field.strip_prefix(b"-").unwrap_or(field);
    if !(1..=DIGITS_MAX).contains(&digits.len()) || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(field).ok()?.parse().ok()
}

/// One examination: the class of process `pid` for `group`, from its stat file under
/// `proc_root`.
pub(super) fn examine_process(
    proc_root: &Path,
    pid: Pid,
    group: Pid,
) -> Result<Membership, ProcessGroupError> {
    let path = proc_root.join(pid.get().to_string()).join("stat");
    // The file is read as bytes: the command name need not be UTF-8.
    let stat = match fs::read(&path) {
        Ok(stat) => stat,
        // The process was gone when the path was looked up.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Membership::Gone),
        // The process went while the file was opened or read.
        Err(error) if error.raw_os_error() == Some(libc::ESRCH) => return Ok(Membership::Gone),
        // The system hides the process from the caller. The kind covers both error numbers:
        // the one of a hidden process folder and the one of a file mode.
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Ok(Membership::Outside);
        }
        Err(source) => {
            return Err(ProcessGroupError::Read {
                group,
                path,
                source,
            });
        }
    };
    match class_of_stat(&stat, group) {
        Some(class) => Ok(class),
        None => Err(ProcessGroupError::Malformed { group, path }),
    }
}

/// The class that the content of a stat file gives its process for `group`; `None` when the
/// content is no stat line.
///
/// The fields are counted after the last `)`: the command name, in parentheses, may itself
/// hold spaces and parentheses. The process group and the number of threads are parsed for
/// every line, whatever its group.
fn class_of_stat(stat: &[u8], group: Pid) -> Option<Membership> {
    let after_name = stat
        .iter()
        .rposition(|byte| *byte == b')')
        .and_then(|index| stat.get(index.checked_add(1)?..))?;
    let mut fields = after_name
        .split(u8::is_ascii_whitespace)
        .filter(|field| !field.is_empty());
    // Each `nth` counts from the field after the one that was taken last.
    let state = fields.next()?;
    let process_group = number_of(fields.nth(GROUP_INDEX.checked_sub(1)?)?)?;
    let threads = number_of(fields.nth(THREADS_INDEX.checked_sub(GROUP_INDEX)?.checked_sub(1)?)?)?;

    // The system writes -1 for a process that it is removing: its group can no longer be
    // known.
    if process_group < 0 {
        return Some(Membership::Gone);
    }
    if process_group != i64::from(group.get()) {
        return Some(Membership::Outside);
    }
    Some(match state {
        b"X" | b"x" => Membership::Gone,
        // A program whose first thread has ended while another runs shows this state too; an
        // ended process has one thread left.
        b"Z" if threads >= 2 => Membership::Member,
        b"Z" => Membership::Gone,
        _ => Membership::Member,
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::Membership::{Gone, Member, Outside};
    use super::*;
    use crate::group::look_at_group;

    const G: u32 = 4242;

    fn pid(raw: u32) -> Pid {
        Pid::new(raw).unwrap()
    }

    /// One line in the form of a stat file: 52 fields, of which the command name, the state
    /// (field 3), the process group (field 5) and the number of threads (field 20) are given.
    fn stat_line(command: &str, state: &str, group: &str, threads: &str) -> String {
        let mut fields = vec!["900".to_owned(), command.to_owned(), state.to_owned()];
        fields.push("1".to_owned());
        fields.push(group.to_owned());
        // Fields 6 to 19.
        fields.extend((6..=19).map(|number| number.to_string()));
        fields.push(threads.to_owned());
        // Fields 21 to 52.
        fields.extend((21..=52).map(|number| number.to_string()));
        assert_eq!(fields.len(), 52);
        format!("{}\n", fields.join(" "))
    }

    fn class(state: &str, group: &str, threads: &str) -> Option<Membership> {
        class_of_stat(
            stat_line("(sleep)", state, group, threads).as_bytes(),
            pid(G),
        )
    }

    /// A folder in the place of the process folder of the system.
    struct FakeProc {
        dir: TempDir,
    }

    impl FakeProc {
        fn new() -> FakeProc {
            FakeProc {
                dir: tempfile::tempdir().unwrap(),
            }
        }

        /// The folder of unit case 28: `self` linked to `7`, process 7 in the group 7 and
        /// process 100 in the group 100.
        fn of_case_28() -> FakeProc {
            let fake = FakeProc::new();
            fake.link_self("7");
            fake.set_stat(7, &stat_line("(test)", "R", "7", "1"));
            fake.set_stat(100, &stat_line("(sleep)", "S", "100", "1"));
            fake
        }

        fn root(&self) -> &Path {
            self.dir.path()
        }

        fn self_path(&self) -> PathBuf {
            self.root().join("self")
        }

        fn stat_path(&self, raw: u32) -> PathBuf {
            self.root().join(raw.to_string()).join("stat")
        }

        fn link_self(&self, target: &str) {
            symlink(target, self.self_path()).unwrap();
        }

        fn set_stat(&self, raw: u32, content: &str) {
            fs::create_dir_all(self.root().join(raw.to_string())).unwrap();
            fs::write(self.stat_path(raw), content).unwrap();
        }

        fn examine(&self, raw: u32) -> Result<Membership, ProcessGroupError> {
            examine_process(self.root(), pid(raw), pid(G))
        }

        /// The whole Linux look: the rule of the look over this folder.
        fn look(&self, group: u32, own: u32) -> Result<bool, ProcessGroupError> {
            let group = pid(group);
            look_at_group(
                group,
                |first| list_round(self.root(), pid(own), group, first),
                |id| examine_process(self.root(), id, group),
            )
        }
    }

    // Test case 23.
    #[test]
    fn case_23_the_class_of_a_stat_line() {
        // (a) Every state but the ended ones is a member; a stopped process is one.
        for state in ["R", "S", "D", "I", "T", "t"] {
            assert_eq!(class(state, "4242", "1"), Some(Member), "state {state}");
        }
        // (b) Ended: a member only while another thread runs.
        assert_eq!(class("Z", "4242", "1"), Some(Gone));
        assert_eq!(class("Z", "4242", "0"), Some(Gone));
        assert_eq!(class("Z", "4242", "2"), Some(Member));
        assert_eq!(class("Z", "4242", "3"), Some(Member));
        // (c) Being removed, whatever the number of threads.
        for state in ["X", "x"] {
            for threads in ["0", "1", "2"] {
                assert_eq!(class(state, "4242", threads), Some(Gone), "state {state}");
            }
        }
        // (d) No group any more: gone, and not outside.
        for state in ["R", "S", "Z", "X", "x", "T"] {
            assert_eq!(class(state, "-1", "0"), Some(Gone), "state {state}");
            assert_eq!(class(state, "-1", "2"), Some(Gone), "state {state}");
        }
        assert_eq!(class("S", "-7", "1"), Some(Gone));
        // (e) Another group, whatever the state.
        for group in ["77", "0", "424", "42420"] {
            for state in ["S", "Z", "X"] {
                assert_eq!(class(state, group, "1"), Some(Outside), "{state} {group}");
                assert_eq!(class(state, group, "2"), Some(Outside), "{state} {group}");
            }
        }
        // (f) The fields are counted after the last `)`: read from the first one, this line
        // is an ended process of the group 77.
        let line = stat_line("((x) Z 1 77 1) S (y z)", "S", "4242", "1");
        assert_eq!(class_of_stat(line.as_bytes(), pid(G)), Some(Member));

        // A command name that is not UTF-8 is read.
        let mut line = b"900 (\xff\xfe) ".to_vec();
        line.extend(
            stat_line("(x)", "T", "4242", "1")
                .bytes()
                .skip("900 (x) ".len()),
        );
        assert_eq!(class_of_stat(&line, pid(G)), Some(Member));

        // The largest numbers that a field may hold.
        assert_eq!(class("S", "2147483647", "9999999999"), Some(Outside));
        assert_eq!(class("Z", "4242", "9999999999"), Some(Member));
        // A line without the line feed, and one that ends with the number of threads.
        let line = stat_line("(sleep)", "S", "4242", "1");
        assert_eq!(
            class_of_stat(line.trim_end().as_bytes(), pid(G)),
            Some(Member)
        );
        let short = "900 (sleep) Z 1 4242 6 7 8 9 10 11 12 13 14 15 16 17 18 19 2";
        assert_eq!(class_of_stat(short.as_bytes(), pid(G)), Some(Member));
    }

    // Test case 24, over the content alone.
    #[test]
    fn case_24_a_content_that_is_no_stat_line_has_no_class() {
        let seventeen = "900 (sleep) S 1 4242 6 7 8 9 10 11 12 13 14 15 16 17 18 19";
        let contents = [
            String::new(),
            "900 sleep S 1 4242 6 7 8 9 10 11 12 13 14 15 16 17 18 19 1 21\n".to_owned(),
            "900 (sleep)".to_owned(),
            "900 (sleep) \n".to_owned(),
            seventeen.to_owned(),
            stat_line("(sleep)", "S", "x7", "1"),
            stat_line("(sleep)", "S", "+7", "1"),
            stat_line("(sleep)", "S", "7.0", "1"),
            stat_line("(sleep)", "S", "-", "1"),
            stat_line("(sleep)", "S", &"1".repeat(20), "1"),
            stat_line("(sleep)", "S", &"1".repeat(11), "1"),
            stat_line("(sleep)", "S", "4242", "1x"),
            stat_line("(sleep)", "S", "4242", "-"),
            stat_line("(sleep)", "S", "4242", &"1".repeat(11)),
            // The line of another group is parsed whole too.
            stat_line("(sleep)", "S", "77", "1x"),
            stat_line("(sleep)", "Z", "-1", "1x"),
        ];
        for content in &contents {
            assert_eq!(
                class_of_stat(content.as_bytes(), pid(G)),
                None,
                "{content:?}"
            );
        }
        // Seventeen fields are one too few, and eighteen are enough.
        assert_eq!(
            class_of_stat(format!("{seventeen} 1").as_bytes(), pid(G)),
            Some(Member)
        );
    }

    // Test case 24, through the examination: the error names the file.
    #[test]
    fn case_24_a_stat_file_that_is_no_stat_line_is_malformed_with_its_path() {
        let fake = FakeProc::new();
        let contents = [
            String::new(),
            "900 sleep S 1 4242\n".to_owned(),
            "900 (sleep)".to_owned(),
            "900 (sleep) S 1 4242 6 7 8 9 10 11 12 13 14 15 16 17 18 19".to_owned(),
            stat_line("(sleep)", "S", "x7", "1"),
            stat_line("(sleep)", "S", "+7", "1"),
            stat_line("(sleep)", "S", "7.0", "1"),
            stat_line("(sleep)", "S", "-", "1"),
            stat_line("(sleep)", "S", &"1".repeat(20), "1"),
            stat_line("(sleep)", "S", "4242", "1x"),
            stat_line("(sleep)", "S", "77", "1x"),
        ];
        for content in &contents {
            fake.set_stat(4243, content);
            match fake.examine(4243) {
                Err(ProcessGroupError::Malformed { group, path }) => {
                    assert_eq!(group, pid(G));
                    assert_eq!(path, fake.stat_path(4243));
                }
                other => panic!("content {content:?}: {other:?}"),
            }
        }
    }

    // Test case 25.
    #[test]
    fn case_25_the_examination_of_a_process_folder() {
        let fake = FakeProc::new();

        // (a) No folder.
        assert_eq!(fake.examine(4243).unwrap(), Gone);

        // (b) A folder without the file.
        fs::create_dir(fake.root().join("4244")).unwrap();
        assert_eq!(fake.examine(4244).unwrap(), Gone);

        // (c) The file is a folder.
        fs::create_dir_all(fake.stat_path(4245)).unwrap();
        match fake.examine(4245) {
            Err(ProcessGroupError::Read { group, path, .. }) => {
                assert_eq!(group, pid(G));
                assert_eq!(path, fake.stat_path(4245));
            }
            other => panic!("{other:?}"),
        }

        // (d) The file may not be read. Root may read every file and so cannot produce the
        // state, so not as root.
        if crate::current_uid() == 0 {
            // A passing test hides what the print macros write, so the line goes to the
            // handle directly.
            std::io::stderr()
                .lock()
                .write_all(b"pero-platform: unit case 25 (d) did not run: the tests run as root\n")
                .unwrap();
        } else {
            fake.set_stat(4246, &stat_line("(sleep)", "S", "4242", "1"));
            fs::set_permissions(fake.stat_path(4246), fs::Permissions::from_mode(0o000)).unwrap();
            assert_eq!(fake.examine(4246).unwrap(), Outside);
        }

        // (e) A member.
        fake.set_stat(4247, &stat_line("(sleep)", "S", "4242", "1"));
        assert_eq!(fake.examine(4247).unwrap(), Member);

        // The class is the one of the content.
        fake.set_stat(4248, &stat_line("(sleep)", "S", "77", "1"));
        assert_eq!(fake.examine(4248).unwrap(), Outside);
        fake.set_stat(4249, &stat_line("(sleep)", "Z", "4242", "1"));
        assert_eq!(fake.examine(4249).unwrap(), Gone);
    }

    // Test case 26.
    #[test]
    fn case_26_the_list_is_the_entries_that_are_process_ids() {
        let fake = FakeProc::new();
        for name in [
            "1",
            "42",
            "4242",
            "2147483647",
            "sys",
            "12a",
            "a12",
            "-5",
            "0",
            "2147483648",
            "99999999999",
        ] {
            fs::create_dir(fake.root().join(name)).unwrap();
        }
        fake.link_self("42");
        symlink("42/task/42", fake.root().join("thread-self")).unwrap();

        // (a)
        let mut ids: Vec<u32> = list_processes(fake.root(), pid(G))
            .unwrap()
            .iter()
            .map(|id| id.get())
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![1, 42, 4242, 2_147_483_647]);

        // An entry that is a file counts by its name too: nothing of an entry is opened.
        fs::write(fake.root().join("77"), "").unwrap();
        assert_eq!(list_processes(fake.root(), pid(G)).unwrap().len(), 5);

        // (b) A folder that does not exist, and (c) a path that is a file.
        let missing = fake.root().join("missing");
        let file = fake.root().join("77");
        for path in [missing, file] {
            match list_processes(&path, pid(G)) {
                Err(ProcessGroupError::Read {
                    group,
                    path: failed,
                    ..
                }) => {
                    assert_eq!(group, pid(G));
                    assert_eq!(failed, path);
                }
                other => panic!("{}: {other:?}", path.display()),
            }
        }
    }

    #[test]
    fn the_name_of_a_process_folder_is_one_to_ten_digits_from_one_to_the_largest_id() {
        assert_eq!(id_of_name(b"1"), Some(pid(1)));
        assert_eq!(id_of_name(b"2147483647"), Some(pid(2_147_483_647)));
        for name in [
            &b""[..],
            b"0",
            b"-5",
            b"-0",
            b"+5",
            b"2147483648",
            b"9999999999",
            b"99999999999",
            b"12a",
            b"a12",
            b" 12",
            b"1.0",
            b"self",
            b"\xff",
        ] {
            assert_eq!(id_of_name(name), None, "{name:?}");
        }
    }

    // Test case 27.
    #[test]
    fn case_27_the_own_view_of_the_folder() {
        let own = pid(7);
        let read_error = |fake_root: &Path| match check_own_view(fake_root, own, pid(G)) {
            Err(ProcessGroupError::Read { group, path, .. }) => {
                assert_eq!(group, pid(G));
                assert_eq!(path, fake_root.join("self"));
            }
            other => panic!("{other:?}"),
        };
        let foreign = |fake_root: &Path| match check_own_view(fake_root, own, pid(G)) {
            Err(ProcessGroupError::Foreign { group, path }) => {
                assert_eq!(group, pid(G));
                assert_eq!(path, fake_root.join("self"));
            }
            other => panic!("{other:?}"),
        };

        // (a)
        let fake = FakeProc::new();
        fake.link_self("7");
        check_own_view(fake.root(), own, pid(G)).unwrap();

        // (b) No `self`.
        let fake = FakeProc::new();
        read_error(fake.root());

        // (c) The link names another process.
        let fake = FakeProc::new();
        fake.link_self("4243");
        foreign(fake.root());

        // (d) The link names no process, or the own id in another text.
        for target in ["abc", "07", "7/", "77", "/proc/7"] {
            let fake = FakeProc::new();
            fake.link_self(target);
            foreign(fake.root());
        }

        // (e) `self` is a regular file, although it holds the id.
        let fake = FakeProc::new();
        fs::write(fake.self_path(), "7").unwrap();
        read_error(fake.root());

        // (f) The folder itself does not exist.
        let fake = FakeProc::new();
        read_error(&fake.root().join("missing"));
    }

    // Test case 28.
    #[test]
    fn case_28_the_whole_look_over_a_folder() {
        let ended_leader = stat_line("(sh)", "Z", "4242", "1");
        let stopped = stat_line("(sleep)", "T", "4242", "1");

        // (a) Nobody of the group.
        let fake = FakeProc::of_case_28();
        assert!(matches!(fake.look(G, 7), Ok(false)));

        // (b) The ended leader alone.
        let fake = FakeProc::of_case_28();
        fake.set_stat(4242, &ended_leader);
        assert!(matches!(fake.look(G, 7), Ok(false)));

        // (c) With a stopped member.
        let fake = FakeProc::of_case_28();
        fake.set_stat(4242, &ended_leader);
        fake.set_stat(4300, &stopped);
        assert!(matches!(fake.look(G, 7), Ok(true)));

        // (d) The first thread has ended, another runs.
        let fake = FakeProc::of_case_28();
        fake.set_stat(4242, &stat_line("(python3)", "Z", "4242", "2"));
        assert!(matches!(fake.look(G, 7), Ok(true)));

        // (e) An empty process folder: its process went after it was listed.
        let fake = FakeProc::of_case_28();
        fs::create_dir(fake.root().join("5000")).unwrap();
        assert!(matches!(fake.look(G, 7), Ok(false)));

        // (f) A file that cannot be parsed is an error and not "no": no process is a member,
        // so every file is read, in whatever order the folder gives them.
        let fake = FakeProc::of_case_28();
        fake.set_stat(4242, &ended_leader);
        fake.set_stat(5001, "5001 sleep S 1 4242\n");
        match fake.look(G, 7) {
            Err(ProcessGroupError::Malformed { group, path }) => {
                assert_eq!(group, pid(G));
                assert_eq!(path, fake.stat_path(5001));
            }
            other => panic!("{other:?}"),
        }

        // (g) Without `self` the answer is an error, although a member is there.
        let fake = FakeProc::of_case_28();
        fake.set_stat(4242, &ended_leader);
        fake.set_stat(4300, &stopped);
        fs::remove_file(fake.self_path()).unwrap();
        match fake.look(G, 7) {
            Err(ProcessGroupError::Read { group, path, .. }) => {
                assert_eq!(group, pid(G));
                assert_eq!(path, fake.self_path());
            }
            other => panic!("{other:?}"),
        }

        // A folder of another view is an error too, although a member is there.
        let fake = FakeProc::of_case_28();
        fake.set_stat(4300, &stopped);
        assert!(matches!(
            fake.look(G, 8),
            Err(ProcessGroupError::Foreign { .. })
        ));
    }

    // M6: the calling process is a member of its own group. Nothing in the reading leaves the
    // own id out of the list or of the examination.
    #[test]
    fn the_calling_process_is_a_member_of_its_own_group() {
        let fake = FakeProc::of_case_28();
        assert!(matches!(fake.look(7, 7), Ok(true)));
        // The same when the caller is the only process that the folder shows.
        let fake = FakeProc::new();
        fake.link_self("7");
        fake.set_stat(7, &stat_line("(test)", "R", "7", "1"));
        assert!(matches!(fake.look(7, 7), Ok(true)));
    }

    // LX1: the own view is checked before the first list only. The link is checked in the
    // first round and is not read again in the second.
    #[test]
    fn the_own_view_is_checked_before_the_first_list_and_not_again() {
        let fake = FakeProc::of_case_28();
        assert_eq!(
            list_round(fake.root(), pid(7), pid(G), true).unwrap().len(),
            2
        );
        assert!(matches!(
            list_round(fake.root(), pid(8), pid(G), true),
            Err(ProcessGroupError::Foreign { .. })
        ));
        assert_eq!(
            list_round(fake.root(), pid(8), pid(G), false)
                .unwrap()
                .len(),
            2
        );
        fs::remove_file(fake.self_path()).unwrap();
        assert!(matches!(
            list_round(fake.root(), pid(7), pid(G), true),
            Err(ProcessGroupError::Read { .. })
        ));
        assert_eq!(
            list_round(fake.root(), pid(7), pid(G), false)
                .unwrap()
                .len(),
            2
        );
    }

    // A1 with a failure of the list: a folder that cannot be listed is an error of the look.
    #[test]
    fn a_folder_that_cannot_be_listed_is_an_error_of_the_look() {
        let fake = FakeProc::new();
        let root = fake.root().join("file");
        fs::write(&root, "").unwrap();
        let group = pid(G);
        let result = look_at_group(
            group,
            |_| list_processes(&root, group),
            |id| examine_process(&root, id, group),
        );
        match result {
            Err(ProcessGroupError::Read { path, .. }) => assert_eq!(path, root),
            other => panic!("{other:?}"),
        }
    }
}
