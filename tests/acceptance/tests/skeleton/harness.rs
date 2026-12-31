//! Cases 33 to 41 and 43: the harness itself (specification, H1 to H6, H9, H12 to H14).
//! Cases 44 to 46 are unit tests of the harness, in `tests/acceptance/src/daemon.rs`.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

use pero_acceptance::{
    CANARY_ENV, STEP_PATH, Sandbox, StateDocs, TestClock, WATCHDOG, http_request, pero_exe, t0,
    tree, wait_for,
};
use pero_contracts::state::{
    ActiveRunMarker, Actor, Exit, RunContext, RunState, RunStatus, StateFile, StepResult,
    StepState, StepStatus, Trigger,
};
use pero_contracts::{ContentHash, Duration, Interval, RunId};
use pero_platform::{Pid, ProcessStart, process_start};

use crate::support::ts;

/// Whether the process that had this id and this start is still there.
fn is_running(pid: Pid, start: &ProcessStart) -> bool {
    matches!(process_start(pid), Ok(Some(now)) if now == *start)
}

/// The position of the first occurrence of `needle` in `data`.
fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    data.windows(needle.len())
        .position(|window| window == needle)
}

/// Reads from the connection until `data` holds the empty line that ends a request header,
/// and returns the length of the header with that line. A read timeout, an end or an error
/// before that fails the listener thread, and with it the test that joins it.
fn read_header(stream: &mut UnixStream, data: &mut Vec<u8>) -> usize {
    loop {
        if let Some(at) = find(data, b"\r\n\r\n") {
            return at + 4;
        }
        let mut chunk = [0_u8; 4096];
        let count = stream.read(&mut chunk).unwrap();
        assert!(count > 0, "the connection ended inside the request header");
        data.extend_from_slice(&chunk[..count]);
    }
}

#[test]
fn case_33_dropping_a_daemon_ends_its_process_and_waits_for_it() {
    let sb = Sandbox::new();
    let daemon = sb.start_daemon();
    let pid = Pid::new(daemon.pid()).unwrap();
    let start = process_start(pid).unwrap().unwrap();

    drop(daemon);

    // The id is only looked up here. The process is gone: `Drop` has waited for it.
    assert!(!is_running(pid, &start));
}

#[test]
fn case_34_a_test_that_panics_leaves_no_daemon_running() {
    let cell: Mutex<Option<(Pid, ProcessStart)>> = Mutex::new(None);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let sb = Sandbox::new();
        let daemon = sb.start_daemon();
        let pid = Pid::new(daemon.pid()).unwrap();
        let start = process_start(pid).unwrap().unwrap();
        *cell.lock().unwrap() = Some((pid, start));
        panic!("case 34 panics on purpose, with its daemon running");
    }));

    assert!(result.is_err());
    let (pid, start) = cell.lock().unwrap().take().unwrap();
    assert!(!is_running(pid, &start));
}

#[test]
fn case_35_the_test_clock_is_a_file_that_is_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let p = folder.path().join("clock");

    let c = TestClock::create(&p, t0());

    let text = std::fs::read_to_string(&p).unwrap();
    assert_eq!(text.trim(), "2026-12-25T03:00:00.000Z");
    assert_eq!(c.now(), t0());

    let new_year = ts("2027-01-01T00:00:00Z");
    c.set(new_year);

    assert_eq!(c.now(), new_year);

    let moved = c.advance(Duration::from_secs(90));

    assert_eq!(moved, ts("2027-01-01T00:01:30.000Z"));
    assert_eq!(c.now(), moved);

    let names: Vec<_> = std::fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["clock"]);
    assert_eq!(c.path(), p);

    // A relative path is refused before anything is written.
    let relative = catch_unwind(|| TestClock::create("clock", t0()));
    assert!(relative.is_err());
}

#[test]
fn case_36_wait_for_returns_the_first_value_of_the_probe() {
    let mut calls = 0;

    let value = wait_for("three", || {
        calls += 1;
        (calls == 3).then_some(7)
    });

    assert_eq!(value, 7);
    assert_eq!(calls, 3);

    let mut calls = 0;

    let value = wait_for("one", || {
        calls += 1;
        Some(1)
    });

    assert_eq!(value, 1);
    assert_eq!(calls, 1);
}

