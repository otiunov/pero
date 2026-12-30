//! Cases 23 to 29: how an answer of `run_list` ends when the scope holds unusable addresses:
//! full, at the end of the list, or cut (specification, RL6 to RL8, and 5.7, points 1 and 2;
//! 013, B11; 021, note 151.5).
//!
//! Every seed of these cases is a line that is built from `RUN_LIST_SLACK`, written `S` in
//! the comments as in the test cases: no test names its value, so the cases hold for another
//! one. `item(k)` is the address number `k` of a line. These cases are about which runs an
//! answer holds, so they compare the addresses alone; the one body that case 24 compares
//! whole holds no run.
//!
//! No test calls `set_run` between two answers of a walk (RL8; 021, note 151.7), and every
//! walk is bounded by `Started::walk`.

use std::cmp::Ordering;

use pero_contracts::api::RunRef;

use crate::seeds::{
    act_marks, ahead_marks, edge_marks, gone_marks, item, items, last_marks, line, none_marks,
    partial_marks, quiet_marks, runs_of_line, runs_u, seen_by, slack_marks, times, unfinished,
};
use crate::support::{
    ALICE, Answer, CALLERS, NO_RUNS, Started, assert_exactly, assert_json, assert_page,
    assert_walk, page, page_of, ref_of, runs_of, short, show, slack, start,
};

