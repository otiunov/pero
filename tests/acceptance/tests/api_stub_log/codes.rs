//! Cases 38 to 40: the codes of the command, what it does not change, and what its messages
//! do not hold (specification, LX1, LR4, LG3, LG5, LG6, LS7 and FS3; 013, B6 and 5.3).
//!
//! `run_log` is never answered `conflict`: `support::checked` fails for every status that the
//! command does not have, and these cases ask for runs in each of the six statuses, with a
//! request, for a workflow that is paused, for one without a record, and in both management
//! modes.

use std::sync::Arc;

use pero_api::stub::{Seed, Stub};
use pero_contracts::api::{RunDetail, RunLogRequest, RunRef, RunSummary};
use serde_json::Value;

use crate::attempts::{assert_requests, requests_of_case_29};
use crate::seeds::{
    log_e1, log_e2, none, ord, req, rf, ro, rr, rs, six, six_run, steps, steps_without_logs, wf,
};
use crate::support::{
    ALICE, CAROL, DAVE, ERIN, Members, NOBODY, Started, assert_is, assert_log,
    assert_not_found_naming, call_on, chain, doc, error_of, form, got, items, log_body, m,
    named_body, ok_json, ref_of, refused, short, show, start,
};
use crate::values::YL;

#[test]
fn case_38_the_command_answers_alike_whatever_the_run_and_its_workflow_are() {
    let s = start(six());
    // The queued run has no step state, and the answer is not `conflict`.
    assert_not_found_naming(
        "SIX(0), queued",
        &s.log(ALICE, &six_run(0), "fetch", m()),
        "fetch",
    );
    assert_log(
        "SIX(1), running",
        &s.log(ALICE, &six_run(1), "fetch", m()),
        &log_e1().whole(),
    );
    // `needs_attention`, `success`, `failed` and `cancelled`.
    for k in 2..=5 {
        assert_log(
            &format!("SIX({k})"),
            &s.log(ALICE, &six_run(k), "fetch", m()),
            &log_e1().whole().ended(),
        );
    }
    s.assert_unchanged();

    // A run of a workflow that is paused, in a space that the folder manages.
    let s = start(wf());
    let tail_of_ro = |what: &str| {
        let before = s.snapshot();
        assert_log(what, &s.log(ALICE, &ro(), "fetch", m()), &log_e2().whole());
        s.assert_state(&before);
    };
    let tail_of_rs = |what: &str| {
        let before = s.snapshot();
        assert_log(
            what,
            &s.log(ERIN, &rs(), "fetch", m()),
            &got(items![s1 @ 0], 41),
        );
        s.assert_state(&before);
    };
    tail_of_ro("WF: the run of a paused workflow");
    let resumed = s.call(
        CAROL,
        "workflow_resume",
        &named_body("team", "portal-export"),
    );
    assert_eq!(resumed.0, 200, "workflow_resume: {}", show(&resumed));
    tail_of_ro("WF: the run of the workflow after its resume");
    // In a space that the API manages, and then for a workflow that has no record any more.
    tail_of_rs("WF: the run of sandbox");
    let deleted = s.call(
        CAROL,
        "workflow_delete",
        &named_body("sandbox", "portal-export"),
    );
    assert_eq!(deleted.0, 200, "workflow_delete: {}", show(&deleted));
    tail_of_rs("WF: the run of a workflow that was deleted");

    // A run with a cancel request: the answers of the cases 8 and 11 for the same run without
    // a request, and not `conflict`.
    let s = start(req());
    assert_log(
        "REQ: the tail",
        &s.log(ALICE, &ro(), "fetch", m()),
        &log_e2().whole(),
    );
    assert_log(
        "REQ: attempt 1, after 97, limit 2",
        &s.log(ALICE, &ro(), "fetch", m().attempt(1).after(97).limit(2)),
        &got(items![e3 @ 97, e4 @ 131], 176).more(),
    );
    s.assert_unchanged();
}

/// `stub.snapshot() == seed` after this request, whose answer has this status.
#[track_caller]
fn assert_reads_only(
    s: &Started,
    uid: u32,
    address: &RunRef,
    step_key: &str,
    members: Members,
    status: u16,
) {
    let what = format!(
        "log({uid}, {}, {step_key}; {})",
        short(address),
        members.show()
    );
    let answer = s.log(uid, address, step_key, members);
    assert_eq!(answer.0, status, "{what}: the answer is {}", show(&answer));
    s.assert_unchanged();
}

/// The body of `run_show` of this address by `carol` is 200 and equals, as JSON, the view
/// that the functions of the contract give for this run.
#[track_caller]
fn assert_shown(what: &str, stub: &Stub, address: &RunRef, expected: &Value) {
    let answer = call_on(stub, CAROL, "run_show", &ref_of(address));
    let found = ok_json(what, &answer);
    assert!(
        &found == expected,
        "{what}:\n  the answer is {}\n  expected      200 {expected}",
        show(&answer)
    );
}

