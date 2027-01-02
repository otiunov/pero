//! Cases 34 to 38: the failures of the four commands, through `Canned` and on a socket that
//! nobody serves (specification, ALL2, ALL4, RUN3 and 5.5; 152, E1, E2, G2 and V1 to V5).
//!
//! The six situations of the test cases are the six places where a request of the four
//! functions can fail. Every case runs every situation, each on a new `Canned` with the answers
//! of its row and those that the case names, and the record of the requests shows that nothing
//! follows a failure but, where 152 asks for it, the one question for the version of the
//! daemon. Every result is an `Err` with nothing written, which is the exit code 1.

use pero_acceptance::Sandbox;
use pero_api::cli::{
    CancelArgs, CliError, RerunArgs, ResumeArgs, RunArgs, VERSION, cancel, rerun, resume, run,
};
use pero_api::client::{Client, ClientError};
use pero_contracts::api::{
    ErrorCode, RunCancelRequest, RunRerunRequest, RunResumeRequest, RunStartRequest,
    WorkflowShowRequest,
};

use crate::kit::{DONE, LIVE, LOST, R, REFUSED, SHOW, STRANGE, W, addr, api, rerun_body, start};
use crate::support::{
    Called, Canned, OTHER, OTHER_VERSION, On, call, canned, parsed, reads, same, tail, unread,
};

/// Where a request of the four functions can fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Situation {
    /// `run` without a parameter: `run_start` fails.
    A,
    /// `run` with a parameter: `workflow_show` fails, and `run_start` would be answered.
    B,
    /// `run` with a parameter: `workflow_show` is answered, and `run_start` fails.
    C,
    /// `rerun`: `run_rerun` fails.
    D,
    /// `resume`: `run_resume` fails.
    E,
    /// `cancel`: `run_cancel` fails.
    F,
}

impl Situation {
    const ALL: [Situation; 6] = [
        Situation::A,
        Situation::B,
        Situation::C,
        Situation::D,
        Situation::E,
        Situation::F,
    ];

