//! Cases 3 to 9: a socket (specification, M2, M3, B2, K1, K5, L3, P5, Q11).
//!
//! Every socket is bound by the test in its own temporary folder. Only case 6 connects to
//! one, and it never waits: its listener does not block, and the one byte that it reads was
//! written before.

use std::io::{self, Read, Write};
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::UnixStream;

use crate::support::{
    as_user_0, at, call, expect_ok, file, folder, hard, link, mode_of, set, set_until_dropped,
    sock, target_of, temp, try_mode_of,
};

/// Case 3: every pair of a mode before and a mode asked for, among them `0o000` on both
/// sides and a mode that is asked for again. The socket gets exactly the mode, and a second
/// socket and a file of the folder keep theirs.
#[test]
fn case_03_a_socket_gets_exactly_the_mode_and_nothing_beside_it_changes() {
    let t = temp();
    let (s, o, f) = (at(&t, "s"), at(&t, "o"), at(&t, "f"));
    let _listener = sock(&s);
    let _other = sock(&o);
    set(&o, 0o755);
    file(&f, b"x", 0o644);

    let pairs = [
        (0o755, 0o600),
        (0o600, 0o666),
        (0o666, 0o600),
        (0o000, 0o600),
        (0o600, 0o000),
        (0o000, 0o777),
        (0o777, 0o640),
        (0o640, 0o640),
    ];
    for (before, asked) in pairs {
        let what = format!("case 3: call(t/s, {asked:#o}) of a socket with the mode {before:#o}");
        set(&s, before);
        expect_ok(&what, call(&s, asked));
        assert_eq!(mode_of(&s), asked, "{what}: the mode of t/s");
        assert_eq!(mode_of(&o), 0o755, "{what}: the mode of the socket t/o");
        assert_eq!(mode_of(&f), 0o644, "{what}: the mode of the file t/f");
    }
}

/// Case 4: the three bits above the nine are cleared with the change. The set-group-id bit is
/// in none of the modes: whether a user may set it depends on the group of the entry, which
/// on macOS is the group of its folder.
#[test]
fn case_04_the_bits_above_the_nine_are_cleared() {
    let t = temp();
    let s = at(&t, "s");
    let _listener = sock(&s);

    for before in [0o4755, 0o1755, 0o5777] {
        let what = format!("case 4: call(t/s, 0o600) of a socket with the mode {before:#o}");
        set(&s, before);
        expect_ok(&what, call(&s, 0o600));
        assert_eq!(mode_of(&s), 0o600, "{what}: the mode of t/s");
    }
}

/// Case 5: a socket file that no process holds any more is a socket: the listener is dropped
/// and the file stays.
#[test]
fn case_05_a_socket_file_without_a_listener_is_a_socket() {
    let t = temp();
    let s = at(&t, "s");
    drop(sock(&s));
    let file_type = match std::fs::symlink_metadata(&s) {
        Ok(metadata) => metadata.file_type(),
        Err(error) => panic!(
            "case 5: the socket file {} is not there after its listener was dropped: {error}",
            s.display()
        ),
    };
    assert!(
        file_type.is_socket(),
        "case 5: {} does not name a socket after its listener was dropped, but {file_type:?}",
        s.display()
    );
    set(&s, 0o755);

    expect_ok("case 5: call(t/s, 0o600)", call(&s, 0o600));
    assert_eq!(mode_of(&s), 0o600, "case 5: the mode of t/s");
}

