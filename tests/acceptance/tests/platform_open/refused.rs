//! Cases 20 to 23: what cannot be opened (specification, K1, K4, E1, E2).

use std::io;
use std::path::Path;

use crate::support::{
    F, R, as_user_0, at, expect_io, expect_ok, file, folder, me, mode_until_dropped, open, temp,
};

/// Case 20: nothing at the path, the empty path, and a path with a NUL byte. The first three
/// are `NotFound`. A path with a NUL byte is refused by `std` before the system is asked:
/// `InvalidInput`, without a number of the system. Every error holds its path as it was
/// given.
#[test]
fn case_20_nothing_the_empty_path_and_a_path_with_a_nul_byte() {
    let t = temp();

    let missing = at(&t, "missing");
    for (name, last_link) in [("F", F), ("R", R)] {
        let what = format!("case 20: open(t/missing, {name})");
        expect_io(
            &what,
            open(&missing, last_link),
            &missing,
            io::ErrorKind::NotFound,
        );
    }

    let empty = Path::new("");
    expect_io(
        "case 20: open(\"\", F)",
        open(empty, F),
        empty,
        io::ErrorKind::NotFound,
    );

    let with_nul = at(&t, "a\0b");
    for (name, last_link) in [("F", F), ("R", R)] {
        let what = format!("case 20: open(t/a<NUL>b, {name})");
        let source = expect_io(
            &what,
            open(&with_nul, last_link),
            &with_nul,
            io::ErrorKind::InvalidInput,
        );
        assert_eq!(
            source.raw_os_error(),
            None,
            "{what}: the source {source:?} must have no number of the system"
        );
    }
}

/// Case 21: a path through a regular file, also one that only ends in `/`, is
/// `NotADirectory`, with its path as it was given.
#[test]
fn case_21_a_path_through_a_regular_file() {
    let t = temp();
    file(&at(&t, "f"), b"x", 0o600);

    let through = at(&t, "f/x");
    expect_io(
        "case 21: open(t/f/x, F)",
        open(&through, F),
        &through,
        io::ErrorKind::NotADirectory,
    );

    let ends_in_a_slash = at(&t, "f/");
    for (name, last_link) in [("F", F), ("R", R)] {
        let what = format!("case 21: open(t/f/, {name})");
        expect_io(
            &what,
            open(&ends_in_a_slash, last_link),
            &ends_in_a_slash,
            io::ErrorKind::NotADirectory,
        );
    }
}

/// Case 22: a regular file that its owner may not read. An ordinary user gets
/// `PermissionDenied`. The user 0, with the usual rights of that user, is allowed the file
/// and gets `Ok`; a user 0 without them fails here.
#[test]
fn case_22_a_regular_file_that_the_user_may_not_read() {
    as_user_0(22, "the row of K1 for a file that the user may not read");
    let me = me();

    for mode in [0o000, 0o200, 0o044] {
        let t = temp();
        let f = at(&t, "f");
        file(&f, b"x", 0o600);
        let guard = mode_until_dropped(&f, mode);

        let answer = open(&f, F);

        drop(guard);
        if me == 0 {
            let what = format!(
                "case 22: open(t/f, F) of a file with the mode {mode:04o}, as the user id 0, \
                 who is allowed the file unless the right to pass over permissions was taken \
                 away (K4)"
            );
            expect_ok(&what, answer, mode, 0, 1);
        } else {
            let what = format!(
                "case 22: open(t/f, F) of a file with the mode {mode:04o}, as an ordinary user"
            );
            expect_io(&what, answer, &f, io::ErrorKind::PermissionDenied);
        }
    }
}

/// Case 23: a file in a folder that the user may not enter. An ordinary user gets
/// `PermissionDenied`. The user 0, with the usual rights of that user, may enter and gets
/// `Ok`; a user 0 without them fails here.
#[test]
fn case_23_a_file_in_a_folder_that_the_user_may_not_enter() {
    let t = temp();
    let d = at(&t, "d");
    let f = at(&t, "d/f");
    folder(&d);
    file(&f, b"x", 0o600);
    let guard = mode_until_dropped(&d, 0o000);

    as_user_0(23, "the row of K1 for a folder that the user may not enter");
    let me = me();
    let answer = open(&f, F);

    drop(guard);
    if me == 0 {
        expect_ok(
            "case 23: open(t/d/f, F) below a folder with the mode 0000, as the user id 0, who \
             may enter the folder unless the right to pass over permissions was taken away (K4)",
            answer,
            0o600,
            0,
            1,
        );
    } else {
        expect_io(
            "case 23: open(t/d/f, F) below a folder with the mode 0000, as an ordinary user",
            answer,
            &f,
            io::ErrorKind::PermissionDenied,
        );
    }
}