#[test]
fn case_37_a_sandbox_has_its_paths_its_clock_and_its_environment() {
    let sb = Sandbox::new();
    let spaces = sb.spaces_root().to_path_buf();
    let apps = sb.apps_root().to_path_buf();
    let data = sb.data_root().to_path_buf();
    let socket = sb.socket().to_path_buf();
    let clock = sb.clock().path().to_path_buf();

    assert!(spaces.is_dir());
    assert!(apps.is_dir());
    assert!(!data.exists());
    assert!(!socket.exists());
    for path in [&spaces, &apps, &data, &socket, &clock] {
        assert!(path.is_absolute(), "{}", path.display());
    }
    assert_eq!(spaces.canonicalize().unwrap(), spaces);
    assert_eq!(apps.canonicalize().unwrap(), apps);
    assert!(socket.as_os_str().len() <= 100, "{}", socket.display());
    assert_eq!(sb.clock().now(), t0());

    let command = sb.command(&["daemon"]);
    assert_eq!(Path::new(command.get_program()), pero_exe());
    assert_eq!(command.get_args().collect::<Vec<_>>(), ["daemon"]);
    let envs: BTreeMap<String, String> = command
        .get_envs()
        .map(|(name, value)| {
            let value = value.unwrap_or_else(|| panic!("the variable {name:?} is removed"));
            (
                name.to_str().unwrap().to_owned(),
                value.to_str().unwrap().to_owned(),
            )
        })
        .collect();
    let text = |path: &Path| path.to_str().unwrap().to_owned();
    let expected: BTreeMap<String, String> = [
        ("PERO_DAEMON_SPACES_ROOT", text(&spaces)),
        ("PERO_DAEMON_APPS_ROOT", text(&apps)),
        ("PERO_DAEMON_DATA_ROOT", text(&data)),
        ("PERO_DAEMON_SOCKET", text(&socket)),
        ("PERO_DAEMON_PATH", "/usr/bin:/bin".to_owned()),
        ("PERO_TEST_CLOCK", text(&clock)),
        ("PERO_ACCEPTANCE_CANARY", "1".to_owned()),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect();
    assert_eq!(envs, expected);
    assert_eq!(expected.len(), 7);
    assert_eq!(STEP_PATH, "/usr/bin:/bin");
    assert_eq!(CANARY_ENV, "PERO_ACCEPTANCE_CANARY");

    drop(sb);

    for path in [&spaces, &apps, &data, &socket, &clock] {
        assert!(!path.exists(), "{} is still there", path.display());
    }
}

#[test]
fn case_38_state_documents_are_found_by_their_content_and_a_tree_lists_every_entry() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    let id: RunId = "2026-12-25T03-00-00Z_k7f2".parse().unwrap();
    let other: RunId = "2026-12-25T03-00-00Z_aaaa".parse().unwrap();

    let run = RunState {
        format: RunState::FORMAT,
        run_id: id.clone(),
        space: "demo".parse().unwrap(),
        workflow: "hello".parse().unwrap(),
        status: RunStatus::Success,
        started_at: t0(),
        ended_at: Some(t0()),
        requests: Vec::new(),
    };
    let context = RunContext {
        format: RunContext::FORMAT,
        run_id: id.clone(),
        space: "demo".parse().unwrap(),
        workflow: "hello".parse().unwrap(),
        workflow_version: 1,
        workflow_hash: ContentHash::of(b"hello"),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: t0(),
        interval: Interval::new(t0(), t0()).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: Default::default(),
        vars: BTreeMap::new(),
        source_root: None,
    };
    let step = StepState {
        format: StepState::FORMAT,
        run_id: id.clone(),
        step: "hello".parse().unwrap(),
        status: StepStatus::Waiting,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    };
    let result = StepResult {
        format: StepResult::FORMAT,
        run_id: id.clone(),
        step: "hello".parse().unwrap(),
        attempt: 2,
        started_at: t0(),
        ended_at: t0(),
        exit: Exit::Exited { code: 0 },
        stop: None,
        log_stop: None,
    };
    let marker = ActiveRunMarker {
        format: ActiveRunMarker::FORMAT,
        space: "demo".parse().unwrap(),
        workflow: "hello".parse().unwrap(),
        run_id: id.clone(),
    };
    // A second run state, in two files that are not read: a name that starts with a dot, and
    // a name that does not end with `.json`.
    let second = RunState {
        run_id: other.clone(),
        ..run.clone()
    };

    std::fs::create_dir_all(root.join("a/b/c")).unwrap();
    let files: [(&str, Vec<u8>); 8] = [
        ("a/x.json", run.to_json().unwrap()),
        ("a/b/y.json", context.to_json().unwrap()),
        ("a/b/c/state.json", step.to_json().unwrap()),
        ("r.json", result.to_json().unwrap()),
        ("m.json", marker.to_json().unwrap()),
        (".hidden.json", second.to_json().unwrap()),
        ("notes.txt", second.to_json().unwrap()),
        ("junk.json", b"{}".to_vec()),
    ];
    for (name, bytes) in &files {
        std::fs::write(root.join(name), bytes).unwrap();
    }

    let d = StateDocs::read(root);

    assert_eq!(d.runs, std::slice::from_ref(&run));
    assert_eq!(d.contexts, std::slice::from_ref(&context));
    assert_eq!(d.steps, std::slice::from_ref(&step));
    assert_eq!(d.results, std::slice::from_ref(&result));
    assert_eq!(d.markers, std::slice::from_ref(&marker));

    assert_eq!(d.run(&id), Some(&run));
    assert_eq!(d.context(&id), Some(&context));
    assert_eq!(d.step(&id, "hello"), Some(&step));
    assert_eq!(d.result(&id, "hello", 2), Some(&result));
    assert_eq!(d.run(&other), None);
    assert_eq!(d.context(&other), None);
    assert_eq!(d.step(&other, "hello"), None);
    assert_eq!(d.result(&other, "hello", 2), None);
    // The step key and the attempt are part of the lookup.
    assert_eq!(d.step(&id, "other"), None);
    assert_eq!(d.result(&id, "other", 2), None);
    assert_eq!(d.result(&id, "hello", 1), None);

    let mut expected: BTreeMap<String, Option<Vec<u8>>> = files
        .iter()
        .map(|(name, bytes)| ((*name).to_owned(), Some(bytes.clone())))
        .collect();
    for name in ["a", "a/b", "a/b/c"] {
        expected.insert(name.to_owned(), None);
    }
    assert_eq!(expected.len(), 11);
    assert_eq!(tree(root), expected);

    assert!(tree(&root.join("nothing-here")).is_empty());
}