/// Case 6: the listener is not disturbed. A connection that stood before a change goes on,
/// and a new connection is judged by the new mode: with `0o000` an ordinary user is refused,
/// and with `0o600` again the owner connects.
#[test]
fn case_06_a_listener_goes_on_and_a_new_connection_is_judged_by_the_new_mode() {
    let t = temp();
    let s = at(&t, "s");
    let listener = sock(&s);

    expect_ok("case 6: the first call(t/s, 0o600)", call(&s, 0o600));
    let mut client = match UnixStream::connect(&s) {
        Ok(client) => client,
        Err(error) => panic!("case 6: the first connection to a socket with 0o600: {error}"),
    };
    if let Err(error) = listener.set_nonblocking(true) {
        panic!("case 6: cannot set the listener to non-blocking: {error}");
    }
    let mut accepted = match listener.accept() {
        Ok((accepted, _)) => accepted,
        Err(error) => panic!("case 6: the accept of the first connection: {error}"),
    };
    // An accepted connection has the non-blocking mode of its listener on macOS and not on
    // Linux.
    if let Err(error) = accepted.set_nonblocking(false) {
        panic!("case 6: cannot set the accepted connection back to blocking: {error}");
    }

    expect_ok("case 6: call(t/s, 0o000)", call(&s, 0o000));
    if let Err(error) = client.write_all(b"k") {
        panic!("case 6: the connection that stood cannot be written after the change: {error}");
    }
    let mut byte = [0u8; 1];
    if let Err(error) = accepted.read_exact(&mut byte) {
        panic!("case 6: the connection that stood cannot be read after the change: {error}");
    }
    assert_eq!(
        byte, *b"k",
        "case 6: the byte that the connection that stood carried"
    );

    let refused = UnixStream::connect(&s);
    if !as_user_0(
        6,
        "that a socket file with the mode 0o000 refuses a connection",
    ) {
        match &refused {
            Err(error) => assert_eq!(
                error.kind(),
                io::ErrorKind::PermissionDenied,
                "case 6: the connection to a socket with the mode 0o000: {error:?}"
            ),
            Ok(_) => panic!(
                "case 6: an ordinary user connected to a socket with the mode 0o000: the mode \
                 that was asked for does not judge a new connection"
            ),
        }
    }

    expect_ok("case 6: the last call(t/s, 0o600)", call(&s, 0o600));
    let last = match UnixStream::connect(&s) {
        Ok(last) => last,
        Err(error) => panic!("case 6: the last connection, to a socket with 0o600: {error}"),
    };
    if let Err(error) = listener.accept() {
        panic!("case 6: the accept of the last connection: {error}");
    }

    // The connections and the listener are held until here.
    drop((client, accepted, refused, last, listener));
}

/// Case 7: links in the folders above the last component are followed, and `.` and `..` are
/// resolved by the system. The link above keeps its mode and its text.
#[test]
fn case_07_links_and_dots_above_the_last_component_are_resolved_by_the_system() {
    let t = temp();
    let (d, s, ld) = (at(&t, "d"), at(&t, "d/s"), at(&t, "ld"));
    folder(&d);
    let _listener = sock(&s);
    set(&s, 0o755);
    set(&d, 0o755);
    link(&ld, &d);
    let link_mode = mode_of(&ld);

    let calls = [
        ("ld/s", 0o600),
        ("d/../d/s", 0o640),
        ("d/./s", 0o660),
        ("ld/../d/s", 0o600),
    ];
    for (rest, asked) in calls {
        let what = format!("case 7: call(t/{rest}, {asked:#o})");
        expect_ok(&what, call(&at(&t, rest), asked));
        assert_eq!(mode_of(&s), asked, "{what}: the mode of t/d/s");
    }

    assert_eq!(mode_of(&d), 0o755, "case 7: the mode of the folder t/d");
    assert_eq!(mode_of(&ld), link_mode, "case 7: the mode of the link t/ld");
    assert_eq!(target_of(&ld), d, "case 7: what the link t/ld leads to");
}

/// Case 8: the folder of the socket need not be writable by the caller: whether a mode may be
/// changed depends on the owner of the entry.
#[test]
fn case_08_a_folder_that_may_not_be_written_does_not_stop_the_change() {
    let t = temp();
    let (d, s) = (at(&t, "d"), at(&t, "d/s"));
    folder(&d);
    let _listener = sock(&s);
    set(&s, 0o755);
    let guard = set_until_dropped(&d, 0o500, 0o700);

    let answer = call(&s, 0o600);
    let mode = try_mode_of(&s);

    drop(guard);
    expect_ok("case 8: call(t/d/s, 0o600) in a folder with 0o500", answer);
    match mode {
        Ok(mode) => assert_eq!(mode, 0o600, "case 8: the mode of t/d/s"),
        Err(error) => panic!("case 8: cannot ask for the mode of t/d/s: {error}"),
    }
}

/// Case 9: a second name of a socket, made with a hard link, is the socket: both names show
/// the mode.
#[test]
fn case_09_a_second_name_of_a_socket_is_the_socket() {
    let t = temp();
    let (s, h) = (at(&t, "s"), at(&t, "h"));
    let _listener = sock(&s);
    hard(&s, &h);
    set(&s, 0o755);

    expect_ok("case 9: call(t/h, 0o600)", call(&h, 0o600));
    assert_eq!(mode_of(&s), 0o600, "case 9: the mode of t/s");
    assert_eq!(mode_of(&h), 0o600, "case 9: the mode of t/h");
}
