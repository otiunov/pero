//! Cases 24, 25, 43 and 44: a path that is given to another entry while it is opened
//! (specification, V4, C1, O2, O3, O6, O7, N1, L2, K5, and section 7, “From the handle”,
//! point 3).
//!
//! A correct function gives no answer that is not allowed, on any machine and under any load:
//! the entries are never changed, only the name moves, and a rename is one step. A function
//! that asks the path and then opens it, or opens it and then asks the path, fails these
//! cases by number. The round, its floors and its ends are in `support::swap`.
//!
//! One answer is allowed since task 026 that is not of the function: on Linux, and only
//! there, the cases 24 and 25 allow `NotRegular` with `Folder`. In both the name is a symbolic
//! link that is replaced while it is followed, and on Linux such a call was seen to be
//! answered as a folder (K5). In case 44 the name is the file itself, by a hard link, and no
//! such answer is allowed on either system.
//!
//! A second such answer is allowed since task 034: on macOS, and only there, the cases 24 and
//! 25 allow an `Io` whose source is an error of the system of the kind `InvalidInput`. On a
//! runner with macOS 26 such a call was seen to be refused in that way (K5). Case 44 does not
//! allow it either, and neither does case 43, which follows no link at the name.
//!
//! The cases 58 and 59 are of task 026 as well, and case 61 is of task 034. They do not call
//! the function under test: they give built values to the judges of those two answers and to
//! the line that the support writes of the system.

use std::io;
use std::path::{Path, PathBuf};

use pero_platform::{EntryKind, OpenError, Platform};

use crate::support::swap::{Counts, Entry, Plan, Seen, round, rounds, system_line};
use crate::support::{F, KINDS, R, at, file, me, number_of_a_circle, pipe, same_path, temp};

/// The content of `t/x`: ten bytes `x`.
const X: [u8; 10] = [b'x'; 10];
/// The content of `t/y`: twenty bytes `y`.
const Y: [u8; 20] = [b'y'; 20];

/// The third answer of the cases 24 and 25, as a text.
const FOLDER_ON_LINUX: &str = "(c) on Linux only: NotRegular(Folder) with the path t/p";

/// The third answer of the cases 24 and 25: on Linux, `NotRegular` with `Folder` and the path
/// `t/p`, which is then the answer with this index. On macOS it is not allowed.
fn folder_on_linux(seen: &Seen, name: &Path, index: usize) -> Option<usize> {
    if Platform::current() != Platform::Linux {
        return None;
    }
    match seen.refused() {
        Some(OpenError::NotRegular {
            path,
            kind: EntryKind::Folder,
        }) if same_path(path, name) => Some(index),
        _ => None,
    }
}

/// The fourth answer of the cases 24 and 25, as a text.
const INVALID_ON_MACOS: &str = "(d) on macOS only: Io with the path t/p whose source is an error \
                                of the system of the kind InvalidInput";

/// The fourth answer of the cases 24 and 25: on macOS, `Io` with the path `t/p` and a source
/// of the kind `InvalidInput` that is an error of the system, so one with a number, which is
/// then the answer with this index. On Linux it is not allowed.
fn invalid_on_macos(seen: &Seen, name: &Path, index: usize) -> Option<usize> {
    if Platform::current() != Platform::Macos {
        return None;
    }
    match seen.refused() {
        Some(OpenError::Io { path, source })
            if same_path(path, name)
                && source.kind() == io::ErrorKind::InvalidInput
                && source.raw_os_error().is_some() =>
        {
            Some(index)
        }
        _ => None,
    }
}

/// Case 24: the name leads to one of two files in turn. Every answer is the mode, the size
/// and the bytes of one and the same file; no error, and no `Ok` with the mode of one file
/// and the size or the bytes of the other. On Linux the answer (c) is allowed as well, and
/// on macOS the answer (d).
#[test]
fn case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file() {
    rounds(round_of_case_24);
}

/// One round of case 24.
fn round_of_case_24() -> Counts {
    let t = temp();
    let (x, y) = (at(&t, "x"), at(&t, "y"));
    file(&x, &X, 0o600);
    file(&y, &Y, 0o640);
    let me = me();

    round(
        t,
        Plan {
            case: 24,
            last_link: F,
            one: Entry::Link(y),
            other: Entry::Link(x),
            moves_floor: 3_000,
            answers: &[
                "(a) Ok(0600, me, 10) whose file gives ten bytes x",
                "(b) Ok(0640, me, 20) whose file gives twenty bytes y",
                FOLDER_ON_LINUX,
                INVALID_ON_MACOS,
            ],
            judge: Box::new(move |seen, name| {
                if seen.is_file(0o600, me, 10, &X) {
                    Some(0)
                } else if seen.is_file(0o640, me, 20, &Y) {
                    Some(1)
                } else {
                    folder_on_linux(seen, name, 2).or_else(|| invalid_on_macos(seen, name, 3))
                }
            }),
        },
    )
}