#[test]
fn case_39_the_command_is_read_only_and_a_log_changes_no_other_answer() {
    let s = start(steps());

    // 1. The snapshot equals the seed after a success and after an error.
    assert_reads_only(&s, ALICE, &rr(), "transform", m(), 200);
    assert_reads_only(&s, ALICE, &rr(), "transform", m().attempt(1).after(47), 200);
    assert_reads_only(&s, ALICE, &rr(), "transform", m().attempt(1).after(7), 422);
    assert_reads_only(&s, ALICE, &none(), "fetch", m(), 404);
    assert_reads_only(&s, DAVE, &rr(), "transform", m(), 404);
    assert_reads_only(&s, NOBODY, &rr(), "transform", m(), 401);
    let body = log_body(&rr(), "transform", &m().limit(0));
    assert_is(
        "a body that does not read",
        &s.call(ALICE, "run_log", &body),
        &refused::<RunLogRequest>(&body, 400),
    );
    s.assert_unchanged();

    // 2. `run_show` and `run_list` answer for a run with logs as for the same run without
    // them. Both answers are compared with the value that the functions of the contract give.
    let without: Seed = steps_without_logs();
    let other = start(without.clone());
    let workflow = match pero_workflow::parse(YL) {
        Ok(workflow) => workflow,
        Err(error) => panic!("YL does not read: {}", chain(&error)),
    };
    let run_of = |address: &RunRef| match without.run_seed(address) {
        Some(run) => run,
        None => panic!("the seed without logs has no run {}", short(address)),
    };
    for address in [rr(), rf(), rs()] {
        let run = run_of(&address);
        let expected = doc(&RunDetail::new(
            run.state(),
            run.context(),
            &workflow,
            run.step_states(),
        ));
        assert_shown(
            &format!("run_show of {} with logs", short(&address)),
            &s.stub,
            &address,
            &expected,
        );
        assert_shown(
            &format!("run_show of {} without logs", short(&address)),
            &other.stub,
            &address,
            &expected,
        );
    }
    // The list order of `RunRef::list_order`: the later run id first.
    let order = [rr(), rs(), rf()];
    for pair in order.windows(2) {
        assert!(pair[0].list_order(&pair[1]).is_lt(), "the list order");
    }
    let summaries: Vec<Value> = order
        .iter()
        .map(|address| {
            let run = run_of(address);
            doc(&RunSummary::new(run.state(), run.context()))
        })
        .collect();
    let mut list = serde_json::Map::new();
    list.insert("runs".to_owned(), Value::Array(summaries));
    let expected = Value::Object(list);
    for (what, stub) in [("with logs", &s.stub), ("without logs", &other.stub)] {
        let what = format!("run_list {what}");
        let answer = call_on(stub, CAROL, "run_list", "{}");
        let found = ok_json(&what, &answer);
        assert!(
            found == expected,
            "{what}:\n  the answer is {}\n  expected      200 {expected}",
            show(&answer)
        );
    }
    s.assert_unchanged();
    other.assert_unchanged();

    // 3. The stub made from the snapshot answers the requests of case 29 as case 29 says.
    let again = match Stub::new(s.snapshot(), Arc::new(s.clock.clone())) {
        Ok(again) => again,
        Err(error) => panic!("the snapshot is refused as a seed: {}", chain(&error)),
    };
    assert_requests(&again, requests_of_case_29());
    assert!(again.snapshot() == s.seed, "the state of the second stub");
}

#[test]
fn case_40_no_message_holds_the_search_text_or_the_text_of_an_entry() {
    /// `Z` of the test cases.
    const Z: &str = "zq-search-text";
    let s = start(ord());
    let rows: Vec<(u32, RunRef, &str, Members)> = vec![
        (ALICE, none(), "fetch", m()),
        (ALICE, rr(), "load", m()),
        (ALICE, rr(), "transform", m().attempt(3)),
        // The missing log.
        (ALICE, ro(), "fetch", m().attempt(1)),
        (ALICE, rr(), "transform", m().attempt(1).after(7)),
        (DAVE, rr(), "transform", m()),
        (NOBODY, rr(), "transform", m()),
    ];
    for (uid, address, step_key, members) in rows {
        let members = members.search(Z);
        let what = format!(
            "log({uid}, {}, {step_key}; {})",
            short(&address),
            members.show()
        );
        let error = error_of(&what, &s.log(uid, &address, step_key, members));
        assert!(
            !error.message.contains(Z),
            "{what}: the message holds the search text: {}",
            error.message
        );
        assert!(
            form(&error.message),
            "{what}: the form of the message: {}",
            error.message
        );
    }

    // And the text of an entry of the log that the request is about.
    let what = "log(alice, RR, transform; attempt 1, after 7)";
    let error = error_of(
        what,
        &s.log(ALICE, &rr(), "transform", m().attempt(1).after(7)),
    );
    for text in ["transform started", "connection reset"] {
        assert!(
            !error.message.contains(text),
            "{what}: the message holds the text of an entry: {}",
            error.message
        );
    }
    s.assert_unchanged();
}
