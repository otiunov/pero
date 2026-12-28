//! Cases 10, 11, 29 to 32 and 42: the daemon starts, serves and stops (specification, D2 to
//! D6, D8, T1, T8, T9, C3, E7).

use std::io::{ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::UnixStream;

use pero_acceptance::{Sandbox, WATCHDOG, http_request, t0, tree};
use pero_contracts::state::RunStatus;

use crate::protocol::run_start_is_answered_and_recorded;
use crate::support::{assert_no_daemon, is_one_line, sandbox_with, text_of, ts};

#[test]
fn case_10_a_daemon_that_has_answered_has_done_its_start() {
    let sb = Sandbox::new();

    let daemon = sb.start_daemon();

    // No wait: `start_daemon` returns after the daemon has answered a request, and by then
    // its start is done.
    let socket = std::fs::symlink_metadata(sb.socket()).unwrap();
    assert!(socket.file_type().is_socket());
    assert!(sb.data_root().is_dir());
    let stderr = daemon.stderr();
    let clock = text_of(sb.clock().path());
    assert!(
        stderr.lines().any(|line| {
            line.contains("2026-12-25T03:00:00.000Z")
                && line.contains("WARN")
                && line.contains(clock)
        }),
        "{stderr:?}"
    );
}

#[test]
fn case_11_the_termination_signal_stops_the_daemon_cleanly() {
    let sb = Sandbox::new();
    let daemon = sb.start_daemon();

    // Right after the first answer: the handlers were installed before the daemon could
    // answer, so the signal cannot end it in another way.
    let out = daemon.terminate();

    assert_eq!(out.code, Some(0), "{out:?}");
    assert!(!sb.socket().exists());
    let run = sb.pero(&["run", "demo", "hello"]);
    assert_no_daemon(&sb, &run);
}

#[test]
fn case_29_an_error_of_the_daemon_fails_the_command_with_one_line() {
    let sb = sandbox_with(&["hello"]);
    let _daemon = sb.start_daemon();

    let out = sb.pero(&["run", "nope", "hello"]);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    assert!(is_one_line(&out.stderr), "{out:?}");
    assert!(out.stderr.starts_with("pero: "), "{out:?}");
    assert!(out.stderr.contains("nope"), "{out:?}");
}

#[test]
fn case_30_a_second_daemon_on_the_same_socket_fails_and_the_first_keeps_serving() {
    let sb = Sandbox::new();
    let _daemon = sb.start_daemon();

    let second = sb.spawn_daemon();
    let out = second.wait_exit();

    assert_eq!(out.code, Some(1), "{out:?}");
    let lines: Vec<&str> = out.stderr.lines().collect();
    let last = lines.last().copied().unwrap_or_default();
    assert!(last.starts_with("pero: "), "{out:?}");
    assert!(last.contains(text_of(sb.socket())), "{out:?}");
    let error_lines = lines
        .iter()
        .filter(|line| line.starts_with("pero: "))
        .count();
    assert_eq!(error_lines, 1, "{out:?}");

    // The first daemon still answers, and its socket file is still there.
    let answer = http_request(sb.socket(), "POST", "/v1/nope", &[], b"{}");
    assert_eq!(answer.status, 404);
    assert!(sb.socket().exists());
}

#[test]
fn case_31_runs_take_their_ids_and_their_times_from_the_clock() {
    let sb = sandbox_with(&["hello"]);
    let _daemon = sb.start_daemon();

    let a = sb.run_start("demo", "hello");
    sb.wait_finished(&a);
    let later = ts("2026-12-25T03:01:30Z");
    sb.clock().set(later);
    let b = sb.run_start("demo", "hello");
    let state_of_b = sb.wait_finished(&b);
    let c = sb.run_start("demo", "hello");
    sb.wait_finished(&c);

    assert_ne!(a, b);
    assert_ne!(a, c);
    assert_ne!(b, c);
    assert!(b.as_str().starts_with("2026-12-25T03-01-30Z_"), "{b}");
    assert!(c.as_str().starts_with("2026-12-25T03-01-30Z_"), "{c}");
    assert_eq!(state_of_b.started_at, later);
    assert_eq!(state_of_b.ended_at, Some(later));

    // The first run is as it ended.
    let state = sb.state();
    let state_of_a = state.run(&a).unwrap();
    assert_eq!(state_of_a.started_at, t0());
    assert_eq!(state_of_a.ended_at, Some(t0()));
    assert_eq!(state_of_a.status, RunStatus::Success);
}

#[test]
fn case_32_the_daemon_changes_nothing_in_the_spaces_root_and_in_the_apps_root() {
    let sb = sandbox_with(&["noop"]);
    let spaces = tree(sb.spaces_root());
    let apps = tree(sb.apps_root());

    let daemon = sb.start_daemon();
    let id = sb.run_start("demo", "noop");
    sb.wait_finished(&id);
    daemon.terminate();

    assert_eq!(tree(sb.spaces_root()), spaces);
    assert_eq!(tree(sb.apps_root()), apps);
}

#[test]
fn case_42_bytes_that_are_not_http_leave_the_daemon_serving() {
    let sb = sandbox_with(&["hello"]);
    let _daemon = sb.start_daemon();

    let mut stream = UnixStream::connect(sb.socket()).unwrap();
    stream.set_read_timeout(Some(WATCHDOG)).unwrap();
    stream.set_write_timeout(Some(WATCHDOG)).unwrap();
    // Whether the daemon takes the bytes is its business: it may close before it has read
    // them, so a failure of the write or of the shutdown says nothing.
    let _ = stream.write_all(b"this is not http\r\n\r\n");
    let _ = stream.shutdown(Shutdown::Write);

    // The reading stops by the end of the connection or by an error that is not the timeout;
    // both pass, whatever was read. On Linux a connection that the peer closed with unread
    // bytes ends with "connection reset".
    let mut chunk = [0_u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => {
                let timed_out = matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut);
                assert!(!timed_out, "the daemon kept the connection open: {error}");
                break;
            }
        }
    }
    drop(stream);

    // Then case 20.
    run_start_is_answered_and_recorded(&sb);
}
