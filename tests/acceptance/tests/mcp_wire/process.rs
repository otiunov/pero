//! Cases 16 to 18: the clock, the log level, and a daemon process (specification, ME4, MW3,
//! MO1, MO4, MO6 and MD7).
//!
//! Case 17 sets the variable of the setting `log_level`. The binary does not read that
//! setting before 300-assembly, so until then the case shows what a conversation without the
//! variable shows (specification, D12 and A1; design review 1, P3-2). It is here so that it
//! holds on the day the variable is read.
//!
//! Case 18 runs against a real `pero daemon` process of the build and compares with what that
//! daemon answers to the same request of the test itself, not with a text of the skeleton. Its
//! two requests are ones that any daemon answers the same twice: a read, and a start of a
//! workflow that is not there.

use pero_acceptance::HttpAnswer;
use pero_contracts::api::{ErrorBody, ErrorCode};
use serde_json::json;

use crate::mcp_support::{
    Canned, ONE, call, call_with, canned, good, listed, m, mcall_with, nobody, req, res,
};
use crate::support::{
    Talk, assert_line1, body_of, ghost, init, initialized_result, mcp, no_clock, result_of,
};

#[test]
fn case_16_a_test_clock_that_is_not_there_ends_the_process_before_the_bridge() {
    let on = nobody();
    let c = Talk::start(no_clock(&on.sb, on.sb.command(&["mcp"])));

    // Nothing is sent, and the input is left open: the process ended without its input, so
    // the clock comes before the bridge.
    let ended = c.end();

    ended.assert_code(Some(1));
    assert_eq!(ended.out.stdout, "", "{:?}", ended.out);
    assert_line1(&ended.out, "pero: cannot read the test clock file ");
}

#[test]
fn case_17_the_level_trace_changes_nothing_of_the_standard_output() {
    let on = canned(Canned::new().answer("daemon_status", 200, ONE));
    let mut command = on.sb.command(&["mcp"]);
    command.env("PERO_DAEMON_LOG_LEVEL", "trace");
    let mut c = Talk::start(command);

    c.say(&init(1));
    c.hear_as(&res(1, initialized_result()));
    c.say(&req(2, "tools/list"));
    c.hear_as(&res(2, listed()));
    c.say(&call(3, "daemon_status"));
    c.hear_as(&res(3, good(ONE)));
    c.say(&mcall_with(4, "daemon_status", json!({})));
    c.hear_as(&res(4, m(good(ONE))));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_only(4);
    // The standard error is not looked at: what it holds at this level is for 300.
    on.stop();
}

/// The case can judge this answer of the daemon: it is no error with the code
/// `unknown_command` or `bad_request`. After these two codes the bridge asks for the version
/// of the daemon, and its result may have a second entry (153, DV2).
#[track_caller]
fn assert_judged(name: &str, answer: &HttpAnswer) {
    if answer.status == 200 {
        return;
    }
    let body = body_of(answer);
    let error = match serde_json::from_str::<ErrorBody>(&body) {
        Ok(body) => body.error,
        Err(error) => panic!(
            "the case cannot judge {name}: the answer with the status {} is no error body: {error}: {body}",
            answer.status
        ),
    };
    assert!(
        !matches!(
            error.code,
            ErrorCode::UnknownCommand | ErrorCode::BadRequest
        ),
        "the case cannot judge {name}: the daemon answers with the code {}: {body}",
        error.code
    );
}

#[test]
fn case_18_a_call_is_answered_with_what_a_daemon_process_answers() {
    // A real `pero daemon` process of the build, on an empty spaces root.
    let on = nobody();
    let daemon = on.sb.start_daemon();
    let d1 = on.direct("daemon_status", &json!({}));
    let d2 = on.direct("run_start", &ghost());
    assert_judged("daemon_status", &d1);
    assert_judged("run_start", &d2);
    let mut c = mcp(&on);

    c.say(&call_with(1, "daemon_status", json!({})));
    c.hear_as(&res(1, result_of(&d1)));
    c.say(&call_with(2, "run_start", ghost()));
    c.hear_as(&res(2, result_of(&d2)));
    c.close_input();
    let ended = c.end();

    // The daemon is not disturbed.
    let end = daemon.terminate();

    ended.assert_code(Some(0));
    ended.assert_only(2);
    ended.assert_quiet();
    assert_eq!(end.code, Some(0), "{end:?}");
    assert!(
        !end.stderr.lines().any(|line| line.starts_with("pero: ")),
        "{end:?}"
    );
}
