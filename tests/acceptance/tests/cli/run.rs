//! Cases 47 to 52: `pero run` as a process (specification, RN1 to RN3, G4, G6, G7, D7 and
//! 5.9).
//!
//! The binary is started only through `Sandbox::pero`, which gives the process the socket and
//! the clock file of the sandbox; the case serves that socket in the test process. The only
//! waits are those of `Served` and of `Sandbox::run`, which have the watchdog of the harness.
//!
//! What a case may not rest on (159, design review 1, F2): no case looks at the status of the
//! started run, at its interval or at a second start, and a message of the stub is the message
//! that the same server gives to the same request.

use pero_acceptance::Sandbox;
use pero_api::stub::Seed;
use pero_contracts::RunId;
use pero_contracts::api::{AccessLevel, ManagedBy, RunListRequest, RunResponse, RunStartRequest};

use crate::support::{
    Canned, HELLO, OTHER, On, canned, me_seed, rec, space, stub, tail, unread, workflow,
};

/// `RUN`: the user of the test as a member of `demo`, which has the accepted workflow `hello`.
fn run_seed() -> Seed {
    let demo = space("demo");
    me_seed()
        .space(&demo, ManagedBy::Folder)
        .grant(&demo, "tester", AccessLevel::Member)
        .workflow(
            rec(
                "demo",
                "hello",
                1,
                HELLO,
                "/srv/pero/spaces/demo/main/pero/hello.yaml",
            ),
            HELLO,
        )
}

/// `listed`: the run ids of the runs that `run_list` of `hello` in `demo` returns.
#[track_caller]
fn listed(on: &On) -> Vec<RunId> {
    on.answer_of::<RunListRequest>(r#"{"space":"demo","workflow":"hello"}"#)
        .runs
        .into_iter()
        .map(|run| run.run_id)
        .collect()
}

#[test]
fn case_47_run_with_json_prints_the_answer_on_one_line() {
    let on = stub(run_seed());

    let out = on.sb.pero(&["run", "demo", "hello", "--json"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    let Some(line) = out.stdout.strip_suffix('\n') else {
        panic!("the standard output does not end with a line feed: {out:?}");
    };
    assert!(!line.contains('\n'), "{out:?}");
    // Read strictly: the type rejects an unknown member.
    let answer: RunResponse = match serde_json::from_str(line) {
        Ok(answer) => answer,
        Err(error) => panic!("the standard output is no answer of run_start: {error}: {out:?}"),
    };
    assert_eq!(answer.run.space, space("demo"));
    assert_eq!(answer.run.workflow, workflow("hello"));
    assert_eq!(
        out.stdout,
        format!("{}\n", serde_json::to_string(&answer).unwrap())
    );
    assert_eq!(listed(&on), [answer.run.run_id]);
    on.stop();
}

#[test]
fn case_48_run_without_json_prints_the_run_id_as_before() {
    let on = stub(run_seed());

    let out = on.sb.pero(&["run", "demo", "hello"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    let run_id = out
        .stdout
        .strip_suffix('\n')
        .and_then(|line| line.parse::<RunId>().ok());
    let Some(run_id) = run_id else {
        panic!("the standard output is not a run id and a line feed: {out:?}");
    };
    assert_eq!(listed(&on), [run_id]);
    on.stop();
}

#[test]
fn case_49_an_error_of_the_daemon_is_one_line_with_its_message_also_with_json() {
    let on = stub(run_seed());

    let out = on.sb.pero(&["run", "ghost", "hello", "--json"]);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    let message = on.msg("run_start", r#"{"space":"ghost","workflow":"hello"}"#);
    assert_eq!(out.stderr, format!("pero: {message}\n"));
    on.stop();
}

#[test]
fn case_50_json_given_twice_is_a_wrong_usage_and_starts_no_run() {
    let on = stub(run_seed());

    let out = on.sb.pero(&["run", "demo", "hello", "--json", "--json"]);

    assert_eq!(out.code, Some(2), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    assert!(out.stderr.contains("Usage"), "{out:?}");
    assert_eq!(listed(&on), []);
    on.stop();
}

#[test]
fn case_51_run_checks_the_version_of_the_daemon_after_an_answer_that_does_not_read() {
    let body = r#"{"added_later":true}"#;
    let on = canned(Canned::new().answer("run_start", 200, body).answer(
        "daemon_status",
        200,
        OTHER,
    ));

    let out = on.sb.pero(&["run", "demo", "hello"]);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    let (text, _) = unread::<RunStartRequest>(200, body.as_bytes());
    assert_eq!(out.stderr, format!("pero: {text}{}\n", tail()));
    on.assert_requests(&[
        ("run_start", r#"{"space":"demo","workflow":"hello"}"#),
        ("daemon_status", "{}"),
    ]);
    on.stop();
}

#[test]
fn case_52_the_help_of_run_names_json() {
    // Nothing serves the socket: the help asks no daemon.
    let sb = Sandbox::new();

    let out = sb.pero(&["run", "--help"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert!(out.stdout.contains("--json"), "{out:?}");
}
