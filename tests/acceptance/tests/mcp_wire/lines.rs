//! Cases 5 to 8: the end of the input, and lines (specification, ME1, ME2, ME5, MO1, MO2, MO5
//! and MD1).
//!
//! Every case has nothing on its socket: the bridge asks nothing of the daemon at its start,
//! and none of these messages is a call.

use pero_acceptance::run_closed_stdout;
use serde_json::json;

use crate::mcp_support::{E_METHOD, E_PARSE, err, err0, listed, nobody, note, req, res};
use crate::support::{assert_quiet, init, initialized_result, mcp};

#[test]
fn case_05_an_input_that_has_ended_is_the_code_0_and_nothing_written() {
    let on = nobody();

    // (a) The standard input is `/dev/null`.
    let out = on.sb.pero(&["mcp"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    assert_quiet(&out);

    // (b) Nothing was to be written, so the output that nobody reads was not met.
    let out = run_closed_stdout(on.sb.command(&["mcp"]));

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_quiet(&out);
}

#[test]
fn case_06_three_answers_are_heard_while_the_input_is_open_and_no_daemon_is_asked() {
    let on = nobody();
    let mut c = mcp(&on);

    // Each answer is heard while the input is still open.
    c.say(&init(1));
    c.hear_as(&res(1, initialized_result()));
    c.say(&note("notifications/initialized"));
    c.say(&req(2, "tools/list"));
    c.hear_as(&res(2, listed()));
    c.say(&req("p", "ping"));
    c.hear_as(&res("p", json!({})));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_only(3);
    ended.assert_quiet();
    // Nothing is at the path of the socket at the end.
    assert!(
        std::fs::symlink_metadata(on.sb.socket()).is_err(),
        "something is at {}",
        on.sb.socket().display()
    );
}

#[test]
fn case_07_a_last_line_without_a_line_feed_is_answered_with_one() {
    let on = nobody();
    let mut c = mcp(&on);

    // The request has no line feed behind it: the end of the input ends its line.
    c.send_bytes(req(1, "ping").to_string().as_bytes());
    c.close_input();
    c.hear_as(&res(1, json!({})));
    let ended = c.end();

    ended.assert_code(Some(0));
    // The answer ends with its line feed though the request had none.
    ended.assert_only(1);
    ended.assert_quiet();
}

#[test]
fn case_08_a_line_that_is_no_message_does_not_end_the_process() {
    let on = nobody();
    let mut c = mcp(&on);

    // An empty line is answered with nothing.
    c.send("");
    c.send("this is no message");
    c.hear_as(&err0(E_PARSE));
    // Two bytes that are no UTF-8, and a line feed.
    c.send_bytes(b"\xff\xfe\n");
    c.hear_as(&err0(E_PARSE));
    c.say(&req(1, "no/such"));
    c.hear_as(&err(1, E_METHOD));
    c.say(&req(2, "ping"));
    c.hear_as(&res(2, json!({})));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_only(4);
    ended.assert_quiet();
}