/// Case 25: the name leads to a file and to a named pipe in turn. Every answer is the file or
/// `NamedPipe`, and the reader ends: a call that waited in the open of the pipe would never
/// return, and the watchdog would end the test. On Linux the answer (c) is allowed as well, and
/// on macOS the answer (d).
#[test]
fn case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call() {
    rounds(round_of_case_25);
}

/// One round of case 25.
fn round_of_case_25() -> Counts {
    let t = temp();
    let (x, q) = (at(&t, "x"), at(&t, "q"));
    file(&x, &X, 0o600);
    pipe(&q);
    let me = me();

    round(
        t,
        Plan {
            case: 25,
            last_link: F,
            one: Entry::Link(q),
            other: Entry::Link(x),
            moves_floor: 3_000,
            answers: &[
                "(a) Ok(0600, me, 10) whose file gives ten bytes x",
                "(b) NotRegular(NamedPipe) with the path t/p",
                FOLDER_ON_LINUX,
                INVALID_ON_MACOS,
            ],
            judge: Box::new(move |seen, name| {
                if seen.is_file(0o600, me, 10, &X) {
                    return Some(0);
                }
                match seen.refused() {
                    Some(OpenError::NotRegular {
                        path,
                        kind: EntryKind::NamedPipe,
                    }) if same_path(path, name) => Some(1),
                    _ => folder_on_linux(seen, name, 2).or_else(|| invalid_on_macos(seen, name, 3)),
                }
            }),
        },
    )
}

/// Case 43: with `Refuse`, the name is in turn the file `y` itself, by a hard link, and a
/// symbolic link to the file `x`. Every answer is the file itself, `Link`, or the one `Io` of
/// K5: the open met the link, and the question of O7 then met the file. Never an `Ok` with
/// the mode, the size or the bytes of `x`, the file behind the link, and no other error. The
/// third answer need not come.
#[test]
fn case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link() {
    rounds(round_of_case_43);
}

/// One round of case 43.
fn round_of_case_43() -> Counts {
    let t = temp();
    let (x, y) = (at(&t, "x"), at(&t, "y"));
    file(&x, &X, 0o600);
    file(&y, &Y, 0o640);
    // The number that the system gives for a link that may not be followed is the one that
    // it gives for a link in a circle, and the test learns it as case 18 does.
    let number = number_of_a_circle(43, &at(&t, "a"), &at(&t, "b"));
    let me = me();

    round(
        t,
        Plan {
            case: 43,
            last_link: R,
            one: Entry::HardLink(y),
            other: Entry::Link(x),
            moves_floor: 2_000,
            answers: &[
                "(a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file",
                "(b) NotRegular(Link) with the path t/p: the name was the link",
                "(c) Io with the path t/p whose source has the number of a link in a circle",
            ],
            judge: Box::new(move |seen, name| {
                if seen.is_file(0o640, me, 20, &Y) {
                    return Some(0);
                }
                match seen.refused() {
                    Some(OpenError::NotRegular {
                        path,
                        kind: EntryKind::Link,
                    }) if same_path(path, name) => Some(1),
                    Some(OpenError::Io { path, source })
                        if same_path(path, name) && source.raw_os_error() == Some(number) =>
                    {
                        Some(2)
                    }
                    _ => None,
                }
            }),
        },
    )
}

/// Case 44: the name is one of two files in turn, each by a hard link, so the name is the
/// file itself and no symbolic link is followed. Every answer is the mode, the size and the
/// bytes of one and the same file. No error on either system: the answers (c) and (d) of the
/// cases 24 and 25 are not allowed here.
#[test]
fn case_44_two_files_themselves_under_one_name_give_one_file_and_no_error() {
    rounds(round_of_case_44);
}