#[test]
fn case_39_the_executable_is_built_once_and_runs() {
    let p = pero_exe();
    let q = pero_exe();

    assert!(p.is_absolute(), "{}", p.display());
    assert!(p.is_file(), "{}", p.display());
    assert_eq!(p.file_name().unwrap(), "pero");
    assert_eq!(q, p);

    // Run through a sandbox, as every `pero` process of a test is.
    let sb = Sandbox::new();
    let mut command = Command::new(p);
    command.arg("--version");
    let out = sb.run(command);
    assert_eq!(out.code, Some(0), "{out:?}");
}

#[test]
fn case_40_http_request_sends_one_request_and_reads_one_answer() {
    // The socket path of a sandbox is in a temporary folder and short enough to bind.
    let sb = Sandbox::new();
    let socket = sb.socket().to_path_buf();
    let listener = UnixListener::bind(&socket).unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(WATCHDOG)).unwrap();
        // The request, up to the end of its body.
        let mut data = Vec::new();
        let header_len = read_header(&mut stream, &mut data);
        let header = String::from_utf8(data[..header_len].to_vec()).unwrap();
        let length: usize = header
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse().unwrap())
            })
            .unwrap();
        while data.len() < header_len + length {
            let mut chunk = [0_u8; 4096];
            let count = stream.read(&mut chunk).unwrap();
            assert!(count > 0, "the connection ended inside the request body");
            data.extend_from_slice(&chunk[..count]);
        }
        stream
            .write_all(
                b"HTTP/1.1 418 I'm a teapot\r\nContent-Type: application/json\r\nX-Two: a\r\nX-Two: b\r\nContent-Length: 2\r\n\r\nhi",
            )
            .unwrap();
        (header, data[header_len..].to_vec())
    });

    let a = http_request(&socket, "PUT", "/x?y=1", &[("X-One", "1")], b"body");
    let (header, body) = server.join().unwrap();

    assert_eq!(a.status, 418);
    assert_eq!(a.header("content-type"), Some("application/json"));
    assert_eq!(a.header("x-two"), Some("a"));
    assert_eq!(a.header("nope"), None);
    assert_eq!(a.body, b"hi");

    let mut lines = header.lines();
    assert_eq!(lines.next(), Some("PUT /x?y=1 HTTP/1.1"));
    // The headers of the request, with the names in lower case.
    let headers: Vec<String> = lines
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (name, value) = line.split_once(':').unwrap();
            format!("{}: {}", name.to_ascii_lowercase(), value.trim())
        })
        .collect();
    for expected in [
        "host: pero",
        "connection: close",
        "content-length: 4",
        "x-one: 1",
    ] {
        assert!(
            headers.iter().any(|header| header == expected),
            "{expected}: {headers:?}"
        );
    }
    assert_eq!(body, b"body");
}

#[test]
fn case_41_run_gives_the_code_and_keeps_the_two_outputs_apart() {
    let sb = Sandbox::new();

    let version = sb.pero(&["--version"]);
    let nope = sb.pero(&["nope"]);

    assert_eq!(version.code, Some(0), "{version:?}");
    assert!(!version.stdout.is_empty(), "{version:?}");
    assert_eq!(version.stderr, "", "{version:?}");
    assert_eq!(nope.code, Some(2), "{nope:?}");
    assert_eq!(nope.stdout, "", "{nope:?}");
    assert!(!nope.stderr.is_empty(), "{nope:?}");
}

#[test]
fn case_43_an_answer_that_comes_before_the_request_is_read_is_still_one_whole_answer() {
    let sb = Sandbox::new();
    let socket = sb.socket().to_path_buf();
    let listener = UnixListener::bind(&socket).unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(WATCHDOG)).unwrap();
        // Only the header of the request is read; its body stays unread.
        let mut data = Vec::new();
        read_header(&mut stream, &mut data);
        stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 2\r\n\r\nnotail")
            .unwrap();
        // The connection is closed here, at once.
    });

    let body = vec![b' '; 300_000];
    // The write of the body fails when the thread closes, and on Linux the connection then
    // ends with "connection reset", which comes after the answer and is never read.
    let a = http_request(&socket, "POST", "/x", &[], &body);
    server.join().unwrap();

    assert_eq!(a.status, 404);
    // `tail` is not part of the answer.
    assert_eq!(a.body, b"no");
}
