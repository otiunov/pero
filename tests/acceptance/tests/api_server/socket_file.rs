//! Cases 1 to 12: the socket file of the daemon (specification, F1, F2, Z3 to Z5, M4, K1,
//! K4).

use std::io::{ErrorKind, Read};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use pero_acceptance::{Output, Sandbox};

use crate::support::{
    Raw, assert_serves, assert_start_failed_with, error_lines, has_line, head, is_empty_folder,
    is_socket, last_line, mode_of, names_nothing, text_of,
};

/// The line of a daemon that finds another process on its socket.
fn in_use_line(socket: &str) -> String {
    format!("pero: cannot listen on the socket {socket}: another process is listening on it")
}

/// The line of a daemon that finds something that is no socket at its socket path.
fn not_a_socket_line(socket: &str) -> String {
    format!("pero: cannot listen on the socket {socket}: the path exists and is not a socket")
}

/// The text of the log record about a socket file that a dead daemon left.
fn removed_record(socket: &str) -> String {
    format!("removed the socket file {socket}, which no process was listening on")
}

/// The inode number of what the path itself names.
fn inode_of(path: &Path) -> u64 {
    std::fs::symlink_metadata(path).unwrap().ino()
}

/// Starts `pero daemon` with `PERO_DAEMON_SOCKET` set to this path and waits for its end.
fn daemon_on(sb: &Sandbox, socket: &str) -> Output {
    let mut c = sb.command(&["daemon"]);
    c.env("PERO_DAEMON_SOCKET", socket);
    sb.spawn_daemon_with(c).wait_exit()
}

#[test]
fn case_01_the_socket_file_of_the_daemon_is_a_socket_with_the_mode_0600() {
    let sb = Sandbox::new();

    let _daemon = sb.start_daemon();

    assert!(is_socket(sb.socket()));
    assert_eq!(mode_of(sb.socket()), 0o600);
}

#[test]
fn case_02_a_socket_file_that_a_killed_daemon_left_is_removed_and_the_daemon_starts() {
    let sb = Sandbox::new();
    let s = text_of(sb.socket());
    let d1 = sb.start_daemon();
    // The drop kills the daemon and collects it, so nobody listens from here on.
    drop(d1);
    assert!(is_socket(sb.socket()));

    let d2 = sb.start_daemon();

    assert_serves(&sb);
    let stderr = d2.stderr();
    assert!(
        has_line(&stderr, &["INFO", &removed_record(s)]),
        "{stderr:?}"
    );
    assert!(is_socket(sb.socket()));
    assert_eq!(mode_of(sb.socket()), 0o600);

    let out = d2.terminate();

    assert_eq!(out.code, Some(0), "{out:?}");
    assert!(names_nothing(sb.socket()));
}

#[test]
fn case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts() {
    let sb = Sandbox::new();
    let s = text_of(sb.socket());
    // `std` leaves the socket file in place when its listener is dropped.
    drop(UnixListener::bind(sb.socket()).unwrap());
    assert!(is_socket(sb.socket()));

    let daemon = sb.start_daemon();

    assert_serves(&sb);
    let stderr = daemon.stderr();
    assert!(
        has_line(&stderr, &["INFO", &removed_record(s)]),
        "{stderr:?}"
    );
}

#[test]
fn case_04_a_socket_that_a_process_listens_on_is_refused_after_one_look_without_a_byte() {
    let sb = Sandbox::new();
    let s = text_of(sb.socket());
    // `l` is kept and accepts nothing while the daemon starts.
    let l = UnixListener::bind(sb.socket()).unwrap();
    let ino = inode_of(sb.socket());

    let out = sb.spawn_daemon().wait_exit();

    assert_start_failed_with(&out, &in_use_line(s));
    assert_eq!(inode_of(sb.socket()), ino);
    // The daemon connected once and sent nothing. Its process has ended, so the one
    // connection it made has ended too. The read does not block: a connection that is still
    // open would give "would block" and fail the test, as a byte would.
    l.set_nonblocking(true).unwrap();
    let (mut first, _) = l.accept().unwrap();
    first.set_nonblocking(true).unwrap();
    let mut byte = [0_u8; 1];
    assert_eq!(first.read(&mut byte).unwrap(), 0);
    let second = l.accept().unwrap_err();
    assert_eq!(second.kind(), ErrorKind::WouldBlock, "{second}");
}

#[test]
fn case_05_a_second_daemon_on_the_same_socket_is_refused_and_the_first_keeps_its_file() {
    let sb = Sandbox::new();
    let s = text_of(sb.socket());
    let _d1 = sb.start_daemon();
    let ino = inode_of(sb.socket());

    let out = sb.spawn_daemon().wait_exit();

    assert_start_failed_with(&out, &in_use_line(s));
    assert_eq!(inode_of(sb.socket()), ino);
    assert_serves(&sb);
}

#[test]
fn case_06_a_regular_file_at_the_socket_path_is_refused_and_left_alone() {
    let sb = Sandbox::new();
    let s = text_of(sb.socket());
    std::fs::write(sb.socket(), b"keep").unwrap();

    let out = sb.spawn_daemon().wait_exit();

    assert_start_failed_with(&out, &not_a_socket_line(s));
    assert_eq!(std::fs::read(sb.socket()).unwrap(), b"keep");
}