/// One round of case 44.
fn round_of_case_44() -> Counts {
    let t = temp();
    let (x, y) = (at(&t, "x"), at(&t, "y"));
    file(&x, &X, 0o600);
    file(&y, &Y, 0o640);
    let me = me();

    round(
        t,
        Plan {
            case: 44,
            last_link: F,
            one: Entry::HardLink(y),
            other: Entry::HardLink(x),
            moves_floor: 1_000,
            answers: &[
                "(a) Ok(0600, me, 10) whose file gives ten bytes x",
                "(b) Ok(0640, me, 20) whose file gives twenty bytes y",
            ],
            judge: Box::new(move |seen, _name| {
                if seen.is_file(0o600, me, 10, &X) {
                    Some(0)
                } else if seen.is_file(0o640, me, 20, &Y) {
                    Some(1)
                } else {
                    None
                }
            }),
        },
    )
}

/// Case 58 of task 026: the third answer of the cases 24 and 25 is one shape, `NotRegular`
/// with `Folder` and the path `t/p`, and it is allowed on Linux only. The judge is given
/// answers that the test builds, so its branch for Linux runs in every run on Linux, whether
/// or not the system gives the answer.
#[test]
fn case_58_the_third_answer_is_one_shape_and_is_allowed_on_linux_only() {
    let name = Path::new("/t/p");
    let not_regular = |path: &str, kind: EntryKind| {
        Seen::Refused(OpenError::NotRegular {
            path: PathBuf::from(path),
            kind,
        })
    };
    let on_linux = match Platform::current() {
        Platform::Linux => Some(2),
        Platform::Macos => None,
    };

    let folder = not_regular("/t/p", EntryKind::Folder);
    assert_eq!(
        folder_on_linux(&folder, name, 2),
        on_linux,
        "case 58: the answer (c)"
    );
    for (kind, text) in KINDS {
        if kind != EntryKind::Folder {
            let other = not_regular("/t/p", kind);
            assert_eq!(folder_on_linux(&other, name, 2), None, "case 58: {text}");
        }
    }
    for path in ["/t", "/", "/t/p/", "/t/q"] {
        let other = not_regular(path, EntryKind::Folder);
        assert_eq!(
            folder_on_linux(&other, name, 2),
            None,
            "case 58: a folder with the path {path}"
        );
    }
    let io = Seen::Refused(OpenError::Io {
        path: PathBuf::from("/t/p"),
        source: io::Error::other("an error that the test made"),
    });
    assert_eq!(folder_on_linux(&io, name, 2), None, "case 58: an Io");
    let file = Seen::File {
        mode: 0o600,
        owner: 0,
        size: 10,
        bytes: Ok(X.to_vec()),
    };
    assert_eq!(folder_on_linux(&file, name, 2), None, "case 58: an Ok");
}

/// Case 61 of task 034: the fourth answer of the cases 24 and 25 is one shape, `Io` with the
/// path `t/p` and a source of the kind `InvalidInput` that is an error of the system, and it
/// is allowed on macOS only. The judge is given answers that the test builds, so its branch
/// for macOS runs in every run on macOS, whether or not the system gives the answer. The
/// function under test is not called. The two numbers of the system are learned from the
/// system itself, in a temporary folder: the text of a link is asked of a folder, which is no
/// link, and of a name that is missing.
#[test]
fn case_61_the_fourth_answer_is_one_shape_and_is_allowed_on_macos_only() {
    let t = temp();
    let learned = |what: &str, path: &Path, kind: io::ErrorKind| -> i32 {
        match std::fs::read_link(path) {
            Err(error) if error.kind() == kind => match error.raw_os_error() {
                Some(number) => number,
                None => panic!("case 61: the error for {what} has no number: {error:?}"),
            },
            other => panic!("case 61: the text of a link, asked of {what}, gave {other:?}"),
        }
    };
    let invalid = learned("a folder", t.path(), io::ErrorKind::InvalidInput);
    let missing = learned(
        "a name that is missing",
        &at(&t, "missing"),
        io::ErrorKind::NotFound,
    );

    let name = Path::new("/t/p");
    let io_error = |path: &str, source: io::Error| {
        Seen::Refused(OpenError::Io {
            path: PathBuf::from(path),
            source,
        })
    };
    let on_macos = match Platform::current() {
        Platform::Linux => None,
        Platform::Macos => Some(3),
    };

    let answer = io_error("/t/p", io::Error::from_raw_os_error(invalid));
    assert_eq!(
        invalid_on_macos(&answer, name, 3),
        on_macos,
        "case 61: the answer (d)"
    );
    assert_eq!(
        folder_on_linux(&answer, name, 2),
        None,
        "case 61: the answer (d), given to the judge of the answer (c)"
    );
    for path in ["/t", "/", "/t/p/", "/t/q"] {
        let other = io_error(path, io::Error::from_raw_os_error(invalid));
        assert_eq!(
            invalid_on_macos(&other, name, 3),
            None,
            "case 61: the error with the path {path}"
        );
    }
    let made = io_error(
        "/t/p",
        io::Error::new(io::ErrorKind::InvalidInput, "an error that the test made"),
    );
    assert_eq!(
        invalid_on_macos(&made, name, 3),
        None,
        "case 61: the kind InvalidInput without a number of the system"
    );
    let not_found = io_error("/t/p", io::Error::from_raw_os_error(missing));
    assert_eq!(
        invalid_on_macos(&not_found, name, 3),
        None,
        "case 61: an error of the system of the kind NotFound"
    );
    for (kind, text) in KINDS {
        let other = Seen::Refused(OpenError::NotRegular {
            path: PathBuf::from("/t/p"),
            kind,
        });
        assert_eq!(invalid_on_macos(&other, name, 3), None, "case 61: {text}");
    }
    let file = Seen::File {
        mode: 0o600,
        owner: 0,
        size: 10,
        bytes: Ok(X.to_vec()),
    };
    assert_eq!(invalid_on_macos(&file, name, 3), None, "case 61: an Ok");
}