/// The body `{"limit":L}`.
fn limit(limit: usize) -> String {
    format!(r#"{{"limit":{limit}}}"#)
}

/// The body `{"limit":L,"after":ref(a)}`: the request that reads on from a `next`.
fn limit_after(limit: usize, address: &RunRef) -> String {
    format!(r#"{{"limit":{limit},"after":{}}}"#, ref_of(address))
}

#[test]
fn case_23_as_many_unusable_addresses_as_the_slack_bring_no_cut() {
    let s = slack();
    for l in 1..=3 {
        // SLACK(L): `u×S`, `r×(L+1)`. Full, not cut.
        let started = start(line(&slack_marks(l)));
        assert_page(
            &format!("SLACK({l}), the first answer"),
            &started.list(ALICE, &limit(l)),
            &items(s, s + l - 1),
            Some(&item(s + l - 1)),
        );
        assert_page(
            &format!("SLACK({l}), the second answer"),
            &started.list(ALICE, &limit_after(l, &item(s + l - 1))),
            &[item(s + l)],
            None,
        );
        started.assert_unchanged();

        // EDGE(L): `r×L`, `u×(S+1)`. The window ends at the last address, which is the end of
        // the list.
        let started = start(line(&edge_marks(l)));
        assert_page(
            &format!("EDGE({l})"),
            &started.list(ALICE, &limit(l)),
            &items(0, l - 1),
            None,
        );
        started.assert_unchanged();
    }
}

#[test]
fn case_24_a_cut_answer_can_hold_no_run_and_a_next() {
    let s = slack();
    for l in 1..=3 {
        // NONE(L): `u×(L+1+S)`, `r`.
        let started = start(line(&none_marks(l)));
        let cut_at = item(l + s);
        let only = item(l + 1 + s);

        // A body with no run and with a `next`, whole.
        let first = started.list(ALICE, &limit(l));
        assert_json(
            &format!("NONE({l}), the first answer"),
            &first,
            &runs_of(&[], Some(&cut_at)),
        );
        assert_page(
            &format!("NONE({l}), the first answer"),
            &first,
            &[],
            Some(&cut_at),
        );
        assert_page(
            &format!("NONE({l}), the second answer"),
            &started.list(ALICE, &limit_after(l, &cut_at)),
            std::slice::from_ref(&only),
            None,
        );
        // With one more in the limit the window holds the whole line: one answer.
        assert_page(
            &format!("NONE({l}), with the limit {}", l + 1),
            &started.list(ALICE, &limit(l + 1)),
            std::slice::from_ref(&only),
            None,
        );
        started.assert_unchanged();
    }

    // With the default limit.
    let started = start(line(&none_marks(50)));
    assert_page(
        "NONE(50), without a limit",
        &started.list(ALICE, "{}"),
        &[],
        Some(&item(50 + s)),
    );
    assert_page(
        "NONE(50), the second answer",
        &started.list(ALICE, &format!(r#"{{"after":{}}}"#, ref_of(&item(50 + s)))),
        &[item(51 + s)],
        None,
    );
    started.assert_unchanged();
}

#[test]
fn case_25_the_next_of_a_cut_answer_need_not_be_its_last_run() {
    let s = slack();
    for l in 1..=3 {
        // AHEAD(L): `r×L`, `u×(S+1)`, `r`.
        let started = start(line(&ahead_marks(l)));
        let cut_at = item(l + s);
        assert_ne!(cut_at, item(l - 1));

        assert_page(
            &format!("AHEAD({l}), the first answer"),
            &started.list(ALICE, &limit(l)),
            &items(0, l - 1),
            Some(&cut_at),
        );
        assert_page(
            &format!("AHEAD({l}), the second answer"),
            &started.list(ALICE, &limit_after(l, &cut_at)),
            &[item(l + s + 1)],
            None,
        );

        // The `L + 1` runs of the line in one answer.
        let mut all = items(0, l - 1);
        all.push(item(l + s + 1));
        assert_page(
            &format!("AHEAD({l}), with the limit {}", l + 1),
            &started.list(ALICE, &limit(l + 1)),
            &all,
            None,
        );
        started.assert_unchanged();
    }
}

#[test]
fn case_26_a_cut_answer_can_hold_fewer_runs_than_the_limit_or_look_full() {
    let s = slack();
    for l in 2..=4 {
        // PARTIAL(L): `r`, `u×(L+S)`, `r`. Fewer runs than the limit.
        let started = start(line(&partial_marks(l)));
        assert_page(
            &format!("PARTIAL({l}), the first answer"),
            &started.list(ALICE, &limit(l)),
            &[item(0)],
            Some(&item(l + s)),
        );
        assert_page(
            &format!("PARTIAL({l}), the second answer"),
            &started.list(ALICE, &limit_after(l, &item(l + s))),
            &[item(l + s + 1)],
            None,
        );
        started.assert_unchanged();

        // LAST(L): `r`, `u×(S+1)`, `r×(L-1)`, `r`. A cut answer with `L` runs whose `next` is
        // the last of them.
        let started = start(line(&last_marks(l)));
        let mut runs = vec![item(0)];
        runs.extend(items(s + 2, s + l));
        assert_eq!(runs.len(), l);
        assert_eq!(runs.last(), Some(&item(l + s)));
        assert_page(
            &format!("LAST({l}), the first answer"),
            &started.list(ALICE, &limit(l)),
            &runs,
            Some(&item(l + s)),
        );
        assert_page(
            &format!("LAST({l}), the second answer"),
            &started.list(ALICE, &limit_after(l, &item(l + s))),
            &[item(l + s + 1)],
            None,
        );
        started.assert_unchanged();
    }
}

#[test]
fn case_27_a_walk_can_end_with_an_answer_that_holds_no_run() {
    let s = slack();
    for l in 1..=3 {
        // GONE(L): `r×L`, `u×(S+2)`.
        let started = start(line(&gone_marks(l)));
        assert_page(
            &format!("GONE({l}), the first answer"),
            &started.list(ALICE, &limit(l)),
            &items(0, l - 1),
            Some(&item(l + s)),
        );
        assert_exactly(
            &format!("GONE({l}), the second answer"),
            &started.list(ALICE, &limit_after(l, &item(l + s))),
            NO_RUNS,
        );
        started.assert_unchanged();
    }
}

#[test]
fn case_28_with_active_unusable_addresses_are_candidates_and_finished_runs_are_not() {
    let s = slack();

    // ACT: `rfcr`, `a`, `u×(S+2)`, `q`.
    let started = start(line(&act_marks()));
    // The unusable addresses are candidates with `active` too.
    assert_walk(
        "ACT, active, the limit 1",
        &started.walk(ALICE, r#"{"active":true,"limit":1}"#),
        &[
            page_of(&[item(4)], Some(&item(s + 5))),
            page_of(&[item(s + 7)], None),
        ],
    );
    assert_page(
        "ACT, active",
        &started.list(ALICE, r#"{"active":true}"#),
        &[item(4), item(s + 7)],
        None,
    );
    assert_walk(
        "ACT, the limit 1",
        &started.walk(ALICE, r#"{"limit":1}"#),
        &[
            page_of(&[item(0)], Some(&item(0))),
            page_of(&[item(1)], Some(&item(1))),
            page_of(&[item(2)], Some(&item(2))),
            page_of(&[item(3)], Some(&item(3))),
            page_of(&[item(4)], Some(&item(s + 5))),
            page_of(&[item(s + 7)], None),
        ],
    );
    started.assert_unchanged();

    // QUIET: `a`, `r×(S+5)`, `q`. The finished runs between the two are no candidates and
    // bring no cut.
    let started = start(line(&quiet_marks()));
    assert_walk(
        "QUIET, active, the limit 1",
        &started.walk(ALICE, r#"{"active":true,"limit":1}"#),
        &[
            page_of(&[item(0)], Some(&item(0))),
            page_of(&[item(s + 6)], None),
        ],
    );
    started.assert_unchanged();
}

/// What RL8 says of a walk, and RL4 and RL5 of each of its answers: the runs of the answers,
/// one after the other, are `expected`, each once and in the list order; no answer has more
/// runs than the limit; and the runs and the `next` of every answer follow the `after` of its
/// request, which is the `next` of the answer before.
#[track_caller]
fn assert_whole_walk(what: &str, answers: &[Answer], limit: usize, expected: &[RunRef]) {
    let mut found: Vec<RunRef> = Vec::new();
    let mut after: Option<RunRef> = None;
    for (number, answer) in answers.iter().enumerate() {
        let what = format!("{what}, answer {} of {}", number + 1, answers.len());
        let answered = page(&what, answer);
        assert!(
            answered.runs.len() <= limit,
            "{what}: more runs than the limit {limit}: {}",
            show(answer)
        );
        if let Some(after) = &after {
            for address in answered.runs.iter().chain(&answered.next) {
                assert_eq!(
                    after.list_order(address),
                    Ordering::Less,
                    "{what}: {} does not follow the after of the request, {}",
                    short(address),
                    short(after)
                );
            }
        }
        // Only the last answer of a walk has no `next`.
        assert_eq!(
            answered.next.is_none(),
            number + 1 == answers.len(),
            "{what}: {}",
            show(answer)
        );
        found.extend(answered.runs);
        after = answered.next;
    }
    let texts = |addresses: &[RunRef]| -> Vec<String> { addresses.iter().map(short).collect() };
    assert!(
        found == expected,
        "{what}:\n  the walk holds {:?}\n  expected       {:?}",
        texts(&found),
        texts(expected)
    );
    for pair in expected.windows(2) {
        assert_eq!(
            pair[0].list_order(&pair[1]),
            Ordering::Less,
            "{what}: the expected runs are not in the list order"
        );
    }
}

/// The walks of case 29 on one stub: for each limit, with and without `"active":true`.
fn walk_all(
    what: &str,
    started: &Started,
    uid: u32,
    limits: std::ops::RangeInclusive<usize>,
    expected: impl Fn(bool) -> Vec<RunRef>,
) {
    for l in limits {
        for active in [false, true] {
            let body = if active {
                format!(r#"{{"active":true,"limit":{l}}}"#)
            } else {
                limit(l)
            };
            // `walk` fails when the walk has not ended within its bound.
            let answers = started.walk(uid, &body);
            assert_whole_walk(
                &format!("{what}, the walk of {body} by the user id {uid}"),
                &answers,
                l,
                &expected(active),
            );
        }
    }
    started.assert_unchanged();
}

#[test]
fn case_29_a_walk_gives_every_run_of_the_request_once_in_the_list_order() {
    let s = slack();
    let lines = [
        // W1: `r`, `u×(S+3)`, `rr`, `u×(2S+5)`, `a`, `u×(S+1)`, `q`, `u×(S+4)`.
        (
            "W1",
            "r".to_owned()
                + &times('u', s + 3)
                + "rr"
                + &times('u', 2 * s + 5)
                + "a"
                + &times('u', s + 1)
                + "q"
                + &times('u', s + 4),
        ),
        // W2: `u×(3S+7)`.
        ("W2", times('u', 3 * s + 7)),
        // W3: the empty text.
        ("W3", String::new()),
        // W4: `af`, `u×(S+2)`, `cqunrrr`.
        ("W4", "af".to_owned() + &times('u', s + 2) + "cqunrrr"),
    ];
    for (name, marks) in &lines {
        let started = start(line(marks));
        walk_all(name, &started, ALICE, 1..=5, |active| {
            runs_of_line(marks, active)
        });
    }

    // The same for `RUNS_U` as each of the five callers, where the runs are those of the
    // table of “Seeds”.
    let started = start(runs_u());
    for uid in CALLERS {
        walk_all("RUNS_U", &started, uid, 1..=3, |active| {
            seen_by(uid)
                .into_iter()
                .filter(|address| !active || unfinished().contains(address))
                .collect()
        });
    }
}