    /// The name of the failing request.
    fn failing(self) -> &'static str {
        match self {
            Situation::A | Situation::C => "run_start",
            Situation::B => "workflow_show",
            Situation::D => "run_rerun",
            Situation::E => "run_resume",
            Situation::F => "run_cancel",
        }
    }

    /// A `Canned` with what is answered besides the failing request.
    fn besides(self) -> Canned {
        match self {
            Situation::B => Canned::new().answer("run_start", 200, R),
            Situation::C => Canned::new().answer("workflow_show", 200, W),
            Situation::A | Situation::D | Situation::E | Situation::F => Canned::new(),
        }
    }

    /// The action of the situation, with this client.
    async fn act(self, client: &Client) -> Called {
        match self {
            Situation::A => call(run, parsed::<RunArgs>(&["demo", "export"]), client).await,
            Situation::B | Situation::C => {
                call(
                    run,
                    parsed::<RunArgs>(&["demo", "export", "--param", "limit=1"]),
                    client,
                )
                .await
            }
            Situation::D => {
                call(
                    rerun,
                    parsed::<RerunArgs>(&["demo", "export", DONE, "--from", "load"]),
                    client,
                )
                .await
            }
            Situation::E => {
                call(
                    resume,
                    parsed::<ResumeArgs>(&["demo", "export", LOST]),
                    client,
                )
                .await
            }
            Situation::F => {
                call(
                    cancel,
                    parsed::<CancelArgs>(&["demo", "export", LIVE]),
                    client,
                )
                .await
            }
        }
    }

    /// The requests up to the failure.
    fn requests(self) -> Vec<(&'static str, String)> {
        match self {
            Situation::A => vec![("run_start", SHOW.to_owned())],
            // `run_start` is not sent.
            Situation::B => vec![("workflow_show", SHOW.to_owned())],
            Situation::C => vec![
                ("workflow_show", SHOW.to_owned()),
                ("run_start", start(r#"{"limit":1}"#)),
            ],
            Situation::D => vec![("run_rerun", rerun_body(DONE, "load"))],
            Situation::E => vec![("run_resume", addr(LOST))],
            Situation::F => vec![("run_cancel", addr(LIVE))],
        }
    }

    /// `U(C)` for the command `C` of the failing request, and the text of its `serde_json`
    /// cause: `unread::<C>(200, STRANGE)`.
    #[track_caller]
    fn unread(self) -> (String, String) {
        let body = STRANGE.as_bytes();
        match self {
            Situation::A | Situation::C => unread::<RunStartRequest>(200, body),
            Situation::B => unread::<WorkflowShowRequest>(200, body),
            Situation::D => unread::<RunRerunRequest>(200, body),
            Situation::E => unread::<RunResumeRequest>(200, body),
            Situation::F => unread::<RunCancelRequest>(200, body),
        }
    }
}

/// The bodies that a situation answers besides its failing request read.
fn assert_the_bodies_read() {
    reads::<RunStartRequest>(R);
    reads::<WorkflowShowRequest>(W);
}

/// The server got exactly the requests of the situation, and then, when the case says so,
/// the one question for the version of the daemon.
#[track_caller]
fn assert_requests(on: &On, situation: Situation, then_the_version: bool) {
    let mut expected = situation.requests();
    if then_the_version {
        expected.push(("daemon_status", "{}".to_owned()));
    }
    let expected: Vec<(&str, &str)> = expected
        .iter()
        .map(|(name, body)| (*name, body.as_str()))
        .collect();
    on.assert_requests(&expected);
}

/// `Err(e)`, nothing written; `api(e)` is the code; `L(e)` is `the request was refused`.
#[track_caller]
fn assert_the_error_itself(called: &Called, code: ErrorCode) {
    let error = called.assert_failed_silently();
    assert_eq!(api(error), code);
    assert_eq!(called.line(), REFUSED);
}

/// `Err(CliError::OtherVersion { daemon, client, .. })` with the version of `OTHER` and
/// `VERSION`, nothing written, and a line that is this text followed by `TAIL`.
#[track_caller]
fn assert_other_version(called: &Called, failure: &str) {
    let error = called.assert_failed_silently();
    match error {
        CliError::OtherVersion { daemon, client, .. } => {
            assert_eq!(daemon.as_str(), OTHER_VERSION);
            assert_eq!(*client, VERSION);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(called.line(), format!("{failure}{}", tail()));
}

/// `Err(CliError::Unreadable { .. })`, nothing written, and a line that is this text alone.
#[track_caller]
fn assert_unreadable(called: &Called, failure: &str) {
    let error = called.assert_failed_silently();
    assert!(matches!(error, CliError::Unreadable { .. }), "{error:?}");
    assert_eq!(called.line(), failure);
}

#[tokio::test(flavor = "local")]
async fn case_34_an_error_of_the_daemon_fails_the_command_with_its_message_and_ends_it() {
    assert_the_bodies_read();
    let codes = [
        ErrorCode::Unauthenticated,
        ErrorCode::Forbidden,
        ErrorCode::NotFound,
        ErrorCode::MethodNotAllowed,
        ErrorCode::Conflict,
        ErrorCode::TooLarge,
        ErrorCode::Invalid,
        ErrorCode::Internal,
        ErrorCode::Unavailable,
    ];

    for situation in Situation::ALL {
        for code in codes {
            // Shown when the row fails.
            println!("situation {situation:?}, code {code}");
            let on = canned(
                situation
                    .besides()
                    .error(situation.failing(), code, REFUSED)
                    .answer("daemon_status", 200, OTHER),
            );

            let called = situation.act(&on.client).await;

            assert_the_error_itself(&called, code);
            // No `daemon_status` among them: the version is not asked.
            assert_requests(&on, situation, false);
            on.stop();
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_35_unknown_command_and_bad_request_from_another_version_say_so() {
    assert_the_bodies_read();

    for situation in Situation::ALL {
        for code in [ErrorCode::UnknownCommand, ErrorCode::BadRequest] {
            println!("situation {situation:?}, code {code}");
            let on = canned(
                situation
                    .besides()
                    .error(situation.failing(), code, REFUSED)
                    .answer("daemon_status", 200, OTHER),
            );

            let called = situation.act(&on.client).await;

            assert_other_version(&called, REFUSED);
            assert_requests(&on, situation, true);
            on.stop();
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_36_unknown_command_and_bad_request_from_this_version_are_the_error_itself() {
    assert_the_bodies_read();

    for situation in Situation::ALL {
        for code in [ErrorCode::UnknownCommand, ErrorCode::BadRequest] {
            println!("situation {situation:?}, code {code}");
            let on = canned(
                situation
                    .besides()
                    .error(situation.failing(), code, REFUSED)
                    .answer("daemon_status", 200, same()),
            );

            let called = situation.act(&on.client).await;

            assert_the_error_itself(&called, code);
            assert_requests(&on, situation, true);
            on.stop();
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_37_an_answer_that_does_not_read_is_checked_against_the_version_of_the_daemon() {
    assert_the_bodies_read();

    for situation in Situation::ALL {
        let (text, cause) = situation.unread();
        let strange = || {
            situation
                .besides()
                .answer(situation.failing(), 200, STRANGE)
        };

        // (i) A daemon of another version.
        println!("situation {situation:?}, row i");
        let on = canned(strange().answer("daemon_status", 200, OTHER));
        let called = situation.act(&on.client).await;
        assert_other_version(&called, &text);
        assert_requests(&on, situation, true);
        on.stop();

        // (ii) A daemon of this version: the line holds the text of the cause once.
        println!("situation {situation:?}, row ii");
        let on = canned(strange().answer("daemon_status", 200, same()));
        let called = situation.act(&on.client).await;
        assert_unreadable(&called, &text);
        assert!(!cause.is_empty());
        assert_eq!(
            called.line().matches(&cause).count(),
            1,
            "{}",
            called.line()
        );
        assert_requests(&on, situation, true);
        on.stop();

        // (iii) Nothing is canned for `daemon_status`: its answer is an error.
        println!("situation {situation:?}, row iii");
        let on = canned(strange());
        let called = situation.act(&on.client).await;
        assert_unreadable(&called, &text);
        assert_requests(&on, situation, true);
        on.stop();
    }
}

#[tokio::test(flavor = "local")]
async fn case_38_without_a_daemon_every_command_fails_with_a_line_that_names_the_socket() {
    // Nothing serves the socket of the sandbox.
    let sb = Sandbox::new();
    let client = Client::new(sb.socket());
    let words = format!(
        "cannot connect to the daemon on the socket {}: ",
        sb.socket().display()
    );

    // The actions of the situations a, b, d, e and f: the action of c is that of b.
    for situation in [
        Situation::A,
        Situation::B,
        Situation::D,
        Situation::E,
        Situation::F,
    ] {
        println!("situation {situation:?}");

        let called = situation.act(&client).await;

        let error = called.assert_failed_silently();
        assert!(
            matches!(error, CliError::Client(ClientError::Connect { .. })),
            "{error:?}"
        );
        let line = called.line();
        assert!(line.starts_with(&words), "{line}");
    }
}