/// Case 59 of task 026: the line that the support writes of the system on Linux, from texts
/// that the test gives: the mount that holds the folder of a round is the one with the
/// longest mount point that is the folder or a folder above it, and a part that could not be
/// read is written as its error. Nothing of the system is read here.
#[test]
fn case_59_the_line_of_the_system_names_the_mount_that_holds_the_folder() {
    // Lines as proc(5) gives them. `/t` and `/tmpfs` begin as the folder does and are no
    // folder above it; `/mnt` has two optional fields, and a second mount lies over it.
    let mounts = "\
22 28 0:21 / /proc rw,nosuid,nodev,noexec,relatime shared:13 - proc proc rw
28 1 8:1 / / rw,relatime shared:1 - ext4 /dev/root rw,discard,errors=remount-ro
31 28 0:26 / /t rw,nosuid shared:5 - tmpfs tmpfs rw,size=1024k
32 28 0:27 / /tmpfs rw,nosuid shared:6 - tmpfs tmpfs rw,size=2048k
35 28 8:16 / /mnt rw,noatime shared:9 master:2 - ext4 /dev/sdb1 rw
36 35 8:32 / /mnt rw,relatime - xfs /dev/sdc1 rw,attr2
not a line of mounts
";
    let line = |folder: &str, mounts: io::Result<String>| {
        system_line(
            Ok("7.0.0-1024-azure\n".to_owned()),
            Ok(4),
            Ok(PathBuf::from(folder)),
            mounts,
        )
    };
    let start = "platform_open: the system: kernel 7.0.0-1024-azure; processors 4; the folder of \
                 a round";

    assert_eq!(
        line("/tmp/.tmpAbCdEf", Ok(mounts.to_owned())),
        format!(
            "{start} /tmp/.tmpAbCdEf; its mount /, type ext4, source /dev/root, options \
             rw,relatime and rw,discard,errors=remount-ro\n"
        ),
        "case 59: a folder on the root"
    );
    assert_eq!(
        line("/mnt/work/.tmpAbCdEf", Ok(mounts.to_owned())),
        format!(
            "{start} /mnt/work/.tmpAbCdEf; its mount /mnt, type xfs, source /dev/sdc1, options \
             rw,relatime and rw,attr2\n"
        ),
        "case 59: the last of two mounts at one place"
    );
    assert_eq!(
        line("/tmp/.tmpAbCdEf", Ok(String::new())),
        format!("{start} /tmp/.tmpAbCdEf; its mount not found\n"),
        "case 59: no line holds the folder"
    );
    assert_eq!(
        line("/tmp/.tmpAbCdEf", Err(io::Error::other("no mounts"))),
        format!("{start} /tmp/.tmpAbCdEf; its mount not read: no mounts\n"),
        "case 59: the mounts cannot be read"
    );
    assert_eq!(
        system_line(
            Err(io::Error::other("no release")),
            Err(io::Error::other("no count")),
            Err(io::Error::other("no folder")),
            Ok(mounts.to_owned()),
        ),
        "platform_open: the system: kernel not read: no release; processors not read: no \
         count; the folder of a round not read: no folder; its mount not looked for\n",
        "case 59: nothing can be read"
    );
}
