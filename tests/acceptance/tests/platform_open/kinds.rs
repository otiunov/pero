//! Cases 10 to 14: what is not a regular file (specification, N1, O2, O6, O7, K1, K2, D6).
//!
//! No test here opens a named pipe or connects to a socket: the function under test is the
//! only thing that touches them. A call on a named pipe runs through `threaded`, so that a
//! function that waits in the open is ended by the watchdog and holds no test.

use std::os::unix::net::UnixListener;
use std::path::Path;

use pero_platform::EntryKind;

use crate::support::{
    F, R, as_user_0, at, expect_not_regular, folder, mode_until_dropped, open, pipe, temp, threaded,
};

/// Case 10: a named pipe that nothing has open, before or during the test. The call returns
/// with `NamedPipe`, for both values of `LastLink`; an open that waits for a writer never
/// answers.
#[test]
fn case_10_a_named_pipe_without_a_writer_does_not_hold_the_call() {
    let t = temp();
    let p = at(&t, "p");
    pipe(&p);

    for (name, last_link) in [("F", F), ("R", R)] {
        let what = format!("case 10: open(t/p, {name}) of a named pipe without a writer");
        let path = p.clone();
        let answer = threaded(&what, move || open(&path, last_link));
        expect_not_regular(&what, answer, &p, EntryKind::NamedPipe);
    }
}

/// Case 11: a named pipe with the mode `0o000`. For an ordinary user the open fails and the
/// question of O7 gives the kind; as the user 0 the open succeeds and the handle gives it.
#[test]
fn case_11_a_named_pipe_that_may_not_be_read_is_named_as_a_named_pipe() {
    let t = temp();
    let p = at(&t, "p");
    pipe(&p);
    let guard = mode_until_dropped(&p, 0o000);

    as_user_0(11, "the question of O7: this user can open the pipe");
    let what = "case 11: open(t/p, F) of a named pipe with the mode 0000";
    let path = p.clone();
    let answer = threaded(what, move || open(&path, F));

    drop(guard);
    expect_not_regular(what, answer, &p, EntryKind::NamedPipe);
}

/// Case 12: a folder, readable (a) or with the mode `0o000` (b). In (b), for an ordinary
/// user the open fails and the question of O7 gives the kind; as the user 0 the handle gives
/// it.
#[test]
fn case_12_a_folder_is_a_folder_whether_it_may_be_read_or_not() {
    // (a) A folder that may be read.
    {
        let t = temp();
        let d = at(&t, "d");
        folder(&d);
        for (name, last_link) in [("F", F), ("R", R)] {
            let what = format!("case 12 (a): open(t/d, {name}) of a folder");
            expect_not_regular(&what, open(&d, last_link), &d, EntryKind::Folder);
        }
    }

    // (b) A folder with the mode 0000.
    {
        let t = temp();
        let d = at(&t, "d");
        folder(&d);
        let guard = mode_until_dropped(&d, 0o000);

        as_user_0(12, "the question of O7: this user can open the folder");
        let answer = open(&d, F);

        drop(guard);
        expect_not_regular(
            "case 12 (b): open(t/d, F) of a folder with the mode 0000",
            answer,
            &d,
            EntryKind::Folder,
        );
    }
}

/// Case 13: `/dev/null` is a device. It is the only device that a test names, and no byte of
/// it is read.
#[test]
fn case_13_dev_null_is_a_device() {
    let null = Path::new("/dev/null");
    for (name, last_link) in [("F", F), ("R", R)] {
        let what = format!("case 13: open(\"/dev/null\", {name})");
        expect_not_regular(&what, open(null, last_link), null, EntryKind::Device);
    }
}

/// Case 14: a Unix socket, bound by the test and held until the end; nothing connects to it.
/// A socket cannot be opened by its path, so the question of O7 names it.
#[test]
fn case_14_a_socket_is_a_socket() {
    let t = temp();
    let s = at(&t, "s");
    let listener = match UnixListener::bind(&s) {
        Ok(listener) => listener,
        Err(error) => panic!(
            "case 14: cannot bind the Unix socket {}, which the case needs: {error}",
            s.display()
        ),
    };

    for (name, last_link) in [("F", F), ("R", R)] {
        let what = format!("case 14: open(t/s, {name}) of a socket");
        expect_not_regular(&what, open(&s, last_link), &s, EntryKind::Socket);
    }

    // The socket is held until here.
    drop(listener);
}