#[test]
fn case_07_a_folder_at_the_socket_path_is_refused_and_left_alone() {
    let sb = Sandbox::new();
    let s = text_of(sb.socket());
    std::fs::create_dir(sb.socket()).unwrap();

    let out = sb.spawn_daemon().wait_exit();

    assert_start_failed_with(&out, &not_a_socket_line(s));
    assert!(is_empty_folder(sb.socket()));
}

/// The start of one part of case 8: a daemon is started with a symbolic link to `target` at
/// its socket path. Checks that the start is refused as in case 6 and that the link is as it
/// was.
fn refused_with_a_link_to(sb: &Sandbox, target: &Path) {
    let s = text_of(sb.socket());
    std::os::unix::fs::symlink(target, sb.socket()).unwrap();

    let out = sb.spawn_daemon().wait_exit();

    assert_start_failed_with(&out, &not_a_socket_line(s));
    assert_eq!(std::fs::read_link(sb.socket()).unwrap(), target);
}

/// A path next to the socket of the sandbox, in the same temporary folder.
fn sibling(sb: &Sandbox, name: &str) -> PathBuf {
    sb.socket().with_file_name(name)
}

#[test]
fn case_08_a_link_at_the_socket_path_is_refused_whatever_it_points_to() {
    // (a) A link to a regular file of the sandbox.
    let sb = Sandbox::new();
    let file = sibling(&sb, "target.txt");
    std::fs::write(&file, b"keep").unwrap();
    refused_with_a_link_to(&sb, &file);
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");

    // (b) A link to a path that names nothing. The start ends at the look at the path (F1,
    // step 2), before anything is bound, so nothing is created where the link points to.
    let sb = Sandbox::new();
    let nothing = sibling(&sb, "nothing");
    refused_with_a_link_to(&sb, &nothing);
    assert!(names_nothing(&nothing));

    // (c) A link to the socket file of a listener that the test holds, at the socket path of
    // a second sandbox.
    let sb = Sandbox::new();
    let other = Sandbox::new();
    let l2 = UnixListener::bind(other.socket()).unwrap();
    refused_with_a_link_to(&sb, other.socket());
    // The daemon did not follow the link: nothing connected to the listener.
    l2.set_nonblocking(true).unwrap();
    let nobody = l2.accept().unwrap_err();
    assert_eq!(nobody.kind(), ErrorKind::WouldBlock, "{nobody}");
}

#[test]
fn case_09_a_socket_path_that_ends_with_a_slash_is_refused_as_a_folder() {
    // (a) Nothing at `S`.
    let sb = Sandbox::new();
    let p = format!("{}/", text_of(sb.socket()));
    let line = format!(
        "pero: cannot listen on the socket {p}: a path that ends with a slash names a folder"
    );

    let out = daemon_on(&sb, &p);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(last_line(&out), line, "{out:?}");
    assert!(names_nothing(sb.socket()));

    // (b) An empty folder at `S`.
    let sb = Sandbox::new();
    let p = format!("{}/", text_of(sb.socket()));
    let line = format!(
        "pero: cannot listen on the socket {p}: a path that ends with a slash names a folder"
    );
    std::fs::create_dir(sb.socket()).unwrap();

    let out = daemon_on(&sb, &p);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(last_line(&out), line, "{out:?}");
    assert!(is_empty_folder(sb.socket()));
}

#[test]
fn case_10_a_socket_path_in_a_folder_that_does_not_exist_fails_the_start_and_creates_no_folder() {
    let sb = Sandbox::new();
    let no = sibling(&sb, "no");
    let p = no.join("s");
    let p = text_of(&p);

    let out = daemon_on(&sb, p);

    assert_eq!(out.code, Some(1), "{out:?}");
    let errors = error_lines(&out);
    assert_eq!(errors.len(), 1, "{out:?}");
    let prefix = format!("pero: cannot listen on the socket {p}: ");
    assert!(errors[0].starts_with(&prefix), "{out:?}");
    assert!(names_nothing(&no));
}

#[test]
fn case_11_a_socket_path_that_is_too_long_fails_the_start_and_creates_nothing() {
    let sb = Sandbox::new();
    let long = sibling(&sb, &"l".repeat(200));
    let p = text_of(&long);

    let out = daemon_on(&sb, p);

    assert_eq!(out.code, Some(1), "{out:?}");
    let errors = error_lines(&out);
    assert_eq!(errors.len(), 1, "{out:?}");
    let prefix = format!("pero: cannot listen on the socket {p}: ");
    assert!(errors[0].starts_with(&prefix), "{out:?}");
    assert!(names_nothing(&long));
}

#[test]
fn case_12_connections_without_a_command_do_not_hold_the_stop_and_get_no_answer() {
    let sb = Sandbox::new();
    let daemon = sb.start_daemon();
    // A connection without a byte, one with a part of a head, and one with a part of a body.
    let mut c1 = Raw::connect(sb.socket());
    let mut c2 = Raw::connect(sb.socket());
    c2.send(b"POST /v1/workflow_schema HTTP/1.1\r\nHost: pero\r\nContent-Le");
    let mut c3 = Raw::connect(sb.socket());
    let mut part = head("/v1/workflow_schema", "Content-Length: 10\r\n");
    part.extend_from_slice(b"{}");
    c3.send(&part);

    let out = daemon.terminate();

    assert_eq!(out.code, Some(0), "{out:?}");
    assert!(names_nothing(sb.socket()));
    assert_eq!(c1.rest(), b"");
    assert_eq!(c2.rest(), b"");
    assert_eq!(c3.rest(), b"");
}
