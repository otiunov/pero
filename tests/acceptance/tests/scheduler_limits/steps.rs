//! Section 3 of the test cases, direct cases: steps and the global limit. The cases 5 to 11.
//!
//! Where a case polls several requests after a place was freed, the test polls the later
//! ones first: a gate that gave the place to whoever is polled first would hand it to the
//! wrong request.

use std::pin::pin;

use pero_engine::Gate;

use crate::own::{key_text, load, open_gate, pending, ready, run, spaces_s};
use crate::support::key;

/// Case 5: two places, three requests of three workflows.
#[tokio::test(flavor = "local")]
async fn case_5_the_limit() {
    let s = spaces_s();
    let limits = open_gate(2, &s.spaces);
    let (r1, r2, r3) = (
        run("demo", "a", 1),
        run("demo", "b", 2),
        run("prod", "c", 3),
    );
    let step = key("s");

    let mut first = pin!(limits.step(&r1, &step, None));
    let mut second = pin!(limits.step(&r2, &step, None));
    let mut third = pin!(limits.step(&r3, &step, None));
    let _first = ready("the first request", first.as_mut());
    let _second = ready("the second request", second.as_mut());
    pending("the third request", third.as_mut());

    assert_eq!(limits.steps(), load(2, 2, 1));
}

/// Case 6: a freed place is given on inside the drop, before any poll.
#[tokio::test(flavor = "local")]
async fn case_6_a_freed_place_is_given_on_inside_the_drop() {
    let s = spaces_s();
    let limits = open_gate(2, &s.spaces);
    let (r1, r2, r3) = (
        run("demo", "a", 1),
        run("demo", "b", 2),
        run("prod", "c", 3),
    );
    let step = key("s");

    let mut first = pin!(limits.step(&r1, &step, None));
    let mut second = pin!(limits.step(&r2, &step, None));
    let mut third = pin!(limits.step(&r3, &step, None));
    let first_permit = ready("the first request", first.as_mut());
    let _second = ready("the second request", second.as_mut());
    pending("the third request", third.as_mut());
    assert_eq!(limits.steps(), load(2, 2, 1));

    drop(first_permit);
    assert_eq!(
        limits.steps(),
        load(2, 2, 0),
        "after the drop, before any poll"
    );
    let _third = ready("the third request", third.as_mut());
}

/// Case 7: the order of arrival.
#[tokio::test(flavor = "local")]
async fn case_7_the_order_of_arrival() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (ra, rb, rc, rd) = (
        run("demo", "a", 1),
        run("demo", "b", 2),
        run("demo", "c", 3),
        run("demo", "d", 4),
    );
    let step = key("s");

    let mut a = pin!(limits.step(&ra, &step, None));
    let mut b = pin!(limits.step(&rb, &step, None));
    let mut c = pin!(limits.step(&rc, &step, None));
    let mut d = pin!(limits.step(&rd, &step, None));
    let permit_a = ready("A", a.as_mut());
    pending("B", b.as_mut());
    pending("C", c.as_mut());
    pending("D", d.as_mut());

    drop(permit_a);
    pending("D after the drop of A", d.as_mut());
    pending("C after the drop of A", c.as_mut());
    let permit_b = ready("B after the drop of A", b.as_mut());

    drop(permit_b);
    pending("D after the drop of B", d.as_mut());
    let permit_c = ready("C after the drop of B", c.as_mut());

    drop(permit_c);
    let _permit_d = ready("D after the drop of C", d.as_mut());
}

/// Case 8: an entry takes a place like a step, in both orders.
#[tokio::test(flavor = "local")]
async fn case_8_an_entry_takes_a_place() {
    let s = spaces_s();
    let (r1, r2) = (run("demo", "a", 1), run("demo", "b", 2));
    let (entry, step) = (key_text("on_failure.0"), key("s"));

    let limits = open_gate(1, &s.spaces);
    let mut first = pin!(limits.step(&r1, &entry, None));
    let mut second = pin!(limits.step(&r2, &step, None));
    let _first = ready("the entry, which asks first", first.as_mut());
    pending("the step, which asks second", second.as_mut());
    assert_eq!(limits.steps(), load(1, 1, 1));

    let limits = open_gate(1, &s.spaces);
    let mut first = pin!(limits.step(&r1, &step, None));
    let mut second = pin!(limits.step(&r2, &entry, None));
    let _first_again = ready("the step, which asks first", first.as_mut());
    pending("the entry, which asks second", second.as_mut());
    assert_eq!(limits.steps(), load(1, 1, 1));
}

/// Case 9: a waiting request that is dropped leaves the order.
#[tokio::test(flavor = "local")]
async fn case_9_a_waiting_request_that_is_dropped() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (ra, rb, rc) = (
        run("demo", "a", 1),
        run("demo", "b", 2),
        run("demo", "c", 3),
    );
    let step = key("s");

    let mut a = pin!(limits.step(&ra, &step, None));
    let mut b = Box::pin(limits.step(&rb, &step, None));
    let mut c = pin!(limits.step(&rc, &step, None));
    let permit_a = ready("A", a.as_mut());
    pending("B", b.as_mut());
    pending("C", c.as_mut());

    drop(b);
    assert_eq!(limits.steps(), load(1, 1, 1));

    drop(permit_a);
    let _permit_c = ready("C", c.as_mut());
    assert_eq!(limits.steps(), load(1, 1, 0));
}

/// Case 10: a request that was served and is dropped before its next poll gives its place
/// on.
#[tokio::test(flavor = "local")]
async fn case_10_a_served_request_that_is_dropped_before_its_next_poll() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (ra, rb, rc) = (
        run("demo", "a", 1),
        run("demo", "b", 2),
        run("demo", "c", 3),
    );
    let step = key("s");

    let mut a = pin!(limits.step(&ra, &step, None));
    let mut b = Box::pin(limits.step(&rb, &step, None));
    let mut c = pin!(limits.step(&rc, &step, None));
    let permit_a = ready("A", a.as_mut());
    pending("B", b.as_mut());
    pending("C", c.as_mut());

    drop(permit_a);
    drop(b);
    assert_eq!(limits.steps(), load(1, 1, 0));
    let _permit_c = ready("C", c.as_mut());
}

/// Case 11: with a limit of 0 no request is served, and `step_again` still answers.
#[tokio::test(flavor = "local")]
async fn case_11_a_limit_of_0() {
    let s = spaces_s();
    let limits = open_gate(0, &s.spaces);
    let (r1, r2) = (run("demo", "a", 1), run("demo", "b", 2));
    let step = key("s");

    let mut request = pin!(limits.step(&r1, &step, None));
    pending("the step request", request.as_mut());
    let mut again = pin!(limits.step_again(&r2, &step, None));
    let _again = ready("step_again", again.as_mut());

    assert_eq!(limits.steps(), load(0, 1, 1));
    pending("the step request, polled again", request.as_mut());
}
